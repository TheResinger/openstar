---
opcode: 0x0240
name: ClientFramePerformanceStats
direction: C2S
client_functions:
  write: FUN_14007d230
  size: FUN_14007d220
  sender: FUN_140539860
status: derived
date: 2026-11-18
---

# 0x0240 ClientFramePerformanceStats (C2S)

Periodic client frame-rate / hitch telemetry report paired with the local player's current world coordinates. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: sent periodically by `FUN_140539860` when frame-telemetry sampling (`config[0x1ef]`) is enabled.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `window_avg_metric` | truncated integer frame metric over the sample window (`+0x00`) |
| 1 | 32 | u32 | `window_peak_metric` | truncated integer peak/min frame metric (`+0x04`) |
| 2 | 32 | f32 | `pos_x` | local player X coordinate (`+0x08`, `player_unit + 0xf70`) |
| 3 | 32 | f32 | `pos_y` | local player Y coordinate (`+0x0c`, `player_unit + 0xf74`) |
| 4 | 32 | f32 | `pos_z` | local player Z coordinate (`+0x10`, `player_unit + 0xf78`) |
| 5 | 32 | f32 | `facing_yaw` | local player yaw or auxiliary float (`+0x14`, `FUN_14006bd80`) |
| 6 | 32 | u32 | `session_avg_metric` | cumulative session integer frame metric (`+0x18`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`2 x u32` + `4 x f32` + `u32` = 224 bits `0xe0`) and sender `FUN_140539860` are `[code]`-proven.
