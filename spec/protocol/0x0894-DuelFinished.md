---
opcode: 0x0894
name: DuelFinished
direction: S2C
client_functions:
  read: FUN_14007bf40
  handler: FUN_1403de240 (world dispatcher case 0x1403ed3dc)
status: derived
date: 2026-11-18
---

# 0x0894 DuelFinished (S2C)

Broadcasts the end of a duel or duel request (`winner`/`loser` unit IDs and `3`-bit `reason`), resets local duel state to `None` (`0`), and posts a localized result message.

**Where in the flow:** in world (Level 1+): broadcast when a duel ends by defeat, forfeit (`0x00EA` or leaving area), decline (`0x00E9`), or cancellation.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `winner_unit_id` | winning (or non-forfeiting/challenger) player's world unit ID (`+0x00`) |
| 1 | 32 | u32 | `loser_unit_id` | defeated, forfeiting, or declining player's world unit ID (`+0x04`) |
| 2 | 3 | bits | `reason` | duel end reason (`+0x08`: `0` defeated `0x694f5`/`0x694f6`/`0x694f8`, `1..3` forfeited `0x69600`/`0x69602`/`0x69601` [or zone-disallowed `0x6d76d`], `4` declined `0x695c2`/`0x695c1`/`0x6d76b`, `5` canceled `0x8ff9d`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32`, `u32`, `3`-bit `reason` via `FUN_14007bf40`), local duel-state reset (`qword [world + 0x6ee0] = 0` clearing both `opponent_unit_id` and `duel_state`, firing `DuelStateChanged` via `FUN_14042cea0`), and all localized strings in `FUN_1403de240` are `[code][lua][table]`-proven.
