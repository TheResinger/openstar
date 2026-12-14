//! Golden-bit tests for the environmental hazard messages (`0x0109 HazardNotify`, `0x010A HazardStateUpdate`,
//! `0x010B HazardRegionMarkersUpdate`), packed independently LSB-first from the client codecs (`FUN_14008ed20`,
//! `FUN_1400ab260`, `FUN_1400ab6a0`, `FUN_1400aaff0`, `FUN_1400ab410`).

use openstar_wire::route::{ConnState, route};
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
    fn f32(&mut self, v: f32) -> &mut Self {
        self.put(v.to_bits() as u64, 32)
    }
    fn bool(&mut self, v: bool) -> &mut Self {
        self.put(u64::from(v), 1)
    }
}

fn golden<M>(op: u16, client_writes: bool, msg: M, exp: &Bits)
where
    M: Message + Clone + PartialEq + Debug + Into<AnyMessage>,
{
    assert_eq!(M::OPCODE, op, "opcode");
    assert_eq!(M::DIRECTION, Direction::S2c, "{} direction", M::NAME);
    let rt = route(op).expect("route");
    assert_eq!((rt.name, rt.direction, rt.states), (M::NAME, Direction::S2c, &[ConnState::World][..]), "route");
    assert_eq!((rt.carriers, rt.selector), (&[0x03DCu16][..], None), "{} carrier", M::NAME);
    assert!(rt.client_reads);
    assert_eq!(rt.client_writes, client_writes, "{} client_writes", M::NAME);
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

fn put_entry(b: &mut Bits, e: &HazardStateEntry) {
    b.put(e.hazard_id as u64, 14)
        .put(e.hazard_type as u64, 3)
        .f32(e.meter_value)
        .f32(e.meter_max)
        .put(e.source_id as u64, 32)
        .put(e.spell_or_tooltip_id as u64, 18)
        .put(e.minimap_unit_id as u64, 32)
        .put(e.aux_value as u64, 32)
        .bool(e.has_minimap_unit)
        .bool(e.count_down)
        .bool(e.in_hazard)
        .bool(e.flag_2c)
        .bool(e.flag_30);
}

fn put_marker(b: &mut Bits, p: &HazardMarkerPoint) {
    b.f32(p.scale).f32(p.offset).bool(p.flag);
}

#[test]
fn hazard_notify_wire() {
    let mut b = Bits::new();
    b.put(172, 14).put(0, 3);
    assert_eq!(b.bit, 17);
    golden(0x0109, false, HazardNotify { hazard_id: 172, action: 0 }, &b);

    let mut b = Bits::new();
    b.put(0, 14).put(3, 3);
    assert_eq!(b.bit, 17);
    golden(0x0109, false, HazardNotify { hazard_id: 0, action: 3 }, &b);
}

#[test]
fn hazard_state_update_wire() {
    let mut b0 = Bits::new();
    b0.put(0, 32);
    assert_eq!(b0.bit, 32);
    golden(0x010A, true, HazardStateUpdate { entries: vec![] }, &b0);

    let e1 = HazardStateEntry {
        hazard_id: 72,
        hazard_type: 0,
        meter_value: 240.0,
        meter_max: 240.0,
        source_id: u32::MAX,
        spell_or_tooltip_id: 32981,
        minimap_unit_id: 0,
        aux_value: 42,
        has_minimap_unit: false,
        count_down: true,
        in_hazard: true,
        flag_2c: false,
        flag_30: false,
    };
    let e2 = HazardStateEntry {
        hazard_id: 172,
        hazard_type: 1,
        meter_value: 37.5,
        meter_max: 100.0,
        source_id: 0x1234_5678,
        spell_or_tooltip_id: 47936,
        minimap_unit_id: 9001,
        aux_value: 7,
        has_minimap_unit: true,
        count_down: false,
        in_hazard: true,
        flag_2c: true,
        flag_30: false,
    };
    let mut b2 = Bits::new();
    b2.put(2, 32);
    put_entry(&mut b2, &e1);
    put_entry(&mut b2, &e2);
    assert_eq!(b2.bit, 32 + 2 * 200);
    golden(0x010A, true, HazardStateUpdate { entries: vec![e1, e2] }, &b2);
}

#[test]
fn hazard_region_markers_update_wire() {
    let mut b0 = Bits::new();
    b0.put(0, 32).put(0, 32);
    assert_eq!(b0.bit, 64);
    golden(0x010B, true, HazardRegionMarkersUpdate { primary_points: vec![], secondary_points: vec![] }, &b0);

    let primary = vec![
        HazardMarkerPoint { scale: 1.5, offset: -10.0, flag: true },
        HazardMarkerPoint { scale: 1.0, offset: 0.0, flag: false },
    ];
    let secondary = vec![
        HazardMarkerPoint { scale: 2.0, offset: 25.0, flag: false },
        HazardMarkerPoint { scale: 0.5, offset: 5.0, flag: true },
        HazardMarkerPoint { scale: 1.0, offset: 0.0, flag: false },
    ];
    let mut b = Bits::new();
    b.put(primary.len() as u64, 32);
    for p in &primary {
        put_marker(&mut b, p);
    }
    b.put(secondary.len() as u64, 32);
    for p in &secondary {
        put_marker(&mut b, p);
    }
    assert_eq!(b.bit, 64 + 5 * 65);
    golden(0x010B, true, HazardRegionMarkersUpdate { primary_points: primary, secondary_points: secondary }, &b);
}
