---
opcode: 0x0257
name: CostumeSaveResult
direction: S2C
client_functions:
  read: FUN_1400a44f0
  handler: 0x1403eddd2 (inline in FUN_1403ec6a0 -> FUN_1400ea3e0)
status: derived
date: 2026-11-18
---

# 0x0257 CostumeSaveResult (S2C)

Reports the result of saving/dyeing a Holo-Wardrobe or mannequin costume ([0x0255 CostumeSaveRequest](0x0255-CostumeSaveRequest.md)), firing Apollo event `CostumeSaveResult(costume_scope, costume_index, result)`.

**Where in the flow:** in world (Level 1+ Holo-Wardrobe): server response to [0x0255 CostumeSaveRequest](0x0255-CostumeSaveRequest.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | s32 | `costume_index` | 0-based costume index (`+0x00`, passed as arg 2 of `CostumeSaveResult`) |
| 1 | 2 | bits | `costume_scope` | `0` = character costume, `1` = housing mannequin (`+0x04`, passed as arg 1 of `CostumeSaveResult`) |
| 2 | 4 | bits | `result` | 4-bit `CostumesLib.CostumeSaveResult` code (`+0x08`, passed as arg 3 of `CostumeSaveResult`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32 + 2 + 4 = 38` bits via `FUN_1400a44f0`) and inline dispatcher `0x1403eddd2` firing `CostumeSaveResult(msg[1], msg[0], msg[2])` (`"iii"`) are `[code]`-proven (note that the Lua event argument order swaps `costume_scope` before `costume_index`).
- Unproven: exact numeric enum labels of the 4-bit `result` field.
