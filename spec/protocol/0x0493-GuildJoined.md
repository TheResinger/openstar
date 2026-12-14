---
opcode: 0x0493
name: GuildJoined
direction: S2C
client_functions:
  read: FUN_140091dc0
  handler: FUN_140584190 (world dispatcher case 0x1403f0116)
  uses: FUN_1405848f0, FUN_14057b840
status: derived
date: 2026-11-18
---

# 0x0493 GuildJoined (S2C)

Registers a newly joined or founded Guild, Circle, Warparty, Arena Team, or Community (`CGuild` in `DAT_140c7de18`), joins its chat channels, and fires `GuildChange()` (plus `GuildMessageOfTheDay(guild)` if MOTD is non-empty).

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): sent by the server when the player creates an organization ([0x0481](0x0481-GuildCreate.md)) or accepts an invite ([0x0490](0x0490-GuildInviteRespond.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildInfo | `info` | full organization state (`+0x00..+0x297`, `FUN_140090840`) |
| 1 | struct | GuildMemberEntry | `self_member` | local player's own member entry (`+0x298..+0x2e7`, `FUN_140090590`) |
| 2 | struct | GuildBankWithdrawLimits | `withdraw_limits` | local player's daily bank withdrawal counters (`+0x2e8..+0x31f`, `FUN_140090730`) |
| 3 | 1 | bool | `is_nameplate` | `1` if this organization is currently displayed on the local player's nameplate (`+0x320` -> `guild + 0x300`, `Game.Guild:IsNameplate`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildInfo`, `GuildMemberEntry`, `GuildBankWithdrawLimits`, `bool is_nameplate` via `FUN_140091dc0`) and `FUN_140584190` -> `FUN_1405848f0` -> `FUN_14057b840` (`GuildChange` + `GuildMessageOfTheDay`) are `[code][lua]`-proven.
