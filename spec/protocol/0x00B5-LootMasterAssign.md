---
opcode: 0x00B5
name: LootMasterAssign
direction: C2S
client_functions:
  write: FUN_140088c00
  size: FUN_140083310
  sender: FUN_140700b30 (GameLib.AssignMasterLoot)
status: derived
date: 2026-11-18
---

# 0x00B5 LootMasterAssign (C2S)

Assigns a master-loot item drop (`loot_id`) on a corpse/owner unit to an eligible group member (`ItemCharacterIdentity`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 2+ Party / Raid): sent by `GameLib.AssignMasterLoot(nLootId, unitLooter)` (`FUN_140700b30`, `MasterLoot.lua`) when the master looter awards an item from `GameLib.GetMasterLoot()`. Server completes assignment via `0x08A3 LootRollResult` (`winner_roll == 0xFFFFFFFF`, event `LootAssigned`, see [_LOOT-ROLLS.md](_LOOT-ROLLS.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `owner_unit_id` | corpse/source unit ID owning the drop (`+0x00`, copied from `loot_entry + 0x2c`) |
| 1 | 32 | u32 | `loot_id` | loot entry ID (`+0x04`, Lua `nLootId` looked up in `world + 0x7d90` map `+0x28`) |
| 2 | struct | ItemCharacterIdentity | `target` | recipient `(realm_id, character_id)` (`+0x08..+0x17`, copied from `unitLooter + 0x1a0/+0x1a8`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32`, `u32`, `ItemCharacterIdentity`, fixed `142` bits via `FUN_140083310` / `FUN_140088c00`) and `GameLib.AssignMasterLoot` (`FUN_140700b30`, `140b72fb0`) are `[code][lua]`-proven (consistent with [_LOOT-ROLLS.md](_LOOT-ROLLS.md)).
