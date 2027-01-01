---
title: The ActionBarButton's Paint, States and Mouse (icon, key, count, refusals, prompts, flashes, clicks)
status: derived
date: 2026-12-26
client_functions:
  - FUN_1405a4b80
  - FUN_1403a8000
  - FUN_140565020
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
  - FUN_1406c7e60
  - FUN_1406c98e0
  - FUN_1405c8600
  - FUN_140398800
  - FUN_1403ace00
  - FUN_1403ae8c0
  - FUN_1403afb10
  - FUN_1403b0880
  - FUN_1403b1780
  - FUN_1403b2240
  - FUN_1403b2c40
  - FUN_140568540
  - FUN_1405a6c90
  - FUN_1405a6f40
tables:
  - InputAction.tbl
  - Prerequisite.tbl
  - PrerequisiteType.tbl
  - GameFormula.tbl
  - Spell4.tbl
  - Spell4CastResult.tbl
  - Spell4CCConditions.tbl
  - Spell4Conditions.tbl
  - Spell4Runner.tbl
  - Spell4TargetMechanics.tbl
  - Spell4ValidTargets.tbl
  - SpellCoolDown.tbl
files:
  - UI/ActionBarFrame/ActionBarFrame.xml
  - UI/HUDAlerts/HUDAlerts.xml
  - UI/HUDInteract/HUDInteract.xml
  - UI/InputMap_Base.xml
---

# The ActionBarButton's Paint (`WildStar64.exe` Build 16042)

Openstar: `openstar-ui`'s `render.rs` (`draw_shortcut_icon`, `draw_shortcut_hotkey`, `draw_shortcut_cooldown`), fed each frame by
`openstar-lua`'s `window.rs` (`update_action_buttons`) from `action_bar.rs`, `cast_check.rs` and `keybinding.rs`. The
tables' side of the checks is `openstar-rules`' `cast_rules.rs`. The mouse (§5) is
`openstar-ui`'s `input.rs` (`ShortcutSignal`), acted on by `action_bar.rs` (`action_bar_mouse`).

The control draws the key under its icon itself. The stock ActionBarFrame addon never sets one.

## 1. Order (`FUN_1406c7400`) `[code]`

- With `UseBaseButtonArt` (class flags `+0x298`, bit 11) the plain button paint `FUN_140130420` runs and nothing below.
  Stock users are the pet bar (ClassResources, ContextMenuPlayer), the loot and interact prompts, the crowd control
  progress button and the recall buttons (HousingDatachron, RecallFrame), whose `Base` art is then the button's.
- Without a shortcut (`FUN_1406c5440`) only `FUN_1406c72a0` runs: no icon, key or count.
- Otherwise: the icon (`+0x708`) and its overlays over the content rect, then `FUN_1406c6db0` (§3, §4),
  `FUN_1406c7370` and `FUN_1406c72a0`.

## 1a. The spell a button is `[code]`

An ability shortcut (types 4 and `0xd`) keeps a `Spell4Base` id (`+0x118`). `FUN_1405a4b80(ability, switched)` gives the
spell it is at the moment:

1. The ability's `Spell4` at its tier in the current spec (`FUN_1403bad30`; none when the Ability Book lacks it).
2. With `switched` set and `Spell4.spell4IdPetSwitch` (`+0x194`) not 0, it looks in the pet map (`world + 0x6fa0`) for a pet
   summoned by that very `Spell4` (`FUN_1403a8000`, [0x0068](../protocol/0x0068-PetSpawned.md)).
3. If one lives, the spell is the ability of the switch spell's `Spell4Base` at **its** tier in the Ability Book
   (`FUN_140565020`), not the row the column names. When the book lacks that ability the summon stays.

- `switched` is 1 for the refresh (`FUN_1405c8600`: icon, prompts, charges), the state and the cooldown, the activate
  (`FUN_1405c9900`), the press and the cast (`FUN_1403bd3d0`, `FUN_1403bd6d0`), the cast check (`FUN_14039a040`) and an
  AbilityItemWindow's tooltip (`FUN_1406da6a0`). `ActionBarButton:GetContent` passes 0 for its `spell`, so it stays the summon.
- `FUN_1405645b0`, which gives the icon, makes the same switch.
- The request still names the summon's place in the ability list; the server casts the pet's ability for it.
- `[table]` 43 `Spell4` rows have the column set. The Engineer's four bots do at every tier: Artillerybot (base 27002) with
  34051, Bruiserbot (27082) with 21192, Repairbot (26998) with 21307, Diminisherbot (27021) with 47569. Their summons ask for
  prerequisite 23199, which fails with two bots out; the bots' abilities do not ask for it.

Openstar: `Units::pet_switched` (`crates/lua/src/pet.rs`), used by `Units::ability_by_base`.

## 2. The content rect (`FUN_1406c5d70`) `[code]`

The client rect. With `DrawShortcutBottom` (bit 13) its bottom goes up by the line height (`+0x5c`) of the hotkey font:
the long one (`+0xbf0`, `LongHotkeyFontAttribute`) for a hotkey text (`+0x5e8`) longer than one character, else the
short one (`+0xbf8`, `ShortHotkeyFontAttribute`). It is then scaled about its centre by the `+0x620` animation, and moved sideways by the
`+0x6c0` one (§8). The scale is always 1: the constructor starts it there and the update only ever sends it to 1.

## 3. The key

`FUN_1406c6db0` calls `FUN_1406c5f80(button, action)`, which writes the key, when bit 2 or bit 13 of the class flags is
set and `FUN_1406c69b0(button)` gives an action (0 or more) `[code]`. The bits are the attributes of the form in the
order of the names at `0x140b395f0`, which `FUN_1406c98e0` reads: bit 2 is `DrawHotkey`, 7 `ProcessRightClick`, 11
`UseBaseButtonArt`, 12 `DisallowDragDrop`, 13 `DrawShortcutBottom` and 14 `HideCoolDown` `[code]`.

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
- **The window's own text.** While the button has a shortcut, `FUN_1406c7e60` gives the window the shortcut's text (display
  `+0x28`, by the window's vtable `+0x50`) each frame. `FUN_1405cacc0` empties it and no shortcut's refresh fills it, so
  the text of a form never shows beside the key: the quest tracker's button has `TextId="CRB_T"` `[lua]`.
- **Binding slot.** Slot 1 when it is bound, else slot 0. In automatic mouse mode (`FUN_14055a260(world + 0x7330)`,
  [camera.md](camera.md) §2.1) slot 2 when it is bound, else slot 0. The mode is asked on every paint (`0x1406c605a`), so
  no event tells the button of a change. The bindings' context conditions are not looked at.
- **The stock map** has a slot 2 for three actions, all with `AutomaticMouseMode="True"`: `LimitedActionSet1` the left
  mouse button, `LimitedActionSet2` the right, and `ToggleAutoRun` button 3, which no bar shows. So of the bars' buttons
  only the first two of the main bar change with the mode, from 1 and 2 to the left and right button's sprites. None of
  their actions has a slot 1 `[data]`.
- **Nothing else that names a key** follows the mode: `GameLib.GetKeyBinding` (the interact prompt, the stances, the path
  and quest keys) and `$(keybinding=id)` always take slot 0 ([key-bindings.md](key-bindings.md) §3). A script can ask for
  the mode with `GameLib.IsMouseLockOn` (`FUN_140702c10`), which no stock script does `[code]` `[lua]`.
- **Name.** The short name (`key-bindings.md` §2, vtable `+0xf8` with `short` 1).
- **Mouse.** The left, right and middle buttons and the wheel up and down (codes 0, 1, 2, 5, 6) are sprites instead,
  drawn after the short modifier prefix (vtable `+0x100`), or alone without one: pairs at `+0x9a8`, `+0xa08`, `+0xa68`,
  `+0xac8` and `+0xb28`, the second of each (`+0x30`) while the text colour is not white. The constructor
  `FUN_1406c3de0` loads them: `BK3:UI_BK3_MouseKey_BottomBar_Izq`, `_Rght`, `_Scrll`, `_ScrUp` and `_ScrDwn`, and the
  same names with `_Red` for the second (the left one's is `_Izq1_Red`). Codes 3 and 4 are named.
- **Place of a sprite** (`0x1406c63f9` to `0x1406c692f`). By itself it is centred in the line at its own width. After a
  prefix it starts a pixel after the text, in whole pixels, and the text is moved left by half the sprite's width plus one.
  Its top is centred over the long font's line, and it reaches down to that line's end. The art is 14 by 7 pixels, the top
  of a mouse with one of its buttons filled. The real-client capture of 2026-12-26, a bar in automatic mouse mode, has the
  left button's in red and the right one's in white, in the same place and size as Openstar's `[capture]`.
- **No binding.** For an unknown action or an unbound slot the text is the constant at `0x140b39ff8`: U+0095 between two
  apostrophes, in the long font as it has three characters `[code]`. 0x95 is the bullet in Windows-1252, so a bullet was
  most likely meant. As a code point it is a control character: Uniscribe, which lays the text out
  ([text-layout.md](text-layout.md)), gives it the space's glyph and no advance in the hotkey font, and each apostrophe 3
  pixels `[measured]`. So the real client shows two short ticks 3 pixels apart `[capture]` (the real-client capture of
  2026-12-26).
  **DELIBERATE DEVIATION**, agreed with the owner on 2026-12-26: Openstar writes the bullet, U+2022, between the
  apostrophes. The hotkey fonts' face, Segoe UI, has it.
- **Font.** The long hotkey font for more than one character, else the short one.
- **Place with `DrawShortcutBottom`.** Centred (text flags 1) in the bottom line of the client rect, as high as the
  **long** font's line whichever font the text takes. A mouse sprite moves the text left by half its width plus one.
- **Place without it.** The content rect (§2) with its left plus `LeftMargin` (`+0xc10`) and its top plus `TopMargin`
  (`+0xc14`, `FUN_1406c98e0`), top left (flags 0), or with word breaks (flags 0x10) for the long font. A margin the form
  does not name is 0: `FUN_1406c98e0` copies the four at `DAT_140c7ed50`, zeroed memory that nothing in the executable
  writes. No stock form has `DrawHotkey="1"` without `DrawShortcutBottom="1"` `[lua]`.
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
- What the icon looks like then is §6.
- The red is (0.8, 0, 0), and the icon is darkened as well `[capture]`.
- On a level 3 Esper with no Psi Points, no target and out of combat, two of the four keys are red `[capture]`:
  - Mind Burst costs one Psi Point (`innateCostType0` 6, `innateCost0` 1) `[table]`.
  - Spectral Form, the innate (`Spell4` 58586), has `prerequisiteIdCasterCast` 903: one condition of type 28, whose
    text is "You must be in combat" (`localizedTextIdFailure` 558197, and `PrerequisiteType.tbl` 28's own error text)
    `[table]`. The check reports it last of all (§6.2) `[code]`; in combat the key is white `[capture]`.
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
`+0xc1c` (`RightMargin` and `BottomMargin`), with text flags 2: right, at the top. The font is `CountFontAttribute`
(`FUN_1406c98e0`); it is not the key's.

For an ability with charges (`Spell4.abilityChargeCount` and its bonus, `FUN_1405a76a0`) the `+0x68` string is the
charges left (`FUN_1405a6c30`, 0x0914) as `%d`, and `+0x8c` the part of the recharge that is **left** (`FUN_1405a6f40`:
the timer against `Spell4.abilityRechargeTime` times the player's cooldown modifier, `+0xa04`).

- **The bonus** (`FUN_1405a76a0`, `world + 0x6db8`) is what the effects of type 90 on the player add to the most an ability
  can have: `dataBits00` the `Spell4Base` id, `dataBits01` how many (`spell-effects.md`), until each ends `[code]`. Of the
  12 such effects five are for abilities with charges of their own (Assassinate 23274, 28756 and 16336), the other seven for
  five abilities whose `abilityChargeCount` is 0 (21806, 35468, 38445, 20712, 24867) `[table]`. Openstar gives those five
  none: whether the client has a charge record for them was not read.
- **An item's shortcut** (type 1, the potion built-in) has how many of the item the player holds, equipped and in the bags
  (`FUN_1403ae990` with 0x303; `_ITEM-USE-ACTION-BARS.md` §2.5) `[code]`. It is written from 2 on and as `0` with none left;
  a single one has no number `[code]`.

With the `+0x68` string set and the display's `+0x8c` above 0, the recharge bar is drawn over the rect the
`RechargeBar*Anchor*` attributes give (`+0xb90`): the empty sprite (`+0x888`, `RechargeBarEmptyAttribute` in
`RechargeBarEmptyColorAttribute`), then the full one (`+0x8b8`, `RechargeBarFull...`) clipped to the bottom 1 - `+0x8c` of
it, the part that is done. Without the attributes both are `WhiteFill`, black and blue.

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
   charge-release spell is left out while it is in the set at `world + 0x1588` (`0x1403bf980`), that is while it is held
   (`ability-queue.md` §2.2).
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

Nothing without a display or with `HideCoolDown` (class flag bit 14). Otherwise, over the content rect (§2):

- **The global cooldown** (`+0x80` set): the sprite at `+0x828`, `sprAS_GCD_OverlayFill`, in white, with the rect's
  bottom raised by the fraction gone of its height. The sprite is stretched into what is left, not cut: its bright lower
  edge rides up the icon. No time is written and the icon is not darkened.
- **Any other**: unless the button has `UseBaseButtonArt` (bit 11), the icon again in (0.15, 0.15, 0.15, 0.75), whole
  however much is gone; and the time left in the font at `+0xc08`, white, centred both ways (text flags 5), with the
  texts 0x790f0 to 0x790f3: under 1,000 ms `%.1fs` of the seconds without its leading character, under 100,000 `%ds`,
  under 3,600,000 `%dm` of `(ms + 30000) / 60000`, else `%dh`.

The constructor loads `+0xc08` with `CRB_HeaderMedium`, `+0xc00` with `Thick` and the two hotkey fonts with
`CRB_Pixel_O`, before the form's attributes; `CooldownFontAttribute` sets `+0xc08` (`FUN_1406c98e0`). An item slot (`FUN_1406d1da0`) draws the same through `FUN_1406c5a40`, unless the display's `+0x90` or
`+0x94` is set (its spell is the current cast, without or with a channel record).

The constructor's other art is in §7 and §8.

Openstar draws both kinds on the ActionBarButton (`render.rs`, `draw_shortcut_cooldown`; `combat_state.rs`,
`shown_cooldown`). A bag's item has both kinds too, the
global one with `sprAS_GCD_Fill` (`bag-window.md` §3).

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
  | `0x1f` held down | 2, unless `spell.holdToContinueCasting` is on |

  The states are the key's (`key-bindings.md`, the action bar key): 2 presses, 0 releases, 1 is only remembered, and 3
  releases too (below). The key calls 1 and then 2 at once or from its timer (`FUN_1404da870`); the mouse path starts no timer.
  `0x1f` comes from the Button's update (`FUN_140131130`, vtable `+0xe0`): each frame it steps the state machine at
  `button + 0x400` (`FUN_1400c4090`) and signals its answer plus 0x1e. The answer is 1, once, when the button (any but
  the check kind) has been held for the time at `+0x18c` of the machine (0.25 s), and 2, signal `0x20`, each time the
  interval at `+0x190` (0.25 s) passes on a held button of the third kind `[code]`.
- **Outside the button.** A release outside passes 3. `FUN_1405c9900` then goes by the spell's `castMethod`: 2, 6 and 7
  take the way of 0. Any other, with `spell.holdToContinueCasting` on and none of the tags of `FUN_1403d8c10`, is released
  by `FUN_1403bd8b0` whatever the last state was, which sends 0x04DB `pressed = 0`; else nothing is sent `[code]`.
  (Corrected 2026-12-31: this said that nothing is sent and the ability stays held.)
- **Dragging** (`FUN_1406c8740`): while pressed, with `DAT_140c1d18f` clear or `+0xc20` set, once the mouse is more
  than `0x30` squared pixels from the press point and 125 ms have passed, a button whose `ContentType` is `ABar` or
  `GCBar` starts a drag of its shortcut (`FUN_1406c8fb0(button, 0)`, drag type `DDActionBar`) when `DAT_140c65c3c` is
  clear.

### 5.1 The pressed art `[code]`

The paint draws the overlay at `+0x798`, the sprite `sprAS_ButtonPress` (loaded by `FUN_1406c3de0`), over the content
rect after the icon while the button's state (`FUN_1400c39e0`) is 1 or 3, and also while the shortcut's key is held
(§3.1). Both states have the pressed bit (0x40 of `+0x59c`); 3 also has the mouse inside (bit 0x80) and the button, or
a window in it, as the UI manager's window under the mouse (`+0xb50`) `[code]`. 2 is the mouse over a button that is not pressed, 4 a disabled one. While the button is
held, the pressed bit follows the mouse-inside bit (`FUN_1400c3f20`), so the art goes when the mouse leaves. The icon's
1.4 tint is for the mouse being inside (`+0x1c` bit 0x80), pressed or not.

### 5.2 The built-ins' activates `[code]`

A `GCBar` button's signal reaches the built-in's own vtable `+0x40` (read from the executable):

| Built-in | `+0x40` | What it does |
|---|---|---|
| 0 gadget | `FUN_1405c9b90` | the item activate (`FUN_1405c9590`), for the item worn at (0, 11). Its refresh (`FUN_14077e150`) shows the default icon in 0.4 grey with nothing worn there |
| 2 innate | `0x14077e0b0` | jumps to `FUN_1405c9b90`, which reaches the ability shortcut's activate `FUN_1405c9900` |
| 9 loot | `0x14077ebf0` | state 0 only: `FUN_140398400`, the vacuum |
| 17 interact | `0x14077f810` | state 0 only: `FUN_1404d9450(world, 1)`, the Interact action |
| 18, 19, 20, 28, 29 recalls | `FUN_1405c9b90` | the ability activate, for the bound spell |
| 23 warplot boss tokens | `0x14077fba0` | fires `WarPartyBattleOpen(guild)` with the first War Party of the guild list, nil without one; the state is not looked at (its shortcut, vtable `0x140b77670`, is stored at `0x140c89e38` by `FUN_1405b3270`) |
| 26 mount | `0x14077fc70` | binds the mount spell (`world + 0x7f6c`), then `FUN_1405c9b90` |
| 27 potion | `0x14077fd20` | binds the potion item, then `FUN_1405c9b90` |

The other built-ins have their own handlers, which were not read.

`GameLib.GetGameCommand` (`FUN_140702c60`) gives such an object's bound spell (`+0x114`) as `splAbility` `[code]`, so it is there
once the object's refresh (vtable `+0x30`) has bound one, which a button that shows it runs. `FUN_1405b3270`, from the world's
constructor (`FUN_1403e1400`), drops the objects there are and builds them anew with no spell but Sprint's (5,
`FUN_1403982a0(world, 1)`), so what was bound goes with the world `[code]`. In the real client on 2026-12-29 the commands 1 (the
class's default attack), 19, 28 and 29 had none in one session and theirs in another, 20 and 21 in both. The refreshes of 20 and
21 bind before they ask for a player, but neither the constructor nor the question itself (vtable `+0x80`, `FUN_1405c8450`: only
a look at `+0x114`) binds them, and what runs those early is not found `[unproven]`. The default attack's own constructor
(`FUN_14077dd90`, vtable `0x140b77a30`) binds the attack `FUN_140397740` gives when there is a player already, which there is not
as the world is made.

### 5.3 The stock buttons `[table]`

The mouse reaches the main bar's slot buttons (`LASBar`, `ABar`), the innate and potion buttons and the recall buttons.
The mount button (ActionBarFrame `ActionBarMount`), the loot prompt (HUDAlerts `LootBtn`), the interact prompt
(HUDInteract `InteractBtn`), the crowd control progress button and the `RMSBar` shortcuts have `IgnoreMouse="1"` in
their forms, and no stock script changes it, so a click does not land on them. Whether the real client's prompts answer
a click all the same was not checked.

## 6. Refused `[code]`

### 6.1 What it looks like (`FUN_1405c8130`, `FUN_1406c7400`)

The key is red for any failure (§3.3). The icon goes by the **last** failure the check wrote (the list's `+0x10`):

| Last failure | Display | Icon |
|---|---|---|
| 14, 15, 16 (the cooldowns) | `+0xe0` = 0.4 | loses colour: 0.4 of its saturation is left |
| 25 (`ItemCharges`) | `+0xe0` = 0 | grey |
| any other | `+0xd0` = 0.4 grey, `+0xf4` = 1 | darkened: multiplied by 0.4 |

There is no other look: too little of a resource, no target, out of range, stunned, dead and in the wrong stance are all
the red key and the dark icon.

- The renderer keeps both with its state. `+0xa0` multiplies the saturation, `+0xb0` the tint (stored halved, so that it
  can brighten); the sprite shader (`SpritePS`) mixes the texel with its luminance (0.2125, 0.7154, 0.0721) by the
  saturation, then multiplies by the tint `[code]`.
- The mouse over the button multiplies by 1.4 as well (`+0x1c` bit 7), so a dark icon under the mouse is at 0.56.
- A **disabled** button (`+0x1c` bit 3 clear) is at 0.4 whatever its shortcut, its key red too, and shows no pressed art.
- All of it applies to the icon and the art over it (§7, §8), not to the count, the key or the cooldown (§4a).
- On the real client an Esper's refused innate and Mind Burst are at 0.40 of their lit colours (103, 76, 125 to 41, 30,
  50; 116, 86, 163 to 46, 34, 65), and an icon held back by a cooldown has under half its saturation `[capture]`.
- 112 (`Target_CannotBe_Moving`) also sets `+0xa0`: nine more copies of the icon, up to 2 px around it, at 1/16 to 1/4,
  for 0.25 s.

### 6.2 What refuses (`FUN_14039a040`, `FUN_1403ae8c0`, `FUN_1403ace00`)

The button's list collects (`+0x14`) instead of stopping, and leaves out the caster conditions 0x60 (its `+0x1c`), which
are steering and riding: **the bar stays lit on a mount**, whose rider a press gets off first. In order:

1. An ability with charges and none left: 182 alone, nothing else is asked (`FUN_1405a7020`).
2. A target type of 1, 3, 5 or 8 without a target: 91 (`NoTarget`) alone.
   Before either, a target of the wrong side: 99 alone (`FUN_1403ad540`, `ability-queue.md` §3.1).
3. The caster is the target and may not be (32; `Spell4TargetMechanics.flags` 0x02 allows it), or needs one of their own
   and has none (31; flag 0x04).
4. Not the cast in progress (`ability-queue.md` §2.1).
5. The caster's `Spell4Conditions`, the first that is not as asked, in the order 0x001 dead, 0x002 in combat, 0x008
   moving (the gear `+0x1320` is not 2; 63, 64), 0x020, 0x080 on a taxi, 0x040, 0x100 swimming (`+0x1088` 1; 279, 280), 0x200 jumping
   (`+0x1070` 0x840; 171, 170), 0x010 in stealth (`+0x54` above 1), 0x004 falling (`+0x1070` 4, off the ground at all; 310, 309),
   0x400 sprinting. **Sprinting** (314) is a cast on the player of the spell `GameFormula` 415 names for how
   they move: 1316 on foot, 56621 on a hoverboard, 45956 in a vehicle, 56476 on a mount (`FUN_1403982a0`,
   `FUN_140469990`). Row 43, which most of a class's abilities have, refuses it.
6. If none of those, crowd control: the caster's `Spell4CCConditions` row, by state 0 to 27 (`FUN_1403b2c40`).
7. The cooldowns (14, 15, 16; `ability-queue.md`).
8. For three states of the caster's crowd control row again, by the spell's `Spell4Base.school`: subdued unless it is 3 (268), disarmed with 1 or 2 (39), silenced
   with 0 (40). Step 6 has refused them already, so this only matters for which failure is the last.
   The zone (140), a recent event the spell needs (17; the `flags` of the `Spell4Prerequisites.tbl` row of `Spell4Base.spell4PrerequisiteId` against the list at `world + 0x7178`;
   the class object asks for the spell to cast before it, `ability-queue.md` §2.2a), the instance's
   bans (252), then `casterInnateRequirement0/1`: vital, value and test (`FUN_1403b1780`,
   `FUN_1407a1750`: 0 to 4 are ==, >, >=, <, <=; 5 to 9 the same in percent). A Warrior's Rampage asks for 250 or more
   kinetic energy here, not as a cost `[table]`. With `propertyFlags` bit 2 the caster prerequisite will do instead.
9. The costs (`FUN_1403b3320`): health 44, shield 176, the class resources 50 to 56, 177 and 327 to 329, Focus 167 (times its modifier). A vital without a place of its own
   goes to the class (`FUN_1405e7980`): each column of `Class.tbl`'s `vitalEnumResource00..07` that names it is a resource of the player's, one that can pay is enough, and the
   last one's failure (50 to 56, 177) counts otherwise. That is a Medic's Core: vital 18, columns 1 to 5. Then an item's level (26), the reagents, and the weapon: with
   `Spell4Base.weaponSlot` 1 there must be an item in the weapon's slot (location 0, slot 16), else 169.
10. The target (`FUN_1403b0880`): not of the caster's party with `Spell4ValidTargets.targetBitmask` 0x10 (286); then for the types other than 4, 7 and 8 through
    `FUN_1403b2240`: a unit that cannot be a target (96: `+0x528` above 0, or on a taxi), its conditions (the results
    106 to 121) and crowd control, a player or not (102, 103; `Spell4ValidTargets.targetBitmask` 0x01, 0x04), a unit of kind 24, 25 or 27 (305; 0x100), the range
    below, the spell's angle (101) unless `propertyFlags` bit 18, and the line of sight (166).
    `+0x528` is counter 6 of 0x08F4 (`0x08F4-UnitIndexedValue.md`), whose message also takes the target from the player when
    the counter leaves 0. The counters 3 to 5 and 7 to 12 are immunities against a school of spells (`Spell4Base.school` 0 to
    2; all, those that harm, those that help) and give 92 (`FUN_1403b43f0`); at which step was not read.
11. Only if the target did not fail: `prerequisiteIdCasterCast` (151), else `prerequisiteIdTargetCast` (281).

**What a press does with them.** Only the answers of steps 1, 2, 3, 10 and 11 keep a press from being sent (`ability-queue.md` §3.1); the caster's states, cooldowns and costs only
colour the button. So an Esper's Spectral Form, which asks for combat by step 11, is not even asked of the server out of combat: the client says "You must be in combat" and sends only the
release of the key, while Mind Burst without a Psi Point or Crush on its cooldown goes out and comes back refused (0x07FC) `[capture]`. The innates `[table]`, each tried on the real client
out of combat `[capture]`:

| Class | Innate | Step 11 asks for | Out of combat |
|---|---|---|---|
| Warrior | 46867, 47022 | Onslaught: neither spell 35458 nor 35703 on the caster | goes out |
| Engineer | 47866, 47881 | nothing | goes out |
| Esper | 58586 | combat (type 28) | refused here, "You must be in combat" |
| Medic | 69450 | nothing | goes out |
| Stalker | 46073, 46074, 38782 | no spell of group 313 on the caster (type 129) | goes out |
| Spellslinger | 47273 | 25 Spell Power (type 64), or Spell Surge on already | goes out |

A Stalker's Analyze Weakness asks for stealth and one more spell the same way: out of stealth it stays here, with "Prerequisites not met" `[capture]`.

**Which target** (`FUN_14055bdc0`): for a spell that helps and may be cast on its caster (`Spell4TargetMechanics.flags` 0x01 and 0x02) the current one if it
is a friend, else the caster; the option it asks for (bit 0 of `world + 0x7ba0`) is always on (0x00D5). So such a spell, an Esper's Bolster, is lit with no
target and with a neutral one `[capture]`. For any other the current one for types 1, 3, 5 and 8, the caster for 0, 2, 6 and 7, none for 4 and
for `castMethod` 3. A press also looks for an enemy ahead when there is none; the button does not.

**Range** (`FUN_1407a17d0`): from edge to edge, the distance less both hit radii. Below `targetMinRange` is 104, above
`targetMaxRange` 105, and with `targetVerticalRange` above -1 a height above it, less both radii, 183. A cast on its own
caster has no range. So **the telegraphed abilities never go dark for range or for want of a target**: they are of type 2,
round their caster. Of the abilities a class can put on its bar only the few of type 1 or 3 do `[table]`.

## 7. Prompts and the cast `[code]`

Drawn over the icon one above the other, each in the icon's tint and saturation: the pressed art (§5.1), then one of the
cast art and the ready flash (§8), the prompt, the interrupt flash and the off-cooldown flash.

**The prompt** is what glows when a proc is up. No message turns it on: a spell names up to two **runners**
(`Spell4.spell4RunnerId00/01`), each with a prerequisite, and `FUN_1405c8600` asks them every frame.

- Nothing while the check of the frame before found a failure (`+0x138`): **a prompt means that the spell can be cast**.
- For each runner in turn: `runnerTargetTypeEnum` 0 asks the player, 1 the spell's target, which must be of unit kind 0 (a
  creature) or no runner is asked any more; the first whose `prerequisiteIdRunner` holds is shown (display `+0xe8`).
- `Spell4Runner.tbl` gives the sprite, its tint and its speed `[table]`: 1 `sprAS_Prompt_Interrupt`, 2
  `sprAS_Prompt_Interrupt2`, 3 `sprAS_Prompt_Resource` (also the constructor's), 4 `sprAS_Prompt_Stealth`, 5
  `sprActionBar_OrangeBorder`, 7 `sprAS_Prompt_Interrupt` again, for the tutorial quests' "use this ability". The tints are white but that of 7, (0, 255, 0, 1), which
  the renderer holds to twice the art's green (`window-drawing.md` §3).

What the prerequisites ask `[table]`: a class resource to be high enough (an Esper's builders and finishers at full Psi
Points, 4918; a Warrior's above 250; a Medic's four actuators out of combat), a buff of a proc (`15`: the Spellslinger's
Spell Surge 47439, the Stalker's Decimate 29903), stealth (the Stalker's Shred and Impale, 13653), or Suit Power of 35 or
less (Punish, 22114).

**The cast** (`sprAS_ChannelCast`, `+0x768`) shows while the player's current cast is of this spell, with a channel record
(display `+0x94`) or without (`+0x90`). It turns the icon pale blue, as on the real client `[capture]`.

## 8. Flashes `[code]`

`FUN_1406c7e60` starts each from one flag of the display. Its value is set to the seconds below and falls by 1 a second;
the art shows while it is above 0, its frames from the start.

| Display | Art | Seconds | From |
|---|---|---:|---|
| `+0x9c` | `sprAS_ReadyFlash` (`+0x7c8`) | 0.25 | an event of the global cooldown (`0x1405c8950`); not while the cast art shows |
| `+0x98` | `sprAS_OffCooldownFlash` (`+0x858`) | 0.5 | one of the spell's own cooldown or a group of it, when `FUN_14046a690` finds neither the global one nor another of the spell |
| `+0xa8` | `sprAS_Interrupt` (`+0x7f8`) | 0.5 | the end of a cast of the spell with a result other than 0, 7, 8 and 185 (`0x1405c8ab0`, `0x1405c8b30`) |
| `+0xa4` | none: the content rect jumps 2 px left and right each frame (`+0x6c0`) | 0.25 | a refused press of an item or of a pet, vehicle or spell bar (types 6, 7, 10); an ability's does not |

Every result but 0 is a refusal to `+0xa4`, so in the client a press that starts a walk (2, `MovingToCast`) or gets the player
off what they ride shakes the button as well `[code]`. Openstar shakes it only for what is refused, and changes sides 60
times a second whatever the frame rate.

`sprAS_ReadyFlash` and the other flashes are not repeating sprites `[table]`.

## Open

- Of the check (§6.2) Openstar leaves out: the instance's and the zone's bans, the recent event (17), an item's level, reagents, costs in the vitals
  20 to 24, how the target moves, its group, duels between players, the angle and the line of sight to a unit. Of the 5565 `Spell4` rows of
  class abilities (`Spell4Base.spell4SpellTypesIdSpellType` 5) none has a zone, a reagent, an event to follow or a target that must not move, and 27 (conditions 38) a
  target that must not swim `[table]`; of the 1544 aimed at a unit whose angle is asked, 89 have a
  `Spell4TargetAngle` row with one (87 of them 180 degrees), the rest row 1, which has none.
- `[unproven]` Whether a cast on its own caster (types 0 and 2) is refused while that caster is invulnerable (96), and whether an immune target (92) keeps a press from
  being sent. Openstar refuses neither.
- `[unproven]` Which way the cooldown event of §8 goes; that it is the end is taken from the check and the art's names.
- Not built, of §7 and §8: the soft glow of failure 112, the premium banner, and the
  one runner whose prerequisite needs type 92, the Spellslinger's Flame Burst (`prerequisites.md`).
- Openstar writes no key on a button without `DrawShortcutBottom`.
- Not built, of the mouse: dragging a shortcut (`FUN_1406c8740`, `FUN_1406c8fb0`), the vacuum's sound, and the
  activates of the built-ins §5.2 does not list but the disembark button's (8, `0x14077eff0`).
- Not built: the quest an item is for, which refuses its shortcut (28, 29), and its level in the button's look (26; a press
  is refused for it).
- A bar's shortcut is never of type 5, 8 or 9 (a context spell): the slot stays empty. What the types do is in
  [_ITEM-USE-ACTION-BARS.md](../protocol/_ITEM-USE-ACTION-BARS.md) §4. A key asks for a non-zero `+0x208` of the shortcut first,
  which the constructor (`FUN_1405c7150`) sets to 1 and nothing found clears `[code]`.
