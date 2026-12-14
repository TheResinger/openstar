---
opcode: 0x03D1
name: FortunesSessionAndDrawResult
direction: S2C
client_functions:
  read: FUN_1400a0b10
  handler: 0x1403f0d86 -> vtable 0x140b690f0+0x58 (FUN_1404d60f0) -> FUN_140728dc0
  uses: FUN_14072a9f0, FUN_1401e8c20
status: derived
date: 2026-11-18
---

# 0x03D1 FortunesSessionAndDrawResult (S2C)

Delivers Madam Fay's Fortunes session open state (`state == 1`) or the 3-card draw outcome (`state == 5` after [0x03D4 FortunesSpendCoinRequest](0x03D4-FortunesSpendCoinRequest.md)), carrying each card's 2-bit rarity tier, `AccountItem.tbl` reward ID, and flipped flag.

**Where in the flow:** in world (Level 1+ Madam Fay's Fortunes): sent in response to [0x03D3 FortunesOpenSessionRequest](0x03D3-FortunesOpenSessionRequest.md) (opening/resuming an unfinished draw) and [0x03D4 FortunesSpendCoinRequest](0x03D4-FortunesSpendCoinRequest.md) (delivering the 3 drawn cards).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `status` | 3-bit Fortunes status (`+0x00`: `0` or `3` accepted in state `1`; `3` required in state `5` to start card reveal) |
| 1 | 2 | bits | `card0_tier` | 2-bit visual tier/rarity of card `0` (`+0x04`, `0..2`, `2` = jackpot/highest tier FX) |
| 2 | 2 | bits | `card1_tier` | 2-bit visual tier/rarity of card `1` (`+0x08`, `0..2`) |
| 3 | 2 | bits | `card2_tier` | 2-bit visual tier/rarity of card `2` (`+0x0c`, `0..2`) |
| 4 | 3 x 32 | u32[3] | `card_account_item_ids` | raw 12-byte block (`+0x10..+0x1b`, `FUN_140337160`): three `AccountItem.tbl` row IDs resolved via `FUN_1401e8c20` for cards `0..2` |
| 5 | 1 | bool | `card0_flipped` | `1` if card `0` is already revealed (`+0x1c`) |
| 6 | 1 | bool | `card1_flipped` | `1` if card `1` is already revealed (`+0x20`) |
| 7 | 1 | bool | `card2_flipped` | `1` if card `2` is already revealed (`+0x24`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`3 + 2 + 2 + 2 + 96 + 1 + 1 + 1 = 108` bits via `FUN_1400a0b10`), `AccountItem.tbl` lookup (`FUN_1401e8c20`, resolving `Item2` at `+0x08` and `AccountCurrency` at `+0x48`), and `FUN_140728dc0` state `1` / state `5` handling are `[code][table]`-proven.
