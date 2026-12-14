---
opcode: 0x0112
name: PublicEventJoin
direction: S2C
client_functions:
  read: FUN_14007b620
  handler: 0x1403ef3d5 -> vtable+0xd8 (FUN_1405f2ae0)
  uses: FUN_140498a40, FUN_14007b490, FUN_1405f6e70, FUN_1405f82d0, FUN_1405f2130
status: derived
date: 2026-11-21
---

# 0x0112 PublicEventJoin (S2C)

Joins and activates a `PublicEvent.tbl` instance on the client (`event + 0x18 = 1`), initializing its team, timer, full `PublicEventObjectiveEntry[]` list, `WorldLocation2.tbl` markers, reward type & Bronze/Silver/Gold thresholds, and active `WorldZone.tbl` ID (`vtable + 0xd8 = FUN_1405f2ae0`).

**Where in the flow:** in world (Level 1+ Public Events): sent when the player enters or joins an active Public Event (including world bosses, holdouts, adventures, dungeons, and battlegrounds). For cooperative PvE events and 5-player dungeons, `joined_team_id` **must** be `1` (`PublicEventTeam.tbl` `'Public Team'`, never `0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | `PublicEvent.tbl` row ID (`+0x00`, `maxid = 609`, resolved via `FUN_140498a40`) |
| 1 | 14 | bits | `joined_team_id` | `PublicEventTeam.tbl` ID stored at `event + 0xb8` (`+0x04`, `PublicEvent:GetJoinedTeam`; must match `PublicEventObjective.publicEventTeamId` — `1` in cooperative PvE/dungeons — for `GetDescription`, `GetMyStats`, `Turnstile`, and `0x00D6` to work) |
| 2 | 32 | u32 | `elapsed_time_ms` | elapsed ms subtracted from `now_ms` into `event + 0x20` (`+0x08`, `PublicEvent:GetElapsedTime`) |
| 3 | 1 | bool | `timer_paused` | 1-bit pause flag stored at `event + 0x1c` (`+0x0c`; when `1`, records pause timestamp at `event + 0x24` and also causes `PublicEventObjective:IsBusy` `FUN_1405f7760` to return `true`) |
| 4 | 32 | u32 | `objective_count` | number of `PublicEventObjectiveEntry` snapshots (`+0x10`) |
| 5 | objective_count x struct | PublicEventObjectiveEntry[objective_count] | `objectives` | initial active objectives (`*(+0x18)`, `FUN_14007b490`; also fires `PublicEventObjectiveJoinedMessage` if any active entry has `localizedTextIdParticipantAdd != 0`) |
| 6 | 32 | u32 | `location_count` | number of event-level `WorldLocation2.tbl` IDs (`+0x20`) |
| 7 | location_count x 32 | u32[location_count] | `location_ids` | raw block of `location_count x 4` bytes (`*(+0x28)`, `FUN_140337160`) |
| 8 | 32 | u32 | `reward_type` | `PublicEventRewardType` (`0` `None`, `1` `Individual`, `2` `Speed`, `3` `Completion`, `4` `Nightmare`, `5` `Script`) stored at `event + 0x88` (`+0x30`, `vtable + 0xa8` `FUN_1405f6e70` -> `PublicEvent:GetRewardType` `FUN_14068b8d0`) |
| 9 | 3 x 32 | u32[3] | `reward_thresholds` | 12 raw bytes stored into `event + 0x8c..+0x97` (`+0x34..+0x3f`, `FUN_140337160`): Bronze, Silver, and Gold thresholds (`vtable + 0xa0` `FUN_1405f82d0` -> `PublicEvent:GetRewardThreshold` `FUN_14068b990`) |
| 10 | 14 | bits | `world_zone_id` | `WorldZone.tbl` ID stored at `event + 0x1f0` (`+0x40`, read by `ShowHintArrow` `FUN_1405f2130` and `PublicEventObjective:GetLocations` `FUN_14068f2f0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_14007b620`) and every field assignment in `FUN_1405f2ae0` (`joined_team_id`, `elapsed_time_ms`, `timer_paused`, `objectives`, `location_ids`, `reward_type` at `event + 0x88`, `reward_thresholds[3]` at `event + 0x8c..+0x94`, and `world_zone_id` at `event + 0x1f0`) are `[code][table][lua]`-proven. See [public-events.md](../rules/public-events.md) for ordering against [0x00F1 WorldSettings](0x00F1-WorldSettings.md) and comparison with sending [0x0132 PublicEventObjectiveSnapshot](0x0132-PublicEventObjectiveSnapshot.md) packets after an empty `0x0112`.
