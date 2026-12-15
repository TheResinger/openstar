---
opcode: 0x097D
name: AccountPendingItemGroupRemove
direction: S2C
client_functions:
  read: FUN_1400805d0
  dispatcher: FUN_140003fb0
  handler: FUN_1400047c0
  uses: FUN_1400a8020
status: derived
date: 2026-11-18
---

# 0x097D AccountPendingItemGroupRemove (S2C)

Removes a pending/escrow group matching `group_id` from `mgr+0x38` and fires `"AccountPendingItemsUpdate"` + `"AccountItemUpdate"`.

**Where in the flow:** pregame or in world: sent after C2S [0x0233 ClaimPendingItemGroup](0x0233-ClaimPendingItemGroup.md), [0x03F1 GiftPendingItemGroupToAccount](0x03F1-GiftPendingItemGroupToAccount.md), [0x03F2 GiftPendingItemGroupToCharacter](0x03F2-GiftPendingItemGroupToCharacter.md), or [0x07C6 ReturnPendingGift](0x07C6-ReturnPendingGift.md) removes an escrow group. Follow with [0x0970 AccountOperationResults](0x0970-AccountOperationResults.md). See [_STORE.md](_STORE.md#6-post-purchase-account-inventory--claiming-flow).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `group_id` | `AccountPendingItemRecord.group_id` to remove (`+0x00`, `FUN_140336a40`) |
| 1 | 1 | bits | `unknown_claimed_flag` | 1-bit flag (`+0x08`, `FUN_14006c090`); unread by `FUN_1400047c0` (`1` when claimed, `0` when gifted/returned is conventional; either works) |

## Behaviour

- **`FUN_1400047c0(mgr, msg)`:** searches `mgr+0x38` (`count` `mgr+0x40`) for `group_id`, frees all `AccountPendingItemRecord`s in that group, removes their `guid`s from the new set (`mgr+0x10`, which `FUN_1404e2120` reads for `bIsNew`), and fires `"AccountPendingItemsUpdate"` + `"AccountItemUpdate"`.

## Confidence and open questions

- **High confidence:** exact reader `FUN_1400805d0` (`wstring` + `1` bit) and handler `FUN_1400047c0`.
- **Unproven from client binary alone:** server-side meaning of unread `1-bit unknown_claimed_flag`.

## Evidence
