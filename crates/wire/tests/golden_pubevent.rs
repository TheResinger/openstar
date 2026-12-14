//! Golden-bit tests for the public-event messages (0x0112, 0x0113, 0x0132, 0x0134, 0x0135,
//! 0x0136, 0x0137, 0x013B, 0x00D6), packed by an independent LSB-first bit packer straight from the spec's field
//! tables (protocol/0x0112-PublicEventJoin.md and the others; _STRUCTS.md PublicEventObjectiveState,
//! PublicEventObjectiveEntry, PublicEventStatSet, PublicEventObjectiveOutcome). The crate's encoder and decoder are
//! only the things under test.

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
        // no C2S message here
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


/// PublicEventObjectiveState: u32 status, u32 count, u32 required, f32 ratio, u32 extra_state, 3-bit extra_type 0,
/// then the Byte variant's 8 bits.
fn state(b: &mut Bits, status: u32, count: u32, required: u32) {
    b.put(status as u64, 32).put(count as u64, 32).put(required as u64, 32).f32(0.0).put(3, 32).put(0, 3).put(0, 8);
}

fn st(status: u32, count: u32, required: u32) -> PublicEventObjectiveState {
    PublicEventObjectiveState {
        status,
        count,
        required_count: required,
        progress_ratio: 0.0,
        extra_state: 3,
        extra: PublicEventObjectiveExtra::Byte(PublicEventObjectiveByte { value: 0 }),
    }
}

/// PublicEventObjectiveEntry: 15 id, the state, 1 busy, u32 elapsed, u32 notification mode, u32 n + n x u32
/// locations, u32 n + n x {14 zone, 17 hex group} regions.
fn entry(b: &mut Bits, id: u32, status: u32, count: u32, elapsed: u32, locations: &[u32]) {
    b.put(id as u64, 15);
    state(b, status, count, 0);
    b.put(0, 1).put(elapsed as u64, 32).put(0, 32).u32_list(locations).put(0, 32);
}

fn en(id: u16, status: u32, count: u32, elapsed: u32, locations: Vec<u32>) -> PublicEventObjectiveEntry {
    PublicEventObjectiveEntry { objective_id: id, state: st(status, count, 0), is_busy: false, elapsed_time_ms: elapsed, notification_mode: 0, location_ids: locations, regions: vec![] }
}

#[test]
fn objective_state_update_0134() {
    // "15 objective_id, PublicEventObjectiveState": 464 at 3 of 5 (a checklist mask 0b111), active
    let mut b = Bits::new();
    b.put(464, 15);
    state(&mut b, 1, 0b111, 0);
    golden(0x0134, S2C, PublicEventObjectiveStateUpdate { objective_id: 464, state: st(1, 0b111, 0) }, &b);
}

#[test]
fn objective_snapshot_0132() {
    let mut b = Bits::new();
    entry(&mut b, 843, 1, 0, 0, &[20524]);
    golden(0x0132, S2C, PublicEventObjectiveSnapshot { objective: en(843, 1, 0, 0, vec![20524]) }, &b);
}

#[test]
fn join_0112() {
    // "14 event, 14 team, u32 elapsed, 1 paused, u32 n + entries, u32 n + locations, u32 reward type, 3 x u32
    // thresholds, 14 zone"
    let mut b = Bits::new();
    b.put(145, 14).put(0, 14).put(61_000, 32).put(0, 1).put(2, 32);
    entry(&mut b, 539, 1, 3, 14_000, &[]);
    entry(&mut b, 554, 1, 0, 14_000, &[]);
    b.u32_list(&[]).put(4, 32).put(3000, 32).put(6000, 32).put(9000, 32).put(271, 14);
    let msg = PublicEventJoin {
        public_event_id: 145,
        joined_team_id: 0,
        elapsed_time_ms: 61_000,
        timer_paused: false,
        objectives: vec![en(539, 1, 3, 14_000, vec![]), en(554, 1, 0, 14_000, vec![])],
        location_ids: vec![],
        reward_type: 4,
        reward_thresholds: [3000, 6000, 9000],
        world_zone_id: 271,
    };
    golden(0x0112, S2C, msg, &b);
}

#[test]
fn leave_aux_timer_and_single_stat() {
    let mut b = Bits::new();
    b.put(145, 14).put(3, 32);
    golden(0x0113, S2C, PublicEventLeave { public_event_id: 145, reason: 3 }, &b);
    let mut b = Bits::new();
    b.put(145, 14).put(5, 32);
    golden(0x0135, S2C, PublicEventAuxValueUpdate { public_event_id: 145, joined_team_participant_count: 5 }, &b);
    let mut b = Bits::new();
    b.put(145, 14).put(1, 1).put(1_657_000, 32);
    golden(0x0136, S2C, PublicEventTimerUpdate { public_event_id: 145, timer_paused: true, elapsed_time_ms: 1_657_000 }, &b);
    let mut b = Bits::new();
    b.put(145, 14).put(13, 32).put(7002, 32);
    golden(0x013B, S2C, PublicEventSingleStatUpdate { public_event_id: 145, stat_enum: 13, value: 7002 }, &b);
}

#[test]
fn self_stats_0137_and_end_00d6() {
    // PublicEventStatSet: u32 mask, 5-bit value count, the values
    let mut b = Bits::new();
    b.put(145, 14).put(1 << 13, 32).put(1, 5).put(7002, 32);
    golden(0x0137, S2C, PublicEventSelfStatsUpdate { public_event_id: 145, stats: PublicEventStatSet { stat_bitmask: 1 << 13, values: vec![7002] } }, &b);
    // "14 event, u32 result, u32 elapsed, stat set, u32 n teams, u32 n participants, u32 n x {15 objective, u32
    // status}, u32 tier, u32 type, 3 x u32 thresholds"
    let mut b = Bits::new();
    b.put(145, 14).put(2, 32).put(1_657_000, 32).put(1 << 13, 32).put(1, 5).put(7002, 32).put(0, 32).put(0, 32).put(2, 32);
    b.put(561, 15).put(1, 32).put(464, 15).put(2, 32);
    b.put(2, 32).put(4, 32).put(3000, 32).put(6000, 32).put(9000, 32);
    let msg = PublicEventEnd {
        public_event_id: 145,
        result: 2,
        elapsed_time_ms: 1_657_000,
        self_stats: PublicEventStatSet { stat_bitmask: 1 << 13, values: vec![7002] },
        teams: vec![],
        participants: vec![],
        objectives: vec![PublicEventObjectiveOutcome { objective_id: 561, status: 1 }, PublicEventObjectiveOutcome { objective_id: 464, status: 2 }],
        reward_tier: 2,
        reward_type: 4,
        reward_thresholds: [3000, 6000, 9000],
    };
    golden(0x00D6, S2C, msg, &b);
}

#[test]
fn adventure_vote_messages() {
    // 0x06F1 PublicEventVoteStart: 14 event, 14 vote_id, 14 vote_context_id (42 bits)
    let mut b = Bits::new();
    b.put(179, 14).put(42, 14).put(7, 14);
    golden(0x06F1, S2C, PublicEventVoteStart { public_event_id: 179, vote_id: 42, vote_context_id: 7 }, &b);

    // 0x06EE PublicEventCastVote (C2S, selector 3): 14 event, 14 vote_id, 14 vote_context_id, u32 choice_index (74 bits)
    let mut b = Bits::new();
    b.put(179, 14).put(42, 14).put(7, 14).put(2, 32);
    golden(0x06EE, C2S, PublicEventCastVote { public_event_id: 179, vote_id: 42, vote_context_id: 7, choice_index: 2 }, &b);

    // 0x06FF PublicEventVoteTallied: 14 event, 14 vote_id, u32 choice_index (60 bits)
    let mut b = Bits::new();
    b.put(179, 14).put(42, 14).put(2, 32);
    golden(0x06FF, S2C, PublicEventVoteTallied { public_event_id: 179, vote_id: 42, choice_index: 2 }, &b);

    // 0x06FD PublicEventVoteEnd: 14 event, 14 vote_id, u32 winning_choice (60 bits)
    let mut b = Bits::new();
    b.put(179, 14).put(42, 14).put(1, 32);
    golden(0x06FD, S2C, PublicEventVoteEnd { public_event_id: 179, vote_id: 42, winning_choice: 1 }, &b);

    // 0x06FE PublicEventVoteSync with 2 tallies: 14 event, 14 vote_id, 14 ctx, u32 count, n x {u32 choice, u32 votes}, 1 can_vote, u32 elapsed (235 bits)
    let mut b = Bits::new();
    b.put(419, 14).put(45, 14).put(3, 14).put(2, 32);
    b.put(0, 32).put(2, 32);
    b.put(2, 32).put(1, 32);
    b.put(1, 1).put(12_500, 32);
    golden(
        0x06FE,
        S2C,
        PublicEventVoteSync {
            public_event_id: 419,
            vote_id: 45,
            vote_context_id: 3,
            tallies: vec![
                PublicEventVoteTally { choice_index: 0, vote_count: 2 },
                PublicEventVoteTally { choice_index: 2, vote_count: 1 },
            ],
            can_vote: true,
            elapsed_time_ms: 12_500,
        },
        &b,
    );

    // 0x06FE PublicEventVoteSync with 0 tallies and can_vote = false (107 bits)
    let mut b = Bits::new();
    b.put(179, 14).put(44, 14).put(0, 14).put(0, 32).put(0, 1).put(500, 32);
    golden(
        0x06FE,
        S2C,
        PublicEventVoteSync {
            public_event_id: 179,
            vote_id: 44,
            vote_context_id: 0,
            tallies: vec![],
            can_vote: false,
            elapsed_time_ms: 500,
        },
        &b,
    );
}
