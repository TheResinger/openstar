---
opcode: 0x082C
name: StorefrontPurchaseVirtualCurrencyPackage
direction: C2S
client_functions:
  size: FUN_1400a17f0
  write: FUN_1400a1840
  sender: FUN_1404508e0
  uses: FUN_1400161d0, FUN_1404f1470
status: derived
date: 2026-11-18
---

# 0x082C StorefrontPurchaseVirtualCurrencyPackage (C2S)

Step 1 of purchasing a real-money `StoreVirtualCurrencyPackage` (defined in [0x0988 StoreCatalogHeader](0x0988-StoreCatalogHeader.md)): requests a tax/total quote and an `order_token` from the server. Wrapped inside C2S `0x038C` selector `0x13` (`19`) via `FUN_1400161d0`.

**Where in the flow:** pregame or in world (`UI/ProtectedAddons/Storefront/AddFunds.lua`): sent by `StorefrontLib.PurchaseVirtualCurrencyPackage` (`FUN_1404f1470` -> `FUN_1404508e0`). Answered by S2C [0x0991 StorePurchaseVirtualCurrencyPackageResult](0x0991-StorePurchaseVirtualCurrencyPackageResult.md), then confirmed by C2S [0x0825](0x0825-StorefrontCompleteOrderVirtualCurrencyPackage.md). See [_STORE.md](_STORE.md).

## Fields in wire order

163 fixed bits (`0xa3`) plus 1 `wstring`:

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `package_id` | `StoreVirtualCurrencyPackage.package_id` (`+0x00`) |
| 1 | 3 | bits | `real_currency` | `StorefrontLib.CodeEnumRealCurrency` (`+0x04`, from `mgr+0x30`: `0` = `USD`, `1` = `GBP`, `2` = `EUR`) |
| 2 | 32 | f32 | `real_price` | client's expected `StoreVirtualCurrencyPackage.real_price` (`+0x08`, `FUN_14006bd80`) |
| 3 | str | wstring | `locale_tag` | client locale tag (`+0x10`, `FUN_140336040`, from `*(wchar_t**)(DAT_140c7aac0 + 0x18)` e.g. `L"en-US"`) |
| 4 | 64 | u64 | `character_id` | active character ID (`+0x18`, `FUN_1400a7160`; `0` in pregame) |
| 5 | 32 | u32 | `payment_type` | payment method selector (`+0x20`, `FUN_1400a7110`; `1` default in `FUN_1404f1470`) |

## Behaviour

- **`FUN_1404508e0`:** looks up `package_id` in `mgr+0x38`, copies `mgr+0x30` (`real_currency`) and `pkg->real_price`, reads `locale_tag` from the mapped `.bin` header (`DAT_140c7aac0 + 0x18`), reads `character_id` from `DAT_140c65898` (`0` if null), and sends `0x082C` on selector `19`.

## Confidence and open questions

- **High confidence:** exact 163-bit + `wstring` layout (`FUN_1400a17f0` / `FUN_1400a1840`), selector `19`, and sender `FUN_1404508e0`.
- **Unproven from client binary alone:** server-side `payment_type` values other than `1`.

## Evidence
