---
opcode: 0x0908
name: UnitTargetThreat
direction: S2C
client_functions:
  read: FUN_140080bf0
  handler: FUN_1403db7f0
  dispatch_case: 0x1403ed686
  uses: FUN_1403d90d0, FUN_14045bdc0, FUN_14045a950, FUN_14045bed0, FUN_14055bac0
status: derived
date: 2026-11-18
---

# 0x0908 UnitTargetThreat (S2C)

Updates an entry in a unit's per-unit aggro/threat RB-tree (`unit+0x148`) and, for any non-controlled unit, sets that unit's current target (`unit+0x108`, returned by `Unit:GetTarget()`) and cached target disposition (`unit+0x10c`). Sibling [0x090A](0x090A-UnitThreatEntry.md) shares the same reader and `unit+0x148` update helper (`FUN_14045bdc0`) without modifying `unit+0x108` or `unit+0x10c`.

**Where in the flow:** in world: a unit acquires, switches, or clears its current target (and updates hostility/aggro state toward that target). See [_COMBAT.md](_COMBAT.md#creature-engagement-and-leaving-combat) for the full engage and combat-exit sequences.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | subject unit (`+0x00`) looked up in the world unit table; unknown ids are ignored |
| 1 | 32 | u32 | `target_unit_id` | key in `unit+0x148` (`+0x04`) and new target id stored at `unit+0x108` (`0` = clear target) |
| 2 | 32 | u32 | `aggro_value` | mapped `u32` (`+0x08`) for `target_unit_id` in `unit+0x148`: non-zero inserts/updates and forces `Hostile` (`0`) toward `target_unit_id`; `0` erases `target_unit_id` from `unit+0x148` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Subject lookup (`FUN_1403db7f0`):** resolves `unit = FUN_1403d90d0(world, unit_id)` (`world+0x6f10..0x6f28`). Returns `0` immediately when `unit` is null.
- **Per-unit aggro/threat map & events (`FUN_14045bdc0(unit, target_unit_id, aggro_value)` at `0x1403db81e`):**
  - Reads the controlled unit `ctrl = *(world+0x6490)`, `ctrl_id = *(u32*)(ctrl+0x08)`, and `ctrl_target = *(u32*)(ctrl+0x108)`. Before mutating `unit+0x148`:
    - If `target_unit_id == ctrl_id`, `*(u32*)(unit+0x108) != ctrl_id`, `aggro_value != 0`, and `ctrl_target != *(u32*)(unit+0x08)`, fires Apollo event `TargetedByUnit` (`FUN_1400ea3e0`, format `"U"` at `0x1409edfa4`; client quirk at `0x14045be25`: `MOV R10D, EBP` passes `ctrl_target` rather than `unit->id`).
    - Else if `target_unit_id != ctrl_id`, `*(u32*)(unit+0x108) == ctrl_id`, `FUN_14045bed0(unit, ctrl_id) != 0`, and `ctrl_target == *(u32*)(unit+0x08)`, fires `UnTargetedByUnit(unit)` (format `"U"` at `0x1409ee6dc`). Because this check tests `FUN_14045bed0(unit, ctrl_id) != 0` against `unit+0x148`, clearing a creature's target with `0x0908 {creature, 0, 0}` only fires `UnTargetedByUnit` if sent *before* [0x090A](0x090A-UnitThreatEntry.md) or [0x089A](0x089A-UnitCombatState.md) removes `ctrl_id` from `unit+0x148`.
  - Updates the RB-tree at `unit+0x148` (head pointer at `unit+0x150`, key `u32` at `node+0x20`, value `u32` at `node+0x24`): `aggro_value != 0` inserts/overwrites via `FUN_140032640`; `aggro_value == 0` erases `target_unit_id` via `FUN_140481460`. Note that `0x0908 {unit, 0, 0}` erases key `0`, not the previous target's key; entries in `unit+0x148` are erased individually via `0x090A {unit, other, 0}` or wiped wholesale by `FUN_140008410(unit+0x148)` when `FUN_14045c500(unit, 0)` ([0x089A](0x089A-UnitCombatState.md)) exits combat.
  - If `ctrl != NULL && target_unit_id == ctrl_id && ctrl_target == *(u32*)(unit+0x08)`, calls `FUN_14055bac0(world)` (`0x14045beab`) to refresh the ground selection ring (`world+0x6630`), switching to `Selection_Hostile_{Sml,Med,Lrg}.m3` whenever `FUN_14045a950 == 0` or `FUN_14045bed0(unit, ctrl_id) != 0`.
- **Target & cached disposition assignment (`0x1403db823..0x1403db856`):**
  - Skips if `unit` is the locally controlled unit (`ctrl != NULL && unit_id == ctrl->id`), preserving local targeting (`FUN_14055b0e0` / [0x0185](0x0185-TargetUnitChanged.md)).
  - Otherwise, when `*(u32*)(unit+0x108) != target_unit_id`, stores `*(u32*)(unit+0x108) = target_unit_id`, evaluates `disp = FUN_14045a950(unit, target_unit_id)` (`EDX = [RDI+4]` at `0x1403db83d`), and caches `*(u32*)(unit+0x10c) = disp`.
  - Friendly/non-hostile targeting uses `aggro_value = 0`: `target_unit_id` is stored at `unit+0x108` without inserting a hostile override into `unit+0x148`.
- **Downstream client consumers:**
  - **Disposition (`FUN_14045a950` / Lua `Unit:GetDispositionTo` `FUN_140654830`):** `FUN_14045a950(unitA, unitB_id)` searches `unitB`'s `unit+0x148` tree for `unitA->id` and returns `0` (`Unit.CodeEnumDisposition.Hostile`: `0=Hostile, 1=Neutral, 2=Friendly, 3=Unknown` in `FUN_1406481d0`) when `(u32)value > 0` (`0x14045aace`), overriding faction disposition. `FUN_140654830` swaps arguments when argument 2 is the local player (`*(world+0x78)`), so both `creature:GetDispositionTo(player)` and `player:GetDispositionTo(creature)` inspect `creature+0x148` and see a neutral creature as `Hostile` for an engaged player while unengaged bystanders still see `Neutral`.
  - **Nameplates, targeting, interactions & facing:** `Unit:GetNameplateColor` (`FUN_140656630` -> `FUN_14045bac0`) picks the hostile color when `FUN_14045a950(player, unit->id) == 0` or (for a `Neutral` unit) `*(u32*)(unit+0x108) == player->id`; hostile tab/auto-targeting (`FUN_14055a5f0`, `FUN_14055bdc0`), mouseover/stealth checks (`FUN_1403a2060`, `FUN_1403a2290`), and NPC interaction gating (`FUN_1403add00`, error `0x3e` when disposition `< 1`) all read `FUN_14045a950` / `FUN_14045bed0`. `Unit:GetTarget` (`FUN_140652bf0`) and `Unit:GetTargetOfTarget` (`FUN_140652c50`, polled by `TargetFrame.lua`) read `unit+0x108`; [0x0909](0x0909-TargetThreatList.md) (`FUN_14055c0f0`) pins `unit+0x108` to slot 0 of `TargetThreatListUpdated`; `FUN_14046cdc0` faces `unit` toward `unit+0x108` when `*(int*)(unit+0x10c) != 2`.

## Confidence and open questions

- **High confidence (derived directly from client binary):** S2C-only registration (`0x140075185`), 96-bit `{u32, u32, u32}` wire layout (`FUN_140080bf0`), world dispatch (`0x1403ed686` -> `FUN_1403db7f0`), `unit+0x148` per-unit RB-tree hostility override (`FUN_14045bdc0`, `FUN_14045a950`, `FUN_140654830`), and `unit+0x108`/`+0x10c` target assignment distinguishing `0x0908` from `0x090A`.
- **Unproven from client binary alone:**
  1. Whether retail servers sent `1` (boolean flag) or raw threat points in `aggro_value` when non-zero — every client reader (`FUN_14045bdc0`, `FUN_14045a950`, `FUN_14045bed0` callers) only tests `== 0` vs `!= 0` (`> 0` unsigned). Any non-zero `u32` (such as `1`) produces identical client behaviour.
  2. Whether retail servers area-broadcast `0x0908` to nearby witnesses or scoped it per viewer. Area-broadcasting `0x0908 {creature, playerA, 1}` gives witnesses accurate `creature:GetTarget() == playerA` (Target-of-Target and creature facing) while keeping `creature` `Neutral` to unengaged witnesses because `playerB` is absent from `creature+0x148`.

## Evidence

- Registry entry: opcode 2312 (`0x140075185..0x1400751b1`).
- Capture verification is pending.
