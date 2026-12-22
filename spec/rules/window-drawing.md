---
title: Drawing Windows (sprite pieces, clipping and depth)
status: derived
date: 2026-12-22
client_functions:
  - FUN_140100010
  - FUN_1400ff280
---

# Drawing Windows (`WildStar64.exe` Build 16042)

Openstar: `openstar-ui`'s `sprite` and `render`, and `ui.wgsl` in the client.

`DAT_140c65680` is the renderer every function here draws through; it is called by vtable offset (`+0xe8` below).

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
| `+0x39` / `+0x3a` | take the rows / the columns in reverse order (`FlipY` / `FlipX`) |
| `+0x50` / `+0x54` | rotation at the start and end of the frame, about the target's centre |
| `+0x58` / `+0x5c` | colours at the start and end |
| `+0x60` | move between two anchored rects (`+0x70`, `+0xd0`) over the frame |

Openstar does not act on the flips, the rotation or the anchored rects yet (3, 2 and 51 of the 8278 stock frames).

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
