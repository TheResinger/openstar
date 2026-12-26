//! A media file (`.wem`, or one inside a bank): a RIFF file whose `fmt ` chunk names the codec.

use crate::{malformed, AudioError, Result};

/// The codecs the client's media use, by `fmt ` tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    /// Tag 2 (`AKADPCM` here): [`crate::adpcm`].
    Adpcm,
    /// Tag 0xffff: [`crate::vorbis`].
    Vorbis(VorbisInfo),
}

/// What the `fmt ` chunk says about a Vorbis stream, from its extra bytes (offsets from the 18-byte header's end).
/// Offsets count from the `data` chunk's start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VorbisInfo {
    /// +6.
    pub total_frames: u32,
    /// +10, +14: the packets a loop plays.
    pub loop_start: u32,
    pub loop_end: u32,
    /// +18: frames to drop after jumping to the loop's start.
    pub loop_skip: u16,
    /// +22: the seek table's size. The setup packet follows the table.
    pub seek_size: u32,
    /// +26: the first audio packet.
    pub audio_start: u32,
    /// +46, +47: log2 of the short and the long block's size.
    pub block_sizes: [u8; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Wem {
    pub codec: Codec,
    pub channels: u16,
    pub sample_rate: u32,
    pub block_align: u16,
    /// The `data` chunk, as a range of the file.
    pub data: std::ops::Range<usize>,
    /// The gain that brings it to the loudness of the others, for the objects that ask for it (the first number of the
    /// `akd ` chunk; 1 without one).
    pub loudness: f32,
}

impl Wem {
    pub fn parse(file: &[u8]) -> Result<Wem> {
        let u16_at = |b: &[u8], at: usize| b.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
        let u32_at = |b: &[u8], at: usize| b.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        if file.get(..4) != Some(b"RIFF") || file.get(8..12) != Some(b"WAVE") {
            return Err(malformed("not a RIFF WAVE file"));
        }
        let (mut fmt, mut data, mut loudness) = (None, None, 1.0);
        let mut at = 12;
        while let (Some(tag), Some(size)) = (file.get(at..at + 4), u32_at(file, at + 4)) {
            let start = at + 8;
            let end = start.saturating_add(size as usize);
            match tag {
                b"fmt " => fmt = file.get(start..end),
                // A prefetched stream's copy in a bank stops early.
                b"data" => data = Some(start..end.min(file.len())),
                b"akd " => loudness = u32_at(file, start).map_or(1.0, f32::from_bits),
                _ => {}
            }
            at = end.saturating_add(size as usize & 1);
        }
        let short = || malformed("short fmt chunk");
        let fmt = fmt.ok_or_else(|| malformed("no fmt chunk"))?;
        let data = data.ok_or_else(|| malformed("no data chunk"))?;
        let tag = u16_at(fmt, 0).ok_or_else(short)?;
        let channels = u16_at(fmt, 2).ok_or_else(short)?;
        let sample_rate = u32_at(fmt, 4).ok_or_else(short)?;
        let block_align = u16_at(fmt, 12).ok_or_else(short)?;
        if channels == 0 || channels > 8 || sample_rate == 0 {
            return Err(malformed(format!("{channels} channels at {sample_rate} Hz")));
        }
        let codec = match tag {
            2 => Codec::Adpcm,
            0xffff => {
                let extra = fmt.get(18..66).ok_or_else(short)?;
                let long = |at| u32_at(extra, at).ok_or_else(short);
                Codec::Vorbis(VorbisInfo {
                    total_frames: long(6)?,
                    loop_start: long(10)?,
                    loop_end: long(14)?,
                    loop_skip: u16_at(extra, 18).ok_or_else(short)?,
                    seek_size: long(22)?,
                    audio_start: long(26)?,
                    block_sizes: [extra[46], extra[47]],
                })
            }
            tag => return Err(AudioError::UnsupportedCodec(tag)),
        };
        Ok(Wem { codec, channels, sample_rate, block_align, data, loudness })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_vorbis_header() {
        // Audio/100318939.wem's fmt chunk (from cbSize on), before 4 bytes of data.
        let extra = "300000000300000000801600e6000000761d1200000000003c0a0000220b0000d4020000204c0000104e0000e6e0c53f080b";
        let extra: Vec<u8> = (0..extra.len()).step_by(2).map(|i| u8::from_str_radix(&extra[i..i + 2], 16).unwrap()).collect();
        let mut f = b"RIFF\0\0\0\0WAVEfmt \x42\0\0\0\xff\xff\x02\0\x80\xbb\0\0".to_vec();
        f.extend([0xf5, 0x96, 0, 0, 0, 0, 0, 0]);
        f.extend(&extra);
        f.extend(b"data\x04\0\0\0abcd");
        let wem = Wem::parse(&f).unwrap();
        assert_eq!((wem.channels, wem.sample_rate), (2, 48000));
        assert_eq!(&f[wem.data.clone()], b"abcd");
        let Codec::Vorbis(v) = wem.codec else { panic!("{:?}", wem.codec) };
        assert_eq!((v.total_frames, v.loop_start, v.loop_end, v.loop_skip), (1_474_560, 230, 1_187_190, 0));
        assert_eq!((v.seek_size, v.audio_start, v.block_sizes), (2620, 2850, [8, 11]));
    }

    #[test]
    fn reads_what_makes_it_as_loud_as_the_others() {
        // Media 430596023, the communicator's ringing, up to its data.
        let mut f = b"RIFF\0\0\0\0WAVEfmt \x18\0\0\0\x02\0\x01\0\x44\xac\0\0\xe6\x60\0\0\x24\0\x04\0\x06\0\0\0\x04\0\0\0".to_vec();
        let without = f.len();
        f.extend(b"akd \x0c\0\0\0\x94\xdb\x8e\x3e\0\0\0\0\0\0\0\0JUNK\0\0\0\0data\0\0\0\0");
        assert!((Wem::parse(&f).unwrap().loudness - 0.279_019).abs() < 1e-6);
        f.drain(without..without + 20);
        assert_eq!(Wem::parse(&f).unwrap().loudness, 1.0);
    }

    #[test]
    fn rejects_unknown_codecs() {
        let mut f = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x05\0\x01\0\x80\xbb\0\0".to_vec();
        f.extend([0; 8]);
        f.extend(b"data\0\0\0\0");
        assert!(matches!(Wem::parse(&f), Err(AudioError::UnsupportedCodec(5))));
        assert!(Wem::parse(b"RIFF").is_err());
    }
}
