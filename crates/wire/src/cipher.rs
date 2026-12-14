//! The connection cipher (spec `protocol/_CIPHER.md`).
//!
//! Key schedule, all arithmetic wrapping at 64 bits, `A = 0x718da9074f2deb91`, `M = 0xaa7f8ea9`:
//! - the **startup seed** `(((A + 0x5b88d61139619662) * M + 0x3eaa) * A + 0x64f77f4ab4e81a0)` = `0xd283f5b34a8dc685`
//!   (`FUN_14000a490`). The login connection uses it for its whole life (`FUN_140039380`, before 0x0592); a realm
//!   connection starts with it (`FUN_140037f30`, `FUN_1400461e0`) and sends 0x058F under it;
//! - the **session seed**: right after sending 0x058F the client rekeys the realm connection (`FUN_140038120`,
//!   `FUN_140046340` -> `FUN_14002a050`) from the 16 session GUID bytes in memory order ([`SessionKey`]):
//!   `h = A; for b: h = (h + b) * M; seed = (h + startup_seed) * M`. The realm token interleaved in 0x058F's wire
//!   form is not an input. The factory rejects a zero seed.
//!
//! Transform (`FUN_1400c2eb0` / `FUN_1400c2bd0` schedule and IV, `FUN_1400c2d10` encrypt, `FUN_1400c2de0`
//! decrypt): a 16-entry table and an IV come from the seed; each frame is transformed **independently** from bytes
//! 4.. (the size word stays clear): feedback restarts at the IV, the table index starts at `(len * 0xaa7f8eaa) & 15`
//! where `len` excludes the size word, each whole little-endian u64 is XORed with `table[j] ^ feedback` (feedback =
//! the ciphertext word), and the tail bytes are XORed with the bytes of the next `table[j] ^ feedback`. Table and IV
//! are read-only, so there is no state across frames or between the two directions: one [`FrameCipher`] serves both.
//!
//! Which bytes of which envelope are transformed is in [`crate::envelope`]. Capture verification is pending in the
//! spec.

use crate::generated::messages::SessionAuth;
use crate::generated::structs::Guid16;

/// Key-schedule constant `A` (`_CIPHER.md`).
pub const KEY_A: u64 = 0x718d_a907_4f2d_eb91;
/// Key-schedule multiplier `M` (`_CIPHER.md`).
pub const KEY_M: u64 = 0xaa7f_8ea9;
/// Multiplier of the transformed length that picks the first table entry (`_CIPHER.md`).
const START_MUL: u64 = 0xaa7f_8eaa;

/// The client's startup seed, computed as `FUN_14000a490` does (`_CIPHER.md` "Seed and rekey").
pub const STARTUP_SEED: u64 = KEY_A
    .wrapping_add(0x5b88_d611_3961_9662)
    .wrapping_mul(KEY_M)
    .wrapping_add(0x3eaa)
    .wrapping_mul(KEY_A)
    .wrapping_add(0x064f_77f4_ab4e_81a0);

/// The 16 session GUID bytes in client memory order (Data1 LE, Data2 LE, Data3 LE, Data4 raw), as stored at
/// `DAT_140c635f0+0x1638` from 0x03DB / 0x07A1 and hashed after 0x058F.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct SessionKey(pub [u8; 16]);

impl SessionKey {
    /// From the Guid16 the login server hands out (0x03DB `session`, 0x07A1 `session`).
    pub fn from_guid(g: &Guid16) -> Self {
        let mut b = [0u8; 16];
        b[..4].copy_from_slice(&g.data1.to_le_bytes());
        b[4..6].copy_from_slice(&g.data2.to_le_bytes());
        b[6..8].copy_from_slice(&g.data3.to_le_bytes());
        b[8..].copy_from_slice(&g.data4);
        Self(b)
    }

    /// From the client's 0x058F: `session_d0` (bytes 0..3), `session_d1_lo` (4..5), `session_d1_hi` (6..7),
    /// `session_tail` (8..15). `realm_token` is not part of the key.
    pub fn from_session_auth(m: &SessionAuth) -> Self {
        let mut b = [0u8; 16];
        b[..4].copy_from_slice(&m.session_d0.to_le_bytes());
        b[4..6].copy_from_slice(&m.session_d1_lo.to_le_bytes());
        b[6..8].copy_from_slice(&m.session_d1_hi.to_le_bytes());
        b[8..].copy_from_slice(&m.session_tail);
        Self(b)
    }

    /// The session seed `FUN_140038120` / `FUN_140046340` pass to `FUN_14002a050`.
    pub fn seed(&self) -> u64 {
        session_seed(self, STARTUP_SEED)
    }
}

/// `h = A; for b in guid: h = (h + b) * M; (h + startup) * M`.
pub fn session_seed(key: &SessionKey, startup: u64) -> u64 {
    let h = key.0.iter().fold(KEY_A, |h, &b| h.wrapping_add(b as u64).wrapping_mul(KEY_M));
    h.wrapping_add(startup).wrapping_mul(KEY_M)
}

/// The cipher factory (`FUN_14002a050`) rejects a zero seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroSeed;

impl core::fmt::Display for ZeroSeed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("cipher seed 0 is rejected by the client's factory (FUN_14002a050)")
    }
}

impl std::error::Error for ZeroSeed {}

/// One connection's cipher object (`connection+0x10`): the table and IV of one seed. Stateless between frames, so it
/// serves both directions and frames may be transformed in any order.
#[derive(Clone, PartialEq, Eq)]
pub struct FrameCipher {
    seed: u64,
    table: [u64; 16],
    iv: u64,
}

impl core::fmt::Debug for FrameCipher {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FrameCipher").field("seed", &format_args!("{:#018x}", self.seed)).finish_non_exhaustive()
    }
}

impl FrameCipher {
    /// Build the table and IV of `seed` (`FUN_1400c2eb0` / `FUN_1400c2bd0`).
    pub fn new(seed: u64) -> Result<Self, ZeroSeed> {
        if seed == 0 {
            return Err(ZeroSeed);
        }
        let (mut t, mut iv, mut table) = (KEY_A, KEY_A, [0u64; 16]);
        for e in &mut table {
            t = t.wrapping_add(seed).wrapping_mul(KEY_M);
            *e = t;
            iv = iv.wrapping_add(t).wrapping_mul(KEY_M);
        }
        Ok(Self { seed, table, iv })
    }

    /// The cipher of the login connection, and of a realm connection until it has sent 0x058F.
    pub fn startup() -> Self {
        Self::new(STARTUP_SEED).expect("the startup seed is not zero")
    }

    /// The realm connection's cipher after 0x058F.
    pub fn session(key: &SessionKey) -> Result<Self, ZeroSeed> {
        Self::new(key.seed())
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn table(&self) -> &[u64; 16] {
        &self.table
    }

    pub fn iv(&self) -> u64 {
        self.iv
    }

    /// Encrypt the transformed part of one frame (bytes 4..) in place (`FUN_1400c2d10`, slot +0x10).
    pub fn encrypt(&self, data: &mut [u8]) {
        self.transform(data, true)
    }

    /// Decrypt the transformed part of one frame (bytes 4..) in place (`FUN_1400c2de0`, slot +0x20).
    pub fn decrypt(&self, data: &mut [u8]) {
        self.transform(data, false)
    }

    fn transform(&self, data: &mut [u8], encrypting: bool) {
        let mut feedback = self.iv;
        let mut j = ((data.len() as u64).wrapping_mul(START_MUL) & 15) as usize;
        let mut words = data.chunks_exact_mut(8);
        for w in &mut words {
            let x = u64::from_le_bytes((&*w).try_into().expect("8 bytes"));
            let y = x ^ self.table[j] ^ feedback;
            feedback = if encrypting { y } else { x };
            w.copy_from_slice(&y.to_le_bytes());
            j = (j + 1) & 15;
        }
        let ks = (self.table[j] ^ feedback).to_le_bytes();
        for (b, k) in words.into_remainder().iter_mut().zip(ks) {
            *b ^= k;
        }
    }
}

/// Encrypt a complete frame in place: bytes 4.. (the size word stays clear).
pub fn seal_frame(cipher: &FrameCipher, frame: &mut [u8]) {
    if frame.len() > 4 {
        cipher.encrypt(&mut frame[4..]);
    }
}

/// Decrypt a complete frame in place: bytes 4..
pub fn open_frame(cipher: &FrameCipher, frame: &mut [u8]) {
    if frame.len() > 4 {
        cipher.decrypt(&mut frame[4..]);
    }
}
