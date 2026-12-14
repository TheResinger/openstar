---
opcode: 0x0501
name: HousingNeighborhoodName
direction: S2C
client_functions:
  read: FUN_14009e3c0
  element: FUN_14009cbe0
  handler: FUN_1404ba470
status: derived
date: 2026-11-20
---

# 0x0501 HousingNeighborhoodName (S2C)

Sets the fallback neighborhood/community map display name on housing worlds (`FUN_14009e3c0` -> `FUN_14009cbe0`, world jump-table case `0x1403efe75` -> `FUN_1404ba470`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingNeighborhoodRecord | `neighborhood` | Single neighborhood record (`+0x00..+0x2f`, `FUN_14009cbe0`; see [HousingNeighborhoodRecord](_STRUCTS.md#housingneighborhoodrecord) and [0x0506](0x0506-HousingNeighborhoodRecords.md)) |

## Client handler (`FUN_1404ba470`)

Stores `neighborhood.name` (`+0x18`) in the map at `world + 0x7550` under constant key `{0, 0}` and ignores all numeric fields in `HousingNeighborhoodRecord`. On housing maps where `World.type` is `2` (`Map\CommunityHousing` / neighborhood) or `5` (`Map\HousingAlgorocSky`), `FUN_14053b190` returns the active residence's `name` when the player is inside a loaded residence zone/socket, and falls back to `world + 0x7550[{0, 0}]` otherwise (for example in a Community common area). Set `status: derived` because the unread numeric fields of `HousingNeighborhoodRecord` remain unproven on the client.
