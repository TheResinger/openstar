---
opcode: 0x00E1
name: ZoneCompletionUpdate
direction: S2C
client_functions:
  read: FUN_14007a220
  handler: FUN_1404a7b30 (world dispatcher case 0x1403ee027)
  uses: FUN_1404a7eb0, FUN_1404a8180, FUN_1404a9b30, FUN_1404cf010, FUN_140610e70
status: derived
date: 2026-11-21
---

# 0x00E1 ZoneCompletionUpdate (S2C)

Updates a single standalone `Datacube` (`0 = Datacube`) or `Chronicle` (`1 = Chronicle`) entry in `CDatacubeManager` (`DAT_140c659b0` at `+0x3f0` / `+0x410`), updates `CZoneCompletionManager` (`DAT_140c65a20` category `4` `Datacube` or `5` `Tale` via `FUN_1404cf010`, emitting `ZoneCompletionUpdated` when newly completed), locally dispatches `CombatLogDatacube` (`0x21 = 33`, `FUN_140610e70`), fires `DatacubeUpdated(datacube_id, false)` (`0x140aff488` at `0x1403ee042`), and marks world unit interaction icons dirty (`world + 0x6f98 = 1` at `0x1403ee073`) `[code][table][lua]`.

**Where in the flow:** in world (Level 1+): sent when interacting with (`0x0097` / `0x00B3`) or unlocking a world `Datacube` (`Creature2.datacubeId != 0`, `type == 0`) or multi-part `Chronicle` piece (`type == 1`). **Never send `0x00E1` for volume-linked `Journal`s (`type == 2`, `Creature2.datacubeVolumeId != 0`)**: use [0x00E2 ZoneCompletionJournalUpdate](0x00E2-ZoneCompletionJournalUpdate.md) exclusively (`0x00E1` passes category `4` `Datacube` to `FUN_1404cf010` for every `type != 1` at `0x1404a7c84..0x1404a7c93` and duplicates `CombatLogDatacube` + `DatacubeUpdated`; see [rules/lore.md](../rules/lore.md)) `[code][table][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `datacube_id` | `Datacube.tbl` row ID (`+0x00`, `maxid = 887`, resolved via `FUN_1404a9b30` using `world + 0x1bf0`) `[code][table]` |
| 1 | 32 | u32 | `progress_bitmask` | updated collection/part bitmask (`+0x04`; completed into `dcMgr+0x3f0` when `datacubeTypeEnum != 1` or `popcount32(progress_bitmask) >= Datacube.unlockCount` at `+0x2c`, else stored in `dcMgr+0x410`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 32 = 46` bits), `Datacube.unlockCount` (`+0x2c`) popcount check in `FUN_1404a7b30`, `CZoneCompletionManager` category `4`/`5` propagation (`FUN_1404cf010`), local `CombatLogDatacube` (`33`) synthesis, `world + 0x6f98 = 1` per-player `Activation 0x26` refresh, and `DatacubeUpdated(datacube_id, false)` (`"ib"`, `bIsVolume = false`) at `0x1403ee04e` are `[code][table][lua]`-proven. See [rules/lore.md](../rules/lore.md).
