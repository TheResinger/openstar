---
opcode: 0x0991
name: StorePurchaseVirtualCurrencyPackageResult
direction: S2C
client_functions:
  read: FUN_1400a1670
  dispatcher: FUN_14044b630
  handler: FUN_14044c840
  uses: FUN_1404f1930, FUN_1404f2860
status: derived
date: 2026-11-18
---

# 0x0991 StorePurchaseVirtualCurrencyPackageResult (S2C)

Step-1 quote response to C2S [0x082C StorefrontPurchaseVirtualCurrencyPackage](0x082C-StorefrontPurchaseVirtualCurrencyPackage.md): caches 5 legal-document URLs (`mgr+0x1d0..+0x1f0`) and the `order_token` (`mgr+0x1c8`, echoed in Step-2 C2S [0x0825](0x0825-StorefrontCompleteOrderVirtualCurrencyPackage.md)), and fires `"StorePurchaseVirtualCurrencyPackageResult"` with payment/tax details.

**Where in the flow:** pregame or in world: sent in response to C2S [0x082C](0x082C-StorefrontPurchaseVirtualCurrencyPackage.md) (`AddFunds.lua`). See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bits | `success` | `1` if order quote succeeded (`+0x00`), `0` on error |
| 1 | 5 | bits | `error_code` | `StorefrontLib.CodeEnumStoreError` (`+0x04`, `0` on success) |
| 2 | str | wstring | `url_privacy_policy` | URL for `CodeEnumLegalLink.PrivacyPolicy` (`1`, `+0x08` -> `mgr+0x1d8`); literal `L"null"` sets `bHasPrivacyPolicy = false` |
| 3 | str | wstring | `url_terms_of_service` | URL for `CodeEnumLegalLink.TermsOfService` (`0`, `+0x10` -> `mgr+0x1d0`); `L"null"` sets `bHasTermsOfService = false` |
| 4 | str | wstring | `url_legal_notice` | URL for `CodeEnumLegalLink.LegalNotice` (`2`, `+0x18` -> `mgr+0x1e0`); `L"null"` sets `bHasLegalNotice = false` |
| 5 | str | wstring | `url_privacy_rights` | URL for `CodeEnumLegalLink.CaliforniaPrivacyRights` (`3`, `+0x20` -> `mgr+0x1e8`); `L"null"` sets `bHasPrivacyRights = false` |
| 6 | str | wstring | `url_cookies` | URL for `CodeEnumLegalLink.Cookies` (`4`, `+0x28` -> `mgr+0x1f0`); `L"null"` sets `bHasCookies = false` |
| 7 | str | wstring | `payment_method_label` | payment type / currency label (`+0x30`, 1st `"S"` arg to Lua event) |
| 8 | str | wstring | `masked_card_or_account` | masked card / account display string (`+0x38`, 2nd `"S"` arg to Lua event) |
| 9 | str | wstring | `order_token` | server order token (`+0x40` -> `mgr+0x1c8`, automatically sent back in C2S [0x0825](0x0825-StorefrontCompleteOrderVirtualCurrencyPackage.md)) |
| 10 | 32 | f32 | `subtotal` | pre-tax subtotal (`+0x48`, `FUN_14006c1c0`) |
| 11 | 32 | f32 | `tax` | tax amount (`+0x4c`, `FUN_14006c1c0`) |
| 12 | 32 | f32 | `total` | total charge (`+0x50`, `FUN_14006c1c0`) |
| 13 | str | wstring | `redirect_url` | optional external payment redirect URL (`+0x58`, 3rd `"S"` arg to Lua event; `L""` for in-game completion via `0x0825`) |

## Behaviour

- **`FUN_14044c840(mgr, msg)`:** stores `order_token` into `mgr+0x1c8` and the 5 legal URLs into `mgr+0x1d0..+0x1f0` (opened by `StorefrontLib.OpenLegalLink`, `FUN_1404f1930`), compares each of the 5 legal URLs case-sensitively against `L"null"` (`bVar = (wcscmp(url, L"null") != 0)`), and fires `"StorePurchaseVirtualCurrencyPackageResult"` (`"bibbbbbSSfffS"`) on `*(world+0x7fe0)+0x88` or `*(pregame+0x68)`.

## Confidence and open questions

- **High confidence:** exact 14-field reader `FUN_1400a1670`, `L"null"` sentinel checks and `mgr+0x1c8..+0x1f0` storage in `FUN_14044c840`, `OpenLegalLink` mapping in `FUN_1404f1930`, and `"bibbbbbSSfffS"` event signature.
- **Unproven from client binary alone:** none.

## Evidence
