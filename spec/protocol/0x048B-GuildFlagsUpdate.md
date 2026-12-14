---
opcode: 0x048B
name: GuildFlagsUpdate
direction: S2C
client_functions:
  read: FUN_140086e70
  handler: FUN_1405825e0 (world dispatcher case 0x1403f003b)
status: derived
date: 2026-11-18
---

# 0x048B GuildFlagsUpdate (S2C)

Updates a guild's 32-bit flags word (`guild + 0x14`, `Game.Guild:GetFlags`) and fires `GuildFlags(guild)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds): server broadcast after `Game.Guild:SetFlags` updates guild tax/vote/policy flags.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 32 | u32 | `flags` | updated guild flags bitmask (`+0x10` -> `guild + 0x14`, read by `Game.Guild:GetFlags` `FUN_140698310`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `u32 flags` via `FUN_140086e70`) and `FUN_1405825e0` (`GuildFlags` `"Z"`) are `[code][lua]`-proven.
