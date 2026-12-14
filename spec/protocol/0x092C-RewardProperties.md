---
opcode: 0x092C
name: RewardProperties
direction: S2C
client_functions:
  read: FUN_140097800 (entry: FUN_1400acec0, header: FUN_1400ace10, modifier: FUN_1400acd60)
  dispatch: 0x1403ed64c (in FUN_1403ec6a0)
  handler: FUN_1403ab820
  uses: FUN_1403abfe0, FUN_1403abf30, FUN_1403ac060, FUN_1403abc00, FUN_1403aafe0, FUN_1403b4d60, FUN_1403b4dd0, FUN_1403b11b0, FUN_1403a6930, FUN_1403a69b0, FUN_1403b5040, FUN_1403b8dc0, FUN_140006ac0, FUN_14056a2b0, FUN_14062a5f0, FUN_1406d34c0, FUN_14074acc0, FUN_14074ada0, FUN_1403a6a40, FUN_14074ae30, FUN_1403a6ce0, FUN_1406f7d60, FUN_140587f10, FUN_14058e950, FUN_14069a980, FUN_14069aa30, FUN_140638ad0, FUN_1404e7500, FUN_1404e7820, FUN_1404e7f60, FUN_1404297c0, FUN_1406f8c80, FUN_1406f8cf0
status: derived
date: 2026-11-18
---

# 0x092C RewardProperties (S2C)

Upserts one or more evaluated `(property_id, object_id)` entries and their source modifier breakdowns into the player's live `RewardProperty` RB-tree at `world + 0x1bf8` (tree header at `world + 0x1c00`), and schedules the Lua `UpdateRewardProperties` event.

**Where in the flow:** **mandatory on every world entry** (`world + 0x1c00` lives on `CWorld`, so unlike [0x0968 AccountEntitlements](0x0968-AccountEntitlements.md) and [0x097F AccountTier](0x097F-AccountTier.md) it is destroyed on character switch/logout and is **never** auto-populated locally from `.tbl` files), and sent incrementally whenever an entitlement, Signature/VIP tier, buff, or reward rotation changes a character's effective `RewardProperty` values. **Required for mail attachments, player trading, guild bank, marketplace, inventory bags, and banking:** if `0x092C` is omitted on world entry, `14 Trading` (`FUN_1403a6930`), `12 TradeskillMatTrading` (`FUN_1403a69b0`), `13 BankSlots` (`FUN_1403b4d60`), and `26 BagSlots` (`FUN_1403b4dd0`) all read as `0`, blocking item tradeability/attachment (`FUN_14056a2b0`, `FUN_14062a5f0`, `FUN_1406d34c0`), P2P trading (`FUN_1403a6a40`), and equipping bags (`FUN_1403b11b0` error `0x1f`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `count` | number of `RewardPropertyEntry` elements (`+0x00`) |
| 1 | count x struct | RewardPropertyEntry[count] | `entries` | array at `*(+0x08)`, `0x20` bytes per element in memory; see [_STRUCTS.md](_STRUCTS.md) |

Each `RewardPropertyEntry` (`FUN_1400acec0`) contains:
1. `header` (`RewardPropertyHeader`, `FUN_1400ace10`):
   - `property_id` (`6` bits, `+0x00`): `RewardProperty.tbl` ID (`AccountItemLib.CodeEnumRewardProperty`, `1..39`).
   - `object_id` (`32` bits `u32`, `+0x04`): sub-key (`rewardPropertyData` in `RewardPropertyPremiumModifier.tbl`; `0` for global character properties such as `14 Trading`, `12 TradeskillMatTrading`, `13 BankSlots`, and `26 BagSlots`, or a specific currency/faction/track ID for scoped properties; exposed in Lua as `nObjectId`).
   - `value_type` (`2` bits, `+0x08`): `0..2` (`RewardProperty.tbl` `rewardModifierValueTypeEnum`; `3` is rejected with `0x80004005`):
     - `0` (`Additive` / `Multiplied`, `f32`) -> 32-bit `f32` (`FUN_140080c60`, default `1.0f` when absent),
     - `1` (`Discrete`, `i32`/`u32`) -> 32-bit integer (`FUN_14007ab50`, default `0` when absent),
     - `2` (`Multiplicative`, `f32`) -> 32-bit `f32` (`FUN_140080c60`, default `1.0f` when absent).
   - `value` (`32` bits, `+0x0c`): effective total value for `(property_id, object_id)`.
2. `modifier_count` (`8` bits `u8`, `+0x10`): number of breakdown records (`0` is valid whenever no breakdown tooltip inspects `tModifiers`).
3. `modifiers` (`RewardPropertyModifier[modifier_count]`, `FUN_1400acd60`):
   - `owner_type` (`4` bits, `+0x00`, `AccountItemLib.CodeEnumRewardModifierOwner`, Lua `eOwnerType`),
   - `owner_id` (`32` bits `u32`, `+0x04`, Lua `nOwnerId`),
   - `value_type` (`2` bits, `+0x08`, `0..2`),
   - `value` (`32` bits, `+0x0c`, Lua `nValue`).

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u8` / `u32` = 8/32-bit unsigned integer; `f32` = 32-bit IEEE float; nested `struct`s are in [_STRUCTS.md](_STRUCTS.md).

## Behaviour

- **RB-tree upsert (`FUN_1403ab820` at `0x1403ed64c`):**
  - `0x1403ed656` (`case 0x092C` in `FUN_1403ec6a0`) is the **sole writer** to `world + 0x1c00` in the entire client binary.
  - Keyed by the 64-bit pair `(int32 property_id, uint32 object_id)` (`FUN_1403ae0e0` at `node + 0x20` / `node + 0x24`).
  - Stores `{property_id, object_id, value_type, value}` at `node + 0x28..0x37` and copies the `modifier_count` 16-byte modifier records into `*(node + 0x38)` (`count` at `node + 0x40`).
  - Does **not** clear omitted `(property_id, object_id)` keys from `world + 0x1c00`: `0x092C` serves as both the initial full snapshot on world entry and incremental single-entry deltas later in the session.
- **Deferred Lua notification (`FUN_1404297c0`):**
  - Inserts every updated `(property_id, object_id)` key into the pending set at `*(world + 0x7340) + 0x17b0` and arms the UI notification callback (`+0x12c8`), firing `UpdateRewardProperties(tChanged)` where `tChanged` is an array of `{eRewardProperty = property_id, nObjectId = object_id}`.

### Direct C++ & Lua consumers of `world + 0x1bf8` / `world + 0x1c00`

- **`14` (`Trading`, `0x0E`, `object_id = 0`, `value_type = 1`, `FUN_1403a6930(world) != 0`):**
  - **Master C++ gate for mail attachments, item tradeability, guild bank right-click, and player trading.** Even though `Mail.lua:1483` (`GetPremiumSystem() == Hybrid or GetPlayerRewardProperty(Trading).nValue ~= 0`) evaluates `true` on standard NA/EU (`-gmode 0`, `Hybrid = 1`) clients and hides `wndAttachmentBlocker`, **C++ never checks `GetPremiumSystem()`** and enforces `FUN_1403a6930(world) != 0` at four separate call chains:
    1. **`Item:IsAlwaysTradeable()` / `Item:IsTradeableTo(unit)` (`FUN_14056a2b0` at `0x14056a2d2`):** returns `false` (`0`) for **all** non-account-bound items if `FUN_1403a6930(world) == 0`, causing `Mail.lua:1034, 1054, 1103` drag-and-drop / click-to-attach to reject every normal item with `91 Mail_CannotTransferItem` and `trading.lua:385` to reject item trades!
    2. **`BagWindow` right-click transfer (`FUN_1406d34c0` at `0x1406d3a2d`, `0x1406d3b4b`):** silently aborts right-click mail attachment (`*(world + 0x6644) == 0x44`) and guild/warparty bank transfer (`0x48` / `0x49`) when `FUN_1403a6930(world) == 0`.
    3. **`SendMail` with `>= 1` attachments (`FUN_14062a5f0` at `0x14062a6bb`):** blocks [0x0168 MailSendRequest](0x0168-MailSendRequest.md) from being sent (even for same-account `IsAccountTradeable()` items) and fires `"MailResult"` `158` (`Mail_CannotSendAttachments`) when `FUN_1403a6930(world) == 0`.
    4. **`P2PTrading` (`CanInitiateTrade` `FUN_14074acc0` at `0x14074ad1a`, `InitiateTrade` `FUN_14074ada0` -> `FUN_1403a6a40` at `0x1403a6a7c` [C2S `0x0192`], `AcceptInvite` `FUN_14074ae30` at `0x14074ae6c` [C2S `0x018C`]):** returns `false` / trade error `19` (`0x13`) if `FUN_1403a6930(world) == 0` (note: `trading.lua:350` also requires [0x0968](0x0968-AccountEntitlements.md) `{15, 1}` `EconomyParticipation`).
  - Under `Hybrid` (`premiumSystemEnum = 1`, `RewardPropertyPremiumModifier.tbl` row `60`, `flags = 0x1`), retail evaluates **`value = 1`** for both `tier = 0` (Free) and `tier = 1` (Signature). (Under China `VIP` `sys = 2`, row `63` grants `1` only at `tier >= 1`.)
- **`12` (`TradeskillMatTrading`, `0x0C`, `object_id = 0`, `value_type = 1`, `FUN_1403a69b0() != 0`):**
  - Checked inside `Item:IsAlwaysTradeable()` / `Item:IsTradeableTo(unit)` (`FUN_14056a2b0` at `0x14056a39e`) whenever an item has a crafting-material category (`*(int *)(item2_row + 0x1c8) != 0`). If `(12, 0)` is `0` or absent, **tradeskill materials cannot be mailed or traded** even when `(14, 0) == 1`!
  - Under `Hybrid` (`RewardPropertyPremiumModifier.tbl` row `24`, `flags = 0x1`), retail evaluates **`value = 1`** for both `tier = 0` and `tier = 1`.
- **`20` (`MoneyTradeLimit`, `0x14`, `object_id = 0`, `value_type = 1`, `FUN_1403b5040(world) != 0`):**
  - **Boolean enable flag for the cash-trade limit stored at `*(u64 *)(world + 0x1670)`** (initialized by [0x025E CharacterInitialize](0x025E-CharacterInitialize.md) `+0x88` and updated live by [0x0919 PlayerCounterUpdate](0x0919-PlayerCounterUpdate.md) `type = 30`, which emits `"MoneyTradeLimitChanged"`).
  - **MUST be omitted or `value = 0` under NA/EU `Hybrid` (`sys = 1`)!** `RewardPropertyPremiumModifier.tbl` has **no** rows for `prop = 20` on `sys = 1`: when `(20, 0)` is `0` / absent, `GameLib.GetMoneyTradeLimit()` (`FUN_1406f7d60`) returns `nil` (unlimited cash) and `P2PTrading.SetMoney` (`FUN_1403a6ce0`) and Guild Bank cash transfers (`FUN_140587f10`, `FUN_14058e950`, `FUN_14069a980`, `FUN_14069aa30`) impose no cap. Only China `VIP` (`sys = 2`, rows `66, 123`) sets `(20, 0)` non-zero (`10,000,000` / `15,000,000` copper); setting `(20, 0) != 0` while `world + 0x1670 == 0` caps cash trades and guild-bank cash operations at `0` copper!
- **`13` (`BankSlots`, `0x0D`, `object_id = 0`, `value_type = 1`):** `FUN_1403b4d60` (`GameLib.GetNumBankBagSlots` via `FUN_1406f8cf0`, and C++ bank-bag equip gate `FUN_1403b11b0` for equipment slots `21..30`). Under `Hybrid` (`RewardPropertyPremiumModifier.tbl` rows `30, 31, 67`), evaluates **`2 + count(Entitlement 27 ExtraBankSlots)`** (`2..10`).
- **`26` (`BagSlots`, `0x1A`, `object_id = 0`, `value_type = 1`):** `FUN_1403b4dd0` (`GameLib.GetNumInventoryBagSlots` via `FUN_1406f8c80`, and C++ inventory-bag equip gate `FUN_1403b11b0` for equipment slots `17..20`). Under `Hybrid` (row `109`, `flags = 0x1`), evaluates **`4`** (`Bag0..Bag3` unlocked for Free and Signature; under China `VIP` `sys = 2`, rows `110, 111` evaluate `2` at `tier = 0` and `4` at `tier >= 1`).
- **`11` (`CostumeSlots`, `0x0B`, `object_id = 0`, `value_type = 1`):** `FUN_1403b8dc0` (`CostumesLib` / outfit count). Under `Hybrid` (rows `21, 22`), evaluates **`4 + count(Entitlement 3 CostumeSlots)`** (`4..12`).
- **`18` (`AuctionAccess`, `0x12`) & `19` (`CommodityAccess`, `0x13`) (`object_id = 0`, `value_type = 1`):** checked in `MarketplaceAuction.lua:519` and `MarketplaceCommodity.lua:206`. Under `Hybrid` (rows `54, 58`), both evaluate **`1`** (`15 CommodityOrders` rows `41..44` = `(tier == 1 ? 30 : 3) + count(25) + count(42)`; `16 AuctionBids` rows `46..49` & `17 AuctionListings` rows `50..53` = `(tier == 1 ? 30 : 3) + count(23) + count(43)`).
- **`21` (`GuildCreateOrInviteAccess`, `0x15`) & `23` (`CircleMembershipUnlimited`, `0x17`) (`object_id = 0`, `value_type = 1`):** checked by `GuildLib.CanCreate` / `CanInvite` and `SocialPanel.lua` (`Hybrid` rows `68, 69`: `21` = `tier == 1 ? 1 : count(38 FullGuildsAccess)`; rows `76, 80`: `23` = `tier == 1 ? 1 : count(16 GuildsAccess)`).
- **`33` (`OmnibitCap`, `0x21`, `object_id = 0`, `value_type = 0`):** float multiplier read by `FUN_140006ac0` (`GameFormula[1251]` weekly OmniBit cap multiplier; `1.0f` Free, `2.0f` Signature via row `217`).
- **`38` (`RotationEssences`, `0x26`, `object_id = (type << 16) | id`, `value_type = 2`):** reward-rotation essence multiplier read by `FUN_140638ad0`.
- **Generic Lua readers:** `AccountItemLib.GetPlayerRewardProperty(eProp, nObjectId)` (`FUN_1404e7500` -> `FUN_1403abc00` -> `FUN_1403aafe0`, returns `{eValueType, nValue, tModifiers}`) and `AccountItemLib.GetPlayerRewardPropertyValue(eProp, nObjectId)` (`FUN_1404e7820`).
- **Ordering with `0x0918` / `0x0973` on bank-slot unlock:** `BankViewer.lua` rebuilds its bag bar on `CharacterEntitlementUpdate` (`0x0918`) and `AccountEntitlementUpdate` (`0x0973`), **not** on `UpdateRewardProperties` (`0x092C`). Always send `0x092C` **before** `0x0918` / `0x0973` when `Entitlement` `27` (`ExtraBankSlots`) changes.

## Complete Client Enum Tables (`FUN_1404e7f60`)

### 1. `AccountItemLib.CodeEnumRewardProperty` (`0x140c375f0`, 34 entries) & `RewardProperty.tbl`

| ID | Hex | `CodeEnumRewardProperty` | `value_type` | `Hybrid` (`sys = 1`, `object_id = 0` unless noted) |
|---|---|---|---|---|
| 1 | `0x01` | `XP` | `0` (`f32`) | `1.0f` |
| 2 | `0x02` | `CurrencyType` | `0` (`f32`) | `object_id = currency_id`: `+0.25f` on `1, 2, 4, 5, 6, 7, 9` at `tier = 1` (rows `15..20, 135`) |
| 3 | `0x03` | `RewardTrackId` | `0` (`f32`) | `object_id = track_id` |
| 4 | `0x04` | `RewardTrackType` | `0` (`f32`) | `object_id = track_type` (`3`: `+0.25f` at `tier = 1`, row `223`) |
| 5 | `0x05` | `OmniBits` | `0` (`f32`) | `1.0f` Free, `2.0f` Signature (row `218`) |
| 7 | `0x07` | `Reputation` | `0` (`f32`) | `object_id = faction_id` (`1`: `+0.25f`, `7`: `+0.50f` at `tier = 1`, rows `13, 14`) |
| 8 | `0x08` | `OmnibitDropChance` | `0` (`f32`) | `1.0f` (+ `count(35)` bonus server-side) |
| 9 | `0x09` | `RestXpAccrual` | `2` (`f32`) | `1.0f` Free, `0.5f` Signature (rows `1, 2`) |
| 10 | `0x0A` | `RestXpCap` | `0` (`f32`) | `0.5f` Free, `1.0f` Signature (rows `7, 8`) |
| 11 | `0x0B` | `CostumeSlots` | `1` (`i32`) | `4 + count(3)` (rows `21, 22`) |
| 12 | `0x0C` | `TradeskillMatTrading` | `1` (`i32`) | **`1`** (row `24`) — **required to mail/trade crafting materials** |
| 13 | `0x0D` | `BankSlots` | `1` (`i32`) | **`2 + count(27)`** (rows `30, 31, 67`) — **required for bank bag slots** |
| 14 | `0x0E` | `Trading` | `1` (`i32`) | **`1`** (row `60`) — **required for mail attachments, item tradeability, & P2P trading** |
| 15 | `0x0F` | `CommodityOrders` | `1` (`i32`) | `(tier == 1 ? 30 : 3) + count(25) + count(42)` (rows `41..44`) |
| 16 | `0x10` | `AuctionBids` | `1` (`i32`) | `(tier == 1 ? 30 : 3) + count(23) + count(43)` (rows `46..49`) |
| 17 | `0x11` | `AuctionListings` | `1` (`i32`) | `(tier == 1 ? 30 : 3) + count(23) + count(43)` (rows `50..53`) |
| 18 | `0x12` | `AuctionAccess` | `1` (`i32`) | `1` (row `54`) |
| 19 | `0x13` | `CommodityAccess` | `1` (`i32`) | `1` (row `58`) |
| 20 | `0x14` | `MoneyTradeLimit` | `1` (`i32`) | **`0` / omit on `Hybrid`!** (China `VIP` only, rows `66, 123`) |
| 21 | `0x15` | `GuildCreateOrInviteAccess` | `1` (`i32`) | `tier == 1 ? 1 : count(38)` (rows `68, 69`) |
| 23 | `0x17` | `CircleMembershipUnlimited` | `1` (`i32`) | `tier == 1 ? 1 : count(16)` (rows `76, 80`) |
| 25 | `0x19` | `TradeskillMatStackLimit` | `1` (`i32`) | `250 + count(71)` (rows `85, 224`) |
| 26 | `0x1A` | `BagSlots` | `1` (`i32`) | **`4`** (row `109`) — **required for inventory bag slots `Bag0..Bag3`** |
| 27 | `0x1B` | `WakeHereCooldown` | `2` (`f32`) | `1.0f` Free, `0.5f` Signature (row `120`) |
| 28 | `0x1C` | `GuildHolomarkUnlimited` | `1` (`i32`) | `1` (row `115`) |
| 29 | `0x1D` | `CharacterSlots` | `1` (`i32`) | `2 + count(12)` (rows `117, 118`; evaluated statically in pregame) |
| 30 | `0x1E` | `PurchaseDiscount` | `1` (`i32`) | `0` on `Hybrid` (China `VIP` `10..19`, rows `124..133`) |
| 31 | `0x1F` | `ExtraDecorSlots` | `1` (`i32`) | `count(26)` (row `136`) |
| 33 | `0x21` | `OmnibitCap` | `0` (`f32`) | `1.0f` Free, `2.0f` Signature (row `217`) |
| 34 | `0x22` | `WorldPvpPrestigeBonus` | `2` (`f32`) | `0.0005f` (row `219`) |
| 35 | `0x23` | `WorldPvpPrestigeCap` | `1` (`i32`) | `5` (row `221`) |
| 37 | `0x25` | `ActiveContractSlots` | `1` (`i32`) | `3` Free, `4` Signature (rows `225, 226`) |
| 38 | `0x26` | `RotationEssences` | `2` (`f32`) | `object_id = (type << 16) \| id` |
| 39 | `0x27` | `AccountCurrency` | `0` (`f32`) | `object_id = account_currency_id` (`15..18`: `+0.50f` at `tier = 1`, rows `227..230`) |

### 2. `AccountItemLib.CodeEnumRewardModifierOwner` (`0x140c34aa0`, 11 entries)

| Value | Name | Notes |
|---|---|---|
| `0` | `None` | unused / unspecified |
| `1` | `Spell` | `owner_id` = `Spell4.tbl` ID |
| `2` | `System` | system / base value |
| `3` | `PublicEvent` | `owner_id` = `PublicEvent` ID |
| `4` | `HybridTier` | `owner_id` = tier |
| `5` | `Entitlement` | `owner_id` = `Entitlement.tbl` ID (used in `FUN_1403aaec0`) |
| `6` | `RewardPropertyPremiumModifier` | `owner_id` = `RewardPropertyPremiumModifier.tbl` ID (used in `FUN_1403aaec0`) |
| `7` | `RoleEntitlement` | role entitlement modifier |
| `8` | `RewardPropertyPremiumGameFormula` | `owner_id` = `GameFormula.tbl` ID |
| `9` | `RewardRotation` | `owner_id` = `RewardRotation` ID |
| `10` | `PrimalMatrix` | Primal Matrix bonus |

### 3. Minimal world-entry `0x092C` baseline for a standard `Hybrid` character

Sending the Discrete (`value_type = 1`, `object_id = 0`, `modifier_count = 0`) entries below on world entry unlocks all inventory bags, bank bags, mail item & crafting-mat attachments, player trading, guild/circle controls, marketplace access, supply satchel bounds, and contract slots (`tier` = `0` Free or `1` Signature):
- `{11, 0, 1, 4 + count(3)}`, `{12, 0, 1, 1}`, `{13, 0, 1, 2 + count(27)}`, `{14, 0, 1, 1}`, `{15, 0, 1, (tier==1 ? 30 : 3) + count(25) + count(42)}`, `{16, 0, 1, (tier==1 ? 30 : 3) + count(23) + count(43)}`, `{17, 0, 1, (tier==1 ? 30 : 3) + count(23) + count(43)}`, `{18, 0, 1, 1}`, `{19, 0, 1, 1}`, `{21, 0, 1, tier==1 ? 1 : count(38)}`, `{23, 0, 1, tier==1 ? 1 : count(16)}`, `{25, 0, 1, 250 + count(71)}`, `{26, 0, 1, 4}`, `{28, 0, 1, 1}`, `{31, 0, 1, count(26)}`, `{35, 0, 1, 5}`, `{37, 0, 1, tier==1 ? 4 : 3}` (leaving `20 MoneyTradeLimit` omitted).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `RewardProperty.tbl`, `RewardPropertyPremiumModifier.tbl`, and stock UI Lua):** opcode `0x092C` registration (`0x140074d1e..0x140074d46`), exact bit-level wire format (`FUN_140097800`, `FUN_1400acec0`, `FUN_1400ace10`, `FUN_1400acd60`, union table `0x140c1f178`), RB-tree upsert (`FUN_1403ab820`), `UpdateRewardProperties` event (`FUN_1404297c0`), complete `CodeEnumRewardProperty` (`0x140c375f0`) and `CodeEnumRewardModifierOwner` (`0x140c34aa0`) tables, and all C++ callers (`14 Trading`, `12 TradeskillMatTrading`, `20 MoneyTradeLimit`, `13 BankSlots`, `26 BagSlots`, `11 CostumeSlots`, `33 OmnibitCap`, `38 RotationEssences`).
- **Unproven from client binary alone:** which exact `modifiers` breakdown entries retail sent on `0x092C` (`modifier_count = 0` satisfies every C++ gate and stock UI check except optional breakdown tooltips reading `tModifiers`).

## Evidence

- Registry entry: opcode 2348 (`0x140074d1e..0x140074d46`).
- Dispatch entry: world dispatcher case 2348 (`0x1403ed64c` -> `FUN_1403ab820`).
- Capture verification is pending.
