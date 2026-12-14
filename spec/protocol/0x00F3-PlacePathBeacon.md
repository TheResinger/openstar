---
opcode: 0x00F3
name: PlacePathBeacon
direction: C2S
client_functions:
  size: FUN_14007b040
  write: FUN_14007b050
  sender: FUN_14056fbe0, FUN_1405700f0
  uses: FUN_14077cce0, FUN_140721ef0
status: derived
date: 2026-11-18
---

# 0x00F3 PlacePathBeacon (C2S)

Activates the nearest unfinished Explorer or Settler node within range (`PathNodeActivate`). Sent via world selector `3` (`FUN_1403f4900`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `mission_id` | `PathMission.tbl` row ID of an incomplete Area (`3`), Vista (`15`), or Scout (`27`) mission in the current episode (`+0x00`) |
| 1 | 32 | u32 | `node_index` | Zero-based index of the activated node in the mission's `PathExplorerArea` node list (`+0x04`, selected by `FUN_14077cce0`) |

The path action dispatcher sends Settler (`1`) through `FUN_1405700f0` (`0x140570325`) and Explorer (`3`) through `FUN_14056fbe0` (`0x14056fdb2`). Both walk incomplete missions matching type mask `0x08008008` (types `3`, `15`, `27`), call `FUN_14077cce0` (skipping nodes whose bit is already satisfied via `vtable + 0x50` and minimizing `distance - radius`), verify range against `PathExplorerNode.worldLocation2Id`, and send at most one `0x00F3` per press. The server answers with [0x06BB](0x06BB-PathMissionUpdate.md) setting `1 << node_index` in `progress` (`[inferred]` bit mapping).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006cb23`, `FUN_14007b040`, `FUN_14007b050`, `FUN_14056fbe0`, `FUN_1405700f0`) confirmed the `15 + 32` bit layout and corrected field 1's description in place (`node_index` in the mission's node list, tested against `0x06BB` `progress` bits). Set `status: derived`.
