---
opcode: 0x06BF
name: PathCurrentEpisode
direction: S2C
client_functions:
  read: FUN_14008d850
  dispatcher: 0x1403ecd2b
  handler: FUN_14056ea80
  uses: FUN_14056b5a0
status: derived
date: 2026-11-18
---

# 0x06BF PathCurrentEpisode (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `unknown_0` | Decoded 15-bit integer unread by `FUN_14056ea80` (`+0x00`; `[inferred]` `WorldZone.tbl` row ID, unproven) `[code]` |
| 1 | 14 | bits | `episode_id` | Current `PathEpisode.tbl` row ID; `0` clears the current episode (`+0x04`) `[code][table]` |

The handler resets the prior episode selection and reads the ID at
`0x14056eae8` `[code]`. A zero ID takes the refresh-only branch through
`FUN_14056b5a0` `[code]`. Otherwise it resolves the episode, stores the
selected object at path manager `+0x58` at `0x14056ebfe`, and
runs the selected episode's mission refresh `[code]`. In the later loop at
`0x14056ec10`, RDI holds the episode object, not the packet `[code]`.
`unknown_0` (`+0x00`) is unread by the client `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071de8`, `FUN_14008d850`, `FUN_14056ea80`) matched the fixed 29-bit (`15 + 14`) layout and handler behavior field-for-field. Promoted `status` from `partial` to `derived`; `unknown_0` (`+0x00`) is unread in the client.
