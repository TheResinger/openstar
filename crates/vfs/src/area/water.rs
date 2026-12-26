//! The water of a map cell: the `WAtG` chunk after its fields (`FUN_1402e5720`, `FUN_1402de370`), a list of triangle
//! meshes in world space. What the client does with them is in `spec/rules/water.md`.
//!
//! `count u32`, then for each mesh a header of 80 bytes, its indices (`u32`) and its vertices (72 bytes).
//!
//! | Header | Type | Field |
//! |---|---|---|
//! | 0x00 | u32 | `WorldWaterType.tbl` id |
//! | 0x04 | u32×4 | `WorldWaterLayer.tbl` ids |
//! | 0x14 | u32 | 1 in all looked at (`WorldWaterEnvironment.tbl` has that one row; its use was not found) |
//! | 0x18 | f32 | handed to the shader, which does not read it |
//! | 0x30 | f32 | how fast the shore gives way to the open water, by the depth ([`WaterMesh::shore_scale`]) |
//! | 0x34 | f32 | what the shore's angle is multiplied by ([`WaterMesh::shore_tiling`]) |
//! | 0x38 | u32 | `WorldWaterLayer.tbl` id of the shore's waves |
//! | 0x40, 0x44 | u32 | how many indices, how many vertices |
//! | 0x48 | u32 | flags: 0x10 draws no shore |
//!
//! | Vertex | Type | Field |
//! |---|---|---|
//! | 0x00 | f32×3 | world position |
//! | 0x0C, 0x18, 0x24 | f32×3 | normal, tangent, binormal |
//! | 0x30 | f32×2 | texture coordinates, which carry the flow's direction and speed |
//! | 0x38 | u8×4 | colour, B G R A |
//! | 0x3C, 0x40 | f32 | two more coordinates, which the shader does not read |
//! | 0x44 | u8×4 | the weight of each layer |

use super::{f32_at, u32_at, AreaError, Result};

const HEADER_SIZE: usize = 0x50;
const VERTEX_SIZE: usize = 0x48;
const FLAG_NO_SHORE: u32 = 0x10;

/// One corner of a [`WaterMesh`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tangent: [f32; 3],
    pub binormal: [f32; 3],
    pub uv: [f32; 2],
    /// R, G, B, A.
    pub colour: [u8; 4],
    /// One for each of [`WaterMesh::layers`], out of 255.
    pub weights: [u8; 4],
}

/// A sheet of water: a lake's, a river's or a fall's part in one cell.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterMesh {
    /// `WorldWaterType.tbl` id: how it is fogged, and what it does under water.
    pub water_type: u32,
    /// The `WorldWaterLayer.tbl` ids of the layers it is made of, 0 for none.
    pub layers: [u32; 4],
    /// The layer of the waves laid along the edge of the land. A few meshes of an older make name one the table does not
    /// have, and show none.
    pub shore_layer: u32,
    /// Whether it gives way to the land at its edge, with those waves.
    pub shore: bool,
    pub shore_scale: f32,
    pub shore_tiling: f32,
    pub indices: Vec<u32>,
    pub vertices: Vec<WaterVertex>,
}

/// The water at a point of a sheet, as the scene's point query tells of it (`FUN_140387910`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterPoint {
    pub height: f32,
    /// Which way the surface faces there.
    pub normal: [f32; 3],
    pub water_type: u32,
    /// [`WaterMesh::layers`], and how much there is of each.
    pub layers: [u32; 4],
    pub weights: [f32; 4],
    /// How u, then v, run over world X and Z on the triangle.
    pub texture_rows: [[f32; 2]; 2],
}

impl WaterMesh {
    /// The lowest and highest corner.
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        self.vertices.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(low, high), v| {
            (std::array::from_fn(|i| low[i].min(v.position[i])), std::array::from_fn(|i| high[i].max(v.position[i])))
        })
    }

    /// The height of the surface at world `(x, z)`, the highest one where it folds over itself; `None` beside it.
    pub fn height_at(&self, x: f32, z: f32) -> Option<f32> {
        self.triangle_at(x, z).map(|(y, ..)| y)
    }

    /// All there is to say of the surface at world `(x, z)`.
    pub fn point_at(&self, x: f32, z: f32) -> Option<WaterPoint> {
        let (height, corners, shares) = self.triangle_at(x, z)?;
        let [a, b, c] = corners.map(|i| &self.vertices[i as usize]);
        let mix = |f: &dyn Fn(&WaterVertex) -> f32| f(a) * shares[0] + f(b) * shares[1] + f(c) * shares[2];
        let normal: [f32; 3] = std::array::from_fn(|i| mix(&|v| v.normal[i]));
        let length = normal.iter().map(|n| n * n).sum::<f32>().sqrt();
        let (e, f) = ([b.position[0] - a.position[0], b.position[2] - a.position[2]],
            [c.position[0] - a.position[0], c.position[2] - a.position[2]]);
        let area = e[0] * f[1] - e[1] * f[0];
        let row = |i: usize| {
            let (p, q) = (b.uv[i] - a.uv[i], c.uv[i] - a.uv[i]);
            [(p * f[1] - q * e[1]) / area, (q * e[0] - p * f[0]) / area]
        };
        Some(WaterPoint {
            height,
            normal: if length > 1e-6 { normal.map(|n| n / length) } else { [0.0, 1.0, 0.0] },
            water_type: self.water_type,
            layers: self.layers,
            weights: std::array::from_fn(|i| mix(&|v| f32::from(v.weights[i]) / 255.0)),
            texture_rows: [row(0), row(1)],
        })
    }

    /// The highest triangle over world `(x, z)`: the height there, its corners, and the share of each in the point.
    fn triangle_at(&self, x: f32, z: f32) -> Option<(f32, [u32; 3], [f32; 3])> {
        let mut found: Option<(f32, [u32; 3], [f32; 3])> = None;
        for t in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| self.vertices[i as usize].position);
            let area = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
            if area.abs() < 1e-5 {
                continue;
            }
            let u = ((x - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (z - a[2])) / area;
            let v = ((b[0] - a[0]) * (z - a[2]) - (x - a[0]) * (b[2] - a[2])) / area;
            if u < 0.0 || v < 0.0 || u + v > 1.0 {
                continue;
            }
            let y = a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]);
            if found.is_none_or(|f| y > f.0) {
                found = Some((y, *t, [1.0 - u - v, u, v]));
            }
        }
        found
    }
}

/// Read a `WAtG` chunk's meshes.
pub(super) fn read(data: &[u8]) -> Result<Vec<WaterMesh>> {
    let count = u32_at(data, 0)?;
    let mut at = 4;
    (0..count).map(|_| read_mesh(data, &mut at)).collect()
}

fn read_mesh(data: &[u8], at: &mut usize) -> Result<WaterMesh> {
    let h = *at;
    let (index_count, vertex_count) = (u32_at(data, h + 0x40)? as usize, u32_at(data, h + 0x44)? as usize);
    let first_vertex = h + HEADER_SIZE + 4 * index_count;
    let end = first_vertex + VERTEX_SIZE * vertex_count;
    if end > data.len() {
        return Err(AreaError::Malformed(format!("water mesh at 0x{h:X} runs past its chunk")));
    }
    let indices: Vec<u32> = (0..index_count).map(|i| u32_at(data, h + HEADER_SIZE + 4 * i)).collect::<Result<_>>()?;
    if indices.iter().any(|&i| i as usize >= vertex_count) {
        return Err(AreaError::Malformed(format!("water mesh at 0x{h:X} has an index past its vertices")));
    }
    let vertices = (0..vertex_count).map(|i| read_vertex(data, first_vertex + VERTEX_SIZE * i)).collect::<Result<_>>()?;
    *at = end;
    Ok(WaterMesh {
        water_type: u32_at(data, h)?,
        layers: [u32_at(data, h + 4)?, u32_at(data, h + 8)?, u32_at(data, h + 12)?, u32_at(data, h + 16)?],
        shore_layer: u32_at(data, h + 0x38)?,
        shore: u32_at(data, h + 0x48)? & FLAG_NO_SHORE == 0,
        shore_scale: f32_at(data, h + 0x30)?,
        shore_tiling: f32_at(data, h + 0x34)?,
        indices,
        vertices,
    })
}

fn read_vertex(data: &[u8], v: usize) -> Result<WaterVertex> {
    let vec3 = |o: usize| -> Result<[f32; 3]> { Ok([f32_at(data, v + o)?, f32_at(data, v + o + 4)?, f32_at(data, v + o + 8)?]) };
    let [b, g, r, a] = u32_at(data, v + 0x38)?.to_le_bytes();
    Ok(WaterVertex {
        position: vec3(0)?,
        normal: vec3(0x0C)?,
        tangent: vec3(0x18)?,
        binormal: vec3(0x24)?,
        uv: [f32_at(data, v + 0x30)?, f32_at(data, v + 0x34)?],
        colour: [r, g, b, a],
        weights: u32_at(data, v + 0x44)?.to_le_bytes(),
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// A `WAtG` chunk's data with one square of water at height `y` over world X `x..x + 8`, Z `z..z + 8`.
    pub fn square(x: f32, y: f32, z: f32) -> Vec<u8> {
        let mut out = 1u32.to_le_bytes().to_vec();
        let mut header = [0u32; HEADER_SIZE / 4];
        header[..6].copy_from_slice(&[7, 98, 99, 0, 101, 1]);
        (header[0x30 / 4], header[0x34 / 4], header[0x38 / 4]) = (2.5f32.to_bits(), 0.5f32.to_bits(), 110);
        (header[0x40 / 4], header[0x44 / 4]) = (6, 4);
        out.extend(header.iter().flat_map(|v| v.to_le_bytes()));
        out.extend([0u32, 2, 1, 1, 2, 3].iter().flat_map(|v| v.to_le_bytes()));
        for i in 0..4 {
            let (u, v) = ((i % 2) as f32, (i / 2) as f32);
            let floats = [x + 8.0 * u, y, z + 8.0 * v, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, u, v];
            out.extend(floats.iter().flat_map(|f: &f32| f.to_le_bytes()));
            out.extend([0x40, 0x80, 0xFF, 0x20]);
            out.extend([0; 8]);
            out.extend([200, 40, 0, 15]);
        }
        out
    }

    #[test]
    fn reads_a_sheet_of_water() {
        let read = read(&square(-1376.0, -756.125, -3808.0)).unwrap();
        let [w] = &read[..] else { panic!("one mesh") };
        assert_eq!((w.water_type, w.layers, w.shore_layer, w.shore), (7, [98, 99, 0, 101], 110, true));
        assert_eq!((w.shore_scale, w.shore_tiling), (2.5, 0.5));
        assert_eq!((w.indices.len(), w.vertices.len()), (6, 4));
        let v = w.vertices[3];
        assert_eq!((v.position, v.uv), ([-1368.0, -756.125, -3800.0], [1.0, 1.0]));
        assert_eq!((v.colour, v.weights), ([0xFF, 0x80, 0x40, 0x20], [200, 40, 0, 15]));
        assert_eq!(w.bounds(), ([-1376.0, -756.125, -3808.0], [-1368.0, -756.125, -3800.0]));
    }

    #[test]
    fn knows_its_surfaces_height() {
        let mut w = read(&square(0.0, 10.0, 0.0)).unwrap().remove(0);
        // The corner at (8, 8) is 4 higher.
        w.vertices[3].position[1] = 14.0;
        assert_eq!((w.height_at(1.0, 1.0), w.height_at(8.0, 8.0)), (Some(10.0), Some(14.0)));
        assert!((w.height_at(6.0, 6.0).unwrap() - 12.0).abs() < 1e-4);
        assert_eq!((w.height_at(-0.1, 4.0), w.height_at(4.0, 8.1)), (None, None));
    }

    #[test]
    fn tells_of_a_point_of_its_surface() {
        let w = read(&square(0.0, 10.0, 0.0)).unwrap().remove(0);
        // Its picture goes once across its 8 m, u along X and v along Z.
        for (x, z) in [(1.0, 1.0), (7.0, 6.0)] {
            let p = w.point_at(x, z).unwrap();
            assert_eq!((p.height, p.normal, p.water_type), (10.0, [0.0, 1.0, 0.0], 7));
            assert!(p.weights.iter().zip([200.0, 40.0, 0.0, 15.0]).all(|(a, b)| (a * 255.0 - b).abs() < 1e-3));
            assert_eq!(p.texture_rows, [[0.125, 0.0], [0.0, 0.125]]);
        }
        assert_eq!(w.point_at(9.0, 1.0), None);
    }

    #[test]
    fn rejects_what_does_not_fit() {
        let good = square(0.0, 0.0, 0.0);
        assert!(read(&good[..good.len() - 1]).is_err());
        let mut bad = good.clone();
        // An index past the four vertices.
        bad[4 + HEADER_SIZE] = 4;
        assert!(read(&bad).is_err());
        assert!(read(&[]).is_err());
        assert_eq!(read(&0u32.to_le_bytes()).unwrap(), []);
    }
}
