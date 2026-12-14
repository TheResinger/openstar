---
opcode: 0x0555
name: InstanceSetBusy
direction: S2C
client_functions:
  read: FUN_1400807f0
  handler: 0x1403f1065 (inline in FUN_1403ec6a0 -> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x0555 InstanceSetBusy (S2C)

Updates the client's instance/encounter busy lock (`world + 0x1b84`), fires Apollo event `InstanceSetBusy`, and marks action state dirty (`world + 0x6f98 = 1`, which gates actions such as gear swap/repair during active boss encounters).

**Where in the flow:** in world (Level 6+ Expeditions / Dungeons / Instances): sent when an instance boss encounter enters or leaves combat/busy lock.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `is_busy` | `1` = instance encounter is busy, `0` = not busy (`+0x00`, stored at `world + 0x1b84`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`1`-bit `bool` via `FUN_1400807f0`), `world + 0x1b84` update, `world + 0x6f98 = 1` dirty flag, and `InstanceSetBusy` emission at `0x1403f1065` are `[code]`-proven.
