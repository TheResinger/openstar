//! Helpers for the in-world messages the client builds and reads most:
//! entity commands (`EntityCommand`, `spec/protocol/_STRUCTS.md`; carried by
//! 0x0637 ClientUnitCommands and 0x0638 UnitCommands) and chat (0x01C3
//! ChatSend, 0x01C8 ChatMessage).

use openstar_wire::{
    ChatChannelId, ChatSend, ChatTextOut, CommandVector, EntityCommand, EntityCommandBody, WString,
};

/// `SetPosition` (type 2): world position, `blend` set while streaming.
pub fn set_position(position: [f32; 3], blend: bool) -> EntityCommand {
    let [x, y, z] = position;
    EntityCommand { body: EntityCommandBody::SetPosition(CommandVector { x, y, z, blend }) }
}

/// `SetRotation` (type 14): `(yaw, pitch, roll)` in radians. **PROVISIONAL**
/// component order: the spec names only the first component ("first rotation
/// component"); we send the facing there.
pub fn set_rotation(rotation: [f32; 3], blend: bool) -> EntityCommand {
    let [x, y, z] = rotation;
    EntityCommand { body: EntityCommandBody::SetRotation(CommandVector { x, y, z, blend }) }
}

/// The position of the last `SetPosition` in `commands`.
pub fn last_position(commands: &[EntityCommand]) -> Option<[f32; 3]> {
    commands.iter().rev().find_map(|c| match &c.body {
        EntityCommandBody::SetPosition(p) => Some([p.x, p.y, p.z]),
        _ => None,
    })
}

/// `ChatChannel.tbl` ids of the channels Openstar uses (the ids the wire's
/// `ChatChannelId.type` carries).
pub mod chat_channel {
    pub const SYSTEM: u16 = 2;
    pub const SAY: u16 = 4;
}

/// A line typed into a static channel (id 0), with no format records.
/// `message_id` is the client's pending-line slot, 1 or higher (0x01C3).
pub fn chat_line(channel: u16, text: &str, message_id: u16) -> ChatSend {
    ChatSend {
        channel: ChatChannelId { r#type: channel, id: 0 },
        text: ChatTextOut { text: WString::from(text), formats: Vec::new(), message_id },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_wire::bits::BitReader;
    use openstar_wire::frame::{decode_payload, encode_payload};
    use openstar_wire::{ClientUnitCommands, CommandU32, UnitCommands};

    #[test]
    fn client_unit_commands_layout() {
        let p = ClientUnitCommands {
            time: 1234,
            commands: vec![set_position([1.5, -2.0, 300.25], false), set_rotation([0.5, 0.0, 0.0], true)],
        };
        let bytes = encode_payload(&p).unwrap();
        // u32 + u32 + 2 * (5 + 96 + 1) bits = 268 bits -> 34 bytes.
        assert_eq!(bytes.len(), 34);
        assert_eq!(&bytes[0..4], &1234u32.to_le_bytes());
        assert_eq!(&bytes[4..8], &2u32.to_le_bytes());
        // First command type (2, SetPosition) in the low 5 bits of byte 8.
        assert_eq!(bytes[8] & 0x1f, 2);
        assert_eq!(decode_payload::<ClientUnitCommands>(&bytes).unwrap(), p);
    }

    #[test]
    fn unit_commands_position_after_other_commands() {
        let m = UnitCommands {
            unit_id: 7,
            time: 0,
            reset_commands: false,
            server_controlled: true,
            commands: vec![
                EntityCommand { body: EntityCommandBody::SetState(CommandU32 { value: 0x101 }) },
                set_position([4.0, 5.0, 6.0], true),
            ],
        };
        let d: UnitCommands = decode_payload(&encode_payload(&m).unwrap()).unwrap();
        assert_eq!(last_position(&d.commands), Some([4.0, 5.0, 6.0]));
    }

    #[test]
    fn chat_line_layout() {
        let bytes = encode_payload(&chat_line(chat_channel::SAY, "!where", 3)).unwrap();
        let mut r = BitReader::new(&bytes);
        assert_eq!(r.read_bits(14).unwrap(), 4);
        assert_eq!(r.read_u64().unwrap(), 0);
        assert_eq!(r.read_wstring("text").unwrap().to_string_lossy(), "!where");
        assert_eq!(r.read_bits(5).unwrap(), 0);
        assert_eq!(r.read_u16().unwrap(), 3);
    }
}
