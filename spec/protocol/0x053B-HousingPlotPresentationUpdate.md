---
opcode: 0x053B
name: HousingPlotPresentationUpdate
direction: S2C
client_functions:
  read: FUN_14009e8a0
  dispatcher: 0x1403eff5d
  handler: FUN_1404bb2f0
  uses: FUN_1405a9a00
status: derived
date: 2026-11-18
---

# 0x053B HousingPlotPresentationUpdate (S2C)

Updates the construction/built visual presentation of a single plot on a loaded residence.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Target residence `(realm_id, residence_id)` (`+0x00..+0x0f`, inline `14 + 64` bits in `FUN_14009e8a0`) |
| 1 | 32 | u32 | `plot_index` | Zero-based plot array index (`+0x10`) |
| 2 | 32 | u32 | `build_stage` | Stage index into `HousingBuild.modelSequenceId` (`+0x14`) |
| 3 | 3 | bits | `state` | Wire plot state (`+0x18`: `0` ignored, `4` built, other nonzero = building) |

`FUN_1404bb2f0` (`0x1403eff5d`) ignores a zero `residence_id`, an unloaded residence, `state == 0`, or an out-of-range `plot_index`. Otherwise it calls `FUN_1405a9a00(plot, build_stage, state == 4)` (`0x1404bb36a`), the same visual helper invoked by [0x04E1](0x04E1-HousingPlotRecords.md) (spawning the construction effect and firing `HousingBuildStarted(plot_index + 1)` when `state != 4`, or finalizing the built plug presentation when `state == 4`). It does not replace the cached plot record or plug item ID.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400775db`, `FUN_14009e8a0`, `FUN_1404bb2f0`, `FUN_1405a9a00`) matched the existing specification field-for-field. Promoted `status` from `partial` to `derived`; server distinctions among non-`0`, non-`4` `state` values (`1..3, 5..7`) are not visible in the client.
