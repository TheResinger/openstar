---
opcode: 0x03C4
name: FriendshipResult
direction: S2C
client_functions:
  read: FUN_14009c290
  handler: inline in world dispatcher FUN_1403ec6a0 (case 0x1403f098f)
status: derived
date: 2026-11-18
---

# 0x03C4 FriendshipResult (S2C)

Delivers a 6-bit `FriendshipResult_*` status/error code and associated player/display name, firing `FriendshipResult`.

**Where in the flow:** in world (Level 1+): result feedback for character and account friendship operations.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `player_name` | associated player, email, or display name (`+0x00`, Lua `strName`) |
| 1 | 6 | bits | `result` | `FriendshipLib.FriendshipResult_*` enum (`+0x08`, `0..40`, Lua `eResult`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`wstring` + `6`-bit `result` via `FUN_14009c290`) and inline handler `0x1403f098f` (calling `FUN_1405df720` when `result == 0x1e`, then firing `FriendshipResult(strName, eResult)`) are `[code][lua]`-proven.
