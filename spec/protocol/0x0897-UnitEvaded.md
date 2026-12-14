---
opcode: 0x0897
name: UnitEvaded
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: FUN_1403db920 (world dispatcher case 0x1403ed759)
status: derived
date: 2026-11-19
---

# 0x0897 UnitEvaded (S2C)

When `kind == 4`, resolves `LocalizedText.tbl` ID `0x5F95D` (`FUN_14034bdd0`) and fires `UnitEvaded(unitSource, unitTarget, eReason, strMessage)` (`"UUiS"`) with the local player as `unitTarget`; other `kind` values are ignored `[code][table][lua]`.

**Where in the flow:** in world: a creature evades / leashes `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | evading unit ID (`+0x00`, resolved via `FUN_1403d90d0`; passed as `unitSource`) `[code][lua]` |
| 1 | 32 | u32 | `kind` | evade reason code (`+0x04`); `FUN_1403db920` acts only on `4`, ignoring all other values (`[unproven]`) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 2199 (`struct_size = 8`, `read = FUN_14007a040`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007a040`, `FUN_1403db920`) matched both 32-bit fields (`unit_id`, `kind == 4`) and `UnitEvaded` (`"UUiS"`, text `0x5F95D`) field-for-field. Kept `status: derived` because `kind` values other than `4` are ignored by the client (`[unproven]`).
