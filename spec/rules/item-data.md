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
  - FUN_14040c310
  - FUN_14040d3d0
  - FUN_14040db30
  - FUN_14040df10
  - FUN_14040e610
  - FUN_14040f660
  - FUN_140417de0
  - FUN_14066dd50
  - FUN_14066de30
  - FUN_14066e6d0
  - FUN_14066e860
  - FUN_14066f750
  - FUN_14066fb50
  - FUN_1406701f0
  - FUN_140673160
  - FUN_140673b80
  - FUN_140674210
  - FUN_140675bb0
  - FUN_140675e20
  - FUN_1406769c0
  - FUN_140677330
  - FUN_140677950
  - FUN_140649c40
  - FUN_140654ff0
  - FUN_140659190
  - FUN_140660290
  - FUN_140660ed0
  - FUN_140661000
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
| `+0x184` | the `ItemDisplay` id, see below |
| `+0x1a0` | `Item2.maxStackCount`, see below |
| `+0x1a4` | `Item2.maxCharges` |
| `+0x1dc` | `Item2.localizedTextIdName` |
| `+0x1e8` | `Item2.buttonIcon` |

`maxStackCount` becomes `1` when both it and `maxCharges` are above 1, and when the kinds allow neither stacking
(`+0x154 & 4`) nor `+0x154 & 0x100` (unless a template item).

The display (`+0x184`) is `Item2.itemDisplayId` (row `+0x28`), and the icon (`+0x1e8`) `Item2.buttonIcon` (row
`+0xc0`). A display of 0 or an empty icon is taken from the item's `ItemDisplaySourceEntry` row (`FUN_140444130`):
the first with the item's `itemSourceId` (not 0) and `item2TypeId` whose `itemMinLevel..=itemMaxLevel` holds its
`powerLevel`, its `itemDisplayId` or `icon`; there is none when `flags & 0x4000` (`FUN_1404445d0`,
`FUN_140444f60`). For a template item with no display of its own the template row's `itemDisplayId` is tried first
`[unproven]`.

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

## 6. An item's stats (`FUN_14040c310`) `[code][table]`

The levels block holds at most 15 properties, ids at `+0x94` and values at `+0xd0`. `FUN_14040e610` adds a value to a
property, ignoring one within 0x54 float steps of 0; PvP Offense (0x30) or Defense (0x31) sets the block's flag 1.
The curves are in `money-and-loot.md` §2. Implemented in `crates/rules/src/item.rs`.

1. The item's power (`+0x14`) is its budget points (`FUN_14040f660`: the rune, gear or own-quality curve) times the
   `armorModifier` of its type's `ItemSlot`. Runes (family 0x21) and category 0x8f take no slot.
2. With an `ItemStat` and an `ItemBudget` row, `+0x1c` is the share of the budget its type-1 stats use
   (`FUN_14040d3d0`), and each type-1 stat adds `budget * power * valuePerPoint` (`FUN_14040db30`).
   `itemStatTypeEnum` is 1 for a property, 2 for a random one and 4 for one a power core picks; the last two are the
   instance's.
3. By slot it then gets weapon and support power, armour and health, or a shield's capacity, mitigation, regeneration
   and reboot time.

**Checked on the test server (2026-12-18):** a level 2 light chest piece has 150 health (`60 * 2 * 1.25`), 37.5 armour
(`20 * 2 * 1.25 * 0.75`) and 9 assault rating (`3.6 * 2 * 1.25`), and a level 2 shield 450 capacity (`225 * 2`).

## 7. What a tooltip reads `[code]`

### 7.1 `GetDetailedInfo(source, [compare])` (`FUN_140417de0` -> `FUN_14066dd50` -> `FUN_14066de30`)

Always a table, `{ tPrimary, [tCompare] }`, each left out when its argument names no item. An argument is an item, an
`Item2` id, or a table whose values are told apart by type: the item, a table of up to 8 rune ids, the maker's name and
a vendor's unique id. Each side (`FUN_14066e6d0`) has:

| Field | When | Value |
|---|---|---|
| `nId`, `strName`, `eFamily`, `eCategory`, `eType`, `eQuality` | always | |
| `strFlavor` | not empty | `localizedTextIdTooltip`, trimmed of spaces and line ends |
| `nItemLevel`, `nInstalledMinimumItemLevel` | runes | item level, `requiredItemLevel` |
| `nPowerCoreMaximumLevel` | a data item with a type-4 stat | `requiredItemLevel` |
| `nItemLevel`, `nEffectiveLevel`, `nCraftedMultiplier` | any other | the last is the used share of the budget (§6) |
| `bPveOnlyRune`; `bPvpOnlyRune` / `bPvpGear` | `flags & 0x800` on a rune; `flags & 0x8000` or PvP stats | |
| `strMakersMark` | the source names a maker | |
| `tStack`, `tCharge` | always; `maxCharges` not 0 | `{ nMaxCount, [nCount] }`, the count an instance's |
| `bCantDelete`, `nBagSlots` | `flags & 0x10000`; kind flag 0x100 | `maxStackCount` |
| `tBind` (`FUN_14066f750`) | always | `bOnPickup` for `bindFlags & 8`, `flags & 0xc0`, an expiry or no kind flag 0x80, else `bOnEquip` for `bindFlags & 0x10`; an instance's `bSoulbound` (the first, or instance flag 1) and `bNoTrade` (flag 0x80) |
| `tUnique` | `bindFlags & 3` | `bUnique` with `nCount`, `bEquipped` |
| `tCost` (`FUN_14066fb50`) | always | `arMonBuy`, `arMonSell` (credits less the repairs; none from containers 2 and 3, an equipped bag or instance flag 0x20), an instance's `monRepair`; while its return window runs, `nRemainingReturnTimeSeconds` and `bHasRestockingFee` (`bag-window.md` §12) |
| `tDurability` | it has any | `{ nMax, [nCurrent] }` |
| `bSalvagable` (`FUN_1403d67d0`) | not `flags & 0x100`, a `Salvage` row of its type up to its level or a `SalvageException` row, and the player at `GameFormula[0x40a].dataint0` | |
| `bAutoSalvage` (`FUN_1403ad020`) | not `flags & 0x100`, a `SalvageException` row with `flags & 1`, and with `flags & 2` the player at the item's required level | |
| `bCanCostumeUnlock`, `bCostumeUnlocked` | `ItemSlot` 1..6 or 0x14 | |
| `bDestroyOnLogout`, `bDestroyOnZone`, `nExpirationTimeSeconds` | `flags & 0x40`, `0x80`; an expiry | |

Requirements (`FUN_1406701f0`), each `{ ..., bRequirementMet }`: `tLevelRequirement.nLevelRequired` (not with
`flags & 1` or an open power core), `tClassRequirement.arClasses`, `tRaceRequirement.arRaces`,
`tFactionRequirement.strFactionName`, `tProfRequirement` (`nId`, `strName`); `tUseRequirement.strFailure` only while it
fails and has a text; a rune's `arAllowedSlots`; `nQuestMinLevel`; `strSpecialFailures`.

- **Stats** (`FUN_140673160`, `FUN_1406769c0`): by property id, 7, 0x23, 0x24, 0x29 and 0x2a in `arInnateProperties`
  (never a rune's), the others in `arBudgetBasedProperties`. Compared, each side lists both sides' properties and has
  `nDiff`, its value less the other's. `tUndefinedProperties` counts a data item's random and crafted stats.
- **Spells** (`FUN_140675bb0`, `FUN_140675e20`): `arSpells` of `{ strName, strFlavor, strFailure, bActivate, bOnEquip,
  splData }`. A set bonus's spell has the same fields straight in its bonus; there is no `splBonus` in the binary.
- **Rune slots** (`FUN_140673b80`, also `GetRuneSlots`): `tRunes = { nMaximum, nAbsoluteMax, nMinimum, arRuneSlots }`.
  An instance lists its layout's slots, a data item its least count and the `ItemRuneInstance` row's. A slot
  (`FUN_140677950`) is `eElement` and, with a rune, its levels, `itemRune`, `arProperties`, `arSpells` and `arSets`.
- **Runes** (`FUN_140674210`): `arRuneTypes` and `tRuneSet`. An item with set runes has `arSets` (`FUN_140677330`), each
  bonus with `bIsActive`.
- `bGrantsGenericUnlock`, `bAccountUnlock` (scope 0) and `arUnlocks` for `genericUnlockSetId`; `tAdditive`.

`[unproven]` / not modelled: `nPrimeTier` and `bScalable` (levels flag 8), the random and crafted stats an instance
picked, the return timer, disabled runes, `arTradeskillReqs`, `tCatalyst`, `strMaterialCategory`, `arImbuements`.

### 7.2 Other item methods

| Method | Address | Value |
|---|---|---|
| `GetEquippedItemForItemType` | `0x140417ed0` | the item worn in the lowest of its slots; nil |
| `GetMaxSupplySatchelStackCount` | `0x14041bb20` | reward property 0x19 for a `TradeskillMaterial`; `0` |
| `IsAlwaysTradeable` | `0x14041cad0` | the instance's vtable `+0x60` `[unproven]`; nil without one |
| `GetAvailableDyeChannel` | `0x140418d80` | `{ bDyeChannel1, bDyeChannel2, bDyeChannel3 }`, bits 0..2 of `dyeChannelFlags` (row `+0xf8`) of the `ItemDisplay` row `+0x184`; nil with no item or no row. Also takes an `Item2` id |
| `GetCostumeUnlockInfo` | `0x14041c210` | `{ bCanUnlock, bUnlocked, bCanUseInCostume, [strCanUseFailReason], [monUnlockCost] }`; nil with no item (also takes an `Item2` id). `bCanUnlock`: `ItemSlot` 1..6 or 20. `bUnlocked`: in the Holo-Wardrobe's list for that slot (`FUN_1403b91d0`). `bCanUseInCostume`: `FUN_14041f750` returns 0; when it returns `0x90` (prerequisite), `strCanUseFailReason` is `Prerequisite + 0x38`'s text. `monUnlockCost` (instances only): credits, the instance's effective level times `GameFormula[1204].dataint0` (75 without the row) |
| `IsAccountTradeable` | `0x140419cb0` | an instance with flag 0x40 or `flags & 0x40000` |
| `IsSalvagedLootSoulbound` | `0x1404181e0` | `flags & 0x2000`; nil |
| `CanSalvage`, `CanAutoSalvage` | `0x140419c20`, `0x140419d40` | as `bSalvagable` and `bAutoSalvage` above; false |
| `PlayEquipSound` | `0x14041a130` | plays the record's sound at `+0x1e4` (`soundEventIdEquip`); nothing |
| `DoesSalvageRequireKey` | `0x140418350` | a `SalvageException` row with `flags & 4` |

### 7.3 `Money:AppendToTooltip(xml)` (`0x1405018b0`), `AddToTooltip(xml, prefix, color, font, align)` (`0x140501380`)

Each denomination there is some of, largest first, as its count and icon onto the document's last line; the second
starts a line with the prefix. Neither returns anything.

### 7.4 The unit tooltip's methods

| Method | Address | Value |
|---|---|---|
| `GetFaction` | `0x1406533d0` | `unit + 0x110`; nil |
| `ShouldShowNamePlate` | `0x140649c40` | false for no unit, a creature with unit flag 0x20, or a mount (type 7) whose seat (0, 0) is taken |
| `GetCreatureRisk` | `0x140654ff0` | rank 0, 1 -> 1; 2, 3 -> 2; 4, 5 -> 3; else nil |
| `GetInstancePortalLevelRange`, `GetInstancePortalCompletionTime` | | type 14: `Creature2.instancePortalId`'s `minLevel`, `maxLevel`, `expectedCompletionTime` |
| `GetHarvestRequiredTradeskillName`, `GetHarvestRequiredTradeskillTier` | | type 5: `tradeskillHarvestingInfoId` -> `tradeSkillTierId` |
| `IsFriend`, `IsRival` | `0x140661000`, `0x140660ed0` | friend kind 0 or 4; 3 or 4, by character identity |
| `IsInstanceLockbox`, `IsWorldLockbox` | `0x140662030`, `0x1406620a0` | `unit + 0x28` bits 20, 21 |
| `GetLoot` | `0x140659190` | the drop whose id is the unit's: `eLootItemType`, `bCanLoot`, `nTimeLeft` and `itemLoot` + `nCount` (0), `monCurrency` (2, 9), `tVirtualItem` (6), `tAbility` (7) or `tAccountItem` (8) |
| `GetPrereqInfo(id)` | `0x140660290` | `{ bIsMet, strText }`; nil |
| `GetRewardInfo` | `0x140655100` | nil without a creature record, else a list of `{ strType, strTitle, ... }` for what the unit counts for |
| the warplot methods | `0x140658400`, `0x1406584a0`, `0x140658550`, `0x140658610` | type 0x11 only |
| `GetSettlerImprovementInfo` | `0x140657e40` | settler improvements only |
