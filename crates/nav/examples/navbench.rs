//! navbench: the grid's tick-path operations on a real grid, timed, with checksums of their answers.
//!
//! ```text
//! cargo run --release -p nav --example navbench -- <grid.nav | world.pack> [reps]
//! ```
//! A pack is read for its `NAVM` section (found through the pack directory). The points are drawn from the grid's own
//! walkable floors by a fixed-seed generator, so two builds (or two encodings of one grid) answer the same questions:
//! equal checksums = equal answers.

use openstar_nav::grid::{CELLS, Nav};
use openstar_nav::path::{Costs, Found, Query, Search, WALLS, route, walk_line};

/// A threat cost for bot routes (BEST GUESS): within 22 m of a threat, up to 12 extra metres a metre.
struct Threats(Vec<[f32; 3]>);
impl Costs for Threats {
    fn extra(&self, p: [f32; 3]) -> f32 {
        let mut x = 0.0;
        for t in &self.0 {
            let (dx, dz) = (p[0] - t[0], p[2] - t[2]);
            let d2 = dx * dx + dz * dz;
            if d2 < 22.0 * 22.0 && (p[1] - t[1]).abs() < 12.0 {
                let k = 1.0 - d2.sqrt() / 22.0;
                x += 12.0 * k * k;
            }
        }
        x
    }
}
use std::time::Instant;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    fn f(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (self.next() >> 40) as f32 / (1u64 << 24) as f32 * (hi - lo)
    }
}

/// The NAVM section of a pack (directory at 208: 32-byte entries of tag, record size, count, reserved, offset u64,
/// checksum u64; a section of record size 0 is `count` bytes long), or a bare grid.
fn grid_bytes(path: &str) -> Vec<u8> {
    let b = std::fs::read(path).expect("read");
    if &b[..4] == b"NAVG" {
        return b;
    }
    let u32_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize;
    let n = u32_at(24);
    for i in 0..n {
        let d = 208 + i * 32;
        if &b[d..d + 4] == b"NAVM" {
            let off = u64::from_le_bytes(b[d + 16..d + 24].try_into().unwrap()) as usize;
            return b[off..off + u32_at(d + 8)].to_vec();
        }
    }
    panic!("{path}: no NAVM section");
}

fn points(nav: &Nav, rng: &mut Rng, n: usize, layered: bool) -> Vec<[f32; 3]> {
    let mut out = Vec::with_capacity(n);
    let mut tries = 0;
    while out.len() < n && tries < n * 400 {
        tries += 1;
        let (tx, tz) = (rng.below(nav.w as u64) as i32, rng.below(nav.h as u64) as i32);
        let Some(t) = nav.tile(tx, tz) else { continue };
        if layered && t.kind != 1 {
            continue;
        }
        let cell = rng.below((CELLS * CELLS) as u64) as usize;
        let walk: Vec<_> = nav.floors(&t, cell).filter(|f| f.walkable()).collect();
        if walk.is_empty() {
            continue;
        }
        let f = walk[rng.below(walk.len() as u64) as usize];
        let (cx, cz) = nav.tile_corner(tx, tz);
        out.push([cx + (cell % CELLS) as f32 + rng.f(0.05, 0.95), f.top, cz + (cell / CELLS) as f32 + rng.f(0.05, 0.95)]);
    }
    out
}

fn near(nav: &Nav, rng: &mut Rng, p: [f32; 3], lo: f32, hi: f32) -> [f32; 3] {
    let a = rng.f(0.0, std::f32::consts::TAU);
    let d = rng.f(lo, hi);
    let (x, z) = (p[0] + a.cos() * d, p[2] + a.sin() * d);
    let y = nav.floor_near([x, p[1], z], 6.0, 12.0).unwrap_or(p[1]);
    [x, y, z]
}

fn time<R>(reps: usize, mut f: impl FnMut() -> R) -> (f64, R) {
    let mut best = f64::INFINITY;
    let mut r = None;
    for _ in 0..reps {
        let t = Instant::now();
        r = Some(f());
        best = best.min(t.elapsed().as_secs_f64());
    }
    (best, r.unwrap())
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let path = a.first().expect("navbench <grid.nav | world.pack> [reps]");
    let reps: usize = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(3);
    let t = Instant::now();
    let nav = Nav::from_bytes(grid_bytes(path)).expect("grid");
    println!("{path}: {nav:?}, read in {:.2}s", t.elapsed().as_secs_f64());
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut pts = points(&nav, &mut rng, 20_000, false);
    pts.extend(points(&nav, &mut rng, 20_000, true));
    println!("points: {} ({} on layered tiles)", pts.len(), pts.len().saturating_sub(20_000));
    let ns = |s: f64, n: usize| s * 1e9 / n as f64;

    // the pieces of a search step: a tile's header, a cell's floors, every move from a floor
    let cells: Vec<(i32, i32, usize, f32, f32)> = pts.iter().map(|p| { let (t, c) = nav.cell_at(p[0], p[2]).unwrap(); (t.tx, t.tz, c, p[1], 0.0) }).collect();
    let (s, k) = time(reps, || { let mut k = 0usize; for _ in 0..10 { for c in &cells { k += nav.tile(c.0, c.1).map_or(0, |t| t.nregions as usize); } } k });
    println!("tile         {:>9.1} ns/op  check {k}", ns(s, cells.len() * 10));
    let tiles: Vec<_> = cells.iter().map(|c| nav.tile(c.0, c.1).unwrap()).collect();
    let (s, k) = time(reps, || { let mut k = 0usize; for _ in 0..10 { for (t, c) in tiles.iter().zip(&cells) { k += nav.floors(t, c.2).count(); } } k });
    println!("floors       {:>9.1} ns/op  check {k}", ns(s, cells.len() * 10));
    let fl: Vec<_> = tiles.iter().zip(&cells).map(|(t, c)| nav.floors(t, c.2).filter(|f| f.walkable()).min_by(|a, b| (a.top - c.3).abs().total_cmp(&(b.top - c.3).abs())).unwrap()).collect();
    let (s, k) = time(reps, || { let mut k = 0usize; for _ in 0..10 { for ((t, c), f) in tiles.iter().zip(&cells).zip(&fl) { nav.for_each_move(t, c.2, f, |_, _, _, _| k += 1); } } k });
    println!("for_each_move {:>8.1} ns/op  check {k} moves", ns(s, cells.len() * 10));

    // floor lookups (a moving creature entering a cell): jittered height
    let fq: Vec<[f32; 3]> = (0..400_000).map(|i| { let p = pts[i % pts.len()]; [p[0] + rng.f(-3.0, 3.0), p[1] + rng.f(-1.0, 1.0), p[2] + rng.f(-3.0, 3.0)] }).collect();
    let (s, (sum, none)) = time(reps, || {
        let (mut sum, mut none) = (0f64, 0usize);
        for p in &fq {
            match nav.floor_near(*p, 1.5, 3.0) {
                Some(h) => sum += h as f64,
                None => none += 1,
            }
        }
        (sum, none)
    });
    println!("floor_near   {:>9.0} ns/op  n={}  check sum={sum:.3} none={none}", ns(s, fq.len()), fq.len());

    // straight legs (chase checks, wander checks): 4-30 m
    let legs: Vec<([f32; 3], [f32; 3])> = (0..60_000).map(|i| { let p = pts[i % pts.len()]; (p, near(&nav, &mut rng, p, 4.0, 30.0)) }).collect();
    let (s, ok) = time(reps, || legs.iter().filter(|(p, q)| walk_line(&nav, *p, *q, &(), 0.0)).count());
    println!("walk_line    {:>9.0} ns/op  n={}  check ok={ok}", ns(s, legs.len()), legs.len());

    // sight (eyes 1.5 m over both floors)
    let (s, ok) = time(reps, || legs.iter().filter(|(p, q)| nav.los([p[0], p[1] + 1.5, p[2]], [q[0], q[1] + 1.5, q[2]])).count());
    println!("los          {:>9.0} ns/op  n={}  check ok={ok}", ns(s, legs.len()), legs.len());

    // creature-style searches: a 24 m box, 640 nodes, smoothed and anchored
    let cq: Vec<([f32; 3], [f32; 3])> = (0..8_000).map(|i| { let p = pts[(i * 7) % pts.len()]; (p, near(&nav, &mut rng, p, 6.0, 40.0)) }).collect();
    let mut sr = Search::new(768);
    let (mut worst, mut wq) = (0f64, 0usize);
    let (s, (exp, full, part, nost, csum, ncorn)) = time(reps, || {
        let (mut exp, mut full, mut part, mut nost, mut csum, mut ncorn) = (0usize, 0usize, 0usize, 0usize, 0f64, 0usize);
        for (k, (a, b)) in cq.iter().enumerate() {
            let t = Instant::now();
            let m = 24.0;
            let bounds = [a[0].min(b[0]) - m, a[2].min(b[2]) - m, a[0].max(b[0]) + m, a[2].max(b[2]) + m];
            let q = Query { within: 0.75, max_nodes: 640, bounds: Some(bounds), weight: 1.0, ..Query::new(*a, *b) };
            match sr.cells(&nav, &q, &()) {
                Found::Full => full += 1,
                Found::Partial => part += 1,
                Found::NoStart => nost += 1,
            }
            exp += sr.expanded;
            sr.smooth(&nav, &());
            sr.anchor(&nav, *a);
            ncorn += sr.corners.len();
            for c in &sr.corners {
                csum += (c[0] + c[1] + c[2]) as f64;
            }
            let dt = t.elapsed().as_secs_f64();
            if dt > worst {
                (worst, wq) = (dt, k);
            }
        }
        (exp, full, part, nost, csum, ncorn)
    });
    println!(
        "creature search {:>6.0} ns/op  n={}  {:.0} ns/node  longest {:.3} ms (query {wq})  check expanded={exp} full={full} partial={part} nostart={nost} corners={ncorn} sum={csum:.2}",
        ns(s, cq.len()),
        cq.len(),
        s * 1e9 / exp.max(1) as f64,
        worst * 1e3
    );

    // the same searches without smoothing (the A* alone)
    let (s, exp2) = time(reps, || {
        let mut exp = 0usize;
        for (a, b) in &cq {
            let m = 24.0;
            let bounds = [a[0].min(b[0]) - m, a[2].min(b[2]) - m, a[0].max(b[0]) + m, a[2].max(b[2]) + m];
            let q = Query { within: 0.75, max_nodes: 640, bounds: Some(bounds), weight: 1.0, ..Query::new(*a, *b) };
            sr.cells(&nav, &q, &());
            exp += sr.expanded;
        }
        exp
    });
    println!("  of which A*  {:>6.0} ns/op  {:.0} ns/node  check expanded={exp2}", ns(s, cq.len()), s * 1e9 / exp2.max(1) as f64);

    // bot routes: 80-600 m, the bots' budget, the region graph past 96 m
    let bq: Vec<([f32; 3], [f32; 3])> = (0..300).map(|i| { let p = pts[(i * 131) % pts.len()]; (p, near(&nav, &mut rng, p, 80.0, 600.0)) }).collect();
    let mut sb = Search::new(40_000);
    let (s, (bfull, bpart, bexp, bsum)) = time(reps.min(2), || {
        let (mut f, mut p, mut e, mut sum) = (0usize, 0usize, 0usize, 0f64);
        for (a, b) in &bq {
            match route(&mut sb, &nav, *a, *b, 1.0, 96.0, 14, &()) {
                Found::Full => f += 1,
                _ => p += 1,
            }
            e += sb.expanded;
            for c in &sb.corners {
                sum += (c[0] + c[1] + c[2]) as f64;
            }
        }
        (f, p, e, sum)
    });
    println!("bot route    {:>9.0} us/op  n={}  check full={bfull} other={bpart} expanded={bexp} sum={bsum:.2}", s * 1e6 / bq.len() as f64, bq.len());

    // the same routes with threats on the way (the threat cost above: 24 threats scattered round each route's two ends)
    let tq: Vec<Threats> = bq.iter().map(|(a, b)| Threats((0..24).map(|k| { let p = if k % 2 == 0 { *a } else { *b }; near(&nav, &mut rng, p, 10.0, 120.0) }).collect())).collect();
    let (s, (tfull, tpart, texp, tsum)) = time(reps.min(2), || {
        let (mut f, mut p, mut e, mut sum) = (0usize, 0usize, 0usize, 0f64);
        for ((a, b), th) in bq.iter().zip(&tq) {
            match route(&mut sb, &nav, *a, *b, 1.0, 96.0, 14, th) {
                Found::Full => f += 1,
                _ => p += 1,
            }
            e += sb.expanded;
            for c in &sb.corners {
                sum += (c[0] + c[1] + c[2]) as f64;
            }
        }
        (f, p, e, sum)
    });
    println!("bot route, threats {:>5.0} us/op  n={}  check full={tfull} other={tpart} expanded={texp} sum={tsum:.2}", s * 1e6 / bq.len() as f64, bq.len());

    // the same routes keeping off walls (bot-style searches, [`openstar_nav::clear`]): the first pass computes the clearance field
    // of every tile it touches (cold), the best of the next ones is a lookup (warm)
    let mut sw = Search::new(40_000);
    sw.walls = WALLS;
    let mut pass = || {
        let (mut f, mut p, mut e, mut sum) = (0usize, 0usize, 0usize, 0f64);
        for (a, b) in &bq {
            match route(&mut sw, &nav, *a, *b, 1.0, 96.0, 14, &()) {
                Found::Full => f += 1,
                _ => p += 1,
            }
            e += sw.expanded;
            for c in &sw.corners {
                sum += (c[0] + c[1] + c[2]) as f64;
            }
        }
        (f, p, e, sum)
    };
    let t = Instant::now();
    pass();
    let cold = t.elapsed().as_secs_f64();
    let (tiles, bytes) = nav.clearance_stats();
    let (s, (wfull, wpart, wexp, wsum)) = time(reps.min(2), &mut pass);
    println!("bot route, walls {:>7.0} us/op  n={}  check full={wfull} other={wpart} expanded={wexp} sum={wsum:.2}; cold {:.0} us/op, field {tiles} tiles {:.1} MB", s * 1e6 / bq.len() as f64, bq.len(), cold * 1e6 / bq.len() as f64, bytes as f64 / 1e6);
}
