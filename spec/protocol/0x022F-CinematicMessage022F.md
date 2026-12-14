---
opcode: 0x022F
name: CinematicMessage022F
direction: S2C
client_functions:
  read: FUN_140081bd0
  dispatcher: 0x1403eeac2
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405cf290, FUN_14079a990, FUN_14079aa30, FUN_14057a830
status: derived
date: 2026-11-18
---

# 0x022F CinematicMessage022F (S2C)

Schedules cinematic timeline command kind `0x15` to start moving a world or cinematic actor unit along a `Spline2.tbl` path by dispatching a 5-command `EntityCommand` batch (`SetPositionSpline`, `SetRotationSpline` or `SetRotationDefaults`, `SetVelocityDefaults`, `SetMoveDefaults`, `SetStateDefault`).

**Where in the flow:** in world during cinematic setup or active playback (for example, moving a [0x0228](0x0228-CinematicActor.md) actor or vehicle along a scripted `Spline2` path). Strictly **S2C** (`FUN_14006c290` at `0x14006e8df..0x14006e90b` registers struct size `0x1c`, `size = 0`, `write = 0`, `read = FUN_140081bd0`; world S2C jump-table slot `0x1403f1a7c` dispatches to `0x1403eeac2..0x1403eeaf6`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `unit_id` | Target world or cinematic actor unit ID (`+0x04`) |
| 2 | 32 | u32 | `spline2_id` | `Spline2.tbl` row ID (`+0x08`) |
| 3 | 32 | f32 | `speed` | Spline traversal speed (`+0x0c`; quantized through IEEE-754 binary16): `-1.0f` (`0xBC00` half) uses authored `Spline2Node.frameTime` timing; `> 0.0f` overrides speed in world-units/s |
| 4 | 32 | u32 | `spline_mode` | `Spline2` playback mode (`+0x10`; low 4 bits `mode & 0x0f`: `0, 3, 9, 10` one-shot, other modes loop/ping-pong) |
| 5 | 1 | u32 | `align_to_spline_tangent` | `1` (`+0x14`) = emit `EntityCommand` `16 SetRotationSpline` (orient along spline); `0` = emit `EntityCommand` `21 SetRotationDefaults {1}` |
| 6 | 1 | u32 | `state_default_flag` | Passed to `EntityCommand` `26 SetStateDefault {state_default_flag}` (`+0x18`) |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`), `f32` = IEEE-754 single-precision float (`FUN_14006c200`). Total payload size is **162 bits** (20 bytes + 2 bits).

## Behaviour

### 1. Timeline Queueing (`0x1403eeac2..0x1403eeaf6` -> `FUN_1405ccf20`)

The world handler swaps `speed` (`msg + 0x0c`) and `spline_mode` (`msg + 0x10`) in the internal command struct: `cmd.kind = 0x15` (`21`), `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = unit_id`, `cmd.u32_0c = spline2_id`, `cmd.u32_10 = spline_mode`, `cmd.f32_14 = speed`, `cmd.u32_18 = align_to_spline_tangent`, `cmd.u32_1c = state_default_flag`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. Five-Command `EntityCommand` Batch (`FUN_1405cd200` Case `0x15` -> `FUN_1405cf290`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd66c..0x1405cd67a`) calls `FUN_1405cf290(D, &cmd)`, which resolves `unit = FUN_1403d90d0(DAT_140c65898, unit_id)` and, if non-null, round-trips `speed` through IEEE-754 half-precision (`FUN_14079a990` `f32 -> f16` then `FUN_14079aa30` `f16 -> f32`, matching wire `EntityCommand` `CommandPosition5` precision in [_STRUCTS.md](_STRUCTS.md)) before allocating and dispatching a 5-entry `EntityCommand` batch (`0x240` bytes, `0x48` bytes/entry) via `FUN_14057a830` (high confidence):

1. **`5` (`SetPositionSpline` / `CommandPosition5`):** `{spline_id = spline2_id, t = 0.0f, speed = roundtrip_f16(speed), mode = spline_mode, yaw_offset = 0.0f, offset = {0, 0, 0}, blend_time = 0}` (`scale = 1.0f`).
2. **Rotation command (selected by `align_to_spline_tangent`):**
   - When `align_to_spline_tangent == 1`: **`16` (`SetRotationSpline` / `CommandRotation16`)** `{spline_id = spline2_id, t = 0.0f, speed = roundtrip_f16(speed), mode = spline_mode, blend_time = 0}`.
   - When `align_to_spline_tangent == 0`: **`21` (`SetRotationDefaults`)** `{flag = 1}`.
3. **`10` (`SetVelocityDefaults`):** `{flag = 0}`.
4. **`13` (`SetMoveDefaults`):** `{flag = 0}`.
5. **`26` (`SetStateDefault`):** `{flag = state_default_flag}`.

## Second-reading verification

- **Confirmed:** S2C-only registration; 162-bit `{32, 32, 32, f32, 32, 1, 1}` wire layout (`FUN_140081bd0`); command kind `0x15` queueing; `f32 -> f16 -> f32` speed round-trip (`FUN_14079a990` / `FUN_14079aa30`); 5-command `EntityCommand` batch (`5`, `16`/`21`, `10`, `13`, `26`) dispatched via `FUN_14057a830`.
- **Corrected / completed:**
  1. Cross-referenced `CommandPosition5` and `CommandRotation16` in [_STRUCTS.md](_STRUCTS.md) to document exact `speed` (`-1.0f` authored frameTime vs `> 0.0f` world-units/s) and `spline_mode` (`mode & 0x0f` one-shot vs looping) semantics.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and [_STRUCTS.md](_STRUCTS.md)):** 162-bit wire layout, `f16` speed quantization, and all five `EntityCommand` records dispatched by `FUN_1405cf290`.
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 559 (`0x022f`, `0x14006e8df..0x14006e90b`).
- Capture verification is pending.
