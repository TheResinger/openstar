---
opcode: 0x06EE
name: PublicEventCastVote
direction: C2S
client_functions:
  write: FUN_14007c3d0
  size: FUN_14007c3c0
  sender: FUN_1405f4d60 (PublicEventsLib.CastVote FUN_140689480)
status: derived
date: 2026-11-18
---

# 0x06EE PublicEventCastVote (C2S)

Submits the local player's vote choice (`0..4`, the same 0-based `nChoice` Lua gets from `PublicEvent.GetActiveVote`) for the active `PublicEventVote.tbl` poll in `DAT_140c65980 + 0x30`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Public Events / Adventures): sent when UI Lua calls `PublicEvent.CastVote(nChoice)` (`FUN_140689480`, `nChoice` passed as is to `FUN_1405f4d60`, 0 for a non-number). `FUN_1405f4d60` sends only when the choice's `localizedTextIdOption0n` has text, and first clears the vote's `can_vote` (`vote + 0x10`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | 14-bit context/event ID (`+0x00`, copied from `*(vote + 0x08)`) |
| 1 | 14 | bits | `vote_id` | `PublicEventVote.tbl` row ID (`+0x04`, `**(vote + 0x00)`, `maxid = 126`) |
| 2 | 14 | bits | `vote_context_id` | secondary 14-bit context ID (`+0x08`, `*(vote + 0x0c)`) |
| 3 | 32 | u32 | `choice_index` | 0-based option index (`+0x0c`, `0..4`, validated that `option[choice_index]` exists) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 14 + 14 + 32 = 74` bits `0x4a`) and `PublicEvent.CastVote` (`FUN_140689480` -> `FUN_1405f4d60`) are `[code][table][lua]`-proven.
- 2026-12-17: the choice was described as `nChoice - 1` before; `FUN_140689480` passes the number unchanged, and `GetActiveVote` (`FUN_140688eb0`) gives `nChoice` as the 0-based option index. The library is `PublicEvent`, not `PublicEventsLib`.
