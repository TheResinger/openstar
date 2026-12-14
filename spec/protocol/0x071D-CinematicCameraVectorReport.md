---
opcode: 0x071D
name: CinematicCameraVectorReport
direction: C2S
client_functions:
  size: FUN_14007cf70
  write: FUN_14007cf80
  send: FUN_1405cf840, FUN_1405d3700
  uses: FUN_14006bd80, FUN_1403f4900, FUN_1405d49d0, FUN_14062cd90, FUN_140459330
status: derived
date: 2026-11-18
---

# 0x071D CinematicCameraVectorReport (C2S)

Reports a 3D world position and 3D world velocity vector from the client's scripted cinematic camera (`*(world + 0x71a8)`) to the server, either when S2C [0x0212](0x0212-CinematicMessage0212.md) pins an explicit streaming/LOD anchor (`velocity = {0, 0, 0}`) or before S2C [0x0216](0x0216-CinematicMessage0216.md) commits a fixed/linear-vector subject track (mode `0`, staged by [0x0214](0x0214-CinematicMessage0214.md) or seeded on camera creation by [0x0218](0x0218-CinematicTransition.md)).

**Where in the flow:** in world during a cinematic while a scripted camera exists (`world + 0x71a8 != NULL`), sent on world channel selector `3` (`FUN_1403f4900`). Strictly **C2S** (`FUN_14006c290` at `0x14006d211..0x14006d243` registers struct size `0x18`, `size = FUN_14007cf70`, `write = FUN_14007cf80`, `read = 0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `position_x` | World X coordinate (`+0x00`: `camera + 0x490` from `0x0212` or `camera + 0x390` from `0x0216`) |
| 1 | 32 | f32 | `position_y` | World Y coordinate (`+0x04`: `camera + 0x494` or `camera + 0x394`) |
| 2 | 32 | f32 | `position_z` | World Z coordinate (`+0x08`: `camera + 0x498` or `camera + 0x398`) |
| 3 | 32 | f32 | `velocity_x` | World X velocity in units/s (`+0x0c`: `0.0f` from `0x0212`, or `camera + 0x3a0` from `0x0216`) |
| 4 | 32 | f32 | `velocity_y` | World Y velocity in units/s (`+0x10`: `0.0f` from `0x0212`, or `camera + 0x3a4` from `0x0216`) |
| 5 | 32 | f32 | `velocity_z` | World Z velocity in units/s (`+0x14`: `0.0f` from `0x0212`, or `camera + 0x3a8` from `0x0216`) |

Types: `f32` = raw 32-bit IEEE-754 float (`FUN_14006bd80`). Total payload size is **192 bits** (`0xc0` bits in `FUN_14007cf70`; 24 bytes).

## Behaviour

Exhaustive instruction and sender scans (`InsGrep` for `0x71d`, `senders-world.tsv`) confirm exactly **two** client send sites across `WildStar64.exe` (high confidence):

1. **Pinned camera streaming/LOD anchor (`FUN_1405cf840`, `0x1405cf840..0x1405cf8de`):**
   - Executed by `FUN_1405cd200` case `0x19` (`0x1405cd6dc..0x1405cd6e9`, queued by S2C [0x0212](0x0212-CinematicMessage0212.md)).
   - Requires `camera = *(*(D + 0x00) + 0x08) != NULL`. Sets `*(uint32_t *)(camera + 0x4a0) = 1`, stores `{position_x, position_y, position_z, 0.0f}` at `camera + 0x490..0x49c`, and sends `0x071D` (`0x1405cf8d5`) with `position = {x, y, z}` and `velocity = {0.0f, 0.0f, 0.0f}`.
   - While `camera + 0x4a0 != 0` (until S2C [0x021A](0x021A-CinematicMessage021A.md) clears `+0x4a0 = 0` or the camera is destroyed), automatic pre-transition reports (`0x071D` / `0x071E` / `0x071F`) in `FUN_1405d3700` are suppressed and `FUN_140459330` uses `camera + 0x490` as the horizontal `(x, z)` unit distance-fade LOD reference point.
2. **Pre-transition subject mode `0` report (`FUN_1405d3700`, `0x1405d37d3..0x1405d383f`):**
   - Executed by `FUN_1405cd200` case `0x0b` (queued by S2C [0x0216](0x0216-CinematicMessage0216.md)) before `FUN_1405d3870` applies the camera transition.
   - When `*(int *)(camera + 0x4a0) == 0`, the staged eye track is **not** an orientation-locked spline (`+0x350 == 2 && +0x368 != 0`), and the staged subject track is mode `0` (`*(int *)(camera + 0x380) == 0`), copies `position` from `camera + 0x390..0x398` and `velocity` from `camera + 0x3a0..0x3a8` and sends `0x071D` (`0x1405d383f`).
   - Subject mode `0` is staged by S2C [0x0214](0x0214-CinematicMessage0214.md) (`is_subject == 1`, evaluated per frame in `FUN_1405d49d0` as `position + elapsed_sec * velocity`), and is also seeded as the initial staged subject track when `FUN_14062cd90` (`0x14062ced5..0x14062cee2`, [0x0218](0x0218-CinematicTransition.md) enter) initializes `camera + 0x380 = 0`, `camera + 0x390..0x398 = gameplay_eye - gameplay_offset`, and `camera + 0x3a0..0x3a8 = {0.0f, 0.0f, 0.0f}`.

## Second-reading verification

- **Confirmed:** C2S-only registration; 192-bit 6x `f32` writer (`FUN_14007cf80` -> `FUN_14006bd80`); and both send sites (`FUN_1405cf840` on `0x0212` kind `0x19` and `FUN_1405d3700` on `0x0216` kind `0x0b`).
- **Corrected / completed:**
  1. Proved in per-frame camera track evaluator `FUN_1405d49d0` that vector `0` (`+0x00..0x08`) is initial world `{position_x, position_y, position_z}` and vector `1` (`+0x0c..0x14`) is linear world `{velocity_x, velocity_y, velocity_z}` in units/s (`pos + elapsed_sec * vel`), and added `size = FUN_14007cf70` plus `FUN_14062cd90`'s initial `+0x380 = 0` seed.
  2. Clarified the `0x0212` staging remark: `0x1403eebaa..0x1403eebeb` stores stack floats out of order (`[RBP + 0x17] = z` then `[RBP + 0x13] = y`) without swapping `y` and `z` in `cmd + 0x08..0x10`, and `FUN_1405cf840`'s `UNPCKLPS` unpack (`0x1405cf854..0x1405cf89d`) preserves standard `{x, y, z}` order throughout.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 192-bit 6x `f32` wire layout, `{position, velocity}` vector semantics, and exhaustive two-sender conditions (`FUN_1405cf840`, `FUN_1405d3700`).
- **Unproven from client binary alone:**
  1. Exact server-side AoI / streaming observer radius updated from `0x071D` (live capture verification pending).

## Evidence

- Registry entry: opcode 1821 (`0x071d`, `0x14006d211..0x14006d243`).
- Capture verification is pending.
