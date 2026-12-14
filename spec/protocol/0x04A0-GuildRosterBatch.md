---
opcode: 0x04A0
name: GuildRosterBatch
direction: S2C
client_functions:
  read: FUN_140091f70
  handler: FUN_14057c650 (via FUN_1405845f0, world dispatcher case 0x1403f0059)
  uses: FUN_140580d70, FUN_140427560 (GuildRoster)
status: derived
date: 2026-11-18
---

# 0x04A0 GuildRosterBatch (S2C)

Delivers a batch (or final chunk) of `GuildMemberEntry` records into a guild's cached roster (`guild + 0x2d0`), firing `GuildRoster(guild, arRoster)` once `is_final_batch = 1`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): server response to `Game.Guild:RequestMembers` ([0x04B1](0x04B1-GuildOperation.md) selector `0x0b`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 32 | u32 | `member_count` | number of `GuildMemberEntry` elements in this chunk (`+0x10`) |
| 2 | member_count x struct | GuildMemberEntry[member_count] | `members` | roster chunk (`*(+0x18)`, `FUN_140090590`) |
| 3 | 1 | bool | `is_final_batch` | `1` on the final chunk to mark `guild + 0x2fc = 1` and fire `GuildRoster(guild, arRoster)`; `0` on intermediate chunks (`+0x20`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity`, `u32`, `GuildMemberEntry[]`, `bool is_final_batch` via `FUN_140091f70`) and `FUN_14057c650` -> `FUN_140427560` (`GuildRoster` `"ZT"`) are `[code][lua]`-proven.
