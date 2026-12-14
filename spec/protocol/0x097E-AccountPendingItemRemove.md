---
opcode: 0x097E
name: AccountPendingItemRemove
direction: S2C
client_functions:
  read: FUN_14007fde0
  dispatcher: FUN_140003fb0
  handler: FUN_140004650
  uses: FUN_1400a8020
status: derived
date: 2026-11-18
---

# 0x097E AccountPendingItemRemove (S2C)

Removes an ungrouped `AccountPendingItemRecord` matching `guid` from `mgr+0x28` (`GetPendingAccountSingleItems`) and fires `"AccountPendingItemsUpdate"` + `"AccountItemUpdate"`.

**Where in the flow:** pregame or in world: counterpart to [0x097D AccountPendingItemGroupRemove](0x097D-AccountPendingItemGroupRemove.md) for ungrouped pending items (`mgr+0x28`, not used by stock `AccountInventory.lua`, which always uses grouped `mgr+0x38` + `0x097D`). See [_STORE.md](_STORE.md).

## Fields in wire order

Fixed 65 bits:

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `guid` | ungrouped `AccountPendingItemRecord.guid` (`+0x00`, `FUN_14006c120`) |
| 1 | 1 | bits | `unknown_claimed_flag` | 1-bit flag (`+0x08`, `FUN_14006c090`); unread by `FUN_140004650` |

## Behaviour

- **`FUN_140004650(mgr, msg)`:** erases `guid` from `mgr+0x28` (and `mgr+0x48`) and fires `"AccountPendingItemsUpdate"` + `"AccountItemUpdate"`.

## Confidence and open questions

- **High confidence:** 65-bit reader `FUN_14007fde0` (`q8_dec1.c`) and handler `FUN_140004650`.
- **Unproven from client binary alone:** server-side meaning of unread `1-bit unknown_claimed_flag`.

## Evidence
