//! 0x0261 UnitVisualEffects as a real client got it (capture of 2026-12-25; `spec/protocol/0x0261-UnitVisualEffects.md`).

use openstar_wire::{AnyMessage, UnitVisualEffects, VisualEffectInstance};

#[test]
fn a_units_effect_is_the_one_a_real_client_got() {
    let payload: Vec<u8> = [&[0x01, 0, 0, 0, 0x94, 0xca, 0x00, 0x2a, 0x6a, 0x0a, 0x00, 0x40, 0xe7, 0x64][..], &[0; 21]].concat();
    let message = AnyMessage::decode(0x0261, &payload).unwrap();
    let effect = VisualEffectInstance {
        instance_id: 0x2a00_ca94, unit_id: 0x4000_0a6a, visual_effect_id: 25831, ..Default::default()
    };
    assert_eq!(message, UnitVisualEffects { effects: vec![effect] }.into());
    assert_eq!(message.encode_payload().unwrap(), payload);
}
