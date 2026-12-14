---
opcode: 0x08BD
name: UnitPvpFlagsUpdate
direction: S2C
client_functions:
  read: FUN_140098160
  handler: FUN_1403ddc60 (world dispatcher case 0x1403ed314)
status: derived
date: 2026-11-18
---

# 0x08BD UnitPvpFlagsUpdate (S2C)

Updates the 3-bit PvP flag state (`unit + 0x15a8`) of a world unit and fires `UnitPvpFlagsChanged(unit)`.

**Where in the flow:** in world (Level 1+): broadcast when a player or NPC changes PvP flag state (after [0x0173 TogglePvpFlags](0x0173-TogglePvpFlags.md), entering contested/sanctuary zones, or PvP combat).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | world unit ID (`+0x00`, resolved via `FUN_1403d90d0`) |
| 1 | 3 | bits | `pvp_flags` | unit PvP bitmask (`+0x04`, `FUN_14006be30`, stored at `unit + 0x15a8`: bit `0` = `bIsFlagged`, bit `1` = `bIsForced` in `GameLib.GetPvpFlagInfo` `FUN_140700cc0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` + `3` bits via `FUN_140098160`), `unit + 0x15a8` bits `0x01`/`0x02` in `FUN_1403ddc60` / `FUN_140700cc0`, tutorial `0xae` trigger, and `UnitPvpFlagsChanged(unit)` (`"U"`) are `[code][lua]`-proven.
- Meaning of bit `2` (`0x04`) of `pvp_flags` is `[inferred]` (sanctuary or arena/FFA bit).
