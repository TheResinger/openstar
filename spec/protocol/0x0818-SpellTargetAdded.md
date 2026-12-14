---
opcode: 0x0818
name: SpellTargetAdded
direction: S2C
client_functions:
  read: FUN_140095e60 (nested FUN_140094aa0)
  handler: FUN_14053f710 (world dispatcher case 0x1403ee403: cast = FUN_140561c30(mgr, casting_id))
  uses: FUN_14053d680, FUN_140717990, FUN_1405663f0, FUN_140543630
status: derived
date: 2026-11-22
---

# 0x0818 SpellTargetAdded (S2C)

Adds or updates one `SpellTargetInfo` node on an already-running cast (`FUN_14053d680`) and plays impact visuals (`FUN_140543630`) `[code]`.

**Where in the flow:** in world: a running cast begins affecting an additional unit (e.g. an aura, ground zone, or buff landing after [0x07F4](0x07F4-SpellGo.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`, looked up via `FUN_140561c30`); unknown IDs are ignored `[code]` |
| 1 | struct | SpellTargetInfo | `target` | target unit, stack count, hit kind, and applied effects (`+0x08..+0x1f`; see [SpellTargetInfo](_STRUCTS.md#spelltargetinfo)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Creates or updates the unit's buff entry on `unit+0x15f0` (firing `BuffAdded` / `BuffUpdated`) via `FUN_14053d680 -> FUN_140717990` `[code][lua]`.
- **Secondary-target (`targetTypeFlags & 0x04`) visuals only (`FUN_14053f710`):** queries `FUN_1405663f0` exclusively with **`target_bucket = 2`** (`{0, vg, 2, 4, 0}` when `target.hit_kind == 1`, plus `{0, vg, 2, 2, 0}`), spawning `Spell4Visual` rows with `(targetTypeFlags & 0x04) != 0` **only** when `(target.flags & 0x04) != 0` (or `stageFlags & 0x200` via `cast+0x350` `SpellPositionA`). **`0x0818` never queries `target_bucket = 1` (`targetTypeFlags & 0x02`, primary target)** — primary-target aura visuals (such as Thundercall Channeler *Static Barrier* `26613` -> `SV 15554` -> `VE 18529` `Shield_MysticBarrier_BLU.m3`) cannot be attached by `0x0818` and must arrive via [0x07F4](0x07F4-SpellGo.md) (with `0x07FF.target_unit_id == target.unit_id`) or [0x0262](0x0262-RegisterWorldUnit.md) `entries_c8` (see [spell-visuals-and-beams.md](../rules/spell-visuals-and-beams.md)) `[code][table]`.

## Evidence

- Registry entry: opcode 2072 (`struct_size = 32`, `read = FUN_140095e60`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140095e60`, `FUN_140094aa0`, `FUN_14053f710`, `FUN_14053d680`, `FUN_140543630`) matched `casting_id` and `SpellTargetInfo` field-for-field, and resolved nested `DamageComponent` in `_STRUCTS.md`. Kept `status: derived` because `SpellTargetInfo.unknown_4` and `SpellEffectFlag.unknown_0` remain `[unproven]` and `DamageComponent` was newly resolved on this pass.
