---
opcode: 0x021B
name: CinematicMessage021B
direction: S2C
client_functions:
  read: FUN_1400819b0
  dispatcher: 0x1403eea1d
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405ceae0, FUN_1405cb9e0, FUN_140600e10, FUN_140237680, FUN_140619900, FUN_14061a840, FUN_140619bb0, FUN_1405cc090, FUN_1405cb900
status: derived
date: 2026-11-18
---

# 0x021B CinematicMessage021B (S2C)

Schedules cinematic timeline command kind `0x10` to spawn a tracked `Spell4ClientMissile.tbl` projectile or beam effect between `source_unit_id` and `target_unit_id` under a caller-assigned `instance_id`.

**Where in the flow:** in world during cinematic setup or active playback, paired with [0x0224](0x0224-CinematicMessage0224.md) (which stops a tracked cinematic missile by `instance_id` via command kind `0x1d`). Strictly **S2C** (`FUN_14006c290` at `0x14006e7b9..0x14006e7e5` registers struct size `0x14`, `size = 0`, `write = 0`, `read = FUN_1400819b0`; world S2C jump-table slot `0x1403f1a2c` dispatches to `0x1403eea1d..0x1403eea41`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `instance_id` | Client missile instance handle (`+0x04`); keyed in `D + 0x2b0` and `DAT_140c65bb0 + 0x10` (cinematic-owned IDs use top-2-bit prefix `0x40000000`) |
| 2 | 32 | u32 | `source_unit_id` | Caster / origin world or cinematic unit ID (`+0x08`); `0` or unspawned falls back to origin `{0.0, 0.0, 0.0}` |
| 3 | 32 | u32 | `target_unit_id` | Target world or cinematic unit ID (`+0x0c`); `0` or unspawned falls back to target `{0.0, 0.0, 0.0}` |
| 4 | 32 | u32 | `spell4_client_missile_id` | `Spell4ClientMissile.tbl` row ID (`+0x10`), resolved via `FUN_140237680` |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`). Total payload size is **160 bits** (20 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403eea1d..0x1403eea41` -> `FUN_1405ccf20`)

The world handler rearranges `instance_id` (`msg + 0x04`) into `cmd + 0x14` when building the command record (high confidence):
- `cmd.kind` (`+0x00`) = `0x10` (`16`)
- `cmd.offset_ms` (`+0x04`) = `timeline_offset_ms` (`msg + 0x00`)
- `cmd.u32_08` (`+0x08`) = `source_unit_id` (`msg + 0x08`)
- `cmd.u32_0c` (`+0x0c`) = `target_unit_id` (`msg + 0x0c`)
- `cmd.u32_10` (`+0x10`) = `spell4_client_missile_id` (`msg + 0x10`)
- `cmd.u32_14` (`+0x14`) = `instance_id` (`msg + 0x04`)

`FUN_1405ccf20(*(world + 0x7198), &cmd)` adds `*(int *)(D + 0x54)` to `cmd.offset_ms`, inserts into `D + 0x80` (`*(D + 0x88)`), and executes due nodes immediately via `FUN_1405cd070(D)` if `*(D + 0x18) != 0`.

### 2. Missile Spawn and Director Registration (`FUN_1405ceae0` -> `FUN_1405cb9e0` -> `FUN_140600e10`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd5e2..0x1405cd5f4`) calls `FUN_1405ceae0(D, &cmd)` (high confidence):
1. Allocates a `0x20`-byte director missile wrapper (`{director = D, instance_id = cmd.u32_14, prev = 0, next = 0}`) and calls `FUN_1405cb9e0`.
2. `FUN_1405cb9e0` resolves `source = FUN_1403d90d0(DAT_140c65898, source_unit_id)` and `target = FUN_1403d90d0(DAT_140c65898, target_unit_id)`. If non-null, it copies each unit's world position from `unit + 0x11e0..0x11e8`; otherwise it uses `{0.0f, 0.0f, 0.0f}`.
3. Populates a missile spawn descriptor with `desc.instance_id = instance_id`, `desc.source_unit_id = source_unit_id`, `desc.target_unit_id = target_unit_id`, `desc.spell4_client_missile_id = spell4_client_missile_id`, `desc.scale = 1.0f` (`0x3f800000`), and all optional override slots zeroed, then calls `FUN_140600e10(DAT_140c65bb0, &desc)`.
4. `FUN_140600e10` looks up `Spell4ClientMissile.tbl` (`FUN_140237680(spell4_client_missile_id)`), rejects duplicate `instance_id` keys already present in the client missile manager map (`DAT_140c65bb0 + 0x10`, returning `0`), and instantiates the projectile/beam (`FUN_140619900` / `FUN_14061a840`, supporting `modelPath` `+0x18`, `fxPath` `+0x20`, `beamPath` `+0x28`, `modelAttachmentIdCaster` `+0x40`, `modelAttachmentIdTarget` `+0x44`, `duration` `+0x54`, `speedMps` `+0x5c`, and birth/loop/death sound events `+0xe0..+0xec`).
5. If `FUN_1405cb9e0` returns `>= 0`, `FUN_1405ceae0` links the wrapper into the director's doubly-linked list at `D + 0x2a8` and inserts `(instance_id -> wrapper)` into the hash table at `D + 0x2b0` (`FUN_1405cfbb0`). On negative HRESULT, the wrapper is freed via `FUN_1405cb900`.

### 3. Natural Expiry vs Explicit Teardown (`FUN_140619bb0`, `FUN_1405cc090`, `0x0224`)

- **Natural completion:** When a missile finishes its flight/duration in `FUN_140619bb0` and `(missile->instance_id & 0xc0000000) == 0x40000000`, it appends `instance_id` to `D + 0x2f8` (`FUN_140003460`), which `FUN_1405cc090` drains on the next tick to free the `D + 0x2b0` / `D + 0x2a8` wrapper (`FUN_1405cb900`). Using the `0x40000000..0x7fffffff` client cinematic ID namespace avoids orphaned wrappers on natural expiry.
- **Explicit or director-end stop:** [0x0224](0x0224-CinematicMessage0224.md) stops a single `instance_id` via `FUN_1405cec10`; `FUN_1405ccb20` (on [0x0232](0x0232-CinematicNotify.md) restart or `FUN_1405ce500` cinematic end) destroys all remaining wrappers in `D + 0x2a8` via `FUN_1405cb900`.

## Second-reading verification

- **Confirmed:** S2C-only registration; 160-bit 5-`u32` wire layout (`FUN_1400819b0`); field rearrangement into command kind `0x10`; `FUN_1405ceae0` -> `FUN_1405cb9e0` -> `FUN_140600e10` execution chain; `D + 0x2a8` / `D + 0x2b0` tracking and [0x0224](0x0224-CinematicMessage0224.md) pairing.
- **Corrected / completed:**
  1. Resolved all four unnamed `u32` fields (`instance_id`, `source_unit_id`, `target_unit_id`, `spell4_client_missile_id`) by tracing `FUN_140600e10` (`FUN_140237680` `Spell4ClientMissile.tbl` lookup + `DAT_140c65bb0 + 0x10` instance map) and `FUN_14061a840`.
  2. Documented the `0x40000000` top-bit namespace check in `FUN_140619bb0` -> `D + 0x2f8` -> `FUN_1405cc090` for self-expiring cinematic missiles.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `Spell4ClientMissile.tbl`):** 160-bit wire layout, exact role of all five `u32` fields, `Spell4ClientMissile.tbl` table resolution, `0x40000000` self-cleanup hook, and `0x0224` teardown pairing.
- **Unproven from client binary alone:**
  1. Exact server allocator counter convention within the `0x40000000..0x7fffffff` handle range (capture verification pending).

## Evidence

- Registry entry: opcode 539 (`0x021b`, `0x14006e7b9..0x14006e7e5`).
- Capture verification is pending.
