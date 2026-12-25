---
opcode: 0x022B
name: CinematicMessage022B
direction: S2C
client_functions:
  read: FUN_14007c340
  dispatcher: 0x1403eec2a
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_140467f50, FUN_140476a20, FUN_140477460
status: rig-verified
date: 2026-11-18
---

# 0x022B CinematicMessage022B (S2C)

Schedules cinematic timeline command kind `0x1c` to toggle whether unit `.m3` models may fire ambient model sound events and distance-gated model-attachment visual triggers while a scripted cinematic camera is active (`D + 0x34`).

**Where in the flow:** in world during cinematic setup or active playback (for example, muting distracting ambient creature/player `.m3` model noises and proximity attachment triggers during dialogue). Strictly **S2C** (`FUN_14006c290` at `0x14006ea36..0x14006ea62` registers struct size `0x08`, `size = 0`, `write = 0`, `read = FUN_14007c340`; world S2C jump-table slot `0x1403f1a6c` dispatches to `0x1403eec2a..0x1403eec3e`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 1 | u32 | `allow_unit_ambient_effects` | When `0` (`+0x04`), sets `D + 0x34 = 1` to suppress unit `.m3` model sound/attachment callbacks under scripted cameras; when `1`, sets `D + 0x34 = 0` to allow them (default) |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`). Total payload size is **33 bits** (4 bytes + 1 bit).

## Behaviour

### 1. Timeline Queueing (`0x1403eec2a..0x1403eec3e` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 0x1c` (`28`), `cmd.offset_ms = timeline_offset_ms`, `cmd.byte_08 = (allow_unit_ambient_effects == 1)`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. Inverting into `D + 0x34` (`FUN_1405cd200` Case `0x1c`, `0x1405cd7b1..0x1405cd7cb`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` writes the logical inverse into `D + 0x34`:
```c
*(uint32_t *)(D + 0x34) = (cmd.byte_08 == 0);
```
- Wire `allow_unit_ambient_effects = 0` -> `D + 0x34 = 1` (suppress).
- Wire `allow_unit_ambient_effects = 1` -> `D + 0x34 = 0` (allow; matches constructor `FUN_1405cbae0`, [0x0232](0x0232-CinematicNotify.md) reset, and `FUN_1405ce500` teardown).

### 3. Unit `.m3` Model Callback Suppression (`FUN_140467f50`, `FUN_140476a20`, `FUN_140477460`)

Cross-referencing `D + 0x34` across `WildStar64.exe` identifies two sole readers, both registered as `.m3` model event hooks when unit models are initialized in `FUN_140467f50` (high confidence):
1. **`FUN_140476a20` (`.m3` model sound-event callback, slot `0x19` via `vtable[0x150]`):** Before playing a unit model's embedded sound event (`FUN_140476ae0` -> `FUN_140712ab0`), checks whether a scripted camera is active (`*(world + 0x71a8) != NULL && *(int *)(camera + 0x2b8) != 0`) and `*(int *)(D + 0x34) != 0`; if so, returns `0` immediately without playing the sound.
2. **`FUN_140477460` (`.m3` model attachment/event gate callback via `vtable[0x3c8]`):** Performs the identical `*(world + 0x71a8) != NULL && *(camera + 0x2b8) != 0 && *(int *)(D + 0x34) != 0` check before evaluating camera-distance-gated model attachment triggers (`FUN_14034cc10`), returning `0` when suppressed.

## Second-reading verification

- **Confirmed:** S2C-only registration; 33-bit `{32, 1}` reader `FUN_14007c340`; command kind `0x1c` queueing; inverted boolean store `*(D + 0x34) = (flag == 0)`.
- **Corrected / completed:**
  1. Resolved the meaning of `D + 0x34` (left unknown in the earlier draft) by tracing both readers in `WildStar64.exe`: `FUN_140476a20` (`.m3` model sound-event callback) and `FUN_140477460` (`.m3` model attachment gate), both registered in `FUN_140467f50` and gated on active scripted camera `camera + 0x2b8 != 0`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 33-bit wire layout, `0` = suppress / `1` = allow polarity, `D + 0x34` state lifecycle, and both `.m3` unit model callback readers (`FUN_140476a20`, `FUN_140477460`).
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 555 (`0x022b`, `0x14006ea36..0x14006ea62`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
