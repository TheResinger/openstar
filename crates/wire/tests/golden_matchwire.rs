//! Golden-byte tests for the Content Finder, group, loot-roll and instance messages.
//!
//! The expected bytes are packed here by an independent LSB-first bit packer straight from the layouts
//! read from the client's readers and writers (specs in `spec/protocol/`); the crate's encoder is only the thing under test.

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
    /// Identity = {14 bits, u64}.
    fn identity(&mut self, a: u64, b: u64) -> &mut Self {
        self.put(a, 14).put(b, 64)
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

fn ident(a: u16, b: u64) -> CharacterIdentity {
    CharacterIdentity { realm_id: a, character_id: b }
}

// ---------------------------------------------------------------- nested group structures (VERIFIED section 2)

fn member_info(t: u32) -> GroupMemberInfo {
    let mut stats = [0u16; 12];
    for (i, s) in stats.iter_mut().enumerate() {
        *s = 0x8000 + (i as u16) * 3 + t as u16;
    }
    let short = |i: u32| GroupMemberShortStat { value: 0x8001 + (i + t) as u16, kind: 0x80 + (i + t) as u8 };
    GroupMemberInfo {
        name: WString::from(format!("Ab\u{e9}{t}").as_str()),
        faction_id: 0x3F01 + t as u16,
        race_id: 0x2A55 + t as u16,
        class_id: 0x1234 + t as u16,
        name_variant: 3,
        level: 100 + t as u8,
        effective_level: 99 + t as u8,
        path: 4 | t as u8,
        unknown_20: 0x1FFF0 + t,
        unknown_24: 0xFED0 + t as u16,
        unknown_26: [short(0), short(1), short(2), short(3), short(4)],
        mentor: ident(0x2001 + t as u16, 0x8000_0000_0000_0001 + t as u64),
        unknown_50: 0x8000_0050 + t,
        stats,
        location: GroupMemberLocation {
            realm_id: 0x3001 + t as u16,
            world_id: 0x7001 + t as u16,
            unknown_80: 0x8000_0080 + t,
            unknown_88: 0xC000_0088 + t,
        },
        in_group_instance: true,
        unknown_94: 0x9400_0094 + t,
        unknown_98: 0xA800_0098 + t,
        prime_levels: vec![GroupPrimeLevel { world_id: 0x7002 + t as u16, level: 0xA001 + t as u16 }],
    }
}

fn member_info_bits(b: &mut Bits, t: u32) {
    b.wstring(&format!("Ab\u{e9}{t}"));
    b.put(0x3F01 + t as u64, 14).put(0x2A55 + t as u64, 14).put(0x1234 + t as u64, 14);
    b.put(3, 2).put(100 + t as u64, 7).put(99 + t as u64, 7).put(4 | t as u64, 3);
    b.put(0x1FFF0 + t as u64, 17).put(0xFED0 + t as u64, 16);
    for i in 0..5u64 {
        // FUN_1400823c0 {u16, u8}
        b.put(0x8001 + i + t as u64, 16).put(0x80 + i + t as u64, 8);
    }
    b.identity(0x2001 + t as u64, 0x8000_0000_0000_0001 + t as u64);
    b.put(0x8000_0050 + t as u64, 32);
    for i in 0..12u64 {
        b.put(0x8000 + i * 3 + t as u64, 16);
    }
    // location FUN_1400a8bf0 {14, 15, u32, u32}
    b.put(0x3001 + t as u64, 14).put(0x7001 + t as u64, 15);
    b.put(0x8000_0080 + t as u64, 32).put(0xC000_0088 + t as u64, 32);
    b.put(1, 1);
    b.put(0x9400_0094 + t as u64, 32).put(0xA800_0098 + t as u64, 32);
    // prime_count + FUN_1400ad150 {15, u16}
    b.put(1, 32).put(0x7002 + t as u64, 15).put(0xA001 + t as u64, 16);
}

fn member(t: u32) -> GroupMember {
    GroupMember {
        identity: ident(0x1111 + t as u16, 0xDEAD_BEEF_0000_0001 + t as u64),
        flags: 0x8000_00F0 + t,
        info: member_info(t),
        order: 0x8000_0001 + t,
    }
}

fn member_bits(b: &mut Bits, t: u32) {
    b.identity(0x1111 + t as u64, 0xDEAD_BEEF_0000_0001 + t as u64);
    b.put(0x8000_00F0 + t as u64, 32);
    member_info_bits(b, t);
    b.put(0x8000_0001 + t as u64, 32);
}

// ---------------------------------------------------------------- 0x05xx Content Finder

#[test]
fn golden_05b2_matching_role_check_response() {
    let mut b = Bits::new();
    b.put(0x15, 5).put(0xA5C3_0F81, 32).put(1, 1);
    golden(0x05B2, MatchingRoleCheckResponse { role_check_type: 0x15, roles: 0xA5C3_0F81, accept: true }, &b);
}

#[test]
fn golden_05b4_leave_all_queues() {
    golden(0x05B4, LeaveAllQueues {}, &Bits::new());
}

#[test]
fn golden_05b5_leave_queue() {
    let mut b = Bits::new();
    b.put(0x1B, 5);
    golden(0x05B5, LeaveQueue { match_type: 0x1B }, &b);
}

#[test]
fn golden_05b6_leave_queue_as_group() {
    let mut b = Bits::new();
    b.put(0x1D, 5);
    golden(0x05B6, LeaveQueueAsGroup { match_type: 0x1D }, &b);
}

#[test]
fn golden_05bc_match_ready_cancel() {
    golden(0x05BC, MatchReadyCancel {}, &Bits::new());
}

#[test]
fn golden_05be_match_finished() {
    golden(0x05BE, MatchFinished {}, &Bits::new());
}

#[test]
fn golden_05bf_match_entered() {
    let mut b = Bits::new();
    b.put(0x8123_4567, 32);
    golden(0x05BF, MatchEntered { game_map_id: 0x8123_4567 }, &b);
}

#[test]
fn golden_05c0_match_exited() {
    golden(0x05C0, MatchExited {}, &Bits::new());
}

#[test]
fn golden_05c4_match_ready_in_progress() {
    let mut b = Bits::new();
    b.put(0x13, 5).put(0x8000_0007, 32).put(0x4000_0003, 32);
    golden(0x05C4, MatchReadyInProgress { match_type: 0x13, allies_pending: 0x8000_0007, allies_accepted: 0x4000_0003 }, &b);
}

#[test]
fn golden_05c6_match_joined() {
    let mut b = Bits::new();
    b.put(0x2ABC, 14);
    golden(0x05C6, MatchJoined { game_map_id: 0x2ABC }, &b);
}

#[test]
fn golden_05c8_match_ready_response() {
    let mut b = Bits::new();
    b.put(1, 1);
    golden(0x05C8, MatchReadyResponse { accept: true }, &b);
}

#[test]
fn golden_05ca_match_ready() {
    let mut b = Bits::new();
    b.put(0x11, 5).put(0x8000_0005, 32).put(0x0000_0102, 32);
    golden(0x05CA, MatchReady { match_type: 0x11, allies_pending: 0x8000_0005, enemies_pending: 0x0000_0102 }, &b);
}

#[test]
fn golden_05cc_pending_member_update() {
    let mut b = Bits::new();
    b.put(1, 1);
    golden(0x05CC, PendingMemberUpdate { is_ally: true }, &b);
}

#[test]
fn golden_05d5_look_for_match_replacements() {
    let mut b = Bits::new();
    b.put(0x8000_0005, 32);
    golden(0x05D5, LookForMatchReplacements { roles: 0x8000_0005 }, &b);
}

#[test]
fn golden_05da_leave_game() {
    golden(0x05DA, LeaveGame {}, &Bits::new());
}

#[test]
fn golden_05dc_match_left() {
    let mut b = Bits::new();
    b.put(0x15, 5);
    golden(0x05DC, MatchLeft { unused: 0x15 }, &b);
}

#[test]
fn golden_05df_queue_joined() {
    // FUN_1400988f0 {5, u32 n, n x u32, 14, u32} + FUN_1400989d0 {5, 1, u32, u32} + u32
    let mut b = Bits::new();
    b.put(0x0A, 5).put(3, 32).put(0x8000_0001, 32).put(0x0000_0002, 32).put(0xC000_0003, 32);
    b.put(0x2345, 14).put(0x8000_0044, 32);
    b.put(0x16, 5).put(1, 1).put(0x7000_0123, 32).put(0x8800_0024, 32);
    b.put(0x9900_0028, 32);
    golden(
        0x05DF,
        QueueJoined {
            match_type_unread: 0x0A,
            game_map_ids: vec![0x8000_0001, 2, 0xC000_0003],
            unknown_14: 0x2345,
            options: 0x8000_0044,
            match_type: 0x16,
            as_group: true,
            queued_ms_ago: 0x7000_0123,
            unknown_24: 0x8800_0024,
            unknown_28: 0x9900_0028,
        },
        &b,
    );
}

#[test]
fn golden_05e1_queue_result() {
    let mut b = Bits::new();
    b.put(0x2B, 6).put(0xA, 4);
    golden(0x05E1, QueueResult { result: 0x2B, update_code: 0xA }, &b);
}

#[test]
fn golden_05e3_queue_state() {
    let mut b = Bits::new();
    b.put(0xB, 4).put(0x10, 5).put(0x0D, 5);
    let mut q = [0u8; 16];
    for i in [0usize, 1, 5, 8, 15] {
        q[i] = 1;
    }
    for i in 0..16 {
        b.put(q[i] as u64, 1);
    }
    golden(0x05E3, QueueState { update_code: 0xB, current_match_type: 0x10, role_check_type: 0x0D, queued: q }, &b);
}

fn queue_for_match_bits() -> Bits {
    let mut b = Bits::new();
    b.put(0x11, 5).put(2, 32).put(0x8000_0010, 32).put(0x0000_0021, 32);
    b.put(0x3ABC, 14).put(0x8000_0115, 32).put(0xC000_0005, 32).put(0xA000_0007, 32);
    b
}

#[test]
fn golden_05ef_queue_for_match() {
    golden(
        0x05EF,
        QueueForMatch {
            match_type: 0x11,
            game_map_ids: vec![0x8000_0010, 0x21],
            unknown_14: 0x3ABC,
            options: 0x8000_0115,
            roles: 0xC000_0005,
            unknown_last: 0xA000_0007,
        },
        &queue_for_match_bits(),
    );
}

#[test]
fn golden_05f1_role_check_started() {
    let mut b = Bits::new();
    b.put(1, 1);
    golden(0x05F1, RoleCheckStarted { roles_required: true }, &b);
}

#[test]
fn golden_05f2_match_looking_for_replacements() {
    golden(0x05F2, MatchLookingForReplacements {}, &Bits::new());
}

#[test]
fn golden_05f3_queue_party_for_match() {
    golden(
        0x05F3,
        QueuePartyForMatch {
            match_type: 0x11,
            game_map_ids: vec![0x8000_0010, 0x21],
            unknown_14: 0x3ABC,
            options: 0x8000_0115,
            roles: 0xC000_0005,
            unknown_last: 0xA000_0007,
        },
        &queue_for_match_bits(),
    );
}

#[test]
fn golden_05f8_queue_random_match() {
    // VERIFIED correction 1: 5 bits match_type, u32 options, u32 roles
    let mut b = Bits::new();
    b.put(0x1C, 5).put(0x8000_0115, 32).put(0x0000_0006, 32);
    golden(0x05F8, QueueRandomMatch { match_type: 0x1C, options: 0x8000_0115, roles: 6 }, &b);
}

#[test]
fn golden_05f9_queue_random_party_match() {
    let mut b = Bits::new();
    b.put(0x1C, 5).put(0x8000_0115, 32).put(0x0000_0006, 32);
    golden(0x05F9, QueueRandomPartyMatch { match_type: 0x1C, options: 0x8000_0115, roles: 6 }, &b);
}

#[test]
fn golden_0602_stop_looking_for_match_replacements() {
    golden(0x0602, StopLookingForMatchReplacements {}, &Bits::new());
}

#[test]
fn golden_0604_match_stopped_looking_for_replacements() {
    golden(0x0604, MatchStoppedLookingForReplacements {}, &Bits::new());
}

#[test]
fn golden_0606_transfer_into_match() {
    golden(0x0606, TransferIntoMatch {}, &Bits::new());
}

// ---------------------------------------------------------------- 0x04xx groups

#[test]
fn golden_0405_group_member_added() {
    let mut b = Bits::new();
    b.put(0x8000_0000_0000_0405, 64).put(0x8123_4567, 32);
    member_bits(&mut b, 1);
    golden(0x0405, GroupMemberAdded { group_id: 0x8000_0000_0000_0405, unknown_8: 0x8123_4567, member: member(1) }, &b);
}

#[test]
fn golden_0406_group_set_flags() {
    let mut b = Bits::new();
    b.put(0x8000_0000_0000_0406, 64).put(0x8000_0051, 32);
    golden(0x0406, GroupSetFlags { group_id: 0x8000_0000_0000_0406, flags: 0x8000_0051 }, &b);
}

#[test]
fn golden_0408_group_set_member_flags() {
    let mut b = Bits::new();
    b.put(0x8000_0000_0000_0408, 64)
        .identity(0x2123, 0x9000_0000_0000_0408)
        .put(0xC000_4820, 32)
        .put(0x8000_4800, 32);
    golden(
        0x0408,
        GroupSetMemberFlags {
            group_id: 0x8000_0000_0000_0408,
            target: ident(0x2123, 0x9000_0000_0000_0408),
            flags: 0xC000_4820,
            changed: 0x8000_4800,
        },
        &b,
    );
}

#[test]
fn golden_0410_group_flags_changed() {
    let mut b = Bits::new();
    b.put(0x8000_0000_0000_0410, 64).put(0x8123_0008, 32).put(0x8000_00A1, 32);
    golden(0x0410, GroupFlagsChanged { group_id: 0x8000_0000_0000_0410, unknown_8: 0x8123_0008, flags: 0x8000_00A1 }, &b);
}

#[test]
fn golden_0412_group_set_instance_difficulty() {
    let mut b = Bits::new();
    b.put(0x8000_0000_0000_0412, 64).put(3, 2);
    golden(0x0412, GroupSetInstanceDifficulty { group_id: 0x8000_0000_0000_0412, difficulty: 3 }, &b);
}

#[test]
fn golden_0416_group_invite() {
    let mut b = Bits::new();
    b.wstring("Zed\u{e9}").wstring("Nexus-One");
    golden(0x0416, GroupInvite { name: WString::from("Zed\u{e9}"), realm: WString::from("Nexus-One") }, &b);
}

#[test]
fn golden_041a_group_invite_response() {
    let mut b = Bits::new();
    b.put(0x9000_0000_0000_041A, 64).put(1, 1).put(0x8000_0006, 32);
    golden(0x041A, GroupInviteResponse { group_id: 0x9000_0000_0000_041A, accept: true, roles: 0x8000_0006 }, &b);
}

#[test]
fn golden_041d_group_invite_result() {
    let mut b = Bits::new();
    b.put(0x9500_0000_0000_041D, 64).wstring("Zed\u{e9}").put(10, 5);
    golden(
        0x041D,
        GroupInviteResult { group_id: 0x9500_0000_0000_041D, name: WString::from("Zed\u{e9}"), result: 10 },
        &b,
    );
}

#[test]
fn golden_041f_group_invited() {
    let mut b = Bits::new();
    b.put(0xA000_0000_0000_041F, 64).put(0x8000_0001, 32).put(0x4000_0002, 32).put(2, 32);
    member_info_bits(&mut b, 2);
    member_info_bits(&mut b, 5);
    golden(
        0x041F,
        GroupInvited {
            group_id: 0xA000_0000_0000_041F,
            leader_index: 0x8000_0001,
            inviter_index: 0x4000_0002,
            members: vec![member_info(2), member_info(5)],
        },
        &b,
    );
}

#[test]
fn golden_0427_group_joined() {
    let mut b = Bits::new();
    b.identity(0x3FFE, 0xFEDC_BA98_7654_3210);
    // GroupInfo
    b.put(0xB000_0000_0000_0427, 64).put(0x8000_0001, 32).put(2, 32).put(0x8000_0005, 32);
    b.put(5, 3).put(6, 3).put(0xF, 4).put(2, 2);
    member_bits(&mut b, 1);
    member_bits(&mut b, 3);
    b.identity(0x0123, 0x7000_0000_0000_0099);
    b.put(0x3ABC, 14);
    b.put(1, 32).put(0x8000_0007, 32).put(0x8000_0008, 32);
    let msg = GroupJoined {
        self_identity: ident(0x3FFE, 0xFEDC_BA98_7654_3210),
        group: GroupInfo {
            group_id: 0xB000_0000_0000_0427,
            flags: 0x8000_0001,
            max_size: 0x8000_0005,
            loot_rule: 5,
            threshold_rule: 6,
            threshold_quality: 0xF,
            harvest_rule: 2,
            members: vec![member(1), member(3)],
            leader: ident(0x0123, 0x7000_0000_0000_0099),
            unknown_40: 0x3ABC,
            marks: vec![GroupMark { marker_id: 0x8000_0007, unit_id: 0x8000_0008 }],
        },
    };
    golden(0x0427, msg, &b);
}

#[test]
fn golden_0428_group_kick() {
    let mut b = Bits::new();
    b.put(0xC000_0000_0000_0428, 64).identity(0x3001, 0x8000_0000_0000_0042);
    golden(0x0428, GroupKick { group_id: 0xC000_0000_0000_0428, target: ident(0x3001, 0x8000_0000_0000_0042) }, &b);
}

#[test]
fn golden_042b_group_leave() {
    let mut b = Bits::new();
    b.put(0xD000_0000_0000_042B, 64).put(1, 1);
    golden(0x042B, GroupLeave { group_id: 0xD000_0000_0000_042B, disband: true }, &b);
}

#[test]
fn golden_042d_group_left() {
    let mut b = Bits::new();
    b.put(0xE000_0000_0000_042D, 64).put(0xB, 4);
    golden(0x042D, GroupLeft { group_id: 0xE000_0000_0000_042D, reason: 0xB }, &b);
}

#[test]
fn golden_042e_group_set_loot_rules() {
    let mut b = Bits::new();
    b.put(0xE500_0000_0000_042E, 64).put(3, 3).put(2, 3).put(7, 4).put(1, 2);
    golden(
        0x042E,
        GroupSetLootRules {
            group_id: 0xE500_0000_0000_042E,
            loot_rule: 3,
            threshold_rule: 2,
            threshold_quality: 7,
            harvest_rule: 1,
        },
        &b,
    );
}

#[test]
fn golden_0432_group_set_target_marker() {
    let mut b = Bits::new();
    b.put(8, 32).put(0x8123_4567, 32);
    golden(0x0432, GroupSetTargetMarker { marker_id: 8, unit_id: 0x8123_4567 }, &b);
}

#[test]
fn golden_042f_group_loot_rules_changed() {
    let mut b = Bits::new();
    b.put(0xF000_0000_0000_042F, 64).put(0x8000_0008, 32).put(5, 3).put(6, 3).put(0xD, 4).put(3, 2);
    golden(
        0x042F,
        GroupLootRulesChanged {
            group_id: 0xF000_0000_0000_042F,
            unknown_8: 0x8000_0008,
            loot_rule: 5,
            threshold_rule: 6,
            threshold_quality: 0xD,
            harvest_rule: 3,
        },
        &b,
    );
}

#[test]
fn golden_0437_group_member_flags_changed() {
    let mut b = Bits::new();
    b.put(0x1000_0000_0000_0437, 64).put(0x8000_0009, 32).identity(0x2FFF, 0x8000_0000_0000_0037);
    b.put(0xC000_0A05, 32).put(1, 1);
    golden(
        0x0437,
        GroupMemberFlagsChanged {
            group_id: 0x1000_0000_0000_0437,
            unknown_8: 0x8000_0009,
            member: ident(0x2FFF, 0x8000_0000_0000_0037),
            flags: 0xC000_0A05,
            from_promotion: true,
        },
        &b,
    );
}

#[test]
fn golden_0443_group_action_result() {
    let mut b = Bits::new();
    b.put(0x2000_0000_0000_0443, 64).identity(0x1FFF, 0x4000_0000_0000_0043).put(0x2D, 6);
    golden(
        0x0443,
        GroupActionResult { group_id: 0x2000_0000_0000_0443, member: ident(0x1FFF, 0x4000_0000_0000_0043), result: 0x2D },
        &b,
    );
}

#[test]
fn golden_0446_group_promote() {
    let mut b = Bits::new();
    b.put(0x3000_0000_0000_0446, 64).identity(0x0FFF, 0x8000_0000_0000_0046);
    golden(0x0446, GroupPromote { group_id: 0x3000_0000_0000_0446, target: ident(0x0FFF, 0x8000_0000_0000_0046) }, &b);
}

#[test]
fn golden_0447_group_leader_changed() {
    let mut b = Bits::new();
    b.put(0x4000_0000_0000_0447, 64).put(0x8000_000A, 32).identity(0x3AAA, 0x5000_0000_0000_0047);
    golden(
        0x0447,
        GroupLeaderChanged { group_id: 0x4000_0000_0000_0447, unknown_8: 0x8000_000A, leader: ident(0x3AAA, 0x5000_0000_0000_0047) },
        &b,
    );
}

#[test]
fn golden_044a_group_ready_check_start() {
    let mut b = Bits::new();
    b.put(0x4500_0000_0000_044A, 64).wstring("Pull\u{e9}?");
    golden(
        0x044A,
        GroupReadyCheckStart { group_id: 0x4500_0000_0000_044A, message: WString::from("Pull\u{e9}?") },
        &b,
    );
}

#[test]
fn golden_044c_group_ready_check_started() {
    let mut b = Bits::new();
    b.put(0x5000_0000_0000_044C, 64).identity(0x2555, 0x6000_0000_0000_004C).wstring("Ready?");
    golden(
        0x044C,
        GroupReadyCheckStarted {
            group_id: 0x5000_0000_0000_044C,
            initiator: ident(0x2555, 0x6000_0000_0000_004C),
            message: WString::from("Ready?"),
        },
        &b,
    );
}

#[test]
fn golden_0450_group_member_removed() {
    let mut b = Bits::new();
    b.put(0x6000_0000_0000_0450, 64).put(0x8000_000B, 32).identity(0x1AAA, 0x7000_0000_0000_0050).put(0xB, 4);
    golden(
        0x0450,
        GroupMemberRemoved {
            group_id: 0x6000_0000_0000_0450,
            unknown_8: 0x8000_000B,
            member: ident(0x1AAA, 0x7000_0000_0000_0050),
            reason: 0xB,
        },
        &b,
    );
}

#[test]
fn golden_045b_group_target_marker_set() {
    let mut b = Bits::new();
    b.put(0x6500_0000_0000_045B, 64).put(7, 32).put(0x8000_0099, 32);
    golden(
        0x045B,
        GroupTargetMarkerSet { group_id: 0x6500_0000_0000_045B, marker_id: 7, unit_id: 0x8000_0099 },
        &b,
    );
}

// ---------------------------------------------------------------- loot, instances

#[test]
fn golden_015a_resurrect_request() {
    let mut b = Bits::new();
    b.put(0x8000_015A, 32).put(0x60, 7).put(0x8000_0001, 32);
    golden(0x015A, ResurrectRequest { unit_id: 0x8000_015A, rez_type: 0x60, value: 0x8000_0001 }, &b);
}

#[test]
fn golden_015d_loot_roll_choice() {
    let mut b = Bits::new();
    b.put(0x8000_0A0B, 32).put(0x4000_0C0D, 32).put(2, 2);
    golden(0x015D, LootRollChoice { owner_unit_id: 0x8000_0A0B, loot_id: 0x4000_0C0D, choice: 2 }, &b);
}

#[test]
fn golden_0163_select_instance_settings() {
    let mut b = Bits::new();
    b.put(0x8000_0163, 32).put(3, 2).put(0xA5, 8).put(0x5A5, 11);
    golden(0x0163, SelectInstanceSettings { portal_unit_id: 0x8000_0163, difficulty: 3, prime_level: 0xA5, rally: 0x5A5 }, &b);
}

#[test]
fn golden_0164_instance_settings_dialog() {
    let mut b = Bits::new();
    b.put(0x8000_0164, 32).put(2, 2).put(0x6A5, 11).put(3, 2);
    b.put(0x81, 8).put(0x82, 8).put(0x83, 8).put(1, 1).put(0x84, 8).put(1, 1).put(0, 1);
    golden(
        0x0164,
        InstanceSettingsDialog {
            unit_id: 0x8000_0164,
            difficulty_flags: 2,
            instance_flags: 0x6A5,
            unknown_c: 3,
            unknown_10: 0x81,
            unknown_11: 0x82,
            unknown_12: 0x83,
            existing_scaling: true,
            unknown_18: 0x84,
            is_raid: true,
            prime_allowed: false,
        },
        &b,
    );
}

#[test]
fn golden_00d2_close_instance_settings() {
    let mut b = Bits::new();
    b.put(0x8000_00D2, 32);
    golden(0x00D2, CloseInstanceSettings { portal_unit_id: 0x8000_00D2 }, &b);
}

#[test]
fn golden_057c_leave_pending_removal_instance() {
    golden(0x057C, LeavePendingRemovalInstance {}, &Bits::new());
}

#[test]
fn golden_0687_cancel_pending_world_removal() {
    golden(0x0687, CancelPendingWorldRemoval0687 {}, &Bits::new());
}

#[test]
fn golden_0688_cancel_pending_world_removal() {
    golden(0x0688, CancelPendingWorldRemoval0688 {}, &Bits::new());
}

#[test]
fn golden_0689_pending_world_removal_warning() {
    let mut b = Bits::new();
    b.put(5, 3);
    golden(0x0689, PendingWorldRemovalWarning { reason: 5 }, &b);
}

#[test]
fn golden_08a2_loot_roll_choice_notice() {
    let mut b = Bits::new();
    b.put(0x8000_08A2, 32).identity(0x3123, 0x8000_0000_0000_08A2).put(0x2A5A5, 18).put(0x8000_0002, 32);
    golden(
        0x08A2,
        LootRollChoiceNotice { loot_id: 0x8000_08A2, roller: ident(0x3123, 0x8000_0000_0000_08A2), unknown_18: 0x2A5A5, choice: 0x8000_0002 },
        &b,
    );
}

#[test]
fn golden_08a3_loot_roll_result() {
    // u32 loot_id, {14, u64, u32 winner_roll}, 18 bits, u32 n, n x {14, u64, u32 roll}
    let mut b = Bits::new();
    b.put(0x8000_08A3, 32).identity(0x3321, 0x9000_0000_0000_0001).put(0xFFFF_FFFF, 32);
    b.put(0x3A5A5, 18).put(2, 32);
    b.identity(0x1111, 0x8000_0000_0000_0002).put(0x8000_0065, 32);
    b.identity(0x2222, 0x0000_0000_0000_0003).put(0x0000_0042, 32);
    golden(
        0x08A3,
        LootRollResult {
            loot_id: 0x8000_08A3,
            winner: ident(0x3321, 0x9000_0000_0000_0001),
            winner_roll: 0xFFFF_FFFF,
            unknown_18: 0x3A5A5,
            rolls: vec![
                LootRollEntry { roller: ident(0x1111, 0x8000_0000_0000_0002), roll: 0x8000_0065 },
                LootRollEntry { roller: ident(0x2222, 3), roll: 0x42 },
            ],
        },
        &b,
    );
}
