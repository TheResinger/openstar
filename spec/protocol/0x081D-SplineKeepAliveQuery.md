---
opcode: 0x081D
name: SplineKeepAliveQuery
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  read: FUN_14007ab50 (registered; world dispatcher case 0x1403f0e49 calls no-op stub FUN_1403cd550)
  sender: FUN_140634390 (periodic 600,000 ms timer at world + 0x7ad8; initialized in FUN_140633380)
status: derived
date: 2026-11-20
---

# 0x081D SplineKeepAliveQuery (C2S)

Reports a dynamic world spline (`world + 0x7ac0`, created via [0x081A SplineCreate](0x081A-SplineCreate.md) or [0x081B SplineCloneOffset](0x081B-SplineCloneOffset.md)) that has been cached on the client for at least `900,000` ms (15 minutes). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world, periodic every `600,000` ms (10 minutes) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `spline_id` | dynamic spline ID whose age `(FUN_14018cdf0() - entry->created_tick_ms) > 899,999` ms (`+0x00`) `[code]` |

## Behaviour

- `FUN_140634390` walks every entry `{ u32 spline_id, u32 created_tick_ms, CSpline *spline }` in `world + 0x7ac0`, sends one `0x081D` message per entry with unsigned age `> 899,999` ms (`>= 900,000` ms = 15 minutes), and rearms timer `world + 0x7ad8` for `600,000` ms (10 minutes) `[code]`.
- `FUN_140634390` does not update `created_tick_ms` or delete the spline locally; a dynamic spline older than 15 minutes continues generating `0x081D` every 10 minutes until the server sends [0x081C SplineDestroy](0x081C-SplineDestroy.md) (or the world unloads via `FUN_140633b00`) `[code]`.

## Evidence

- Registry entry: `FUN_14006c290` registration for `0x081D` (`2077`, `struct_size = 4`, `size = FUN_14007d000`, `write = FUN_14007d010`, `read = FUN_14007ab50`) `[code]`.
