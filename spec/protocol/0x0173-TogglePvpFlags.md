---
opcode: 0x0173
name: TogglePvpFlags
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: FUN_140701090 (GameLib.TogglePvpFlags), FUN_1403b5ef0 (/pvp)
status: derived
date: 2026-11-18
---

# 0x0173 TogglePvpFlags (C2S)

Requests toggling the player's voluntary open-world PvP flag on (`1`) or off (`0`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+, refused locally if forced-PvP bit `0x02` is set on `playerUnit + 0x15a8`): sent by `GameLib.TogglePvpFlags()` (`FUN_140701090`, `ContextMenuPlayer.lua`) or `/pvp` (`FUN_1403b5ef0`). Server replies with [0x08BD UnitPvpFlagsUpdate](0x08BD-UnitPvpFlagsUpdate.md) and cooldown messages [0x013E PvpFlagCooldownSet](0x013E-PvpFlagCooldownSet.md) / [0x013D PvpFlagCooldownClear](0x013D-PvpFlagCooldownClear.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `enable_pvp` | `1` to flag for PvP (or cancel pending unflag cooldown), `0` to begin unflagging (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`1`-bit `bool` via `FUN_14007e600` / `FUN_14007e610`) and senders `FUN_140701090` / `FUN_1403b5ef0` are `[code][lua]`-proven.
