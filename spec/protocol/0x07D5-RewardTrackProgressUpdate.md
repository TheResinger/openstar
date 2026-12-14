---
opcode: 0x07D5
name: RewardTrackProgressUpdate
direction: S2C
client_functions:
  read: FUN_14008fe80
  handler: FUN_1404d18e0 (world dispatcher case 0x1403f112e)
  uses: FUN_1404d13a0, FUN_1404d1d50, FUN_1404283d0, FUN_1404318f0
status: derived
date: 2026-11-19
---

# 0x07D5 RewardTrackProgressUpdate (S2C)

Updates progress points, claimed milestone bitmask, `completion_count` (`track + 0x28`), and active status for an existing `RewardTrack.tbl` entry, firing `RewardTrackUpdated` (plus `ChannelUpdate_Progress` on point gains for non-Cosmic tracks and `RewardTrackActive` when newly activated).

**Where in the flow:** in world (Level 1+ Cosmic Rewards & Reward Tracks): live progress/claim/active update following point gains, [0x07CE ClaimRewardTrackPoint](0x07CE-ClaimRewardTrackPoint.md), or [0x07CF ChooseActiveRewardTrack](0x07CF-ChooseActiveRewardTrack.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `reward_track_id` | `RewardTrack.tbl` row ID (`+0x00`, `maxid = 40`) |
| 1 | 32 | u32 | `progress_points` | updated reward points (`+0x04`, stored at `track + 0x24`) |
| 2 | 32 | u32 | `claimed_reward_mask` | updated claimed milestone bitmask (`+0x08`, stored at `track + 0x20`) |
| 3 | 32 | u32 | `completion_count` | track completion count (`+0x0c`, stored at `track + 0x28`; checked `> 0` by `FUN_1404d1d50` to unlock child repeatable tracks) |
| 4 | 1 | bool | `is_active` | `1` if active for its `rewardTrackTypeEnum` (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 32 + 32 + 32 + 1 = 111` bits `0x6f` via `FUN_14008fe80`), `completion_count` (`track + 0x28`) parent-completion check (`FUN_1404d1d50`), and `FUN_1404d18e0` -> `FUN_1404d13a0` firing `RewardTrackUpdated`, `ChannelUpdate_Progress` (`type != 2`), and `RewardTrackActive` are `[code][table][lua]`-proven.
