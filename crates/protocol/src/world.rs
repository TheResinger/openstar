//! In-world message bodies: movement (entity commands), movement control and
//! chat. These go inside the `ClientEncrypted` / `ServerRealmEncrypted`
//! envelope ([`crate::wrap_encrypted`]).
//!
//! Layouts are taken from the emulator (bezgelor
//! `packets/world/client_entity_command.ex`, `server_entity_command.ex`,
//! `server_movement_control.ex`, `chat/client_chat.ex`, `chat/server_chat.ex`),
//! which mirrors NexusForever and checks the entity-command widths against the
//! client's own unpack function for 0x0637. **Not yet checked against a capture
//! of the real client.**

use crate::bits::{BitError, BitReader, BitWriter};

/// Entity command ids (5 bits on the wire), NexusForever `EntityCommand`.
pub mod command_id {
    pub const SET_TIME: u8 = 0;
    pub const SET_PLATFORM: u8 = 1;
    pub const SET_POSITION: u8 = 2;
    pub const SET_POSITION_KEYS: u8 = 3;
    pub const SET_POSITION_PATH: u8 = 4;
    pub const SET_POSITION_SPLINE: u8 = 5;
    pub const SET_POSITION_MULTI_SPLINE: u8 = 6;
    pub const SET_POSITION_PROJECTILE: u8 = 7;
    pub const SET_VELOCITY: u8 = 8;
    pub const SET_VELOCITY_KEYS: u8 = 9;
    pub const SET_VELOCITY_DEFAULTS: u8 = 10;
    pub const SET_MOVE: u8 = 11;
    pub const SET_MOVE_KEYS: u8 = 12;
    pub const SET_MOVE_DEFAULTS: u8 = 13;
    pub const SET_ROTATION: u8 = 14;
    pub const SET_ROTATION_KEYS: u8 = 15;
    pub const SET_ROTATION_SPLINE: u8 = 16;
    pub const SET_ROTATION_MULTI_SPLINE: u8 = 17;
    pub const SET_ROTATION_FACE_UNIT: u8 = 18;
    pub const SET_ROTATION_FACE_POSITION: u8 = 19;
    pub const SET_ROTATION_SPIN: u8 = 20;
    pub const SET_ROTATION_DEFAULTS: u8 = 21;
    pub const SET_SCALE: u8 = 22;
    pub const SET_SCALE_KEYS: u8 = 23;
    pub const SET_STATE: u8 = 24;
    pub const SET_STATE_KEYS: u8 = 25;
    pub const SET_STATE_DEFAULT: u8 = 26;
    pub const SET_MODE: u8 = 27;
    pub const SET_MODE_KEYS: u8 = 28;
    pub const SET_MODE_DEFAULT: u8 = 29;
}

/// One entity command. Only the commands Openstar sends or reads are modelled;
/// the others are skipped by their width when decoding ([`EntityCommand::Other`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EntityCommand {
    /// Unit the entity stands on (0 = none); later positions are relative to it.
    SetPlatform { unit_id: u32 },
    /// World position.
    SetPosition { position: [f32; 3], blend: bool },
    /// Rotation `(yaw, pitch, roll)` in radians. **PROVISIONAL** component order:
    /// `ServerChangeWorld` sends yaw then pitch, and the emulator stores this
    /// vector as the entity's rotation unchanged.
    SetRotation { rotation: [f32; 3], blend: bool },
    /// A command we skip; the id is kept for logging.
    Other(u8),
}

impl EntityCommand {
    fn write(&self, w: &mut BitWriter) {
        use command_id::*;
        match *self {
            EntityCommand::SetPlatform { unit_id } => {
                w.write_bits(SET_PLATFORM as u64, 5);
                w.write_bits(unit_id as u64, 32);
            }
            EntityCommand::SetPosition { position, blend } => {
                w.write_bits(SET_POSITION as u64, 5);
                write_vec3(w, position);
                w.write_bits(blend as u64, 1);
            }
            EntityCommand::SetRotation { rotation, blend } => {
                w.write_bits(SET_ROTATION as u64, 5);
                write_vec3(w, rotation);
                w.write_bits(blend as u64, 1);
            }
            EntityCommand::Other(id) => {
                // Not encodable: we don't know its model. Callers never build one.
                debug_assert!(false, "cannot encode entity command {id}");
            }
        }
    }

    /// Read one command (id + model). Commands we don't model are skipped by
    /// their width (bezgelor `ClientEntityCommand.read_model`).
    fn read(r: &mut BitReader<'_>) -> Result<Self, BitError> {
        use command_id::*;
        let id = r.read_bits(5)? as u8;
        Ok(match id {
            SET_PLATFORM => EntityCommand::SetPlatform { unit_id: r.read_u32()? },
            SET_POSITION => {
                let position = read_vec3(r)?;
                EntityCommand::SetPosition { position, blend: r.read_bits(1)? == 1 }
            }
            SET_ROTATION => {
                let rotation = read_vec3(r)?;
                EntityCommand::SetRotation { rotation, blend: r.read_bits(1)? == 1 }
            }
            SET_TIME | SET_STATE | SET_MODE => skip(r, id, 32)?,
            SET_VELOCITY | SET_MOVE => skip(r, id, 48 + 1)?,
            SET_SCALE => skip(r, id, 16 + 1)?,
            SET_VELOCITY_DEFAULTS | SET_MOVE_DEFAULTS | SET_ROTATION_DEFAULTS
            | SET_STATE_DEFAULT | SET_MODE_DEFAULT => skip(r, id, 1)?,
            SET_ROTATION_FACE_UNIT => skip(r, id, 32 + 1)?,
            SET_ROTATION_FACE_POSITION => skip(r, id, 96 + 1)?,
            // Keyframes: count(10), then per key time(32) + value, then type(2), offset(32), blend(1).
            SET_POSITION_KEYS | SET_ROTATION_KEYS => skip_list(r, id, 10, 32 + 96, 2 + 32 + 1)?,
            SET_VELOCITY_KEYS | SET_MOVE_KEYS => skip_list(r, id, 10, 32 + 48, 2 + 32 + 1)?,
            SET_STATE_KEYS | SET_MODE_KEYS => skip_list(r, id, 8, 64, 32)?,
            SET_SCALE_KEYS => skip_list(r, id, 8, 48, 2 + 32 + 1)?,
            SET_POSITION_PATH => skip_list(r, id, 10, 96, 16 + 2 + 4 + 32 + 1)?,
            SET_POSITION_SPLINE => skip(r, id, 32 + 32 + 32 + 48 + 4 + 32 + 3)?,
            SET_POSITION_MULTI_SPLINE => {
                skip_list(r, id, 10, 32, 16 + 32 + 64 + 48 + 4 + 32 + 32 + 2)?
            }
            SET_POSITION_PROJECTILE => skip(r, id, 192 + 32 + 32 + 32 + 1)?,
            SET_ROTATION_SPLINE => skip(r, id, 32 + 16 + 32 + 4 + 32 + 2)?,
            SET_ROTATION_MULTI_SPLINE => skip_list(r, id, 10, 32, 16 + 32 + 64 + 4 + 32 + 32 + 1)?,
            SET_ROTATION_SPIN => skip(r, id, 96 + 32 + 16 + 32 + 1)?,
            // 30 and 31 don't exist in the client's reader.
            _ => return Err(BitError::Invalid("unknown entity command")),
        })
    }
}

fn write_vec3(w: &mut BitWriter, v: [f32; 3]) {
    for c in v {
        w.write_bits(c.to_bits() as u64, 32);
    }
}

fn read_vec3(r: &mut BitReader<'_>) -> Result<[f32; 3], BitError> {
    Ok([r.read_f32()?, r.read_f32()?, r.read_f32()?])
}

fn skip_bits(r: &mut BitReader<'_>, mut bits: u64) -> Result<(), BitError> {
    while bits > 0 {
        let n = bits.min(64) as u32;
        r.read_bits(n)?;
        bits -= n as u64;
    }
    Ok(())
}

fn skip(r: &mut BitReader<'_>, id: u8, bits: u64) -> Result<EntityCommand, BitError> {
    skip_bits(r, bits)?;
    Ok(EntityCommand::Other(id))
}

fn skip_list(
    r: &mut BitReader<'_>,
    id: u8,
    count_bits: u32,
    element_bits: u64,
    tail_bits: u64,
) -> Result<EntityCommand, BitError> {
    let count = r.read_bits(count_bits)?;
    skip_bits(r, count * element_bits + tail_bits)?;
    Ok(EntityCommand::Other(id))
}

/// `ClientEntityCommand` (0x0637): the client's movement of the unit it
/// controls. `time` (u32) and the command count (u32), then the commands bit
/// packed back to back (NexusForever `ClientEntityCommand.Read`).
#[derive(Debug, Clone, PartialEq)]
pub struct ClientEntityCommand {
    /// Client clock in milliseconds. **PROVISIONAL**: the emulator only relays
    /// it to other players; the real client's time base is not traced.
    pub time: u32,
    pub commands: Vec<EntityCommand>,
}

impl ClientEntityCommand {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.write_u32(self.time);
        w.write_u32(self.commands.len() as u32);
        for c in &self.commands {
            c.write(&mut w);
        }
        w.into_bytes()
    }

    pub fn decode(payload: &[u8]) -> Result<Self, BitError> {
        let mut r = BitReader::new(payload);
        let time = r.read_u32()?;
        let count = r.read_u32()?;
        if count > 64 {
            return Err(BitError::Invalid("entity command count"));
        }
        let mut commands = Vec::with_capacity(count as usize);
        for _ in 0..count {
            commands.push(EntityCommand::read(&mut r)?);
        }
        Ok(ClientEntityCommand { time, commands })
    }
}

/// `ServerEntityCommand` (0x0638): commands for a unit, from the server (other
/// players' relayed movement, creatures, and corrections of our own unit).
/// guid u32, time u32, time-reset bit, server-controlled bit, count (5 bits),
/// then the commands in the same encoding as [`ClientEntityCommand`].
#[derive(Debug, Clone, PartialEq)]
pub struct ServerEntityCommand {
    pub guid: u32,
    pub time: u32,
    pub time_reset: bool,
    pub server_controlled: bool,
    /// The commands decoded before the first one we could not read.
    pub commands: Vec<EntityCommand>,
    /// Whether every command was decoded.
    pub complete: bool,
}

impl ServerEntityCommand {
    pub fn decode(payload: &[u8]) -> Result<Self, BitError> {
        let mut r = BitReader::new(payload);
        let guid = r.read_u32()?;
        let time = r.read_u32()?;
        let time_reset = r.read_bits(1)? == 1;
        let server_controlled = r.read_bits(1)? == 1;
        let count = r.read_bits(5)?;
        let mut commands = Vec::with_capacity(count as usize);
        let mut complete = true;
        for _ in 0..count {
            match EntityCommand::read(&mut r) {
                Ok(c) => commands.push(c),
                Err(_) => {
                    complete = false;
                    break;
                }
            }
        }
        Ok(ServerEntityCommand { guid, time, time_reset, server_controlled, commands, complete })
    }

    /// The last `SetPosition` in the packet.
    pub fn position(&self) -> Option<[f32; 3]> {
        self.commands.iter().rev().find_map(|c| match c {
            EntityCommand::SetPosition { position, .. } => Some(*position),
            _ => None,
        })
    }

    /// For tests and tools.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.write_u32(self.guid);
        w.write_u32(self.time);
        w.write_bits(self.time_reset as u64, 1);
        w.write_bits(self.server_controlled as u64, 1);
        w.write_bits(self.commands.len() as u64, 5);
        for c in &self.commands {
            c.write(&mut w);
        }
        w.into_bytes()
    }
}

/// `ServerMovementControl` (0x0636): which unit the player controls. Sent at
/// world entry and around server-driven moves (teleports, corrections: unit 0
/// takes control away, then the unit gives it back). ticket u32, immediate bit,
/// unit id u32 (bezgelor `server_movement_control.ex`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerMovementControl {
    pub ticket: u32,
    pub immediate: bool,
    pub unit_id: u32,
}

impl ServerMovementControl {
    pub fn decode(payload: &[u8]) -> Result<Self, BitError> {
        let mut r = BitReader::new(payload);
        Ok(ServerMovementControl {
            ticket: r.read_u32()?,
            immediate: r.read_bits(1)? == 1,
            unit_id: r.read_u32()?,
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.write_u32(self.ticket);
        w.write_bits(self.immediate as u64, 1);
        w.write_u32(self.unit_id);
        w.into_bytes()
    }
}

/// The client's acknowledgement of a [`ServerMovementControl`] (opcode 0x0635,
/// "Server0635" in NexusForever): the message's ticket as a u32. The client
/// sends it before taking control (WildStar64.exe 0x14057a630, per bezgelor
/// `movement_control_ack_handler.ex`); the emulator ignores our movement after
/// a correction until it arrives.
pub fn movement_control_ack(ticket: u32) -> Vec<u8> {
    ticket.to_le_bytes().to_vec()
}

/// `ServerPlayerChanged` (0x019B): "this unit is you". guid u32, unknown u32.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerPlayerChanged {
    pub guid: u32,
    pub unknown1: u32,
}

impl ServerPlayerChanged {
    pub fn decode(payload: &[u8]) -> Result<Self, BitError> {
        let mut r = BitReader::new(payload);
        Ok(ServerPlayerChanged { guid: r.read_u32()?, unknown1: r.read_u32()? })
    }
}

/// `ServerInstanceSettings` (0x00F1). The loading screen waits for it
/// (`WORLD_LOADING.md`). difficulty (2 bits), prime level u32, flags (8 bits),
/// and how often the client should send its movement, in ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerInstanceSettings {
    pub difficulty: u8,
    pub prime_level: u32,
    pub flags: u8,
    pub client_entity_send_update_interval: u32,
}

impl ServerInstanceSettings {
    pub fn decode(payload: &[u8]) -> Result<Self, BitError> {
        let mut r = BitReader::new(payload);
        Ok(ServerInstanceSettings {
            difficulty: r.read_bits(2)? as u8,
            prime_level: r.read_u32()?,
            flags: r.read_bits(8)? as u8,
            client_entity_send_update_interval: r.read_u32()?,
        })
    }
}

/// Chat channel types (NexusForever `ChatChannelType`), the ones we use.
pub mod chat_channel {
    pub const SYSTEM: u16 = 2;
    pub const SAY: u16 = 4;
}

/// `ClientChat` (0x01C3): a line the player typed. channel type (14 bits),
/// chat id u64 (0 for local channels), message (wide string), format count
/// (5 bits, we send none), then a u16 message id the server echoes back.
/// The emulator treats a line starting with `!` as a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientChat {
    pub channel_type: u16,
    pub chat_id: u64,
    pub message: String,
    pub chat_message_id: u16,
}

impl ClientChat {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.write_bits(self.channel_type as u64, 14);
        w.write_u64(self.chat_id);
        w.write_wide_string(&self.message);
        w.write_bits(0, 5); // no item/quest link formats
        w.write_u16(self.chat_message_id);
        w.into_bytes()
    }
}

/// `ServerChat` (0x01C8): a chat line shown to the player. Decoded up to the
/// text; the trailing formats and unit fields are not needed here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerChat {
    pub channel_type: u16,
    pub chat_id: u64,
    pub gm: bool,
    pub from_name: String,
    pub text: String,
}

impl ServerChat {
    pub fn decode(payload: &[u8]) -> Result<Self, BitError> {
        let mut r = BitReader::new(payload);
        let channel_type = r.read_bits(14)? as u16;
        let chat_id = r.read_u64()?;
        let gm = r.read_bits(1)? == 1;
        let _self = r.read_bits(1)?;
        let _auto_response = r.read_bits(1)?;
        let _from_realm_id = r.read_bits(14)?;
        let _from_id = r.read_u64()?;
        let from_name = r.read_wide_string()?;
        let _from_realm = r.read_wide_string()?;
        let _presence = r.read_bits(3)?;
        let text = r.read_wide_string()?;
        Ok(ServerChat { channel_type, chat_id, gm, from_name, text })
    }

    /// The emulator's encoding of a System line with no formats, for tests.
    pub fn encode_system(text: &str) -> Vec<u8> {
        let mut w = BitWriter::new();
        w.write_bits(chat_channel::SYSTEM as u64, 14);
        w.write_u64(0);
        w.write_bits(0, 3); // gm, self, auto_response
        w.write_bits(0, 14);
        w.write_u64(0);
        w.write_wide_string("");
        w.write_wide_string("");
        w.write_bits(0, 3);
        w.write_wide_string(text);
        w.write_bits(0, 5);
        w.write_bits(0, 1);
        w.write_u16(0);
        w.write_u32(0);
        w.write_bits(0, 8);
        w.into_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_entity_command_roundtrips() {
        let p = ClientEntityCommand {
            time: 1234,
            commands: vec![
                EntityCommand::SetPosition { position: [1.5, -2.0, 300.25], blend: false },
                EntityCommand::SetRotation { rotation: [0.5, 0.0, 0.0], blend: true },
            ],
        };
        let bytes = p.encode();
        // u32 + u32 + 2 * (5 + 96 + 1) bits = 64 + 204 = 268 bits -> 34 bytes.
        assert_eq!(bytes.len(), 34);
        assert_eq!(&bytes[0..4], &1234u32.to_le_bytes());
        assert_eq!(&bytes[4..8], &2u32.to_le_bytes());
        // First command id (2) sits in the low 5 bits of byte 8.
        assert_eq!(bytes[8] & 0x1f, command_id::SET_POSITION);
        assert_eq!(ClientEntityCommand::decode(&bytes).unwrap(), p);
    }

    #[test]
    fn server_entity_command_reads_correction() {
        // What the emulator's correction sends (Teleport.correction): position
        // then rotation for our unit, server controlled.
        let s = ServerEntityCommand {
            guid: 0x2000_0042,
            time: 99,
            time_reset: false,
            server_controlled: true,
            commands: vec![
                EntityCommand::SetPosition { position: [10.0, 20.0, 30.0], blend: false },
                EntityCommand::SetRotation { rotation: [1.0, 0.0, 0.0], blend: false },
            ],
            complete: true,
        };
        let d = ServerEntityCommand::decode(&s.encode()).unwrap();
        assert_eq!(d, s);
        assert_eq!(d.position(), Some([10.0, 20.0, 30.0]));
    }

    #[test]
    fn server_entity_command_skips_unmodelled_commands() {
        // SetState (24) has a 32-bit model; then a SetPosition must still decode.
        let mut w = BitWriter::new();
        w.write_u32(7);
        w.write_u32(0);
        w.write_bits(0, 2);
        w.write_bits(2, 5);
        w.write_bits(command_id::SET_STATE as u64, 5);
        w.write_u32(0xdead_beef);
        EntityCommand::SetPosition { position: [4.0, 5.0, 6.0], blend: true }.write(&mut w);
        let d = ServerEntityCommand::decode(&w.into_bytes()).unwrap();
        assert!(d.complete);
        assert_eq!(d.commands[0], EntityCommand::Other(command_id::SET_STATE));
        assert_eq!(d.position(), Some([4.0, 5.0, 6.0]));
    }

    #[test]
    fn movement_control_roundtrips() {
        let m = ServerMovementControl { ticket: 1, immediate: true, unit_id: 0x2000_0001 };
        let bytes = m.encode();
        // 32 + 1 + 32 = 65 bits -> 9 bytes.
        assert_eq!(bytes.len(), 9);
        assert_eq!(ServerMovementControl::decode(&bytes).unwrap(), m);
        assert_eq!(movement_control_ack(1), vec![1, 0, 0, 0]);
    }

    #[test]
    fn instance_settings_decodes_update_interval() {
        let mut w = BitWriter::new();
        w.write_bits(0, 2);
        w.write_u32(0);
        w.write_bits(0, 8);
        w.write_u32(125);
        let s = ServerInstanceSettings::decode(&w.into_bytes()).unwrap();
        assert_eq!(s.client_entity_send_update_interval, 125);
    }

    #[test]
    fn client_chat_layout() {
        let c = ClientChat {
            channel_type: chat_channel::SAY,
            chat_id: 0,
            message: "!where".into(),
            chat_message_id: 3,
        };
        let bytes = c.encode();
        let mut r = BitReader::new(&bytes);
        assert_eq!(r.read_bits(14).unwrap(), 4);
        assert_eq!(r.read_u64().unwrap(), 0);
        assert_eq!(r.read_wide_string().unwrap(), "!where");
        assert_eq!(r.read_bits(5).unwrap(), 0);
        assert_eq!(r.read_u16().unwrap(), 3);
    }

    #[test]
    fn server_chat_reads_system_line() {
        let text = "Position: x 1.000 y 2.000 z 3.000 | world 51";
        let d = ServerChat::decode(&ServerChat::encode_system(text)).unwrap();
        assert_eq!(d.channel_type, chat_channel::SYSTEM);
        assert_eq!(d.text, text);
    }
}
