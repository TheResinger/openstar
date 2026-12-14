---
opcode: 0x021F
name: CinematicMessage021F
direction: S2C
client_functions:
  read: FUN_14007b1d0
  dispatcher: 0x1403eeb07
  uses: FUN_14006be30, FUN_1405d3380, FUN_14053b9c0, FUN_1405ce360, FUN_1405ce420
status: derived
date: 2026-11-18
---

# 0x021F CinematicMessage021F (S2C)

Immediate (non-timeline) S2C release signal instructing the client's cinematic director (`*(world + 0x7198)`) to finish a scripted camera's midpoint screen-cover hold—releasing a camera waiting in `camera + 0x2b4 != 0` via `FUN_1405d3380`, or deferring that release (`D + 0x4c = 1`) while a [0x022D](0x022D-CinematicMessage022D.md) relocation cover (`D + 0x48 != 0`) is still active.

**Where in the flow:** in world, sent by the server after receiving [0x0720](0x0720-CinematicClientEvent.md) `{event_type = 4, param = 0}` (scripted camera exit midpoint reached under `exit_type` `2` black or `3` white) once the server is ready for the client to fade back into gameplay—or coordinated across a [0x022D](0x022D-CinematicMessage022D.md) / [0x022C](0x022C-CinematicMessage022C.md) player relocation cover. Strictly **S2C** (`FUN_14006c290` at `0x14006e941..0x14006e96d` registers struct size `0x01`, `size = 0`, `write = 0`, `read = FUN_14007b1d0`; world S2C jump-table slot `0x1403f1a3c` dispatches to `0x1403eeb07..0x1403eeb3d`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `reserved` | Single byte read via `FUN_14006be30(stream, msg, 8)` (`+0x00`); **never read** by the world handler at `0x1403eeb07` |

Types: `u8` = 8-bit unsigned integer (`FUN_14006be30(..., 8)`). Total payload size is **8 bits** (1 byte; unlike [0x0210](0x0210-CinematicTimelineReady.md) and [0x022D](0x022D-CinematicMessage022D.md), which use the 0-bit reader `FUN_14007d8e0`, `0x021F` consumes 8 bits from the bitstream).

## Behaviour

### 1. Immediate vs Relocation-Deferred Camera Release (`0x1403eeb07..0x1403eeb3d`)

`0x021F` bypasses the `FUN_1405ccf20` timeline queue and executes immediately on `D = *(world + 0x7198)` without inspecting `msg[0]` (high confidence):

1. **No relocation cover active (`*(int *)(D + 0x48) == 0`):**
   - Reads `camera = *(*(uint64_t **)D + 1)` (`*(world + 0x71a8)`, active scripted camera).
   - If `camera != NULL` and `*(int *)(camera + 0x2b4) != 0` (set by `FUN_1405d30b0` when an `exit_type` `2` or `3` camera fade reaches full cover and sends C2S [0x0720](0x0720-CinematicClientEvent.md) `{4, 0}`), calls `FUN_1405d3380(camera)`.
   - Sets `*(uint32_t *)(D + 0x4c) = 0`.
2. **Relocation cover active (`*(int *)(D + 0x48) != 0`, set by [0x022D](0x022D-CinematicMessage022D.md)):**
   - Sets `*(uint32_t *)(D + 0x4c) = 1` without touching `camera`.
   - When [0x022C](0x022C-CinematicMessage022C.md) (`FUN_1405ce360`) or world cleanup (`FUN_1405ce420`) subsequently clears `*(D + 0x48) = 0`, it checks `*(D + 0x4c) != 0`: if `camera != NULL && *(camera + 0x2b4) != 0`, it invokes `FUN_1405d3380(camera)` and clears `*(D + 0x4c) = 0`.

### 2. Camera Exit Completion (`FUN_1405d3380`)

`FUN_1405d3380(camera)` (`0x1405d3380..0x1405d3405`) finishes the held camera exit transition (high confidence):
- Calls `FUN_14053b9c0(*(world + 0x73c8), *(int *)(camera + 0x2c4))` to fade the screen cover back in over the camera's configured second-half fade duration (`camera + 0x2c4`, from [0x0216](0x0216-CinematicMessage0216.md) / [0x0218](0x0218-CinematicTransition.md)).
- Arms timer `camera + 0x270` (`duration = max(*(camera + 0x2c4), 1)` ms, `callback = FUN_1405d3410`) and marks `*(camera + 0x2ac) = 1`, `*(camera + 0x2b8) = 0`, returning rendering to the normal gameplay camera while the screen fades in.

## Second-reading verification

- **Confirmed:** S2C-only registration; 8-bit `u8` reader `FUN_14007b1d0` whose decoded byte is unread by `0x1403eeb07`; immediate execution checking `D + 0x48`, `camera + 0x2b4`, `FUN_1405d3380`, and `D + 0x4c = 1` deferral.
- **Corrected / completed:**
  1. Verified `FUN_14007b1d0` (`0x14007b1d0` -> `FUN_14006be30(..., 8)`) genuinely reads 1 byte on the wire (unlike `FUN_14007d8e0`), so a server **must** write 8 bits (e.g. `0x00`) even though the client handler ignores the value.
  2. Connected `camera + 0x2b4`, `D + 0x48`, and `D + 0x4c` end-to-end across C2S [0x0720](0x0720-CinematicClientEvent.md) `{4, 0}`, S2C [0x022D](0x022D-CinematicMessage022D.md), and S2C [0x022C](0x022C-CinematicMessage022C.md).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 8-bit wire size, unread payload byte, immediate vs `D + 0x48`-deferred `FUN_1405d3380` execution, and screen fade-in completion.
- **Unproven from client binary alone:**
  1. What constant byte value (`0` vs `1`) retail servers serialized into the unused `reserved` byte (capture verification pending; client accepts any 8-bit value identically).

## Evidence

- Registry entry: opcode 543 (`0x021f`, `0x14006e941..0x14006e96d`).
- Capture verification is pending.
