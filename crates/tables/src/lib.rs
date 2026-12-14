//! Typed readers for the client's game tables, generated from their own headers.
//!
//! * [`format`]: the `.tbl` container (runtime reader, owned [`format::Model`], byte-exact writer).
//! * [`generated`]: one module per table, produced by `build.rs` from `WS_TBL_DIR` (the client's tables; the output
//!   derives from NCSoft's column names and is not committed) or, when unset, from the tiny fixtures in `fixtures/`.
//! * [`codegen`]: the generator itself.
//! * [`creation`]: the character-creation rows a 0x025B `creation_id` selects (class, race, sex, faction, start
//!   level), read by column name so it works without the generated modules.

pub mod appearance;
pub mod codegen;
pub mod creation;
pub mod format;

#[allow(clippy::all, dead_code)]
pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/generated.rs"));
}
