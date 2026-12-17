---
opcode: 0x0856
name: TradeskillState
direction: S2C
client_functions:
  read: FUN_1400a3900
  sub_read: FUN_1400a3850, FUN_140081df0
  dispatcher: 0x1403ec92f
  handler: FUN_1405e4cd0
  uses: FUN_1405e4aa0
status: derived
date: 2026-11-18
---

# 0x0856 TradeskillState (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `tradeskill_count` | Number of tradeskill records (`+0x00`) `[code]` |
| 1 | tradeskill_count x struct | TradeskillRecordEntry[tradeskill_count] | `tradeskills` | 480-bit [0x0860](0x0860-TradeskillRecord.md) record bodies (`+0x08`, `FUN_1400a3850`; see [TradeskillRecordEntry](_STRUCTS.md#tradeskillrecordentry)) `[code]` |
| 2 | 32 | u32 | `schematic_count` | Number of non-auto-learned `TradeSkillSchematic2.tbl` IDs (`+0x10`) `[code]` |
| 3 | schematic_count x 32 | u32[schematic_count] | `schematic_ids` | Raw `schematic_count * 4` bytes (`FUN_140337160`) of `TradeSkillSchematic2.tbl` row IDs (`+0x18`) `[code][table]` |
| 4 | 32 | u32 | `coordinate_count` | Number of revealed coordinate entries (`+0x20`) `[code]` |
| 5 | coordinate_count x struct | TradeskillCoordinateEntry[coordinate_count] | `coordinates` | 96-bit `(schematic_id, x, y)` entries (`+0x28`, `FUN_140081df0`; see [TradeskillCoordinateEntry](_STRUCTS.md#tradeskillcoordinateentry)) `[code]` |
| 6 | 32 | u32 | `bitset_word_count` | Number of 32-bit multi-crafted bitset words (`+0x30`) `[code]` |
| 7 | bitset_word_count x 32 | u32[bitset_word_count] | `multi_crafted_bitset` | Raw `bitset_word_count * 4` bytes (`FUN_140337160`) marking schematics in `schematic_ids` by zero-based index (`+0x38`) `[code]` |
| 8 | 32 | u32 | `relearn_cooldown_seconds` | Remaining tradeskill relearn cooldown in seconds; `0` marks inactive (`+0x40`) `[code]` |

Both raw arrays are lengths in four-byte words (`0x1400a39e8`,
`0x1400a3aa5`) `[code]`. The fourth array marks the corresponding schematic
from array 2 by its zero-based position (`0x1405e5112–0x1405e5182`) `[code]`.
The timer value is multiplied by 1000 and added to the client clock `[code]`.

**Coordinate entries:** `FUN_140081df0` reads a 12-byte logical record `[code]`.
`FUN_1405e4cd0` resolves its ID as a schematic, then stores the ID and two
floats in that profession's coordinate map at `+0x58`
(`0x1405e51b0–0x1405e5240`) `[code]`. The same map is updated incrementally by
[0x085F](0x085F-TradeskillState085F.md) `[code]`.

## Snapshot replacement and implicit schematics

The handler first calls `FUN_1405e4aa0` to free existing
profession objects, then resizes and reconstructs the profession
array (`0x1405e4cf8–0x1405e4d27`). This is a replacement
snapshot, not a delta to the previous profession list.

For every profession with a static definition, the client derives
its tier from total XP. It walks the schematic table and adds
auto-learn rows (flag 1) whose tier is not above the derived tier
to that profession's known list
(`0x1405e4fc9–0x1405e4ffe`). The separate wire schematic list
then appends IDs after resolving each ID's profession from the
table (`0x1405e5077–0x1405e50cf`). The append is not a
deduplicating set insertion. To avoid duplicate known entries,
do not repeat already auto-learned schematics merely because they
are known; that recommendation follows from the append behavior.

The snapshot's population path does not use the incremental
notification logic in [0x0860](0x0860-TradeskillRecord.md).
Use that delta message for later changes that should produce the
profession-learned, XP and tier presentation. The snapshot ends
with general profession load/update events at
`0x1405e52a2–0x1405e52df`; it is not a way to replay all
individual learn notifications `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140078e89`, `FUN_1400a3900`, `FUN_1400a3850`, `FUN_140081df0`, `FUN_1405e4cd0`) matched all 9 fields and snapshot replacement logic field-for-field. Promoted `status` from `partial` to `derived`; `TradeskillRecordEntry.unknown_0c` (`prof+0x10`) was then thought unread; 2026-12-17: `CraftingLib.GetAvailableProperties` (`FUN_14059c210`) reads it as flags: a `UnitProperty2.profiencyFlagEnum` (`+0x2c`) must be all in it (every row has 0 in the shipped data).
