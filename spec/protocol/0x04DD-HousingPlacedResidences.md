---
opcode: 0x04DD
name: HousingPlacedResidences
direction: S2C
client_functions:
  read: FUN_14009eee0
  entry: FUN_14009d010
  dispatcher: 0x1403eff40
  handler: FUN_140429da0
status: verified
date: 2026-11-18
---

# 0x04DD HousingPlacedResidences (S2C)

A `u32` count precedes that many [CommunityPlacedResidenceEntry](_STRUCTS.md#communityplacedresidenceentry) records (`FUN_14009d010`). The `0x20`-byte in-memory entry stride is not the wire size.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | Number of placed community residence records (`+0x00`) |
| 1 | count x struct | CommunityPlacedResidenceEntry[count] | `entries` | Placed member residences (`*(+0x08)`, `FUN_14009d010`: `{14b realm_id, 64b character_id, wstring player_name, u32 property_index}`) |

The dispatcher at `0x1403eff40` calls `FUN_140429da0`. The event builder takes `property_index` (`+0x18`) and stores `index + 1` as `nPropertyIndex`, reads `player_name` (`+0x10`) as `strPlayerName`, and fires `HousingCommunityPlacedResidencesListRecieved(entries)` at `0x14042a15a` (literal client spelling).

`HousingRemodel.lua` clears the five plot markers, then marks `Plot(index + 1)` occupied for each row. The client requests this list with [0x052A](0x052A-RequestHousingPlacedResidences.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077864`, `FUN_14009eee0`, `FUN_14009d010`, `FUN_140429da0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
