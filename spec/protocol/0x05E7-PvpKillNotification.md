---
opcode: 0x05E7
name: PvpKillNotification
direction: S2C
client_functions:
  read: FUN_140099440
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403efb0e)
  uses: FUN_1405c50a0, FUN_1405c26a0, FUN_1405c2530 (PvpKillNotification)
status: derived
date: 2026-11-18
---

# 0x05E7 PvpKillNotification (S2C)

Broadcasts a PvP kill-feed entry (`killer`, `victim`, `victim_team`, `death_reason`), resolving player names asynchronously when needed and firing `PvpKillNotification(strVictimName, eReason, strKillerName, eKillerClass, eVictimTeam)`.

**Where in the flow:** in world (Level 6+ PvP Battleground / Arena / Warplot): displayed in `PvPKillBoard.lua` (`OnPvpKillNotification`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | PvpKillParticipant | `killer` | killer tagged union (`+0x00..+0x1f`: `0` `PvpKillPlayer`, `1` `PvpKillCreature`, `2` `PvpKillEnvironment`; sets `eKillerClass` from `killer.player.class_id`, else `23`) |
| 1 | struct | PvpKillParticipant | `victim` | victim tagged union (`+0x20..+0x3f`: `0` `PvpKillPlayer`, `1` `PvpKillCreature`, `2` `PvpKillEnvironment`) |
| 2 | 2 | bits | `victim_team` | `MatchingGameLib.Team` (`+0x40`: `0` = `Team1`, `1` = `Team2`; Lua `eVictimTeam`) |
| 3 | 3 | bits | `death_reason` | `MatchingGameLib.PvpDeathReason` (`+0x44`: `0` = `KilledByPlayer`, `1` = `KilledByCreature`, `2` = `Falling`, `3` = `Drowning`; Lua `eReason`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `PvpKillParticipant` unions + `2` bits + `3` bits via `FUN_140099440`), `killer` vs `victim` argument order in `FUN_1405c26a0`, enum table `0x140c374c0` (`PvpDeathReason`), and `PvPKillBoard.lua:79` are `[code][lua][table]`-proven.
