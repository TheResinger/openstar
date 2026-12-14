---
opcode: 0x048F
name: GuildInfoMessageUpdate
direction: S2C
client_functions:
  read: FUN_140091ef0
  handler: FUN_14057dae0 (via FUN_1405845f0, world dispatcher case 0x1403f0389)
status: derived
date: 2026-11-18
---

# 0x048F GuildInfoMessageUpdate (S2C)

Updates a guild's Info Message string (`guild + 0x228`, `Game.Guild:GetInfoMessage`) and fires `GuildInfoMessage(guild)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds): server broadcast after `Game.Guild:SetInfoMessage` ([0x04B1](0x04B1-GuildOperation.md) selector `0x21`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | str | wstring | `info_message` | updated guild info text (`+0x10` -> `guild + 0x228`, `FUN_140336a40`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `wstring` via `FUN_140091ef0`) and `FUN_14057dae0` (`GuildInfoMessage` `"Z"`) are `[code][lua]`-proven.
