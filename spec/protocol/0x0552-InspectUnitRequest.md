---
opcode: 0x0552
name: InspectUnitRequest
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_140661cd0 (Unit:Inspect), FUN_14063f2b0 (/inspect)
status: derived
date: 2026-11-18
---

# 0x0552 InspectUnitRequest (C2S)

Requests inspecting another player unit's equipped items. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Gear Inspect): sent when Lua calls `unit:Inspect()` (`FUN_140661cd0`) or the player runs `/inspect` (`FUN_14063f2b0`); server responds with [0x0553 InspectUnitResponse](0x0553-InspectUnitResponse.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `target_unit_id` | world unit ID of the unit to inspect (`+0x00`, `*(unit + 0x08)`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`-bit `u32` via `FUN_14007d000` / `FUN_14007d010`) and both senders (`Unit:Inspect` `FUN_140661cd0` and `/inspect` `FUN_14063f2b0`) are `[code][lua]`-proven.
