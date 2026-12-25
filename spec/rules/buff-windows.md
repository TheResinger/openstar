---
title: The Buff Windows (BuffContainerWindow and BuffWindow)
status: derived
date: 2026-12-25
client_functions:
  - FUN_140453ee0
  - FUN_1404692d0
  - FUN_14039cda0
  - FUN_1400cd7a0
  - FUN_1405b9350
  - FUN_1405b94d0
  - FUN_1405b9740
  - FUN_1405b98a0
  - FUN_1405b9d00
  - FUN_1405b9fa0
  - FUN_1405ba010
  - FUN_1405ba0b0
  - FUN_1405ba9f0
  - FUN_1405bac80
  - FUN_1405bae90
  - FUN_1405bb3c0
  - FUN_1405bb6c0
  - FUN_1405bbc70
  - FUN_1405bbef0
files:
  - UI/TargetFrame/TargetFrame.xml
---

# The Buff Windows (`WildStar64.exe` Build 16042)

Openstar: `openstar-ui`'s `buff` and `openstar-lua`'s `buff_window`.

A `BuffContainerWindow` (vtable `0x140b6d860`) paints nothing itself. It has a child window of the class `BuffWindow` (vtable
`0x140b6daa0`) for each buff it shows. The buffs are the unit's list (`unit + 0x15f0`, [spell-effects.md](spell-effects.md) §4).

## 1. The container `[code]`

`FUN_1405bb3c0` reads the form. Its flags (`+0x298`, names at `0x140b21630`), from bit 0: `BeneficialBuffs`, `HarmfulBuffs`,
`Hero`, `PulseWhenExpiring`, `BuffDispellable`, `BuffNonDispellable`, `DebuffDispellable`, `DebuffNonDispellable`,
`BuffNonDispelRightClickOk`, `DoNotShowTimeRemaining`, `ShowMS`, `ShowBuffTypeBorder`, `AutoAddBuffs`, `AlignBuffsRight`.
`AutoAddBuffs` is set whatever the form says. `BuffOverlaySprite` is at `+0x408`, `DebuffOverlaySprite` at `+0x438`.

**Which buffs** (`FUN_1404692d0`, `FUN_1405bb6c0`). Bits 0, 1 and 4 to 8 ask for the bits of a buff's class (`buff + 0x14`,
[dispels.md](dispels.md) §5.1). A buff shows if it has one of the two sides asked for, **or neither side is asked for**, and one
of the five dispel classes asked for, or none of those is. The target frame's bars have `BeneficialBuffs="0"` and
`HarmfulBuffs="0"` and go by dispel class alone `[data]`; a client that wants a side in every case shows nothing on them.

**When.** `SetUnit` (`FUN_1405bac80`) does nothing for the unit it has; for another it takes its icons away and adds one for each
buff there is, in the list's order, newest first. A buff that comes later goes to the end (`FUN_1405bbc70`).

**The row** (`FUN_1405bae90`, each frame). `FUN_1400cd7a0` puts the icons side by side from the left, or with `AlignBuffsRight`
moves the row to the right end; the first stays leftmost. Each is as wide as the client rect is high. An icon has its container's tooltip
type and `IgnoreTooltipDelay`, but not its `IgnoreMouse`.

## 2. The icon

**Over time** (`FUN_1405b9d00`) `[code]`. It loads the buff's icon (`buff + 0x38`) each frame. When the buff has left the unit it
fires the window event `BuffRemoved` on itself, lets go of the buff, and narrows from its full width to 0 in 0.25 s, then is
destroyed; the others close up. `PulseWhenExpiring` would fade it with less than 30 left of what `FUN_140453ee0` gives, which is
milliseconds; no stock form has it `[data]`.

**Painting** (`FUN_1405b98a0`) `[code]`:

1. The icon, white, in the largest square in the middle of the client rect less 2 pixels on each side. For 0.25 s after it came,
   and again after its buff went, the square swells: out for the first half and back for the second, by a number of the font's.
2. One deeper, with `ShowBuffTypeBorder`, 2 pixels round that: `BuffOverlaySprite` for class bits 0x4c, `DebuffOverlaySprite`
   for 0x30.
3. One deeper, in the font `CRB_Pixel_O` and white: at the bottom right the time left, unless `DoNotShowTimeRemaining`; at the
   top left the count when it is above 1.

With the buff gone only the icon is drawn.

**The time** (`FUN_1405b9740`): nothing for 0, else the largest unit it fills, rounded down: weeks, days, hours, minutes, seconds
(texts `0x78724`, `0x78725`, `0x78726`, `0x78729`, `0x7872a`: `%dw`, `%dd`, `%dh`, `%dm`, `%ds`). Under a second it is `0s`,
or with `ShowMS` `0x7872b` (`%.1fs`) without its first character: `.5s` `[code][table]`.

**The mouse.** Over an icon with a buff, `GenerateTooltip` goes out with type 4 and the buff's spell (`FUN_1405b9fa0`); it reaches
the container's handler, as window events go up. The right button let go of on it is
[dispels.md](dispels.md) §5.2's `0x0802 CancelBuff` `[code]`.

## 3. Where Openstar differs

- **PROVISIONAL**: the number the icon swells by (the font's vtable `+0x20`) is taken as the line's height.
- **PROVISIONAL**: `FUN_1405bcf50`, which holds the right click back, is not read.
- `Hero`, a `BuffWindow` in a form (`BuffIndex`) and `PulseWhenExpiring` are not built; no stock form uses them.
