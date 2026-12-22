---
title: The unit under the mouse: the selection model, the outline switch and the models' highlight colours
status: partial
date: 2026-12-22
client_functions:
  - FUN_1403a2060
  - FUN_1403e5c80
  - FUN_1404792b0
  - FUN_14045e9e0
---

# The unit under the mouse: outline, selection model and highlight colours

What the client marks a unit with when the mouse is over it, when it can be interacted with and when it is hit.
The first half of the outline is here (which unit, when, and the switch on its model); how the renderer draws it is
not reversed.

## 1. The marked unit (`world + 0x64e0`, `FUN_1403a2060`)

Each frame after the pick: the unit under the mouse (`world + 0x64c4`); else the nearby interact candidate
(`world + 0x6728`, `interaction.md` §2); else the player's target. It is cleared while the UI manager's `+0xb50`
is set. `MouseOverUnitChanged` (`U`) fires here when the unit under the mouse changed, and the interact target is
chosen again.

## 2. The selection model (`world + 0x64e8`)

`FUN_1403e5c80` loads `UI\Interface\Selection.m3` when the world starts and plays its sequence 0x4C5. When the
marked unit changes to a unit with a creature row, or a player (kinds 0x14 and 0x17), it plays one sequence by the
unit's disposition to the player `[code]`:

| Disposition | Sequence |
|-------------|----------|
| hostile (`FUN_14045bed0(unit, player)` set, or `FUN_14045a950(player, unit)` 0) | 0x4C9 |
| neutral (1) | 0x4CB |
| friendly (2) | 0x4CA |

The world's draw reads a value from this model each frame (`vtable + 0x200(model, out, 0x3c)`) into the parameters
it hands the scene renderer. **PROVISIONAL**: this is taken to be the colour the outline is drawn in, animated by
the sequence above, which would make the outline red, yellow or green by disposition; a friendly NPC's outline is
green in a capture of the real client. What index 0x3C names in the model was not read.

## 3. The outline switch

In the world's draw (around `0x1403e9c95`), before the scene is drawn, the marked unit's model gets
`vtable + 0xf8(model, 1)`, and `(model, 0)` after `[code]`. This happens when all of these hold:

- the setting object at `0x140c450a0` is on. It is a boolean with no name (it is not a console variable) and is
  on by default;
- the unit's activation row has its flag at `+0x0a` set (the sixth digit in `interaction.md` §1's table, set on
  most rows, the empty row 101 included);
- the unit does not have `unit + 0x2c & 0x200000` with row 101.

The model is the unit's own (`unit + 0x16f0`, else `+0x16f8`), or its carrier's (`FUN_14047b6d0`) when
`FUN_14047be40` or `FUN_14047bf00` says the unit rides something.

**Not reversed**: what the model does with the switch, the pass that draws the outline, its width, and where its
colour comes from (§2 is a guess). The scene renderer's shaders (`FUN_140253a90`) include `StencilVS` / `StencilPS`
and `FillPS`; whether the outline uses them was not read.

## 4. The models' highlight colours (`0x1404599xx`, in the unit's frame update)

Separately from the outline, each frame a colour is added to the unit's model (`vtable + 0xd8(model, rgba)`):

- **The flash when hit.** `unit + 0x35c8` is the flash's strength; it falls by `dt / (2 * GameFormula 0x3BC)`
  a second (the row's float, 0.15 by default). The colour is the strength times a setting: `(0.5, 0.5, 0.5, 1)`
  for the player's own unit (`0x140c47a80`) and `(1, 0, 0, 1)` for any other (`0x140c47b40`) `[code]`.
- **The pulse on a unit that can be used.** `unit + 0x35c0` is set by `FUN_1404792b0` while the unit's activation
  row has its flag at `+0x08` (the fourth digit: the spell, path and collect rows). While it is set a phase at
  `unit + 0x35c4` grows by `dt` times 4 (`0x140c47960`), and `(sin(phase) + 1) / 2` times `(0.45, 0.35, 0.04, 1)`
  (`0x140c479c0`) is added `[code]`.

`FUN_1404792b0` also registers the unit with the callout manager (`FUN_140608850(world + 0x73f8, unit id, show,
kind, range)`) for the bracket drawn around a usable unit; the kinds and the range are in its body and were not
written up.

`FUN_14045e9e0(unit, amount, ...)` sets a second strength at `unit + 0x35cc` from damage as a share of the unit's
maximum health (GameFormula 0x3BA: 10, 67 and 33 percent) and plays effect 0xFC on the model with it; this is the
hit effect, not the outline.
