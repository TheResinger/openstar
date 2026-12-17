---
opcode: 0x06FF
name: PublicEventVoteTallied
direction: S2C
client_functions:
  read: FUN_14007c190
  handler: FUN_1405f5300 (world dispatcher case 0x1403edcd6)
status: derived
date: 2026-11-18
---

# 0x06FF PublicEventVoteTallied (S2C)

Increments the tally for `choice_index` on the matching `PublicEventVote.tbl` poll in `DAT_140c65980 + 0x30` and (when it is the front vote) fires Apollo event `PublicEventVoteTallied`.

**Where in the flow:** in world (Level 1+ Public Events / Adventures): live vote tally increment after [0x06EE PublicEventCastVote](0x06EE-PublicEventCastVote.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | 14-bit event/context ID matched against `*(vote + 0x08)` (`+0x00`) |
| 1 | 14 | bits | `vote_id` | `PublicEventVote.tbl` row ID matched against `**(vote + 0x00)` (`+0x04`) |
| 2 | 32 | u32 | `choice_index` | option index whose tally is incremented (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 14 + 32 = 60` bits) and `FUN_1405f5300` (`PublicEventVoteTallied`) are `[code][table]`-proven.
- 2026-12-17: the event fires when the matching vote is the front one or the list is empty, not for a later vote or a vote not listed (`FUN_1405f5300` counts the votes it passes).
