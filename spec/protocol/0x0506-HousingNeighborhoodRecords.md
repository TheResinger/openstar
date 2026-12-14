---
opcode: 0x0506
name: HousingNeighborhoodRecords
direction: S2C
client_functions:
  read: FUN_14009ebf0
  entry: FUN_14009cbe0
  dispatcher: 0x1403efe6c
  handler: FUN_1404ba4f0
status: derived
date: 2026-11-18
---

# 0x0506 HousingNeighborhoodRecords (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `unknown_0` | Unresolved 14-bit header (`+0x00`; unread by `FUN_1404ba4f0`) |
| 1 | 32 | u32 | `count` | Number of `HousingNeighborhoodRecord` entries (`+0x04`) |
| 2 | count x struct | HousingNeighborhoodRecord[count] | `entries` | Neighborhood records (`*(+0x08)`, `FUN_14009cbe0`; see [HousingNeighborhoodRecord](_STRUCTS.md#housingneighborhoodrecord)) |

The handler at `0x1404ba4f0` replaces the neighborhood cache at housing context `+0x110`, clones `name` (`+0x18`), and fires the literal `HousingNeighborhoodRecieved` event at `0x1404ba642`, including on an empty list. It does not read the 14-bit header or the numeric record fields. The community browse list is [0x0526](0x0526-HousingCommunitySearchRecords.md); community privacy is set with [0x0538](0x0538-SetCommunityPrivacy.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007773e`, `FUN_14009ebf0`, `FUN_14009cbe0`, `FUN_1404ba4f0`) matched the wire layout field-for-field. Set `status: derived` because `unknown_0` and the non-string fields of `HousingNeighborhoodRecord` are unread in the client binary.
