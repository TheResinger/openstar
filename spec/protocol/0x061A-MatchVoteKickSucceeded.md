---
opcode: 0x061A
name: MatchVoteKickSucceeded
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: FUN_1405c1f60 (world dispatcher case 0x1403efbb5)
status: derived
date: 2026-11-18
---

# 0x061A MatchVoteKickSucceeded (S2C)

Empty S2C notice that an active match vote-kick passed, clearing `DAT_140c65b98 + 0x138/+0x140`, firing `MatchVoteKickEnd()`, and posting `'Vote kick succeeded.'` (`0x60351`).

**Where in the flow:** in world (Level 6+ matched instance): ends a vote started by [0x0614 MatchVoteKickBegin](0x0614-MatchVoteKickBegin.md) (accompanied by `0x0450`/`0x042D` with `VoteKicked = 6`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits via `FUN_14007d8e0`), `MatchVoteKickEnd` event, and `LocalizedText` `0x60351` (`'Vote kick succeeded.'`) in `FUN_1405c1f60` are `[code][lua][table]`-proven.
