---
opcode: 0x06FE
name: PublicEventVoteSync
direction: S2C
client_functions:
  read: FUN_14007c200
  handler: FUN_1405f54c0 (world dispatcher case 0x1403edcf4)
  uses: FUN_14007a040, FUN_1405f4b60
status: derived
date: 2026-11-18
---

# 0x06FE PublicEventVoteSync (S2C)

Synchronizes an already-running `PublicEventVote.tbl` poll (current tallies, `can_vote` eligibility, and `elapsed_time_ms`) into `DAT_140c65980 + 0x30` (`FUN_1405f4b60`), firing `PublicEventInitiateVote` if the vote queue was empty. Like 0x06F1 it is ignored when a vote with the same row, context and event is listed, or without a `PublicEventVote.tbl` row.

**Where in the flow:** world entry / late join into an ongoing Public Event or Adventure vote.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | 14-bit event/context ID (`+0x00`, stored at `vote + 0x08`) |
| 1 | 14 | bits | `vote_id` | `PublicEventVote.tbl` row ID (`+0x04`, `maxid = 126`) |
| 2 | 14 | bits | `vote_context_id` | secondary 14-bit context ID (`+0x08`, stored at `vote + 0x0c`) |
| 3 | 32 | u32 | `tally_count` | number of `PublicEventVoteTally` entries (`+0x0c`) |
| 4 | tally_count x struct | PublicEventVoteTally[tally_count] | `tallies` | per-option vote counts (`*(+0x10)`, `64` bits each via `FUN_14007a040`); inserted into the vote's map at `vote + 0x18` keyed by choice, the first per choice kept |
| 5 | 1 | bool | `can_vote` | `1` if the local player has not yet voted (`+0x18`, stored at `vote + 0x10`, `PublicEvent.CanVote`) |
| 6 | 32 | u32 | `elapsed_time_ms` | milliseconds already elapsed (`+0x1c`; sets `vote + 0x14 = now_ms - elapsed_time_ms`, the clock `DAT_140c636a8`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_14007c200`) and vote state reconstruction in `FUN_1405f54c0` / `FUN_1405f4b60` are `[code][table][lua]`-proven.
- 2026-12-17: the stored offsets were swapped here before (`can_vote` is `vote + 0x10`, the start time `vote + 0x14`); `FUN_1405f4b60` writes `param_3[6]` to `+0x10` and `DAT_140c636a8 - param_3[7]` to `+0x14`, and `PublicEvent.CanVote` (`0x140689520`) reads `+0x10`.
