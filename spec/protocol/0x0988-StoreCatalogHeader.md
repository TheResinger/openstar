---
opcode: 0x0988
name: StoreCatalogHeader
direction: S2C
client_functions:
  read: FUN_1400a12d0
  dispatcher: FUN_14044b630
  handler: FUN_14044c170
  uses: FUN_1400a1170, FUN_1400a1230, FUN_14044dcc0, FUN_1404eec80
status: derived
date: 2026-11-18
---

# 0x0988 StoreCatalogHeader (S2C)

First S2C packet of a Storefront catalog build: wipes any existing catalog (`FUN_14044dcc0`), opens the `in_catalog_build` gate (`mgr+0x08 = 1`) required by [0x098B](0x098B-StoreCatalogOffers.md), and loads all `StoreCategoryEntry` nodes, the account's 3-bit real-money currency code, and any real-money `StoreVirtualCurrencyPackage`s.

**Where in the flow:** pregame or in world: sent first in reply to C2S [0x082D](0x082D-StorefrontCatalogRequest.md), followed by one or more [0x098B](0x098B-StoreCatalogOffers.md) packets and terminated by [0x0987](0x0987-StoreCatalogReady.md). See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `category_count` | number of `StoreCategoryEntry` rows (`+0x00`) |
| 1 | category_count x struct | StoreCategoryEntry[category_count] | `categories` | category definitions (`*(+0x08)`, `FUN_1400a1170`; see [_STRUCTS.md](_STRUCTS.md#storecategoryentry)) |
| 2 | 3 | bits | `real_currency` | `StorefrontLib.CodeEnumRealCurrency` (`+0x10` -> `mgr+0x30`): `0` = `USD`, `1` = `GBP`, `2` = `EUR` |
| 3 | 32 | u32 | `package_count` | number of real-money `StoreVirtualCurrencyPackage` rows (`+0x14`; `0` hides credit-card packages in `AddFunds.lua`) |
| 4 | package_count x struct | StoreVirtualCurrencyPackage[package_count] | `packages` | virtual-currency top-up packages (`*(+0x18)`, `FUN_1400a1230`; see [_STRUCTS.md](_STRUCTS.md#storevirtualcurrencypackage)) |

## Behaviour

- **`FUN_14044c170(mgr, msg)`:**
  - Calls `FUN_14044dcc0(mgr)` to clear `mgr+0x38` (packages), `mgr+0x48` (categories), `mgr+0x58` (offer groups), `mgr+0x68` (offers), and `StoreLink` bindings.
  - Sets `*(u8*)(mgr + 0x08) = 1` (`in_catalog_build`). Without `0x0988` first, `0x098B` (`FUN_14044b750`) returns early without loading any offers.
  - Copies `categories` into `mgr+0x48` (must include root container `26` on Live or `51` on PTR, plus `76`/`77` for `Featured`, `206` for `SignatureBundles`, and `31, 39, 78, 134` for `StoreLink.tbl`; avoid `214` for Free-tier offers).
  - Stores `real_currency` at `*(u32*)(mgr + 0x30)` and `packages` into `mgr+0x38` (exposed via `StorefrontLib.GetVirtualCurrencyPackages`, `FUN_1404eec80`).

## Confidence and open questions

- **High confidence:** exact reader `FUN_1400a12d0` (`StoreCategoryEntry` `FUN_1400a1170`, 3-bit `real_currency`, `StoreVirtualCurrencyPackage` `FUN_1400a1230`) and handler `FUN_14044c170`.
- **Unproven from client binary alone:** `StoreVirtualCurrencyPackage.bonus_or_flags` (`+0x18` wire -> `pkg+0x14`) is unread by `FUN_1404eec80` (`0` safe).

## Evidence
