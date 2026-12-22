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

### 3.1 What the switch does `[code]`

The class of a unit's model was read from the running client (vtable `0x140b65d10`; the selection model's is
`0x140b63970`, the model instance class).

- `FUN_14038d2c0(unitModel, on)` (slot `0xf8`) stores the flag at `+0xc4` and passes it to the model instance it
  wraps (`+0x20`) through that instance's slot `0x110`.
- `FUN_1402f63a0(instance, on)` stores it at `instance + 0x698`, on a root instance only (no parent at `+0x4c0`),
  and hands it down to every attached model (`FUN_1402f63f0`: first child `+0x4d0`, next `+0x4e0`). So a unit's
  weapons and attachments are marked with it. Slot `0x118` (`0x1402f6450`) reads it back.
- The model draw (around `0x140328ba4`) sorts and batches its draws by this flag (`FUN_140327690`,
  `FUN_140327e10`), and for a marked instance sets the stencil reference's bit `0x40` under the mask `0x78`
  (`device vtable + 0x108(ref, 0x78)`). A marked model therefore writes stencil bit `0x40` wherever it is drawn.

### 3.2 The colour `[code]`

`FUN_1402f7980(selectionModel, out, 0x3c)` (slot `0x200`) is what the world's draw calls each frame. It maps the
id 60 through the model's id table (`def + 0x198`, `def + 400` entries) to one of the model's 0x160-byte blocks
(`def + 0x188`), takes the u16 at that block's `+6` as an index into the instance's array of 0x60-byte animated
values (`instance + 0x1f0`), and returns four floats from it (the first three and the one at `+0x20`): a colour
with its alpha, white when the id is not found. Since `Selection.m3` plays a different sequence per disposition
(§2), this value changes with it.

**Not reversed**: the pass that reads stencil bit `0x40` and draws the outline in that colour, and its width. The
scene renderer's projected-volume draw (`FUN_14025b9c0`, with `StencilVS` / `StencilPS`) uses the same bit `0x40`
as its working bit, so the two interact, but how was not worked out. **PROVISIONAL** until that pass is read: that
the colour of §3.2 is the outline's.

## 4. The models' highlight colours (`0x1404599xx`, in the unit's frame update)

Separately from the outline, each frame a colour is added to the unit's model (`vtable + 0xd8(model, rgba)`):

- **The flash when hit.** `unit + 0x35c8` is the flash's strength; it falls by `dt / (2 * GameFormula 0x3BC)`
  a second (the row's float, 0.15 by default). The colour is the strength times a setting: `(0.5, 0.5, 0.5, 1)`
  for the player's own unit (`0x140c47a80`) and `(1, 0, 0, 1)` for any other (`0x140c47b40`) `[code]`. The
  `GameFormula.tbl` of build 16042 holds 0.09 in row 0x3BC `[data]`, so 0.15 is what stands in without the row.
- **The pulse on a unit that can be used.** `unit + 0x35c0` is set by `FUN_1404792b0` while the unit's activation
  row has its flag at `+0x08` (the fourth digit: the spell, path and collect rows). While it is set a phase at
  `unit + 0x35c4` grows by `dt` times 4 (`0x140c47960`), and `(sin(phase) + 1) / 2` times `(0.45, 0.35, 0.04, 1)`
  (`0x140c479c0`) is added `[code]`.

`FUN_1404792b0` also registers the unit with the callout manager (`FUN_140608850(world + 0x73f8, unit id, show,
kind, range)`) for the bracket drawn around a usable unit; the kinds and the range are in its body and were not
written up.

`FUN_14045e9e0(unit, amount, ...)` sets a second strength at `unit + 0x35cc` from damage as a share of the unit's
maximum health (GameFormula 0x3BA: 10, 67 and 33 percent) and plays effect 0xFC on the model with it; this is the
hit effect, not the outline. The strength is `amount / (max health × the first percentage)`; below 1, that times the
second and at least the third; capped at 1 `[code]`. The table of build 16042 holds 6, 100 and 40 in row 0x3BA's
`datafloat0..02` `[data]`: 10, 67 and 33 are what stand in without the row.
