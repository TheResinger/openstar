---
opcode: 0x00DD
name: LootCurrencyNotice
direction: S2C
client_functions:
  read: FUN_140090150
  dispatcher: 0x1403f12b0
  handler: FUN_1403d2550
  uses: FUN_140427fa0
status: verified
date: 2026-11-19
---

# 0x00DD LootCurrencyNotice (S2C)

Chat-log loot notification for currency received (`ChannelUpdate_Loot`) `[code][lua]`. Display-only: actual wallet balances are updated by [0x0919](0x0919-PlayerCounterUpdate.md) `[code]`.

**Where in the flow:** in world — when the player gains currency from loot `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `currency_type` | `Money.CodeEnumCurrencyType` (`+0x00`: `1` Credits, `2` Renown, `3` ElderGems, `4` CraftingVouchers, `5` Prestige, `6` ShadeSilver, `7` Glory, `9` ProtoCoins, `10` Triploons, `11..14` Red/Blue/Green/Purple Essence, `15` GroupCurrency) `[code][lua]` |
| 1 | 64 | u64 | `amount` | currency amount gained (`+0x08`, Lua `monNew`; ignored when `<= 0`) `[code][lua]` |
| 2 | 64 | u64 | `signature_bonus` | signature bonus portion (`+0x10`, Lua `monSignatureBonus`; non-zero switches `ChatLog` to signature-bonus wording) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403d2550` -> `FUN_140427fa0` constructs `Money` userdata for `currency_type` and fires Apollo event `ChannelUpdate_Loot(GameLib.ChannelUpdateLootType.Currency, {monNew, monSignatureBonus, monEssenceBonus})` `[code][lua]`.

## Evidence

- Registry entry: opcode 221 (`struct_size = 24`, `read = FUN_140090150`), from `FUN_14006c290` at `0x140072855` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140072855`, `FUN_140090150`, `FUN_1403ec6a0` at `0x1403f12b0`, `FUN_1403d2550`, `FUN_140427fa0`) matched the fixed 132-bit (`4 + 64 + 64`) layout and `ChannelUpdate_Loot` table construction field-for-field. Promoted `status` from `derived` to `verified`.
