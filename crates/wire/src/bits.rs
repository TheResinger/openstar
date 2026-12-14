//! The client's bit stream (spec `protocol/_MACHINERY.md` section 2).
//!
//! One continuous little-endian bit stream, LSB first: an n-bit value occupies the next n bits, its bit 0 first, with
//! no padding or alignment between fields (writer `FUN_140336470`, fast path `FUN_14007d010`; readers
//! `FUN_14006c090`, `FUN_14006be30`, `FUN_14006bf60`, `FUN_14006c1c0`, `FUN_14006c120`). Raw byte copies
//! (`FUN_1403360d0` / `FUN_140337160`) go through the same bit cursor, so a byte array is the same as a run of 8-bit
//! values. Only the envelopes use the byte-aligned copy (`FUN_1403365e0`), which first moves to the next byte.

use crate::error::{DecodeError, EncodeError};
use crate::wstring::{FixedWString, WString};

/// Longest wide string: the length is 15 bits when the long flag is set.
pub const WSTRING_MAX_UNITS: usize = 0x7FFF;
/// Longest wide string that uses the short (7-bit) length; longer strings set the long flag (`FUN_140336040`).
pub const WSTRING_SHORT_MAX: usize = 0x7F;

/// Bit writer. Bits past the write position are always zero, so pad bits are written as 0 (the client's writer
/// masks the bits above the position on every write, `FUN_14007d010`).
#[derive(Debug, Default, Clone)]
pub struct BitWriter {
    buf: Vec<u8>,
    bit: usize,
}

impl BitWriter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(bytes: usize) -> Self {
        Self { buf: Vec::with_capacity(bytes), bit: 0 }
    }

    /// Bits written so far.
    pub fn bit_len(&self) -> usize {
        self.bit
    }

    /// The bytes written, flushed to the next byte (pad bits are 0).
    pub fn as_bytes(&self) -> &[u8] {
        &self.buf
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    /// Write the low `n` bits of `v` (n <= 64). Bits of `v` above `n` are ignored; use [`Self::write_uint`] for a
    /// checked write.
    pub fn put(&mut self, mut v: u64, mut n: u32) {
        debug_assert!(n <= 64);
        while n > 0 {
            let off = (self.bit & 7) as u32;
            if off == 0 {
                self.buf.push(0);
            }
            let take = (8 - off).min(n);
            let mask = (1u64 << take) - 1;
            *self.buf.last_mut().expect("pushed above") |= ((v & mask) as u8) << off;
            v = if take == 64 { 0 } else { v >> take };
            n -= take;
            self.bit += take as usize;
        }
    }

    /// Checked unsigned write: `v` must fit in `n` bits.
    pub fn write_uint(&mut self, v: u64, n: u32, field: &'static str) -> Result<(), EncodeError> {
        if n < 64 && v >> n != 0 {
            return Err(EncodeError::ValueOutOfRange { field, value: v as i128, bits: n });
        }
        self.put(v, n);
        Ok(())
    }

    /// Checked two's-complement write of a signed value in `n` bits.
    pub fn write_int(&mut self, v: i64, n: u32, field: &'static str) -> Result<(), EncodeError> {
        if n < 64 {
            let lo = -(1i64 << (n - 1));
            let hi = (1i64 << (n - 1)) - 1;
            if v < lo || v > hi {
                return Err(EncodeError::ValueOutOfRange { field, value: v as i128, bits: n });
            }
        }
        self.put(v as u64, n);
        Ok(())
    }

    pub fn write_bool(&mut self, v: bool) {
        self.put(v as u64, 1);
    }

    pub fn write_u16(&mut self, v: u16) {
        self.put(v as u64, 16);
    }

    pub fn write_u32(&mut self, v: u32) {
        self.put(v as u64, 32);
    }

    pub fn write_u64(&mut self, v: u64) {
        self.put(v, 64);
    }

    /// 32-bit float: its IEEE-754 bits as a 32-bit value (the client reads f32 and u32 with the same primitive).
    pub fn write_f32(&mut self, v: f32) {
        self.put(v.to_bits() as u64, 32);
    }

    /// Count of a following list, checked against the count's width.
    pub fn write_count(&mut self, len: usize, n: u32, field: &'static str) -> Result<(), EncodeError> {
        if n < 64 && (len as u64) >> n != 0 {
            return Err(EncodeError::CountOutOfRange { field, len, bits: n });
        }
        self.put(len as u64, n);
        Ok(())
    }

    /// Raw bytes through the bit cursor (unaligned; `FUN_1403360d0`).
    pub fn write_bytes(&mut self, b: &[u8]) {
        if self.bit & 7 == 0 {
            self.buf.extend_from_slice(b);
            self.bit += b.len() * 8;
        } else {
            for &x in b {
                self.put(x as u64, 8);
            }
        }
    }

    /// Move to the next byte boundary (no-op when aligned).
    pub fn align(&mut self) {
        self.bit = self.bit.div_ceil(8) * 8;
    }

    /// Byte-aligned raw copy (`FUN_1403365e0`): align, then the bytes.
    pub fn write_bytes_aligned(&mut self, b: &[u8]) {
        self.align();
        self.write_bytes(b);
    }

    /// Wide string (`FUN_140336040`): 1 bit long flag (length > 0x7F), length in 7 or 15 bits, then the UTF-16 units,
    /// 16 bits each, no terminator.
    pub fn write_wstring(&mut self, s: &WString, field: &'static str) -> Result<(), EncodeError> {
        let len = s.0.len();
        if len > WSTRING_MAX_UNITS {
            return Err(EncodeError::StringTooLong { field, len });
        }
        if len > WSTRING_SHORT_MAX {
            self.put(1, 1);
            self.put(len as u64, 15);
        } else {
            self.put(0, 1);
            self.put(len as u64, 7);
        }
        for &u in &s.0 {
            self.put(u as u64, 16);
        }
        Ok(())
    }

    /// Fixed-capacity wide string (`FUN_1400c2f70`): 16-bit unit count, then that many units. The units are written
    /// as held: [`FixedWString`] keeps the terminator the client counts.
    pub fn write_wstring_fixed(&mut self, s: &FixedWString, field: &'static str) -> Result<(), EncodeError> {
        let len = s.units.len();
        if len > u16::MAX as usize {
            return Err(EncodeError::StringTooLong { field, len });
        }
        self.put(len as u64, 16);
        for &u in &s.units {
            self.put(u as u64, 16);
        }
        Ok(())
    }
}

/// Bounds-checked bit reader over a payload.
#[derive(Debug, Clone)]
pub struct BitReader<'a> {
    data: &'a [u8],
    bit: usize,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, bit: 0 }
    }

    /// Bits consumed so far.
    pub fn bit_pos(&self) -> usize {
        self.bit
    }

    pub fn remaining_bits(&self) -> usize {
        self.data.len() * 8 - self.bit
    }

    fn need(&self, n: usize) -> Result<(), DecodeError> {
        if self.remaining_bits() < n {
            Err(DecodeError::UnexpectedEnd { bit: self.bit, needed: n - self.remaining_bits() })
        } else {
            Ok(())
        }
    }

    /// Read `n` bits (n <= 64) as an unsigned value.
    pub fn read_bits(&mut self, n: u32) -> Result<u64, DecodeError> {
        debug_assert!(n <= 64);
        self.need(n as usize)?;
        let mut v = 0u64;
        let mut got = 0u32;
        while got < n {
            let off = (self.bit & 7) as u32;
            let take = (8 - off).min(n - got);
            let byte = (self.data[self.bit >> 3] >> off) as u64 & ((1u64 << take) - 1);
            v |= byte << got;
            got += take;
            self.bit += take as usize;
        }
        Ok(v)
    }

    /// Read `n` bits as a two's-complement signed value.
    pub fn read_int(&mut self, n: u32) -> Result<i64, DecodeError> {
        let v = self.read_bits(n)?;
        Ok(if n < 64 && v >> (n - 1) & 1 == 1 { (v | (u64::MAX << n)) as i64 } else { v as i64 })
    }

    pub fn read_bool(&mut self) -> Result<bool, DecodeError> {
        Ok(self.read_bits(1)? != 0)
    }

    pub fn read_u16(&mut self) -> Result<u16, DecodeError> {
        Ok(self.read_bits(16)? as u16)
    }

    pub fn read_u32(&mut self) -> Result<u32, DecodeError> {
        Ok(self.read_bits(32)? as u32)
    }

    pub fn read_u64(&mut self) -> Result<u64, DecodeError> {
        self.read_bits(64)
    }

    pub fn read_f32(&mut self) -> Result<f32, DecodeError> {
        Ok(f32::from_bits(self.read_u32()?))
    }

    /// Read a count of `n` bits, refusing counts whose elements (at least `min_elem_bits` each) could not fit in the
    /// remaining stream. This bounds every allocation by the input size.
    pub fn read_count(&mut self, n: u32, min_elem_bits: usize, field: &'static str) -> Result<usize, DecodeError> {
        let at = self.bit;
        let c = self.read_bits(n)?;
        let fits = match min_elem_bits {
            0 => c <= 0xFFFF,
            m => c <= (self.remaining_bits() / m) as u64,
        };
        if !fits {
            return Err(DecodeError::CountTooLarge { field, count: c, bit: at });
        }
        Ok(c as usize)
    }

    pub fn read_bytes_into(&mut self, out: &mut [u8]) -> Result<(), DecodeError> {
        self.need(out.len() * 8)?;
        if self.bit & 7 == 0 {
            let s = self.bit >> 3;
            out.copy_from_slice(&self.data[s..s + out.len()]);
            self.bit += out.len() * 8;
        } else {
            for b in out.iter_mut() {
                *b = self.read_bits(8)? as u8;
            }
        }
        Ok(())
    }

    /// Raw bytes through the bit cursor (unaligned; `FUN_140337160`).
    pub fn read_bytes(&mut self, n: usize) -> Result<Vec<u8>, DecodeError> {
        self.need(n * 8)?;
        let mut v = vec![0u8; n];
        self.read_bytes_into(&mut v)?;
        Ok(v)
    }

    /// Move to the next byte boundary. Pad bits are skipped whatever their value.
    pub fn align(&mut self) {
        self.bit = (self.bit.div_ceil(8) * 8).min(self.data.len() * 8);
    }

    /// The unread bytes after aligning (does not consume).
    pub fn peek_aligned(&self) -> &'a [u8] {
        &self.data[self.bit.div_ceil(8).min(self.data.len())..]
    }

    pub fn read_wstring(&mut self, field: &'static str) -> Result<WString, DecodeError> {
        let at = self.bit;
        let long = self.read_bool()?;
        let len = self.read_bits(if long { 15 } else { 7 })? as usize;
        if len * 16 > self.remaining_bits() {
            return Err(DecodeError::CountTooLarge { field, count: len as u64, bit: at });
        }
        let mut units = Vec::with_capacity(len);
        for _ in 0..len {
            units.push(self.read_bits(16)? as u16);
        }
        Ok(WString(units))
    }

    pub fn read_wstring_fixed(&mut self, field: &'static str) -> Result<FixedWString, DecodeError> {
        let at = self.bit;
        let len = self.read_bits(16)? as usize;
        if len * 16 > self.remaining_bits() {
            return Err(DecodeError::CountTooLarge { field, count: len as u64, bit: at });
        }
        let mut units = Vec::with_capacity(len);
        for _ in 0..len {
            units.push(self.read_bits(16)? as u16);
        }
        Ok(FixedWString { units })
    }

    /// Succeeds when only pad bits (fewer than 8) remain.
    pub fn finish(&self) -> Result<(), DecodeError> {
        match self.remaining_bits() {
            n if n < 8 => Ok(()),
            n => Err(DecodeError::TrailingData { bits: n }),
        }
    }
}
