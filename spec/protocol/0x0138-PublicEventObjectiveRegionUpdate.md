---
opcode: 0x0138
name: PublicEventObjectiveRegionUpdate
direction: S2C
client_functions:
  read: FUN_14007b8c0
  handler: FUN_1405f50f0 (world dispatcher case 0x1403ef493)
  uses: FUN_14007b430, FUN_1405f4040, FUN_1405f40f0
status: derived
date: 2026-11-18
---

# 0x0138 PublicEventObjectiveRegionUpdate (S2C)

Adds (`op == 2`) or removes (`op == 3`) a `PublicEventRegionPair` (`WorldZone.tbl` + `MapZoneHexGroup.tbl`) on an active `PublicEventObjective.tbl` row, firing `PublicEventObjectiveLocationAdded` or `PublicEventObjectiveLocationRemoved`.

**Where in the flow:** in world (Level 1+ Public Events): dynamic objective map hex-region add or remove.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `objective_id` | `PublicEventObjective.tbl` row ID (`+0x00`) |
| 1 | 3 | bits | `op` | `2` = add objective region (`vtable + 0x160 = FUN_1405f4040`), `3` = remove objective region (`vtable + 0x168 = FUN_1405f40f0`) (`+0x04`) |
| 2 | struct | PublicEventRegionPair | `region` | 14-bit `world_zone_id` + 17-bit `hex_group_id` (`+0x08..+0x0f`, `FUN_14007b430`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32 + 3 + 31 = 66` bits) and `op` cases `2` and `3` in `FUN_1405f50f0` -> `FUN_1405f4040` / `FUN_1405f40f0` are `[code][table]`-proven.
