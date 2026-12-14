---
opcode: 0x0109
name: HazardNotify
direction: S2C
client_functions:
  read: FUN_14008ed20
  handler: FUN_1404a6560 (world dispatcher case 0x1403ef2c6)
  uses: FUN_1404a5f90
status: derived
date: 2026-11-18
---

# 0x0109 HazardNotify (S2C)

Transitions hazard UI state in `DAT_140c659a8` for one or all `Hazard.tbl` environmental hazards (radiation, heat, toxic water, breath, out-of-bounds), firing `HazardEnabled` / `HazardRemoved` and minimap unit events.

**Where in the flow:** in world (Level 1+): sent on entering, updating, or leaving a hazard volume (paired with [0x010A HazardStateUpdate](0x010A-HazardStateUpdate.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `hazard_id` | `Hazard.tbl` row ID (`+0x00`, `maxid = 171`; unused when `action == 3`) |
| 1 | 3 | bits | `action` | `0` = enable/notify (`HazardEnabled`, sound `0x6a`, tutorial `0x22`/`0x23`/`0x24`, `HazardShowMinimapUnit`), `1` = remove single hazard (`HazardRemoved`, `HazardRemoveMinimapUnit`, frees from `mgr+0x30`), `2` = schedule refresh (`FUN_1400a8020`), `3` = clear all active hazards (`FUN_1404a5f90`) (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 3 = 17` bits) and all 4 `action` branches (`0..3`) in `FUN_1404a6560` are `[code][table]`-proven.
