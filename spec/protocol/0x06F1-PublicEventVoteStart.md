---
opcode: 0x06F1
name: PublicEventVoteStart
direction: S2C
client_functions:
  read: FUN_14007c120
  handler: FUN_1405f5170 (world dispatcher case 0x1403edcc7)
status: derived
date: 2026-11-18
---

# 0x06F1 PublicEventVoteStart (S2C)

Starts a new `PublicEventVote.tbl` poll (`can_vote = 1`, zeroed initial tallies, full `durationMS`) in `DAT_140c65980 + 0x30` and fires Apollo event `PublicEventInitiateVote`.

**Where in the flow:** in world (Level 1+ Public Events / Adventures): starts a player vote (answered by C2S [0x06EE PublicEventCastVote](0x06EE-PublicEventCastVote.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | 14-bit `PublicEvent.tbl` / context ID (`+0x00`, stored at `vote + 0x08`) |
| 1 | 14 | bits | `vote_id` | `PublicEventVote.tbl` row ID (`+0x04`, `maxid = 126`) |
| 2 | 14 | bits | `vote_context_id` | secondary 14-bit context ID (`+0x08`, stored at `vote + 0x0c`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 14 + 14 = 42` bits) and `FUN_1405f5170` (`PublicEventInitiateVote`) are `[code][table]`-proven.
- 2026-12-17: ignored when a vote with the same row, context and event is listed (`FUN_1405f5170`), or without a `PublicEventVote.tbl` row; the vote's start time (`vote + 0x14`) is the clock `DAT_140c636a8`, and `PublicEventInitiateVote` fires only when the list was empty.
