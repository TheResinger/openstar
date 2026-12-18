//! Test support: value generators (min, max, random) and the per-message round-trip check.

use crate::envelope::InnerFrame;
use crate::frame::{self, FRAME_HEADER_LEN};
use crate::wstring::{FixedWString, WString};
use crate::bits::{BitReader, BitWriter};
use crate::{AnyMessage, Message, Wire};
use core::fmt::Debug;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Zero values, empty lists and strings.
    Min,
    /// All-ones values, long strings (long-flag form), lists of up to 15 (or the count field's maximum).
    Max,
    /// Seeded random values with boundary lengths mixed in.
    Random,
}

/// Generator state: mode plus a xorshift64* stream.
pub struct Gen {
    pub mode: Mode,
    s: u64,
}

impl Gen {
    pub fn new(mode: Mode, seed: u64) -> Self {
        Self { mode, s: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1 }
    }

    pub fn next(&mut self) -> u64 {
        self.s ^= self.s >> 12;
        self.s ^= self.s << 25;
        self.s ^= self.s >> 27;
        self.s.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn mask(bits: u32) -> u64 {
        if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 }
    }

    pub fn uint(&mut self, bits: u32) -> u64 {
        match self.mode {
            Mode::Min => 0,
            Mode::Max => Self::mask(bits),
            Mode::Random => match self.below(8) {
                0 => 0,
                1 => Self::mask(bits),
                _ => self.next() & Self::mask(bits),
            },
        }
    }

    pub fn int(&mut self, bits: u32) -> i64 {
        let lo = if bits >= 64 { i64::MIN } else { -(1i64 << (bits - 1)) };
        let hi = if bits >= 64 { i64::MAX } else { (1i64 << (bits - 1)) - 1 };
        match self.mode {
            Mode::Min => lo,
            Mode::Max => hi,
            Mode::Random => {
                let v = self.next() & Self::mask(bits);
                // sign-extend
                if bits < 64 && v >> (bits - 1) & 1 == 1 { (v | (u64::MAX << bits)) as i64 } else { v as i64 }
            }
        }
    }

    pub fn bool(&mut self) -> bool {
        match self.mode {
            Mode::Min => false,
            Mode::Max => true,
            Mode::Random => self.next() & 1 == 1,
        }
    }

    /// Never NaN, so generated values compare equal after a round trip.
    pub fn f32(&mut self) -> f32 {
        match self.mode {
            Mode::Min => 0.0,
            Mode::Max => f32::MAX,
            Mode::Random => {
                let v = f32::from_bits(self.next() as u32);
                if v.is_nan() { f32::from_bits(v.to_bits() & 0xFF7F_FFFF) } else { v }
            }
        }
    }

    /// A choice among `n` (union variants): the first for Min, the last for Max.
    pub fn pick(&mut self, n: u64) -> u64 {
        match self.mode {
            Mode::Min => 0,
            Mode::Max => n - 1,
            Mode::Random => self.below(n),
        }
    }

    /// List length for a count of `bits` bits.
    pub fn len(&mut self, bits: u32) -> usize {
        let cap = Self::mask(bits).min(15) as usize;
        match self.mode {
            Mode::Min => 0,
            Mode::Max => cap,
            Mode::Random => self.below(cap.min(4) as u64 + 1) as usize,
        }
    }

    fn units(&mut self, n: usize) -> Vec<u16> {
        (0..n).map(|_| self.next() as u16).collect()
    }

    pub fn wstring(&mut self) -> WString {
        let n = match self.mode {
            Mode::Min => 0,
            Mode::Max => 0x80,
            Mode::Random => [0usize, 1, 5, 0x7F, 0x80, 300][self.below(6) as usize],
        };
        WString(self.units(n))
    }

    pub fn wstring_fixed(&mut self, capacity: usize) -> FixedWString {
        let n = match self.mode {
            Mode::Min => 0,
            Mode::Max => capacity,
            Mode::Random => self.below(capacity as u64 + 1) as usize,
        };
        FixedWString { units: self.units(n) }
    }

    pub fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.uint(8) as u8).collect()
    }

    pub fn byte_array<const N: usize>(&mut self) -> [u8; N] {
        core::array::from_fn(|_| self.uint(8) as u8)
    }

    /// A valid embedded frame: size word, random id, random payload.
    pub fn frame(&mut self) -> InnerFrame {
        let n = match self.mode {
            Mode::Min => 0,
            Mode::Max => 64,
            Mode::Random => self.below(24) as usize,
        };
        let mut f = Vec::with_capacity(FRAME_HEADER_LEN + n);
        f.extend_from_slice(&((FRAME_HEADER_LEN + n) as u32).to_le_bytes());
        f.extend_from_slice(&(self.uint(16) as u16).to_le_bytes());
        f.extend(self.bytes(n));
        InnerFrame(f)
    }
}

pub trait Arb {
    fn arb(g: &mut Gen) -> Self;
}

/// Round-trip one message type: min, max and 300 random instances. Each must frame, parse, decode (directly and by
/// opcode) to an equal value, re-encode to identical bytes, and fail to decode when its last byte is cut.
/// [`roundtrip`] without `AnyMessage`, for an imported message whose opcode `AnyMessage` decodes as the spec's
/// fuller layout instead (`tools/gen_wire.py`'s `SUPERSEDED`).
pub fn roundtrip_codec<M>()
where
    M: Message + Arb + PartialEq + Debug + Clone,
{
    let mut cases = vec![Gen::new(Mode::Min, 0), Gen::new(Mode::Max, 0)];
    cases.extend((1..=300).map(|s| Gen::new(Mode::Random, s)));
    for mut g in cases {
        let m = M::arb(&mut g);
        let bytes = frame::encode_frame(&m).unwrap_or_else(|e| panic!("{} encode ({:?}): {e}", M::NAME, g.mode));
        let f = frame::parse_frame(&bytes).expect("parse").expect("complete frame");
        assert_eq!((f.opcode, f.len), (M::OPCODE, bytes.len()));
        let d: M = frame::decode_payload(f.payload).unwrap_or_else(|e| panic!("{} decode ({:?}): {e}", M::NAME, g.mode));
        assert_eq!(d, m, "{} value differs after round trip ({:?})", M::NAME, g.mode);
        assert_eq!(frame::encode_frame(&d).unwrap(), bytes, "{} bytes differ on re-encode", M::NAME);
    }
}

pub fn roundtrip<M>()
where
    M: Message + Arb + PartialEq + Debug + Clone + Into<AnyMessage>,
{
    let mut cases = vec![Gen::new(Mode::Min, 0), Gen::new(Mode::Max, 0)];
    cases.extend((1..=300).map(|s| Gen::new(Mode::Random, s)));
    for mut g in cases {
        let m = M::arb(&mut g);
        let bytes = frame::encode_frame(&m).unwrap_or_else(|e| panic!("{} encode ({:?}): {e}", M::NAME, g.mode));
        let f = frame::parse_frame(&bytes).expect("parse").expect("complete frame");
        assert_eq!((f.opcode, f.len), (M::OPCODE, bytes.len()));
        let d: M = frame::decode_payload(f.payload).unwrap_or_else(|e| panic!("{} decode ({:?}): {e}", M::NAME, g.mode));
        assert_eq!(d, m, "{} value differs after round trip ({:?})", M::NAME, g.mode);
        assert_eq!(frame::encode_frame(&d).unwrap(), bytes, "{} bytes differ on re-encode", M::NAME);
        let any = AnyMessage::decode(f.opcode, f.payload).expect("decode by opcode");
        assert_eq!(any, m.clone().into());
        assert_eq!(any.encode_frame().unwrap(), bytes);
        if !f.payload.is_empty() {
            let cut = &f.payload[..f.payload.len() - 1];
            assert!(frame::decode_payload::<M>(cut).is_err(), "{} decoded a truncated payload", M::NAME);
        }
    }
}

/// Round-trip a nested value built by `make` (min, max and 300 random generators): encode, decode to an equal value
/// with only pad bits left, re-encode to identical bytes. `tag` is the union variant the value holds: checked on the
/// decoded value (`tag_of`) and, when the tag sits at a fixed bit offset (`at` = offset, width), on the wire.
pub fn roundtrip_value<T>(make: impl Fn(&mut Gen) -> T, at: Option<(usize, usize)>, tag_of: impl Fn(&T) -> u64, tag: u64)
where
    T: Wire + PartialEq + Debug,
{
    let mut cases = vec![Gen::new(Mode::Min, 0), Gen::new(Mode::Max, 0)];
    cases.extend((1..=300).map(|s| Gen::new(Mode::Random, s)));
    for mut g in cases {
        let v = make(&mut g);
        let mut w = BitWriter::new();
        v.encode(&mut w).unwrap_or_else(|e| panic!("encode ({:?}): {e}", g.mode));
        let bytes = w.into_bytes();
        if let Some((off, bits)) = at {
            let mut r = BitReader::new(&bytes);
            let mut skip = off;
            while skip > 0 {
                let n = skip.min(64);
                r.read_bits(n as u32).unwrap();
                skip -= n;
            }
            assert_eq!(r.read_bits(bits as u32).unwrap(), tag, "tag on the wire");
        }
        let mut r = BitReader::new(&bytes);
        let d = T::decode(&mut r).unwrap_or_else(|e| panic!("decode ({:?}): {e}", g.mode));
        r.finish().expect("only pad bits after the value");
        assert_eq!(tag_of(&d), tag, "decoded variant");
        assert_eq!(d, v, "value differs after round trip ({:?})", g.mode);
        let mut w2 = BitWriter::new();
        d.encode(&mut w2).unwrap();
        assert_eq!(w2.into_bytes(), bytes, "bytes differ on re-encode");
    }
}
