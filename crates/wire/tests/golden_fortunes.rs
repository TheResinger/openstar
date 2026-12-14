//! Golden wire-layout and routing checks for Madam Fay's Fortunes (`0x03CD`, `0x03CF..0x03D4`, `0x0793`),
//! matching WildStar64.exe 16042 codecs (`FUN_14007d010`, `FUN_1400a0bf0`, `FUN_14007fdc0`, `FUN_1400a0b10`,
//! `FUN_140081f60`, `FUN_140081f00`, `FUN_140001ba0`).

use openstar_wire::route::{is_legal, route, ConnState};
use openstar_wire::{
    AnyMessage, BitReader, BitWriter, Direction, FortunesCardFlipUpdate, FortunesCurrencyReward,
    FortunesErrorOrStatus, FortunesFlipCardRequest, FortunesLootPoolSnapshot,
    FortunesOpenSessionRequest, FortunesSessionAndDrawResult, FortunesSpendCoinRequest, Message,
    OpenFortunesWorldNotify, Wire,
};

fn bit_len<T: Wire>(m: &T) -> (usize, Vec<u8>) {
    let mut w = BitWriter::new();
    m.encode(&mut w).unwrap();
    (w.bit_len(), w.into_bytes())
}

#[test]
fn fortunes_exact_bit_lengths_and_packing() {
    // 0x03CD FortunesFlipCardRequest: 32 bits (FUN_14007d010)
    let flip_req = FortunesFlipCardRequest { card_index: 2 };
    let (bits, bytes) = bit_len(&flip_req);
    assert_eq!(bits, 32);
    assert_eq!(bytes, [2, 0, 0, 0]);
    assert_eq!(FortunesFlipCardRequest::decode(&mut BitReader::new(&bytes)).unwrap(), flip_req);

    // 0x03CF FortunesCardFlipUpdate: 1 + 3 + 1 + 1 + 1 = 7 bits (FUN_1400a0bf0)
    // valid=1 (bit 0), status=3 (bits 1..4 = 0b011), card0=1 (bit 4), card1=0 (bit 5), card2=1 (bit 6)
    // => 0b0101_0111 = 0x57
    let flip_upd = FortunesCardFlipUpdate {
        valid: true,
        status: 3,
        card0_flipped: true,
        card1_flipped: false,
        card2_flipped: true,
    };
    let (bits, bytes) = bit_len(&flip_upd);
    assert_eq!(bits, 7);
    assert_eq!(bytes, [0x57]);
    assert_eq!(FortunesCardFlipUpdate::decode(&mut BitReader::new(&bytes)).unwrap(), flip_upd);

    // 0x03D0 FortunesErrorOrStatus: 3 bits (FUN_14007fdc0)
    let err = FortunesErrorOrStatus { status: 3 };
    let (bits, bytes) = bit_len(&err);
    assert_eq!(bits, 3);
    assert_eq!(bytes, [0x03]);
    assert_eq!(FortunesErrorOrStatus::decode(&mut BitReader::new(&bytes)).unwrap(), err);

    // 0x03D1 FortunesSessionAndDrawResult: 3 + 2 + 2 + 2 + 96 + 1 + 1 + 1 = 108 bits (FUN_1400a0b10)
    let sess = FortunesSessionAndDrawResult {
        status: 3,
        card0_tier: 2,
        card1_tier: 1,
        card2_tier: 0,
        card_account_item_ids: [131, 152, 159],
        card0_flipped: true,
        card1_flipped: false,
        card2_flipped: true,
    };
    let (bits, bytes) = bit_len(&sess);
    assert_eq!(bits, 108);
    assert_eq!(bytes.len(), 14);
    assert_eq!(FortunesSessionAndDrawResult::decode(&mut BitReader::new(&bytes)).unwrap(), sess);

    // 0x03D2 FortunesLootPoolSnapshot: 32 + 2*32 + 32 + 1*37 + 32 + 2*32 + 32 + 1*32 = 325 bits (FUN_140081f60 / FUN_140081f00)
    let cur = FortunesCurrencyReward { account_currency_type: 5, amount: 1 };
    assert_eq!(bit_len(&cur).0, 37);
    let pool = FortunesLootPoolSnapshot {
        item_ids: vec![70001, 70002],
        currencies: vec![cur],
        item_probabilities: vec![0.6, 0.3],
        currency_probabilities: vec![0.1],
    };
    let (bits, bytes) = bit_len(&pool);
    assert_eq!(bits, 325);
    assert_eq!(FortunesLootPoolSnapshot::decode(&mut BitReader::new(&bytes)).unwrap(), pool);

    // Empty C2S messages: 0 bits (FUN_140001ba0)
    assert_eq!(bit_len(&FortunesOpenSessionRequest {}).0, 0);
    assert_eq!(bit_len(&FortunesSpendCoinRequest {}).0, 0);
    assert_eq!(bit_len(&OpenFortunesWorldNotify {}).0, 0);
}

#[test]
fn fortunes_routes_match_client_selectors_and_world_state() {
    for &(op, dir, sel) in &[
        (FortunesFlipCardRequest::OPCODE, Direction::C2s, Some(19)),
        (FortunesOpenSessionRequest::OPCODE, Direction::C2s, Some(19)),
        (FortunesSpendCoinRequest::OPCODE, Direction::C2s, Some(19)),
        (OpenFortunesWorldNotify::OPCODE, Direction::C2s, Some(3)),
        (FortunesCardFlipUpdate::OPCODE, Direction::S2c, None),
        (FortunesErrorOrStatus::OPCODE, Direction::S2c, None),
        (FortunesSessionAndDrawResult::OPCODE, Direction::S2c, None),
        (FortunesLootPoolSnapshot::OPCODE, Direction::S2c, None),
    ] {
        let r = route(op).unwrap_or_else(|| panic!("route missing 0x{op:04X}"));
        assert_eq!(r.direction, dir, "0x{op:04X}");
        assert_eq!(r.selector, sel, "0x{op:04X}");
        assert!(is_legal(op, dir, ConnState::World), "0x{op:04X}");
        assert!(!is_legal(op, dir, ConnState::CharacterSelect), "0x{op:04X}");
    }
    // Verify AnyMessage round-trip on 0x03CD and 0x0793
    let raw = bit_len(&FortunesFlipCardRequest { card_index: 1 }).1;
    assert_eq!(
        AnyMessage::decode(FortunesFlipCardRequest::OPCODE, &raw).unwrap(),
        AnyMessage::FortunesFlipCardRequest(FortunesFlipCardRequest { card_index: 1 })
    );
    assert_eq!(
        AnyMessage::decode(OpenFortunesWorldNotify::OPCODE, &[]).unwrap(),
        AnyMessage::OpenFortunesWorldNotify(OpenFortunesWorldNotify {})
    );
}
