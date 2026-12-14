---
opcode: 0x0956
name: WarPartyListBossTokensRequest
direction: C2S
client_functions:
  write: FUN_1400867f0
  size: FUN_140085160
  sender: FUN_14057ef20 (Game.Guild:ListBossTokens FUN_140699aa0)
status: derived
date: 2026-11-18
---

# 0x0956 WarPartyListBossTokensRequest (C2S)

Requests the server's Warplot Boss Token inventory for the specified Warparty (`GuildIdentity`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 50 Warplots, `WarpartyBattle.lua` L116): sent by `Game.Guild:ListBossTokens()` (`FUN_140699aa0` -> `FUN_14057ef20`) when `guild.guild_type == 3` (`WarParty`) and no boss tokens are cached yet (`guild + 0x290 == 0`; if already cached, fires `WarPartyBossTokensUpdated` locally without sending). Answered by [0x0951 WarPartyBossTokensUpdate](0x0951-WarPartyBossTokensUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target Warparty `(realm_id, guild_id)` (`+0x00..+0x0f`, `thunk_FUN_140085170`, 78 bits) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Fixed 78-bit `GuildIdentity` layout (`FUN_140085160` / `FUN_1400867f0`), `guild_type == 3` and empty-cache gate in `FUN_14057ef20`, `Game.Guild:ListBossTokens` (`FUN_140699aa0`), and selector `3` (`FUN_1403f4900`) are `[code][lua]`-proven.
