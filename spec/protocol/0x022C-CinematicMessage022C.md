---
opcode: 0x022C
name: CinematicMessage022C
direction: S2C
client_functions:
  read: FUN_140081e50
  dispatcher: 0x1403eecad
  handler: FUN_1405ce360
  uses: FUN_14062d0f0, FUN_140200220, FUN_1405ce4d0, FUN_14053b9c0, FUN_1405d3380
status: derived
date: 2026-11-18
---

# 0x022C CinematicMessage022C (S2C)

Immediate relocation-complete packet that optionally sets the gameplay camera's yaw and pitch (`FUN_14062d0f0`) and lifts the screen cover started by [0x022D](0x022D-CinematicMessage022D.md)—either arming a `GameFormula` `561` (`1000` ms) fade-in delay (`D + 0x1e0` -> `FUN_1405ce4d0`) or clearing `D + 0x48` and releasing any deferred [0x021F](0x021F-CinematicMessage021F.md) camera midpoint hold (`D + 0x4c`).

**Where in the flow:** in world, sent by the server after receiving C2S [0x0721](0x0721-CinematicTransitionReady.md) and finishing any mid-cinematic or post-cinematic player teleport/state transition initiated behind [0x022D](0x022D-CinematicMessage022D.md). Strictly **S2C** (`FUN_14006c290` at `0x14006eb8d..0x14006ebb9` registers struct size `0x0c`, `size = 0`, `write = 0`, `read = FUN_140081e50`; world S2C jump-table slot `0x1403f1a70` dispatches to `0x1403eecad..0x1403eecbe` -> `FUN_1405ce360`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | u32 | `apply_angles` | When `1` (`+0x00`), updates gameplay camera orientation to `(yaw_rad, pitch_rad)` via `FUN_14062d0f0`; when `0`, `yaw_rad` and `pitch_rad` are ignored |
| 1 | 32 | f32 | `yaw_rad` | Gameplay camera yaw in radians (`+0x04`; wrapped to `[-π, π)` when `apply_angles == 1`) |
| 2 | 32 | f32 | `pitch_rad` | Gameplay camera pitch in radians (`+0x08`; clamped to `[-π/2, +π/2]` when `apply_angles == 1`) |

Types: `u32` = 1-bit unsigned integer (`FUN_14006c090(..., 1)`), `f32` = IEEE-754 single-precision float (`FUN_14006c200`). Total payload size is **65 bits** (8 bytes + 1 bit).

## Behaviour

### 1. Optional Gameplay Camera Orientation (`FUN_1405ce360` -> `FUN_14062d0f0`)

`FUN_1405ce360(D, msg)` executes immediately on arrival (not timeline-queued; high confidence):
- If `apply_angles != 0`, calls `FUN_14062d0f0(*D, yaw_rad, pitch_rad)`—the same gameplay-camera yaw/pitch setter used by [0x0221](0x0221-CinematicMessage0221.md) and `0x0091`.

### 2. Ending the Relocation Cover (`D + 0x48 == 0` vs `D + 0x48 != 0`)

Next, `FUN_1405ce360` branches on how [0x022D](0x022D-CinematicMessage022D.md) established cover (high confidence):

1. **Standalone black cover (`*(int *)(D + 0x48) == 0`):**
   - Queries `GameFormula.tbl` row `561` (`0x231`, `FUN_140200220(0x231)`), reading `dataint0` (`row + 0x04` = **`1000` ms** in client `GameFormula.tbl`, fallback `1000` ms from constructor `D + 0x228`), and caches it at `*(int *)(D + 0x228)`.
   - Arms timer `D + 0x1e0` for `max(duration_ms, 1)` (`1000`) ms with callback `FUN_1405ce4d0`.
   - When `D + 0x1e0` fires (`1000` ms later, giving post-teleport terrain/units a moment to settle), `FUN_1405ce4d0` calls `FUN_14053b9c0(*(world + 0x73c8), *(int *)(D + 0x228))` to fade the black screen cover out over `1000` ms (note: if [0x0210](0x0210-CinematicTimelineReady.md) starts a new timeline first, `FUN_1405cca00` cancels `D + 0x1e0` and fades in immediately).
2. **Piggybacked camera-midpoint cover (`*(int *)(D + 0x48) != 0`):**
   - Clears `*(uint32_t *)(D + 0x48) = 0`.
   - If [0x021F](0x021F-CinematicMessage021F.md) arrived while `D + 0x48 != 0` (`*(int *)(D + 0x4c) != 0`), checks `camera = *(world + 0x71a8)`: if `camera != NULL && *(int *)(camera + 0x2b4) != 0`, calls `FUN_1405d3380(camera)` to release the camera midpoint hold and fade back in, then clears `*(uint32_t *)(D + 0x4c) = 0`.

## Second-reading verification

- **Confirmed:** S2C-only registration; 65-bit `{1, f32, f32}` wire layout (`FUN_140081e50`); immediate `FUN_1405ce360` execution; conditional `FUN_14062d0f0` call; `D + 0x48 == 0` `GameFormula` `0x231` timer `D + 0x1e0` -> `FUN_1405ce4d0` -> `FUN_14053b9c0` vs `D + 0x48 != 0` deferred `0x021F` release (`FUN_1405d3380`).
- **Corrected / completed:**
  1. Verified `GameFormula.tbl` row `561` (`0x231`) directly in client assets (`dataint0 = 1000` ms), confirming both the settle delay (`D + 0x1e0`) and fade-in duration (`FUN_14053b9c0`) are `1000` ms.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `GameFormula.tbl`):** 65-bit wire layout, conditional radian yaw/pitch application, `GameFormula` `561` (`1000` ms) settle + fade-in timing, and `0x022D` / `0x0721` / `0x021F` handshake.
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 556 (`0x022c`, `0x14006eb8d..0x14006ebb9`).
- Capture verification is pending.
