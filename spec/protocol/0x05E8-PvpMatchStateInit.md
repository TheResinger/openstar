---
opcode: 0x05E8
name: PvpMatchStateInit
direction: S2C
client_functions:
  read: FUN_140099190
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef9df) -> FUN_1405c18d0
  uses: FUN_1405c15d0, FUN_140769a00 (MatchingGameLib.GetPvpMatchState)
status: derived
date: 2026-11-18
---

# 0x05E8 PvpMatchStateInit (S2C)

Initializes the local player's PvP team assignment (`eMyTeam`) together with the match phase (`PVPGameState`) and elapsed phase time (`elapsed_ms`), firing `PVPMatchStateUpdated(eState, fTimeRemaining)`.

**Where in the flow:** in world (Level 6+ PvP Battleground / Arena / Warplot entry): sent on entering or reconnecting to a PvP match (`MatchTracker.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 | bits | `my_team` | `MatchingGameLib.Team` (`+0x00`: `0` = `Team1`, `1` = `Team2`; stored at `DAT_140c65b98 + 0x118`, Lua `eMyTeam`) |
| 1 | 3 | bits | `state` | `MatchingGameLib.PVPGameState` (`+0x04`, via `FUN_140099130`: `0` = `Initialized`, `1` = `Preparation`, `2` = `InProgress`, `3` = `Finished`; stored at `DAT_140c65b98 + 0x114`, Lua `eState`) |
| 2 | 32 | u32 | `elapsed_ms` | milliseconds already elapsed in `state` (`+0x08`, via `FUN_140099130`; `FUN_1405c18d0` stores `phase_start_tick = DAT_140c636a8 - elapsed_ms` at `DAT_140c65b98 + 0x11c`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`2` bits + `FUN_140099130` `{3 bits, u32}` via `FUN_140099190`), enum table `0x140c370e0` (`PVPGameState`), timer calculation in `FUN_1405c15d0` (against `MatchingGameType.tbl` `preparationTimeMS`/`matchTimeMS` and `GameFormula` `656` = `300000` ms), and `GetPvpMatchState` (`FUN_140769a00`) are `[code][lua][table]`-proven.
