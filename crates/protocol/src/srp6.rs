//! WildStar's SRP6 variant — the **client** side of the STS login exchange.
//!
//! Formulas from `spec/protocol/_STS.md` ("SRP computation checkpoint",
//! "Credential hash, shared secret and proofs"; `StsConnLib64.MT.dll`
//! `0x18002d4e0` and its callees). The quirks that matter for
//! byte-compatibility:
//!
//! - 1024-bit safe prime `N` (below), generator `g = 2`, SHA-256 throughout.
//! - All big integers are hashed as their **little-endian** byte string, each
//!   operand zero-padded up to a 4-byte boundary before concatenation.
//! - Some hashes then reverse the digest in **4-byte chunks** (`reverse = true`)
//!   before it is read back as a little-endian integer.
//! - The session key is RFC-2945 `SHA_Interleave` of the shared secret `S`.

use num_bigint::BigUint;
use sha2::{Digest, Sha256};

/// The 1024-bit safe prime `L(N)` in stream order (`_STS.md`: the initializer
/// at `0x18002d104` loads it from `0x18012cdac`). These bytes are decoded
/// **little-endian** to form `N`.
#[rustfmt::skip]
const N_BYTES_LE: [u8; 128] = [
    0xE3, 0x06, 0xEB, 0xC0, 0x2F, 0x1D, 0xC6, 0x9F, 0x5B, 0x43, 0x76, 0x83, 0xFE, 0x38, 0x51, 0xFD,
    0x9A, 0xAA, 0x6E, 0x97, 0xF4, 0xCB, 0xD4, 0x2F, 0xC0, 0x6C, 0x72, 0x05, 0x3C, 0xBC, 0xED, 0x68,
    0xEC, 0x57, 0x0E, 0x66, 0x66, 0xF5, 0x29, 0xC5, 0x85, 0x18, 0xCF, 0x7B, 0x29, 0x9B, 0x55, 0x82,
    0x49, 0x5D, 0xB1, 0x69, 0xAD, 0xF4, 0x8E, 0xCE, 0xB6, 0xD6, 0x54, 0x61, 0xB4, 0xD7, 0xC7, 0x5D,
    0xD1, 0xDA, 0x89, 0x60, 0x1D, 0x5C, 0x49, 0x8E, 0xE4, 0x8B, 0xB9, 0x50, 0xE2, 0xD8, 0xD5, 0xE0,
    0xE0, 0xC6, 0x92, 0xD6, 0x13, 0x48, 0x3B, 0x38, 0xD3, 0x81, 0xEA, 0x96, 0x74, 0xDF, 0x74, 0xD6,
    0x76, 0x65, 0x25, 0x9C, 0x4C, 0x31, 0xA2, 0x9E, 0x0B, 0x3C, 0xFF, 0x75, 0x87, 0x61, 0x72, 0x60,
    0xE8, 0xC5, 0x8F, 0xFA, 0x0A, 0xF8, 0x33, 0x9C, 0xD6, 0x8D, 0xB3, 0xAD, 0xB9, 0x0A, 0xAF, 0xEE,
];

fn n() -> BigUint {
    BigUint::from_bytes_le(&N_BYTES_LE)
}

fn g() -> BigUint {
    BigUint::from(2u32)
}

/// The output of a client SRP6 response.
#[derive(Debug, Clone)]
pub struct Srp6Response {
    /// Client public key `A`, little-endian bytes (minimal length).
    pub a: Vec<u8>,
    /// Client proof `M1`, 32 bytes.
    pub m1: Vec<u8>,
    /// Session key `K`, 64 bytes (the RC4 key).
    pub key: Vec<u8>,
}

/// Compute `A`, `M1` and the session key from the server's `salt` and `B`.
///
/// `a_priv` is the client's private exponent; use [`respond`] to generate it
/// randomly. This form is injectable so tests can pin a known value.
pub fn respond_with(
    email: &str,
    password: &str,
    salt: &[u8],
    b_bytes: &[u8],
    a_priv_bytes: &[u8],
) -> Srp6Response {
    let n = n();
    let g = g();
    let b = BigUint::from_bytes_le(b_bytes);
    let a_priv = BigUint::from_bytes_be(a_priv_bytes);

    let a = g.modpow(&a_priv, &n);

    let k = hash_ints(true, &[n.clone(), g.clone()]);
    let u = hash_ints(true, &[a.clone(), b.clone()]);

    // P = SHA256("<lowercase email>:<password>")
    let p = sha256(format!("{}:{}", email.to_lowercase(), password).as_bytes());
    let x = hash_ints(true, &[le(salt), le(&p)]);

    // S = (B - k*g^x)^(a_priv + u*x) mod N
    let gx = g.modpow(&x, &n);
    let kgx = (&k * &gx) % &n;
    let base = sub_mod(&b, &kgx, &n);
    let exp = &a_priv + &u * &x;
    let s = base.modpow(&exp, &n);

    let key = sha_interleave(&s);

    // M1 = H( H(N) xor H(g), H(I), salt, A, B, K ). The identity I is the
    // lowercased email: the executable lowercases the login name before the
    // LoginStart path hands it to the DLL (`_STS.md`, `FUN_1400b4500`), and
    // the password keeps its case.
    let h_n = to_le_padded(&hash_ints(false, std::slice::from_ref(&n)), 32);
    let h_g = to_le_padded(&hash_ints(false, std::slice::from_ref(&g)), 32);
    let xor_ng: Vec<u8> = h_n.iter().zip(&h_g).map(|(a, b)| a ^ b).collect();
    let h_i = sha256(email.to_lowercase().as_bytes());

    let m1 = hash_ints(
        false,
        &[le(&xor_ng), le(&h_i), le(salt), a.clone(), b.clone(), le(&key)],
    );

    Srp6Response {
        a: a.to_bytes_le(),
        m1: to_le_padded(&m1, 32),
        key,
    }
}

/// Compute a client SRP6 response with a fresh random private exponent.
pub fn respond(email: &str, password: &str, salt: &[u8], b_bytes: &[u8]) -> Srp6Response {
    let mut a_priv = [0u8; 32];
    getrandom::getrandom(&mut a_priv).expect("OS RNG");
    respond_with(email, password, salt, b_bytes, &a_priv)
}

// ---- helpers ---------------------------------------------------------------

fn sha256(data: &[u8]) -> Vec<u8> {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize().to_vec()
}

/// Read a little-endian byte string as a `BigUint`.
fn le(bytes: &[u8]) -> BigUint {
    BigUint::from_bytes_le(bytes)
}

/// `(a - b) mod n`, always in `0..n` (handles `a < b`).
fn sub_mod(a: &BigUint, b: &BigUint, n: &BigUint) -> BigUint {
    let a = a % n;
    let b = b % n;
    if a >= b {
        (a - b) % n
    } else {
        (n - (b - a) % n) % n
    }
}

/// Little-endian bytes of an integer, zero-padded (or truncated) to `size`.
fn to_le_padded(v: &BigUint, size: usize) -> Vec<u8> {
    let mut bytes = v.to_bytes_le();
    bytes.resize(size, 0);
    bytes.truncate(size);
    bytes
}

/// Reverse a digest in 4-byte chunks: `[A B C D | E F G H] -> [E F G H | A B C D]`.
fn reverse_u32_chunks(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    for chunk in bytes.chunks(4).rev() {
        out.extend_from_slice(chunk);
    }
    out
}

/// Hash big integers: each as little-endian bytes padded to a 4-byte boundary,
/// concatenated, SHA-256'd, optionally 4-byte-chunk-reversed, read little-endian.
fn hash_ints(reverse: bool, ints: &[BigUint]) -> BigUint {
    let mut data = Vec::new();
    for int in ints {
        let mut bytes = if int.bits() == 0 { vec![0u8] } else { int.to_bytes_le() };
        let pad = (4 - bytes.len() % 4) % 4;
        bytes.extend(std::iter::repeat_n(0u8, pad));
        data.extend_from_slice(&bytes);
    }
    let mut digest = sha256(&data);
    if reverse {
        digest = reverse_u32_chunks(&digest);
    }
    BigUint::from_bytes_le(&digest)
}

/// RFC-2945 `SHA_Interleave` of the shared secret `S` → a 64-byte key.
fn sha_interleave(s: &BigUint) -> Vec<u8> {
    let s_bytes = if s.bits() == 0 { vec![0u8] } else { s.to_bytes_le() };
    // t = big-endian order of the secret.
    let t: Vec<u8> = s_bytes.iter().rev().copied().collect();

    // Skip the leading **nonzero** bytes of L(S) while more than four remain
    // (`_STS.md` "Session key": `0x18002ce20` advances on a nonzero byte).
    let first_zero = s_bytes.iter().position(|&b| b == 0).unwrap_or(s_bytes.len());
    let len = if first_zero < t.len().saturating_sub(4) {
        t.len() - first_zero
    } else {
        4
    };

    let half = len / 2;
    let e: Vec<u8> = (0..half).map(|i| t[i * 2]).collect();
    let f: Vec<u8> = (0..half).map(|i| t[i * 2 + 1]).collect();
    let g = sha256(&e);
    let h = sha256(&f);

    (0..(g.len() + h.len()))
        .map(|i| if i % 2 == 0 { g[i / 2] } else { h[i / 2] })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn response_shapes_are_right() {
        let salt = [0x11u8; 16];
        // A plausible B (any value < N works for shape checks).
        let b = [0x22u8; 128];
        let r = respond_with("Player@Example.com", "hunter2", &salt, &b, &[0x33u8; 32]);
        assert_eq!(r.m1.len(), 32);
        assert_eq!(r.key.len(), 64);
        assert!(!r.a.is_empty());
    }

    #[test]
    fn respond_is_deterministic_for_fixed_private() {
        let salt = [1u8; 16];
        let b = [2u8; 128];
        let r1 = respond_with("a@b.com", "pw", &salt, &b, &[9u8; 32]);
        let r2 = respond_with("a@b.com", "pw", &salt, &b, &[9u8; 32]);
        assert_eq!(r1.a, r2.a);
        assert_eq!(r1.m1, r2.m1);
        assert_eq!(r1.key, r2.key);
    }

    #[test]
    fn login_is_case_insensitive_in_the_email() {
        // The server derives the verifier and H(I) from the lowercased stored
        // email, so a mixed-case login must produce the SAME proof as lowercase
        // (regression for the real-server "Invalid client proof M1" failure).
        let salt = [5u8; 16];
        let b = [7u8; 128];
        let upper = respond_with("USER@X.com", "pw", &salt, &b, &[4u8; 32]);
        let lower = respond_with("user@x.com", "pw", &salt, &b, &[4u8; 32]);
        assert_eq!(upper.a, lower.a);
        assert_eq!(upper.m1, lower.m1);
        assert_eq!(upper.key, lower.key);
    }
}
