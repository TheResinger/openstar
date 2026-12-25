//! A layered walkable navigation grid with A*, baked from geometry the caller hands in (std-only: no file of the game's
//! is read here; `openstar-vfs` reads them, and the client's `nav_ground.rs` hands over what its mover collides with).
//!
//! | module | what |
//! |---|---|
//! | [`bake`] | terrain + placed collision triangles -> layered walkable columns of 0.5 m, regions, and compact binary blob |
//! | [`blob`] | shared read-only bytes backing the navigation grid |
//! | [`grid`] | in-place layered grid queries: floors, step rule, heights, and line of sight |
//! | [`path`] | bounded, allocation-free A* over cells and regions, string pulling, and long routes |
//! | [`clear`] | lazy per-tile wall clearance field for wall-aware pathing |

pub mod bake;
pub mod blob;
pub mod clear;
pub mod grid;
pub mod path;

pub use blob::Blob;
pub use grid::{Floor, Nav, Node};
pub use path::{Costs, Found, Query, Search, Walls};
