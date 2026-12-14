---
opcode: 0x0100
name: CountdownTimer
direction: S2C
client_functions:
  read: FUN_14008e6d0
  handler: FUN_1403cb990 (world dispatcher case 0x1403ed2ad)
  uses: FUN_1406077d0, FUN_1406078a0 (CountdownTick)
status: derived
date: 2026-11-18
---

# 0x0100 CountdownTimer (S2C)

Starts or cancels a client-side 1-second pull/ready countdown timer (`world + 0x7078`, `GameFormula.tbl` row `183` = `10000` ms) that emits `CountdownTick(strMessage)`.

**Where in the flow:** in world (Level 2+ Party / Raid / Match): server broadcast starting (`active = 1`) or canceling (`active = 0`) a synchronized countdown (`FloatText.lua` `OnCountdownTick`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `active` | `1` to start/restart the countdown timer at `world + 0x7078` (`FUN_1406077d0`), `0` to cancel and free it (`+0x00`) |
| 1 | 8 | u8 | `reason_or_value` | stored as `u32` at `world + 0x1b6c` (`+0x04`, `FUN_14006be30`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`1`-bit `active` + `8`-bit `u8` via `FUN_14008e6d0`), `GameFormula.tbl` ID `183` (`10000` ms duration, `1000` ms tick in `FUN_1406077d0`), and `CountdownTick(strMessage)` emission are `[code][lua][table]`-proven.
- Exact server values sent in `reason_or_value` (`world + 0x1b6c`) are `[inferred]` (countdown kind/duration override).
