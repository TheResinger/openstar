---
opcode: 0x0959
name: WhoRequest
direction: C2S
client_functions:
  write: FUN_14007f270
  size: FUN_14007f1b0
  sender: FUN_140409b60 (/who)
status: derived
date: 2026-11-18
---

# 0x0959 WhoRequest (C2S)

Submits a parsed `/who` player search query consisting of `WhoFilter` predicates grouped by `'or'` split indices. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent by `/who [filters...]` (`FUN_140409b60`, `LocalizedText` `0x50e7e`, parsed by `FUN_140647c90` with a 5000 ms client cooldown at `world + 0x7bd0`). Answered by [0x095A WhoResponse](0x095A-WhoResponse.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `filter_count` | number of `WhoFilter` entries (`+0x00`) |
| 1 | filter_count x struct | WhoFilter[filter_count] | `filters` | search predicates in command order (`*(+0x08)`, `FUN_14007f0c0`) |
| 2 | 32 | u32 | `or_split_count` | number of `'or'` (`LocalizedText` `0x54ea6`) disjunction split points (`+0x10`) |
| 3 | or_split_count x 32 | u32[or_split_count] | `or_split_indices` | 0-based indices in `filters` starting a new OR clause (`*(+0x18)`, `FUN_1403360d0` over `or_split_count * 4` bytes) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 filter_count`, `WhoFilter[filter_count]`, `u32 or_split_count`, `u32[or_split_count]` via `FUN_14007f1b0` / `FUN_14007f270`) and full `/who` parser (`FUN_140409b60` -> `FUN_140647c90`, keyword tables `0x140b29ff0`, `0x140b6fc60`, `0x140b6fc80`) are `[code][table]`-proven.
