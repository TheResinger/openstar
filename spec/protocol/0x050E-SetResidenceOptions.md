---
opcode: 0x050E
name: SetResidenceOptions
direction: C2S
client_functions:
  size: FUN_14009e1a0
  write: FUN_14009e1b0
  sub_write: FUN_140085170
  sender: FUN_1404b78d0, FUN_1404b7950, FUN_1406ad3e0, FUN_1406ad520
status: derived
date: 2026-11-18
---

# 0x050E SetResidenceOptions (C2S)

Updates the active residence's option flags and neighbor harvest/garden sharing splits (`FUN_14009e1b0`, `116` bits fixed, world selector `3`). Answered by S2C [0x04DF](0x04DF-HousingResidenceRecords.md) (`+0x5c..+0x64`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Active `(realm_id, residence_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 32 | u32 | `flags` | Residence option flags (`+0x10`: `0x01` `GroundClutterHidden` via `FUN_1406ad3e0`, `0x02` `SkyplotsHidden` via `FUN_1406ad520`) |
| 2 | 3 | bits | `harvest_split` | Neighbor harvest sharing split (`+0x14`, `< 6` via `FUN_1404b78d0`) |
| 3 | 3 | bits | `garden_split` | Neighbor garden sharing split (`+0x18`, `< 6` via `FUN_1404b7950`) |

Each of the four senders resends all three option values from the cached residence record with one field updated.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077221`, `FUN_14009e1a0`, `FUN_14009e1b0`, `FUN_1406ad3e0`, `FUN_1406ad520`, `FUN_1404b78d0`, `FUN_1404b7950`) confirmed the `78 + 32 + 3 + 3` bit layout and resolved `flags` bits `0x01` (`GroundClutterHidden`) and `0x02` (`SkyplotsHidden`) in place. Set `status: derived` (higher `flags` bits are unused by the client).
