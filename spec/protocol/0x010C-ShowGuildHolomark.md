---
opcode: 0x010C
name: ShowGuildHolomark
direction: C2S
client_functions:
  write: FUN_140089710
  size: FUN_140089700
  sender: FUN_1403cc480 (GameLib.ShowGuildHolomark)
status: derived
date: 2026-11-18
---

# 0x010C ShowGuildHolomark (C2S)

Updates which of the local character's three guild holomark emitter positions (`Left`, `Right`, `Back`) are visible and whether the holomark renders at close camera distance. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Capital City / Guilds): sent by `GameLib.ShowGuildHolomark(bVisibleLeft, bVisibleRight, bVisibleBack, bDisplayNear)` (`FUN_1406f8ef0` -> `FUN_1403cc480`, `Character.lua`) when toggling holomark visibility or distance radio buttons in the Character Titles/Holomark pane.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `visible_left` | `1` to display the left-shoulder guild holomark (`+0x00`, `GameLib.GuildHolomark.Left`) |
| 1 | 1 | bool | `visible_right` | `1` to display the right-shoulder guild holomark (`+0x04`, `GameLib.GuildHolomark.Right`) |
| 2 | 1 | bool | `visible_back` | `1` to display the back/center guild holomark (`+0x08`, `GameLib.GuildHolomark.Back`) |
| 3 | 1 | bool | `display_near` | `1` to display holomarks at close camera distance (`+0x0c`, `GameLib.GetGuildHolomarkDistance`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`3 x 1`-bit visibility loop + `1`-bit `display_near`, fixed `4` bits via `FUN_140089700` / `FUN_140089710`) and `GameLib.ShowGuildHolomark` (`FUN_1406f8ef0` -> `FUN_1403cc480`, `Character.lua`) are `[code][lua]`-proven.
