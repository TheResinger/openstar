---
opcode: 0x0519
name: HousingNeighborUpdate
direction: S2C
client_functions:
  read: FUN_14009ed80
  entry: FUN_14009cf10
  sub_read: FUN_1400852f0
  dispatcher: 0x1403efec8
  handler: FUN_1404bb790
  uses: FUN_1404b4d50, FUN_1404bc210, FUN_1405b1800
status: derived
date: 2026-11-18
---

# 0x0519 HousingNeighborUpdate (S2C)

Applies an incremental add, permission change, removal, or character-info refresh for a single housing neighbor.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingNeighborRecord | `neighbor` | 238-bit neighbor record (`+0x00..+0x27`, `FUN_14009cf10`; see [HousingNeighborRecord](_STRUCTS.md#housingneighborrecord)) |
| 1 | 3 | bits | `op` | Update operation (`+0x28`: `0` add, `1` update permission, `2` remove, `3` refresh character details, `4..7` ignored) |

`FUN_14009ed80` calls the shared [0x0507](0x0507-HousingNeighborRecords.md) entry reader `FUN_14009cf10` (`0x14009eda5`) and immediately reads the 3-bit `op` without byte alignment (`0x14009edbb`).

| `op` | Client effect (`FUN_1404bb790`) |
|---|---|
| `0` | Insert a neighbor if `(realm_id, character_id)` is not already cached (`0x1404bb7c3`), assign a local 1-based neighbor ID via `FUN_1404b4d50`, request character details via `FUN_1403ee6c0` (callback `FUN_1404bc210`), and fire `HousingNeighborUpdate(local_id)`. |
| `1` | Look up the cached neighbor by `(realm_id, character_id)`, overwrite local permission at `+0xe4` (`0` `Normal`, `1` `Roommate`, `2` `Account`), request character details, and fire `HousingNeighborUpdate(local_id)` (`0x1404bb9f3–0x1404bba4e`). |
| `2` | Remove the matching neighbor from the caches (`0x1404bb8f2`); if currently standing on a non-owned residence matching `neighbor.character`, set local residence privilege `3` via `FUN_1405b1800` (`0x1404bb996–0x1404bb9ec`); fire `HousingNeighborsLoaded`. |
| `3` | Request character details for the cached neighbor without inserting, deleting, or altering `+0xe4`, then fire `HousingNeighborUpdate(local_id)`. |
| `4..7` | Ignored. |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400777a0`, `FUN_14009ed80`, `FUN_14009cf10`, `FUN_1404bb790`) matched the `238 + 3` bit layout and all four `op` branches field-for-field. Promoted `status` from `partial` to `derived`; `HousingNeighborRecord.unknown_8` (`+0x08`) remains unread by `FUN_1404b4d50` and server generation of `neighbor_record_id` (`+0x00`) is not shown in the client.
