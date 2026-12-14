---
opcode: 0x0154
name: InstanceResetError
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef802)
  uses: FUN_1400ea3e0 (OnInstanceResetResult)
status: derived
date: 2026-11-18
---

# 0x0154 InstanceResetError (S2C)

Reports failure of an instance reset request by firing `OnInstanceResetResult(false)` (the shared `0x1403ef805` event tail jumped into by [0x0155 InstanceResetSingleResult](0x0155-InstanceResetSingleResult.md)).

**Where in the flow:** in world (Level 6+ Expedition / Level 10+ Dungeon): server failure reply to [0x0153 ResetSingleInstance](0x0153-ResetSingleInstance.md) or [0x07B4 ResetInstancesSlashRequest](0x07B4-ResetInstancesSlashRequest.md) (`InstanceSettings.lua:171` shows `ErrorWindow`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `error_or_portal_id` | 32-bit value (`+0x00`, unread by `0x1403ef802`; `[inferred]` error code or portal/world ID) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` via `FUN_14007ab50`) and inline handler `0x1403ef802` (`XOR R9D, R9D` -> `OnInstanceResetResult(false)` format `"b"`, `InstanceSettings.lua:171`) are `[code][lua]`-proven.
- Exact server value placed in the unread `u32` at `+0x00` is `[inferred]`.
