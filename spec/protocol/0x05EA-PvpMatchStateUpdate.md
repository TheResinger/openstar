---
opcode: 0x05EA
name: PvpMatchStateUpdate
direction: S2C
client_functions:
  read: FUN_140099130
  handler: FUN_1405c18d0 (world dispatcher case 0x1403efa02)
  uses: FUN_1405c15d0
status: derived
date: 2026-11-18
---

# 0x05EA PvpMatchStateUpdate (S2C)

Updates the current PvP match phase (`PVPGameState`) and elapsed phase milliseconds (`elapsed_ms`), firing `PVPMatchStateUpdated(eState, fTimeRemaining)`.

**Where in the flow:** in world (Level 6+ PvP Battleground / Arena / Warplot): sent on phase transitions (`Preparation -> InProgress`, timer syncs).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `state` | `MatchingGameLib.PVPGameState` (`+0x00`: `0` = `Initialized`, `1` = `Preparation`, `2` = `InProgress`, `3` = `Finished`; Lua `eState`) |
| 1 | 32 | u32 | `elapsed_ms` | milliseconds already elapsed in `state` (`+0x04`; `FUN_1405c18d0` stores `DAT_140c636a8 - elapsed_ms` at `DAT_140c65b98 + 0x11c`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`3` bits + `u32` via `FUN_140099130`) and `FUN_1405c18d0` (`PVPMatchStateUpdated`, format `"if"`) are `[code][lua][table]`-proven.
