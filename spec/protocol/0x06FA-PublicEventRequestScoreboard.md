---
opcode: 0x06FA
name: PublicEventRequestScoreboard
direction: C2S
client_functions:
  write: FUN_14007c620
  size: FUN_14007c610
  sender: FUN_140689580 (PublicEvent:RequestScoreboard)
status: derived
date: 2026-11-18
---

# 0x06FA PublicEventRequestScoreboard (C2S)

Subscribes (`enable = 1`) or unsubscribes (`enable = 0`) the client to live scoreboard updates ([0x0130 PublicEventLiveStatsUpdate](0x0130-PublicEventLiveStatsUpdate.md)) for an active `PublicEvent.tbl` instance (`event + 0x1d8`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Public Events / Scoreboard UI): sent when Lua calls `PublicEvent:RequestScoreboard(bEnable)` (`FUN_140689580`) and the requested boolean differs from `event + 0x1d8`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `public_event_id` | `PublicEvent.tbl` row ID (`+0x00`, `event->vtable + 0x10`) |
| 1 | 1 | bool | `enable` | `1` = start streaming `0x0130` scoreboard updates, `0` = stop (`+0x04`, cached at `event + 0x1d8`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 1 = 15` bits `0x0f`), `PublicEvent:RequestScoreboard` Lua binding (`140c5ca20` -> `FUN_140689580`), and `event + 0x1d8` deduplication check are `[code][lua]`-proven.
