---
opcode: 0x066E
name: PathMessage066E
direction: S2C
client_functions:
  read: FUN_14007a800
  entry: FUN_14007a730
  dispatcher: 0x1403ecead
  handler: FUN_140618400
  uses: FUN_140432960, FUN_1406814c0, FUN_1406815d0
status: derived
date: 2026-11-18
---

# 0x066E PathMessage066E (S2C)

Delivers a multi-entry snapshot of Settler improvement-group statuses for a Settler hub (`SettlerHubStatus`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `hub_id` | `PathSettlerHub.tbl` row ID (`+0x00`) |
| 1 | 32 | u32 | `count` | Number of `SettlerImprovementGroupStatus` entries (`+0x04`) |
| 2 | count x struct | SettlerImprovementGroupStatus[count] | `entries` | 110-bit improvement-group status records (`*(+0x08)`, `FUN_14007a730`; see [SettlerImprovementGroupStatus](_STRUCTS.md#settlerimprovementgroupstatus)) |

`FUN_140618400` (`0x1403ecead`) resolves `hub_id` via `FUN_140432960` (`PathSettlerHub.tbl`) and updates matching `PathSettlerImprovementGroup` objects in that hub's map (`0x1406184fa–0x140618510`), storing `remaining_ms` at `group+0x68` (`SettlerImprovement:GetRemainingTime` `FUN_1406814c0`), `current_tier` at `group+0x6c` (`SettlerImprovement:GetCurrentTier` `FUN_1406815d0`, `-1` = inactive), and `unknown_c` at `group+0x70`. When an open `0x1E` depot unit matches an updated group's creature definition, `FUN_140618400` fires `SettlerBuildStatusUpdate(hub_id, unit)`. Single-group updates use [0x0671](0x0671-PathMessage0671.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c692`, `FUN_14007a800`, `FUN_14007a730`, `FUN_140618400`, all `Game.SettlerImprovement` Lua methods) matched the `14 + 32 + count*110` bit layout and resolved `hub_id` (`PathSettlerHub.tbl`) and `group_id` (`PathSettlerImprovementGroup.tbl`). Promoted `status` from `partial` to `derived`; `unknown_c` (`group+0x70`) is unread across all client handlers and Lua getters.
