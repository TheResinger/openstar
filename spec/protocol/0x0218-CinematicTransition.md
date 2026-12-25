---
opcode: 0x0218
name: CinematicTransition
direction: S2C
client_functions:
  read: FUN_140081580
  dispatcher: 0x1403ee8b0
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_14062cd90, FUN_14062cf20, FUN_14062b9f0, FUN_1405ce500, FUN_1405d31f0, FUN_1405d3270, FUN_1405d3310, FUN_1405d3360, FUN_1405d3380, FUN_1405d3870, FUN_1405d5190, FUN_14053b5c0, FUN_1403f4900
status: rig-verified
date: 2026-11-18
---

# 0x0218 CinematicTransition (S2C)

Schedules cinematic timeline command kind `3` (`(flags & 1) != 0`, create/enter scripted camera and emit C2S [0x0720](0x0720-CinematicClientEvent.md) `{state = 2, flag = (flags & 8) != 0}`) or kind `4` (`(flags & 1) == 0`, exit/destroy scripted camera via `exit_transition_type` and emit C2S `0x0720` `{state = 3, flag = 0}` on completion).

**Where in the flow:** in world, brackets every scripted-camera phase of a cinematic (`flags & 1 == 1` at the start of camera control, before `0x0213`/`0x0214`/`0x0215`/`0x0217` + `0x0216`; `flags & 1 == 0` when returning to the gameplay camera). Strictly **S2C** (`FUN_14006c290` at `0x14006e600..0x14006e62c` registers struct size `0x14`, `size = 0`, `write = 0`, `read = FUN_140081580`; world S2C jump-table slot `0x1403f1a20` dispatches to `0x1403ee8b0..0x1403ee90b`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `flags` | Scripted-camera bitmask (`+0x04`): bit `0` (`0x01`) = `1` enter/create camera (`kind = 3`), `0` exit camera (`kind = 4`); bit `1` (`0x02`) = enable terrain/geometry camera collision raycast (`camera + 0x2ac & 2`); bit `2` (`0x04`) = hold fade cover at midpoint and send `0x0720 {4, 0}` waiting for S2C [0x021F](0x021F-CinematicMessage021F.md); bit `3` (`0x08`) = echoed as `flag` (`0`/`1`) in C2S `0x0720 {2, flag}` on enter; bits `4..31` unread |
| 2 | 32 | u32 | `exit_transition_type` | How the camera will go, **said as it is made** (`+0x08`, kept at `camera + 0x2d4`; not read when `(flags & 1) == 0`): `0` = instant release, `1` = smooth 3D blend to gameplay camera, `2` = fade through black, `3` = fade through white |
| 3 | 16 | u16 | `exit_fade_out_ms` | Exit smooth-blend duration (`1`) or fade-out duration (`2`/`3`) in ms (`+0x0c`, kept at `camera + 0x2d8` as the camera is made; unused for exit mode `0`) |
| 4 | 16 | u16 | `exit_hold_ms` | Exit full-cover hold duration in ms (`+0x0e`, modes `2`/`3` only; kept at `camera + 0x2dc` as the camera is made) |
| 5 | 16 | u16 | `exit_fade_in_ms` | Exit screen + letterbox fade-in duration in ms (`+0x10`, modes `2`/`3` only; kept at `camera + 0x2e0` as the camera is made) |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`); `u16` = 16-bit unsigned integer (`FUN_14006bf60(..., 0x10)`). Total payload size is **144 bits** (18 bytes on the wire; struct padded to `0x14` in memory).

## Behaviour

### 1. Timeline Queueing (`0x1403ee8b0..0x1403ee90b` -> `FUN_1405ccf20`)

- If `(msg.flags & 1) != 0` (`TEST BYTE PTR [RBP - 0x45], 0x1`): builds `cmd` with `cmd.kind = 3`, `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = flags`, `cmd.u32_0c = exit_transition_type`, `cmd.u32_10 = exit_fade_out_ms`, `cmd.u32_14 = exit_hold_ms`, `cmd.u32_18 = exit_fade_in_ms` (`0x1403ee8c4..0x1403ee8ed`) and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)` (high confidence).
- If `(msg.flags & 1) == 0`: builds `cmd` with `cmd.kind = 4` and `cmd.offset_ms = timeline_offset_ms` alone (`0x1403ee8f9..0x1403ee904`): the rest of the message is not read, and `FUN_14062cf20` goes by what the camera was made with. Seen live: made with `{2, 1000, 0, 1500}`, let go with `{0, 1000, 0, 1000}`. It calls `FUN_1405ccf20(*(world + 0x7198), &cmd)` (high confidence).

### 2. Enter / Create Scripted Camera (`FUN_1405cd200` Case `3` -> `FUN_14062cd90`)

`FUN_14062cd90(world + 0x71a0, flags)` (`0x14062cd90..0x14062cf14`, high confidence):
1. Frees any previous scripted camera at `world + 0x71a8`, allocates a `0x4b0`-byte camera (`FUN_1405d30b0`, storing `flags` at `camera + 0x2ac`, staged subject mode `+0x380 = 3`, active tracks initialized from the current gameplay camera `world + 0x71a0`), and stores it at `world + 0x71a8`.
2. Keeps `flags` and the four exit fields at `camera + 0x2ac`, `+0x2d4..0x2e0`, and sets `world + 0x79a0` (`0x14062ce64..0x14062ceff`). It does not touch the letterbox.
3. Sends C2S [0x0720](0x0720-CinematicClientEvent.md) via `FUN_1403f4900` with **`{state = 2, flag = (flags >> 3) & 1}`** (`0x14062cec5..0x14062cef3`).
4. **Effect of `flags` bit `1` (`0x02`, `camera + 0x2ac & 2`) during active playback (`FUN_1405d5190`):** Every frame, `FUN_1405d5190` checks `(*(uint8_t *)(camera + 0x2ac) & 2)`. When `1`, the client performs a physics raycast (`(*world_phys + 0x1a8)` with collision mask `0x4015`) from the active subject `+0x40` to the camera eye `+0x20` and pulls the rendered camera position (`camera + 0xd0..0xd8`) inward by `hit_fraction * 0.8f` to avoid clipping through terrain/world geometry; when `0`, camera collision is disabled and the raw eye position is rendered directly.

### 3. Exit / Release Scripted Camera (`FUN_1405cd200` Case `4` -> `FUN_14062cf20`)

`FUN_14062cf20(world + 0x71a0)` (`0x14062cf20..0x14062d0e9`, high confidence), with the exit fields the camera was made with:
1. Returns immediately if `camera = *(world + 0x71a8) == NULL` or `*(int *)(camera + 0x2b0) != 0` (already exiting).
2. The flags of the camera's making stay (`camera + 0x2ac`), so its bit `2` decides whether the exit waits for 0x021F.
3. Branches on `exit_transition_type`:
   - **`exit_transition_type == 0` (instant release):** Immediately destroys `camera` (`world + 0x71a8 = 0`), slides the letterbox bars away over `world + 0x747c` (500 ms) if they are on, takes any screen cover away over `world + 0x7478` (500 ms), and sends C2S [0x0720](0x0720-CinematicClientEvent.md) **`{state = 3, flag = 0}`** (`0x14062cfa4..0x14062cfd5`). (`flags & 4` is not consulted for mode `0`.)
   - **`exit_transition_type != 0` (`1`, `2`, or `3`):** Calls `FUN_1405d31f0` (sets `*(camera + 0x2b0) = 1`, snapshots the live gameplay camera `world + 0x71a0` into staged tracks `+0x350/+0x380`, and invokes `FUN_1405d3870`):
     - **Mode `1` (smooth blend back to gameplay camera):** Slides the letterbox away over `world + 0x747c` (500 ms, `0x1405d47a6`), whatever `exit_fade_out_ms` is, and marks the camera as not the one seen through (`+0x2b8 = 0`) at once. When `DAT_140c636a8 >= *(camera + 0x47c)` in `FUN_1405d5190`, sets `*(camera + 0x2a8) = 1`; `FUN_14062b9f0` then frees `camera` and sends C2S `0x0720` **`{state = 3, flag = 0}`**. (`flags & 4` does not pause mode `1`.)
     - **Modes `2` / `3` (fade through black / white):** Fades screen out over `exit_fade_out_ms` (`FUN_1405d3270`) and holds for `exit_hold_ms` (`FUN_1405d3310`). At full cover (`0x1405d32bf` / `0x1405d3326`), if `(*(camera + 0x2ac) & 4) != 0`, sets `*(camera + 0x2b4) = 1` and sends C2S `0x0720` **`{state = 4, flag = 0}`**, holding the black/white screen cover until S2C [0x021F](0x021F-CinematicMessage021F.md) calls `FUN_1405d3380`! `FUN_1405d3380` then swaps to the gameplay camera, fades out letterbox and screen cover over `exit_fade_in_ms`, and on `FUN_1405d3360` sets `*(camera + 0x2a8) = 1` so `FUN_14062b9f0` frees `camera` and sends C2S `0x0720` **`{state = 3, flag = 0}`**.
4. **Forced cinematic teardown (`FUN_1405ce500`):** If the cinematic ends (`0x0210` duration expiry, `0x0229`, or `0x0231`) while a kind `3` or `4` command with `(flags & 4) != 0` is still queued (`FUN_1405ce500`), the client executes `FUN_14053b920(..., black, 0, 1)` + `*(camera + 0x2b4) = 1` and sends `0x0720 {4, 0}` so the server handshake is not skipped.

## Second-reading verification

- **Confirmed:** S2C-only registration; 144-bit `{u32, u32, u32, u16, u16, u16}` layout (`FUN_140081580`); `(flags & 1)` split into command kinds `3` (`FUN_14062cd90`) and `4` (`FUN_14062cf20`); `flags & 8` echoed in `0x0720 {2, flag}`; `flags & 4` midpoint hold emitting `0x0720 {4, 0}` awaiting `0x021F`; and `0x0720 {3, 0}` on exit completion.
- **Corrected / completed:**
  1. **Derived `flags` bit `1` (`0x02`):** Verified in `FUN_1405d5190` (`(*(byte *)(camera + 0x2ac) & 2)`) that bit `1` enables camera terrain/world-geometry collision raycasting (`mask 0x4015`, `0.8f` pull-in), completing all 4 used bits (`0x01, 0x02, 0x04, 0x08`) of `flags` (`bits 4..31` have no readers).
  2. Documented all four `exit_transition_type` values (`0` instant, `1` smooth blend, `2` black fade, `3` white fade), letterbox fade timing (`500 ms` in, `0` / `exit_fade_out_ms` / `exit_fade_in_ms` out), and exact `0x0720 {3, 0}` completion paths (`FUN_14062cf20` vs `FUN_14062b9f0`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 144-bit wire layout, all four active `flags` bits (`0x01, 0x02, 0x04, 0x08`), all four `exit_transition_type` modes (`0..3`), and the `0x0720` (`2`, `4`, `3`) / `0x021F` state machine.
- **Unproven from client binary alone:**
  1. Server-side meaning of `flags & 0x08` when echoed back in `0x0720 {state = 2, flag = 1}` (capture verification pending).

## Evidence

- Registry entry: opcode 536 (`0x0218`, `0x14006e600..0x14006e62c`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
