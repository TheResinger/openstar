---
opcode: 0x056D
name: ItemSlotValues
direction: S2C
client_functions:
  read: FUN_1400a3e40
  handler: world dispatcher case 0x1403eef96 -> FUN_14056aba0
  uses: FUN_14056a430
status: derived
date: 2026-11-19
---

# 0x056D ItemSlotValues (S2C)

Replaces an item's packed rune-socket layout (`item + 0xDC`, `ItemRecord.unknown_30`) and socketed value list (`item + 0xBC..+0xDB`, `ItemRecord.unknown_88`), rebuilds the item (`FUN_14056a430`), and fires `ItemModified(item)` `[code]`.

**Where in the flow:** in world: an item's rune/sigil slots or socketed runes are modified in place `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | target item instance GUID (`+0x00`, looked up via `FUN_1403acbb0`) `[code]` |
| 1 | 32 | u32 | `unknown_8` | packed rune-socket layout stored at `item + 0xDC` (`+0x08`, `ItemRecord.unknown_30`: `3`b + `3`b + `1`b + `8 x 3`b socket types) `[code][unproven]` |
| 2 | 4 | bits | `value_count` | number of `values` (`+0x0C`, `FUN_14006be30`, `0..8` -> `item + 0xB8`) `[code]` |
| 3 | value_count x 32 | u32[value_count] | `values` | raw `value_count x 4` bytes (`*(+0x10)`, `FUN_140337160` -> `item + 0xBC..+0xDB`, socketed rune/microchip IDs) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_14056aba0` updates `item + 0xDC` and `item + 0xB8..+0xDB`, runs `FUN_14056a430`, and fires Apollo event `ItemModified(item)` (`"O"`) when the rebuild succeeds `[code]`.

## Evidence

- Registry entry: opcode 1389 (`struct_size = 24`, `read = FUN_1400a3e40`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a3e40`, `FUN_1403ec6a0` at `0x1403eef96`, `FUN_14056aba0`, `FUN_14056a430`) matched all 4 wire fields field-for-field. Kept `status: derived` because the low 7 flag bits inside `unknown_8` (`item + 0xDC`) remain `[unproven]`.
