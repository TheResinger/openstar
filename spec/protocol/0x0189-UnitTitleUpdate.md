---
opcode: 0x0189
name: UnitTitleUpdate
direction: S2C
client_functions:
  read: FUN_14007ad00
  handler: 0x1403edf1a -> FUN_14045b790
  uses: FUN_1403d90d0, FUN_14045b6f0
status: derived
date: 2026-11-18
---

# 0x0189 UnitTitleUpdate (S2C)

Updates the active `CharacterTitle.tbl` ID displayed on a unit (`unit + 0x168`), firing `PlayerTitleChange` when the unit is the local player (or local player's vehicle) and `UnitTitleChanged(unit)` otherwise.

**Where in the flow:** in world (Level 1+): broadcast to nearby players and self after [0x078E SetCharacterTitle](0x078E-SetCharacterTitle.md) or when a visible remote player's title changes. **Never send `0x0189` for the local player during initial world entry or mid-session `0x00AD` world change:** seed the initial `title_id` in [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md) `RegisterUnitKind20.unknown_78` (`FUN_14045b6f0`, no Lua event) instead, because stock `Nameplates.lua` registers `"PlayerTitleChange"` in `OnDocumentReady()` before `OnRestore(Character)` initializes `self.unitPlayer` (`Nameplates.lua:1213: attempt to index field 'unitPlayer' (a nil value)`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`) |
| 1 | 14 | bits | `title_id` | `CharacterTitle.tbl` row ID (`+0x04`, `0` = no active title, `maxid = 1236`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32 + 14 = 46` bits), `unit + 0x168` update (`FUN_14045b6f0`), and `PlayerTitleChange` / `UnitTitleChanged` events in `FUN_14045b790` are `[code][table]`-proven.
