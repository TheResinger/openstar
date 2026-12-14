---
opcode: 0x04C1
name: GuildPvpStatsUpdate
direction: S2C
client_functions:
  read: FUN_140092780
  handler: FUN_1405826b0 (world dispatcher case 0x1403f02ff)
status: derived
date: 2026-11-18
---

# 0x04C1 GuildPvpStatsUpdate (S2C)

Updates a Warparty or Arena Team's `wins`, `losses`, `draws`, and `rating` (`guild + 0x1fc..+0x208`, `Game.Guild:GetPvpRatings`) and fires `GuildPvp(guild)`.

**Where in the flow:** in world (Warparty / Arena Team): server broadcast after a match concludes.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 32 | u32 | `wins` | updated team wins (`+0x10` -> `guild + 0x200`, Lua `nWins`) |
| 2 | 32 | u32 | `losses` | updated team losses (`+0x14` -> `guild + 0x1fc`, Lua `nLosses`) |
| 3 | 32 | u32 | `draws` | updated team draws (`+0x18` -> `guild + 0x204`, Lua `nDraws`) |
| 4 | 32 | u32 | `rating` | updated team PvP rating (`+0x1c` -> `guild + 0x208`, Lua `nRating`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `4 x u32` via `FUN_140092780`) and `FUN_1405826b0` (`guild + 0x1fc..+0x208` + `GuildPvp` `"Z"`) are `[code][lua]`-proven.
