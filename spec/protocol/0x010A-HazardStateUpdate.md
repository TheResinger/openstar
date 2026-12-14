---
opcode: 0x010A
name: HazardStateUpdate
direction: S2C
client_functions:
  read: FUN_1400ab260
  write: FUN_1400ab180 (uncalled)
  size: FUN_1400ab150
  handler: FUN_1404a63a0 (world dispatcher case 0x1403ef2b7)
status: derived
date: 2026-11-18
---

# 0x010A HazardStateUpdate (S2C)

Inserts or updates one or more active environmental hazard meter records (`HazardStateEntry[]`) in `DAT_140c659a8 + 0x30`.

**Where in the flow:** in world (Level 1+): sent when hazard exposure meters tick or initialize (UI notifications triggered via [0x0109 HazardNotify](0x0109-HazardNotify.md) or hazard manager polling).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `HazardStateEntry` records (`+0x00`) |
| 1 | count x struct | HazardStateEntry[count] | `entries` | active hazard state records (`*(+0x08)`, `200` bits each via `FUN_1400aaff0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `HazardStateEntry[count]`, `200` bits per entry) and `FUN_1404a63a0` storage into `DAT_140c659a8 + 0x30` are `[code]`-proven; C2S writer `FUN_1400ab180` has zero xrefs.
- Unproven: exact meanings of the trailing boolean flags `flag_24..flag_30` inside `HazardStateEntry`; marked `[inferred]`.
