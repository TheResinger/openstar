---
opcode: 0x0130
name: PublicEventLiveStatsUpdate
direction: S2C
client_functions:
  read: FUN_14007bde0
  handler: 0x1403ef545 -> vtable+0x118 (FUN_1405f3870)
  uses: FUN_140498a40, FUN_14007b9e0, FUN_14007ba50
status: derived
date: 2026-11-18
---

# 0x0130 PublicEventLiveStatsUpdate (S2C)

Updates the live team and participant scoreboard tables (`event + 0x1b0` and `event + 0x1c0`) for an active `PublicEvent.tbl` (`vtable + 0x118 = FUN_1405f3870`), sent while the player has subscribed via [0x06FA PublicEventRequestScoreboard](0x06FA-PublicEventRequestScoreboard.md).

**Where in the flow:** in world (Level 1+ Public Events / Battlegrounds / Adventures): live scoreboard refresh.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | `PublicEvent.tbl` row ID (`+0x00`, resolved via `FUN_140498a40`) |
| 1 | 32 | u32 | `team_count` | number of `PublicEventTeamStats` entries (`+0x04`) |
| 2 | team_count x struct | PublicEventTeamStats[team_count] | `teams` | per-team live stats (`*(+0x08)`, `FUN_14007b9e0`) |
| 3 | 32 | u32 | `participant_count` | number of `PublicEventParticipantStats` entries (`+0x10`) |
| 4 | participant_count x struct | PublicEventParticipantStats[participant_count] | `participants` | per-participant live stats (`*(+0x18)`, `FUN_14007ba50`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_14007bde0`) and `vtable + 0x118` (`FUN_1405f3870`) updating team (`+0x1b0`) and participant (`+0x1c0`) arrays are `[code][table]`-proven.
