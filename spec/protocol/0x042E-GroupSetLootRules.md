---
opcode: 0x042E
name: GroupSetLootRules
direction: C2S
client_functions:
  write: FUN_140083580
  size: FUN_140083570
  sender: FUN_140743ff0 (GroupLib.SetLootRules)
status: derived
date: 2026-11-18
---

# 0x042E GroupSetLootRules (C2S)

Requests updating the group's normal loot rule, threshold loot rule, item quality threshold, and harvest rule. Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 2+ Party / Raid): sent by `GroupLib.SetLootRules(eNormalRule, eThresholdRule, eThresholdQuality, eHarvestRule)` (`FUN_140743ff0`). Server broadcasts `0x042F GroupLootRulesChanged` (see [_GROUPS.md](_GROUPS.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | active primary group ID (`+0x00`, `group + 0x48`) |
| 1 | 3 | bits | `loot_rule` | `GroupLib.LootRule` below threshold (`+0x08`: `0` FreeForAll, `1` RoundRobin, `2` NeedBeforeGreed, `3` Master) |
| 2 | 3 | bits | `threshold_rule` | `GroupLib.LootRule` at and above `threshold_quality` (`+0x0c`) |
| 3 | 4 | bits | `threshold_quality` | `GroupLib.LootThreshold` / `Item.CodeEnumItemQuality` (`+0x10`: `1` Inferior .. `7` Artifact) |
| 4 | 2 | bits | `harvest_rule` | `GroupLib.HarvestLootRule` (`+0x14`: `0` FirstTagger, `1` RoundRobin) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u64` + `3 + 3 + 4 + 2` bits = `76` bits via `FUN_140083570` / `FUN_140083580`) and `GroupLib.SetLootRules` (`FUN_140743ff0`) are `[code][lua]`-proven (consistent with [_GROUPS.md](_GROUPS.md)).
