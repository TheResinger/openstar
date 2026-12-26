---
opcode: 0x0177
name: SetWeaponSheathed
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: FUN_1404da9d0
status: verified
date: 2026-11-18
---

# 0x0177 SetWeaponSheathed (C2S)

Toggles the local player's weapon sheath state (`sheathed = 1` vs unsheathed/drawn `0`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent when pressing the Toggle Weapons keybinding (`FUN_1404da9d0`).

## When it is sent (`FUN_1404da9d0`) `[code]`

By input action 119, `ToggleWeapons`. `sheathed` is 1 unless the weapon is sheathed already (the applied mask, player `+0x1428`, is `0x3f`; `spec/rules/spell-animation.md`
§4.2), so a Psyblade, whose mask always is, only ever asks for 0. Nothing is sent:

- to sheathe, while an action holds the weapon out (bit 4 or 0x10 clear with its timer `+0x1398` / `+0x13e0` not running), during an emote (bit 8 clear) or in stealth
  (bit 0x20 clear). Combat does not keep it from being sheathed;
- to draw, on a mount or in a vehicle, or while the unit is in an emote (`+0x1cc`) whose `Emotes.tbl` row has the field at `+0x2c` set.

The client does not wait for an answer: `FUN_140470650(player, sheathed, 0)` runs at once, as for stat 15.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `sheathed` | `1` to sheath weapons, `0` to draw weapons (`*(player_unit + 0x1428) != 0x3f`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Evidence

- Real-client capture of 2026-12-26: `sheathed` 0 for each press of the key by an Esper with a Psyblade.

## Confidence and open questions

- Wire layout (1-bit `bool`) and sheath toggle check `*(player_unit + 0x1428) != 0x3f` in `FUN_1404da9d0` are `[code]`-proven.
