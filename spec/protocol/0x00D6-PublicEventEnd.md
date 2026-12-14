---
opcode: 0x00D6
name: PublicEventEnd
direction: S2C
client_functions:
  read: FUN_14007bb80
  handler: 0x1403ef4a2 -> vtable+0x120 (FUN_1405f3b60) + vtable+0xe8 (FUN_1405f30a0)
  uses: FUN_140498a40, FUN_14042d230, FUN_140433b50, FUN_140433ce0, FUN_1405f0f90, FUN_140229540
status: derived
date: 2026-11-21
---

# 0x00D6 PublicEventEnd (S2C)

Completes a joined `PublicEvent.tbl` instance, updating the local player's final `PublicEventStatSet` (`vtable + 0x120 = FUN_1405f3b60`), delivering final team/participant scoreboards, objective outcomes, and reward summary (`vtable + 0xe8 = FUN_1405f30a0` -> `FUN_14042d230` `PublicEventEnd`), and deactivating the event.

**Where in the flow:** in world (Level 1+ Public Events): sent when an active Public Event finishes. Requires the event's `joined_team_id` (`event + 0xb8` from [0x0112 PublicEventJoin](0x0112-PublicEventJoin.md)) to resolve in `PublicEventTeam.tbl` (`FUN_140229540`), otherwise `FUN_14042d230` silently skips firing `PublicEventEnd`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | `PublicEvent.tbl` row ID (`+0x00`, `maxid = 609`, resolved via `FUN_140498a40`) |
| 1 | 32 | u32 | `result` | `PublicEventParticipantRemoveReason` (`0` `Logout`, `1` `CompleteSuccess`, `2` `CompleteFailure`, `3` `LeftArea`) stored at `event + 0x1d0` (`+0x04`) and passed as `eReason` in `PublicEventEnd(peEnding, eReason, tStats)` (`PublicEventTracker.lua` & `FloatTextPanel.lua` check `1` vs `2`!) |
| 2 | 32 | u32 | `elapsed_time_ms` | final duration/elapsed time in milliseconds (`+0x08`, `nElapsedTime` in `FUN_14042d230`) |
| 3 | struct | PublicEventStatSet | `self_stats` | local player's final stats applied via `vtable + 0x120` (`+0x10..+0x1f`, `FUN_14007b930`, `arPersonalStats`) |
| 4 | 32 | u32 | `team_count` | number of `PublicEventTeamStats` rows (`+0x20`) |
| 5 | team_count x struct | PublicEventTeamStats[team_count] | `teams` | final per-team stats (`*(+0x28)`, `FUN_14007b9e0`, `arTeamStats`) |
| 6 | 32 | u32 | `participant_count` | number of `PublicEventParticipantStats` rows (`+0x30`) |
| 7 | participant_count x struct | PublicEventParticipantStats[participant_count] | `participants` | final participant scoreboard (`*(+0x38)`, `FUN_14007ba50` -> `FUN_1405f0f90`, `arParticipantStats`; each row's `team_id` must exist in `PublicEventTeam.tbl`, e.g. `1`, or the row is dropped) |
| 8 | 32 | u32 | `objective_count` | number of `PublicEventObjectiveOutcome` entries (`+0x40`) |
| 9 | objective_count x struct | PublicEventObjectiveOutcome[objective_count] | `objectives` | per-objective final `PublicEventStatus` (`*(+0x48)`, `47` bits each, `arObjectives` `{peoObjective, eStatus}`) |
| 10 | 32 | u32 | `reward_tier` | `PublicEventRewardTier` (`0` `None`, `1` `Bronze`, `2` `Silver`, `3` `Gold`) exported as `eRewardTier` in `FUN_14042d230` (`+0x50`) |
| 11 | 32 | u32 | `reward_type` | `PublicEventRewardType` (`0` `None`, `1` `Individual`, `2` `Speed`, `3` `Completion`, `4` `Nightmare`, `5` `Script`) exported as `eRewardType` in `FUN_14042d230` (`+0x54`; must be `!= 0` for `PublicEventStats.lua` to show medals and `OpenDungeonMedalsBtn`) |
| 12 | 3 x 32 | u32[3] | `reward_thresholds` | 12 raw bytes (`+0x58..+0x63`, `FUN_140337160`): Bronze, Silver, and Gold thresholds exported as `arRewardThresholds[1..3]` in `FUN_14042d230` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_14007bb80`), dispatch sequence (`FUN_140498a40` -> `FUN_1405f3b60` -> `FUN_1405f30a0` -> `FUN_14042d230`), `result` as `PublicEventParticipantRemoveReason` (`1 = CompleteSuccess`, `2 = CompleteFailure`), `PublicEventTeam.tbl` non-zero `team_id` gates (`FUN_140229540`), and `eRewardTier`, `eRewardType`, and `arRewardThresholds[1..3]` Lua table fields are `[code][table][lua]`-proven. See [public-events.md](../rules/public-events.md) for dungeon end-screen participant/stat requirements.
