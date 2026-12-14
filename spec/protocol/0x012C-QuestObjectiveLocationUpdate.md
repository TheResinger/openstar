---
opcode: 0x012C
name: QuestObjectiveLocationUpdate
direction: S2C
client_functions:
  read: FUN_14008ef10
  handler: FUN_1403b9620 (world dispatcher case 0x1403ef768)
  uses: FUN_1403f8270, FUN_1405fc7b0
status: derived
date: 2026-11-18
---

# 0x012C QuestObjectiveLocationUpdate (S2C)

Updates the `WorldLocation2.tbl` map marker location (`objective_entry + 0x38`) for a single objective of an active quest in `*DAT_140c65b80`.

**Where in the flow:** in world (Level 1+ quests): sent when a quest objective dynamically relocates its map indicator.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` ID (`+0x00`, looked up in `*DAT_140c65b80` via `FUN_1405fc7b0`) |
| 1 | 32 | u32 | `objective_index` | 0-based objective index (`+0x04`, checked `< *(quest_static + 0x10)` and used as `quest[objective_index + 2]`) |
| 2 | 17 | bits | `world_location_id` | `WorldLocation2.tbl` ID (`+0x08`, validated via `FUN_1403f8270` and stored at `objective_entry + 0x38`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`15 + 32 + 17 = 64` bits) and `FUN_1403b9620` writing `objective_entry + 0x38` after `FUN_1403f8270` validation are `[code]`-proven.
- Note: no Apollo event is fired directly by `FUN_1403b9620`.
