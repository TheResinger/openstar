---
opcode: 0x023B
name: PetFlairCleared
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: FUN_1403a96e0 (world dispatcher case 0x1403f0e88)
status: derived
date: 2026-11-18
---

# 0x023B PetFlairCleared (S2C)

Empty S2C notification that clears all unlocked pet/mount flair maps (`world + 0x7e68` and `world + 0x7ea8`) and fires Apollo event `PetFlairCleared`.

**Where in the flow:** in world: admin/reset trigger clearing client-cached unlocked pet/mount flairs.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`0` bits) and `FUN_1403a96e0` clearing `world + 0x7e68` / `world + 0x7ea8` and firing `PetFlairCleared` are `[code]`-proven.
