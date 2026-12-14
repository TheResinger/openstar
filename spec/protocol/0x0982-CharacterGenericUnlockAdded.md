---
opcode: 0x0982
name: CharacterGenericUnlockAdded
direction: S2C
client_functions:
  read: FUN_14007a530
  handler: FUN_140452670 (via FUN_140014f10, pregame and world)
  uses: FUN_140453180, FUN_140452ae0
status: derived
date: 2026-11-18
---

# 0x0982 CharacterGenericUnlockAdded (S2C)

Marks a single 14-bit `GenericUnlockEntry.tbl` ID as unlocked at character scope (`node + 0x08 = 1`) and refreshes dependent unlock UI state.

**Where in the flow:** in world (or pregame): sent when the active character acquires a single `GenericUnlockEntry` unlock.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `entry_id` | `GenericUnlockEntry.tbl` ID (`+0x00`, looked up via `FUN_140453180` and marked `node + 0x08 = 1`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14` bits) and character-scope flag `node + 0x08 = 1` in `FUN_140452670` are `[code]`-proven.
