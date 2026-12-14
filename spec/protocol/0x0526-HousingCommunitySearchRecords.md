---
opcode: 0x0526
name: HousingCommunitySearchRecords
direction: S2C
client_functions:
  read: FUN_14009ee20
  entry: FUN_14009cf80
  sub_read: FUN_1400852f0, FUN_1400a7110
  dispatcher: 0x1403eff31
  handler: FUN_1404bada0
  uses: FUN_140733960, FUN_140736700
status: verified
date: 2026-11-18
---

# 0x0526 HousingCommunitySearchRecords (S2C)

Delivers the random public community list requested by [0x052C](0x052C-RequestRandomCommunityList.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | Number of `HousingCommunitySearchRecord` entries (`+0x00`) |
| 1 | count x struct | HousingCommunitySearchRecord[count] | `entries` | Community directory rows (`*(+0x08)`, `FUN_14009cf80`; see [HousingCommunitySearchRecord](_STRUCTS.md#housingcommunitysearchrecord)) |

`FUN_1404bada0` replaces the cached random community list at `mgr+0x220` and fires `HousingRandomCommunityListReceived`, including for an empty list. `HousingLib.GetRandomCommunityList()` (`FUN_140733960`) publishes each entry with a 1-based local `nId`, `strResidenceName` (`+0x10`, `0x140733ba9`), and `strCommunityLeader` (`+0x18`, `0x140733bed`). `HousingLib.RequestRandomCommunityVisit(nId)` (`FUN_140736700`) copies the selected entry's `(realm_id, guild_id)` into the `community` slot of [0x0531](0x0531-VisitHousingResidence.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077895`, `FUN_14009ee20`, `FUN_14009cf80`, `FUN_1404bada0`, `FUN_140733960`, `FUN_140736700`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
