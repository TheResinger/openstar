//! Golden-byte tests for the 25 tradeskill, crafting, rune, achievement-list and held-key messages
//! (0x0856, 0x0860, 0x085F, 0x085E, 0x0861, 0x084C, 0x0854, 0x0853, 0x085D, 0x00AE, 0x00AF, 0x0857, 0x0858,
//! 0x084E, 0x0852, 0x0851, 0x084A, 0x0850, 0x084F, 0x084D, 0x0859, 0x085A, 0x085B, 0x085C, 0x00E3).
//!
//! The expected bytes are packed here by an independent LSB-first bit packer straight from the layouts
//! read from the client's readers and writers (specs in `spec/protocol/`; widths in bits, no alignment, "raw N bytes" = N*8 bits written byte by byte,
//! f32 = its 32 IEEE-754 bits); the crate's encoder and schema are only the thing under test.

use openstar_wire::*;
use std::fmt::Debug;

/// LSB-first bit stream: an n-bit value takes the next n bits, bit 0 first, no padding between fields.
struct Bits {
    buf: Vec<u8>,
    bit: usize,
}

impl Bits {
    fn new() -> Self {
        Bits { buf: Vec::new(), bit: 0 }
    }
    fn put(&mut self, v: u64, n: u32) -> &mut Self {
        for i in 0..n {
            if self.bit / 8 >= self.buf.len() {
                self.buf.push(0);
            }
            if (v >> i) & 1 == 1 {
                self.buf[self.bit / 8] |= 1 << (self.bit % 8);
            }
            self.bit += 1;
        }
        self
    }
    fn u32(&mut self, v: u32) -> &mut Self {
        self.put(v as u64, 32)
    }
    fn u64(&mut self, v: u64) -> &mut Self {
        self.put(v, 64)
    }
    fn f32(&mut self, v: f32) -> &mut Self {
        self.put(v.to_bits() as u64, 32)
    }
    /// Raw bytes at the current bit offset: each byte LSB-first, 8 bits.
    fn raw(&mut self, bytes: &[u8]) -> &mut Self {
        for b in bytes {
            self.put(*b as u64, 8);
        }
        self
    }
    /// A raw u32 array: each u32 as its four little-endian bytes.
    fn raw_u32s(&mut self, vs: &[u32]) -> &mut Self {
        for v in vs {
            self.raw(&v.to_le_bytes());
        }
        self
    }
}

fn golden<M: Message + Clone + PartialEq + Debug>(op: u16, msg: M, exp: &Bits) {
    assert_eq!(M::OPCODE, op, "opcode");
    let mut w = BitWriter::new();
    msg.encode(&mut w).expect("encode");
    assert_eq!(w.as_bytes(), &exp.buf[..], "encoded bytes");
    let any = AnyMessage::decode(op, &exp.buf).expect("AnyMessage::decode");
    assert!(format!("{any:?}").contains(&format!("{msg:?}")), "AnyMessage decoded differently: {any:?}");
    let mut r = BitReader::new(&exp.buf);
    let back = M::decode(&mut r).expect("decode");
    assert_eq!(back, msg, "decoded message");
}

// ---------------------------------------------------------------- shared nested structures

/// 0x0860 body: u32 x5 then ten u32 (raw 40 bytes) = 480 bits.
fn record(t: u32) -> TradeskillRecord {
    let mut talent_ids = [0u32; 10];
    for (i, v) in talent_ids.iter_mut().enumerate() {
        *v = 0x8000_0000 + (i as u32) * 7 + t;
    }
    TradeskillRecord {
        tradeskill_id: 13 + t,
        xp: 0xDEAD_0000 + t,
        flags: 0x8000_0001 + t,
        word3: 0xC0DE_0003 + t,
        talent_points: 0x0123_4567 + t,
        talent_ids,
    }
}

fn record_bits(b: &mut Bits, t: u32) {
    b.u32(13 + t).u32(0xDEAD_0000 + t).u32(0x8000_0001 + t).u32(0xC0DE_0003 + t).u32(0x0123_4567 + t);
    let mut raw = Vec::new();
    for i in 0..10u32 {
        raw.push(0x8000_0000 + i * 7 + t);
    }
    b.raw_u32s(&raw);
}

fn coord(t: u32) -> SchematicCoordinate {
    SchematicCoordinate { schematic_id: 7006 - t, x: 1234.5678 + t as f32, y: -0.1875 - t as f32 }
}

/// {u32 schematic, f32 x, f32 y} = 96 bits.
fn coord_bits(b: &mut Bits, t: u32) {
    b.u32(7006 - t).f32(1234.5678 + t as f32).f32(-0.1875 - t as f32);
}

fn bonus(t: u32) -> TradeskillBonusEntry {
    TradeskillBonusEntry {
        slot: 6 + t,
        filter1: 0x8000_0010 + t,
        filter2: 0x20 + t,
        filter3: 0xFFFF_FFF0 + t,
        value: 0.75 + t as f32 * 0.125,
        int_value: 0x8000_0000 + 3 * t,
    }
}

/// {u32 slot, u32 f1, u32 f2, u32 f3, f32 value, u32 int} = 192 bits.
fn bonus_bits(b: &mut Bits, t: u32) {
    b.u32(6 + t).u32(0x8000_0010 + t).u32(0x20 + t).u32(0xFFFF_FFF0 + t).f32(0.75 + t as f32 * 0.125).u32(0x8000_0000 + 3 * t);
}

fn ach(t: u32) -> AchievementRecord {
    AchievementRecord {
        achievement_id: 0x7FFF - t as u16 * 0x111,
        value_a: 0x8000_0A00 + t,
        value_b: 0xBEEF_0000 + t,
        value_c: 0x8000_0000_1234_5678 + t as u64,
    }
}

/// {15 achievement, u32, u32, u64} = 143 bits.
fn ach_bits(b: &mut Bits, t: u32) {
    b.put(0x7FFF - t as u64 * 0x111, 15).u32(0x8000_0A00 + t).u32(0xBEEF_0000 + t).u64(0x8000_0000_1234_5678 + t as u64);
}

// ---------------------------------------------------------------- S2C

#[test]
fn x0856_professions_load() {
    // Two tradeskill records, three schematic ids, two coordinates, one bitset word.
    let mut b = Bits::new();
    b.u32(2);
    record_bits(&mut b, 0);
    record_bits(&mut b, 1);
    b.u32(3);
    b.raw_u32s(&[7006, 0x7FFF, 0xA000_0001]);
    b.u32(2);
    coord_bits(&mut b, 0);
    coord_bits(&mut b, 1);
    b.u32(1);
    b.raw_u32s(&[0x8000_0005]);
    b.u32(86_400);
    assert_eq!(b.bit, 32 + 2 * 480 + 32 + 3 * 32 + 32 + 2 * 96 + 32 + 32 + 32, "bit length");
    golden(
        0x0856,
        ProfessionsLoad {
            tradeskills: vec![record(0), record(1)],
            schematic_ids: vec![7006, 0x7FFF, 0xA000_0001],
            coordinates: vec![coord(0), coord(1)],
            crafted_bits: vec![0x8000_0005],
            relearn_cooldown_seconds: 86_400,
        },
        &b,
    );

    // One of each, to exercise the one-element path.
    let mut b = Bits::new();
    b.u32(1);
    record_bits(&mut b, 2);
    b.u32(1).raw_u32s(&[0x7FFF]);
    b.u32(1);
    coord_bits(&mut b, 2);
    b.u32(2).raw_u32s(&[0xFFFF_FFFF, 1]);
    b.u32(0xFFFF_FFFF);
    golden(
        0x0856,
        ProfessionsLoad {
            tradeskills: vec![record(2)],
            schematic_ids: vec![0x7FFF],
            coordinates: vec![coord(2)],
            crafted_bits: vec![0xFFFF_FFFF, 1],
            relearn_cooldown_seconds: 0xFFFF_FFFF,
        },
        &b,
    );

    // All empty: five zero counts/words, 20 bytes.
    let mut b = Bits::new();
    b.u32(0).u32(0).u32(0).u32(0).u32(0);
    assert_eq!(b.bit, 160);
    assert_eq!(b.buf, vec![0u8; 20]);
    golden(
        0x0856,
        ProfessionsLoad { tradeskills: vec![], schematic_ids: vec![], coordinates: vec![], crafted_bits: vec![], relearn_cooldown_seconds: 0 },
        &b,
    );
}

#[test]
fn x0860_profession_update() {
    let mut b = Bits::new();
    record_bits(&mut b, 5);
    assert_eq!(b.bit, 480, "0x0860 is 480 bits");
    assert_eq!(b.buf.len(), 60);
    golden(0x0860, ProfessionUpdate { record: record(5) }, &b);
}

#[test]
fn x085f_schematic_add_learned() {
    let mut b = Bits::new();
    b.u32(16).u32(7006).f32(-345.6789).f32(0.015625);
    assert_eq!(b.bit, 128);
    golden(0x085F, SchematicAddLearned { tradeskill_id: 16, schematic_id: 7006, x: -345.6789, y: 0.015625 }, &b);
}

#[test]
fn x085e_schematic_remove_learned() {
    let mut b = Bits::new();
    b.u32(0x8000_0011).u32(0x7FFF);
    assert_eq!(b.bit, 64);
    golden(0x085E, SchematicRemoveLearned { tradeskill_id: 0x8000_0011, schematic_id: 0x7FFF }, &b);
}

#[test]
fn x0861_tradeskill_relearn_cooldown() {
    let mut b = Bits::new();
    b.u32(0x8765_4321);
    assert_eq!(b.bit, 32);
    golden(0x0861, TradeskillRelearnCooldown { seconds: 0x8765_4321 }, &b);
}

#[test]
fn x084c_profession_modifiers() {
    for n in [0u32, 1, 3] {
        let mut b = Bits::new();
        b.u32(n);
        let mut entries = Vec::new();
        for t in 0..n {
            bonus_bits(&mut b, t);
            entries.push(bonus(t));
        }
        assert_eq!(b.bit, 32 + 192 * n as usize, "bit length, n = {n}");
        golden(0x084C, ProfessionModifiers { entries }, &b);
    }
}

fn craft_current(additives: [u32; 5]) -> CraftingCurrentCraft {
    CraftingCurrentCraft {
        schematic_id: 7006,
        packed_parameters: 0x8123_4567_89AB_CDEF,
        packed_groups: 0xA5C3_0F81,
        schematic_count: 0x8000_0003,
        additive_count: 2,
        additive_list_count: 0x4000_0005,
        additive_ids: additives,
        catalyst_item_id: 0x2ABCD,
        vector_x: 12.625,
        vector_y: -7.3125,
        radius_multiplier: 1.5,
        unused_44: 0.1,
        discovery_multiplier: 2.375,
    }
}

#[test]
fn x0854_crafting_current_craft() {
    let additives = [0x8000_0001, 2, 0xFFFF_FFFF, 0x0102_0304, 0];
    let mut b = Bits::new();
    b.put(7006, 15).u64(0x8123_4567_89AB_CDEF).u32(0xA5C3_0F81).u32(0x8000_0003).u32(2).u32(0x4000_0005);
    b.raw_u32s(&additives);
    b.put(0x2ABCD, 18).f32(12.625).f32(-7.3125).f32(1.5).f32(0.1).f32(2.375);
    assert_eq!(b.bit, 15 + 64 + 32 + 32 + 32 + 32 + 160 + 18 + 32 + 32 + 32 + 32 + 32, "bit length");
    golden(0x0854, craft_current(additives), &b);

    // Schematic id with the top bit of the 15-bit field set, and the "no craft" form.
    let mut c = craft_current([0; 5]);
    c.schematic_id = 0x7FFF;
    let mut b = Bits::new();
    b.put(0x7FFF, 15).u64(0x8123_4567_89AB_CDEF).u32(0xA5C3_0F81).u32(0x8000_0003).u32(2).u32(0x4000_0005);
    b.raw_u32s(&[0; 5]);
    b.put(0x2ABCD, 18).f32(12.625).f32(-7.3125).f32(1.5).f32(0.1).f32(2.375);
    golden(0x0854, c, &b);
}

#[test]
fn x0853_crafting_finish() {
    for returned in [vec![], vec![0x8000_0001u32], vec![17, 0, 0xFFFF_FFFF]] {
        let mut b = Bits::new();
        b.put(1, 1).put(7006, 15).put(0x2ABCD, 18).u32(0x1234_5678).u32(2).put(8, 4).u32(0x8000_0123).u32(returned.len() as u32);
        b.raw_u32s(&returned);
        assert_eq!(b.bit, 1 + 15 + 18 + 32 + 32 + 4 + 32 + 32 + 32 * returned.len(), "bit length");
        golden(
            0x0853,
            CraftingFinish {
                passed: true,
                crafted_schematic_id: 7006,
                crafted_item_id: 0x2ABCD,
                unknown_0c: 0x1234_5678,
                hot_cold: 2,
                direction: 8,
                earned_xp: 0x8000_0123,
                returned_item_ids: returned,
            },
            &b,
        );
    }
    // passed = false, schematic 0x7FFF, item with the top 18-bit bit
    let mut b = Bits::new();
    b.put(0, 1).put(0x7FFF, 15).put(0x3FFFF, 18).u32(0).u32(3).put(0xF, 4).u32(0).u32(0);
    golden(
        0x0853,
        CraftingFinish {
            passed: false,
            crafted_schematic_id: 0x7FFF,
            crafted_item_id: 0x3FFFF,
            unknown_0c: 0,
            hot_cold: 3,
            direction: 0xF,
            earned_xp: 0,
            returned_item_ids: vec![],
        },
        &b,
    );
}

#[test]
fn x085d_tradeskill_sigil_result() {
    for r in [0xAu8, 0xF, 1, 0] {
        let mut b = Bits::new();
        b.put(r as u64, 4);
        assert_eq!(b.bit, 4);
        golden(0x085D, TradeskillSigilResult { result: r }, &b);
    }
}

#[test]
fn x00ae_achievement_list() {
    for n in [0u32, 1, 3] {
        let mut b = Bits::new();
        b.u32(n);
        let mut achievements = Vec::new();
        for t in 0..n {
            ach_bits(&mut b, t);
            achievements.push(ach(t));
        }
        assert_eq!(b.bit, 32 + 143 * n as usize, "bit length, n = {n}");
        golden(0x00AE, AchievementList { achievements }, &b);
    }
}

#[test]
fn x00af_achievement_update() {
    for (flag, n) in [(true, 0u32), (false, 1), (true, 3)] {
        let mut b = Bits::new();
        b.put(flag as u64, 1).u32(n);
        let mut achievements = Vec::new();
        for t in 0..n {
            ach_bits(&mut b, t);
            achievements.push(ach(t));
        }
        assert_eq!(b.bit, 1 + 32 + 143 * n as usize, "bit length, n = {n}");
        golden(0x00AF, AchievementUpdate { flag, achievements }, &b);
    }
}

// ---------------------------------------------------------------- C2S

#[test]
fn x0857_tradeskill_learn() {
    let mut b = Bits::new();
    b.u32(20).u32(0x8000_000D);
    assert_eq!(b.bit, 64);
    golden(0x0857, TradeskillLearn { learn_tradeskill_id: 20, drop_tradeskill_id: 0x8000_000D }, &b);
}

#[test]
fn x0858_tradeskill_reset_talents() {
    let mut b = Bits::new();
    b.u32(0x8000_0016);
    assert_eq!(b.bit, 32);
    golden(0x0858, TradeskillResetTalents { tradeskill_id: 0x8000_0016 }, &b);
}

#[test]
fn x084e_tradeskill_pick_talent() {
    let mut b = Bits::new();
    b.u32(13).u32(9).u32(0xC000_0041);
    assert_eq!(b.bit, 96);
    golden(0x084E, TradeskillPickTalent { tradeskill_id: 13, tier_index: 9, talent_id: 0xC000_0041 }, &b);
}

#[test]
fn x0852_crafting_craft_item() {
    let mut b = Bits::new();
    b.u32(0x8000_0001).u32(0x1234_5678).u32(7006).u32(0xFFFF_0003);
    assert_eq!(b.bit, 128);
    golden(
        0x0852,
        CraftingCraftItem { cast_token: 0x8000_0001, station_unit_id: 0x1234_5678, schematic_id: 7006, count: 0xFFFF_0003 },
        &b,
    );
}

#[test]
fn x0851_crafting_craft_item_catalyst() {
    let mut b = Bits::new();
    b.u32(0x8000_0001).u32(0x1234_5678).u32(7006).u32(5).put(0x2ABCD, 18);
    assert_eq!(b.bit, 128 + 18);
    golden(
        0x0851,
        CraftingCraftItemCatalyst {
            cast_token: 0x8000_0001,
            station_unit_id: 0x1234_5678,
            schematic_id: 7006,
            count: 5,
            catalyst_item_id: 0x2ABCD,
        },
        &b,
    );
}

#[test]
fn x084a_crafting_additive() {
    let mut b = Bits::new();
    b.u32(0xA000_0007).put(0x3FFFF, 18).put(0x20001, 18);
    assert_eq!(b.bit, 32 + 18 + 18);
    golden(0x084A, CraftingAdditive { station_unit_id: 0xA000_0007, additive_item_id: 0x3FFFF, catalyst_item_id: 0x20001 }, &b);
}

#[test]
fn x0850_crafting_complete() {
    let mut b = Bits::new();
    b.u32(0x8000_0042).u32(0x0BAD_F00D).u32(7006);
    assert_eq!(b.bit, 96);
    golden(0x0850, CraftingComplete { cast_token: 0x8000_0042, station_unit_id: 0x0BAD_F00D, schematic_id: 7006 }, &b);
}

#[test]
fn x084f_crafting_complete_circuit() {
    for deltas in [vec![], vec![0x8000_0001u32], vec![1, 0xFFFF_FFFF, 0x0102_0304]] {
        let mut b = Bits::new();
        b.u32(0x8000_0042).u32(0x0BAD_F00D).u32(7006);
        b.u64(0x8000_0000_DEAD_BEEF).put(0x2ABCD, 18).u32((-123_456i32) as u32).put(deltas.len() as u64, 3);
        b.raw_u32s(&deltas);
        assert_eq!(b.bit, 96 + 64 + 18 + 32 + 3 + 32 * deltas.len(), "bit length");
        golden(
            0x084F,
            CraftingCompleteCircuit {
                cast_token: 0x8000_0042,
                station_unit_id: 0x0BAD_F00D,
                schematic_id: 7006,
                packed_socket_properties: 0x8000_0000_DEAD_BEEF,
                power_core_item_id: 0x2ABCD,
                ap_sp_split_delta: -123_456,
                charge_deltas: deltas,
            },
            &b,
        );
    }
    // A positive split and the maximum 3-bit count (7).
    let deltas: Vec<u32> = (0..7).map(|i| 0x8000_0000 + i).collect();
    let mut b = Bits::new();
    b.u32(1).u32(2).u32(3).u64(4).put(5, 18).u32(0x7FFF_FFFF).put(7, 3);
    b.raw_u32s(&deltas);
    golden(
        0x084F,
        CraftingCompleteCircuit {
            cast_token: 1,
            station_unit_id: 2,
            schematic_id: 3,
            packed_socket_properties: 4,
            power_core_item_id: 5,
            ap_sp_split_delta: i32::MAX,
            charge_deltas: deltas,
        },
        &b,
    );
}

#[test]
fn x084d_crafting_abandon() {
    let b = Bits::new();
    assert_eq!(b.buf.len(), 0);
    golden(0x084D, CraftingAbandon {}, &b);
}

#[test]
fn x0859_rune_slot_add() {
    for flag in [true, false] {
        let mut b = Bits::new();
        b.u64(0x8000_0000_0000_00A5).put(flag as u64, 1).put(0x1D, 5);
        assert_eq!(b.bit, 70);
        golden(0x0859, RuneSlotAdd { item_guid: 0x8000_0000_0000_00A5, flag, value: 0x1D }, &b);
    }
}

#[test]
fn x085a_rune_slot_clear() {
    for (a, c) in [(true, false), (false, true), (true, true)] {
        let mut b = Bits::new();
        b.u64(0xFEDC_BA98_7654_3210).u32(7).put(a as u64, 1).put(c as u64, 1);
        assert_eq!(b.bit, 98);
        golden(0x085A, RuneSlotClear { item_guid: 0xFEDC_BA98_7654_3210, slot_index: 7, flag_a: a, flag_b: c }, &b);
    }
}

#[test]
fn x085b_rune_install() {
    for runes in [vec![], vec![0x8000_0001u32], vec![0x8000_0001, 7, 0xFFFF_FFFF]] {
        let mut b = Bits::new();
        b.u64(0x0123_4567_89AB_CDEF).u32(runes.len() as u32);
        b.raw_u32s(&runes);
        assert_eq!(b.bit, 64 + 32 + 32 * runes.len());
        golden(0x085B, RuneInstall { item_guid: 0x0123_4567_89AB_CDEF, rune_item_ids: runes }, &b);
    }
}

#[test]
fn x085c_rune_slot_reroll() {
    let mut b = Bits::new();
    b.u64(0x8000_0000_0000_0001).u32(0x8000_0003).put(0x1F, 5);
    assert_eq!(b.bit, 64 + 32 + 5);
    golden(0x085C, RuneSlotReroll { item_guid: 0x8000_0000_0000_0001, slot_index: 0x8000_0003, value: 0x1F }, &b);
}

#[test]
fn x00e3_held_key_report() {
    for held in [true, false] {
        let mut b = Bits::new();
        b.put(held as u64, 1);
        assert_eq!(b.bit, 1);
        golden(0x00E3, HeldKeyReport { held }, &b);
    }
}
