---
opcode: 0x060A
name: MatchQueueDebugDump
direction: S2C
client_functions:
  read: FUN_140099770
  handler: FUN_1405c3f50 (world dispatcher case 0x1403efae9)
  uses: FUN_140098500 (MatchQueueDebugEntry)
status: derived
date: 2026-11-18
---

# 0x060A MatchQueueDebugDump (S2C)

Formats a diagnostic list of players currently queued for `map_id` (`'%d players are queued for map %d:'`) to debug chat (`channel 3`).

**Where in the flow:** in world: server diagnostic/GM queue inspection dump.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `map_id` | `MatchingGameMap.tbl` / queue map ID (`+0x00`, printed in header) |
| 1 | 32 | u32 | `entry_count` | number of `MatchQueueDebugEntry` records (`+0x04`) |
| 2 | entry_count x struct | MatchQueueDebugEntry[entry_count] | `entries` | queued player records (`*(+0x08)`, `FUN_140098500`, `0x60` bytes each) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32`, `u32`, `entry_count x MatchQueueDebugEntry` via `FUN_140099770` / `FUN_140098500`) and chat formatter `FUN_1405c3f50` are `[code]`-proven; unread fields inside `MatchQueueDebugEntry` are marked `[inferred]` in [_STRUCTS.md](_STRUCTS.md).
