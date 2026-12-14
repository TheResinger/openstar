//! Message frames (spec `protocol/_MACHINERY.md` section 3, `FUN_1403355e0`).
//!
//! ```text
//! u32  size     total frame length in bytes, header included (little-endian)
//! u16  id       message id
//! bits payload  the message's fields, flushed to the next byte
//! ```
//! Only registry flags 0 (every game message) is implemented; the foreign 0x1xxxx/0x3xxxx ids with flags 1 and 3
//! have different header rules and are outside the specs converted so far.

use crate::bits::{BitReader, BitWriter};
use crate::error::{DecodeError, EncodeError};
use crate::Message;

/// u32 size + u16 id.
pub const FRAME_HEADER_LEN: usize = 6;
/// Default registered maximum message size; `FUN_1403355e0` refuses to send a larger frame.
pub const MAX_FRAME_LEN: usize = 0x1FFFE;

/// Encode a message's payload (no header).
pub fn encode_payload<M: Message>(msg: &M) -> Result<Vec<u8>, EncodeError> {
    let mut w = BitWriter::new();
    msg.encode(&mut w)?;
    Ok(w.into_bytes())
}

/// Frame a payload under `opcode`.
pub fn frame_bytes(opcode: u16, payload: &[u8]) -> Result<Vec<u8>, EncodeError> {
    let len = FRAME_HEADER_LEN + payload.len();
    if len > MAX_FRAME_LEN {
        return Err(EncodeError::FrameTooLarge { len, max: MAX_FRAME_LEN });
    }
    let mut out = Vec::with_capacity(len);
    out.extend_from_slice(&(len as u32).to_le_bytes());
    out.extend_from_slice(&opcode.to_le_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

/// Encode a message as a complete frame.
pub fn encode_frame<M: Message>(msg: &M) -> Result<Vec<u8>, EncodeError> {
    frame_bytes(M::OPCODE, &encode_payload(msg)?)
}

/// Decode a payload as `M`, requiring that nothing but pad bits follows the message.
pub fn decode_payload<M: Message>(payload: &[u8]) -> Result<M, DecodeError> {
    let mut r = BitReader::new(payload);
    let m = M::decode(&mut r)?;
    r.finish()?;
    Ok(m)
}

/// A frame located in a buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameRef<'a> {
    pub opcode: u16,
    pub payload: &'a [u8],
    /// Total frame length (the size word).
    pub len: usize,
}

/// Find the first frame in `buf` (a TCP receive buffer). `Ok(None)` means more bytes are needed.
pub fn parse_frame(buf: &[u8]) -> Result<Option<FrameRef<'_>>, DecodeError> {
    if buf.len() < 4 {
        return Ok(None);
    }
    let size = u32::from_le_bytes(buf[..4].try_into().expect("4 bytes"));
    let len = size as usize;
    if !(FRAME_HEADER_LEN..=MAX_FRAME_LEN).contains(&len) {
        return Err(DecodeError::BadFrameSize { size });
    }
    if buf.len() < len {
        return Ok(None);
    }
    let opcode = u16::from_le_bytes([buf[4], buf[5]]);
    Ok(Some(FrameRef { opcode, payload: &buf[FRAME_HEADER_LEN..len], len }))
}
