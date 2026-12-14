---
opcode: 0x08A1
name: LootOwnerCleared
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_1405ff100 (world dispatcher case 0x1403ef6b7)
status: verified
date: 2026-11-19
---

# 0x08A1 LootOwnerCleared (S2C)

Removes every cached loot drop belonging to `owner_unit_id` from the loot manager (`world+0x7d90`: owner map `+0x08`, drop map `+0x20`, roll map `+0x40`, and master-loot map `+0x60`) `[code]`.

**Where in the flow:** in world: a corpse or chest's loot expires or is withdrawn `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `owner_unit_id` | loot owner unit ID (`+0x00`, matching `owner_unit_id` in [0x07F2 LootList](0x07F2-LootList.md)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_1405ff100` removes each `loot_id` registered under `owner_unit_id` from the master-loot, roll, and drop maps and fires `LootRollUpdate` / `MasterLootUpdate` when those maps change; spawned pinata loot units in the world are removed separately by [0x08A5](0x08A5-UnitDestroyedByEvent.md) or [0x0355](0x0355-UnitDestroy.md) `[code][lua]`.

## Evidence

- Registry entry: opcode 2209 (`struct_size = 4`, `read = FUN_14007ab50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007ab50`, world dispatcher case `0x1403ef6b7`, `FUN_1405ff100`) matched the 32-bit `owner_unit_id` field and three-map loot-manager cleanup field-for-field. Promoted to `status: verified`.
