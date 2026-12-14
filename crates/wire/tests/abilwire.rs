//! Golden bytes for the ability, action-bar and AMP messages, written from the layouts read from the client's own
//! reader or writer of each message (specs in `spec/protocol/`) with a bit packer of this file, independent of the generated
//! codec: widths in bits, LSB first, no alignment. Every C2S message decodes from the bytes a client writes; every S2C
//! message encodes to the bytes the client's reader expects (and back).

use openstar_wire::frame::{decode_payload, encode_payload};
use openstar_wire::*;

/// Pack (value, width) pairs LSB first.
fn bits(fields: &[(u64, u32)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    for &(v, n) in fields {
        for i in 0..n {
            if pos / 8 >= out.len() {
                out.push(0u8);
            }
            if (v >> i) & 1 == 1 {
                out[pos / 8] |= 1 << (pos % 8);
            }
            pos += 1;
        }
    }
    out
}

fn both<M: Message + PartialEq + std::fmt::Debug>(m: &M, golden: &[u8]) {
    assert_eq!(encode_payload(m).unwrap(), golden, "{m:?} encodes to the client's layout");
    assert_eq!(&decode_payload::<M>(golden).unwrap(), m, "and decodes back");
}

#[test]
fn c2s_ability_button_0x04db() {
    // 16 ability-list index, 32 target unit, 1 pressed (writer FUN_140093580)
    both(&AbilityButton { ability_index: 0x0123, target_unit_id: 0x0101_0203, pressed: true }, &bits(&[(0x0123, 16), (0x0101_0203, 32), (1, 1)]));
    both(&AbilityButton { ability_index: 7, target_unit_id: 0, pressed: false }, &bits(&[(7, 16), (0, 32), (0, 1)]));
}

#[test]
fn c2s_cast_ability_slot_0x009a() {
    // 32 cast id, 16 ability-list index, 32 target unit, 1 flag
    both(&CastAbilitySlot { client_cast_id: 9, slot: 4, target_unit_id: 0x55, unknown_c: true }, &bits(&[(9, 32), (4, 16), (0x55, 32), (1, 1)]));
}

#[test]
fn c2s_request_action_set_changes_0x00b1() {
    // 4 n1 (12), n1 x 32 ids; 3 spec; 5 n2, n2 x {18 base, 8 tier}; 7 n3, n3 x 16 AMP (writer FUN_14008a9f0)
    let ids = [18309u32, 38017, 37968, 18359, 19778, 0, 0, 0, 0, 0, 0, 0];
    let mut f: Vec<(u64, u32)> = vec![(12, 4)];
    f.extend(ids.iter().map(|&i| (i as u64, 32)));
    f.push((1, 3));
    f.extend([(2, 5), (38017, 18), (3, 8), (18359, 18), (2, 8)]);
    f.extend([(3, 7), (35, 16), (36, 16), (37, 16)]);
    let m = RequestActionSetChanges {
        slot_ids: ids.to_vec(),
        spec_index: 1,
        tiers: vec![ActionSetTierRequest { spell4_base_id: 38017, tier: 3 }, ActionSetTierRequest { spell4_base_id: 18359, tier: 2 }],
        amp_ids: vec![35, 36, 37],
    };
    both(&m, &bits(&f));
}

#[test]
fn c2s_spec_amp_and_breakout_requests() {
    both(&SetSpec { spec_index: 1 }, &bits(&[(1, 3)]));
    both(&CommitAmpSpec { amp_ids: vec![35, 36] }, &bits(&[(2, 7), (35, 16), (36, 16)]));
    // 3 spec, 3 respec type (0 Full, 1 Section, 2 Single), 32 id
    both(&RespecAmps { spec_index: 0, respec_type: 2, id: 40 }, &bits(&[(0, 3), (2, 3), (40, 32)]));
    both(&RespecAmps { spec_index: 1, respec_type: 1, id: 3 }, &bits(&[(1, 3), (1, 3), (3, 32)]));
    // u8 released, u8 held (1 Up, 2 Down, 4 Left, 8 Right)
    both(&StunBreakoutInput { released_mask: 4, held_mask: 8 }, &bits(&[(4, 8), (8, 8)]));
    // 3-bit direction 1 F, 2 B, 3 L, 4 R
    both(&KnockdownBreak { direction: 3 }, &bits(&[(3, 3)]));
    both(&Dash { direction: 4 }, &bits(&[(4, 3)]));
    both(&ActionBarShortcutSet { slot: 47, shortcut_type: 4, object_id: 18309, action_set_index: 1 }, &bits(&[(47, 6), (4, 4), (18309, 32), (1, 3)]));
    both(&TargetUnitChanged { target_unit_id: 0x0101_0999 }, &bits(&[(0x0101_0999, 32)]));
}

#[test]
fn s2c_spec_changed_0x0175_and_amp_messages() {
    // 3 spec, 32 result (CodeEnumSpecError)
    both(&SpecChanged { spec_index: 1, result: 0 }, &bits(&[(1, 3), (0, 32)]));
    both(&SpecChanged { spec_index: 2, result: 5 }, &bits(&[(2, 3), (5, 32)]));
    // 3 spec, 7 n, n x 16
    both(&AmpList { spec_index: 1, amp_ids: vec![35, 40] }, &bits(&[(1, 3), (2, 7), (35, 16), (40, 16)]));
    both(&AmpList { spec_index: 0, amp_ids: vec![] }, &bits(&[(0, 3), (0, 7)]));
    // s16, sign-extended by the client
    both(&AmpPowerUpdate { power_bonus: -3 }, &bits(&[((-3i16) as u16 as u64, 16)]));
    both(&AmpPowerUpdate { power_bonus: 0 }, &bits(&[(0, 16)]));
    // 7 n, n x 8 spec, n x 8 LAS result
    both(&AmpRespecResult { spec_indexes: vec![0], results: vec![1] }, &bits(&[(1, 7), (0, 8), (1, 8)]));
    both(&AmpRespecResult { spec_indexes: vec![0, 1], results: vec![1, 25] }, &bits(&[(2, 7), (0, 8), (1, 8), (1, 8), (25, 8)]));
    assert!(encode_payload(&AmpRespecResult { spec_indexes: vec![0, 1], results: vec![1] }).is_err(), "the two arrays share one count");
    // u8 required directions
    both(&StunBreakoutDirection { required_mask: 2 }, &bits(&[(2, 8)]));
    // 18 spell, 3 owner type, 32 owner id, 1 add
    both(&ContextSpellShortcut { spell4_id: 46073, owner_type: 2, owner_id: 7001, add: true }, &bits(&[(46073, 18), (2, 3), (7001, 32), (1, 1)]));
}

#[test]
fn s2c_ability_update_spec_4_and_action_set_with_clears() {
    // 18 base, 4 tier, 3 spec (4 = every spec), 1 known
    both(&AbilityUpdate { spell4_base_id: 18359, tier: 1, spec_index: 4, known: true }, &bits(&[(18359, 18), (1, 4), (4, 3), (1, 1)]));
    both(&AbilityUpdate { spell4_base_id: 21806, tier: 0, spec_index: 0, known: false }, &bits(&[(21806, 18), (0, 4), (0, 3), (0, 1)]));
    // 3 set, 2 flags (bit 0 unlocked), 6 result, 6 n, n x {4 type, {9 location, 32 slot}, 32 object}
    let e = |t: u8, slot: u32, id: u32| ActionSetEntry { shortcut_type: t, location: ItemLocation { location: 4, slot }, object_id: id };
    let m = ActionSet { action_set_index: 1, set_flags: 1, result: 13, entries: vec![e(4, 0, 18309), e(0, 1, 0)] };
    let g = bits(&[(1, 3), (1, 2), (13, 6), (2, 6), (4, 4), (4, 9), (0, 32), (18309, 32), (0, 4), (4, 9), (1, 32), (0, 32)]);
    both(&m, &g);
    // 0x01A0: 32 n, n x {18 base, 4 tier, 3 spec}
    both(
        &AbilityBook { entries: vec![AbilityBookEntry { spell4_base_id: 18309, tier: 2, spec_index: 0 }, AbilityBookEntry { spell4_base_id: 18309, tier: 1, spec_index: 1 }] },
        &bits(&[(2, 32), (18309, 18), (2, 4), (0, 3), (18309, 18), (1, 4), (1, 3)]),
    );
    both(&StanceChanged { stance_index: 0 }, &bits(&[(0, 2)]));
}
