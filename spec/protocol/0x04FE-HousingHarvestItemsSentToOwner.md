---
opcode: 0x04FE
name: HousingHarvestItemsSentToOwner
direction: S2C
client_functions:
  read: FUN_14009e930
  handler: FUN_1404bbb80
status: complete
date: 2026-11-20
---

# 0x04FE HousingHarvestItemsSentToOwner (S2C)

Notifies a visitor harvesting a shared housing node (`neighbor_harvest_split` / `neighbor_garden_split` from [0x050E](0x050E-SetResidenceOptions.md)) of the items and stack counts mailed to the property owner (`FUN_14009e930`, world jump-table case `0x1403efee6` -> `FUN_1404bbb80`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | Number of parallel item/quantity entries (`+0x00`, `FUN_14006c090`) |
| 1 | count × 32 | u32[count] | `item_ids` | Raw `count * 4`-byte block of `Item2.tbl` row IDs (`*(+0x08)`, `FUN_140337160`) |
| 2 | count × 32 | u32[count] | `counts` | Raw `count * 4`-byte block of corresponding item quantities (`*(+0x10)`, `FUN_140337160`) |

## Client handler (`FUN_1404bbb80`)

Builds a 1-based Lua array of `{ item = <ItemData userdata>, nCount = counts[i] }` for every entry whose `item_ids[i]` resolves in `Item2.tbl`, and fires `"HarvestItemsSentToOwner"` (consumed by `HousingAlerts.lua`).
