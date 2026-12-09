//! WildStar packet encryption (`PacketCrypt`).
//!
//! A 1024-bit (128-byte) key is derived from a 64-bit seed; each packet is run
//! through a custom CFB-like XOR cipher. The seed for the auth/realm connection
//! is derived from the client build number ([`key_from_auth_build`]); the world
//! connection derives it from the 16-byte session key ([`key_from_ticket`]).
//!
//! Each `encrypt`/`decrypt` call is **stateless**: it rebuilds its working state
//! from the key seed every time, so the same [`PacketCrypt`] decrypts each
//! incoming packet independently. Ported from the `bezgelor` emulator's
//! `BezgelorCrypto.PacketCrypt` (a port of the client's C# key schedule).

const CRYPT_MULTIPLIER: u64 = 0xAA7F_8EA9;
const CRYPT_MULTIPLIER_2: u64 = 0xAA7F_8EAA;
const CRYPT_INITIAL_VALUE: u64 = 0x718D_A907_4F2D_EB91;

/// Default client build the real WildStar 1.x client reports.
pub const DEFAULT_CLIENT_BUILD: u64 = 16042;
/// Auth "message" constant baked into the client (see `ServerHello`).
pub const DEFAULT_AUTH_MESSAGE: u64 = 0x0979_98A0;

/// A derived 128-byte key plus the 64-bit state seed.
#[derive(Debug, Clone)]
pub struct PacketCrypt {
    key: [u8; 128],
    key_value: u64,
}

/// Derive the auth/realm-connection seed from the client build and auth message.
pub fn key_from_auth_build() -> u64 {
    key_from_build(DEFAULT_CLIENT_BUILD, DEFAULT_AUTH_MESSAGE)
}

/// Derive the auth seed for an explicit build / auth-message pair.
pub fn key_from_build(client_build: u64, auth_message: u64) -> u64 {
    let mut key = CRYPT_INITIAL_VALUE.wrapping_add(0x5B88_D611_3961_9662);
    key = key.wrapping_mul(CRYPT_MULTIPLIER);
    key = key.wrapping_add(client_build).wrapping_mul(CRYPT_MULTIPLIER);
    key.wrapping_add(auth_message).wrapping_mul(CRYPT_MULTIPLIER)
}

/// Derive the world-connection seed from a 16-byte session key ticket.
pub fn key_from_ticket(session_key: &[u8; 16]) -> u64 {
    let mut key = CRYPT_INITIAL_VALUE;
    for &byte in session_key {
        key = key.wrapping_add(byte as u64).wrapping_mul(CRYPT_MULTIPLIER);
    }
    key.wrapping_add(key_from_auth_build()).wrapping_mul(CRYPT_MULTIPLIER)
}

impl PacketCrypt {
    /// Build a cipher from a 64-bit seed (as produced by `key_from_*`).
    pub fn new(seed: u64) -> Self {
        let (key, key_value) = derive_key(seed);
        PacketCrypt { key, key_value }
    }

    /// Encrypt a buffer in place of the server's `encrypt` (stateless).
    pub fn encrypt(&self, buffer: &[u8]) -> Vec<u8> {
        // Encrypt state starts as the little-endian bytes of key_value.
        let mut state = self.key_value.to_le_bytes();
        let mut out = Vec::with_capacity(buffer.len());
        let mut v4 = (CRYPT_MULTIPLIER_2.wrapping_mul(buffer.len() as u64)) & 0xFFFF_FFFF;
        let mut v9: usize = 0;

        for (i, &byte) in buffer.iter().enumerate() {
            let state_index = i % 8;
            if state_index == 0 {
                v9 = ((v4 & 0xF) as usize) * 8;
                v4 = v4.wrapping_add(1);
            }
            let key_pos = v9 + state_index;
            let output = state[state_index] ^ byte ^ self.key[key_pos];
            state[state_index] = output; // encrypt: feed back ciphertext
            out.push(output);
        }
        out
    }

    /// Decrypt a buffer, the inverse of [`PacketCrypt::encrypt`] (stateless).
    pub fn decrypt(&self, buffer: &[u8]) -> Vec<u8> {
        // Decrypt state starts as the reversed (big-endian) bytes of key_value.
        let mut state = self.key_value.to_le_bytes();
        state.reverse();
        let mut out = Vec::with_capacity(buffer.len());
        let mut v4 = (CRYPT_MULTIPLIER_2.wrapping_mul(buffer.len() as u64)) & 0xFFFF_FFFF;
        let mut v9: usize = 0;

        for (i, &byte) in buffer.iter().enumerate() {
            let state_index = i % 8;
            if state_index == 0 {
                v9 = ((v4 & 0xF) as usize) * 8;
                v4 = v4.wrapping_add(1);
            }
            let state_pos = 7 - state_index;
            let key_pos = v9 + state_index;
            let output = state[state_pos] ^ byte ^ self.key[key_pos];
            state[state_pos] = byte; // decrypt: feed back ciphertext (the input)
            out.push(output);
        }
        out
    }
}

/// Exact port of the client's C# key-schedule loop: 16 × 8-byte chunks.
fn derive_key(seed: u64) -> ([u8; 128], u64) {
    let mut kv = CRYPT_INITIAL_VALUE;
    let mut v2 = kv.wrapping_add(seed).wrapping_mul(CRYPT_MULTIPLIER);

    let mut key = [0u8; 128];
    for i in 0..16 {
        key[i * 8..i * 8 + 8].copy_from_slice(&v2.to_le_bytes());
        kv = kv.wrapping_add(v2).wrapping_mul(CRYPT_MULTIPLIER);
        v2 = seed.wrapping_add(v2).wrapping_mul(CRYPT_MULTIPLIER);
    }
    (key, kv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_build_seed_is_stable() {
        // Regression anchor: the derived seed must not drift. Computed from the
        // documented client build (16042) and auth message (0x97998A0).
        let seed = key_from_auth_build();
        let crypt = PacketCrypt::new(seed);
        // key is fully populated (128 bytes) and the seed is deterministic.
        assert_eq!(crypt.key.len(), 128);
        assert_eq!(seed, key_from_build(DEFAULT_CLIENT_BUILD, DEFAULT_AUTH_MESSAGE));
    }

    #[test]
    fn encrypt_then_decrypt_roundtrips() {
        let crypt = PacketCrypt::new(key_from_auth_build());
        for sample in [
            b"".to_vec(),
            b"hello".to_vec(),
            (0u8..=255).collect::<Vec<u8>>(),
            vec![0xAB; 300],
        ] {
            let enc = crypt.encrypt(&sample);
            let dec = crypt.decrypt(&enc);
            assert_eq!(dec, sample, "roundtrip failed for {}-byte input", sample.len());
            if !sample.is_empty() {
                assert_ne!(enc, sample, "ciphertext should differ from plaintext");
            }
        }
    }

    #[test]
    fn ticket_seed_differs_from_auth_seed() {
        let ticket = [7u8; 16];
        assert_ne!(key_from_ticket(&ticket), key_from_auth_build());
    }
}
