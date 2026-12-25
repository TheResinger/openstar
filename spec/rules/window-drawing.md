---
title: Drawing Windows (sprite pieces, clipping and depth)
status: derived
date: 2026-12-22
client_functions:
  - FUN_140100010
  - FUN_1400ff280
  - FUN_1401039e0
  - FUN_1400d0a00
  - FUN_1400cf460
  - FUN_14010bca0
  - FUN_140102760
  - FUN_140104fd0
  - FUN_140108e80
  - FUN_1402849e0
  - FUN_140284c30
  - FUN_140285a00
  - FUN_140285a30
  - FUN_140285f80
  - FUN_140286030
  - FUN_1402b98b0
  - FUN_1402ba770
---

# Drawing Windows (`WildStar64.exe` Build 16042)

Openstar: `openstar-ui`'s `sprite` and `render`, and `ui.wgsl` in the client.

`DAT_140c65680` is the renderer every function here draws through (vtable `0x140b61570`, made by `FUN_1402830d0`); it is
called by vtable offset (`+0xe8` below).

## 1. A sprite frame's pieces `[code]`

A frame has six x and six y coordinates bounding five columns and five rows of its texture. `FUN_1400ff280` lays one
axis onto the target: segments 0, 2 and 4 keep their size, in that order, as far as there is room, and 1 and 3 share
the rest. `FUN_140100010` then draws each piece (row by row) that has a size in the texture. Its last argument leaves
out the pieces that are in neither the first nor the last row or column.

The frame fields it reads:

| offset | field |
|-------:|-------|
| `+0x08`..`+0x1c` | `x0`..`x5` |
| `+0x20`..`+0x34` | `y0`..`y5` |
| `+0x38` | stretch the pieces (`Stretchy`, see below) |
| `+0x39` / `+0x3a` | take the rows / the columns in reverse order (`FlipX` / `FlipY`) |
| `+0x50` / `+0x54` | rotation at the start and end of the frame, about the target's centre |
| `+0x58` / `+0x5c` | colours at the start and end |
| `+0x60` | move between two anchored rects (`+0x70`, `+0xd0`) over the frame |

With a flip the segments keep their sizes, given out in the same order as without, but are placed in the opposite order
from the target's corner on, and the flags also go to the renderer's `+0xe8` with each piece, which mirrors its texels
`[code]`; so a sprite that fills its target is mirrored as a whole. A piece that is flipped and does not stretch (§2) is
mapped to a rect of the size of the segment on the other side, not of its own `[code]`; no stock frame is both `[data]`,
and Openstar leaves that out.

`FlipX` turns a frame over top to bottom and `FlipY` left to right: the parser `FUN_140102760` and the writer
`FUN_140101810` name the two bytes so `[code]`, and the pictures agree `[data]`. Six stock frames have them, all
`Stretchy`:

- Four pictures of a sector's ring in the `PrimalMatrix` sheet. Of the four that share a texture cell,
  `Connector_SectorBottomRight_Active` has neither, `Connector_SectorTopRight_Active` has `FlipX`,
  `Connector_SectorBottomLeft_Active` `FlipY` and `Connector_SectorTopLeft_Active` both;
  `Connector_SectorWideLeft_Active` is the wide right one with `FlipY`.
- `UI_BK3_Holo_DarkFlyoutLeftCentered` in the `BK3` sheet (`FlipY`), the only one of nine pieces.
- `WelcomeWindow_ImageCoverFlipped` in the `WelcomeWindow` sheet (`FlipX`).

An `AutoButton`'s parser, `FUN_140104fd0`, fills both of its flips from `FlipX`, though its writer `FUN_140105da0` writes
the second as `FlipY`; no stock button has either.

Openstar does this in `crates/ui/src/sprite.rs` (`slice_axis`, `pieces`). It does not act on the rotation or the anchored
rects yet (2 and 51 of the 8278 stock frames).

## 2. Stretching and tiling

Each piece goes to the renderer's `+0xe8` as a texture rect, the rect it maps to and the area to draw `[code]`:

- `+0x38` set: the texture piece maps to its place and the area is the place. The piece is scaled. A place with no
  size is skipped.
- `+0x38` clear: the piece maps to a rect **of the piece's own size** at the place's top left, and the area is still
  the whole place. So the piece is drawn unscaled. Where the place is larger the piece repeats, starting at the top
  left, and the last tile is cut; where it is smaller the piece is cut.

`+0x38` is the frame's `Stretchy`, and a frame without the attribute tiles. The sheets write only `Stretchy="1"` (6901
of the 7484 frames) or leave it out (583); none has `"0"` `[data]`. Two of those without it in the real client:

- `CRB_Basekit:kitAccent_Scanlines`, an adornment of the `Holo_Background_General` template (30 x 30, middle piece
  10 x 3 at 9, 10, in a 32 x 32 texture) shows as horizontal lines with a period of exactly 3 pixels down the whole
  pane `[capture]`. So it is the piece that repeats and not the texture.
- `BK3:UI_BK3_Holo_InsetDividerStripe` (one 20 x 13 piece) shows as a hatch repeating every 20 pixels across the
  Welcome window `[capture]`.

**PROVISIONAL**

- The repeating itself happens inside the renderer's `+0xe8`, which is not read. It is concluded from its arguments
  and the captures above.
- An `<AutoButton>` never has `Stretchy`, and Openstar stretches its pieces (`FUN_1401054f0`, which builds its
  frames, is not read for `+0x38`).

## 3. The renderer's state `[code]`

`+0x40` saves the parts of the state a mask names and `+0x48` puts them back. From what follows each save:

| bit | state | set by |
|----:|-------|--------|
| 1 | transform | `+0x58` |
| 2 | clip rect | `+0x60` replaces it, `+0x68` intersects it |
| 4 | depth | `+0x90(n)` raises it by `n`, `+0x88` starts a new layer |
| 0x10 | opacity | `+0xb8` |

`+0x40` is `FUN_1402849e0`, `+0x48` `FUN_140284c30`. Bit 4's state is a number that `+0x80` sets (0 to 1), a layer and a depth.
`+0x90` (`FUN_140285a30`) adds to the depth. `+0x88` (`FUN_140285a00`) counts one up in the renderer itself (`+0x188`), which no
restore undoes, takes the count as the layer, and sets the depth to 0.

## 4. Clipping `[code]`

`FUN_1400d0a00` draws a window. It clips to the window's rect, intersected with its ancestors' clip, or in place of it
when the window has `NoClip` (flag bit 16) and its second argument is 0. In `FUN_1400cf460` the window's class paint
and text, and the children with `RelativeToClient` (bit 8), are clipped to the client rect as well. The children of a
`NoClip` window are clipped to it.

## 5. Depth

What covers what is decided by layer and then by depth, not by the order windows are drawn in alone. Each picture is kept with
its state (`FUN_140286030`), and they are sorted before they are drawn (compared by `FUN_140285f80`) by, in this order: `+0x80`'s
number, the higher first; the layer; the depth; **what part of a text it is**; the state at `+0x40` of the state block; the
texture's address `[code]`.

The part of a text is the renderer's `+0xe8`: 0, but 1 while the outline or shadow of a text is drawn and 2 for its letters
(`FUN_1402b98b0`, `FUN_1402ba770`) `[code]`. So a text lies over every picture of its own layer and depth, also one drawn after it.
The Stalker's `CenterMeterText` stands before `Base` in its form, at the depth that the pictures in `Base` have, and shows over
them. (Its `NewControlDepth` of 1 raises what comes after it just as much.)

`FUN_1400d0a00` raises the depth by twice the window's `+0x2a0` (`NewControlDepth`), **then** saves the state, draws
the window and its children, and restores it `[code]`. The parent saves only the clip (mask 2) around each child. So a
window's own raise stays for the siblings after it, and their raises add up, until the parent restores its state; what
is raised inside the window is undone. A window that is hidden or fully transparent returns before the raise.
In between, `FUN_1400cf460` does in this order `[code]`:

1. `+0x88`, a new layer, when the window has no parent or has `NewWindowDepth` (flag bit 27);
2. the template's border and client frame, at the depth the window starts at;
3. raise by 1 before each adornment of the first group (`+0x10` below 0), whether or not it then draws;
4. with `Picture`: raise by 1 if the window has `UseTemplateBG`, then the window sprite;
5. the other adornments as in 3;
6. each scroll bar one higher, with the depth restored after it;
7. raise by 1, then the class's own paint (vtable `+0xe8`);
8. raise by 1 before each pixie, then the text (vtable `+0x48`);
9. the children;
10. the overlay pixies (`+0x150`), in a new layer.

It follows that the contents of a window cover a later sibling, unless that one is raised above them, that a window
raised less than an earlier sibling still covers it, and that a `NewWindowDepth` window covers later siblings however
far they are raised. All three show in the real client `[capture]`:

- The Codex's `BG_Frame` comes after the pages and has `NewControlDepth="20"`, and the end caps of the Quest Log's
  `Divider` (`NoClip`, `NewWindowDepth="1"`, inside the first page) are drawn over it. The Achievements,
  Challenge Log and Tradeskills dividers have the same sprite and flags.
- The Contracts window's `MetalFraming` comes after `ContractContainer`, both with `NewControlDepth="2"`, and the
  arrow tab of the contract in the container (`RewardListOpenBtn`, `NoClip`, `NewControlDepth="1"`) is drawn over it.
  The tab's own 1 is not enough for that: the `RewardTrack` before it in the contract has `NewControlDepth="15"`,
  which raises the tab too. The tab also covers that track.
- The Character window's `WindowDivider` (`NewControlDepth="4"`) and its end caps cover `BGArt_OverallFrame`, the
  sibling before it, which has `NewControlDepth="10"`.

**PROVISIONAL**

- `+0x2a0` is taken as `NewControlDepth`.
- Pictures of equal depth are drawn in the order they come, where the client goes by the state at `+0x40` and by the texture's
  address.
- Openstar has one group of pixies and draws the second group of adornments with the first. The raises inside the
  class paints (grids `FUN_1401618e0`, tabs `FUN_140178e80`, action bar buttons `FUN_1406c7400`, ...) are left out:
  they only matter against a window's siblings.
- `NewWindowDepth` has values above 1 in 23 places, taken as set.
- A form's pixie with `Rotation` (degrees, `FUN_1400f732c` `[code]`) is turned clockwise about its rect's centre. The stock forms use
  90, 180 and 270 `[data]`. With the zone map's left handle (`ZoneCompletion.xml`'s `GrabberFrame`, 180) this gives the
  client's picture `[capture]`, which does not settle the direction. A script's `fRotation` is not acted on.
- `FUN_140108e80` looks a sprite's name up in one map for all sheets, first whole and only when that finds nothing from
  after the first `:` `[code]`. What fills the map is not read, so which sheet's sprite a bare name gives is
  **PROVISIONAL**: Openstar takes the last sheet loaded.
- One name is not its own sheet's sprite: for `ChatLogSprites:sprChatBackground`, on the Primal Matrix's overlays, the real
  client shows `CRB_ChatLogSprites`' dark glass and not `ChatLogSprites`' opaque teal `[capture]`. Openstar has it as an
  exception. The lookup above only gives that if the map's names are bare; 13 names of the stock sheets differ between
  two sheets, but this is the only one the stock forms and scripts write with the sheet such a map would pass over
  `[data]`.
