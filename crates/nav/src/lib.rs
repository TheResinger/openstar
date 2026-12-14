//! Client geometry, terrain, water, zone, and layered navigation parsers (std-only).
//!
//! | module | what |
//! |---|---|
//! | [`area`] | client map cells (`.area`): terrain heights (`CHNK` bit 0) and placed models (`PROp`), composed into world space |
//! | [`water`] | `.area` `WAtG` water surfaces (flat & sloped) and world-space surface height lookup |
//! | [`zones`] | `.area` `CHNK` bit 16 / bit 28 `WorldZone` maps and placed interior structure volumes |
//! | [`model`] | structure collision triangles (`.i3` sector files and `.dgn` manifests) |
//! | [`m3`] | `.m3` (`LDOM` v100) mesh/collision geometry loader |
//! | [`dressing`] | dungeon kit dressing records (`.N.dgn` files) |
//! | [`obstacle`] | obstacle layer: world-space collision triangles of dressing props |
//! | [`bake`] | terrain + structures + `.m3` props -> 1 m layered walkable columns, regions, and compact binary blob |
//! | [`blob`] | shared read-only bytes backing the navigation grid |
//! | [`grid`] | in-place layered grid queries: floors, step rule, heights, and line of sight |
//! | [`path`] | bounded, allocation-free A* over cells and regions, string pulling, and long routes |
//! | [`clear`] | lazy per-tile wall clearance field for wall-aware pathing |

pub mod area;
pub mod bake;
pub mod blob;
pub mod clear;
pub mod dressing;
pub mod grid;
pub mod m3;
pub mod model;
pub mod obstacle;
pub mod path;
pub mod water;
pub mod zones;

pub use blob::Blob;
pub use grid::{Floor, Nav, Node};
pub use path::{Costs, Found, Query, Search, Walls};
