---
opcode: 0x013D
name: PvpFlagCooldownClear
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403efcae)
  uses: FUN_1400ea3e0 (UnitPvpFlagsChanged), FUN_140700cc0 (GameLib.GetPvpFlagInfo)
status: derived
date: 2026-11-18
---

# 0x013D PvpFlagCooldownClear (S2C)

Empty S2C message clearing the local player's PvP unflag countdown (`world + 0x6de8 = 0`, `GetPvpFlagInfo().nCooldown = 0`) and firing `UnitPvpFlagsChanged(playerUnit)`.

**Where in the flow:** in world (Level 1+): sent when a pending PvP unflag timer completes or is canceled by re-flagging / PvP combat.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits via `FUN_14007d8e0`), inline handler `0x1403efcae` clearing `world + 0x6de8 = 0` and firing `UnitPvpFlagsChanged(playerUnit)` (`"U"`), and `GameLib.GetPvpFlagInfo` (`FUN_140700cc0`) are `[code][lua]`-proven.
