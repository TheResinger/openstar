---
opcode: 0x0217
name: CinematicMessage0217
direction: S2C
client_functions:
  read: FUN_14007ea30
  dispatcher: 0x1403ee980
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405d49d0, FUN_1405d3700, FUN_1405d3870, FUN_1403d90d0
status: derived
date: 2026-11-18
---

# 0x0217 CinematicMessage0217 (S2C)

Schedules cinematic timeline command kind `6` (`is_subject == 0`, camera eye track) or `9` (`is_subject == 1`, camera subject/look-at track) to stage track mode `1` (live unit position tracking by `unit_id`, committed on the next [0x0216](0x0216-CinematicMessage0216.md) transition).

**Where in the flow:** in world during a cinematic, sent after [0x0218 CinematicTransition](0x0218-CinematicTransition.md) (`flags & 1` camera create) and before [0x0216](0x0216-CinematicMessage0216.md) activates the staged camera tracks. Strictly **S2C** (`FUN_14006c290` at `0x14006e693..0x14006e6bf` registers struct size `0x0c`, `size = 0`, `write = 0`, `read = FUN_14007ea30`; world S2C jump-table slot `0x1403f1a1c` dispatches to `0x1403ee980..0x1403ee99f`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `unit_id` | Target world or client-local cinematic actor unit ID (`+0x04`), resolved per frame via `FUN_1403d90d0` |
| 2 | 1 | bits | `is_subject` | Track selector (`+0x08`): `0` = camera eye track (`kind = 6`, `camera + 0x350 = 1`), `1` = camera look-at subject track (`kind = 9`, `camera + 0x380 = 1`) |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`); `bits` = unsigned 1-bit flag (`FUN_14006c090(..., 1)`). Total payload size is **65 bits**.

## Behaviour

### 1. Timeline Queueing and Staging (`0x1403ee980..0x1403ee99f`, `FUN_1405cd200` Cases `6` and `9`)

1. `0x1403ee980..0x1403ee99f` sets `cmd.kind = (msg.is_subject != 0) ? 9 : 6`, `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = unit_id`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)` (high confidence).
2. When `timeline_offset_ms` is reached in `FUN_1405cd200`, both cases require `camera != NULL && *(int *)(camera + 0x2b0) == 0` (high confidence):
   - **Case `6` (`is_subject == 0`, `0x1405cd32d..0x1405cd36c`):** Sets `*(uint32_t *)(camera + 0x350) = 1` and `*(uint32_t *)(camera + 0x360) = unit_id`.
   - **Case `9` (`is_subject != 0`, `0x1405cd41b..0x1405cd45a`):** Sets `*(uint32_t *)(camera + 0x380) = 1` and `*(uint32_t *)(camera + 0x390) = unit_id`.

### 2. Per-Frame Unit Tracking and `0x071F` Telemetry (`FUN_1405d49d0`, `FUN_1405d3870`, `FUN_1405d3700`)

1. **Per-frame position lookup (`FUN_1405d49d0`):** Once [0x0216](0x0216-CinematicMessage0216.md) activates the staged tracks, `FUN_1405d49d0` resolves `unit = FUN_1403d90d0(world, unit_id)` every frame (high confidence):
   - **Subject mode `1` (`is_subject == 1`, lines 80–90):** Reads the unit's smoothed center/focus world position `unit + 0x1230..0x123c` (`*subject_out = *(vec4 *)(unit + 0x1230)`). Note: during `transition_type == 1` blend setup in `FUN_1405d3870`, if the unit's model has a camera anchor (`model->vtable[0x430]() != 0`), the initial outgoing snapshot adds `model->vtable[0x448]() * *(float *)(unit + 0x12c4)` to `unit + 0x11e4` (`y`).
   - **Eye mode `1` (`is_subject == 0`, lines 169–205):** If `unit->model_0x16e8 != NULL` and `(*model + 0x430)(model) != 0`, places the camera eye at `{unit->pos_0x11e0.x, unit->pos_0x11e0.y + (*model + 0x448)(model) * *(float *)(unit + 0x12c4), unit->pos_0x11e0.z}` (base world position plus scaled model camera height); otherwise uses `unit + 0x1230..0x123c`. Sets `camera + 0x10` (FOV) from the player FOV CVar `DAT_140c4deb0 * 0.017453292f` and aims from `eye` toward `*subject_out` with world up `{0, 1, 0}`.
   - Unlike [0x0211](0x0211-CinematicMessage0211.md), `0x0217` accepts **any** valid `unit_id` in `FUN_1403d90d0` (both server world units and `0x40000000` client-local cinematic actors).
2. **Pre-transition C2S report (`FUN_1405d3700`):** On [0x0216](0x0216-CinematicMessage0216.md), if `camera + 0x4a0 == 0` (no [0x0212](0x0212-CinematicMessage0212.md) pin), the eye track is not an orientation-locked spline (`+0x350 == 2 && +0x368 != 0`), and `*(int *)(camera + 0x380) == 1`, `FUN_1405d3700` sends C2S [0x071F](0x071F-CinematicCameraModeOneReport.md) `{unit_id}` (`*(uint32_t *)(camera + 0x390)`) so the server can track AoI around that unit (high confidence).

## Second-reading verification

- **Confirmed:** S2C-only registration; 65-bit `{u32, u32, 1-bit}` wire layout (`FUN_14007ea30`); command kinds `6` (eye `+0x350 = 1`) and `9` (subject `+0x380 = 1`) with `camera + 0x2b0 == 0` guard; pre-transition C2S `0x071F` send when subject mode `1` is staged.
- **Corrected / completed:**
  1. Verified directly in `FUN_1405d49d0` and `FUN_1405d3870` that `id` is a `unit_id` resolved via `FUN_1403d90d0` (fixing the earlier draft's provisional `id` field name to `unit_id`) and documented the exact eye (`+0x11e0` + scaled `model->vtable[0x448]()` height vs `+0x1230`) and subject (`+0x1230`) position calculations.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 65-bit wire layout, `FUN_1403d90d0` `unit_id` resolution, eye vs subject mode `1` world-position formulas, and C2S `0x071F` reporting.
- **Unproven from client binary alone:**
  1. Whether the server rejects `0x071F` when `unit_id` is a `0x40000000` client-local cinematic actor ID unknown to the server's world unit table (capture verification pending).

## Evidence

- Registry entry: opcode 535 (`0x0217`, `0x14006e693..0x14006e6bf`).
- Capture verification is pending.
