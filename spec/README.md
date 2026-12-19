# WildStar Client Specification (Build 16042)

Clean-room documentation of the WildStar Build 16042 client's network protocol and client-side game rules, derived strictly from the client binary, client `.tbl` tables, client UI Lua/XML, and real-client captures.

## Sources
- `WildStar64.exe` (Build 16042) reverse-engineered via read-only Ghidra analysis (`FUN_140...` addresses cited throughout).
- Client game tables (`.tbl`, self-describing binary headers) and stock UI Lua/XML.
- Live captures from an unmodified Build 16042 client.
- Public retail-era references (combat logs, addons, videos) where explicitly cited for server behavior.

## Protocol Spec Format (`protocol/<opcode>-<Name>.md`)
- Front matter:
  - `opcode` and `direction` (`C2S` / `S2C` / `BOTH`);
  - `client_functions`: serializer, deserializer, and dispatcher/handler addresses (e.g., `FUN_1404b2c10`);
  - `status`: `derived` | `verified` | `rig-verified`, or `partial` | `complete` for multi-part specs.
- **Fields in wire order:** bit width, type, field name, and meaning from how the client uses the field (UI Lua, handler effects, `.tbl` foreign keys).

## Index & Rules
- `INDEX.md`, `INDEX-opcodes.tsv`, and `INDEX-opcodes.json` index all 1,135 registered + transport opcodes and map them to spec files, client addresses, and struct sizes.
- `rules/` documents client-side formulas and state machines (combat formulas, spell effects, telegraphs, locomotion, mounts/taxis, paths, quests, group finder, housing, tradeskills, key bindings, tooltips, text formatting, and more). [`rules/README.md`](rules/README.md) lists them all.
