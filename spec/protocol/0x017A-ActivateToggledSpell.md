---
opcode: 0x017A
name: ActivateToggledSpell
direction: C2S
client_functions:
  write: FUN_14008a680
  size: FUN_14008a440
  sender: FUN_140748190 (ActivateSpell)
status: derived
date: 2026-11-18
---

# 0x017A ActivateToggledSpell (C2S)

Activates or deactivates a toggled/persistent action-bar `Spell4` ability (`18`-bit ID + `1`-bit `activate`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent when Lua calls `:ActivateSpell(bActivate)` (`FUN_140748190`) on an action-bar slot holding a toggled spell.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell_or_slot_id` | 18-bit spell ID returned by `FUN_1400f26a0` (`+0x00`, `uVar1 & 0x3ffff`) |
| 1 | 1 | bool | `activate` | `1` to activate (requires `FUN_1403bb040` and resource check), `0` to deactivate (requires `FUN_1403bb170`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`18` bits + `1` bit `bool` = `19` bits `0x13`) and Lua sender `ActivateSpell` (`FUN_140748190`) are `[code][lua]`-proven.
