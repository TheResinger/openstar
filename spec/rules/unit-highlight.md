---
title: The unit under the mouse: the selection model, the outline switch and the models' highlight colours; the target's ring
status: derived
date: 2026-12-25
client_functions:
  - FUN_1403a2060
  - FUN_1403e5c80
  - FUN_1404792b0
  - FUN_14045e9e0
  - FUN_14055bac0
  - FUN_14055c2c0
  - FUN_14055c530
---

# The unit under the mouse: outline, selection model and highlight colours

What the client marks a unit with when the mouse is over it, when it can be interacted with and when it is hit.
The outline is §1 to §3: which unit, when, the switch on its model, its colour and the pass that draws it.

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

When one of these has ended, `FUN_14055c2c0`, the model's sequence callback, plays the loop that goes with it: 0x4C3, 0x4C5 and 0x4C4.
The model itself is never drawn; the ring on the ground is another (§5).

The world's draw reads a value from this model each frame (`vtable + 0x200(model, out, 0x3c)`) into the parameters
it hands the scene renderer. This is the colour the outline is drawn in (§3.2, §3.3): red, green or yellow by disposition; a friendly NPC's
outline is green in a capture of the real client.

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

The 0x160-byte blocks are the model's bones and the 0x60-byte values its evaluated render states: bone id 60 of
`Selection.m3` (its bone 1) names render state 1 (bone record `+0x06`), and what comes back is that state's
colour and its scalar `[8]`. Read from the file `[data]`, with the colour's bytes in blue, green, red order:

| Disposition | Sequence | Colour (RGB) | Alpha |
|-------------|----------|--------------|-------|
| hostile | 0x4C9 (1225) | 255, 55, 32 | the state's scalar track at `+0x38`: 191 / 255 at the start of the sequence, rising to 1 at 333 ms (keys at 0, 33, 100, 200 ms: 191, 193, 205, 233), down to 64 / 255 at 1467 ms and back to 1 at its end |
| friendly | 0x4CA (1226) | 102, 255, 76 | the same rise (its keys differ a little: 241 at 233 ms), down to 128 / 255 at 967 ms and back to 1 |
| neutral | 0x4CB (1227) | 255, 204, 0 | as hostile |

The sequences are 2 s long, do not loop (flags 0) and have no blend time, so the colour changes at once. `edgePS` does
not read the alpha (§3.3), so none of its rise and fall shows in the outline unless the code that fills `cb0[1]` works it
into the colour, which was not looked at.

### 3.3 The pass (`FUN_14035eff0`) `[code]`

The terrain renderer runs it when the draw's parameters name a marked model (`renderer + 0x240`, the parameters'
`+0x120`). `renderer + 0x200` is the colour of §3.2.

1. **The mask.** With the stencil test set to reference 0x40 under read and write masks 0x40
   (`device + 0x1a8(0x40, 0x40, 0x40)`, function argument 2 to `+0x1b0`), a full-screen quad of opaque white
   (`SimplePS`) is drawn into a scratch target. It lands only on the pixels the marked models wrote (§3.1), so the
   target holds the marked unit's visible silhouette as 1 and 0 elsewhere (it is cleared first when the device
   asks for it).
2. **The edge.** A second full-screen quad with `edgePS` (variant 0), the scene's depth as texture 0 and the mask
   as texture 1, blended over the scene. Its constants: `cb0[0] = (1 / width, 1 / height, 1.0, -)`, the mask value
   that counts as inside; `cb0[1]` the colour; `cb0[2]` the device's depth constants, the linear depth being
   `cb0[2].x / (d * cb0[2].y + cb0[2].z)`.

`edgePS` variant 0, from the shader's bytecode (`Shaders\edgePS.ps_4_0.sho`) `[data]`:

- A pixel outside the mask is discarded.
- For a pixel inside it, each of the eight neighbours one texel away counts when the neighbour is outside the
  mask **and** lies more than 0.01 further from the camera than the pixel. The four corner neighbours weigh 0.25
  each and the four edge neighbours 0.5 each; the sum is capped at 1.
- The output is the colour's RGB times that value, with the value as alpha. The colour's own alpha (`cb0[1].w`) is not
  read, in either variant's branch for a pixel inside the mask.

So the outline is one pixel wide, drawn on the inside of the silhouette, in the disposition's colour, and only
where the unit is in front of what is next to it: nothing is drawn where the unit goes behind something nearer,
and nothing where a part of it is hidden (the stencil only holds what was drawn).

The blend is argument 1 to `device + 0x1b0`, or 2 when the boolean setting at `0x140c40550` is on.
**PROVISIONAL**: which blend modes those are was not read; the shader's output is a colour already multiplied by
its alpha. Variant 1 of `edgePS`, taken when `renderer + 0x84 & 0x400000`, is a different effect with the
telegraph colours and was not read.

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

## 5. The ring under the target (`world + 0x6630`, `FUN_14055bac0`)

The unit the player has targeted (`+0x108` of the unit at `world + 0x6490`) has a ring at its feet, a model of its own. The function
runs when the target or its disposition changes `[code]`:

- The model is one of nine (`0x140af6d40`), `Art\FX\UI\Selection\Selection_<Hostile|Neutral|Friendly>_<Sml|Med|Lrg>.m3`. The disposition is
  that of the player to the unit (`FUN_14045a950`; neutral without a player), hostile when `FUN_14045bed0(unit, player)` is set.
- **The size.** `r` is the unit's hit radius: `Creature2DisplayInfo.hitRadius` × the model's scale (`FUN_14047a940`), or
  `Race.hitRadius` without a display. `R` are the bounding radii (header `+0x3C0`) of the three hostile models, which `FUN_1403e5c80` keeps
  at `0x140c65880`: 1.204, 1.983 and 4.249 `[data]`. `r ≤ R[0]` takes the small one, `r ≥ R[2]` the large one, anything between the medium one.
- When that model is there already, nothing more happens. Otherwise it is made anew and attached to the unit's model at `ModelAttachment`
  9, with the scale `r / R[size] / (unit + 0x12c4)`, as the point has the unit's size. A unit's model without the point gets none (the client
  logs it).
- It plays its stand (150) and again at each end (`FUN_14055c530`).
- The setting of §3 at `0x140c450a0` turns it off with the outline.

What the effects on the target do to its colours they do to the ring ([spell-animation.md](spell-animation.md) §5.4): under a Mystwing the
neutral ring, yellow, is orange `[capture]`.

Openstar: `unit_marks.rs`.
