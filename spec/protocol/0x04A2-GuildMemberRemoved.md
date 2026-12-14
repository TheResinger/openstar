---
opcode: 0x04A2
name: GuildMemberRemoved
direction: S2C
client_functions:
  read: FUN_140092160
  handler: FUN_140582630 (world dispatcher case 0x1403f00f8)
  uses: FUN_140581160
status: derived
date: 2026-11-18
---

# 0x04A2 GuildMemberRemoved (S2C)

Removes a departed or kicked member (`ItemCharacterIdentity`) from a guild's cached roster, updates `member_count` and `online_member_count`, and fires `GuildMemberChange(guild)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): server broadcast to remaining members when a member leaves or is kicked.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | struct | ItemCharacterIdentity | `member` | departed member `(realm_id, character_id)` (`+0x10..+0x1f`, removed via `FUN_140581160`) |
| 2 | 16 | u16 | `member_count` | updated total roster count (`+0x20` -> `guild + 0x1d8`, `FUN_14006bf60`) |
| 3 | 16 | u16 | `online_member_count` | updated online roster count (`+0x22` -> `guild + 0x1e0`, `FUN_14006bf60`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity`, `ItemCharacterIdentity`, `u16 member_count`, `u16 online_member_count` via `FUN_140092160`) and `FUN_140582630` (`GuildMemberChange` `"Z"`) are `[code][lua]`-proven.
