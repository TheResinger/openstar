---
opcode: 0x0230
name: CinematicMessage0230
direction: S2C
client_functions:
  read: FUN_140081b60
  dispatcher: 0x1403eeaa1
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405cf120, FUN_140715350, FUN_14057a830
status: rig-verified
date: 2026-11-18
---

# 0x0230 CinematicMessage0230 (S2C)

Schedules cinematic timeline command kind `0x14` to snap a world or cinematic actor unit's yaw heading to `yaw_rad` (with `pitch = 0`, `roll = 0`, `blend_time = 0`) by dispatching `EntityCommand` `14` (`SetRotation`).

**Where in the flow:** in world during cinematic setup (`timeline_offset_ms = 0`, setting initial facing on a [0x0228](0x0228-CinematicActor.md) actor) or mid-playback. Strictly **S2C** (`FUN_14006c290` at `0x14006e8ae..0x14006e8da` registers struct size `0x0c`, `size = 0`, `write = 0`, `read = FUN_140081b60`; world S2C jump-table slot `0x1403f1a80` dispatches to `0x1403eeaa1..0x1403eeabd`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `unit_id` | Target world or cinematic actor unit ID (`+0x04`) |
| 2 | 32 | f32 | `yaw_rad` | Target unit yaw angle in radians (`+0x08`), normalized into `[-π, +π]` via `atan2f(sinf(yaw_rad), cosf(yaw_rad))` |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`), `f32` = IEEE-754 single-precision float (`FUN_14006c200`). Total payload size is **96 bits** (12 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403eeaa1..0x1403eeabd` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 0x14` (`20`), `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = unit_id`, `cmd.f32_0c = yaw_rad`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. `EntityCommand` `14` (`SetRotation`) Dispatch (`FUN_1405cf120`, `FUN_140715350`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd65b..0x1405cd669`) calls `FUN_1405cf120(D, &cmd)` (high confidence):
1. Resolves `unit = FUN_1403d90d0(DAT_140c65898, unit_id)`. If `unit == NULL`, returns.
2. Normalizes `yaw_rad` into `[-π, +π]` by evaluating `yaw = atan2f(sinf(yaw_rad), cosf(yaw_rad))` (`FUN_1408fe3d0`, `FUN_1408fc950`, `FUN_1408fd190`), evaluates `pitch = asinf(clamp(0.0f, -1.0f, 1.0f)) = 0.0f` (`FUN_1408fcf3c`), and sets `roll = 0.0f`.
3. Allocates a 1-entry `EntityCommand` record (`FUN_14018c320(0, 0x48, 8)`) with `type = 14` (`0x0e` = `SetRotation` / `CommandRotation14` in [_STRUCTS.md](_STRUCTS.md)), `angles = {yaw, 0.0f, 0.0f}`, `blend_time = 0`, and dispatches it to `unit` via `FUN_14057a830` -> `FUN_140715350` (rotation channel `1`, `unit + 0x1058`).

## Second-reading verification

- **Confirmed:** S2C-only registration; 96-bit `{u32, u32, f32}` wire layout (`FUN_140081b60`); command kind `0x14` queueing; radian `sinf`/`cosf`/`atan2f` normalization in `FUN_1405cf120`; 1-entry `EntityCommand` `0x0e` (`SetRotation`) dispatch via `FUN_14057a830`.
- **Corrected / completed:**
  1. Decompiled `FUN_140715350` (`0x140715350`), confirming `EntityCommand` `14` (`SetRotation`, rotation channel `1` at `unit + 0x1058`) applies `{yaw, pitch = 0.0f, roll = 0.0f}` with `blend_time = 0`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and [_STRUCTS.md](_STRUCTS.md)):** 96-bit wire layout, radian `yaw_rad` normalization, and `EntityCommand` `14` (`SetRotation`) execution.
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 560 (`0x0230`, `0x14006e8ae..0x14006e8da`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
