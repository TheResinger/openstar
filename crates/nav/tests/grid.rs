//! The nav grid on synthetic geometry: floors, the step rule, walls, two floors, line of sight, search, no allocation.

use openstar_nav::bake::{bake, bake_synthetic, Inputs, Place, Solid, Terrain};
use openstar_nav::grid::*;
use openstar_nav::path::{Found, Query, Search, route, walk_line};

/// A vertical wall (two triangles) from (x0, z0) to (x1, z1), from y0 to y1.
fn wall(x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) -> [[f32; 9]; 2] {
    [[x0, y0, z0, x1, y0, z1, x1, y1, z1], [x0, y0, z0, x1, y1, z1, x0, y1, z0]]
}

/// A square of 32 m of terrain from the world's origin with the height `f(x, z)`, and nothing on it.
fn hilly(max_slope: f32, f: impl Fn(f32, f32) -> f32) -> Nav {
    let tile = |tx: i32, tz: i32| {
        let at = |t: i32, k: usize| t as f32 * TILE + k as f32 * 2.0;
        Terrain::from_heights(ORIGIN + tx, ORIGIN + tz, |i, j| f(at(tx, i), at(tz, j)))
    };
    let terrain = vec![tile(0, 0), tile(1, 0), tile(0, 1), tile(1, 1)];
    Nav::from_bytes(bake(&Inputs { terrain, solids: vec![], max_slope, max_step: STEP }, [ORIGIN, ORIGIN, ORIGIN + 1, ORIGIN + 1]).0).unwrap()
}

/// A horizontal quad at height y over [x0, x1] x [z0, z1], facing up (the client's winding).
fn slab(x0: f32, z0: f32, x1: f32, z1: f32, y: f32) -> [[f32; 9]; 2] {
    [[x0, y, z0, x1, y, z1, x1, y, z0], [x0, y, z0, x0, y, z1, x1, y, z1]]
}

#[test]
fn flat_terrain_is_one_walkable_floor_per_cell() {
    let (b, rep) = bake_synthetic(3, 10.0, &[]);
    let nav = Nav::from_bytes(b).unwrap();
    assert_eq!((nav.w, nav.h, rep.tiles, rep.layered), (6, 6, 36, 0));
    assert_eq!(rep.regions, 36, "one region per tile");
    assert_eq!(nav.ground(17.3, 40.0), Some(10.0));
    let f = nav.column(17.3, 40.0);
    assert_eq!(f.len(), 1);
    assert!(f[0].walkable() && f[0].ceil.is_infinite());
    assert!(nav.los([5.0, 11.5, 5.0], [80.0, 11.5, 80.0]));
    // over sloped ground too: the ground under each sample of a cell differs (2026-11-14: every sight on a slope failed)
    let slope = hilly(MAX_SLOPE_DEG, |x, _| x * 0.2 + 10.0);
    let g = |x: f32, z: f32| slope.ground(x, z).unwrap();
    assert!(slope.los([4.0, g(4.0, 5.0) + 1.5, 5.0], [9.0, g(9.0, 7.0) + 1.5, 7.0]), "sight along a slope");
    assert!(!nav.los([5.0, 9.0, 5.0], [80.0, 9.0, 80.0]), "under the ground");
}

#[test]
fn a_wall_blocks_steps_and_sight_and_the_path_goes_round_it() {
    // a 20 m wall along x = 40 from z = 10 to z = 60, 6 m high
    let w = wall(40.0, 10.0, 40.0, 60.0, 9.0, 16.0);
    let (b, rep) = bake_synthetic(3, 10.0, &w);
    let nav = Nav::from_bytes(b).unwrap();
    assert!(rep.layered >= 2, "{rep:?}");
    assert!(!nav.los([35.0, 11.5, 30.0], [45.0, 11.5, 30.0]), "the wall blocks sight");
    assert!(nav.los([35.0, 17.5, 30.0], [45.0, 17.5, 30.0]), "over its top");
    assert!(!walk_line(&nav, [35.5, 10.0, 30.5], [45.5, 10.0, 30.5], &(), 0.0), "no straight walk through it");
    let mut s = Search::new(20_000);
    let q = Query::new([35.5, 10.0, 30.5], [45.5, 10.0, 30.5]);
    assert_eq!(s.cells(&nav, &q, &()), Found::Full);
    let ys: Vec<f32> = s.raw.iter().map(|p| p[2]).collect();
    assert!(ys.iter().any(|&z| z < 10.0) || ys.iter().any(|&z| z > 60.0), "round an end of the wall: {ys:?}");
    s.smooth(&nav, &());
    assert!(s.corners.len() >= 2 && s.corners.len() < s.raw.len() / 3, "{} corners of {} cells", s.corners.len(), s.raw.len());
    // every corner-to-corner leg is walkable
    let mut prev = s.raw[0];
    for &c in &s.corners {
        assert!(walk_line(&nav, prev, c, &(), 0.0), "{prev:?} -> {c:?}");
        prev = c;
    }
}

#[test]
fn two_floors_stack_in_one_column_and_a_ramp_joins_them() {
    // a platform at y = 15 over [40, 70] x [40, 70], a ramp from (20, 10) up to (40, 15) along x
    let mut tris = Vec::new();
    tris.extend(slab(40.0, 40.0, 70.0, 70.0, 15.0));
    tris.extend([[20.0, 10.0, 40.0, 40.0, 15.0, 70.0, 40.0, 15.0, 40.0], [20.0, 10.0, 40.0, 20.0, 10.0, 70.0, 40.0, 15.0, 70.0]]);
    let (b, _) = bake_synthetic(3, 10.0, &tris);
    let nav = Nav::from_bytes(b).unwrap();
    let col = nav.column(55.5, 55.5);
    assert_eq!(col.len(), 2, "{col:?}");
    assert!(col[0].walkable() && (col[0].top - 10.0).abs() < 0.01 && (col[0].ceil - 15.0).abs() < 0.3, "ground under the platform, 5 m free");
    assert!(col[1].walkable() && (col[1].top - 15.0).abs() < 0.01);
    assert_eq!(nav.floor_near([55.5, 14.0, 55.5], 2.0, 2.0), Some(15.0));
    assert_eq!(nav.floor_near([55.5, 10.5, 55.5], 2.0, 2.0), Some(10.0));
    let mut s = Search::new(30_000);
    let q = Query::new([10.5, 10.0, 55.5], [60.5, 15.0, 55.5]);
    assert_eq!(s.cells(&nav, &q, &()), Found::Full, "up the ramp");
    assert!((s.raw.last().unwrap()[1] - 15.0).abs() < 0.01);
    // the hierarchical route agrees
    let mut s2 = Search::new(30_000);
    assert_eq!(route(&mut s2, &nav, [10.5, 10.0, 55.5], [60.5, 15.0, 55.5], 0.75, 0.0, 8, &()), Found::Full);
    assert!((s2.corners.last().unwrap()[1] - 15.0).abs() < 0.01);
}

#[test]
fn a_closed_room_is_cut_off_and_the_search_says_partial() {
    let mut tris = Vec::new();
    for w in [wall(30.0, 30.0, 50.0, 30.0, 9.0, 20.0), wall(50.0, 30.0, 50.0, 50.0, 9.0, 20.0), wall(50.0, 50.0, 30.0, 50.0, 9.0, 20.0), wall(30.0, 50.0, 30.0, 30.0, 9.0, 20.0)] {
        tris.extend(w);
    }
    let (b, _) = bake_synthetic(3, 10.0, &tris);
    let nav = Nav::from_bytes(b).unwrap();
    let mut s = Search::new(50_000);
    let q = Query::new([10.5, 10.0, 10.5], [40.5, 10.0, 40.5]);
    assert_eq!(s.cells(&nav, &q, &()), Found::Partial);
    let end = *s.raw.last().unwrap();
    assert!(end[0] < 31.0 || end[2] < 31.0 || end[0] > 49.0 || end[2] > 49.0, "stops outside: {end:?}");
}

#[test]
fn a_ceiling_is_no_floor() {
    // a room's ceiling (facing down) at y = 14 over [40, 60] x [40, 60]: under it the ground, nothing on top of it
    let s = slab(40.0, 40.0, 60.0, 60.0, 14.0);
    let down: Vec<[f32; 9]> = s.iter().map(|t| [t[0], t[1], t[2], t[6], t[7], t[8], t[3], t[4], t[5]]).collect();
    let (b, _) = bake_synthetic(3, 10.0, &down);
    let nav = Nav::from_bytes(b).unwrap();
    let col = nav.column(50.5, 50.5);
    assert_eq!(col.len(), 2, "{col:?}");
    assert!(col[0].walkable() && !col[1].walkable(), "{col:?}");
    assert!(!nav.los([50.5, 12.0, 50.5], [50.5, 16.0, 50.6]), "the ceiling blocks sight up");
}

#[test]
fn a_cave_under_the_terrain_keeps_its_floor() {
    // a cave floor (up) at y = -10 and its ceiling (down) at y = -4 under flat terrain at 10
    let mut tris: Vec<[f32; 9]> = slab(40.0, 40.0, 60.0, 60.0, -10.0).to_vec();
    tris.extend(slab(40.0, 40.0, 60.0, 60.0, -4.0).iter().map(|t| [t[0], t[1], t[2], t[6], t[7], t[8], t[3], t[4], t[5]]));
    let (b, _) = bake_synthetic(3, 10.0, &tris);
    let nav = Nav::from_bytes(b).unwrap();
    let col = nav.column(50.5, 50.5);
    assert_eq!(col.len(), 3, "{col:?}");
    assert!(col[0].walkable() && (col[0].top + 10.0).abs() < 0.01, "the cave floor: {col:?}");
    assert!(!col[1].walkable() && col[2].walkable(), "{col:?}");
    assert_eq!(nav.floor_near([50.5, -9.0, 50.5], 2.0, 2.0), Some(-10.0));
    assert!(nav.los([45.5, -8.0, 45.5], [55.5, -8.0, 55.5]), "sight inside the cave");
}

#[test]
fn a_search_does_not_allocate() {
    let w = wall(40.0, 10.0, 40.0, 60.0, 9.0, 16.0);
    let (b, _) = bake_synthetic(3, 10.0, &w);
    let nav = Nav::from_bytes(b).unwrap();
    let mut s = Search::new(4_000);
    let q = Query::new([35.5, 10.0, 30.5], [45.5, 10.0, 30.5]);
    s.cells(&nav, &q, &());
    let caps = (s.raw.capacity(), s.corners.capacity());
    for _ in 0..20 {
        assert_eq!(s.cells(&nav, &q, &()), Found::Full);
        s.smooth(&nav, &());
    }
    assert_eq!(caps, (s.raw.capacity(), s.corners.capacity()), "buffers never grow");
}

/// A closed box over [x0, x1] x [z0, z1] from y0 to y1, its faces outward (the client's winding).
fn closed_box(x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) -> Vec<[f32; 9]> {
    let flip = |t: [f32; 9]| [t[0], t[1], t[2], t[6], t[7], t[8], t[3], t[4], t[5]];
    let mut v: Vec<[f32; 9]> = slab(x0, z0, x1, z1, y1).to_vec();
    v.extend(slab(x0, z0, x1, z1, y0).map(flip));
    // the four sides (their facing does not matter to the rays: a vertical ray never crosses a vertical face)
    v.extend(wall(x0, z0, x1, z0, y0, y1));
    v.extend(wall(x1, z0, x1, z1, y0, y1));
    v.extend(wall(x1, z1, x0, z1, y0, y1));
    v.extend(wall(x0, z1, x0, z0, y0, y1));
    v
}

#[test]
fn a_closed_solid_has_no_floor_inside() {
    // a rock-like box sunk 2 m into flat terrain at 10, its top at 16: the terrain inside it is no floor (a ray up the
    // column goes in through the bottom and out through the top), the top is
    let b = closed_box(40.0, 40.0, 50.0, 50.0, 8.0, 16.0);
    for props in [false, true] {
        let (blob, _) = if props { openstar_nav::bake::bake_synthetic_props(3, 10.0, &[], &b) } else { bake_synthetic(3, 10.0, &b) };
        let nav = Nav::from_bytes(blob).unwrap();
        let col = nav.column(45.5, 45.5);
        assert_eq!(col.len(), 1, "props {props}: {col:?}");
        assert!(col[0].walkable() && (col[0].top - 16.0).abs() < 0.01, "{col:?}");
        assert!(!nav.los([30.5, 11.5, 45.5], [60.5, 11.5, 45.5]), "no sight through it");
    }
}

#[test]
fn a_prop_floor_no_walk_reaches_is_pruned() {
    // two prop platforms 10 m over flat terrain at 10 (a canopy, a roof): the first alone, the second with a prop ramp
    // from the ground up to it; the first's top is no walkable floor (and, out of reach, no solid either), the second's is
    let mut props = closed_box(20.0, 20.0, 30.0, 30.0, 19.5, 20.0);
    props.extend(closed_box(60.0, 20.0, 70.0, 30.0, 19.5, 20.0));
    // the ramp: from the ground at x = 40 up to the second platform's edge at x = 60 (27 degrees)
    let ramp = |z0: f32, z1: f32| [[40.0, 10.0, z0, 60.0, 20.0, z1, 60.0, 20.0, z0], [40.0, 10.0, z0, 40.0, 10.0, z1, 60.0, 20.0, z1]];
    props.extend(ramp(20.0, 30.0));
    let (blob, rep) = openstar_nav::bake::bake_synthetic_props(3, 10.0, &[], &props);
    let nav = Nav::from_bytes(blob).unwrap();
    assert!(rep.pruned >= 400 && rep.pruned < 500, "the first platform's 100 m²: {rep:?}");
    let alone = nav.column(25.5, 25.5);
    assert_eq!(alone.len(), 1, "{alone:?}");
    assert!((alone[0].top - 10.0).abs() < 0.01 && alone[0].walkable(), "only the ground: {alone:?}");
    let joined = nav.column(65.5, 25.5);
    assert!(joined.iter().any(|f| f.walkable() && (f.top - 20.0).abs() < 0.01), "{joined:?}");
    let mut s = Search::new(50_000);
    assert_eq!(s.cells(&nav, &Query::new([10.5, 10.0, 25.5], [65.5, 20.0, 25.5]), &()), Found::Full, "walks up the ramp");
    // a structure floor alone is kept (rooms joined by teleport pads are islands by design)
    let (blob, rep) = bake_synthetic(3, 10.0, &closed_box(20.0, 20.0, 30.0, 30.0, 19.5, 20.0));
    assert_eq!(rep.pruned, 0);
    let nav = Nav::from_bytes(blob).unwrap();
    assert!(nav.column(25.5, 25.5).iter().any(|f| f.walkable() && (f.top - 20.0).abs() < 0.01));
}

#[test]
fn a_terrain_edge_cell_keeps_its_walk_when_pruned_floors_go() {
    // flat terrain with one prop platform nothing walks on (pruned, so the first links' marks are dropped before the
    // second ones run): the world's border cells are EDGE (a step would leave the world) and stay walkable
    let (blob, rep) = openstar_nav::bake::bake_synthetic_props(3, 10.0, &[], &closed_box(20.0, 20.0, 30.0, 30.0, 19.5, 20.0));
    assert!(rep.pruned >= 400, "{rep:?}");
    let pruned = Nav::from_bytes(blob).unwrap();
    let (blob, _) = bake_synthetic(3, 10.0, &[]);
    let plain = Nav::from_bytes(blob).unwrap();
    for (x, z) in [(0.5, 0.5), (0.5, 47.5), (47.5, 0.5), (95.5, 95.5), (0.5, 95.5)] {
        let c = pruned.column(x, z);
        assert!(c.len() == 1 && c[0].walkable(), "the border cell ({x}, {z}) after a prune: {c:?}");
        assert_eq!(plain.column(x, z).len(), 1, "without a prune");
    }
    let cells = |nav: &Nav| {
        (0..96)
            .flat_map(|z| (0..96).map(move |x| (x, z)))
            .filter(|&(x, z)| nav.column(x as f32 + 0.5, z as f32 + 0.5).iter().any(|f| f.top < 15.0 && f.walkable()))
            .count()
    };
    assert_eq!(cells(&pruned), cells(&plain), "a prune changes no terrain cell's walk");
}

#[test]
fn a_straight_walk_crosses_exactly_the_cells_of_its_line() {
    // a 5 m pillar inside the cell [41, 42] x [39, 40]; the line from (37, 36.23) to (45, 43.83) passes 3 cm from its
    // corner (it crosses x = 41 at z = 40.03: through the cell [40, 41] x [40, 41], then [41, 42] x [40, 41]) and
    // never enters the pillar's cell: a walk. (Sampling every 0.25 m stepped over the 4 cm it spends in [40, 41] x
    // [40, 41], took the move for a diagonal one and asked for the pillar's cell too.) Through the pillar's cell: none.
    let line = ([37.0, 10.0, 36.23], [45.0, 10.0, 43.83]);
    let (b, _) = bake_synthetic(3, 10.0, &closed_box(41.1, 39.1, 41.9, 39.9, 9.0, 15.0));
    let nav = Nav::from_bytes(b).unwrap();
    assert!(nav.column(41.5, 39.5)[0].top > 14.0, "{:?}", nav.column(41.5, 39.5));
    assert!(nav.column(41.5, 40.5)[0].walkable() && nav.column(40.5, 40.5)[0].walkable(), "the cells the line crosses are open");
    assert!(walk_line(&nav, line.0, line.1, &(), 0.0), "the line misses the pillar's cell");
    assert!(!walk_line(&nav, [37.0, 10.0, 35.5], [45.0, 10.0, 43.1], &(), 0.0), "a line through the pillar's cell");
}

#[test]
fn a_ledge_is_climbed_to_a_third_of_the_height_and_a_slope_to_50_degrees() {
    // a platform of `h` over [40, 60] x [0, 96], its front face standing at x = 40: the mover steps up 0.6 m, no more
    let reaches = |tris: &[[f32; 9]], goal: [f32; 3]| {
        let nav = Nav::from_bytes(bake_synthetic(3, 10.0, tris).0).unwrap();
        let mut s = Search::new(50_000);
        s.cells(&nav, &Query::new([20.5, 10.0, 45.5], goal), &()) == Found::Full
    };
    for (h, climbs) in [(0.5, true), (0.8, false), (1.1, false)] {
        for x in [40.0, 40.3] {
            let tris = closed_box(x, 0.0, 60.0, 96.0, 8.0, 10.0 + h);
            assert_eq!(reaches(&tris, [50.5, 10.0 + h, 45.5]), climbs, "a ledge of {h} m at {x}");
        }
    }
    // a ramp up to a platform 6 m high, as steep as said
    for (degrees, climbs) in [(30.0f32, true), (47.0, true), (55.0, false)] {
        let x1 = 40.0 + 6.0 / degrees.to_radians().tan();
        let mut tris = vec![[40.0, 10.0, 0.0, x1, 16.0, 96.0, x1, 16.0, 0.0], [40.0, 10.0, 0.0, 40.0, 10.0, 96.0, x1, 16.0, 96.0]];
        tris.extend(slab(x1, 0.0, 70.0, 96.0, 16.0));
        assert_eq!(reaches(&tris, [60.5, 16.0, 45.5]), climbs, "a ramp of {degrees} degrees");
    }
    // stairs of 0.4 m, two to a metre: steps the mover takes one by one
    let mut stairs = Vec::new();
    for k in 0..5 {
        stairs.extend(closed_box(40.0 + k as f32 * 0.5, 0.0, 60.0, 96.0, 9.0, 10.4 + k as f32 * 0.4));
    }
    assert!(reaches(&stairs, [50.5, 12.0, 45.5]), "stairs");
}

#[test]
fn terrain_is_walked_by_its_triangles_and_open_in_its_holes() {
    // a slope of 45 degrees along x is walked; along both axes at once it is one of 54.7, and is not
    assert!(hilly(MAX_SLOPE_DEG, |x, _| x).column(15.5, 15.5)[0].walkable());
    assert!(!hilly(EASY_SLOPE_DEG, |x, _| x * 1.1).column(15.5, 15.5)[0].walkable(), "47.7 degrees");
    assert!(hilly(MAX_SLOPE_DEG, |x, _| x * 1.1).column(15.5, 15.5)[0].walkable());
    assert!(!hilly(MAX_SLOPE_DEG, |x, z| x + z).column(15.5, 15.5)[0].walkable());
    // one quad a hole: the cells over it have no ground, those round it keep theirs
    let mut t = Terrain::from_heights(ORIGIN, ORIGIN, |_, _| 10.0);
    t.centres[5 * 8 + 5] = f32::NAN;
    let nav = Nav::from_bytes(bake(&Inputs { terrain: vec![t], solids: vec![], max_slope: MAX_SLOPE_DEG, max_step: STEP }, [ORIGIN; 4]).0).unwrap();
    assert!(nav.column(10.5, 10.5).is_empty() && nav.column(11.5, 11.5).is_empty() && nav.ground(11.0, 11.0).is_none());
    for (x, z) in [(9.5, 10.5), (12.5, 10.5), (10.5, 9.5), (11.5, 12.5)] {
        assert!(nav.column(x, z)[0].walkable() && nav.ground(x, z) == Some(10.0), "({x}, {z})");
    }
}

#[test]
fn a_model_stands_everywhere_it_is_placed() {
    // a wall 4 m long along x, turned a quarter and moved: it stands along z
    let tris = wall(-2.0, 0.0, 2.0, 0.0, -1.0, 5.0).to_vec();
    let turned = Place([0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 50.5, 10.0, 50.5]);
    let there = Place([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 20.5, 10.0, 20.5]);
    let terrain = (0..36).map(|k| Terrain::from_heights(ORIGIN + k % 6, ORIGIN + k / 6, |_, _| 10.0)).collect();
    let solids = vec![Solid { tris, prop: true, places: vec![turned, there] }];
    let (b, rep) = bake(&Inputs { terrain, solids, max_slope: MAX_SLOPE_DEG, max_step: STEP }, [ORIGIN, ORIGIN, ORIGIN + 5, ORIGIN + 5]);
    assert_eq!((rep.props, rep.structures), (2, 0));
    let nav = Nav::from_bytes(b).unwrap();
    let open = |x: f32, z: f32| nav.column(x, z)[0].walkable();
    assert!(!open(50.5, 49.5) && !open(50.5, 51.5) && open(49.5, 50.5) && open(51.5, 50.5));
    assert!(!open(19.5, 20.5) && !open(21.5, 20.5) && open(20.5, 19.5) && open(20.5, 21.5));
}

#[test]
fn a_long_thin_wall_through_a_slope_blocks_its_cells() {
    let tris = [
        [-111.4f32, -903.8, -527.1, -64.3, -855.8, -536.0, -111.4, -855.8, -527.1],
        [-111.4, -903.8, -527.1, -64.3, -903.8, -536.0, -64.3, -855.8, -536.0],
        [-111.4, -903.8, -527.0, -64.2, -855.8, -535.9, -111.4, -855.8, -527.0],
        [-111.4, -903.8, -527.0, -64.2, -903.8, -535.9, -64.2, -855.8, -535.9],
    ];
    let terrain = (0..64).map(|k| Terrain::from_heights(2040 + k % 8, 2012 + k / 8, |_, _| -872.5)).collect();
    let (b, _) = bake(&Inputs { terrain, solids: vec![Solid { tris: tris.to_vec(), prop: true, places: vec![Place::HERE] }], max_slope: MAX_SLOPE_DEG, max_step: STEP }, [2040, 2012, 2047, 2019]);
    let nav = Nav::from_bytes(b).unwrap();
    for x in [-100.4, -90.4, -80.4, -72.4, -66.4] {
        let z = -527.05 - 8.9 * (x + 111.4) / 47.1;
        assert!(!nav.column(x, z).iter().any(|f| f.walkable() && f.top < -860.0), "at {x} {z}: {:?}", nav.column(x, z));
    }
}
