---
opcode: 0x0515
name: EvictHousingNeighbor
direction: C2S
client_functions:
  size: FUN_140086800
  write: FUN_140086850
  sub_write: FUN_140085170, FUN_140336040
  sender: FUN_1404b9f10, FUN_140735fb0
status: verified
date: 2026-11-18
---

# 0x0515 EvictHousingNeighbor (C2S)

Removes a housing neighbor (`HousingLib.NeighborEvict` `FUN_140735fb0`, `FUN_1404b9f10`), sent via world selector `11` (`FUN_1403f4740`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `target` | Neighbor character `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | str | wstring | `name` | Neighbor character name (`+0x10`, `FUN_140336040`; empty when evicting by cached neighbor identity) |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077334`, `FUN_140086800`, `FUN_140086850`, `FUN_1404b9f10`, `FUN_140735fb0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
