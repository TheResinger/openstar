//! Bit-packed serialization, matching NexusForever's `GamePacketWriter` /
//! `GamePacketReader` (and the `bezgelor` emulator's `PacketWriter` /
//! `PacketReader`).
//!
//! WildStar game messages are a **continuous LSB-first bit stream** with no byte
//! alignment between fields: after a 5-bit field the next field continues at bit
//! 5 of the same byte. Multi-byte little-endian integers are emitted low byte
//! first, and because bits are packed LSB-first, writing the little-endian bytes
//! 8 bits at a time is identical to writing the value in one `write_bits` call.
//! Only [`BitWriter::flush`] (end of message) pads a partial byte with zero bits.

/// LSB-first bit writer. Values are little-endian; see module docs.
#[derive(Debug, Default, Clone)]
pub struct BitWriter {
    buffer: Vec<u8>,
    bit_pos: u8,
    bit_value: u8,
}

impl BitWriter {
    pub fn new() -> Self {
        BitWriter::default()
    }

    /// Write the low `count` bits of `value` (0..=64), LSB first.
    pub fn write_bits(&mut self, mut value: u64, mut count: u32) {
        debug_assert!(count <= 64);
        while count > 0 {
            let bits_available = 8 - self.bit_pos as u32;
            let bits_to_write = count.min(bits_available);
            let mask: u64 = if bits_to_write >= 64 {
                u64::MAX
            } else {
                (1u64 << bits_to_write) - 1
            };
            // bits_to_write <= bits_available <= 8, so this fits in a byte.
            let bits = (value & mask) as u8;
            self.bit_value |= bits << self.bit_pos;
            self.bit_pos += bits_to_write as u8;
            if self.bit_pos == 8 {
                self.buffer.push(self.bit_value);
                self.bit_pos = 0;
                self.bit_value = 0;
            }
            value >>= bits_to_write;
            count -= bits_to_write;
        }
    }

    /// Write raw bytes, continuing the current bit position (8 bits each).
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        if self.bit_pos == 0 {
            self.buffer.extend_from_slice(bytes);
        } else {
            for &b in bytes {
                self.write_bits(b as u64, 8);
            }
        }
    }

    pub fn write_u8(&mut self, v: u8) {
        self.write_bytes(&[v]);
    }
    pub fn write_u16(&mut self, v: u16) {
        self.write_bytes(&v.to_le_bytes());
    }
    pub fn write_u32(&mut self, v: u32) {
        self.write_bytes(&v.to_le_bytes());
    }
    pub fn write_u64(&mut self, v: u64) {
        self.write_bytes(&v.to_le_bytes());
    }

    /// ASCII string: 1-bit extended flag, 7/15-bit byte length, then the bytes.
    pub fn write_string(&mut self, s: &str) {
        let bytes = s.as_bytes();
        let extended = bytes.len() > 0x7F;
        self.write_bits(extended as u64, 1);
        self.write_bits(bytes.len() as u64, if extended { 15 } else { 7 });
        self.write_bytes(bytes);
    }

    /// UTF-16LE string with bit-packed length prefix (length in characters):
    /// 1-bit extended flag, 7/15-bit length, then `len*2` UTF-16LE bytes.
    /// Matches `GamePacketWriter.WriteStringWide`.
    pub fn write_wide_string(&mut self, s: &str) {
        let units: Vec<u16> = s.encode_utf16().collect();
        let extended = units.len() > 0x7F;
        self.write_bits(extended as u64, 1);
        self.write_bits(units.len() as u64, if extended { 15 } else { 7 });
        for u in units {
            self.write_bytes(&u.to_le_bytes());
        }
    }

    /// UTF-16LE string with a `u16` character-count prefix and a trailing NUL,
    /// matching `GamePacketReader.ReadWideStringFixed` (count includes the NUL).
    pub fn write_wide_string_fixed(&mut self, s: &str) {
        let units: Vec<u16> = s.encode_utf16().collect();
        // count = characters + 1 for the NUL terminator the reader strips.
        self.write_u16((units.len() + 1) as u16);
        for u in units {
            self.write_bytes(&u.to_le_bytes());
        }
        self.write_u16(0); // NUL terminator
    }

    /// Flush a pending partial byte (padded with zero bits).
    pub fn flush(&mut self) {
        if self.bit_pos > 0 {
            self.buffer.push(self.bit_value);
            self.bit_pos = 0;
            self.bit_value = 0;
        }
    }

    /// Finish and return the packed bytes.
    pub fn into_bytes(mut self) -> Vec<u8> {
        self.flush();
        self.buffer
    }
}

/// LSB-first bit reader, the inverse of [`BitWriter`].
#[derive(Debug, Clone)]
pub struct BitReader<'a> {
    data: &'a [u8],
    byte_pos: usize,
    bit_pos: u8,
    bit_value: u8,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum BitError {
    #[error("unexpected end of packet")]
    Eof,
    #[error("invalid utf-16 in wide string")]
    BadUtf16,
    #[error("invalid value: {0}")]
    Invalid(&'static str),
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        BitReader { data, byte_pos: 0, bit_pos: 0, bit_value: 0 }
    }

    /// Read `count` bits (0..=64), LSB first.
    pub fn read_bits(&mut self, mut count: u32) -> std::result::Result<u64, BitError> {
        debug_assert!(count <= 64);
        let mut value: u64 = 0;
        let mut shift: u32 = 0;
        while count > 0 {
            if self.bit_pos == 0 {
                self.bit_value = *self.data.get(self.byte_pos).ok_or(BitError::Eof)?;
                self.byte_pos += 1;
            }
            let bits_available = 8 - self.bit_pos as u32;
            let bits_to_read = count.min(bits_available);
            let mask: u8 = if bits_to_read >= 8 {
                0xFF
            } else {
                ((1u16 << bits_to_read) - 1) as u8
            };
            let bits = (self.bit_value >> self.bit_pos) & mask;
            value |= (bits as u64) << shift;
            self.bit_pos += bits_to_read as u8;
            if self.bit_pos == 8 {
                self.bit_pos = 0;
                self.bit_value = 0;
            }
            shift += bits_to_read;
            count -= bits_to_read;
        }
        Ok(value)
    }

    pub fn read_bytes(&mut self, count: usize) -> std::result::Result<Vec<u8>, BitError> {
        if self.bit_pos == 0 {
            // Byte-aligned fast path.
            let end = self.byte_pos.checked_add(count).ok_or(BitError::Eof)?;
            let slice = self.data.get(self.byte_pos..end).ok_or(BitError::Eof)?;
            self.byte_pos = end;
            Ok(slice.to_vec())
        } else {
            let mut out = Vec::with_capacity(count);
            for _ in 0..count {
                out.push(self.read_bits(8)? as u8);
            }
            Ok(out)
        }
    }

    pub fn read_u8(&mut self) -> std::result::Result<u8, BitError> {
        Ok(self.read_bits(8)? as u8)
    }
    pub fn read_u16(&mut self) -> std::result::Result<u16, BitError> {
        Ok(self.read_bits(16)? as u16)
    }
    pub fn read_u32(&mut self) -> std::result::Result<u32, BitError> {
        Ok(self.read_bits(32)? as u32)
    }
    pub fn read_u64(&mut self) -> std::result::Result<u64, BitError> {
        self.read_bits(64)
    }

    /// Read an IEEE-754 f32 (32 bits, little-endian bit order).
    pub fn read_f32(&mut self) -> std::result::Result<f32, BitError> {
        Ok(f32::from_bits(self.read_bits(32)? as u32))
    }

    /// Read a UTF-16LE wide string: 1-bit extended flag, 7/15-bit length (in
    /// characters), then `len*2` bytes. Mirrors [`BitWriter::write_wide_string`].
    pub fn read_wide_string(&mut self) -> std::result::Result<String, BitError> {
        let extended = self.read_bits(1)? == 1;
        let len = self.read_bits(if extended { 15 } else { 7 })? as usize;
        let bytes = self.read_bytes(len * 2)?;
        let units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16(&units).map_err(|_| BitError::BadUtf16)
    }

    /// Bytes consumed so far (only meaningful on a byte boundary).
    pub fn bytes_read(&self) -> usize {
        self.byte_pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_roundtrip_unaligned() {
        let mut w = BitWriter::new();
        w.write_bits(0x16042, 32); // auth version-ish
        w.write_bits(3, 5); // connection type
        w.write_bits(0x97998A0, 32); // auth message
        let bytes = w.into_bytes();

        let mut r = BitReader::new(&bytes);
        assert_eq!(r.read_bits(32).unwrap(), 0x16042);
        assert_eq!(r.read_bits(5).unwrap(), 3);
        assert_eq!(r.read_bits(32).unwrap(), 0x97998A0);
    }

    #[test]
    fn byte_writes_match_le() {
        let mut w = BitWriter::new();
        w.write_u32(0x11223344);
        assert_eq!(w.into_bytes(), vec![0x44, 0x33, 0x22, 0x11]);
    }

    #[test]
    fn empty_wide_string_is_one_zero_byte() {
        let mut w = BitWriter::new();
        w.write_wide_string("");
        // 1 extended bit (0) + 7 length bits (0) = one 0x00 byte, byte-aligned.
        assert_eq!(w.into_bytes(), vec![0x00]);
    }

    #[test]
    fn wide_string_fixed_has_count_and_nul() {
        let mut w = BitWriter::new();
        w.write_wide_string_fixed("ab");
        // count = 3 (a, b, NUL) as u16 LE, then "a\0" "b\0" "\0\0"
        assert_eq!(
            w.into_bytes(),
            vec![0x03, 0x00, b'a', 0x00, b'b', 0x00, 0x00, 0x00]
        );
    }
}
