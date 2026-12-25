---
opcode: 0x0211
name: CinematicMessage0211
direction: S2C
client_functions:
  read: FUN_14007fef0
  dispatcher: 0x1403eebf0
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1403d90d0, FUN_1403e85d0, FUN_1405b4f50, FUN_140459330, FUN_140579980, FUN_140601260
status: rig-verified
date: 2026-11-18
---

# 0x0211 CinematicMessage0211 (S2C)

Schedules cinematic timeline command kind `0x1a` to attach a client-local cinematic actor unit's 3D model (`unit_id` prefix `0x40000000`) to an `.m3` attachment/bone ID on a parent unit (`parent_unit_id`), or detach it when `parent_unit_id == 0`.

**Where in the flow:** in world during cinematic setup or active playback, paired with [0x021E](0x021E-CinematicMessage021E.md) (which detaches the actor by setting `parent_unit_id = 0` via command kind `0x1b`). Strictly **S2C** (`FUN_14006c290` at `0x14006e9d4..0x14006ea00` registers struct size `0x10`, `size = 0`, `write = 0`, `read = FUN_14007fef0`; world S2C jump-table slot `0x1403f1a04` dispatches to `0x1403eebf0..0x1403eec0e`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `actor_unit_id` | Target client-local cinematic actor unit ID (`+0x04`); executor requires `(unit->id & 0xc0000000) == 0x40000000` |
| 2 | 32 | u32 | `parent_unit_id` | Parent world or cinematic unit ID (`+0x08`) to attach `actor_unit_id` onto (`0` detaches, matching `0x021E`) |
| 3 | 32 | u32 | `attachment_id` | `.m3` model attachment / bone point ID on `parent_unit_id`'s model (`+0x0c`); must be non-zero and present on the parent model when attaching |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`). Total payload size is **128 bits** (16 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403eebf0..0x1403eec0e` -> `FUN_1405ccf20`)

The world handler builds a command record on the stack with `cmd.kind = 0x1a` (`26`), `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = actor_unit_id`, `cmd.u32_0c = parent_unit_id`, `cmd.u32_10 = attachment_id`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)` (high confidence):
- If the timeline has already started (`*(D + 0x18) != 0`) and `now_ms - *(D + 0x18) >= timeline_offset_ms`, `FUN_1405ccf20` executes `FUN_1405cd200` immediately.
- Otherwise it inserts `cmd` into the min-heap at `D + 0x240` (`FUN_1405d1940`).

### 2. Command Execution (`FUN_1405cd200` Case `0x1a`, `0x1405cd6ea..0x1405cd750`)

When `timeline_offset_ms` is reached (high confidence):
1. Resolves `unit = FUN_1403d90d0(world, actor_unit_id)`. If `unit == NULL`, returns.
2. Enforces **`(*(uint32_t *)(unit + 0x08) & 0xc0000000) == 0x40000000`**: only client-local cinematic actor units (spawned with the `0x40000000` ID namespace, e.g. via [0x0228](0x0228-CinematicActor.md)) are modified; server-spawned world units are ignored.
3. Compares `*(uint32_t *)(unit + 0xf30) != parent_unit_id`:
   - If different, writes:
     - `*(uint32_t *)(unit + 0xf30) = parent_unit_id`
     - `*(uint32_t *)(unit + 0xf34) = attachment_id`
     - `*(uint32_t *)(unit + 0xf38) = 1` (dirty flag)
   - **Idempotence / re-attachment quirk:** Because `FUN_1405cd200` guards the write on `*(unit + 0xf30) != parent_unit_id`, sending a second `0x0211` with the **same** `parent_unit_id` and a different `attachment_id` is a no-op unless the actor is detached first (via [0x021E](0x021E-CinematicMessage021E.md) or `parent_unit_id = 0`).

### 3. Parent Linking and `.m3` Model Attachment (`FUN_1405b4f50`, `FUN_140459330`)

Downstream per-frame unit maintenance consumes `+0xf30..+0xf38` in two stages (high confidence):
1. **Parent pointer & child-list resolution (`FUN_1403e85d0` -> `FUN_1405b4f50`, `0x1405b4f6f..0x1405b5059`):**
   - Resolves `parent = FUN_1403d90d0(world, *(uint32_t *)(unit + 0xf30))` (or `NULL` if `+0xf30 == 0`).
   - If `parent != *(unit + 0xf00)`, unlinks `unit` from the old parent's child list (`old_parent + 0xf08`), sets `*(unit + 0xf00) = parent`, and appends `unit` to `parent + 0xf08`.
2. **Scene-graph `.m3` attachment (`FUN_140459330`, `0x1404593d9..0x1404594b4`):**
   - Runs when `unit->model_0x16e8 != NULL` and `*(int *)(unit + 0xf38) != 0`:
   - **Attach (`*(unit + 0xf30) != 0`):** Requires `attachment_id != 0`, `parent = *(unit + 0xf00) != NULL`, `parent_model = *(parent + 0x16e8) != NULL`, and `(*parent_model + 0x350)(parent_model, attachment_id) != 0` (verifies `attachment_id` exists on `parent_model` — the same `.m3` bone/attachment query used for bone IDs `0x27`/`0x60` in `FUN_14062b9f0`). Resets `unit->model` local transform to identity `0x140c78390` (`vtable + 0x48`), detaches any prior parent (`vtable + 0x3a8`), attaches `unit->model` onto `parent_model` at `attachment_id` via `(*parent_model + 0x380)(parent_model, attachment_id, unit->model)` (the same scene-graph attach vfunc used for mount/vehicle seat attachment at `0x140459559`), clears `*(unit + 0xf38) = 0`, and refreshes attached visuals/missiles (`FUN_140579980`, `FUN_140601260`). If `parent_model` is not yet loaded or lacks `attachment_id`, `+0xf38` stays `1` so attachment retries on subsequent frames.
   - **Detach (`*(unit + 0xf30) == 0`):** Calls `(*unit_model + 0x3a8)(unit_model)` to detach, restores `unit_model`'s world transform from `(*(unit + 0x16f0))->vtable[0x38]()`, clears `*(unit + 0xf38) = 0`, and refreshes visuals (`FUN_140579980`, `FUN_140601260`).

## Second-reading verification

- **Confirmed:** S2C-only registration; 128-bit `{u32, u32, u32, u32}` wire layout (`FUN_14007fef0`); command kind `0x1a` queueing (`FUN_1405ccf20`); `(unit->id & 0xc0000000) == 0x40000000` cinematic-actor filter; `+0xf30`/`+0xf34`/`+0xf38` writes and same-parent `attachment_id` update quirk.
- **Corrected / completed:**
  1. Resolved all three unnamed fields (`actor_unit_id`, `parent_unit_id`, `attachment_id`) by tracing `+0xf30..+0xf38` through `FUN_1405b4f50` (parent unit lookup into `unit + 0xf00` / `parent + 0xf08`) and `FUN_140459330` (`parent_model->vtable[0x350]` attachment check and `parent_model->vtable[0x380]` `.m3` scene-graph attachment).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 128-bit wire layout, `0x40000000` cinematic-actor ID mask, parent unit resolution (`FUN_1405b4f50`), `.m3` attachment-point ID semantics (`FUN_140459330`), and `0x021E` pairing.
- **Unproven from client binary alone:**
  1. Which specific `.m3` attachment IDs retail encounter/cutscene scripts pass most commonly (capture verification pending).

## Evidence

- Registry entry: opcode 529 (`0x0211`, `0x14006e9d4..0x14006ea00`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
