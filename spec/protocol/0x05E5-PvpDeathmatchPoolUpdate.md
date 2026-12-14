---
opcode: 0x05E5
name: PvpDeathmatchPoolUpdate
direction: S2C
client_functions:
  read: FUN_140099270
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403efa1f)
  uses: FUN_1400ea3e0 (PVPDeathmatchPoolUpdated), FUN_140769a00 (GetPvpMatchState)
status: derived
date: 2026-11-18
---

# 0x05E5 PvpDeathmatchPoolUpdate (S2C)

Updates the two teams' remaining respawn lives (`DAT_140c65b98 + 0x158/+0x15c`) in `DeathmatchPool` PvP matches (`MatchingGameLib.Rules.DeathmatchPool = 2`) and fires `PVPDeathmatchPoolUpdated(nTeam1Lives, nTeam2Lives)`.

**Where in the flow:** in world (PvP Arena / DeathmatchPool battleground): broadcast on player deaths (`MatchTracker.lua`, `death.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `team1_lives_remaining` | remaining lives for `Team1` (`+0x00`, stored at `DAT_140c65b98 + 0x158`, Lua `tLivesRemaining[1]`) |
| 1 | 32 | u32 | `team2_lives_remaining` | remaining lives for `Team2` (`+0x04`, stored at `DAT_140c65b98 + 0x15c`, Lua `tLivesRemaining[2]`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`8` raw unaligned bytes = two `u32`s via `FUN_140099270` -> `FUN_140337160(..., 8)`), inline handler `0x1403efa1f` (`PVPDeathmatchPoolUpdated`, format `"ii"`), and `GetPvpMatchState` (`FUN_140769a00` `tLivesRemaining`) are `[code][lua][table]`-proven.
