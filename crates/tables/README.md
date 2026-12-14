# tables

Typed readers for the client's `.tbl` game tables, generated from each table's own self-describing header
(clean-room; the format was derived strictly from the client files).

- `format`: `Tbl` (open, header, columns, rows in place, id lookup), `Model` (owned) and a byte-exact writer.
- `codegen` + `build.rs`: one module per table (`generated::world_location2::Table`, `Row` with a snake_case accessor per
  column, `matches`/`from_tbl` schema check, `get(id)`, `iter()`). Column names are the client's own.
- **Generated code is not committed** (it derives from NCSoft's column names). `build.rs` writes it to `OUT_DIR` from
  `WS_TBL_DIR` when that is set at build time, otherwise from `fixtures/FixtureThing.tbl`, our own invented table.
- Dependencies: none (std only; `std::fs::read` instead of an mmap crate, the whole set is 268 MB).
- Signedness is not in the header; u32 columns stay `u32`.

Test: `cargo test -p openstar-tables`; with the client tables: `WS_TBL_DIR=<dir> cargo test -p openstar-tables --release`
(rebuilds with the typed modules; the all-tables parse/lookup/round-trip test and spot values need it).
