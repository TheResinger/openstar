---
opcode: 0x085C
name: RuneSlotRerollRequest
direction: C2S
client_functions:
  write: FUN_1400a5780
  size: FUN_1400a5770
  sender: FUN_14051dc00 (ActionConfirmButton)
  uses: FUN_1400a74e0
status: derived
date: 2026-11-18
---

# 0x085C RuneSlotRerollRequest (C2S)

Requests rerolling the element (`microchip_type`) of an empty rune slot (`slot_index`) on an item (`item_guid`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 10+ Runecrafting): sent when clicking the 'Reroll Rune Slot' `ActionConfirmButton` (`FUN_14051dc00`), firing window event `RuneSlotRerolled`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | 64-bit unique item instance GUID (`+0x00`, verified in `world + 0xa0` via `FUN_1403acbb0`) |
| 1 | 32 | u32 | `slot_index` | 0-based empty rune slot index (`+0x08`, requires `*(item + 0xbc + slot_index * 4) == 0`) |
| 2 | 5 | bits | `microchip_type` | 5-bit target/reroll rune element (`+0x0c`, written via `FUN_1400a74e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64 + 32 + 5 = 101` bits `0x65` in `FUN_1400a5770` / `FUN_1400a5780`) and `ActionConfirmButton` sender `FUN_14051dc00` (`RuneSlotRerolled`) are `[code]`-proven.
