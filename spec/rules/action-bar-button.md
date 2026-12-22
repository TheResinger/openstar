---
title: The ActionBarButton's Paint (icon, key and count)
status: derived
date: 2026-12-22
client_functions:
  - FUN_1406c5440
  - FUN_1406c5d70
  - FUN_1406c5f80
  - FUN_1406c69b0
  - FUN_1406c6db0
  - FUN_1406c7400
tables:
  - InputAction.tbl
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
- Without a shortcut (`FUN_1406c5440`) only `FUN_1406c72a0` runs: no icon, key or count.
- Otherwise: the icon (`+0x708`) and its overlays over the content rect, then `FUN_1406c6db0` (§3, §4),
  `FUN_1406c7370` and `FUN_1406c72a0`.

## 2. The content rect (`FUN_1406c5d70`) `[code]`

The client rect. With `DrawShortcutBottom` (bit 13) its bottom goes up by the line height (`+0x5c`) of the hotkey font:
the long one (`+0xbf0`, `LongHotkeyFontAttribute`) for a hotkey text (`+0x5e8`) longer than one character, else the
short one (`+0xbf8`, `ShortHotkeyFontAttribute`). It is then scaled about its centre by the `+0x620` animation.

## 3. The key

- `FUN_1406c6db0` calls `FUN_1406c5f80(button, action)`, which writes the key, when bit 2 or bit 13 of the class flags
  is set and `FUN_1406c69b0(button)` gives an action (0 or more) `[code]`. Neither function has been read. Bit 2 is
  taken to be `DrawHotkey` `[unproven]`.
- **The action.** `FUN_1406c7400` asks the input manager (`world + 0x7588`, vtable `+0xc8`) whether an action is held,
  to draw the pressed overlay (`+0x798`). It picks it by content type (`+0x5b8`) and id (`+0x5d8`) `[code]`:

  | Content type | Id | Action | `InputAction.tbl` |
  |---|---|---|---|
  | `0x140b39778`, taken as `ABar` | `id` | 49 + `id` | `ActionBar1_Slot1` (61) for id 12 |
  | `LASBar`, `0x140b39758` | `id` | 49 + `id` % 12 | `LimitedActionSet1..8`, `CastGadgetAbility`, `CastPathAbility` |
  | `TSPEOBar`, `0x140b39a38`, `0x140b39a48`, `0x140b399f0` | any | 48 | `CastObjectiveAbility` |
  | `0x140b39a28` | any | 35 | `PathAction` |
  | `0x140b39730`, taken as `GCBar` | 5 | 33 | `SprintModifier` |
  | `0x140b39730`, taken as `GCBar` | 2 | 123 | `CastInnateAbility` |
  | `0x140b39788` | `id` / 12 is not 1 | 134 + `id` % 12 | `FloatingActionBar_Slot1` onward |
  | `0x140b39788` | `id` / 12 is 1 | 190 + `id` % 12 | `PrimaryPetActionBar_Slot1` onward |

  The names given by address were not read. The two "taken as" follow from the actions their ids lead to. That
  `FUN_1406c69b0` picks the same actions is `[unproven]`; a new character's main bar agrees (R, 1, 2, 3) `[capture]`.
- **Place** `[capture]`. In the line §2 leaves under the icon, centred, on the innate and on `LASBar` slots 0 to 2 (all
  with `DrawShortcutBottom`, font `CRB_Pixel_O`). Where it goes with bit 2 alone is `[unproven]`; no stock form has
  `DrawHotkey="1"` without `DrawShortcutBottom="1"` `[lua]`.
- **Colour** `[capture]`. White, or (0.8, 0, 0) with the icon darkened as well. On a level 3 Esper with no Psi Points
  and no target:
  - Mind Burst is red. It costs one Psi Point (`innateCostType0` 6, `innateCost0` 1) `[table]`.
  - Spectral Form, the innate, is red. Its `Spell4` row (58586) has no cost and no caster prerequisite `[table]`, so
    the cost is not the whole rule.
  - The two free abilities are white.

## 4. The count (`FUN_1406c6db0`) `[code]`

The shortcut's display record (vtable `+0x78`) has two strings: `+0x68`, and `+0x40` for when that one is empty. The
text is written in the font at `+0xc00`, white, in the content rect with its right less `+0xc18` and its bottom less
`+0xc1c`, with text flags 2. The font follows the two hotkey fonts and is taken to be `CountFontAttribute`
`[unproven]`; it is not the key's.

With the `+0x68` string set and the display's `+0x8c` above 0, the recharge bar is drawn over the rect the
`RechargeBar*Anchor*` attributes give (`+0xb90`): the empty sprite (`+0x888`), then the full one (`+0x8b8`) clipped to
the bottom `+0x8c` of it.

## Open

- `[unproven]` `FUN_1406c69b0`'s actions, among them whether it has one for the mount (197 `Mount`) and potion (198
  `UsePotion`) built-ins, and `FUN_1406c5f80`'s place, colours and the form of the key's name. Openstar names slot 0
  short, as `GetKeyBinding` does, and writes nothing for an unbound action.
- `[unproven]` When the key turns red. Openstar only checks the spell's Focus and class resource costs.
- Not built: the count, the recharge bar, the key with `DrawHotkey` alone, and the bars whose shortcuts are not
  modelled.
