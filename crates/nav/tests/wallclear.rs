//! Keeping off walls: the clearance field and searches with [`openstar_nav::path::WALLS`] on synthetic rooms
//! and corridors. The measure is `openstar_nav::path::wall_gap` (the distance to the nearest cell a step cannot reach), sampled
//! every 0.1 m along the walked polyline (the start, then each corner).

use openstar_nav::bake::bake_synthetic;
use openstar_nav::grid::*;
use openstar_nav::path::{AGENT_R, Found, Search, WALLS, Walls, route, walk_line, wall_gap};

/// A vertical wall (two triangles) from (x0, z0) to (x1, z1), 8 m high on ground at 10.
fn wall(x0: f32, z0: f32, x1: f32, z1: f32) -> [[f32; 9]; 2] {
    let (y0, y1) = (9.0, 18.0);
    [[x0, y0, z0, x1, y0, z1, x1, y1, z1], [x0, y0, z0, x1, y1, z1, x0, y1, z0]]
}

fn grid(walls: &[[[f32; 9]; 2]]) -> Nav {
    let tris: Vec<[f32; 9]> = walls.iter().flatten().copied().collect();
    let (b, _) = bake_synthetic(3, 10.0, &tris);
    Nav::from_bytes(b).unwrap()
}

/// The route from `a` to `b` with the walls rule given: (found, the polyline start first).
fn path(nav: &Nav, a: [f32; 3], b: [f32; 3], walls: Walls) -> (Found, Vec<[f32; 3]>) {
    let mut s = Search::new(40_000);
    s.walls = walls;
    let f = route(&mut s, nav, a, b, 0.75, 96.0, 14, &());
    let mut out = vec![a];
    out.extend(s.corners.iter().copied());
    (f, out)
}

/// The wall gap every 0.1 m along a polyline, leaving out `skip` metres at each end.
fn gaps(nav: &Nav, line: &[[f32; 3]], skip: f32) -> Vec<f32> {
    let (a, b) = (line[0], *line.last().unwrap());
    let mut out = Vec::new();
    for w in line.windows(2) {
        let d = ((w[1][0] - w[0][0]).powi(2) + (w[1][2] - w[0][2]).powi(2)).sqrt();
        let n = (d / 0.1).ceil().max(1.0) as usize;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let p = [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t, w[0][2] + (w[1][2] - w[0][2]) * t];
            let near = |q: [f32; 3]| ((p[0] - q[0]).powi(2) + (p[2] - q[2]).powi(2)).sqrt() < skip;
            if near(a) || near(b) {
                continue;
            }
            if let Some(g) = wall_gap(nav, p, 4.0) {
                out.push(g);
            }
        }
    }
    out
}

fn min(v: &[f32]) -> f32 {
    v.iter().copied().fold(f32::INFINITY, f32::min)
}

/// An L-shaped corridor 5 cells wide (walls in the cells z 20 / 26 east, x 54 / 60 north), closed at both ends.
fn corridor() -> Nav {
    grid(&[
        wall(10.3, 20.3, 60.3, 20.3),
        wall(60.3, 20.3, 60.3, 80.3),
        wall(10.3, 26.3, 54.3, 26.3),
        wall(54.3, 26.3, 54.3, 80.3),
        wall(10.3, 20.3, 10.3, 26.3),
        wall(54.3, 80.3, 60.3, 80.3),
    ])
}

#[test]
fn clearance_counts_rings_of_cells_from_a_wall() {
    let nav = corridor();
    let c = |x: f32, z: f32| nav.node_clearance(nav.node_at([x, 10.0, z], 0.5, 0.5).unwrap());
    // across the east arm at x 30.5: the walls stand in the cells from z 20 and from 26, the cells of 0.5 m next to
    // them are 0.25 m off
    let across: Vec<f32> = (21..=25).map(|z| c(30.5, z as f32 + 0.5)).collect();
    assert_eq!(across, vec![1.25, 2.25, 2.25, 1.25, 0.25], "{across:?}");
    // open ground far from everything: the cap
    assert_eq!(c(85.5, 50.5), openstar_nav::clear::CAP);
    let (tiles, bytes) = nav.clearance_stats();
    assert!(tiles >= 1 && bytes > 0, "{tiles} {bytes}");
}

#[test]
fn a_corridor_route_keeps_to_the_middle() {
    let nav = corridor();
    let (a, b) = ([12.5, 10.0, 23.5], [57.5, 10.0, 77.5]);
    let (f0, off) = path(&nav, a, b, Walls::OFF);
    let (f1, on) = path(&nav, a, b, WALLS);
    assert_eq!((f0, f1), (Found::Full, Found::Full));
    let (g0, g1) = (gaps(&nav, &off, 0.0), gaps(&nav, &on, 0.0));
    eprintln!("corridor: off min {:.2} m ({} corners), on min {:.2} m ({} corners)", min(&g0), off.len(), min(&g1), on.len());
    assert!(min(&g0) < AGENT_R, "the plain route cuts the inner corner: {:.2}", min(&g0));
    assert!(min(&g1) >= AGENT_R, "the route keeps {AGENT_R} m off the walls: {:.2}", min(&g1));
    for w in on.windows(2) {
        assert!(walk_line(&nav, w[0], w[1], &(), f32::INFINITY), "{:?} -> {:?}", w[0], w[1]);
    }
}

#[test]
fn a_room_route_keeps_off_its_walls() {
    // a 30 m room, a 3-cell door west (cells z 44..46) and north (cells x 50..52)
    let nav = grid(&[
        wall(30.3, 30.3, 60.3, 30.3),
        wall(60.3, 30.3, 60.3, 60.3),
        wall(30.3, 30.3, 30.3, 43.9),
        wall(30.3, 47.1, 30.3, 60.3),
        wall(30.3, 60.3, 49.9, 60.3),
        wall(53.1, 60.3, 60.3, 60.3),
    ]);
    // from inside the room's south-west corner out of the north door, and from the west door to the north one
    for (a, b) in [([33.5, 10.0, 33.5], [51.5, 10.0, 66.5]), ([24.5, 10.0, 45.5], [51.5, 10.0, 66.5])] {
        let (f0, off) = path(&nav, a, b, Walls::OFF);
        let (f1, on) = path(&nav, a, b, WALLS);
        assert_eq!((f0, f1), (Found::Full, Found::Full));
        // the start in the room's corner stands by its walls: the first 3 m leave it
        let (g0, g1) = (gaps(&nav, &off, 3.0), gaps(&nav, &on, 3.0));
        eprintln!("room {a:?}: off min {:.2} m, on min {:.2} m", min(&g0), min(&g1));
        assert!(min(&g1) >= AGENT_R, "{:.2}: {on:?}", min(&g1));
    }
}

#[test]
fn a_doorway_narrower_than_two_radii_still_passes() {
    // a wall across the grid at x 40 with a one-cell gap at z 48
    let nav = grid(&[wall(40.3, 0.0, 40.3, 47.9), wall(40.3, 49.1, 40.3, 96.0)]);
    let (a, b) = ([30.5, 10.0, 20.5], [50.5, 10.0, 70.5]);
    let (f, on) = path(&nav, a, b, WALLS);
    assert_eq!(f, Found::Full);
    assert!(nav.node_clearance(nav.node_at([40.5, 10.0, 48.5], 0.5, 0.5).unwrap()) < 1.0, "the gap's cell stands by both sides");
    for w in on.windows(2) {
        assert!(walk_line(&nav, w[0], w[1], &(), f32::INFINITY), "{:?} -> {:?}", w[0], w[1]);
    }
    // a leg crosses the wall's line (x 40.5) in the gap's cell
    let through = on.windows(2).any(|w| {
        let (p, q) = (w[0], w[1]);
        (p[0] - 40.5) * (q[0] - 40.5) <= 0.0 && p[0] != q[0] && {
            let z = p[2] + (q[2] - p[2]) * (40.5 - p[0]) / (q[0] - p[0]);
            (48.0..49.0).contains(&z)
        }
    });
    assert!(through, "through the gap: {on:?}");
    assert!(*on.last().unwrap() == b || ((on.last().unwrap()[0] - b[0]).abs() < 1.0 && (on.last().unwrap()[2] - b[2]).abs() < 1.0));
}

#[test]
fn a_straight_line_along_a_wall_is_refused_and_one_clear_of_it_is_not() {
    let nav = corridor();
    // along the east arm: by the south wall (in the cells from z 20) / down the middle (z 23)
    let by = ([14.5, 10.0, 20.75], [50.5, 10.0, 20.75]);
    let mid = ([14.5, 10.0, 23.5], [50.5, 10.0, 23.5]);
    assert!(walk_line(&nav, by.0, by.1, &(), 0.0) && walk_line(&nav, mid.0, mid.1, &(), 0.0));
    assert!(!openstar_nav::path::walk_line_clear(&nav, by.0, by.1, &(), 0.0, WALLS.keep, 0.0));
    assert!(openstar_nav::path::walk_line_clear(&nav, mid.0, mid.1, &(), 0.0, WALLS.keep, 0.0));
    // a walk that starts by the wall and leaves it at once: the cells near its ends are free
    assert!(openstar_nav::path::walk_line_clear(&nav, [14.5, 10.0, 20.75], [16.5, 10.0, 23.5], &(), 0.0, WALLS.keep, 2.0));
}
