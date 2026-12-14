---
opcode: 0x067E
name: PathMessage067E
direction: S2C
client_functions:
  read: FUN_14007a550
  dispatcher: 0x1403ed009
  handler: FUN_14042db70
status: verified
date: 2026-11-18
---

# 0x067E PathMessage067E (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `delay_ms` | Delay until burrows pop, in milliseconds (`+0x00`) `[code]` |
| 1 | 32 | u32 | `unit_count` | Number of world unit IDs (`+0x04`) `[code]` |
| 2 | unit_count x 32 | u32[unit_count] | `unit_ids` | Raw `unit_count * 4` bytes (`FUN_140337160`) of world unit IDs (`+0x08`) `[code]` |

The decoder allocates and reads four bytes per unit
(`0x14007a5b5`, `0x14007a5dc`); the second field counts units,
not bytes `[code]`. Handler `FUN_14042db70` resolves each ID to a world
unit, skips unresolved IDs, and multiplies the delay by 0.001
at `0x14042dc69` `[code]`. It emits
`PlayerPathSoldierNewWhackAMoleBurrows(delay_seconds, units)` `[code]`.
PathSoldierMissions.lua attaches a countdown to each supplied
unit and excludes the local player `[lua]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c566`, `FUN_14007a550`, `FUN_14042db70`) matched the `32 + 32 + unit_count * 32` bit layout and handler behavior field-for-field. Promoted `status` from `derived` to `verified`.
