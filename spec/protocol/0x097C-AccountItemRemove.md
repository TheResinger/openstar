---
opcode: 0x097C
name: AccountItemRemove
direction: S2C
client_functions:
  read: FUN_1400806f0
  dispatcher: FUN_140003fb0
  handler: FUN_140004c40
  uses: FUN_1400a8020
status: derived
date: 2026-11-18
---

# 0x097C AccountItemRemove (S2C)

Removes a bound `AccountItemRecord` matching `guid` from Bound Account Inventory (`mgr+0x68`), decrements item-backed currency counters (`CREDD` `1`, `RealmTransfer` `2`, `NameChange` `3`), and fires `"AccountInventoryUpdate"` + `"AccountItemUpdate"`.

**Where in the flow:** pregame or in world: sent after C2S [0x0839 TakeAccountItem](0x0839-TakeAccountItem.md) consumes a single-redeem (`(AccountItem.flags & 0x2) == 0`) bound item, after C2S [0x0770 RedeemCREDD](0x0770-RedeemCREDD.md) consumes a C.R.E.D.D., or when a rename/transfer token is spent on Character Select. Omit for repeatable `multiRedeem` (`flags & 0x2`) items that remain available on the account. See [_STORE.md](_STORE.md#6-post-purchase-account-inventory--claiming-flow).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `guid` | `AccountItemRecord.guid` to remove (`+0x00`, `FUN_14006c120`) |

## Behaviour

- **`FUN_140004c40(mgr, msg)`:** erases `guid` from `mgr+0x68` and `mgr+0x48`, decrements `mgr + 0xd0 + currency * 8` by 1 when `AccountItem.accountCurrencyEnum` is `1..0x12` and `mgr+0xcc` when `instantEventEnum == 1`, and fires `"AccountInventoryUpdate"` + `"AccountItemUpdate"`.

## Confidence and open questions

- **High confidence:** 64-bit `guid` reader `FUN_1400806f0` and handler `FUN_140004c40`.
- **Unproven from client binary alone:** none.

## Evidence
