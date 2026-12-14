---
opcode: 0x04E6
name: UpdateHousingDecorPropTransform
direction: C2S
client_functions:
  size: FUN_14009e9f0
  write: FUN_14009ea00
  sender: FUN_1405ae1c0, FUN_1405ae580
status: complete
date: 2026-11-20
---

# 0x04E6 UpdateHousingDecorPropTransform (C2S)

Reports the client-computed world transform or teardown of an active-prop housing decor (`HousingDecorInfo.creature2IdActiveProp != 0`) or a residence's two-part door prop (`FUN_14009ea00`, fixed **401 bits**, world selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Target residence `(realm_id, residence_id)` (`+0x00..+0x0f`, `FUN_140085170`, 78 bits; see [HousingResidenceIdentity](_STRUCTS.md#housingresidenceidentity)) |
| 1 | 64 | u64 | `decor_id` | Placed `decor_id` (`+0x10`, `*(u64 *)(decor + 0x58)`), or synthetic door-part handle `(residence_id & 0x0FFFFFFFFFFFFFFF) \| (part_index << 63)` (`FUN_1405ae580`) |
| 2 | 32 | u32 | `decor_info_id` | `HousingDecorInfo.tbl` row ID (`+0x18`, `*(u32 *)(decor + 0x60)` or door `HousingDecorInfo` ID) |
| 3 | 3 | bits | `op` | Active-prop operation (`+0x1c`, `FUN_1400a7300`): `0` spawn/update world transform (`FUN_1404c19c0`, `FUN_1405b2450`), `2` teardown/destroy (`FUN_1404c0410`, `FUN_1405b2930`) |
| 4 | 3 × 32 | f32[3] | `position` | World-space `(x, y, z)` translation (`+0x20..+0x28`, `FUN_1403360d0` 12 bytes) |
| 5 | 4 × 32 | f32[4] | `rotation` | World-space orientation quaternion `(x, y, z, w)` (`+0x2c..+0x38`, `FUN_1403360d0` 16 bytes, packed via `FUN_1401b1d60`) |

## Sender contexts

- **Placed active-prop decor (`FUN_1405ae1c0`):** Sent with `op = 0` from `FUN_1404c19c0` whenever a placed decor row with `HousingDecorInfo.creature2IdActiveProp != 0` (`row + 0x20`) resolves its world transform on a loaded residence (`residence + 0xbc == world.id`), and with `op = 2` from the decor destructor `FUN_1404c0410` when `decor_id != 0`. If `HousingDecorInfo.flags & 0x04` (`row + 0x10`) and a live world unit is bound (`decor + 0x11c != 0`, see [0x053A](0x053A-BindHousingDecorUnit.md)), `FUN_1405ae1c0` also synchronizes the unit's uniform scale (`unit + 0xe8c` / `unit + 0xe94`).
- **Two-part residence doors (`FUN_1405ae580`):** Sent with `op = 0` (`FUN_1405b2450`) and `op = 2` (`FUN_1405b2930`) for exterior (`part_index = 0`) and interior (`part_index = 1`) house door props whose `HousingDecorInfo.creature2IdActiveProp != 0` (interacted via [0x052F](0x052F-InteractHousingDecorProp.md)).
