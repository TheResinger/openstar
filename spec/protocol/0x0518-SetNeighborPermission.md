---
opcode: 0x0518
name: SetNeighborPermission
direction: C2S
client_functions:
  size: FUN_14009e290
  write: FUN_14009e2e0
  sub_write: FUN_140085170, FUN_140336040
  sender: FUN_1407360b0, FUN_1404ba0d0
status: verified
date: 2026-11-18
---

# 0x0518 SetNeighborPermission (C2S)

Updates the permission level of a housing neighbor. Sent through `FUN_1403f4740` (world `0x038C` selector `11`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `target` | Neighbor character `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_140085170`; `{0, 0}` when sent from the slash command) |
| 1 | str | wstring | `name` | Neighbor character name (`+0x10`, `FUN_140336040`; empty from `NeighborSetPermission`, populated by the slash command) |
| 2 | 32 | u32 | `permission_level` | `HousingLib.NeighborPermissionLevel`: `0` `Normal`, `1` `Roommate`, `2` `Account` (`+0x18`) |

`HousingLib.NeighborSetPermission(local_neighbor_id, permission)` (`FUN_1407360b0`) resolves the local ID through `FUN_1404b7220`, writes the character `(realm_id, character_id)` from local `+0xb8/+0xc0` (the identity carried in [0x0507](0x0507-HousingNeighborRecords.md) and [0x0519](0x0519-HousingNeighborUpdate.md)), leaves `name` empty, and sends only for `permission_level < 3` (an unknown local ID raises `HousingResult("", 3)` locally). `NeighborsList.lua` toggles `Normal` (`0`) and `Roommate` (`1`) and disables the control for `Account` (`2`). The slash-command sender `FUN_1404ba0d0` (registered in `FUN_1404b49a0` under LocalizedText `0x627fb`) zeroes `target` and supplies `name` plus the parsed `u32` permission level.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400773a2`, `FUN_14009e290`, `FUN_14009e2e0`, `FUN_1407360b0`, `FUN_1404ba0d0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
