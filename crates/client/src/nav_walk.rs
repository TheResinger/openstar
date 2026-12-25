//! `--nav-walk`: tries the walkable grid against the client's mover, offline. It reads the ground round a place as the
//! headless client does ([`crate::nav_ground`]), plans ways over it and walks them with the mover, and walks the
//! straight line between the same places for comparison.

use std::sync::Arc;
use std::time::Instant;

use glam::Vec3;
use openstar_nav::grid::{mid, CELL, CELLS, NO_REGION};
use openstar_vfs::FileSystem;

use crate::collision::{Body, Mover, TriangleSource};
use crate::play::{air_velocity, slope_velocity, AIR_DRAG, RUN_SPEED};
use openstar_lua::openstar_rules::vehicle::Drive;
use crate::nav_ground::{new_search, window_round, Grid, Grids, Ground, NoWay, MARGIN};

const USAGE: &str = "usage: --nav-walk <world id> <x> <y> <z> [to <x> <y> <z>]... [random <pairs> <radius>] [save <file.nav>] [look <x> <y> <z>]...
  plans the way from the place to each `to` and walks it; `random`: between that many pairs of floors within that
  radius (m) of the place, all in the largest joined part of the grid there; `save`: the grid, for the nav crate's examples;
  `look`: the grid's floors round a place and the triangles the mover meets there";

const FRAME: f32 = 1.0 / 60.0;
/// A corner is reached this near to it, in the plane (m).
const REACHED: f32 = 0.3;
/// A walker that gets no nearer to its corner for this long is stuck (s).
const STUCK_AFTER: f32 = 2.0;
/// How far off in height the end may be (m).
const END_HEIGHT: f32 = 1.5;

/// How a walk ended.
struct Walked {
    /// Where, and the corner it was going to if it did not get there.
    at: Vec3,
    missed: Option<Vec3>,
    seconds: f32,
    body: Body,
}

impl Walked {
    /// What the mover stood on when it stopped.
    fn footing(&self) -> String {
        let steep = |n: Vec3| n.y.clamp(-1.0, 1.0).acos().to_degrees();
        match self.body {
            b if b.sliding => format!("sliding on {:.0} degrees", steep(b.slope)),
            b if b.grounded => format!("standing on {:.0} degrees", steep(b.ground)),
            _ => "in the air".into(),
        }
    }
}

/// Walk `way` with the mover, a frame at a time, from the ground under `from`.
fn walk(world: &impl TriangleSource, from: Vec3, way: &[Vec3]) -> Walked {
    let mover = Mover::new(crate::play::PLAYER_HALF_WIDTH, crate::play::PLAYER_HEIGHT);
    let mut body = Body { position: from + Vec3::Y * 0.3, ..Default::default() };
    for _ in 0..60 {
        if body.grounded {
            break;
        }
        mover.advance(&mut body, Vec3::ZERO, FRAME, world);
    }
    let (mut seconds, mut slide) = (0.0, None::<Vec3>);
    let mut velocity = Vec3::ZERO;
    let mut way = way.iter().copied();
    let Some(mut corner) = way.next() else { return Walked { at: body.position, missed: None, seconds, body } };
    let (mut nearest, mut nearest_at) = (f32::MAX, 0.0);
    loop {
        let mut left = Vec3::new(corner.x - body.position.x, 0.0, corner.z - body.position.z);
        while left.length() <= REACHED {
            let Some(next) = way.next() else {
                let missed = ((corner.y - body.position.y).abs() > END_HEIGHT).then_some(corner);
                return Walked { at: body.position, missed, seconds, body };
            };
            (corner, nearest, nearest_at) = (next, f32::MAX, seconds);
            left = Vec3::new(corner.x - body.position.x, 0.0, corner.z - body.position.z);
        }
        if left.length() < nearest - 0.1 {
            (nearest, nearest_at) = (left.length(), seconds);
        }
        if seconds - nearest_at > STUCK_AFTER || body.position.y < from.y - 500.0 {
            return Walked { at: body.position, missed: Some(corner), seconds, body };
        }
        // As the world session moves the figure (`play.rs`), its run held toward the corner.
        let target = left.clamp_length_max(RUN_SPEED * FRAME) / FRAME;
        if body.sliding {
            let (n, g) = (body.slope, body.ground);
            let rise = if g.y > 1e-3 { -(g.x * velocity.x + g.z * velocity.z) / g.y } else { 0.0 };
            let had = velocity + Vec3::Y * (rise + body.fall_speed);
            let mut sliding = slide.unwrap_or(had - n * had.dot(n));
            mover.slide(&mut body, &mut sliding, target, FRAME, world);
            velocity = Vec3::new(sliding.x, 0.0, sliding.z);
            slide = body.sliding.then_some(sliding);
        } else {
            slide = None;
            if body.grounded {
                velocity = slope_velocity(velocity, target, body.ground, FRAME, &Drive::ON_FOOT);
            } else {
                velocity = air_velocity(velocity, target, AIR_DRAG, FRAME);
                body.fall_speed -= AIR_DRAG * body.fall_speed * FRAME;
            }
            let before = body.position;
            mover.advance(&mut body, velocity * FRAME, FRAME, world);
            if !body.sliding {
                let moved = (body.position - before) / FRAME;
                velocity.x = velocity.x.clamp(-moved.x.abs(), moved.x.abs());
                velocity.z = velocity.z.clamp(-moved.z.abs(), moved.z.abs());
            }
        }
        seconds += FRAME;
        log::trace!(target: "nav", "at {:.3?} grounded {} sliding {} ground {:.2?} slope {:.2?} to {corner:.2?}", body.position, body.grounded, body.sliding, body.ground, body.slope);
    }
}

fn length(from: Vec3, way: &[Vec3]) -> f32 {
    way.iter().fold((0.0, from), |(sum, last), c| (sum + last.distance(*c), *c)).0
}

fn place(p: Vec3) -> String {
    format!("({:.1}, {:.1}, {:.1})", p.x, p.y, p.z)
}

/// Numbers in a fixed order, so that a run can be repeated.
struct Random(u64);

impl Random {
    fn next(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % below.max(1)
    }
}

/// The walkable floors within `radius` of `at`: each its part of the grid and its place.
fn floors(grid: &Grid, at: Vec3, radius: f32) -> Vec<(u32, Vec3)> {
    let mut all = Vec::new();
    for (tx, tz) in (0..grid.nav.w as i32).flat_map(|x| (0..grid.nav.h as i32).map(move |z| (x, z))) {
        let Some(tile) = grid.nav.tile(tx, tz) else { continue };
        let (x0, z0) = grid.nav.tile_corner(tx, tz);
        for cell in 0..CELLS * CELLS {
            let (x, z) = (x0 + mid(cell % CELLS), z0 + mid(cell / CELLS));
            if (x - at.x).hypot(z - at.z) > radius {
                continue;
            }
            for f in grid.nav.floors(&tile, cell).filter(|f| f.walkable() && f.region != NO_REGION) {
                all.push((grid.parts[(tile.first_region + f.region as u32) as usize], Vec3::new(x, f.top, z)));
            }
        }
    }
    all
}

pub fn run(fs: Arc<FileSystem>, args: &[String]) -> anyhow::Result<()> {
    let mut numbers = Vec::new();
    let (mut goals, mut random, mut save) = (Vec::new(), None, None);
    let mut looks = Vec::new();
    let mut it = args.iter();
    let place_of = |v: &[f32]| (v.len() == 3).then(|| Vec3::new(v[0], v[1], v[2]));
    while let Some(a) = it.next() {
        let mut some = |n: usize| it.by_ref().take(n).filter_map(|a| a.parse::<f32>().ok()).collect::<Vec<f32>>();
        match a.as_str() {
            "to" => goals.push(place_of(&some(3)).ok_or_else(|| anyhow::anyhow!(USAGE))?),
            "random" => match some(2)[..] {
                [n, r] => random = Some((n as usize, r)),
                _ => anyhow::bail!(USAGE),
            },
            "look" => looks.push(place_of(&some(3)).ok_or_else(|| anyhow::anyhow!(USAGE))?),
            "save" => save = it.next().cloned(),
            n => numbers.push(n.parse::<f32>().map_err(|_| anyhow::anyhow!(USAGE))?),
        }
    }
    let [world_id, x, y, z] = numbers[..] else { anyhow::bail!(USAGE) };
    let from = Vec3::new(x, y, z);
    let mut ground = Ground::new(fs, world_id as u32).ok_or_else(|| anyhow::anyhow!("no world {world_id}"))?;

    let mut places = goals.clone();
    places.push(from);
    if let Some((_, r)) = random {
        places.extend([from - Vec3::new(r, 0.0, r), from + Vec3::new(r, 0.0, r)]);
    }
    let (window, tiles) = window_round(&places, MARGIN);
    let start = Instant::now();
    ground.hold(&tiles);
    let read = start.elapsed();
    let start = Instant::now();
    let mut grids = Grids::new(&ground, window);
    let grid = grids.easy.clone();
    let r = &grid.report;
    println!(
        "read {} tile(s) in {:.2} s; baked {:.0} x {:.0} m in {:.2} s: {} structure parts ({} triangles), {} props ({}), {} regions, {} KiB",
        tiles.len(),
        read.as_secs_f32(),
        window[2] - window[0],
        window[3] - window[1],
        start.elapsed().as_secs_f32(),
        r.structures,
        r.triangles,
        r.props,
        r.prop_triangles,
        r.regions,
        r.bytes / 1024
    );
    if let Some(file) = save {
        std::fs::write(file, grid.nav.bytes())?;
    }
    let world = ground.triangles();
    let mut search = new_search();
    looks.iter().for_each(|at| look(&grid, &world, *at));

    for &to in &goals {
        println!("{} to {}: {:.1} m in a straight line", place(from), place(to), from.distance(to));
        let start = Instant::now();
        let way = grids.way(&ground, &mut search, from, to).map(|w| w.0);
        let took = start.elapsed().as_secs_f32() * 1000.0;
        match way {
            Ok(way) => {
                println!("  planned in {took:.1} ms: {:.1} m, {} corners: {}", length(from, &way), way.len(), way.iter().map(|c| place(*c)).collect::<Vec<_>>().join(" "));
                tell("the way", &walk(&world, from, &way));
            }
            Err(e) => println!("  no way ({took:.1} ms): {e}"),
        }
        tell("the straight line", &walk(&world, from, &[to]));
    }

    let Some((pairs, radius)) = random else { return Ok(()) };
    let all = floors(&grid, from, radius);
    // The largest part there is.
    let mut sizes = std::collections::BTreeMap::new();
    all.iter().for_each(|f| *sizes.entry(f.0).or_insert(0) += 1);
    let Some((&part, _)) = sizes.iter().max_by_key(|s| s.1) else { anyhow::bail!("no floor near the place") };
    let (ours, others): (Vec<_>, Vec<_>) = all.into_iter().partition(|f| f.0 == part);
    println!("within {radius} m: {:.0} m² of floor in the largest joined part, {:.0} m² in {} others", ours.len() as f32 * CELL * CELL, others.len() as f32 * CELL * CELL, sizes.len() - 1);
    let mut rng = Random(0x9E37_79B9_7F4A_7C15);
    let (mut arrived, mut straight, mut plans, mut long, mut time, mut flown) = (0, 0, 0.0, 0.0, 0.0, 0.0);
    let (mut slowest, mut none) = (0.0f32, 0);
    for _ in 0..pairs {
        let (a, b) = (ours[rng.next(ours.len())].1, ours[rng.next(ours.len())].1);
        let start = Instant::now();
        let way = grids.way(&ground, &mut search, a, b).map(|w| w.0);
        let took = start.elapsed().as_secs_f32() * 1000.0;
        plans += took;
        slowest = slowest.max(took);
        straight += usize::from(walk(&world, a, &[b]).missed.is_none());
        let way = match way {
            Ok(way) => way,
            Err(e) => {
                none += 1;
                println!("  {} to {}: {e}", place(a), place(b));
                continue;
            }
        };
        let w = walk(&world, a, &way);
        match w.missed {
            None => {
                arrived += 1;
                long += length(a, &way);
                flown += a.distance(b);
                time += w.seconds;
            }
            Some(corner) => println!("  stuck: {} to {}, at {} going to {}, {}", place(a), place(b), place(w.at), place(corner), w.footing()),
        }
    }
    println!(
        "{arrived} of {pairs} ways arrive ({none} not planned), {straight} of the straight lines; the ways that arrive are {:.2} times \
         the straight distance, walked in {:.2} times the time it takes; plans take {:.1} ms, {slowest:.1} at most",
        long / flown,
        time * RUN_SPEED / flown,
        plans / pairs as f32
    );
    // Floors the grid says cannot be reached: does the mover get onto them from the nearest floor it can?
    let (mut cut, mut reached) = (0, 0);
    for _ in 0..pairs.min(others.len()) {
        let to = others[rng.next(others.len())].1;
        let flat = |f: &Vec3| (f.x - to.x).hypot(f.z - to.z) + (f.y - to.y).abs();
        let Some(a) = ours.iter().map(|f| f.1).min_by(|a, b| flat(a).total_cmp(&flat(b))).filter(|a| flat(a) < 8.0) else { continue };
        cut += 1;
        if grid.way(&mut search, a, to) == Err(NoWay::CutOff) && walk(&world, a, &[to]).missed.is_none() {
            reached += 1;
            println!("  not joined, yet walked: {} to {}", place(a), place(to));
        }
    }
    println!("{reached} of {cut} floors near ours the grid does not join to them are walked to in a straight line");
    Ok(())
}

/// The floor nearest `at`'s height in each cell round it, how far it goes down and whether it is walkable, and the
/// triangles the mover stands against.
fn look(grid: &Grid, world: &impl TriangleSource, at: Vec3) {
    println!("round {} (x across, z down; `*` walkable, `!` next to what is not):", place(at));
    for dz in -4..=4 {
        let cell = |dx: i32| {
            let floors = grid.nav.column(at.x + dx as f32 * CELL, at.z + dz as f32 * CELL);
            let Some(f) = floors.iter().min_by(|a, b| (a.top - at.y).abs().total_cmp(&(b.top - at.y).abs())) else { return format!("{:>14}", "-") };
            let mark = match f.cls {
                0 => ' ',
                1 => '*',
                _ => '!',
            };
            format!("{:>9.2}-{:<3.1}{mark}", f.top, f.top - f.low)
        };
        println!("  {}", (-4..=4).map(cell).collect::<Vec<_>>().join(" "));
    }
    // The part of the grid it is in, over 60 m: `.` joined to the place, `o` walkable but not joined, `#` a floor nothing
    // walks on, nothing where no floor is within 4 m of its height.
    let part = |x: f32, z: f32, y: f32| {
        let (tile, cell) = grid.nav.cell_at(x, z)?;
        let f = grid.nav.floors(&tile, cell).min_by(|a, b| (a.top - y).abs().total_cmp(&(b.top - y).abs()))?;
        let joined = (f.region != NO_REGION).then(|| grid.parts[(tile.first_region + f.region as u32) as usize]);
        ((f.top - y).abs() < 4.0).then_some(joined)
    };
    let ours = part(at.x, at.z, at.y).flatten();
    for dz in -40..=40 {
        let mark = |dx: i32| match part(at.x + dx as f32 * CELL, at.z + dz as f32 * CELL, at.y) {
            _ if (dx, dz) == (0, 0) => 'X',
            None => ' ',
            Some(None) => '#',
            Some(p) if p == ours => '.',
            Some(_) => 'o',
        };
        println!("  {}", (-60..=60).map(mark).collect::<String>());
    }
    for f in grid.nav.column(at.x, at.z) {
        println!("  the column here: top {:.2} low {:.2} ceiling {:.2} class {}", f.top, f.low, f.ceil, f.cls);
    }
    let mut near = Vec::new();
    let reach = Vec3::new(0.7, 0.2, 0.7);
    world.triangles_in_box(at - reach, at + reach + Vec3::Y * crate::play::PLAYER_HEIGHT, &mut near);
    println!("  {} triangle(s) there:", near.len());
    for [a, b, c] in near.iter().take(24) {
        println!("    {} {} {} up {:.2}", place(*a), place(*b), place(*c), (*b - *a).cross(*c - *a).normalize_or_zero().y);
    }
}

fn tell(what: &str, w: &Walked) {
    match w.missed {
        None => println!("  {what}: arrives at {} after {:.1} s", place(w.at), w.seconds),
        Some(c) => println!("  {what}: stuck at {} after {:.1} s, going to {}, {}", place(w.at), w.seconds, place(c), w.footing()),
    }
}
