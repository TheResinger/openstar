---
opcode: 0x090A
name: UnitThreatEntry
direction: S2C
client_functions:
  read: FUN_140080bf0
  handler: world dispatcher case 0x1403ed698: FUN_1403d90d0(world, unit_id), then FUN_14045bdc0(unit, other_unit_id, aggro_value)
  dispatch_case: 0x1403ed698
  uses: FUN_1403d90d0, FUN_14045bdc0, FUN_14045bed0, FUN_14055bac0
status: derived
date: 2026-11-18
---

# 0x090A UnitThreatEntry (S2C)

Map-only sibling of [0x0908](0x0908-UnitTargetThreat.md): inserts, updates, or erases a single unit entry in `unit`'s per-unit aggro/threat RB-tree (`unit+0x148`) via `FUN_14045bdc0`, **without** changing `unit`'s current target (`unit+0x108`) or cached target disposition (`unit+0x10c`).

**Where in the flow:** in world: adds a secondary combatant to a creature's aggro table without switching the creature's primary target, or removes a specific combatant (`aggro_value = 0`) from the creature's aggro table on disengage/fade/evade. See [_COMBAT.md](_COMBAT.md#creature-engagement-and-leaving-combat).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | subject unit (`+0x00`) looked up in the world unit table; unknown ids are ignored |
| 1 | 32 | u32 | `other_unit_id` | key (`+0x04`) in `unit`'s aggro/threat RB-tree at `unit+0x148` |
| 2 | 32 | u32 | `aggro_value` | mapped `u32` (`+0x08`) for `other_unit_id` in `unit+0x148`: non-zero inserts/updates and forces `Hostile` (`0`) toward `other_unit_id`; `0` erases `other_unit_id` from `unit+0x148` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Inline world dispatcher handler (`0x1403ed698..0x1403ed6bc`):** resolves `unit = FUN_1403d90d0(world, unit_id)`; if `unit != NULL`, calls `FUN_14045bdc0(unit, other_unit_id, aggro_value)` and returns `0`. Unlike [0x0908](0x0908-UnitTargetThreat.md) (`FUN_1403db7f0`), it never reads or writes `unit+0x108` or `unit+0x10c`.
- **Effects of `FUN_14045bdc0(unit, other_unit_id, aggro_value)`:**
  - **Apollo events (`TargetedByUnit` / `UnTargetedByUnit`):** identical pre-mutation check against `ctrl = *(world+0x6490)` as [0x0908](0x0908-UnitTargetThreat.md) (`TargetedByUnit` when `other_unit_id == ctrl->id`, `unit+0x108 != ctrl->id`, `aggro_value != 0`, and `ctrl->target_id != unit->id`; `UnTargetedByUnit` when `other_unit_id != ctrl->id`, `unit+0x108 == ctrl->id`, `FUN_14045bed0(unit, ctrl->id) != 0`, and `ctrl->target_id == unit->id`).
  - **RB-tree update (`unit+0x148`, head `unit+0x150`):** `aggro_value != 0` writes `unit->map_148[other_unit_id] = aggro_value` (`FUN_140032640`), causing `FUN_14045a950(other_unit, unit_id)` and Lua `Unit:GetDispositionTo` (`FUN_140654830`) to return `0` (`Hostile`) for `other_unit_id` even if `unit`'s faction is `Neutral` (`1`) and `unit:GetTarget()` (`unit+0x108`) is a different player. `aggro_value == 0` erases `other_unit_id` from `unit+0x148` (`FUN_140481460`).
  - **Ground selection ring refresh (`FUN_14055bac0`):** when `ctrl != NULL && other_unit_id == ctrl->id && ctrl->target_id == unit->id`, `FUN_14045bdc0` calls `FUN_14055bac0(world)` (`0x14045be9a..0x14045beab`). In particular, when a neutral creature drops aggro on `ctrl` while `ctrl` still targets it, `0x090A {creature, ctrl_id, 0}` is the message that triggers `FUN_14055bac0(world)` to revert the ground selection ring (`world+0x6630`) from `Selection_Hostile_*` back to `Selection_Neutral_*` (neither `0x0908 {creature, 0, 0}` nor [0x089A](0x089A-UnitCombatState.md) `{creature, 0}` calls `FUN_14055bac0`).

## Confidence and open questions

- **High confidence (derived directly from client binary):** S2C-only registration (`0x1400751b6`), shared 96-bit reader `FUN_140080bf0`, world dispatcher case `0x1403ed698` calling `FUN_1403d90d0` + `FUN_14045bdc0` without touching `unit+0x108`/`+0x10c`, and all `unit+0x148` disposition and `FUN_14055bac0` selection-ring effects.
- **Unproven from client binary alone:**
  1. Whether retail servers sent `1` or raw threat points in non-zero `aggro_value` (client only tests `0` vs non-zero).
  2. Whether retail servers area-broadcast `0x090A` or unicast it to the affected `other_unit_id` (only `other_unit_id == local_player->id` / `ctrl->id` affects a client's local disposition, events, and selection ring).

## Evidence

- Registry entry: opcode 2314 (`0x1400751b6..0x1400751e2`).
- Capture verification is pending.
