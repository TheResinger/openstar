---
opcode: 0x0937
name: UnitHealth
direction: S2C
client_functions:
  read: FUN_14007ea30
  handler: FUN_1403da270 (world dispatcher case 0x1403ed45c)
status: verified
date: 2026-11-19
---

# 0x0937 UnitHealth (S2C)

Updates current health of any unit **except** the local player (`FUN_1403da270` ignores `unit == local_player`; the local player uses [0x092F PlayerHealth](0x092F-PlayerHealth.md)) `[code]`.

**Where in the flow:** in world: a non-local unit's current health changes `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs and the local player are ignored `[code]` |
| 1 | 32 | u32 | `health` | new current health (`+0x04`, written via `unit` `vtable+0x50`) `[code]` |
| 2 | 1 | bool | `dead_at_zero` | when `1` and `health == 0`, immediately marks the unit dead via `FUN_14045ec90(unit, 1)` without waiting for [0x088C UnitDeathState](0x088C-UnitDeathState.md) (`+0x08`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Fires `RefreshHealthShieldBar` `[code][lua]`.

## Evidence

- Registry entry: opcode 2359 (`struct_size = 12`, `read = FUN_14007ea30`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007ea30`, `FUN_1403da270`, `FUN_14045ec90`) matched all three fields (`unit_id`, `health`, `1b dead_at_zero`) and local-player exclusion field-for-field. Promoted to `status: verified`.
