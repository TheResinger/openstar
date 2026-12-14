---
opcode: 0x085A
name: RuneSlotClearRequest
direction: C2S
client_functions:
  write: FUN_1400a5550
  size: FUN_1400a5540
  sender: FUN_14051e580 (ActionConfirmButton)
status: derived
date: 2026-11-18
---

# 0x085A RuneSlotClearRequest (C2S)

Requests removing an installed rune from slot `0..7` of an item (`item_guid`), specifying whether to extract/save the rune and whether to pay with Service Tokens. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 10+ Runecrafting): sent when clicking the 'Clear/Extract Rune' `ActionConfirmButton` (`FUN_14051e580`), firing window event `RuneSlotCleared` (`"ibb"`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | 64-bit unique item instance GUID (`+0x00`, verified in `world + 0xa0` via `FUN_1403acbb0`) |
| 1 | 32 | u32 | `slot_index` | 0-based rune slot index (`+0x08`, validated `< 8` with non-zero rune at `item + 0xbc + slot_index * 4`) |
| 2 | 1 | bool | `save_rune` | first boolean option (`+0x0c`, passed as first `'b'` arg of `RuneSlotCleared`; `1` = extract/save rune to inventory, `0` = destroy rune) |
| 3 | 1 | bool | `use_service_tokens` | second boolean option (`+0x10`, `FUN_1400a7250`, passed as second `'b'` arg of `RuneSlotCleared`; `1` = pay extraction cost with Service Tokens) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64 + 32 + 1 + 1 = 98` bits `0x62` in `FUN_1400a5540` / `FUN_1400a5550`), `< 8` occupied-slot validation, and `ActionConfirmButton` sender `FUN_14051e580` (`RuneSlotCleared` `"ibb"`) are `[code]`-proven.
- Note: the relative ordering of the two 1-bit flags (`save_rune` at `+0x0c` vs `use_service_tokens` at `+0x10`) is `[inferred]` from `ActionConfirmButton` layout (`+0x1c` mode flag before `+0x20` service-token payment flag).
