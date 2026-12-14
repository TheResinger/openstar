---
opcode: 0x04E1
name: HousingPlotRecords
direction: S2C
client_functions:
  read: FUN_14009e6a0
  sub_read: FUN_14009e5e0, FUN_14009e4a0
  dispatcher: 0x1403efdea
  handler: FUN_1404baf60
  uses: FUN_1405ada30, FUN_1405ad890, FUN_1405a9a00, FUN_1405b19b0, FUN_1401e82f0
status: derived
date: 2026-11-18
---

# 0x04E1 HousingPlotRecords (S2C)

Populates or updates the plot array of a loaded housing `Residence` (`FUN_1404baf60`). Each `HousingPlotRecord` consumes `611` bits (`FUN_14009e4a0`, `0x50` bytes in memory).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Target `(realm_id, residence_id)` (`+0x00..+0x0f`, 78 bits; ignored unless already loaded by [0x04DF](0x04DF-HousingResidenceRecords.md)) |
| 1 | 32 | u32 | `count` | Number of plot records (`+0x10`; subsequent updates must not exceed the initial `count`) |
| 2 | count x struct | HousingPlotRecord[count] | `plots` | 611-bit plot records (`*(+0x18)`, `FUN_14009e4a0`; see [HousingPlotRecord](_STRUCTS.md#housingplotrecord)) |

## Plot presentation, contribution totals, and timers

- **Plot indexing and bounds:** `FUN_1404baf60` allocates `count` plots on the first `0x04E1` for a residence (`FUN_1405ada30`). Later `0x04E1` messages keep that array size and dereference `plot + 0x0c` before bounds-checking (`0x1404bb120..`), so a later update must never carry `count` larger than the first. Array position `0..count-1` is the plot index (`unknown_0` at record `+0x00` is unused).
- **World-load gate (`FUN_1405b19b0`):** housing world load blocks until every listed residence has plots, plot `0` is non-empty, and all occupied plots are built (`state == 4` at record `+0x40`).
- **Two 20-byte raw blocks (`+0x10` and `+0x24`):**
  - Wire `+0x10..+0x23` (`unknown_10`) is unread by the client (`[inferred]` upkeep contribution words).
  - Wire `+0x24..+0x37` (`contribution_totals`) is **five `u32` contribution totals**: `HousingPlot:NeedsRepair` compares slot `i` against `HousingContributionInfo[plug.housingContributionInfoId0i].contributionPointRequirement` for upkeep types `4` (`Decay`) and `5` (`StructurePoints`).
  - **Local calendar structs are NOT on the wire:** the `u16[6]` year/month/day/hour/minute/second + nanosecond structs decoded by `FUN_1405a9c70` and `FUN_1405a9d80` live on the **local `CHousingPlot` object** at `plot + 0x10` and `plot + 0x20`, where `FUN_1401e82f0` computes them client-side from the `f32` relative day offsets `upkeep_expiry_days` (wire `+0x3c`) and `build_timer_days` (wire `+0x4c`).
- **Plug presentation (`FUN_1405a9a00`):** resolves `plug_item_id` (`+0x04`) in `HousingPlugItem.tbl` and `HousingBuild.tbl` (`+0x7c`); when `state != 4`, selects `HousingBuild.modelSequenceId[build_stage]` (`+0x44`) and fires `HousingBuildStarted(index + 1)`. When a plot in local state `5` changes `plug_item_id`, `FUN_1405a9920` fires `HousingBuildComplete(index + 1)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077548`, `FUN_14009e6a0`, `FUN_14009e5e0`, `FUN_14009e4a0`, `FUN_1404baf60`) confirmed the `78 + 32 + count * 611` bit layout and corrected a factual error in place: wire `+0x10` and `+0x24` are **not** `SYSTEMTIME`-like calendar timestamps — those calendar structs live on the local plot object (`plot + 0x10` / `+0x20`, derived from `f32` day offsets `+0x3c` / `+0x4c`), whereas wire `+0x24..+0x37` is `u32[5]` `contribution_totals` read by `NeedsRepair`. Left `status: derived` because `unknown_0` (`+0x00`) and `unknown_10` (`+0x10..+0x23`) are unread in the client binary.
