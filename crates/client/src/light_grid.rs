//! Which of a frame's lights ([`crate::lights`]) can reach which part of the picture, for `scene.wgsl` `model_lights`.
//!
//! The client draws each light by itself: a box around all it can reach, over its G-buffer, added to what is lit
//! (`FUN_1402605a0`, `spec/rules/model-lights.md` §3), with no limit to how many. Our scene is shaded as it is drawn, so
//! the view is cut into cells instead, tiles of the screen by slices of depth, and each cell lists the lights that may
//! reach into it. A pixel goes through its own cell's list and works out the same sum.

use glam::{Mat4, Vec3};

use crate::backdrop::CameraPose;
use crate::lights::{Extent, LightBlock, MAX_LIGHTS};

/// The cells: across, down and into the depth (`scene.wgsl` `GRID_CELLS` is their product).
pub const TILES: [usize; 3] = [16, 9, 24];
pub const CELLS: usize = TILES[0] * TILES[1] * TILES[2];
/// How many entries all the cells' lists have together, at most (`scene.wgsl` `GRID_ENTRIES`, two to an element).
pub const ENTRIES: usize = 32768;
/// How deep the first slice is. Each one after it is as much deeper than the one before as that was.
const FIRST_SLICE: f32 = 3.0;
/// A list's length has these many bits of its cell's word, its start the rest.
const LENGTH_BITS: u32 = 8;

/// vec4s of [`LightGrid::view`].
pub const VIEW_VEC4: usize = 4;

/// What the shader needs to find a pixel's lights.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightGrid {
    /// `scene.wgsl` `Lighting.grid`: the rows that take a point to its place on the screen, -1 to 1 once divided by the
    /// third's, which is its depth; then the first slice's depth, what the log2 of a depth over it is multiplied by, and how
    /// many lights there are.
    pub view: [[f32; 4]; VIEW_VEC4],
    /// For each cell where its list starts and how long it is. Empty without lights.
    pub cells: Vec<u32>,
    /// The lists, one after another: indices of lights.
    pub entries: Vec<u16>,
}

impl LightGrid {
    /// The lights of `lights` in the picture taken from `camera`, whose furthest point is `far` deep. Those past
    /// [`MAX_LIGHTS`] are left out, and so is what does not fit the lists, those of the first lights being kept.
    pub fn new(lights: &[LightBlock], camera: &CameraPose, aspect: f32, far: f32) -> LightGrid {
        let count = lights.len().min(MAX_LIGHTS);
        let view = camera.view();
        let cut = Cut::new(camera, aspect, far);
        let mut grid = LightGrid { view: cut.rows(view, count), cells: Vec::new(), entries: Vec::new() };
        if count == 0 {
            return grid;
        }
        let mut reached: Vec<(u16, u16)> = Vec::new();
        for (i, light) in lights[..count].iter().enumerate() {
            let Some(extent) = light.extent() else { continue };
            cut.cells(&extent, view, camera, |cell| reached.push((cell as u16, i as u16)));
            if reached.len() >= ENTRIES {
                log::debug!("lights: the cells' lists are full at light {i} of {count}");
                reached.truncate(ENTRIES);
                break;
            }
        }
        let mut lengths = vec![0u32; CELLS];
        // One light of a full list has to go.
        reached.retain(|&(cell, _)| {
            let length = &mut lengths[usize::from(cell)];
            let fits = *length < (1 << LENGTH_BITS) - 1;
            *length += u32::from(fits);
            fits
        });
        let mut start = 0;
        grid.cells = lengths
            .iter()
            .map(|&length| {
                let word = start << LENGTH_BITS | length;
                start += length;
                word
            })
            .collect();
        let mut next: Vec<u32> = grid.cells.iter().map(|word| word >> LENGTH_BITS).collect();
        grid.entries = vec![0; reached.len()];
        for (cell, light) in reached {
            let at = &mut next[usize::from(cell)];
            grid.entries[*at as usize] = light;
            *at += 1;
        }
        grid
    }

    /// The most lights a cell lists, and how many there are in all the lists.
    pub fn load(&self) -> (u32, usize) {
        let longest = self.cells.iter().map(|word| word & ((1 << LENGTH_BITS) - 1)).max().unwrap_or(0);
        (longest, self.entries.len())
    }
}

/// How the view is cut into cells.
struct Cut {
    /// Half of what is seen at a depth of 1, across and up.
    half: [f32; 2],
    /// The depths between the slices, one more than them.
    depths: [f32; TILES[2] + 1],
    /// What the log2 of a depth over the first slice's is multiplied by for its slice, less 1.
    per_octave: f32,
}

impl Cut {
    fn new(camera: &CameraPose, aspect: f32, far: f32) -> Cut {
        let up = (camera.fov_for_aspect(aspect) * 0.5).tan();
        let per_octave = (TILES[2] - 1) as f32 / (far.max(2.0 * FIRST_SLICE) / FIRST_SLICE).log2();
        let depth = |i: usize| if i == 0 { 0.0 } else { FIRST_SLICE * ((i - 1) as f32 / per_octave).exp2() };
        Cut { half: [up * aspect, up], depths: std::array::from_fn(depth), per_octave }
    }

    fn rows(&self, view: Mat4, count: usize) -> [[f32; 4]; VIEW_VEC4] {
        [
            (view.row(0) / self.half[0]).to_array(),
            (view.row(1) / self.half[1]).to_array(),
            (-view.row(2)).to_array(),
            [FIRST_SLICE, self.per_octave, count as f32, 0.0],
        ]
    }

    fn slice(&self, depth: f32) -> usize {
        let slice = if depth < FIRST_SLICE { 0.0 } else { 1.0 + (depth / FIRST_SLICE).log2() * self.per_octave };
        (slice as usize).min(TILES[2] - 1)
    }

    /// Call `f` with each cell `extent` may reach into.
    fn cells(&self, extent: &Extent, view: Mat4, camera: &CameraPose, mut f: impl FnMut(usize)) {
        let (world, radius) = extent.bounds();
        let centre = view.transform_point3(world);
        let depth = -centre.z;
        if depth + radius <= 0.0 {
            return;
        }
        let (right, up) = (Vec3::new(view.x_axis.x, view.y_axis.x, view.z_axis.x), Vec3::new(view.x_axis.y, view.y_axis.y, view.z_axis.y));
        let back = Vec3::new(view.x_axis.z, view.y_axis.z, view.z_axis.z);
        for slice in self.slice(depth - radius)..=self.slice(depth + radius) {
            let [near, end] = [self.depths[slice], self.depths[slice + 1]];
            // The last goes on for as long as there is anything.
            let end = if slice + 1 == TILES[2] { end.max(depth + radius) } else { end };
            // The columns and rows of the slice that the sphere's sides are in, wherever in the slice they are.
            let tiles = |axis: usize| {
                let (low, high) = (centre[axis] - radius, centre[axis] + radius);
                let half = self.half[axis];
                let least = low / (half * if low < 0.0 { near.max(depth - radius).max(1e-3) } else { end });
                let most = high / (half * if high > 0.0 { near.max(depth - radius).max(1e-3) } else { end });
                let count = TILES[axis] as f32;
                let tile = |ndc: f32| ((ndc * 0.5 + 0.5) * count).floor();
                (tile(least).max(0.0) as usize, tile(most).min(count - 1.0))
            };
            let ((x0, x1), (y0, y1)) = (tiles(0), tiles(1));
            if x1 < 0.0 || y1 < 0.0 {
                continue;
            }
            for y in y0..=y1 as usize {
                for x in x0..=x1 as usize {
                    // The cell's box in the view, and the sphere around that.
                    let side = |axis: usize, tile: usize| {
                        let edge = |i: usize| (2.0 * i as f32 / TILES[axis] as f32 - 1.0) * self.half[axis];
                        let (a, b) = (edge(tile), edge(tile + 1));
                        ((a * near).min(a * end), (b * near).max(b * end))
                    };
                    let ((left, rightmost), (bottom, top)) = (side(0, x), side(1, y));
                    let low = Vec3::new(left, bottom, -end);
                    let high = Vec3::new(rightmost, top, -near);
                    if centre.clamp(low, high).distance_squared(centre) > radius * radius {
                        continue;
                    }
                    let (middle, around) = ((low + high) * 0.5, (high - low).length() * 0.5);
                    let place = camera.eye + right * middle.x + up * middle.y + back * middle.z;
                    if extent.touches(place, around) {
                        f((slice * TILES[1] + y) * TILES[0] + x);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec4;

    fn camera() -> CameraPose {
        CameraPose { eye: Vec3::new(5.0, 2.0, -3.0), forward: Vec3::new(0.6, 0.0, 0.8), up: Vec3::Y, fov_y: 1.0 }
    }

    /// The cell `scene.wgsl` `light_cell` finds for `p`.
    fn cell_of(grid: &LightGrid, p: Vec3) -> usize {
        let [x, y, depth] = [0, 1, 2].map(|i| Vec4::from_array(grid.view[i]).dot(p.extend(1.0)));
        let [first, per_octave, ..] = grid.view[3];
        let tile = |v: f32, count: usize| (((v / depth) * 0.5 + 0.5) * count as f32).clamp(0.0, count as f32 - 1.0) as usize;
        let slice = if depth < first { 0.0 } else { 1.0 + (depth / first).log2() * per_octave };
        ((slice as usize).min(TILES[2] - 1) * TILES[1] + tile(y, TILES[1])) * TILES[0] + tile(x, TILES[0])
    }

    fn listed(grid: &LightGrid, cell: usize) -> &[u16] {
        let word = grid.cells[cell];
        &grid.entries[(word >> LENGTH_BITS) as usize..][..(word & 0xFF) as usize]
    }

    fn point(at: Vec3, far: f32) -> LightBlock {
        LightBlock {
            position: at.extend(1.0),
            direction: Vec4::new(0.0, -1.0, 0.0, 1.0),
            x: Vec4::X,
            y: Vec4::Y,
            z: Vec4::Z,
            ambient: Vec4::ZERO,
            colour: Vec4::ONE,
            edge: Vec4::ZERO,
            reach: Vec4::new(0.0, 1.0, -1.0 / far, 1.0),
        }
    }

    fn cone(at: Vec3, far: f32, outer: f32) -> LightBlock {
        let mut l = point(at, far);
        l.x.w = 1.0;
        l.edge = Vec4::new(1.0 / (1.0 - outer.cos()), -outer.cos() / (1.0 - outer.cos()), 0.0, 0.0);
        l
    }

    #[test]
    fn a_pixels_cell_lists_every_light_that_reaches_it() {
        let at = |i: usize| {
            let t = i as f32;
            Vec3::new((t * 7.3) % 60.0 - 20.0, (t * 3.1) % 12.0, (t * 11.7) % 90.0 - 20.0)
        };
        let lights: Vec<LightBlock> = (0..120)
            .map(|i| if i % 3 == 0 { cone(at(i), 14.0, 0.5) } else { point(at(i), 1.0 + (i % 9) as f32) })
            .collect();
        let camera = camera();
        let (aspect, far) = (16.0 / 9.0, 200.0);
        let grid = LightGrid::new(&lights, &camera, aspect, far);
        let half = (camera.fov_for_aspect(aspect) * 0.5).tan();
        let right = camera.forward.cross(camera.up);
        let (mut seen, mut lists) = (0, 0);
        for i in 0..20_000 {
            let t = i as f32;
            let (x, y) = ((t * 0.7548) % 1.0 * 2.0 - 1.0, (t * 0.5698) % 1.0 * 2.0 - 1.0);
            let depth = 0.2 + ((t * 0.3819) % 1.0).powi(2) * 150.0;
            let p = camera.eye + (camera.forward + right * x * half * aspect + camera.up * y * half) * depth;
            let list = listed(&grid, cell_of(&grid, p));
            lists += list.len();
            for (n, l) in lights.iter().enumerate() {
                let d = p - l.position.truncate();
                let reached = d.length() < -1.0 / l.reach.z
                    && (l.x.w == 0.0 || d.normalize().dot(l.direction.truncate()) > 0.5f32.cos());
                if reached {
                    seen += 1;
                    assert!(list.contains(&(n as u16)), "light {n} at {p}, depth {depth}");
                }
            }
        }
        // The lists are of some use: they hold a small part of the lights, and not many too many.
        assert!(seen > 1000 && lists < 20_000 * 12 && lists < seen * 8, "{seen} of {lists}");
    }

    #[test]
    fn a_light_out_of_view_is_in_no_list() {
        let camera = camera();
        let behind = point(camera.eye - camera.forward * 20.0, 10.0);
        let grid = LightGrid::new(&[behind], &camera, 1.5, 100.0);
        assert_eq!((grid.load(), grid.view[3][2]), ((0, 0), 1.0));
        // Around the eye it is in the first slices.
        let grid = LightGrid::new(&[point(camera.eye, 1.0)], &camera, 1.5, 100.0);
        assert_eq!(grid.load(), (1, TILES[0] * TILES[1]));
    }

    #[test]
    fn without_lights_there_are_no_lists() {
        let grid = LightGrid::new(&[], &camera(), 1.5, 100.0);
        assert!(grid.cells.is_empty() && grid.entries.is_empty());
    }

    #[test]
    fn no_more_is_listed_than_there_is_room_for() {
        let camera = camera();
        let lights = vec![point(camera.eye + camera.forward * 10.0, 500.0); 600];
        let grid = LightGrid::new(&lights, &camera, 1.5, 100.0);
        let (longest, entries) = grid.load();
        assert!(entries <= ENTRIES && longest <= 255);
        assert_eq!(grid.view[3][2], MAX_LIGHTS as f32);
        assert!(grid.entries.iter().all(|&l| usize::from(l) < MAX_LIGHTS));
    }
}
