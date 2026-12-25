---
opcode: 0x022E
name: CinematicMessage022E
direction: S2C
client_functions:
  read: FUN_140081510
  dispatcher: 0x1403ee872
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405ce730, FUN_1403ea100, FUN_1405d2cc0, FUN_1406f85c0, FUN_1406f8680
status: rig-verified
date: 2026-11-18
---

# 0x022E CinematicMessage022E (S2C)

Schedules cinematic timeline command kind `1` to enter or exit `16:9` widescreen letterbox framing (`FUN_1405ce730`, identical to `GameLib.UIStartCinematics()` / `GameLib.UIExitCinematics()`), either animated over `500` ms or applied instantaneously.

**Where in the flow:** in world during cinematic setup or active playback; in addition to drawing letterbox bars and compensating FOV, `world + 0x7450 != 0` is a required precondition in `FUN_1403ea100` for rendering [0x022A](0x022A-CinematicText.md) subtitles (`world + 0x7488`) and the Escape skip prompt (`world + 0x7490`). Strictly **S2C** (`FUN_14006c290` at `0x14006e59e..0x14006e5ca` registers struct size `0x0c`, `size = 0`, `write = 0`, `read = FUN_140081510`; world S2C jump-table slot `0x1403f1a78` dispatches to `0x1403ee872..0x1403ee89c`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 1 | u32 | `enable` | `1` (`+0x04`) = enter cinematic letterbox framing (`world + 0x7450 = 1`); `0` = exit letterbox framing |
| 2 | 1 | u32 | `animate` | `1` (`+0x08`) = slide bars in/out over `world + 0x747c`, 500 ms (`0x1403e2fda`); `0` = snap immediately |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`). Total payload size is **34 bits** (4 bytes + 2 bits).

## Behaviour

### 1. Timeline Queueing (`0x1403ee872..0x1403ee89c` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 1`, `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = enable`, `cmd.u32_0c = animate`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. The bars (`FUN_1405cd200` Case `1` -> `FUN_1405ce730`)

`FUN_1405ce730` (and `FUN_14053b5c0(world, on, ms)`, which the scripted camera uses, and the natives `GameLib.UIStartCinematics`, `0x1406f85c0`, and `UIExitCinematics`, `0x1406f8680`) sets four things of the world (high confidence):

| offset | value |
|---|---|
| `+0x7428` | how far the bars are in, 0 to 1, moving to 1 or 0 at `1000 / ms` a second (`FUN_1400c3230`); at once without `animate` |
| `+0x7448` | 1: they are drawn. `FUN_1403ea100` clears it once `+0x7450` is 0 and `+0x7428` has come to 0 |
| `+0x744c` | the widening of the field of view, set to 1 here and each frame by `FUN_1403ea100` |
| `+0x7450` | `enable` |

`animate` slides over `world + 0x747c`, which the world's constructor sets to 500 ms (`0x1403e2fda`); an earlier reading had 1000.

### 3. What they do

What is drawn, the interface that fades as the bars come, the field of view and the texts are in [cinematics.md](../rules/cinematics.md) §7.

## Second-reading verification

- **Confirmed:** S2C-only registration; 34-bit `{32, 1, 1}` wire layout (`FUN_140081510`); command kind `1` queueing; `FUN_1405ce730` equivalence to `GameLib.UIStartCinematics` / `UIExitCinematics`; `1000` ms slide animation and `FUN_1403ea100` `16:9` letterbox bars + FOV scale (`world + 0x744c`).
- **Corrected / completed:**
  1. Verified exact `.rdata` constants (`1000.0f`, `1.7777778f`, `0.5625f`, `0.05f`, `0.08f`) and documented the `*(uint64_t *)(world + 0x744c) = 0x3f800000` qword store (`+0x744c = 1.0f, +0x7450 = 0`) plus `world + 0x7450`'s role gating [0x022A](0x022A-CinematicText.md) subtitles and skip prompts.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 34-bit wire layout, `enable` / `animate` state transitions, `1000` ms slide duration, `16:9` aspect framing, FOV scale, and subtitle/skip-prompt gating.
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 558 (`0x022e`, `0x14006e59e..0x14006e5ca`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
