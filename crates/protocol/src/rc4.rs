//! RC4/ARC4 stream cipher, used by the STS auth protocol after the SRP6 key
//! exchange. Symmetric: the same operation encrypts and decrypts. Each
//! direction needs its own instance because the keystream advances per byte.

/// An RC4 keystream state.
#[derive(Clone)]
pub struct Rc4 {
    s: [u8; 256],
    i: u8,
    j: u8,
}

impl Rc4 {
    /// Key-scheduling algorithm (KSA).
    pub fn new(key: &[u8]) -> Self {
        let mut s = [0u8; 256];
        for (i, b) in s.iter_mut().enumerate() {
            *b = i as u8;
        }
        let mut j: u8 = 0;
        for i in 0..256 {
            j = j.wrapping_add(s[i]).wrapping_add(key[i % key.len()]);
            s.swap(i, j as usize);
        }
        Rc4 { s, i: 0, j: 0 }
    }

    /// Encrypt/decrypt `data` in place, advancing the keystream (PRGA).
    pub fn apply(&mut self, data: &mut [u8]) {
        for byte in data.iter_mut() {
            self.i = self.i.wrapping_add(1);
            self.j = self.j.wrapping_add(self.s[self.i as usize]);
            self.s.swap(self.i as usize, self.j as usize);
            let k = self.s[(self.s[self.i as usize].wrapping_add(self.s[self.j as usize])) as usize];
            *byte ^= k;
        }
    }

    /// Convenience: return a new encrypted/decrypted copy.
    pub fn applied(&mut self, data: &[u8]) -> Vec<u8> {
        let mut out = data.to_vec();
        self.apply(&mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // RFC 6229 test vector: key "Key", keystream start.
    #[test]
    fn rfc_known_answer() {
        let mut rc4 = Rc4::new(b"Key");
        let out = rc4.applied(b"Plaintext");
        assert_eq!(out, hex(b"BBF316E8D940AF0AD3"));
    }

    #[test]
    fn symmetric_roundtrip() {
        let key = b"session-key-bytes";
        let mut enc = Rc4::new(key);
        let mut dec = Rc4::new(key);
        let msg = b"POST /Auth/LoginFinish STS/1.0\r\n\r\n";
        let ct = enc.applied(msg);
        assert_ne!(&ct, msg);
        assert_eq!(dec.applied(&ct), msg);
    }

    fn hex(s: &[u8]) -> Vec<u8> {
        s.chunks(2)
            .map(|p| {
                let h = |c: u8| match c {
                    b'0'..=b'9' => c - b'0',
                    b'A'..=b'F' => c - b'A' + 10,
                    _ => unreachable!(),
                };
                (h(p[0]) << 4) | h(p[1])
            })
            .collect()
    }
}
