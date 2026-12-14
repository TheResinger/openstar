---
opcode: 0x0214
name: CinematicMessage0214
direction: S2C
client_functions:
  read: FUN_1400816d0
  dispatcher: 0x1403ee96a
  uses: FUN_1405cdd70, FUN_1405ccf20, FUN_1405cd200, FUN_1405d49d0, FUN_1405d3700, FUN_1405d3870
status: derived
date: 2026-11-18
---

# 0x0214 CinematicMessage0214 (S2C)

Schedules cinematic timeline command kind `5` (`is_subject == 0`, camera eye track) or `8` (`is_subject == 1`, camera subject/look-at track) to stage track mode `0` (linear world motion `position + elapsed_sec * velocity`, committed on the next [0x0216](0x0216-CinematicMessage0216.md) transition).

**Where in the flow:** in world during a cinematic, sent after [0x0218 CinematicTransition](0x0218-CinematicTransition.md) (`flags & 1` camera create) and before [0x0216](0x0216-CinematicMessage0216.md) activates the staged camera tracks. Strictly **S2C** (`FUN_14006c290` at `0x14006e662..0x14006e68e` registers struct size `0x20`, `size = 0`, `write = 0`, `read = FUN_1400816d0`; world S2C jump-table slot `0x1403f1a10` dispatches to `0x1403ee96a` -> `FUN_1405cdd70`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | f32 | `position_x` | Initial track world X position (`+0x04`) at transition start |
| 2 | 32 | f32 | `position_y` | Initial track world Y position (`+0x08`) at transition start |
| 3 | 32 | f32 | `position_z` | Initial track world Z position (`+0x0c`) at transition start |
| 4 | 32 | f32 | `velocity_x` | Track world X velocity in world units/second (`+0x10`; `0.0` for a static point) |
| 5 | 32 | f32 | `velocity_y` | Track world Y velocity in world units/second (`+0x14`; `0.0` for a static point) |
| 6 | 32 | f32 | `velocity_z` | Track world Z velocity in world units/second (`+0x18`; `0.0` for a static point) |
| 7 | 1 | bits | `is_subject` | Track selector (`+0x1c`): `0` = camera eye track (`kind = 5`, `camera + 0x350`), `1` = camera look-at subject track (`kind = 8`, `camera + 0x380`) |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`); `f32` = raw 32-bit IEEE-754 float (`FUN_14006c1c0`); `bits` = unsigned 1-bit flag (`FUN_14006c090(..., 1)`). Total payload size is **225 bits**.

## Behaviour

### 1. Timeline Queueing and Staging (`FUN_1405cdd70`, `FUN_1405cd200` Cases `5` and `8`)

1. `FUN_1405cdd70` (`0x1405cdd70..0x1405cde0c`) sets `cmd.kind = (msg.is_subject != 0) ? 8 : 5`, `cmd.offset_ms = timeline_offset_ms`, `cmd.vec0 = {position_x, position_y, position_z, 0.0f}`, `cmd.vec1 = {velocity_x, velocity_y, velocity_z, 0.0f}`, and queues/executes via `FUN_1405ccf20(*(world + 0x7198), &cmd)` (high confidence; note the compiler's SSE stores write stack offsets `+0x28, +0x30, +0x2c` and `+0x38, +0x40, +0x3c`, preserving `{x, y, z}` order in both vectors).
2. When `timeline_offset_ms` is reached in `FUN_1405cd200` (high confidence):
   - **Case `5` (`is_subject == 0`, `0x1405cd2c4..0x1405cd32c`):** Requires `camera != NULL` (minor asymmetry: case `5` does not check `camera + 0x2b0 == 0`). Writes `*(uint32_t *)(camera + 0x350) = 0`, `camera + 0x360..0x36c = {position_x, position_y, position_z, 0.0f}`, and `camera + 0x370..0x37c = {velocity_x, velocity_y, velocity_z, 0.0f}`.
   - **Case `8` (`is_subject != 0`, `0x1405cd3a5..0x1405cd41a`):** Requires `camera != NULL && *(int *)(camera + 0x2b0) == 0`. Writes `*(uint32_t *)(camera + 0x380) = 0`, `camera + 0x390..0x39c = {position_x, position_y, position_z, 0.0f}`, and `camera + 0x3a0..0x3ac = {velocity_x, velocity_y, velocity_z, 0.0f}`.

### 2. Linear Motion Evaluation and `0x071D` Telemetry (`FUN_1405d49d0`, `FUN_1405d3700`)

1. **Per-frame track evaluation (`FUN_1405d49d0`, eye mode `0` and subject mode `0`):** Once [0x0216](0x0216-CinematicMessage0216.md) activates the staged tracks and stamps `camera->transition_start_ms` (`camera + 0x2d0 = DAT_140c636a8`, or `+0x478` on the outgoing track during a smooth blend), `FUN_1405d49d0` computes:
   ```c
   float elapsed_sec = (float)(uint32_t)(DAT_140c636a8 - track_start_ms) * 0.001f; // _DAT_140b7ab40
   out_pos = position + elapsed_sec * velocity;
   ```
   When eye mode `0` is active, `camera + 0x10` (FOV) is set from the player FOV CVar `DAT_140c4deb0 * 0.017453292f` and camera orientation aims from `eye` toward `subject` with world up `{0, 1, 0}` (high confidence).
2. **Pre-transition C2S report (`FUN_1405d3700`):** When [0x0216](0x0216-CinematicMessage0216.md) runs with `camera + 0x4a0 == 0` (no [0x0212](0x0212-CinematicMessage0212.md) pin) and the eye track is not an orientation-locked spline (`+0x350 == 2 && +0x368 != 0`), if `*(int *)(camera + 0x380) == 0` (subject staged by `0x0214` with `is_subject == 1`, or default zeroed track), `FUN_1405d3700` sends C2S [0x071D](0x071D-CinematicCameraVectorReport.md) containing `{position_x, position_y, position_z, velocity_x, velocity_y, velocity_z}` from `camera + 0x390..0x3ac` (high confidence).

## Second-reading verification

- **Confirmed:** S2C-only registration; 225-bit `{u32, f32 x 6, 1-bit}` layout (`FUN_1400816d0`); `FUN_1405cdd70` split into command kinds `5` (eye `+0x350 = 0`) and `8` (subject `+0x380 = 0`); case `5` vs case `8` `camera + 0x2b0` check asymmetry; C2S `0x071D` pre-transition reporting from `+0x390/+0x3a0`.
- **Corrected / completed:**
  1. Proved in `FUN_1405d49d0` (`position + (now_ms - start_ms) * 0.001f * velocity`) that `vector_0` is initial world position and `vector_1` is world velocity in units/second.
  2. Verified in `FUN_1405cdd70` (`0x1405cdd70..0x1405cde0c`) that neither vector swaps its `y`/`z` components (the SSE stores write stack offsets out of order while keeping `{x, y, z}` sequential).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 225-bit wire layout, `{position, velocity}` semantics in world units and units/second, eye vs subject staging, and C2S `0x071D` reporting on `0x0216`.
- **Unproven from client binary alone:**
  1. Live capture examples showing typical non-zero `velocity` usage vs static `{velocity = 0}` look-at targets (capture verification pending).

## Evidence

- Registry entry: opcode 532 (`0x0214`, `0x14006e662..0x14006e68e`).
- Capture verification is pending.
