# Provenance (clean room)

Everything in this repository is derived only from these sources:

1. **The client binary** (`WildStar64.exe`, build 16042), read with a
   disassembler/decompiler. Cite functions by address (`FUN_1404b2c10`).
2. **The client's data**: `.tbl` tables (self-describing headers; cite
   `Table.tbl` and the column name verbatim), `.area`, `.m3`, `.i3`, `.dgn`,
   `.tex`, `.sky` and the archive format.
3. **The client's UI**: its stock Lua addons and form XML.
4. **Captures from an unmodified client** (Frida, `tools/frida/`), and
   screenshots of it for visual comparison.

Do not read, port or cite third-party server emulators, asset viewers or other
reimplementations, and do not describe what "a server" or "another project"
does as evidence. Server behaviour is inferred from what the client expects
(the handlers that consume a message, the UI that shows it). The test server on
the LAN is a black box to talk to, not a source.

The spec in `spec/` is the source of truth. Its front matter records:

- `opcode` and `direction` (`C2S`, `S2C`, `BOTH`) for protocol specs;
- `client_functions`: the serializer, deserializer and handler addresses;
- `status`: `derived` (read from the decompilation), `verified` (checked against
  a real-client capture or real data), `rig-verified` (exercised end to end),
  `partial` / `complete` for multi-part specs;
- fields in wire order, with bit width, type, name and meaning taken from how
  the client uses the field. Fields not yet understood are marked `[unproven]`
  or named `unknown_*`; keep that marking until there is evidence.

When code and spec disagree, find out which is wrong from the binary or data,
fix it, and update the spec (raise `status` only with the evidence named). When
you reverse something new, write it into `spec/` in the same format. Generated
code (`crates/wire/src/generated`, `crates/lua/src/generated`, `docs/lua_api_catalogue.md`) is regenerated,
never hand-edited: extend `tools/gen_wire.py` when it cannot express a layout.

Openstar is MIT licensed (`LICENSE`). The spec and the crates `openstar-wire`,
`openstar-tables` and `openstar-nav` were imported from `wildstar-rs-client-sdk`
by the Nexus Ascension Contributors (MIT); `NOTICE.md` records the attribution.
Keep each imported crate's `LICENSE` file with its code, and update
`NOTICE.md` if more of that work is imported.

The Bink 2 decoder of the movies is an outside crate (`bink2`, `NOTICE.md`), pinned to a commit and used by
`openstar_vfs::bink` alone. It is a decoder for a third party's file format, not evidence of what the client does: how the
client plays its movies is read from the client (`spec/rules/movies.md`).
