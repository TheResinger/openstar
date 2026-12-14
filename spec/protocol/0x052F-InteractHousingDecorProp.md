---
opcode: 0x052F
name: InteractHousingDecorProp
direction: C2S
client_functions:
  size: FUN_140085160
  write: FUN_1400867f0
  sender: FUN_1405b2390
status: complete
date: 2026-11-20
---

# 0x052F InteractHousingDecorProp (C2S)

Requests threshold traversal when the player interacts with either half of a residence's two-part house door prop (`FUN_1400867f0` -> `FUN_140085170`, fixed **78 bits**, world selector `11`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Active residence `(realm_id, residence_id)` (`+0x00..+0x0f`, `FUN_140085170`; see [HousingResidenceIdentity](_STRUCTS.md#housingresidenceidentity)) |

## Sender (`FUN_1405b2390`)

Called from the unit interaction path (`FUN_14039d730`) when `player + 0x16f8` (`target_unit_id`) matches the exterior (`+0x350`, plays UI sound `0x89`) or interior (`+0x358`, plays UI sound `0x8a`) active-prop unit of the active residence's house door (registered via [0x04E6](0x04E6-UpdateHousingDecorPropTransform.md) and [0x053A](0x053A-BindHousingDecorUnit.md)). The server teleports the player between the house's `worldLocation2IdOutside00..03` and subterranean `worldLocation2IdInside00..03` (`HousingResidenceInfo.tbl`).
