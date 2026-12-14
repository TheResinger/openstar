---
opcode: 0x0512
name: InviteHousingNeighbor
direction: C2S
client_functions:
  size: FUN_140086800
  write: FUN_140086850
  sub_write: FUN_140085170, FUN_140336040
  sender: FUN_1404b9db0, FUN_14070f530, FUN_140735eb0
status: verified
date: 2026-11-18
---

# 0x0512 InviteHousingNeighbor (C2S)

Invites another character to become a housing neighbor, sent via world selector `11` (`FUN_1403f4740`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `target` | Target `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_140085170`; populated when inviting by selected friend/unit, `{0, 0}` when inviting by name) |
| 1 | str | wstring | `name` | Target character name (`+0x10`, `FUN_140336040`; populated by `NeighborInviteByName` / slash command, empty when inviting by identity) |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400772fd`, `FUN_140086800`, `FUN_140086850`, `FUN_1404b9db0`, `FUN_14070f530`, `FUN_140735eb0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
