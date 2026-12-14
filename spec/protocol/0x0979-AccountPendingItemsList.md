---
opcode: 0x0979
name: AccountPendingItemsList
direction: S2C
client_functions:
  read: FUN_140080510
  dispatcher: FUN_140003fb0
  handler: FUN_140004540
  uses: FUN_1400a9b20, FUN_140005a90, FUN_140005bf0, FUN_1404e2120
status: derived
date: 2026-11-18
---

# 0x0979 AccountPendingItemsList (S2C)

Bulk login / world-entry snapshot of **Pending / Escrow Account Inventory** (`mgr+0x38` grouped / `mgr+0x28` ungrouped).

**Where in the flow:** pregame character select and world entry: replaces all pending escrow items before or alongside [0x096D AccountItemList](0x096D-AccountItemList.md). Incremental additions and removals use S2C [0x0976](0x0976-AccountPendingItemAdd.md), [0x0977](0x0977-AccountPendingItemsClear.md), [0x097D](0x097D-AccountPendingItemGroupRemove.md), and [0x097E](0x097E-AccountPendingItemRemove.md). See [_STORE.md](_STORE.md#6-post-purchase-account-inventory--claiming-flow).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `AccountPendingItemRecord` entries (`+0x00`) |
| 1 | count x struct | AccountPendingItemRecord[count] | `items` | pending escrow records (`*(+0x08)`, `FUN_1400a9b20`; see [_STRUCTS.md](_STRUCTS.md#accountpendingitemrecord)) |

## Behaviour

- **`FUN_140004540(mgr, msg)`:** clears `mgr+0x38` and `mgr+0x28` via `FUN_140005a90`, inserts each `AccountPendingItemRecord` via `FUN_140005bf0`, and fires `"AccountPendingItemsUpdate"` + `"AccountItemUpdate"`.
- **Mandatory non-empty `group_id`:** `FUN_140005bf0` places records with a non-empty `group_id` into `mgr+0x38` (`AccountItemLib.GetPendingAccountItemGroups`, `FUN_1404e2120`) and records with an empty `group_id` into `mgr+0x28` (`GetPendingAccountSingleItems`, **never** queried by stock `AccountInventory.lua`). Always supply a non-empty `group_id` (e.g. `L"1001"`).

## Confidence and open questions

- **High confidence:** exact reader `FUN_140080510` -> `FUN_1400a9b20`, `FUN_140004540` / `FUN_140005bf0` routing on `group_id`, and `AccountInventory.lua` escrow display.
- **Unproven from client binary alone:** unread fields `u64 unknown_38` and trailing `recipient_identity` on `AccountPendingItemRecord`.

## Evidence
