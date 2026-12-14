---
opcode: 0x04E7
name: DepositDecorItem
direction: C2S
client_functions:
  size: FUN_14007d830
  write: FUN_14007d840
  sender: FUN_1404b99b0
status: verified
date: 2026-11-18
---

# 0x04E7 DepositDecorItem (C2S)

Deposits a housing decor inventory item into the residence crate (`HousingLib.AddItemToCrate` -> `FUN_1404b99b0`, world selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_instance_id` | 64-bit inventory item handle/location; sent only when the item's `Item2.tbl` `+0x1d0` resolves in `HousingDecorInfo.tbl` |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140076f8d`, `FUN_14007d830`, `FUN_14007d840`, `FUN_1404b99b0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
