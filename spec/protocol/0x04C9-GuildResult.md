---
opcode: 0x04C9
name: GuildResult
direction: S2C
client_functions:
  read: FUN_140091e50
  handler: FUN_140582560 (world dispatcher case 0x1403f0008)
status: derived
date: 2026-11-18
---

# 0x04C9 GuildResult (S2C)

Delivers a command/operation result for Guild, Circle, Warparty, Arena Team, or Community actions, firing `GuildResult(guild, strName, nRank, eResult)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): primary server outcome/error reply to [0x0481](0x0481-GuildCreate.md), [0x04B1](0x04B1-GuildOperation.md), [0x0471](0x0471-GuildBankMoveItem.md), [0x0473](0x0473-GuildBankTransferItem.md), [0x04A8](0x04A8-GuildBankTransferMoney.md), etc.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`; `guild_id = 0` passes `nil` `guild` userdata e.g. on failed creation) |
| 1 | 32 | u32 | `rank_or_arg` | rank index or auxiliary integer passed as 3rd arg `nRank` to `GuildResult` (`+0x10`) |
| 2 | str | wstring | `target_name` | subject guild or character name passed as 2nd arg `strName` to `GuildResult` (`+0x18`, `FUN_140336a40`) |
| 3 | 8 | u8 | `result_code` | `GuildLib.GuildResult_*` outcome enum passed as 4th arg `eResult` to `GuildResult` (`+0x20`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity`, `u32`, `wstring`, `8`-bit `result_code` via `FUN_140091e50`) and `FUN_140582560` (`GuildResult` `"ZSii"`) are `[code][lua]`-proven (shared identically with [0x04CA GuildBankResult](0x04CA-GuildBankResult.md)).
