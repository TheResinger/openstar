---
opcode: 0x081B
name: SplineCloneOffset
direction: S2C
client_functions:
  read: FUN_1400affc0 (nested FUN_1400a8a30)
  write: FUN_1400afe10 (registered; no client sender found)
  size: FUN_1400afdf0
  handler: FUN_140633fe0 (world dispatcher case 0x1403f0e28)
  uses: FUN_1407a2c40 (CSpline copy ctor), FUN_1407a4640 (rebuild spline)
status: derived
date: 2026-11-20
---

# 0x081B SplineCloneOffset (S2C)

Clones an existing static (`Spline2.tbl`) or dynamic ([0x081A SplineCreate](0x081A-SplineCreate.md)) world spline under a new dynamic `spline_id`, translating every control point by `(offset.x, offset.z)` and replacing each node's world `Y` coordinate with `node_heights[i]` `[code]`.

**Where in the flow:** in world, before an [EntityCommand](_STRUCTS.md#entitycommand) (`SetPositionSpline` `5`, `SetPositionSplineChain` `6`, `SetRotationSpline` `16`, or `SetRotationSplineChain` `17`) references `new_spline_id` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `source_spline_id` | existing static (`< *(u32 *)(world + 0x7ab0)`) or dynamic (`>= *(u32 *)(world + 0x7ab0)`) spline ID to copy (`+0x00`; unknown ID returns `0x80004005`) `[code]` |
| 1 | 32 | u32 | `new_spline_id` | dynamic spline ID to register (`+0x04`; `< *(u32 *)(world + 0x7ab0)` returns `0x80004005`; already-existing dynamic ID returns `0` without overwriting) `[code]` |
| 2 | struct | Vector3 | `offset` | world translation (`+0x08..+0x13`, `FUN_1400a8a30`): `offset.x` (`+0x08`) and `offset.z` (`+0x10`) are added to each node's `x` and `z`; `offset.y` (`+0x0c`) is unread `[code]` |
| 3 | 32 | u32 | `node_count` | number of entries in `node_heights` (`+0x14`; must equal `source_spline->GetNodeCount()`, `vtable + 0x20`, else returns `0x80004005`) `[code]` |
| 4 | node_count x 32 | f32[node_count] | `node_heights` | raw block of `node_count * 4` bytes (`FUN_140337160` / `FUN_1403360d0`, `+0x18`): replacement world height `Y` for cloned node `0..node_count - 1` `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `f32` = 32-bit IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Looks up `source_spline_id` in `world + 0x7aa8` (static `Spline2.tbl` hash table when `< world + 0x7ab0`) or `world + 0x7ac0` (dynamic spline red-black tree when `>= world + 0x7ab0`), verifies `source->GetNodeCount() == node_count`, copy-constructs a `0x60`-byte `CSpline` (`FUN_1407a2c40`, preserving `world_id`, `spline_type`, `frame_time`, `facing`, `fovy`, and `event_id` per node), rewrites each node `i` (`stride 0x70` in `spline->nodes` at `spline + 0x18`) to `{ src[i].x + offset.x, node_heights[i], src[i].z + offset.z }` rebuilding the spline (`FUN_1407a4640`), and inserts `{ new_spline_id, tick_ms, spline }` into `world + 0x7ac0` `[code]`.
- Removed by [0x081C SplineDestroy](0x081C-SplineDestroy.md) or world teardown (`FUN_140633b00`), and subject to the 15-minute age check in [0x081D SplineKeepAliveQuery](0x081D-SplineKeepAliveQuery.md) `[code]`.

## Evidence

- Registry entry: `FUN_14006c290` registration for `0x081B` (`2075`, `struct_size = 32`, `size = FUN_1400afdf0`, `write = FUN_1400afe10`, `read = FUN_1400affc0`) `[code]`.
