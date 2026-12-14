---
opcode: 0x04D0
name: GuildStandardChanged
direction: S2C
client_functions:
  read: FUN_140092370
  handler: FUN_140590a90 (world dispatcher case 0x1403f0107)
status: derived
date: 2026-11-18
---

# 0x04D0 GuildStandardChanged (S2C)

Updates a guild's `GuildStandard` (`guild + 0x1a8..+0x1d7`, `Game.Guild:GetStandard`) and fires `GuildStandard(guild)`.

**Where in the flow:** in world (Level 12+ Guilds): server broadcast after [0x04A6 GuildModifyStandard](0x04A6-GuildModifyStandard.md) or [0x04CF GuildSetStandard](0x04CF-GuildSetStandard.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | struct | GuildStandard | `standard` | updated 3-layer banner/holomark (`+0x10..+0x3f`, `FUN_140090530`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `GuildStandard` via `FUN_140092370`) and `FUN_140590a90` (`GuildStandard` `"Z"`) are `[code][lua]`-proven.
