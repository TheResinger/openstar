//! Golden wire layouts and world routing for player-to-player resurrection (`0x00E4`, `0x015B`, `0x015A`).

use openstar_wire::route::{ConnState, is_legal, route};
use openstar_wire::{
    AnyMessage, BitWriter, CasterResurrectedPlayer, Direction, Message, ResurrectRequest,
    TargetPlayerResurrectCast, Wire,
};

fn encode_bits<T: Message + Wire>(msg: &T) -> (usize, Vec<u8>) {
    let mut w = BitWriter::new();
    msg.encode(&mut w).unwrap();
    (w.bit_len(), w.into_bytes())
}

fn pack_lsb_field(buf: &mut Vec<u8>, bit_cursor: &mut usize, val: u64, bits: usize) {
    for i in 0..bits {
        let b = ((val >> i) & 1) as u8;
        let byte_idx = *bit_cursor / 8;
        let bit_idx = *bit_cursor % 8;
        if byte_idx >= buf.len() {
            buf.resize(byte_idx + 1, 0);
        }
        buf[byte_idx] |= b << bit_idx;
        *bit_cursor += 1;
    }
}

#[test]
fn player_rez_routes_use_world_carrier() {
    let r_e4 = route(0x00E4).expect("missing route for 0x00E4");
    assert_eq!((r_e4.direction, r_e4.selector), (Direction::C2s, Some(3)));
    assert!(is_legal(0x00E4, Direction::C2s, ConnState::World));
    assert!(!is_legal(0x00E4, Direction::C2s, ConnState::CharacterSelect));

    let r_15b = route(0x015B).expect("missing route for 0x015B");
    assert_eq!((r_15b.direction, r_15b.selector), (Direction::S2c, None));
    assert!(is_legal(0x015B, Direction::S2c, ConnState::World));
    assert!(!is_legal(0x015B, Direction::S2c, ConnState::CharacterSelect));

    let r_15a = route(0x015A).expect("missing route for 0x015A");
    assert_eq!((r_15a.direction, r_15a.selector), (Direction::C2s, Some(3)));
    assert!(is_legal(0x015A, Direction::C2s, ConnState::World));
}

#[test]
fn target_player_resurrect_cast_is_empty_c2s_frame() {
    let (bits, raw) = encode_bits(&TargetPlayerResurrectCast {});
    assert_eq!((bits, raw.as_slice()), (0, &[][..]));
    assert_eq!(
        AnyMessage::decode(TargetPlayerResurrectCast::OPCODE, &[]).unwrap(),
        AnyMessage::TargetPlayerResurrectCast(TargetPlayerResurrectCast {})
    );
}

#[test]
fn caster_resurrected_player_has_stock_243_bit_layout() {
    let msg = CasterResurrectedPlayer {
        caster_unit_id: 0x0123_4567,
        world_or_spell_id: 30_330,
        unknown_08: 0x89AB_CDEF,
        unknown_0c: -125.5,
        unknown_10: 42.25,
        unknown_14: 1024.75,
        unknown_18: -1.5,
        unknown_1c: 0.25,
        unknown_20: true,
    };

    let (bits, raw) = encode_bits(&msg);
    assert_eq!(bits, 243);
    assert_eq!(raw.len(), 31);

    let mut expected = Vec::new();
    let mut cur = 0;
    pack_lsb_field(&mut expected, &mut cur, msg.caster_unit_id as u64, 32);
    pack_lsb_field(&mut expected, &mut cur, msg.world_or_spell_id as u64, 18);
    pack_lsb_field(&mut expected, &mut cur, msg.unknown_08 as u64, 32);
    pack_lsb_field(&mut expected, &mut cur, msg.unknown_0c.to_bits() as u64, 32);
    pack_lsb_field(&mut expected, &mut cur, msg.unknown_10.to_bits() as u64, 32);
    pack_lsb_field(&mut expected, &mut cur, msg.unknown_14.to_bits() as u64, 32);
    pack_lsb_field(&mut expected, &mut cur, msg.unknown_18.to_bits() as u64, 32);
    pack_lsb_field(&mut expected, &mut cur, msg.unknown_1c.to_bits() as u64, 32);
    pack_lsb_field(&mut expected, &mut cur, 1, 1);
    assert_eq!(cur, 243);
    assert_eq!(raw, expected);

    assert_eq!(
        AnyMessage::decode(CasterResurrectedPlayer::OPCODE, &raw).unwrap(),
        AnyMessage::CasterResurrectedPlayer(msg)
    );

    let msg_false = CasterResurrectedPlayer {
        caster_unit_id: 99,
        world_or_spell_id: 42840,
        unknown_08: 0,
        unknown_0c: 0.0,
        unknown_10: 0.0,
        unknown_14: 0.0,
        unknown_18: 0.0,
        unknown_1c: 0.0,
        unknown_20: false,
    };
    let (bits_f, raw_f) = encode_bits(&msg_false);
    assert_eq!(bits_f, 243);
    assert_eq!(raw_f[30] & 0x04, 0, "bit 242 (byte 30 bit 2) is clear when unknown_20 is false");
    assert_eq!(
        AnyMessage::decode(CasterResurrectedPlayer::OPCODE, &raw_f).unwrap(),
        AnyMessage::CasterResurrectedPlayer(msg_false)
    );
}

#[test]
fn resurrect_request_caster_location_type_4_round_trips() {
    let req = ResurrectRequest { unit_id: 0x0234_D101, rez_type: 4, value: 0 };
    let (bits, raw) = encode_bits(&req);
    assert_eq!(bits, 71);
    assert_eq!(raw.len(), 9);
    assert_eq!(
        AnyMessage::decode(ResurrectRequest::OPCODE, &raw).unwrap(),
        AnyMessage::ResurrectRequest(req)
    );
}
