---
opcode: 0x085B
name: InstallRuneIntoSlotRequest
direction: C2S
client_functions:
  write: FUN_1400a5900
  size: FUN_1400a58e0
  sender: FUN_14059d250 (CraftingLib.InstallRuneIntoSlot)
  uses: FUN_14056afb0, FUN_1403af9e0
status: derived
date: 2026-11-18
---

# 0x085B InstallRuneIntoSlotRequest (C2S)

Requests socketing one or more runes (`Item2.tbl` IDs) into an item's rune slots by item GUID. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 10+ Runecrafting): sent when Lua calls `CraftingLib.InstallRuneIntoSlot(itemTarget, arRuneItemIds)` (`FUN_14059d250`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | 64-bit unique item instance GUID (`+0x00`, obtained via `item->vtbl[+0x30]()`) |
| 1 | 32 | u32 | `count` | number of rune slot entries in `rune_item_ids` (`+0x08`, validated `<= item_rune_slot_count`, max `8`) |
| 2 | count x 32 | u32[count] | `rune_item_ids` | raw block of `count x 4` bytes (`*(+0x10)`, `FUN_1403360d0`): per-slot `Item2.tbl` rune IDs (`0` = leave slot unchanged) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64 + 32 + 32 * count` bits in `FUN_1400a58e0` / `FUN_1400a5900`) and `CraftingLib.InstallRuneIntoSlot` (`FUN_14059d250`, checking empty target slot, rune compatibility via `FUN_14056afb0`, and uniqueness via `FUN_1403af9e0`) are `[code][lua]`-proven.
