---
opcode: 0x0491
name: GuildInviteNotify
direction: S2C
client_functions:
  read: FUN_1400922d0
  handler: FUN_140583a20 (world dispatcher case 0x1403f004a)
status: derived
date: 2026-12-17
---

# 0x0491 GuildInviteNotify (S2C)

Notifies the player of an incoming Guild, Circle, Warparty, Arena Team, or Community invitation. The handler keeps the
invite as the pending one (inviter name `DAT_140c7de38`, guild name `DAT_140c7de40`, guild id `DAT_140c7de48`) and
fires `GuildInvite(strGuildName, strInvitorName, eGuildType, tFlags)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): server push after another player invokes `Game.Guild:Invite` ([0x04B1](0x04B1-GuildOperation.md) selector `0x08`). Player responds with [0x0490 GuildInviteRespond](0x0490-GuildInviteRespond.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `inviter_name` | inviter's character name (`+0x00`, `FUN_140336a40`, 2nd arg to `GuildInvite`; the name `GuildLib.PrepareInfractionReportInvite` reports) |
| 1 | str | wstring | `guild_name` | inviting organization's display name (`+0x08`, `FUN_140336a40`, 1st arg to `GuildInvite`; the report's text) |
| 2 | 32 | u32 | `guild_flags` | inviting guild's flags (`+0x10`), unpacked into the 4th `GuildInvite` arg `tFlags` by `FUN_1400fafe0(t, flags, 0x140c39558, 4)`: bit 0 `bTax`, 1 `bRecruiting`, 2 `bMercenary`, 3 `bRename`, each a boolean |
| 3 | 4 | bits | `guild_type` | `GuildLib.GuildType_*` (`+0x14`: `1` `Guild`, `2` `Circle`, `3` `WarParty`, `4..6` `ArenaTeam_*`, `7` `Community`; 3rd arg to `GuildInvite`) |
| 4 | 64 | u64 | `guild_id` | inviting organization's 64-bit ID (`+0x18`, stored at `DAT_140c7de48` as the pending invite) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Handler (`FUN_140583a20`)

- Builds `tFlags` from `guild_flags` (the four names above, read from the UTF-16 pointer table at `0x140c39558`).
- `DAT_140c7de38` = string `+0x00`, `DAT_140c7de40` = string `+0x08`, `DAT_140c7de48` = `guild_id` (`mov [rip+..], rax`
  at `0x140583b7e`).
- Fires `GuildInvite` (format `"SSiT"`) with, in order, string `+0x08`, string `+0x00`, `guild_type`, `tFlags`.
- Nothing else clears the pending invite: only the static setup `FUN_140581260` zeroes `DAT_140c7de48`; accepting or
  declining (0x0490, `FUN_14075bcc0` / `FUN_14075bcf0`) only sends, so an invite stays until the next 0x0491.
- `GuildLib.PrepareInfractionReportInvite()` (`FUN_14075d640`): nil while `DAT_140c7de48` is 0; else an
  `IncidentReport` with the inviter name (`+0x00`) as the name, the guild name (`+0x08`) as the text, reason 0, source 6
  (`CodeEnumReportPlayerSource.GuildRequest`, the enum table at `0x140c34b50`), the guild id as the context and no
  character.
- `GuildLib.IsLoading()` (`0x14075c270`) reads `DAT_140c7de28` (a 32-bit compare), which this handler does not set.

## Confidence and open questions

- The two strings' names follow the stock addons that register `GuildInvite`: `Guild/GuildMain.lua` line 181
  `function Guild:OnGuildInvite( strGuildName, strInvitorName, eGuildType, tFlags )` (and `ArenaTeam.lua` line 475,
  `Warparty.lua` line 554, the same order), which shows `strGuildName` as the guild and `strInvitorName` as the
  inviter (`Guild_IncomingInvite`). As the handler passes `+0x08` first, `+0x08` is the guild name and `+0x00` the
  inviter's. An earlier version of this spec had the two swapped.
- An earlier version claimed an auto-decline via 0x0490 when the inviter is ignored or filtered; `FUN_140583a20` sends
  nothing, so that claim is dropped `[unproven]` (it may happen elsewhere, not traced).
- Wire layout (`wstring`, `wstring`, `u32`, `4`-bit `guild_type`, `u64 guild_id` via `FUN_1400922d0`) is `[code]`-proven.
