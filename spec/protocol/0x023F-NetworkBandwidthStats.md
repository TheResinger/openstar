---
opcode: 0x023F
name: NetworkBandwidthStats
direction: C2S
client_functions:
  write: FUN_14007d4a0
  size: FUN_14007c070
  sender: FUN_14053a000
status: derived
date: 2026-11-18
---

# 0x023F NetworkBandwidthStats (C2S)

Automatic 60-second client network telemetry report carrying current latency and per-minute sent/received byte rates. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: sent automatically every `60000` ms (`0xea60`) by the world tick (`FUN_14053a000`). Servers that do not collect telemetry may safely ignore it.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `latency_ms` | current connection ping (`+0x00`, `FUN_1403e7d10(world)`) |
| 1 | 32 | u32 | `bytes_sent_per_min` | outbound byte rate over the elapsed window (`+0x04`) |
| 2 | 32 | u32 | `bytes_recv_per_min` | inbound byte rate over the elapsed window (`+0x08`) |
| 3 | 32 | u32 | `flags` | reserved/zero (`+0x0c`, initialized to `0` in `FUN_14053a000`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`4 x u32` = 128 bits via `HardwareC` writer `FUN_14007d4a0`) and 60 s timer in `FUN_14053a000` are `[code]`-proven.
