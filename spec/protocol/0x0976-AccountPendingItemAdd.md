---
opcode: 0x0976
name: AccountPendingItemAdd
direction: S2C
client_functions:
  read: FUN_140080500
  dispatcher: FUN_140003fb0
  handler: FUN_140004470
  uses: FUN_1400a9b20, FUN_140005bf0, FUN_1400a8020, FUN_1404e2120
status: derived
date: 2026-11-18
---

# 0x0976 AccountPendingItemAdd (S2C)

Adds a single `AccountPendingItemRecord` into Pending / Escrow Account Inventory (`mgr+0x38` when `group_id` is non-empty) and fires `"AccountPendingItemsUpdate"` + `"AccountItemUpdate"`.

**Where in the flow:** pregame or in world: sent to the buyer on a giftable Storefront purchase ([0x082A](0x082A-StorefrontPurchaseOffer.md)) or to the recipient of a gift ([0x0828](0x0828-StorefrontGiftOffer.md), [0x03F1](0x03F1-GiftPendingItemGroupToAccount.md), [0x03F2](0x03F2-GiftPendingItemGroupToCharacter.md)). Multiple items belonging to one multi-item bundle share the same non-empty `group_id` across consecutive `0x0976` packets. See [_STORE.md](_STORE.md#6-post-purchase-account-inventory--claiming-flow).

## Fields in wire order

Single `AccountPendingItemRecord` (`FUN_1400a9b20`, [_STRUCTS.md](_STRUCTS.md#accountpendingitemrecord)):

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `guid` | unique 64-bit pending item instance ID (`+0x00`) |
| 1 | 32 | u32 | `account_item_id` | `AccountItem.tbl` ID (`+0x08`) |
| 2 | 64 | u64 | `created_or_expiry_filetime` | UTC Windows `FILETIME` (`+0x10`) |
| 3 | str | wstring | `group_id` | **non-empty** escrow group identifier (`+0x18`, e.g. `L"1001"`; empty string hides the item from `AccountInventory.lua`!) |
| 4 | 32 | u32 | `can_return_flag` | nonzero enables `canReturn` (`+0x20`; `0` for self-purchases, `1` for received gifts) |
| 5 | struct | ItemCharacterIdentity | `gifter_identity` | `{14-bit realm_id, u64 character_id}` (`+0x28..+0x37`): `{0, 0}` for self-purchases (enables `canGift`), nonzero for received gifts (prevents regifting) |
| 6 | 64 | u64 | `unknown_38` | 64-bit value (`+0x38`, unread by `FUN_1404e2120`; `0` safe) |
| 7 | 5 | bits | `purchase_currency_type` | `AccountCurrencyType.tbl` ID (`+0x40`; `6` = `Omnibits` disables `canGift`) |
| 8 | 64 | u64 | `gift_return_deadline_filetime` | UTC Windows `FILETIME` (`+0x48`; `0` for self-purchases) |
| 9 | struct | ItemCharacterIdentity | `recipient_identity` | `{14-bit realm_id, u64 character_id}` (`+0x50..+0x5f`, unread by `FUN_140005bf0`; `{0, 0}` safe) |

## Behaviour

- **`FUN_140004470(mgr, msg)`:** inserts `msg` via `FUN_140005bf0(mgr, msg, 1)` (marking `bIsNew = true`: the guid goes into the set at `mgr+0x10`, which `FUN_1404e2120` reads for `bIsNew`) and fires `"AccountPendingItemsUpdate"` + `"AccountItemUpdate"`.

## Confidence and open questions

- **High confidence:** exact reader `FUN_140080500` -> `FUN_1400a9b20`, `FUN_140004470` / `FUN_140005bf0` grouping on `group_id`, and `canGift` / `canReturn` rules in `FUN_1404e2120`.
- **Unproven from client binary alone:** unread fields `unknown_38` and `recipient_identity`.

## Evidence
