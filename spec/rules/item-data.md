---
title: The Item library, Game.ItemData and the item record
status: derived
date: 2026-12-14
client_functions:
  - FUN_140413a20
  - FUN_140415d60
  - FUN_140416000
  - FUN_140416080
  - FUN_140417470
  - FUN_1404174f0
  - FUN_140417570
  - FUN_1404175f0
  - FUN_140417660
  - FUN_1404177b0
  - FUN_140417bf0
  - FUN_140417c90
  - FUN_140417f60
  - FUN_1404184e0
  - FUN_140418a50
  - FUN_140418b40
  - FUN_1404190f0
  - FUN_1404199c0
  - FUN_14041a1d0
  - FUN_14041afd0
  - FUN_14041b050
  - FUN_14041ba30
  - FUN_14041bab0
  - FUN_14041bbb0
  - FUN_1403b5360
  - FUN_1403b5400
  - FUN_14040c610
  - FUN_1404445d0
---

# The Item library, `Game.ItemData` and the item record

How the client's `Item` Lua library describes an item: the record it builds from `Item2.tbl`, the userdata the
scripts hold, and the getters over both. Prices, durability cost and item power are in `money-and-loot.md` §2 and
§4. Implemented in `crates/lua/src/item.rs`.

## 1. The library `[code]`

`Item` is a preloaded library (`FUN_140413a20`). Its methods table (`0x140c58c00`, 79 methods) is both the
`Game.ItemData` metatable's `__index` and the library's own `__index`, so `Item.GetName(id)` works like
`item:GetName()`. The metatable "Game.ItemData" has `__eq` (`0x1404177b0`) and `__gc` (`0x140415f60`).

Library functions:

| Function | Address | Behaviour |
|---|---|---|
| `isInstance` | `0x1404175f0` | the value refers to an item instance (`+0x00 != 0`) |
| `isData` | `0x140417470` | it has item data (`+0x4a0 != 0`) |
| `isModdableData` | `0x1404174f0` | it has the levels block (`+0x498`) |
| `isRuneData` | `0x140417570` | it has rune data (`+0x4a4`) |
| `GetDataFromId(id)` | `0x140416000` | a data reference, nil for an unknown id |
| `GetItemFromInventoryLoc(id)` | `0x140416080` | the instance at location `id >> 8 & 0xff`, slot `id & 0xff`, looked up in containers `0, 1, 2, 10, 5, 8, 9`; nothing when empty |
| `GetPropertyName(id)` | `0x1404190f0` | `UnitProperty2.localizedTextId` (`+0x1c`) as text; nil for a negative or unknown id |
| `GetVirtualItems`, `CanCombineInEldanForge` | `0x1404165e0`, `0x140417300` | not read |

Enums: `CodeEnumItem2Category`, `CodeEnumItem2Family`, `CodeEnumItemDetailedTooltip`, `CodeEnumItemQuality`,
`CodeEnumItemType` (1 `ArmorArcaneChest` .. 496 `Toy`), `CodeEnumItemUpdateReason`, `CodeEnumLootItemType`,
`CodeEnumRuneType`.

## 2. `Game.ItemData` `[code]`

The userdata is a pointer to a 0x4c0-byte reference (`FUN_140415d60`):

| Offset | Content |
|---|---|
| `+0x000` | the item instance, for one of the player's items |
| `+0x008` | the item record (§3), valid when `+0x4a0 != 0` |
| `+0x020` | the levels block (0x138 bytes, valid when `+0x498 != 0`) |
| `+0x2e8` | rune data (valid when `+0x4a4 != 0`) |

An instance reference gets its record from the instance (`FUN_140413520`). Every getter also accepts an item id
as its first argument: `FUN_140417bf0` resolves either to the record, `FUN_140417c90` to the levels block.

`__eq`: two instance references are equal when they name the same instance; an instance never equals a data
reference; two data references compare by item id.

## 3. The item record (`FUN_1404445d0`, 0x1f0 bytes) `[code][table]`

| Offset | Value |
|---|---|
| `+0x000` | `Item2.ID` |
| `+0x140` / `+0x144` / `+0x148` | the `Item2Family`, `Item2Type`, `Item2Category` row ids |
| `+0x14c` | `Item2.flags` |
| `+0x150` | `Item2.bindFlags` |
| `+0x154` | `Item2Type.flags \| Item2Category.flags \| Item2Family.flags` (`0x10004` for a template item) |
| `+0x158` | `Item2.itemQualityId` |
| `+0x15c` | `Item2.requiredLevel`, or `1` when it is `0` or `Item2.flags & 1` |
| `+0x160` | `Item2.powerLevel` |
| `+0x164` | `Item2.requiredItemLevel` (`puVar4[0x11]` in `FUN_1404445d0`; a crafted item's power core cap, `FUN_14059c630`) |
| `+0x17c` | the type's `ItemSlot` id when `+0x154 & 0x400`, else `0` |
| `+0x180` | `ItemSlot.equippedSlotFlags \| Item2.equippedSlotFlags` |
| `+0x1a0` | `Item2.maxStackCount`, see below |
| `+0x1a4` | `Item2.maxCharges` |
| `+0x1dc` | `Item2.localizedTextIdName` |
| `+0x1e8` | `Item2.buttonIcon` |

`maxStackCount` becomes `1` when both it and `maxCharges` are above 1, and when the kinds allow neither stacking
(`+0x154 & 4`) nor `+0x154 & 0x100` (unless a template item).

Template items (`Item2.flags & 0x4000`) take most fields from another row chosen through `GameFormula` `0x4be`
and the character (`FUN_140444550`) `[unproven]`; Openstar uses the item's own row.

The levels block (`FUN_14040c610`): `[0]` quality, `+4` item level (`powerLevel`), `+8` required level,
`+0xc` effective level (the item level unless `Item2.flags & 8`, which uses a level from context), `+0x14` item
power (curve `FUN_14040f660`).

## 4. Getters `[code]`

| Method | Address | Value; with no item |
|---|---|---|
| `GetItemId` | `0x14041a190` | record id, or the number given |
| `GetName`, `GetIcon` | `0x14041c7a0`, `0x14041c710` | `+0x1dc` as text, `+0x1e8`; `""` |
| `GetItemType`, `GetItemCategory`, `GetItemFamily` | `0x140418480`, `0x1404185a0`, `0x1404186c0` | `+0x144`, `+0x148`, `+0x140`; nil |
| `GetItemTypeName` etc. | `0x1404184e0`, `0x140418600`, `0x140418720` | the row's `localizedTextId` as text |
| `GetItemQuality`, `GetPowerLevel`, `GetEffectiveLevel` | `0x1404192a0`, `0x140419420`, `0x1404193c0` | levels block `[0]`, `+4`, `+0xc` |
| `GetRequiredLevel` | `0x140419350` | levels block `+8`; `0` |
| `GetMaxStackCount` | `0x14041bab0` | `+0x1a0` when `+0x154 & 4`, else `1`; `0` |
| `GetMaxCharges` | `0x14041b9c0` | `+0x1a4` |
| `IsEquippable` | `0x140417f60` | `+0x154 & 0x400` and `+0x180 != 0` |
| `IsUnique` | `0x1404199c0` | `bindFlags & 1` and (`+0x154 & 0x100` or `+0x1a0 != 0`); nil |
| `GetSlot` | `0x140418a50` | lowest set bit of `+0x180` when `+0x154 & 0x400`, else of the `ItemSlot` row's (`+0x17c`) `equippedSlotFlags`; nil when none |
| `GetSlotName` | `0x140418b40` | text of the `GetSlot` entry of table `0x140af8b80`: 0 `0x3ba5`, 1 `0x3ba6`, 2 `0x3ba7`, 3 `0x3ba8`, 4 `0x3ba9`, 5 `0x3baa`, 6 `0x3055f`, 10 `0x2c4d2`, 11 `0x2c4d3`, 15 `0x2c4d1`, 16 `0x3bb3`, the rest `0` |
| `GetMaxDurability` | `0x14041afd0` -> `FUN_1403b5400` | families 1 and 2 only: item level + `GameFormula[559].dataint01`; else `0` |
| `GetDurability` | `0x14041b050` -> `FUN_1403b5360` | instances only: `(int)(max * fraction + 0.5)`, at least `1`; `0` when the fraction is within 0x54 float steps of zero or the maximum is `0`; `0` |
| `GetStackCount` | `0x14041bbb0` | instance `+0x78`, `0` shown as `1`; `0` |
| `GetCharges` | `0x14041ba30` | instance `+0x7c`; `0` |
| `GetInventoryId` | `0x14041a1d0` | `(location << 8 \| slot & 0xff) & 0xffff`, `-1` when the location is 300 or more; `0` |

## 5. The player's items `[code]`

Instances (`world + 0xa0`, by `item_guid`) come from the `ItemRecord`s of 0x025E CharacterInitialize and 0x0111
ItemAdd (location 4 is the ability list, not an item; an ItemAdd replaces what held its location). 0x0148
ItemRemove, 0x017F ItemStackCount, 0x00CA ItemCharges, 0x01A7 ItemDurability and 0x0569 ItemMove change them by
guid; unknown guids are ignored.

**Checked on the test server (2026-12-14, Openstar headless):** a level 3 character's 7 equipped items arrived in
0x025E at location 0 with durability 0.70; `GetSlotName` gave "Chest", "Legs", "Shoulder", "Hands" and "Primary
Weapon" for slots 0, 1, 3, 5 and 16; item level 2 gave `GetMaxDurability` 22 and `GetDurability` 15.
