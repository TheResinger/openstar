---
opcode: 0x0228
name: CinematicActor
direction: S2C
client_functions:
  read: FUN_140081a50
  dispatcher: 0x1403eea74
  handler: FUN_1405ce040
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405cefb0, FUN_1405caf20, FUN_1405cb6b0, FUN_1404835c0, FUN_1403d9760, FUN_140456960, FUN_140470650, FUN_140467990
status: rig-verified
date: 2026-11-18
---

# 0x0228 CinematicActor (S2C)

Schedules cinematic timeline command kind `0x12` to spawn a client-local cinematic actor unit—either from a `Creature2.tbl` template (`actor_flags & 1 == 0`) or cloned from the local player character (`actor_flags & 1 == 1`)—and register it in the cinematic director (`D + 0x238`).

**Where in the flow:** in world during cinematic setup (`timeline_offset_ms = 0`, where pending `.m3` loads on `D + 0x260` hold [0x0210](0x0210-CinematicTimelineReady.md) readiness) or mid-playback, paired with [0x021D](0x021D-CinematicMessage021D.md) (despawn actor). Strictly **S2C** (`FUN_14006c290` at `0x14006e84c..0x14006e878` registers struct size `0x30`, `size = 0`, `write = 0`, `read = FUN_140081a50`; world S2C jump-table slot `0x1403f1a60` dispatches to `0x1403eea74..0x1403eea85` -> `FUN_1405ce040`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 16 | u16 | `actor_flags` | Spawn/visual bitmask (`+0x04`): bit `0` (`0x01`) = clone local player (`1`) vs `Creature2` (`0`); bit `1` (`0x02`) -> `unit + 0x1b0 = 1` (**PROVISIONAL**: does not fade in); bit `2` (`0x04`) -> `unit + 0x1b1 = 1`: goes at once instead of fading out over `GameFormula` 485 (`0x1404552e1`); bit `3` (`0x08`) = unsheathe weapons (`0` = sheathed, `1` = unsheathed via `FUN_140470650`); bits `4..15` unread |
| 2 | 16 | i16 | `height_offset` | Metres (`+0x06`, sign-extended via `MOVSX`); negated and stored at `unit + 0xcd8`, which `FUN_140467990` adds to the `y` (`0x140467ce2..0x140467cf0`) of the bounding sphere it gives the actor's costume (`vtable + 0x38`). It neither moves nor turns the actor. Seen live: 10 on ships and other big models, 0 on the player's double. What the costume uses the sphere for was not read (**PROVISIONAL**: the light it samples) |
| 3 | 32 | u32 | `actor_unit_id` | Client cinematic actor unit ID (`+0x08`); must use top-2-bit prefix `0x40000000` (`0x40000000..0x7fffffff`) for downstream actor checks (`0x0211`, `0x021E`, `0x0220`, `CinematicRace.tbl`, `unit + 0xcd8`), keyed in `D + 0x238` |
| 4 | 32 | u32 | `creature2_id` | `Creature2.tbl` row ID (`+0x0c`), resolved via `FUN_1404835c0(DAT_140c65918, creature2_id)` when `(actor_flags & 1) == 0` |
| 5 | 32 | u32 | `actor_mode` | Initial unit movement/posture mode (`+0x10`, `EntityCommand` 27 `SetMode`: `0` ground, `1` swim, `2` hover/water-surface, `3` airborne/skip terrain snap `FUN_1405cb6b0`) |
| 6 | 32 | f32 | `x` | World X spawn coordinate (`+0x14`) |
| 7 | 32 | f32 | `y` | World Y spawn coordinate (`+0x18`) |
| 8 | 32 | f32 | `z` | World Z spawn coordinate (`+0x1c`; adjusted by `FUN_1405cb6b0` when `actor_mode != 3`) |
| 9 | 64 | u64 | `world_prop_guid` | Optional 64-bit world static-prop key (`+0x20`, `FUN_14006c120(..., 0x40)`); copied on the creature branch into `unit + 0x1708` (`*(world + 0x7248)` prop override) |
| 10 | 32 | u32 | `world_prop_id` | Optional 32-bit world static-prop sub-ID (`+0x28`); copied on the creature branch into `unit + 0x1710` / `unit + 0x172c` when `world_prop_guid != 0 \|\| world_prop_id != 0` |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090`), `u16`/`i16` = 16-bit integer (`FUN_14006bff0`), `u64` = 64-bit unsigned integer (`FUN_14006c120`), `f32` = IEEE-754 single-precision float (`FUN_14006c200`). Total payload size is **352 bits** (44 bytes).

## Behaviour

### 1. Packing & Timeline Queueing (`FUN_1405ce040`)

`FUN_1405ce040(D, msg)` packs command kind `0x12` (`18`) with `cmd.offset_ms = timeline_offset_ms`, `cmd.u16_08 = actor_flags`, `cmd.vec3_0c = {x, y, z}` (preserving `{x, y, z}` component order), `cmd.u32_18 = actor_unit_id` (`msg + 0x08`), `cmd.u32_1c = creature2_id` (`msg + 0x0c`), `cmd.u32_20 = actor_mode`, `cmd.u64_28 = world_prop_guid`, `cmd.u32_30 = world_prop_id`, and `cmd.f32_34 = -(float)(int16_t)height_offset` (`XORPS 0x140b7b530`), then calls `FUN_1405ccf20(D, &cmd)` (high confidence).

### 2. Actor Spawn & Registration (`FUN_1405cefb0` -> `FUN_1405caf20` -> `FUN_1403d9760`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd636..0x1405cd644`) calls `FUN_1405cefb0(D, &cmd)` (high confidence):
1. Allocates a `0x30`-byte `actor_node` (`+0x00 = D`, `+0x08 = creature2_id`, `+0x0c = actor_unit_id`) and allocates a 3-command initial `EntityCommand` batch (`2 SetPosition {x, y, z}`, `26 SetStateDefault {1}`, `27 SetMode {actor_mode}`).
2. **Creature actor (`(actor_flags & 1) == 0`):**
   - Unless `actor_mode == 3` (airborne), resolves `Creature2` cache entry `FUN_1404835c0(DAT_140c65918, creature2_id)` and runs `FUN_1405cb6b0` to snap `z` / surface posture against terrain and water.
   - Builds a `0x120`-byte spawn descriptor (`kind = 0`) with `id = actor_unit_id`, `creature2_id`, `flags_0x80 = ((actor_flags & 0xfe) << 5) | 1`, random display/outfit selections from `Creature2` (`+0x15c` / `+0x160`), and—if `world_prop_guid != 0 || world_prop_id != 0`—sets `has_prop_0xf0 = 1`, `prop_guid_0xf8 = world_prop_guid`, `prop_id_0x100 = world_prop_id` (bound in `FUN_140456960` onto `*(world + 0x7248)->vtable[0x138/0x140]`), then spawns the unit via `FUN_1403d9760` -> `FUN_140456960`.
   - Note: if a `0x40000000` creature actor has no `Creature2` model info, `FUN_140466ec0` falls back to `CinematicRace.tbl` keyed by `(D->cinematic_id_0x14, unit->race_id, unit->sex)` (see [0x0232](0x0232-CinematicNotify.md)).
3. **Player-clone actor (`(actor_flags & 1) != 0`):**
   - Unless `actor_mode == 3`, runs `FUN_1405cb6b0` (`0x5200` when `actor_mode == 2`, else `0x4200`).
   - Builds a `0x120`-byte spawn descriptor (`kind = 0x14`) cloning `local_player = *(world + 0x78)`: name/title (`+0x10`, `+0x90`), race (`+0xd8`), gender (`+0x34`), class (`+0xdc`), guild/appearance (`+0x1a0`, `+0x1a8`), costume/bone customization, and up to `0x48` (`72`) item visual slots (`+0xcc0`), then spawns via `FUN_1403d9760`.
4. **Common post-spawn initialization (`LAB_1405cb3fd`, both branches):**
   - If `unit->model_0x16e8 == NULL` (still streaming), links `actor_node` into `D + 0x260` so [0x0210](0x0210-CinematicTimelineReady.md) waits for model readiness (`FUN_1405cc090` unlinks it once `unit->model_0x16e8 != NULL`).
   - Calls `FUN_140470650(unit, (actor_flags & 8) == 0, 1)` (sheathes weapons unless `actor_flags & 8` is set).
   - Stores `-(float)height_offset` at `*(float *)(unit + 0xcd8)` (added to the height of the bounding sphere in `FUN_140467990` for `(unit->id & 0xc0000000) == 0x40000000` units).
   - If the director is still in pre-start hold/readiness (`D + 0x24 != 0 || D + 0x1c != 0 || D + 0x1f0 != 0`), increments `*(int *)(unit + 0x1338)` and hides `unit->model_0x16e8` (`vtable[0x188]`) until `FUN_1405cca00` sets `D + 0x7c = 1`.
   - Links `actor_node` into `D + 0x230` and inserts `(actor_unit_id -> actor_node)` into `D + 0x238` (`FUN_1405cfaf0`; `FUN_140456960` rejects duplicate `actor_unit_id` values with `0x80004005`).

## Second-reading verification

- **Confirmed:** S2C-only registration; 352-bit wire widths (`32, 16, 16, 32, 32, 32, f32, f32, f32, 64, 32`); command kind `0x12` queueing; `actor_flags & 1` creature vs player-clone split; `D + 0x230` / `D + 0x238` / `D + 0x260` tracking and [0x021D](0x021D-CinematicMessage021D.md) pairing.
- **Corrected / completed:**
  1. **Fixed swapped `actor_unit_id` (`+0x08`) and `creature2_id` (`+0x0c`):** The earlier draft had wire `+0x08` labeled `creature_or_template_id` and `+0x0c` labeled `actor_unit_id`. Tracing `FUN_1405ce040` (`msg + 0x08 -> cmd + 0x18`, `msg + 0x0c -> cmd + 0x1c`) into `FUN_1405caf20` (`cmd + 0x18 -> actor_node + 0x0c = spawned unit ID & D + 0x238 key`; `cmd + 0x1c -> actor_node + 0x08 = FUN_1404835c0 Creature2 ID`) proves **`msg + 0x08` is `actor_unit_id`** and **`msg + 0x0c` is `creature2_id`**.
  2. **Traced `unit + 0xcd8` (`height_offset`, `+0x06`; an earlier reading took it for a yaw):** `LAB_1405cb3fd` executes on **both** the creature and player-clone branches (not player-clone only), and `FUN_140467990` adds `*(float *)(unit + 0xcd8)` to a `y`, not to an angle.
  3. **Fixed float vector order & resolved `actor_mode`, `actor_flags` bits `1..3`, and `world_prop_guid` / `world_prop_id`:** Confirmed `{x, y, z}` order is preserved, identified `EntityCommand` 27 `SetMode` (`actor_mode`), `FUN_140470650` weapon sheathe (`actor_flags & 8`), and `FUN_140456960` `*(world + 0x7248)` world static-prop override binding (`+0x20` `u64`, `+0x28` `u32`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `Creature2.tbl`):** Exact 352-bit wire layout, corrected `+0x08` (`actor_unit_id`) vs `+0x0c` (`creature2_id`) ordering, creature vs player-clone spawn descriptors, `actor_mode`, `actor_flags` bits `0..3`, and `*(world + 0x7248)` prop-override binding.
- **Unproven from client binary alone:**
  1. What the costume uses the sphere that `height_offset` lowers for.

## Evidence

- Registry entry: opcode 552 (`0x0228`, `0x14006e84c..0x14006e878`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
