---
opcode: 0x098C
name: StorePurchaseOfferResult
direction: S2C
client_functions:
  read: FUN_14007e8f0
  dispatcher: FUN_14044b630
  handler: FUN_14044c780
  uses: FUN_1404f2860
status: derived
date: 2026-11-18
---

# 0x098C StorePurchaseOfferResult (S2C)

Reports the outcome (`success` + `StorefrontLib.CodeEnumStoreError`) of a self Storefront offer purchase ([0x082A](0x082A-StorefrontPurchaseOffer.md)).

**Where in the flow:** pregame or in world: sent in response to C2S [0x082A StorefrontPurchaseOffer](0x082A-StorefrontPurchaseOffer.md). **Important:** `Storefront.lua:1983` and `MicroStore.lua:425` await `Promise.WhenAll({ promisePurchaseResult, Promise.NewFromGameEvent("AccountCurrencyChanged", self) })`, so a successful purchase (`success == 1`) **must** also send S2C [0x0967 AccountCurrencyUpdate](0x0967-AccountCurrencyUpdate.md) with a changed `total_amount` (use a 2-packet `B -> B±1 -> B` nudge when `unit_price == 0.0f`!). See [_STORE.md](_STORE.md#gotcha-5--promisewhenall-infinite-purchase-in-progress-spinner-on-0-price-purchases).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bits | `success` | `1` on purchase success (`+0x00`), `0` on failure |
| 1 | 5 | bits | `error_code` | `StorefrontLib.CodeEnumStoreError` (`+0x04`, `0` on success; see [0x098A](0x098A-StoreError.md) for codes `0..21`) |

## Behaviour

- **`FUN_14044c780(mgr, msg)`:** shared by both `0x098C` and [0x098D](0x098D-StoreGiftOfferResult.md). Fires `"StorePurchaseOfferResult"(success != 0, error_code)` (`"bi"`) on ProtectedAddons (`*(world+0x7fe0)+0x78`), normal world addons (`*(world+0x7340)+0x38`, for `MicroStore.lua`), or pregame (`*(pregame+0x58)`, for `AccountServices.lua`).

## Confidence and open questions

- **High confidence:** 6-bit reader `FUN_14007e8f0`, handler `FUN_14044c780`, and `Promise.WhenAll` interaction in `Storefront.lua` / `MicroStore.lua`.
- **Unproven from client binary alone:** none.

## Evidence
