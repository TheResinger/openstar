---
opcode: 0x013A
name: PublicEventTeamChange
direction: S2C
client_functions:
  read: FUN_14007a4d0
  handler: 0x1403ef515 -> vtable+0x130 (FUN_1405f3c50)
  uses: FUN_140498a40
status: derived
date: 2026-11-18
---

# 0x013A PublicEventTeamChange (S2C)

Changes the local player's assigned `PublicEventTeam.tbl` ID (`event + 0xb8`) in an active `PublicEvent.tbl` (`vtable + 0x130 = FUN_1405f3c50`), refreshing team-filtered objectives (`PublicEventObjectiveUpdate`).

**Where in the flow:** in world (Level 1+ Public Events / PvP): team assignment or team swap.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | `PublicEvent.tbl` row ID (`+0x00`, resolved via `FUN_140498a40`) |
| 1 | 14 | bits | `team_id` | new `PublicEventTeam.tbl` row ID stored at `event + 0xb8` (`+0x04`, `PublicEvent:GetJoinedTeam`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 14 = 28` bits) and `FUN_1405f3c50` updating `event + 0xb8` and refreshing team-flagged objectives are `[code][table][lua]`-proven.
