//! Golden-byte tests for the housing messages.
//!
//! The expected bytes are packed here by an independent LSB-first bit packer straight from the layouts
//! read from the client's readers and writers (specs in `spec/protocol/`; 0x04DF record +0x3C is the
//! HousingResidenceInfo id); the crate's encoder is only the thing under test.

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
            // a run wider than 64 bits (the 700-bit DecorEntry padding) is zeros past bit 63; `v >> 64` overflows
            if v.checked_shr(i).unwrap_or(0) & 1 == 1 {
                self.buf[self.bit / 8] |= 1 << (self.bit % 8);
            }
            self.bit += 1;
        }
        self
    }
    fn f32(&mut self, v: f32) -> &mut Self {
        self.put(v.to_bits() as u64, 32)
    }
    fn bytes(&mut self, raw: &[u8]) -> &mut Self {
        for b in raw {
            self.put(*b as u64, 8);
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
    /// `ident` = 14 bits realm + 64 bits id.
    fn identity(&mut self, a: u64, b: u64) -> &mut Self {
        self.put(a, 14).put(b, 64)
    }
}

/// Reads n bits at a bit offset from encoded bytes (LSB-first), for the field-position checks.
fn get(buf: &[u8], off: usize, n: u32) -> u64 {
    let mut v = 0u64;
    for i in 0..n as usize {
        let p = off + i;
        if (buf[p / 8] >> (p % 8)) & 1 == 1 {
            v |= 1 << i;
        }
    }
    v
}

fn encode<M: Wire>(msg: &M) -> Vec<u8> {
    let mut w = BitWriter::new();
    msg.encode(&mut w).expect("encode");
    w.as_bytes().to_vec()
}

fn golden<M: Message + Clone + PartialEq + Debug>(op: u16, msg: M, exp: &Bits) {
    assert_eq!(M::OPCODE, op, "opcode");
    let mut w = BitWriter::new();
    msg.encode(&mut w).expect("encode");
    assert_eq!(w.as_bytes(), &exp.buf[..], "encoded bytes of 0x{op:04X}");
    let any = AnyMessage::decode(op, &exp.buf).expect("AnyMessage::decode");
    assert!(format!("{any:?}").contains(&format!("{msg:?}")), "AnyMessage decoded differently: {any:?}");
    let mut r = BitReader::new(&exp.buf);
    let back = M::decode(&mut r).expect("decode");
    assert_eq!(back, msg, "decoded message 0x{op:04X}");
}

fn hid(a: u16, b: u64) -> HousingIdentity {
    HousingIdentity { realm_id: a, id: b }
}

fn cid(a: u16, b: u64) -> CharacterIdentity {
    CharacterIdentity { realm_id: a, character_id: b }
}

fn ws(s: &str) -> WString {
    WString::from(s)
}

const RES_REALM: u16 = 0x2ABC;
const RES_ID: u64 = 0x8123_4567_89AB_CDEF;

// ---------------------------------------------------------------- DecorEntry (0x04DE table: 700 bits)

const DECOR_BITS: usize = 700;

fn decor(t: u32) -> DecorEntry {
    let f = t as f32;
    DecorEntry {
        residence: hid(RES_REALM + t as u16, RES_ID + t as u64),
        decor_id: 0xFEDC_BA98_7654_3210 + t as u64,
        decor_type: 0x8000_0004 + t,
        type_data: 0x9001_0203 + t,
        hook_sector: 0xA000_0340 + t,
        hook_index: 0xB000_0006 + t,
        plot_index: 0x7FFF_FFF0 + t,
        scale: 0.75 + f,
        position: [-1234.5 + f, 987.25 + f, -0.125 - f],
        rotation: [0.5 + f, -0.25 - f, 0.125 + f, -0.8125 - f],
        info_id: 0xC000_1234 + t,
        unit_id: 0xD000_5678 + t,
        parent_decor_id: 0x9ABC_DEF0_1357_2468 + t as u64,
        color: 0x3A5C + t as u16,
    }
}

fn decor_bits(b: &mut Bits, t: u32) {
    let f = t as f32;
    let start = b.bit;
    b.identity(RES_REALM as u64 + t as u64, RES_ID + t as u64); // +0x00, +0x08 residence ident
    b.put(0xFEDC_BA98_7654_3210 + t as u64, 64); // +0x10 decor_id
    b.put(0x8000_0004 + t as u64, 32); // +0x18 type
    b.put(0x9001_0203 + t as u64, 32); // +0x1C type-specific
    b.put(0xA000_0340 + t as u64, 32); // +0x20 hook_sector
    b.put(0xB000_0006 + t as u64, 32); // +0x24 hook_index
    b.put(0x7FFF_FFF0 + t as u64, 32); // +0x28 plot_index
    b.f32(0.75 + f); // +0x2C scale
    b.f32(-1234.5 + f).f32(987.25 + f).f32(-0.125 - f); // +0x30 position
    b.f32(0.5 + f).f32(-0.25 - f).f32(0.125 + f).f32(-0.8125 - f); // +0x3C rotation
    b.put(0xC000_1234 + t as u64, 32); // +0x4C info_id
    b.put(0xD000_5678 + t as u64, 32); // +0x50 unit_id
    b.put(0x9ABC_DEF0_1357_2468 + t as u64, 64); // +0x58 parent_decor_id
    b.put(0x3A5C + t as u64, 14); // +0x60 color
    assert_eq!(b.bit - start, DECOR_BITS, "a DecorEntry is 700 bits");
}

/// The all-zero entry the 0x050D senders leave for an unchanged option.
fn decor_zero() -> DecorEntry {
    DecorEntry {
        residence: hid(0, 0),
        decor_id: 0,
        decor_type: 0,
        type_data: 0,
        hook_sector: 0,
        hook_index: 0,
        plot_index: 0,
        scale: 0.0,
        position: [0.0; 3],
        rotation: [0.0; 4],
        info_id: 0,
        unit_id: 0,
        parent_decor_id: 0,
        color: 0,
    }
}

fn decor_records(pending: u32, ts: &[u32]) -> (HousingDecorRecords, Bits) {
    let msg = HousingDecorRecords { pending, entries: ts.iter().map(|t| decor(*t)).collect() };
    let mut b = Bits::new();
    b.put(ts.len() as u64, 32).put(pending as u64, 32);
    for t in ts {
        decor_bits(&mut b, *t);
    }
    (msg, b)
}

#[test]
fn decor_entry_is_700_bits_with_fields_where_the_table_puts_them() {
    // Packed alone: 700 bits = 88 bytes with 4 pad bits.
    let mut alone = Bits::new();
    decor_bits(&mut alone, 0);
    assert_eq!(alone.bit, 700);
    assert_eq!(alone.buf.len(), 88);
    assert_eq!(alone.buf.len() * 8 - alone.bit, 4);

    // Through the crate: 0x04DE with exactly one entry = 64 + 700 bits.
    let (msg, exp) = decor_records(0, &[0]);
    assert_eq!(exp.bit, 64 + 700);
    let enc = encode(&msg);
    assert_eq!(enc.len(), (64 + 700 + 7) / 8);
    assert_eq!(enc, exp.buf);

    // Each field at the bit offset the document's table gives (widths summed in table order).
    let e = decor(0);
    let at = |off: usize, n: u32| get(&enc, 64 + off, n);
    assert_eq!(at(0, 14), e.residence.realm_id as u64, "ident realm");
    assert_eq!(at(14, 64), e.residence.id, "ident id");
    assert_eq!(at(78, 64), e.decor_id, "+0x10 decor_id");
    assert_eq!(at(142, 32), e.decor_type as u64, "+0x18 type");
    assert_eq!(at(174, 32), e.type_data as u64, "+0x1C type-specific");
    assert_eq!(at(206, 32), e.hook_sector as u64, "+0x20 hook_sector");
    assert_eq!(at(238, 32), e.hook_index as u64, "+0x24 hook_index");
    assert_eq!(at(270, 32), e.plot_index as u64, "+0x28 plot_index");
    assert_eq!(at(302, 32), e.scale.to_bits() as u64, "+0x2C scale");
    for i in 0..3 {
        assert_eq!(at(334 + 32 * i, 32), e.position[i].to_bits() as u64, "+0x30 position[{i}]");
    }
    for i in 0..4 {
        assert_eq!(at(430 + 32 * i, 32), e.rotation[i].to_bits() as u64, "+0x3C rotation[{i}]");
    }
    assert_eq!(at(558, 32), e.info_id as u64, "+0x4C info_id");
    assert_eq!(at(590, 32), e.unit_id as u64, "+0x50 unit_id");
    assert_eq!(at(622, 64), e.parent_decor_id, "+0x58 parent_decor_id");
    assert_eq!(at(686, 14), e.color as u64, "+0x60 color");
    assert_eq!(at(700, 4), 0, "pad bits");
}

// ---------------------------------------------------------------- 0x04DE chunking shapes

#[test]
fn decor_records_chunking_shapes() {
    let chunk_len = |n: usize| (64 + 700 * n + 7) / 8;

    // 0x04DE: count 1, pending 0 (the reply to a single placement).
    let (msg, exp) = decor_records(0, &[3]);
    assert_eq!(exp.buf.len(), chunk_len(1));
    golden(0x04DE, msg, &exp);

    // 0x04DE: 3 entries with a non-zero pending.
    let (msg, exp) = decor_records(5, &[0, 1, 2]);
    assert_eq!(exp.bit, 64 + 700 * 3);
    assert_eq!(exp.buf.len(), chunk_len(3));
    assert_eq!(get(&exp.buf, 0, 32), 3);
    assert_eq!(get(&exp.buf, 32, 32), 5);
    golden(0x04DE, msg, &exp);

    // Two consecutive chunks of one residence's decor: 2 entries pending 1, then 1 entry pending 0.
    let (first, first_exp) = decor_records(1, &[0, 1]);
    assert_eq!(first_exp.buf.len(), chunk_len(2));
    let first_enc = encode(&first);
    assert_ne!(get(&first_enc, 32, 32), 0, "a chunk that is not the last carries a non-zero pending");
    golden(0x04DE, first, &first_exp);

    let (last, last_exp) = decor_records(0, &[2]);
    let last_enc = encode(&last);
    assert_eq!(get(&last_enc, 32, 32), 0, "the last chunk's pending is 0");
    assert_eq!(last_enc.len(), chunk_len(1));
    assert_eq!(last_enc.len(), (64 + 700 * last.entries.len()).div_ceil(8));
    golden(0x04DE, last, &last_exp);
}

#[test]
fn decor_records_count_zero_decodes_to_no_entries() {
    // The codec accepts count 0, but the server must never send it: the client's handler reads the first
    // record's ident before it looks at the count (0x04DE handler). A residence with no decor gets
    // no 0x04DE at all.
    let mut b = Bits::new();
    b.put(0, 32).put(0, 32);
    let mut r = BitReader::new(&b.buf);
    let msg = HousingDecorRecords::decode(&mut r).expect("decode");
    assert!(msg.entries.is_empty());
    assert_eq!(msg.pending, 0);
    let any = AnyMessage::decode(0x04DE, &b.buf).expect("AnyMessage::decode");
    assert!(format!("{any:?}").contains(&format!("{msg:?}")));
}

// ---------------------------------------------------------------- 0x04DF residence record

fn residence_name(t: u32) -> String {
    format!("Ho\u{fc}se{t}")
}

fn raw_68(t: u32) -> [u8; 64] {
    let mut raw = [0u8; 64];
    for (i, b) in raw.iter_mut().enumerate() {
        *b = (0x81 + i * 3 + t as usize) as u8;
    }
    raw
}

fn residence_record(t: u32, remove: bool) -> HousingResidenceRecord {
    HousingResidenceRecord {
        residence: hid(RES_REALM + t as u16, RES_ID + t as u64),
        unknown_10: 0x8877_6655_4433_2211 + t as u64,
        owner_character_id: 0xA1B2_C3D4_E5F6_0718 + t as u64,
        guild_id: 0xC0DE_0000_FACE_0001 + t as u64,
        residence_type: 0x2005 + t as u16,
        unknown_2c: 0x8000_002C + t,
        name: ws(&residence_name(t)),
        property_info_id: 0x8000_0038 + t,
        residence_info_id: 0x8000_003C + t,
        exterior_wallpaper: 0x8000_0040 + t,
        entryway: 0x8000_0044 + t,
        roof: 0x8000_0048 + t,
        door: 0x8000_004C + t,
        sky: 0x8000_0050 + t,
        music: 0x8000_0054 + t,
        ground: 0x8000_0058 + t,
        flags: 0x8000_0003 + t,
        harvest_split: 0x8000_0060 + t,
        garden_split: 0x8000_0064 + t,
        raw_68: raw_68(t),
        remove,
    }
}

fn residence_record_bits(b: &mut Bits, t: u32, remove: bool) {
    let t64 = t as u64;
    b.identity(RES_REALM as u64 + t64, RES_ID + t64); // +0x00, +0x08
    b.put(0x8877_6655_4433_2211 + t64, 64); // +0x10 unresolved
    b.put(0xA1B2_C3D4_E5F6_0718 + t64, 64); // +0x18 owner_character_id
    b.put(0xC0DE_0000_FACE_0001 + t64, 64); // +0x20 guild_id
    b.put(0x2005 + t64, 14); // +0x28 residence_type
    b.put(0x8000_002C + t64, 32); // +0x2C unresolved
    b.wstring(&residence_name(t)); // +0x30 name
    b.put(0x8000_0038 + t64, 32); // +0x38 HousingPropertyInfo id
    b.put(0x8000_003C + t64, 32); // +0x3C HousingResidenceInfo id (later research)
    b.put(0x8000_0040 + t64, 32); // +0x40 exterior wallpaper
    b.put(0x8000_0044 + t64, 32); // +0x44 entryway
    b.put(0x8000_0048 + t64, 32); // +0x48 roof
    b.put(0x8000_004C + t64, 32); // +0x4C door
    b.put(0x8000_0050 + t64, 32); // +0x50 sky
    b.put(0x8000_0054 + t64, 32); // +0x54 music
    b.put(0x8000_0058 + t64, 32); // +0x58 ground
    b.put(0x8000_0003 + t64, 32); // +0x5C flags
    b.put(0x8000_0060 + t64, 32); // +0x60 harvest split
    b.put(0x8000_0064 + t64, 32); // +0x64 garden split
    b.bytes(&raw_68(t)); // +0x68 64 raw bytes
    b.put(remove as u64, 1); // +0xA8 remove
}

/// Table widths of a 0x04DF record without the name's units: 78 + 3 x 64 + 14 + 32 + 12 x 32 + 512 + 1.
const RESIDENCE_FIXED_BITS: usize = 78 + 3 * 64 + 14 + 32 + 12 * 32 + 512 + 1;

#[test]
fn residence_records_one_record_and_remove() {
    assert_eq!(RESIDENCE_FIXED_BITS, 1213);
    let name_bits = 8 + 16 * residence_name(0).encode_utf16().count();

    // 0x04DF: one record, remove 0.
    let mut b = Bits::new();
    b.put(1, 32);
    residence_record_bits(&mut b, 0, false);
    assert_eq!(b.bit, 32 + RESIDENCE_FIXED_BITS + name_bits, "record size from the table");
    let msg = HousingResidenceRecords { records: vec![residence_record(0, false)] };
    let enc = encode(&msg);
    assert_eq!(enc.len(), (32 + RESIDENCE_FIXED_BITS + name_bits).div_ceil(8));
    // The remove bit is the record's last bit; the ident is its first.
    assert_eq!(get(&enc, 32 + RESIDENCE_FIXED_BITS + name_bits - 1, 1), 0);
    assert_eq!(get(&enc, 32, 14), RES_REALM as u64);
    // +0x38 and +0x3C follow the name directly.
    let after_name = 32 + 78 + 3 * 64 + 14 + 32 + name_bits;
    assert_eq!(get(&enc, after_name, 32), 0x8000_0038);
    assert_eq!(get(&enc, after_name + 32, 32), 0x8000_003C);
    golden(0x04DF, msg, &b);

    // 0x04DF: remove set.
    let mut b = Bits::new();
    b.put(1, 32);
    residence_record_bits(&mut b, 1, true);
    let msg = HousingResidenceRecords { records: vec![residence_record(1, true)] };
    let enc = encode(&msg);
    assert_eq!(get(&enc, b.bit - 1, 1), 1, "remove is the last bit");
    golden(0x04DF, msg, &b);

    // 0x04DF: two records, the second a removal.
    let mut b = Bits::new();
    b.put(2, 32);
    residence_record_bits(&mut b, 2, false);
    residence_record_bits(&mut b, 3, true);
    golden(0x04DF, HousingResidenceRecords { records: vec![residence_record(2, false), residence_record(3, true)] }, &b);
}

// ---------------------------------------------------------------- 0x04E1 plot record (611 bits)

const PLOT_BITS: usize = 611;

fn plot_raw_10(t: u32) -> [u8; 20] {
    let mut raw = [0u8; 20];
    for (i, b) in raw.iter_mut().enumerate() {
        *b = (0xF0 - i * 7 - t as usize) as u8;
    }
    raw
}

fn plot_record(t: u32) -> HousingPlotRecord {
    let f = t as f32;
    HousingPlotRecord {
        unknown_0: 0x8000_0A00 + t,
        plug_item_id: 0x9000_0B04 + t,
        plug_facing: 0xA000_0C08 + t,
        plot_info_id: 0xB000_0D0C + t,
        raw_10: plot_raw_10(t),
        contribution_totals: [0x8000_0101 + t, 0x9000_0202 + t, 0xA000_0303 + t, 0xB000_0404 + t, 0xC000_0505 + t],
        charges_remaining: -5 - t as i32,
        upkeep_days: 6.5 + f,
        state: (4 + t as u8) & 7,
        build_stage: 0x8000_0007 + t,
        build_progress: 0.75 - f,
        build_days: -1234.5 + f,
    }
}

fn plot_record_bits(b: &mut Bits, t: u32) {
    let t64 = t as u64;
    let f = t as f32;
    let start = b.bit;
    b.put(0x8000_0A00 + t64, 32); // +0x00 unresolved
    b.put(0x9000_0B04 + t64, 32); // +0x04 plug_item_id
    b.put(0xA000_0C08 + t64, 32); // +0x08 plug_facing
    b.put(0xB000_0D0C + t64, 32); // +0x0C HousingPlotInfo id
    b.bytes(&plot_raw_10(t)); // +0x10 20 raw bytes
    for w in [0x8000_0101u32, 0x9000_0202, 0xA000_0303, 0xB000_0404, 0xC000_0505] {
        b.bytes(&(w + t).to_le_bytes()); // +0x24 20 raw bytes = five u32 contribution totals
    }
    b.put((-5i32 - t as i32) as u32 as u64, 32); // +0x38 charges_remaining (signed)
    b.f32(6.5 + f); // +0x3C days until upkeep expiry
    b.put((4 + t64) & 7, 3); // +0x40 state
    b.put(0x8000_0007 + t64, 32); // +0x44 build_stage
    b.f32(0.75 - f); // +0x48 build progress
    b.f32(-1234.5 + f); // +0x4C build timer days
    assert_eq!(b.bit - start, PLOT_BITS, "a plot record is 611 bits");
}

#[test]
fn plot_records_two_plots_of_611_bits() {
    // 0x04E1: ident, u32 count, 2 plots.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(2, 32);
    plot_record_bits(&mut b, 0);
    plot_record_bits(&mut b, 1);
    assert_eq!(b.bit, 78 + 32 + 2 * 611);
    let msg = HousingPlotRecords { residence: hid(RES_REALM, RES_ID), plots: vec![plot_record(0), plot_record(1)] };
    let enc = encode(&msg);
    assert_eq!(enc.len(), (78 + 32 + 2 * 611usize).div_ceil(8));
    // Second plot starts 611 bits after the first; state sits 512 bits into a record.
    assert_eq!(get(&enc, 110 + 611, 32), 0x8000_0A01);
    assert_eq!(get(&enc, 110 + 512, 3), 4);
    assert_eq!(get(&enc, 110 + 611 + 512, 3), 5);
    golden(0x04E1, msg, &b);
}

// ---------------------------------------------------------------- 0x050B, 0x050D, 0x0510

#[test]
fn update_housing_decor_modes_and_flags() {
    // 0x050B: 3 mode, u32 count, count x DecorEntry, count x 1 flag. Mode 1, two entries.
    let mut b = Bits::new();
    b.put(1, 3).put(2, 32);
    decor_bits(&mut b, 0);
    decor_bits(&mut b, 1);
    b.put(1, 1).put(0, 1);
    assert_eq!(b.bit, 3 + 32 + 2 * 700 + 2);
    let msg = UpdateHousingDecor { mode: 1, entries: vec![decor(0), decor(1)], flags: vec![true, false] };
    let enc = encode(&msg);
    assert_eq!(get(&enc, 3 + 32 + 1400, 2), 0b01, "the flags follow all entries");
    golden(0x050B, msg, &b);

    // 0x050B: mode 0, one entry, flag set.
    let mut b = Bits::new();
    b.put(0, 3).put(1, 32);
    decor_bits(&mut b, 4);
    b.put(1, 1);
    assert_eq!(b.bit, 3 + 32 + 700 + 1);
    golden(0x050B, UpdateHousingDecor { mode: 0, entries: vec![decor(4)], flags: vec![true] }, &b);

    // 0x050B: mode 2 (destroy), one entry, flag clear; the widest mode value the three bits hold too.
    let mut b = Bits::new();
    b.put(2, 3).put(1, 32);
    decor_bits(&mut b, 5);
    b.put(0, 1);
    golden(0x050B, UpdateHousingDecor { mode: 2, entries: vec![decor(5)], flags: vec![false] }, &b);
    let mut b = Bits::new();
    b.put(6, 3).put(0, 32);
    golden(0x050B, UpdateHousingDecor { mode: 6, entries: vec![], flags: vec![] }, &b);
}

#[test]
fn update_interior_wallpaper_carries_six_entries() {
    // 0x050D: 6 x u32 replaces_existing, then exactly 6 DecorEntry.
    let replaces = [0x8000_0001u32, 0, 0x9000_0003, 1, 0xA000_0005, 0xB000_0006];
    let mut b = Bits::new();
    for r in replaces {
        b.put(r as u64, 32);
    }
    for t in 0..6 {
        decor_bits(&mut b, t);
    }
    assert_eq!(b.bit, 6 * 32 + 6 * 700);
    let msg = UpdateInteriorWallpaper { replaces_existing: replaces, entries: std::array::from_fn(|i| decor(i as u32)) };
    assert_eq!(encode(&msg).len(), (6 * 32 + 6 * 700usize).div_ceil(8));
    golden(0x050D, msg, &b);

    // 0x050D as RemoveInteriorWallpaper sends it: one filled option, the others all-zero.
    let mut b = Bits::new();
    for r in [0u32, 0, 1, 0, 0, 0] {
        b.put(r as u64, 32);
    }
    b.put(0, 700 / 2).put(0, 700 / 2).put(0, 700 / 2).put(0, 700 / 2);
    decor_bits(&mut b, 2);
    b.put(0, 700 / 2).put(0, 700 / 2).put(0, 700 / 2).put(0, 700 / 2).put(0, 700 / 2).put(0, 700 / 2);
    assert_eq!(b.bit, 6 * 32 + 6 * 700);
    let mut entries: [DecorEntry; 6] = std::array::from_fn(|_| decor_zero());
    entries[2] = decor(2);
    golden(0x050D, UpdateInteriorWallpaper { replaces_existing: [0, 0, 1, 0, 0, 0], entries }, &b);
}

#[test]
fn update_housing_plug_cost_blocks() {
    // 0x0510: ident, u32 plot info id, u32 plug item, u32 facing, u32 (=0), 3 op, 5 x 20 raw bytes.
    let words = |i: u32| -> [u32; 5] {
        [0x8000_1000 + i, 0x9100_2000 + i, 0xA200_3000 + i, 0xB300_4000 + i, 0xC400_5000 + i]
    };
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID);
    b.put(0x8000_0010, 32).put(0x9000_0014, 32).put(0xA000_0004, 32).put(0xB000_001C, 32).put(5, 3);
    for i in 0..5u32 {
        // One 20-byte block, bytes in memory order (the Rust struct holds it as five little-endian u32).
        let mut block = [0u8; 20];
        for (k, w) in words(i).iter().enumerate() {
            block[k * 4..k * 4 + 4].copy_from_slice(&w.to_le_bytes());
        }
        b.bytes(&block);
    }
    assert_eq!(b.bit, 78 + 4 * 32 + 3 + 5 * 160);
    let msg = UpdateHousingPlug {
        residence: hid(RES_REALM, RES_ID),
        plot_info_id: 0x8000_0010,
        plug_item_id: 0x9000_0014,
        facing: 0xA000_0004,
        unknown_1c: 0xB000_001C,
        op: 5,
        costs: std::array::from_fn(|i| HousingPlugCostBlock { words: words(i as u32) }),
    };
    let enc = encode(&msg);
    assert_eq!(enc.len(), (78 + 4 * 32 + 3 + 5 * 160usize).div_ceil(8));
    // The first u32 of block i is the contribution requirement of slot i.
    for i in 0..5usize {
        assert_eq!(get(&enc, 78 + 128 + 3 + 160 * i, 32), 0x8000_1000 + i as u64, "head of block {i}");
    }
    golden(0x0510, msg, &b);

    // 0x0510 as PlacePlug sends it: op 1, facing 4, cost heads only.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID);
    b.put(0x0123, 32).put(0x0456, 32).put(4, 32).put(0, 32).put(1, 3);
    for i in 0..5u64 {
        b.put(0x8000_0100 + i, 32).put(0, 64).put(0, 64);
    }
    golden(
        0x0510,
        UpdateHousingPlug {
            residence: hid(RES_REALM, RES_ID),
            plot_info_id: 0x0123,
            plug_item_id: 0x0456,
            facing: 4,
            unknown_1c: 0,
            op: 1,
            costs: std::array::from_fn(|i| HousingPlugCostBlock { words: [0x8000_0100 + i as u32, 0, 0, 0, 0] }),
        },
        &b,
    );
}

// ---------------------------------------------------------------- 0x0262 kind 15 body

#[test]
fn register_unit_plug_struct() {
    // RegisterUnitPlug = 14 bits socket id, 15 bits world id, 6 bits param (35 bits).
    let mut b = Bits::new();
    b.put(0x2ABC, 14).put(0x5A5C, 15).put(0x2B, 6);
    assert_eq!(b.bit, 35);
    let plug = RegisterUnitPlug { socket_id: 0x2ABC, world_id: 0x5A5C, param: 0x2B };
    let mut w = BitWriter::new();
    Wire::encode(&plug, &mut w).expect("encode");
    assert_eq!(w.as_bytes(), &b.buf[..]);
    assert_eq!(w.as_bytes().len(), 5);
    let mut r = BitReader::new(&b.buf);
    let back = <RegisterUnitPlug as Wire>::decode(&mut r).expect("decode");
    assert_eq!(back, plug);
}

// ---------------------------------------------------------------- S2C: residence, plots, results

#[test]
fn s2c_residence_and_plot_messages() {
    // 0x010E HousingIdentifiers: u64 owned residence id, u64, u32 flags.
    let mut b = Bits::new();
    b.put(RES_ID, 64).put(0x9988_7766_5544_3322, 64).put(0x8000_0004, 32);
    golden(0x010E, HousingIdentifiers { owned_residence_id: RES_ID, unknown_8: 0x9988_7766_5544_3322, flags: 0x8000_0004 }, &b);

    // 0x04DF HousingResidenceRecords: u32 n, n x record.
    let mut b = Bits::new();
    b.put(1, 32);
    residence_record_bits(&mut b, 7, false);
    golden(0x04DF, HousingResidenceRecords { records: vec![residence_record(7, false)] }, &b);

    // 0x04E1 HousingPlotRecords: ident, u32 n, n x plot (one plot here).
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(1, 32);
    plot_record_bits(&mut b, 2);
    golden(0x04E1, HousingPlotRecords { residence: hid(RES_REALM, RES_ID), plots: vec![plot_record(2)] }, &b);

    // 0x053B HousingPlotPresentationUpdate: ident, u32 plot index, u32 build stage, 3 state.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(0x8000_0003, 32).put(0x9000_0007, 32).put(4, 3);
    golden(
        0x053B,
        HousingPlotPresentationUpdate { residence: hid(RES_REALM, RES_ID), plot_index: 0x8000_0003, build_stage: 0x9000_0007, state: 4 },
        &b,
    );

    // 0x0533 HousingResidencePrivilege: ident, u32 privilege.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(0x8000_0002, 32);
    golden(0x0533, HousingResidencePrivilege { residence: hid(RES_REALM, RES_ID), privilege: 0x8000_0002 }, &b);

    // 0x0536 HousingResult: ident, wstr name, 7 result.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).wstring("Kit Br\u{ef}nny").put(0x55, 7);
    golden(0x0536, HousingResult { residence: hid(RES_REALM, RES_ID), name: ws("Kit Br\u{ef}nny"), result: 0x55 }, &b);
}

// ---------------------------------------------------------------- S2C: decor

#[test]
fn s2c_decor_messages() {
    // 0x04DE HousingDecorRecords: u32 n, u32 pending, n x DecorEntry(700).
    let (msg, exp) = decor_records(0x8000_0002, &[6, 7]);
    golden(0x04DE, msg, &exp);

    // 0x053A BindHousingDecorUnit: ident, u64 decor id, u32 unit id.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(0xFEDC_BA98_7654_3210, 64).put(0xD000_5678, 32);
    golden(0x053A, BindHousingDecorUnit { residence: hid(RES_REALM, RES_ID), decor_id: 0xFEDC_BA98_7654_3210, unit_id: 0xD000_5678 }, &b);

    // 0x051F HousingPlotDecorCrated: ident, u32 plot index.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(0x8000_0005, 32);
    golden(0x051F, HousingPlotDecorCrated { residence: hid(RES_REALM, RES_ID), plot_index: 0x8000_0005 }, &b);
}

// ---------------------------------------------------------------- S2C: lists

fn neighborhood_record(t: u32) -> HousingNeighborhoodRecord {
    HousingNeighborhoodRecord {
        unknown_0: 0x8111_2222_3333_4444 + t as u64,
        unknown_8: 0x2A01 + t as u16,
        unknown_c: 0x3B02 + t as u16,
        unknown_10: 0x9555_6666_7777_8888 + t as u64,
        name: ws(&format!("N\u{e9}ighbourhood{t}")),
        unknown_20: [0x8000_0020 + t, 0x9000_0024 + t, 0xA000_0028 + t],
    }
}

fn neighborhood_record_bits(b: &mut Bits, t: u32) {
    let t64 = t as u64;
    // entry FUN_14009cbe0: 64, 14, 14, 64, wstr name, 3 x 32
    b.put(0x8111_2222_3333_4444 + t64, 64).put(0x2A01 + t64, 14).put(0x3B02 + t64, 14);
    b.put(0x9555_6666_7777_8888 + t64, 64);
    b.wstring(&format!("N\u{e9}ighbourhood{t}"));
    b.put(0x8000_0020 + t64, 32).put(0x9000_0024 + t64, 32).put(0xA000_0028 + t64, 32);
}

#[test]
fn s2c_list_messages() {
    // 0x04DD HousingPlacedResidences: u32 n, n x {ident, wstr name, u32 property index}.
    let mut b = Bits::new();
    b.put(2, 32);
    b.identity(0x2ABC, RES_ID).wstring("Av\u{e9}ry").put(0x8000_0001, 32);
    b.identity(0x1543, 0x7FED_CBA9_8765_4321).wstring("").put(0x9000_0002, 32);
    golden(
        0x04DD,
        HousingPlacedResidences {
            entries: vec![
                HousingPlacedResidence { residence: hid(0x2ABC, RES_ID), player_name: ws("Av\u{e9}ry"), property_index: 0x8000_0001 },
                HousingPlacedResidence { residence: hid(0x1543, 0x7FED_CBA9_8765_4321), player_name: ws(""), property_index: 0x9000_0002 },
            ],
        },
        &b,
    );

    // 0x0526 HousingCommunitySearchRecords and 0x0527 HousingResidenceSearchRecords: u32 n, n x {ident, wstr, wstr}.
    let search = || {
        vec![
            HousingSearchRecord { ident: hid(0x2ABC, RES_ID), name: ws("First pl\u{e5}ce"), owner_name: ws("Owner One") },
            HousingSearchRecord { ident: hid(0x3001, 0xC000_0000_0000_0002), name: ws("B"), owner_name: ws("") },
        ]
    };
    let mut b = Bits::new();
    b.put(2, 32);
    b.identity(0x2ABC, RES_ID).wstring("First pl\u{e5}ce").wstring("Owner One");
    b.identity(0x3001, 0xC000_0000_0000_0002).wstring("B").wstring("");
    golden(0x0526, HousingCommunitySearchRecords { records: search() }, &b);
    golden(0x0527, HousingResidenceSearchRecords { records: search() }, &b);

    // 0x04FE HousingHarvestItemsSent: u32 n, n x u32 item ids, n x u32 counts.
    let mut b = Bits::new();
    b.put(3, 32);
    b.put(0x8000_1111, 32).put(0x9000_2222, 32).put(0xA000_3333, 32);
    b.put(0xB000_0001, 32).put(0xC000_0002, 32).put(0xD000_0003, 32);
    golden(
        0x04FE,
        HousingHarvestItemsSent {
            item_ids: vec![0x8000_1111, 0x9000_2222, 0xA000_3333],
            counts: vec![0xB000_0001, 0xC000_0002, 0xD000_0003],
        },
        &b,
    );

    // 0x0508 HousingPlugCatalog: u32 n, n x {u64, u32 plug item, u32, u32}, 2 selector.
    let mut b = Bits::new();
    b.put(2, 32);
    b.put(0x8AAA_BBBB_CCCC_DDDD, 64).put(0x8000_0101, 32).put(0x9000_0202, 32).put(0xA000_0303, 32);
    b.put(0x9EEE_FFFF_0000_1111, 64).put(0xB000_0404, 32).put(0xC000_0505, 32).put(0xD000_0606, 32);
    b.put(2, 2);
    golden(
        0x0508,
        HousingPlugCatalog {
            entries: vec![
                HousingPlugCatalogEntry { unknown_0: 0x8AAA_BBBB_CCCC_DDDD, plug_item_id: 0x8000_0101, unknown_c: 0x9000_0202, unknown_10: 0xA000_0303 },
                HousingPlugCatalogEntry { unknown_0: 0x9EEE_FFFF_0000_1111, plug_item_id: 0xB000_0404, unknown_c: 0xC000_0505, unknown_10: 0xD000_0606 },
            ],
            selector: 2,
        },
        &b,
    );

    // 0x0506 HousingNeighborhoodRecords: 14, u32 n, n x {u64, 14, 14, u64, wstr, 3 x u32}.
    let mut b = Bits::new();
    b.put(0x2F0D, 14).put(2, 32);
    neighborhood_record_bits(&mut b, 0);
    neighborhood_record_bits(&mut b, 1);
    golden(0x0506, HousingNeighborhoodRecords { unknown_0: 0x2F0D, records: vec![neighborhood_record(0), neighborhood_record(1)] }, &b);

    // 0x0501 HousingNeighborhoodName: exactly one such record, no count.
    let mut b = Bits::new();
    neighborhood_record_bits(&mut b, 9);
    golden(0x0501, HousingNeighborhoodName { record: neighborhood_record(9) }, &b);
}

// ---------------------------------------------------------------- S2C: neighbours

fn neighbor(t: u32) -> HousingNeighborEntry {
    HousingNeighborEntry {
        id_0: 0x8ABC_0000_0000_0100 + t as u64,
        unknown_8: 0x9DEF_0000_0000_0200 + t as u64,
        character: cid(0x2C01 + t as u16, 0xA123_4567_89AB_CDE0 + t as u64),
        permission: 0x8000_0002 + t,
    }
}

fn neighbor_bits(b: &mut Bits, t: u32) {
    let t64 = t as u64;
    // entry FUN_14009cf10: 64, 64, ident neighbour character, 32 permission
    b.put(0x8ABC_0000_0000_0100 + t64, 64).put(0x9DEF_0000_0000_0200 + t64, 64);
    b.identity(0x2C01 + t64, 0xA123_4567_89AB_CDE0 + t64);
    b.put(0x8000_0002 + t64, 32);
}

#[test]
fn s2c_neighbor_messages() {
    // 0x0507 HousingNeighborRecords: u32 n, n x {u64, u64, ident, u32 permission}.
    let mut b = Bits::new();
    b.put(2, 32);
    neighbor_bits(&mut b, 0);
    neighbor_bits(&mut b, 1);
    assert_eq!(b.bit, 32 + 2 * (64 + 64 + 78 + 32));
    golden(0x0507, HousingNeighborRecords { entries: vec![neighbor(0), neighbor(1)] }, &b);
    // 0x0507 with an empty list (valid: fires HousingNeighborsLoaded).
    let mut b = Bits::new();
    b.put(0, 32);
    golden(0x0507, HousingNeighborRecords { entries: vec![] }, &b);

    // 0x0519 HousingNeighborUpdate: one entry, 3 op.
    let mut b = Bits::new();
    neighbor_bits(&mut b, 2);
    b.put(6, 3);
    golden(0x0519, HousingNeighborUpdate { entry: neighbor(2), op: 6 }, &b);

    // 0x0516 HousingNeighborEntry0516: one entry, 7 bits.
    let mut b = Bits::new();
    neighbor_bits(&mut b, 3);
    b.put(0x55, 7);
    golden(0x0516, HousingNeighborEntry0516 { entry: neighbor(3), unknown: 0x55 }, &b);

    // 0x0514 HousingNeighborInvite: ident, wstr inviter name.
    let mut b = Bits::new();
    b.identity(0x2C09, 0xA123_4567_89AB_CDE9).wstring("Inv\u{ee}ter");
    golden(0x0514, HousingNeighborInvite { inviter: cid(0x2C09, 0xA123_4567_89AB_CDE9), inviter_name: ws("Inv\u{ee}ter") }, &b);
}

// ---------------------------------------------------------------- C2S: decor

#[test]
fn c2s_decor_messages() {
    // 0x050B UpdateHousingDecor: 3 mode, u32 n, n x DecorEntry(700), n x 1.
    let mut b = Bits::new();
    b.put(1, 3).put(1, 32);
    decor_bits(&mut b, 8);
    b.put(1, 1);
    golden(0x050B, UpdateHousingDecor { mode: 1, entries: vec![decor(8)], flags: vec![true] }, &b);

    // 0x050D UpdateInteriorWallpaper: 6 x u32, 6 x DecorEntry(700).
    let mut b = Bits::new();
    for i in 0..6u64 {
        b.put(0x8000_0000 + i, 32);
    }
    for t in 10..16 {
        decor_bits(&mut b, t);
    }
    golden(
        0x050D,
        UpdateInteriorWallpaper {
            replaces_existing: std::array::from_fn(|i| 0x8000_0000 + i as u32),
            entries: std::array::from_fn(|i| decor(10 + i as u32)),
        },
        &b,
    );

    // 0x04F5 DonateDecorToCommunity: u32 n (=1), n x DecorEntry(700).
    let mut b = Bits::new();
    b.put(1, 32);
    decor_bits(&mut b, 9);
    assert_eq!(b.bit, 32 + 700);
    golden(0x04F5, DonateDecorToCommunity { entries: vec![decor(9)] }, &b);

    // 0x04E7 DepositDecorItem: u64 item location.
    let mut b = Bits::new();
    b.put(0x8123_4567_89AB_CDEF, 64);
    golden(0x04E7, DepositDecorItem { item_location: 0x8123_4567_89AB_CDEF }, &b);

    // 0x04EC CrateAllDecor: ident.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID);
    assert_eq!(b.bit, 78);
    golden(0x04EC, CrateAllDecor { residence: hid(RES_REALM, RES_ID) }, &b);

    // 0x04EA RequestCommunityRemoveResidence: ident.
    let mut b = Bits::new();
    b.identity(0x3555, 0xB123_4567_89AB_CD01);
    golden(0x04EA, RequestCommunityRemoveResidence { residence: hid(0x3555, 0xB123_4567_89AB_CD01) }, &b);

    // 0x04E6 HousingDecorPropTransform: ident, u64, u32, 3, 3 x f32 position, 4 x f32 rotation.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(0xFEDC_BA98_7654_3210, 64).put(0xC000_1234, 32).put(6, 3);
    b.f32(-1234.5).f32(987.25).f32(-0.125);
    b.f32(0.5).f32(-0.25).f32(0.125).f32(-0.8125);
    assert_eq!(b.bit, 78 + 64 + 32 + 3 + 7 * 32);
    golden(
        0x04E6,
        HousingDecorPropTransform {
            residence: hid(RES_REALM, RES_ID),
            decor_id: 0xFEDC_BA98_7654_3210,
            info_id: 0xC000_1234,
            op: 6,
            position: [-1234.5, 987.25, -0.125],
            rotation: [0.5, -0.25, 0.125, -0.8125],
        },
        &b,
    );
}

// ---------------------------------------------------------------- C2S: residence settings, plugs

#[test]
fn c2s_residence_messages() {
    // 0x00C9 SetResidencePrivacy: u32 privacy level.
    let mut b = Bits::new();
    b.put(0x8000_0003, 32);
    golden(0x00C9, SetResidencePrivacy { privacy_level: 0x8000_0003 }, &b);

    // 0x050A ModifyResidenceDecor: ident, 7 x u32 (exterior wallpaper, roof, entry, door, sky, music, ground), 3.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID);
    b.put(0x8000_0A01, 32).put(0x9000_0A02, 32).put(0xA000_0A03, 32).put(0xB000_0A04, 32);
    b.put(0xC000_0A05, 32).put(0xD000_0A06, 32).put(0xE000_0A07, 32).put(5, 3);
    golden(
        0x050A,
        ModifyResidenceDecor {
            residence: hid(RES_REALM, RES_ID),
            exterior_wallpaper: 0x8000_0A01,
            roof: 0x9000_0A02,
            entry: 0xA000_0A03,
            door: 0xB000_0A04,
            sky: 0xC000_0A05,
            music: 0xD000_0A06,
            ground: 0xE000_0A07,
            unknown_tail: 5,
        },
        &b,
    );

    // 0x050E SetResidenceOptions: ident, u32 flags, 3 harvest, 3 garden.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(0x8000_0003, 32).put(5, 3).put(6, 3);
    golden(0x050E, SetResidenceOptions { residence: hid(RES_REALM, RES_ID), flags: 0x8000_0003, harvest_split: 5, garden_split: 6 }, &b);

    // 0x0510 UpdateHousingPlug: ident, 4 x u32, 3 op, 5 x 20 bytes (op 2 = RemovePlug: all blocks zero).
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(0x8000_0077, 32).put(0, 32).put(0x9000_0002, 32).put(0, 32).put(2, 3);
    b.bytes(&[0u8; 100]);
    golden(
        0x0510,
        UpdateHousingPlug {
            residence: hid(RES_REALM, RES_ID),
            plot_info_id: 0x8000_0077,
            plug_item_id: 0,
            facing: 0x9000_0002,
            unknown_1c: 0,
            op: 2,
            costs: std::array::from_fn(|_| HousingPlugCostBlock { words: [0; 5] }),
        },
        &b,
    );

    // 0x0525 RequestPlugCatalog: ident, 2 kind.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(2, 2);
    golden(0x0525, RequestPlugCatalog { residence: hid(RES_REALM, RES_ID), kind: 2 }, &b);

    // 0x053C SetResidenceEditMode: ident, 1 enabled.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(1, 1);
    assert_eq!(b.bit, 79);
    golden(0x053C, SetResidenceEditMode { residence: hid(RES_REALM, RES_ID), enabled: true }, &b);

    // 0x0538 SetCommunityPrivacy: ident, 1 private.
    let mut b = Bits::new();
    b.identity(0x3555, 0xB123_4567_89AB_CD01).put(1, 1);
    golden(0x0538, SetCommunityPrivacy { community: hid(0x3555, 0xB123_4567_89AB_CD01), private: true }, &b);
    let mut b = Bits::new();
    b.identity(0x3555, 0xB123_4567_89AB_CD01).put(0, 1);
    golden(0x0538, SetCommunityPrivacy { community: hid(0x3555, 0xB123_4567_89AB_CD01), private: false }, &b);

    // 0x0529 RenameResidence: ident, wstr; a 130-unit name takes the long (15-bit) length form.
    let long: String = (0..130).map(|i| char::from(b'a' + (i % 26) as u8)).collect();
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).wstring(&long);
    assert_eq!(b.bit, 78 + 16 + 130 * 16);
    golden(0x0529, RenameResidence { residence: hid(RES_REALM, RES_ID), name: ws(&long) }, &b);
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).wstring("Ch\u{e2}teau");
    golden(0x0529, RenameResidence { residence: hid(RES_REALM, RES_ID), name: ws("Ch\u{e2}teau") }, &b);
}

// ---------------------------------------------------------------- C2S: neighbours

#[test]
fn c2s_neighbor_messages() {
    // 0x0512 InviteHousingNeighbor: ident, wstr.
    let mut b = Bits::new();
    b.identity(0x2C01, 0xA123_4567_89AB_CDE0).wstring("Fri\u{e9}nd");
    golden(0x0512, InviteHousingNeighbor { character: cid(0x2C01, 0xA123_4567_89AB_CDE0), name: ws("Fri\u{e9}nd") }, &b);
    // 0x0512 by name: zero ident and the name.
    let mut b = Bits::new();
    b.identity(0, 0).wstring("ByName");
    golden(0x0512, InviteHousingNeighbor { character: cid(0, 0), name: ws("ByName") }, &b);

    // 0x0513 AnswerNeighborInvite: 1 accept.
    let mut b = Bits::new();
    b.put(1, 1);
    assert_eq!(b.buf, [1]);
    golden(0x0513, AnswerNeighborInvite { accept: true }, &b);
    let mut b = Bits::new();
    b.put(0, 1);
    golden(0x0513, AnswerNeighborInvite { accept: false }, &b);

    // 0x0515 EvictHousingNeighbor: ident, wstr.
    let mut b = Bits::new();
    b.identity(0x2C02, 0xA123_4567_89AB_CDE1).wstring("");
    golden(0x0515, EvictHousingNeighbor { character: cid(0x2C02, 0xA123_4567_89AB_CDE1), name: ws("") }, &b);

    // 0x0518 SetNeighborPermission: ident, wstr, u32 permission.
    let mut b = Bits::new();
    b.identity(0x2C03, 0xA123_4567_89AB_CDE2).wstring("R\u{f6}ommate").put(0x8000_0001, 32);
    golden(
        0x0518,
        SetNeighborPermission { character: cid(0x2C03, 0xA123_4567_89AB_CDE2), name: ws("R\u{f6}ommate"), permission: 0x8000_0001 },
        &b,
    );
}

// ---------------------------------------------------------------- C2S: visiting

#[test]
fn c2s_visit_messages() {
    // 0x0531 VisitHousingResidence: u64 (=0), ident character, wstr, ident community, wstr.
    let mut b = Bits::new();
    b.put(0x8000_0000_0000_0531, 64);
    b.identity(0x2C01, 0xA123_4567_89AB_CDE0).wstring("Vis\u{ef}ted");
    b.identity(0x3555, 0xB123_4567_89AB_CD01).wstring("Commune");
    golden(
        0x0531,
        VisitHousingResidence {
            unknown_0: 0x8000_0000_0000_0531,
            character: cid(0x2C01, 0xA123_4567_89AB_CDE0),
            character_name: ws("Vis\u{ef}ted"),
            community: hid(0x3555, 0xB123_4567_89AB_CD01),
            community_name: ws("Commune"),
        },
        &b,
    );
    // 0x0531 as VisitNeighborResidence sends it: only the character identity filled.
    let mut b = Bits::new();
    b.put(0, 64).identity(0x2C01, 0xA123_4567_89AB_CDE0).wstring("").identity(0, 0).wstring("");
    assert_eq!(b.bit, 64 + 78 + 8 + 78 + 8);
    golden(
        0x0531,
        VisitHousingResidence {
            unknown_0: 0,
            character: cid(0x2C01, 0xA123_4567_89AB_CDE0),
            character_name: ws(""),
            community: hid(0, 0),
            community_name: ws(""),
        },
        &b,
    );

    // 0x052D RequestRandomResidenceList, 0x052C RequestRandomCommunityList, 0x052A RequestHousingPlacedResidences,
    // 0x052E RequestReturnHome: empty.
    let empty = Bits::new();
    golden(0x052D, RequestRandomResidenceList {}, &empty);
    golden(0x052C, RequestRandomCommunityList {}, &empty);
    golden(0x052A, RequestHousingPlacedResidences {}, &empty);
    golden(0x052E, RequestReturnHome {}, &empty);

    // 0x052B RequestCommunityPlacement: ident, u32 plot index.
    let mut b = Bits::new();
    b.identity(RES_REALM as u64, RES_ID).put(0x8000_0004, 32);
    golden(0x052B, RequestCommunityPlacement { residence: hid(RES_REALM, RES_ID), plot_index: 0x8000_0004 }, &b);

    // 0x052F HousingUnnamed052F: ident.
    let mut b = Bits::new();
    b.identity(0x2F2F, 0x8F2F_0000_1111_052F);
    golden(0x052F, HousingUnnamed052F { ident: hid(0x2F2F, 0x8F2F_0000_1111_052F) }, &b);
}

// ---------------------------------------------------------------- C2S: registered, never sent

#[test]
fn c2s_unsent_messages() {
    // 0x04ED HousingUnsent04ED: 2 bits, wstr.
    let mut b = Bits::new();
    b.put(2, 2).wstring("t\u{e9}xt");
    golden(0x04ED, HousingUnsent04ED { kind: 2, text: ws("t\u{e9}xt") }, &b);

    // 0x0504 HousingUnsent0504: u64, ident.
    let mut b = Bits::new();
    b.put(0x8504_0000_1234_5678, 64).identity(0x2504, 0x9504_ABCD_EF01_2345);
    golden(0x0504, HousingUnsent0504 { unknown_0: 0x8504_0000_1234_5678, ident: hid(0x2504, 0x9504_ABCD_EF01_2345) }, &b);

    // 0x0522 HousingUnsent0522: 14 bits.
    let mut b = Bits::new();
    b.put(0x2ABC, 14);
    assert_eq!(b.buf.len(), 2);
    golden(0x0522, HousingUnsent0522 { unknown_0: 0x2ABC }, &b);

    // 0x0523 HousingUnsent0523: ident.
    let mut b = Bits::new();
    b.identity(0x2523, 0x8523_0000_FFFF_0001);
    golden(0x0523, HousingUnsent0523 { ident: hid(0x2523, 0x8523_0000_FFFF_0001) }, &b);
}
