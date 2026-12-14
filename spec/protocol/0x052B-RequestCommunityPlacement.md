---
opcode: 0x052B
name: RequestCommunityPlacement
direction: C2S
client_functions:
  size: FUN_1400890b0
  write: FUN_14009e0d0
  sub_write: FUN_140085170
  sender: FUN_1404b6b90
  lua: FUN_140736950
status: verified
date: 2026-11-18
---

# 0x052B RequestCommunityPlacement (C2S)

Requests placement of the player's residence onto a community plot (`HousingLib.RequestCommunityPlacement`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Player residence `(realm_id, residence_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 32 | u32 | `plot_index` | Zero-based community plot index (`+0x10`, or `0xffffffff` sentinel if Lua conversion failed) |

`FUN_14009e0d0` writes `residence` via `FUN_140085170` (`0x14009e0e0`) and the 32-bit `plot_index` at `+0x10`. `HousingRemodel:OnCommunityVisitSelectedConfirmBtn` passes a 1-based UI plot index (`1..5`), and `FUN_140736950` subtracts `1` at `0x14073697d` (`LEA EDX, [RAX - 1]` when `EAX != 0xffffffff`), matching the zero-based `property_index` in [0x04DD](0x04DD-HousingPlacedResidences.md). `FUN_1404b6b90` takes `residence` from `DAT_140c7dfd8+0x08/+0x10` when active, falling back to the locally owned residence at `world+0x7500/+0x7508` once the loaded type-`7` community checks pass (`0x1404b6c68`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007717c`, `FUN_1400890b0`, `FUN_14009e0d0`, `FUN_1404b6b90`, `FUN_140736950`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
