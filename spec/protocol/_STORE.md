# In-Game Storefront, Free Signature, `.tbl` Catalog Seeding, Currencies, & Account Inventory

Derived 2026-11-18 from `WildStar64.exe` through the read-only Ghidra project, client `.tbl` tables (`AccountItem.tbl`, `StoreDisplayInfo.tbl`, `StoreKeyword.tbl`, `StoreLink.tbl`, `AccountCurrencyType.tbl`, `CurrencyType.tbl`, `Item2.tbl`, `Item2Family.tbl`, `Item2Type.tbl`, `Entitlement.tbl`, `GenericUnlockSet.tbl`, `GenericUnlockEntry.tbl`, `Creature2.tbl`, `HousingDecorInfo.tbl`, `ModelCamera.tbl`, `GameFormula.tbl`, `RewardProperty.tbl`, `RewardPropertyPremiumModifier.tbl`), `en-US.bin` (`'XETL'` v4), and stock UI (`UI/ProtectedAddons/Storefront/{Storefront,Signature,AddFunds,History,Loyalty}.lua`, `UI/AccountInventory/AccountInventory.lua`, `UI/MicroStore/MicroStore.lua`, `UI/PreGame/AccountServices/AccountServices.lua`).

---

## 1. Complete Message Map

All Storefront, Account-Currency, and Account-Inventory messages travel inside the `0x038C` multiplex wrapper ([_MACHINERY.md](_MACHINERY.md)):
- **Account-service channel (selector `0x13` = `19`, C2S helper `FUN_1400161d0`):** operates in **both pregame character select and world** (`*(DAT_140c635f0 + 0x1728)`).
- **Character-bound channel (selector `0x0B` = `11`, C2S helper `FUN_140016010`):** requires an active character/realm session (`0x0828`, `0x0839`, `0x03F2`).

### 1.1 Storefront Messages (`DAT_140c65908`, S2C dispatcher `FUN_14044b630`)

| Opcode | Dir | Ch | Spec | Role |
|---|---|---|---|---|
| **`0x082D`** | **C2S** | `19` | [0x082D-StorefrontCatalogRequest.md](0x082D-StorefrontCatalogRequest.md) | Requests localized catalog (`{14-bit language_id}`); zeroes `IsStoreReady` (`mgr+0x04 = 0`). |
| **`0x0988`** | **S2C** | — | [0x0988-StoreCatalogHeader.md](0x0988-StoreCatalogHeader.md) | **Step 1 of catalog reply:** wipes catalog (`FUN_14044dcc0`), sets `mgr+0x08 = 1` (`in_catalog_build` gate), loads `StoreCategoryEntry[]`, `3-bit real_currency`, and `StoreVirtualCurrencyPackage[]`. |
| **`0x098B`** | **S2C** | — | [0x098B-StoreCatalogOffers.md](0x098B-StoreCatalogOffers.md) | **Step 2 of catalog reply (`1..N` chunks):** appends `StoreOfferGroup[]` (`offers`, `discounts`, `items`, `category_ids`, `category_priorities`); ignored unless `mgr+0x08 != 0`. |
| **`0x0987`** | **S2C** | — | [0x0987-StoreCatalogReady.md](0x0987-StoreCatalogReady.md) | **Step 3 of catalog reply (0 bits):** clears `mgr+0x08 = 0`, builds category tree (`FUN_14044cff0`), resolves `StoreLink`s (`FUN_14044d450`), arms offer-expiry timer (`FUN_14044da90`), sets **`IsStoreReady() = true` (`mgr+0x04 = 1`)** and `IsStoreCatalogDirty() = false` (`*mgr = 0`), fires `"StoreCatalogReady"` + `"StoreLinksRefresh"`. |
| **`0x0989`** | **S2C** | — | [0x0989-StoreCatalogUpdated.md](0x0989-StoreCatalogUpdated.md) | **Live catalog dirty push (0 bits):** sets `*mgr = 1` (`IsStoreCatalogDirty()`) and fires `"StoreCatalogUpdated"` (triggers automatic `0x082D` if Storefront is open). |
| **`0x098A`** | **S2C** | — | [0x098A-StoreError.md](0x098A-StoreError.md) | **Store error (`{5-bit error_code}`):** fires `"StoreError"` without setting `IsStoreReady`. |
| **`0x082A`** | **C2S** | `19` | [0x082A-StorefrontPurchaseOffer.md](0x082A-StorefrontPurchaseOffer.md) | **Self purchase** (`StorePurchaseOfferCore`, 225 bits: `offer_id`, `currency_type`, `unit_price`, `language_id`, `category_id`, `buyer`, `quantity`). |
| **`0x098C`** | **S2C** | — | [0x098C-StorePurchaseOfferResult.md](0x098C-StorePurchaseOfferResult.md) | **Self purchase result** (`{1-bit success, 5-bit error_code}`); fires `"StorePurchaseOfferResult"`. |
| **`0x0828`** | **C2S** | `11` | [0x0828-StorefrontGiftOffer.md](0x0828-StorefrontGiftOffer.md) | **Gift / Alt purchase** (`StorePurchaseOfferCore` + `u32 zero` + `ItemCharacterIdentity recipient` + `wstring recipient_character_name`). |
| **`0x098D`** | **S2C** | — | [0x098D-StoreGiftOfferResult.md](0x098D-StoreGiftOfferResult.md) | **Gift / Alt purchase result** (`{1-bit success, 5-bit error_code}`); shares handler `FUN_14044c780` (`"StorePurchaseOfferResult"`). |
| **`0x082C`** | **C2S** | `19` | [0x082C-StorefrontPurchaseVirtualCurrencyPackage.md](0x082C-StorefrontPurchaseVirtualCurrencyPackage.md) | **Step 1 of real-money VC top-up:** requests tax/order quote for a `StoreVirtualCurrencyPackage`. |
| **`0x0991`** | **S2C** | — | [0x0991-StorePurchaseVirtualCurrencyPackageResult.md](0x0991-StorePurchaseVirtualCurrencyPackageResult.md) | **VC order quote result:** stores `order_token` (`mgr+0x1c8`) + 5 legal URLs (`mgr+0x1d0..+0x1f0`), fires `"StorePurchaseVirtualCurrencyPackageResult"`. |
| **`0x0825`** | **C2S** | `19` | [0x0825-StorefrontCompleteOrderVirtualCurrencyPackage.md](0x0825-StorefrontCompleteOrderVirtualCurrencyPackage.md) | **Step 2 of real-money VC top-up:** confirms order using `order_token` from `0x0991` + client timezone offsets. |
| **`0x0990`** | **S2C** | — | [0x0990-StoreCompleteOrderVirtualCurrencyPackageResult.md](0x0990-StoreCompleteOrderVirtualCurrencyPackageResult.md) | **VC order completion result** (`{1-bit success, 5-bit error_code}`); fires `"StoreCompleteOrderVirtualCurrencyPackageResult"`. |
| **`0x082E`** | **C2S** | `19` | [0x082E-StorefrontHistoryRequest.md](0x082E-StorefrontHistoryRequest.md) | **Purchase history request** (0 bits, sent when History tab opens). |
| **`0x098E`** | **S2C** | — | [0x098E-StorePurchaseHistory.md](0x098E-StorePurchaseHistory.md) | **Purchase history reply** (`{u32 count, StoreHistoryEntry[count]}`); fires `"StorePurchaseHistoryReady"`. |
| `0x0986` | S2C | — | *(unhandled)* | Registered (`read FUN_1400806f0`: `u64`), rejected by `param_3 - 0x987U < 0xb` in `FUN_14044b630` (returns `1`). |
| `0x098F` | S2C | — | *(unhandled)* | Registered (`read FUN_1400a1230`: `StoreVirtualCurrencyPackage`), case `0x14044b719` returns `1`. |

### 1.2 Account Currencies, Account Inventory, Claiming, & Live Signature Upgrade (`DAT_140c658c8`, S2C dispatcher `FUN_140003fb0`)

| Opcode | Dir | Ch | Spec | Role |
|---|---|---|---|---|
| **`0x0966`** | **S2C** | — | [0x0966-AccountCurrencyList.md](0x0966-AccountCurrencyList.md) | **Bulk account currency sync** (`{u32 count, AccountCurrencyEntry[count]}`) at login/world entry; **note:** does **not** fire `AccountCurrencyChanged` on ProtectedAddons (`Storefront.lua`). |
| **`0x0967`** | **S2C** | — | [0x0967-AccountCurrencyUpdate.md](0x0967-AccountCurrencyUpdate.md) | **Single account currency update** (`{5-bit type, u64 total, u64 base_gain, u64 bonus_gain}`); fires `"AccountCurrencyChanged"` on **both** normal and ProtectedAddons (`Storefront.lua`) whenever `total != old_balance`. |
| **`0x0980`** | **S2C** | — | [0x0980-AccountWalletUpdate.md](0x0980-AccountWalletUpdate.md) | Updates `u32` wallet value at `*mgr` and fires `"WalletUpdate"` on normal addons. |
| **`0x0969`** | **S2C** | — | [0x0969-AccountItemCooldowns.md](0x0969-AccountItemCooldowns.md) | **Bulk account-item cooldown sync** (`{u32 count, AccountItemCooldown[count]}`). |
| **`0x0974`** | **S2C** | — | [0x0974-AccountItemCooldownUpdate.md](0x0974-AccountItemCooldownUpdate.md) | **Single account-item cooldown update** (`{u32 cooldown_group_id, u32 remaining_seconds}`). |
| **`0x096D`** | **S2C** | — | [0x096D-AccountItemList.md](0x096D-AccountItemList.md) | **Bulk bound account inventory** (`{u32 count, AccountItemRecord[count]}`) -> `mgr+0x68`; also computes `CREDD` (`1`), `RealmTransfer` (`2`), and `NameChange` (`3`) balances. |
| **`0x0975`** | **S2C** | — | [0x0975-AccountItemAdd.md](0x0975-AccountItemAdd.md) | **Add single bound `AccountItem`** (`AccountItemRecord`) -> `mgr+0x68` (`bIsNew = true`). |
| **`0x097C`** | **S2C** | — | [0x097C-AccountItemRemove.md](0x097C-AccountItemRemove.md) | **Remove single bound `AccountItem`** (`{u64 guid}`) from `mgr+0x68`. |
| **`0x0979`** | **S2C** | — | [0x0979-AccountPendingItemsList.md](0x0979-AccountPendingItemsList.md) | **Bulk pending/escrow account inventory** (`{u32 count, AccountPendingItemRecord[count]}`) -> `mgr+0x38` (grouped) / `mgr+0x28` (ungrouped). |
| **`0x0976`** | **S2C** | — | [0x0976-AccountPendingItemAdd.md](0x0976-AccountPendingItemAdd.md) | **Add single pending/escrow item** (`AccountPendingItemRecord`) -> `mgr+0x38` (requires non-empty `group_id`). |
| **`0x0977`** | **S2C** | — | [0x0977-AccountPendingItemsClear.md](0x0977-AccountPendingItemsClear.md) | **Clear all pending/escrow items** (0 bits). |
| **`0x097D`** | **S2C** | — | [0x097D-AccountPendingItemGroupRemove.md](0x097D-AccountPendingItemGroupRemove.md) | **Remove pending/escrow group** (`{wstring group_id, 1-bit unknown_claimed_flag}`) from `mgr+0x38`. |
| **`0x097E`** | **S2C** | — | [0x097E-AccountPendingItemRemove.md](0x097E-AccountPendingItemRemove.md) | **Remove ungrouped pending item** (`{u64 guid, 1-bit unknown_claimed_flag}`) from `mgr+0x28`. |
| **`0x0970`** | **S2C** | — | [0x0970-AccountOperationResults.md](0x0970-AccountOperationResults.md) | **Account operation result** (`{u32 operation_type, u32 result_code}`); resolves pending promises in `AccountInventory.lua`. |
| **`0x0233`** | **C2S** | `19` | [0x0233-ClaimPendingItemGroup.md](0x0233-ClaimPendingItemGroup.md) | **Claim escrow group to account** (`{wstring group_id}`). |
| **`0x0839`** | **C2S** | `11` | [0x0839-TakeAccountItem.md](0x0839-TakeAccountItem.md) | **Take/redeem bound `AccountItem` to active character** (`{u64 guid}`). |
| **`0x03F1`** | **C2S** | `19` | [0x03F1-GiftPendingItemGroupToAccount.md](0x03F1-GiftPendingItemGroupToAccount.md) | **Gift escrow group to account friend** (`{wstring group_id, u64 friend_account_id, u32 zero, ItemCharacterIdentity sender}`). |
| **`0x03F2`** | **C2S** | `11` | [0x03F2-GiftPendingItemGroupToCharacter.md](0x03F2-GiftPendingItemGroupToCharacter.md) | **Gift escrow group to character friend** (`{wstring group_id, ItemCharacterIdentity friend_character}`). |
| **`0x07C6`** | **C2S** | `19` | [0x07C6-ReturnPendingGift.md](0x07C6-ReturnPendingGift.md) | **Return unaccepted gift to sender** (`{wstring group_id}`). |
| **`0x0770`** | **C2S** | `19` | [0x0770-RedeemCREDD.md](0x0770-RedeemCREDD.md) | **Redeem 1 bound C.R.E.D.D.** for 30 days of Signature (0 bits). |
| `0x097F` | S2C | — | [0x097F-AccountTier.md](0x097F-AccountTier.md) | Sets `AccountItemLib.GetPremiumTier()` (`0` = Free, `1` = Signature on Hybrid NA/EU) and fires `"PremiumTierChanged"`. |
| `0x0968` / `0x0973` | S2C | — | [0x0968-AccountEntitlements.md](0x0968-AccountEntitlements.md), [0x0973-AccountEntitlementUpdate.md](0x0973-AccountEntitlementUpdate.md) | Grants/updates account entitlements (`22` = `Signature`, `31` = `Free`, slot unlocks, etc.). |
| `0x0918` | S2C | — | [0x0918-CharacterEntitlementUpdate.md](0x0918-CharacterEntitlementUpdate.md) | Grants character-scoped entitlements (`27` = `Extra Bank Slot`, `71` = `Extra Supply Satchel Slots`). |
| `0x092C` | S2C | — | [0x092C-RewardProperties.md](0x092C-RewardProperties.md) | Updates active `RewardProperty` caps/multipliers (`world+0x1c00`) live without relog. |
| `0x0111` | S2C | — | [0x0111-ItemAdd.md](0x0111-ItemAdd.md) | Delivers `Item2` items to character bags when `0x0839 TakeAccountItem` redeems an item-granting `AccountItem` (fires `"UpdateInventory"`). |
| *Other `FUN_140003fb0` cases* | S2C | — | *(non-store account subsystems)* | `0x096A`/`0x096B`/`0x096C`: gifted/friend item tracking (`mgr+0x78`: `{u32 context, AccountItemRecord}` / bulk / `{u32, u64}`); `0x096E`: Daily Login Rewards ([0x096E-DailyLoginRewardState.md](0x096E-DailyLoginRewardState.md), `FUN_140005540`); `0x096F`: the week's OmniBits, `u32` at `mgr+0x168` ([0x096F-AccountWeeklyOmnibits.md](0x096F-AccountWeeklyOmnibits.md)); `0x0971`: `AccountPrivilegeRestrictionUpdate` ([0x0971-AccountPrivilegeRestrictionUpdate.md](0x0971-AccountPrivilegeRestrictionUpdate.md), `{3-bit privilege, f32 days}`); `0x0972`: unhandled (`1`); `0x0978`: CREDD Exchange orders (`FUN_140005350`); `0x097A`: `{u64, 14b, 7b}[]` (`mgr+0xb8`); `0x097B`: `6-bit` `"CREDDRedeemResult"` (`FUN_140005480`). |

---

## 2. Free (`0`-Price) Signature Offer via the Client's Own UI (End-to-End Recipe)

### 2.1 How the Client's `"Become Signature"` Button Actually Works — Five Mandatory Gotchas

#### Gotcha 1 — `Signature.lua`'s `"Buy Now"` Button Opens an External Web Browser (`RedirectToSignatureOffer`), NOT an In-Game Offer
1. `StorefrontLib.CodeEnumStoreLink.Signature = -1` is registered from `0x140c36e50`. In `StorefrontLib.IsLinkValid(linkId)` (`FUN_1404f1560`), `linkId == -1` hardcodedly returns `true` (`0x1404f15da`) regardless of catalog contents.
2. Every `"Become Signature"` button across the client (HUD menu bar, Character Select, Inventory, Guilds, Circles, Commodities, Auction House, Contracts) calls `StorefrontLib.OpenLink(StorefrontLib.CodeEnumStoreLink.Signature)` (`FUN_1404f16c0` -> `FUN_1403fa610`), which fires `"OpenStore"` (opening the Storefront window and requesting the catalog via `0x082D` if needed) followed by `"OpenSignature"`.
3. `Storefront.lua:519` handles `"OpenSignature"` by switching to the built-in `Signature.lua` sub-page (`wndNavPrimaryPremiumPage`). However, clicking `Container:BuyNowBtn` inside `Signature.lua:170` calls **`StorefrontLib.RedirectToSignatureOffer()` (`FUN_1404f1900`)**, which requests an STS single-sign-on token (`FUN_140019180`, GUID `"2B8B8FCF-FD82-FDDC-0094-39FB650090F0"`) or Steam overlay URL (`FUN_1400556b0`) to launch an **external web browser** — it never sends `0x082A`!
4. **How an unmodified client buys Free Signature in-game:** Opening the Storefront via the Signature button (or Store button) immediately shows the Storefront sidebar and home screen. By placing our Free Signature `Subscription` offer at **priority `1` in `Featured` (`76`, the default Storefront landing screen)** AND at **priority `1` in `SignatureBundles` (`206`, `StoreLink.tbl` row `19`, placed as the #1 primary sidebar category directly beneath `"Signature"`)**, the Free Signature offer is immediately visible both on the Storefront home screen and one click below `"Signature"` in the left navigation bar, and uses the standard in-game `0x082A` purchase dialog!

#### Gotcha 2 — Category `214` (`kSignatureGoodsCategoryId`) Blocks Free-Tier Players from Buying!
In `StorefrontLib.GetOfferInfo` (`FUN_1404ed920`, `0x1404edc2f..0x1404edcb0`):
- On China (`*(int*)(DAT_140c635f0 + 0x1708) == 1`), Lua `nRequiredTier` comes from wire `StoreOffer.required_tier`.
- On **NA/EU (`*(int*)(DAT_140c635f0 + 0x1708) == 0`)**, the client **ignores** `StoreOffer.required_tier` and sets `nRequiredTier = 1` if and only if the `StoreOfferGroup` belongs to category **`214` (`0xD6`)**, or `0` otherwise!
- In `Storefront.lua:1510, 1709-1712`, `bCantPurchasePremium = tOfferInfo.nRequiredTier > AccountItemLib.GetPremiumTier()`. When `nRequiredTier == 1` and the player is on the Free tier (`tier == 0`), `Storefront.lua` **hides the entire currency/buy panel** and replaces it with `"Requires Signature"`!
- **Rule:** Category `214` is exclusively for *Signature-members-only* items. **Never** put the Free Signature offer in category `214`; put it in **`76` (`Featured`)** and **`206` (`SignatureBundles`)**.

#### Gotcha 3 — `base_prices == 0.0f` Means "Not Sold in That Currency"; `0` Effective Price Requires a `100%` `StoreOfferDiscount`
In `FUN_1404ed920` (`0x1404edcf0..0x1404edd70`), `tPrices.tPremium` is emitted **only** when `base_prices[0] != 0.0f`, and `tPrices.tAlternative` is emitted **only** when `base_prices[1] != 0.0f`. If both base prices are `0.0f`, `tPrices` is empty (`{}`), no currency radio button exists, and the offer cannot be bought!
- Conversely, when `base_prices[slot] > 0.0f` (e.g. `1500.0f` ProtoBucks or `1.0f`) AND a `StoreOfferDiscount` is present for that currency (`11` or `6`) with:
  - `discounted_price = 0.0f`
  - `discount_type = 2` (`Percentage` — **must be nonzero**, because `FUN_14044fa30` ignores discounts with `discount_type == 0`!)
  - `discount_amount = 100.0f`
  - `start_filetime = 0`, `end_filetime = 0x022F70D587580000` (`2099-01-01T00:00:00Z`)
  then `FUN_1404ed920` emits `monBasePrice = 1500` (crossed out), `monPrice = 0` (`"FREE"` / `0`), `eDiscountType = 2`, `nDiscountAmount = 100`.
- In `Storefront.lua:2561`, `bCanAfford = monBalance:GetAmount() >= tPriceInfo.monPrice:GetAmount()` evaluates `0 >= 0 == true` even on a brand-new test account with **`0` ProtoBucks and `0` OmniBits**, enabling `FinalizeBtn` and sending `0x082A` with `unit_price = 0.0f`!

#### Gotcha 4 — `expiration_filetime == 0` Deletes Every Offer Immediately After `0x0987`
When `0x0987` (`StoreCatalogReady`) arrives, `FUN_14044da90` finds the minimum `StoreOffer.expiration_filetime` and `StoreOfferDiscount.end_filetime` across the entire catalog and schedules `FUN_14044e0d0` after `clamp((min_ft - GetSystemTimeAsFileTime()) / 10000, -0x80000000, 0x7FFFFFFF)` ms. If `expiration_filetime == 0` (i.e. `1601-01-01`), `FUN_14044e0d0` runs on the very next frame and **deletes every offer from the catalog**!
- **Rule:** Always set `StoreOffer.expiration_filetime` and `StoreOfferDiscount.end_filetime` to a far-future UTC Windows `FILETIME`, e.g. **`0x022F70D587580000`** (`2099-01-01T00:00:00Z`).

#### Gotcha 5 — `Promise.WhenAll` Infinite `"Purchase In Progress"` Spinner on `0`-Price Purchases
In `Storefront.lua:1983, 2010` (and `MicroStore.lua:425`), buying an offer blocks the UI with `"Storefront_WaitingForPurchase"` until **both** the purchase-result promise and an `"AccountCurrencyChanged"` game-event promise resolve together via `Promise.WhenAll` (see the two client handler conditions below).
Two client implementation details make this a trap for `0`-price purchases:
1. Bulk `0x0966` (`AccountCurrencyList`, `FUN_140005600`) fires `"AccountCurrencyChanged"` **only** on `world+0x7340` (normal addons) and `pregame+0x288` — **never** on `world+0x7fe0` (ProtectedAddons, where `Storefront.lua` lives)!
2. Single `0x0967` (`AccountCurrencyUpdate`, `FUN_140005730`) **does** fire `"AccountCurrencyChanged"` on `world+0x7fe0 + 0xa8` (ProtectedAddons), **but returns immediately at `0x140005768` without firing any event if `total_amount == current_balance`**!
- **Solution for `0`-price purchases:** When `unit_price == 0.0f` and the buyer's balance in `currency_type` (`11` or `6`) is `B`, send a **two-packet `0x0967` balance nudge** before or alongside `0x098C {success = 1, error_code = 0}`:
  1. `0x0967 {currency_type, total_amount = (B > 0 ? B - 1 : 1), base_gain = 0, bonus_gain = 0}` (changes balance -> fires `"AccountCurrencyChanged"` in `0 ms` via token-bucket `FUN_1400a8020`, which allows 5 instant events per 5 s window).
  2. `0x0967 {currency_type, total_amount = B, base_gain = 0, bonus_gain = 0}` (restores exact balance `B`).

---

### 2.2 Concrete Free Signature Offer Definition

| Layer | Field | Value | Why |
|---|---|---|---|
| **Category 1 (`0x0988`)** | `category_id=76` (PTR `77`), `parent_id=0`, `priority=0`, `b_displayable=0`, `name=L"Featured"` | `GameFormula[1320]` | Populates `StorefrontLib.GetFeaturedOffers()` on the Storefront landing page. |
| **Category 2 (`0x0988`)** | `category_id=206`, `parent_id=26` (PTR `51`), `priority=1`, `b_displayable=1`, `name=L"Signature Status"` | `StoreLink[19]` (`SignatureBundles`) | #1 primary sidebar category right below `"Signature"`, and makes `IsLinkValid(SignatureBundles)` `true`. |
| **`StoreOfferGroup` (`0x098B`)** | `offer_group_id` | `1` (any nonzero unique `u32`) | — |
| | `display_flags` | `3` (`New \| Recommended`) | Shows `"Recommended"` / `"New"` banner badge. |
| | `name` | `L""` (or `L"Signature Status (Free)"`) | `L""` auto-resolves `StoreDisplayInfo[139].localizedTextIdName` = `"Signature Status"`. |
| | `description` | `L"Activate Signature membership for free."` | Shown in offer detail pane (`StoreDisplayInfo[139]` points to `Item2` `72133`, whose tooltip `LocalizedText` is `0`). |
| | `display_info_override` | `139` (`14` bits) | `StoreDisplayInfo.tbl` row `139`: `displayType=1`, `displayValue=72133` (`UI_Item_CREDD` icon), `modelCameraId=5`, `name="Signature Status"`. (Rows `1489..1491` are `"Prepaid Signature - 60/90/180 Days"`.) |
| | `category_count` | `2` | Listed in both Featured and sidebar. |
| | `category_ids` / `category_priorities` | `[76, 206]` / `[1, 1]` | First tile on Home screen and first tile in `"Signature Status"`. |
| **`StoreOffer` (`0x098B`)** | `offer_id` | `1` | — |
| | `variant_name` / `variant_description` | `L"30 Days"` (or `L"365 Days"`) / `L""` | Shown when multiple duration variants exist or in confirmation summary. |
| | `base_prices_raw` (`f32[2]`) | `[1500.0f, 1500.0f]` (`ProtoBucks`, `Omnibits`) | Both `> 0.0f` so player can buy with either currency radio button at `0` balance. |
| | `purchase_result_display_type` | `2` (`SubscriptionTime`) | Shows `"Subscription Time Added!"` post-purchase confirmation (`Storefront.lua:2045`) instead of `"Open Account Inventory"`. |
| | `expiration_filetime` | `0x022F70D587580000` | `2099-01-01T00:00:00Z` UTC. |
| | `required_tier` | `0` | Free-tier accounts (`tier = 0`) eligible. |
| | `discounts` (`count = 2`) | `{currency=11, discounted_price=0.0f, type=2, amount=100.0f, start=0, end=0x022F70D587580000}` and `{currency=6, discounted_price=0.0f, type=2, amount=100.0f, start=0, end=0x022F70D587580000}` | `monPrice = 0` (`100%` off) in both ProtoBucks and OmniBits! |
| | `items` (`count = 1`) | `{item_type = 1 (Subscription), target = {unit_type = 4 (Day), duration = 30}, count = 1}` | Unpacked by `FUN_1404ee030` as `{eOfferItemType = Subscription, eUnitType = Day, nDuration = 30, nCount = 1}`; `Storefront.lua` disables Gift button automatically for `Subscription` offers (`bCanGift = false` when `item_count != 1` or `eOfferItemType != GameItem`). |

> [!NOTE]
> `AccountItem.tbl` row `76` (`entitlementId = 22 'Signature Player: Benefits'`, `flags = 0x1`, `storeDisplayInfoId = 0`) is an internal non-giftable entitlement wrapper, **not** how retail Storefront sold Signature time (`Subscription` `item_type = 1` + `purchase_result_display_type = 2` avoids creating a claimable `AccountInventory` item and triggers the native `"Subscription Time"` celebration dialog).

---

### 2.3 Initial Free-Tier Login State vs Live No-Relog Signature Upgrade Sequence

#### At Initial Login / World Entry (Test Account on Free Tier `0`)
1. `0x097F AccountTier`: `{tier = 0}` (`eSystem = 0` Hybrid from realm handshake `0x0003` -> `*(DAT_140c658d0 + 4) = 0`).
2. `0x0968 AccountEntitlements`: include base entitlements (e.g. `{14, 1}`, `{31, 1}` `Free Player: Standard Access`; **omit** `22` `Signature`).
3. `0x092C RewardProperties`: send Free-tier (`tier = 0`) `RewardProperty` baseline — notably `14 Trading = 1`, `12 TradeskillMatTrading = 1`, `15 CommodityOrders = 3`, `16 AuctionBids = 3`, `17 AuctionListings = 3`, `37 ActiveContractSlots = 3`, plus any slot unlocks (`13 BankBagSlots`, `26 InventoryBagSlots`, etc.).
4. `0x0966 AccountCurrencyList`: `{count = 4, [{6, omnibits}, {7, ncoins}, {8, loyalty}, {11, protobucks}]}` (all `0` is valid for Free Signature).

#### On Receiving `0x082A` (`offer_id = 1`, `unit_price = 0.0f`) — Live Upgrade Without Relog!
Every Signature check in `WildStar64.exe` and stock Lua updates **live in-session** when the server replies with these 4 S2C steps:
1. **Unblock `Storefront.lua` `Promise.WhenAll`:**
   - Send `0x0967 {currency_type, total = (B > 0 ? B - 1 : 1), 0, 0}` then `0x0967 {currency_type, total = B, 0, 0}`.
   - Send `0x098C {success = 1, error_code = 0}` -> `Storefront.lua` shows the `"Subscription Time"` purchase-complete banner!
2. **Update `RewardProperties` live (`0x092C`):**
   Recompute and send [0x092C RewardProperties](0x092C-RewardProperties.md) adding the `RewardPropertyPremiumModifier.tbl` rows for `premiumSystemEnum = 0, tier = 1` (`Signature`):
   - **Integer caps (`value_type = 1`):**
     - `15 CommodityOrders`: `30` (+ `50 * ent_25`)
     - `16 AuctionBids`: `30` (+ `50 * ent_23`)
     - `17 AuctionListings`: `30` (+ `50 * ent_23`)
     - `21 GuildCreateOrInviteAccess`: `1`
     - `23 CircleMembershipUnlimited`: `1`
     - `37 ActiveContractSlots`: `4`
   - **Float multipliers (`value_type = 0`, except `9` & `27` which use `value_type = 2`):**
     - `1Xp`: `1.0f` (`+25%` quest/kill XP if desired, or `RewardPropertyPremiumModifier` exact rows: `2 CurrencyType` `[object_id = 1, 2, 4, 5, 6, 7, 9] -> 1.25f`, `4 RewardTrackType` `[object_id = 3] -> 1.25f`, `5 OmniBits -> 2.0f`, `7 Reputation` `[object_id = 1 -> 1.25f, 7 -> 1.50f]`, `9 RestXpAccrual -> 0.5f [vt=2]`, `10 RestXpCap -> 1.0f`, `27 WakeHereCooldown -> 0.5f [vt=2]`, `33 OmnibitCap -> 2.0f`, `39 AccountCurrency` `[object_id = 15, 16, 17, 18] -> 1.50f`).
   - `FUN_1403ab820` overwrites every matching `(property_id, object_id)` node in `world+0x1c00` in-place and fires `"RewardPropertiesUpdated"`.
3. **Flip Premium Tier to `1` (`0x097F`):**
   - Send [0x097F AccountTier](0x097F-AccountTier.md) `{tier = 1}`.
   - `FUN_140004190` sets `*(u32*)(mgr + 0x208) = 1`, `*(u32*)(DAT_140c658d0 + 8) = 1`, writes `1` into `*(u8*)(local_player + 0x1b2)`, and fires `"PremiumTierChanged"(1, 1)` across HUD, Storefront (`Signature.lua` switches `"Become Signature"` to `"Active"`!), Inventory, Marketplace, Guilds, and Circles!
4. **Grant Entitlement `22` (`0x0973`):**
   - Send [0x0973 AccountEntitlementUpdate](0x0973-AccountEntitlementUpdate.md) `{entitlement_id = 22, count = 1}` (and `{entitlement_id = 31, count = 0}` if revoking `Free`).
   - `FUN_140004380` updates `mgr+0x1c0`, prints `"Signature Player: Benefits"` in chat, unlocks crafting coordinate/target-zone bonuses (`FUN_14059d1a0` / `FUN_14059ed20`), and fires `"AccountEntitlementUpdate"`.

---

## 3. Storefront Catalog & Purchase Lifecycle

### 3.1 Catalog Build Handshake & How `StorefrontLib.IsStoreReady()` Becomes `true`

1. **Request (`0x082D` C2S):** Client sets `*(u32*)(DAT_140c65908 + 4) = 0` (`IsStoreReady() == false`) and sends `{language_id}`.
2. **Header (`0x0988` S2C -> `FUN_14044c170`):**
   - Calls `FUN_14044dcc0(mgr)` (destroys previous categories, offer groups, offers, packages, and link mappings).
   - Sets **`*(u8*)(mgr + 0x08) = 1`** (`in_catalog_build` gate).
   - Stores `StoreCategoryEntry[]` (`mgr+0x48`), `3-bit real_currency` (`mgr+0x30`: `0=USD, 1=GBP, 2=EUR`), and `StoreVirtualCurrencyPackage[]` (`mgr+0x38`).
3. **Offers (`0x098B` S2C -> `FUN_14044b750`, `1..N` messages):**
   - **Ignored unless `*(u8*)(mgr + 0x08) != 0`!**
   - Appends `StoreOfferGroup`s (`mgr+0x58`) and their `StoreOffer`s (`mgr+0x68`). Because `0x098B` appends rather than wiping, large catalogs (~1,760 offer groups) can be split across multiple `0x098B` packets (e.g. 200 groups per packet) to keep individual `0x038C` frames small.
4. **Ready (`0x0987` S2C -> inline in `FUN_14044b630` at `0x14044b67f`):**
   - Sets `*(u8*)(mgr + 0x08) = 0`.
   - Calls `FUN_14044cff0(mgr)`: links every `StoreCategoryEntry` under its `parent_id`, attaches `StoreOfferGroup`s to their `category_ids`, and extracts the visible sidebar tree from root **`26` on Live** (`(*(u8*)(*(u64*)(DAT_140c635f0 + 0x16e8) + 4) & 1) == 0`) or **`51` on PTR** (`!= 0`). Categories can nest **at most 2 visible levels deep** under root `26`/`51`: primary (`parent_id = 26`/`51`, `b_displayable = 1`) and sub-categories (`parent_id = primary_id`, `b_displayable = 1`). Any category whose `offers` AND child categories are both empty is hidden by `Storefront.lua:709`.
   - Calls `FUN_14044d450(mgr)`: resolves every `StoreLink.tbl` row (`1..21`) and every `AccountItem.tbl` auto-link (`20 + row_index`) to either a live `category_id` or the lowest-ID offer containing `accountItemId`, populating `IsLinkValid(id)`.
   - Calls `FUN_14044da90(mgr)`: schedules `FUN_14044e0d0` for the earliest offer/discount `FILETIME`.
   - Sets **`*(u32*)(DAT_140c65908 + 4) = 1`** (**`StorefrontLib.IsStoreReady()` is now `true`!**) and **`*DAT_140c65908 = 0`** (`IsStoreCatalogDirty() == false`).
   - Calls `FUN_14044dbd0(mgr)`: fires `"StoreCatalogReady"` and `"StoreLinksRefresh"` on ProtectedAddons, normal world addons, and pregame addons.
   - Calls `FUN_14044e4b0(mgr)`: optionally fetches external HTTP `data.json` banner announcements if configured (`Storefront.lua` works cleanly with `0` announcements when no HTTP banner server exists).

### 3.2 Special Hardcoded Category IDs in `WildStar64.exe`

| Category ID | Live / PTR | Client Function | Meaning & Rules |
|---|---|---|---|
| **`26` / `51`** | `26` Live, `51` PTR | `FUN_14044cff0` | **Root catalog container** (`parent_id = 0`, `b_displayable = 0`). Every left-sidebar primary category MUST set `parent_id = 26` (or `51` if PTR flag is set). |
| **`76` / `77`** | `76` Live, `77` PTR | `FUN_1404ee6b0` (`GameFormula[1320]`) | **Featured Offers** (`parent_id = 0`, `b_displayable = 0`). `StorefrontLib.GetFeaturedOffers()` returns offer groups placed in `76`/`77`. |
| **`166`** (`0xA6`) | Both | `FUN_1404ed920`, `FUN_1404ef650` | **Cosmic Rewards / Loyalty store** (`b_displayable = 0`). Prices `base_prices[1]` in **`Loyalty = 8`** instead of `Omnibits = 6`; read by `StorefrontLib.GetLoyaltyOffers()`. |
| **`214`** (`0xD6`) | Both | `FUN_1404ed920`, `FUN_1404ee7b0` | **Signature-Members-Only Goods** (`kSignatureGoodsCategoryId`). Stamps `nRequiredTier = 1` on every offer inside it on NA/EU (`gmode == 0`)! |
| **`216`** (`0xD8`) | Both | `FUN_1404ed920`, `FUN_1404ef460` | **NCoin -> ProtoBucks Top-Up Offers** (`b_displayable = 0`). Prices `base_prices[0]` in **`NCoins = 7`** instead of `ProtoBucks = 11`; read by `StorefrontLib.GetCurrencyTopUpOffers(11)` (`AddFunds.lua`). |

### 3.3 Self Purchase (`0x082A`), Gift/Alt Purchase (`0x0828`), VC Packages (`0x082C`/`0x0825`), & History (`0x082E`)

1. **Self Purchase (`StorefrontLib.PurchaseOffer` `FUN_1404f0fb0` -> `FUN_140450720` -> C2S `0x082A`):**
   - Sends `StorePurchaseOfferCore` (`offer_id`, `currency_type`, `unit_price`, `language_id`, `category_id`, `buyer`, `quantity`) on selector `19`.
   - Server validates offer, expiration, `AccountItem.entitlementIdPurchase` (`reqEnt`: row `2186` requires `63`), `AccountItem.prerequisiteId`, and `unit_price`, deducts `unit_price * quantity` from `currency_type`, grants the `StoreOfferItem`s (`GameItem` -> `0x0976` pending escrow or `0x0975` bound / immediate currency/entitlement; `Subscription` -> live Signature upgrade), sends **`0x0967`** (or 2-packet nudge if `0` price), and sends **`0x098C {success = 1, error_code = 0}`**.
2. **Gift to Friend or Alt Character (`StorefrontLib.GiftOffer` `FUN_1404f1110` -> `FUN_1404507e0` -> C2S `0x0828`):**
   - Sent on selector **`11`** (`FUN_140016010`, world only).
   - `Storefront.lua:1998-2009` supports three gift modes:
     - **Alt on same account:** `recipient = {0, 0}`, `recipient_character_name = altName`.
     - **Character friend:** `recipient = {0, 0}`, `recipient_character_name = friendCharName`.
     - **Account friend:** `recipient = {0, friendId}` (from `FriendshipLib`), `recipient_character_name = L""`.
   - Note: `Storefront.lua` blocks gifting when `currency_type == 6` (`Omnibits`), `offer.item_count != 1`, `offer.items[0].item_type != 0` (`GameItem`), or `(AccountItem.flags & 0x1) != 0` (`canGift == false`).
   - Server deducts currency (`0x0967`), delivers an `AccountPendingItemRecord` (`0x0976`) to the recipient's escrow (`can_return_flag = 1`, `gifter_identity = buyer`, `gift_return_deadline_filetime`), and answers the buyer with **`0x098D {success = 1, error_code = 0}`**.
3. **Real-Money Virtual Currency Packages (`AddFunds.lua` -> `0x082C` -> `0x0991` -> `0x0825` -> `0x0990`):**
   - Only shown when `0x0988` includes `package_count > 0` (set `package_count = 0` on test servers that do not process real-money credit cards, or populate mock `0.00` USD packages!).
   - Clicking a package sends `0x082C` (`package_id`, `real_currency`, `real_price`, `locale_tag`, `character_id`, `payment_type = 1`).
   - Server replies with `0x0991` (`success = 1`, `error_code = 0`, 5 legal URLs — pass `L"null"` to hide each legal link checkbox, `card_display`, `order_token`, `subtotal`, `tax`, `total`, `redirect_url`).
   - Clicking Confirm sends `0x0825` (`3 x i32` timezone offsets, `order_token`, `locale_tag`); server grants `ProtoBucks` via `0x0967` and replies with `0x0990 {success = 1, error_code = 0}`.
4. **Purchase History (`History.lua` -> `0x082E` -> `0x098E`):**
   - Opening the History page sends 0-bit `0x082E`; server replies with `0x098E {count, StoreHistoryEntry[count]}` (empty `{count = 0}` is valid and clears the `"Loading..."` state).

---

## 4. Seeding the Full Store Deterministically from Client `.tbl` Data (Zero Retail Captures)

### 4.1 Which `.tbl` Rows Are Storefront Products?

`AccountItem.tbl` contains **2,219 rows** (`ID` `1..3145`):
- **1,760 rows have `storeDisplayInfoId != 0`** (referencing `992` distinct rows of `StoreDisplayInfo.tbl`'s `1,023` total rows). **Every single one of these 1,760 rows is a Storefront-displayable product** (`FUN_14044ad50` registers `AccountItem`s with `storeDisplayInfoId != 0` into the Storefront display/keyword index!).
- **459 rows have `storeDisplayInfoId == 0`**: internal non-catalog grants (lockbox gacha drops `creature2DisplayGroupIdGacha != 0` [170 rows], collector's/box/promo entitlements [43 rows], raw currency backing items such as `85` OmniBits, `579` NCoin, `125` Loyalty, `769` ProtoBucks).
  - **One exception to include if enabling NCoin -> ProtoBucks conversion (`AddFunds.lua`):** `AccountItem` **`769`** (`accountCurrencyEnum = 11` ProtoBucks, `accountCurrencyAmount = 1`) has `storeDisplayInfoId = 0`, so give its `StoreOfferGroup` in category `216` an explicit `name = L"Protobucks"` and `display_info_override = 18` (or any coin `StoreDisplayInfo`) with `OfferItem {type = 0, account_item_id = 769, count = N}` and `purchase_result_display_type = 1` (`CurrencyTopUp`).
- **31 unreferenced `StoreDisplayInfo.tbl` rows** (`1023 - 992 = 31`, omitting row `1` `'Test'`) are **bundle / subscription display overrides** (`display_info_override` on `StoreOfferGroup`), notably **`139` `'Signature Status'`** and **`1489..1494` `'Prepaid Signature - 60/90/180 Days'`**.

### 4.2 Deduplicating / Grouping Variants Among the 1,760 `AccountItem` Rows

Several `AccountItem` rows share the same `storeDisplayInfoId` because retail sold stack/flag variants under one `StoreOfferGroup`:
- Example: `StoreDisplayInfo` `18` (`'Service Tokens'`) is shared by `AccountItem`s `249` (`x30`), `250` (`x140`, `upsell='ServiceTokens'`), `251` (`x300`), `2119` (`x500`), plus `flags=0x1` non-giftable clones `2146..2148, 2704`.
- Example: Sky/Ground Remodels (`230..238`, `flags=0x0` single-character) vs (`815..822`, `flags=0x2` `multiRedeem` account-wide!).
- **Clean seeding rule:**
  - Group `AccountItem`s that share `(storeDisplayInfoId, flags & 0x2)` (or keep only the giftable `flags=0x0` / `multiRedeem` `flags=0x2` row when an identical `flags=0x1` non-giftable duplicate exists for Loyalty/China) into a single `StoreOfferGroup` (`display_info_override = storeDisplayInfoId`), emitting one `StoreOffer` per stack size (`variant_name = L"x30"`, `L"x140"`, etc., or `L"Account-Wide"` when `(flags & 0x2) != 0`).
  - Or, simplest 1-to-1 seeding: emit 1 `StoreOfferGroup` (`1` `StoreOffer`) per `AccountItem` (`offer_group_id = accountItem.ID`, `offer_id = accountItem.ID`), skipping exact `(item2Id, entitlementId, accountCurrencyEnum, accountCurrencyAmount)` duplicates that only differ by `flags & 0x1`.

### 4.3 Exact Column-Level Recipe for Name, Description, Icon, 3D Preview, Flags, & Contents

| Catalog Property | Exact Client Resolution (`WildStar64.exe`) & `.tbl` Columns |
|---|---|
| **Offer Group Name** | **You can send `StoreOfferGroup.name = L""` for all 1,760 items!** When `StoreOfferGroup.name` is empty, `FUN_1404ed920` automatically looks up `StoreDisplayInfo[sdi_id].localizedTextIdName` (`+0x10`) in the client's own active `<locale>.bin` (`'XETL'` v4)! Verified across `en-US.bin`: **1,760 / 1,760 (`100%`)** of `storeDisplayInfoId != 0` rows have a non-empty `StoreDisplayInfo.localizedTextIdName`! (If the server wants explicit localized names, look up `StoreDisplayInfo.localizedTextIdName` in `<locale>.bin` keyed by `0x082D.language_id`.) |
| **Offer Description** | `FUN_1404ed920` does **not** auto-populate description from `.tbl` when `StoreOfferGroup.description == L""`. Populate `StoreOfferGroup.description` from:<br>1. If `AccountItem.item2Id != 0` and `Item2[item2Id].localizedTextIdTooltip != 0` (`+0x0b4`): string from `<locale>.bin` (`267` rows, e.g. bags, flasks, dyes, lockbox keys, toys).<br>2. Else if `AccountItem.entitlementId != 0` and `Entitlement[entitlementId].localizedTextIdDescription != 0`: string from `<locale>.bin` (`12` rows: bank/character/costume/decor/auction/commodity/satchel/realm-bank slot unlocks + Chua Warrior / Aurin Engineer).<br>3. Else if `AccountItem.genericUnlockSetId != 0` or `Item2.genericUnlockSetId != 0` (`+0x078`): `GenericUnlockEntry.localizedTextIdDescription` (`+0x04`).<br>4. Else `L""` (for pure cosmetics/decor/mounts, `Storefront.lua` renders the interactive 3D `ModelWindow` + item tooltip link cleanly with an empty description). |
| **2D Icon & 3D Preview (`StoreDisplayInfo.tbl`)** | Driven **100% client-side** from `StoreDisplayInfo.tbl` (`FUN_1404ed920` + `Storefront.lua:UpdateModelWindow`):<br>• `displayType = 1` (`Item`, `345` SDI rows): `displayValue` = `Item2.tbl` ID -> 2D icon `Item2.buttonIcon` (`+0x0c0`) or `AccountItem.buttonIcon` (`+0x28`), plus item link tooltip.<br>• `displayType = 2` (`Decor`, `485` SDI rows): `displayValue` = `HousingDecorInfo.tbl` ID -> 3D asset via `HousingDecorInfo.creature2IdActiveProp` (`+0x20`) / `hookAssetId` (`+0x14`) / `altPreviewAsset` (`+0x30`).<br>• `displayType = 3` (`CostumeItem`, `65` SDI rows): `displayValue` = `Item2.tbl` ID -> 3D player paperdoll wearing `Item2.itemDisplayId` (`+0x028`).<br>• `displayType = 4` (`Mount`, `121` SDI rows): `displayValue` = `Item2.tbl` ID -> 3D mount model (`Spell4` effect `0x24`) or hoverboard/ground mount flair preview (`Item2Type` `368..374`).<br>• `displayType = 5` (`CostumeSet`, `6` SDI rows): `displayValue` = `GenericUnlockSet.tbl` ID -> full multi-piece costume set on 3D paperdoll (`GenericUnlockEntryId00..05`).<br>• Camera preset comes from `StoreDisplayInfo.modelCameraId` -> `ModelCamera.tbl` (`5 = Paperdoll`, `1 = Portrait`, `55 = Weapon_Sword2H`). |
| **Search Keywords** | Driven **100% client-side** from `StoreKeyword.tbl` (`1,299` rows: `storeDisplayInfoId` -> `keyword` strings loaded into `mgr+0x20` by `FUN_14044ad50`, searched by `StorefrontLib.FindOffersBySearch` `FUN_1404ee980`). Zero wire data needed! |
| **What Each `AccountItem` Grants (`AccountItem.tbl`)** | Across all `1,760` store `AccountItem` rows:<br>1. **`item2Id != 0` (`1,728` rows):** grants `Item2.tbl` item (`6` of these also have `creature2DisplayGroupIdGacha != 0` lockbox preview).<br>2. **`entitlementId != 0` (`12` rows):** grants `entitlementCount` (`+0x10`) of `Entitlement.tbl` ID (`+0x0c`):<br>   • **`entitlementScopeEnum == 2` (Account-wide, `10` rows):** `78` (`ent 3 x1` Costume Slot), `79` (`ent 23 x50` Auction Slots), `81` (`ent 25 x50` Commodity Orders), `86` (`ent 26 x500` Decor Slots), `133` (`ent 12 x1` Character Slot), `210` (`ent 36 x100` Holo-Wardrobe Slots), `2184` (`ent 61 x1` Chua Warrior), `2185` (`ent 62 x1` Aurin Engineer), `3084` (`ent 74 x1` Shared Realm Bank Unlock), `3085` (`ent 75 x1` Shared Realm Bank Slots).<br>   • **`entitlementScopeEnum == 1` (Character-scoped, `2` rows):** `93` (`ent 27 x1` Extra Bank Slot), `2584` (`ent 71 x250` Extra Supply Satchel Stack).<br>3. **`accountCurrencyEnum != 0` (`20` rows):** grants `accountCurrencyAmount` (`u64` at `+0x20`) of `AccountCurrencyType.tbl` ID (`+0x1c`): `30` (`2 RealmTransfer x1`), `31` (`3 CharacterRename x1`), `2186` (`13 CharacterBoost x1`), `249..251, 2119, 2146..2148, 2704` (`9 ServiceToken x30/140/300/500`), `432..434, 535, 770, 828, 2072, 2149, 2232` (`5 FortuneCoin x1/3/9/27`). |
| **`AccountItem.flags` (`+0x04`)** | • **Bit 0 (`0x1`, `101` store rows):** `nonGiftable` (`FUN_1404e2a00` sets `canGift = (flags & 1) == 0`).<br>• **Bit 1 (`0x2`, `428` store rows):** `multiRedeem` (`FUN_1404e2a00` sets `multiRedeem = (flags >> 1) & 1`): once claimed to Bound Account Inventory (`mgr+0x68`), **every character on the account can `TakeAccountItem` (`0x0839`) once** (server keeps the `AccountItemRecord` in `mgr+0x68` instead of sending `0x097C`, and tracks per-character redemption!). |
| **Eligibility Gates** | • `AccountItem.prerequisiteId` (`+0x30`): client checks `Prerequisite.tbl` (e.g. max bank/character/costume/decor/realm-bank slot cap) -> sets `canClaim` / `canPurchase`.<br>• `AccountItem.entitlementIdPurchase` (`+0x4c`): nonzero only on row `2186` (`Character Boost Token`, requires entitlement `63`). |

### 4.4 `StoreLink.tbl` (`20` Rows) & `AccountItem.storeIdentifierUpsell` Deep-Links (`FUN_14044d450`)

For **every** in-game upsell button (Inventory Bank/Satchel, Holo-Wardrobe, Character Select, Housing Sky/Ground/Decor, Lockboxes, Madam Fay's Fortunes, Auction/Commodities) to light up (`IsLinkValid == true`) and jump straight to the right category or offer (`OpenLink`), the catalog's categories and offers must cover all 20 `StoreLink.tbl` rows and the `storeIdentifierUpsell` `AccountItem`s:

| `StoreLink` ID | `CodeEnumStoreLink` | Live `categoryData` | PTR `categoryDataPTR` | `accountItemId` | Target |
|---|---|---|---|---|---|
| `-1` | `Signature` | *(hardcoded)* | *(hardcoded)* | — | Opens `Signature.lua` (`IsLinkValid(-1)` always `true`). |
| `1` | `Pets` | **`78`** | `83` | `0` | Category `78` (`Companion Pets`). |
| `2` | `BankSlots` | `0` | `0` | **`93`** | Offer granting `AccountItem` `93` (`Extra Bank Slot`). |
| `3` | `CostumeSlots` | `0` | `0` | **`78`** | Offer granting `AccountItem` `78` (`Costume Slot Unlock`). |
| `4` | `HoloWardrobeSlots` | `0` | `0` | **`210`** | Offer granting `AccountItem` `210` (`Costume Display Unlock`). |
| `5` | `ServiceTokens` | `0` | `0` | **`250`** | Offer granting `AccountItem` `250` (`Service Tokens x140`). |
| `6` | `MysticShiny` | `0` | `0` | **`433`** | Offer granting `AccountItem` `433` (`Fortune Coins x3`). |
| `7` | `ExtraDecor` | `0` | `0` | **`86`** | Offer granting `AccountItem` `86` (`Extra Decor Slots`). |
| `8` | `ExtraAuctionsAndBids` | `0` | `0` | **`79`** | Offer granting `AccountItem` `79` (`Auction House Slot Unlock`). |
| `9` | `ExtraCommodityOrders` | `0` | `0` | **`81`** | Offer granting `AccountItem` `81` (`Commodities Slot Unlock`). |
| `10` | `Mounts` | **`31`** | `59` | `0` | Category `31` (`Mounts`). |
| `11` | `Dyes` | **`39`** | `56` | `0` | Category `39` (`Dyes`). |
| `13` | `FriendsOfRotostar` | **`134`** | `0` | `0` | Category `134` (`Bundles` / `Protostar`). |
| `14` | `CharacterSlot` | `0` | `0` | **`133`** | Offer granting `AccountItem` `133` (`Character Slot Unlock`). |
| `15` | `ChuaWarrior` | `0` | `0` | **`2184`** | Offer granting `AccountItem` `2184` (`Chua Warrior`). |
| `16` | `AurinEngineer` | `0` | `0` | **`2185`** | Offer granting `AccountItem` `2185` (`Aurin Engineer`). |
| `17` | `PromotionToken` | `0` | `0` | **`2186`** | Offer granting `AccountItem` `2186` (`Character Boost Token`). |
| `18` | `LockboxKey` | `0` | `0` | **`248`** | Offer granting `AccountItem` `248` (`Lockbox Key`). |
| `19` | `SignatureBundles` | **`206`** | `206` | `0` | Category `206` (**place Free Signature here!**). |
| `20` | `UnlockRealmBank` | `0` | `0` | **`3084`** | Offer granting `AccountItem` `3084` (`Shared Realm Bank Unlock`). |
| `21` | `RealmBankSlots` | `0` | `0` | **`3085`** | Offer granting `AccountItem` `3085` (`Shared Realm Bank Expansion`). |

In addition, `FUN_14044ad50` registers every `AccountItem.storeIdentifierUpsell` (`+0x40`) as `StorefrontLib.CodeEnumStoreLink.<storeIdentifierUpsell> = 20 + row_index` (e.g. `Sky_FallingIntoTheSun` -> `230`/`815`, `Ground_Asteroid` -> `236`/`820`, `Plug_HauntedHouse` -> `602`/`813`, `ExtraSupplyItemStack` -> `2584`). As long as those `AccountItem`s exist in any `StoreOffer` in `0x098B`, `FUN_14044d450` automatically links them!

### 4.5 Deterministic Category Tree Mapping (`0x0988` + `0x098B`)

Because category rows themselves arrive on the wire in `0x0988` (not from a `.tbl`), build the category tree using the exact `StoreLink` / `GameFormula` IDs above under root **`26`** (Live):

| `category_id` | `parent_id` | `prio` | `disp` | Name | Deterministic Rule for `AccountItem` (`storeDisplayInfoId != 0`) |
|---|---|---|---|---|---|
| `26` | `0` | `0` | `0` | `L"Root"` | *(Root container; no direct offers)* |
| `76` | `0` | `0` | `0` | `L"Featured"` | Free Signature (`offer_group_id = 1`, `prio = 1`) + curated highlights |
| `206` | `26` | `1` | `1` | `L"Signature Status"` | **Free Signature `Subscription` offer** (`StoreLink.SignatureBundles`) |
| `100` | `26` | `2` | `1` | `L"Services & Unlocks"` | `entitlementId != 0` (`12` rows) or `accountCurrencyEnum != 0` (`20` rows) or `item2Id == 74313` (`Lockbox Key`) |
| `31` | `26` | `3` | `1` | `L"Mounts"` | *(Parent for Mounts; or direct if flat — `StoreLink.Mounts = 31`)* |
| `310` | `31` | `1` | `1` | `L"Ground Mounts"` | `Item2.item2TypeId == 183` (`148` rows) |
| `311` | `31` | `2` | `1` | `L"Hoverboards"` | `Item2.item2TypeId == 367` (`90` rows) |
| `312` | `31` | `3` | `1` | `L"Mount Flair"` | `Item2.item2TypeId in {368, 369, 370, 372, 373, 374}` (`341` rows) |
| `78` | `26` | `4` | `1` | `L"Companion Pets"` | `Item2.item2FamilyId == 36` (`71` rows — `StoreLink.Pets = 78`) |
| `110` | `26` | `5` | `1` | `L"Costumes & Dyes"` | *(Parent)* |
| `111` | `110` | `1` | `1` | `L"Costume Pieces & Sets"` | `StoreDisplayInfo.displayType in {3, 5}` or `Item2.item2FamilyId == 26` (`265` rows) |
| `39` | `110` | `2` | `1` | `L"Dyes"` | `Item2.item2TypeId == 332` (`53` rows — `StoreLink.Dyes = 39`) |
| `120` | `26` | `6` | `1` | `L"Housing"` | *(Parent)* |
| `121` | `120` | `1` | `1` | `L"Decor"` | `StoreDisplayInfo.displayType == 2` or `(Item2.item2FamilyId == 20 and item2TypeId == 155)` (`545` rows) |
| `122` | `120` | `2` | `1` | `L"Sky, Ground & FABkits"` | `Item2.item2FamilyId == 20 and item2TypeId != 155` (`27` rows) |
| `134` | `26` | `7` | `1` | `L"Consumables, Toys & Bags"` | All remaining `storeDisplayInfoId != 0` rows (`Item2Family` `5, 15, 16, 18, 25, 28, 32, 40`: flasks, XP potions, bags, toys, loot bags — `StoreLink.FriendsOfRotostar = 134`) |
| `216` | `0` | `0` | `0` | `L"Protobucks Top-Up"` | *(Optional)* `AccountItem` `769` offers priced in `NCoins = 7` (`base_prices[0]`) |
| `166` | `0` | `0` | `0` | `L"Cosmic Rewards"` | *(Optional)* Offers priced in `Loyalty = 8` (`base_prices[1]`) |

*(Note: For pure store testing where everything should be free to test accounts, every seeded `StoreOffer` can use the same `base_prices = [100.0f, 100.0f]` + `100%` `StoreOfferDiscount` `discounted_price = 0.0f` recipe as Signature, OR test accounts can be granted e.g. `100,000` `ProtoBucks (11)` and `100,000` `Omnibits (6)` via `0x0966` while keeping Signature `0`-priced via its `100%` discount!)*

---

## 5. Currencies & Balances

### 5.1 Which Currencies Can Storefront Offers Be Priced In?

In `StorefrontLib.GetOfferInfo` (`FUN_1404ed920`, `0x1404edba0..0x1404edd75`), every `Money` object created for `tPrices.tPremium` and `tPrices.tAlternative` calls **`FUN_14056fc40(L, accountCurrencyEnum)`** (`Money:SetAccountCurrencyType`), **never** `Money:SetAltType` (`CurrencyType.tbl`).

| Slot in `StoreOffer.base_prices` | Normal Categories (NA/EU `gmode == 0`) | Category `216` (`TopUp`) | Category `166` (`Loyalty`) | China (`gmode == 1`) |
|---|---|---|---|---|
| **`base_prices[0]` (`tPremium`)** | **`11` (`ProtoBucks`)** | **`7` (`NCoins`)** | *(leave `0.0f`)* | **`12` (`Giant Point`)** |
| **`base_prices[1]` (`tAlternative`)** | **`6` (`Omnibits`)** | *(leave `0.0f`)* | **`8` (`Loyalty` / Cosmic Point)** | **`6` (`Omnibits`)** |

**Why character `Credits` (`CurrencyType.tbl` ID `1`) CANNOT price a Storefront offer:**
- Character `Credits` (copper/silver/gold/platinum, stored at `player_unit + 0x1a0`) is a character `Money.CodeEnumCurrencyType` (`CurrencyType.tbl` ID `1`), whereas Storefront wire fields (`StoreOfferDiscount.currency_type`, `0x082A.currency_type`, `FUN_14056fc40`) are strictly 5-bit **`AccountCurrencyType.tbl` IDs** (`AccountItemLib.CodeEnumAccountCurrency`). `AccountCurrencyType` ID `1` is **`C.R.E.D.D.`**, not Credits!

### 5.2 How Account Currency Balances Arrive and Display

| `AccountCurrencyType` ID | Enum Name (`0x140c34eb0`) | Display Name (`en-US.bin`) | How Client Learns Balance (`FUN_1404e32f0` -> `FUN_140004140`) |
|---|---|---|---|
| `1` | `CREDD` | `C.R.E.D.D.` | **Counted from bound `AccountItem`s** in `mgr+0x68` (`0x096D` / `0x0975` / `0x097C`); **skipped** by `0x0966` (`FUN_140005600`)! |
| `2` | `RealmTransfer` | `Realm Transfer` | **Counted from bound `AccountItem`s** (`AccountItem` `30`) in `mgr+0x68`; **skipped** by `0x0966`. |
| `3` | `NameChange` | `Character Rename Token` | **Counted from bound `AccountItem`s** (`AccountItem` `31`) in `mgr+0x68`; **skipped** by `0x0966`. |
| `5` | `MysticShiny` | `Fortune Coin` | `0x0966` (`AccountCurrencyList`) & `0x0967` (`AccountCurrencyUpdate`). |
| **`6`** | **`Omnibits`** | **`OmniBits`** | **`0x0966` & `0x0967`** (shown in Storefront bottom bar & Inventory). |
| **`7`** | **`NCoins`** | **`NCoin`** | **`0x0966` & `0x0967`** (shown in `AddFunds.lua` for `216` conversion). |
| **`8`** | **`Loyalty`** | **`Cosmic Reward Point`** | **`0x0966` & `0x0967`** (Cosmic Tier progress uses `AccountTier` / `Loyalty.lua`). |
| `9` | `ServiceToken` | `Service Token` | `0x0966` & `0x0967` (used for rune/dye/holo-wardrobe service costs). |
| **`11`** | **`ProtoBucks`** | **`Protobucks`** | **`0x0966` & `0x0967`** (primary Storefront premium currency on NA/EU). |
| `12` | *(China VC)* | `Giant Point` | `0x0966` & `0x0967` (primary Storefront premium currency when `gmode == 1`). |
| `13` | `PromotionToken` | `Character Boost Token` | `0x0966` & `0x0967` (consumed on Character Select level-50 boost). |
| `14` | `PromissoryNote` | `Protostar Promissory Note` | `0x0966` & `0x0967`. |
| `15..18` | `PrimalEssenceRed/Blue/Green/Purple` | `Crimson/Cobalt/Viridian/Violet Essence` | `0x0966` & `0x0967` (Primal Matrix essences). |

---

## 6. Post-Purchase Account Inventory & Claiming Flow

### 6.1 Two-Stage Account Inventory Architecture (`DAT_140c658c8`)

`AccountInventory.lua` has two item lists:
1. **Escrow / Pending Items (`mgr+0x38`, read by `AccountItemLib.GetPendingAccountItemGroups()` `FUN_1404e2120`):**
   - Newly purchased giftable `GameItem` offers (and gifts received from friends) land here via **`0x0976 AccountPendingItemAdd`** (at purchase time) and **`0x0979 AccountPendingItemsList`** (at login/world entry).
   - **CRITICAL:** `AccountPendingItemRecord.group_id` (`wstring`) **MUST be non-empty** (e.g. `"1001"`). In `FUN_140005bf0`, an empty `group_id` routes the item into `mgr+0x28` (`GetPendingAccountSingleItems`), which `AccountInventory.lua` **never queries or displays**! Multiple `AccountPendingItemRecord`s sharing the same `group_id` appear as a single bundle box in Escrow.
   - From Escrow, the player can:
     - **Claim to Account (`0x0233 ClaimPendingItemGroup {group_id}`):** binds the item(s) to the account (`0x097D` removes the pending group; then either grants account-wide entitlements/currencies immediately OR sends **`0x0975 AccountItemAdd`** to move item/character-granting `AccountItem`s into Bound Account Inventory `mgr+0x68`, followed by **`0x0970 {ClaimPendingItemGroup = 2, Ok = 0}`**).
     - **Gift to Friend (`0x03F1` account friend / `0x03F2` character friend):** removes from sender via `0x097D` + `0x0970 {GiftItem = 4, Ok = 0}` and pushes `0x0976` to recipient (`can_return_flag = 1`).
     - **Return Gift (`0x07C6 ReturnPendingGift {group_id}`):** when `can_return_flag != 0`, removes via `0x097D` + `0x0970 {ReturnPendingItemGroup = 3, Ok = 0}` and returns the pending group to the original gifter.
2. **Bound Account Items (`mgr+0x68`, read by `AccountItemLib.GetAccountItems()` `FUN_1404e3e10`):**
   - Populated at login/world entry by **`0x096D AccountItemList`** and incrementally by **`0x0975 AccountItemAdd`**.
   - Non-giftable purchases (`AccountItem.flags & 0x1 != 0`, or bought with `Omnibits = 6`) can either go straight to Bound `mgr+0x68` via `0x0975` (skipping Escrow) — or, if they only grant an account-wide currency (`5, 9, 11, 13`) or account-wide entitlement (`entitlementScopeEnum == 2`), be applied immediately (`0x0967` / `0x0973`) if `purchase_result_display_type == 1`, or placed in Escrow/Bound so the player sees and claims them in `AccountInventory`.
   - Selecting a bound item and clicking **Claim** calls `AccountItemLib.TakeAccountItem(index)` -> **`0x0839 TakeAccountItem {u64 guid}`** (selector `11`).

### 6.2 `0x0839 TakeAccountItem` Server Resolution Rules (and `UpdateInventory` Promise Gotcha!)

In `AccountInventory.lua:215-219`, the operation-result handler checks whether the operation is `TakeItem`: if so, it defers `RefreshInventoryElements()` behind a promise awaiting the `"UpdateInventory"` game event, whereas all other account operations refresh the inventory UI immediately (matching the server delivery rules below).
When the player sends **`0x0839 TakeAccountItem {guid}`** for a bound `AccountItemRecord`:
1. **If `AccountItem.item2Id != 0` (`1,728` store rows):**
   - Deliver the `Item2` item into the active character's inventory bag via **`0x0111 ItemAdd`** (which fires `"UpdateInventory"`, resolving `AccountInventory.lua`'s promise!).
   - If `(AccountItem.flags & 0x2) == 0` (single-redeem): remove the bound record via **`0x097C AccountItemRemove {guid}`**.
   - If `(AccountItem.flags & 0x2) != 0` (`multiRedeem`, `428` rows): **keep** the bound record on the account for alt characters, mark it redeemed for this character in the DB (and/or omit it from `0x096D` on characters that already took it if single-take-per-character, or start `accountItemCooldownGroupId` via **`0x0974 AccountItemCooldownUpdate`** if repeatable on cooldown!).
   - Send **`0x0970 AccountOperationResults {operation_type = 5 (TakeItem), result_code = 0 (Ok)}`**.
2. **If `AccountItem.entitlementId != 0` (`12` store rows) or `accountCurrencyEnum != 0` (`20` store rows):**
   - Apply the entitlement (`0x0973` if `entitlementScopeEnum == 2` account-wide; `0x0918` if `entitlementScopeEnum == 1` character-scoped, plus updated `0x092C RewardProperties` e.g. `13 BankBagSlots` for `AccountItem` `93`!) or account currency (`0x0967`), remove via `0x097C {guid}`, and send `0x0970 {5, 0}`.
   - *(Tip: Applying `entitlementScopeEnum == 2` and `accountCurrencyEnum in {5, 9, 13}` directly when `0x0233 ClaimPendingItemGroup` is sent — rather than creating a bound `0x0975` intermediate step — matches `ClaimPendingItemGroup` (`eOperationType == 2`), so `AccountInventory.lua` calls `RefreshInventoryElements()` immediately without waiting for `"UpdateInventory"`!)*
3. **If redeeming C.R.E.D.D. (`0x0770 RedeemCREDD`):**
   - Consumes one bound `AccountItem` with `accountCurrencyEnum == 1` (`0x097C {guid}`), sends `0x097B` (`CREDDRedeemResult` `0`), sends `0x0970 {RedeemCREDD = 9, Ok = 0}`, and runs the same live Signature upgrade (`0x092C` + `0x097F {1}` + `0x0973 {22, 1}`).

### 6.3 `AccountItemLib.CodeEnumAccountOperation` & `CodeEnumAccountOperationResult` (`0x0970`)

Registered by `FUN_1404e7160` (`0x140c34fb0` and `0x140c35070`):

| `operation_type` | `CodeEnumAccountOperation` | `result_code` | `CodeEnumAccountOperationResult` |
|---|---|---|---|
| `0` | `MTXPurchase` | `0` | `Ok` |
| `1` | `ClaimPendingSingleItem` | `1` | `GenericFail` |
| `2` | `ClaimPendingItemGroup` | `2` | `DBError` |
| `3` | `ReturnPendingItemGroup` | `3` | `InvalidOffer` |
| `4` | `GiftItem` | `4` | `InvalidPrice` |
| `5` | `TakeItem` | `5` | `NotEnoughCurrency` |
| `6` | `SellCREDD` | `6` | `NeedTransaction` |
| `7` | `BuyCREDD` | `7` | `InvalidAccountItem` |
| `8` | `CancelCREDDOrder` | `8` | `InvalidPendingItem` |
| `9` | `RedeemCREDD` | `9` | `InvalidInventoryItem` |
| `10` | `RedeemCoupon` | `10` | `NoConnection` |
| `11` | `PrimalMatrixUpgrade` | `11` | `NoCharacter` |
| | | `12` | `AlreadyClaimed` |
| | | `13` | `MaxEntitlementCount` |
| | | `14` | `NoRegift` |
| | | `15` | `NoGiftingOmniBits` |
| | | `16` | `InvalidFriend` |
| | | `17` | `InvalidCoupon` |
| | | `18` | `CannotReturn` |
| | | `19` | `Prereq` |
| | | `20` | `CREDDExchangeNotLoaded` |
| | | `21` | `NoCREDD` |
| | | `22` | `NoMatchingOrder` |
| | | `23` | `InvalidCREDDOrder` |
| | | `24` | `Cooldown` |
| | | `25` | `MissingEntitlement` |

---

## 7. Confidence & What Remains Unproven from Static Client Analysis Alone

- **High confidence (100% verified from `WildStar64.exe` machine code, `.tbl` rows, `en-US.bin`, and stock Lua):**
  - Every wire bit width, field order, struct layout, channel selector (`19` vs `11`), and S2C/C2S handler across `0x0825..0x082E`, `0x0986..0x0991`, `0x0966..0x0980`, `0x0233`, `0x0839`, `0x03F1`, `0x03F2`, `0x07C6`, `0x0770`.
  - All five Free-Signature & catalog gotchas (`RedirectToSignatureOffer`, category `214` `nRequiredTier = 1` override, `base_prices > 0` + `100%` `StoreOfferDiscount`, `expiration_filetime` timer, and `0x0967` balance-change gate for `Promise.WhenAll`), plus live no-relog Signature activation (`0x092C` + `0x097F` + `0x0973`).
  - Exact `.tbl` column mappings across all `1,760` `storeDisplayInfoId != 0` `AccountItem.tbl` rows, `StoreDisplayInfo.tbl`, `StoreKeyword.tbl`, `StoreLink.tbl`, and `AccountCurrencyType.tbl`.
- **Unproven from the client binary alone (server design choices, no wire ambiguity):**
  - Retail's exact historical ProtoBuck / OmniBit price numbers and exact retail category names/hierarchy beyond the category IDs fixed in `StoreLink.tbl` (`31, 39, 78, 134, 206`), `GameFormula[1320]` (`76`/`77`), and C++ (`26`/`51`, `166`, `214`, `216`).
  - Exact chunk count retail used when splitting `0x098B` (client accepts `1..N` `0x098B` packets of any size within `0x038C` framing limits).
  - Unread fields on `AccountItemRecord` (`5-bit unknown_0c`, `1-bit unknown_10`), `AccountPendingItemRecord` (`u64 unknown_38`, trailing `recipient_identity`), `0x097D`/`0x097E` (`1-bit unknown_claimed_flag`), and `StoreVirtualCurrencyPackage` (`u32 bonus_or_flags`).
