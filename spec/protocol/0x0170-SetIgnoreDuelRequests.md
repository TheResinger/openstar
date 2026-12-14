---
opcode: 0x0170
name: SetIgnoreDuelRequests
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: FUN_140701290 (GameLib.SetIgnoreDuelRequests)
status: derived
date: 2026-11-18
---

# 0x0170 SetIgnoreDuelRequests (C2S)

Enables or disables automatic rejection of incoming duel requests (`character_flags` bit `0x08`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Interface Options): sent by `GameLib.SetIgnoreDuelRequests(bIgnore)` (`FUN_140701290`, `OptionsInterface.lua`) when changing bit `0x08` of `world + 0x6328`. Server confirms with [0x00FE CharacterFlagsUpdate](0x00FE-CharacterFlagsUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `ignore_duels` | `1` to ignore incoming duel requests, `0` to allow them (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`1`-bit `bool` via `FUN_14007e600` / `FUN_14007e610`) and `GameLib.SetIgnoreDuelRequests` (`FUN_140701290`, `140b730b0`, diffing against `world + 0x6328` bit `0x08`) are `[code][lua]`-proven.
