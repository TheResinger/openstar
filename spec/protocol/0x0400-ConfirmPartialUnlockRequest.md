---
opcode: 0x0400
name: ConfirmPartialUnlockRequest
direction: C2S
client_functions:
  write: FUN_140088d70
  size: FUN_140088d60
  sender: FUN_1404528b0 (GameLib.ConfirmPartialUnlock)
status: derived
date: 2026-11-18
---

# 0x0400 ConfirmPartialUnlockRequest (C2S)

Confirms consuming an inventory item whose `GenericUnlockSet` contains some entries already unlocked by the player/account (`PartialUnlock`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: sent when UI Lua calls `GameLib.ConfirmPartialUnlock` (`FUN_1404528b0`) after the user accepts the partial-unlock confirmation dialog.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemLocation | `item_location` | 9-bit `location` + 32-bit `slot` (`41` bits via `FUN_1400a8c80`, taken from `item + 0x20` of the pending item `*(mgr + 0x18)`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemLocation`, 41 bits) and sender `FUN_1404528b0` (`ConfirmPartialUnlock`) are `[code][lua]`-proven.
