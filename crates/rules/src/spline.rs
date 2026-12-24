//! The paths of `Spline2.tbl` and `Spline2Node.tbl` that cameras and units move along (`spec/rules/cinematics.md` §5),
//! as the client's spline object plays them (vtable `0x140b784d0`, made by `FUN_140633380` and `FUN_1407a2bb0`).

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error};

type Vec3 = [f32; 3];
type Quat = [f32; 4];

/// A `Spline2Node.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Node {
    /// `position0..2`.
    pub position: Vec3,
    /// `facing0..3`, a quaternion (x, y, z, w).
    pub facing: Quat,
    /// `frameTime`: when the node is reached, in seconds, not counting the delays of the nodes before it.
    pub time: f32,
    /// `delay`: how long is spent at the node, in seconds.
    pub delay: f32,
    /// `fovy`, radians; 0 for a path that says nothing of a camera.
    pub fov_y: f32,
}

/// Where a path is at some moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub position: Vec3,
    /// The nodes' own, turned round where the path is played backwards.
    pub facing: Quat,
    pub fov_y: f32,
    /// The way it goes there, not normalised, and turned round with the facing.
    pub tangent: Vec3,
}

/// How far into a segment each of this many equal steps of its parameter is, for a curve to be gone along evenly.
const STEPS: usize = 32;

/// The part of a path between two nodes.
#[derive(Debug, Clone, PartialEq)]
struct Segment {
    /// The tangents it leaves its first node and reaches its second with.
    tangents: [Vec3; 2],
    /// The length up to each step, the last being all of it.
    lengths: [f32; STEPS + 1],
    /// When it begins and ends, as parts of the whole path's time.
    span: [f32; 2],
}

/// One path.
#[derive(Debug, Clone, PartialEq)]
pub struct Spline {
    nodes: Vec<Node>,
    /// `splineType` other than 0: curved. 0 goes straight from node to node.
    curved: bool,
    segments: Vec<Segment>,
    /// Seconds from its first node to its last, at the times the nodes give.
    pub duration: f32,
    pub length: f32,
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: Vec3, by: f32) -> Vec3 {
    a.map(|v| v * by)
}

fn squared(a: Vec3) -> f32 {
    a.iter().map(|v| v * v).sum()
}

impl Spline {
    /// `FUN_1407a4700`: the first and the last node only shape the ends, and a path needs four. `None` with fewer.
    pub fn new(spline_type: u32, nodes: Vec<Node>) -> Option<Spline> {
        let curved = spline_type != 0;
        let last = nodes.len().checked_sub(2).filter(|&last| last >= 2)?;
        // The tangent into and out of each node.
        let tangents = |i: usize| {
            let (before, after) = (sub(nodes[i].position, nodes[i - 1].position), sub(nodes[i + 1].position, nodes[i].position));
            let (b, a) = (squared(before), squared(after));
            if !curved || b <= 1e-4 || a <= 1e-4 {
                return (before, after);
            }
            // The way there is the two sides', each weighed by the other's square, as long as the side it is for.
            let way = add(scale(after, b), scale(before, a));
            let unit = scale(way, 1.0 / squared(way).sqrt().max(f32::MIN_POSITIVE));
            (scale(unit, b.sqrt()), scale(unit, a.sqrt()))
        };
        let delays: Vec<f32> = nodes[1..=last].iter().scan(0.0, |sum, n| Some(std::mem::replace(sum, *sum + n.delay))).collect();
        let duration = nodes[last].time + delays[last - 1] + nodes[last].delay;
        let part = |seconds: f32| if duration > 1e-5 { (seconds / duration).clamp(0.0, 1.0) } else { 0.0 };
        let mut segments = Vec::with_capacity(last - 1);
        for i in 1..last {
            let mut segment = Segment {
                tangents: [tangents(i).1, tangents(i + 1).0],
                lengths: [0.0; STEPS + 1],
                span: [part(nodes[i].time + delays[i - 1] + nodes[i].delay), part(nodes[i + 1].time + delays[i])],
            };
            let mut at = nodes[i].position;
            for step in 1..=STEPS {
                let next = point(&nodes, curved, i, &segment, step as f32 / STEPS as f32);
                segment.lengths[step] = segment.lengths[step - 1] + squared(sub(next, at)).sqrt();
                at = next;
            }
            segments.push(segment);
        }
        let length = segments.iter().map(|s| s.lengths[STEPS]).sum();
        Some(Spline { nodes, curved, segments, duration, length })
    }

    /// How much of the path is gone along in a second at its own speed (`FUN_1407a2ed0`), and how many metres that is on
    /// average (`FUN_1407a2f70`).
    pub fn rate(&self) -> f32 {
        if self.duration > 1e-5 { 1.0 / self.duration } else { 0.0 }
    }

    pub fn speed(&self) -> f32 {
        self.length * self.rate()
    }

    /// Where it is after going along `progress` paths' worth of it in `mode` (`FUN_1407a37c0`).
    pub fn at(&self, progress: f32, mode: u32) -> Sample {
        let (progress, forward) = progress_in(mode, progress);
        let i = self.segments.iter().rposition(|s| s.span[0] <= progress).unwrap_or(0);
        let segment = &self.segments[i];
        let [from, to] = segment.span;
        let part = if to > from { ((progress - from) / (to - from)).clamp(0.0, 1.0) } else { 1.0 };
        let t = segment.along(part);
        let (a, b) = (&self.nodes[i + 1], &self.nodes[i + 2]);
        let turn = |facing: Quat| match (forward, facing) {
            (true, q) => q,
            // Half a turn about its own y.
            (false, [x, y, z, w]) => [-z, w, x, -y],
        };
        let tangent = if self.curved {
            let [out, into] = segment.tangents;
            let (p, q) = (a.position, b.position);
            let mix = |k: usize| {
                (6.0 * t * t - 6.0 * t) * p[k] + (3.0 * t * t - 4.0 * t + 1.0) * out[k]
                    + (6.0 * t - 6.0 * t * t) * q[k] + (3.0 * t * t - 2.0 * t) * into[k]
            };
            [mix(0), mix(1), mix(2)]
        } else {
            sub(b.position, a.position)
        };
        let fov_y = if self.curved {
            let [p0, p1, p2, p3] = [i, i + 1, i + 2, i + 3].map(|n| self.nodes[n].fov_y);
            let (t2, t3) = (t * t, t * t * t);
            0.5 * ((2.0 * t2 - t - t3) * p0 + (3.0 * t3 - 5.0 * t2 + 2.0) * p1 + (4.0 * t2 - 3.0 * t3 + t) * p2 + (t3 - t2) * p3)
        } else {
            a.fov_y + (b.fov_y - a.fov_y) * t
        };
        Sample {
            position: point(&self.nodes, self.curved, i + 1, segment, t),
            facing: turn(slerp(a.facing, b.facing, t)),
            fov_y,
            tangent: if forward { tangent } else { scale(tangent, -1.0) },
        }
    }
}

impl Segment {
    /// The curve's parameter that far along its length.
    fn along(&self, part: f32) -> f32 {
        let whole = self.lengths[STEPS];
        if whole < 1e-4 {
            return part;
        }
        let wanted = part * whole;
        let step = self.lengths.partition_point(|&l| l < wanted).clamp(1, STEPS);
        let (from, to) = (self.lengths[step - 1], self.lengths[step]);
        let within = if to > from { (wanted - from) / (to - from) } else { 0.0 };
        (step as f32 - 1.0 + within) / STEPS as f32
    }
}

/// The point at `t` between node `i` and the next (`FUN_1407a5460`).
fn point(nodes: &[Node], curved: bool, i: usize, segment: &Segment, t: f32) -> Vec3 {
    let (p, q) = (nodes[i].position, nodes[i + 1].position);
    if !curved {
        return add(p, scale(sub(q, p), t));
    }
    let [out, into] = segment.tangents;
    let (t2, t3) = (t * t, t * t * t);
    let mix = |k: usize| {
        (2.0 * t3 - 3.0 * t2 + 1.0) * p[k] + (t3 - 2.0 * t2 + t) * out[k] + (3.0 * t2 - 2.0 * t3) * q[k] + (t3 - t2) * into[k]
    };
    [mix(0), mix(1), mix(2)]
}

/// `FUN_1401b1ee0`.
pub fn slerp(a: Quat, b: Quat, t: f32) -> Quat {
    let dot: f32 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
    let (b, dot) = if dot < 0.0 { (b.map(|v| -v), -dot) } else { (b, dot) };
    let (wa, wb) = if dot > 0.9995 {
        (1.0 - t, t)
    } else {
        let angle = dot.acos();
        (((1.0 - t) * angle).sin() / angle.sin(), (t * angle).sin() / angle.sin())
    };
    let mixed: Quat = std::array::from_fn(|k| wa * a[k] + wb * b[k]);
    let size = mixed.iter().map(|v| v * v).sum::<f32>().sqrt().max(f32::MIN_POSITIVE);
    mixed.map(|v| v / size)
}

/// Where on the path `progress` is in a mode, 0 to 1, and whether what is on it faces the way the nodes say
/// (`FUN_1407a3400`, and its sign in `FUN_1407a37c0`).
///
/// **PROVISIONAL**: mode 8 is taken for mode 1; the client also has it wait at the ends as long as their nodes' delays.
fn progress_in(mode: u32, progress: f32) -> (f32, bool) {
    // There and back: 0 to 2, the second half on the way back.
    let bounce = |p: f32| {
        let p = p.rem_euclid(2.0);
        if p > 1.0 { (2.0 - p, false) } else { (p, true) }
    };
    match mode {
        1 | 8 => bounce(progress),
        2 => (looped(progress), true),
        3 => (1.0 - progress.clamp(0.0, 1.0), false),
        4 => bounce(1.0 - progress),
        5 => (looped(1.0 - progress), false),
        6 => (bounce(progress).0, true),
        7 => (bounce(1.0 - progress).0, false),
        9 => (progress.clamp(0.0, 1.0), false),
        10 => (1.0 - progress.clamp(0.0, 1.0), true),
        _ => (progress.clamp(0.0, 1.0), true),
    }
}

/// Over and over: the very end is still the end.
fn looped(progress: f32) -> f32 {
    if (0.0..=1.0).contains(&progress) { progress } else { progress.rem_euclid(1.0) }
}

/// Every path, read once and put together as they are asked for.
pub struct Splines {
    types: HashMap<u32, u32>,
    nodes: HashMap<u32, Vec<(u32, Node)>>,
}

impl Splines {
    /// From `Spline2.tbl` and `Spline2Node.tbl`. A path's nodes go by their `ordinal`.
    pub fn from_tbls(splines: &Tbl, nodes: &Tbl) -> Result<Splines, Error> {
        let (id, kind) = (column(splines, "ID")?, column(splines, "splineType")?);
        let types = (0..splines.row_count).map(|r| (splines.u32(r, id), splines.u32(r, kind))).collect();
        let (spline, ordinal) = (column(nodes, "splineId")?, column(nodes, "ordinal")?);
        let position = [column(nodes, "position0")?, column(nodes, "position1")?, column(nodes, "position2")?];
        let facing = [column(nodes, "facing0")?, column(nodes, "facing1")?, column(nodes, "facing2")?, column(nodes, "facing3")?];
        let (time, delay, fov) = (column(nodes, "frameTime")?, column(nodes, "delay")?, column(nodes, "fovy")?);
        let mut by_spline: HashMap<u32, Vec<(u32, Node)>> = HashMap::new();
        for r in 0..nodes.row_count {
            let node = Node {
                position: position.map(|c| nodes.f32(r, c)),
                facing: facing.map(|c| nodes.f32(r, c)),
                time: nodes.f32(r, time),
                delay: nodes.f32(r, delay),
                fov_y: nodes.f32(r, fov),
            };
            by_spline.entry(nodes.u32(r, spline)).or_default().push((nodes.u32(r, ordinal), node));
        }
        Ok(Splines { types, nodes: by_spline })
    }

    pub fn get(&self, id: u32) -> Option<Spline> {
        let kind = *self.types.get(&id)?;
        let mut nodes = self.nodes.get(&id)?.clone();
        nodes.sort_by_key(|n| n.0);
        Spline::new(kind, nodes.into_iter().map(|n| n.1).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(x: f32, time: f32) -> Node {
        Node { position: [x, 0.0, 0.0], facing: [0.0, 0.0, 0.0, 1.0], time, delay: 0.0, fov_y: 1.0 }
    }

    /// The ends only shape it: it goes from the second node to the last but one.
    fn line(kind: u32) -> Spline {
        Spline::new(kind, vec![node(-1.0, 0.0), node(0.0, 0.0), node(4.0, 1.0), node(6.0, 4.0), node(7.0, 0.0)]).unwrap()
    }

    #[test]
    fn nodes_are_reached_at_their_times() {
        for kind in [0, 1] {
            let s = line(kind);
            assert_eq!(s.duration, 4.0);
            assert!((s.length - 6.0).abs() < 0.01, "{}", s.length);
            assert!((s.speed() - 1.5).abs() < 0.01);
            let x = |seconds: f32| s.at(seconds * s.rate(), 0).position[0];
            assert!(x(0.0).abs() < 1e-5 && (x(1.0) - 4.0).abs() < 1e-3 && (x(4.0) - 6.0).abs() < 1e-3);
            assert!((x(9.0) - 6.0).abs() < 1e-3, "it stays at the end");
            // Evenly between two nodes, however the curve is shaped.
            assert!((x(0.5) - 2.0).abs() < 0.02 && (x(2.5) - 5.0).abs() < 0.02);
            assert!((s.at(0.3, 0).fov_y - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn a_delay_holds_it_at_its_node() {
        let mut nodes = vec![node(-1.0, 0.0), node(0.0, 0.0), node(4.0, 1.0), node(6.0, 2.0), node(7.0, 0.0)];
        nodes[2].delay = 3.0;
        let s = Spline::new(0, nodes).unwrap();
        assert_eq!(s.duration, 5.0);
        let x = |seconds: f32| s.at(seconds * s.rate(), 0).position[0];
        assert!((x(1.0) - 4.0).abs() < 1e-4 && (x(3.9) - 4.0).abs() < 1e-4);
        assert!((x(4.5) - 5.0).abs() < 1e-3);
    }

    #[test]
    fn modes_turn_and_repeat() {
        assert_eq!(progress_in(0, 1.5), (1.0, true));
        assert_eq!(progress_in(1, 1.5), (0.5, false));
        assert_eq!(progress_in(2, 1.25), (0.25, true));
        assert_eq!(progress_in(3, 0.25), (0.75, false));
        assert_eq!(progress_in(6, 1.5), (0.5, true));
        assert_eq!(progress_in(10, 0.25), (0.75, true));
        // Turned round, what looked along -z looks along +z.
        let s = line(0);
        assert_eq!(s.at(0.0, 3).facing, [0.0, 1.0, 0.0, 0.0]);
        assert!(s.at(0.0, 3).tangent[0] < 0.0);
    }

    #[test]
    fn a_path_needs_two_nodes_between_its_ends() {
        assert!(Spline::new(1, vec![node(0.0, 0.0); 3]).is_none());
        assert!(Spline::new(1, vec![node(0.0, 0.0); 4]).is_some());
    }
}
