---
opcode: 0x07D3
name: RewardTracksSnapshot
direction: S2C
client_functions:
  read: FUN_14008fdc0
  handler: FUN_1404d1640 (world dispatcher case 0x1403f1106)
  uses: FUN_14008fcb0, FUN_1404d1570, FUN_1404d16d0
status: derived
date: 2026-11-18
---

# 0x07D3 RewardTracksSnapshot (S2C)

Clears and populates the client's reward track manager (`DAT_140c65a38`) with `count` `RewardTrackEntry` records (`silent = 1`), then fires Apollo event `RewardTracksLoaded`.

**Where in the flow:** world entry (Level 1+ Cosmic Rewards & Reward Tracks): initial snapshot of all Cosmic Rewards and progression reward tracks.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `RewardTrackEntry` records (`+0x00`) |
| 1 | count x struct | RewardTrackEntry[count] | `tracks` | reward track entries (`*(+0x08)`, `FUN_14008fcb0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `RewardTrackEntry[count]` via `FUN_14008fdc0` -> `FUN_14008fcb0`), `FUN_1404d1570` reset, `FUN_1404d16d0(..., silent=1)` loop, and `RewardTracksLoaded` emission in `FUN_1404d1640` are `[code][table]`-proven.
