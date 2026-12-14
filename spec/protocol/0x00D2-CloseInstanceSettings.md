---
opcode: 0x00D2
name: CloseInstanceSettings
direction: C2S
client_functions:
  size: FUN_14007d000
  write: FUN_14007d010
  sender: FUN_140701800
status: verified
date: 2026-11-18
---

# 0x00D2 CloseInstanceSettings (C2S)

Notifies the server that the player dismissed the instance portal settings dialog (`GameLib.OnClosedInstanceSettings(true)` -> `FUN_140701800` at `0x14070185f`, world selector `3`), and clears `world + 0x7d84`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `portal_unit_id` | Pending portal unit ID previously stored by [0x0164](0x0164-InstanceSettingsDialog.md) at `world + 0x7d84` |

`FUN_140701800` sends `0x00D2` only when its Lua boolean argument is true, and always clears `world + 0x7d84`. Choosing Enter sends [0x0163](0x0163-SelectInstanceSettings.md) instead.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071268`, `FUN_14007d000`, `FUN_14007d010`, `FUN_140701800`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
