---
opcode: 0x0513
name: AnswerNeighborInvite
direction: C2S
client_functions:
  size: FUN_14007e600
  write: FUN_14007e610
  sender: FUN_1404ba070, FUN_1404ba0a0, FUN_140736050, FUN_140736080
status: verified
date: 2026-11-18
---

# 0x0513 AnswerNeighborInvite (C2S)

Accepts or declines a pending S2C [0x0514 HousingNeighborInvite](0x0514-HousingNeighborInvite.md), sent via world selector `11` (`FUN_1403f4740`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `accept` | `1` from `HousingLib.NeighborInviteAccept`, `0` from `HousingLib.NeighborInviteDecline` |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007736b`, `FUN_14007e600`, `FUN_14007e610`, `FUN_140736050`, `FUN_140736080`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
