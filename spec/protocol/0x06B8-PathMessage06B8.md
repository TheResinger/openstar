---
opcode: 0x06B8
name: ExplorerClueSetLocation
direction: S2C
client_functions:
  read: FUN_14008d960
  dispatcher: 0x1403ecdf3
  uses: FUN_140722000, FUN_140032640, FUN_140571c60
status: verified
date: 2026-11-18
---

# 0x06B8 ExplorerClueSetLocation (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 17 | bits | `world_location_id` | `WorldLocation2.tbl` row ID (`+0x00`) `[code][table]` |
| 1 | 14 | bits | `clue_id` | `PathExplorerScavengerClue.tbl` row ID (`+0x04`) `[code][table]` |

The clue key is a `PathExplorerScavengerClue` ID `[code][table]`. The dispatcher requires
the local unit and Path manager `[code]`.

The dispatch branch looks up the clue through `FUN_140722000` and stores the location under that clue in `path_mgr+0xA0` at `0x1403ece17–0x1403ece29` `[code]`. The clue-ratio helper `FUN_140571c60` uses the stored `WorldLocation2` location `[code][table]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071e7b`, `FUN_14008d960`, `0x1403ecdf3`) matched the fixed 31-bit (`17 + 14`) layout and inline map update field-for-field. Promoted `status` from `partial` to `verified`.
