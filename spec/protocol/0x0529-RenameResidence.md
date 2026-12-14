---
opcode: 0x0529
name: RenameResidence
direction: C2S
client_functions:
  size: FUN_140086800
  write: FUN_140086850
  sub_write: FUN_140085170, FUN_140336040
  sender: FUN_1404b6d00
  lua: FUN_1406a9670
status: verified
date: 2026-11-18
---

# 0x0529 RenameResidence (C2S)

Renames the player's own housing property (`Residence:RenameProperty`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Owned residence `(realm_id, residence_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | str | wstring | `name` | New property display name (`+0x10`, `FUN_140336040`) |

`Residence:RenameProperty` (`FUN_1406a9670` -> `FUN_1404b6d00`) verifies that the target residence matches the locally owned residence at `world+0x7500/+0x7508`, validates `name` through `FUN_1403e1170(..., 6)` and profanity filter `FUN_140351f40` (raising local `HousingResult` codes `47`/`48` on failure), requires player state `0x14`, and sends `0x0529`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400771ea`, `FUN_140086800`, `FUN_140086850`, `FUN_1404b6d00`, `FUN_1406a9670`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
