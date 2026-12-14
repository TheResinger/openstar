---
opcode: 0x082A
name: StorefrontPurchaseOffer
direction: C2S
client_functions:
  size: FUN_1400a17d0
  write: FUN_1400acf80
  sender: FUN_140450720
  uses: FUN_1400161d0, FUN_140085170, FUN_1404f0fb0
status: derived
date: 2026-11-18
---

# 0x082A StorefrontPurchaseOffer (C2S)

Purchases `quantity` units of a Storefront `StoreOffer` for the buyer's own account using an `AccountCurrencyType` (`ProtoBucks = 11`, `Omnibits = 6`, `Loyalty = 8`, or `NCoins = 7` in category `216`). Wrapped inside C2S `0x038C` selector `0x13` (`19`) via `FUN_1400161d0`.

**Where in the flow:** pregame character select (`AccountServices.lua`) or in world (`Storefront.lua`, `MicroStore.lua`): sent by `StorefrontLib.PurchaseOffer` (`FUN_1404f0fb0` -> `FUN_140450720`). Answered by S2C [0x0967 AccountCurrencyUpdate](0x0967-AccountCurrencyUpdate.md) + S2C [0x098C StorePurchaseOfferResult](0x098C-StorePurchaseOfferResult.md), plus either [0x0976](0x0976-AccountPendingItemAdd.md)/[0x0975](0x0975-AccountItemAdd.md) (`GameItem`) or live Signature [0x092C](0x092C-RewardProperties.md) + [0x097F](0x097F-AccountTier.md) + [0x0973](0x0973-AccountEntitlementUpdate.md) (`Subscription`). See [_STORE.md](_STORE.md).

## Fields in wire order

Fixed 225 bits (`0xe1`, `StorePurchaseOfferCore` in [_STRUCTS.md](_STRUCTS.md#storepurchaseoffercore)):

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `offer_id` | `StoreOffer.offer_id` (`+0x00`) |
| 1 | 5 | bits | `currency_type` | `AccountCurrencyType.tbl` ID (`+0x04`: `11` = `ProtoBucks`, `6` = `Omnibits`, `8` = `Loyalty`, `7` = `NCoins`) |
| 2 | 32 | f32 | `unit_price` | client's expected effective per-unit price (`+0x08`, `FUN_14006bd80`; `0.0f` for a 100%-discounted free offer) |
| 3 | 14 | bits | `language_id` | `Language.tbl` ID (`+0x0c`, from `*(u32*)(DAT_140c7aac0 + 8)`) |
| 4 | 32 | u32 | `category_id` | active `StoreCategoryEntry.category_id` (`+0x10`, `0` if none) |
| 5 | struct | ItemCharacterIdentity | `buyer` | `{14-bit realm_id, u64 character_id}` (`+0x18..+0x27`, `FUN_140085170`; `{0, 0}` in pregame) |
| 6 | 32 | u32 | `quantity` | units requested (`+0x28`, `>= 1`) |

## Behaviour

- **`FUN_140450720`:** looks up `offer_id` in `mgr+0x68`, computes the current effective `unit_price` (`FUN_14044fa30`: discounted price if an active `StoreOfferDiscount` with `discount_type != 0` matches `currency_type`, else `base_prices[slot]`), fills `buyer` from `DAT_140c65898` (or `{0, 0}` in pregame), and sends `0x082A` via `FUN_1400161d0` (selector `19`).
- **Zero-price purchases:** `Storefront.lua:1983` blocks on `Promise.WhenAll({ StorePurchaseOfferResult, AccountCurrencyChanged })`. Because `0x0967` suppresses `AccountCurrencyChanged` when `total_amount == old_balance`, the server must send a 2-packet `0x0967` balance nudge (`B -> B±1 -> B`) alongside `0x098C {1, 0}` when `unit_price == 0.0f` (see [_STORE.md](_STORE.md#gotcha-5--promisewhenall-infinite-purchase-in-progress-spinner-on-0-price-purchases)).

## Confidence and open questions

- **High confidence:** exact 225-bit layout (`FUN_1400a17d0` / `thunk_FUN_1400acf80`), selector `19`, and sender `FUN_140450720`.
- **Unproven from client binary alone:** none.

## Evidence
