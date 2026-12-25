---
opcode: 0x0216
name: CinematicMessage0216
direction: S2C
client_functions:
  read: FUN_140081630
  dispatcher: 0x1403ee910
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405d3700, FUN_1405d3870, FUN_1405d3270, FUN_1405d3310, FUN_1405d3380, FUN_1405d3360, FUN_1405d5190, FUN_14053b920, FUN_14053b9c0
status: rig-verified
date: 2026-11-18
---

# 0x0216 CinematicMessage0216 (S2C)

Schedules cinematic timeline command kind `0x0b` (`11`) to commit the staged eye (`camera + 0x350`) and subject (`camera + 0x380`) tracks onto the active scripted camera using an instant cut (`0`), smooth 3D interpolation (`1`), fade through black (`2`), or fade through white (`3`), emitting pre-transition C2S telemetry (`0x071D`/`0x071E`/`0x071F`) first unless pinned by [0x0212](0x0212-CinematicMessage0212.md).

**Where in the flow:** in world during a cinematic, sent after staging eye/subject tracks via [0x0213](0x0213-CinematicAttach.md), [0x0214](0x0214-CinematicMessage0214.md), [0x0215](0x0215-CinematicCameraSpline.md), or [0x0217](0x0217-CinematicMessage0217.md). Strictly **S2C** (`FUN_14006c290` at `0x14006e631..0x14006e65d` registers struct size `0x10`, `size = 0`, `write = 0`, `read = FUN_140081630`; world S2C jump-table slot `0x1403f1a18` dispatches to `0x1403ee910..0x1403ee937`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `transition_type` | Camera transition mode (`+0x04`): `0` = instant cut, `1` = smooth 3D blend, `2` = fade through black (`0x140c7e130`), `3` = fade through white (`0x140c7e140`) |
| 2 | 16 | u16 | `fade_out_ms` | Smooth blend total duration in ms (when `transition_type == 1`), or screen fade-out duration in ms (when `transition_type == 2` or `3`; ignored for `0`) (`+0x08`, stored at `camera + 0x420`) |
| 3 | 16 | u16 | `hold_ms` | Full-cover hold duration in ms between fade-out and track swap (used when `transition_type == 2` or `3`; stored at `camera + 0x424`, unused by `0` and `1`) (`+0x0a`) |
| 4 | 16 | u16 | `fade_in_ms` | Screen fade-in duration in ms after track swap (used when `transition_type == 2` or `3`; stored at `camera + 0x428`, unused by `0` and `1`) (`+0x0c`) |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`); `u16` = 16-bit unsigned integer (`FUN_14006bf60(..., 0x10)`). Total payload size is **112 bits** (14 bytes on the wire; struct padded to `0x10` in memory).

## Behaviour

### 1. Timeline Queueing and Pre-Transition C2S Report (`FUN_1405cd200` Case `0x0b` -> `FUN_1405d3700`)

1. `0x1403ee910..0x1403ee937` packs `cmd.kind = 0x0b`, `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = transition_type`, `cmd.u32_0c = (uint32_t)fade_out_ms`, `cmd.u32_10 = (uint32_t)hold_ms`, `cmd.u32_14 = (uint32_t)fade_in_ms` (zero-extended via `MOVZX`) and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)` (high confidence).
2. In `FUN_1405cd200` case `0x0b` (`0x1405cd48c..0x1405cd4cf`), if `camera != NULL && *(int *)(camera + 0x2b0) == 0`, it calls `FUN_1405d3700(camera, transition_type, fade_out_ms, hold_ms, fade_in_ms)` (high confidence).
3. **Pre-transition C2S telemetry (`FUN_1405d3700`, `0x1405d3700..0x1405d386a`):** Before calling `FUN_1405d3870`, if `*(int *)(camera + 0x4a0) == 0` ([0x0212](0x0212-CinematicMessage0212.md) pin inactive):
   - If staged eye mode `*(int *)(camera + 0x350) == 2` and `*(int *)(camera + 0x368) != 0` (`0x0215` eye spline with `use_spline_orientation == 1`), sends C2S [0x071E](0x071E-CinematicCameraSplineReport.md) `{+0x360, +0x364, +0x36c}` for the eye spline.
   - Else switches on staged subject mode `*(int *)(camera + 0x380)`:
     - `0`: sends C2S [0x071D](0x071D-CinematicCameraVectorReport.md) `{pos_x, pos_y, pos_z, vel_x, vel_y, vel_z}` from `+0x390..0x3ac`.
     - `1`: sends C2S [0x071F](0x071F-CinematicCameraModeOneReport.md) `{unit_id}` from `+0x390`.
     - `2`: sends C2S [0x071E](0x071E-CinematicCameraSplineReport.md) `{spline2_id, spline_sample_mode, effective_speed}` from `+0x390, +0x394, +0x39c`.
     - `3` (default sentinel on camera init): sends nothing.

### 2. Transition Modes in `FUN_1405d3870` (`0..3`)

`FUN_1405d3870(camera, transition_type, fade_out_ms, hold_ms, fade_in_ms)` (`0x1405d3870..0x1405d3c56`) cancels any active fade timer (`camera + 0x260`) and smooth blend (`+0x414 = 0`), stores `+0x418 = transition_type`, `+0x420 = fade_out_ms`, `+0x424 = hold_ms`, `+0x428 = fade_in_ms`, copies the staged eye/subject tracks (`+0x350/+0x380`) into pending transition buffers (`+0x3b0/+0x3e0`), and executes one of four modes (high confidence):

| `transition_type` | Mode | Client execution (`FUN_1405d3870` and timer/tick callbacks) |
|---:|---|---|
| `0` | **Instant cut** | Immediately copies staged tracks `+0x350..0x3af` into active tracks `+0x2f0..0x34f`, stamps `*(uint32_t *)(camera + 0x2d0) = DAT_140c636a8` (`now_ms`), and if active eye mode is `2` (`Spline2`) immediately samples initial FOV into `camera + 0x10`. `fade_out_ms`, `hold_ms`, and `fade_in_ms` are unused. |
| `1` | **Smooth 3D blend** | Snapshots the outgoing active tracks into `+0x3b0/+0x3e0` (`+0x478 = *(camera + 0x2d0)`), promotes staged tracks into active `+0x2f0/+0x320` (`+0x2d0 = now_ms`), snapshots outgoing eye/subject/up/FOV (`+0x430..0x470`), and sets `*(uint32_t *)(camera + 0x414) = 1`, `*(uint32_t *)(camera + 0x47c) = now_ms + fade_out_ms`, `*(float *)(camera + 0x480) = (fade_out_ms == 0) ? 1000000.0f : (1.0f / (float)fade_out_ms)`. Per-frame update `FUN_1405d5190` blends position, quaternion orientation (`slerp`), and FOV with cosine easing `0.5 - 0.5 * cos(pi * t)` until `now_ms >= +0x47c`. `hold_ms` and `fade_in_ms` are unused. |
| `2` | **Fade through black** | Calls `FUN_14053b920(<fade_mgr>, &DAT_140c7e130, fade_out_ms, 0)` where `DAT_140c7e130` is `{0.0f, 0.0f, 0.0f, 0.0f}` (black RGB, initialized from `_DAT_140c777d0` at `0x140947df0`), and arms timer `camera + 0x260` for `max(fade_out_ms, 1)` ms -> `FUN_1405d3270`: if `hold_ms != 0` (`+0x424`), arms `+0x260` for `hold_ms` -> `FUN_1405d3310`; then `FUN_1405d3380` promotes `+0x3b0/+0x3e0` into active `+0x2f0/+0x320` (`+0x2d0 = now_ms`), calls `FUN_14053b9c0(<fade_mgr>, fade_in_ms)` to fade back in over `fade_in_ms` (`+0x428`), and arms `+0x260` for `max(fade_in_ms, 1)` ms -> `FUN_1405d3360`. |
| `3` | **Fade through white** | Identical 3-stage timer chain (`fade_out_ms` -> `hold_ms` -> swap + `fade_in_ms`) to mode `2`, except `0x1405d3bdb` passes `&DAT_140c7e140` = `{1.0f, 1.0f, 1.0f, 1.0f}` (white RGBA, initialized from `_DAT_140b7b240` at `0x140947e00`) to `FUN_14053b920`. |

*(Values `> 3` have no branch in `FUN_1405d3870`: staged tracks are copied to `+0x3b0/+0x3e0`, active tracks `+0x2f0/+0x320` are not updated, and no timer or blend starts.)*

## Second-reading verification

- **Confirmed:** S2C-only registration; 112-bit `{u32, u32, u16, u16, u16}` layout (`FUN_140081630`); command kind `0x0b` (`FUN_1405ccf20`); `camera + 0x2b0 == 0` guard; `FUN_1405d3700` pre-transition C2S `0x071D`/`0x071E`/`0x071F` dispatch (`0x0216` camera transition).
- **Corrected / completed:**
  1. Decompiled and disassembled the full `FUN_1405d3870` state machine plus `FUN_1405d3270`, `FUN_1405d3310`, `FUN_1405d3380`, `FUN_1405d3360`, `FUN_1405d5190`, `FUN_14053b920`, and `FUN_14053b9c0`, resolving all four `transition_type` values (`0` instant cut, `1` cosine-eased 3D blend, `2` fade through black `0x140c7e130`, `3` fade through white `0x140c7e140`) and all three `u16` durations (`fade_out_ms`, `hold_ms`, `fade_in_ms`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 112-bit wire layout, pre-transition C2S telemetry rules in `FUN_1405d3700`, all four `transition_type` modes (`0..3`) including static-initializer proof of black (`2`) vs white (`3`), and exact roles of `fade_out_ms`, `hold_ms`, and `fade_in_ms`.
- **Unproven from client binary alone:**
  1. Live capture distribution of `transition_type` values across non-taxi quest cutscenes (capture verification pending).

## Evidence

- Registry entry: opcode 534 (`0x0216`, `0x14006e631..0x14006e65d`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
