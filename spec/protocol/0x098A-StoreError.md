---
opcode: 0x098A
name: StoreError
direction: S2C
client_functions:
  read: FUN_14007e950
  dispatcher: FUN_14044b630
  handler: FUN_14044cea0
  uses: FUN_140014f10, FUN_1404eadb0, FUN_1404f1560, FUN_1404f2860
status: derived
date: 2026-11-18
---

# 0x098A StoreError (S2C)

Reports a Storefront catalog or purchase error (`StorefrontLib.CodeEnumStoreError`) to the client UI without marking the catalog ready (`StorefrontLib.IsStoreReady()` remains unchanged).

**Where in the flow:** pregame or in world: sent in response to C2S [0x082D](0x082D-StorefrontCatalogRequest.md) (`StorefrontCatalogRequest`) or a Storefront purchase/gifting C2S operation ([0x082A](0x082A-StorefrontPurchaseOffer.md), [0x0828](0x0828-StorefrontGiftOffer.md), [0x082C](0x082C-StorefrontPurchaseVirtualCurrencyPackage.md), [0x0825](0x0825-StorefrontCompleteOrderVirtualCurrencyPackage.md), [0x082E](0x082E-StorefrontHistoryRequest.md)) when the store is disabled, unavailable, or rejects a transaction. See [_STORE.md](_STORE.md) for the complete enabled-Storefront & Free-Signature specification.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `error_code` | `StorefrontLib.CodeEnumStoreError` (`+0x00`, values `0..21`; `22..31` unmapped) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream (5 bits = 1 byte zero-padded after the `0x038C` inner header).

## `StorefrontLib.CodeEnumStoreError` (`0x140c36bf0..0x140c36d48`)

Registered on `StorefrontLib` by `FUN_1404f2860` from the 22-entry `(wchar_t *name, u64 value)` table at `0x140c36bf0`:

| Code | Hex | `CodeEnumStoreError` name | `Storefront.lua` `ktErrorMessages` string key |
|---|---|---|---|
| `0` | `0x00` | `CatalogUnavailable` | `Storefront_ErrorCatalogUnavailable` |
| `1` | `0x01` | `StoreDisabled` | `Storefront_ErrorStoreDisabled` |
| `2` | `0x02` | `InvalidOffer` | `Storefront_ErrorInvalidOffer` |
| `3` | `0x03` | `InvalidPrice` | `Storefront_ErrorInvalidPrice` |
| `4` | `0x04` | `GenericFail` | `Storefront_ErrorGenericFail` |
| `5` | `0x05` | `PurchasePending` | `Storefront_ErrorPurchasePending` |
| `6` | `0x06` | `PgWs_CartFraudFailure` | `Storefront_ErrorPgWs_CartFraudFailure` |
| `7` | `0x07` | `PgWs_CartPaymentFailure` | `Storefront_ErrorPgWs_CartPaymentFailure` |
| `8` | `0x08` | `PgWs_InvalidCCExpirationDate` | `Storefront_ErrorPgWs_InvalidCCExpirationDate` |
| `9` | `0x09` | `PgWs_InvalidCreditCardNumber` | `Storefront_ErrorPgWs_InvalidCreditCardNumber` |
| `10` | `0x0A` | `PgWs_CreditCardExpired` | `Storefront_ErrorPgWs_CreditCardExpired` |
| `11` | `0x0B` | `PgWs_CreditCardDeclined` | `Storefront_ErrorPgWs_CreditCardDeclined` |
| `12` | `0x0C` | `PgWs_CreditFloorExceeded` | `Storefront_ErrorPgWs_CreditFloorExceeded` |
| `13` | `0x0D` | `PgWs_InventoryStatusFailure` | `Storefront_ErrorPgWs_InventoryStatusFailure` |
| `14` | `0x0E` | `PgWs_PaymentPostAuthFailure` | `Storefront_ErrorPgWs_PaymentPostAuthFailure` |
| `15` | `0x0F` | `PgWs_SubmitCartFailed` | `Storefront_ErrorPgWs_SubmitCartFailed` |
| `16` | `0x10` | `PurchaseVelocityLimit` | `Storefront_ErrorPurchaseVelocityLimit` |
| `17` | `0x11` | `MissingItemEntitlement` | *(missing from `ktErrorMessages` -> falls back to `0`)* |
| `18` | `0x12` | `IneligibleGiftRecipient` | *(missing from `ktErrorMessages` -> falls back to `0`)* |
| `19` | `0x13` | `CannotUseOffer` | *(missing from `ktErrorMessages` -> falls back to `0`)* |
| `20` | `0x14` | `MissingEntitlement` | *(missing from `ktErrorMessages` -> falls back to `0`)* |
| `21` | `0x15` | `CannotGiftOffer` | *(missing from `ktErrorMessages` -> falls back to `0`)* |

## Behaviour

- **Top-level dispatch (`FUN_140014f10` -> `FUN_14044b630` -> `FUN_14044cea0`):**
  - `FUN_140014f10` (`0x1400156b2`) forwards opcodes `0x0986..0x0991` to `FUN_14044b630` when `DAT_140c65908 != 0`.
  - Case `0x098A` (`0x14044b6ec`) jumps to `FUN_14044cea0(mgr, msg)`.
  - `FUN_14044cea0` does **not** modify `*(u32*)(DAT_140c65908 + 4)` (`IsStoreReady`):
    - If `DAT_140c65898 != 0` (in world), fires Apollo event `StoreError(error_code)` (`"i"` at `0x1409eff74`) on `*(world+0x7fe0)+0x60` (protected addons: `Storefront.lua:639` and `Storefront/History.lua:106`).
    - If `DAT_140c66da8 != 0` and pregame state `+0x170 != 5`, fires `StoreError(error_code)` (`"i"` at `0x1409f003c`) on `*(pregame+0x48)` (note: stock `UI/PreGame` addons register no `StoreError` listener, so pregame `StoreError` is safely ignored).
- **UI handling (`Storefront.lua:639-654`):**
  - `Storefront:OnStoreError(eErrorType)` clears purchase/top-up wait states, looks up `ktErrorMessages[eErrorType]` (defaulting to `ktErrorMessages[0]` = `Storefront_ErrorCatalogUnavailable` for `17..31`), and replaces the `"WaitingForCatalogUpdate"` spinner inside `wndFullBlocker` with `ShowDialog` (`Storefront_ErrorTitle`, localized body, and a single Confirm button bound to `OnStoreErrorAccept`).

## Audit of current server choice (`0x082D` -> `0x098A {1 = StoreDisabled}`)

- **Verdict:** **Sound and wire-accurate.**
  - `1` is `StorefrontLib.CodeEnumStoreError.StoreDisabled` (`0x140c36c00`), serialized in 5 bits (`0x01`).
  - Leaving `IsStoreReady() == false` (because `0x0987` is never sent) ensures `StorefrontLib.IsLinkValid(id)` (`FUN_1404f1560`) returns `false` for all catalog-backed `StoreLink.tbl` entries (`id >= 0`), cleanly hiding or disabling deep-link store buttons across inventory, character select, costumes, housing, and bank addons.
  - Opening the Storefront directly immediately transitions out of the infinite `"Catalog Update In Progress"` spinner to the localized `"StoreDisabled"` message (`Storefront_ErrorStoreDisabled`).
- **Minor client UI quirks to be aware of (inherent to stock `Storefront.lua`, not server bugs):**
  1. Clicking the modal's Confirm button runs `OnStoreErrorAccept -> OnOpenStore -> StorefrontLib.RequestCatalog()` (`Storefront.lua:649-654`), sending one fresh `0x082D` per click (not an automatic loop); the player dismisses the window via its top-right close button (`Escape` is suppressed while `wndFullBlocker:IsShown()` at `Storefront.lua:514`).
  2. `StorefrontLib.IsLinkValid(-1)` (`CodeEnumStoreLink.Signature`) hardcodedly returns `true` in `FUN_1404f1560` (`0x1404f15da`) even without a catalog, so `"Become Signature"` upsell buttons remain enabled unless the account holds `Signature` (`22`) / `FullGuildsAccess` (`38`).

## Confidence and open questions

- **High confidence (derived directly from client binary and stock `Storefront` Lua):** S2C registration (`0x140078103`), 5-bit `error_code` reader (`FUN_14007e950`), all 22 `CodeEnumStoreError` names/values (`0x140c36bf0..0x140c36d48`), top-level dispatch and event emission (`FUN_14044b630` -> `FUN_14044cea0`), and `Storefront.lua` / `IsLinkValid` behavior.
- **Unproven from client binary alone:** none (`22..31` have no enum entries in `0x140c36bf0`).

## Evidence

- Registry entry: opcode 2442 (`0x140078103..0x14007812f`).
- Capture verification is pending.
