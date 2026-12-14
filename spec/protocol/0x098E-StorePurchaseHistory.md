---
opcode: 0x098E
name: StorePurchaseHistory
direction: S2C
client_functions:
  read: FUN_1400a15b0
  dispatcher: FUN_14044b630
  handler: FUN_14044c540
  uses: FUN_1400a14c0, FUN_1404efb10
status: derived
date: 2026-11-18
---

# 0x098E StorePurchaseHistory (S2C)

Delivers the account's Storefront transaction history list in response to C2S [0x082E StorefrontHistoryRequest](0x082E-StorefrontHistoryRequest.md) and fires `"StorePurchaseHistoryReady"`.

**Where in the flow:** in world (or pregame): sent after C2S [0x082E](0x082E-StorefrontHistoryRequest.md) when the player opens the Storefront History page (`UI/ProtectedAddons/Storefront/History.lua`). See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `StoreHistoryEntry` records (`+0x00`; `0` is valid and renders an empty history table) |
| 1 | count x struct | StoreHistoryEntry[count] | `entries` | purchase history rows (`*(+0x08)`, `FUN_1400a14c0`; see [_STRUCTS.md](_STRUCTS.md#storehistoryentry)) |

## Behaviour

- **`FUN_14044c540(mgr, msg)`:** frees previous history entries in `mgr+0x1b8` (`count` at `mgr+0x1c0`), copies `entries`, and fires `"StorePurchaseHistoryReady"` on ProtectedAddons (`*(world+0x7fe0)+0x80`) or pregame (`*(pregame+0x60)`).
- **Lua unpacking (`StorefrontLib.GetPurchaseHistory`, `FUN_1404efb10`):** converts `purchase_filetime` and `refunded_filetime` via `FileTimeToSystemTime`; if `account_currency != 0`, emits `monPrice` (`Money` in `AccountCurrencyType`); if `account_currency == 0`, emits `eRealCurrency` (`0=USD, 1=GBP, 2=EUR`) + `nPrice`.

## Confidence and open questions

- **High confidence:** exact reader `FUN_1400a15b0` -> `FUN_1400a14c0`, handler `FUN_14044c540`, and Lua reader `FUN_1404efb10`.
- **Unproven from client binary alone:** none.

## Evidence
