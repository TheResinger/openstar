---
opcode: 0x0469
name: GroupMemberPositions
direction: S2C
client_functions:
  read: FUN_140084030 (nested FUN_1400852f0, FUN_1400a8a30)
  dispatcher: 0x1403f0723
  handler: FUN_140426bc0
status: derived
date: 2026-11-19
---

# 0x0469 GroupMemberPositions (S2C)

Delivers parallel arrays of world coordinates, `WorldZone.tbl` IDs, and combat flags for `count` members of the primary group on `world_id` and fires `Group_UpdatePosition(arMembers)` for `MiniMap` and `ZoneMap` ([_GROUPS.md](_GROUPS.md)) `[code][lua]`.

**Where in the flow:** in world — broadcast periodically to primary group members `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | primary 64-bit group ID (`+0x00`, matched against `world + 0x6c50` only) `[code]` |
| 1 | 15 | bits | `world_id` | `World.tbl` row ID (`+0x08`, exposed on every Lua entry as `idWorld`) `[code][table]` |
| 2 | 32 | u32 | `count` | element count of all four parallel arrays (`+0x0C`) `[code]` |
| 3 | count x struct | ItemCharacterIdentity[count] | `members` | member `(realm_id, character_id)` keys (`*(+0x10)`, `FUN_1400852f0`, resolved to 1-based `nIndex`) `[code]` |
| 4 | count x struct | Vector3[count] | `positions` | member `(x, y, z)` world coordinates (`*(+0x18)`, `FUN_1400a8a30`, Lua `tWorldLoc` and `tZoneMap`) `[code]` |
| 5 | count x 32 | u32[count] | `zone_ids` | raw block of `count x 4` bytes (`*(+0x20)`, `FUN_140337160`): `WorldZone.tbl` IDs used to compute `tZoneMap` when the member's unit is not locally spawned (else `unit + 0x17E8`) `[code][table]` |
| 6 | count x 32 | u32[count] | `flags` | raw block of `count x 4` bytes (`*(+0x28)`, `FUN_140337160`): bit `0` (`0x01`) = `bInCombatPvp`, bit `1` (`0x02`) = `bInCombatPve`, `(v & 3) != 0` = `bInCombat`; upper 30 bits unread `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_140426bc0` checks `group_id` against the primary group (`world + 0x6c50`), builds one Lua row `{nIndex, idWorld, bInCombatPvp, bInCombatPve, bInCombat, tZoneMap, tWorldLoc}` per found member, and fires Apollo event `Group_UpdatePosition(arMembers)` (`"T"`) `[code]`.

## Evidence

- Registry entry: opcode 1129 (`struct_size = 48`, `read = FUN_140084030`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140084030`, `FUN_1400852f0`, `FUN_1400a8a30`, `FUN_1403ec6a0` at `0x1403f0723`, `FUN_140426bc0`) matched all 7 wire fields and `Group_UpdatePosition(arMembers)` field-for-field, normalized the four array types (`ItemCharacterIdentity[count]`, `Vector3[count]`, `u32[count]`) for schema generation, and created `evidence/0x0469/notes.md`. Kept `status: derived` because the upper 30 bits of `flags` are unread by `FUN_140426bc0` `[unproven]`.
