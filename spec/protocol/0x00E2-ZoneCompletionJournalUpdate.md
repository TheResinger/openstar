---
opcode: 0x00E2
name: ZoneCompletionJournalUpdate
direction: S2C
client_functions:
  read: FUN_14007a220
  handler: FUN_1404a7d40 (world dispatcher case 0x1403ee082)
  uses: FUN_1404a7f50, FUN_1404a80b0, FUN_1404a8180, FUN_1404a8430, FUN_1404a88a0, FUN_1404cf010, FUN_140610e70, FUN_140756430
status: derived
date: 2026-11-21
---

# 0x00E2 ZoneCompletionJournalUpdate (S2C)

Updates a single `DatacubeVolume.tbl` (Journal volume — **both single-article and multi-article**) progress entry in `CDatacubeManager` (`DAT_140c659b0 + 0x430`), updates `CZoneCompletionManager` (`DAT_140c65a20` category `6` `Journal` via `FUN_1404cf010` when `FUN_1404a80b0` finds `popcount32(progress_bitmask) >= volumeChildCount`), locally dispatches `CombatLogDatacube` (`0x21 = 33`, `eDatacubeType = 2`, `bHasPieces = (children.size() > 1)`), fires `DatacubeUpdated(volume_id, true)` (`0x140aff488` at `0x1403ee09b`), and marks world unit interaction icons dirty (`world + 0x6f98 = 1` at `0x1403ee0bb -> 0x1403edfeb`) `[code][table][lua]`.

**Where in the flow:** in world (Level 1+): sole S2C delta sent when interacting with (`0x0097` / `0x00B3`) any world Journal prop (`Creature2.datacubeVolumeId != 0`, `409` rows — e.g. Stormtalon's Lair `Creature2 37147` -> `DatacubeVolume 34` -> `Datacube 245`). Do **not** also send [0x00E1](0x00E1-ZoneCompletionUpdate.md) for the child `Datacube`: `GetJournalsForZone` reads `dcMgr + 0x430` exclusively, and `IsDatacubeComplete` (`FUN_1404a7f50`) automatically marks the first `popcount32(progress_bitmask)` child `Datacube` rows of `volume_id` complete via `dcMgr + 0x08` (`parentVolume`). Note that the world unit **must** be spawned in [0x0262](0x0262-RegisterWorldUnit.md) Kind `10` with `quest_objective_bit_index = 0` (`0..N-1` for multi-piece volumes, **never `-1`**) so `FUN_1404a8180` matches `progress_bitmask` and hides `Activation 0x26` `[code][table][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `volume_id` | `DatacubeVolume.tbl` row ID (`+0x00`, `maxid = 446`, stored in `dcMgr + 0x430` and checked via `FUN_1404a80b0` / `FUN_1404a8430`) `[code][table]` |
| 1 | 32 | u32 | `progress_bitmask` | updated volume placement bitmask (`+0x04`; `1u << bit_index` per collected placement, unlocking `volume.children[0 .. popcount32(progress_bitmask) - 1]`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 32 = 46` bits), `dcMgr + 0x430` storage, `FUN_1404a7f50` child-article completion fallback, `CZoneCompletionManager` category `6` update, local `CombatLogDatacube` (`33`) emission, `world + 0x6f98 = 1` (`0x1403ee0bb -> 0x1403edfeb`) per-player prompt refresh, and `DatacubeUpdated(volume_id, true)` (`"ib"`, `bIsVolume = true`) at `0x1403ee0a7` are `[code][table][lua]`-proven. See [rules/lore.md](../rules/lore.md).
