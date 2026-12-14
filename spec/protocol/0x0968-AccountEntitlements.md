---
opcode: 0x0968
name: AccountEntitlements
direction: S2C
client_functions:
  read: FUN_140080710
  handler: FUN_140003fb0
  upsert: FUN_1400062c0
  uses: FUN_140014f10, FUN_1400068f0, FUN_140006930, FUN_140055a40, FUN_1403d1e40, FUN_1403d2140, FUN_1403d2200, FUN_1404312a0, FUN_1404356b0, FUN_140436310, FUN_140436700, FUN_1404367e0, FUN_1404369d0, FUN_140436d70, FUN_140020690, FUN_1403aaba0, FUN_1404e41f0, FUN_1404e4450, FUN_1404e4700, FUN_1404e4960, FUN_1404e4ea0, FUN_1404e7650, FUN_1404e7b30, FUN_1404e7f60, FUN_1403b59f0, FUN_1403b8380, FUN_1404a1620, FUN_1404a1670, FUN_1404e2120, FUN_1404e34b0, FUN_1404ed920, FUN_140450160, FUN_14059e9a0, FUN_1405e6480, FUN_1406f0a40, FUN_140705830, FUN_140729e50, FUN_140763690, FUN_140021400, FUN_140021540, FUN_140021d40, FUN_140023e90, FUN_140024fc0, FUN_140025070, FUN_140028ec0, FUN_14002e8d0
status: derived
date: 2026-11-18
---

# 0x0968 AccountEntitlements (S2C)

Bulk-loads account-scoped entitlement counts into the client's persistent `AccountItemMgr` (`*(DAT_140c635f0 + 0x15d0)`), recomputes `RewardProperty` premium modifiers (`DAT_140c658d0`), and (on Steam launches) triggers C2S `0x0823` Steam session-ticket authentication.

**Where in the flow:** realm handshake / character select and world entry (routed at the top level of `FUN_140014f10` before pregame/world state handlers, so it works identically on character select and in world). Incremental single-entitlement grants/updates use sibling `0x0973` (`FUN_14007a040`, `{u32 entitlement_id, u32 count}`); character-scoped entitlements use world S2C `0x0918` (`FUN_1403d1e40`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `(entitlement_id, count)` pairs following (`+0x00`); wire length is `4 + 8 * count` bytes |
| 1 | `count * 64` | struct[count] | `entries` | array at `*(+0x08)`, 8 bytes per element: |
| 1.0 | 32 | u32 | `entitlement_id` | `Entitlement.tbl` ID (`+0x00`; named subset exposed as `AccountItemLib.CodeEnumEntitlement`) |
| 1.1 | 32 | u32 | `count` | account entitlement count (`+0x04`); `0` = not held / cleared |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u32` = 32-bit unsigned integer.

## Behaviour

- **Top-level dispatch (`FUN_140014f10` -> `FUN_140003fb0`):**
  - `FUN_140014f10` (`0x1400155a0`) forwards opcodes `0x0966..0x0980` to `FUN_140003fb0(accountItemMgr, connId, opcode, msg)` whenever `*(client + 0x15d0) != 0` (`param_1 + 0x14d0`, where `param_1 = client + 0x100`).
  - Case `0x0968` (`0x140004188..0x1400041de`) loops `i = 0 .. count - 1` calling `FUN_1400062c0(mgr, &entries[i], /*bForLoad=*/ 1)`, then calls `(**(code **)*DAT_140c658d0)()` (`RewardProperty` / premium-tier manager full recompute), and if `DAT_140c63630 != 0` (Steam client initialized), calls `FUN_140055a40()` (acquires a Steam auth session ticket and sends C2S `0x0823`).
- **Upsert & event model (`FUN_1400062c0(mgr, entry, bForLoad)`):**
  - Searches `mgr+0x98` (`mgr+0xa0` entries, 16 bytes each: `{u64 0, u32 entitlement_id, u32 count}`) for `entry->entitlement_id`; overwrites `+0x0c` if found, or appends a new 16-byte record if absent.
  - **Does not wipe omitted IDs:** `0x0968` never clears `mgr+0x98` before iterating. On a fresh session all IDs start absent (`0`), so omitting `0`-valued IDs is fine initially; revoking a previously non-zero entitlement during the same session requires sending `{entitlement_id, 0}` explicitly.
  - **In world (`DAT_140c65898 != 0`):**
    - When `bForLoad == 0` (`0x0973`) and the count increased, builds `strUnlockAnnouncement` via `FUN_1403d2200` (suppressed if `Entitlement.flags & 2`) and prints it to chat via `FUN_140003890`. For `0x0968` (`bForLoad == 1`), `strUnlockAnnouncement` is always `""`.
    - Fires `AccountEntitlementUpdate(tEntitlementInfo, strUnlockAnnouncement, bForLoad)` on world addons (`FUN_1404312a0` on `*(world+0x7340)`) and protected addons (`FUN_1404356b0` on `*(world+0x7fe0)`).
    - Calls `FUN_140575dd0()` if `DAT_140c65b78 != 0`, and notifies `(*DAT_140c658d0)->OnEntitlementUpdated(DAT_140c658d0, id, FUN_1403d2140(world, id), 0)` (`vtable+0x08`).
    - If `entitlement_id` is `74` (`0x4A`) or `75` (`0x4B`), recomputes the Shared Realm Bank slot count at `world+0xf4 = FUN_1403d2140(world, 74) ? (*(int*)(world+0xf0) + FUN_1403d2140(world, 75) * 10) : 0` (container `10` in [_STRUCTS.md](_STRUCTS.md)).
  - **In pregame (`DAT_140c66da8` state `+0x170 != 5`):**
    - For an existing entry update, fires `AccountEntitlementUpdate({nEntitlementId, nCount}, "", bForLoad)` on `*(pregame+0x48)`.
    - For a newly appended entry, calls `FUN_140021400(pregame, &entry)` -> `FUN_140021d40` (rebuilds available `CharacterCreation.tbl` race/class options against `entitlementIdRequired`) and fires `AccountEntitlementUpdate({nEntitlementId, nCount}, "", false)`.
- **Combined count & `flags & 2` visibility:**
  - `FUN_1403d2140(world, id)` sums the character count (`world+0x7f58`, populated by `0x0918`) and the account count (`mgr+0x98`, populated by `0x0968`/`0x0973`), clamped to `Entitlement[id].maxCount` (or `0xFFFFFFFF` when `maxCount == 0` or the row is absent). `AccountItemLib.GetEntitlementCount(id)` (`FUN_1404e4ea0`) calls `FUN_1403d2140` in world and reads `mgr+0x98` directly in pregame.
  - `Entitlement.tbl` bit `0x2` (`(row->flags & 2) != 0`) marks hidden/internal entitlements: `GetEntitlementInfo` (`FUN_1404e4450`), `GetAccountEntitlement(s)` (`FUN_1404e4960` / `FUN_1404e4700` via `FUN_1404e41f0`), and `GetCharacterEntitlement(s)` (`FUN_1404e4cf0` / `FUN_1404e4af0`) all return `nil` / omit them, **and `FUN_1404e41f0` also returns `0` (`nil`) whenever `count == 0` (`*(int *)(entry + 0x0c) == 0`)**, whereas `GetEntitlementCount` returns the numeric value in both cases. (Note: `CharacterSelect.lua:345` calls `GetAccountEntitlement(BaseCharacterSlots)`; ID `12` has `flags = 0x0`, and `count == 0` returns `nil`.)

## Pregame (`CharacterSelect`) Sequencing & Character-Slot Computation

### 1. Expected at Character Select (Pregame): **Yes — send [0x097F](0x097F-AccountTier.md) and `0x0968` BEFORE [0x0117 CharacterList](0x0117-CharacterList.md)**

- Both `0x097F` and `0x0968` are routed at the top level of `FUN_140014f10` (`0x1400155a0` -> `FUN_140003fb0`, opcodes `0x0966..0x0980`) before pregame/world dispatchers, and `AccountItemMgr` (`*(client + 0x15d0)`) persists across pregame -> world entry (unlike `world + 0x1c00`, which requires [0x092C RewardProperties](0x092C-RewardProperties.md) on every world entry).
- Sending `0x097F` (`tier = 0` Free or `tier = 1` Signature) and `0x0968` **before** `0x0117` (`CharacterList`) ensures:
  1. **`CharacterCreation.tbl` race/class unlocks (`61` Chua Warrior, `62` Aurin Engineer):** `0x0117` handler `FUN_140021540` calls `FUN_140021d40(pregame)` before firing Lua `CharacterList`, checking `mgr + 0x98` directly.
  2. **`GetPremiumTier()` `0xFF` (`255`) sync (`FUN_1404369d0`):** `FUN_1404367e0` initializes `*(uint8_t *)(DAT_140c658d0 + 0x08) = 0xFF` (`255`). Until `0x097F` or `0x0968` runs `(*DAT_140c658d0)->vtable[0]()` (`FUN_1404369d0`), `AccountItemLib.GetPremiumTier()` returns **`255`**, breaking `CharacterSelect.lua:102` (`bIsFreeTier = nTier == 0`).
  3. **Single-pass slot & boost UI build (`Character.lua:863` -> `CharacterSelect.lua:98`):** `OnLoadFromCharacter()` immediately sees the final `BaseCharacterSlots` (`12`), `CanPurchasePromotionToken` (`63`), and PTR `GetFreeLevel50sRemaining` (`73`) without a second rebuild on late `AccountEntitlementUpdate` (`CharacterSelect.lua:1119`).

### 2. How Character-Slot Count is Computed (`2 + count(Entitlement 12)`, max `14` on `Hybrid`)

1. **Static `.tbl` synthesis at client startup (`FUN_1404367e0` -> `FUN_140436310` -> `FUN_140436700` -> `FUN_1403aaba0`):**
   - Builds two per-tier `RewardProperty` trees in `DAT_140c658c8` from `RewardPropertyPremiumModifier.tbl`, exposed via `AccountItemLib.GetStaticRewardPropertyForTier(nTier, eProp, nObjectId, bExcludeEntitlementModifiers)` (`FUN_1404e7650`, clamping `nTier` to `GetPremiumTierMax()`):
     - **`bExcludeEntitlementModifiers == true` (`+0x60`, `FUN_140020690`):** sums rows with `entitlementIdModifierCount == 0`. Under NA/EU `Hybrid` (`premiumSystemEnum = 1`, `-gmode 0`), row `117` (`tier = 0, prop = 29 CharacterSlots, valInt = 2, flags = 0x1` carry-to-higher-tiers) yields **`2`** for both `tier = 0` and `tier = 1`. (`CharacterScreenLib.GetBaseCharacterSlots()` `FUN_140024fc0` reads `(29, 0)` from tier `0` of `+0x60` -> **`2`**; China `VIP` `sys = 2` row `119` yields **`3`**.)
     - **`bExcludeEntitlementModifiers == false` (`+0x38`, `FUN_140436d70`):** adds `Entitlement[ent].maxCount` (`FUN_1403aaba0`). Under `Hybrid` (`sys = 1`), row `118` (`tier = 0, prop = 29, ent = 12, flags = 0x1`) adds `Entitlement[12].maxCount = 12` onto `2`, yielding **`nMaxSlots = 14`** (`VIP` `sys = 2` has no entitlement row -> `nMaxSlots = 3`).
2. **`CharacterSelect.lua` slot calculation (`lines 158-159, 189-191, 316-324, 345-355, 440`):**
   - Starts with `nNumCharacterSlots = 2` (`GetStaticRewardPropertyForTier(nTier, 29, 0, true).nValue`) and `nMaxSlots = 14` (`GetStaticRewardPropertyForTier(nTier, 29, 0, false).nValue`).
   - Calls `tCharSlotsEntitlement = AccountItemLib.GetAccountEntitlement(12)` (`FUN_1404e4960` -> `FUN_1404e41f0`):
     - **If `count(12) >= 1`:** `tCharSlotsEntitlement.nCount == count(12)` (`1..12`), so **`nNumCharacterSlots = 2 + count(12)`** (`3..14`; e.g., `{12, 10}` = 12 slots, `{12, 12}` = 14 slots).
     - **If `count(12) == 0` (omitted or `{12, 0}`):** `FUN_1404e41f0` returns `0` (`nil`), so `CharacterSelect.lua:349` executes `nNumCharacterSlots = math.max(2, nCharCount)` (gracefully displaying grandfathered characters if `#g_arCharacters > 2` while disabling creation once `#g_arCharacters >= 2`).
   - **Zero-character `1/2` UI quirk (`CharacterSelect.lua:316-323`):** when `#g_arCharacters == 0`, `CharacterSelect.lua` inserts the `CreateNewPrompt` card and sets **`nCharCount = 1`**! Line `352` evaluates `bCanCreateCharacter = nNumCharacterSlots > nCharCount` (`2 > 1 == true`), and line `440` renders the slot label as `1 / nNumCharacterSlots` (e.g. `1/2` with base `2`). Once `>= 1` character exists, `nCharCount == #g_arCharacters`, so base `2` allows creating up to **2** characters (`2 > 1` at 1 character, `2 > 2 == false` at 2 characters).
3. **Server-side enforcement required on [0x025B CharacterCreate](0x025B-CharacterCreate.md):** C++ `CreateCharacter` (`FUN_140023e90`) validates `entitlementIdRequired` (`61`/`62`), PTR boost (`73`), and promotion tokens (`mgr + 0xd0`), **not** `CharacterSlots` (and `0x0117`'s `max_characters` header field is stored only in the unused Lua global `g_nMaxNumCharacters` at `Character.lua:866`). Always enforce `character_count < 2 + count(12)` on the server when handling `0x025B`.

## Every entitlement ID tested by the client

### 1. Direct C++ tests in `WildStar64.exe`

| ID | Hex | `CodeEnumEntitlement` | Client function(s) & exact effect |
|---|---|---|---|
| **10** | `0x0A` | `BaseCharacterProgressionCaps` | `GameLib.GetUnlockedLevelCap` (`FUN_140705830`): `count == 0` -> `GameFormula[1098]` (**20**); `!= 0` -> `GameFormula[145]` (**50**). `PlayerPathLib.GetUnlockedPathLevelCap` (`FUN_1406f0a40`): `count == 0` -> `GameFormula[1114]` (**12**); `!= 0` -> `FUN_140491e30` (**30**). |
| **14** | `0x0E` | `BaseCurrencyCaps` | `FUN_1403b59f0`: when `count == 0`, caps currency `1` (Cash) at `GameFormula[1115]` (**500,000** = 50 gold) and currency `2` (Renown) at `GameFormula[1116]` (**5,000**); when `!= 0`, uses full `CurrencyType.tbl` caps. |
| **21** | `0x15` | *(unnamed)* | `FUN_14059e9a0` (Coordinate Crafting): grants `fBonusSignatureRadius` (`GameFormula[1281]` = `+0.10`) if `count(22) != 0 \|\| count(21) != 0`. (`FUN_1405e6480` also queries `21` when `count(22) == 0`, discarding the return value.) |
| **22** | `0x16` | `Signature` | `FUN_14059e9a0`: Coordinate Crafting `+0.10` radius (`GameFormula[1281]`). `FUN_1405e6480`: Circuit Board Crafting `+0.15` bonus (`GameFormula[1316]`). |
| **32** | `0x20` | `LoyaltyBonusCoordinateCraftingRadius` | `FUN_14059e9a0`: Coordinate Crafting `fBonusLoyaltyRadius = count(32) * 0.01f` (max 10); also read in `CraftingGrid.lua:529`. |
| **36** | `0x24` | `AdditionalCostumeUnlocks` | `CostumesLib.GetUnlockItemCount` (`FUN_140763690`): `nMax = GameFormula[1203] (350) + count(36)` (max +2000); also checked in `Costumes.lua:1402, 1690, 1775`. |
| **39** | `0x27` | *(Cosmic Circuit Crafting)* | `FUN_1405e6480`: Circuit Board Crafting bonus `count(39) * 0.01f` (max 10). |
| **49** | `0x31` | `FraudCheck` | **Restriction flag (`0` = clear, `!= 0` = restricted):** `FUN_1404e2120` sets `canGift = false` on pending/escrow account items; `FUN_1404e34b0` sets `canClaim = false` on `AccountCurrencyType` `5` (Fortune Coin); `FUN_140729e50` fires `ShowFraudReminder` instead of `ShowPurchaseReminder` in Madame Fay's Fortunes; `Storefront.lua:1512, 2534` and `AccountInventory.lua:183, 282, 871, 892, 1173` block gifting/top-ups and display `wndInventoryGiftHoldNotice` when `count(49) ~= 0`. |
| **73** | `0x49` | *(PTR Free Lv50 Used)* | **Consumed counter (`remaining = maxCount(1) - count(73)`):** when PTR flag `*(DAT_140c66da8 + 0x240) != 0`, `FUN_140028ec0` (`CharacterScreenLib.GetFreeLevel50sRemaining`), `FUN_140025070`, and `FUN_140023e90` (`CreateCharacter`) allow free level-50 boost creation only while `1 - count(73) > 0`. |
| **74** | `0x4A` | `SharedRealmBankUnlock` | `FUN_1400062c0` & `FUN_1403b8380`: unlocks Shared Realm Bank (container `10`); when `0`, `world+0xf4 = 0`. Also tested in `RealmBankViewer.lua:205, 316`. |
| **75** | `0x4B` | `SharedRealmBankSlots` | `FUN_1400062c0` & `FUN_1403b8380`: adds `count(75) * 10` slots onto base `world+0xf0` in `world+0xf4` when `count(74) != 0` (max 23 -> +230 slots). Also tested in `RealmBankViewer.lua:206-212, 317`. |

### 2. Table-driven C++ tests

- **`RewardPropertyPremiumModifier.tbl` (`FUN_140436310`, `entitlementIdModifierCount` column, `premiumSystemEnum = 1`):**
  - `3` (`CostumeSlots`, max 8) -> `RewardProperty` `11` (`CostumeSlots`, +1 per count onto base 4).
  - `12` (`BaseCharacterSlots`, max 12) -> `RewardProperty` `29` (`CharacterSlots`, +1 per count onto base 2).
  - `16` (`GuildsAccess`, max 1) -> `RewardProperty` `23` (join/access guilds).
  - `23` (`ExtraAuctions`, max 150) & `43` (`LoyaltyExtraAuctions`, max 10) -> `RewardProperty` `16` & `17` (Auction House sell/bid order limits).
  - `25` (`ExtraCommodityOrders`, max 150) & `42` (`LoyaltyExtraCommodityOrders`, max 10) -> `RewardProperty` `15` (Commodity Exchange order limit).
  - `26` (`ExtraDecorSlots`, max 2000) -> `RewardProperty` `31` (housing placed decor cap).
  - `27` (`ExtraBankSlots`, max 8) -> `RewardProperty` `13` (`BankBagSlots`, +1 per count onto base 2; also read via `GetPlayerRewardProperty` in `InventoryBag.lua:1303`).
  - `38` (`FullGuildsAccess`, max 1) -> `RewardProperty` `21` (`GuildAccess`, required by `GuildLib.CanCreate` / `CanInvite` on `tier = 0` Free accounts; `tier = 1` Signature grants it directly via row 70).
  - `71` (`Extra Supply Satchel Slots`, max 1000) -> `RewardProperty` `25` (`SupplySatchelBounds`, +slots onto base 250).
- **`CharacterCreation.tbl` (`entitlementIdRequired` at `+0x6c`, checked in `FUN_140021d40`, `FUN_140023e90` [error `0x3a`], `FUN_140025070`, `FUN_14002e8d0`, and `CharacterCustomization.lua:93-94`):**
  - `61` (`ChuaWarriorUnlock`): rows `533, 536, 603` (Chua Warrior).
  - `62` (`AurinEngineerUnlock`): rows `534, 535, 537, 538, 604, 605` (Aurin Engineer male/female).
- **`AccountItem.tbl` (`entitlementIdPurchase` at `+0x4c` in `FUN_140450160`; `entitlementId` at `+0x0c` cap check in `FUN_1404ed920` via `FUN_1400068f0`/`FUN_140006930`):**
  - `63` (`CanPurchasePromotionToken` / `'Has a Character'`): required by `AccountItem` `2186` (Level 50 Character Boost); also checked in `CharacterSelect.lua:354`.
  - Any `AccountItem` granting an account entitlement (`entitlementScope == 2`) blocks store purchase in `FUN_1404ed920` once `FUN_1400068f0` (active count) or `FUN_140006930` (active + unclaimed escrow count) reaches `Entitlement.maxCount`.
- **`Prerequisite.tbl` (`FUN_1404a1620` for `PrerequisiteType` `226` boolean check; `FUN_1404a1670` for `PrerequisiteType` `273` numeric comparison):**
  - Type `226` rows test IDs `5, 9, 10, 22, 46`.
  - Type `273` rows test IDs `3, 12, 22, 23, 25, 26, 27, 31, 36, 61, 62, 71, 74, 75` (primarily store/upsell item max-stack prerequisites).

### 3. Stock UI Lua tests (beyond the C++ consumers above)

- **`15` (`EconomyParticipation`):** **Blocks economy UIs when `0`:** `Trading/trading.lua:350`, `MarketplaceCommodity/MarketplaceCommodity.lua:117`, and `MarketplaceCREDD/MarketplaceCREDD.lua:179` check `AccountItemLib.GetEntitlementCount(EconomyParticipation) == 0` and disable/lock Player Trading, the Commodity Exchange, and the CREDD Exchange.
- **`9` (`TwoStepVerification`):** `AccountInventory.lua:858` and `Storefront.lua:2611` require `GetEntitlementCount(TwoStepVerification) > 0` to gift store items (unless `StorefrontLib.IsChina()`).
- **`12` (`BaseCharacterSlots`):** `PreGame/CharacterSelect/CharacterSelect.lua:345-347` adds `GetAccountEntitlement(BaseCharacterSlots).nCount` to the hardcoded base of `2` character slots.
- **`22` (`Signature`), `31` (`Free`), `38` (`FullGuildsAccess`):** `GuildRoster.lua:880`, `Warparty.lua:942-943`, `CirclesMain.lua:864`, and `CommunitiesMain.lua:903` listen for `AccountEntitlementUpdate` on these IDs to refresh social create/invite buttons.
- **`44` (`LoyaltyChallengeBonus`):** `ChallengeLog.lua:1775` checks `GetEntitlementCount(LoyaltyChallengeBonus) > 0` to show the Cosmic loyalty challenge bonus indicator.

### 4. Complete `Entitlement.tbl` (60 rows) & `CodeEnumEntitlement` summary

| ID | Hex | `CodeEnumEntitlement` (`FUN_1404e7f60`) | `Entitlement.tbl` English name | `maxCount` | `flags` | Notes / client status |
|---|---|---|---|---|---|---|
| 1 | `0x01` | — | `""` | 100 | `0x1` | unused test row |
| 2 | `0x02` | — | `"jwtest character entitlement"` | 100 | `0x0` | unused test row |
| 3 | `0x03` | `CostumeSlots` | `"Costume Slot Unlock"` | 8 | `0x1` | `RewardProperty` 11, `Prerequisite` 39004, `Costumes.lua` |
| 4 | `0x04` | — | `"Access Warplots"` | 1 | `0x1` | legacy / not tested on client |
| 5 | `0x05` | — | `"Core Tester"` | 1 | `0x1` | `Prerequisite` 24534, 24613 |
| 6 | `0x06` | — | `"jwtest buff"` | 1 | `0x1` | `spell4IdPersistentBuff = 70391` (server-applied) |
| 7 | `0x07` | — | `"jwtest title"` | 1 | `0x1` | `characterTitleId = 291` (server-applied) |
| 8 | `0x08` | — | `"jwtest achievement"` | 1 | `0x1` | unused test row |
| 9 | `0x09` | `TwoStepVerification` | `"2-Step Verification Dividends"` | 1 | `0x1` | gifting gate (`Storefront.lua`, `AccountInventory.lua`), `Prerequisite` 35365, spell `70391`, title `294` |
| 10 | `0x0A` | `BaseCharacterProgressionCaps` | `""` | 1 | `0x3` | C++ `FUN_140705830` (lv 20->50), `FUN_1406f0a40` (path 12->30), `Prerequisite` 30119 |
| 12 | `0x0C` | `BaseCharacterSlots` | `"Character Slot Unlock"` | 12 | `0x0` | `CharacterSelect.lua` (+slots onto 2), `RewardProperty` 29, `Prerequisite` 39005 |
| 14 | `0x0E` | `BaseCurrencyCaps` | `""` | 1 | `0x3` | C++ `FUN_1403b59f0` (lifts 50g Cash / 5000 Renown trial caps) |
| 15 | `0x0F` | `EconomyParticipation` | `""` | 1 | `0x3` | Lua gate for Trading, Commodity Exchange, CREDD Exchange |
| 16 | `0x10` | `GuildsAccess` | `""` | 1 | `0x3` | `RewardProperty` 23 |
| 17 | `0x11` | `FullSocialParticipation` | `""` | 1 | `0x3` | server-enforced (chat/whisper/invite restrictions; e.g. `0x01D3` result 24) |
| 18 | `0x12` | `CREDDUsage` | `""` | 1 | `0x3` | server-enforced |
| 19 | `0x13` | `InGameCSAccess` | `""` | 1 | `0x3` | server-enforced |
| 20 | `0x14` | — | `""` | 1 | `0x3` | server-only / unused on client |
| 21 | `0x15` | — | `""` | 1 | `0x3` | C++ `FUN_14059e9a0` / `FUN_1405e6480` legacy VIP crafting bonus |
| 22 | `0x16` | `Signature` | `"Signature Player: Benefits"` | 1 | `0x0` | C++ crafting bonuses (`FUN_14059e9a0`, `FUN_1405e6480`), `Prerequisite` 38640/39491/39493, social UI, spell `84024` |
| 23 | `0x17` | `ExtraAuctions` | `"Auction House Slot Unlock"` | 150 | `0x0` | `RewardProperty` 16 & 17, `Prerequisite` 39006 |
| 25 | `0x19` | `ExtraCommodityOrders` | `"Commodities Slot Unlock"` | 150 | `0x0` | `RewardProperty` 15, `Prerequisite` 39007 |
| 26 | `0x1A` | `ExtraDecorSlots` | `"Extra Decor Slots"` | 2000 | `0x0` | `RewardProperty` 31, `Prerequisite` 39008 |
| 27 | `0x1B` | `ExtraBankSlots` | `"Extra Bank Slot"` | 8 | `0x0` | `RewardProperty` 13, `Prerequisite` 38988, `InventoryBag.lua` |
| 31 | `0x1F` | `Free` | `"Free Player"` | 1 | `0x0` | `Prerequisite` 39489/39490, social UI |
| 32 | `0x20` | `LoyaltyBonusCoordinateCraftingRadius` | `"Cosmic Reward: Coordinate Crafting Bonus"` | 10 | `0x0` | C++ `FUN_14059e9a0`, `CraftingGrid.lua` |
| 35 | `0x23` | — | `"Cosmic Reward: OmniBit Drop Rate"` | 1 | `0x0` | server-enforced |
| 36 | `0x24` | `AdditionalCostumeUnlocks` | `"Costume Display Unlock"` | 2000 | `0x0` | C++ `FUN_140763690`, `Costumes.lua`, `Prerequisite` 39009 |
| 37 | `0x25` | — | `"Cosmic Reward: Increased Reputation Gain"` | 1 | `0x0` | server-enforced |
| 38 | `0x26` | `FullGuildsAccess` | `"Cosmic Reward: Full Social Access"` | 1 | `0x0` | `RewardProperty` 21 (`GuildLib.CanCreate`/`CanInvite`), social UI |
| 39 | `0x27` | — | `"Cosmic Reward: Circuit Board Crafting Bonus"` | 10 | `0x0` | C++ `FUN_1405e6480` |
| 41 | `0x29` | `WakeHereCooldownReduction` | `"Cosmic Reward: Wake Here Cooldown Reduction"` | 1 | `0x0` | server-enforced |
| 42 | `0x2A` | `LoyaltyExtraCommodityOrders` | `"Cosmic Reward: Extra Commodity Exchange Orders"` | 10 | `0x0` | `RewardProperty` 15 |
| 43 | `0x2B` | `LoyaltyExtraAuctions` | `"Cosmic Reward: Extra Auctions and Bids"` | 10 | `0x0` | `RewardProperty` 16 & 17 |
| 44 | `0x2C` | `LoyaltyChallengeBonus` | `"Cosmic Reward: Increased Challenge Points"` | 1 | `0x0` | `ChallengeLog.lua:1775` |
| 45 | `0x2D` | `LoyaltyRestXpBonus` | `"Cosmic Reward: Rest XP Bonus"` | 1 | `0x0` | server-enforced |
| 46 | `0x2E` | — | `"Cosmic Reward: Harvesting Boost"` | 1 | `0x0` | `Prerequisite` 38642 |
| 48 | `0x30` | — | `"[DNT] VIP Tier"` | 3 | `0x0` | China VIP / unused in NA/EU client |
| 49 | `0x31` | `FraudCheck` | `"Store: Fraud Check"` | 1 | `0x2` | **restriction flag** (`!= 0` blocks gifting & Fortune Coin claim) |
| 55..60 | `0x37..0x3C` | — | `"Title: Honored ... Tester ..."` | 1 | `0x0` | `characterTitleId` `410..414, 416` |
| 61 | `0x3D` | `ChuaWarriorUnlock` | `"Chua Warrior"` | 1 | `0x0` | `CharacterCreation.tbl` (533, 536, 603), `Prerequisite` 43443 |
| 62 | `0x3E` | `AurinEngineerUnlock` | `"Aurin Engineer"` | 1 | `0x0` | `CharacterCreation.tbl` (534, 535, 537, 538, 604, 605), `Prerequisite` 43444 |
| 63 | `0x3F` | `CanPurchasePromotionToken` | `"Has a Character"` | 1 | `0x2` | `AccountItem` 2186 (`FUN_140450160`), `CharacterSelect.lua:354` |
| 64 | `0x40` | — | `"Title: the Arctester"` | 1 | `0x0` | `characterTitleId = 422` |
| 65..70, 72 | `0x41..0x46, 0x48` | — | `""` | 1 | `0x2` | hidden server-side flags; not tested on client |
| 71 | `0x47` | — | `"Extra Supply Satchel Slots"` | 1000 | `0x0` | `RewardProperty` 25, `Prerequisite` 43967 |
| 73 | `0x49` | — | `""` | 1 | `0x2` | **consumed counter** on PTR (`FUN_140028ec0`, `FUN_140023e90`) |
| 74 | `0x4A` | `SharedRealmBankUnlock` | `"Shared Realm Bank Unlock"` | 1 | `0x0` | C++ `FUN_1400062c0`/`FUN_1403b8380` (`world+0xf4`), `RealmBankViewer.lua`, `Prerequisite` 44563/44564 |
| 75 | `0x4B` | `SharedRealmBankSlots` | `"Shared Realm Bank Slots"` | 23 | `0x0` | C++ `FUN_1400062c0`/`FUN_1403b8380` (+10 slots each), `RealmBankViewer.lua`, `Prerequisite` 44564 |

## Audit of current server choice (`0x0968 {count = 1, {14, 1}}`, 12 bytes)

- **Wire encoding:** **Valid** (`count = 1` + one 8-byte `{14, 1}` pair = 12 bytes, matching `FUN_140080710`).
- **Client semantics:** **Incomplete for a standard non-trial account.** Sending only `{14, 1}` lifts the 50-gold Cash and 5,000 Renown caps (`FUN_1403b59f0`), **but leaves all other base-account entitlements at `0`**, causing immediate client-side restrictions:
  1. **`10` (`BaseCharacterProgressionCaps`) = `0`:** `GameLib.GetUnlockedLevelCap()` returns **20** (instead of **50**) and `PlayerPathLib.GetUnlockedPathLevelCap()` returns **12** (instead of **30**), showing trial level-cap UI locks.
  2. **`15` (`EconomyParticipation`) = `0`:** stock UI **disables Player Trading, the Commodity Exchange, and the CREDD Exchange**.
  3. **`16` (`GuildsAccess`) = `0` and `38` (`FullGuildsAccess`) = `0`:** on Free (`tier = 0`) accounts, `RewardProperty` `23` and `21` evaluate to `0`, disabling guild join/create/invite controls (`GuildLib.CanCreate` / `CanInvite`).
  4. **`12` (`BaseCharacterSlots`) = `0`:** `CharacterSelect.lua` allows only the hardcoded minimum of **2** character slots (send `{12, N}` with `N` in `1..12` to grant up to 14 total slots, e.g. `{12, 10}` for 12 slots or `{12, 12}` for 14).
  5. **Keep `49` (`FraudCheck`) and `73` omitted (`0`):** non-zero counts on `49` and `73` *restrict* the account rather than unlocking features.
  - **Recommended baseline set** for an unrestricted full account: `{10, 1}`, `{12, N}`, `{14, 1}`, `{15, 1}`, `{16, 1}`, `{17, 1}`, `{18, 1}`, `{19, 1}`, `{31, 1}` (or `{22, 1}` for Signature), `{38, 1}`, plus policy-optional unlocks (`{61, 1}` Chua Warrior, `{62, 1}` Aurin Engineer, `{74, 1}` + `{75, K}` Shared Realm Bank).

## Confidence and open questions

- **High confidence (derived directly from client binary, `.tbl` tables, and stock UI Lua):** S2C registration (`0x14006de6c`), `4 + 8 * count` wire layout (`FUN_140080710`), top-level pregame+world dispatch (`FUN_140014f10` -> `FUN_140003fb0` -> `FUN_1400062c0`), interaction with `0x0973` and `0x0918` (`FUN_1403d2140`), `flags & 2` hiding rules, and every client-side C++, `.tbl`, and Lua test listed above.
- **Unproven from client binary alone:**
  1. Server-side meanings of unnamed `flags = 0x2` / `0x3` rows that have no client consumer (`20`, `65..70`, `72`).
  2. Meaning of `Entitlement.tbl` `flags` bit `0x1` (`flags & 1`, set on rows `1, 3..10, 14..21`): no client code path branches on `flags & 1` (only `flags & 2` is tested on the client).

## Evidence

- Registry entry: opcode 2408 (`0x14006de6c..0x14006de98`).
- Capture verification is pending.
