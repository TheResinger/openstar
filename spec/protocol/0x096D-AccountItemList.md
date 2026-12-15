---
opcode: 0x096D
name: AccountItemList
direction: S2C
client_functions:
  read: FUN_140080630
  dispatcher: FUN_140003fb0
  handler: FUN_140004ae0
  uses: FUN_1400a9c20, FUN_140006000, FUN_1404e3e10
status: derived
date: 2026-11-18
---

# 0x096D AccountItemList (S2C)

Bulk login / world-entry snapshot of **Bound Account Inventory** (`mgr+0x68`, read by `AccountItemLib.GetAccountItems()` `FUN_1404e3e10`), and the sole mechanism by which the client computes its balances of `AccountCurrencyType` `1` (`CREDD`), `2` (`RealmTransfer`), and `3` (`NameChange`).

**Where in the flow:** pregame character select and world entry: replaces `mgr+0x68` with all bound `AccountItemRecord`s currently claimable by the account/character. Incremental additions and removals use S2C [0x0975 AccountItemAdd](0x0975-AccountItemAdd.md) and [0x097C AccountItemRemove](0x097C-AccountItemRemove.md). See [_STORE.md](_STORE.md#6-post-purchase-account-inventory--claiming-flow).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of bound `AccountItemRecord` entries (`+0x00`) |
| 1 | count x struct | AccountItemRecord[count] | `items` | bound account items (`*(+0x08)`, `FUN_1400a9c20`, 180 bits each; see [_STRUCTS.md](_STRUCTS.md#accountitemrecord)) |

## Behaviour

- **`FUN_140004ae0(mgr, msg)`** (tail-called by the dispatcher `FUN_140003fb0` at `0x1400040c4`, so nothing clears `mgr+0x68` first; corrected 2026-12-14 from `FUN_140004ae0` / `FUN_140006000`):
  - Inserts each `AccountItemRecord` via `FUN_140006000(mgr, rec, 1)`: a `guid` already in `mgr+0x68` is skipped; otherwise it looks up `AccountItem.tbl` by `account_item_id`, adds 1 to `mgr+0xcc` when `instantEventEnum == 1`, adds **1** (not `accountCurrencyAmount`) to `mgr + 0xd0 + currency * 8` when `accountCurrencyEnum` is `1..0x12`, and appends `{guid, account_item_id}` to `mgr+0x68` (0x40-byte entries). The `1` argument leaves the item out of the new set (`mgr+0x48`).
  - Fires `"AccountInventoryUpdate"` (deferred through `FUN_1400a8020` in a world) and `"AccountItemUpdate"`.
- **Multi-redeem items (`(AccountItem.flags & 0x2) != 0`):** omit from `0x096D` on characters that have already redeemed a one-per-character `multiRedeem` item so `AccountInventory.lua` only offers it on characters that have not yet taken it.

## Confidence and open questions

- **High confidence:** exact reader `FUN_140080630` -> `FUN_1400a9c20`, handler `FUN_140004ae0` / `FUN_140006000`, `CREDD`/`RealmTransfer`/`NameChange` counter maintenance, and Lua `FUN_1404e3e10`.
- **Unproven from client binary alone:** unread `AccountItemRecord` fields `5-bit unknown_0c` and `1-bit unknown_10` (`0` safe).

## Evidence
