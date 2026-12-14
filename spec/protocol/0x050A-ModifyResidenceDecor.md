---
opcode: 0x050A
name: ModifyResidenceDecor
direction: C2S
client_functions:
  size: FUN_14009dbc0
  write: FUN_14009dbd0
  sub_write: FUN_140085170
  sender: FUN_1404b77d0
status: derived
date: 2026-11-18
---

# 0x050A ModifyResidenceDecor (C2S)

Applies exterior remodel options on the active residence (`Residence:ModifyResidenceDecor(roof, wallpaper, entry, door, sky, music, ground)` -> `FUN_1404b77d0`, world selector `3`). Answered by S2C [0x04DF](0x04DF-HousingResidenceRecords.md) (`+0x40..+0x58`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Active `(realm_id, residence_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 32 | u32 | `wallpaper_exterior_id` | Exterior `HousingWallpaperInfo.tbl` ID, or `0` for no change (`+0x10`) |
| 2 | 32 | u32 | `roof_id` | Roof `HousingDecorInfo.tbl` ID, or `0` for no change (`+0x14`) |
| 3 | 32 | u32 | `entryway_id` | Entryway `HousingDecorInfo.tbl` ID, or `0` for no change (`+0x18`) |
| 4 | 32 | u32 | `door_id` | Door `HousingDecorInfo.tbl` ID, or `0` for no change (`+0x1c`) |
| 5 | 32 | u32 | `sky_id` | Sky `HousingWallpaperInfo.tbl` ID, or `0` for no change (`+0x20`) |
| 6 | 32 | u32 | `music_id` | Music `HousingWallpaperInfo.tbl` ID, or `0` for no change (`+0x24`) |
| 7 | 32 | u32 | `ground_id` | Ground `HousingWallpaperInfo.tbl` ID, or `0` for no change (`+0x28`) |
| 8 | 3 | bits | `op` | Remodel operation code (`+0x2c`; always `1` in `FUN_1404b77d0`) |

Refused locally while plot `0` is building. Community residences pass `0` for the first four house-specific fields and use `sky_id`, `music_id`, `ground_id`. Note that `roof_id` (`+0x14`) precedes `entryway_id` (`+0x18`) on `0x050A`, whereas `0x04DF` sends `entryway_id` (`+0x44`) before `roof_id` (`+0x48`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077069`, `FUN_14009dbc0`, `FUN_14009dbd0`, `FUN_1404b77d0`) confirmed the `305`-bit layout (`78 + 7 * 32 + 3`) and resolved all seven remodel `u32` slot meanings and `op = 1` in place. Set `status: derived` (other 3-bit `op` values `0, 2..7` are unused by the client).
