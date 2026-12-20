//! Least-significant-bit-first bit reading and writing, as Vorbis packs its packets (`FUN_1408ec120`).

pub struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        BitReader { data, pos: 0 }
    }

    /// The next `n` (at most 32) bits, `None` past the end.
    pub fn read(&mut self, n: u32) -> Option<u32> {
        if self.remaining() < n as usize {
            return None;
        }
        let mut v = 0u64;
        let (mut got, mut byte, mut shift) = (0, self.pos / 8, (self.pos % 8) as u32);
        while got < n {
            v |= u64::from(self.data[byte] >> shift) << got;
            got += 8 - shift;
            shift = 0;
            byte += 1;
        }
        self.pos += n as usize;
        Some((v & ((1u64 << n) - 1)) as u32)
    }

    pub fn remaining(&self) -> usize {
        self.data.len() * 8 - self.pos
    }

    /// How many bits were read.
    pub fn position(&self) -> usize {
        self.pos
    }
}

#[derive(Default)]
pub struct BitWriter {
    bytes: Vec<u8>,
    used: usize,
}

impl BitWriter {
    pub fn write(&mut self, value: u32, n: u32) {
        let mut value = u64::from(value) & ((1u64 << n) - 1);
        let mut left = n as usize;
        while left > 0 {
            let shift = self.used % 8;
            if shift == 0 {
                self.bytes.push(0);
            }
            *self.bytes.last_mut().expect("a byte was pushed") |= (value << shift) as u8;
            let took = left.min(8 - shift);
            value >>= took;
            left -= took;
            self.used += took;
        }
    }

    /// Copy `n` bits from `from`, returning them.
    pub fn copy(&mut self, from: &mut BitReader, n: u32) -> Option<u32> {
        let v = from.read(n)?;
        self.write(v, n);
        Some(v)
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

/// The bits it takes to write `v`.
pub fn ilog(v: u32) -> u32 {
    32 - v.leading_zeros()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_what_it_wrote() {
        let values = [(1, 1), (0x2a, 6), (0xdead_beef, 32), (0, 3), (0x1ff, 9), (5, 3)];
        let mut w = BitWriter::default();
        for (v, n) in values {
            w.write(v, n);
        }
        let bytes = w.into_bytes();
        assert_eq!(bytes.len(), 54usize.div_ceil(8));
        let mut r = BitReader::new(&bytes);
        for (v, n) in values {
            assert_eq!(r.read(n), Some(v));
        }
        assert_eq!(r.position(), 54);
        assert_eq!(r.read(3), None);
    }
}
