---
opcode: 0x06FD
name: PublicEventVoteEnd
direction: S2C
client_functions:
  read: FUN_14007c190
  handler: FUN_1405f53f0 (world dispatcher case 0x1403edce5)
status: derived
date: 2026-11-18
---

# 0x06FD PublicEventVoteEnd (S2C)

Removes a completed `PublicEventVote.tbl` poll from `DAT_140c65980 + 0x30` and (when it was the front/active vote) fires Apollo event `PublicEventVoteEnded(winningChoice)`.

**Where in the flow:** in world (Level 1+ Public Events / Adventures): concludes an active vote.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | 14-bit event/context ID matched against `*(vote + 0x08)` (`+0x00`) |
| 1 | 14 | bits | `vote_id` | `PublicEventVote.tbl` row ID matched against `**(vote + 0x00)` (`+0x04`) |
| 2 | 32 | u32 | `winning_choice` | winning option index passed to `PublicEventVoteEnded` (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 14 + 32 = 60` bits) and queue removal + `PublicEventVoteEnded` emission in `FUN_1405f53f0` are `[code][table]`-proven.
- 2026-12-17: the event fires when the matching vote was the front one or the list was empty; not for a later vote or a vote not listed (`FUN_1405f53f0` counts the votes it passes).
