//! cargo run -p proto --example offline_world
//! Four synthetic inner frames. No account, server or game files needed.
//! A live client would apply decoded messages after removing transport envelopes.
use openstar_wire::*;
use std::collections::HashMap;

fn position(x: f32) -> EntityCommand {
    EntityCommand {
        body: EntityCommandBody::SetPosition(CommandVector { x, y: 2., z: 3., blend: false }),
    }
}

// Only absolute positions are handled here. A renderer can interpolate between samples.
fn update(at: &mut [f32; 3], commands: &[EntityCommand]) {
    for command in commands {
        if let EntityCommandBody::SetPosition(p) = &command.body {
            *at = [p.x, p.y, p.z];
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let unit_id = 5000;
    let messages = [
        AnyMessage::WorldEntryPrepare(WorldEntryPrepare {
            unknown_0: 426, unknown_4: [1., 2., 3., 0., 0.],
        }),
        AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
            unit_id,
            kind_body_08: RegisterUnitKindBody::PlayerCandidate(RegisterUnitKind20 {
                character_key_08: 1, unknown_10: 1, name_18: "Demo".into(),
                ..Default::default()
            }),
            entries_98: vec![position(1.)],
            ..Default::default()
        }),
        AnyMessage::UnitCommands(UnitCommands {
            unit_id, time: 1, reset_commands: false, server_controlled: false,
            commands: vec![position(20.)],
        }),
        AnyMessage::UnitDestroy(UnitDestroy { unit_id, unknown_4: false }),
    ];
    let mut units = HashMap::new();
    for message in messages {
        let bytes = message.encode_frame()?;
        let frame = frame::parse_frame(&bytes)?.expect("one complete synthetic frame");
        let event = AnyMessage::decode(frame.opcode, frame.payload)?;
        print!("0x{:04X} ", frame.opcode);
        match event {
            AnyMessage::WorldEntryPrepare(world) => {
                units.clear();
                println!("enter world {}", world.unknown_0);
            }
            AnyMessage::RegisterWorldUnit(unit) => {
                let at = units.entry(unit.unit_id).or_insert([0.; 3]);
                update(at, &unit.entries_98);
                assert_eq!(*at, [1., 2., 3.]);
                println!("spawn {} at {at:?}", unit.unit_id);
            }
            AnyMessage::UnitCommands(movement) => {
                if let Some(at) = units.get_mut(&movement.unit_id) {
                    update(at, &movement.commands);
                    println!("move {} to {at:?}", movement.unit_id);
                }
            }
            AnyMessage::UnitDestroy(unit) => {
                assert_eq!(units.remove(&unit.unit_id), Some([20., 2., 3.]));
                println!("despawn {}", unit.unit_id);
            }
            _ => unreachable!("unexpected fixture"),
        }
    }
    assert!(units.is_empty());
    Ok(())
}
