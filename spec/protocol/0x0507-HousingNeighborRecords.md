---
opcode: 0x0507
name: HousingNeighborRecords
direction: S2C
client_functions:
  read: FUN_14009ecc0
  entry: FUN_14009cf10
  dispatcher: 0x1403efe91
  handler: FUN_1404ba660
  uses: FUN_1404b4d50, FUN_1404b4e40
status: derived
date: 2026-11-18
---

# 0x0507 HousingNeighborRecords (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | Number of `HousingNeighborRecord` entries (`+0x00`) |
| 1 | count x struct | HousingNeighborRecord[count] | `entries` | 238-bit neighbor records (`*(+0x08)`, `FUN_14009cf10`; see [HousingNeighborRecord](_STRUCTS.md#housingneighborrecord)) |

`FUN_1404ba660` clears the previous neighbor list before processing the
entries, and fires `HousingNeighborsLoaded` at `0x1404ba915` even for
an empty list. It skips entries whose character ID equals the current
character's, and deduplicates the rest by the realm/ID pair
(`0x1404ba6cb–0x1404ba728`). The constructor `FUN_1404b4d50` copies
`neighbor_record_id` (`+0x00`) to local `+0x00`, the character identity pair (`+0x10/+0x18`) to local `+0xb8/+0xc0`, and `permission_level` (`+0x20`) to `+0xe4`.

`HousingLib.GetNeighborList()` calls `FUN_1404b4e40`, which publishes
local `+0xe4` as `ePermissionNeighbor` (`0` `Normal`, `1` `Roommate`, `2` `Account`). Names, level, class, path, and zone are populated asynchronously via the character info cache. The permission change request is [0x0518](0x0518-SetNeighborPermission.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007776f`, `FUN_14009ecc0`, `FUN_14009cf10`, `FUN_1404ba660`) matched the `32 + count * 238` bit layout field-for-field. Set `status: derived` because `unknown_8` (`+0x08`) is unread by `FUN_1404b4d50` and server generation of `neighbor_record_id` (`+0x00`) is not shown in the client.
