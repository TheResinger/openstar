//! Layouts and world routing verified against the stock client trade codecs.

use openstar_wire::route::{ConnState, is_legal, route};
use openstar_wire::{
    AnyMessage, BitWriter, Direction, Message, P2PTradeInitiate, P2PTradeItemAdded, P2PTradeResult,
    Wire,
};

#[test]
fn trade_routes_use_the_world_carrier() {
    let client_requests = [
        0x018c, 0x018d, 0x018f, 0x0190, 0x0191, 0x0192, 0x0194, 0x0197,
    ];
    for opcode in 0x018c..=0x0198 {
        let (direction, selector) = if client_requests.contains(&opcode) {
            (Direction::C2s, Some(3))
        } else {
            (Direction::S2c, None)
        };
        let entry = route(opcode).unwrap();
        assert_eq!((entry.direction, entry.selector), (direction, selector));
        assert!(is_legal(opcode, direction, ConnState::World));
        assert!(!is_legal(opcode, direction, ConnState::CharacterSelect));
    }
    assert_eq!(
        AnyMessage::decode(P2PTradeInitiate::OPCODE, &[0x78, 0x56, 0x34, 0x12]).unwrap(),
        AnyMessage::P2PTradeInitiate(P2PTradeInitiate {
            target_unit_id: 0x12345678
        })
    );
}

#[test]
fn trade_item_and_result_have_stock_bit_layouts() {
    let item = P2PTradeItemAdded {
        trade_slot_id: 4,
        owner_unit_id: 9,
        item_id: 0x20000,
        item_unique_id: 1,
        quantity: 2,
        packed_dye_or_charges: 0,
        packed_rune_slots: 0,
        packed_random_props: 0,
        special_or_imbue_id: 0x20000,
        rune_item_ids: [1, 2, 3, 4, 5],
    };
    let mut raw = [0u8; 65];
    for (offset, value) in [
        (0, 4),
        (4, 9),
        (10, 6),
        (18, 8),
        (44, 24),
        (48, 32),
        (52, 48),
        (56, 64),
        (60, 80),
    ] {
        raw[offset] = value;
    }
    let mut writer = BitWriter::new();
    item.encode(&mut writer).unwrap();
    assert_eq!(writer.bit_len(), 516);
    assert_eq!(writer.into_bytes(), raw);
    assert_eq!(
        AnyMessage::decode(P2PTradeItemAdded::OPCODE, &raw).unwrap(),
        AnyMessage::P2PTradeItemAdded(item)
    );

    assert_eq!(
        AnyMessage::decode(P2PTradeResult::OPCODE, &[0x2b]).unwrap(),
        AnyMessage::P2PTradeResult(P2PTradeResult {
            result_code: 11,
            cancel_trade: true
        })
    );
}
