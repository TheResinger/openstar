---
opcode: 0x0226
name: CinematicMessage0226
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: 0x1403eec72
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405cd990, FUN_1405ce500
status: derived
date: 2026-11-18
---

# 0x0226 CinematicMessage0226 (S2C)

Schedules cinematic timeline command kind `0x20` to rebase the director's relative timestamp accumulator (`D + 0x54`) to the elapsed playback time at execution, so subsequently received cinematic commands specify offsets relative to this checkpoint rather than the original `0x0210` start time.

**Where in the flow:** in world during multi-stage or interactive cinematics where follow-up command batches are streamed after playback has already begun. Strictly **S2C** (`FUN_14006c290` at `0x14006eac9..0x14006eaf5` registers struct size `0x04`, `size = 0`, `write = 0`, `read = FUN_14007ab50`; world S2C jump-table slot `0x1403f1a58` dispatches to `0x1403eec72..0x1403eec7e`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`). Total payload size is **32 bits** (4 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403eec72..0x1403eec7e` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 0x20` (`32`), `cmd.offset_ms = timeline_offset_ms`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)` (note that `0x0226`'s own `timeline_offset_ms` is shifted by whatever `*(int *)(D + 0x54)` value was already in effect when `0x0226` arrived).

### 2. Rebasing `D + 0x54` (`FUN_1405cd200` Case `0x20`, `0x1405cd7fa..0x1405cd815`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` executes:
```c
*(int *)(D + 0x54) = DAT_140c636a8 - *(int *)(D + 0x18);
```
where `DAT_140c636a8` is the current client millisecond tick (`now_ms`) and `*(int *)(D + 0x18)` is the timeline start timestamp set by `FUN_1405cca00` on [0x0210](0x0210-CinematicTimelineReady.md) (high confidence):
- Every subsequent `FUN_1405ccf20(D, &next_cmd)` call adds `*(int *)(D + 0x54)` to `next_cmd.offset_ms` before inserting into `D + 0x88` (including `0x0232` end commands when `(flags & 1) == 0`).
- Commands **already** queued in `D + 0x88` are unaffected because their `offset_ms` values were already converted on insertion.
- **Pre-start caveat:** Executing `0x0226` while `*(D + 0x18) == 0` (e.g. inside a [0x0222](0x0222-CinematicMessage0222.md) pre-start hold drain before `FUN_1405cca00` anchors `D + 0x18`) would store raw `DAT_140c636a8` into `D + 0x54`, so `0x0226` is only meaningful once `*(D + 0x18) != 0`.
- `D + 0x54` is reset to `0` on [0x0232](0x0232-CinematicNotify.md) start (`FUN_1405cd990`) and cinematic end (`FUN_1405ce500`).

## Second-reading verification

- **Confirmed:** S2C-only registration; 32-bit `u32` reader `FUN_14007ab50`; command kind `0x20` queueing; exact `*(D + 0x54) = DAT_140c636a8 - *(D + 0x18)` assignment and `FUN_1405ccf20` offset addition on subsequent commands.
- **Corrected / completed:**
  1. Verified instruction-level assembly at `0x1405cd7fa..0x1405cd815` and documented the `*(D + 0x18) != 0` active-timeline requirement and `0x0232` / `FUN_1405ce500` reset points.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 32-bit wire layout, `D + 0x54` elapsed-time rebase formula, and `FUN_1405ccf20` consumption.
- **Unproven from client binary alone:**
  1. Which retail multi-stage cinematics emit `0x0226` in practice (capture verification pending).

## Evidence

- Registry entry: opcode 550 (`0x0226`, `0x14006eac9..0x14006eaf5`).
- Capture verification is pending.
