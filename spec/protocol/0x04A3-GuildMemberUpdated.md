---
opcode: 0x04A3
name: GuildMemberUpdated
direction: S2C
client_functions:
  read: FUN_140092060
  handler: FUN_14057cc70 (via FUN_1405845f0, world dispatcher case 0x1403f00d4)
  uses: FUN_140580d70, FUN_1404276f0 (GuildMemberChange)
status: derived
date: 2026-11-18
---

# 0x04A3 GuildMemberUpdated (S2C)

Inserts or updates a single `GuildMemberEntry` in a guild's roster, updates `member_count` and `online_member_count`, and fires `GuildMemberChange(guild, tMember)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): server broadcast when a member joins, logs in/out, levels up, changes rank, or edits their note.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | struct | GuildMemberEntry | `member` | updated or newly added member record (`+0x10..+0x5f`, `FUN_140090590`) |
| 2 | 16 | u16 | `member_count` | updated total roster count (`+0x60` -> `guild + 0x1d8`, `FUN_14006bf60`, `Game.Guild:GetMemberCount`) |
| 3 | 16 | u16 | `online_member_count` | updated online roster count (`+0x62` -> `guild + 0x1e0`, `FUN_14006bf60`, `Game.Guild:GetOnlineMemberCount`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity`, `GuildMemberEntry`, `u16 member_count`, `u16 online_member_count` via `FUN_140092060`) and `FUN_14057cc70` -> `FUN_1404276f0` (`GuildMemberChange` `"ZT"`) are `[code][lua]`-proven.
