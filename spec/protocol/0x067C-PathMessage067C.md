---
opcode: 0x067C
name: PathMessage067C
direction: S2C
client_functions:
  read: FUN_14007a220
  dispatcher: 0x1403eedb8
  handler: FUN_140612740
  uses: FUN_1406168f0, FUN_14056b530
status: verified
date: 2026-11-18
---

# 0x067C PathMessage067C (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `event_id` | `PathSoldierEvent.tbl` holdout event ID (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `result` | `PathMission.PlayerPathSoldierResult_*` (`0` `FailUnknown` .. `9` `Success`, `+0x04`) `[code]` |

The handler clears the current wave cue at world `+0x79F0`, resolves
the event, removes its active entry, then emits
`SoldierHoldoutEnd(event, result)` at `0x140612824` `[code]`.
The result 9 branch can play a victory bark on the anchor unit
(`FUN_1406168f0`, test at `0x14061690f`); it then resets the
holdout’s local status. If the current episode has a matching
type-0 mission, the outer handler refreshes it through
`FUN_14056b530` at `0x1406127f4`. That refresh does not set the
mission’s completed bit. A server awarding completion still sends
[0x06BB](0x06BB-PathMissionUpdate.md) with the new mission state.

PathTracker.lua uses success to show victory and otherwise selects
the failure message. PathSoldierMissions.lua closes the holdout panel.

Client Lua registers these `PathMission.PlayerPathSoldierResult_*`
values at `0x14067ac55–0x14067af7c`:

| Value | Name |
|---|---|
| 0 | FailUnknown |
| 1 | FailTimeOut |
| 2 | FailDefenceDeath |
| 3 | FailLostResources |
| 4 | FailNoParticipants |
| 5 | FailLeaveArea |
| 6 | FailDeath |
| 7 | FailParticipation |
| 8 | ScriptCancel |
| 9 | Success |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c471`, `FUN_14007a220`, `FUN_140612740`, `FUN_1406168f0`) matched the fixed 46-bit (`14 + 32`) layout and `PlayerPathSoldierResult` enum values field-for-field. Promoted `status` from `derived` to `verified`.
