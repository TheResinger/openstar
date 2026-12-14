---
opcode: 0x06B9
name: ExplorerClueAddUnits
direction: S2C
client_functions:
  read: FUN_14008d8b0
  dispatcher: 0x1403ecd7b
  handler: FUN_140571ed0
  uses: FUN_140722000
status: verified
date: 2026-11-18
---

# 0x06B9 ExplorerClueAddUnits (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `clue_id` | `PathExplorerScavengerClue.tbl` row ID (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `unit_count` | Number of world unit IDs (`+0x04`) `[code]` |
| 2 | unit_count x 32 | u32[unit_count] | `unit_ids` | Raw `unit_count * 4` bytes (`FUN_140337160`) of world unit IDs (`+0x08`) `[code]` |

The clue key is a `PathExplorerScavengerClue` ID `[code][table]`. The dispatcher requires
the local unit and Path manager `[code]`.

The reader multiplies the count by four at `0x14008d915` and `0x14008d93c` `[code]`. The handler looks up the clue with `FUN_140722000` and adds each clue/unit pair at `0x140571f13–0x140571f2f` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071e19`, `FUN_14008d8b0`, `FUN_140571ed0`) matched the `14 + 32 + unit_count * 32` bit layout and handler behavior field-for-field. Promoted `status` from `partial` to `verified`.
