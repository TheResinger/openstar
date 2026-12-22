---
title: The Item Slot Window (one equipped slot)
status: derived
date: 2026-12-22
client_functions:
  - FUN_140108e80
  - FUN_140109710
  - FUN_140109900
  - FUN_1403976a0
  - FUN_140399de0
  - FUN_1403ac780
  - FUN_1403c17d0
  - FUN_1400e9500
  - FUN_1400e9780
  - FUN_1406d7ba0
  - FUN_1406d8920
  - FUN_1406d8c90
  - FUN_1406d8cd0
  - FUN_1406d8d50
  - FUN_1406d8e10
  - FUN_1406d9120
  - FUN_1406d92e0
  - FUN_1406d92f0
  - FUN_1406d9410
  - FUN_1406d9470
  - FUN_1406d9630
  - FUN_1406d96e0
  - FUN_1406d9770
  - FUN_1406dd860
files:
  - UI/Character/Character.xml
  - UI/BankViewer/BankViewer.xml
  - UI/Inventory/InventoryBag.xml
---

# The item slot window

`Apollo.ItemSlotWindow` (registered by `FUN_1406d9770`, vtable `0x140b71330`, method table `0x140c5e7e0`) shows the
player's item in one equipped slot: the 14 slots round the Character window's figure, the Inventory window's four bag
slots (17 to 20) and the bank's ten (21 to 30). Read from the decompilation of build 16042. It is the bag window's sibling (`bag-window.md`), whose drags, moves and requests
it uses. Implemented in `crates/ui/src/item_slot.rs` (drawing) and `crates/lua/src/item_slot_window.rs` (contents,
natives, clicks), over the bag window's code.

## 1. The object

Created by `FUN_1406d9470` (0xab0 bytes, constructor `FUN_1406d7ba0`).

| Offset | Content |
|---|---|
| `+0x400` / `+0x401` | the left and right button went down on it |
| `+0x404` / `+0x408` | the item's place: location 0 (equipped) and `EquipmentSlot`, 0 without the attribute |
| `+0x438` | the item's icon, set at each paint |
| `+0x680` / `+0x6b0` / `+0x6e0` | `UI_BK3_ItemDrag_DestinationNoGlow`, `..._DestinationDeniedNoGlow`, `..._OriginalNoGlow` |
| `+0x710 + 0x30 * q` | `UI_RarityBorder_<colour>` by quality: Grey for 0 and 1, then White, Green, Blue, Purple, Orange, Pink |
| `+0x890 + 0x30 * q` | `UI_BK3_ItemDrag_Quality_<colour>`, the same colours |
| `+0xa18` | `ItemFrame` |
| `+0xa48` | `WhenEmpty` |
| `+0xa78` | `LockedIcon`; the paint does not read it |

The constructor sets `ItemFrame` to `HuddieNameplateFrame`, but the creator then sets all three sprites from the form
with a null name for a missing attribute, which clears them: the paint clears the icon with the same call. No stock
`ItemSlotWindow` gives an `ItemFrame` or a `LockedIcon`, so none has a frame.

`FUN_1406dd860` creates a second class (0xac0 bytes) from the same attributes with location 8. Not read.

## 2. Paint (`FUN_1406d8920`)

Over the client rect (`+0x2cc` to `+0x2d8`), from the bottom up:

1. `ItemFrame`, over the whole rect.
2. Everything else goes in the frame's content rect (`FUN_140109900`), the whole rect without a frame.
   **PROVISIONAL:** its last argument, -1 here and 2 in the bag window, is read as no limit on the border.
3. The item is looked up at each paint (`FUN_1403ac780`). With no icon to show: `WhenEmpty`.
4. With one: the icon, then for quality 1 to 7 the rarity border, in the same rect (the bag window's is 2 larger), then
   `UI_BK3_ItemDrag_OriginalNoGlow` while this window is the drag's source (`ui + 0xd38`).
5. While it is the drag's target (`ui + 0xd40`): `UI_BK3_ItemDrag_DestinationNoGlow` if the class's own query (section 5)
   accepts, else `UI_BK3_ItemDrag_DestinationDeniedNoGlow`.

No count, cooldown, new, or cannot-use mark is drawn, and the icon is not tinted during a drag. The quality is the item
instance's (`item + 0x48`), else the `Item2` row's (`+0x158`).

**PROVISIONAL:** with no item the client asks `FUN_1403976a0` for an icon by the place (not read); Openstar takes it to
give none, so that `WhenEmpty` shows.

## 3. Tooltip (`FUN_1406d9120`)

Each mouse move in the client rect sends `GenerateTooltip(3, item, n)` (format `iOi`), whether or not the window has a
tooltip, with nil for an empty slot: the Character addon then shows the slot's name. `n` is read out of the 8 bytes of
the place; **PROVISIONAL:** the low half, the location, so 0. No stock handler uses it. After that comes what any window
does (`FUN_1400d23b0`, vtable `+0x80` is the common `FUN_1400cde40`): type 0 while it has no tooltip.

## 4. Mouse (`FUN_1406d8d50`, `FUN_1406d8e10`, `FUN_1406d9120`)

A press counts only with no drag on. A click is a press and a release in the client rect, with an item in the slot.
Modifiers (`ui + 0xb3c`): Shift 1, Ctrl 2, Alt 4.

| Click | Effect |
|---|---|
| Alt + left | event `CraftingModItem(item)`, for an item with an `itemBudgetId` (`item2 + 0x168`) |
| other left | the drag of section 5 |
| Ctrl + right | event `ShowItemInDressingRoom(item)` |
| Shift + right | event `ItemLink(item)` |
| Alt + right | event `ToggleItemContextMenu(item)` |
| other right | the item goes to the first empty inventory slot (`FUN_1403c17d0`, `bag-window.md` §10); nothing if full |

There is no `ItemClick` event. A left press held more than 125 ms that moved further than 48 (squared distance) starts
the drag too.

## 5. Drags

- **Out:** `"DDBagItem"` by `FUN_1400e9500` (`Apollo.BeginDragDrop`'s) with the item's icon and
  `location << 8 | slot` (-1 for a location of 300 or more). **PROVISIONAL:** the last argument, where the bag window
  passes the count's text, is the name of the item's `UI_BK3_ItemDrag_Quality_*` sprite. What is drawn of it is not read,
  and Openstar draws nothing.
- **Query** (`FUN_1406d8c90`): Accept for `"DDBagItem"`, Invalid for any other drag.
- **Drop** (`FUN_1406d8cd0`): a `"DDBagItem"` is moved to this slot (0x0182, `FUN_140399de0` with the place given), with
  the checks of `bag-window.md` §10.
- **Not built:** vtable `+0x178` (`FUN_1406d92f0`), which with an argument of 1 starts the drag again as a click-stick one
  (`FUN_1400e9780`) and returns true. By its shape it is the source's `DragDropCancel` with `DroppedOnNothing`, which
  would leave an item dropped on nothing stuck to the mouse `[unproven]`: the base `FUN_1400d2970` is not read. `+0x170`
  (`FUN_1406d92e0`) only forgets the presses.

## 6. Methods

| Method | Result |
|---|---|
| `GetItem()` (`FUN_1406d9410`) | the item in the slot; no value without one |
| `SetContentId()` (`0x140001ba0`) | nothing |
| `GetSprWhenEmpty()` (`FUN_1406d96e0`) | the name of the `WhenEmpty` sprite, nil if there is no such sprite. **PROVISIONAL:** Openstar gives the name as the form has it; the client gives the sprite's own, which may lack the sheet's prefix |

The inspect code of the Character addon calls `GetWindowSubclass():SetItem(item)` on these windows. `SetItem` is not a
method of this class.

## 7. Check

In Openstar on a live character (2026-12-22): the Character window shows its seven equipped items in their slots with
their borders, the `WhenEmpty` sprites in the other seven, and the item's tooltip. The Inventory's and the bank's bag
slots, and a capture of the original client, were not looked at.
