---
opcode: 0x06B7
name: ExplorerClueClear
direction: S2C
client_functions:
  read: FUN_14007a530
  dispatcher: 0x1403ecdcb
  handler: FUN_140572120
  uses: FUN_140481460
status: verified
date: 2026-11-18
---

# 0x06B7 ExplorerClueClear (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `clue_id` | `PathExplorerScavengerClue.tbl` row ID (`+0x00`) `[code][table]` |

The clue key is a `PathExplorerScavengerClue` ID `[code][table]`. The dispatcher requires
the local unit and Path manager `[code]`.

Removes the clue’s unit pairs through `FUN_140481460` (`path_mgr+0x80`) and erases its location entry from the map at path manager `+0xA0` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071eac`, `FUN_14007a530`, `FUN_140572120`) matched the fixed 14-bit layout and handler behavior field-for-field. Promoted `status` from `partial` to `verified`.
