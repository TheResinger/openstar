---
opcode: 0x0220
name: CinematicActorVisibility
direction: S2C
client_functions:
  read: FUN_140081c90
  dispatcher: 0x1403eeb83
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405cf640, FUN_1405cfa90, FUN_1405cce50, FUN_1405cd8e0, FUN_140482550, FUN_140459330, FUN_140625ad0
status: rig-verified
date: 2026-11-18
---

# 0x0220 CinematicActorVisibility (S2C)

Schedules cinematic timeline command kind `0x18` to control unit model opacity (`0.0f` vs `1.0f`) and overhead nameplate visibility during cinematics—either globally across non-cinematic player or non-player world units (`unit_id == 0`), on a client cinematic actor (`0x40000000` ID prefix), or on an individual server world unit.

**Where in the flow:** in world during cinematic setup or active playback (for example, hiding ambient creatures and other players at `timeline_offset_ms = 0`, or toggling a specific actor's visibility mid-scene). Strictly **S2C** (`FUN_14006c290` at `0x14006e972..0x14006e99e` registers struct size `0x10`, `size = 0`, `write = 0`, `read = FUN_140081c90`; world S2C jump-table slot `0x1403f1a40` dispatches to `0x1403eeb83..0x1403eeba5`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `unit_id` | Target unit ID (`+0x04`), or `0` to toggle global visibility for non-cinematic world units |
| 2 | 1 | u32 | `hide` | Visibility polarity (`+0x08`): `1` = hide (`opacity = 0.0f`), `0` = show (`opacity = 1.0f`); see Case 3 below for pre-camera whitelist nuance on world units |
| 3 | 1 | u32 | `players_only` | Scope selector when `unit_id == 0` (`+0x0c`): `1` = player units alone (`unit->kind == 0x14`, `D + 0x30`), `0` = **every** world unit, the players too (`D + 0x30` and `D + 0x2c`); ignored when `unit_id != 0` |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`). Total payload size is **66 bits** (8 bytes + 2 bits).

## Behaviour

### 1. Timeline Queueing (`0x1403eeb83..0x1403eeba5` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 0x18` (`24`), `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = unit_id`, `cmd.byte_0c = (hide == 1)`, `cmd.byte_0d = (players_only == 1)`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. Executor (`FUN_1405cd200` Case `0x18` -> `FUN_1405cf640`)

When `cmd.offset_ms` is reached, `FUN_1405cf640(D, &cmd)` (`0x1405cf640..0x1405cf835`) branches on `unit_id` and unit namespace (high confidence):

1. **Case 1 — `unit_id == 0` (global non-cinematic world-unit toggle, `0x1405cf661..0x1405cf7a4`):**
   - Clears the per-unit red-black tree at `D + 0xa0` (`FUN_1405cfa90`, count `D + 0xb0 = 0`).
   - **In both cases** `*(uint32_t *)(D + 0x30) = hide` first: the store at `0x1405cf662` stands before the branch on `players_only` (`0x1405cf665`).
   - **When `players_only == 0`:** Also sets `*(uint32_t *)(D + 0x2c) = hide`, then iterates all active units in `world + 0x6f30` and zeroes `*(uint64_t *)(unit + 0x36f8) = 0` on every non-cinematic (`(unit->id & 0xc0000000) != 0x40000000`), non-player (`*(int *)(unit + 0x80) != 0x14`) unit.
   - **When `players_only == 1`:** Sets `*(uint32_t *)(D + 0x30) = hide`, then iterates `world + 0x6f30` and zeroes `*(uint64_t *)(unit + 0x36f8) = 0` on every non-cinematic player unit (`*(int *)(unit + 0x80) == 0x14`).
2. **Case 2 — `unit_id != 0` and `(unit->id & 0xc0000000) == 0x40000000` (client cinematic actor, `0x1405cf7bb..0x1405cf7ca`):**
   - Resolves `unit = FUN_1403d90d0(*D, unit_id)` and writes `*(uint32_t *)(unit + 0x214) = hide` (`players_only` is unread).
3. **Case 3 — `unit_id != 0` and `(unit->id & 0xc0000000) != 0x40000000` (individual server world unit, `0x1405cf7cc..0x1405cf82a`):**
   - **`hide == 0`:** Clears `*(uint64_t *)(unit + 0x36f8) = 0` and removes `unit->id` from `D + 0xa0` (`FUN_1405cd8e0`).
   - **`hide == 1`:** Stores the currently active scripted camera pointer `*(uint64_t *)(*D + 0x08)` (`*(world + 0x71a8)`) into `*(uint64_t *)(unit + 0x36f8)` and inserts `unit->id` into `D + 0xa0` (`FUN_1405cce50`).

### 3. Per-Frame Opacity & Nameplate Evaluation (`FUN_140459330`, `FUN_140625ad0`)

`FUN_140459330` (`0x140459b02..0x140459bf4`, model opacity `model->vtable[0x98]`) and `FUN_140625ad0` (overhead unit UI / nameplate suppression) read these fields every frame (high confidence):

- **Cinematic actors (`unit + 0x214`):** Whenever `*(int *)(unit + 0x214) != 0` (`hide == 1`), `FUN_140459330` forces `opacity = 0.0f` even if no scripted camera is active; `hide == 0` leaves `opacity = 1.0f`.
- **World units during an active scripted camera (`active_camera = *(world + 0x71a8) != NULL` and `*(int *)(active_camera + 0x2b8) != 0`):**
  Let `global_hide = (*(int *)(unit + 0x80) == 0x14) ? *(int *)(D + 0x30) : *(int *)(D + 0x2c)`.
  1. If `global_hide != 0` and `FUN_140482550(D, unit->id) == 0` (`unit->id` is **not** in `D + 0xa0`), `opacity = 0.0f` (hidden).
  2. Otherwise, if `*(void **)(unit + 0x36f8) == active_camera`, `opacity = 0.0f` (hidden for the lifetime of `active_camera`).
  3. Otherwise, `opacity = 1.0f` (visible).
  - **Dual role of `hide == 1` on world units:** When `active_camera != NULL`, `{unit_id, hide = 1, _}` sets `unit + 0x36f8 = active_camera`, hiding that unit under `active_camera` while `global_hide == 0`. Conversely, if `{0, 1, _}` sets `global_hide = 1` **before** a scripted camera is spawned (`*(world + 0x71a8) == NULL`) and `{unit_id, 1, _}` runs while `*(world + 0x71a8) == NULL`, `unit->id` is inserted into `D + 0xa0` (`FUN_140482550 == 1`) with `unit + 0x36f8 == NULL != active_camera`, whitelisting `unit_id` so it stays visible once `active_camera` starts.
- **Reset:** Both `D + 0x2c`/`+0x30` and `D + 0xa0` are cleared on [0x0232](0x0232-CinematicNotify.md) start (`FUN_1405cd990`) and cinematic end (`FUN_1405ce500`).

## Second-reading verification

- **Confirmed:** S2C-only registration; 66-bit `{32, 32, 1, 1}` wire layout (`FUN_140081c90`); command kind `0x18` queueing into `FUN_1405cf640`; global (`unit_id == 0`) vs per-unit (`unit_id != 0`) split, `0x40000000` actor check (`unit + 0x214`), `D + 0x2c` / `D + 0x30` player vs non-player flags (`kind == 0x14`), and `D + 0xa0` red-black tree.
- **Corrected / completed:**
  1. **Proved exact boolean polarity (`1` = hide, `0` = show):** The earlier draft left the visual polarity of `flag_a` (`hide`) and `flag_b` (`players_only`) open. Disassembling `FUN_140459330` (`0x140459b02..0x140459b6d`) and decompiling `FUN_140482550` / `FUN_140625ad0` proves `unit + 0x214 != 0`, `D + 0x2c != 0`, `D + 0x30 != 0`, and `unit + 0x36f8 == active_camera` all force `opacity = 0.0f` (hidden), and `players_only == 1` selects `unit->kind == 0x14` (player units).
  2. Documented the interaction between `D + 0xa0` (`FUN_140482550`) and `unit + 0x36f8 == active_camera` (`0x140459b31..0x140459b45`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 66-bit wire layout, `hide` and `players_only` polarities, `0x40000000` cinematic-actor `unit + 0x214` path, `D + 0x2c` / `D + 0x30` / `D + 0xa0` / `unit + 0x36f8` world-unit logic, and per-frame opacity + nameplate gating.
- **Unproven from client binary alone:**
  1. Whether retail server scripts intentionally used pre-camera `{unit_id, 1, 0}` after `{0, 1, 0}` to whitelist specific world NPCs during `global_hide`, or always spawned dedicated `0x40000000` cinematic actors via [0x0228](0x0228-CinematicActor.md) (capture verification pending).

## Evidence

- Registry entry: opcode 544 (`0x0220`, `0x14006e972..0x14006e99e`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
