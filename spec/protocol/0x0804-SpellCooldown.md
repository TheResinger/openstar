---
opcode: 0x0804
name: SpellCooldown
direction: S2C
client_functions:
  read: FUN_140095660
  handler: world dispatcher case 0x1403ee4e6 (FUN_14046a3d0(player, type, spell4_id, cooldown_id, duration_ms))
  uses: FUN_1407a01c0, FUN_1407a0390, Lua Spell:GetCooldownRemaining FUN_1405ea720, Spell:GetCooldownTime FUN_1405ea630
status: verified
date: 2026-11-19
---

# 0x0804 SpellCooldown (S2C)

Sets, restarts, or clears one entry in the local player's cooldown list (`player+0x1608`) `[code]`.

**Where in the flow:** in world: server-authoritative cooldown update or correction `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `type` | cooldown class (`+0x00`): `0` = global cooldown, `1` = single spell (`Spell4.tbl`), `2` = cooldown group (`SpellCoolDown.tbl`); `3..7` are stored without readers `[code][table]` |
| 1 | 18 | bits | `spell4_id` | `Spell4.tbl` row ID stored at `entry+0x08` (`+0x04`; `0` for `type == 0`) `[code][table]` |
| 2 | 32 | u32 | `cooldown_id` | stored at `entry+0x0c` (`+0x08`): `Spell4.tbl` ID for `type == 1`, `SpellCoolDown.tbl` ID (`spellCoolDownId00..02`) for `type == 2`, or global-cooldown row ID for `type == 0` (ignored when matching `type == 0`) `[code][table]` |
| 3 | 32 | u32 | `duration_ms` | remaining cooldown in milliseconds (`+0x0c`); `0` removes the matching entry `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Matches an active entry when `entry.type == type` and (`type == 0` or `entry.cooldown_id == cooldown_id`), restarting its timer unless `type == 0` and `duration_ms` is shorter than the remaining GCD; creates a new entry via `FUN_1407a01c0` when none matches and `duration_ms != 0` `[code]`. The client starts type `0` itself as well ([global-cooldown.md](../rules/global-cooldown.md)).
- `Spell:GetCooldownRemaining` (`FUN_1405ea720`) returns the maximum remaining time across matching type-`1` and type-`2` entries; cast validation (`FUN_1403988d0`) reads the same list `[code][lua]`.

## Evidence

- Registry entry: opcode 2052 (`struct_size = 16`, `read = FUN_140095660`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140095660`, world dispatcher case `0x1403ee4e6`, `FUN_14046a3d0`, `FUN_1407a01c0`, `FUN_1405ea720`, `FUN_1405ea630`) matched all four fields (`3b type`, `18b spell4_id`, `u32 cooldown_id`, `u32 duration_ms`) and cooldown list rules field-for-field. Promoted to `status: verified`.
