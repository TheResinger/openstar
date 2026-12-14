---
opcode: 0x0221
name: CinematicMessage0221
direction: S2C
client_functions:
  read: FUN_140081df0
  dispatcher: 0x1403eeb42
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_14062d0f0
status: derived
date: 2026-11-18
---

# 0x0221 CinematicMessage0221 (S2C)

Schedules cinematic timeline command kind `0x17` to set the gameplay camera's yaw and pitch angles (`FUN_14062d0f0`) at `timeline_offset_ms`, so when a scripted cinematic camera exits or blends back to the player camera it faces the server-authored direction.

**Where in the flow:** in world during cinematic setup or active playback—the timeline-scheduled counterpart to immediate S2C `0x0091` (world gameplay camera orientation) and immediate relocation-end [0x022C](0x022C-CinematicMessage022C.md). Strictly **S2C** (`FUN_14006c290` at `0x14006eaf7..0x14006eb26` registers struct size `0x0c`, `size = 0`, `write = 0`, `read = FUN_140081df0`; world S2C jump-table slot `0x1403f1a44` dispatches to `0x1403eeb42..0x1403eeb62`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | f32 | `yaw_rad` | Gameplay camera yaw in radians (`+0x04`); wrapped into `[-π, π)` and stored at `M[0] + 0x34` |
| 2 | 32 | f32 | `pitch_rad` | Gameplay camera pitch in radians (`+0x08`); clamped to `[-π/2, +π/2]` and stored at `M[0] + 0x38` |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`), `f32` = IEEE-754 single-precision float (`FUN_14006c200`). Total payload size is **96 bits** (12 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403eeb42..0x1403eeb62` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 0x17` (`23`), `cmd.offset_ms = timeline_offset_ms`, `cmd.f32_08 = yaw_rad`, `cmd.f32_0c = pitch_rad`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. Gameplay Camera Orientation Update (`FUN_1405cd200` Case `0x17` -> `FUN_14062d0f0`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd69b..0x1405cd6b7`) calls `FUN_14062d0f0(*D, yaw_rad, pitch_rad)` on the world camera manager `M = *D` (`world + 0x71a0`, where `M[0]` is the gameplay camera and `M[1]` is the active scripted camera; high confidence):
1. **Yaw normalization:** Wraps `yaw_rad` into `[-π, π)` using `0x140b79fac` (`π = 3.1415927f`), `0x140b79dd4` (`1 / (2π) = 0.15915494f`), and `0x140b7a018` (`2π = 6.2831855f`), storing the wrapped angle at `*(float *)(M[0] + 0x34)`.
2. **Pitch clamping:** Clamps `pitch_rad` to `[-π/2, +π/2]` (`0x140b7a24c = -1.5707964f`, `0x140b79f24 = +1.5707964f`), storing the clamped angle at `*(float *)(M[0] + 0x38)`.
3. **Smoothing reset & return-blend refresh:** Zeroes `*(uint32_t *)(M[0] + 0x220) = 0`. If a scripted camera `M[1]` is currently blending back toward the gameplay camera (`M[1] != NULL && *(int *)(M[1] + 0x2b0) != 0`), recomputes `M[0]`'s eye/target transform (`FUN_140548ee0`, `FUN_140547100`) and updates `M[1] + 0x3c0..0x3f8` so the smooth camera-exit blend lands on the newly assigned `(yaw_rad, pitch_rad)`.

## Second-reading verification

- **Confirmed:** S2C-only registration; 96-bit `{u32, f32, f32}` wire layout (`FUN_140081df0`); command kind `0x17` queueing; `FUN_14062d0f0` call shared with immediate `0x0091` (`0x1403eeb67`) and [0x022C](0x022C-CinematicMessage022C.md) (`FUN_1405ce360`).
- **Corrected / completed:**
  1. Verified exact `.rdata` radian constants in `FUN_14062d0f0` (`π`, `1/(2π)`, `2π`, `±π/2`), proving `yaw_rad` (`M[0] + 0x34`) and `pitch_rad` (`M[0] + 0x38`) are in **radians** (wrapped to `[-π, π)` and clamped to `[-π/2, +π/2]`).
  2. Documented the active return-blend target update (`M[1] + 0x3c0..0x3f8` when `*(M[1] + 0x2b0) != 0`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 96-bit wire layout, radian units, `yaw_rad` wrap and `pitch_rad` clamp bounds, and `M[0]` / `M[1]` camera-return behaviour.
- **Unproven from client binary alone:**
  1. World-axis sign convention (`0` rad yaw heading and positive pitch up vs down; shared with `0x0091`, capture verification pending).

## Evidence

- Registry entry: opcode 545 (`0x0221`, `0x14006eaf7..0x14006eb26`).
- Capture verification is pending.
