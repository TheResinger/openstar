---
opcode: 0x078E
name: SetCharacterTitle
direction: C2S
client_functions:
  write: FUN_14007a610
  size: FUN_14007a600
  sender: FUN_1403ca2f0 (CharacterTitle.SetTitle FUN_14072c8c0)
status: derived
date: 2026-11-18
---

# 0x078E SetCharacterTitle (C2S)

Selects (or clears when `title_id == 0`) the player's active `CharacterTitle.tbl` title. Answered by S2C [0x0189 UnitTitleUpdate](0x0189-UnitTitleUpdate.md). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Character / Titles UI): sent when Lua calls `CharacterTitle.SetTitle(uTitle)` (`FUN_14072c8c0`, passing `nil` for `0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `title_id` | `CharacterTitle.tbl` row ID (`+0x00`; `0` clears active title, nonzero must pass `CanUseTitle` check `FUN_1403ca210`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14` bits), `CharacterTitle.SetTitle` Lua binding (`140b74690` -> `FUN_14072c8c0` -> `FUN_1403ca2f0`), and `0` = clear semantics are `[code][lua]`-proven.
