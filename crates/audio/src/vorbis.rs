//! Wwise's Vorbis: the standard codec with its packets stripped of what the player can do without. The client decodes
//! them directly; we put the missing parts back and give the standard packets to `lewton`.
//!
//! - The setup packet (`FUN_1408edcc0`) has no signature, types or framing: the codebooks are numbers into the client's
//!   library ([`Codebooks`]), floors are always type 1 and mappings type 0, and the fields of one value are left out.
//! - A library codebook (`FUN_1408f01b0`) is a standard one with narrower fields.
//! - Every packet is preceded by its size (`u16`). An audio packet (`FUN_1408ebb00`) starts with one bit, the mode,
//!   with no packet type nor window flags: those follow from the neighbouring packets' modes.

use lewton::audio::{read_audio_packet_generic, PreviousWindowRight};
use lewton::header::{read_header_ident, read_header_setup, IdentHeader, SetupHeader};
use lewton::samples::InterleavedSamples;

use crate::bits::{ilog, BitReader, BitWriter};
use crate::codebooks::Codebooks;
use crate::wem::{VorbisInfo, Wem};
use crate::{malformed, Result};

/// The tables a stream's packets are decoded with.
pub struct Setup {
    ident: IdentHeader,
    setup: SetupHeader,
    /// Whether each mode uses the long block.
    long_modes: Vec<bool>,
}

/// Where decoding a stream has got to.
pub struct Position {
    /// The next packet's offset in the data.
    at: usize,
    previous_long: bool,
    window: PreviousWindowRight,
}

impl Setup {
    /// `data`: the media's `data` chunk.
    pub fn new(wem: &Wem, info: &VorbisInfo, data: &[u8], codebooks: &Codebooks) -> Result<Setup> {
        let (packet, _) = packet_at(data, info.seek_size as usize).ok_or_else(|| malformed("no setup packet"))?;
        let channels = wem.channels as u8;
        let mut long_modes = Vec::new();
        let setup = standard_setup(packet, channels, codebooks, &mut long_modes)
            .ok_or_else(|| malformed("bad Vorbis setup packet"))?;

        let mut ident = b"\x01vorbis\0\0\0\0".to_vec();
        ident.push(channels);
        ident.extend(wem.sample_rate.to_le_bytes());
        ident.extend([0; 12]);
        ident.extend([info.block_sizes[0] | info.block_sizes[1] << 4, 1]);
        let ident = read_header_ident(&ident).map_err(|e| malformed(format!("Vorbis header: {e:?}")))?;
        let setup = read_header_setup(&setup, channels, (ident.blocksize_0, ident.blocksize_1))
            .map_err(|e| malformed(format!("Vorbis setup: {e:?}")))?;
        Ok(Setup { ident, setup, long_modes })
    }

    /// A position at `offset`, where the next packet only primes the overlap.
    pub fn start(offset: u32) -> Position {
        Position { at: offset as usize, previous_long: false, window: PreviousWindowRight::new() }
    }

    /// Decode the next packet, appending its frames (interleaved) to `out`. False at the end of the data.
    pub fn decode(&self, data: &[u8], position: &mut Position, out: &mut Vec<f32>) -> Result<bool> {
        let Some((packet, next)) = packet_at(data, position.at) else { return Ok(false) };
        let long = self.is_long(packet);
        let next_long = packet_at(data, next).map_or(long, |(p, _)| self.is_long(p));
        let standard = standard_audio(packet, self.long_modes.len(), long.then_some((position.previous_long, next_long)));
        position.at = next;
        position.previous_long = long;
        let samples: InterleavedSamples<f32> =
            read_audio_packet_generic(&self.ident, &self.setup, &standard, &mut position.window)
                .map_err(|e| malformed(format!("Vorbis packet: {e:?}")))?;
        out.extend(samples.samples);
        Ok(true)
    }

    /// Step over packets without decoding them, for up to `frames` frames, from where a decoding started. Returns how
    /// many frames that were. The packet it stops at primes the overlap, as the first one does.
    pub fn skip(&self, data: &[u8], position: &mut Position, frames: usize) -> usize {
        if !position.window.is_empty() {
            return 0;
        }
        let Some((packet, mut next)) = packet_at(data, position.at) else { return 0 };
        let blocks = (1 << self.ident.blocksize_0, 1 << self.ident.blocksize_1);
        let (mut long, mut skipped) = (self.is_long(packet), 0);
        while let Some((packet, after)) = packet_at(data, next) {
            let next_long = self.is_long(packet);
            let then_long = packet_at(data, after).map_or(next_long, |(p, _)| self.is_long(p));
            let gives = packet_frames(blocks, long, next_long, then_long);
            if skipped + gives > frames {
                break;
            }
            skipped += gives;
            position.at = next;
            position.previous_long = long;
            (long, next) = (next_long, after);
        }
        skipped
    }

    fn is_long(&self, packet: &[u8]) -> bool {
        let mode = packet.first().map_or(0, |b| b & 1);
        self.long_modes.get(usize::from(mode)).copied().unwrap_or(false)
    }
}

/// The frames decoding a packet gives, by the sizes of a short and a long block and whether the one before it, its own and
/// the one after it are long: from where its window starts to rise to where it starts to fall.
fn packet_frames((short_block, long_block): (usize, usize), before: bool, long: bool, after: bool) -> usize {
    if !long {
        return short_block / 2;
    }
    // A long window's slope beside a short block is as steep as that one's, and the rest of its side is flat.
    let flat = (long_block - short_block) / 4;
    long_block / 2 + if after { 0 } else { flat } - if before { 0 } else { flat }
}

/// The packet at `at` and the offset of the one after it.
fn packet_at(data: &[u8], at: usize) -> Option<(&[u8], usize)> {
    let size = data.get(at..at + 2)?;
    let end = at + 2 + usize::from(u16::from_le_bytes([size[0], size[1]]));
    Some((data.get(at + 2..end)?, end))
}

/// An audio packet with its type bit and, in a long block, the window flags of the blocks before and after it.
fn standard_audio(packet: &[u8], modes: usize, window: Option<(bool, bool)>) -> Vec<u8> {
    let mut from = BitReader::new(packet);
    let mut to = BitWriter::default();
    to.write(0, 1);
    // The client always stores one bit for the mode; the standard needs none when there is one mode only.
    let mode = from.read(1).unwrap_or(0);
    to.write(mode, ilog(modes as u32 - 1));
    if let Some((previous, next)) = window {
        to.write(u32::from(previous), 1);
        to.write(u32::from(next), 1);
    }
    while from.remaining() > 0 {
        let n = from.remaining().min(32) as u32;
        to.copy(&mut from, n);
    }
    to.into_bytes()
}

/// `FUN_1408edcc0` read as the standard setup packet.
fn standard_setup(packet: &[u8], channels: u8, codebooks: &Codebooks, long_modes: &mut Vec<bool>) -> Option<Vec<u8>> {
    let from = &mut BitReader::new(packet);
    let to = &mut BitWriter::default();
    for b in b"\x05vorbis" {
        to.write(u32::from(*b), 8);
    }

    for _ in 0..=to.copy(from, 8)? {
        let index = from.read(10)?;
        let Some(book) = codebooks.get(index) else {
            log::warn!("no Vorbis codebook {index}");
            return None;
        };
        standard_codebook(&mut BitReader::new(book), to)?;
    }

    // One placeholder time domain transform.
    to.write(0, 6);
    to.write(0, 16);

    // Floors (FUN_1408edff0).
    for _ in 0..=to.copy(from, 6)? {
        to.write(1, 16);
        let mut classes = Vec::new();
        for _ in 0..to.copy(from, 5)? {
            classes.push(to.copy(from, 4)? as usize);
        }
        let mut dimensions = Vec::new();
        for _ in 0..classes.iter().max().map_or(0, |c| c + 1) {
            dimensions.push(to.copy(from, 3)? + 1);
            let subclasses = to.copy(from, 2)?;
            if subclasses != 0 {
                to.copy(from, 8)?;
            }
            for _ in 0..1 << subclasses {
                to.copy(from, 8)?;
            }
        }
        to.copy(from, 2)?;
        let range_bits = to.copy(from, 4)?;
        for _ in 0..classes.iter().map(|c| dimensions[*c]).sum() {
            to.copy(from, range_bits)?;
        }
    }

    // Residues (FUN_1408ef290).
    for _ in 0..=to.copy(from, 6)? {
        let kind = from.read(2)?;
        to.write(kind, 16);
        for _ in 0..3 {
            to.copy(from, 24)?;
        }
        let classifications = to.copy(from, 6)? + 1;
        to.copy(from, 8)?;
        let mut books = 0;
        for _ in 0..classifications {
            books += to.copy(from, 3)?.count_ones();
            if to.copy(from, 1)? != 0 {
                books += to.copy(from, 5)?.count_ones();
            }
        }
        for _ in 0..books {
            to.copy(from, 8)?;
        }
    }

    // Mappings (FUN_1408ed5e0).
    for _ in 0..=to.copy(from, 6)? {
        to.write(0, 16);
        let submaps = if to.copy(from, 1)? != 0 { to.copy(from, 4)? + 1 } else { 1 };
        if to.copy(from, 1)? != 0 {
            for _ in 0..=to.copy(from, 8)? {
                let bits = ilog(u32::from(channels) - 1);
                to.copy(from, bits)?;
                to.copy(from, bits)?;
            }
        }
        to.copy(from, 2)?;
        if submaps > 1 {
            for _ in 0..channels {
                to.copy(from, 4)?;
            }
        }
        for _ in 0..submaps * 3 {
            to.copy(from, 8)?;
        }
    }

    for _ in 0..=to.copy(from, 6)? {
        long_modes.push(to.copy(from, 1)? != 0);
        to.write(0, 32); // window and transform types
        to.copy(from, 8)?;
    }
    to.write(1, 1);
    Some(std::mem::take(to).into_bytes())
}

/// `FUN_1408f01b0` read as a standard codebook.
fn standard_codebook(from: &mut BitReader, to: &mut BitWriter) -> Option<()> {
    to.write(0x56_4342, 24);
    let dimensions = from.read(4)?;
    to.write(dimensions, 16);
    let entries = from.read(14)?;
    to.write(entries, 24);
    if to.copy(from, 1)? != 0 {
        // Ordered: runs of entries of growing length.
        to.copy(from, 5)?;
        let mut left = entries;
        while left > 0 {
            left = left.checked_sub(to.copy(from, ilog(left))?)?;
        }
    } else {
        let length_bits = from.read(3)?;
        let sparse = to.copy(from, 1)? != 0;
        for _ in 0..entries {
            if !sparse || to.copy(from, 1)? != 0 {
                to.write(from.read(length_bits)?, 5);
            }
        }
    }
    let lookup = from.read(1)?;
    to.write(lookup, 4);
    if lookup != 0 {
        to.copy(from, 32)?;
        to.copy(from, 32)?;
        let value_bits = to.copy(from, 4)? + 1;
        to.copy(from, 1)?;
        for _ in 0..lookup_values(entries, dimensions)? {
            to.copy(from, value_bits)?;
        }
    }
    Some(())
}

/// The largest `n` with `n` to the power of `dimensions` at most `entries`.
fn lookup_values(entries: u32, dimensions: u32) -> Option<u32> {
    if dimensions == 0 {
        return None;
    }
    let fits = |n: u32| n.checked_pow(dimensions).is_some_and(|p| p <= entries);
    Some((1..=entries).take_while(|n| fits(*n)).last().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packets_give_half_of_each_block_they_meet() {
        // From the middle of the first block to the middle of the last, however the sizes change on the way.
        let long = [true, true, false, false, true, false, true, true];
        let gives = |w: &[bool]| packet_frames((256, 2048), w[0], w[1], w[2]);
        let halves: usize = long.windows(2).map(|w| w.iter().map(|l| if *l { 512 } else { 64 }).sum::<usize>()).sum();
        let last = packet_frames((256, 2048), true, true, true);
        assert_eq!(long.windows(3).map(gives).sum::<usize>() + last, halves);
        assert_eq!(gives(&[true, true, false]), 1024 + 448);
    }

    #[test]
    fn audio_packets_get_their_header_back() {
        // Mode 1, then 1010101.
        let standard = standard_audio(&[0b1010_1011], 2, Some((true, false)));
        let mut r = BitReader::new(&standard);
        assert_eq!((r.read(1), r.read(1), r.read(1), r.read(1)), (Some(0), Some(1), Some(1), Some(0)));
        assert_eq!(r.read(7), Some(0b101_0101));
        // One mode: no mode bit in the standard packet.
        let mut r = BitReader::new(&[0; 0]);
        assert_eq!(r.read(1), None);
        let standard = standard_audio(&[0b1010_1010], 1, None);
        assert_eq!(BitReader::new(&standard).read(8), Some(0b1010_1010));
    }

    #[test]
    fn codebooks_widen_their_fields() {
        let mut w = BitWriter::default();
        for (v, n) in [(2, 4), (4, 14), (0, 1), (2, 3), (0, 1), (1, 2), (1, 2), (1, 2), (1, 2), (0, 1)] {
            w.write(v, n);
        }
        let packed = w.into_bytes();
        let mut to = BitWriter::default();
        standard_codebook(&mut BitReader::new(&packed), &mut to).unwrap();
        let bytes = to.into_bytes();
        let mut r = BitReader::new(&bytes);
        assert_eq!((r.read(24), r.read(16), r.read(24)), (Some(0x56_4342), Some(2), Some(4)));
        assert_eq!((r.read(1), r.read(1)), (Some(0), Some(0)));
        for _ in 0..4 {
            assert_eq!(r.read(5), Some(1));
        }
        assert_eq!(r.read(4), Some(0));
    }

    #[test]
    fn counts_lookup_values() {
        assert_eq!(lookup_values(625, 4), Some(5));
        assert_eq!(lookup_values(624, 4), Some(4));
        assert_eq!(lookup_values(9, 1), Some(9));
        assert_eq!(lookup_values(9, 0), None);
    }
}
