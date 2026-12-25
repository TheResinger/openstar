//! Path search over the nav grid: A* over cells (8 steps, the bake's step rule), A* over the region graph for long
//! routes (hierarchical: the region path is a corridor the cell search keeps to, refined a stretch at a time), and
//! string pulling (a corner is dropped when the straight walk past it is a valid sequence of steps and costs no more).
//! A search can keep off walls ([`Walls`]): moves near a wall cost more and the string-pulled lines keep
//! the clearance the cell path kept ([`crate::clear`]).
//!
//! **No allocation after construction**: a [`Search`] owns an open-addressing node table with generation stamps (a new
//! search bumps the generation instead of clearing), a bounded binary heap and its path buffers, all sized by its node
//! budget. Searches are deterministic (ties broken by insertion order). With walls on, the clearance field is the
//! exception: a tile's is made (and kept with the grid) the first time a search touches it ([`crate::clear`]).

use crate::grid::*;

/// Extra costs a caller puts on the ground (threats, preferences): per metre walked at a point.
pub trait Costs {
    /// Extra cost per metre at `p` (0 = none).
    fn extra(&self, _p: [f32; 3]) -> f32 {
        0.0
    }
}

impl Costs for () {}

/// The cost multiplier of a walkable floor next to an unwalkable one (paths keep off walls and cliff edges).
pub const EDGE_COST: f32 = 0.6;

/// How many points ahead string pulling looks for a straight walk.
pub const SMOOTH_REACH: usize = 64;

/// How a search keeps off walls ([`crate::clear`] measures each floor's clearance: half a cell next to
/// a wall, a cell more each ring out). Off ([`Walls::OFF`]): the EDGE rule alone ([`EDGE_COST`]), as creatures
/// search. On ([`WALLS`]): instead of it,
/// * a move onto a floor less than `band` from a wall costs `1 + cost x (band - clearance) / band` times its length
///   (so the cell path keeps to the middle of a corridor and a few metres off a room's walls);
/// * string pulling keeps a line to cells whose clearance is at least `keep`, or the least clearance of the cell path
///   it replaces where that is less (a doorway narrower than two agent radii: the line takes it as the cells do), past
///   [`SMOOTH_FREE`] of its corners;
/// * a step up a ledge costs up to `1 + ledge` times its length, and lines go up none higher than [`LEDGE`]: met at
///   an angle the mover slides along a ledge it steps onto head on;
/// * a step that climbs more than [`GENTLE`] costs up to `1 + steep` times its length at the steepest slope, and lines
///   climb no steeper than the cell path they replace: the client's mover gains no speed up 50 degrees and little from
///   45 on (`play.rs`, `slope_velocity`), so a way round is the faster one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walls {
    pub band: f32,
    pub cost: f32,
    pub keep: f32,
    pub steep: f32,
    pub ledge: f32,
}

/// A climb (rise over run) that costs nothing extra: 39 degrees.
pub const GENTLE: f32 = 0.8;
/// The highest ledge a mover steps onto at nearly any angle ([`EASY_STEP`] has the numbers).
pub const LEDGE: f32 = 0.13;

impl Walls {
    pub const OFF: Walls = Walls { band: 0.0, cost: 0.0, keep: 0.0, steep: 0.0, ledge: 0.0 };

    #[inline]
    pub fn on(&self) -> bool {
        self.band > 0.0
    }

    /// The move cost multiplier on a floor of clearance `c`.
    #[inline]
    pub fn mul(&self, c: f32) -> f32 {
        1.0 + self.cost * ((self.band - c) / self.band).max(0.0)
    }

    /// The move cost multiplier of the ledge up from `f` to `g`.
    #[inline]
    pub fn ledge_mul(&self, f: &Floor, g: &Floor) -> f32 {
        if g.top <= f.top { 1.0 } else { 1.0 + self.ledge * ((ledge(f, g) - LEDGE) / (STEP - LEDGE)).clamp(0.0, 1.0) }
    }

    /// The move cost multiplier of a step that climbs `climb` (rise over run).
    #[inline]
    pub fn climb_mul(&self, climb: f32) -> f32 {
        let steepest = MAX_SLOPE_DEG.to_radians().tan();
        1.0 + self.steep * ((climb - GENTLE) / (steepest - GENTLE)).clamp(0.0, 1.0)
    }
}

/// String pulling with walls on leaves the clearance rule out this close to a line's two corners (m): a walk that
/// starts by a wall, or a corner in a doorway, keeps the clearance from its next metres on.
pub const SMOOTH_FREE: f32 = 1.5;

/// The agent's radius (m), somewhat more than the 0.4 the client's mover is given for the player (`collision.rs`):
/// a line kept to cells whose centres are this plus half a cell's diagonal from a wall keeps this far from it.
pub const AGENT_R: f32 = 0.6;

/// Keeping off walls as players do (ESTIMATES): moves within 2 m of a wall cost up to 2.75 times as much, and lines keep
/// [`AGENT_R`] off.
pub const WALLS: Walls = Walls { band: 2.0, cost: 2.0, keep: AGENT_R + CELL * std::f32::consts::FRAC_1_SQRT_2, steep: 12.0, ledge: 20.0 };

/// How a search ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    /// The path reaches the goal.
    Full,
    /// The budget ran out or the goal is cut off: the path goes to the node nearest the goal.
    Partial,
    /// No start node (off the grid).
    NoStart,
}

/// What to search for.
#[derive(Debug, Clone, Copy)]
pub struct Query<'a> {
    pub start: [f32; 3],
    pub goal: [f32; 3],
    /// Arrived when a node is this close to the goal sideways (and within 2.5 m in height).
    pub within: f32,
    /// Expanded nodes at most (and at most the search's own budget).
    pub max_nodes: usize,
    /// Keep to this world-space box (x0, z0, x1, z1).
    pub bounds: Option<[f32; 4]>,
    /// Keep to these regions (sorted).
    pub corridor: Option<&'a [u32]>,
    /// Heuristic weight (1 = optimal; more = faster, less optimal).
    pub weight: f32,
}

impl Query<'_> {
    pub fn new(start: [f32; 3], goal: [f32; 3]) -> Query<'static> {
        Query { start, goal, within: 0.75, max_nodes: usize::MAX, bounds: None, corridor: None, weight: 1.0 }
    }
}

const EMPTY: u32 = u32::MAX;

/// One node of the search table (one cache line holds what a probe and a relaxation touch).
#[derive(Clone, Copy)]
struct Slot {
    key: u64,
    stamp: u32,
    parent: u32,
    g: f32,
    /// The node's floor: its cell centre at the top, the ceiling over it and how far its surface goes down and up (what
    /// the step rule reads).
    pos: [f32; 3],
    ceil: f32,
    low: f32,
    high: f32,
    closed: bool,
}

const FREE: Slot = Slot { key: 0, stamp: 0, parent: EMPTY, g: 0.0, pos: [0.0; 3], ceil: 0.0, low: 0.0, high: 0.0, closed: false };

/// A reusable search with its buffers.
pub struct Search {
    mask: usize,
    t: Vec<Slot>,
    epoch: u32,
    heap: Vec<(f32, u32, u32)>,
    seq: u32,
    budget: usize,
    /// Nodes expanded by the last search.
    pub expanded: usize,
    /// Nodes expanded by the last region search ([`Search::region_path`]); the cell search after it leaves it.
    pub region_expanded: usize,
    /// The last cell search's path (cell centres at their floors, start first).
    pub raw: Vec<[f32; 3]>,
    raw_extra: Vec<f32>,
    /// The clearance of each point of [`Search::raw`] (searches with [`Search::walls`] on).
    raw_clear: Vec<f32>,
    /// Keep off walls ([`Walls`]; off by default).
    pub walls: Walls,
    /// The last region search's path (region ids, start first).
    pub regions: Vec<u32>,
    /// Corridor scratch (sorted region ids).
    pub corridor: Vec<u32>,
    /// The smoothed path (corners, start excluded).
    pub corners: Vec<[f32; 3]>,
    /// The goal the last [`route`] searched for (the asked one, or its floor when it was off the grid).
    pub goal: [f32; 3],
}

impl std::fmt::Debug for Search {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Search(budget {}, table {})", self.budget, self.t.len())
    }
}

impl Search {
    /// A search that expands at most `budget` nodes.
    pub fn new(budget: usize) -> Search {
        let cap = (budget * 2).next_power_of_two().max(64);
        Search {
            mask: cap - 1,
            t: vec![FREE; cap],
            epoch: 0,
            heap: Vec::with_capacity(budget * 8 + 16),
            seq: 0,
            budget,
            expanded: 0,
            region_expanded: 0,
            raw: Vec::with_capacity(budget + 2),
            raw_extra: Vec::with_capacity(budget + 2),
            raw_clear: Vec::with_capacity(budget + 2),
            walls: Walls::OFF,
            regions: Vec::with_capacity(budget + 2),
            corridor: Vec::with_capacity(budget * 4 + 16),
            corners: Vec::with_capacity(budget + 2),
            goal: [0.0; 3],
        }
    }

    pub fn budget(&self) -> usize {
        self.budget
    }

    fn reset(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.t.iter_mut().for_each(|s| s.stamp = 0);
            self.epoch = 1;
        }
        self.heap.clear();
        self.seq = 0;
        self.expanded = 0;
    }

    /// The slot of `key`, inserted if new: (slot, new). `None` when the table is full.
    #[inline]
    fn slot(&mut self, key: u64) -> Option<(usize, bool)> {
        let mut h = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20) as usize & self.mask;
        for _ in 0..=self.mask {
            let e = &mut self.t[h];
            if e.stamp != self.epoch {
                *e = Slot { key, stamp: self.epoch, parent: EMPTY, g: f32::INFINITY, closed: false, ..*e };
                return Some((h, true));
            }
            if e.key == key {
                return Some((h, false));
            }
            h = (h + 1) & self.mask;
        }
        None
    }

    #[inline]
    fn push(&mut self, f: f32, slot: u32) {
        if self.heap.len() == self.heap.capacity() {
            return; // full: drop (never reallocate)
        }
        self.seq = self.seq.wrapping_add(1);
        self.heap.push((f, self.seq, slot));
        let mut i = self.heap.len() - 1;
        while i > 0 {
            let p = (i - 1) / 2;
            if less(&self.heap[i], &self.heap[p]) {
                self.heap.swap(i, p);
                i = p;
            } else {
                break;
            }
        }
    }

    #[inline]
    fn pop(&mut self) -> Option<(f32, u32)> {
        if self.heap.is_empty() {
            return None;
        }
        let top = self.heap.swap_remove(0);
        let n = self.heap.len();
        let mut i = 0;
        loop {
            let (l, r) = (2 * i + 1, 2 * i + 2);
            let mut m = i;
            if l < n && less(&self.heap[l], &self.heap[m]) {
                m = l;
            }
            if r < n && less(&self.heap[r], &self.heap[m]) {
                m = r;
            }
            if m == i {
                break;
            }
            self.heap.swap(i, m);
            i = m;
        }
        Some((top.0, top.2))
    }

    /// A* over cells from `q.start` toward `q.goal`; the path is in [`Search::raw`].
    pub fn cells(&mut self, nav: &Nav, q: &Query, costs: &impl Costs) -> Found {
        self.reset();
        self.raw.clear();
        self.raw_extra.clear();
        self.raw_clear.clear();
        let walls = self.walls;
        let Some(start) = nav.nearest_node(q.start, 3.0, 2.5, 6.0) else { return Found::NoStart };
        let Some(sp) = nav.node_pos(start) else { return Found::NoStart };
        let budget = q.max_nodes.min(self.budget);
        let goal = q.goal;
        let h = |p: [f32; 3]| {
            let (dx, dy, dz) = (p[0] - goal[0], p[1] - goal[1], p[2] - goal[2]);
            (dx * dx + dy * dy + dz * dz).sqrt()
        };
        let reached = |p: [f32; 3]| {
            let (dx, dz) = (p[0] - goal[0], p[2] - goal[2]);
            dx * dx + dz * dz <= q.within.max(0.75).powi(2) && (p[1] - goal[1]).abs() <= 2.5
        };
        let Some(sf) = nav.floor(start) else { return Found::NoStart };
        let Some((s0, _)) = self.slot(start.key()) else { return Found::NoStart };
        self.t[s0].g = 0.0;
        self.t[s0].pos = sp;
        (self.t[s0].ceil, self.t[s0].low, self.t[s0].high) = (sf.ceil, sf.low, sf.high);
        self.push(h(sp) * q.weight, s0 as u32);
        let (mut best, mut best_h) = (s0, h(sp));
        let mut found = None;
        // the tile of the last expanded node (expansions stay in one tile for long stretches)
        let mut cur: Option<TileRef> = None;
        while let Some((_, s)) = self.pop() {
            let s = s as usize;
            if self.t[s].closed {
                continue;
            }
            self.t[s].closed = true;
            let p = self.t[s].pos;
            let hp = h(p);
            if hp < best_h {
                (best, best_h) = (s, hp);
            }
            if reached(p) {
                found = Some(s);
                break;
            }
            if self.expanded >= budget {
                break;
            }
            self.expanded += 1;
            let n = Node::from_key(self.t[s].key);
            if cur.is_none_or(|c| c.index != n.tile) {
                cur = nav.tile_at_index(n.tile);
            }
            let Some(t) = cur.as_ref() else { continue };
            // the node's floor as it was found (all a step reads of it)
            let Slot { ceil, low, high, .. } = self.t[s];
            let f = Floor { top: p[1], ceil, low, high, cls: WALK, region: NO_REGION, layer: n.layer };
            let gs = self.t[s].g;
            // collect the moves first (the table is borrowed by the closure otherwise)
            let mut moves: [(u64, [f32; 3], f32, [f32; 3]); 8] = [(0, [0.0; 3], 0.0, [0.0; 3]); 8];
            let mut nm = 0;
            nav.for_each_move(t, n.cell as usize, &f, |nt, nc, g, diag| {
                let (cx, cz) = nav.tile_corner(nt.tx, nt.tz);
                let np = [cx + mid(nc % CELLS), g.top, cz + mid(nc / CELLS)];
                if let Some(b) = q.bounds
                    && (np[0] < b[0] || np[2] < b[1] || np[0] > b[2] || np[2] > b[3])
                {
                    return;
                }
                if let Some(c) = q.corridor {
                    if g.region == NO_REGION || c.binary_search(&(nt.first_region + g.region as u32)).is_err() {
                        return;
                    }
                }
                let flat = if diag { std::f32::consts::SQRT_2 * CELL } else { CELL };
                let len = (flat * flat + (g.top - f.top).powi(2)).sqrt();
                let mul = if walls.on() {
                    walls.mul(nav.clearance(nt, nc, g.layer)) * walls.climb_mul((g.top - f.top) / flat).max(walls.ledge_mul(&f, &g))
                } else if g.cls & EDGE != 0 {
                    1.0 + EDGE_COST
                } else {
                    1.0
                };
                let x = costs.extra(np);
                let cost = len * mul + len * x;
                moves[nm] = (Node { tile: nt.index, cell: nc as u16, layer: g.layer }.key(), np, cost, [g.ceil, g.low, g.high]);
                nm += 1;
            });
            for &(key, np, cost, [ceil, low, high]) in &moves[..nm] {
                let Some((ns, _)) = self.slot(key) else { continue };
                if self.t[ns].closed {
                    continue;
                }
                let ng = gs + cost;
                if ng < self.t[ns].g {
                    self.t[ns].g = ng;
                    self.t[ns].parent = s as u32;
                    self.t[ns].pos = np;
                    (self.t[ns].ceil, self.t[ns].low, self.t[ns].high) = (ceil, low, high);
                    self.push(ng + h(np) * q.weight, ns as u32);
                }
            }
        }
        let (end, res) = match found {
            Some(s) => (s, Found::Full),
            None => (best, Found::Partial),
        };
        let mut s = end as u32;
        while s != EMPTY {
            if self.raw.len() == self.raw.capacity() {
                break;
            }
            self.raw.push(self.t[s as usize].pos);
            s = self.t[s as usize].parent;
        }
        self.raw.reverse();
        for i in 0..self.raw.len() {
            let x = costs.extra(self.raw[i]);
            self.raw_extra.push(x);
        }
        if walls.on() {
            for i in 0..self.raw.len() {
                let c = nav.node_at(self.raw[i], 0.05, 0.05).map_or(0.0, |n| nav.node_clearance(n));
                self.raw_clear.push(c);
            }
        }
        res
    }

    /// A* over the region graph from region `a` to `b`; the path is in [`Search::regions`]. `false`: not connected
    /// within the budget.
    pub fn region_path(&mut self, nav: &Nav, a: u32, b: u32, costs: &impl Costs, weight: f32) -> bool {
        self.reset();
        self.region_expanded = 0;
        self.regions.clear();
        if a >= nav.regions || b >= nav.regions {
            return false;
        }
        let goal = nav.region(b).pos;
        let h = |p: [f32; 3]| ((p[0] - goal[0]).powi(2) + (p[1] - goal[1]).powi(2) + (p[2] - goal[2]).powi(2)).sqrt();
        let Some((s0, _)) = self.slot(a as u64 | 1 << 63) else { return false };
        self.t[s0].g = 0.0;
        self.t[s0].pos = nav.region(a).pos;
        self.push(h(self.t[s0].pos) * weight, s0 as u32);
        let mut found = None;
        while let Some((_, s)) = self.pop() {
            let s = s as usize;
            if self.t[s].closed {
                continue;
            }
            self.t[s].closed = true;
            let r = (self.t[s].key & 0xFFFF_FFFF) as u32;
            if r == b {
                found = Some(s);
                break;
            }
            if self.expanded >= self.budget {
                break;
            }
            self.expanded += 1;
            let gs = self.t[s].g;
            let rr = nav.region(r);
            for k in 0..rr.edges as u32 {
                let to = nav.region_edge(rr.first_edge + k);
                let tp = nav.region(to).pos;
                let cost = edge_cost(rr.pos, tp);
                let mid = [(rr.pos[0] + tp[0]) * 0.5, (rr.pos[1] + tp[1]) * 0.5, (rr.pos[2] + tp[2]) * 0.5];
                let c = cost * (1.0 + costs.extra(mid));
                let Some((ns, _)) = self.slot(to as u64 | 1 << 63) else { continue };
                if self.t[ns].closed {
                    continue;
                }
                let ng = gs + c;
                if ng < self.t[ns].g {
                    self.t[ns].g = ng;
                    self.t[ns].parent = s as u32;
                    self.t[ns].pos = tp;
                    self.push(ng + h(tp) * weight, ns as u32);
                }
            }
        }
        self.region_expanded = self.expanded;
        let Some(end) = found else { return false };
        let mut s = end as u32;
        while s != EMPTY {
            if self.regions.len() == self.regions.capacity() {
                break;
            }
            self.regions.push((self.t[s as usize].key & 0xFFFF_FFFF) as u32);
            s = self.t[s as usize].parent;
        }
        self.regions.reverse();
        true
    }

    /// The walker stands at `pos`, not at the first cell's centre: when the straight walk from it to the first corner is
    /// not a valid step sequence, walk to that centre first (else a replan from between cells clips a wall's corner).
    pub fn anchor(&mut self, nav: &Nav, pos: [f32; 3]) {
        let (Some(&first), Some(&c0)) = (self.raw.first(), self.corners.first()) else { return };
        let off = (first[0] - pos[0]).powi(2) + (first[2] - pos[2]).powi(2) > 0.01;
        if off && !walk_line(nav, pos, c0, &(), f32::INFINITY) && self.corners.len() < self.corners.capacity() {
            self.corners.insert(0, first);
        }
    }

    /// String-pull [`Search::raw`] into [`Search::corners`] (the start left out; the last corner is the path's end).
    pub fn smooth(&mut self, nav: &Nav, costs: &impl Costs) {
        self.corners.clear();
        let n = self.raw.len();
        if n < 2 {
            if let Some(&p) = self.raw.last() {
                self.corners.push(p);
            }
            return;
        }
        let mut i = 0;
        // the most extra cost of the path from i to each point within reach (a prefix maximum; stack, no allocation)
        let mut worst = [0f32; SMOOTH_REACH + 1];
        // the least clearance of the path from i to each point within reach, capped at what a line keeps (walls on)
        let mut keep = [0f32; SMOOTH_REACH + 1];
        let walls = self.walls.on() && self.walls.keep > 0.0 && self.raw_clear.len() == n;
        // the steepest climb of the path from i to each point within reach (walls on)
        let mut climb = [f32::INFINITY; SMOOTH_REACH + 1];
        while i < n - 1 {
            // the farthest j (within SMOOTH_REACH points) reachable in a straight walk that costs no more than the path
            // did: tried from the farthest down, the first that walks is it (the same j as trying every k and keeping
            // the last that walked, for one walk instead of up to 47 when the way ahead is straight)
            let last = (n - 1).min(i + SMOOTH_REACH);
            worst[1] = self.raw_extra[i].max(self.raw_extra[i + 1]);
            for k in i + 2..=last {
                worst[k - i] = worst[k - i - 1].max(self.raw_extra[k]);
            }
            if walls {
                // the points of the path between i and k, but those within SMOOTH_FREE of i (and k - 1, a step from k):
                // a corner by a wall (where a walk starts, a doorway) is left in its first and last metres only
                let mut m = self.walls.keep;
                let a = self.raw[i];
                let mut steepest = GENTLE;
                for k in i + 1..=last {
                    let (p, q) = (self.raw[k - 1], self.raw[k]);
                    steepest = steepest.max((q[1] - p[1]) / (q[0] - p[0]).hypot(q[2] - p[2]).max(CELL));
                    climb[k - i] = steepest;
                    keep[k - i] = m;
                    let p = self.raw[k];
                    if (p[0] - a[0]).powi(2) + (p[2] - a[2]).powi(2) >= SMOOTH_FREE * SMOOTH_FREE {
                        m = m.min(self.raw_clear[k]);
                    }
                }
            }
            let mut j = i + 1;
            let mut k = last;
            while k >= i + 2 {
                let lim = if walls { keep[k - i] - 1e-3 } else { 0.0 };
                if walk_line_within(nav, self.raw[i], self.raw[k], costs, worst[k - i] + 1e-3, lim, SMOOTH_FREE, climb[k - i] + 1e-3) {
                    j = k;
                    break;
                }
                k -= 1;
            }
            if self.corners.len() < self.corners.capacity() {
                self.corners.push(self.raw[j]);
            }
            i = j;
        }
    }
}

#[inline]
fn less(a: &(f32, u32, u32), b: &(f32, u32, u32)) -> bool {
    a.0 < b.0 || (a.0 == b.0 && a.1 < b.1)
}

/// Whether a straight walk from `a` (a floor) to `b` is a sequence of valid steps whose extra costs stay at most
/// `max_extra`: every cell the line crosses, in order (an exact grid traversal), and a line through a cell's very
/// corner needs both cells beside it. (Sampling every 0.25 m stepped over a cell the line crosses for a few
/// centimetres, took the move for a diagonal one and asked for the cell on the far side of the corner too, which the
/// line never enters.)
pub fn walk_line(nav: &Nav, a: [f32; 3], b: [f32; 3], costs: &impl Costs, max_extra: f32) -> bool {
    walk_line_clear(nav, a, b, costs, max_extra, 0.0, 0.0)
}

/// [`walk_line`] that also keeps off walls: every cell the line enters (and both cells beside a corner it passes
/// through) has a clearance of at least `keep` ([`Nav::clearance`]; 0: no check), except the cells whose centres are
/// within `free` metres of `a` or `b` in the plane (a walk that starts or ends by a wall leaves or reaches it).
pub fn walk_line_clear(nav: &Nav, a: [f32; 3], b: [f32; 3], costs: &impl Costs, max_extra: f32, keep: f32, free: f32) -> bool {
    walk_line_within(nav, a, b, costs, max_extra, keep, free, f32::INFINITY)
}

/// [`walk_line_clear`] that also climbs nowhere more than `climb` (rise over run), from one cell's middle to the next's.
#[allow(clippy::too_many_arguments)]
fn walk_line_within(nav: &Nav, a: [f32; 3], b: [f32; 3], costs: &impl Costs, max_extra: f32, keep: f32, free: f32, climb: f32) -> bool {
    let near = |p: [f32; 3]| free > 0.0 && ((p[0] - a[0]).powi(2) + (p[2] - a[2]).powi(2) < free * free || (p[0] - b[0]).powi(2) + (p[2] - b[2]).powi(2) < free * free);
    let Some(start) = nav.node_at(a, 0.6, 0.6) else { return false };
    let Some(mut t) = nav.tile_at_index(start.tile) else { return false };
    let mut cell = start.cell as usize;
    let Some(mut f) = nav.floors(&t, cell).nth(start.layer as usize) else { return false };
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    let (mut gx, mut gz) = global_cell(nav, &t, cell);
    let (ex, ez) = ((b[0] / CELL).floor() as i64, (b[2] / CELL).floor() as i64);
    let (sx, sz) = (if dx > 0.0 { 1i64 } else { -1 }, if dz > 0.0 { 1i64 } else { -1 });
    // the line's parameter at the next x and z cell borders, and per cell
    let next = |p: f32, g: i64, s: i64, d: f32| if d == 0.0 { f32::INFINITY } else { ((g + (s > 0) as i64) as f32 * CELL - p) / d };
    let (mut tx, mut tz) = (next(a[0], gx, sx, dx), next(a[2], gz, sz, dz));
    let (ddx, ddz) = (if dx == 0.0 { f32::INFINITY } else { CELL / dx.abs() }, if dz == 0.0 { f32::INFINITY } else { CELL / dz.abs() });
    let limit = (ex - gx).unsigned_abs() + (ez - gz).unsigned_abs() + 2;
    let mut n = 0;
    while (gx, gz) != (ex, ez) {
        n += 1;
        if n > limit || tx.min(tz) > 1.0 + 1e-4 {
            return false;
        }
        const TIE: f32 = 1e-5;
        let (mx, mz) = if (tx - tz).abs() <= TIE { (sx, sz) } else if tx < tz { (sx, 0) } else { (0, sz) };
        if mx != 0 && mz != 0 {
            // through a corner: both orthogonal neighbours must be steps too
            for (ox, oz) in [(mx, 0), (0, mz)] {
                let Some((ot, oc)) = nav.neighbour(&t, cell, ox as i32, oz as i32) else { return false };
                let Some(o) = nav.step_to(&f, &ot, oc, false) else { return false };
                if keep > 0.0 && nav.clearance(&ot, oc, o.layer) < keep && !near(cell_pos(nav, &ot, oc, o.top)) {
                    return false;
                }
            }
        }
        let Some((nt, nc)) = nav.neighbour(&t, cell, mx as i32, mz as i32) else { return false };
        let Some(g) = nav.step_to(&f, &nt, nc, mx != 0 && mz != 0) else { return false };
        let flat = if mx != 0 && mz != 0 { std::f32::consts::SQRT_2 * CELL } else { CELL };
        if g.top - f.top > climb * flat || climb.is_finite() && g.top > f.top && ledge(&f, &g) > LEDGE {
            return false;
        }
        let (cx, cz) = nav.tile_corner(nt.tx, nt.tz);
        let p = [cx + mid(nc % CELLS), g.top, cz + mid(nc / CELLS)];
        if costs.extra(p) > max_extra {
            return false;
        }
        if keep > 0.0 && nav.clearance(&nt, nc, g.layer) < keep && !near(p) {
            return false;
        }
        if mx != 0 {
            tx += ddx;
        }
        if mz != 0 {
            tz += ddz;
        }
        (t, cell, f, gx, gz) = (nt, nc, g, gx + mx, gz + mz);
    }
    (f.top - b[1]).abs() <= 1.5
}

/// A cell's centre at height `y`.
#[inline]
fn cell_pos(nav: &Nav, t: &TileRef, cell: usize, y: f32) -> [f32; 3] {
    let (cx, cz) = nav.tile_corner(t.tx, t.tz);
    [cx + mid(cell % CELLS), y, cz + mid(cell / CELLS)]
}

fn global_cell(nav: &Nav, t: &TileRef, cell: usize) -> (i64, i64) {
    let (cx, cz) = nav.tile_corner(t.tx, t.tz);
    ((cx / CELL) as i64 + (cell % CELLS) as i64, (cz / CELL) as i64 + (cell / CELLS) as i64)
}

/// Where a route to `goal` ends on the grid: the walkable floor near it (8 m sideways, 6 m up, 12 m down), else the
/// walkable floor of its column nearest its height (a pin under a decoded floor, inside a rock), else `None`.
pub fn snap_goal(nav: &Nav, goal: [f32; 3]) -> Option<(Node, bool)> {
    if let Some(n) = nav.nearest_node(goal, 8.0, 6.0, 12.0) {
        return Some((n, true));
    }
    nav.nearest_node(goal, 3.0, 400.0, 400.0).map(|n| (n, false))
}

/// A route over any distance: the cell search alone when the goal is near (or the grid has no region graph), else the
/// region path refined `stretch` regions at a time (the cell search kept to that stretch of the corridor and the
/// regions beside it). A goal off the grid is replaced by [`snap_goal`]'s floor ([`Search::goal`]). The corners are in
/// [`Search::corners`]; `Full` when they end at the (snapped) goal.
pub fn route(s: &mut Search, nav: &Nav, start: [f32; 3], goal: [f32; 3], within: f32, near: f32, stretch: usize, costs: &impl Costs) -> Found {
    // `regions` describes this call's region search only: a pooled search kept another call's (another bot's, on
    // another world's grid after a world change: read as this grid's region ids they indexed past its end)
    s.regions.clear();
    let snapped = snap_goal(nav, goal);
    let goal = match snapped {
        Some((n, true)) => {
            s.goal = goal;
            let _ = n;
            goal
        }
        Some((n, false)) => {
            let p = nav.node_pos(n).unwrap_or(goal);
            s.goal = p;
            p
        }
        None => {
            s.goal = goal;
            goal
        }
    };
    let d = ((goal[0] - start[0]).powi(2) + (goal[2] - start[2]).powi(2)).sqrt();
    let direct = |s: &mut Search| {
        let q = Query { within, weight: 1.15, ..Query::new(start, goal) };
        let r = s.cells(nav, &q, costs);
        s.smooth(nav, costs);
        s.anchor(nav, start);
        r
    };
    if d <= near && (goal[1] - start[1]).abs() <= 8.0 {
        let r = direct(s);
        if r == Found::Full || r == Found::NoStart || nav.regions == 0 {
            return r;
        }
    } else if nav.regions == 0 {
        return direct(s);
    }
    let (Some(a), Some((b, _))) = (nav.nearest_node(start, 3.0, 2.5, 6.0), snapped) else { return direct(s) };
    let (Some(ra), Some(rb)) = (nav.region_of(a), nav.region_of(b)) else { return direct(s) };
    if !s.region_path(nav, ra, rb, costs, 1.2) {
        // not connected: as near as the cell search gets
        return direct(s);
    }
    let last = s.regions.len() - 1;
    let end = stretch.min(last);
    s.corridor.clear();
    for i in 0..=end {
        let r = s.regions[i];
        if s.corridor.len() + 1 < s.corridor.capacity() {
            s.corridor.push(r);
        }
        let rr = nav.region(r);
        for k in 0..rr.edges as u32 {
            let o = nav.region_edge(rr.first_edge + k);
            if s.corridor.len() + 1 < s.corridor.capacity() {
                s.corridor.push(o);
            }
        }
    }
    s.corridor.sort_unstable();
    s.corridor.dedup();
    let (sub, w) = if end == last { (goal, within) } else { (nav.region(s.regions[end]).pos, 3.0) };
    let corridor = std::mem::take(&mut s.corridor);
    let q = Query { within: w, corridor: Some(&corridor), weight: 1.15, ..Query::new(start, sub) };
    let r = s.cells(nav, &q, costs);
    s.corridor = corridor;
    s.smooth(nav, costs);
    s.anchor(nav, start);
    if end == last { r } else if r == Found::Full { Found::Partial } else { r }
}

/// How far `p` (a point on a floor) stands from the nearest wall the grid knows, up to `max` metres (tools and
/// reports, not the tick: it allocates): the walkable floors a step from the floor under `p` reaches within `max` of it,
/// and for each of them every neighbour cell it has no step to (a wall, a ledge, a ceiling too low, the grid's end) and
/// where none of those floors is (a cell of a stair or a slope that one floor cannot step to but another can is no
/// wall): the distance from `p` to that cell's square. `None` when `p` stands on no walkable floor (within 1 m).
pub fn wall_gap(nav: &Nav, p: [f32; 3], max: f32) -> Option<f32> {
    let start = nav.node_at(p, 1.0, 1.0)?;
    let t0 = nav.tile_at_index(start.tile)?;
    let f0 = nav.floor(start)?;
    let r = (max / CELL).ceil() as i64 + 1;
    let sq = |gx: i64, gz: i64| {
        let ox = ((p[0] - (gx as f32 + 0.5) * CELL).abs() - 0.5 * CELL).max(0.0);
        let oz = ((p[2] - (gz as f32 + 0.5) * CELL).abs() - 0.5 * CELL).max(0.0);
        (ox * ox + oz * oz).sqrt()
    };
    let (sx, sz) = global_cell(nav, &t0, start.cell as usize);
    let mut seen = std::collections::HashSet::new();
    let mut cells = std::collections::HashSet::new();
    let mut blocked = Vec::new();
    let mut stack = vec![(t0, start.cell as usize, f0, sx, sz)];
    seen.insert(start.key());
    cells.insert((sx, sz));
    while let Some((t, cell, f, gx, gz)) = stack.pop() {
        for &(dx, dz, diag) in &MOVES {
            let (nx, nz) = (gx + dx as i64, gz + dz as i64);
            let step = nav.neighbour(&t, cell, dx, dz).and_then(|(nt, nc)| nav.step_to(&f, &nt, nc, diag).map(|g| (nt, nc, g)));
            match step {
                None => blocked.push((nx, nz)),
                Some((nt, nc, g)) => {
                    if (nx - sx).abs() <= r && (nz - sz).abs() <= r && seen.insert(Node { tile: nt.index, cell: nc as u16, layer: g.layer }.key()) {
                        cells.insert((nx, nz));
                        stack.push((nt, nc, g, nx, nz));
                    }
                }
            }
        }
    }
    Some(blocked.iter().filter(|c| !cells.contains(c)).map(|&(x, z)| sq(x, z)).fold(max, f32::min))
}
