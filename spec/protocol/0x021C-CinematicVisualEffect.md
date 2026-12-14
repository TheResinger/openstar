---
opcode: 0x021C
name: CinematicVisualEffect
direction: S2C
client_functions:
  read: FUN_1400818e0
  dispatcher: 0x1403eea07
  handler: FUN_1405cde10
  uses: FUN_1405ccf20, FUN_140248f00, FUN_1405cf8e0, FUN_1405cd200, FUN_1405ce9b0, FUN_1405cb870, FUN_1405ce970, FUN_140577660, FUN_1405cc9a0, FUN_1405cc920, FUN_14071a150
status: derived
date: 2026-11-18
---

# 0x021C CinematicVisualEffect (S2C)

Preloads any sound events referenced by a `VisualEffect.tbl` row (`1000` ms ahead of schedule) and queues cinematic timeline command kind `0x0f` to spawn that visual effect—either attached to `unit_id` or at world coordinates `(x, y, z)`—under a caller-assigned `instance_id`.

**Where in the flow:** in world during cinematic setup or active playback, paired with [0x0225](0x0225-CinematicVisualEffectEnd.md) (which stops the visual effect by `instance_id` via command kind `0x11`). Strictly **S2C** (`FUN_14006c290` at `0x14006e788..0x14006e7b4` registers struct size `0x20`, `size = 0`, `write = 0`, `read = FUN_1400818e0`; world S2C jump-table slot `0x1403f1a30` dispatches to `0x1403eea07..0x1403eea18` -> `FUN_1405cde10`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `instance_id` | Client visual-effect instance handle (`+0x04`); keyed in `D + 0x280` and `DAT_140c65b78` (`+0xd8`), stopped by [0x0225](0x0225-CinematicVisualEffectEnd.md) |
| 2 | 17 | u32 | `visual_effect_id` | `VisualEffect.tbl` row ID (`+0x08`, `FUN_14006c090(..., 0x11)`) |
| 3 | 32 | u32 | `unit_id` | Target world or cinematic unit ID (`+0x0c`); when `0`, spawns a world-space effect at `(x, y, z)` |
| 4 | 32 | f32 | `x` | World X coordinate (`+0x10`) used when `unit_id == 0` |
| 5 | 32 | f32 | `y` | World Y coordinate (`+0x14`) used when `unit_id == 0` |
| 6 | 32 | f32 | `z` | World Z coordinate (`+0x18`) used when `unit_id == 0` |
| 7 | 1 | u32 | `remove_on_camera_end` | When `1` (`+0x1c`), `FUN_1405cc9a0` destroys this visual effect as soon as the active scripted camera ends, even if the overall cinematic timeline is still running |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`), `f32` = IEEE-754 single-precision float (`FUN_14006c200`). Total payload size is **210 bits** (26 bytes + 2 bits).

## Behaviour

### 1. Timeline Queueing and Early Sound Preload (`FUN_1405cde10`)

On arrival, `FUN_1405cde10(D, msg)` performs two actions (high confidence):
1. **Queues command kind `0x0f` (`15`):** Packs `cmd.kind = 0x0f`, `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = instance_id`, `cmd.u32_0c = visual_effect_id`, `cmd.u32_10 = unit_id`, `cmd.vec3_14 = {x, y, z}` (the SSE `UNPCKLPS`/`SHUFPS` sequence preserves exact `{x, y, z}` component order), and `cmd.byte_20 = (remove_on_camera_end == 1)`, then calls `FUN_1405ccf20(D, &cmd)`.
2. **Preloads `VisualEffect.tbl` audio 1000 ms early:** Calls `row = FUN_140248f00(visual_effect_id)` (`VisualEffect.tbl`, record size `0xa0`) and inspects all seven sound columns: `soundEventId00..soundEventId05` (`row + 0x5c..+0x70`) and `soundEventIdStop` (`row + 0x8c`). For each non-zero sound event ID:
   - Computes `preload_ms = max((int)timeline_offset_ms - 1000, 0)`.
   - If `preload_ms == 0`, calls `FUN_1405cf8e0(D, sound_id)` immediately (appending the sound object to `D + 0x308`, where [0x0210](0x0210-CinematicTimelineReady.md) waits for `(*sound + 0x20)() != 0` before starting playback).
   - If `preload_ms > 0`, queues internal command kind `0x22` (`34`) at `preload_ms` to run `FUN_1405cf8e0(D, sound_id)`.

### 2. Visual Effect Creation (`FUN_1405ce9b0` -> `FUN_1405cb870` -> `FUN_140577660`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd5cf..0x1405cd5dd`) calls `FUN_1405ce9b0(D, &cmd)` (high confidence):
1. Allocates a `0x28`-byte node (`{director = D, instance_id = cmd.u32_08, remove_on_camera_end = cmd.byte_20, prev = 0, next = 0}`) and calls `FUN_1405cb870`.
2. **Pre-start hold unit hide (`FUN_1405ce970`):** If `unit_id != 0` and the pre-start hold flag `*(int *)(D + 0x1c) != 0` (from [0x0222](0x0222-CinematicMessage0222.md)) is active, `FUN_1405ce970(D, unit_id)` increments `*(int *)(unit + 0x1338)`, notifies `unit->model_0x16e8->vtable[0x188](model, 1)`, and appends `unit_id` to `D + 0x268` so `D + 0x7c = 1` unhides it when [0x0210](0x0210-CinematicTimelineReady.md) activates the timeline.
3. **VFX manager spawn (`FUN_140577660`):** `FUN_1405cb870` builds a `0x58`-byte VFX spawn descriptor with:
   - `desc + 0x00` = `instance_id` (`u32`)
   - `desc + 0x04` = `unit_id` (`u32`)
   - `desc + 0x08` = `visual_effect_id` (`u32`)
   - `desc + 0x0c` = `0` (secondary `VisualEffect` ID unused)
   - `desc + 0x10` = `0` (`Spell4Visual` ID unused)
   - `desc + 0x38..+0x40` = `{x, y, z}` (`3 x f32`)
   - `desc + 0x54` = `1.0f` (`scale`)
   `FUN_140577660(DAT_140c65b78, &desc)` rejects duplicate `instance_id` values already active in `DAT_140c65b78`. When `unit_id == 0`, it places `{x, y, z}` into the world transform matrix (`[RSP + 0xa0..0xa8]`) and spawns immediately via `FUN_1405787d0`. When `unit_id != 0`, it attaches to `unit` (`unit + 0x11e0..0x11e8`, queueing on `unit + 0x598` if the unit's `.m3` model is still loading).
4. On success (`>= 0`), `FUN_1405ce9b0` links the node into `D + 0x278` and inserts `(instance_id -> node)` into `D + 0x280` (`FUN_1405cfba0`).

### 3. Camera-End Removal, Natural Expiry, and Explicit Stop

- **`remove_on_camera_end == 1` (`FUN_1405cc9a0`):** When a scripted camera finishes while `*(D + 0x18) != 0` (timeline active), `FUN_1405cc9a0` walks `D + 0x278` and calls `FUN_1405cc920` (-> `FUN_140578050(DAT_140c65b78, instance_id, 0)`) on every node with `*(int *)(node + 0x0c) != 0`, leaving `remove_on_camera_end == 0` effects running (if `*(D + 0x18) == 0`, `FUN_1405cc9a0` tears down all `D + 0x278` effects via `FUN_1405ccb20`).
- **Natural completion (`FUN_14071a150`):** When a visual effect finishes its authored duration, `FUN_14071a150` appends `instance_id` (`vfx + 0xd8`) to `D + 0x2e8`, which `FUN_1405cc090` drains each tick via `FUN_1405cc920` to free the `D + 0x280` / `D + 0x278` tracking node.
- **Explicit / teardown stop:** [0x0225](0x0225-CinematicVisualEffectEnd.md) calls `FUN_140578050(DAT_140c65b78, instance_id, 0)` directly; `FUN_1405ccb20` destroys all remaining `D + 0x278` nodes on cinematic end or reset.

## Second-reading verification

- **Confirmed:** S2C-only registration; 210-bit wire widths (`32, 32, 17, 32, f32, f32, f32, 1`); `VisualEffect.tbl` lookup (`FUN_140248f00`) and 1000 ms sound preload via kind `0x22` (`FUN_1405cf8e0`); `D + 0x278` / `D + 0x280` tracking and [0x0225](0x0225-CinematicVisualEffectEnd.md) pairing.
- **Corrected / completed:**
  1. **Fixed misidentified fields 1 and 3 (`msg + 0x04` and `msg + 0x0c`):** The earlier draft guessed `msg + 0x04` was a `Spell4Visual.tbl` ID and `msg + 0x0c` was a secondary `VisualEffect.tbl` ID. Disassembling `FUN_1405cb870` (`0x1405cb870..0x1405cb8f0`) and `FUN_140577660` (`0x140577660..0x140577916`) proves `msg + 0x04` is **`instance_id`** (`desc + 0x00`, `node + 0x08`, `D + 0x280` key) and `msg + 0x0c` is **`unit_id`** (`desc + 0x04`), while `desc + 0x0c` (secondary `VisualEffect`) and `desc + 0x10` (`Spell4Visual`) are hardcoded to `0`.
  2. **Fixed float vector order:** The SSE unpack/shuffle in `FUN_1405cde10` preserves `{x, y, z}` (`+0x10, +0x14, +0x18`) in exact component order rather than swapping `y` and `z`.
  3. **Resolved the trailing 1-bit flag (`remove_on_camera_end`):** Traced `node + 0x0c` to `FUN_1405cc9a0` -> `FUN_1405cc920`, which selectively tears down `node + 0x0c != 0` effects when the scripted camera ends.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `VisualEffect.tbl`):** Exact 210-bit wire layout, `instance_id` / `visual_effect_id` / `unit_id` / `(x, y, z)` / `remove_on_camera_end` semantics, 1000 ms sound preload across `soundEventId00..05` and `soundEventIdStop`, and pre-start hold unit hiding.
- **Unproven from client binary alone:**
  1. Server handle-allocation convention for `instance_id` (capture verification pending).

## Evidence

- Registry entry: opcode 540 (`0x021c`, `0x14006e788..0x14006e7b4`).
- Capture verification is pending.
