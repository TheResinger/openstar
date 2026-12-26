---
title: The Bag Window (slots, sorting, clicks, drags and item use)
status: derived
date: 2026-12-23
client_functions:
  - FUN_140109900
  - FUN_140398cc0
  - FUN_1403998e0
  - FUN_140399de0
  - FUN_1403ad020
  - FUN_1403a6770
  - FUN_1403ad100
  - FUN_1403aecd0
  - FUN_1403b11b0
  - FUN_1403b7300
  - FUN_1403b74e0
  - FUN_1403b77d0
  - FUN_1403c1360
  - FUN_1403c1460
  - FUN_1403c17d0
  - FUN_1403d67d0
  - FUN_1403d8bc0
  - FUN_1404aa7d0
  - FUN_1405156d0
  - FUN_140516160
  - FUN_140516320
  - FUN_14056a070
  - FUN_14056a2b0
  - FUN_14056a3f0
  - FUN_14057f0b0
  - FUN_1405c8600
  - FUN_1406c5a40
  - FUN_1406d0e20
  - FUN_1406d0ec0
  - FUN_1406d1c40
  - FUN_1406d1da0
  - FUN_1406d2aa0
  - FUN_1406d2e10
  - FUN_1406d3140
  - FUN_1406d31c0
  - FUN_1406d3280
  - FUN_1406d33e0
  - FUN_1406d34c0
  - FUN_1406d4370
  - FUN_1406d48c0
  - FUN_1406d4d50
  - FUN_1406d50f0
  - FUN_1406d5a40
  - FUN_1406d6880
  - FUN_1406d7570
  - FUN_1406d78f0
---

# The bag window

`Apollo.BagWindow` (registered by `FUN_1406d7570`, vtable `0x140b71080`, method table `0x140c5e620`) shows one of the
player's item containers as a grid of squares: the Inventory window's `MainBagWindow`, the bank's and the shared realm
bank's. Read from the decompilation of build 16042. Implemented in `crates/ui/src/bag.rs` (layout, mouse, drawing) and
`crates/lua/src/bag_window.rs` (contents, natives, requests).

## 1. The object

| Offset | Content |
|---|---|
| `+0x44c` | the container's location: 1 (inventory), 2 with `IsBank`, 10 with `IsSharedRealmBank` |
| `+0x450` | the cell under the mouse |
| `+0x458` / `+0x460` | the cells |
| `+0x7d0` | `BoxesPerRow`, 4 without the attribute |
| `+0x7d4` | the space between squares, 1 |
| `+0x7d8` | the space left of the first column |
| `+0x7dc` / `+0x7e0` | the square's width and height, both `SquareSize`, 57 without the attribute |
| `+0x7f8` | the sort comparer |
| `+0x820` / `+0x824` | sort again / sorting on |
| `+0x828` / `+0x829` / `+0x830` | the left and right button went down on a cell, and which |

A cell holds its item, a state (`+0x08`: 1 empty, 2 an item), its location and slot (`+0x0c` / `+0x10`) and its rect
(`+0x14`). There is one for each active slot of the container (`_BANK.md` §3.1): 16 on a new character.

The form (`FUN_1406d5a40`) also gives `NewQuestOverlaySprite` (default `QuestNew`), `NewItemSprite`
(`sprItem_New`), `CannotUseSprite` (`WhiteCircle`) and `CannotUseColor` (white without the attribute).

## 2. Layout (`FUN_1406d0ec0`, `FUN_1406d0e20`, `FUN_1406d6880`)

- `SetSquareSize(w, h)` takes as many columns as fit the client width at that size, each square followed by the space,
  at least one. The Inventory addon calls it with 48 × 48 on each resize: 6 columns, 49 apart, in the stock window.
- `SetBoxesPerRow(n)` sets the columns; squares that do not fit the width are drawn smaller, keeping their shape.
- The rows are centred in the client width by the width of a full one and start 1 in from the client area's top; the
  last row is filled from the left. **PROVISIONAL:** the client moves the padding (`+0x7d8`) a pixel each paint until it
  is right; ours is right at once. The window scrolls by the rows' height.
- `IgnoreMouse` does not stop a cell with an item from taking the mouse, nor any cell during a drag (`FUN_1406d3140`).

**Check against the client:** a new character's Inventory window shows rows of 6, 6 and 4 squares, 49 apart
(screenshot).

## 3. A cell (`FUN_1406d2e10`, `FUN_1406d1da0`)

From the bottom up:

1. An empty cell: `UI_BK3_Holo_InsetSimple`. A cell with an item: `UI_BK3_ItemIconBackplate`, then the icon, inset
   (`FUN_140109900`). The item being dragged is tinted (0.5, 0.5, 0.5) (`DAT_140c777f0`), and so is one with a flag
   set in its spell's display record (`FUN_1405c8600`, the record of `action-bar-button.md` §4a). That is not the
   mark of an item that cannot be used, which is point 6:

   | Display | Set |
   |---|---|
   | `+0x90`, `+0x94` | its spell is the current cast, without or with a channel record |
   | `+0x98`, `+0x9c` | for one paint, when the spell's own or a group's cooldown, or the global one, has ended |
   | `+0xa0` | its cast check failed with 112, `Target_CannotBe_Moving` (`FUN_1405c8130`) |
   | `+0xe8` | nothing failed, and one of the two prerequisites at `+0x64` of the spell's `+0x08` record is met. **PROVISIONAL:** the row it then holds (`FUN_14023a540`) is not named |
2. The rarity border `UI_RarityBorder_<colour>` of the item's quality, 2 larger on each side.
3. The count, when it is more than 1: white, right and bottom aligned, 2 in from the icon's sides.
4. The cooldown of the item's spell (`FUN_1406c5a40`), unless it is the current cast. The global one, while it holds the
   spell back: `sprAS_GCD_Fill` (`+0x9d0`) in white over the icon's rect with its bottom raised by the part gone, as on
   the action bar but with a sprite of its own (`FUN_1406d0410` loads it). Any other: the icon again at (0.15, 0.15, 0.15, 0.75), and the time left
   centred in white: below 1 s text 495856 without its leading 0 (`.5s`), below 100 s 495857 (`42s`), below an hour
   495858 rounded to minutes (`3m`), else 495859 (`2h`).
5. The new-quest sprite for an item of kind 0x200 whose quest can be taken, else the new-item sprite for a new item
   (`item + 0x8c`).
6. The cannot-use sprite at the top left, half the icon's size, for equippable gear and items of kind 0x4000 that
   `FUN_1403b4710` refuses, and other items with a spell that cannot be cast (`FUN_14056a070`): the cast check gives
   neither 0 nor 317. A spell cast on an item is never marked. One cast on a unit is checked again on the current target,
   and without a target only 91 (`NoTarget`) passes. A running cooldown is a failure too, so its item is marked.

During a drag its own cell is marked with `UI_BK3_ItemDrag_OriginalNoGlow` and shows the count left (a split) or none,
and the cell under the mouse with `UI_BK3_ItemDrag_DestinationNoGlow`, or `DestinationDeniedNoGlow` when it does not
accept.

Not built: of the tint, the flags other than the current cast's; of the mark, what the cast check does not look at yet
(`action-bar-button.md`, Open), the target among it.

## 4. New items

`FUN_1403b77d0` marks the items 0x0111 adds as new. **PROVISIONAL:** those of 0x025E are taken not to be, as the call's
flag is not traced. `MarkAllItemsAsSeen` (`FUN_1406d6e80`) clears the container's marks, and asking for a move clears
those of both items.

## 5. Sorting (`FUN_1406d78f0`, `FUN_1406d1c40`)

With `SetSort(true)` the cells are sorted when the contents changed, the comparer was set or `SetSort` was called. Empty
cells go last. The function of `SetItemSortComparer(fn)` gets two items and returns -1, 0 or 1; without one they go by
slot. Nil takes the function away (`FUN_1406d71d0`), as the stock bank does while it does not sort `[lua]`. The items keep their slots: only the order of the cells changes.

## 6. Tooltip (`FUN_1406d31c0`)

`GenerateTooltip(3, item)` when the mouse enters a cell with another item; off the items both tooltips are cleared.

## 7. Mouse

Modifiers: Shift 1, Ctrl 2, Alt 4. A click is a press and a release on the same cell (`FUN_1406d33e0`,
`FUN_1406d34c0`). A left press held 125 ms that moved further than 48 (squared
distance) starts a drag of the item (`FUN_1406d3280`).

| Click | Effect |
|---|---|
| left | the item sticks to the mouse (`"DDBagItem"`) |
| Shift + left | event `SplitItemStack(item)` |
| Ctrl + left | event `ToggleItemContextMenu(item)` |
| Alt + left | event `CraftingModItem(item)`, for an item with an `itemBudgetId` |
| Shift + right | event `ItemLink(item)` |
| Alt + right | event `ToggleItemContextMenu(item)` |
| right | the window's `ItemClick(eButton, item)` with 1; if no handler returns true, section 8 |

**Shift and the wheel** (`FUN_1406d4370`): down over a stack sticks one of it to the mouse; with that drag over its own
cell, down adds one and up takes one away (the last one cancels the drag). Up over another cell that accepts the drag
drops it there.

## 8. Right click (`FUN_1406d34c0`)

1. In the inventory (vtable `+0x238`), with another window open, what that window does with an item. The first row that
   applies takes the click, also when it does nothing with this item:

   | Interaction (`world + 0x6644`) | Effect |
   |---|---|
   | 0x31 vendor | sells the whole stack (`FUN_1403c2630`, section 12), then the sound `PlayUIBuySell` (`SoundUIContext` 47, which has no event, so nothing is heard) |
   | 0x28, 0x29 conversion | nothing: `FUN_1403c2630` only deals with 0x31 |
   | 0x42, 0x43 bank, shared realm bank | 0x00B6 with `to_bank` true |
   | 0x44 mailbox | event `MailAddAttachment(count << 16 \| location << 8 \| slot)`, for an item that can be traded or has `Item2.flags & 0x40000` or instance flag 0x40; needs the `Trading` reward property |
   | 0x48, 0x49 guild bank, war party bank | 0x0473 to the open tab (guild `+0x280`), slot 0, the whole stack (`FUN_14057f0b0`); needs `Trading`. Not built: the open tab is not kept |
   | any, with a trade (`world + 0x6718`) | 0x018D once the trade is accepted, for an item that can be traded or that `FUN_140569a20` lets its owner trade though bound (`FUN_1403a6b50`) |
   | 0x45, 0x56 dyes, barber | event `UnlockCostumeItem(item)`, for an `ItemSlot` 1 to 6 or 20 the wardrobe does not have unlocked (`FUN_1403b91d0`) |

   **Can be traded** (vtable `+0x60`, `FUN_14056b030` -> `FUN_14056a2b0`): the `Trading` property, no equipped bag, no
   instance flag 0x80, not bound, and for a crafting material the `TradeskillMatTrading` property (12). **Bound**
   (`FUN_14056a3f0`): `bindFlags & 8`, `Item2.flags & 0xc0`, an expiration time, kinds without flag 0x80, or instance
   flag 1.
2. In the bank windows, 0x00B6 with `to_bank` false.
3. With Ctrl, for an item slot below 0x48: event `ShowItemInDressingRoom(item)`, or `DecorPreviewOpen(nDecorId)` for
   decor.
4. A crafting material (`item2 + 0x1c8`): 0x012A with the whole stack.
5. An item whose spell has `Spell4TargetMechanics.targetType` 6 (an item): the drag `"DDUseItemWithInventory"`. With 1 (a
   unit) and a cast check that fails on the current target: the drag `"DDUseItemWithTarget"` (not built).
6. An item with no spell and a `SalvageException` row of flag 4: event `SalvageKeyRequiresConfirm(item)`.
7. Else the item is used (`FUN_1403998e0`): salvaged when `FUN_1403ad020` allows (a `SalvageException` row of flag 1, no
   `Item2.flags & 0x100`, and with flag 2 the item's level); unequipped gear is equipped; an item with a spell sends
   0x0943; a quest item offers its quest (not built); decor sends 0x04E7; an unlock item sends 0x0400 (not built). Then
   the event `RefreshInventoryBags()`.

**Equipping** (`FUN_140399de0`): a bag goes to the first empty bag slot (17 to 20), other gear to the first empty slot it
fits, else the first it fits, a worn item to the first empty inventory slot.

## 9. Drags

The integer is `location << 8 | slot`, for `"DDItemSplitStack"` with the count from bit 16; the text at the icon is the
count (`FUN_1406d4d50`).

| Drag | Answer (`FUN_1406d48c0`) | Drop (`FUN_1406d50f0`) |
|---|---|---|
| `DDBagItem` | Accept | on another cell a move (section 10). In a sorted window an item of the same container only goes onto a stack of its kind |
| `DDItemSplitStack` | Accept on an empty cell or the same `Item2`, else Invalid | 0x017D; the whole stack onto an empty cell is a move |
| `DDUseItemWithInventory` | Accept on an item the spell can take | 0x0943 with that item's place |
| `DDSupplySatchelItem` | Accept on a cell | 0x0184 (not built) |
| `DDGuildBankItem`, `DDWarPartyBankItem` | Accept on a cell | the guild bank's requests (not built) |
| others | Ignore | |

## 10. Moves (`FUN_1403c17d0`, checked by `FUN_1403ad100`)

`FUN_1403c17d0(world, from, to, confirmed)` `[code]`:

1. A place that does not exist (location 300 or more, slot -1, equipped slot 31 or more): generic error 27 by
   `FUN_1403cc530`. A dead player, or an item at `to` that is being dragged: nothing. No item at `from`: error 1.
2. The checks below, whose code goes to `FUN_1403a6770`: `GenericError(eError, strMessage)` with that function's own
   texts (`../protocol/0x0106-GenericError.md`), "You can't use that" for most.
3. Unless `confirmed`, for the item the move or the swap would equip: `ItemConfirmSoulboundOnEquip(eSlot, nItem,
   nDestination)` when it binds when equipped (`bindFlags & 0x10`) and is not bound, else
   `ItemConfirmClearRestockOnEquip(eSlot, nItem, nDestination)` while its return window runs (`FUN_1403d8bc0`: `item +
   0xec`, not with instance flag 8). For a swap `nItem` is the place of the item that gets equipped, so the ids are the
   other way round. Nothing is sent.
4. The client's own cooldown entry of type 3, id 0x309, for 10 seconds (`FUN_14046a3d0`), then 0x0182. In combat a move
   to or from the equipped slots would start the global cooldown too (`global-cooldown.md` §3).

| Checked, in order (`FUN_1403ad100`) | Error |
|---|---|
| `to` is where it is | 1 |
| in combat (`world + 0x6490`, `+0x2ac`), to or from an equipped slot | 63 |
| to or from the bank or its bag slots (21 to 30) without the bank open, the shared realm bank without it | 2 |
| an inventory slot past the active ones | 1 |
| the 0x309 entry still runs | 2 |
| equipping an item of `bindFlags & 2` with one of its `Item2` equipped (not when it takes its place), or with a unique rune in it that is equipped | 30 |
| the item is in the open trade (`FUN_1403aecd0`) | 2 |
| a bag taken off whose slots, less its replacement's, are not fewer than the free inventory slots (for a bank bag: are more than the free bank slots) | 35 |
| an equipped slot it does not fit, or a bag slot not opened (`BagSlots` 26, `BankSlots` 13) (`FUN_1403b11b0`) | 31 |
| gear that cannot be used (`FUN_1403b4710`) | 39 race, 40 class, 132 faction, 144 prerequisite, 41 proficiency, 42 level |
| a guild bank tab or the shared realm bank, for an item that cannot be traded (the latter takes `Item2.flags & 0x40000` and instance flag 0x40 too) | 32 |

With an item at `to`, the unique test and those from the trade on are made for it too, going to `from`. Not built: the
unique runes and the faction.

The server answers with 0x0569 or, for two items, 0x0568; each fires `PlayerEquippedItemChanged(eSlot, itemNew,
itemOld)` for each equipped slot it changes, nil for none. These two, 0x017F (a stack's new count) and 0x056A (an error)
end the 0x309 entry (`FUN_1407a0390`).

**Confirm buttons** (`ActionConfirmButton`): `DeleteItem` (3, `FUN_140516160` -> `FUN_1403c1360`) sends 0x0149, not for
`Item2.flags & 0x10000` (error 156), an equipped bag or an item in the open trade; `SalvageItem` (4, `FUN_1405156d0` ->
`FUN_1403c1460`) sends 0x015E, not with instance flag 0x10 or when `FUN_1403d67d0` refuses (error 72); `EquipItem` (5,
`FUN_140516320`) equips without asking again. Each then fires `DeleteItemRequested`, `SalvageItemRequested` or
`EquipItemRequested` with the item's place on the button.

`Item:CanDelete` (`FUN_140419dd0`), which the Inventory addon asks before its delete window, is true for one of the player's
items without `Item2.flags & 0x10000` that is not an equipped bag.

## 11. Methods

| Method | Result |
|---|---|
| `GetBagId()` | the location; `SetBagId` only lays out again |
| `GetItem(nId)` | the item at `location << 8 \| slot`, or nil |
| `GetBagItem(n)` | the bag equipped as number 1 to 4 (equipped slot n + 16) |
| `IsItemABag(nId)`, `CanAssignBag(nId, n)`, `AssignBag(nId, n)` | an item of kind 0x100; the last moves it to bag slot n |
| `GetInventoryIdForBag(n)` | n + 16, -1 outside 1 to 4 |
| `GetBagCapacity()`, `GetTotalBagSlots()`, `GetTotalEmptyBagSlots()` | the container's active slots, and the empty ones |
| `AreAnyItemsNew()`, `DoAnyItemsBeginQuest()` | also in `GameLib`, with the window as argument |
| `StartSplitStack(item, nCount)` | starts `"DDItemSplitStack"` |
| `SetNewQuestOverlaySprite`, `SetNewItemOverlaySprite`, `SetCannotUseSprite(str[, color])`, `SetCannotUseColor` | the sprites of section 3 |
| `CanRemoveBag`, `CanDropItemInBag`, `DropItemInBag` | always false |
| `SwapBagItems` | nothing |

## 12. Selling (`FUN_1403c2630`)

Also `SellItemToVendor` and `SellItemToVendorById`. At a vendor with a `ResourceConversionGroup` the item is converted
instead. Else these refuse with a generic error (`FUN_1403cc530`) and send nothing, in order (`FUN_1403d3a60`, and
`FUN_1403d6a10` for the item):

| Refused | Error |
|---|---|
| the player is in a crowd control state of flag 4 | 60 (no text) |
| the player is dead | 2 |
| the vendor is dead | 23 |
| the vendor is in such a state | 61 (no text) |
| a count of 0 | 24 |
| more than the stack | 19 |
| instance flag 0x20 | 23 |
| more than one of a kind without flag 4 | 11 |
| an item in location 2 or 3 (the bank) | 23 |
| an equipped bag | 25 |
| no sell price, unless it is in its return window and cost something (`FUN_1403d8cb0`) | 23 |
| further than 6 m | 17 |

**Repairs** (`FUN_1403c28f0`, `FUN_1403c2a20`) need `unit + 0x36d8`, as does `IsRepairVendor` (`FUN_14050ce90`).
Registering a unit sets it to 1 whatever the unit is (`FUN_140456960`, at `0x140457871`) and nothing clears it, so every
vendor repairs.

`Item:HasRestockingFee` (`FUN_140419b30`): gear with an `itemBudgetId` that a vendor asks Elder Gems (currency 5) for; for
one of the player's items only while its return window runs. `Item:GetReturnTimeRemaining` (`FUN_14041cd30`) gives the
minutes and seconds left of that window, 0 and 0 without one.
