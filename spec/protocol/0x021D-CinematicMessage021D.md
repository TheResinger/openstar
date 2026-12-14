---
opcode: 0x021D
name: CinematicMessage021D
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: 0x1403eea8a
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405cf080, FUN_1405cae70, FUN_1405b32e0, FUN_1400b6120, FUN_1403d90d0, FUN_1403d9590
status: derived
date: 2026-11-18
---

# 0x021D CinematicMessage021D (S2C)

Schedules cinematic timeline command kind `0x13` to despawn and untrack a client-local cinematic actor unit previously created by [0x0228](0x0228-CinematicActor.md).

**Where in the flow:** in world during cinematic setup or active playback, paired with [0x0228](0x0228-CinematicActor.md) (which spawns and registers the actor in `D + 0x238`). Strictly **S2C** (`FUN_14006c290` at `0x14006e87d..0x14006e8a9` registers struct size `0x08`, `size = 0`, `write = 0`, `read = FUN_14007a040`; world S2C jump-table slot `0x1403f1a34` dispatches to `0x1403eea8a..0x1403eea9c`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `actor_unit_id` | Client cinematic actor unit ID (`+0x04`, matching [0x0228](0x0228-CinematicActor.md) field `actor_unit_id`, keyed in `D + 0x238`) |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`). Total payload size is **64 bits** (8 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403eea8a..0x1403eea9c` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 0x13` (`19`), `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = actor_unit_id`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)` (adding `*(int *)(D + 0x54)` to `cmd.offset_ms`, inserting into `D + 0x80` / `*(D + 0x88)`, and draining immediately via `FUN_1405cd070` if `*(D + 0x18) != 0`).

### 2. Actor Removal and World Unit Destruction (`FUN_1405cf080` -> `FUN_1405cae70`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd648..0x1405cd65a`) calls `FUN_1405cf080(D, actor_unit_id)` (high confidence):
1. Looks up `actor_unit_id` in the director's actor hash table `D + 0x238` via `FUN_1405b32e0`. If no entry exists (unknown ID, server-spawned non-cinematic unit, or already removed), `FUN_1405cf080` returns cleanly without touching world units.
2. Otherwise calls `FUN_1405cae70(actor_node)`:
   - Removes `(actor_unit_id -> actor_node)` from `D + 0x238` (`FUN_1400b6120`).
   - Resolves `unit = FUN_1403d90d0(DAT_140c65898, actor_unit_id)` and, if still present in the world unit table, destroys it via `FUN_1403d9590(DAT_140c65898, unit)`.
   - Unlinks `actor_node` from the pending-model-load list at `D + 0x260` (`node + 0x20..0x28`, if the actor's `.m3` had not yet finished loading—which can unblock deferred [0x0210](0x0210-CinematicTimelineReady.md) readiness) and from the active cinematic actor list at `D + 0x230` (`node + 0x10..0x18`), then frees the `0x30`-byte `actor_node` (`FUN_14018b350`).

All remaining `D + 0x230` actors not explicitly removed by `0x021D` are destroyed through the same `FUN_1405cae70` helper when `FUN_1405ccb20` runs on cinematic end (`FUN_1405ce500`) or restart ([0x0232](0x0232-CinematicNotify.md)).

## Second-reading verification

- **Confirmed:** S2C-only registration; 64-bit `{u32, u32}` reader `FUN_14007a040`; command kind `0x13` queueing; `FUN_1405cf080` -> `FUN_1405cae70` lookup in `D + 0x238` and world unit destruction via `FUN_1403d9590`; pairing with [0x0228](0x0228-CinematicActor.md).
- **Corrected / completed:**
  1. Aligned `actor_unit_id` cross-reference with [0x0228](0x0228-CinematicActor.md) wire offset `+0x08` (`actor_node + 0x0c`, correcting the earlier draft's swapped `+0x08`/`+0x0c` labeling in `0x0228`).
  2. Documented the `D + 0x260` pending-load unlink in `FUN_1405cae70` and safe no-op behaviour when `actor_unit_id` is absent from `D + 0x238`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 64-bit wire layout, `D + 0x238` lookup guard, world unit destruction (`FUN_1403d9590`), and list unlinking (`D + 0x260`, `D + 0x230`).
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 541 (`0x021d`, `0x14006e87d..0x14006e8a9`).
- Capture verification is pending.
