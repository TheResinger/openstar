//! A model's collision geometry (header slot `0x490`).
//!
//! Traced in `WildStar64.exe`: the M3 loader `FUN_14030cac0` fixes the slot
//! up in `FUN_14030f5b0` (0x40-byte records) and `FUN_14030aab0` (each
//! record's four arrays); the model's box query (`FUN_1402fd530`, model
//! vtable slot 0x528) walks the trees with `FUN_1401d7e20`. A record is four
//! `(u64 count, i64 offset)` arrays, the offsets measured from the end of the
//! record array (checked on two-record models, whose second record's data
//! follows the first's):
//!
//! | Offset | Array | Element |
//! |---|---|---|
//! | 0x00 | trees | 16 B, [`CollisionTree`] |
//! | 0x10 | vertices | 12 B, `f32` x, y, z (model space) |
//! | 0x20 | indices | `u32`, three per triangle |
//! | 0x30 | nodes | 20 B, [`CollisionNode`] |
//!
//! Header `0x4B0` / `0x4C0` hold the meshes' bounds (all zero without one).

use super::{f32_at, i64_at, u16_at, u32_at, M3Error, Result, HEADER_SIZE};

/// Header slot of the collision records.
pub(super) const SLOT_COLLISION: usize = 0x490;
/// Header slot of the sequences that have a record of their own.
const SLOT_SEQUENCES: usize = 0x4A0;
/// Collision bounds, min then max (`FUN_1402fd530` tests the query box
/// against them first).
pub(super) const HEADER_COLLISION_MIN: usize = 0x4B0;
pub(super) const HEADER_COLLISION_MAX: usize = 0x4C0;

const RECORD_SIZE: usize = 0x40;
const TREE_SIZE: usize = 16;
const VERTEX_SIZE: usize = 12;
const NODE_SIZE: usize = 20;

/// One collision record: a triangle mesh and the kd-trees over it. A model
/// can carry more than one: a gate's first has it shut and its second open.
/// Which one stands comes from the sequence the model plays (`model + 0x138`,
/// [`read_sequences`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollisionMesh {
    pub trees: Vec<CollisionTree>,
    pub vertices: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub nodes: Vec<CollisionNode>,
}

/// A kd-tree over part of the mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollisionTree {
    /// Root node index.
    pub first_node: u32,
    /// The index range the tree's nodes cover.
    pub first_index: u32,
    pub index_count: u32,
    /// Geoset id (looked up in [`Model::geoset_lut`](super::Model::geoset_lut)
    /// like a submesh's): the tree is skipped while that geoset is hidden.
    /// `0xFFFF` = always on.
    pub geoset_id: u16,
    /// The material it is of, an index into [`Model::materials`](super::Model::materials): a ray that hits it reports that
    /// one's first layer's surface (`0x1402fee80`). 0–4 in the shipped models.
    pub kind: u16,
}

/// A kd-tree node. The split axis cycles x, y, z with depth from the root
/// (x); a node holds the triangles that straddle its plane (leaves the rest
/// of theirs). A child of 0 is none: the left child, when present, is always
/// the next node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionNode {
    pub split: f32,
    /// The node's triangles, as a range of [`CollisionMesh::indices`].
    pub first_index: u32,
    pub index_count: u32,
    pub left: u32,
    pub right: u32,
}

/// Read which record stands while a sequence plays: pairs of a sequence id and
/// a record, sorted by id (header slot `0x4A0`, `u16`s). A sequence that is
/// not among them has the first record (`0x140300d1c..0x140300dac`).
pub(super) fn read_sequences(bytes: &[u8]) -> Result<Vec<(u16, u16)>> {
    let count = u32_at(bytes, SLOT_SEQUENCES)? as usize;
    let offset = i64_at(bytes, SLOT_SEQUENCES + 8)?;
    if count == 0 || offset < 0 {
        return Ok(Vec::new());
    }
    let at = HEADER_SIZE + offset as usize;
    if count.checked_mul(4).and_then(|l| at.checked_add(l)).is_none_or(|end| end > bytes.len()) {
        return Err(M3Error::Malformed("collision sequences run past the end".into()));
    }
    (0..count).map(|i| Ok((u16_at(bytes, at + i * 4)?, u16_at(bytes, at + i * 4 + 2)?))).collect()
}

/// Read every collision record (empty when the slot is).
pub(super) fn read_collision(bytes: &[u8]) -> Result<Vec<CollisionMesh>> {
    let count = u32_at(bytes, SLOT_COLLISION)? as usize;
    let offset = i64_at(bytes, SLOT_COLLISION + 8)?;
    if count == 0 || offset < 0 {
        return Ok(Vec::new());
    }
    let records = HEADER_SIZE + offset as usize;
    let nested = records + count * RECORD_SIZE;
    if nested > bytes.len() {
        return Err(M3Error::Malformed("collision records run past the end".into()));
    }
    (0..count)
        .map(|r| {
            let at = records + r * RECORD_SIZE;
            let array = |slot: usize, size: usize| -> Result<(usize, usize)> {
                let n = u32_at(bytes, at + slot)? as usize;
                let off = i64_at(bytes, at + slot + 8)?;
                if n == 0 {
                    return Ok((0, 0));
                }
                let start = usize::try_from(off)
                    .ok()
                    .and_then(|o| nested.checked_add(o))
                    .filter(|&s| n.checked_mul(size).and_then(|l| s.checked_add(l)).is_some_and(|e| e <= bytes.len()))
                    .ok_or_else(|| M3Error::Malformed(format!("collision record {r}: array 0x{slot:x} out of range")))?;
                Ok((start, n))
            };
            let (trees_at, trees) = array(0x00, TREE_SIZE)?;
            let (verts_at, verts) = array(0x10, VERTEX_SIZE)?;
            let (idx_at, idx) = array(0x20, 4)?;
            let (nodes_at, nodes) = array(0x30, NODE_SIZE)?;
            let mesh = CollisionMesh {
                trees: (0..trees)
                    .map(|i| {
                        let t = trees_at + i * TREE_SIZE;
                        Ok(CollisionTree {
                            first_node: u32_at(bytes, t)?,
                            first_index: u32_at(bytes, t + 4)?,
                            index_count: u32_at(bytes, t + 8)?,
                            geoset_id: u16_at(bytes, t + 12)?,
                            kind: u16_at(bytes, t + 14)?,
                        })
                    })
                    .collect::<Result<_>>()?,
                vertices: (0..verts)
                    .map(|i| {
                        let v = verts_at + i * VERTEX_SIZE;
                        Ok([f32_at(bytes, v)?, f32_at(bytes, v + 4)?, f32_at(bytes, v + 8)?])
                    })
                    .collect::<Result<_>>()?,
                indices: (0..idx).map(|i| u32_at(bytes, idx_at + i * 4)).collect::<Result<_>>()?,
                nodes: (0..nodes)
                    .map(|i| {
                        let n = nodes_at + i * NODE_SIZE;
                        Ok(CollisionNode {
                            split: f32_at(bytes, n)?,
                            first_index: u32_at(bytes, n + 4)?,
                            index_count: u32_at(bytes, n + 8)?,
                            left: u32_at(bytes, n + 12)?,
                            right: u32_at(bytes, n + 16)?,
                        })
                    })
                    .collect::<Result<_>>()?,
            };
            mesh.validate(r)?;
            Ok(mesh)
        })
        .collect()
}

impl CollisionMesh {
    /// Reject indices and node ranges that point outside the arrays, so the
    /// queries can index freely.
    fn validate(&self, record: usize) -> Result<()> {
        let bad = |what: &str| Err(M3Error::Malformed(format!("collision record {record}: {what}")));
        if self.indices.iter().any(|&i| i as usize >= self.vertices.len()) {
            return bad("index past the vertices");
        }
        let in_indices = |first: u32, count: u32| (first as u64 + count as u64) <= self.indices.len() as u64;
        for n in &self.nodes {
            if !in_indices(n.first_index, n.index_count) || n.left as usize >= self.nodes.len() || n.right as usize >= self.nodes.len() {
                return bad("node out of range");
            }
        }
        if self.trees.iter().any(|t| t.first_node as usize >= self.nodes.len() && !self.nodes.is_empty()) {
            return bad("tree root out of range");
        }
        Ok(())
    }

    /// Whether the mesh has any triangles.
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// Call `f` with the index of the first vertex index of every triangle
    /// whose tree is `enabled` and whose node the box `[min, max]` (model
    /// space) reaches, as `FUN_1401d7e20` walks it. The triangles still have
    /// to be tested against the box: a node's triangles straddle its plane,
    /// they need not touch the box.
    pub fn for_each_triangle_near(
        &self,
        min: [f32; 3],
        max: [f32; 3],
        mut enabled: impl FnMut(&CollisionTree) -> bool,
        mut f: impl FnMut(usize),
    ) {
        for tree in &self.trees {
            if self.nodes.is_empty() || !enabled(tree) {
                continue;
            }
            // (node, axis); depth is bounded by the node count.
            let mut stack = vec![(tree.first_node as usize, 0usize)];
            let mut visited = 0;
            while let Some((node, axis)) = stack.pop() {
                visited += 1;
                if visited > self.nodes.len() {
                    break; // a cycle in a damaged file
                }
                let n = self.nodes[node];
                let first = n.first_index as usize;
                for t in (first..first + n.index_count as usize).step_by(3) {
                    if t + 3 <= self.indices.len() {
                        f(t);
                    }
                }
                let next = (axis + 1) % 3;
                if n.left != 0 && min[axis] < n.split {
                    stack.push((n.left as usize, next));
                }
                if n.right != 0 && max[axis] > n.split {
                    stack.push((n.right as usize, next));
                }
            }
        }
    }

    /// The three corners of the triangle starting at index `t`.
    pub fn triangle(&self, t: usize) -> [[f32; 3]; 3] {
        [0, 1, 2].map(|k| self.vertices[self.indices[t + k] as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One tree: the root splits x at 0 and holds the triangle crossing it,
    /// the left child (x < 0) and right child (x > 0) hold one each.
    fn mesh() -> CollisionMesh {
        let vertices = vec![
            [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], // straddles x = 0
            [-3.0, 0.0, 0.0], [-2.0, 0.0, 0.0], [-2.5, 1.0, 0.0], // left
            [2.0, 0.0, 0.0], [3.0, 0.0, 0.0], [2.5, 1.0, 0.0], // right
        ];
        CollisionMesh {
            trees: vec![CollisionTree { first_node: 0, first_index: 0, index_count: 9, geoset_id: 0xFFFF, kind: 0 }],
            indices: (0..9).collect(),
            vertices,
            nodes: vec![
                CollisionNode { split: 0.0, first_index: 0, index_count: 3, left: 1, right: 2 },
                CollisionNode { split: 0.0, first_index: 3, index_count: 3, left: 0, right: 0 },
                CollisionNode { split: 0.0, first_index: 6, index_count: 3, left: 0, right: 0 },
            ],
        }
    }

    fn near(mesh: &CollisionMesh, min: [f32; 3], max: [f32; 3]) -> Vec<usize> {
        let mut out = Vec::new();
        mesh.for_each_triangle_near(min, max, |_| true, |t| out.push(t));
        out.sort();
        out
    }

    #[test]
    fn walks_only_the_sides_the_box_reaches() {
        let m = mesh();
        assert_eq!(near(&m, [-4.0, 0.0, 0.0], [-1.5, 1.0, 1.0]), vec![0, 3]);
        assert_eq!(near(&m, [1.5, 0.0, 0.0], [4.0, 1.0, 1.0]), vec![0, 6]);
        assert_eq!(near(&m, [-4.0, 0.0, 0.0], [4.0, 1.0, 1.0]), vec![0, 3, 6]);
        assert_eq!(m.triangle(6), [[2.0, 0.0, 0.0], [3.0, 0.0, 0.0], [2.5, 1.0, 0.0]]);
    }

    #[test]
    fn skips_disabled_trees() {
        let m = mesh();
        let mut n = 0;
        m.for_each_triangle_near([-9.0; 3], [9.0; 3], |t| t.geoset_id != 0xFFFF, |_| n += 1);
        assert_eq!(n, 0);
    }

    #[test]
    fn rejects_out_of_range_indices() {
        let mut m = mesh();
        m.indices[4] = 99;
        assert!(m.validate(0).is_err());
    }
}
