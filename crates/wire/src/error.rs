//! Codec errors. Decoding never panics on hostile input; every failure is one of these.

use core::fmt;

/// Why a decode failed. `bit` is the stream position (in bits from the payload start) where it failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// The stream ended: `needed` more bits were required at `bit`.
    UnexpectedEnd { bit: usize, needed: usize },
    /// A count field promises more elements than the remaining bits could hold.
    CountTooLarge { field: &'static str, count: u64, bit: usize },
    /// An embedded frame (envelope payload, or a top-level frame) has an impossible size word.
    BadFrameSize { size: u32 },
    /// After the message, whole bytes were left over (a payload is flushed to a byte, so at most 7 pad bits).
    TrailingData { bits: usize },
    /// No generated message has this opcode.
    UnknownOpcode(u16),
    /// A tagged union's tag names no variant (EntityCommand types 30 and 31: the client's codec rejects them too).
    BadTag { field: &'static str, value: u64, bit: usize },
}

/// Why an encode failed: a value does not fit the width the client reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncodeError {
    /// `value` does not fit in `bits` bits.
    ValueOutOfRange { field: &'static str, value: i128, bits: u32 },
    /// A list is longer than its count field can express.
    CountOutOfRange { field: &'static str, len: usize, bits: u32 },
    /// Two lists sharing one count field have different lengths.
    CountMismatch { field: &'static str, a: usize, b: usize },
    /// A wide string is longer than the 15-bit length allows (0x7FFF units), or a fixed string than 0xFFFF.
    StringTooLong { field: &'static str, len: usize },
    /// An embedded frame is malformed (shorter than 6 bytes or its size word disagrees with its length).
    BadInnerFrame { field: &'static str, len: usize, size: u32 },
    /// The encoded frame exceeds the client's maximum message size.
    FrameTooLarge { len: usize, max: usize },
    /// A field the client's handler requires to be nonzero is zero (0x0262 kind 20's identity fields).
    RequiredNonzero { field: &'static str },
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEnd { bit, needed } => write!(f, "stream ended at bit {bit}, {needed} more bits needed"),
            Self::CountTooLarge { field, count, bit } => {
                write!(f, "count {count} for `{field}` at bit {bit} exceeds the remaining stream")
            }
            Self::BadFrameSize { size } => write!(f, "embedded frame size word {size} is invalid"),
            Self::TrailingData { bits } => write!(f, "{bits} bits left after the message"),
            Self::UnknownOpcode(op) => write!(f, "unknown opcode 0x{op:04X}"),
            Self::BadTag { field, value, bit } => write!(f, "`{field}`: tag {value} at bit {bit} names no variant"),
        }
    }
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ValueOutOfRange { field, value, bits } => write!(f, "`{field}` = {value} does not fit {bits} bits"),
            Self::CountOutOfRange { field, len, bits } => write!(f, "`{field}` has {len} entries, count is {bits} bits"),
            Self::CountMismatch { field, a, b } => write!(f, "lists sharing count `{field}` differ: {a} vs {b}"),
            Self::StringTooLong { field, len } => write!(f, "string `{field}` has {len} units, too long"),
            Self::RequiredNonzero { field } => write!(f, "`{field}` must be nonzero"),
            Self::BadInnerFrame { field, len, size } => {
                write!(f, "inner frame `{field}`: {len} bytes but size word {size}")
            }
            Self::FrameTooLarge { len, max } => write!(f, "frame of {len} bytes exceeds the maximum {max}"),
        }
    }
}

impl std::error::Error for DecodeError {}
impl std::error::Error for EncodeError {}

/// Why sealing or opening a complete on-wire sequence failed (see [`crate::envelope`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireError {
    Encode(EncodeError),
    Decode(DecodeError),
    /// The router does not accept this message in this direction and connection state.
    NotLegal { opcode: u16, direction: crate::Direction, state: crate::route::ConnState },
    /// `inner` does not travel in `carrier` (0 = a bare frame), by the router's carriers.
    WrongCarrier { carrier: u16, inner: u16 },
    /// An envelope id where an application message was expected (sealing an envelope, or an envelope inside the
    /// wrong envelope), or a C2S outer frame that is not 0x0244.
    UnexpectedEnvelope { opcode: u16 },
    /// A world message under a 0x038C selector the client never writes, or not the one its sender writes.
    WrongSelector { opcode: u16, selector: u8 },
}

impl From<EncodeError> for WireError {
    fn from(e: EncodeError) -> Self {
        Self::Encode(e)
    }
}

impl From<DecodeError> for WireError {
    fn from(e: DecodeError) -> Self {
        Self::Decode(e)
    }
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encode(e) => write!(f, "encode: {e}"),
            Self::Decode(e) => write!(f, "decode: {e}"),
            Self::NotLegal { opcode, direction, state } => {
                write!(f, "0x{opcode:04X} is not legal {direction:?} in state {state:?}")
            }
            Self::WrongCarrier { carrier: 0, inner } => write!(f, "0x{inner:04X} does not travel as a bare frame"),
            Self::WrongCarrier { carrier, inner } => write!(f, "0x{carrier:04X} does not carry 0x{inner:04X}"),
            Self::WrongSelector { opcode, selector } => {
                write!(f, "0x{opcode:04X} does not travel under 0x038C selector {selector}")
            }
            Self::UnexpectedEnvelope { opcode } => write!(f, "unexpected envelope 0x{opcode:04X}"),
        }
    }
}

impl std::error::Error for WireError {}
