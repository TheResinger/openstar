---
opcode: 0x0497
name: GuildSnapshot
direction: S2C
client_functions:
  read: FUN_140091c10
  handler: FUN_140583ca0 (world dispatcher case 0x1403f00c5)
  uses: FUN_1405848f0, FUN_14057b840, FUN_140584b00
status: derived
date: 2026-11-18
---

# 0x0497 GuildSnapshot (S2C)

Login/world-entry full snapshot of all Guilds, Circles, Warparties, Arena Teams, and Housing Communities the character belongs to (`GuildLib.GetGuilds`), replacing `DAT_140c7de18` and firing `GuildChange()` (plus `GuildMessageOfTheDay` for newly added guilds with non-empty MOTDs).

**Where in the flow:** world entry (Stage 1/7): sent once during character login to synchronize all organization memberships, ranks, standards, bank tab headers, and daily bank withdrawal counters.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `guild_count` | number of organizations in the three parallel arrays below (`+0x00`) |
| 1 | 32 | u32 | `nameplate_index` | 0-based index in `guilds` displayed on the player's nameplate (`+0x04`; `>= guild_count` e.g. `0xFFFFFFFF` when none is selected) |
| 2 | guild_count x struct | GuildInfo[guild_count] | `guilds` | organization state snapshots (`*(+0x08)`, `FUN_140090840`) |
| 3 | guild_count x struct | GuildMemberEntry[guild_count] | `self_members` | local player's member record in each organization (`*(+0x10)`, `FUN_140090590`) |
| 4 | guild_count x struct | GuildBankWithdrawLimits[guild_count] | `withdraw_limits` | local player's daily bank withdrawal counters in each organization (`*(+0x18)`, inline `FUN_140090730` layout) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 guild_count`, `u32 nameplate_index`, and three parallel `guild_count`-element struct arrays via `FUN_140091c10`) and `FUN_140583ca0` (`uVar16 == param_2[1]` nameplate selection, stale guild removal via `FUN_140584b00`, `GuildChange` + `GuildMessageOfTheDay`) are `[code][lua]`-proven.
