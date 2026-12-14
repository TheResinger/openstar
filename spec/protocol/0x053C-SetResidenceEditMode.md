---
opcode: 0x053C
name: SetResidenceEditMode
direction: C2S
client_functions:
  size: FUN_14007e6c0
  write: FUN_140099030
  sub_write: FUN_140085170
  sender: FUN_1404b59b0
  lua: FUN_140736a50
status: verified
date: 2026-11-18
---

# 0x053C SetResidenceEditMode (C2S)

Toggles housing edit mode on the current residence (`HousingLib.SetEditMode`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Current residence `(realm_id, residence_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 1 | bool | `enabled` | `1` = enter edit mode, `0` = exit edit mode (`+0x10`) |

`HousingLib.SetEditMode(b)` (`FUN_140736a50` -> `FUN_1404b59b0`) sends `0x053C` only when the edit-mode flag changes and the local player holds edit privileges on the current residence (see [0x0533](0x0533-HousingResidenceValue.md)), firing `HousingEditModeChanged` locally.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077258`, `FUN_14007e6c0`, `FUN_140099030`, `FUN_1404b59b0`, `FUN_140736a50`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
