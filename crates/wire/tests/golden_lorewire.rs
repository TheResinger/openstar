//! Golden-bit tests for the lore messages: S2C 0x00E0 ZoneCompletionSnapshot, 0x00E1 ZoneCompletionUpdate and 0x00E2
//! ZoneCompletionJournalUpdate (spec protocol/0x00E0..0x00E2 and _STRUCTS.md ZoneCompletionEntry; readers
//! FUN_14008eb30 and FUN_14007a220).
//!
//! The expected bytes come from an independent LSB-first bit packer straight from the spec's field tables ("Widths are
//! bits, LSB-first, no alignment"). The crate's encoder and decoder are only the things under test.

use openstar_wire::route::{route, ConnState};
use openstar_wire::*;
use std::fmt::Debug;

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
}

/// encode == expected bytes; decode(expected) == value with only pad bits left; AnyMessage agrees; a payload cut by
/// one byte does not decode; the route is a world S2C message in 0x03DC.
fn golden<M>(op: u16, msg: M, exp: &Bits)
where
    M: Message + Clone + PartialEq + Debug + Into<AnyMessage>,
{
    assert_eq!(M::OPCODE, op, "opcode");
    assert_eq!(M::DIRECTION, Direction::S2c, "{} direction", M::NAME);
    let rt = route(op).expect("route");
    assert_eq!((rt.name, rt.direction, rt.states), (M::NAME, Direction::S2c, &[ConnState::World][..]), "route");
    assert_eq!((rt.carriers, rt.selector), (&[0x03DCu16][..], None), "{} carrier", M::NAME);
    assert!(rt.client_reads && !rt.client_writes);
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

/// Anchors the packer to bytes worked by hand: 0x00E1 "14 datacube_id, 32 progress_bitmask" with Datacube 245
/// (0b00_0000_1111_0101) and mask 1: bits 0-13 = 245, bit 14 = 1; 46 bits = 6 bytes.
#[test]
fn packer_matches_hand_worked_bytes() {
    let mut b = Bits::new();
    b.put(245, 14).put(1, 32);
    assert_eq!(b.buf, [0xF5, 0x40, 0x00, 0x00, 0x00, 0x00]);
    golden(0x00E1, ZoneCompletionUpdate { datacube_id: 245, progress_bitmask: 1 }, &b);
}

/// 0x00E1 at the field limits: the highest 14-bit id and a full mask.
#[test]
fn zone_completion_update_limits() {
    let mut b = Bits::new();
    b.put(0x3FFF, 14).put(0xFFFF_FFFF, 32);
    golden(0x00E1, ZoneCompletionUpdate { datacube_id: 0x3FFF, progress_bitmask: u32::MAX }, &b);
    let mut b = Bits::new();
    b.put(111, 14).put(0b10110, 32);
    golden(0x00E1, ZoneCompletionUpdate { datacube_id: 111, progress_bitmask: 0b10110 }, &b);
}

/// 0x00E2 "14 volume_id, 32 progress_bitmask": The Sacred Plan's volume 34, piece 0.
#[test]
fn zone_completion_journal_update() {
    let mut b = Bits::new();
    b.put(34, 14).put(1, 32);
    assert_eq!(b.buf, [0x22, 0x40, 0x00, 0x00, 0x00, 0x00]);
    golden(0x00E2, ZoneCompletionJournalUpdate { volume_id: 34, progress_bitmask: 1 }, &b);
    let mut b = Bits::new();
    b.put(16, 14).put(0x7F, 32);
    golden(0x00E2, ZoneCompletionJournalUpdate { volume_id: 16, progress_bitmask: 0x7F }, &b);
}

/// 0x00E0 "u32 n, n x {14 id, 32 mask}, u32 m, m x {14 id, 32 mask}": the counts are element counts, each entry 46
/// bits with no padding.
#[test]
fn zone_completion_snapshot() {
    // empty: two zero counts, 64 bits
    let mut b = Bits::new();
    b.put(0, 32).put(0, 32);
    golden(0x00E0, ZoneCompletionSnapshot { datacube_entries: vec![], volume_entries: vec![] }, &b);

    // two datacubes (a complete one, a partial Chronicle) and one volume
    let mut b = Bits::new();
    b.put(2, 32).put(245, 14).put(1, 32).put(111, 14).put(0b101, 32);
    b.put(1, 32).put(34, 14).put(1, 32);
    assert_eq!(b.bit, 32 + 2 * 46 + 32 + 46);
    let e = |entry_id, checklist_bitmask| ZoneCompletionEntry { entry_id, checklist_bitmask };
    golden(
        0x00E0,
        ZoneCompletionSnapshot { datacube_entries: vec![e(245, 1), e(111, 0b101)], volume_entries: vec![e(34, 1)] },
        &b,
    );
}
