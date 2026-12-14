---
opcode: 0x04BA
name: GuildPerkDeactivated
direction: S2C
client_functions:
  read: FUN_140092830
  handler: FUN_140582720 (world dispatcher case 0x1403f0356)
status: derived
date: 2026-11-18
---

# 0x04BA GuildPerkDeactivated (S2C)

Removes an expired or deactivated `GuildPerk.tbl` row from `guild + 0x240` and fires `GuildPerkDeactivated(guild, idPerk)`.

**Where in the flow:** in world (Level 12+ Guilds): server broadcast when an active guild perk buff expires.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 14 | bits | `perk_id` | expired `GuildPerk.tbl` row ID (`+0x10`, `maxid = 38`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `14`-bit `perk_id` via `FUN_140092830`) and `FUN_140582720` (`GuildPerkDeactivated` `"Zi"`) are `[code][lua][table]`-proven.
