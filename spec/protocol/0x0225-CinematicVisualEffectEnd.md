---
opcode: 0x0225
name: CinematicVisualEffectEnd
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: 0x1403eea46
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_140578050, FUN_14071a150, FUN_1405cc090, FUN_1405cc920
status: rig-verified
date: 2026-11-18
---

# 0x0225 CinematicVisualEffectEnd (S2C)

Schedules cinematic timeline command kind `0x11` to stop a visual-effect instance (`FUN_140578050`) previously spawned by [0x021C](0x021C-CinematicVisualEffect.md).

**Where in the flow:** in world during cinematic setup or active playback, paired with [0x021C](0x021C-CinematicVisualEffect.md) (command kind `0x0f`, spawn tracked visual effect). Strictly **S2C** (`FUN_14006c290` at `0x14006e7ea..0x14006e816` registers struct size `0x08`, `size = 0`, `write = 0`, `read = FUN_14007a040`; world S2C jump-table slot `0x1403f1a54` dispatches to `0x1403eea46..0x1403eea58`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `instance_id` | Client visual-effect instance handle (`+0x04`, matching [0x021C](0x021C-CinematicVisualEffect.md) `instance_id`) |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`). Total payload size is **64 bits** (8 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403eea46..0x1403eea58` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 0x11` (`17`), `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = instance_id`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. Visual Effect Stop and Director Cleanup (`FUN_140578050`, `FUN_14071a150`, `FUN_1405cc090`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd5f9..0x1405cd615`) calls `FUN_140578050(DAT_140c65b78, instance_id, 0)` directly on the global visual-effect manager (`DAT_140c65b78 != NULL`; high confidence):
1. **Active VFX instance:** Searches active visual effects in `DAT_140c65b78` for `*(uint32_t *)(vfx + 0xd8) == instance_id`. When found, calls `(*vfx + 0x20)(vfx, 0)` (graceful stop, playing `VisualEffect.soundEventIdStop` / fade-out). When the VFX finishes stopping (`FUN_14071a150`), it pushes `instance_id` onto `D + 0x2e8`, which `FUN_1405cc090` drains on the next tick via `FUN_1405cc920` to remove the `D + 0x280` / `D + 0x278` tracking node.
2. **Deferred / pending VFX:** If `instance_id` has not yet instantiated an active VFX (e.g. attached to a unit whose `.m3` model is still loading), `FUN_140578050` removes any matching pending entry from `unit + 0x598` or `DAT_140c65b78 + 0x08` (any leftover `D + 0x278` wrapper is cleaned up on cinematic reset `FUN_1405ccb20`).

## Second-reading verification

- **Confirmed:** S2C-only registration; 64-bit `{u32, u32}` reader `FUN_14007a040`; command kind `0x11` queueing; direct call to `FUN_140578050(DAT_140c65b78, instance_id, 0)` paired with [0x021C](0x021C-CinematicVisualEffect.md).
- **Corrected / completed:**
  1. Connected `instance_id` (`vfx + 0xd8`) to the corrected `instance_id` field (`+0x04`) of [0x021C](0x021C-CinematicVisualEffect.md) and traced how `FUN_14071a150` -> `D + 0x2e8` -> `FUN_1405cc090` -> `FUN_1405cc920` reconciles the director's `D + 0x280` / `D + 0x278` tracking structures after `FUN_140578050` stops the live VFX.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 64-bit wire layout, `FUN_140578050` active and pending VFX cancellation, and `D + 0x2e8` deferred wrapper cleanup.
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 549 (`0x0225`, `0x14006e7ea..0x14006e816`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
