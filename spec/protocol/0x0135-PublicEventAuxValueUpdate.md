---
opcode: 0x0135
name: PublicEventAuxValueUpdate
direction: S2C
client_functions:
  read: FUN_14007a220
  handler: 0x1403ef3a5 -> vtable+0x108 (FUN_1405f3740)
  uses: FUN_140498a40, FUN_1405f4230, FUN_1405f7a10
status: derived
date: 2026-11-21
---

# 0x0135 PublicEventAuxValueUpdate (S2C)

Updates `joined_team_participant_count` (`event + 0xe8`) on an active `PublicEvent.tbl` instance (`vtable + 0x108 = FUN_1405f3740`), read via `event->vtable + 0xf8` (`FUN_1405f4230`) when `event.joined_team_id == objective.publicEventTeamId` to multiply `PublicEventObjective.count` on `Turnstile` (`publicEventObjectiveTypeEnum == 19`) objectives when `state.required_count == 0` (`FUN_1405f7a10`). Note: `ParticipantsInTriggerVolume` (`type == 6`, e.g. `PEO 540`) does **not** read `0x0135`; its required count comes from `state.required_count` (`FUN_1405f7b10`) or static `PublicEventObjective.count`.

**Where in the flow:** in world (Level 1+ Public Events): sent when party/team participant count changes in an event containing `Turnstile` gather objectives.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | `PublicEvent.tbl` row ID (`+0x00`, resolved via `FUN_140498a40`) |
| 1 | 32 | u32 | `joined_team_participant_count` | participant count on the local player's team stored at `event + 0xe8` (`+0x04`, read by `FUN_1405f4230` -> `FUN_1405f7a10` `GetRequiredCount` for `Turnstile`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 32 = 46` bits), `FUN_1405f3740` writing `*(u32*)(event + 0xe8) = msg[1]`, and `FUN_1405f4230` (`event->vtable + 0x180`) multiplying `Turnstile` (`type == 19`) required counts in `FUN_1405f7a10` are `[code][table][lua]`-proven.
