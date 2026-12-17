---
opcode: 0x056B
name: ItemInstanceData
direction: S2C
client_functions:
  read: FUN_1400a3ce0
  handler: FUN_1403b85a0 (world dispatcher case 0x1403eef72)
  uses: FUN_14056a430 (rebuild item instance data)
status: derived
date: 2026-11-19
---

# 0x056B ItemInstanceData (S2C)

Replaces three per-instance packed words on an item (`item + 0xE0`, `item + 0xDC`, `item + 0xB0`, corresponding to `ItemRecord.unknown_38`, `rune_layout`, `unknown_28`), rebuilds its derived instance data (`FUN_14056a430`), and fires `ItemModified(item)` `[code]`.

**Where in the flow:** in world: an item's dyes, rune-socket layout, or random-stat roll is modified in place `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | target item instance GUID (`+0x00`, looked up via `FUN_1403acbb0`) `[code]` |
| 1 | 64 | u64 | `unknown_8` | packed dye data stored at `item + 0xE0` (`+0x08`, `ItemRecord.unknown_38`; unpacked in `FUN_14056a430` as a 4-bit mask + `3 x 10`-bit dye IDs, upper 30 bits unread) `[code][unproven]` |
| 2 | 32 | u32 | `rune_layout` | packed rune layout stored at `item + 0xDC` (`+0x10`, `ItemRecord.rune_layout`; unpacked in `FUN_14056a430`: bits 0-2 bonus slots, 3-5 added slots, bit 6 a flag, bits 7-30 the eight 3-bit socket types; see `_STRUCTS.md`) `[code]` |
| 3 | 64 | u64 | `unknown_18` | packed per-instance stat/special roll stored at `item + 0xB0` (`+0x18`, `ItemRecord.unknown_28`; low 56 bits + top 8 bits unpacked in `FUN_14056a430`) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403b85a0` writes the three fields to `item + 0xE0`, `item + 0xDC`, and `item + 0xB0`, runs `FUN_14056a430`, and fires Apollo event `ItemModified(item)` (`"O"`) on success `[code]`.

## Evidence

- Registry entry: opcode 1387 (`struct_size = 32`, `read = FUN_1400a3ce0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a3ce0`, `FUN_1403ec6a0` at `0x1403eef72`, `FUN_1403b85a0`, `FUN_14056a430`) matched all 4 wire fields (`64 + 64 + 32 + 64 = 224` bits) field-for-field and documented the bit-level unpacking of `unknown_8`, `unknown_10`, and `unknown_18` in `FUN_14056a430`. Kept `status: derived` because sub-field semantics within the packed words remain partially `[unproven]`. The rune layout's fields were read from `FUN_14056a430`, `FUN_14040cf90`, `FUN_14040efb0` and the runecrafting natives (`FUN_14059ccb0`, `FUN_14059d250`, `FUN_14059d130`); the codec in `crates/wire` (imported) still names it `unknown_10`.
