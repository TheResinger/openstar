---
opcode: 0x07CF
name: ChooseActiveRewardTrack
direction: C2S
client_functions:
  write: FUN_14007a610
  size: FUN_14007a600
  sender: FUN_1404d1e40 (RewardTrackLib.ChooseRewardTrack FUN_1406f3050)
status: derived
date: 2026-11-18
---

# 0x07CF ChooseActiveRewardTrack (C2S)

Selects a `RewardTrack.tbl` track as the player's active track for its `rewardTrackTypeEnum` category. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Reward Tracks): sent when Lua calls `RewardTrackLib.ChooseRewardTrack(rt)` (`FUN_1406f3050` -> `FUN_1404d1e40`); server confirms via [0x07D5 RewardTrackProgressUpdate](0x07D5-RewardTrackProgressUpdate.md) (`is_active = 1`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `reward_track_id` | `RewardTrack.tbl` row ID (`+0x00`, `maxid = 40`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14` bits `0x0e` via `FUN_14007a600` / `FUN_14007a610`), prerequisite/parent validation in `FUN_1404d1e40`, and `RewardTrackLib.ChooseRewardTrack` (`FUN_1406f3050`) are `[code][table][lua]`-proven.
