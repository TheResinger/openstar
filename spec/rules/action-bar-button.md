---
title: The ActionBarButton's Paint and Mouse (icon, key, count, clicks)
status: derived
date: 2026-12-23
client_functions:
  - FUN_14039a040
  - FUN_1405c8130
  - FUN_140398400
  - FUN_1404d9450
  - FUN_1405c9900
  - FUN_1405c9b90
  - FUN_1405c8ec0
  - FUN_1406c5440
  - FUN_1406c5d70
  - FUN_1406c5f80
  - FUN_1406c69b0
  - FUN_1406c3de0
  - FUN_1406c6db0
  - FUN_1406c7400
  - FUN_1406c5860
  - FUN_1406c85c0
  - FUN_1406c8740
  - FUN_1406c8fb0
  - FUN_140130ce0
  - FUN_140130e00
  - FUN_1400c3d70
  - FUN_1400c3e20
  - FUN_1400c3f20
  - FUN_1400cf460
  - FUN_1400ce4e0
  - FUN_1403bd2f0
  - FUN_1405650e0
  - FUN_1406c5a40
  - FUN_1406c5d00
tables:
  - InputAction.tbl
  - Prerequisite.tbl
  - PrerequisiteType.tbl
  - Spell4.tbl
  - SpellCoolDown.tbl
files:
  - UI/ActionBarFrame/ActionBarFrame.xml
  - UI/HUDAlerts/HUDAlerts.xml
  - UI/HUDInteract/HUDInteract.xml
  - UI/InputMap_Base.xml
---

# The ActionBarButton's Paint (`WildStar64.exe` Build 16042)

Openstar: `openstar-ui`'s `render.rs` (`draw_shortcut_icon`, `draw_shortcut_hotkey`, `draw_shortcut_cooldown`), fed each frame by
`openstar-lua`'s `window.rs` (`update_action_buttons`) from `action_bar.rs` and `keybinding.rs`. The mouse (§5) is
`openstar-ui`'s `input.rs` (`ShortcutSignal`), acted on by `action_bar.rs` (`action_bar_mouse`).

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
  casting, and passes the failures it collected to the shortcut's vtable `+0x88` `[code]`.
- That is `FUN_1405c8130(shortcut, spell, failures)`, by its place in the vtable `[code]`. It does nothing without a
  failure. With one it sets the colour to (0.8, 0, 0), whatever failed; only a spell whose last failure is 104
  (`TargetRangeMin`) and that aims at the ground (target type 4, 7 or 8) is left alone, unless it is the one being aimed
  `[code]`. A timer the ability queue covers is no failure (`ability-queue.md` §5).
- Unless the last failure is a cooldown (14 to 16) or 25, it also sets 0.4 grey at `+0xe0` with its switch at `+0x104`,
  taken to be the darkened icon `[inferred]`; for a cooldown it sets `+0xf0` to 0.4, whose use is not read `[code]`.
- The red is (0.8, 0, 0), and the icon is darkened as well `[capture]`.
- On a level 3 Esper with no Psi Points, no target and out of combat, two of the four keys are red `[capture]`:
  - Mind Burst costs one Psi Point (`innateCostType0` 6, `innateCost0` 1) `[table]`.
  - Spectral Form, the innate (`Spell4` 58586), has `prerequisiteIdCasterCast` 903: one condition of type 28, whose
    text is "You must be in combat" (`localizedTextIdFailure` 558197, and `PrerequisiteType.tbl` 28's own error text)
    `[table]`. That this is the failure the check reports is `[inferred]`: `FUN_140398800`, which collects most of
    them, is not read, and the key has not been seen in combat.
  - The two free abilities, white, have neither.
- **While the player is dead** the abilities are red by the same check: `FUN_1403ace00` -> `FUN_1403ae8c0` ->
  `FUN_1403afb10` holds the caster to the spell's `Spell4Conditions` row (`Spell4.spell4ConditionsIdCaster`, the bits
  in [mounts-and-taxis.md](mounts-and-taxis.md) §3.2). Bit 0x001 of `conditionMask` looks at the player's dead flag
  (`+0x250`) or a unit kind of 23 (Ghost); with the bit clear in `conditionValue` a dead caster fails with 57
  (`Caster_CannotBeDead`), with it set a living one with 58 `[code]`. 57 is no cooldown, so the icon is darkened too.
  The button has no rule of its own for death. A spell whose row does not look at the bit (or without a row) stays white.

## 4. The count (`FUN_1406c6db0`) `[code]`

The shortcut's display record (vtable `+0x78`) has two strings: `+0x68`, and `+0x40` for when that one is empty. The
text is written in the font at `+0xc00`, white, in the content rect with its right less `+0xc18` and its bottom less
`+0xc1c`, with text flags 2. The font follows the two hotkey fonts and is taken to be `CountFontAttribute`
`[unproven]`; it is not the key's.

With the `+0x68` string set and the display's `+0x8c` above 0, the recharge bar is drawn over the rect the
`RechargeBar*Anchor*` attributes give (`+0xb90`): the empty sprite (`+0x888`), then the full one (`+0x8b8`) clipped to
the bottom `+0x8c` of it.

## 4a. The cooldown `[code]`

**There is no radial sweep on an action bar button.** The global cooldown is a dark sheet that shrinks upwards; any other
cooldown is the darkened icon with the time left.

### Which cooldown (`FUN_1405650e0`)

The shortcut's vtable `+0x90` (`0x1405c83b0`) fills three fields of its display record (`shortcut + 0x10`) from
`FUN_1405650e0(unit, spell, &fraction, &global, &remaining)`. `GameLib.GetStuckCooldowns` and the item slots use the same
function.

1. A spell with a channel record (spell `+0x50`), while the current cast (`ability-queue.md` §2.1) is of this spell or
   shares one of its cooldown groups: the fraction is 1 and nothing is drawn.
2. The global cooldown, when it holds the spell back (`FUN_1403bd2f0`: `globalCooldownEnum` 0 or 2). A press-hold or
   charge-release spell is left out while it is in the set at `world + 0x1588` (`0x1403bf980`), kept by the button-down
   path **PROVISIONAL**.
3. The spell's own cooldown (type 1) replaces it only when it has **longer** left, and then each of its groups (type 2)
   the same way. A group's whole length is its `SpellCoolDown.cooldownTime`, or the spell's own cooldown when that is 0.

| Display | |
|---|---|
| `+0x84` | the part that is **gone**: 1 - left / whole; 0 with nothing running |
| `+0x80` | the global cooldown is the one shown |
| `+0x88` | what is left, in ms |

### When it is drawn (`FUN_1400cf460`, `FUN_1400ce4e0`)

After a window's own paint, `FUN_1400cf460` asks its vtable `+0x48` for a fraction (the button's, `0x1406c59f0`, is the
larger of a window's own progress and the display's `+0x84`) and draws the sweep only while it is above 0 and below 1.
`FUN_1400ce4e0` has two ways, by bit 4 of the window's `+0x1d`:

- clear: the window's vtable `+0x100` runs up to four times, clipped to the quarters that are left (`FUN_1400cde90` below
  0.25, `FUN_1400cdfb0` below 0.5, `FUN_1400ce150` below 0.75, `FUN_1400ce2f0` always), darkened with
  (0.15, 0.15, 0.15, 0.75) from `+0xf8` until `+0x108`. This is the clock-like sweep;
- set: `+0x100` runs once with no clip.

The ActionBarButton's constructor `FUN_1406c3de0` sets the bit (at `0x1406c42ef`), the only place in the executable that
writes it. So `+0x100`, `FUN_1406c5d00`, runs once.

### What is drawn (`FUN_1406c5d00`, `FUN_1406c5a40`)

Nothing without a display or with class flag bit 14 (`+0x298`). Otherwise, over the content rect (§2):

- **The global cooldown** (`+0x80` set): the sprite at `+0x828`, `sprAS_GCD_OverlayFill`, in white, with the rect's
  bottom raised by the fraction gone of its height. The sprite is stretched into what is left, not cut: its bright lower
  edge rides up the icon. No time is written and the icon is not darkened.
- **Any other**: unless the button has `UseBaseButtonArt` (bit 11), the icon again in (0.15, 0.15, 0.15, 0.75), whole
  however much is gone; and the time left in the font at `+0xc08`, white, centred both ways (text flags 5), with the
  texts 0x790f0 to 0x790f3: under 1,000 ms `%.1fs` of the seconds without its leading character, under 100,000 `%ds`,
  under 3,600,000 `%dm` of `(ms + 30000) / 60000`, else `%dh`.

The constructor loads `+0xc08` with `CRB_HeaderMedium`, `+0xc00` with `Thick` and the two hotkey fonts with
`CRB_Pixel_O`, before the form's attributes. That `CooldownFontAttribute` sets `+0xc08` is taken from its name
`[unproven]`. An item slot (`FUN_1406d1da0`) draws the same through `FUN_1406c5a40`, unless the display's `+0x90` or
`+0x94` is set (its spell is the current cast, without or with a channel record).

The constructor's other art: `sprAS_Prompt_Resource` (`+0x738`), `sprAS_ChannelCast` (`+0x768`, drawn while `+0x90` or
`+0x94` is set), `sprAS_ButtonPress` (`+0x798`), `sprAS_ReadyFlash` (`+0x7c8`), `sprAS_Interrupt` (`+0x7f8`) and
`sprAS_OffCooldownFlash` (`+0x858`).

Openstar draws both kinds on the ActionBarButton (`render.rs`, `draw_shortcut_cooldown`; `combat_state.rs`,
`shown_cooldown`). A bag's item has both kinds too, the
global one with `sprAS_GCD_Fill` (`bag-window.md` §3). Neither the channel art nor the flashes are drawn.

## 5. The mouse `[code]`

The class's vtable is `0x140b70780` and ends at `+0x238`; its base is the Button (`FUN_140130ce0` at `+0x140`). The
table that follows it at `0x140b709c0` is another class's.

| Slot | Function | What it does |
|------|----------|--------------|
| `+0x140` down | `0x1406c85a0` | `button + 0xc20 = (form + 0xb3c >> 1) & 1`, then the Button's `FUN_140130ce0` |
| `+0x138` move | `FUN_1406c8740` | a drag, below; else the Button's `FUN_140130fc0` |
| `+0x148` up | `FUN_1406c85c0` | with `+0xc20` set, pressed, `ContentType` `ABar` or `GCBar` and `DAT_140c65c3c` clear: `FUN_1406c8fb0(button, 1)` picks the shortcut up; else `+0xc20 = 0` and the Button's `FUN_140130e00` |
| `+0x238` signal | `FUN_1406c5860` | the shortcut's activate, below |

- **The Button's press** (`FUN_140130ce0(button, mouse button, point, flag)`): only the left button (any, with
  `button + 0x298` bit 7), and only with the mouse inside (`+0x1c` bit 0x80). It keeps the point (`+0x388`, `+0x38c`)
  and the time (`+0x3a4`) and asks the state machine at `button + 0x400` (`FUN_1400c3d70`): 3 for a push button
  (it becomes pressed, bits 0x20 and 0x40 of `+0x59c`), 7 for a check button, 2 for the third kind, 9 when it is
  disabled. 3 sends signal `0x21`; 2 sends `0x21` then `0x20`.
- **The Button's release** (`FUN_140130e00` -> `FUN_1400c3e20`): nothing unless pressed. A push button gives 2 with
  the mouse still inside, which sends signal `0x22` and then `0x20`, and 5 outside, which sends `0x23`.
- **The signal** (`FUN_1406c5860(button, signal, mouse button, flag)`): with no shortcut (`FUN_1406c5440`) it
  returns 1 and nothing else happens. Otherwise it calls the shortcut's activate (vtable `+0x40`), then the Button's
  own handler (`FUN_1401302c0`, the Lua events):

  | Signal | State passed |
  |--------|--------------|
  | `0x21` pressed | 2 with `spell.holdToContinueCasting` on (`DAT_140c45e50`), else 1 |
  | `0x22` released inside | 0 |
  | `0x23` released outside | 3 |
  | `0x1f` | 2, unless `spell.holdToContinueCasting` is on |

  The states are the key's (`key-bindings.md`, the action bar key): 2 presses, 0 releases, 1 and 3 are only
  remembered. The key calls 1 and then 2 at once or from its timer (`FUN_1404da870`); the mouse path starts no timer.
  What sends `0x1f` was not found (no call of `+0x238` loads it as a constant) `[unproven]`.
- **Outside the button.** With `spell.holdToContinueCasting` on, a release outside passes 3, which sends nothing
  (`FUN_1405c9900`): the ability stays held until a later release reaches it `[code]`.
- **Dragging** (`FUN_1406c8740`): while pressed, with `DAT_140c1d18f` clear or `+0xc20` set, once the mouse is more
  than `0x30` squared pixels from the press point and 125 ms have passed, a button whose `ContentType` is `ABar` or
  `GCBar` starts a drag of its shortcut (`FUN_1406c8fb0(button, 0)`, drag type `DDActionBar`) when `DAT_140c65c3c` is
  clear.

### 5.1 The pressed art `[code]`

The paint draws the overlay at `+0x798`, the sprite `sprAS_ButtonPress` (loaded by `FUN_1406c3de0`), over the content
rect after the icon while the button's state (`FUN_1400c39e0`) is 1 or 3, and also while the shortcut's key is held
(§3.1). `FUN_1400c39e0` is not read; 1 and 3 are taken to be the two pressed states `[inferred]`. While the button is
held, the pressed bit follows the mouse-inside bit (`FUN_1400c3f20`), so the art goes when the mouse leaves. The icon's
1.4 tint is for the mouse being inside (`+0x1c` bit 0x80), pressed or not.

### 5.2 The built-ins' activates `[code]`

A `GCBar` button's signal reaches the built-in's own vtable `+0x40` (read from the executable):

| Built-in | `+0x40` | What it does |
|---|---|---|
| 2 innate | `0x14077e0b0` | jumps to `FUN_1405c9b90`, which reaches the ability shortcut's activate `FUN_1405c9900` |
| 9 loot | `0x14077ebf0` | state 0 only: `FUN_140398400`, the vacuum |
| 17 interact | `0x14077f810` | state 0 only: `FUN_1404d9450(world, 1)`, the Interact action |
| 18, 19, 20, 28, 29 recalls | `FUN_1405c9b90` | the ability activate, for the bound spell |
| 26 mount | `0x14077fc70` | binds the mount spell (`world + 0x7f6c`), then `FUN_1405c9b90` |
| 27 potion | `0x14077fd20` | binds the potion item, then `FUN_1405c9b90` |

The other built-ins have their own handlers, which were not read.

### 5.3 The stock buttons `[table]`

The mouse reaches the main bar's slot buttons (`LASBar`, `ABar`), the innate and potion buttons and the recall buttons.
The mount button (ActionBarFrame `ActionBarMount`), the loot prompt (HUDAlerts `LootBtn`), the interact prompt
(HUDInteract `InteractBtn`), the crowd control progress button and the `RMSBar` shortcuts have `IgnoreMouse="1"` in
their forms, and no stock script changes it, so a click does not land on them. Whether the real client's prompts answer
a click all the same was not checked.

## Open

- `[unproven]` The rest of the failures `FUN_140398800` collects. Openstar checks the cast in progress, the cooldowns,
  the spell's Focus and class resource costs and its caster prerequisite.
- `[unproven]` The text of an unbound key (`0x140b39ff8`); Openstar writes none.
- `[unproven]` The mouse sprites' names; Openstar writes the button's short name.
- `[unproven]` The attributes behind `+0xc10` and `+0xc14`, and the hotkey fonts of a button that names none; Openstar
  writes no key in either case.
- `[unproven]` What sends signal `0x1f` (§5); Openstar sends nothing for it.
- Not built, of the mouse: dragging a shortcut (`FUN_1406c8740`, `FUN_1406c8fb0`), the pressed art while the key is held,
  the mouse-over tint, the vacuum's sound, and the activates of the built-ins §5.2 does not list and of the potion.
- Not built: automatic mouse mode, the count, the recharge bar, and the bars whose shortcuts are not modelled (a
  click on one does nothing).
