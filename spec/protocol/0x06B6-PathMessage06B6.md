---
opcode: 0x06B6
name: ExplorerClueRemoveUnit
direction: S2C
client_functions:
  read: FUN_14007a220
  dispatcher: 0x1403ecda3
  handler: FUN_140572030
status: verified
date: 2026-11-18
---

# 0x06B6 ExplorerClueRemoveUnit (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `clue_id` | `PathExplorerScavengerClue.tbl` row ID (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `unit_id` | World unit ID to remove from `clue_id` (`+0x04`) `[code]` |

The clue key is a `PathExplorerScavengerClue` ID `[code][table]`. The dispatcher requires
the local unit and Path manager `[code]`.

Removes the matching clue/unit pair from the map at path manager `+0x80` `[code]`. Other units for the clue remain `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071e4a`, `FUN_14007a220`, `FUN_140572030`) matched the fixed 46-bit (`14 + 32`) layout and handler behavior field-for-field. Promoted `status` from `partial` to `verified`.
