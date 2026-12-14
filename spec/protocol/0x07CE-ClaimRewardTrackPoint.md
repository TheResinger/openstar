---
opcode: 0x07CE
name: ClaimRewardTrackPoint
direction: C2S
client_functions:
  write: FUN_14007ab80
  size: FUN_14007ab70
  sender: FUN_1404d1490 (RewardTrack:ClaimRewardPoint FUN_1406bb960)
status: derived
date: 2026-11-18
---

# 0x07CE ClaimRewardTrackPoint (C2S)

Claims a milestone reward (`RewardTrackRewards.tbl`) on a `Game.RewardTrack`, optionally selecting one of `0..2` reward choices. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Cosmic Rewards & Reward Tracks): sent when Lua calls `rt:ClaimRewardPoint(nMilestoneIdx, nChoiceIdx)` (`FUN_1406bb960` -> `FUN_1404d1490`); server updates claimed mask via [0x07D5 RewardTrackProgressUpdate](0x07D5-RewardTrackProgressUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `reward_id` | `RewardTrackRewards.tbl` row ID (`+0x00`, `maxid = 559`, resolved from the track's milestone index) |
| 1 | 32 | u32 | `choice_index` | 0-based reward choice index (`0..2`), or `0xffffffff` when the milestone has no selectable choices (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 32 = 46` bits `0x2e` in `FUN_14007ab70` / `FUN_14007ab80`), milestone cost/mask validation in `FUN_1404d1490`, and `RewardTrack:ClaimRewardPoint` (`FUN_1406bb960`) are `[code][table][lua]`-proven.
