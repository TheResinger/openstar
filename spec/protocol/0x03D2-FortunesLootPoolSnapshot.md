---
opcode: 0x03D2
name: FortunesLootPoolSnapshot
direction: S2C
client_functions:
  read: FUN_140081f60
  handler: 0x1403f0d86 -> vtable 0x140b690f0+0x58 (FUN_1404d60f0) -> FUN_1407292a0
  uses: FUN_140081f00, FUN_140766370
status: derived
date: 2026-11-18
---

# 0x03D2 FortunesLootPoolSnapshot (S2C)

Delivers the prize pool and drop-probability table for Madam Fay's Fortunes (`Item2.tbl` items, `FortunesCurrencyReward` account currencies, and parallel `f32` probabilities), exposed to Lua via `AccountItemLib.GetFortunesLootList` (`FUN_140766370`).

**Where in the flow:** in world (Level 1+ Madam Fay's Fortunes): sent when opening Madam Fay's Fortunes ([0x03D3](0x03D3-FortunesOpenSessionRequest.md)) so `Gacha.lua` can display possible prizes and odds.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `item_count` | number of `Item2.tbl` prize entries (`+0x00`) |
| 1 | item_count x 32 | u32[item_count] | `item_ids` | raw block of `item_count x 4` bytes (`*(+0x08)`, `FUN_140337160`): `Item2.tbl` row IDs (`itemDrop` in `arItems`) |
| 2 | 32 | u32 | `currency_count` | number of `FortunesCurrencyReward` entries (`+0x10`) |
| 3 | currency_count x struct | FortunesCurrencyReward[currency_count] | `currencies` | account currency rewards (`*(+0x18)`, `37` bits each via `FUN_140081f00`) |
| 4 | 32 | u32 | `item_prob_count` | number of floats in `item_probabilities` (`+0x20`, paired by index with `item_ids`) |
| 5 | item_prob_count x 32 | f32[item_prob_count] | `item_probabilities` | raw block of `item_prob_count x 4` bytes (`*(+0x28)`, `FUN_140337160`): drop probabilities (`fProbability` in `arItems`) |
| 6 | 32 | u32 | `currency_prob_count` | number of floats in `currency_probabilities` (`+0x30`, paired by index with `currencies`) |
| 7 | currency_prob_count x 32 | f32[currency_prob_count] | `currency_probabilities` | raw block of `currency_prob_count x 4` bytes (`*(+0x38)`, `FUN_140337160`): drop probabilities (`fProbability` in `arAccountCurrencies`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_140081f60` + `FortunesCurrencyReward` `FUN_140081f00`), `FUN_1407292a0` pairing `item_ids[i]` with `item_probabilities[i]` at `fortunes + 0x5e0` and `currencies[i]` with `currency_probabilities[i]` at `fortunes + 0x5f8`, and `GetFortunesLootList` (`FUN_140766370`: `arItems` `{itemDrop, fProbability}`, `arAccountCurrencies` `{eAccountCurrencyType, nAmount, fProbability}`) are `[code][lua]`-proven.
