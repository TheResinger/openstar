---
opcode: 0x0491
name: GuildInviteNotify
direction: S2C
client_functions:
  read: FUN_1400922d0
  handler: FUN_140583a20 (world dispatcher case 0x1403f004a)
status: derived
date: 2026-11-18
---

# 0x0491 GuildInviteNotify (S2C)

Notifies the player of an incoming Guild, Circle, Warparty, Arena Team, or Community invitation, sets `DAT_140c7de28 = guild_id`, and fires `GuildInvite(strGuildName, strInviterName, eGuildType, tFlags)` (unless auto-declined by social filter).

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): server push after another player invokes `Game.Guild:Invite` ([0x04B1](0x04B1-GuildOperation.md) selector `0x08`). Player responds with [0x0490 GuildInviteRespond](0x0490-GuildInviteRespond.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `guild_name` | inviting organization's display name (`+0x00`, `FUN_140336a40`, 1st arg to `GuildInvite`) |
| 1 | str | wstring | `inviter_name` | inviter's character name (`+0x08`, `FUN_140336a40`, 2nd arg to `GuildInvite`) |
| 2 | 32 | u32 | `guild_flags` | inviting guild's flags bitmask (`+0x10`, unpacked into Lua `tFlags` 4th arg to `GuildInvite`, e.g. `bTax`) |
| 3 | 4 | bits | `guild_type` | `GuildLib.GuildType_*` (`+0x14`: `1` `Guild`, `2` `Circle`, `3` `WarParty`, `4..6` `ArenaTeam_*`, `7` `Community`; 3rd arg to `GuildInvite`) |
| 4 | 64 | u64 | `guild_id` | inviting organization's 64-bit ID (`+0x18`, stored at `DAT_140c7de28` while pending) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`wstring`, `wstring`, `u32`, `4`-bit `guild_type`, `u64 guild_id` via `FUN_1400922d0`) and `FUN_140583a20` (`GuildInvite` `"SSiT"`, auto-decline via `0x0490` if ignored/filtered) are `[code][lua]`-proven.
