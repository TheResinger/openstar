---
opcode: 0x0990
name: StoreCompleteOrderVirtualCurrencyPackageResult
direction: S2C
client_functions:
  read: FUN_14007e8f0
  dispatcher: FUN_14044b630
  handler: FUN_14044cdf0
  uses: FUN_1404f2860
status: derived
date: 2026-11-18
---

# 0x0990 StoreCompleteOrderVirtualCurrencyPackageResult (S2C)

Reports the final settlement outcome (`success` + `StorefrontLib.CodeEnumStoreError`) of C2S [0x0825 StorefrontCompleteOrderVirtualCurrencyPackage](0x0825-StorefrontCompleteOrderVirtualCurrencyPackage.md).

**Where in the flow:** pregame or in world: sent in response to C2S [0x0825](0x0825-StorefrontCompleteOrderVirtualCurrencyPackage.md) (`AddFunds.lua`). When `success == 1`, also send S2C [0x0967 AccountCurrencyUpdate](0x0967-AccountCurrencyUpdate.md) to credit the purchased `ProtoBucks` (`11`). See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bits | `success` | `1` on order completion (`+0x00`), `0` on failure |
| 1 | 5 | bits | `error_code` | `StorefrontLib.CodeEnumStoreError` (`+0x04`, `0` on success; `6..15` `PgWs_*` for payment gateway errors) |

## Behaviour

- **`FUN_14044cdf0(mgr, msg)`:** fires `"StoreCompleteOrderVirtualCurrencyPackageResult"(success != 0, error_code)` (`"bi"`) on ProtectedAddons (`*(world+0x7fe0)+0x90`) or pregame (`*(pregame+0x70)`).

## Confidence and open questions

- **High confidence:** 6-bit reader `FUN_14007e8f0`, handler `FUN_14044cdf0`, and `AddFunds.lua` listener.
- **Unproven from client binary alone:** none.

## Evidence
