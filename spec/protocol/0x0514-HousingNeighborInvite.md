---
opcode: 0x0514
name: HousingNeighborInvite
direction: S2C
client_functions:
  read: FUN_140091ef0
  sub_read: FUN_1400852f0, FUN_140336a40
  dispatch_case: 0x1403efed7
  handler: FUN_1404bba70
status: verified
date: 2026-11-18
---

# 0x0514 HousingNeighborInvite (S2C)

Notifies the player of an incoming housing neighbor invitation (`FUN_1404bba70` -> `HousingNeighborInviteRecieved(inviter_name)`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `inviter` | Inviter `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_1400852f0` -> housing manager `+0x158/+0x160`) |
| 1 | str | wstring | `inviter_name` | Inviter display name (`+0x10`, `FUN_140336a40` -> housing manager `+0x168`) |

The reply [0x0513 AnswerNeighborInvite](0x0513-AnswerNeighborInvite.md) carries only `1` bit (`accept`); the server correlates the response against the pending invitation (`[inferred]` from absent reply identity).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077802`, `FUN_140091ef0`, `0x1403efed7`, `FUN_1404bba70`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
