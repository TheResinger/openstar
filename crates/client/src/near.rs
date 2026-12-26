//! Which of the props its tiles place the world has (`docs/WORLD_LOADING.md`, "Tile streaming").
//!
//! The client reads a map by cells of 32 m: a cell is there while the point looked at is within `lod.viewDistance` of it on
//! the ground, and every cell names what stands in it. A prop or building is made with the first cell that names it, its
//! model read then, and goes with the last (`FUN_14037f4a0`). We read whole tiles of 256 cells, so this says which of
//! what they place is near enough.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use openstar_vfs::area::{tile_origin, Area, CELL_SIZE};

use crate::world::TileId;

/// How far the point moves before it is looked again. The cells asked for reach as much further.
const STEP: f32 = 8.0;
/// A cell goes once it is this much further off than it came at: a cell's width, as the client keeps one row more.
const KEPT: f32 = CELL_SIZE;

#[derive(Default)]
pub struct Near {
    /// Where it was looked last: the point, the distance and how many tiles there were.
    looked: Option<([f32; 2], f32, usize)>,
    cells: HashSet<(TileId, u8, u8)>,
    /// The ids of what is near, by which the scene tells what is in use.
    ids: Arc<HashSet<u32>>,
}

impl Near {
    pub fn ids(&self) -> &Arc<HashSet<u32>> {
        &self.ids
    }

    /// Look which cells of the loaded `areas` are within `distance` of `(x, z)`. Returns what came near since the last
    /// time, `None` when nothing has changed.
    pub fn look(&mut self, areas: &HashMap<TileId, Arc<Area>>, [x, z]: [f32; 2], distance: f32) -> Option<HashSet<u32>> {
        let here = |&(at, of, tiles): &([f32; 2], f32, usize)| {
            (at[0] - x).hypot(at[1] - z) < STEP && of == distance && tiles == areas.len()
        };
        if self.looked.as_ref().is_some_and(here) {
            return None;
        }
        self.looked = Some(([x, z], distance, areas.len()));
        let mut cells = HashSet::new();
        let mut ids = HashSet::new();
        for (&tile, area) in areas {
            for cell in &area.cells {
                let key = (tile, cell.x, cell.z);
                let reach = distance + STEP + if self.cells.contains(&key) { KEPT } else { 0.0 };
                if cell_distance(tile, cell.x, cell.z, x, z) <= reach {
                    cells.insert(key);
                    ids.extend(&cell.props);
                }
            }
        }
        self.cells = cells;
        if ids == *self.ids {
            return None;
        }
        let came = ids.difference(&self.ids).copied().collect();
        self.ids = Arc::new(ids);
        Some(came)
    }

    /// Have the next [`look`](Self::look) look whatever moved: a tile went and another came.
    pub fn tiles_changed(&mut self) {
        self.looked = None;
    }
}

/// How far cell `(cx, cz)` of `tile` is from a point on the ground, 0 inside it (`FUN_140368740`).
fn cell_distance(tile: TileId, cx: u8, cz: u8, x: f32, z: f32) -> f32 {
    let off = |index: u8, cell: u8, p: f32| {
        let from = tile_origin(index) + f32::from(cell) * CELL_SIZE;
        (from - p).max(p - from - CELL_SIZE).max(0.0)
    };
    off(tile.0, cx, x).hypot(off(tile.1, cz, z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_vfs::area::TerrainCell;

    /// A tile whose cells of column 0 to 15 in row 0 each name the prop of their number, and 100 in the first two.
    fn areas() -> HashMap<TileId, Arc<Area>> {
        let cell = |x: u8| TerrainCell {
            x, z: 0, flags: 0, heights: None, low_heights: None, layers: None, sky_ids: None, sky_weights: None,
            blend_map: None, colour_map: None, zone_ids: None, zone_map: None, blend_detail: None, clutter_map: None,
            props: if x < 2 { vec![u32::from(x), 100] } else { vec![u32::from(x)] },
            water: Vec::new(),
        };
        // Tile 64 begins at the world's origin.
        HashMap::from([((64, 64), Arc::new(Area { props: Vec::new(), cells: (0..16).map(cell).collect() }))])
    }

    fn sorted(ids: impl IntoIterator<Item = u32>) -> Vec<u32> {
        let mut ids: Vec<u32> = ids.into_iter().collect();
        ids.sort_unstable();
        ids
    }

    #[test]
    fn a_prop_is_near_with_the_cells_that_name_it() {
        let (areas, mut near) = (areas(), Near::default());
        // 40 m and the step reach from the first cell's middle to the third.
        assert_eq!(near.look(&areas, [16.0, 16.0], 40.0).map(sorted), Some(vec![0, 1, 2, 100]));
        assert_eq!(near.look(&areas, [20.0, 16.0], 40.0), None);
        // Going on, the next comes, and what is behind stays for a cell's width more.
        assert_eq!(near.look(&areas, [80.0, 16.0], 40.0).map(sorted), Some(vec![3, 4]));
        assert_eq!(sorted(near.ids().iter().copied()), [0, 1, 2, 3, 4, 100]);
        // 100 is there while either of its cells is.
        near.look(&areas, [128.0, 16.0], 40.0);
        assert_eq!(sorted(near.ids().iter().copied()), [1, 2, 3, 4, 5, 100]);
        near.look(&areas, [160.0, 16.0], 40.0);
        assert_eq!(sorted(near.ids().iter().copied()), [2, 3, 4, 5, 6]);
    }

    #[test]
    fn nothing_is_near_without_its_tile() {
        let mut near = Near::default();
        near.look(&areas(), [16.0, 16.0], 40.0);
        assert_eq!(near.look(&HashMap::new(), [16.0, 16.0], 40.0), Some(HashSet::new()));
        assert!(near.ids().is_empty());
    }

    #[test]
    fn a_cells_distance_is_to_its_nearest_side() {
        assert_eq!(cell_distance((64, 64), 1, 0, 40.0, 10.0), 0.0);
        assert_eq!(cell_distance((64, 64), 1, 0, 2.0, 72.0), 50.0);
    }
}
