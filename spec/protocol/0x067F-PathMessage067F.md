---
opcode: 0x067F
name: PathMessage067F
direction: S2C
client_functions:
  read: FUN_14007a530
  dispatcher: 0x1403eedca
  handler: FUN_140612850
status: verified
date: 2026-11-18
---

# 0x067F PathMessage067F (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `event_id` | `PathSoldierEvent.tbl` holdout event ID (`+0x00`) `[code][table]` |

The handler clears the wave cue at world `+0x79F0`, resolves the
event, and emits `SoldierHoldoutDeath(event)` at `0x140612892`
if its definition exists `[code]`. PathSoldierMissions.lua hides the timer
and count display and shows the death notice `[lua]`. The handler does
not remove the active holdout or produce a final result; those
are separate in [0x067C](0x067C-PathMessage067C.md) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c535`, `FUN_14007a530`, `FUN_140612850`) matched the fixed 14-bit layout and handler behavior field-for-field. Promoted `status` from `derived` to `verified`.
