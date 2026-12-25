---
opcode: 0x0222
name: CinematicMessage0222
direction: S2C
client_functions:
  read: FUN_140081490
  dispatcher: 0x1403ee85c
  handler: FUN_1405cdaf0
  uses: FUN_1405cc090, FUN_1405cd160, FUN_1405cca00, FUN_14053b3c0, FUN_14053b9c0
status: rig-verified
date: 2026-11-18
---

# 0x0222 CinematicMessage0222 (S2C)

Immediate pre-start hold and screen-fade packet instructing the cinematic director (`*(world + 0x7198)`) to hold `offset_ms == 0` setup commands behind a black or white screen fade (`fade_out_ms` + `hold_ms`) before [0x0210](0x0210-CinematicTimelineReady.md) starts timeline playback and fades back in over `fade_in_ms`.

**Where in the flow:** in world during cinematic setup, sent after [0x0232](0x0232-CinematicNotify.md) and before (or alongside) `timeline_offset_ms == 0` setup commands and the closing [0x0210](0x0210-CinematicTimelineReady.md) barrier. Strictly **S2C** (`FUN_14006c290` at `0x14006e56d..0x14006e599` registers struct size `0x0c`, `size = 0`, `write = 0`, `read = FUN_140081490`; world S2C jump-table slot `0x1403f1a48` dispatches to `0x1403ee85c..0x1403ee86d` -> `FUN_1405cdaf0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `fade_type` | Pre-start screen cover style (`+0x00`, stored at `D + 0x44`): `2` = fade to black (`&DAT_140c777d0`), `3` = fade to white (`&DAT_140b7b240`); other values hold setup without starting a colour cover |
| 1 | 16 | u16 | `fade_out_ms` | Duration in ms to fade the screen into cover (`+0x04`, stored at `D + 0x3c`, passed to `FUN_14053b3c0`) |
| 2 | 16 | u16 | `hold_ms` | Additional hold duration in ms after reaching full cover (`+0x06`, stored at `D + 0x40`); hold timer `D + 0x150` runs for `fade_out_ms + hold_ms` |
| 3 | 16 | u16 | `fade_in_ms` | Duration in ms to fade the screen cover back out when [0x0210](0x0210-CinematicTimelineReady.md) starts timeline playback (`+0x08`, stored at `D + 0x38`, passed to `FUN_14053b9c0` in `FUN_1405cca00`) |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`), `u16` = 16-bit unsigned integer (`FUN_14006bff0(..., 0x10)`). Total payload size is **80 bits** (10 bytes).

## Behaviour

### 1. Splicing `offset == 0` Commands & Arming Pre-Start Hold (`FUN_1405cdaf0`)

`FUN_1405cdaf0(D, msg)` (`0x1405cdaf0..0x1405cdc38`) executes immediately on arrival (high confidence):
1. **Holds already-queued `offset_ms == 0` commands:** Scans the main command list `D + 0x88` from the front while `node->offset_ms == 0` and splices that prefix onto the held pre-start list `D + 0x98`.
2. **Stores hold and fade parameters:**
   - `*(uint32_t *)(D + 0x1c) = 1` (pre-start hold active; blocks immediate [0x0210](0x0210-CinematicTimelineReady.md) start and causes [0x0228](0x0228-CinematicActor.md) / [0x021C](0x021C-CinematicVisualEffect.md) to hide units via `unit + 0x1338++` until playback begins).
   - `*(uint32_t *)(D + 0x44) = fade_type` (`msg + 0x00`)
   - `*(uint32_t *)(D + 0x3c) = fade_out_ms` (`msg + 0x04`)
   - `*(uint32_t *)(D + 0x40) = hold_ms` (`msg + 0x06`)
   - `*(uint32_t *)(D + 0x38) = fade_in_ms` (`msg + 0x08`)
3. **Immediate vs deferred fade start:**
   - Checks whether the world is in ready loading state (`*(uint32_t *)(world + 0x7b48)` is `0x3f` or `0x7f`, i.e. `((state - 0x3f) & ~0x40) == 0`) and no scripted camera is currently active (`*(uint64_t *)(world + 0x71a8) == 0`).
   - **If ready:** Arms timer `D + 0x150` for `max(fade_out_ms + hold_ms, 1)` ms (`callback = FUN_1405cd160`). If `fade_type == 2` (black, `&DAT_140c777d0`) or `fade_type == 3` (white, `&DAT_140b7b240`), sets `*(uint32_t *)(world + 0x7400) = 1` and calls `FUN_14053b3c0(*(world + 0x73c8), color, fade_out_ms, 0x7fffffff, 1.0f)` to fade into an indefinite cover.
   - **If world is still loading or a prior camera is finishing:** Sets `*(uint32_t *)(D + 0x20) = 1`. On each tick (`FUN_1405cc090`), once `(world + 0x7b48)` reaches `0x3f`/`0x7f` and `world + 0x71a8 == 0`, `FUN_1405cc090` clears `D + 0x20 = 0`, starts the same `D + 0x150` timer and `FUN_14053b3c0` cover, and—if `*(world + 0x7b48) == 0x3f` (zone-in loading screen waiting on final flag)—sets `*(world + 0x7b48) |= 0x40` (`0x7f`) to dismiss the loading screen directly into the cinematic cover.

### 2. Hold Expiry (`FUN_1405cd160`) & Fade-In on Start (`FUN_1405cca00`)

1. **Hold timer expiry (`FUN_1405cd160`):** When `fade_out_ms + hold_ms` elapses on `D + 0x150`, `FUN_1405cd160` clears `*(uint32_t *)(D + 0x1c) = 0`, executes every held command in `D + 0x98` via `FUN_1405cd200`, and empties `D + 0x98`.
2. **Fade back in when playback starts (`FUN_1405cca00`):** Once [0x0210](0x0210-CinematicTimelineReady.md) and all actor/sound readiness gates pass, `FUN_1405cca00` (`0x1405cca0a..0x1405cca1e`) reads `fade_in_ms = *(int *)(D + 0x38)` and calls `FUN_14053b9c0(*(world + 0x73c8), fade_in_ms)`, fading the screen cover back to clear over `fade_in_ms` milliseconds as timeline playback begins.

## Second-reading verification

- **Confirmed:** S2C-only registration; 80-bit `{u32, u16, u16, u16}` wire layout (`FUN_140081490`); immediate `FUN_1405cdaf0` handler; `D + 0x88 -> D + 0x98` `offset == 0` splice; `fade_type` `2` (black) / `3` (white); `fade_out_ms + hold_ms` timer `D + 0x150` -> `FUN_1405cd160`; deferred `D + 0x20` startup in `FUN_1405cc090`.
- **Corrected / completed:**
  1. **Resolved the 4th field (`fade_in_ms`, `msg + 0x08` -> `D + 0x38`):** The earlier draft noted `D + 0x38` as having no readers; disassembling `FUN_1405cca00` (`0x1405cca0a: MOV EBX, [RCX + 0x38]; ... 0x1405cca1c: MOV EDX, EBX; CALL 0x14053b9c0`) proves `D + 0x38` is passed directly to `FUN_14053b9c0` as the screen fade-in duration when timeline playback starts!
  2. Documented the zone-in loading-state handoff (`*(world + 0x7b48)` `0x3f -> 0x7f`) in `FUN_1405cc090`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 80-bit wire layout, exact meaning of all four fields (`fade_type`, `fade_out_ms`, `hold_ms`, `fade_in_ms`), `offset == 0` command splicing, loading-screen handoff, and `FUN_1405cca00` fade-in.
- **Unproven from client binary alone:**
  1. Whether retail servers ever passed `fade_type` values `0` or `1` to hold setup without a screen fade (capture verification pending).

## Evidence

- Registry entry: opcode 546 (`0x0222`, `0x14006e56d..0x14006e599`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
