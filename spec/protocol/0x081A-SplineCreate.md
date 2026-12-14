---
opcode: 0x081A
name: SplineCreate
direction: S2C
client_functions:
  read: FUN_1400afce0 (nested FUN_1400afa80, FUN_1400a8a30, FUN_14008f650)
  write: FUN_1400afb30 (nested FUN_1400af9b0; registered, no client sender found)
  size: FUN_1400afb00
  handler: FUN_140633d80 (world dispatcher case 0x1403f0e16)
  uses: FUN_1407a2bb0 (CSpline ctor), FUN_1407a7140 (insert node), FUN_1407a4640 (rebuild spline), FUN_140633cb0 (spline lookup)
status: derived
date: 2026-11-20
---

# 0x081A SplineCreate (S2C)

Registers a server-authored dynamic world spline in `world + 0x7ac0` so subsequent [0x0638 UnitCommands](0x0638-UnitCommands.md) (or [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md) spawn commands) can drive units along `spline_id` via `SetPositionSpline` (`type 5`), `SetPositionSplineChain` (`type 6`), `SetRotationSpline` (`type 16`), or `SetRotationSplineChain` (`type 17`) `[code]`.

**Where in the flow:** in world, before an [EntityCommand](_STRUCTS.md#entitycommand) or [0x081B SplineCloneOffset](0x081B-SplineCloneOffset.md) references `spline_id` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `spline_id` | dynamic spline ID (`+0x00`; must satisfy `spline_id >= *(u32 *)(world + 0x7ab0)`, where `world + 0x7ab0` is initialized in `FUN_140633380` to `1 + max(Spline2.ID)` loaded for the active world — global Build 16042 `max(Spline2.ID)` across `13,304` rows is `22927`, so `>= 22928` is safe in every world — else rejected with `0x80004005`; an already-existing dynamic ID returns `0` without overwriting) `[code][table]` |
| 1 | 15 | bits | `world_id` | `World.tbl` ID (`+0x04` -> `spline + 0x08` via `FUN_1407a2bb0`) `[code][table]` |
| 2 | 2 | bits | `spline_type` | 2-bit curve type (`+0x08` -> `spline + 0x0c` via `FUN_1407a2bb0`; `Spline2.tbl` uses `{0, 1}`) `[code][table]` |
| 3 | 32 | u32 | `node_count` | number of control points (`+0x0c`; `SetPositionSpline` / `SetPositionSplineChain` require `>= 2` nodes) `[code]` |
| 4 | node_count x struct | SplineNodeInfo[node_count] | `nodes` | ordered control points (`*(+0x10)`, stride `0x28`, `320` bits each via `FUN_1400afa80` / `FUN_1400af9b0`; see [SplineNodeInfo](_STRUCTS.md#splinenodeinfo)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`. Fixed header is `81` bits (`0x51` in `FUN_1400afb00`) plus `node_count * 320` bits (`0x140`).

## Behaviour

- Allocates a `0x60`-byte `CSpline` (`FUN_1407a2bb0`), appends `nodes[0..node_count - 1]` with `FUN_1407a7140` + `FUN_1407a4640` using the identical node layout as static `Spline2Node.tbl` rows in `FUN_140633380`, stamps `created_tick_ms = FUN_14018cdf0()`, and inserts `{ spline_id, created_tick_ms, spline }` into the red-black tree at `world + 0x7ac0` `[code]`.
- `FUN_140633cb0` routes `id < *(u32 *)(world + 0x7ab0)` to the static `Spline2.tbl` hash table (`world + 0x7aa8`) and `id >= *(u32 *)(world + 0x7ab0)` to `world + 0x7ac0`. To avoid colliding with any static ID across all worlds, servers should allocate dynamic `spline_id` values strictly above the global maximum `Spline2.tbl` ID `[code][table]`.
- Dynamic splines older than `899,999` ms (`>= 15` minutes) are reported to the server every 10 minutes via [0x081D SplineKeepAliveQuery](0x081D-SplineKeepAliveQuery.md) until removed by [0x081C SplineDestroy](0x081C-SplineDestroy.md) or world teardown (`FUN_140633b00`) `[code]`.

## Evidence

- Registry entry: `FUN_14006c290` registration for `0x081A` (`2074`, `struct_size = 24`, `size = FUN_1400afb00`, `write = FUN_1400afb30`, `read = FUN_1400afce0`) `[code]`.
