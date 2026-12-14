---
opcode: 0x05E9
name: PvpMatchFinished
direction: S2C
client_functions:
  read: FUN_140099200
  handler: FUN_1405c1a30 (world dispatcher case 0x1403efa91)
status: derived
date: 2026-11-18
---

# 0x05E9 PvpMatchFinished (S2C)

Announces completion of a PvP match (`winner`, `end_reason`, and per-team rating deltas), sets `PVPGameState.Finished` (`3`), and fires `PVPMatchFinished(eWinner, eReason, nDeltaTeam1, nDeltaTeam2)`.

**Where in the flow:** in world (Level 6+ PvP Battleground / Arena / Warplot end): handled by `MatchTracker.lua` and `PublicEventStats.lua` (`OnPVPMatchFinished`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 | bits | `winner` | `MatchingGameLib.Winner` (`+0x00`: `0` = `Team1`, `1` = `Team2`, `2` = `Draw`; Lua `eWinner`) |
| 1 | 3 | bits | `end_reason` | `MatchingGameLib.MatchEndReason` (`+0x04`: `0` = `Completed`, `1` = `Forfeit`, `2` = `TimeExpired`, `3` = `Canceled`; Lua `eReason`) |
| 2 | 32 | s32 | `team1_rating_delta` | signed rating delta for `Team1` (`+0x08`, read via `FUN_140337160` 8 bytes; stored at `team[0] + 0x24`, Lua `nDeltaTeam1`) |
| 3 | 32 | s32 | `team2_rating_delta` | signed rating delta for `Team2` (`+0x0c`, read via `FUN_140337160` 8 bytes; stored at `team[1] + 0x24`, Lua `nDeltaTeam2`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`2` bits, `3` bits, `8` raw bytes via `FUN_140099200`), enum tables `Winner` and `MatchEndReason` (`0x140c33410`), and `FUN_1405c1a30` (`PVPMatchFinished`, format `"iiii"`, `PublicEventStats.lua:731`) are `[code][lua][table]`-proven.
