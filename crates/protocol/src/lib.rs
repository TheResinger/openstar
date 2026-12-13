//! Openstar wire protocol — WildStar game TCP framing and opcodes.
//!
//! Confirmed against the shipped client (REA/Ghidra) **and** a working server
//! emulator (`bezgelor`, the kirmm.in WildStar server, GPL Elixir source). The
//! two agree, so the framing below is the real wire format, not a placeholder.
//!
//! ## Transport
//!
//! The game connection is raw TCP with `TCP_NODELAY` (client class
//! `CNetworkDriverIOCompletion`). The socket layer ships opaque bytes; framing
//! is applied by the message layer.
//!
//! ## Frame
//!
//! ```text
//! ┌───────────────┬─────────────────┬──────────────────────────┐
//! │ size: u32 (LE)│ opcode: u16 (LE)│ payload (size - 6 bytes)  │
//! └───────────────┴─────────────────┴──────────────────────────┘
//! ```
//!
//! `size` counts the **whole frame including the 6-byte header**:
//! `size = 6 + payload_len`, so `payload_len = size - 6`. (The client reads the
//! 4-byte size, then reads `size - 4` more bytes = opcode + payload.)
//!
//! ## Handshake direction
//!
//! On TCP connect the **server sends [`OpCode::ServerHello`] first** (a
//! bit-packed payload); the client then replies with its hello
//! ([`OpCode::ClientHelloAuth`] on the realm server,
//! [`OpCode::ClientHelloRealm`] on the world server). Ping/Pong travel bare.

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::io::{self, Read, Write};

pub mod bits;
pub mod crypt;
pub mod messages;
pub mod rc4;
pub mod srp6;
pub mod world;

pub use bits::{BitReader, BitWriter};
pub use crypt::{key_from_auth_build, key_from_ticket, PacketCrypt};
pub use messages::{
    game_token_from_guid, parse_character_list, unwrap_encrypted, wrap_encrypted, CharacterSummary,
    ClientHelloAuth, ClientHelloRealm, ItemVisual, ServerChangeWorld, ServerHello as ServerHelloMsg,
    ServerRealmInfo,
};
pub use rc4::Rc4;
pub use srp6::{respond as srp6_respond, Srp6Response};
pub use world::{
    ClientChat, ClientEntityCommand, EntityCommand, ServerChat, ServerEntityCommand,
    ServerInstanceSettings, ServerMovementControl, ServerPlayerChanged,
};

/// Bytes of fixed header: `size` (4) + `opcode` (2).
pub const HEADER_LEN: usize = 6;

/// Generous guard against a bogus size field.
pub const MAX_FRAME_LEN: usize = 8 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    #[error("io error: {0}")]
    Io(#[from] io::Error),
    #[error("invalid frame size: {0} (must be {HEADER_LEN}..={MAX_FRAME_LEN})")]
    BadSize(usize),
    #[error("connection closed by peer")]
    Closed,
}

pub type Result<T> = std::result::Result<T, ProtocolError>;

/// Opcodes used during connection/login. Values are the real WildStar opcodes,
/// taken from the NexusForever `GameMessageOpcode` table that the `bezgelor`
/// emulator is generated from (`apps/bezgelor_protocol/.../opcode/table.ex`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum OpCode {
    /// Network-layer ping (bare frame, 1-byte sequence payload).
    Ping = 0x0000,
    /// Pong reply (bare, echoes the ping's sequence byte).
    Pong = 0x0001,
    /// S→C: first frame the server sends on connect (bit-packed greeting).
    ServerHello = 0x0003,
    /// S→C: the player has fully spawned; dismisses the loading screen.
    ServerPlayerEnteredWorld = 0x0061,
    /// S→C: begin world entry for the selected character.
    ServerChangeWorld = 0x00AD,
    /// C→S: the client finished loading the world it was sent (zero-byte ack).
    ClientEnteredWorld = 0x00F2,
    /// S→C: instance difficulty/flags and the movement send interval.
    ServerInstanceSettings = 0x00F1,
    /// S→C: the account's character list.
    ServerCharacterList = 0x0117,
    /// S→C: character selection was refused.
    ServerCharacterSelectFail = 0x0162,
    /// S→C: "this unit is you" (the player's entity guid).
    ServerPlayerChanged = 0x019B,
    /// S→C: a chat line (or command) was accepted.
    ServerChatAccept = 0x01C2,
    /// C→S: a chat line typed by the player.
    ClientChat = 0x01C3,
    /// S→C: a chat line shown to the player.
    ServerChat = 0x01C8,
    /// S→C: the player's own entity (and other units).
    ServerEntityCreate = 0x0262,
    /// S→C: encrypted auth/realm packet wrapper.
    ServerAuthEncrypted = 0x0076,
    /// C→S: encrypted client packet wrapper.
    ClientEncrypted = 0x0244,
    /// S→C: realm connection details (address, port, session key).
    ServerRealmInfo = 0x03DB,
    /// S→C: encrypted world packet wrapper.
    ServerRealmEncrypted = 0x03DC,
    /// C→S: client hello to the **world** server.
    ClientHelloRealm = 0x058F,
    /// S→C: auth accepted (realm + auth share this opcode).
    ServerAuthAccepted = 0x0591,
    /// C→S: client hello to the **realm** server (what the login flow sends).
    ClientHelloAuth = 0x0592,
    /// C→S: realm info request.
    ClientRealmInfoRequest = 0x059C,
    /// S→C: realm info response.
    ServerRealmInfoResponse = 0x059D,
    /// C→S: acknowledges a `ServerMovementControl` with its ticket
    /// ("Server0635" in NexusForever; sent by the client).
    ClientMovementControlAck = 0x0635,
    /// S→C: which unit the player controls.
    ServerMovementControl = 0x0636,
    /// C→S: the player's movement (entity commands).
    ClientEntityCommand = 0x0637,
    /// S→C: entity commands for a unit (movement of others, corrections).
    ServerEntityCommand = 0x0638,
    /// S→C: auth denied.
    ServerAuthDenied = 0x063D,
    /// S→C: realm login notices shown at character select.
    ServerRealmMessages = 0x0763,
    /// C→S: select a character to enter the world with.
    ClientCharacterSelect = 0x07DD,
    /// C→S: request the account's character list.
    ClientCharacterList = 0x07E0,
}

impl OpCode {
    pub fn from_u16(v: u16) -> Option<Self> {
        use OpCode::*;
        Some(match v {
            0x0000 => Ping,
            0x0001 => Pong,
            0x0003 => ServerHello,
            0x0061 => ServerPlayerEnteredWorld,
            0x00AD => ServerChangeWorld,
            0x00F1 => ServerInstanceSettings,
            0x00F2 => ClientEnteredWorld,
            0x0117 => ServerCharacterList,
            0x0162 => ServerCharacterSelectFail,
            0x019B => ServerPlayerChanged,
            0x01C2 => ServerChatAccept,
            0x01C3 => ClientChat,
            0x01C8 => ServerChat,
            0x0262 => ServerEntityCreate,
            0x0076 => ServerAuthEncrypted,
            0x0244 => ClientEncrypted,
            0x03DB => ServerRealmInfo,
            0x03DC => ServerRealmEncrypted,
            0x058F => ClientHelloRealm,
            0x0591 => ServerAuthAccepted,
            0x0592 => ClientHelloAuth,
            0x059C => ClientRealmInfoRequest,
            0x059D => ServerRealmInfoResponse,
            0x0635 => ClientMovementControlAck,
            0x0636 => ServerMovementControl,
            0x0637 => ClientEntityCommand,
            0x0638 => ServerEntityCommand,
            0x063D => ServerAuthDenied,
            0x0763 => ServerRealmMessages,
            0x07DD => ClientCharacterSelect,
            0x07E0 => ClientCharacterList,
            _ => return None,
        })
    }
}

/// One framed message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub opcode: u16,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn new(opcode: OpCode, payload: Vec<u8>) -> Self {
        Frame { opcode: opcode as u16, payload }
    }

    pub fn raw(opcode: u16, payload: Vec<u8>) -> Self {
        Frame { opcode, payload }
    }

    pub fn opcode(&self) -> Option<OpCode> {
        OpCode::from_u16(self.opcode)
    }

    /// `size` field value for this frame (header + payload).
    pub fn size_field(&self) -> usize {
        HEADER_LEN + self.payload.len()
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(self.size_field());
        self.write(&mut buf).expect("writing to Vec cannot fail");
        buf
    }

    pub fn write<W: Write>(&self, w: &mut W) -> Result<()> {
        let size = self.size_field();
        if size > MAX_FRAME_LEN {
            return Err(ProtocolError::BadSize(size));
        }
        w.write_u32::<LittleEndian>(size as u32)?;
        w.write_u16::<LittleEndian>(self.opcode)?;
        w.write_all(&self.payload)?;
        Ok(())
    }

    /// Read exactly one frame, blocking until complete.
    pub fn read<R: Read>(r: &mut R) -> Result<Frame> {
        let size = match r.read_u32::<LittleEndian>() {
            Ok(v) => v as usize,
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                return Err(ProtocolError::Closed)
            }
            Err(e) => return Err(e.into()),
        };
        if size < HEADER_LEN || size > MAX_FRAME_LEN {
            return Err(ProtocolError::BadSize(size));
        }
        let opcode = r.read_u16::<LittleEndian>()?;
        let mut payload = vec![0u8; size - HEADER_LEN];
        r.read_exact(&mut payload)?;
        Ok(Frame { opcode, payload })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_roundtrips_and_size_includes_header() {
        let f = Frame::new(OpCode::ClientHelloAuth, vec![1, 2, 3, 4]);
        let bytes = f.to_bytes();
        // size = 6 (header) + 4 (payload) = 10
        assert_eq!(&bytes[0..4], &10u32.to_le_bytes());
        assert_eq!(&bytes[4..6], &0x0592u16.to_le_bytes());

        let mut cursor = io::Cursor::new(bytes);
        let decoded = Frame::read(&mut cursor).unwrap();
        assert_eq!(decoded, f);
        assert_eq!(decoded.opcode(), Some(OpCode::ClientHelloAuth));
    }

    #[test]
    fn empty_payload_is_size_six() {
        let f = Frame::new(OpCode::Ping, vec![]);
        assert_eq!(f.size_field(), 6);
        assert_eq!(&f.to_bytes()[0..4], &6u32.to_le_bytes());
    }

    #[test]
    fn short_read_reports_closed() {
        let mut empty = io::Cursor::new(Vec::<u8>::new());
        assert!(matches!(Frame::read(&mut empty), Err(ProtocolError::Closed)));
    }

    #[test]
    fn bad_size_rejected() {
        // size field = 3 (< header)
        let bytes = 3u32.to_le_bytes();
        let mut cursor = io::Cursor::new(bytes.to_vec());
        assert!(matches!(Frame::read(&mut cursor), Err(ProtocolError::BadSize(3))));
    }
}
