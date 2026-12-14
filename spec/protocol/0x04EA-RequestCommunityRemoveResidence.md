---
opcode: 0x04EA
name: RequestCommunityRemoveResidence
direction: C2S
client_functions:
  size: FUN_140085160
  write: FUN_1400867f0
  sub_write: FUN_140085170
  sender: FUN_1404b6c80
status: verified
date: 2026-11-18
---

# 0x04EA RequestCommunityRemoveResidence (C2S)

Requests removing the local player's placed residence from their Housing Community (`HousingLib.RequestCommunityRemoveResidence()` -> `FUN_1404b6c80` at `0x1404b6cf1`, world selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Local player's residence `(realm_id, residence_id)` (`DAT_140c7dfd8 + 0x08/+0x10`, `FUN_140085170`) |

`FUN_1404b6c80` requires the active housing object (`DAT_140c7dfd8`) and a loaded type-`7` Community guild record. No plot index is sent.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400771b3`, `FUN_140085160`, `FUN_1400867f0`, `FUN_140085170`, `FUN_1404b6c80`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
