---
opcode: 0x048D
name: GuildCurrencyAndInfluenceUpdate
direction: S2C
client_functions:
  read: FUN_1400923d0
  handler: FUN_14057cce0 (via FUN_1405845f0, world dispatcher case 0x1403f0227)
status: derived
date: 2026-11-18
---

# 0x048D GuildCurrencyAndInfluenceUpdate (S2C)

Updates a guild's `influence`, `bonus_influence_remaining`, `bank_money`, and `war_coins`, firing `GuildInfluenceAndMoney(guild, nInfluenceDiff, monCashDiff, nBonusDiff)` and `GuildWarCoinsChanged(guild, nWarCoinDiff)`.

**Where in the flow:** in world (Level 12+ Guilds / Warparties): server broadcast after bank cash deposit/withdrawal ([0x04A8](0x04A8-GuildBankTransferMoney.md)), influence gain/spend ([0x04B2](0x04B2-GuildActivatePerk.md)), vendor repair, or War Coin changes.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 32 | u32 | `influence` | new guild influence total (`+0x10` -> `guild + 0x1e8`, `Game.Guild:GetInfluence`) |
| 2 | 32 | u32 | `bonus_influence_remaining` | new remaining weekly bonus influence (`+0x14` -> `guild + 0x1ec`, `Game.Guild:GetBonusInfluenceRemaining`) |
| 3 | 64 | u64 | `bank_money` | new guild bank Credits balance (`+0x18` -> `guild + 0x1f0`, `Game.Guild:GetMoney`) |
| 4 | 32 | u32 | `war_coins` | new Warparty War Coins balance (`+0x20` -> `guild + 0x1f8`, `Game.Guild:GetWarCoins`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity`, `u32`, `u32`, `u64`, `u32` via `FUN_1400923d0`) and delta calculation + `GuildInfluenceAndMoney` (`"Zimi"`) / `GuildWarCoinsChanged` (`"Zi"`) emission in `FUN_14057cce0` are `[code][lua]`-proven.
