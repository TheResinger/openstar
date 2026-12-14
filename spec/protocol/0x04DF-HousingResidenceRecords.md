---
opcode: 0x04DF
name: HousingResidenceRecords
direction: S2C
client_functions:
  read: FUN_14009e3d0
  entry: FUN_14009ccc0
  dispatcher: 0x1403efdc5
  handler: FUN_1404ba930
  uses: FUN_1405b0f50, FUN_1402070a0, FUN_1405abf80, FUN_1405aee20, FUN_140731ad0
status: derived
date: 2026-11-18
---

# 0x04DF HousingResidenceRecords (S2C)

Creates, updates, or removes cached housing `Residence` records (`FUN_1404ba930 -> FUN_1405b0f50`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | Number of `HousingResidenceRecord` entries (`+0x00`) |
| 1 | count x struct | HousingResidenceRecord[count] | `entries` | Variable-length residence records (`*(+0x08)`, `FUN_14009ccc0`, in-memory stride `0xb0`; see [HousingResidenceRecord](_STRUCTS.md#housingresidencerecord)) |

Per record (`FUN_1405b0f50`):
- **`remove == 0` (`+0xa8`):** creates or updates the residence matching `residence` (`+0x00/+0x08`), ignoring records whose `property_info_id` (`+0x38`) does not exist in `HousingPropertyInfo.tbl`. Applies baked exterior remodel IDs (`wallpaper_exterior_id` `+0x40`, `entryway_id` `+0x44`, `roof_id` `+0x48`, `door_id` `+0x4c`, `sky_id` `+0x50`, `music_id` `+0x54`, `ground_id` `+0x58`), `flags` (`+0x5c`: `0x01` ground clutter hidden, `0x02` skyplots hidden), and `neighbor_harvest_split` / `neighbor_garden_split` (`+0x60`/`+0x64`). Note that `entryway_id` (`+0x44`) precedes `roof_id` (`+0x48`) in `0x04DF`, whereas C2S [0x050A](0x050A-ModifyResidenceDecor.md) sends `roof` before `entryway`. When `owner_character_id` (`+0x18`) and `realm_id` match the local character, sets `mgr + 0x28`, writes `residence + 0x1f0 = 2`, and fires `HousingOwnershipRecieved`; `guild_id` (`+0x20`) matches loaded type-`3` Warparty (`mgr + 0x30`) or type-`7` Community guilds. Fires `HousingPlotsRecieved` per record and `HousingPropertiesRecieved` after the loop.
- **`remove == 1` (`+0xa8`):** destroys an already-cached residence and its decor (and zeroes `world + 0x7508..0x7518` if own residence); returns an error and aborts the remaining batch if the residence is not cached.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077517`, `FUN_14009e3d0`, `FUN_14009ccc0`, `FUN_1404ba930`, `FUN_1405b0f50`) matched the wire bit widths field-for-field and resolved `guild_id` (`+0x20`), `residence_type` (`+0x28`), and 10 of the 11 `u32` words at `+0x40..+0x64` in place. Left `status: derived` because `unknown_10` (`+0x10`), `unknown_2c` (`+0x2c`), `unknown_3c` (`+0x3c`), and `unknown_68` (`+0x68..+0xa7`, 64 bytes) are unread in the client binary.
