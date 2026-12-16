---
opcode: 0x0975
name: AccountItemAdd
direction: S2C
client_functions:
  read: FUN_140080620
  dispatcher: FUN_140003fb0
  handler: FUN_1400049b0
  uses: FUN_1400a9c20, FUN_140006000, FUN_1400a8020, FUN_1404e3e10
status: derived
date: 2026-11-18
---

# 0x0975 AccountItemAdd (S2C)

Appends a single newly bound `AccountItemRecord` to Bound Account Inventory (`mgr+0x68`), marks its `guid` in `mgr+0x48` (`bIsNew = true`), updates item-backed currency counters (`1..3`), and fires `"AccountInventoryUpdate"` + `"AccountItemUpdate"`.

**Where in the flow:** pregame or in world: sent when C2S [0x0233 ClaimPendingItemGroup](0x0233-ClaimPendingItemGroup.md) binds an escrow group to the account, or directly on C2S [0x082A StorefrontPurchaseOffer](0x082A-StorefrontPurchaseOffer.md) when buying a non-giftable (`flags & 0x1` or OmniBit-purchased) `AccountItem`. See [_STORE.md](_STORE.md#6-post-purchase-account-inventory--claiming-flow).

## Fields in wire order

Fixed 180 bits (`0xb4`, `AccountItemRecord` in [_STRUCTS.md](_STRUCTS.md#accountitemrecord)):

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `guid` | unique bound account-item instance ID (`+0x00`, echoed in [0x0839](0x0839-TakeAccountItem.md) / [0x097C](0x097C-AccountItemRemove.md)) |
| 1 | 32 | u32 | `account_item_id` | `AccountItem.tbl` ID (`+0x08`) |
| 2 | 5 | bits | `unknown_0c` | 5-bit value (`+0x0c`, unread by `FUN_1404e3e10`; `0` safe) |
| 3 | 1 | bits | `unknown_10` | 1-bit flag (`+0x10`, unread by `FUN_1404e3e10`; `0` safe) |
| 4 | struct | ItemCharacterIdentity | `identity` | `{14-bit realm_id, u64 character_id}` (`+0x18..+0x27`, `FUN_1400852f0`; `{0, 0}` for account-wide items) |

## Behaviour

- **`FUN_1400049b0(mgr, msg)`:** inserts into `mgr+0x68` via `FUN_140006000(mgr, rec, 0)` (skipped when the `guid` is already there; counts 1 toward `mgr + 0xd0 + accountCurrencyEnum * 8` for currencies `1..0x12` and toward `mgr+0xcc` for `instantEventEnum == 1`), adds `guid` to the "newly added" set `mgr+0x48` (its tree head at `mgr+0x50`, which `GetAccountItems` `FUN_1404e3e10` reads for `bIsNew`), and fires `"AccountInventoryUpdate"` (via `FUN_1400a8020`) + `"AccountItemUpdate"`.

## Confidence and open questions

- **High confidence:** 180-bit reader `FUN_140080620` -> `FUN_1400a9c20` and handler `FUN_1400049b0`.
- **Unproven from client binary alone:** unread fields `unknown_0c` and `unknown_10`.

## Evidence
