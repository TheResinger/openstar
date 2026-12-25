---
opcode: 0x0213
name: CinematicAttach
direction: S2C
client_functions:
  read: FUN_140081840
  dispatcher: 0x1403ee9de
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405d49d0, FUN_1405d3870, FUN_1403d90d0
status: rig-verified
date: 2026-11-18
---

# 0x0213 CinematicAttach (S2C)

Schedules cinematic timeline command kind `0x0c` to stage camera eye-track mode `3` (`camera + 0x350 = 3`), attaching the scripted camera eye to either an embedded `.m3` model camera (`attach_mode == 0`) or an `.m3` model attachment/bone point (`attach_mode != 0`) on `unit_id` (committed on the next [0x0216](0x0216-CinematicMessage0216.md) transition).

**Where in the flow:** in world during a cinematic, between [0x0218 CinematicTransition](0x0218-CinematicTransition.md) (`flags & 1` camera create) and [0x0216](0x0216-CinematicMessage0216.md) (which promotes the staged eye track `camera + 0x350` to active). Note: unlike `0x0214`, `0x0215`, and `0x0217`, `0x0213` configures **only** the eye track (`+0x350..+0x36c`), never the subject track (`+0x380`). Strictly **S2C** (`FUN_14006c290` at `0x14006e6f5..0x14006e721` registers struct size `0x14`, `size = 0`, `write = 0`, `read = FUN_140081840`; world S2C jump-table slot `0x1403f1a0c` dispatches to `0x1403ee9de..0x1403eea02`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `attach_mode` | `.m3` source selector (`+0x00`, stored at `camera + 0x364`): `0` = embedded `.m3` model camera (`model->vtable[0x428]`, including animated FOV); non-zero = `.m3` attachment/bone transform (`model->vtable[0x378]`, fixed `50°` FOV `0.87266463 rad`) |
| 1 | 32 | u32 | `camera_or_attachment_id` | Embedded `.m3` camera ID (when `attach_mode == 0`) or `.m3` attachment/bone ID (when `attach_mode != 0`) (`+0x04`, stored at `camera + 0x368`) |
| 2 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x08`), passed to `FUN_1405ccf20` |
| 3 | 32 | u32 | `unit_id` | Target world or cinematic actor unit ID (`+0x0c`, stored at `camera + 0x360`), resolved via `FUN_1403d90d0` |
| 4 | 1 | bits | `use_attached_orientation` | 1-bit orientation override (`+0x10`, stored at `camera + 0x36c`): `1` = drive camera forward (`-row2`) and up (`+row1`) from the `.m3` camera/attachment matrix (ignoring subject track); `0` = use attached eye position only and aim at the active subject track |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`); `bits` = unsigned 1-bit flag (`FUN_14006c090(..., 1)`). Total payload size is **129 bits**, packed continuously (`timeline_offset_ms` is the **third** `u32` on the wire, at `+0x08`).

## Behaviour

### 1. Timeline Queueing and Staging (`0x1403ee9de..0x1403eea02`, `FUN_1405cd200` Case `0x0c`)

1. The world handler copies `cmd.kind = 0x0c` (`12`), `cmd.offset_ms = msg.timeline_offset_ms` (`+0x08`), `cmd.u32_08 = msg.unit_id` (`+0x0c`), `cmd.u32_0c = msg.attach_mode` (`+0x00`), `cmd.u32_10 = msg.camera_or_attachment_id` (`+0x04`), `cmd.u32_14 = msg.use_attached_orientation` (`+0x10`) and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)` (high confidence).
2. When `timeline_offset_ms` is reached, `FUN_1405cd200` case `0x0c` (`0x1405cd4d0..0x1405cd524`) checks `camera != NULL && *(int *)(camera + 0x2b0) == 0` (active scripted camera exists and is not exiting), then writes the staged eye track (high confidence):
   - `*(uint32_t *)(camera + 0x350) = 3` (eye track mode `3` = `.m3` unit attachment)
   - `*(uint32_t *)(camera + 0x360) = unit_id` (`track[4]`)
   - `*(uint32_t *)(camera + 0x364) = attach_mode` (`track[5]`)
   - `*(uint32_t *)(camera + 0x368) = camera_or_attachment_id` (`track[6]`)
   - `*(uint32_t *)(camera + 0x36c) = use_attached_orientation` (`track[7]`)

### 2. Per-Frame Camera Evaluation (`FUN_1405d49d0`, `FUN_1405d3870`)

Once [0x0216](0x0216-CinematicMessage0216.md) promotes the staged eye track (`+0x350..+0x37f` -> `+0x2f0..+0x31f`, or `+0x3b0..+0x3df` during a smooth/fade transition), `FUN_1405d49d0` evaluates eye mode `3` every frame (high confidence):
1. Resolves `unit = FUN_1403d90d0(world, track[4])` and loads `model = *(unit + 0x16e8)`. If either is `NULL`, the eye transform is left unchanged for that frame.
2. Queries a 4x4 world matrix `mat` from `model`:
   - **`attach_mode == 0` (`track[5] == 0`):** Calls `(*model + 0x428)(model, camera_or_attachment_id, 1.0f, &fov_rad, 0, 0, &mat, 0)` (embedded `.m3` camera evaluation). If `fov_rad == 0.0f`, falls back to the player FOV CVar `DAT_140c4deb0` converted from degrees to radians (`* 0.017453292f`); writes `camera + 0x10 = fov_rad`.
   - **`attach_mode != 0` (`track[5] != 0`):** Calls `(*model + 0x378)(model, camera_or_attachment_id, &mat, 1)` (`.m3` bone/attachment world transform) and sets `camera + 0x10 = DAT_140b79eac = 0.87266463f` (`50.0°` in radians).
3. Sets camera eye position `*eye_out = mat.row3` (`{mat[12], mat[13], mat[14]}`).
4. Applies `use_attached_orientation` (`track[7]`):
   - **`use_attached_orientation != 0`:** Sets camera forward direction to `-mat.row2`, overwrites `*subject_out = eye - mat.row2`, and sets camera up vector `*up_out = mat.row1` (completely overriding any staged subject track).
   - **`use_attached_orientation == 0`:** Leaves `*subject_out` from the active subject track (`0x0214` / `0x0215` / `0x0217`) and computes look direction `normalize(*subject_out - *eye_out)` with world up `{0, 1, 0}`.
5. **Pre-transition C2S report (`FUN_1405d3700`):** Eye mode `3` does not itself override `FUN_1405d3700`; on `0x0216`, if `camera + 0x4a0 == 0`, `FUN_1405d3700` reports whatever subject track (`0x071D`/`0x071E`/`0x071F`) is staged at `+0x380` (or nothing if `+0x380 == 3`).

## Second-reading verification

- **Confirmed:** S2C-only registration; 129-bit `{u32, u32, u32, u32, 1-bit}` wire layout with `timeline_offset_ms` at `+0x08` (`FUN_140081840`); command kind `0x0c` (`FUN_1405ccf20`); staged eye mode `3` (`camera + 0x350 = 3`) requiring `camera + 0x2b0 == 0` (`0x0213` = camera attach, **not** actor attach `0x0211`).
- **Corrected / completed:**
  1. **Fixed staged-slot rotation bug in the earlier draft:** The earlier draft said that `+0x360, +0x364, +0x368, +0x36c` receive `C, option, A, B`. Disassembly of `0x1403ee9de..0x1403eea02` and `0x1405cd4d0..0x1405cd524` proves `+0x360 = unit_id` (`+0x0c`), **`+0x364 = attach_mode` (`+0x00`)**, **`+0x368 = camera_or_attachment_id` (`+0x04`)**, and **`+0x36c = use_attached_orientation` (`+0x10`)**.
  2. Derived the full runtime semantics of all four parameters in `FUN_1405d49d0` (`.m3` embedded camera `vtable + 0x428` vs attachment point `vtable + 0x378`, FOV handling, and 1-bit orientation override).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 129-bit wire layout, exact mapping into `camera + 0x360..0x36c`, `.m3` camera (`attach_mode == 0`) vs `.m3` attachment (`attach_mode != 0`) dispatch, and `use_attached_orientation` matrix override.
- **Unproven from client binary alone:**
  1. Whether retail servers pass `attach_mode = 1` specifically (or another non-zero integer) when selecting `.m3` attachment points (client tests `!= 0`; capture verification pending).

## Evidence

- Registry entry: opcode 531 (`0x0213`, `0x14006e6f5..0x14006e721`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
