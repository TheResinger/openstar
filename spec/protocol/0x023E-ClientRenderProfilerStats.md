---
opcode: 0x023E
name: ClientRenderProfilerStats
direction: C2S
client_functions:
  write: FUN_14007d3f0
  size: FUN_14007c080
  sender: FUN_140539b50
status: derived
date: 2026-11-18
---

# 0x023E ClientRenderProfilerStats (C2S)

Sends eight 32-bit IEEE floats of client render/subsystem timing metrics on a 15-second cadence when profiling is active. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: sent every `15000` ms (`0x3a98`) by `FUN_140539b50` when profiler sampling is active.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 x 32 | f32[8] | `metrics` | eight 32-bit float timing samples (`+0x00..+0x1f`, written via eight `FUN_14006bd80` calls) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`8 x f32` = 256 bits `0x100`) and 15 s sampler `FUN_140539b50` are `[code]`-proven.
