---
title: The ActionBarButton's Paint (icon, key and count)
status: derived
date: 2026-12-22
client_functions:
  - FUN_14039a040
  - FUN_1405c8ec0
  - FUN_1406c5440
  - FUN_1406c5d70
  - FUN_1406c5f80
  - FUN_1406c69b0
  - FUN_1406c6db0
  - FUN_1406c7400
tables:
  - InputAction.tbl
  - Prerequisite.tbl
  - PrerequisiteType.tbl
  - Spell4.tbl
files:
  - UI/ActionBarFrame/ActionBarFrame.xml
  - UI/InputMap_Base.xml
---

# The ActionBarButton's Paint (`WildStar64.exe` Build 16042)

Openstar: `openstar-ui`'s `render.rs` (`draw_shortcut_icon`, `draw_shortcut_hotkey`), fed each frame by
`openstar-lua`'s `window.rs` (`update_action_buttons`) from `action_bar.rs` and `keybinding.rs`.

The control draws the key under its icon itself. The stock ActionBarFrame addon never sets one.

## 1. Order (`FUN_1406c7400`) `[code]`

- With `UseBaseButtonArt` (class flags `+0x298`, bit 11) the plain button paint `FUN_140130420` runs and nothing below.
  Stock users are the pet bar (ClassResources, ContextMenuPlayer), the loot and interact prompts, the crowd control
  progress button and the recall buttons (HousingDatachron, RecallFrame), whose `Base` art is then the button's.
- Without a shortcut (`FUN_1406c5440`) only `FUN_1406c72a0` runs: no icon, key or count.
- Otherwise: the icon (`+0x708`) and its overlays over the content rect, then `FUN_1406c6db0` (§3, §4),
  `FUN_1406c7370` and `FUN_1406c72a0`.

## 2. The content rect (`FUN_1406c5d70`) `[code]`

The client rect. With `DrawShortcutBottom` (bit 13) its bottom goes up by the line height (`+0x5c`) of the hotkey font:
the long one (`+0xbf0`, `LongHotkeyFontAttribute`) for a hotkey text (`+0x5e8`) longer than one character, else the
short one (`+0xbf8`, `ShortHotkeyFontAttribute`). It is then scaled about its centre by the `+0x620` animation.

## 3. The key

`FUN_1406c6db0` calls `FUN_1406c5f80(button, action)`, which writes the key, when bit 2 or bit 13 of the class flags is
set and `FUN_1406c69b0(button)` gives an action (0 or more) `[code]`. Bit 2 is taken to be `DrawHotkey` `[unproven]`.

### 3.1 The action (`FUN_1406c69b0`) `[code]`

By content type (`+0x5b8`) and id (`+0x5d8`):

| Content type | Id | Action | `InputAction.tbl` |
|---|---|---|---|
| `SBar` | `id` / 12 is 1 | 190 + `id` % 12 | `PrimaryPetActionBar_Slot1` onward |
| `SBar` | 84..89 | 134 + `id` % 12 | `FloatingActionBar_Slot1..6` |
| `SBar` | 90 | 218 | `FloatingActionBar_Slot7` |
| `LASBar`, `RMSBar` | any | 49 + `id` % 12 | `LimitedActionSet1..8`, `CastGadgetAbility`, `CastPathAbility` |
| `ABar` | any | 49 + `id`, not checked against the bar's size | `ActionBar1_Slot1` (61) for id 12 |
| `TSQBar`, `TSQOBar`, `TSPEOBar`, `TSCBar` | any | 48 | `CastObjectiveAbility` |
| `TSMBar` | any | 35 | `PathAction` |
| `GCBar` | 5 | 33 | `SprintModifier` |
| `GCBar` | 2 | 123 | `CastInnateAbility` |
| `GCBar` | 26 | 197 | `Mount` |
| `GCBar` | 27 | 198 | `UsePotion` |
| any other | | -1: no key | |

The pressed overlay (`+0x798`) has its own lookup in `FUN_1406c7400`, which asks the input manager (`world + 0x7588`,
vtable `+0xc8`) whether the action is held. It differs in two places: it has no action for `GCBar` 26 and 27, and it
takes every `SBar` id outside 12..23 as 134 + `id` % 12.

On the stock main bar the mount button shows no key, as its form has `DrawShortcutBottom="0"`, and the potion button is
only shown while the player carries a potion (`RedrawPotions`) `[lua]`.

### 3.2 The text (`FUN_1406c5f80`) `[code]`

- Nothing is written without a shortcut, or for one of type 0 (vtable `+0x08`).
- **Binding slot.** Slot 1 when it is bound, else slot 0. In automatic mouse mode (`FUN_14055a260(world + 0x7330)`,
  `key-bindings.md`) slot 2 when it is bound, else slot 0.
- **Name.** The short name (`key-bindings.md` §2, vtable `+0xf8` with `short` 1).
- **Mouse.** The left, right and middle buttons and the wheel up and down (codes 0, 1, 2, 5, 6) are sprites instead,
  drawn after the short modifier prefix (vtable `+0x100`), or alone without one: pairs at `+0x9a8`, `+0xa08`, `+0xa68`,
  `+0xac8` and `+0xb28`, the second of each (`+0x30`) while the text colour is not white. Codes 3 and 4 are named.
- **No binding.** For an unknown action or an unbound slot the text is the constant at `0x140b39ff8`. It is not empty
  (its length count starts at 1); what it says is not read.
- **Font.** The long hotkey font for more than one character, else the short one.
- **Place with `DrawShortcutBottom`.** Centred (text flags 1) in the bottom line of the client rect, as high as the
  **long** font's line whichever font the text takes. A mouse sprite moves the text left by half its width plus one.
- **Place without it.** The content rect (§2) with its left plus `+0xc10` and its top plus `+0xc14`, top left (flags 0),
  or with word breaks (flags 0x10) for the long font. No stock form has `DrawHotkey="1"` without
  `DrawShortcutBottom="1"` `[lua]`.
- **Too wide.** The text is measured first; wider than its rect, with the sprite, it is squeezed horizontally to fit.
- **Colour.** The window's text colour (`+0x2c4`). There is no other colour here.

The place, the short names and the fonts agree with a new character's main bar (R, 1, 2, 3) `[capture]`.

### 3.3 When it is red

- The refresh each frame (`FUN_1405c8ec0`) first resets the shortcut's display, its colour (`+0xd0`) to white. For an
  ability, a `LASBar` or a `GCBar` shortcut (types 13, 4 and 3) it then runs the cast check `FUN_14039a040` without
  casting, and passes the failures it collected to the shortcut's vtable `+0x88` `[code]`, which is taken to set the
  colour `[unproven]`.
- The red is (0.8, 0, 0), and the icon is darkened as well `[capture]`.
- On a level 3 Esper with no Psi Points, no target and out of combat, two of the four keys are red `[capture]`:
  - Mind Burst costs one Psi Point (`innateCostType0` 6, `innateCost0` 1) `[table]`.
  - Spectral Form, the innate (`Spell4` 58586), has `prerequisiteIdCasterCast` 903: one condition of type 28, whose
    text is "You must be in combat" (`localizedTextIdFailure` 558197, and `PrerequisiteType.tbl` 28's own error text)
    `[table]`. That this is the failure the check reports is `[inferred]`: `FUN_140398800`, which collects most of
    them, is not read, and the key has not been seen in combat.
  - The two free abilities, white, have neither.

## 4. The count (`FUN_1406c6db0`) `[code]`

The shortcut's display record (vtable `+0x78`) has two strings: `+0x68`, and `+0x40` for when that one is empty. The
text is written in the font at `+0xc00`, white, in the content rect with its right less `+0xc18` and its bottom less
`+0xc1c`, with text flags 2. The font follows the two hotkey fonts and is taken to be `CountFontAttribute`
`[unproven]`; it is not the key's.

With the `+0x68` string set and the display's `+0x8c` above 0, the recharge bar is drawn over the rect the
`RechargeBar*Anchor*` attributes give (`+0xb90`): the empty sprite (`+0x888`), then the full one (`+0x8b8`) clipped to
the bottom `+0x8c` of it.

## Open

- `[unproven]` What turns the key red: the shortcut's vtable `+0x88` (of the innate's, `0x140b77af0`) and the failures
  `FUN_140398800` collects. Openstar checks the spell's Focus and class resource costs and its caster prerequisite.
- `[unproven]` The text of an unbound key (`0x140b39ff8`); Openstar writes none.
- `[unproven]` The mouse sprites' names; Openstar writes the button's short name.
- `[unproven]` The attributes behind `+0xc10` and `+0xc14`, and the hotkey fonts of a button that names none; Openstar
  writes no key in either case.
- Not built: automatic mouse mode, the count, the recharge bar, and the bars whose shortcuts are not modelled.
