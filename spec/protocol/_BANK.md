# Character Bank & Shared Realm Bank

Derived 2026-11-18 from `WildStar64.exe` through the read-only Ghidra project, client `.tbl` tables (`Creature2.tbl`, `Item2.tbl`, `Item2Family.tbl`, `Item2Category.tbl`, `Item2Type.tbl`, `ItemSlot.tbl`, `RewardProperty.tbl`, `RewardPropertyPremiumModifier.tbl`, `Entitlement.tbl`, `AccountItem.tbl`, `StoreLink.tbl`), and stock UI (`UI/BankViewer/`, `UI/RealmBankViewer/`, `UI/Inventory/`).

---

## 1. Message Map

There are **no** bank-only S2C "open bank" or "bank contents" packets, and in the 1.7.8 (Drop 6 F2P) client there is **no** C2S gold-purchase "BuyBankBagSlot" packet. Banking reuses the general interaction, inventory-container, reward-property, and entitlement messages, plus one dedicated quick-transfer C2S opcode (**`0x00B6`**):

| Opcode | Dir | Spec | Role in banking |
|---|---|---|---|
| `0x0262` | S2C | [0x0262-RegisterWorldUnit.md](0x0262-RegisterWorldUnit.md) | Spawns Banker NPCs / Depositron props (`Creature2.activationFlags & 0x1` for Bank, `& 0x10000000` for Shared Realm Bank). |
| `0x025E` | S2C | [0x025E-CharacterInitialize.md](0x025E-CharacterInitialize.md) | Initial world-entry load of all Character Bank items (`location = 2`), equipped bank bags (`location = 0, slot = 21..30`), Shared Realm Bank items (`location = 10`), and character entitlements (`records_500`). |
| `0x0968` | S2C | [0x0968-AccountEntitlements.md](0x0968-AccountEntitlements.md) | Initial account-scoped entitlements (`27 ExtraBankSlots`, `74 SharedRealmBankUnlock`, `75 SharedRealmBankSlots`). |
| `0x092C` | S2C | [0x092C-RewardProperties.md](0x092C-RewardProperties.md) | **Required** on world entry and slot unlock: sets `RewardProperty` `13` (`BankBagSlots`) in `world + 0x1c00`, which `GameLib.GetNumBankBagSlots()` (`FUN_1403b4d60`) and C++ bag-equip validation (`FUN_1403b11b0`) read. |
| `0x07EA` | C2S | [0x07EA-SetInteraction.md](0x07EA-SetInteraction.md) | Opens banking (`{unit_id, 0x42}` Bank or `{unit_id, 0x43}` SharedRealmBank; client opens UI locally without waiting for S2C) and closes banking (`{0, 0x65}`). |
| `0x0237` | S2C | [0x0237-InteractionClose.md](0x0237-InteractionClose.md) | Server-forced close (`{unit_id}`); hides `BankViewer` / `RealmBankViewer` without echoing `0x07EA`. |
| **`0x00B6`** | **C2S** | [0x00B6-BankQuickMoveRequest.md](0x00B6-BankQuickMoveRequest.md) | **Right-click quick deposit / withdraw** (`{u64 item_guid, bool to_bank}`: `1` = Inventory -> open Bank/RealmBank, `0` = Bank/RealmBank -> Inventory). |
| `0x0182` | C2S | [0x0182-ItemMoveRequest.md](0x0182-ItemMoveRequest.md) | Drag-and-drop moves/swaps/merges between Inventory (`1`), Bank (`2`), Shared Realm Bank (`10`), and Bank Bag slots (`0`, `21..30`), plus right-click unequip on `BagBtn21..BagBtn30`. |
| `0x017D` | C2S | [0x017D-ItemSplitRequest.md](0x017D-ItemSplitRequest.md) | Shift-click stack split dropped into an empty or same-item slot in Inventory (`1`), Bank (`2`), or Shared Realm Bank (`10`). |
| `0x0569` | S2C | [0x0569-ItemMove.md](0x0569-ItemMove.md) | Server confirmation moving an item to an empty slot (`inventory_id = ((location & 0xFF) << 8) \| (slot & 0xFF)`); clears `0x309` pending lock. |
| `0x0568` | S2C | [0x0568-ItemSwap.md](0x0568-ItemSwap.md) | Server confirmation swapping two occupied slots; clears `0x309` pending lock. |
| `0x017F` | S2C | [0x017F-ItemStackCount.md](0x017F-ItemStackCount.md) | Updates stack count on stack merge or split; clears `0x309` pending lock. |
| `0x0111` | S2C | [0x0111-ItemAdd.md](0x0111-ItemAdd.md) | Creates the new split-off item stack in destination slot (`reason` = 0/silent) or adds newly granted items. |
| `0x0148` | S2C | [0x0148-ItemRemove.md](0x0148-ItemRemove.md) | Deletes the source item instance when a stack merge consumes all remaining charges/count (does **not** clear `0x309` by itself; pair with `0x017F`). |
| `0x056A` | S2C | [0x056A-ItemOperationError.md](0x056A-ItemOperationError.md) | Rejects an item move/swap/split/quick-move, clearing `0x309` pending lock and displaying `GenericError`. |
| `0x0918` | S2C | [0x0918-CharacterEntitlementUpdate.md](0x0918-CharacterEntitlementUpdate.md) | Grants character-scoped `Entitlement` `27` (`ExtraBankSlots`, `AccountItem` `93`); triggers `BankViewer:OnEntitlementUpdate` -> `Bank_BuySuccess` + `Build()`. |
| `0x0973` | S2C | [0x0973-AccountEntitlementUpdate.md](0x0973-AccountEntitlementUpdate.md) | Grants account-scoped `Entitlement` `27` (`AccountItem` `92`) or Shared Realm Bank `74` / `75` (`AccountItem` `3084` / `3085`); updates `world + 0xf4` and triggers `OnEntitlementUpdate`. |

---

## 2. Bank NPC & Prop Interaction

### 2.1 How a world unit becomes a Banker (`0x42`) or Shared Realm Bank (`0x43`)

1. **`Creature2.tbl` `activationFlags` (`+0x158`):**
   - Loaded via `FUN_140485490 -> FUN_1404852b0` (`cache + 0x98`) into `*(uint32_t *)(unit + 0x2c)` (`FUN_140458a40`).
   - Per-unit activation evaluator `FUN_140479560`:
     - **Bit `0x00000001` (`(*(byte *)(unit + 0x2c) & 1) != 0`):** sets `unit + 0x2ba4 = 1`, enabling activation entry **`0x42` (`66`, `"Bank"`)**.
       - Verified across all 18 matching rows in `Creature2.tbl`, including `40530` (Illium Banker Arcept), `45021` (Thayd Banker Fenri), `45057` / `59243` / `59244` (Personal Depositron 80-M), `18838` / `35693` (Settler Digital Bank Box), and `42328` (Housing Private Storage Unit).
     - **Bit `0x10000000` (`(*(uint *)(unit + 0x2c) & 0x10000000) != 0`):** sets `unit + 0x2bec = 1`, enabling activation entry **`0x43` (`67`, `"SharedRealmBank"`)**.
       - Verified in `Creature2.tbl`: row `75889` (`Account Depositron 90-Q`, `activationFlags = 0x10000000`).
2. **Spawn requirements in [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md):**
   - Unlike Vendor (`0x31`, which requires `unit_flags_80 & 4` or dialog state `5`), Bank (`0x42`) and Shared Realm Bank (`0x43`) require **no extra `0x0262` flag bit** and have **no dialog-state branch** in `FUN_140558930`.
   - Any `0x0262` unit whose `Creature2` row has `activationFlags & 0x1` (or `0x10000000`), is alive, has non-hostile disposition toward the player (`FUN_14045a950 >= 1`: Neutral `1` or Friendly `2`), and is interactable (`FUN_140482450` / `FUN_14046c6a0`) automatically selects entry `0x42` (or `0x43`) at `unit + 0x1908` (`FUN_14047a060`).
3. **Client activation table entries (`0x140c48150`, `0x48` bytes per entry):**
   - **`0x42` (`"Bank"`, `@0x140c493e0`):** flags `0x01010100` (`+0x08 = 0`, `+0x09 = 1` auto-walk into range when clicked from afar, `+0x0a = 0` disallow hostile, `+0x0b = 1` show overhead `UI\Interface\Overheads\UI_CRB_Overhead_A_Bank.M3`), range **`6.0f` m** (`0x40c00000`), `LocalizedText` `0x28485` (`164997`), handler `FUN_14039d5a0`.
   - **`0x43` (`"SharedRealmBank"`, `@0x140c49428`):** identical flags `0x01010100`, range **`6.0f` m**, overhead `..._Bank_Shared.M3`, `LocalizedText` `0x28485`, handler `FUN_14039d5a0`.

### 2.2 Opening the bank window

When the player right-clicks or presses Interact on the banker/depositron (`FUN_14039d2c0`):
1. If distance `> 6.0` m (`FUN_1403ebe80`), `+0x09 == 1` makes the client path toward the unit first; once within `6.0` m, it invokes `FUN_14039d5a0(unit, 0x42 | 0x43)` -> `FUN_1403a71f0(world, unit_id, type, /*send=*/ 1)`.
2. `FUN_1403a71f0` aborts locally (sending nothing) if:
   - `(unit_id, type)` already matches `(world + 0x6640, world + 0x6644)` (duplicate suppression),
   - active player-to-player trade is open (`*(world + 0x6718) != 0`), or
   - `FUN_1403add00` fails (unit missing, player or unit dead, 3D distance `> 6.0` m, line-of-sight blocked, or disposition `< 1`).
3. Otherwise `FUN_1403a71f0`:
   - Fires the previous interaction's close event if `world + 0x6640 != 0`.
   - Stores `world + 0x6640 = unit_id`, `world + 0x6644 = 0x42` (or `0x43`).
   - Sends **C2S [0x07EA SetInteraction](0x07EA-SetInteraction.md) `{unit_id = unit_id, interaction_type = 0x42 | 0x43}`**.
   - **Immediately fires the Apollo UI event locally without waiting for any server response:**
     - `0x42` -> `"ShowBank"`, handled by **both** `BankViewer:Initialize()` (`BankViewer.lua:132`, opens `BankViewerForm`) **and** `InventoryBag:OnToggleVisibilityAlways()` (`InventoryBag.lua:188`, opens personal inventory alongside the bank).
     - `0x43` -> `"ShowRealmBank"`, handled by `RealmBankViewer:Initialize()` (`RealmBankViewer.lua:135`).
   - `"ShowBank"` and `"ShowRealmBank"` have **no other emitters** in `WildStar64.exe`. The server does not send an "open bank" packet on receiving `0x07EA {unit_id, 0x42 | 0x43}`—it simply records the active bank interaction on the session (after verifying the unit exists, has `activationFlags & 0x1` / `0x10000000`, is alive, non-hostile, and within `6.0` m). If server-side validation fails, the server immediately sends **S2C `0x0237 {unit_id}`** to shut the optimistically opened client window.

### 2.3 Closing the bank window

- **Client-initiated close (`FUN_1403a71f0(world, 0, 0x65, /*send=*/ 1)`):**
  - Sets `(world + 0x6640, world + 0x6644) = (0, 0x65)`, fires `"HideBank"` (`FUN_140426890`) or `"HideRealmBank"` (`FUN_1404268d0`), and sends **C2S `0x07EA {unit_id = 0, interaction_type = 0x65}`**.
  - Triggered by all of:
    1. **Clicking the `X` button (`OnBankViewerCloseBtn`) or pressing `Esc` (`Escapable="1"`):** `wndMain:Close()` (`FUN_1400d7b40 -> FUN_1400ca0f0`) fires window event `0x0E` (`"WindowClosed"`), invoking `BankViewer:OnWindowClosed()` -> `Event_CancelBanking()` (`FUN_14042f110`), or `RealmBankViewer:OnWindowClosed()` -> `Event_CancelRealmBanking()` (`FUN_14042f140`). (`Event_CloseBankWindow` `FUN_14042e540` calls the same `FUN_1403a71f0(world, 0, 0x65, 1)`.)
    2. **Walking `> 6.0` m away, losing line of sight, or banker death/despawn:** checked every world tick in `FUN_1403e85d0` (`FUN_1403add00` failure calls `FUN_1403a71f0(world, 0, 0x65, 1)`).
    3. **Player death (`0x088C`, `FUN_14045e740`) or UI reload/reset (`FUN_14053b4a0`).**
  - **Switching directly to another NPC window:** if the player interacts with a different NPC while the bank is open, `FUN_1403a71f0` fires `"HideBank"` / `"HideRealmBank"` locally and sends `0x07EA {new_unit_id, new_type}` directly **without** sending an intermediate `{0, 0x65}`—the server must replace the active session interaction whenever any new `0x07EA` arrives.
- **Server-initiated close ([0x0237 InteractionClose](0x0237-InteractionClose.md)):**
  - Sending `0x0237 {unit_id}` when `unit_id == *(world + 0x6640)` calls `FUN_1403a71f0(world, 0, 0x65, /*send=*/ 0)`. Because `(0, 0x65)` is stored *before* `"HideBank"` -> `wndMain:Close()` -> `Event_CancelBanking()` runs, the duplicate-pair check suppresses echoing `0x07EA {0, 0x65}` back to the server.

---

## 3. Containers, Capacities, Bag Items, & Initial Load

### 3.1 `world + 0xa0` container descriptors (`FUN_1403faa60`, `FUN_1403ac780`, `FUN_1403d2e10`)

`CWorld` initializes six `0x18`-byte `{u32 location, u32 max_slots, u32 base_slots, u32 active_slots, CItem **slots}` descriptors at `world + 0xa0`:

| `ItemLocation.location` | Offset | Container | `base_slots` | `max_slots` | `active_slots` formula |
|---|---|---|---|---|---|
| **`0`** | `world + 0xa0` | **Equipped** | `31` | `31` | `31` fixed: `0..16` gear, `17..20` (`0x11..0x14`) Inventory `Bag0..Bag3`, **`21..30` (`0x15..0x1E`) Character Bank `BankBag0..BankBag9`**. |
| **`1`** | `world + 0xb8` | **Inventory** | `16` | `96` | `world + 0xc4 = 16 + sum(slot 17..20 bagSlots)` (`0`-based slots `0 .. active - 1`). |
| **`2`** | `world + 0xd0` | **Character Bank** | **`32`** | **`232`** | `world + 0xdc = 32 + sum(slot 21..30 bagSlots)` (`0`-based slots `0 .. active - 1`). Read by `Unit:GetBankItems` (`FUN_14065d040`) and `BagWindow` with `IsBank="1"` (`FUN_1406d5a40`). |
| **`10`** | `world + 0xe8` | **Shared Realm Bank** | **`20`** | **`250`** | `world + 0xf4 = count(Entitlement 74) > 0 ? (20 + 10 * count(Entitlement 75)) : 0` (`0`-based slots `0 .. active - 1`). Read by `BagWindow` with `IsSharedRealmBank="1"` (`FUN_1406d5a40`). |
| `8` | `world + 0x118` | Housing Mannequin | `85` | `85` | `85` (`5 * 17`, `FUN_1406dd860`). |
| `9` | `world + 0x130` | Costumes | `204` | `204` | `204` (`12 * 17`, `FUN_1403b11b0`). |

*(A separate `0x18`-byte descriptor at `world + 0x100` holds `location = 5` with `base = max = active = 96`.)*

The offsets follow `FUN_1403ac780(world + 0xa0, location)` (called so by `Item.GetItemFromInventoryLoc`, `FUN_140416080`), which picks the descriptor at `+0x00` for location 0, `+0x18` for 1, `+0x30` for 2, `+0x48` for 10, `+0x60` for 5, `+0x78` for 8 and `+0x90` for 9. (Corrected 2026-12-15: locations 5, 8 and 9 were listed at `+0x130`, `+0x100` and `+0x118`.)

- **8-bit slot index constraint (`inventory_id` packing):**
  `0x0569 ItemMove` (`FUN_1403b7300`), `0x0568 ItemSwap` (`FUN_1403b74e0`), `Item:GetInventoryId` (`FUN_14041a1d0`), `GameLib.ItemLocationToDragDropData` (`FUN_1406fbbd0`), and `"DDBagItem"` payloads all pack `(location, slot)` into a 16-bit integer:
  ```text
  inventory_id = ((location & 0xFF) << 8) | (slot & 0xFF)
  ```
  Consequently, `slot` **must fit in `0..255`** (`232` max for Bank = `32 + 10 * 20`; `250` max for Shared Realm Bank = `20 + 23 * 10`).

### 3.2 How Bag items encode their slot capacity in `.tbl` (`FUN_1404445d0`, `FUN_14041af50`)

A critical `.tbl` quirk derived from `Item2` loader `FUN_1404445d0`:
1. `Item2Family.tbl` row `5` (Bags) has `flags = 0x100` (`256`), ORed into runtime `*(uint32_t *)(item2 + 0x154)` (`Item2Type.flags | Item2Category.flags | Item2Family.flags`).
2. Bag `Item2Type.tbl` rows (`134, 261, 262, 263, 264`) reference `ItemSlot.tbl` row `47` (`Bag`), whose `equippedSlotFlags = 0x7FFE0000` (`2147352576` = bits `17..30`), stored at `*(uint32_t *)(item2 + 0x180)`. **Every standard bag item can therefore be equipped in either an Inventory bag slot (`17..20`) or a Character Bank bag slot (`21..30`).**
3. **`Item2.tbl` `maxStackCount` (`+0x50`) is repurposed as `bagSlots` (`*(uint32_t *)(item2 + 0x1a0)`):**
   - `FUN_1404445d0` copies `Item2.maxStackCount` into `item2 + 0x1a0`, clamping `> 1` down to `1` *unless* `(item2 + 0x154) & 4` (stackable) **or** `(item2 + 0x154) & 0x100` (bag) is set.
   - `Item:GetBagSlots()` (`FUN_14041af50`), container capacity updater `FUN_1403d2e10`, and bag-shrink check `FUN_1403aecd0` all read `item2 + 0x1a0` when `(item2 + 0x154) & 0x100 != 0` (e.g., `Item2` `4753` has `maxStackCount = 4` -> 4-slot bag; `4754` -> 6-slot bag; `5423` -> 8-slot bag; up to 20-slot bags).
   - **Server rule:** when `(Item2Family.flags | Item2Category.flags | Item2Type.flags) & 0x100 != 0`, treat `Item2.maxStackCount` as the bag's container slot bonus and enforce `stack_count = 1` on the item instance itself.

### 3.3 Initial load on world entry ([0x025E CharacterInitialize](0x025E-CharacterInitialize.md))

- Send all Character Bank items (`location = 2, slot = 0 .. active - 1`), equipped bank bags (`location = 0, slot = 21..30`), and Shared Realm Bank items (`location = 10, slot = 0 .. active - 1`) in `0x025E`'s `items` (`ItemRecord[]`) list.
- **Order inside `0x025E.items` does not matter:** `FUN_1403b5f80 -> FUN_1403b77d0 -> FUN_1403d6640` bounds-checks `slot < max_slots` (`232` for Bank, `250` for Shared Realm Bank) rather than `active_slots`, and `FUN_1403d2e10` recomputes `world + 0xdc = 32 + sum(slot 21..30 bagSlots)` whenever a bag is placed in `location = 0, slot = 21..30`.

---

## 4. Bank Bag Slot Count & Slot Purchase / Unlocking

### 4.1 How the client determines unlocked bank bag slots (`2..10`)

- `GameLib.knMaxBankBagSlots` = **`10`** (`0x14070bae2`, corresponding to `EquipmentSlot` `21..30` / `BagBtn21..BagBtn30` in `BankViewer.xml`).
- Both `GameLib.GetNumBankBagSlots()` (`FUN_1406f8cf0 -> FUN_1403b4d60`) and C++ equip validation (`FUN_1403b11b0` for `location == 0, slot in 21..30`) look up **`(property_id = 13 [BankBagSlots], object_id = 0)`** in the RB-tree at `world + 0x1c00`:
  - If present with `value_type == 1`, returns `node->int_value`; otherwise returns **`0`**.
  - **`world + 0x1c00` is populated ONLY by S2C [0x092C RewardProperties](0x092C-RewardProperties.md) (`FUN_1403ab820`).** Sending entitlements (`0x0968` / `0x0973` / `0x0918`) without `0x092C` leaves `GetNumBankBagSlots() == 0`!
- **Retail formula from `RewardPropertyPremiumModifier.tbl` + `Entitlement.tbl`:**
  - Under Western Hybrid F2P (`premiumSystemEnum = 1`):
    - Rows `30` (`tier = 0` Free) and `31` (`tier = 1` Signature): base `modifierValueInt = 2`.
    - Row `67`: `+1` (`modifierValueInt = 1`) per count of **`Entitlement` `27` (`ExtraBankSlots`, `maxCount = 8`)**.
    - Combined `Entitlement` `27` count (`FUN_1403d2140`) = `min(8, account_count(27) + character_count(27))`.
    - Effective `RewardProperty` `13` (`BankBagSlots`) = **`2 + min(8, account_count(27) + character_count(27))`** -> **`2..10` slots**.
  - *(Under China VIP `premiumSystemEnum = 2`, rows `32..35` give base `3, 7, 8, 9` for VIP tiers `0..3`.)*
- **Login requirement:** on world entry, send [0x092C RewardProperties](0x092C-RewardProperties.md) including at minimum:
  - `{property_id = 13 (BankBagSlots), object_id = 0, value_type = 1, value = unlocked_bank_bag_slots}` (`2..10`),
  - `{property_id = 26 (InventoryBagSlots), object_id = 0, value_type = 1, value = 4}`,
  - `{property_id = 14, object_id = 0, value_type = 1, value = 1}` (required so `FUN_1403a6930` allows right-click mail/guild-bank item actions).

### 4.2 Purchasing / unlocking additional bank bag slots (`BankViewer.lua`)

In Drop 6 (1.7.8), bank bag slots are unlocked through the in-game Storefront rather than a direct gold-deduction opcode:
1. **UI `+` button visibility (`BankViewer.lua:207-226, 354-363`):**
   - `BankViewer` checks `StorefrontLib.IsLinkValid(StorefrontLib.CodeEnumStoreLink.BankSlots)` (`FUN_1404f1560`, `StoreLink.tbl` row `2`: `enumName = 'BankSlots'`, `accountItemId = 93`).
   - If `IsLinkValid` is `false` (no store link/offer configured), `BankViewer` renders only the `1 .. nNumBagSlots` unlocked bag slots and hides the locked/MTX slots cleanly.
   - If `IsLinkValid` is `true` and `nNumBagSlots < 10`, slot `nNumBagSlots + 1` shows the `MTXUnlock` button (`UnlockMoreBankSlots`), which calls `StorefrontLib.OpenLink(2)` (`FUN_1404f16c0 -> FUN_1403fa580`, firing `OpenStoreLinkSingle` on the protected `Storefront` addon).
2. **Store purchase (`StorefrontLib.PurchaseOffer`, `FUN_1404f1150`):**
   - Sends C2S `0x082A` (`FUN_140450720`, self purchase) or `0x0828` (`FUN_1404507e0`, gift/account purchase).
   - `AccountItem.tbl` defines two `ExtraBankSlots` (`Entitlement` `27`) items (both guarded by `Prerequisite` `38988`: `count(Entitlement 27) < 8`):
     - **`AccountItem` `93`:** `entitlementScopeEnum = 1` (**Character**), `entitlementCount = 1`, `storeIdentifierUpsell = 'BankSlots'`.
     - **`AccountItem` `92`:** `entitlementScopeEnum = 2` (**Account**), `entitlementCount = 3`.
3. **Server grant sequence (packet order matters!):**
   When granting additional bank bag slots (whether from a store offer, command, or custom unlock):
   1. **First**, send **S2C [0x092C RewardProperties](0x092C-RewardProperties.md)** with `{property_id = 13, object_id = 0, value_type = 1, value = new_total_bank_bag_slots}` (`2..10`) to update `world + 0x1c00`.
   2. **Second**, send **S2C [0x0918 CharacterEntitlementUpdate](0x0918-CharacterEntitlementUpdate.md)** `{entitlement_id = 27, count = new_char_count}` (for character-scoped grants) or **S2C [0x0973 AccountEntitlementUpdate](0x0973-AccountEntitlementUpdate.md)** `{entitlement_id = 27, count = new_acct_count}` (for account-scoped grants).
   - Why this order is mandatory: `BankViewer.lua:135-136, 346-352` listens to `CharacterEntitlementUpdate` / `AccountEntitlementUpdate` (and **not** `UpdateRewardProperties`), sets the window title to `Bank_BuySuccess` for 12 s, and immediately calls `self:Build() -> GameLib.GetNumBankBagSlots()`. Sending `0x092C` first guarantees `GetNumBankBagSlots()` already returns the new count when `Build()` runs.

*(Shared Realm Bank unlock/slots work similarly via `StoreLink` `20` `UnlockRealmBank` -> `AccountItem` `3084` -> `Entitlement` `74` `SharedRealmBankUnlock` [max 1, base 20 slots] and `StoreLink` `21` `RealmBankSlots` -> `AccountItem` `3085` -> `Entitlement` `75` `SharedRealmBankSlots` [max 23, `+10` slots each], granted via **S2C `0x0973`**, which directly recomputes `world + 0xf4` in `FUN_1400062c0` without needing `0x092C`.)*

---

## 5. Item Moves, Bank Bag Equipping, & Stack Splitting

### 5.1 Right-click quick deposit & withdraw (C2S `0x00B6`)

- **Inventory -> open Bank / Shared Realm Bank:** right-clicking any item in Inventory while `world + 0x6644` is `0x42` or `0x43` sends **[0x00B6 BankQuickMoveRequest](0x00B6-BankQuickMoveRequest.md)** `{item_guid, to_bank = 1}` (`FUN_1406d34c0`).
- **Bank / Shared Realm Bank -> Inventory:** right-clicking any item in `BankViewer` (`IsBank="1"`, container `2`) or `RealmBankViewer` (`IsSharedRealmBank="1"`, container `10`) sends **`0x00B6`** `{item_guid, to_bank = 0}`.
- Does **not** set the client's `0x309` pending-item lock; the server picks the destination slot (or merges into an existing partial stack) and answers with `0x0569` (or `0x017F` + `0x0148`), or `0x056A` on error.

### 5.2 Drag-and-drop moves, swaps, & stack merges (C2S `0x0182`)

- Dragging an item from `BagWindow` (`FUN_1406d48c0`) or `ItemSlotWindow` (`FUN_1406d8e10` / `FUN_1406d9120`) starts a `"DDBagItem"` drag carrying `inventory_id = ((src_loc & 0xFF) << 8) | (src_slot & 0xFF)`.
- Dropping onto a `BagWindow` cell (`FUN_1406d50f0`) calls `FUN_1403c17d0(world, &source, &destination, 0)` -> **C2S [0x0182 ItemMoveRequest](0x0182-ItemMoveRequest.md)**:
  - **Sorting note (`BagWindow::SetSort`, `bagWindow + 0x824`):** when client-side bag sorting is enabled (`Options -> Sort`), dragging *within the same container* (`src_loc == dst_loc`) is ignored unless dropping onto a stackable item with the **same `Item2` ID** (`max_stack > 1`); **cross-container drags (`1 <-> 2`, `1 <-> 10`, `1 <-> 0`, `2 <-> 0`) always send `0x0182`** even when sorting is enabled (`FUN_1406d50f0`).
- **Client-side validation (`FUN_1403ad100`):**
  - Requires `world + 0x6644 == 0x42` (`Bank` open) whenever `source` or `destination` is `location == 2` **or** `(location == 0 && slot in 21..30)` (else fails locally with error `2`).
  - Requires `world + 0x6644 == 0x43` (`SharedRealmBank` open) whenever `source` or `destination` is `location == 10` (else error `2`), and requires `item->CanMoveToSharedRealmBank()` (`vtable + 0x68 != 0`, else error `0x2b`).
  - Starts the 10 s local pending-item cooldown (`type 3, id 0x309`) when `0x0182` is sent.

### 5.3 Equipping, swapping, & unequipping Bank Bags (`location = 0, slot = 21..30`)

`BankViewer.xml` defines `BagBtn21..BagBtn30` as `ItemSlotWindow` controls with `EquipmentSlot="21"`..`"30"` (`itemSlotWnd + 0x404 = {location = 0, slot = 21..30}`).
- **Equip / swap:** dragging a bag item onto `BagBtn21..BagBtn30` (`FUN_1406d8c90` accepts `"DDBagItem"`) or dragging between `BagBtn21..BagBtn30` and any `BagWindow` slot sends **C2S `0x0182`** with `location = 0, slot = 21..30`. (Right-clicking a bag inside Inventory while the bank is open sends `0x00B6` to *store* the bag in container `2`, not equip it.)
- **Right-click unequip on `BagBtn21..BagBtn30` (`FUN_1406d8e10`):** scans Inventory (`location = 1`, `0 .. active_slots - 1`) for the first empty slot and sends **C2S `0x0182`** `{source = {0, slot}, destination = {1, first_empty_inv_slot}}`.
- **Capacity-loss / non-empty bag validation (`FUN_1403b11b0` + `FUN_1403aecd0`, must also be enforced by the server):**
  1. `slot - 21 < GameLib.GetNumBankBagSlots()` (unlocked via `RewardProperty` `13`), else error `0x1f` (`31`).
  2. Item must have bag flag `(item2 + 0x154) & 0x100` and `equippedSlotFlags & (1 << slot)`, else error `0x14` (`20`).
  3. **Shrinking or removing a bank bag (`FUN_1403aecd0`):** if `source` is `location = 0, slot = 21..30` and the move removes the bag or swaps it with a smaller bag (`old_bag_slots > new_bag_slots`), let `lost_slots = old_bag_slots - new_bag_slots`, plus `+1` if `destination` is an empty slot inside Character Bank (`location = 2`) itself! The move is **rejected with error `0x23` (`35`)** unless Character Bank (`location = 2`) currently has at least that many empty slots within `0 .. active_slots - 1`.
  4. **Sparse high-index slot compaction warning for the server:** `FUN_1403aecd0` only counts *how many* empty slots exist in `0 .. active_slots - 1`, whereas `FUN_1403d2e10` immediately lowers `world + 0xdc` (`active_slots = 32 + sum(slot 21..30 bagSlots)`) when a bag is removed! If the player had an item sitting at a high slot index `>= new_active_slots` (with empty holes at lower indices), leaving that item at `slot >= new_active_slots` would hide it beyond `active_slots` in `BagWindow` and `Unit:GetBankItems` (`FUN_14065d040`). When unequipping or downsizing a bank (or inventory) bag, the server should either relocate any items at `slot >= new_active_slots` into lower empty slots via `0x0569 ItemMove` before/with the bag move, or require slots `new_active_slots .. old_active_slots - 1` to be empty (or compacted).
- **UI refresh quirk on bank bag equip (`BankViewer.lua:138, 252-265`):**
  - `0x0569` / `0x0568` immediately updates `world + 0xdc` (`active_slots`, resizing the `MainBagWindow` grid) and updates the `BagBtn21..30` icon (`FUN_1406d8920`), and fires `PlayerEquippedItemChanged`. However, `BankViewer.lua` updates the numeric `BagCount` text overlay on `BagBtn21..30` inside `RefreshBagCount()`, which is bound to `PersonaUpdateCharacterStats` (and window resize / `ShowBank`), not `PlayerEquippedItemChanged`.

### 5.4 Stack splitting (C2S `0x017D`)

- Shift-clicking an item with `stack_count >= 2` in Inventory, Bank, or Shared Realm Bank fires `SplitItemStack(item)` (`FUN_1406d34c0`). `InventoryBag.lua:804-832` opens the split picker and calls `StartSplitStack`, starting a `"DDItemSplitStack"` drag.
- Dropping onto an empty cell (`cell_state == 1`) or same-`Item2` stackable cell (`cell_state == 2`) in Inventory (`1`), Bank (`2`), or Shared Realm Bank (`10`) calls `FUN_1403c0b20` -> **C2S [0x017D ItemSplitRequest](0x017D-ItemSplitRequest.md)** `{u64 item_guid, ItemLocation destination, u32 count}` (except when `count == full_stack` onto an empty cell, where `FUN_1406d50f0` sends `0x0182` instead). Starts the `0x309` pending lock.

### 5.5 Server response & `0x309` pending-cooldown rules

Every `0x0182` and `0x017D` starts client cooldown `(type = 3, id = 0x309)` for 10 s, blocking further item moves until cleared!
- **Messages that clear `0x309` on the client:**
  - [0x0569 ItemMove](0x0569-ItemMove.md) (`FUN_1403b7300`) — move to empty slot.
  - [0x0568 ItemSwap](0x0568-ItemSwap.md) (`FUN_1403b74e0`) — swap two occupied slots.
  - [0x017F ItemStackCount](0x017F-ItemStackCount.md) (`FUN_1403b7d40`) — stack count changed (merge or split).
  - [0x056A ItemOperationError](0x056A-ItemOperationError.md) (`FUN_1403b7260`) — operation failed.
- **Messages that do NOT clear `0x309` by themselves:**
  - [0x0111 ItemAdd](0x0111-ItemAdd.md) and [0x0148 ItemRemove](0x0148-ItemRemove.md)!
  - Therefore:
    - **Full stack merge (`source` completely absorbed into `destination`):** send **`0x017F`** on `destination` (clears `0x309` and updates count) **plus** **`0x0148`** on `source` (deletes consumed item).
    - **Partial stack merge (`source` partially absorbed into `destination`):** send **`0x017F`** on `source` and **`0x017F`** on `destination`.
    - **Stack split (`source` split into empty `destination`):** send **`0x017F`** on `source` (clears `0x309` and reduces source count) **plus** **`0x0111`** (`reason = 0`) creating the new stack at `destination`.

---

## 6. Confidence & Open Questions

- **High confidence (derived directly from `WildStar64.exe`, `.tbl` files, and stock UI Lua/XML):**
  - Banker (`0x42`, `Creature2.activationFlags & 0x1`) and Shared Realm Bank (`0x43`, `& 0x10000000`) unit activation, 6.0 m range + LoS check, optimistic client-side `ShowBank` / `ShowRealmBank` on `0x07EA`, and all client/server close paths (`0x07EA {0, 0x65}` and `0x0237`).
  - Container IDs, base/max/active slot formulas (`location = 2` Bank base `32` max `232`; `location = 0` `slot = 21..30` `BankBag0..BankBag9`; `location = 10` Shared Realm Bank base `20` max `250`), 8-bit `inventory_id` slot packing, `0x025E` initial item load, and `Item2.maxStackCount` -> `bagSlots` (`item2 + 0x1a0`) repurposing on `Item2Family` `5` (`flags & 0x100`).
  - Absence of any gold-based `BuyBankBagSlot` opcode in 1.7.8; mandatory `0x092C` (`RewardProperty` `13` `BankBagSlots`) -> `0x0918` / `0x0973` (`Entitlement` `27` `ExtraBankSlots`) ordering for `GameLib.GetNumBankBagSlots()` and `BankViewer:OnEntitlementUpdate`.
  - C2S `0x00B6` 65-bit quick-move wire layout and right-click triggers, `0x0182` drag-drop / bag-equip / right-click bag-unequip flows, `0x017D` stack split flow, non-empty bank bag removal validation (`FUN_1403aecd0`), and `0x309` pending-lock clearing rules.
- **Unproven from client binary alone (server policy / pending a live capture):**
  1. **Quick-move (`0x00B6`) destination policy:** whether retail merged into partial stacks in the destination container before placing into the lowest-index empty slot, or went straight to the first empty slot.
  2. **High-slot compaction on bag removal:** whether retail rejected unequipping a bank bag if any item occupied `slot >= new_active_slots` even when lower slots were empty, or automatically compacted high-slot items into lower empty slots via `0x0569`. (Compacting or rejecting `slot >= new_active_slots` both prevent stranded invisible items.)
  3. **Exact `0x056A` error codes** emitted by the retail server on server-detected failures (the client's own local `FUN_1403ad100` / `FUN_1403b11b0` / `FUN_1403aecd0` codes `2`, `0x14`, `0x1f`, `0x23`, `0x2b` are proven).
