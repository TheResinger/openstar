---
opcode: 0x07CD
name: RewardTrackEntryUpdate
direction: S2C
client_functions:
  read: FUN_14008fcb0
  handler: FUN_1404d16d0 (world dispatcher case 0x1403f1115)
  uses: FUN_1404d1230, FUN_1404d1d50, FUN_1404318f0
status: derived
date: 2026-11-19
---

# 0x07CD RewardTrackEntryUpdate (S2C)

Adds or replaces a single `RewardTrackEntry` (Cosmic Rewards, Challenge Reward Track, or RMT/progression reward track) in `DAT_140c65a38` with live notifications enabled (`silent = 0`), firing `RewardTrackActive` when `is_active` is set.

**Where in the flow:** in world (Level 1+ Cosmic Rewards & Reward Tracks): sent when a new `RewardTrack.tbl` track is unlocked/added or re-seeded after rollover (bulk login sync uses [0x07D3 RewardTracksSnapshot](0x07D3-RewardTracksSnapshot.md); lightweight point/claim deltas use [0x07D5 RewardTrackProgressUpdate](0x07D5-RewardTrackProgressUpdate.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | RewardTrackEntry | `track` | `RewardTrack.tbl` ID, points, claimed mask, `completion_count` (`aux_state` at `track + 0x28`), `RewardTrackRewards.tbl` milestone list, and `is_active` flag (`+0x00..+0x27`, `FUN_14008fcb0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`RewardTrackEntry` via `FUN_14008fcb0`), `RewardTrack.tbl` & `RewardTrackRewards.tbl` lookups (`FUN_1404d1230`), `completion_count` (`track + 0x28`) parent-completion check (`FUN_1404d1d50`), and `FUN_1404d16d0(DAT_140c65a38, msg, silent=0)` firing `RewardTrackActive` (`FUN_1404318f0`) are `[code][table][lua]`-proven.
