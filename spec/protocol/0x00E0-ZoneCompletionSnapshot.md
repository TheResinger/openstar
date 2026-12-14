---
opcode: 0x00E0
name: ZoneCompletionSnapshot
direction: S2C
client_functions:
  read: FUN_14008eb30
  handler: FUN_1404a75d0 (world dispatcher case 0x1403ee00f)
  uses: FUN_1404a7eb0, FUN_1404a80b0, FUN_1404a8430, FUN_1404a9b30, FUN_1404cf010
status: derived
date: 2026-11-21
---

# 0x00E0 ZoneCompletionSnapshot (S2C)

Replaces the client's full **Datacube, Chronicle/Tale, and DatacubeVolume (Journal)** collection state in `CDatacubeManager` (`DAT_140c659b0`), recomputes Lore category counters (`4 = Datacube`, `5 = Tale`, `6 = Journal`) in `CZoneCompletionManager` (`DAT_140c65a20` via `FUN_1404cf010`), fires Apollo event `DatacubeUpdated()` (`0x140aff488` at `0x1403ee01e -> 0x1403edfdd`), and marks world unit interaction icons dirty (`world + 0x6f98 = 1` at `0x1403ee025 -> 0x1403edfeb`) `[code][table][lua]`.

**Where in the flow:** initial world entry (**must follow** player [0x0262](0x0262-RegisterWorldUnit.md) + [0x019B AssignLocalPlayer](0x019B-AssignLocalPlayer.md) so `world + 0x1bf0` holds the player's faction pointer; `CDatacubeManager` and `CZoneCompletionManager` persist across in-world [0x00AD](0x00AD-WorldEntryPrepare.md) transfers without needing `0x00E0` resent — see [rules/lore.md](../rules/lore.md)) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `datacube_entry_count` | number of standalone `Datacube` (`type == 0`) and `Chronicle` (`type == 1`) entries (`+0x00`) `[code][table]` |
| 1 | datacube_entry_count x struct | ZoneCompletionEntry[datacube_entry_count] | `datacube_entries` | `Datacube.tbl` records (`*(+0x08)`, `46` bits each: `14`-bit `datacube_id`, `32`-bit `progress_bitmask`; requires `world + 0x1bf0 != NULL` at `0x1404a77a9`; split into partial Chronicles in `dcMgr+0x410` when `datacubeTypeEnum == 1 && popcount32(progress_bitmask) < Datacube.unlockCount` vs completed Datacubes/Chronicles in `dcMgr+0x3f0`, incrementing `CZoneCompletionManager` category `5` (`Tale`) for `type == 1` or `4` (`Datacube`) for `type != 1` at `0x1404a7907..0x1404a7919` — **never include volume-linked `type == 2` Journals here!**) `[code][table]` |
| 2 | 32 | u32 | `volume_entry_count` | number of `DatacubeVolume.tbl` (Journal volume) entries (`+0x10`) `[code][table]` |
| 3 | volume_entry_count x struct | ZoneCompletionEntry[volume_entry_count] | `volume_entries` | `DatacubeVolume.tbl` progress records inserted into `dcMgr + 0x430` (`*(+0x18)`, `46` bits each: `14`-bit `volume_id`, `32`-bit `progress_bitmask`; increments `CZoneCompletionManager` category `6` (`Journal`) at `0x1404a7af9` via `FUN_1404cf010` when `FUN_1404a80b0` finds `popcount32(progress_bitmask) >= volumeChildCount`, and drives `GetJournalsForZone` + `IsDatacubeComplete` fallback for child `Datacube` rows) `[code][table][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout, `CDatacubeManager` (`DAT_140c659b0`) population (`+0x3f0`/`+0x410` for `Datacube`/`Chronicle` and `+0x430` exclusively for `DatacubeVolume` Journals), `CZoneCompletionManager` (`DAT_140c65a20`) category `4`/`5`/`6` updates (`FUN_1404cf010`), `world + 0x1bf0` post-`0x019B` ordering requirement, `world + 0x6f98 = 1` activation refresh, and `DatacubeUpdated()` emission are `[code][table][lua]`-proven. See [rules/lore.md](../rules/lore.md) and [rules/paths.md](../rules/paths.md).
