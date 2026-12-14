//! Layouts and world routing verified against the stock client duel codecs.

use openstar_wire::route::{ConnState, is_legal, route};
use openstar_wire::{
    AnyMessage, BitWriter, CharacterFlagsUpdate, Direction, DuelAccept, DuelAccepted, DuelBegin,
    DuelCancelWarning, DuelDecline, DuelErrorNotify, DuelFinished, DuelForfeit, DuelInitiate,
    DuelLeftArea, DuelRequest, Message, SetIgnoreDuelRequests, Wire,
};

#[test]
fn duel_routes_use_the_world_carrier() {
    let client_requests = [
        (0x00E8, Direction::C2s, Some(3)),
        (0x00E9, Direction::C2s, Some(3)),
        (0x00EA, Direction::C2s, Some(3)),
        (0x00EC, Direction::C2s, Some(3)),
        (0x0170, Direction::C2s, Some(3)),
        (0x00C1, Direction::S2c, None),
        (0x00EB, Direction::S2c, None),
        (0x00FE, Direction::S2c, None),
        (0x0114, Direction::S2c, None),
        (0x0893, Direction::S2c, None),
        (0x0894, Direction::S2c, None),
        (0x0895, Direction::S2c, None),
        (0x0896, Direction::S2c, None),
    ];
    for &(opcode, direction, selector) in &client_requests {
        let entry = route(opcode).unwrap_or_else(|| panic!("missing route for 0x{opcode:04X}"));
        assert_eq!((entry.direction, entry.selector), (direction, selector));
        assert!(is_legal(opcode, direction, ConnState::World));
        assert!(!is_legal(opcode, direction, ConnState::CharacterSelect));
    }
}

#[test]
fn duel_messages_have_stock_bit_layouts() {
    fn encode_bits<T: Message + Wire>(msg: &T) -> (usize, Vec<u8>) {
        let mut w = BitWriter::new();
        msg.encode(&mut w).unwrap();
        let bits = w.bit_len();
        (bits, w.into_bytes())
    }

    assert_eq!(encode_bits(&DuelCancelWarning {}), (0, vec![]));
    assert_eq!(encode_bits(&DuelAccept {}), (0, vec![]));
    assert_eq!(encode_bits(&DuelDecline {}), (0, vec![]));
    assert_eq!(encode_bits(&DuelForfeit {}), (0, vec![]));
    assert_eq!(encode_bits(&DuelInitiate {}), (0, vec![]));
    assert_eq!(encode_bits(&DuelLeftArea {}), (0, vec![]));

    assert_eq!(
        AnyMessage::decode(DuelInitiate::OPCODE, &[]).unwrap(),
        AnyMessage::DuelInitiate(DuelInitiate {})
    );

    let (bits, raw) = encode_bits(&SetIgnoreDuelRequests { ignore_duels: true });
    assert_eq!((bits, raw.as_slice()), (1, &[0x01][..]));
    assert_eq!(
        AnyMessage::decode(SetIgnoreDuelRequests::OPCODE, &raw).unwrap(),
        AnyMessage::SetIgnoreDuelRequests(SetIgnoreDuelRequests { ignore_duels: true })
    );

    let (bits, raw) = encode_bits(&DuelErrorNotify { error_code: 18 });
    assert_eq!((bits, raw.as_slice()), (5, &[0x12][..]));
    assert_eq!(
        AnyMessage::decode(DuelErrorNotify::OPCODE, &raw).unwrap(),
        AnyMessage::DuelErrorNotify(DuelErrorNotify { error_code: 18 })
    );

    let (bits, raw) = encode_bits(&CharacterFlagsUpdate {
        character_flags: 0x08,
    });
    assert_eq!((bits, raw.as_slice()), (32, &[0x08, 0, 0, 0][..]));
    assert_eq!(
        AnyMessage::decode(CharacterFlagsUpdate::OPCODE, &raw).unwrap(),
        AnyMessage::CharacterFlagsUpdate(CharacterFlagsUpdate {
            character_flags: 0x08,
        })
    );

    let req = DuelRequest {
        challenger_unit_id: 0x11223344,
        target_unit_id: 0x55667788,
    };
    let (bits, raw) = encode_bits(&req);
    assert_eq!(
        (bits, raw.as_slice()),
        (64, &[0x44, 0x33, 0x22, 0x11, 0x88, 0x77, 0x66, 0x55][..])
    );
    assert_eq!(
        AnyMessage::decode(DuelRequest::OPCODE, &raw).unwrap(),
        AnyMessage::DuelRequest(req)
    );

    let acc = DuelAccepted {
        challenger_unit_id: 7,
        target_unit_id: 9,
    };
    let (bits, raw) = encode_bits(&acc);
    assert_eq!(bits, 64);
    assert_eq!(
        AnyMessage::decode(DuelAccepted::OPCODE, &raw).unwrap(),
        AnyMessage::DuelAccepted(acc)
    );

    let begin = DuelBegin {
        challenger_unit_id: 7,
        target_unit_id: 9,
    };
    let (bits, raw) = encode_bits(&begin);
    assert_eq!(bits, 64);
    assert_eq!(
        AnyMessage::decode(DuelBegin::OPCODE, &raw).unwrap(),
        AnyMessage::DuelBegin(begin)
    );

    let fin = DuelFinished {
        winner_unit_id: 0x11223344,
        loser_unit_id: 0x55667788,
        reason: 5,
    };
    let (bits, raw) = encode_bits(&fin);
    assert_eq!(
        (bits, raw.as_slice()),
        (67, &[0x44, 0x33, 0x22, 0x11, 0x88, 0x77, 0x66, 0x55, 0x05][..])
    );
    assert_eq!(
        AnyMessage::decode(DuelFinished::OPCODE, &raw).unwrap(),
        AnyMessage::DuelFinished(fin)
    );
}
