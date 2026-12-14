---
opcode: 0x0859
name: RuneSlotAddRequest
direction: C2S
client_functions:
  write: FUN_1400a53c0
  size: FUN_1400a53b0
  sender: FUN_14051ed80 (ActionConfirmButton)
  uses: FUN_1400a74e0, FUN_14040f320
status: derived
date: 2026-11-18
---

# 0x0859 RuneSlotAddRequest (C2S)

Requests unlocking/adding an extra rune slot on an item identified by its 64-bit item GUID, optionally specifying a chosen 5-bit rune element (`microchip_type`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 10+ Runecrafting): sent when clicking the 'Add Rune Slot' `ActionConfirmButton` (`FUN_14051ed80`), firing window event `RuneSlotAdded`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | 64-bit unique item instance GUID (`+0x00`, resolved in `world + 0xa0` via `FUN_1403acbb0`) |
| 1 | 1 | bool | `has_chosen_type` | `1` when the item's quality/rules (`(FUN_14040f320() - 1) < 6`) allow choosing the new slot's rune element (`+0x08`) |
| 2 | 5 | bits | `microchip_type` | chosen 5-bit rune element/type (`+0x0c`, written via `FUN_1400a74e0`; ignored by UI when `has_chosen_type == 0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64 + 1 + 5 = 70` bits `0x46` in `FUN_1400a53b0` / `FUN_1400a53c0`) and `ActionConfirmButton` sender `FUN_14051ed80` (`RuneSlotAdded`) are `[code]`-proven.
