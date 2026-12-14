---
opcode: 0x04A1
name: GuildBankWithdrawUpdate
direction: S2C
client_functions:
  read: FUN_140092100
  handler: FUN_14057d880 (via FUN_1405845f0, world dispatcher case 0x1403f02db)
status: derived
date: 2026-11-18
---

# 0x04A1 GuildBankWithdrawUpdate (S2C)

Updates the local player's daily guild bank money, per-tab item, and repair withdrawal counters (`GuildBankWithdrawLimits`) and fires `GuildBankWithdraw(guild)`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): sent to the acting player after withdrawing bank items ([0x0473](0x0473-GuildBankTransferItem.md)), withdrawing cash ([0x04A8](0x04A8-GuildBankTransferMoney.md)), or repairing gear with guild funds, or at daily reset.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | struct | GuildBankWithdrawLimits | `withdraw_limits` | updated daily money, per-tab item, and repair withdrawal totals (`+0x10..+0x47`, `FUN_140090730`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `GuildBankWithdrawLimits` via `FUN_140092100`) and `FUN_14057d880` (`GuildBankWithdraw` `"Z"`) are `[code][lua]`-proven.
