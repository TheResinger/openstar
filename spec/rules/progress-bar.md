---
title: The Progress Bar (Apollo.ProgressBar)
status: derived
date: 2026-12-25
client_functions:
  - FUN_1400ced30
  - FUN_1400cf130
  - FUN_1400cf1a0
  - FUN_1400f66f0
  - FUN_140101470
  - FUN_140109840
  - FUN_140168600
  - FUN_1401689b0
  - FUN_140168bc0
  - FUN_140168c20
  - FUN_140169150
  - FUN_14016a060
  - FUN_14016a0c0
  - FUN_14016a110
  - FUN_14016b070
  - FUN_14016b140
  - FUN_14016b210
  - FUN_14016b380
  - FUN_14016b4f0
  - FUN_14016ba60
  - FUN_14016bb20
  - FUN_14016bcc0
  - FUN_14016c0c0
  - FUN_14016c430
files:
  - UI/TargetFrame/TargetFrame.xml
  - UI/CSI/CSI.xml
  - UI/CastBar/CastBar.xml
---

# The Progress Bar (`WildStar64.exe` Build 16042)

Openstar: `openstar-ui`'s `progress`, with its natives in `openstar-lua`'s `window`.

The class's vtable is `0x140b5cd40`: `+0xe0` its update (`FUN_14016a060`), `+0xe8` its paint (`FUN_140169150`). Its
`+0x48`, where other windows draw their text after the pixies, is empty: the paint draws the text itself `[code]`.

## 1. State `[code]`

`FUN_140168600` makes it and `FUN_14016a110` reads the form.

| offset | attribute | starts as |
|-------:|-----------|-----------|
| `+0x298` | the flags below, set by an attribute that is true | 0 |
| `+0x400` / `+0x430` / `+0x460` | `ProgressEmpty` / `ProgressFull` / `ProgressFill`, sprites | none |
| `+0x490` | `ProgressEdgeGlow`, a sprite | none |
| `+0x4c0` / `+0x4f0` | `TickOff` / `TickOn`, sprites | none |
| `+0x520` | the value that shows | 0 |
| `+0x524` | the maximum | **1** |
| `+0x528` | the value asked for | 0 |
| `+0x52c` | how fast the one goes to the other, a second | 1 |
| `+0x530` | the floor, only added in the text | 0 |
| `+0x534` / `+0x538` | `RadialMax` / `RadialMin`, in radians | 2π / 0 |
| `+0x540`.. | `x0`, `y0` to `x3`, `y3`, whole pixels from the window's top left | 0 |
| `+0x580` | the ticks' values | none |
| `+0x594`.. | `TextX`, `TextY`, and with `TextWidth`, `TextHeight` the other corner | the client rect |
| `+0x5a4` | `BarColor` | white |

There is no attribute for the maximum: the stock scripts set it. `RadialMin` and `RadialMax` are degrees, or radians with an
`R` at the end, and are brought into 0 to 2π, both ends included.

Flags (`+0x298`, names at `0x140a37550`), from bit 0: `SetTextToProgress`, `UseValues`, `IgnoreMax`, `UsePercent`,
`DrawTextOnFlyby`, `EdgeGlow`, `NoClipEdgeGlow`, `DrawTicks`, `VerticallyAligned`, `BRtoLT`, `UseTextRect`,
`PolygonalClipping`, `RadialBar`, `Clockwise`, `SizeEdgeGlowToBar`. Some stock forms also write `EdgeGlowOn`, `AutoSetText` and
the like, which nothing reads. `DrawTicks` is not asked by the paint.

## 2. Going to a value `[code]`

`SetProgress(value, rate)` (`FUN_14016b380`) holds the value between 0 and the maximum. Without a rate above 0 it shows at once;
with one, what shows moves there at so much a second from where it is, in the update. `GetProgress` (`FUN_14016b4f0`) gives
what **shows**. `SetMax` (`FUN_14016b210`) changes neither.

So the target frame's cast bar is two calls a frame: `SetProgress(nElapsed)` only when the bar is more than 100 ms off, and
`SetProgress(nDuration, 1000)`, which moves it at 1000 ms a second `[lua]`. A client that ignores the rate shows it full.

With `SetTextToProgress`, `SetProgress` also sets the window's text (`FUN_1401689b0`) from the value asked for plus the floor:
with `UseValues` `%.0f / %.0f` with the maximum, or `%.0f` with `IgnoreMax`; then with `UsePercent` a space, if there is
something before it, and `%.0f%%` of the maximum.

## 3. Painting `[code]`

Everything lies over the client rect and is clipped to it. No picture is stretched to the value: each is laid out over the
whole rect, and the fill shows through a clip. In order, for a bar that is not radial:

1. `ProgressEmpty`, tinted by `BGColor`.
2. `TickOff` on each tick.
3. With a maximum above 0, the fill, tinted by `BarColor`: `ProgressFill` while the bar is not full, if there is one, else
   `ProgressFull`. Its share is what shows of the maximum, 0 to 1.
4. With `EdgeGlow`, one deeper, the glow, tinted by `BGColor`.
5. One deeper, `TickOn` on each tick up to the first above what shows.
6. The text, unless `DrawTextOnFlyby` is set and the mouse is elsewhere: in the client rect, or `UseTextRect`'s, made 8 higher
   each way when it is under 16 high. Its flags start as 0x25: centred both ways, on one line.

**Straight.** `VerticallyAligned` and `BRtoLT` give the way it grows (`FUN_14016a0c0`): neither, from the left; `BRtoLT`, from the
right; `VerticallyAligned`, from the top down; both, from the bottom up. The clip is the client rect cut off there, in whole
pixels rounded down. The glow is drawn at its own size with its hotspot in the middle of the moving edge (growing left or up,
its size further on), or with `SizeEdgeGlowToBar` across the whole edge. With `NoClipEdgeGlow` its own rect replaces the clip.

**`PolygonalClipping`.** The clip is the shape with the corners 0 to 3: 0 and 1 are the starting edge and 3 and 2 the opposite
one. The moving edge's two corners go along the sides that join the two: with neither flag 2 from 1 and 3 from 0, with `BRtoLT` 0
from 3 and 1 from 2, with `VerticallyAligned` 1 from 0 and 2 from 3, with both 0 from 1 and 3 from 2. So the slanted bars of the
target frame keep their slant as they fill. The glow stands on the moving edge's middle, with its own rect as the clip.

**`RadialBar`** (`FUN_140168c20`). Only `ProgressEmpty` and, one deeper, `ProgressFull` are drawn, both tinted by `BGColor`: no
`ProgressFill`, ticks, glow or text. Angles start at the right and grow **anticlockwise**. The fill lies between

- `RadialMin` and `RadialMin` + share × (`RadialMax` − `RadialMin`), or
- with `Clockwise`, `RadialMin` − share × (`RadialMin` − `RadialMax`) and `RadialMin`,

each difference having 2π added when it is not above 0. A full bar takes the two angles as they are. A sweep of more than half a
turn is drawn as two halves, as the clip has to be convex. The clip (`FUN_1400cf1a0`) goes from the rect's middle to its edge at
the first angle, round the corners between, and back from the edge at the last. The point at an angle (`FUN_1400ced30`) is as
on a square stretched to the rect, so an odd eighth of a turn is always a corner.

A full `Clockwise` bar whose two angles are the same after §1 sweeps nothing by this; the stock forms leave a degree or more
between them `[data]`.

## 4. Natives `[code]`

| native | what it does |
|--------|--------------|
| `SetRadialMin` / `SetRadialMax` | degrees, not brought into a turn |
| `EnableGlow` | the flag `EdgeGlow`: off for nil, false and nothing |
| `SetTickSprites(on, off)` | `FUN_140168bc0` |
| `SetTickLocations(n, v1, ...)` | the first `n` values, 10 at most, up to one that is lower than the one before |
| `SetClipPoints(t0, t1, t2, t3)` | the four corners, `{ nX, nY }` each (`FUN_14016c430`). They do not follow the window's size: the target frame sets them again when it changes its own `[lua]` |
| `GetClipPoints` | a list of the four |

## 5. Where Openstar differs

- **PROVISIONAL**: `UseTextRect` is not acted on; no stock form sets it `[data]`.
- **PROVISIONAL**: a form's own `DT_*` flags are taken to replace the 0x25.
