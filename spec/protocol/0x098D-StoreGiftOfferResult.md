---
opcode: 0x098D
name: StoreGiftOfferResult
direction: S2C
client_functions:
  read: FUN_14007e8f0
  dispatcher: FUN_14044b630
  handler: FUN_14044c780
  uses: FUN_1404f2860
status: derived
date: 2026-11-18
---

# 0x098D StoreGiftOfferResult (S2C)

Reports the outcome (`success` + `StorefrontLib.CodeEnumStoreError`) of a Storefront gift or alt-character purchase ([0x0828](0x0828-StorefrontGiftOffer.md)).

**Where in the flow:** in world: sent to the buyer in response to C2S [0x0828 StorefrontGiftOffer](0x0828-StorefrontGiftOffer.md), alongside S2C [0x0967 AccountCurrencyUpdate](0x0967-AccountCurrencyUpdate.md) (required by `Storefront.lua:2010`'s `Promise.WhenAll`). See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bits | `success` | `1` on gift purchase success (`+0x00`), `0` on failure |
| 1 | 5 | bits | `error_code` | `StorefrontLib.CodeEnumStoreError` (`+0x04`, `0` on success; e.g. `18` = `IneligibleGiftRecipient`, `21` = `CannotGiftOffer`) |

## Behaviour

- **Identical handler to `0x098C` (`FUN_14044c780`):** jump table `0x14044b724` entries `5` (`0x098C`) and `6` (`0x098D`) both point to `0x14044b6f9` -> `FUN_14044c780`, firing `"StorePurchaseOfferResult"(success != 0, error_code)`.

## Confidence and open questions

- **High confidence:** 6-bit reader `FUN_14007e8f0` and shared jump-table target `FUN_14044c780`.
- **Unproven from client binary alone:** none.

## Evidence
