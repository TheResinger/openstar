---
opcode: 0x0489
name: GuildEventLogList
direction: S2C
client_functions:
  read: FUN_140092ab0
  handler: FUN_14057dbd0 (via FUN_1405845f0, world dispatcher case 0x1403f03ad)
status: derived
date: 2026-11-18
---

# 0x0489 GuildEventLogList (S2C)

Delivers a batch of `GuildEventLogEntry` records for either the general guild event log (`is_bank_log = 0` -> `GuildEventLogChange`) or the guild bank/money/repair log (`is_bank_log = 1` -> `GuildBankLog`).

**Where in the flow:** in world (Level 12+ Circles / Guilds / Guild Bank): server response to `Game.Guild:RequestEventLogList`, `RequestBankLogs`, `RequestMoneyLogs`, or `RequestRepairLogs`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 1 | bool | `is_bank_log` | `0` to replace `guild + 0x338` and fire `GuildEventLogChange(guild)`; `1` to build a Lua log table (`uMoneyDeposit`, `uMoneyWithdraw`, `uRepairWithdraw`, `uItemDeposit`, `uItemWithdraw`) and fire `GuildBankLog(guild, arLogs)` (`+0x10`) |
| 2 | 32 | u32 | `count` | number of `GuildEventLogEntry` elements (`+0x14`) |
| 3 | count x struct | GuildEventLogEntry[count] | `entries` | log records (`*(+0x18)`, `FUN_140091140`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity`, `bool is_bank_log`, `u32 count`, `GuildEventLogEntry[count]` via `FUN_140092ab0`) and both `is_bank_log` branches in `FUN_14057dbd0` (`GuildEventLogChange` vs `GuildBankLog`) are `[code][lua]`-proven.
