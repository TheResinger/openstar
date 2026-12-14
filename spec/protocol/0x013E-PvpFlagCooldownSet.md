---
opcode: 0x013E
name: PvpFlagCooldownSet
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403efc72)
  uses: FUN_1400ea3e0 (UnitPvpFlagsChanged), FUN_140700cc0 (GameLib.GetPvpFlagInfo)
status: derived
date: 2026-11-18
---

# 0x013E PvpFlagCooldownSet (S2C)

Starts or updates the local player's PvP unflag countdown (`cooldown_ms`), storing expiry tick `DAT_140c636a8 + cooldown_ms` at `world + 0x6de8` (`GetPvpFlagInfo().nCooldown`) and firing `UnitPvpFlagsChanged(playerUnit)`.

**Where in the flow:** in world (Level 1+): sent when the player requests unflagging ([0x0173 TogglePvpFlags](0x0173-TogglePvpFlags.md) `enable_pvp = 0`) or leaves a PvP zone ( typically `300000` ms = 5 minutes).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `cooldown_ms` | remaining milliseconds before PvP flag turns off (`+0x00`; `FUN_140700cc0` exposes `(world_6de8 - now_ms) / 1000` as Lua `nCooldown`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` via `FUN_14007ab50`), inline handler `0x1403efc72` (`world + 0x6de8 = cooldown_ms + now_ms`, matching `0x01B3` `FUN_1403b5f80` line `param_2[0x38] + DAT_140c636a8`), and `GameLib.GetPvpFlagInfo` (`FUN_140700cc0` `nCooldown`) are `[code][lua]`-proven.
