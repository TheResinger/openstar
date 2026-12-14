---
opcode: 0x022E
name: CinematicMessage022E
direction: S2C
client_functions:
  read: FUN_140081510
  dispatcher: 0x1403ee872
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405ce730, FUN_1403ea100, FUN_1405d2cc0, FUN_1406f85c0, FUN_1406f8680
status: derived
date: 2026-11-18
---

# 0x022E CinematicMessage022E (S2C)

Schedules cinematic timeline command kind `1` to enter or exit `16:9` widescreen letterbox framing (`FUN_1405ce730`, identical to `GameLib.UIStartCinematics()` / `GameLib.UIExitCinematics()`), either animated over `1000` ms or applied instantaneously.

**Where in the flow:** in world during cinematic setup or active playback; in addition to drawing letterbox bars and compensating FOV, `world + 0x7450 != 0` is a required precondition in `FUN_1403ea100` for rendering [0x022A](0x022A-CinematicText.md) subtitles (`world + 0x7488`) and the Escape skip prompt (`world + 0x7490`). Strictly **S2C** (`FUN_14006c290` at `0x14006e59e..0x14006e5ca` registers struct size `0x0c`, `size = 0`, `write = 0`, `read = FUN_140081510`; world S2C jump-table slot `0x1403f1a78` dispatches to `0x1403ee872..0x1403ee89c`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 1 | u32 | `enable` | `1` (`+0x04`) = enter cinematic letterbox framing (`world + 0x7450 = 1`); `0` = exit letterbox framing |
| 2 | 1 | u32 | `animate` | `1` (`+0x08`) = slide bars in/out over `1000.0f` ms (`world + 0x7458`); `0` = snap immediately |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`). Total payload size is **34 bits** (4 bytes + 2 bits).

## Behaviour

### 1. Timeline Queueing (`0x1403ee872..0x1403ee89c` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 1`, `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = enable`, `cmd.u32_0c = animate`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. Letterbox State Machine (`FUN_1405cd200` Case `1` -> `FUN_1405ce730`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd252..0x1405cd262`) calls `FUN_1405ce730(D, &cmd)`, updating `world + 0x744c..0x7464`—the exact fields driven by Apollo Lua bindings `GameLib.UIStartCinematics()` (`FUN_1406f85c0`, equivalent to `enable = 1, animate = 1`) and `GameLib.UIExitCinematics()` (`FUN_1406f8680`, equivalent to `enable = 0, animate = 1`; high confidence):
- **Enter (`enable != 0`):**
  - Sets `*(uint32_t *)(world + 0x7450) = 1`.
  - **`animate != 0`:** Sets `*(uint32_t *)(world + 0x7454) = 1` (opening), `*(float *)(world + 0x7458) = 1000.0f` (`0x140b7a164`), and `*(float *)(world + 0x7464) = 0.0f` (reversing smoothly if already mid-close `state == 2`).
  - **`animate == 0`:** Sets `*(uint32_t *)(world + 0x7454) = 0` (steady) and `*(float *)(world + 0x7464) = 1.0f`.
- **Exit (`enable == 0`):**
  - **`animate != 0` (when currently active):** Sets `*(uint32_t *)(world + 0x7454) = 2` (closing) and `*(float *)(world + 0x7458) = 1000.0f` (`FUN_1403ea100` clears `+0x7450 = 0` and resets `+0x744c = 1.0f` once the `1000` ms slide-out completes).
  - **`animate == 0`:** Stores `*(uint64_t *)(world + 0x744c) = 0x3f800000` (setting `+0x744c = 1.0f` and `+0x7450 = 0` in one 64-bit write), `*(uint32_t *)(world + 0x7454) = 0`, and `*(float *)(world + 0x7464) = 0.0f`.
  - Note: `FUN_1405ce500` also exits letterbox framing when the cinematic ends.

### 3. Rendering, FOV Compensation, & Subtitle/Skip-Prompt Gate (`FUN_1403ea100`, `FUN_1405d2cc0`)

1. **Aspect bars & FOV scale (`FUN_1403ea100`, `FUN_1405d2cc0`):** While `*(int *)(world + 0x7450) != 0`, `FUN_1403ea100` draws top/bottom or left/right black bars framing a `16:9` viewport (`0x140b79f38 = 1.7777778f`, `0x140b79e60 = 0.5625f`), enforcing minimum bar thickness of `5%` screen width (`0x140b79d80 = 0.05f`) or `8%` screen height (`0x140b79da0 = 0.08f`), and writes the viewport height ratio into `*(float *)(world + 0x744c)` so `FUN_1405d2cc0` scales camera FOV accordingly.
2. **Subtitle & skip-prompt visibility (`FUN_1403ea100`):** Both the [0x022A](0x022A-CinematicText.md) subtitle (`world + 0x7488`) and the Escape skip prompt (`world + 0x7490`) are only rendered while `*(int *)(world + 0x7450) != 0`.

## Second-reading verification

- **Confirmed:** S2C-only registration; 34-bit `{32, 1, 1}` wire layout (`FUN_140081510`); command kind `1` queueing; `FUN_1405ce730` equivalence to `GameLib.UIStartCinematics` / `UIExitCinematics`; `1000` ms slide animation and `FUN_1403ea100` `16:9` letterbox bars + FOV scale (`world + 0x744c`).
- **Corrected / completed:**
  1. Verified exact `.rdata` constants (`1000.0f`, `1.7777778f`, `0.5625f`, `0.05f`, `0.08f`) and documented the `*(uint64_t *)(world + 0x744c) = 0x3f800000` qword store (`+0x744c = 1.0f, +0x7450 = 0`) plus `world + 0x7450`'s role gating [0x022A](0x022A-CinematicText.md) subtitles and skip prompts.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 34-bit wire layout, `enable` / `animate` state transitions, `1000` ms slide duration, `16:9` aspect framing, FOV scale, and subtitle/skip-prompt gating.
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 558 (`0x022e`, `0x14006e59e..0x14006e5ca`).
- Capture verification is pending.
