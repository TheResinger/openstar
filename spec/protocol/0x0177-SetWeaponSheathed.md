---
opcode: 0x0177
name: SetWeaponSheathed
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: FUN_1404da9d0
status: derived
date: 2026-11-18
---

# 0x0177 SetWeaponSheathed (C2S)

Toggles the local player's weapon sheath state (`sheathed = 1` vs unsheathed/drawn `0`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent when pressing the Toggle Weapons keybinding (`FUN_1404da9d0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `sheathed` | `1` to sheath weapons, `0` to draw weapons (`*(player_unit + 0x1428) != 0x3f`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (1-bit `bool`) and sheath toggle check `*(player_unit + 0x1428) != 0x3f` in `FUN_1404da9d0` are `[code]`-proven.
