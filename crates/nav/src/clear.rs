//! Wall clearance: how far each walkable floor's cell centre stands from the nearest wall, so bot
//! routes keep to the middle of rooms and corridors as players do (the string-pulled corners of a plain search hug
//! walls and cut the corners of door frames: bots seen from a real client in Stormtalon's Lair ran along the outside of
//! each room, half inside the walls).
//!
//! A **wall** is any step a walkable floor cannot take: the bake's EDGE class marks those floors (a wall, a ledge, a
//! ceiling too low, the grid's end). A floor's clearance is half a cell on an EDGE floor (its cell centre to the blocked
//! cell's side) plus the length of the shortest walk of grid steps from it to an EDGE floor,
//! counted up to [`CAP`]. It is a multi-source Dijkstra over the step graph (the floors a step reaches, so each floor of
//! a layered column has its own), so a wall one floor up or down does not count, and an open floor more than [`CAP`]
//! from any wall is [`CAP`].
//!
//! **Computed on first use, cached with the grid** (the packs are not rebaked): a tile's field is made the first time a
//! search asks for a floor of it (its 32 x 32 cells, the walks reaching [`CAP`] metres into its neighbours) and kept for
//! the grid's life, one byte a floor (1/16 m), shared by every clone of the [`Nav`]; a tile with no EDGE floor within
//! [`CAP`] keeps nothing. Only searches that ask for it (bot routes, [`crate::path::Walls`]) touch it: creatures'
//! searches are as before.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::grid::*;

/// The most clearance computed (m): a floor farther from every wall is this far.
pub const CAP: f32 = 4.0;
/// Stored in sixteenths of a metre.
const UNIT: f32 = 16.0;
const CAP_Q: u8 = (CAP * UNIT) as u8;

/// A grid's clearance field, filled a tile at a time.
#[derive(Default)]
pub struct Clearance {
    tiles: OnceLock<Box<[OnceLock<Option<Box<[u8]>>>]>>,
    bytes: AtomicUsize,
    computed: AtomicUsize,
}

impl Nav {
    /// The clearance of floor `layer` of (`t`, `cell`) in metres (module docs): half a cell next to a wall, up to [`CAP`].
    /// The first call for a tile computes its field (a few hundred microseconds); later ones are a lookup.
    #[inline]
    pub fn clearance(&self, t: &TileRef, cell: usize, layer: u8) -> f32 {
        let c = self.clearance_field();
        let tiles = c.tiles.get_or_init(|| (0..self.w as usize * self.h as usize).map(|_| OnceLock::new()).collect());
        let Some(slot) = tiles.get(t.index as usize) else { return CAP };
        match slot.get_or_init(|| {
            let f = tile_field(self, t);
            c.computed.fetch_add(1, Ordering::Relaxed);
            c.bytes.fetch_add(f.as_ref().map_or(0, |b| b.len()), Ordering::Relaxed);
            f
        }) {
            None => CAP,
            Some(b) => b.get(self.floor_slot(t, cell, layer)).map_or(CAP, |&q| q as f32 / UNIT),
        }
    }

    /// The clearance of a node (`CAP` for no such node).
    pub fn node_clearance(&self, n: Node) -> f32 {
        match self.tile_at_index(n.tile) {
            Some(t) => self.clearance(&t, n.cell as usize, n.layer),
            None => CAP,
        }
    }

    /// The clearance field's size so far: (tiles computed, bytes kept).
    pub fn clearance_stats(&self) -> (usize, usize) {
        let c = self.clearance_field();
        (c.computed.load(Ordering::Relaxed), c.bytes.load(Ordering::Relaxed))
    }
}

/// One tile's field: a byte per floor slot ([`Nav::floor_slot`]), `None` when no EDGE floor is within [`CAP`].
fn tile_field(nav: &Nav, t: &TileRef) -> Option<Box<[u8]>> {
    let m = (CAP / CELL).ceil() as i32;
    let n = CELLS as i32;
    // the window in the grid's cells: the tile and CAP metres round it
    let (x0, z0) = (t.tx * n - m, t.tz * n - m);
    let (x1, z1) = (x0 + n + 2 * m, z0 + n + 2 * m);
    let inside = |nt: &TileRef, nc: usize| {
        let (gx, gz) = (nt.tx * n + (nc % CELLS) as i32, nt.tz * n + (nc / CELLS) as i32);
        gx >= x0 && gx < x1 && gz >= z0 && gz < z1
    };
    let mut dist: HashMap<u64, f32> = HashMap::new();
    let mut heap: BinaryHeap<Reverse<(u32, u64)>> = BinaryHeap::new();
    let mut cur: Option<TileRef> = None;
    for gz in z0..z1 {
        for gx in x0..x1 {
            let (tx, tz) = (gx.div_euclid(n), gz.div_euclid(n));
            if cur.is_none_or(|c| (c.tx, c.tz) != (tx, tz)) {
                cur = nav.tile(tx, tz);
            }
            let Some(nt) = cur.as_ref() else { continue };
            let cell = gz.rem_euclid(n) as usize * CELLS + gx.rem_euclid(n) as usize;
            for f in nav.floors(nt, cell) {
                if f.walkable() && f.cls & EDGE != 0 {
                    let key = Node { tile: nt.index, cell: cell as u16, layer: f.layer }.key();
                    dist.insert(key, 0.5 * CELL);
                    heap.push(Reverse(((0.5 * CELL).to_bits(), key)));
                }
            }
        }
    }
    if heap.is_empty() {
        return None;
    }
    let mut moves: Vec<(u64, f32)> = Vec::with_capacity(8);
    while let Some(Reverse((bits, key))) = heap.pop() {
        let d = f32::from_bits(bits);
        if dist.get(&key).is_some_and(|&e| e < d) || d >= CAP {
            continue;
        }
        let node = Node::from_key(key);
        let Some(nt) = nav.tile_at_index(node.tile) else { continue };
        let Some(f) = nav.floors(&nt, node.cell as usize).nth(node.layer as usize) else { continue };
        moves.clear();
        nav.for_each_move(&nt, node.cell as usize, &f, |mt, mc, g, diag| {
            if inside(mt, mc) {
                moves.push((Node { tile: mt.index, cell: mc as u16, layer: g.layer }.key(), d + if diag { std::f32::consts::SQRT_2 * CELL } else { CELL }));
            }
        });
        for &(k, nd) in &moves {
            if dist.get(&k).is_none_or(|&e| nd < e) {
                dist.insert(k, nd);
                heap.push(Reverse((nd.to_bits(), k)));
            }
        }
    }
    let mut out = vec![CAP_Q; CELLS * CELLS + nav.tile_entries(t)];
    for (&key, &d) in &dist {
        let node = Node::from_key(key);
        if node.tile == t.index {
            if let Some(o) = out.get_mut(nav.floor_slot(t, node.cell as usize, node.layer)) {
                *o = (d * UNIT).round().min(CAP_Q as f32) as u8;
            }
        }
    }
    Some(out.into_boxed_slice())
}
