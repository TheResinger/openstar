---
title: The Action Set Builder and its AMPs page (what the client answers the stock windows)
status: derived
date: 2026-12-25
client_functions:
  - FUN_1400cb0e0
  - FUN_1400cb3d0
  - FUN_1400d0f30
  - FUN_1400d2120
  - FUN_1400e1830
  - FUN_1400e9500
  - FUN_1400e9780
  - FUN_14014e8d0
  - FUN_1403b97a0
  - FUN_1403bb040
  - FUN_1403bbb90
  - FUN_1403bc9a0
  - FUN_1403cd930
  - FUN_1403cd9e0
  - FUN_1403cdd00
  - FUN_1403ce4a0
  - FUN_1403d1c60
  - FUN_1403d1ce0
  - FUN_1406da200
  - FUN_1406da4c0
  - FUN_1406da570
  - FUN_1406da7b0
tables:
  - Spell4TierRequirements.tbl
  - SpellLevel.tbl
  - EldanAugmentation.tbl
files:
  - UI/Abilities/AbilitiesBuilder.lua
  - UI/AbilityAMPs/AbilityAMPs.lua
---

# The Action Set Builder and its AMPs page

The window is the stock addon's; this is what it leans on. The messages have their own specs: `0x00B1`, `0x019D`, `0x0174`, `0x0175`, `0x0151`, `0x0152`,
`0x01A3`, `0x0169`. Checked against a real-client capture of 2026-12-25 (a level 50 Esper). Implemented in
`crates/lua/src/ability.rs`, `ability_book.rs`, `window.rs` and `crates/ui/src/drag.rs`.

## 1. An ability's entry (`FUN_1403bbb90`; `FUN_1403bc9a0` for tags 3, 4, 5 and 10)

| Key | Value |
|---|---|
| `bIsActive` | the Ability Book record of the current spec has a tier |
| `nCurrentTier` | the **staged** tier (map at `world + 0x1458`), else the record's (`0x1403bbfc0`) |
| `nMaxTiers` | the record's tier count |
| `tTiers[i].bIsActive` | tier <= `nCurrentTier`, so the staged one |
| `tTiers[i].nLevelReq` | tier 1: the class's `SpellLevel.characterLevel` for the spell, if it has a row; else the tier's level (§2) |
| `tTiers[i].bCanPurchase` | `FUN_1403bb040` (§2) |
| `tTiers[i].bPrereqLocked`, `strPrereqFailure` | the class's `SpellLevel` row for the **first** tier names a prerequisite (passed or not), and that one's failure text |

`strAbilityPerTierPointDescription` and the tiers' `strTierBonusDescription` ask for the texts `localizedTextIdLASTierPoint` and `localizedTextIdLASTier`, but all
three descriptions go through one formatter object, and the real client's answer in each of them is the ability's own description (30 of 30 abilities, all
tiers of each, in the capture). That the object keeps its first result is `[inferred]` from that. No stock addon reads the two.

The builder redraws from these after each click, so the tiers show what is staged before it is saved. Its list is sorted by tier 1's
`nLevelReq`.

## 2. The level a tier needs (`FUN_1403bb040`)

`Spell4TierRequirements.tbl` (`tierIndex`, `levelRequirement`) is kept at spell manager `+0x4f0` for tiers up to 10 (`0x140560d64`): tier 2 needs level 10,
then 5 more each, tier 10 level 50. Tier 1 has no row and needs 0. A spell is open to the player when the class's `SpellLevel` row for it, if any, has a level
they have reached and a prerequisite they pass, and their level reaches the tier's; for a spell with the tag `Path` the path level
`FUN_140491e90` gives counts instead of the tier's.

## 3. What is staged, and what drops it

| | Staged tiers and points (`world + 0x1458`, `+0x6DDC`) | Staged AMPs (`+0x6EB0`) | Event |
|---|---|---|---|
| 0x019D ActionSet (`FUN_1403b97a0`) | dropped | kept | `ActionSetError(result)` unless the result is 1 |
| 0x00B2 (`FUN_1403cd9e0`) | dropped | dropped | `AbilityBookChange` |
| 0x0175, result 0 (`FUN_1403cd930`) | dropped | dropped | `SpecChanged(spec + 1, 0)` |
| 0x0175, any other | kept | kept | `SpecChanged(current spec + 1, result)` |
| 0x01A3 AmpList (`FUN_1403d1c60`) | kept | dropped | `CharacterEldanAugmentationsUpdated` |
| 0x0152 (`FUN_1403d1ce0`) | kept | dropped, and the listed specs' AMPs | `CharacterEldanAugmentationsReset` |

`GetAvailablePower` takes the staged AMPs off the power that is left; `GetAvailableLockedInPower` does not (`FUN_1403cdd00` with 0 and 1).

## 4. An AMP's texts (`FUN_1403ce4a0`, `0x1403ceb06`)

`strTitle` and `strDescription` are `EldanAugmentation.localizedTextIdTitle` and `localizedTextIdTooltip`; when that **text** is empty, the name and the action bar
tooltip of the `spell4IdAugment` spell. Every row names a text, but nearly all of those texts are empty, so nearly every AMP shows its spell's. Both go through the
text formatter.

## 5. `AbilityItemWindow` and the mouse

- `SetAbilityId` (`FUN_1406da200`) keeps the ability's id whatever it is, but shows its icon only if the ability is in the player's list (`world + 0xA90`).
  An ability the player does not have yet is a black square.
- A left press (`FUN_1406da4c0`) sets `+0x401`; with `ListItem` it raises `AbilitySelected`. The window's `MouseButtonDown` is not raised.
- While it is held, a move (`FUN_1406da7b0`) of 7 pixels or more, or any move after 125 ms, starts a drag (`FUN_1400e9500`): type `DDSpellbookItem`, the icon, and
  the ability's index in the list as data. Only for an ability in the list, and with no drag on.
- Let go before that, without `ListItem`, the ability sticks to the mouse (`FUN_1406da570`, `FUN_1400e9780`).

## 6. Presses and drags among windows that lie over each other

- A press goes to the windows under the mouse from the top. One that ignores the mouse (`+0x290` bit 14: `IgnoreMouse`, or a plain window that does not say)
  gets its `MouseButtonDown` all the same, and the press goes on to what is under it unless a handler returned true (`FUN_1400d2120`). The builder's slots depend
  on it: `SlotMouseCatcher` lies over `SlotDisplay` and takes only the right button and a double click.
- A drag asks **every** window under the mouse, children before their parent (`FUN_1400d0f30`), and the first that does not pass it on is the target.
- When the target changes, the old one gets `DragDropTargetNotify(false)` and the new one `DragDropTargetNotify(true)` (`0x1400e7040`). A drag's first target is
  its source, so the source hears of it as the drag leaves: there the builder empties the slot.

## 7. A window's rect

`FUN_1400cb0e0` / `FUN_14014e8d0`: each edge is `trunc(base + point * size + offset)` in whole pixels, counted from the **parent's whole rect** (its template's
border included), less the parent's scroll position. `GetPos` and `GetRect` answer that rect: a child at the client area's left edge of a window with a 30 pixel
border is at 30, not 0.
