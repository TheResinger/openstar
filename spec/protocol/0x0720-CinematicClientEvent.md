---
opcode: 0x0720
name: CinematicClientEvent
direction: C2S
client_functions:
  size: FUN_14007cde0
  write: FUN_14007cdf0
  send: FUN_14050bd70, FUN_1405cd990, FUN_1405ce500, FUN_1405d3270, FUN_1405d3310, FUN_14062b9f0, FUN_14062cc70, FUN_14062cd90, FUN_14062cf20
  uses: FUN_140336470, FUN_1403f4900, FUN_1404d8a90, FUN_1403b6de0
status: derived
date: 2026-11-18
---

# 0x0720 CinematicClientEvent (C2S)

Reports cinematic session and scripted-camera lifecycle state transitions (`0` accepted/ready, `1` cinematic ended/skipped, `2` camera created, `3` camera destroyed, `4` camera exit cover opaque awaiting [0x021F](0x021F-CinematicMessage021F.md)) from the client to the server.

**Where in the flow:** in world, sent on world channel selector `3` (`FUN_1403f4900`) across the cinematic lifecycle initiated by S2C [0x0232](0x0232-CinematicNotify.md) and scripted-camera phases bracketed by S2C [0x0218](0x0218-CinematicTransition.md). Strictly **C2S** (`FUN_14006c290` at `0x14006d1e1..0x14006d20c` registers struct size `0x08`, `size = FUN_14007cde0`, `write = FUN_14007cdf0`, `read = 0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `event_code` | Cinematic / scripted-camera lifecycle state `0..4` (`+0x00`; see sender table below) |
| 1 | 1 | bool | `flag` | Boolean flag (`+0x04`, serialized as `*(int32_t *)(msg + 0x04) != 0` at `0x14007cea6..0x14007ceae`): echoes `((flags & 8) != 0)` from [0x0218](0x0218-CinematicTransition.md) on `event_code == 2` (and on synthesized `2`/`4`/`3` teardown sends in `FUN_1405ce500`), else `0` |

Types: `u8` = 8-bit unsigned integer (inline bit-packer / `FUN_140336470(..., 8)`); `bool` = 1-bit boolean (`FUN_140336470(..., 1)`). Total payload size is **9 bits** (`FUN_14007cde0` adds `9`; 8-byte native struct).

## Behaviour

### 1. Exhaustive Client Sender Inventory (12 Send Sites Across 9 Functions)

Exhaustive instruction and sender scans (`InsGrep` for `0x720`, `senders-world.tsv`) establish every client send site across `WildStar64.exe` (high confidence):

| `event_code` | Meaning | Normal Senders & `flag` | Uncreated-Camera Teardown Synthesis (`FUN_1405ce500`, `*(*D + 8) == 0`) |
|---:|---|---|---|
| `0` | **Cinematic accepted / Play** | `FUN_1405cd990` (`0x1405cdaac`, auto-sent when [0x0232](0x0232-CinematicNotify.md) `(flags & 1) != 0 && (flags & 4) != 0`) and `FUN_14050bd70` (`0x14050bde8`, global Lua C-function `Cinematics_Play` called from `Cinematics.lua:67` when `(flags & 4) == 0`); clears `D + 0x78 = 0`, `flag = 0`. (`Cinematics_Cancel` `FUN_14050a350` sends nothing.) | Not synthesized. |
| `1` | **Cinematic ended (natural, scheduled, or player Escape skip)** | `FUN_1405ce500` (`0x1405ce717`, gated on `*(int *)(D + 0x18) != 0`): reached from `0x0232` scheduled kind `0`, `duration_ms` timer `FUN_1405cd150`, Escape key `FUN_1404d8a90` in `skip_mode == 2`, or world teardown `FUN_1403b6de0` in `skip_mode == 2`; clears `D + 0x14 = 0`, sets `D + 0x78 = 1`, sends `{1, 0}`. | Sent last (`0x1405ce717`, `flag = 0`) after camera cleanup. |
| `2` | **Scripted camera created** | `FUN_14062cd90` (`0x14062ce5f`, [0x0218](0x0218-CinematicTransition.md) kind `3` when `(flags & 1) != 0`); `flag = (flags & 8) != 0`. | When no scripted camera exists (`*(*D + 8) == 0`), `FUN_1405ce500` pops `D + 0x88` until the **first** queued kind `3` node and sends `{2, (flags & 8) != 0}` (`0x1405ce61c`). |
| `4` | **Camera exit cover opaque (awaiting [0x021F](0x021F-CinematicMessage021F.md))** | `FUN_1405d3270` (`0x1405d32ef`, `exit_fade_out_ms` done with `exit_hold_ms == 0`) and `FUN_1405d3310` (`0x1405d334d`, `exit_hold_ms` done) during exit (`camera + 0x2b0 != 0`) in mode `2` (black) or `3` (white) when `(camera + 0x2ac & 4) != 0`: sets `camera + 0x2b4 = 1`, sends `{4, 0}`. | Immediately follows `0x1405ce61c` at `0x1405ce647` if that kind `3` node also has `(flags & 4) != 0`, overwriting only byte `+0x00 = 4` (retaining `flag = (flags & 8) != 0`). |
| `3` | **Scripted camera destroyed** | `FUN_14062cf20` (`0x14062d01b`, `0x0218` kind `4`, `FUN_1405ce500`, Escape in `skip_mode == 1`, or `FUN_1403b6de0` when `exit_transition_type == 0`), `FUN_14062cc70` (`0x14062cd58`, camera reset from `FUN_1405cd990` on a new `0x0232` when `exit_transition_type == 0`), and `FUN_14062b9f0` (`0x14062bb56`, per-frame camera tick after `exit_transition_type` `1`/`2`/`3` finishes setting `camera + 0x2a8 = 1`); `flag = 0`. | Immediately follows `0x1405ce61c` (and optional `0x1405ce647`) at `0x1405ce662`, overwriting byte `+0x00 = 3` (`flag = (flags & 8) != 0`), then frees **all** remaining nodes in `D + 0x88` (`0x1405ce667..0x1405ce6ab`). |

### 2. Ordering of `{3, 0}` vs `{1, 0}` at Cinematic End or Skip (`FUN_1405ce500`)

- Player Escape skip in `skip_mode == 2` (`FUN_1404d8a90` -> `FUN_1405ce500`) emits `{1, 0}` identically to a natural end; **`event_code == 4` is never a player skip** (high confidence).
- Inside `FUN_1405ce500`, `FUN_14062cf20(*D)` runs at `0x1405ce6d5` **before** `{1, 0}` is sent at `0x1405ce717` (high confidence):
  - **`exit_transition_type == 0` (or uncreated camera with queued kind `3`):** `{3, ...}` is sent synchronously **before** `{1, 0}`.
  - **`exit_transition_type` in `{1, 2, 3}` on an active camera:** `FUN_14062cf20` starts the asynchronous return transition (`FUN_1405d31f0`) and returns `0`, so **`{1, 0}` is sent first**, followed asynchronously by `{4, 0}` (if mode `2`/`3` and `flags & 4`, awaiting S2C `0x021F`) and finally **`{3, 0}`** from `FUN_14062b9f0` (`0x14062bb56`) when the transition completes.

## Second-reading verification

- **Confirmed:** C2S-only registration; 9-bit `{8-bit event_code, 1-bit flag}` layout (`FUN_14007cdf0`); codes `0..4`; `Cinematics_Play` (`FUN_14050bd70`) and `FUN_1405cd990` auto-play; and `FUN_1405ce500`'s single-stack-slot reuse of `flag` across synthesized `2` -> optional `4` -> `3`.
- **Corrected / completed:**
  1. Added `size = FUN_14007cde0` and completed the full 12-site, 9-function sender inventory — distinguishing `FUN_14062b9f0` (`0x14062bb56`, post-transition camera tick) from `FUN_14062cc70` (`0x14062cd58`, `0x0232` session-reset camera teardown).
  2. Proved from `FUN_1405ce500`, `FUN_1404d8a90`, `FUN_1405d3270`, and `FUN_1405d3310` the exact lifecycle semantics and frame ordering of all five event codes (`0..4`), (`4` = midpoint exit cover hold awaiting `0x021F`, `1` = end/skip) and noting that `FUN_1405ce500`'s uncreated-camera loop synthesizes `2`/`4`/`3` only for the **first** queued kind `3` node before draining the rest of `D + 0x88`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `Cinematics.lua`):** 9-bit wire layout, all 12 send sites across 9 functions, exact meanings of `event_code` `0..4`, and `{3}` vs `{1}` ordering for `exit_transition_type == 0` vs `1..3`.
- **Unproven from client binary alone:**
  1. Server-side behaviour gated on echoed `flag = (flags & 8) != 0` in `event_code == 2` (live capture verification pending).

## Evidence

- Registry entry: opcode 1824 (`0x0720`, `0x14006d1e1..0x14006d20c`).
- Capture verification is pending.
