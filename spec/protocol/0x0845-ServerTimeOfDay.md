---
opcode: 0x0845
name: ServerTimeOfDay
direction: S2C
client_functions:
  read: FUN_140080bf0
  handler: 0x1403ec841
  uses: 0x1406f8540
status: derived
date: 2026-12-20
---

# 0x0845 ServerTimeOfDay (S2C)

Sets the world's clock: the time of day now, and how long a day lasts. The client then runs the clock by itself.

**Where in the flow:** in world. When and how often it is sent has not been captured.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `game_seconds` | seconds since midnight, of a day of 86400 (`world + 0x72c0` and, as the clock's base, `+0x72c4`) |
| 1 | 32 | u32 | `unknown_04` | stored at `world + 0x72d4`; no reader found |
| 2 | 32 | u32 | `day_length_seconds` | how many real seconds a day lasts (`world + 0x72c8`) |

Types: `u32` = 32-bit unsigned integer.

## What the client does with it

The handler (`0x1403ec841`, a case of the world's dispatcher) keeps the rate `86400 / day_length_seconds` (`+0x72cc`)
and the time it arrived (`+0x72d0`). Every world frame (`FUN_1403e85d0`) then computes

```
time_of_day = fmod((now_ms - arrived_ms) * rate * 0.001 + base, 86400)
```

Before the first one, the base is 0, the rate 1 and the day 86400 seconds long.

The same frame gives the time, truncated to whole seconds, to the world's scene (`world + 0x7248`, vtable `+0x70`,
at `0x1403e85d0`'s decompiled line 328), which samples the sky's light and the place and tint of each sky model
at it: the sky follows this clock. `[code]` for the call; that the slot is the one `SetMapTimeOfDay` reaches is
**PROVISIONAL** (not traced).

`GameLib.GetWorldTimeOfDay` (`0x1406f8540`) returns this time. It also picks between the zones' day and night ambience
([audio.md](../rules/audio.md) §7.5).

## Confidence and open questions

- The three fields' order and width, and the clock, are `[code]`-proven. What the second one is for is not known.
- Not yet checked against a capture.
