//! Golden-byte tests for the 60 Path messages (Soldier / Settler / Scientist / Explorer) and 0x0099.
//!
//! The expected bytes are packed here by an independent LSB-first bit packer straight from the layouts
//! read from the client's readers and writers (WildStar64.exe, read-only Ghidra, 2026-11-16; specs in `spec/protocol/`).
//! Widths are bits, LSB-first, no alignment. Arrays: `u32 n, n x u32` is a 32-bit count followed by n 32-bit values.
//! The crate's encoder and decoder are only the things under test. Each test quotes the layout it pins.

use openstar_wire::route::{route, ConnState};
use openstar_wire::*;
use std::fmt::Debug;

const S2C: Direction = Direction::S2c;
const C2S: Direction = Direction::C2s;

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
        assert!(n == 64 || v >> n == 0, "test value {v:#x} does not fit {n} bits");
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
    /// f32: 32 bits, the IEEE-754 bit pattern.
    fn f32(&mut self, v: f32) -> &mut Self {
        self.put(v.to_bits() as u64, 32)
    }
    /// Wide string: 1-bit long flag, 7- or 15-bit unit count, then the UTF-16 units (no terminator).
    fn wstring(&mut self, s: &str) -> &mut Self {
        let units: Vec<u16> = s.encode_utf16().collect();
        if units.len() <= 127 {
            self.put(0, 1).put(units.len() as u64, 7);
        } else {
            self.put(1, 1).put(units.len() as u64, 15);
        }
        for u in units {
            self.put(u as u64, 16);
        }
        self
    }
    /// `u32 n, n x u32`: a 32-bit ELEMENT count, then n 32-bit values.
    fn u32_list(&mut self, xs: &[u32]) -> &mut Self {
        self.put(xs.len() as u64, 32);
        for x in xs {
            self.put(*x as u64, 32);
        }
        self
    }
}

/// encode == expected bytes; decode(expected bytes) == value with only pad bits left; AnyMessage::decode agrees; a
/// payload cut by one byte does not decode; the route is a world message in the right envelope.
fn golden<M>(op: u16, dir: Direction, msg: M, exp: &Bits)
where
    M: Message + Clone + PartialEq + Debug + Into<AnyMessage>,
{
    assert_eq!(M::OPCODE, op, "opcode");
    assert_eq!(M::DIRECTION, dir, "{} direction", M::NAME);
    let rt = route(op).expect("route");
    assert_eq!((rt.name, rt.direction, rt.states), (M::NAME, dir, &[ConnState::World][..]), "route");
    if dir == C2S {
        // senders-world.tsv: every Path request leaves through FUN_1403f4900 (0x038C selector 3)
        assert_eq!((rt.carriers, rt.selector), (&[0x038Cu16][..], Some(3)), "{} carrier", M::NAME);
        assert!(rt.client_writes && !rt.client_reads);
    } else {
        assert_eq!((rt.carriers, rt.selector), (&[0x03DCu16][..], None), "{} carrier", M::NAME);
        assert!(rt.client_reads && !rt.client_writes);
    }
    assert_eq!(exp.buf.len(), exp.bit.div_ceil(8), "packer");

    let mut w = BitWriter::new();
    msg.encode(&mut w).expect("encode");
    assert_eq!(w.bit_len(), exp.bit, "{} encoded bit length", M::NAME);
    assert_eq!(w.as_bytes(), &exp.buf[..], "{} encoded bytes", M::NAME);

    let any = AnyMessage::decode(op, &exp.buf).expect("AnyMessage::decode");
    assert_eq!(any, msg.clone().into(), "{} AnyMessage decoded differently", M::NAME);

    let mut r = BitReader::new(&exp.buf);
    let back = M::decode(&mut r).expect("decode");
    r.finish().expect("only pad bits after the message");
    assert_eq!(r.bit_pos(), exp.bit, "{} decoded bit length", M::NAME);
    assert_eq!(back, msg, "{} decoded message", M::NAME);

    if let Some((_, cut)) = exp.buf.split_last() {
        assert!(M::decode(&mut BitReader::new(cut)).is_err(), "{} decoded a truncated payload", M::NAME);
    }
}

fn ws(s: &str) -> WString {
    WString::from(s)
}

// ---------------------------------------------------------------- the packer itself, against bytes worked by hand

/// Anchors the test packer (and with it every expectation below) to byte literals worked out on paper.
#[test]
fn packer_matches_hand_worked_bytes() {
    let mut b = Bits::new();
    b.put(5, 3).put(1, 1);
    assert_eq!(b.buf, [0x0D]);

    // 0x06B2 "3 path, 1 pay bypass": path 3 in bits 0-2, the flag in bit 3.
    let mut b = Bits::new();
    b.put(3, 3).put(1, 1);
    assert_eq!(b.buf, [0x0B]);
    golden(0x06B2, C2S, PathChangeRequest { path: 3, pay_bypass: true }, &b);

    // 0x06BE "8 result, 4 unlocked mask": 163 (Path_InsufficientFunds) then mask 0b1010.
    let mut b = Bits::new();
    b.put(163, 8).put(0b1010, 4);
    assert_eq!(b.buf, [0xA3, 0x0A]);
    golden(0x06BE, S2C, PathUnlockResult { result: 163, unlocked_mask: 0b1010 }, &b);

    // 0x06B9 "14 clue, u32 n, n x u32 unit": clue 1, ONE unit 0x04030201. The count (1) starts at bit 14, the unit
    // at bit 46; 78 bits = 10 bytes. A byte count would have put 4 where the 1 is.
    let mut b = Bits::new();
    b.put(1, 14).u32_list(&[0x0403_0201]);
    assert_eq!(b.buf, [0x01, 0x40, 0x00, 0x00, 0x00, 0x40, 0x80, 0xC0, 0x00, 0x01]);
    golden(0x06B9, S2C, ScavengerClueUnits { clue_id: 1, unit_ids: vec![0x0403_0201] }, &b);

    // 0x0672 "14 improvement group, wstring player name": group 1, "A" = flag 0 (bit 14), length 1 (bits 15-21),
    // unit 0x0041 (bits 22-37); 38 bits = 5 bytes.
    let mut b = Bits::new();
    b.put(1, 14).wstring("A");
    assert_eq!(b.buf, [0x01, 0x80, 0x40, 0x10, 0x00]);
    golden(0x0672, S2C, SettlerImprovementUsed { group_id: 1, player_name: ws("A") }, &b);
}

// ---------------------------------------------------------------- core: state, xp, change and unlock, episodes

/// Layout: "0x06BC | S2C | 3 path, 4 x u32 xp, 4 unlocked mask, f32 last-change days" (reader FUN_14008d480).
#[test]
fn golden_06bc_path_initialization() {
    // "A character that has never changed path: send a large negative (for example -365.0), not 0."
    assert_eq!((-365.0f32).to_bits(), 0xC3B6_8000);
    let xp = [0x8000_0001u32, 30, 0xFFFF_FFFF, 0x1234_5678];
    let mut b = Bits::new();
    b.put(5, 3);
    for x in xp {
        b.put(x as u64, 32);
    }
    b.put(0b1011, 4).f32(-365.0);
    assert_eq!(b.bit, 3 + 128 + 4 + 32);
    golden(
        0x06BC,
        S2C,
        PathInitialization { active_path: 5, path_xp: xp, unlocked_paths: 0b1011, last_change_days: -365.0 },
        &b,
    );

    // Explorer with only its own path unlocked, last change just inside "no cooldown" (<= -1800/86400 days).
    let mut b = Bits::new();
    b.put(3, 3).put(0, 32).put(0, 32).put(0, 32).put(13350, 32).put(0b1000, 4).f32(-0.0209);
    golden(
        0x06BC,
        S2C,
        PathInitialization { active_path: 3, path_xp: [0, 0, 0, 13350], unlocked_paths: 0b1000, last_change_days: -0.0209 },
        &b,
    );
}

/// Layout: "0x06B4 | S2C | empty" (reader FUN_14007d8e0).
#[test]
fn golden_06b4_path_refresh() {
    golden(0x06B4, S2C, PathRefresh {}, &Bits::new());
}

/// The mission record of 0x06B5 / 0x06BB (reader FUN_14008d580): "15 mission_id, 1 complete, 32 progress, 32 state".
fn mission(i: u32) -> PathMissionRecord {
    PathMissionRecord {
        mission_id: 0x4001 + i as u16,
        complete: i % 2 == 0,
        progress: 0x8000_0000 | (i * 0x0101),
        // bit 30 = scavenger hunt started, bit 0 = started / revealed
        state: 0x4000_0000 | (i & 1),
    }
}

fn mission_bits(b: &mut Bits, i: u32) {
    b.put(0x4001 + i as u64, 15).put((i % 2 == 0) as u64, 1);
    b.put(0x8000_0000 | (i as u64 * 0x0101), 32).put(0x4000_0000 | (i as u64 & 1), 32);
}

/// Layout: "0x06B5 | S2C | 14 episode, u16 n, n x {15 mission, 1 complete, u32 progress, u32 state}"
/// (reader FUN_14008d770). The count is 16 bits here.
#[test]
fn golden_06b5_path_episode_snapshot() {
    for n in [0u32, 1, 3] {
        let mut b = Bits::new();
        b.put(0x2A51, 14).put(n as u64, 16);
        for i in 0..n {
            mission_bits(&mut b, i);
        }
        assert_eq!(b.bit, 14 + 16 + 80 * n as usize);
        golden(0x06B5, S2C, PathEpisodeSnapshot { episode_id: 0x2A51, missions: (0..n).map(mission).collect() }, &b);
    }
}

/// Layout: "0x06BF | S2C | 15 zone (unread), 14 episode" (reader FUN_14008d850).
#[test]
fn golden_06bf_path_set_current_episode() {
    let mut b = Bits::new();
    b.put(0x5A5A, 15).put(0x3FFE, 14);
    golden(0x06BF, S2C, PathSetCurrentEpisode { zone_id: 0x5A5A, episode_id: 0x3FFE }, &b);
    // "Leaving to a zone without an episode: 0x06BF {zone, 0}."
    let mut b = Bits::new();
    b.put(0x7FFF, 15).put(0, 14);
    golden(0x06BF, S2C, PathSetCurrentEpisode { zone_id: 0x7FFF, episode_id: 0 }, &b);
}

/// The 0x06BA record (reader FUN_14008d600): the mission record, then "3 reason, 32 group".
fn unlock(i: u32) -> PathMissionUnlockRecord {
    PathMissionUnlockRecord {
        mission_id: 0x7FF0 + i as u16,
        complete: i == 1,
        progress: 0xC000_0001 + i,
        state: 0x8000_0001 ^ i,
        reason: [1, 6, 5][i as usize],
        group: 0x8000_0000 + i * 7,
    }
}

fn unlock_bits(b: &mut Bits, i: u32) {
    b.put(0x7FF0 + i as u64, 15).put((i == 1) as u64, 1);
    b.put(0xC000_0001 + i as u64, 32).put(0x8000_0001 ^ i as u64, 32);
    b.put([1, 6, 5][i as usize], 3).put(0x8000_0000 + i as u64 * 7, 32);
}

/// Layout: "0x06BA | S2C | u32 n, n x {15 mission, 1 complete, u32 progress, u32 state, 3 reason, u32 group}"
/// (reader FUN_14008d6b0). The count is 32 bits here.
#[test]
fn golden_06ba_path_missions_unlocked() {
    for n in [0u32, 1, 3] {
        let mut b = Bits::new();
        b.put(n as u64, 32);
        for i in 0..n {
            unlock_bits(&mut b, i);
        }
        assert_eq!(b.bit, 32 + 115 * n as usize);
        golden(0x06BA, S2C, PathMissionsUnlocked { missions: (0..n).map(unlock).collect() }, &b);
    }
    // "0x06BA for the missions that unlock on arrival: {id, 0, 0, state, reason 1, group 0}"
    let mut b = Bits::new();
    b.put(1, 32).put(1234, 15).put(0, 1).put(0, 32).put(1, 32).put(1, 3).put(0, 32);
    let rec = PathMissionUnlockRecord { mission_id: 1234, complete: false, progress: 0, state: 1, reason: 1, group: 0 };
    golden(0x06BA, S2C, PathMissionsUnlocked { missions: vec![rec] }, &b);
}

/// Layout: "0x06BB | S2C | 15 mission, 1 complete, u32 progress, u32 state" (reader FUN_14008d580).
#[test]
fn golden_06bb_path_mission_update() {
    let mut b = Bits::new();
    b.put(0x6ABC, 15).put(1, 1).put(0x8000_007F, 32).put(0x4000_0000, 32);
    assert_eq!(b.bit, 80);
    golden(
        0x06BB,
        S2C,
        PathMissionUpdate { mission_id: 0x6ABC, complete: true, progress: 0x8000_007F, state: 0x4000_0000 },
        &b,
    );
    // the flat message and the 0x06B5 record are the same 80 bits
    let mut rec = Bits::new();
    mission_bits(&mut rec, 1);
    let m = mission(1);
    golden(
        0x06BB,
        S2C,
        PathMissionUpdate { mission_id: m.mission_id, complete: m.complete, progress: m.progress, state: m.state },
        &rec,
    );
}

/// Layout: "0x01AA | S2C | u32 new total xp of the current path" (reader FUN_14007ab50).
#[test]
fn golden_01aa_path_xp() {
    let mut b = Bits::new();
    b.put(0x8001_3456, 32);
    golden(0x01AA, S2C, PathXp { xp: 0x8001_3456 }, &b);
}

/// Layout: "0x06B2 | C2S | 3 path, 1 pay bypass" (writer FUN_14008bc60) and "0x06B3 | S2C | 8 result"
/// (reader FUN_14008d560).
#[test]
fn golden_06b2_06b3_path_change() {
    let mut b = Bits::new();
    b.put(6, 3).put(0, 1);
    golden(0x06B2, C2S, PathChangeRequest { path: 6, pay_bypass: false }, &b);
    let mut b = Bits::new();
    b.put(1, 3).put(1, 1);
    golden(0x06B2, C2S, PathChangeRequest { path: 1, pay_bypass: true }, &b);

    // 166 = PathChange_OnCooldown
    let mut b = Bits::new();
    b.put(166, 8);
    golden(0x06B3, S2C, PathChangeResult { result: 166 }, &b);
    golden(0x06B3, S2C, PathChangeResult { result: 0 }, Bits::new().put(0, 8));
}

/// Layout: "0x06BD | C2S | 3 path" (writer FUN_14007edf0) and "0x06BE | S2C | 8 result, 4 unlocked mask"
/// (reader FUN_14008d500).
#[test]
fn golden_06bd_06be_path_unlock() {
    let mut b = Bits::new();
    b.put(5, 3);
    golden(0x06BD, C2S, PathUnlockRequest { path: 5 }, &b);

    // 162 = Path_AlreadyUnlocked
    let mut b = Bits::new();
    b.put(162, 8).put(0b1001, 4);
    golden(0x06BE, S2C, PathUnlockResult { result: 162, unlocked_mask: 0b1001 }, &b);
    let mut b = Bits::new();
    b.put(0, 8).put(0b1111, 4);
    golden(0x06BE, S2C, PathUnlockResult { result: 0, unlocked_mask: 0b1111 }, &b);
}

/// Layout: "0x08B8 | S2C | u32 unit, 3 path" (reader FUN_140098220).
#[test]
fn golden_08b8_unit_path() {
    let mut b = Bits::new();
    b.put(0x8000_1234, 32).put(7, 3);
    golden(0x08B8, S2C, UnitPath { unit_id: 0x8000_1234, path: 7 }, &b);
    let mut b = Bits::new();
    b.put(0xFFFF_FFFE, 32).put(2, 3);
    golden(0x08B8, S2C, UnitPath { unit_id: 0xFFFF_FFFE, path: 2 }, &b);
}

// ---------------------------------------------------------------- explorer

/// Layout: "0x00F3 | C2S | 15 mission, u32 node index" (writer FUN_14007b050).
#[test]
fn golden_00f3_path_node_activate() {
    let mut b = Bits::new();
    b.put(0x7F01, 15).put(0x8000_0005, 32);
    golden(0x00F3, C2S, PathNodeActivate { mission_id: 0x7F01, node_index: 0x8000_0005 }, &b);
}

/// Layout: "0x00F9 | C2S | 14 power map id" (writer FUN_14007a610); "0x00F4 / 0x00F6 / 0x00F7 / 0x00F8 / 0x00FA |
/// S2C | 14 power map id" (reader FUN_14007a530); "0x00F5 | S2C | 14 power map id, u32 target unit"
/// (reader FUN_14007a220).
#[test]
fn golden_00f4_00fa_power_map() {
    let id = |v: u64| {
        let mut b = Bits::new();
        b.put(v, 14);
        b
    };
    golden(0x00F9, C2S, PowerMapStartRequest { power_map_id: 0x2F09 }, &id(0x2F09));
    golden(0x00F4, S2C, PowerMapCollected { power_map_id: 0x2F04 }, &id(0x2F04));
    golden(0x00F6, S2C, PowerMapEntered { power_map_id: 0x3F06 }, &id(0x3F06));
    golden(0x00F7, S2C, PowerMapExited { power_map_id: 0x2007 }, &id(0x2007));
    golden(0x00F8, S2C, PowerMapFailed { power_map_id: 0x3FFF }, &id(0x3FFF));
    golden(0x00FA, S2C, PowerMapWaiting { power_map_id: 0x2A0A }, &id(0x2A0A));

    let mut b = Bits::new();
    b.put(0x2F05, 14).put(0x9000_00F5, 32);
    golden(0x00F5, S2C, PowerMapStarted { power_map_id: 0x2F05, unit_id: 0x9000_00F5 }, &b);
}

/// Layout: "0x0099 | C2S | u32 cast id, 2 proximity class, 14 clue id" (writer FUN_140093af0).
#[test]
fn golden_0099_cast_table_spell() {
    let mut b = Bits::new();
    b.put(0x8000_0A01, 32).put(2, 2).put(0x2ABC, 14);
    assert_eq!(b.bit, 48);
    golden(0x0099, C2S, CastTableSpell { client_cast_id: 0x8000_0A01, proximity: 2, clue_id: 0x2ABC }, &b);
    let mut b = Bits::new();
    b.put(7, 32).put(1, 2).put(0x3001, 14);
    golden(0x0099, C2S, CastTableSpell { client_cast_id: 7, proximity: 1, clue_id: 0x3001 }, &b);
}

/// Layout: "0x06B6 | S2C | 14 clue, u32 unit" (reader FUN_14007a220); "0x06B7 | S2C | 14 clue"
/// (reader FUN_14007a530); "0x06B8 | S2C | 17 WorldLocation2 id, 14 clue" (reader FUN_14008d960).
#[test]
fn golden_06b6_06b7_06b8_scavenger_clue() {
    let mut b = Bits::new();
    b.put(0x2B06, 14).put(0xA000_06B6, 32);
    golden(0x06B6, S2C, ScavengerClueUnitRemove { clue_id: 0x2B06, unit_id: 0xA000_06B6 }, &b);

    let mut b = Bits::new();
    b.put(0x3B07, 14);
    golden(0x06B7, S2C, ScavengerClueRemove { clue_id: 0x3B07 }, &b);

    let mut b = Bits::new();
    b.put(0x1_5A5A, 17).put(0x2B08, 14);
    assert_eq!(b.bit, 31);
    golden(0x06B8, S2C, ScavengerClueLocation { world_location_id: 0x1_5A5A, clue_id: 0x2B08 }, &b);
}

/// Layout: "0x06B9 | S2C | 14 clue, u32 n, n x u32 unit" (reader FUN_14008d8b0; corrected: a count of
/// u32, not a byte count).
#[test]
fn golden_06b9_scavenger_clue_units() {
    let cases: [&[u32]; 3] = [&[], &[0x8000_0001], &[0x8000_0001, 0x0000_0002, 0xFFFF_FFF3]];
    for units in cases {
        let mut b = Bits::new();
        b.put(0x2B09, 14).u32_list(units);
        // n elements of 32 bits; with 3 units a byte-count reading (12) would write or expect a different count word
        assert_eq!(b.bit, 14 + 32 + 32 * units.len());
        golden(0x06B9, S2C, ScavengerClueUnits { clue_id: 0x2B09, unit_ids: units.to_vec() }, &b);
    }
}

// ---------------------------------------------------------------- scientist

/// Layout: "0x00F0 | C2S | empty", "0x015F | C2S | empty" (registry writer FUN_140001ba0 for both).
#[test]
fn golden_00f0_015f_scan_bot_empty_requests() {
    golden(0x00F0, C2S, ScanBotDismiss {}, &Bits::new());
    golden(0x015F, C2S, ScanBotAction {}, &Bits::new());
}

/// Layout: "0x0180 | C2S | u32 scan bot profile, 1 flag" (writer FUN_14007aea0).
#[test]
fn golden_0180_scan_bot_summon() {
    let mut b = Bits::new();
    b.put(0x8000_0180, 32).put(1, 1);
    golden(0x0180, C2S, ScanBotSummon { profile_id: 0x8000_0180, flag: true }, &b);
    let mut b = Bits::new();
    b.put(1, 32).put(0, 1);
    golden(0x0180, C2S, ScanBotSummon { profile_id: 1, flag: false }, &b);
}

/// Layout: "0x066A | C2S | 4 x u32 pattern" (writer FUN_14007b030: 16 raw bytes) and "0x0667 | S2C | u32 unit,
/// 4 x u32 pattern (the solution)" (reader FUN_14007add0).
#[test]
fn golden_066a_0667_experimentation() {
    let pattern = [0x8000_0011u32, 0x22, 0xC000_0033, 0x7FFF_FF44];
    let mut b = Bits::new();
    for p in pattern {
        b.put(p as u64, 32);
    }
    // 16 raw bytes: the four ids little-endian, in slot order
    let raw: Vec<u8> = pattern.iter().flat_map(|p| p.to_le_bytes()).collect();
    assert_eq!(b.buf, raw);
    golden(0x066A, C2S, ExperimentationSolved { pattern }, &b);

    let mut b = Bits::new();
    b.put(0x9000_0667, 32);
    for p in pattern {
        b.put(p as u64, 32);
    }
    assert_eq!(b.bit, 160);
    golden(0x0667, S2C, ExperimentationOpen { unit_id: 0x9000_0667, pattern }, &b);
}

/// Layout: "0x068C | C2S | 2 (always 0), u32 profile, wstring name" (writer FUN_14008b700).
#[test]
fn golden_068c_scan_bot_name() {
    // the client's sender always writes 0 in the first two bits; non-ASCII name of at most 16 characters
    let mut b = Bits::new();
    b.put(0, 2).put(0x8000_068C, 32).wstring("Sc\u{e4}nn\u{e9}r \u{3a9}");
    golden(0x068C, C2S, ScanBotName { unknown_0: 0, profile_id: 0x8000_068C, name: ws("Sc\u{e4}nn\u{e9}r \u{3a9}") }, &b);
    // the two bits are a field of their own: a non-zero value and an empty name still round-trip
    let mut b = Bits::new();
    b.put(2, 2).put(1, 32).wstring("");
    assert_eq!(b.bit, 2 + 32 + 8);
    golden(0x068C, C2S, ScanBotName { unknown_0: 2, profile_id: 1, name: ws("") }, &b);
}

/// Layout: "0x0669 | S2C | u32 deployed, u32 cooldown ms" (reader FUN_14007a040).
#[test]
fn golden_0669_scan_bot_state() {
    // "Bot dismissed or dead: 0x0669 {0, cooldown ms}"
    let mut b = Bits::new();
    b.put(0, 32).put(0x8000_EA60, 32);
    golden(0x0669, S2C, ScanBotState { deployed: 0, cooldown_ms: 0x8000_EA60 }, &b);
    let mut b = Bits::new();
    b.put(0x8000_0001, 32).put(0, 32);
    golden(0x0669, S2C, ScanBotState { deployed: 0x8000_0001, cooldown_ms: 0 }, &b);
}

/// Layout: "0x08B2 | S2C | u32 unit, 14 PathScientistCreatureInfo", "0x08B5 | S2C | u32 unit, 14
/// PathScientistFieldStudy" (reader FUN_14007ad00 for both), "0x08B4 | S2C | u32 unit, 14
/// PathScientistSpecimenSurvey, u32 value" (reader FUN_14007ad60), "0x08B3 | S2C | u32 unit, u32 scanned flags,
/// 1 scannable" (reader FUN_14007ea30).
#[test]
fn golden_08b2_08b5_unit_scan() {
    let mut b = Bits::new();
    b.put(0x8000_08B2, 32).put(0x2CB2, 14);
    golden(0x08B2, S2C, UnitScanCreatureInfo { unit_id: 0x8000_08B2, creature_info_id: 0x2CB2 }, &b);

    let mut b = Bits::new();
    b.put(0x8000_08B5, 32).put(0x3CB5, 14);
    golden(0x08B5, S2C, UnitScanFieldStudy { unit_id: 0x8000_08B5, field_study_id: 0x3CB5 }, &b);

    let mut b = Bits::new();
    b.put(0x8000_08B4, 32).put(0x2CB4, 14).put(0xF000_0003, 32);
    assert_eq!(b.bit, 78);
    golden(
        0x08B4,
        S2C,
        UnitScanSpecimenSurvey { unit_id: 0x8000_08B4, specimen_survey_id: 0x2CB4, value: 0xF000_0003 },
        &b,
    );

    let mut b = Bits::new();
    b.put(0x8000_08B3, 32).put(0x8000_0003, 32).put(1, 1);
    assert_eq!(b.bit, 65);
    golden(0x08B3, S2C, UnitScanState { unit_id: 0x8000_08B3, scanned_flags: 0x8000_0003, scannable: true }, &b);
    // "0x08B3 {unit, 0, 1}" when the creature comes into view
    let mut b = Bits::new();
    b.put(77, 32).put(0, 32).put(1, 1);
    golden(0x08B3, S2C, UnitScanState { unit_id: 77, scanned_flags: 0, scannable: true }, &b);
}

// ---------------------------------------------------------------- settler

/// Layout: "0x0670 | C2S | 14 improvement group, u32 tier index (0-based)" (writer FUN_14007ab80).
#[test]
fn golden_0670_settler_build_tier() {
    let mut b = Bits::new();
    b.put(0x2670, 14).put(0x8000_0003, 32);
    golden(0x0670, C2S, SettlerBuildTier { group_id: 0x2670, tier_index: 0x8000_0003 }, &b);
}

/// Layout: "0x066C | S2C | u32 result, 15 flag, 14 improvement group" (reader FUN_14007aa70).
#[test]
fn golden_066c_settler_build_result() {
    let mut b = Bits::new();
    b.put(0x8000_0002, 32).put(0x4001, 15).put(0x266C, 14);
    assert_eq!(b.bit, 61);
    golden(0x066C, S2C, SettlerBuildResult { result: 0x8000_0002, has_name: 0x4001, group_id: 0x266C }, &b);
    // "server 0x066C {result, 1, group}"
    let mut b = Bits::new();
    b.put(0, 32).put(1, 15).put(0x3FFF, 14);
    golden(0x066C, S2C, SettlerBuildResult { result: 0, has_name: 1, group_id: 0x3FFF }, &b);
}

/// Layout: "0x066D | S2C | u32 depot unit, u32 n, n x u32 improvement group" (reader FUN_14007a550;
/// "corrected": a count of u32, four times as many bytes as a byte count).
#[test]
fn golden_066d_settler_depot_open() {
    let cases: [&[u32]; 3] = [&[], &[0x0000_2001], &[0x0000_2001, 0x8000_0002, 0x0000_3FFF]];
    for groups in cases {
        let mut b = Bits::new();
        b.put(0x9000_066D, 32).u32_list(groups);
        assert_eq!(b.buf.len(), 4 + 4 + 4 * groups.len());
        golden(0x066D, S2C, SettlerDepotOpen { depot_unit_id: 0x9000_066D, group_ids: groups.to_vec() }, &b);
    }
}

/// The settler group record (reader FUN_14007a730): "14 group_id, 32 current_tier, 32 remaining_ms, 32 third value".
fn settler_group(i: u32) -> SettlerGroupRecord {
    SettlerGroupRecord {
        group_id: 0x2E00 + i as u16,
        // -1 = no tier
        current_tier: if i == 2 { 0xFFFF_FFFF } else { i },
        remaining_ms: 0x8001_0000 + i,
        unknown_70: 0xC000_0070 + i,
    }
}

fn settler_group_bits(b: &mut Bits, i: u32) {
    b.put(0x2E00 + i as u64, 14).put(if i == 2 { 0xFFFF_FFFF } else { i as u64 }, 32);
    b.put(0x8001_0000 + i as u64, 32).put(0xC000_0070 + i as u64, 32);
}

/// Layout: "0x066E | S2C | 14 hub, u32 n, n x {14 group, u32 tier, u32 remaining ms, u32 x}"
/// (reader FUN_14007a800).
#[test]
fn golden_066e_settler_hub_status() {
    for n in [0u32, 1, 3] {
        let mut b = Bits::new();
        b.put(0x266E, 14).put(n as u64, 32);
        for i in 0..n {
            settler_group_bits(&mut b, i);
        }
        assert_eq!(b.bit, 14 + 32 + 110 * n as usize);
        golden(0x066E, S2C, SettlerHubStatus { hub_id: 0x266E, groups: (0..n).map(settler_group).collect() }, &b);
    }
}

/// Layout: "0x0671 | S2C | 14 hub, {14 group, u32 tier, u32 remaining ms, u32 x}" (reader FUN_14007a7b0).
#[test]
fn golden_0671_settler_group_status() {
    for i in [0u32, 2] {
        let mut b = Bits::new();
        b.put(0x3671, 14);
        settler_group_bits(&mut b, i);
        assert_eq!(b.bit, 124);
        golden(0x0671, S2C, SettlerGroupStatus { hub_id: 0x3671, group: settler_group(i) }, &b);
    }
}

/// Layout: "0x066F | S2C | 14 hub" (reader FUN_14007a530).
#[test]
fn golden_066f_settler_hub_reward() {
    let mut b = Bits::new();
    b.put(0x266F, 14);
    golden(0x066F, S2C, SettlerHubReward { hub_id: 0x266F }, &b);
}

/// Layout: "0x0672 | S2C | 14 improvement group, wstring player name" (reader FUN_14007a6c0).
#[test]
fn golden_0672_settler_improvement_used() {
    // non-ASCII, with a character outside the BMP (two UTF-16 units)
    let name = "Zo\u{eb} \u{1F600}";
    assert_eq!(name.encode_utf16().count(), 6);
    let mut b = Bits::new();
    b.put(0x2672, 14).wstring(name);
    assert_eq!(b.bit, 14 + 8 + 16 * 6);
    golden(0x0672, S2C, SettlerImprovementUsed { group_id: 0x2672, player_name: ws(name) }, &b);

    // more than 127 units: the long form (flag 1, 15-bit length)
    let long: String = (0..130).map(|i| char::from_u32(0x100 + i).unwrap()).collect();
    let mut b = Bits::new();
    b.put(0x3FFF, 14).wstring(&long);
    assert_eq!(b.bit, 14 + 16 + 16 * 130);
    golden(0x0672, S2C, SettlerImprovementUsed { group_id: 0x3FFF, player_name: ws(&long) }, &b);
}

/// Layout: "0x0673 | S2C | u32 (never read)", "0x0675 | S2C | u32 (never read)" (reader FUN_14007ab50).
#[test]
fn golden_0673_0675_settler_infrastructure_events() {
    let mut b = Bits::new();
    b.put(0x8000_0673, 32);
    golden(0x0673, S2C, SettlerInfrastructureComplete { unused: 0x8000_0673 }, &b);
    let mut b = Bits::new();
    b.put(0x8000_0675, 32);
    golden(0x0675, S2C, SettlerInfrastructureStarted { unused: 0x8000_0675 }, &b);
    golden(0x0673, S2C, SettlerInfrastructureComplete { unused: 0 }, Bits::new().put(0, 32));
    golden(0x0675, S2C, SettlerInfrastructureStarted { unused: 0 }, Bits::new().put(0, 32));
}

/// Layout: "0x0674 | S2C | u32 infrastructure, 2 state, f32 percent" (reader FUN_14007aae0).
#[test]
fn golden_0674_settler_infrastructure_update() {
    assert_eq!(62.5f32.to_bits(), 0x427A_0000);
    let mut b = Bits::new();
    b.put(0x8000_0674, 32).put(2, 2).f32(62.5);
    assert_eq!(b.bit, 66);
    golden(
        0x0674,
        S2C,
        SettlerInfrastructureUpdate { infrastructure_id: 0x8000_0674, state: 2, percent: 62.5 },
        &b,
    );
    let mut b = Bits::new();
    b.put(41, 32).put(1, 2).f32(99.9);
    golden(0x0674, S2C, SettlerInfrastructureUpdate { infrastructure_id: 41, state: 1, percent: 99.9 }, &b);
}

/// Layout: "0x08B6 | S2C | u32 unit, 14 group, u32 remaining ms, u32 n, n x wstring, u32 m, m x {wstring, u32
/// tier}" (reader FUN_14007a8d0).
#[test]
fn golden_08b6_unit_settler_improvement_info() {
    const OWNERS: [&str; 3] = ["Zo\u{eb}", "", "\u{3a9}mega-7 \u{1F600}"];
    const TIERS: [(&str, u32); 3] = [("Caf\u{e9} I", 0), ("\u{4e8c}", 0x8000_0001), ("", 0xFFFF_FFFF)];
    // (owners, tiers): both empty, each list alone, both full, 1 and 3 each way round
    for (n, m) in [(0usize, 0usize), (1, 3), (3, 1), (3, 0), (0, 3), (3, 3)] {
        // 0xFFFFFFFF = infinite duration
        let remaining = if n == 0 { 0xFFFF_FFFF } else { 0x8000_EA60u32 };
        let mut b = Bits::new();
        b.put(0x9000_08B6, 32).put(0x28B6, 14).put(remaining as u64, 32);
        b.put(n as u64, 32);
        for o in &OWNERS[..n] {
            b.wstring(o);
        }
        b.put(m as u64, 32);
        for (name, tier) in &TIERS[..m] {
            b.wstring(name).put(*tier as u64, 32);
        }
        golden(
            0x08B6,
            S2C,
            UnitSettlerImprovementInfo {
                unit_id: 0x9000_08B6,
                group_id: 0x28B6,
                remaining_ms: remaining,
                owners: OWNERS[..n].iter().map(|o| ws(o)).collect(),
                tiers: TIERS[..m].iter().map(|(name, tier)| SettlerTierName { name: ws(name), tier: *tier }).collect(),
            },
            &b,
        );
    }
}

/// Layout: "0x08B7 | S2C | 14 hub, 3 x u32 avenue value" (reader FUN_1400981c0).
#[test]
fn golden_08b7_settler_hub_values() {
    let mut b = Bits::new();
    b.put(0x28B7, 14).put(0x8000_0001, 32).put(2, 32).put(0xFFFF_FFF3, 32);
    assert_eq!(b.bit, 110);
    golden(0x08B7, S2C, SettlerHubValues { hub_id: 0x28B7, avenue_values: [0x8000_0001, 2, 0xFFFF_FFF3] }, &b);
}

// ---------------------------------------------------------------- soldier

/// Layout: "0x067D | C2S | 14 PathSoldierTowerDefense" (writer FUN_14007a610).
#[test]
fn golden_067d_soldier_build_request() {
    let mut b = Bits::new();
    b.put(0x267D, 14);
    golden(0x067D, C2S, SoldierBuildRequest { tower_id: 0x267D }, &b);
}

/// Layout: "0x0676 | S2C | u32 unit, 14 soldier event, u32 n, n x u32" (reader FUN_14007a400; "corrected": a
/// count of u32, not a byte count).
#[test]
fn golden_0676_soldier_build_open() {
    let cases: [&[u32]; 3] = [&[], &[0x0000_2001], &[0x0000_2001, 0x8000_0002, 0x0000_3FFF]];
    for towers in cases {
        let mut b = Bits::new();
        b.put(0x9000_0676, 32).put(0x2676, 14).u32_list(towers);
        assert_eq!(b.bit, 32 + 14 + 32 + 32 * towers.len());
        golden(0x0676, S2C, SoldierBuildOpen { unit_id: 0x9000_0676, event_id: 0x2676, tower_ids: towers.to_vec() }, &b);
    }
}

/// Layout: "0x0677 | S2C | 15 mission, u32 unit" (reader FUN_14007a3a0).
#[test]
fn golden_0677_soldier_orders_text() {
    let mut b = Bits::new();
    b.put(0x6677, 15).put(0x9000_0677, 32);
    golden(0x0677, S2C, SoldierOrdersText { mission_id: 0x6677, unit_id: 0x9000_0677 }, &b);
}

/// Layout: "0x0678 | S2C | 14 event, u32 unit, u32 kind, f32 max health" (reader FUN_14007a280) and
/// "0x067A | S2C | 14 event, u32 unit, u32 kind" (reader FUN_14007a2e0).
#[test]
fn golden_0678_067a_soldier_holdout_unit() {
    let mut b = Bits::new();
    b.put(0x2678, 14).put(0x9000_0678, 32).put(0x8000_0001, 32).f32(12345.5);
    assert_eq!(b.bit, 110);
    golden(
        0x0678,
        S2C,
        SoldierHoldoutUnitAdd { event_id: 0x2678, unit_id: 0x9000_0678, kind: 0x8000_0001, max_health: 12345.5 },
        &b,
    );
    let mut b = Bits::new();
    b.put(0x3FFF, 14).put(5, 32).put(0, 32).f32(0.1);
    golden(0x0678, S2C, SoldierHoldoutUnitAdd { event_id: 0x3FFF, unit_id: 5, kind: 0, max_health: 0.1 }, &b);

    let mut b = Bits::new();
    b.put(0x267A, 14).put(0x9000_067A, 32).put(0x8000_0002, 32);
    assert_eq!(b.bit, 78);
    golden(0x067A, S2C, SoldierHoldoutUnitRemove { event_id: 0x267A, unit_id: 0x9000_067A, kind: 0x8000_0002 }, &b);
}

/// Layout: "0x0679 | S2C | 14 event, u32 wave index, 1 boss" (reader FUN_14007a330).
#[test]
fn golden_0679_soldier_holdout_next_wave() {
    let mut b = Bits::new();
    b.put(0x2679, 14).put(0x8000_0004, 32).put(1, 1);
    assert_eq!(b.bit, 47);
    golden(0x0679, S2C, SoldierHoldoutNextWave { event_id: 0x2679, wave_index: 0x8000_0004, boss: true }, &b);
    let mut b = Bits::new();
    b.put(0x2679, 14).put(0, 32).put(0, 1);
    golden(0x0679, S2C, SoldierHoldoutNextWave { event_id: 0x2679, wave_index: 0, boss: false }, &b);
}

/// Layout: "0x067B | S2C | 14 event, u32 n, n x {u32 unit, u32 kind}, u32 anchor unit, 1 boss, u32 mode, u32
/// elapsed ms, u32 wave index, f32 max defend, f32 max aux, u32 total elapsed ms" (reader FUN_14007a0a0;
/// "corrected": "all ten fields inside each record: wrong"; the eight trailing fields come ONCE, after the list).
#[test]
fn golden_067b_soldier_holdout_status() {
    for n in [3u32, 0, 1] {
        let mut b = Bits::new();
        b.put(0x267B, 14).put(n as u64, 32);
        for i in 0..n {
            // {32 unit_id, 32 kind}: kinds 0 defend, 1 auxiliary, 2 escaping
            b.put(0x9000_0100 + i as u64, 32).put(i as u64, 32);
        }
        // once per message
        b.put(0xA000_067B, 32).put(1, 1).put(3, 32).put(0x8000_2710, 32).put(0x8000_0002, 32);
        b.f32(1.0e6).f32(0.1).put(0xF000_4E20, 32);
        // 14 + 32 + n x 64 + (32 + 1 + 32 + 32 + 32 + 32 + 32 + 32): with three units 463 bits = 58 bytes; a
        // trailer per record would be 14 + 32 + 3 x 289 = 913 bits
        assert_eq!(b.bit, 271 + 64 * n as usize);
        if n == 3 {
            assert_eq!(b.buf.len(), 58);
        }
        golden(
            0x067B,
            S2C,
            SoldierHoldoutStatus {
                event_id: 0x267B,
                units: (0..n).map(|i| HoldoutUnit { unit_id: 0x9000_0100 + i, kind: i }).collect(),
                anchor_unit_id: 0xA000_067B,
                boss: true,
                mode: 3,
                elapsed_ms: 0x8000_2710,
                wave_index: 0x8000_0002,
                max_defend_health: 1.0e6,
                max_aux_health: 0.1,
                total_elapsed_ms: 0xF000_4E20,
            },
            &b,
        );
    }

    // The trailer is not repeated: decoding three units leaves exactly one trailer, whose first word is the anchor
    // unit and not a fourth unit pair.
    let mut b = Bits::new();
    b.put(1, 14).put(3, 32);
    for i in 0..3u64 {
        b.put(10 + i, 32).put(i, 32);
    }
    b.put(99, 32).put(0, 1).put(1, 32).put(0, 32).put(0, 32).f32(500.0).f32(0.0).put(0, 32);
    let mut r = BitReader::new(&b.buf);
    let m = SoldierHoldoutStatus::decode(&mut r).expect("decode");
    r.finish().expect("nothing after the single trailer");
    assert_eq!(m.units.len(), 3);
    assert_eq!((m.anchor_unit_id, m.boss, m.mode, m.max_defend_health), (99, false, 1, 500.0));
}

/// Layout: "0x067C | S2C | 14 event, u32 result" (reader FUN_14007a220).
#[test]
fn golden_067c_soldier_holdout_end() {
    // 9 = Success
    let mut b = Bits::new();
    b.put(0x267C, 14).put(9, 32);
    golden(0x067C, S2C, SoldierHoldoutEnd { event_id: 0x267C, result: 9 }, &b);
    let mut b = Bits::new();
    b.put(0x3FFF, 14).put(0x8000_0002, 32);
    golden(0x067C, S2C, SoldierHoldoutEnd { event_id: 0x3FFF, result: 0x8000_0002 }, &b);
}

/// Layout: "0x067E | S2C | u32 time ms, u32 n, n x u32 unit" (reader FUN_14007a550; "corrected": a count of u32,
/// not a byte count).
#[test]
fn golden_067e_soldier_whack_a_mole_burrows() {
    let cases: [&[u32]; 3] = [&[], &[0x8000_0001], &[0x8000_0001, 0x0000_0002, 0xFFFF_FFF3]];
    for units in cases {
        let mut b = Bits::new();
        b.put(0x8000_1388, 32).u32_list(units);
        assert_eq!(b.buf.len(), 8 + 4 * units.len());
        // byte-aligned here, so the count word can be read straight off the bytes: elements, not bytes
        assert_eq!(b.buf[4..8], (units.len() as u32).to_le_bytes());
        golden(0x067E, S2C, SoldierWhackAMoleBurrows { time_ms: 0x8000_1388, unit_ids: units.to_vec() }, &b);
    }
}

/// Layout: "0x067F | S2C | 14 event" (reader FUN_14007a530), "0x0680 | S2C | 14 event, u32 build credits"
/// (reader FUN_14007a220), "0x0681 | S2C | 14 event, 14 PathSoldierTowerDefense" (reader FUN_14007a4d0).
#[test]
fn golden_067f_0680_0681_soldier_event_small() {
    let mut b = Bits::new();
    b.put(0x267F, 14);
    golden(0x067F, S2C, SoldierHoldoutDeath { event_id: 0x267F }, &b);

    let mut b = Bits::new();
    b.put(0x2680, 14).put(0x8000_0064, 32);
    golden(0x0680, S2C, SoldierBuildCredits { event_id: 0x2680, credits: 0x8000_0064 }, &b);

    let mut b = Bits::new();
    b.put(0x2681, 14).put(0x3A81, 14);
    assert_eq!(b.bit, 28);
    golden(0x0681, S2C, SoldierTowerBuilt { event_id: 0x2681, tower_id: 0x3A81 }, &b);
}

// ---------------------------------------------------------------- coverage

/// Every Path opcode (60) has a route with the name given here.
#[test]
fn all_60_path_messages_are_routed() {
    const ALL: [(u16, &str); 60] = [
        (0x0099, "CastTableSpell"),
        (0x00F0, "ScanBotDismiss"),
        (0x00F3, "PathNodeActivate"),
        (0x00F4, "PowerMapCollected"),
        (0x00F5, "PowerMapStarted"),
        (0x00F6, "PowerMapEntered"),
        (0x00F7, "PowerMapExited"),
        (0x00F8, "PowerMapFailed"),
        (0x00F9, "PowerMapStartRequest"),
        (0x00FA, "PowerMapWaiting"),
        (0x015F, "ScanBotAction"),
        (0x0180, "ScanBotSummon"),
        (0x01AA, "PathXp"),
        (0x0667, "ExperimentationOpen"),
        (0x0669, "ScanBotState"),
        (0x066A, "ExperimentationSolved"),
        (0x066C, "SettlerBuildResult"),
        (0x066D, "SettlerDepotOpen"),
        (0x066E, "SettlerHubStatus"),
        (0x066F, "SettlerHubReward"),
        (0x0670, "SettlerBuildTier"),
        (0x0671, "SettlerGroupStatus"),
        (0x0672, "SettlerImprovementUsed"),
        (0x0673, "SettlerInfrastructureComplete"),
        (0x0674, "SettlerInfrastructureUpdate"),
        (0x0675, "SettlerInfrastructureStarted"),
        (0x0676, "SoldierBuildOpen"),
        (0x0677, "SoldierOrdersText"),
        (0x0678, "SoldierHoldoutUnitAdd"),
        (0x0679, "SoldierHoldoutNextWave"),
        (0x067A, "SoldierHoldoutUnitRemove"),
        (0x067B, "SoldierHoldoutStatus"),
        (0x067C, "SoldierHoldoutEnd"),
        (0x067D, "SoldierBuildRequest"),
        (0x067E, "SoldierWhackAMoleBurrows"),
        (0x067F, "SoldierHoldoutDeath"),
        (0x0680, "SoldierBuildCredits"),
        (0x0681, "SoldierTowerBuilt"),
        (0x068C, "ScanBotName"),
        (0x06B2, "PathChangeRequest"),
        (0x06B3, "PathChangeResult"),
        (0x06B4, "PathRefresh"),
        (0x06B5, "PathEpisodeSnapshot"),
        (0x06B6, "ScavengerClueUnitRemove"),
        (0x06B7, "ScavengerClueRemove"),
        (0x06B8, "ScavengerClueLocation"),
        (0x06B9, "ScavengerClueUnits"),
        (0x06BA, "PathMissionsUnlocked"),
        (0x06BB, "PathMissionUpdate"),
        (0x06BC, "PathInitialization"),
        (0x06BD, "PathUnlockRequest"),
        (0x06BE, "PathUnlockResult"),
        (0x06BF, "PathSetCurrentEpisode"),
        (0x08B2, "UnitScanCreatureInfo"),
        (0x08B3, "UnitScanState"),
        (0x08B4, "UnitScanSpecimenSurvey"),
        (0x08B5, "UnitScanFieldStudy"),
        (0x08B6, "UnitSettlerImprovementInfo"),
        (0x08B7, "SettlerHubValues"),
        (0x08B8, "UnitPath"),
    ];
    // the twelve requests of the table; everything else is S2C
    const C2S_IDS: [u16; 12] =
        [0x0099, 0x00F0, 0x00F3, 0x00F9, 0x015F, 0x0180, 0x066A, 0x0670, 0x067D, 0x068C, 0x06B2, 0x06BD];
    for (op, name) in ALL {
        let r = route(op).unwrap_or_else(|| panic!("0x{op:04X} has no route"));
        assert_eq!(r.name, name, "0x{op:04X}");
        let dir = if C2S_IDS.contains(&op) { C2S } else { S2C };
        assert_eq!(r.direction, dir, "0x{op:04X} {name}");
        assert_eq!(r.states, &[ConnState::World][..], "0x{op:04X} {name}");
    }
}
