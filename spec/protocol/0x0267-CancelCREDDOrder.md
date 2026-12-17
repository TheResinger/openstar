---
opcode: 0x0267
name: CancelCREDDOrder
direction: C2S
client_functions:
  write: FUN_1400919b0
  size: FUN_140083310
  sender: FUN_140712400 (CREDDExchangeLib.CancelOrder)
status: derived
date: 2026-12-17
---

# 0x0267 CancelCREDDOrder (C2S)

Cancels one of the player's posted C.R.E.D.D. Exchange orders (`CREDDExchangeLib.CancelOrder(order)`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world, from the Marketplace listings window (`MarketplaceListings.lua`
`OnCreddCancelConfirmBtn`, only for an order whose `IsPosted()` is true). `CancelOrder` (`FUN_140712400`) sends
nothing when the game mode (`*(int *)(DAT_140c635f0 + 0x1708)`) is not 0, when its argument is not a
`Game.CREDDExchangeOrder` (`FUN_140056ab0(L, 1, "Game.CREDDExchangeOrder")`) or holds no order, or when the
exchange manager's send limit at `*(DAT_140c635f0 + 0x15d0) + 0x16c` (`FUN_1400a7fd0`) refuses. It returns nothing.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `unknown_0` | `+0x00`, written by `FUN_140085170` with the next field; `CancelOrder` always sends 0. The same `(14, 64)` pair codec carries `ChatChannelId` and the character identity (`realm_id`, `character_id`) elsewhere `[code][unproven]` |
| 1 | 64 | u64 | `unknown_8` | `+0x08`; `CancelOrder` always sends 0 `[code][unproven]` |
| 2 | 64 | u64 | `order_id` | `+0x10`: the order's 64-bit id, `*(u64 *)(order + 8)` of the `Game.CREDDExchangeOrder` userdata's object `[code]` |

142 bits in all (`FUN_140083310` adds `0x8e`).

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- The layout (`FUN_140083310` / `FUN_1400919b0` / `FUN_140085170`) and the sender (`FUN_140712400`) are `[code][lua]`-proven.
- What the first pair means for other senders is not known; the cancel request leaves it zero.
- The send limit at manager `+0x16c` (`FUN_1400a7fd0`) is the one `GetCREDDHistory` (`FUN_140712490`, 0x03E7) also
  uses: the manager's constructor (`FUN_140003970`) gives it 1000 ms windows of 5 sends, reset after 5000 ms.
