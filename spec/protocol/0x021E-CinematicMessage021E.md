---
opcode: 0x021E
name: CinematicMessage021E
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: 0x1403eec13
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1403d90d0, FUN_1405b4f50, FUN_140459330, FUN_140579980, FUN_140601260
status: derived
date: 2026-11-18
---

# 0x021E CinematicMessage021E (S2C)

Schedules cinematic timeline command kind `0x1b` to detach a client-local cinematic actor unit (`0x40000000` ID prefix) from any parent `.m3` bone/attachment point previously bound via [0x0211](0x0211-CinematicMessage0211.md).

**Where in the flow:** in world during cinematic setup or active playback, paired with [0x0211](0x0211-CinematicMessage0211.md) (command kind `0x1a`, attach actor to parent bone). Strictly **S2C** (`FUN_14006c290` at `0x14006ea05..0x14006ea31` registers struct size `0x08`, `size = 0`, `write = 0`, `read = FUN_14007a040`; world S2C jump-table slot `0x1403f1a38` dispatches to `0x1403eec13..0x1403eec25`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `actor_unit_id` | Target client-local cinematic actor unit ID (`+0x04`); executor requires `(unit->id & 0xc0000000) == 0x40000000` |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`). Total payload size is **64 bits** (8 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403eec13..0x1403eec25` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 0x1b` (`27`), `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = actor_unit_id`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. Command Execution (`FUN_1405cd200` Case `0x1b`, `0x1405cd751..0x1405cd7b0`)

When `cmd.offset_ms` is reached (high confidence):
1. Resolves `unit = FUN_1403d90d0(*D, actor_unit_id)`. If `unit == NULL`, returns.
2. Enforces **`(*(uint32_t *)(unit + 0x08) & 0xc0000000) == 0x40000000`**: only client-local cinematic actor units are affected; server-spawned world units are ignored.
3. Checks `*(uint32_t *)(unit + 0xf30) != 0` (currently attached to a parent unit):
   - Clears `*(uint64_t *)(unit + 0xf30) = 0` (`parent_unit_id = 0` at `+0xf30`, `attachment_id = 0` at `+0xf34`).
   - Sets `*(uint32_t *)(unit + 0xf38) = 1` (attachment dirty flag).
   - If `*(uint32_t *)(unit + 0xf30)` is already `0`, does nothing.

### 3. Downstream Unlink and `.m3` Scene-Graph Detach (`FUN_1405b4f50`, `FUN_140459330`)

Per-frame unit maintenance consumes the dirty detach state in two steps (high confidence):
1. `FUN_1405b4f50` (`0x1405b4f6f..0x1405b5059`, called from `FUN_1403e85d0`): sees `*(unit + 0xf30) == 0`, removes `unit` from the old parent's child list (`old_parent + 0xf08`), and zeroes `*(unit + 0xf00) = NULL`.
2. `FUN_140459330` (`0x140459475..0x1404594b4`): when `unit->model_0x16e8 != NULL` and `*(unit + 0xf38) != 0` with `*(unit + 0xf30) == 0`, calls `(*unit_model + 0x3a8)(unit_model)` to detach from the parent `.m3` model, restores `unit_model`'s world transform from `(*(unit + 0x16f0))->vtable[0x38]()`, zeroes `*(unit + 0xf38) = 0`, and refreshes attached visuals and missiles (`FUN_140579980`, `FUN_140601260`).

## Second-reading verification

- **Confirmed:** S2C-only registration; 64-bit `{u32, u32}` reader `FUN_14007a040`; command kind `0x1b` queueing; `(unit->id & 0xc0000000) == 0x40000000` guard; clearing `+0xf30`/`+0xf34` and setting `+0xf38 = 1` as the detach counterpart to [0x0211](0x0211-CinematicMessage0211.md).
- **Corrected / completed:**
  1. Traced `+0xf30..+0xf38` through `FUN_1405b4f50` (parent child-list unlink) and `FUN_140459330` (`unit_model->vtable[0x3a8]` `.m3` scene-graph detach and world-transform restoration), proving exact detach semantics.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 64-bit wire layout, `0x40000000` cinematic-actor guard, `+0xf30..+0xf38` state transition, and `.m3` detach behaviour.
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 542 (`0x021e`, `0x14006ea05..0x14006ea31`).
- Capture verification is pending.
