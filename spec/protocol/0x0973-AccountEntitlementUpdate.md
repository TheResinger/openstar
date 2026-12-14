---
opcode: 0x0973
name: AccountEntitlementUpdate
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: FUN_140003fb0 (case 0x0973 at 0x140004168)
  upsert: FUN_1400062c0
  uses: FUN_140014f10, FUN_1403d2140, FUN_1403d2200, FUN_1404312a0, FUN_1404356b0, FUN_140021400, FUN_1403b8380, FUN_1404e4700, FUN_1404e4960, FUN_1404e4ea0
status: derived
date: 2026-11-18
---

# 0x0973 AccountEntitlementUpdate (S2C)

Upserts a single account-scoped entitlement count into the persistent `AccountItemMgr` (`*(DAT_140c635f0 + 0x15d0)`), announces newly unlocked or increased entitlements in chat when in world, recomputes Shared Realm Bank capacity when IDs `74` or `75` change, and fires the Lua `AccountEntitlementUpdate` event.

**Where in the flow:** both pregame (character select / character creation) and in world, routed at the top level of `FUN_140014f10` (`0x1400155a0`) before state-specific dispatchers. Used for incremental account-scoped grants/updates after the initial login bulk load ([0x0968 AccountEntitlements](0x0968-AccountEntitlements.md)), such as purchasing or claiming account-wide bank bag slots (`AccountItem` `92` -> `Entitlement` `27` `ExtraBankSlots` `+3`) or Shared Realm Bank unlocks/expansions (`AccountItem` `3084` -> `Entitlement` `74` `SharedRealmBankUnlock`; `AccountItem` `3085` -> `Entitlement` `75` `SharedRealmBankSlots`). Character-scoped single updates use [0x0918 CharacterEntitlementUpdate](0x0918-CharacterEntitlementUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `entitlement_id` | `Entitlement.tbl` ID (`+0x00`; 32 bits here and in `0x0968`, vs 14 bits in `0x0918`) |
| 1 | 32 | u32 | `count` | account-scoped entitlement count (`+0x04`; `0` = not held / cleared) |

Types: `u32` = 32-bit unsigned integer, LSB first in the stream. Total payload size is **64 bits** (`8` bytes, `FUN_14007a040`).

## Behaviour

- **Top-level dispatch (`FUN_140014f10` -> `FUN_140003fb0` -> `FUN_1400062c0`):**
  - `FUN_140003fb0` case `0x0973` calls `FUN_1400062c0(accountItemMgr, msg, /*bForLoad=*/ 0)` (whereas `0x0968` passes `bForLoad = 1` and additionally runs `(*DAT_140c658d0)()` + Steam ticket `FUN_140055a40`).
- **Upsert & world behaviour (`FUN_1400062c0` when `DAT_140c65898 != 0`):**
  - Upserts `{u64 0, u32 entitlement_id, u32 count}` into `mgr + 0x98` (`count` at `mgr + 0xa0`).
  - Because `bForLoad == 0`, if the account count increased (`old_count < count` or newly appended with `count != 0`) and `Entitlement[id]` does not have `flags & 2`, builds `strUnlockAnnouncement` (`FUN_1403d2200`, `LocalizedText` `0xB2C93`) and prints it to chat channel `2` (`FUN_140003890`).
  - Fires `AccountEntitlementUpdate(tEntitlementInfo, strUnlockAnnouncement, false)` on world addons (`FUN_1404312a0` on `*(world + 0x7340)`) and protected addons (`FUN_1404356b0` on `*(world + 0x7fe0)`).
  - Calls `FUN_140575dd0()` (if `DAT_140c65b78 != 0`) and notifies `(*DAT_140c658d0)->OnEntitlementUpdated(DAT_140c658d0, id, FUN_1403d2140(world, id), 0)`.
  - **Shared Realm Bank capacity recompute:** when `entitlement_id` is `74` (`0x4A`, `SharedRealmBankUnlock`) or `75` (`0x4B`, `SharedRealmBankSlots`), immediately updates container `10`'s active slot count at `world + 0xf4 = FUN_1403d2140(world, 74) != 0 ? (*(int *)(world + 0xf0) + 10 * FUN_1403d2140(world, 75)) : 0` (`20 + 10 * count(75)`, up to `250`). `RealmBankViewer:OnEntitlementUpdate` (`RealmBankViewer.lua:311-321`) simultaneously rebuilds the `RealmBankViewer` UI, hiding `LockedBlocker` once `count(74) > 0`.
  - **Character Bank bag slot interaction ([_BANK.md](_BANK.md)):** when `entitlement_id == 27` (`ExtraBankSlots`), `BankViewer:OnEntitlementUpdate` (`BankViewer.lua:346-352`) displays `Bank_BuySuccess` and calls `self:Build()`. As with `0x0918`, send [0x092C RewardProperties](0x092C-RewardProperties.md) (`RewardProperty` `13`) **before** `0x0973` so `GameLib.GetNumBankBagSlots()` (`world + 0x1c00`) already reflects the updated slot count.
- **Pregame behaviour (`DAT_140c66da8` state `+0x170 != 5`):**
  - Fires `AccountEntitlementUpdate({nEntitlementId, nCount}, "", false)` on `*(pregame + 0x48)`, and for newly appended IDs calls `FUN_140021400` -> `FUN_140021d40` (refreshing race/class unlock options such as `61` Chua Warrior and `62` Aurin Engineer).
- For the full catalog of all 60 `Entitlement.tbl` IDs and their client consumers, see [0x0968 AccountEntitlements](0x0968-AccountEntitlements.md).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `Entitlement.tbl`, `AccountItem.tbl`, `BankViewer.lua`, and `RealmBankViewer.lua`):** registration (`0x14006de3b..0x14006de67`), 64-bit wire layout (`FUN_14007a040`), pregame+world dispatch (`FUN_140014f10` -> `FUN_140003fb0` -> `FUN_1400062c0` with `bForLoad = 0`), Shared Realm Bank `world + 0xf4` recomputation, and `BankViewer` / `RealmBankViewer` event handling.
- **Unproven from client binary alone:** none for wire layout or client handling; live capture verification is pending.

## Evidence

- Registry entry: opcode 2419 (`0x14006de3b..0x14006de67`).
- Capture verification is pending.
