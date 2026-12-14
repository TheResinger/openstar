---
opcode: 0x014D
name: RepairItemCompleted
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ed28c)
  uses: FUN_1400ea3e0 (RepairItemCompleted)
status: derived
date: 2026-11-18
---

# 0x014D RepairItemCompleted (S2C)

Empty S2C confirmation that an item durability repair operation completed (`RepairItemCompleted()`).

**Where in the flow:** in world (Level 1+ Vendor Repair): server acknowledgement following [0x014C VendorRepair](0x014C-VendorRepair.md) / `0x014B`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits via `FUN_14007d8e0`) and inline handler `0x1403ed28c` (`RepairItemCompleted`, no args) are `[code]`-proven.
