//! The headless client's path planning: a thread that keeps the walkable grid round the player ([`crate::nav_ground`])
//! and plans the ways asked of it, so that reading the ground, baking the grid and searching it never hold up the
//! session.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::Instant;

use glam::Vec3;
use openstar_vfs::FileSystem;

use crate::nav_ground::{new_search, window_round, Grid, Grids, Ground, MARGIN};

/// The grid is made anew once the player is nearer than this to the end of it (m).
const KEEP: f32 = 64.0;

enum Job {
    /// The player is here: have the grid round it.
    Around(u32, Vec3),
    Way { id: u32, world: u32, from: Vec3, to: Vec3 },
}

/// A way as planned.
pub struct Way {
    pub corners: Vec<Vec3>,
    /// The grid it lies on, for the floor's height along it.
    pub grid: Arc<Grid>,
}

/// A walk to within some metres of a place stops there if no more than this many further are left of its way (m).
const WAY_ROUND: f32 = 3.0;

impl Way {
    /// Go `reach` metres on from `at`, on the grid's floors, to the corners from `next` on, until within `within` metres
    /// of `goal`. Whether the walk is over.
    pub fn step(&self, at: &mut Vec3, next: &mut usize, goal: Vec3, within: f32, reach: f32) -> bool {
        let mut left = reach;
        while let Some(&corner) = self.corners.get(*next) {
            // Near enough, and not over a wall or a floor above: what is left of the way is short too.
            let after: f32 = self.corners[*next..].windows(2).map(|w| w[0].distance(w[1])).sum();
            if at.distance(goal) <= within && at.distance(corner) + after <= within + WAY_ROUND {
                return true;
            }
            let ahead = Vec3::new(corner.x - at.x, 0.0, corner.z - at.z);
            let far = ahead.length();
            let go = left.min(far).min(0.25);
            if far > 1e-3 {
                *at += ahead * (go / far);
                // The grid's floor there; between two corners where it has none near, the line's.
                at.y = self.grid.floor(*at).unwrap_or(at.y + (corner.y - at.y) * (go / far));
            }
            left -= go;
            if go >= far {
                at.y = corner.y;
                *next += 1;
            } else if left <= 0.0 {
                return false;
            }
        }
        true
    }
}

pub enum Told {
    /// Something worth a line: what a grid took to make.
    Line(String),
    /// The answer to the asking with that id: the way, or why there is none.
    Way(u32, Result<Way, String>),
}

pub struct Planner {
    jobs: Sender<Job>,
    pub told: Receiver<Told>,
    /// Where the grid was last asked for.
    around: Option<(u32, Vec3)>,
    asked: u32,
}

impl Planner {
    pub fn new(fs: Arc<FileSystem>) -> Planner {
        let (jobs, taken) = mpsc::channel();
        let (tell, told) = mpsc::channel();
        std::thread::Builder::new().name("nav".into()).spawn(move || work(fs, taken, tell)).expect("spawn nav thread");
        Planner { jobs, told, around: None, asked: 0 }
    }

    /// The player is at `at`: the grid follows it, so that it is there when a way is asked for.
    pub fn follow(&mut self, world: u32, at: Vec3) {
        // As long as it is well within what was made round the last such place there is nothing to do.
        let near = |(w, p): (u32, Vec3)| w == world && (p.x - at.x).abs().max((p.z - at.z).abs()) < MARGIN - KEEP;
        if !self.around.is_some_and(near) {
            self.around = Some((world, at));
            let _ = self.jobs.send(Job::Around(world, at));
        }
    }

    /// Ask for the way from `from` to `to`; the answer comes in [`Planner::told`] with the id returned.
    pub fn ask(&mut self, world: u32, from: Vec3, to: Vec3) -> u32 {
        self.asked += 1;
        let _ = self.jobs.send(Job::Way { id: self.asked, world, from, to });
        self.asked
    }
}

fn work(fs: Arc<FileSystem>, jobs: Receiver<Job>, tell: Sender<Told>) {
    let mut search = new_search();
    // The world read, `None` in it when there is no such world, and its grids.
    let mut ground: Option<(u32, Option<Ground>)> = None;
    let mut grids: Option<Grids> = None;
    while let Ok(job) = jobs.recv() {
        let (world, places) = match &job {
            Job::Around(world, at) => (*world, vec![*at]),
            Job::Way { world, from, to, .. } => (*world, vec![*from, *to]),
        };
        if ground.as_ref().map(|g| g.0) != Some(world) {
            ground = Some((world, Ground::new(fs.clone(), world)));
            grids = None;
        }
        let covered = grids.as_ref().is_some_and(|g| places.iter().all(|p| g.easy.covers(*p, KEEP)));
        let Some(ground) = ground.as_mut().and_then(|g| g.1.as_mut()) else {
            if let Job::Way { id, .. } = job {
                let _ = tell.send(Told::Way(id, Err(format!("no map for world {world}"))));
            }
            continue;
        };
        if !covered {
            let (window, tiles) = window_round(&places, MARGIN);
            let start = Instant::now();
            ground.hold(&tiles);
            let read = start.elapsed().as_secs_f32();
            let made = Grids::new(ground, window);
            let line = format!(
                "walkable grid: {:.0} x {:.0} m of world {world}, {} tile(s) read in {read:.1} s, baked in {:.1} s, {} KiB",
                window[2] - window[0],
                window[3] - window[1],
                tiles.len(),
                made.easy.report.seconds,
                made.easy.report.bytes / 1024
            );
            grids = Some(made);
            if tell.send(Told::Line(line)).is_err() {
                return;
            }
        }
        let Job::Way { id, from, to, .. } = job else { continue };
        let Some(grids) = &mut grids else { continue };
        let way = grids.way(ground, &mut search, from, to).map(|(corners, grid)| Way { corners, grid }).map_err(|e| e.to_string());
        if tell.send(Told::Way(id, way)).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walker_follows_the_way_and_stops_near_enough() {
        let grid = Arc::new(crate::nav_ground::tests::walled());
        let (from, goal) = (Vec3::new(30.0, 10.0, 50.0), Vec3::new(50.0, 10.0, 50.0));
        let way = Way { corners: grid.way(&mut new_search(), from, goal).unwrap(), grid };
        for within in [0.0, 3.0] {
            let (mut at, mut next, mut steps) = (from, 0, 0);
            while !way.step(&mut at, &mut next, goal, within, 0.9) {
                steps += 1;
                assert!(steps < 200 && (at.y - 10.0).abs() < 0.2, "{at}");
                // Not through the wall, not even when it is nearer than `within` across it.
                assert!((at.x - 40.2).abs() > 0.2 || at.z < 10.0, "{at}");
            }
            let near = at.distance(goal);
            assert!(near <= within.max(1.0) && near > within - 0.3, "{near} m off, within {within}");
        }
    }
}
