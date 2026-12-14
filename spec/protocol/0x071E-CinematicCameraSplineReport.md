---
opcode: 0x071E
name: CinematicCameraSplineReport
direction: C2S
client_functions:
  size: FUN_14007d0b0
  write: FUN_14007d0c0
  send: FUN_1405d3700
  uses: FUN_140336470, FUN_14006bd80, FUN_1403f4900, FUN_1405d3580, FUN_1405d3640, FUN_140633cb0, FUN_1407a2f70
status: derived
date: 2026-11-18
---

# 0x071E CinematicCameraSplineReport (C2S)

Reports a staged `Spline2.tbl` camera track (`spline2_id`, `spline_sample_mode`, and world-space `effective_speed`) from the client's scripted camera (`*(world + 0x71a8)`) to the server immediately before S2C [0x0216](0x0216-CinematicMessage0216.md) commits a camera transition.

**Where in the flow:** in world during a cinematic, sent on world channel selector `3` (`FUN_1403f4900`) when [0x0216](0x0216-CinematicMessage0216.md) executes after [0x0215](0x0215-CinematicCameraSpline.md) staged a spline track and no [0x0212](0x0212-CinematicMessage0212.md) override anchor is active. Strictly **C2S** (`FUN_14006c290` at `0x14006d27f..0x14006d2b1` registers struct size `0x0c`, `size = FUN_14007d0b0`, `write = FUN_14007d0c0`, `read = 0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `spline2_id` | `Spline2.tbl` row ID staged by [0x0215](0x0215-CinematicCameraSpline.md) (`+0x00`: `camera + 0x360` or `camera + 0x390`) |
| 1 | 32 | u32 | `spline_sample_mode` | `Spline2` traversal / wrap mode `0..10` (`+0x04`, evaluated in `FUN_1407a3400` / `FUN_1407a37c0`; staged at `camera + 0x364` or `camera + 0x394`) |
| 2 | 32 | f32 | `effective_speed` | World traversal speed `(arc_length / total_duration_sec) * speed_scale` in units/s (`+0x08`: `camera + 0x36c` or `camera + 0x39c`, computed via `FUN_1407a2f70` at `spline->vtable[0x78]`; `0.0f` if `FUN_140633cb0` missed) |

Types: `u32` = 32-bit unsigned integer (inline bit-packer / `FUN_140336470(..., 0x20)`); `f32` = raw 32-bit IEEE-754 float (`FUN_14006bd80`). Total payload size is **96 bits** (`0x60` bits in `FUN_14007d0b0`; 12 bytes).

## Behaviour

Exhaustive instruction scan (`InsGrep` for `0x71e`) confirms `FUN_1405d3700` (`0x1405d372e..0x1405d37bd` -> `0x1405d383f`) is the **sole** client sender across `WildStar64.exe` (high confidence):

1. Guarded by `*(int *)(camera + 0x4a0) == 0` (`0x1405d3715`: [0x0212](0x0212-CinematicMessage0212.md) pin inactive).
2. **Eye-spline precedence (`0x1405d372e..0x1405d3771`):** If the staged eye track is on a spline (`*(int *)(camera + 0x350) == 2`, staged by `FUN_1405d3580`) **and** `use_spline_orientation != 0` (`*(int *)(camera + 0x368) != 0`, meaning eye node quaternions drive camera look direction and ignore the subject track in `FUN_1405d49d0`), sends `0x071E` with `{*(u32 *)(camera + 0x360), *(u32 *)(camera + 0x364), *(f32 *)(camera + 0x36c)}`.
3. **Subject-spline fallback (`0x1405d3776..0x1405d37bd`):** Otherwise, if the staged subject track is on a spline (`*(int *)(camera + 0x380) == 2`, staged by `FUN_1405d3640`), sends `0x071E` with `{*(u32 *)(camera + 0x390), *(u32 *)(camera + 0x394), *(f32 *)(camera + 0x39c)}`.
4. The packet carries no eye-vs-subject discriminator bit and omits the second cached float `(1.0f / total_duration_sec) * speed_scale` (`camera + 0x370` / `+0x3a0`, `FUN_1407a2ed0` at `spline->vtable[0x70]`).

## Second-reading verification

- **Confirmed:** C2S-only registration; 96-bit `{u32, u32, f32}` layout (`FUN_14007d0c0`); `camera + 0x4a0 == 0` guard; and eye-vs-subject selection precedence in `FUN_1405d3700`.
- **Corrected / completed:**
  1. Added `size = FUN_14007d0b0` (`0x60` bits) and resolved all three field meanings by tracing `FUN_140633cb0` / `FUN_140633380` / `FUN_1407a2bb0` (vtable `0x140b784d0`): `spline2_id` (`Spline2.tbl` row ID), `spline_sample_mode` (`0..10` in `FUN_1407a3400`), and `effective_speed` (`FUN_1407a2f70` `(arc_length / total_duration_sec) * speed_scale` in world units/s).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 96-bit wire layout, exact `Spline2` meanings of all three fields, and sole-sender precedence in `FUN_1405d3700`.
- **Unproven from client binary alone:**
  1. Exact server-side observer spline simulation driven by `0x071E` (live capture verification pending).

## Evidence

- Registry entry: opcode 1822 (`0x071e`, `0x14006d27f..0x14006d2b1`).
- Capture verification is pending.
