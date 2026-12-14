---
opcode: 0x0480
name: GuildClassificationUpdate
direction: S2C
client_functions:
  read: FUN_140092920
  handler: FUN_1405828a0 (world dispatcher case 0x1403f044c)
status: derived
date: 2026-11-18
---

# 0x0480 GuildClassificationUpdate (S2C)

Updates a guild's 3-bit recruitment classification (`guild + 0x368`, `GuildLib.GuildClassification`) and fires `GuildClassification(guild)`.

**Where in the flow:** in world (Level 12+ Guilds): server broadcast after `Game.Guild:SetGuildClassification` (`0x04B1` selector `0x25`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 3 | bits | `classification` | 3-bit `GuildLib.GuildClassification` value (`+0x10` -> `guild + 0x368`, read by `Game.Guild:GetGuildClassification` `FUN_14069d070`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `3`-bit `classification` via `FUN_140092920`) and `FUN_1405828a0` (`GuildClassification` `"Z"`) are `[code][lua]`-proven.
