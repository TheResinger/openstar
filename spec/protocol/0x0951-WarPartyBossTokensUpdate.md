---
opcode: 0x0951
name: WarPartyBossTokensUpdate
direction: S2C
client_functions:
  read: FUN_140092990
  handler: FUN_14057d0f0 (via FUN_1405845f0, world dispatcher case 0x1403f0183)
  uses: FUN_140699ae0 (Game.Guild:GetBossTokens), FUN_140699d40 (Game.Guild:UseBossToken)
status: derived
date: 2026-11-18
---

# 0x0951 WarPartyBossTokensUpdate (S2C)

Replaces a Warparty's cached Warplot Boss Token inventory (`guild + 0x288` / `guild + 0x290`) and fires `WarPartyBossTokensUpdated(guild)`.

**Where in the flow:** in world (Level 50 Warplots, `WarpartyBattle.lua` L155): server response to [0x0956 WarPartyListBossTokensRequest](0x0956-WarPartyListBossTokensRequest.md) or live push when Warplot Boss Tokens (`HousingWarplotBossToken.tbl`) are deposited or consumed.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target Warparty `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 32 | u32 | `count` | number of `WarPartyBossTokenEntry` records (`+0x10`, stored at `guild + 0x290`) |
| 2 | count x struct | WarPartyBossTokenEntry[count] | `tokens` | owned Warplot Boss Token stacks (`*(+0x18)` -> `guild + 0x288`, read by `Game.Guild:GetBossTokens`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Direction (`S2C`), wire layout (`GuildIdentity` + `u32 count` + `count x {18b item_id, u32 count}` via `FUN_140092990`), `CGuild` storage (`guild + 0x288` / `+0x290` in `FUN_14057d0f0`), `Game.Guild:GetBossTokens` (`FUN_140699ae0` -> `{nItemId, nCount}`), and `WarPartyBossTokensUpdated` (`"Z"`) are `[code][table][lua]`-proven.
