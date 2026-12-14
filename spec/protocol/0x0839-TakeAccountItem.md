---
opcode: 0x0839
name: TakeAccountItem
direction: C2S
client_functions:
  size: FUN_14007d830
  write: FUN_14007d840
  sender: FUN_140006d00
  uses: FUN_140016010, FUN_1404e5080
status: derived
date: 2026-11-18
---

# 0x0839 TakeAccountItem (C2S)

Redeems/claims a bound `AccountItemRecord` (`mgr+0x68`) onto the currently logged-in character. Wrapped inside C2S `0x038C` selector `0x0B` (`11`) via `FUN_140016010` (world only).

**Where in the flow:** in world (`UI/AccountInventory/AccountInventory.lua`): sent by `AccountItemLib.TakeAccountItem(index)` (`FUN_1404e5080` -> `FUN_140006d00`). Answered by:
1. Delivering the grant (`Item2` via S2C [0x0111 ItemAdd](0x0111-ItemAdd.md); character entitlement via [0x0918](0x0918-CharacterEntitlementUpdate.md) + [0x092C](0x092C-RewardProperties.md); account entitlement via [0x0973](0x0973-AccountEntitlementUpdate.md); account currency via [0x0967](0x0967-AccountCurrencyUpdate.md));
2. Removing the bound record via S2C [0x097C AccountItemRemove](0x097C-AccountItemRemove.md) if `(AccountItem.flags & 0x2) == 0` (single-redeem), or updating cooldown via [0x0974](0x0974-AccountItemCooldownUpdate.md) / tracking per-character claim if `(AccountItem.flags & 0x2) != 0` (`multiRedeem`);
3. Sending S2C [0x0970 AccountOperationResults](0x0970-AccountOperationResults.md) `{operation_type = 5 (TakeItem), result_code = 0 (Ok)}`.

See [_STORE.md](_STORE.md#62-0x0839-takeaccountitem-server-resolution-rules-and-updateinventory-promise-gotcha).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `guid` | `AccountItemRecord.guid` (`+0x00`, verified in `mgr+0x68` before sending) |

## Behaviour

- **`FUN_140006d00(mgr, guid)`:** verifies `guid` exists in `mgr+0x68` (returning `0x80004005` if absent) and transmits `0x0839` on selector **`11`** (`FUN_140016010`).
- **UI gotcha (`AccountInventory.lua:215-219`):** when `0x0970` arrives with `eOperationType == TakeItem (5)`, `AccountInventory.lua` waits for `"UpdateInventory"` before calling `RefreshInventoryElements()` (`0x0111 ItemAdd` fires `"UpdateInventory"` automatically).

## Confidence and open questions

- **High confidence:** 64-bit `guid` layout (`0x14007d830` / `FUN_14007d840`), `mgr+0x68` lookup in `FUN_140006d00`, selector `11`, and `AccountInventory.lua` `"UpdateInventory"` behavior.
- **Unproven from client binary alone:** none.

## Evidence
