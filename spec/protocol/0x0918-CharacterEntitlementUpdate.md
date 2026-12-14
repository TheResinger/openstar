---
opcode: 0x0918
name: CharacterEntitlementUpdate
direction: S2C
client_functions:
  read: FUN_14007a220
  dispatch: 0x1403f1017 (in FUN_1403ec6a0)
  handler: FUN_1403d1e40
  uses: FUN_1403d2140, FUN_1403d2200, FUN_1404313e0, FUN_1404356b0, FUN_1404e4af0, FUN_1404e4cf0, FUN_1404e4ea0, FUN_1403b5f80, FUN_140436310
status: derived
date: 2026-11-18
---

# 0x0918 CharacterEntitlementUpdate (S2C)

Upserts a single character-scoped entitlement count into the active character's entitlement list (`world + 0x7f58`), announces newly unlocked or increased entitlements in chat, and fires the Lua `CharacterEntitlementUpdate` event.

**Where in the flow:** in world, when the player claims or purchases a character-scoped entitlement (such as `AccountItem` `93` via `StoreLink` `2` `BankSlots`, which grants `+1` of `Entitlement` `27` `ExtraBankSlots` with `entitlementScopeEnum = 1`). Initial character-scoped entitlements on login are carried in [0x025E CharacterInitialize](0x025E-CharacterInitialize.md) (`records_500`), which calls the same upsert helper `FUN_1403d1e40` with `bForLoad = 1`. Account-scoped updates use [0x0973 AccountEntitlementUpdate](0x0973-AccountEntitlementUpdate.md) (single) and [0x0968 AccountEntitlements](0x0968-AccountEntitlements.md) (bulk).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `entitlement_id` | `Entitlement.tbl` ID (`+0x00`, `0..16383`; note 14 bits here and in `0x025E.records_500`, vs 32 bits in `0x0968` / `0x0973`) |
| 1 | 32 | u32 | `count` | character-scoped entitlement count (`+0x04`; `0` = cleared) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u32` = 32-bit unsigned integer. Total payload size is **46 bits** (`FUN_14007a220`).

## Behaviour

- **Upsert into `world + 0x7f58` (`FUN_1403d1e40(world, entitlement_id, count, /*bForLoad=*/ 0)`):**
  - Searches `world + 0x7f58` (`count` at `world + 0x7f60`, 16-byte entries `{u64 0, u32 entitlement_id, u32 count}`) for `entitlement_id`; overwrites `+0x0c` if present or appends a new 16-byte entry if absent.
- **Unlock announcement (`FUN_1403d2200` + `FUN_140003890`):**
  - Because `0x0918` passes `bForLoad = 0` (`XOR R9D, R9D` at `0x1403f101d`), whenever the character count increased (`old_count < count` on an existing row, or `count != 0` on a newly appended row) and `Entitlement[id]` exists without hidden flag `flags & 2`, `FUN_1403d2200` formats `LocalizedText` `0xB2C93` with `Entitlement.localizedTextIdName` (`+0x14`) into `strUnlockAnnouncement` and prints it to chat channel `2` via `FUN_140003890`.
- **Addon events & combined count (`FUN_1403d2140`):**
  - Fires `CharacterEntitlementUpdate(tEntitlementInfo, strUnlockAnnouncement, false)` on normal world addons (`FUN_1404313e0` on `*(world + 0x7340)`) and protected addons (`FUN_1404356b0` on `*(world + 0x7fe0)`).
  - Recomputes the combined account + character count via `FUN_1403d2140(world, entitlement_id)` (clamped to `Entitlement.maxCount`, exposed in Lua as `AccountItemLib.GetEntitlementCount(id)` `FUN_1404e4ea0`) and notifies `(*DAT_140c658d0)->OnEntitlementUpdated(DAT_140c658d0, entitlement_id, combined_count, 0)` (`vtable + 0x08`).
  - Character-only Lua readers `AccountItemLib.GetCharacterEntitlement(id)` (`FUN_1404e4cf0`) and `GetCharacterEntitlements()` (`FUN_1404e4af0`) read `world + 0x7f58` directly (omitting `flags & 2` rows via `FUN_1404e41f0`).
- **Bank bag slot purchase interaction ([_BANK.md](_BANK.md)):**
  - `BankViewer.lua:135, 346-352` registers `CharacterEntitlementUpdate -> OnEntitlementUpdate`. When `tEntitlement.nEntitlementId == 27` (`ExtraBankSlots`), `BankViewer` displays `Bank_BuySuccess` in the header for 12 s and calls `self:Build()`, which queries `GameLib.GetNumBankBagSlots()` (`FUN_1403b4d60`, backed by [0x092C RewardProperties](0x092C-RewardProperties.md) `RewardProperty` `13` in `world + 0x1c00`).
  - **Server packet order:** send [0x092C](0x092C-RewardProperties.md) (updating `RewardProperty` `13` to the new slot count) **before** `0x0918`, so `world + 0x1c00` already holds the new value when `BankViewer:OnEntitlementUpdate` runs `self:Build()`.
  - Note: unlike `FUN_1400062c0` (`0x0968`/`0x0973`), `FUN_1403d1e40` does **not** recompute `world + 0xf4` for Shared Realm Bank entitlements `74`/`75` (`SharedRealmBankUnlock`/`Slots` are account-scoped in `AccountItem` `3084`/`3085` and must be sent via `0x0968` / `0x0973`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `Entitlement.tbl`, `AccountItem.tbl`, and `BankViewer.lua`):** registration (`0x14006ec20..0x14006ec4c`), 46-bit wire layout (`FUN_14007a220`), world dispatch (`0x1403f1017` -> `FUN_1403d1e40`), chat announcement (`FUN_1403d2200`), `CharacterEntitlementUpdate` event emission, and ordering requirement with `0x092C`.
- **Unproven from client binary alone:** none for wire layout or client handling; live capture verification is pending.

## Evidence

- Registry entry: opcode 2328 (`0x14006ec20..0x14006ec4c`).
- Dispatch entry: world dispatcher case 2328 (`0x1403f1017` -> `FUN_1403d1e40`).
- Capture verification is pending.
