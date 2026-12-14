---
opcode: 0x04A5
name: GuildMessageOfTheDayUpdate
direction: S2C
client_functions:
  read: FUN_140091ef0
  handler: FUN_14057d9f0 (via FUN_1405845f0, world dispatcher case 0x1403f0365)
status: derived
date: 2026-11-18
---

# 0x04A5 GuildMessageOfTheDayUpdate (S2C)

Updates a guild's Message of the Day (`guild + 0x220`, `Game.Guild:GetMessageOfTheDay`) and fires `GuildMessageOfTheDay(guild)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): server broadcast after `Game.Guild:SetMessageOfTheDay`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | str | wstring | `message_of_the_day` | updated Message of the Day text (`+0x10` -> `guild + 0x220`, `FUN_140336a40`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `wstring` via `FUN_140091ef0`) and `FUN_14057d9f0` (`GuildMessageOfTheDay` `"Z"`) are `[code][lua]`-proven.
