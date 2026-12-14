use openstar_wire::route::{ConnState, is_legal, route};
use openstar_wire::{BitReader, BitWriter, ClaimDailyLoginRewards, ClaimPremiumLockboxKey, DailyLoginRewardState, Direction, Message, Wire};

#[test]
fn daily_login_uses_empty_claims_and_a_195_bit_snapshot() {
    for opcode in [ClaimDailyLoginRewards::OPCODE, ClaimPremiumLockboxKey::OPCODE] {
        let route = route(opcode).expect("daily login claim route");
        assert_eq!(route.selector, Some(11));
        assert_eq!(route.carriers, [0x038C]);
        assert!(is_legal(opcode, Direction::C2s, ConnState::World));
        assert!(!is_legal(opcode, Direction::C2s, ConnState::CharacterSelect));
    }
    let mut claims = BitWriter::new();
    ClaimDailyLoginRewards {}.encode(&mut claims).unwrap();
    ClaimPremiumLockboxKey {}.encode(&mut claims).unwrap();
    assert_eq!(claims.bit_len(), 0);

    let msg = DailyLoginRewardState {
        login_days: 7,
        unknown_04: 0,
        claimed_days: 6,
        unknown_0c: 0,
        rollover_ms: 1000,
        days_until_key: 1.5,
        premium_key_status: 3,
    };
    let mut w = BitWriter::new();
    msg.encode(&mut w).unwrap();
    assert_eq!(w.bit_len(), 195);
    let bytes = w.into_bytes();
    assert_eq!(
        bytes,
        [7, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 0xE8, 3, 0, 0, 0, 0, 0xC0, 0x3F, 3],
    );
    assert_eq!(DailyLoginRewardState::decode(&mut BitReader::new(&bytes)).unwrap(), msg);
}
