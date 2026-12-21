---
title: Window Opacity Fades and the Auto-Fade Styles
status: derived
date: 2026-12-20
client_functions:
  - FUN_1400c5690
  - FUN_1400f9b70
  - FUN_1400f9c30
  - FUN_1400ca960
  - FUN_1400caa30
  - FUN_1400cab00
  - FUN_1400db060
  - FUN_1400db3e0
  - FUN_1400db220
  - FUN_1400c88f0
  - FUN_1400c9c30
  - FUN_1400c9d10
  - FUN_1400c9e40
  - FUN_1400d0f30
---

# Window Opacity Fades and the Auto-Fade Styles (`WildStar64.exe` Build 16042)

Openstar: `openstar-ui`'s `fade`, `WindowTree::set_opacity` and the per-frame update in `WindowTree::advance`.

## 1. The fade object `[code]`

A window's `+0x260` is a 0x70-byte object (`FUN_1400c5690`) holding three animated channels (vtable `0x140b54e00`):

| offset | channel | read by |
|-------:|---------|---------|
| `+0x00` | background | `FUN_1400c9d10` (unless a script's `fBGOpacity` overrides it) |
| `+0x30` | frame (non-client) | `FUN_1400c9e40` |
| `+0x50` | whole window | `FUN_1400c9c30` |

Each of these getters multiplies by the template's `+0x7c` when the template's flag `0x48 & 4` is set. A channel is
`{+0x08 start ms, +0x10 value, +0x14 moving, +0x18 target, +0x1c rate}`. All three start at 1. Between the channels,
`+0x20` / `+0x24` are the background's in and out values (1, 0) and `+0x28` / `+0x2c` the others' out and in values
(0, 1). Only the constructor writes these four.

## 2. Setting and reading a channel `[code]`

`FUN_1400f9c30(channel, target, rate)`:

- If `target` equals the stored target and `|rate|` the stored rate, nothing happens.
- Otherwise the target becomes `target` and the start time becomes now, and then:
  - for a rate of 0, the value becomes `target` and the rate 0;
  - otherwise, if `target` differs from the value, the rate becomes `|rate|`;
  - otherwise the rate becomes 0.

`FUN_1400f9b70` reads a channel:

- With the value at the target, it is the target.
- Otherwise `step = elapsed_ms * 0.001 * rate`. Within `step` of the target the value snaps to it; else it moves by
  `step` toward it.
- It stores the new value and time.

The result is a linear move at `rate` units per second.

## 3. Script setters `[code]`

`Window:SetOpacity(v, rate)` / `SetBGOpacity` / `SetNCOpacity`:

- Natives: `FUN_1400db060` / `FUN_1400db3e0` / `FUN_1400db220`.
- The value defaults to 1. The rate is the argument when it is above 0, otherwise -1.
- They call `FUN_1400ca960` / `FUN_1400caa30` / `FUN_1400cab00`. These build the object if it is missing and the
  value is not 1 or the rate not 0, then set the channel. A script's change therefore always moves, at 1 per second
  by default.

## 4. Auto-fade `[code]`

The per-frame window update `FUN_1400c88f0` handles a window whose show value (`+0x288`) is above 0 and whose
ancestors are visible (`FUN_1400d1a60`), by style bit (`+0x290`):

| bit | style | channel |
|----:|-------|---------|
| 9 | `AutoFade` | whole window |
| 10 | `AutoFadeNC` | frame |
| 11 | `AutoFadeBG` | background |

How the target moves depends on whether the mouse is inside the window:

| mouse | target | rate |
|-------|--------|------|
| inside (`+0x1c` bit 0x80) | the in value (1) | 7 per second (`0x140c3c1f0[min(*DAT_140c63750, 1)]`, both entries 7.0) |
| outside | the out value (0) | 3 per second (`0x140b79fa0`) |

The out value is raised to at least 0.5 (`0x140b79e48`) while the window manager's `+0xb09` byte is set.
The window manager's `+0x9b8` object (its vtable `+0xb8` non-zero) forces "outside" for every window.

Bit 12, `UseParentOpacity`, copies the parent's current background, frame and window values into the window's
channels with no motion, when the parent has a fade object.

The inside bit is set by the hit test `FUN_1400d0f30` for every window it reaches. A window qualifies when it is
shown, the cursor is in its rect (vtable `+0x40`), and its parent has the cursor in its client area (`+0x1c` bit
0x40) or the window has style bit 16 (`NoClip`). The bit clears otherwise.

## 5. Not known

- What the manager's `+0xb09` and `+0x9b8` stand for; Openstar does neither. **PROVISIONAL**.
- Openstar's renderer multiplies a window's opacity by its parent's. So `UseParentOpacity` copies only the
  background and frame values there; whether the client's draw multiplies down the tree is not checked.
