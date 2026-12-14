---
opcode: 0x0987
name: StoreCatalogReady
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: FUN_14044b630
  handler: FUN_14044b630
  uses: FUN_140014f10, FUN_14044cff0, FUN_14044d450, FUN_14044da90, FUN_14044dbd0, FUN_14044e4b0
status: derived
date: 2026-11-18
---

# 0x0987 StoreCatalogReady (S2C)

Zero-bit terminator of the Storefront catalog build sequence: closes the `in_catalog_build` gate (`mgr+0x08 = 0`), links the category tree and `StoreLink`s, arms the offer-expiration timer, sets **`StorefrontLib.IsStoreReady()` to `true` (`*(u32*)(DAT_140c65908 + 4) = 1`)**, clears `IsStoreCatalogDirty()` (`*DAT_140c65908 = 0`), and fires `"StoreCatalogReady"` + `"StoreLinksRefresh"`.

**Where in the flow:** pregame or in world: sent as the final step of answering C2S [0x082D](0x082D-StorefrontCatalogRequest.md), immediately after [0x0988](0x0988-StoreCatalogHeader.md) and one or more [0x098B](0x098B-StoreCatalogOffers.md) packets. See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| *(empty)* | 0 | — | — | Zero payload bits (`FUN_14007d8e0` returns `0` immediately) |

## Behaviour

- **Inline handler (`FUN_14044b630` at `0x14044b67f..0x14044b6d8`):**
  1. Sets `*(u8*)(mgr + 0x08) = 0` (subsequent `0x098B` packets are rejected until a new `0x0988`).
  2. `FUN_14044cff0(mgr)`: links `StoreCategoryEntry` nodes under their `parent_id`, attaches `StoreOfferGroup`s to their listed `category_ids`, and extracts the sidebar tree under root **`26`** (Live, `(*(u8*)(*(u64*)(DAT_140c635f0 + 0x16e8) + 4) & 1) == 0`) or **`51`** (PTR, `!= 0`).
  3. `FUN_14044d450(mgr)`: resolves all `StoreLink.tbl` rows (`1..21`) and `AccountItem` upsell links (`20 + row_index`) against live categories and offers.
  4. `FUN_14044da90(mgr)`: schedules `FUN_14044e0d0` for the minimum `StoreOffer.expiration_filetime` / `StoreOfferDiscount.end_filetime` across the catalog (**must be in the future**, e.g. `0x022F70D587580000`, or `FUN_14044e0d0` deletes all offers on the next frame).
  5. Sets `*(u32*)(mgr + 0x04) = 1` (`StorefrontLib.IsStoreReady() == true`, `FUN_1404eadb0`) and `*(u32*)(mgr + 0x00) = 0` (`StorefrontLib.IsStoreCatalogDirty() == false`, `FUN_1404eade0`).
  6. `FUN_14044dbd0(mgr)`: fires `"StoreCatalogReady"` and `"StoreLinksRefresh"` on ProtectedAddons (`world+0x7fe0`), normal world addons (`world+0x7340`), and pregame addons.
  7. `FUN_14044e4b0(mgr)`: optionally requests external HTTP `data.json` banner announcements if configured (`Storefront.lua` renders cleanly with `0` announcements).

## Confidence and open questions

- **High confidence:** 0-bit wire layout (`FUN_14007d8e0`), inline dispatch in `FUN_14044b630`, `IsStoreReady` (`mgr+0x04`) / `IsStoreCatalogDirty` (`*mgr`) state transitions, root category `26` vs `51`, and expiry timer `FUN_14044da90`.
- **Unproven from client binary alone:** none.

## Evidence
