---
opcode: 0x0212
name: CinematicMessage0212
direction: S2C
client_functions:
  read: FUN_140081d10
  dispatcher: 0x1403eebaa
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405cf840, FUN_1405d3700, FUN_140459330, FUN_1403f4900
status: rig-verified
date: 2026-11-18
---

# 0x0212 CinematicMessage0212 (S2C)

Schedules cinematic timeline command kind `0x19` to pin the active scripted camera's world streaming/LOD anchor (`camera + 0x490`, override flag `camera + 0x4a0 = 1`) to `{position_x, position_y, position_z}` and immediately report that anchor to the server via C2S [0x071D](0x071D-CinematicCameraVectorReport.md) with zero velocity.

**Where in the flow:** in world during a cinematic while a scripted camera (`*(*(world + 0x7198)) + 8`, created by [0x0218 CinematicTransition](0x0218-CinematicTransition.md) with `flags & 1`) is active; it lasts as long as the camera. Strictly **S2C** (`FUN_14006c290` at `0x14006e9a3..0x14006e9cf` registers struct size `0x10`, `size = 0`, `write = 0`, `read = FUN_140081d10`; world S2C jump-table slot `0x1403f1a08` dispatches to `0x1403eebaa..0x1403eebeb`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | f32 | `position_x` | Pinned camera interest / LOD world X coordinate (`+0x04`) |
| 2 | 32 | f32 | `position_y` | Pinned camera interest / LOD world Y coordinate (`+0x08`) |
| 3 | 32 | f32 | `position_z` | Pinned camera interest / LOD world Z coordinate (`+0x0c`) |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`); `f32` = raw 32-bit IEEE-754 float (`FUN_14006c1c0`). Total payload size is **128 bits** (16 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403eebaa..0x1403eebeb` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 0x19` (`25`), `cmd.offset_ms = timeline_offset_ms`, `cmd.f32_08 = position_x`, `cmd.f32_0c = position_y`, `cmd.f32_10 = position_z`, `cmd.f32_14 = 0.0f` and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)` (high confidence). Note: the compiler's SSE `UNPCKLPS`/`SHUFPS` sequence writes stack offsets `+0x17` (`z`) before `+0x13` (`y`), preserving standard `{x, y, z}` order in `cmd + 0x08..0x10`.

### 2. Command Execution (`FUN_1405cd200` Case `0x19` -> `FUN_1405cf840`)

When `timeline_offset_ms` is reached, `FUN_1405cd200` (`0x1405cd6dc..0x1405cd6e9`) calls `FUN_1405cf840(D, &cmd.f32_08)` (`0x1405cf840..0x1405cf8de`, high confidence):
1. Loads the active scripted camera `camera = *(*(uint64_t **)D + 1)` (`*( *(D + 0x00) + 0x08 )`, i.e. `world + 0x71a8`). If `camera == NULL`, does nothing (`0x0212` is ignored if executed before `0x0218` creates a camera).
2. Sets `*(uint32_t *)(camera + 0x4a0) = 1` (anchor override active).
3. Stores `{position_x, position_y, position_z, 0.0f}` into `camera + 0x490..0x49c`.
4. Immediately sends C2S [0x071D](0x071D-CinematicCameraVectorReport.md) (`FUN_1403f4900(world, 0x071d, &pkt)`) with `{position_x, position_y, position_z, 0.0f, 0.0f, 0.0f}` (position = `{x, y, z}`, velocity = `{0, 0, 0}`).

### 3. Client Effects of `camera + 0x4a0` and `camera + 0x490`

Exhaustive cross-references on `camera + 0x4a0` and `+0x490` establish two downstream effects until the camera is destroyed (high confidence; a new one starts with `+0x4a0 = 0`, `0x14062ce3d`; case `0x0d`, 0x021A, does not touch it):
1. **Suppresses automatic C2S camera-subject telemetry on transitions (`FUN_1405d3700`, `0x1405d3715`):** On every subsequent [0x0216](0x0216-CinematicMessage0216.md) camera transition, `FUN_1405d3700` checks `*(int *)(camera + 0x4a0) == 0` before emitting `0x071D`, `0x071E`, or `0x071F`. While `+0x4a0 != 0`, per-cut subject/spline/unit telemetry packets are suppressed so the server's interest position stays pinned to `0x0212`'s `{x, y, z}`.
2. **Overrides unit distance-fade LOD reference point (`FUN_140459330`):** When computing horizontal `(x, z)` distance fade for world units while a scripted camera is active, `FUN_140459330` measures distance from `camera + 0x490` (`x`, `z`) instead of the rendered camera eye `camera + 0x20` whenever `*(int *)(camera + 0x4a0) != 0`. (Rendered camera eye/look transforms in `FUN_1405d49d0` / `FUN_1405d5190` are unaffected.)

## Second-reading verification

- **Confirmed:** S2C-only registration; 128-bit `{u32, f32, f32, f32}` layout (`FUN_140081d10`); command kind `0x19` -> `FUN_1405cf840`; `camera + 0x4a0 = 1` and `camera + 0x490` write; immediate C2S `0x071D` send with zero second vector; suppression of `0x0216` pre-transition `0x071D`/`0x071E`/`0x071F` reports while `+0x4a0 != 0`.
- **Corrected / completed:**
  1. Corrected the component-order note: `0x1403eebaa..0x1403eebeb` does **not** swap `y` and `z` in `cmd` (it writes `[RBP + 0x17] = z` then `[RBP + 0x13] = y`, keeping `{x, y, z}` in order at `cmd + 0x08..0x10`, `camera + 0x490..0x498`, and C2S `0x071D`).
  2. Identified the client-side reader of `camera + 0x490` in `FUN_140459330` (unit horizontal distance-fade LOD anchor) alongside the server interest-position update via C2S `0x071D`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 128-bit `{u32 timeline_offset_ms, f32 position_x, f32 position_y, f32 position_z}` layout without component swapping, `FUN_1405cf840` execution, C2S `0x071D` emission, transition-telemetry suppression in `FUN_1405d3700`, and unit distance-fade LOD anchor in `FUN_140459330`.
- **Unproven from client binary alone:**
  1. Exact server-side AoI / observer-grid radius tied to the `0x071D` coordinates reported by `0x0212` (capture verification pending).

## Evidence

- Registry entry: opcode 530 (`0x0212`, `0x14006e9a3..0x14006e9cf`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
