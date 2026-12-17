---
opcode: 0x05EF
name: QueueForMatch
direction: C2S
client_functions:
  size: FUN_140098a50
  write: FUN_140098a70
  sub_write: FUN_140098740
  sender: FUN_14076c830
  lua: FUN_14076c770
  uses: FUN_1405bf1d0, FUN_1405c48e0, FUN_1405c3360
status: derived
date: 2026-11-18
---

# 0x05EF QueueForMatch (C2S)

Queues the solo player for specific `MatchingGameMap.tbl` maps or a `MatchingGameType.tbl` category (`MatchMakingLib.Queue`). Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | MatchQueueTarget | `target` | Match type, selected map IDs / game-type ID, and option mask (`+0x00..+0x17`, `FUN_140098740`; see [MatchQueueTarget](_STRUCTS.md#matchqueuetarget)) |
| 1 | 32 | u32 | `roles` | Selected role bitmask from `tQueueOptions.arRoles` (`+0x18`: `0x01` `Tank`, `0x02` `Healer`, `0x04` `DPS`) |
| 2 | 32 | u32 | `prime_level` | Requested Prime tier (`tQueueOptions.nPrimeLevel` at most `FUN_1405c3360`: the lowest, over the queued maps, of the map's world's highest prime level when its game type's `MatchType` is `10..12`, `0` for any other map or without maps) (`+0x1c`) |

`FUN_14076c830` (`param_2 = 0` from `MatchMakingLib.Queue` `FUN_14076c770`) parses `tQueueOptions` via `FUN_1405bf1d0(&local_f0)`:
- `param_1[0]` (`local_f0`): `arRoles` mask (`1 << role` for `role < 3`; solo `MatchType` `1` `Dungeon` and `2` `Adventure` reject `roles == 0` with `MatchQueueResult` `6` `Role`).
- `param_1[1]` (`local_ec`): `nPrimeLevel`, clamped against `FUN_1405c3360` (per map the world's highest prime level, `min(DAT_140c7e6a4[World.veteranTierScalingType] - World.primeLevelOffset, World.primeLevelMax)`, where `DAT_140c7e6a4` is the highest `VeteranTier.primeLevel` per scaling type from `FUN_1406454b0`, not an achieved level; `0` for maps whose game type is not `10..12`).
- `param_1[2]` (`local_e8`): `bAsMercenary == true`.
- `param_1[3]` (`local_e4`): **`bFindOthers == false`** (`0x1405bf4c4–0x1405bf54d`: `param_1[3] = (uVar3 == 0)` when `bFindOthers` is a Lua boolean).
- `param_1[4]` (`local_e0`): `bVeteran == true` (`local_res18` on map-backed solo calls unless overwritten by an earlier random entry in the same `Queue` call).

`target.options` (`+0x14`) starts at `0x20` when `bAsMercenary` is true or `0x40` otherwise, ORs `0x80` when **`bFindOthers == false`** (do-not-find-others), ORs `0x100` when `bVeteran` (`local_res18`) is nonzero, and intersects with the allowed mask at `DAT_140b51560[match_type].+0x08` (`0x14076d161–0x14076d1c0`). For `MatchType` `3` (`Arena`), `4` (`Warplot`), and `6` (`OpenArena`), `FUN_14076c830` sets `target.game_type_id` from `entry+0x18` (`MatchingGameType.tbl` row ID) and leaves `game_map_ids` empty; all other non-random entries append `MatchingGameMap.tbl` row IDs to `game_map_ids` with `game_type_id = 0`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400755ed`, `FUN_140098a50`, `FUN_140098a70`, `FUN_140098740`, `FUN_14076c830`, `FUN_1405bf1d0`, `FUN_1405c3360`) confirmed the wire layout and corrected `target.options` bit `0x80` polarity in place: `FUN_1405bf1d0` sets `param_1[3] = (uVar3 == 0)` at `0x1405bf54d`, so `0x80` encodes `bFindOthers == false` (not `bFindOthers == true`), and resolved `prime_level` (`+0x1C`) clamping via `FUN_1405c3360`. Kept `status: derived`.

## Sender

Built by `MatchMakingLib.Queue` / `QueueAsGroup` in `crates/lua/src/matching.rs`, following [group-finder.md](../rules/group-finder.md) §4.1 (the checks, the entry order and the result codes). `DAT_140b51560`'s `option_mask` per `MatchType` is in §2.1 (read from `.rdata` 2026-12-17; the earlier copy there was wrong for every type but `1`).
