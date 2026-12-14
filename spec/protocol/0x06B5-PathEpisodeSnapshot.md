---
opcode: 0x06B5
name: PathEpisodeSnapshot
direction: S2C
client_functions:
  read: FUN_14008d770
  sub_read: FUN_14008d580
  dispatcher: 0x1403ecd03
  handler: FUN_14056e520
  uses: FUN_14056da50
status: verified
date: 2026-11-18
---

# 0x06B5 PathEpisodeSnapshot (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `episode_id` | `PathEpisode.tbl` row ID (`+0x00`) `[code][table]` |
| 1 | 16 | u16 | `count` | Mission record count (`+0x04`, `FUN_14006bf60(..., 0x10)`) `[code]` |
| 2 | count x struct | PathMissionStateEntry[count] | `missions` | 80-bit mission records (`+0x08`, `FUN_14008d580`; see [PathMissionStateEntry](_STRUCTS.md#pathmissionstateentry) and [0x06BB](0x06BB-PathMissionUpdate.md)) `[code]` |

The handler resolves the episode ID against client data and returns
without installing anything if it is absent `[code]`. For a known episode
it looks up the entry in the path manager map at `+0x38` `[code]`. If an object
already exists there, the handler releases it via its virtual
destructor at `0x14056e5c0`, constructs a new object with
`FUN_14056da50`, then installs the new pointer at `0x14056e5f6` `[code]`.
This is a replacement, rather than a merge of changed mission records `[code]`.

This handler does not update the selected-episode pointer at manager
`+0x58` `[code]`. That pointer is installed by
[0x06BF](0x06BF-PathCurrentEpisode.md) `[code]`. On initial load, send the
snapshot before selecting the episode. Once a snapshot is installed,
use [0x06BB](0x06BB-PathMissionUpdate.md) for incremental mission
progress; replacing an episode while it is selected may leave a stale
pointer `[inferred]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071db7`, `FUN_14008d770`, `FUN_14008d580`, `FUN_14056e520`) matched the `14 + 16 + count * 80` bit layout and episode replacement logic field-for-field. Promoted `status` from `partial` to `verified`.
