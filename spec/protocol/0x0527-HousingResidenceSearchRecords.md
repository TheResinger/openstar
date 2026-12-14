---
opcode: 0x0527
name: HousingResidenceSearchRecords
direction: S2C
client_functions:
  read: FUN_14009ee20
  entry: FUN_14009cf80
  sub_read: FUN_1400852f0, FUN_1400a7110
  dispatcher: 0x1403eff22
  handler: FUN_1404baca0
  uses: FUN_140733570, FUN_140736630
status: verified
date: 2026-11-18
---

# 0x0527 HousingResidenceSearchRecords (S2C)

Delivers the random public personal residence list requested by [0x052D](0x052D-RequestRandomResidenceList.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | Number of `HousingResidenceSearchRecord` entries (`+0x00`) |
| 1 | count x struct | HousingResidenceSearchRecord[count] | `entries` | Residence directory rows (`*(+0x08)`, `FUN_14009cf80`; see [HousingResidenceSearchRecord](_STRUCTS.md#housingresidencesearchrecord)) |

`FUN_1404baca0` replaces the cached random residence list at `mgr+0x200` and fires `HousingRandomResidenceListRecieved` [sic], including for an empty list. `HousingLib.GetRandomResidenceList()` (`FUN_140733570`) publishes each entry with a 1-based local `nId`, `strCharacterName` (`+0x10`, `0x1407337b9`), and `strResidenceName` (`+0x18`, `0x1407337fd`). `HousingLib.RequestRandomVisit(nId)` (`FUN_140736630`) copies the selected entry's `(realm_id, character_id)` into the `character` slot of [0x0531](0x0531-VisitHousingResidence.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077833`, `FUN_14009ee20`, `FUN_14009cf80`, `FUN_1404baca0`, `FUN_140733570`, `FUN_140736630`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
