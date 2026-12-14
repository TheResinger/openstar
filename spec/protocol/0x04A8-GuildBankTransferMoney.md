---
opcode: 0x04A8
name: GuildBankTransferMoney
direction: C2S
client_functions:
  write: FUN_1400919b0
  size: FUN_140083310
  sender: FUN_14057fb20 (via DepositMoney FUN_14069a980, WithdrawMoney FUN_14069aa30, slash FUN_140587f10 / FUN_14058e950)
status: derived
date: 2026-11-18
---

# 0x04A8 GuildBankTransferMoney (C2S)

Deposits Credits into (`money_delta < 0`) or withdraws Credits from (`money_delta > 0`) a Guild or Warparty Bank. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): sent by `Game.Guild:DepositMoney(monCash)` (`FUN_14069a980`, negates amount) or `Game.Guild:WithdrawMoney(monCash)` (`FUN_14069aa30`, positive amount) via `FUN_14057fb20` (`GuildBank.lua`), as well as Guild/Warparty bank money slash commands (`FUN_140587f10` / `FUN_14058e950`). Server updates balances via [0x048D GuildCurrencyAndInfluenceUpdate](0x048D-GuildCurrencyAndInfluenceUpdate.md) and [0x04A1 GuildBankWithdrawUpdate](0x04A1-GuildBankWithdrawUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 64 | u64 | `money_delta` | two's-complement signed 64-bit Credits transfer from the player's perspective (`+0x10`): **negative** (`-amount`) = deposit from character into guild bank; **positive** (`+amount`) = withdraw from guild bank to character |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `64`-bit `money_delta`, fixed `142` bits = `0x8e` via `FUN_140083310` / `FUN_1400919b0`) and sign convention (`FUN_14069a980` `DepositMoney` passes `-*mon`, `FUN_14069aa30` `WithdrawMoney` passes `+*mon`) are `[code][lua]`-proven.
