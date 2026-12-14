---
opcode: 0x0671
name: PathMessage0671
direction: S2C
client_functions:
  read: FUN_14007a7b0
  sub_read: FUN_14007a730
  dispatcher: 0x1403ecec7
  handler: FUN_1406185a0
  uses: FUN_1406187e0, FUN_140432960
status: derived
date: 2026-11-18
---

# 0x0671 PathMessage0671 (S2C)

Delivers an incremental status update for a single Settler improvement group in a hub (`SettlerGroupStatus`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `hub_id` | `PathSettlerHub.tbl` row ID (`+0x00`) |
| 1 | struct | SettlerImprovementGroupStatus | `status` | 110-bit improvement-group status record (`+0x04..+0x13`, `FUN_14007a730`; see [SettlerImprovementGroupStatus](_STRUCTS.md#settlerimprovementgroupstatus)) |

`FUN_1406185a0` (`0x1403ecec7`) resolves `hub_id` via `FUN_140432960` (`PathSettlerHub.tbl`) and forwards `status` (`+0x04`) to `FUN_1406187e0`, updating `group+0x68` (`remaining_ms`), `group+0x6c` (`current_tier`, `-1` = inactive), and `group+0x70` (`unknown_c`). When an open `0x1E` depot interaction matches the affected group's creature definition, `FUN_1406185a0` fires `SettlerBuildStatusUpdate(hub_id, unit)`. Full hub snapshots use [0x066E](0x066E-PathMessage066E.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c661`, `FUN_14007a7b0`, `FUN_14007a730`, `FUN_1406185a0`, `FUN_1406187e0`) matched the `14 + 110` bit layout and resolved `hub_id` (`PathSettlerHub.tbl`) and `status.group_id` (`PathSettlerImprovementGroup.tbl`). Promoted `status` from `partial` to `derived`; `status.unknown_c` (`group+0x70`) is unread in the client.
