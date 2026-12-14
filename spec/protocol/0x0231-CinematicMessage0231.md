---
opcode: 0x0231
name: CinematicMessage0231
direction: S2C
client_functions:
  read: FUN_140080bf0
  dispatcher: 0x1403eeafb
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405cf580, FUN_1407166b0, FUN_140783300, FUN_14057a830
status: derived
date: 2026-11-18
---

# 0x0231 CinematicMessage0231 (S2C)

Schedules cinematic timeline command kind `0x16` to change a world or cinematic actor unit's movement/posture mode (`unit_mode`) by dispatching `EntityCommand` `27` (`SetMode`).

**Where in the flow:** in world during cinematic setup or active playback—the runtime counterpart to [0x0228](0x0228-CinematicActor.md)'s initial `actor_mode` field (which also emits `EntityCommand` `27` `SetMode` at spawn). Strictly **S2C** (`FUN_14006c290` at `0x14006e910..0x14006e93c` registers struct size `0x0c`, `size = 0`, `write = 0`, `read = FUN_140080bf0`; world S2C jump-table slot `0x1403f1a84` dispatches to `0x1403eeafb..0x1403eeb02`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `unit_id` | Target world or cinematic actor unit ID (`+0x04`) |
| 2 | 32 | u32 | `unit_mode` | `EntityCommand` `27` (`SetMode`) value (`+0x08`): `0` = ground, `1` = swim/underwater, `2` = hover/water-surface, `3` = fly/airborne |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`). Total payload size is **96 bits** (12 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403eeafb..0x1403eeb02` -> `FUN_1405ccf20`)

`0x1403eeafb` writes `cmd.kind = 0x16` (`22`) and jumps into the shared 3-dword copy epilogue at `0x1403ee879..0x1403ee89c` (`cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = unit_id`, `cmd.u32_0c = unit_mode`), calling `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. `EntityCommand` `27` (`SetMode`) Dispatch (`FUN_1405cf580`, `FUN_1407166b0`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd67f..0x1405cd696`) calls `FUN_1405cf580(D, unit_id, unit_mode)` (high confidence):
1. Resolves `unit = FUN_1403d90d0(DAT_140c65898, unit_id)`. If `unit == NULL`, returns.
2. Allocates a 1-entry `EntityCommand` record (`FUN_14018c320(0, 0x48, 8)`) with `type = 27` (`0x1b` = `SetMode` / `CommandMode27` in [_STRUCTS.md](_STRUCTS.md)) and `cmd[2] = unit_mode`, then dispatches it via `FUN_14057a830(unit, &batch)`.
3. `FUN_1407166b0` constructs a `0x28`-byte `CommandMode27` controller (`FUN_140783300`) and installs it on movement channel `7` (`unit + 0x1088`), governing ground vs swim (`1`), hover/water-surface (`2`), and airborne/fly (`3`) animation/physics posture (matching `FUN_1405cb6b0` in [0x0228](0x0228-CinematicActor.md)).

## Second-reading verification

- **Confirmed:** S2C-only registration; 96-bit `{u32, u32, u32}` wire layout (`FUN_140080bf0`); shared epilogue jump to `0x1403ee879` queueing command kind `0x16`; 1-entry `EntityCommand` `0x1b` (`27`) dispatch via `FUN_14057a830`.
- **Corrected / completed:**
  1. Decompiled `FUN_1407166b0` (`0x1407166b0`), identifying `EntityCommand` `27` (`SetMode`, channel `7` at `unit + 0x1088`) and cross-referencing its `0..3` posture modes with [0x0228](0x0228-CinematicActor.md) (`FUN_1405cb6b0`) and [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and [_STRUCTS.md](_STRUCTS.md)):** 96-bit wire layout, `EntityCommand` `27` (`SetMode`) channel-7 installation, and `0..3` ground/swim/hover/airborne mode correspondence with `0x0228`.
- **Unproven from client binary alone:**
  1. Whether additional `unit_mode` integers beyond `0..3` are used in retail cutscenes (capture verification pending).

## Evidence

- Registry entry: opcode 561 (`0x0231`, `0x14006e910..0x14006e93c`).
- Capture verification is pending.
