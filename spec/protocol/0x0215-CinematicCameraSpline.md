---
opcode: 0x0215
name: CinematicCameraSpline
direction: S2C
client_functions:
  read: FUN_140081790
  dispatcher: 0x1403ee9a4
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405d3580, FUN_1405d3640, FUN_140633cb0, FUN_140633380, FUN_1407a2bb0, FUN_1407a2ed0, FUN_1407a2f70, FUN_1407a37c0, FUN_1407a3400, FUN_1407a4ce0, FUN_1405d49d0, FUN_1405d3700
status: rig-verified
date: 2026-11-18
---

# 0x0215 CinematicCameraSpline (S2C)

Schedules cinematic timeline command kind `7` (`is_subject == 0`, camera eye track) or `10` (`is_subject == 1`, camera subject/look-at track) to stage track mode `2` (`Spline2.tbl` / `Spline2Node.tbl` spline path evaluation, committed on the next [0x0216](0x0216-CinematicMessage0216.md) transition).

**Where in the flow:** in world during a cinematic, sent after [0x0218 CinematicTransition](0x0218-CinematicTransition.md) (`flags & 1` camera create) and before [0x0216](0x0216-CinematicMessage0216.md) activates the staged camera tracks. Strictly **S2C** (`FUN_14006c290` at `0x14006e6c4..0x14006e6f0` registers struct size `0x18`, `size = 0`, `write = 0`, `read = FUN_140081790`; world S2C jump-table slot `0x1403f1a14` dispatches to `0x1403ee9a4..0x1403ee9d9`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `spline2_id` | `Spline2.tbl` ID (`+0x04`), looked up in the client world `Spline2` store (`FUN_140633cb0`) |
| 2 | 32 | u32 | `spline_sample_mode` | `Spline2` traversal / wrap mode (`+0x08`, `0..10` in `FUN_1407a3400` / `FUN_1407a37c0`, e.g. `0` forward clamp, `1` forward ping-pong, `2` forward loop, `3` reverse clamp) |
| 3 | 32 | f32 | `speed_scale` | Speed multiplier (`+0x0c`, e.g. `1.0`) applied to the spline's reciprocal duration (`vtable + 0x70`) and base traversal speed (`vtable + 0x78`) |
| 4 | 1 | bits | `is_subject` | Track selector (`+0x10`): `0` = camera eye track (`kind = 7`, `FUN_1405d3580`), `1` = camera look-at subject track (`kind = 10`, `FUN_1405d3640`) |
| 5 | 1 | bits | `use_spline_orientation` | Eye-track orientation override (`+0x14`, read only when `is_subject == 0`): `1` = drive camera rotation from spline node quaternions and report the eye spline in C2S `0x071E`; `0` = aim eye toward active subject track |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`); `f32` = raw 32-bit IEEE-754 float (`FUN_14006c1c0`); `bits` = unsigned 1-bit flag (`FUN_14006c090(..., 1)`). Total payload size is **130 bits**.

## Behaviour

### 1. Timeline Queueing and Staging (`FUN_1405d3580`, `FUN_1405d3640`)

1. `0x1403ee9a4..0x1403ee9d9` sets `cmd.kind = (msg.is_subject != 0) ? 10 : 7`, `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = spline2_id`, `cmd.u32_0c = spline_sample_mode`, `cmd.f32_10 = speed_scale`, `cmd.u32_14 = use_spline_orientation`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)` (high confidence).
2. When `timeline_offset_ms` is reached in `FUN_1405cd200`, both cases require `camera != NULL && *(int *)(camera + 0x2b0) == 0` (high confidence):
   - **Case `7` (`is_subject == 0` -> `FUN_1405d3580`):** Sets `camera + 0x350 = 2`, `+0x360 = spline2_id`, `+0x364 = spline_sample_mode`, `+0x368 = use_spline_orientation`. Looks up `spline = FUN_140633cb0(world, spline2_id)` (constructed from `Spline2.tbl` + `Spline2Node.tbl` by `FUN_140633380` -> `FUN_1407a2bb0`, vtable `0x140b784d0`). If found:
     - `*(float *)(camera + 0x36c) = FUN_1407a2f70(spline) * speed_scale` (`vtable + 0x78`: `(arc_length / total_duration_sec) * speed_scale`, effective world speed reported in C2S [0x071E](0x071E-CinematicCameraSplineReport.md)).
     - `*(float *)(camera + 0x370) = FUN_1407a2ed0(spline, -1.0f) * speed_scale` (`vtable + 0x70`: `(1.0f / total_duration_sec) * speed_scale`, progress rate per second).
     If `spline == NULL`, zeroes `+0x36c` and `+0x370`.
   - **Case `10` (`is_subject != 0` -> `FUN_1405d3640`):** Sets `camera + 0x380 = 2`, `+0x390 = spline2_id`, `+0x394 = spline_sample_mode` (`use_spline_orientation` is ignored), and writes `+0x39c` and `+0x3a0` with the same `vtable + 0x78` and `vtable + 0x70` products (`0.0f` on miss).

### 2. `Spline2` Evaluation and `0x071E` Telemetry (`FUN_1405d49d0`, `FUN_1407a37c0`, `FUN_1407a3400`, `FUN_1405d3700`)

1. **Per-frame sampling (`FUN_1405d49d0` -> `FUN_1407a37c0`):** Once [0x0216](0x0216-CinematicMessage0216.md) activates the staged tracks (`camera + 0x2d0 = start_ms`), `FUN_1405d49d0` computes `t = (float)(uint32_t)(DAT_140c636a8 - track_start_ms) * 0.001f * progress_rate` (`+0x370` or `+0x3a0`) and calls `FUN_1407a37c0` (`vtable + 0x90`, with `FUN_1407a3400` handling `spline_sample_mode`):

   | `spline_sample_mode` | Progress curve in `FUN_1407a3400` | Node quaternion orientation sign in `FUN_1407a37c0` |
   |---:|---|---|
   | `0` | Forward once, clamped to `[0, 1]` | `+1` (forward) |
   | `1` | Forward ping-pong (`fmod` `2.0`, reflects `(1, 2]`) | `+1` outbound, `-1` (`180°` Y-flip) return |
   | `2` | Forward loop (`fmod` `1.0`) | `+1` (forward) |
   | `3` | Reverse once (`1 - t`, clamped to `[0, 1]`) | `-1` (reversed) |
   | `4` | Reverse ping-pong (`1 - t`, `fmod` `2.0`) | `-1` outbound, `+1` return |
   | `5` | Reverse loop (`1 - t`, `fmod` `1.0`) | `-1` (reversed) |
   | `6` | Forward ping-pong (`fmod` `2.0`) | Fixed `+1` (no flip on return leg) |
   | `7` | Reverse ping-pong (`1 - t`, `fmod` `2.0`) | Fixed `-1` (no flip on return leg) |
   | `8` | Loop/ping-pong with endpoint node dwell adjustments | Follows travel direction (`+1` / `-1`) |
   | `9` | Forward once, clamped to `[0, 1]` | Forced `-1` (reversed) |
   | `10` | Reverse once (`1 - t`, clamped to `[0, 1]`) | Forced `+1` (forward) |

2. **Eye FOV and orientation (`FUN_1405d49d0` lines 206–294):** Eye mode `2` always updates `camera + 0x10` from the spline's interpolated per-node FOV (`param_10`, falling back to player FOV CVar if `0.0f`). When `use_spline_orientation != 0` (`track[6] != 0`), it converts the interpolated spline node quaternion (`param_6`) into camera forward/up vectors and overwrites `*subject_out = eye + forward` (ignoring the subject track); when `0`, it aims from `eye` toward `*subject_out` with world up.
3. **Pre-transition C2S `0x071E` report (`FUN_1405d3700`):** On [0x0216](0x0216-CinematicMessage0216.md), if `camera + 0x4a0 == 0`:
   - When `*(int *)(camera + 0x350) == 2 && *(int *)(camera + 0x368) != 0` (eye spline with `use_spline_orientation == 1`), `FUN_1405d3700` reports the **eye** spline `{spline2_id, spline_sample_mode, effective_speed}` (`+0x360, +0x364, +0x36c`) in C2S [0x071E](0x071E-CinematicCameraSplineReport.md) instead of the subject track.
   - Otherwise, if `*(int *)(camera + 0x380) == 2` (subject spline), it reports `{+0x390, +0x394, +0x39c}` in C2S `0x071E`.

## Second-reading verification

- **Confirmed:** S2C-only registration; 130-bit `{u32, u32, u32, f32, 1-bit, 1-bit}` wire layout (`FUN_140081790`); command kinds `7` (`FUN_1405d3580`) and `10` (`FUN_1405d3640`); `Spline2` lookup `FUN_140633cb0`; `vtable + 0x78` / `+0x70` `* speed_scale` products; and C2S `0x071E` eye-vs-subject precedence in `FUN_1405d3700`.
- **Corrected / completed:**
  1. Verified `Spline2` construction (`FUN_140633380` -> `FUN_1407a2bb0`, vtable `0x140b784d0`) and decompiled `FUN_1407a2ed0` (`+0x70`), `FUN_1407a2f70` (`+0x78`), `FUN_1407a4ce0`, `FUN_1407a37c0` (`+0x90`), and `FUN_1407a3400`, establishing the exact meaning of `+0x36c` (`(arc_length / duration) * speed_scale`), `+0x370` (`(1 / duration) * speed_scale`), and all 11 `spline_sample_mode` values (`0..10`).
  2. Verified per-frame spline node quaternion and FOV application in `FUN_1405d49d0`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 130-bit wire layout, `Spline2.tbl` lookup, `speed_scale` products, all 11 `spline_sample_mode` values (`0..10`), `use_spline_orientation` quaternion override, and C2S `0x071E` emission rules.
- **Unproven from client binary alone:**
  1. Which `spline_sample_mode` values beyond `0` (forward clamp) retail cinematic scripts emit most frequently (capture verification pending).

## Evidence

- Registry entry: opcode 533 (`0x0215`, `0x14006e6c4..0x14006e6f0`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
