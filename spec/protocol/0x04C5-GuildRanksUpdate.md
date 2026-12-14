---
opcode: 0x04C5
name: GuildRanksUpdate
direction: S2C
client_functions:
  read: FUN_140092230
  handler: FUN_14057c830 (via FUN_1405845f0, world dispatcher case 0x1403f007d)
status: derived
date: 2026-11-18
---

# 0x04C5 GuildRanksUpdate (S2C)

Replaces all 10 rank definitions (`GuildRankData[10]` at `guild + 0x18..+0x1a7`, `Game.Guild:GetRanks`) and fires `GuildRankChange(guild)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Communities): server broadcast after `AddRank`, `ModifyRank`, `RenameRank`, `RemoveRank`, `SetBankTabPermissions`, `SetRankBankMoneyLimit`, or `SetRankBankRepairLimit`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 10 x struct | GuildRankData[10] | `ranks` | 10 rank definitions (`+0x10..+0x19f`, `FUN_1400901b0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `10 x GuildRankData` via `FUN_140092230`) and `FUN_14057c830` (`GuildRankChange` `"Z"`) are `[code][lua]`-proven.
