---
opcode: 0x081C
name: SplineDestroy
direction: S2C
client_functions:
  read: FUN_14007ab50
  write: FUN_14007d010 (registered; shared single-u32 writer)
  size: FUN_14007d000
  handler: FUN_1406342a0 (world dispatcher case 0x1403f0e3a)
  uses: FUN_140634730 (erase dynamic spline RB-tree node)
status: derived
date: 2026-11-20
---

# 0x081C SplineDestroy (S2C)

Removes a dynamic world spline previously registered by [0x081A SplineCreate](0x081A-SplineCreate.md) or [0x081B SplineCloneOffset](0x081B-SplineCloneOffset.md) from `world + 0x7ac0` `[code]`.

**Where in the flow:** in world, when a temporary server-created spline is no longer needed (including in response to [0x081D SplineKeepAliveQuery](0x081D-SplineKeepAliveQuery.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `spline_id` | dynamic spline ID to remove (`+0x00`; `< *(u32 *)(world + 0x7ab0)` or not found in `world + 0x7ac0` returns `0x80004005`) `[code]` |

## Behaviour

- Looks up `spline_id` in `world + 0x7ac0`, calls `Release` (`vtable + 0x08`) on its `CSpline` instance, frees the `0x10`-byte `{ spline_id, created_tick_ms, spline }` wrapper, and erases the red-black tree entry (`FUN_140634730`) `[code]`.
- Any active movement track (`SetPositionSpline`, `SetPositionSplineChain`, `SetRotationSpline`, `SetRotationSplineChain`) that already resolved `spline_id` via `FUN_140633cb0` holds its own reference count (`vtable + 0x00`) and continues evaluating cleanly until the track ends `[code]`.

## Evidence

- Registry entry: `FUN_14006c290` registration for `0x081C` (`2076`, `struct_size = 4`, `size = FUN_14007d000`, `write = FUN_14007d010`, `read = FUN_14007ab50`) `[code]`.
