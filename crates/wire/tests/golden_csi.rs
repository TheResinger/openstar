//! 0x0805 SpellInteractionResult: 32, 3 and 32 bits with no alignment between them (`FUN_1400943d0`), with the values
//! a real client sent on a Yes at the exit of the Novice tutorial (`spec/protocol/0x0805-SpellInteractionResult.md`).

use openstar_wire::route::route;
use openstar_wire::{AnyMessage, Message, SpellInteractionResult};

#[test]
fn the_results_are_packed_without_gaps() {
    let of = |interaction_result| {
        let m = SpellInteractionResult { casting_id: 0x24085, interaction_result, spell4_base_id_plus_one: 0x50ac };
        AnyMessage::from(m).encode_payload().unwrap()
    };
    assert_eq!(of(3), [0x85, 0x40, 0x02, 0x00, 0x63, 0x85, 0x02, 0x00, 0x00]);
    assert_eq!(of(1), [0x85, 0x40, 0x02, 0x00, 0x61, 0x85, 0x02, 0x00, 0x00]);
}

#[test]
fn it_goes_out_on_selector_3() {
    assert_eq!(route(SpellInteractionResult::OPCODE).unwrap().selector, Some(3));
}
