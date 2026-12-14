---
opcode: 0x0184
name: ItemFromSupplySatchel
direction: C2S
client_functions:
  write: FUN_140087bc0
  size: FUN_140087bb0
  senders: FUN_14041a050 (`Item:TakeFromSupplySatchel`), FUN_1406d50f0 (`DDSupplySatchelItem`)
status: verified
date: 2026-11-19
---

# 0x0184 ItemFromSupplySatchel (C2S)

Requests withdrawing `count` units of a tradeskill material from the supply satchel into an inventory container slot `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — taking materials out of the Supply Satchel via `Item:TakeFromSupplySatchel` or dragging `DDSupplySatchelItem` onto a bag slot `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `material_id` | `TradeskillMaterial.tbl` row ID (`+0x00`; `Item2 + 0x1C8` maps a material item to its row) `[code][table]` |
| 1 | 32 | u32 | `count` | quantity to withdraw (`+0x04`) `[code]` |
| 2 | struct | ItemLocation | `destination` | target `(location, slot)` dropped on, or `{location = 300, slot = 0xFFFFFFFF}` for auto-bag placement in `Item:TakeFromSupplySatchel` (`+0x08`, `FUN_1400a8c80`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **`Item:TakeFromSupplySatchel` (`FUN_14041a050`, `[code][lua]`):** invoked by double-clicking or clicking Take in `SupplySatchel.lua`. Reads the full 32-bit `item->tradeskillMaterialId` (`+0x1C8`, `1..378`), defaults `count` to the full stored satchel count (`world + 0x148 + 2 * material_id`) when no count argument is passed, sets `destination = {location = 300, slot = 0xFFFFFFFF}`, and sends the full 14-bit `material_id`.
- **`DDSupplySatchelItem` drag-and-drop 8-bit truncation bug (`FUN_14065d2f0` -> `FUN_1406d50f0`, `[code][table]`):** `Unit:GetSupplySatchelItems` (`FUN_14065d2f0`) packs each satchel slot's drag payload as `idLocation = (count << 16) | 0x0600 | (tradeskillMaterialId & 0xFF)`, and `FUN_1406d50f0` unpacks `material_id = idLocation & 0xFF` (`0..255`). Dragging any of the 39 `TradeskillMaterial.tbl` rows with `ID >= 256` (`256..378`) onto a bag slot sends `material_id & 0xFF` (or aborts if `FUN_1403acab0` finds no valid material at `ID & 0xFF`); `Item:TakeFromSupplySatchel` is unaffected.
- Expected server response: [0x0199 SupplySatchelCount](0x0199-SupplySatchelCount.md) updating the satchel count plus [0x0111 ItemAdd](0x0111-ItemAdd.md) or [0x017F ItemStackCount](0x017F-ItemStackCount.md) (`reason = 14` `MaterialBagConversion`) for the inventory item `[candidate]`.

## Evidence

- Registry entry: opcode 388 (`struct_size = 16`, `size = FUN_140087bb0`, `write = FUN_140087bc0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140087bb0`, `FUN_140087bc0`, `FUN_14041a050`, `FUN_1406d50f0`, `TradeskillMaterial.tbl`) matched the 87-bit (`14 + 32 + (9 + 32)`) layout and `{300, 0xFFFFFFFF}` auto-bag convention field-for-field. Promoted `status` from `derived` to `verified`.
