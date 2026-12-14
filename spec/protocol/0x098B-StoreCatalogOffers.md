---
opcode: 0x098B
name: StoreCatalogOffers
direction: S2C
client_functions:
  read: FUN_1400a1400
  dispatcher: FUN_14044b630
  handler: FUN_14044b750
  uses: FUN_1400a0fa0, FUN_1400a0dc0, FUN_1400a0d20, FUN_1400a0c90, FUN_14044d0a0, FUN_1404ed920, FUN_1404ee030
status: derived
date: 2026-11-18
---

# 0x098B StoreCatalogOffers (S2C)

Appends a batch of `StoreOfferGroup` entries (each with its `StoreOffer` variants, `StoreOfferDiscount`s, `StoreOfferItem`s, and category memberships/priorities) to the in-progress Storefront catalog build.

**Where in the flow:** pregame or in world: sent `1..N` times after [0x0988 StoreCatalogHeader](0x0988-StoreCatalogHeader.md) and before [0x0987 StoreCatalogReady](0x0987-StoreCatalogReady.md). Rejected if `mgr+0x08 == 0` (`0x0988` not received first). See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `group_count` | number of `StoreOfferGroup` entries in this chunk (`+0x00`) |
| 1 | group_count x struct | StoreOfferGroup[group_count] | `groups` | offer groups (`*(+0x08)`, `FUN_1400a0fa0`: contains `StoreOffer`, `StoreOfferDiscount`, and `StoreOfferItem`; see [_STRUCTS.md](_STRUCTS.md#storeoffergroup)) |

## Behaviour

- **Chunked append (`FUN_14044b750`):** checks `*(u8*)(mgr + 0x08) != 0`; appends each `StoreOfferGroup` to `mgr+0x58` and each child `StoreOffer` to `mgr+0x68` (skipping duplicate `offer_group_id` / `offer_id`). Splitting ~1,760 seeded `.tbl` offer groups across e.g. 150–250 groups per `0x098B` packet avoids oversized frames.
- **Display info resolution (`FUN_14044d0a0`):** if `StoreOfferGroup.display_info_override != 0`, uses that `StoreDisplayInfo.tbl` ID (e.g. `139` `'Signature Status'`); if `0`, derives `storeDisplayInfoId` from the group's `StoreOfferItem`s (`AccountItem.storeDisplayInfoId`). When `StoreOfferGroup.name` is `L""`, `FUN_1404ed920` resolves `StoreDisplayInfo.localizedTextIdName` automatically.
- **Critical offer invariants (verified in `FUN_1404ed920`, `FUN_14044fa30`, `FUN_14044da90`):**
  1. **Zero-price offers:** `base_prices[0]` (`ProtoBucks = 11`, or `NCoins = 7` in category `216`) and `base_prices[1]` (`Omnibits = 6`, or `Loyalty = 8` in category `166`) use `0.0f` to mean *not sold in that currency*. To offer Free Signature (or any free item) at `0` cost, set `base_prices[slot] > 0.0f` and attach a `StoreOfferDiscount` with `discounted_price = 0.0f`, `discount_type = 2` (`Percentage`, **nonzero**), `discount_amount = 100.0f`, `start_filetime = 0`, `end_filetime = 0x022F70D587580000`.
  2. **Future expiration `FILETIME`:** `StoreOffer.expiration_filetime` (and `StoreOfferDiscount.end_filetime`) **must** exceed current UTC `FILETIME` (e.g. `0x022F70D587580000` = `2099-01-01T00:00:00Z`), or `FUN_14044e0d0` deletes the offers immediately after `0x0987`.
  3. **Category `214` (`kSignatureGoodsCategoryId`):** on NA/EU (`gmode == 0`), `FUN_1404ed920` sets Lua `nRequiredTier = 1` iff the group belongs to category `214`, blocking Free-tier (`tier = 0`) accounts from buying it. Place Free Signature in `76` (`Featured`) and `206` (`SignatureBundles`), never `214`.

## Confidence and open questions

- **High confidence:** exact nested readers (`FUN_1400a1400` -> `FUN_1400a0fa0` -> `FUN_1400a0dc0` -> `FUN_1400a0d20` / `FUN_1400a0c90` + `0x140c1e858` union), `mgr+0x08` gate, `FUN_1404ed920` Lua table packing, and all pricing/tier/expiry rules.
- **Unproven from client binary alone:** `StoreOfferItem` union variant `2` (`FUN_14007ab50` `u32`) is ignored by `FUN_1404ee030`.

## Evidence
