---
opcode: 0x089F
name: LootItemLootable
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_1403db4a0 (world dispatcher case 0x1403ef6cc)
status: derived
date: 2026-11-18
---

# 0x089F LootItemLootable (S2C)

Marks an existing loot drop (`loot_id`) in the world loot manager (`world + 0x7d90`) as directly lootable (`can_loot = 1`).

**Where in the flow:** in world (Level 2+ Party / Raid): sent after a loot roll or master-loot decision makes a previously locked drop pickable by the player (`0x014F TakeLoot`, see [_LOOT-ROLLS.md](_LOOT-ROLLS.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `loot_id` | loot drop ID in `*(world + 0x7d90) + 0x28` (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` via `FUN_14007ab50`) and `FUN_1403db4a0` setting `*(uint32 *)(node + 0x74) = 1` (`entry + 0x4c` `can_loot`) are `[code]`-proven (consistent with [_LOOT-ROLLS.md](_LOOT-ROLLS.md)).
