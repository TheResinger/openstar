---
opcode: 0x0223
name: CinematicMessage0223
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: 0x1403ee953
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1403eb690, FUN_1403e59a0, FUN_1401c2f20
status: derived
date: 2026-11-18
---

# 0x0223 CinematicMessage0223 (S2C)

Schedules cinematic timeline command kind `0x0e` to stop an active `FullScreenEffect.tbl` overlay (`FUN_1403eb690`) and remove its ID from the cinematic director's active effect list (`D + 0x60`).

**Where in the flow:** in world during cinematic setup or active playback, paired with [0x021A](0x021A-CinematicMessage021A.md) (command kind `0x0d`, start full-screen effect). Strictly **S2C** (`FUN_14006c290` at `0x14006e757..0x14006e783` registers struct size `0x08`, `size = 0`, `write = 0`, `read = FUN_14007a040`; world S2C jump-table slot `0x1403f1a4c` dispatches to `0x1403ee953..0x1403ee965`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `full_screen_effect_id` | `FullScreenEffect.tbl` row ID to stop (`+0x00`); **precedes `timeline_offset_ms` on the wire**, matching [0x021A](0x021A-CinematicMessage021A.md) |
| 1 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x04`), swapped into `cmd.offset_ms` (`+0x04`) before `FUN_1405ccf20` |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`). Total payload size is **64 bits** (8 bytes).

## Behaviour

### 1. Word Swap and Timeline Queueing (`0x1403ee953..0x1403ee965` -> `FUN_1405ccf20`)

Matching [0x021A](0x021A-CinematicMessage021A.md), `full_screen_effect_id` arrives in wire word 0 (`msg + 0x00`) and `timeline_offset_ms` in wire word 1 (`msg + 0x04`). The world handler swaps them into `cmd.kind = 0x0e` (`14`), `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = full_screen_effect_id`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. Command Execution (`FUN_1405cd200` Case `0x0e`, `0x1405cd568..0x1405cd5c6`)

When `cmd.offset_ms` is reached (high confidence):
1. **Stops the overlay (`FUN_1403eb690`):** Calls `FUN_1403eb690(*D, full_screen_effect_id, 0, 0)`, which searches `world + 0x73c0` for an active entry with `node->id == full_screen_effect_id` (`+0xb8`) and `node->unit_id == 0` (`+0xbc`):
   - If the overlay has a loaded `.m3` model (`*(node + 0x10) != NULL`) that supports stop animation sequence `0xa5` (`(*model + 0xf8)(model, 0xa5) != 0`), triggers sequence `0xa5` (`(*model + 0xc0)(model, 0xa5, 0, 0, 1.0f)`) and sets `*(uint32_t *)(node + 0x20) = 3` (fading out / stopping).
   - Otherwise unlinks `node` immediately from `world + 0x73c0` and destroys it via `FUN_1403e59a0`.
   - If no matching overlay is active, `FUN_1403eb690` is a safe no-op.
2. **Removes ID from director cleanup list (`D + 0x60`):** Scans the dynamic `u32` array at `D + 0x60` for the first element equal to `full_screen_effect_id` and removes that element via `FUN_1401c2f20(D + 0x60, idx, 1)`.

## Second-reading verification

- **Confirmed:** S2C-only registration; 64-bit `{u32, u32}` reader `FUN_14007a040`; reversed wire order (`effect_id` before `timeline_offset_ms`) swapped into command kind `0x0e`; `FUN_1403eb690` stop call and `D + 0x60` removal (`FUN_1401c2f20`); pairing with [0x021A](0x021A-CinematicMessage021A.md).
- **Corrected / completed:**
  1. Documented the `.m3` sequence `0xa5` graceful fade-out (`state = 3`) vs immediate `FUN_1403e59a0` teardown inside `FUN_1403eb690`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 64-bit wire layout, reversed `(full_screen_effect_id, timeline_offset_ms)` order, `FUN_1403eb690` stop logic, and `D + 0x60` untrack.
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 547 (`0x0223`, `0x14006e757..0x14006e783`).
- Capture verification is pending.
