//! Helpers for the in-world messages the client builds and reads most:
//! entity commands (`EntityCommand`, `spec/protocol/_STRUCTS.md`; carried by
//! 0x0637 ClientUnitCommands and 0x0638 UnitCommands) and chat (0x01C3
//! ChatSend, 0x01C8 ChatMessage).

use openstar_wire::{
    ChatChannelId, ChatSend, ChatTextOut, CommandFlag, CommandHalfVector, CommandRotation20, CommandU32, CommandU32Keys,
    CommandVector, CommandVectorKeys, EntityCommand, EntityCommandBody, HalfVector3, Vector3, WString, F16,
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

/// The local player's movement for one tick, as `FUN_1403a25c0` reports it to the server.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Movement {
    /// When observers should be shown it, on our millisecond clock: `FUN_14057a190` puts each batch at the clock
    /// plus twice the send interval (`DAT_140c3a004`), so the keys stay ahead of the observers' playback.
    pub time: u32,
    /// The unit it stands on, 0 for none: the position, the velocity, the move and the yaw are in that one's space.
    pub platform: u32,
    /// Whether that is another than the last time, which starts every one of those tracks anew.
    pub stepped: bool,
    pub position: [f32; 3],
    /// The controller's velocity (state `+0x40`) and the move it steers toward (state `+0x50`), m/s.
    pub velocity: [f32; 3],
    pub moving_to: [f32; 3],
    /// Facing (yaw, radians).
    pub yaw: f32,
    /// `SetState`'s flags (unit `+0x1070`) and `SetMode` (`+0x1088`).
    pub state: u32,
    pub mode: u32,
    /// Whether the position continues the last one's track (clear after a teleport or a platform change).
    pub blend: bool,
}

/// The commands one movement tick queues for 0x0637 (`FUN_1403a25c0` → `FUN_14057a190`): `SetTime`, then
/// `SetPlatform`, `SetPosition`, `SetVelocity` and `SetMove` (halves, `FUN_1401c9800`), `SetRotation`,
/// `SetState` and `SetMode`. **PROVISIONAL**: the client queues one batch per frame and compacts them per channel
/// when it sends (`FUN_140799e80`); we send the newest batch only.
pub fn movement_batch(m: &Movement) -> Vec<EntityCommand> {
    let half = |[x, y, z]: [f32; 3]| HalfVector3 { x: F16::from_f32(x), y: F16::from_f32(y), z: F16::from_f32(z) };
    let body = [
        EntityCommandBody::SetTime(CommandU32 { value: m.time }),
        EntityCommandBody::SetPlatform(CommandU32 { value: m.platform }),
        EntityCommandBody::SetPosition(CommandVector {
            x: m.position[0],
            y: m.position[1],
            z: m.position[2],
            blend: m.blend && !m.stepped,
        }),
        EntityCommandBody::SetVelocity(CommandHalfVector { value: half(m.velocity), blend: !m.stepped }),
        EntityCommandBody::SetMove(CommandHalfVector { value: half(m.moving_to), blend: !m.stepped }),
        EntityCommandBody::SetRotation(CommandVector { x: m.yaw, y: 0.0, z: 0.0, blend: !m.stepped }),
        EntityCommandBody::SetState(CommandU32 { value: m.state }),
        EntityCommandBody::SetMode(CommandU32 { value: m.mode }),
    ];
    body.into_iter().map(|body| EntityCommand { body }).collect()
}

/// A point of a way: the clock (ms) it is reached at, where it is and the `SetState` flags from there on.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WayKey {
    pub time: u32,
    pub position: [f32; 3],
    pub state: u32,
}

/// A unit that turns on its way: for how long and how fast (rad/s).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turning {
    pub duration_ms: u32,
    pub speed: f32,
}

/// The start of every batch: `SetTime`, and `SetPlatform` for none.
fn batch(time: u32, bodies: impl IntoIterator<Item = EntityCommandBody>) -> Vec<EntityCommand> {
    let start = [
        EntityCommandBody::SetTime(CommandU32 { value: time }),
        EntityCommandBody::SetPlatform(CommandU32 { value: 0 }),
    ];
    start.into_iter().chain(bodies).map(|body| EntityCommand { body }).collect()
}

fn halves([x, y, z]: [f32; 3]) -> CommandHalfVector {
    CommandHalfVector { value: HalfVector3 { x: F16::from_f32(x), y: F16::from_f32(y), z: F16::from_f32(z) }, blend: false }
}

/// What the client reports of a spell that puts its unit elsewhere at once (`FUN_14039fb30`), or throws it from where it is
/// with `velocity` (`FUN_1403a0670`): `spec/rules/forced-movement.md` §3.1, §3.3. `time` as in [`Movement::time`].
pub fn put_batch(time: u32, position: [f32; 3], velocity: [f32; 3], yaw: f32) -> Vec<EntityCommand> {
    batch(time, [
        set_position(position, false).body,
        EntityCommandBody::SetVelocity(halves(velocity)),
        EntityCommandBody::SetMove(halves([0.0; 3])),
        set_rotation([yaw, 0.0, 0.0], false).body,
    ])
}

/// What it reports of a spell that sends its unit along a way (`FUN_14039fff0`, §3.2): the whole way at once.
/// `keeps_velocity` is the effect's flag 0x20. The state's keys are those at which it changes (`FUN_1407bdd70`).
pub fn way_batch(time: u32, way: &[WayKey], keeps_velocity: bool, yaw: f32, turning: Option<Turning>) -> Vec<EntityCommand> {
    let mut states: Vec<&WayKey> = way.iter().collect();
    states.dedup_by_key(|k| k.state);
    let positions = CommandVectorKeys {
        times: way.iter().map(|k| k.time).collect(),
        values: way.iter().map(|k| Vector3 { x: k.position[0], y: k.position[1], z: k.position[2] }).collect(),
        unknown_18: 0,
        unknown_1c: 0,
        blend: false,
    };
    let states = CommandU32Keys {
        times: states.iter().map(|k| k.time).collect(),
        values: states.iter().map(|k| k.state).collect(),
        unknown_18: 0,
    };
    let (velocity, moving) = if keeps_velocity {
        let none = || CommandFlag { unknown_0: false };
        (EntityCommandBody::SetVelocityDefaults(none()), EntityCommandBody::SetMoveDefaults(none()))
    } else {
        (EntityCommandBody::SetVelocity(halves([0.0; 3])), EntityCommandBody::SetMove(halves([0.0; 3])))
    };
    let rotation = match turning {
        None => set_rotation([yaw, 0.0, 0.0], false).body,
        Some(t) => EntityCommandBody::SetRotation20(CommandRotation20 {
            unknown_0: yaw,
            unknown_4: 0.0,
            unknown_8: 0.0,
            unknown_c: t.duration_ms,
            unknown_10: F16::from_f32(t.speed).0,
            unknown_14: 0,
            unknown_18: false,
        }),
    };
    batch(time, [
        EntityCommandBody::SetPositionKeys(positions),
        EntityCommandBody::SetStateKeys(states),
        velocity,
        moving,
        rotation,
        EntityCommandBody::SetMode(CommandU32 { value: 0 }),
    ])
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
    fn a_movement_batch_round_trips() {
        let m = Movement {
            time: 900,
            platform: 77,
            stepped: true,
            position: [1.0, 2.0, 3.0],
            velocity: [7.0, -1.5, 0.0],
            moving_to: [7.0, 0.0, 0.0],
            yaw: 0.25,
            state: 0x102,
            mode: 0,
            blend: true,
        };
        let p = ClientUnitCommands { time: 650, commands: movement_batch(&m) };
        let back = decode_payload::<ClientUnitCommands>(&encode_payload(&p).unwrap()).unwrap();
        assert_eq!(back, p);
        let names: Vec<&str> = back.commands.iter().map(|c| c.body.name()).collect();
        assert_eq!(names, [
            "SetTime", "SetPlatform", "SetPosition", "SetVelocity", "SetMove", "SetRotation", "SetState", "SetMode",
        ]);
        assert_eq!(last_position(&back.commands), Some([1.0, 2.0, 3.0]));
        // Onto a platform: nothing goes on from where it was in the world.
        assert!(back.commands.iter().all(|c| match &c.body {
            EntityCommandBody::SetPlatform(p) => p.value == 77,
            EntityCommandBody::SetPosition(p) => !p.blend,
            EntityCommandBody::SetVelocity(v) | EntityCommandBody::SetMove(v) => !v.blend,
            EntityCommandBody::SetRotation(r) => !r.blend,
            _ => true,
        }));
    }

    #[test]
    fn a_way_is_told_whole() {
        let key = |time, x, state| WayKey { time, position: [x, 0.0, 0.0], state };
        let way = [key(100, 0.0, 0x100), key(200, 5.0, 0x40), key(300, 8.0, 0x40), key(400, 10.0, 0x100)];
        let names = |c: &[EntityCommand]| c.iter().map(|c| c.body.name()).collect::<Vec<_>>();
        let p = ClientUnitCommands { time: 50, commands: way_batch(300, &way, false, 0.5, None) };
        let back = decode_payload::<ClientUnitCommands>(&encode_payload(&p).unwrap()).unwrap();
        assert_eq!(back, p);
        assert_eq!(names(&back.commands), [
            "SetTime", "SetPlatform", "SetPositionKeys", "SetStateKeys", "SetVelocity", "SetMove", "SetRotation", "SetMode",
        ]);
        let EntityCommandBody::SetStateKeys(states) = &back.commands[3].body else { panic!() };
        assert_eq!((&states.times[..], &states.values[..]), (&[100, 200, 400][..], &[0x100, 0x40, 0x100][..]));
        let turning = Some(Turning { duration_ms: 300, speed: 2.0 });
        assert_eq!(names(&way_batch(300, &way, true, 0.5, turning))[4..], [
            "SetVelocityDefaults", "SetMoveDefaults", "SetRotation20", "SetMode",
        ]);
        let put = put_batch(300, [1.0, 2.0, 3.0], [0.0; 3], 0.5);
        assert_eq!(names(&put), ["SetTime", "SetPlatform", "SetPosition", "SetVelocity", "SetMove", "SetRotation"]);
        assert_eq!(last_position(&put), Some([1.0, 2.0, 3.0]));
    }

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
