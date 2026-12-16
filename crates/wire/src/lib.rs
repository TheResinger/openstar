//! Wire codec generated from the client-derived protocol schema.
//!
//! - [`bits`]: the client's LSB-first bit stream and its string encodings (spec `protocol/_MACHINERY.md` section 2).
//! - [`frame`]: u32 size + u16 id + payload frames (section 3).
//! - [`envelope`]: the embedded frames carried by 0x0244, 0x025C, 0x038C, 0x0076 and 0x03DC, and the complete
//!   on-wire sequences per connection state (`seal_c2s` / `open_c2s` / `seal_s2c` / `open_s2c`).
//! - [`cipher`]: the connection cipher, its startup seed and the session rekey (`protocol/_CIPHER.md`).
//! - [`generated`]: one struct per message and nested structure, generated from the protocol
//!   specs in `spec/protocol/` (the imported set by a generator not in this repository; the `ext_*` modules and
//!   the message lists by `tools/gen_wire.py`); [`route`] holds the router types.
//!
//! Everything here is derived from the client binary through the specs in `spec/`.

pub mod bits;
pub mod cipher;
pub mod envelope;
pub mod error;
pub mod frame;
pub mod half;
#[rustfmt::skip]
pub mod generated;
pub mod route;
pub mod wstring;

#[cfg(test)]
mod testutil;
#[cfg(test)]
mod tests;

pub use bits::{BitReader, BitWriter};
pub use cipher::{FrameCipher, SessionKey};
pub use envelope::{open_c2s, open_s2c, seal_c2s, seal_s2c, seal_s2c_bare, C2sPath, InnerFrame, Opened, S2cPath};
pub use error::{DecodeError, EncodeError, WireError};
pub use generated::any::AnyMessage;
pub use generated::ext_messages::*;
pub use generated::ext_structs::*;
pub use generated::messages::*;
pub use generated::structs::*;
pub use half::F16;
pub use wstring::{FixedWString, WString};

/// The client build the specs describe; ServerHello.build must equal it (`FUN_140037b70`).
pub const CLIENT_BUILD: u32 = 0x3EAA;
/// The client's message-table hash; ServerHello.message_table_hash must equal it (`FUN_140037b70`).
pub const MESSAGE_TABLE_HASH: u32 = 0x0979_98A0;

/// Which side sends a message. The client's registry gives a reader for S2C and a writer for C2S; the transport base
/// ids 0-2 (`_TRANSPORT-PING.md`) go both ways.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    C2s,
    S2c,
    Both,
}

impl Direction {
    /// Whether a message of this direction may travel `way` (C2s or S2c).
    pub fn allows(self, way: Direction) -> bool {
        self == way || self == Direction::Both
    }
}

/// The smallest of `xs` (0 for none); a `const fn` for generated `MIN_BITS` of unions.
pub const fn min_of(xs: &[usize]) -> usize {
    if xs.is_empty() {
        return 0;
    }
    let mut m = xs[0];
    let mut i = 1;
    while i < xs.len() {
        if xs[i] < m {
            m = xs[i];
        }
        i += 1;
    }
    m
}

/// A value with a wire codec: a message or a nested structure.
pub trait Wire: Sized {
    /// Fewest bits any encoding of this type takes; bounds counts on decode.
    const MIN_BITS: usize;
    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError>;
    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError>;
}

/// A top-level message.
pub trait Message: Wire {
    const OPCODE: u16;
    const NAME: &'static str;
    const DIRECTION: Direction;
}
