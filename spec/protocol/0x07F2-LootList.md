---
opcode: 0x07F2
name: LootList
direction: S2C
client_functions:
  read: FUN_1400a4b20 (nested FUN_1400a4920, FUN_1400852f0)
  handler: FUN_1403daf90 (world dispatcher case 0x1403ef681)
  uses: FUN_1405fe2f0 (loot manager world+0x7D90), FUN_14047f0c0 / FUN_14047f210 (schedule drops), FUN_14047f770 (create loot units)
status: derived
date: 2026-11-19
---

# 0x07F2 LootList (S2C)

Delivers the loot drops of `owner_unit_id` (a corpse or lootable container): registers each `LootItem` in the loot manager (`world + 0x7D90`) and spawns a client-side loot unit (unit type `18`, unit ID = `loot_id`) per drop without `0x0262` `[code]`.

**Where in the flow:** in world: a creature with loot rights dies, or a lootable object opens `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `owner_unit_id` | world unit ID of the corpse/container (`+0x00`; must be spawned locally or nothing is shown) `[code]` |
| 1 | 32 | u32 | `unknown_4` | stored at `owner + 0x36A8` (`+0x04`): the unit whose hit radius the drops land clear of in place of the owner's, 0 for none (`FUN_14045f080`, `0x14045f5b1`) `[code]` |
| 2 | 1 | bool | `local_ids` | when `1` (`+0x08`), `FUN_14047f0c0` assigns synthetic client IDs (`0xC0000000 + counter`) and spawns drops immediately (`[inferred]` display-only auto-granted drops; `0` for normal loot) `[code][unproven]` |
| 3 | 32 | u32 | `item_count` | number of `LootItem` records (`+0x0C`) `[code]` |
| 4 | item_count x struct | LootItem[item_count] | `items` | drop records (`*(+0x10)`, stride `0x48`, `FUN_1400a4920`; see [LootItem](_STRUCTS.md#lootitem)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Each entry with `loot_id != 0` becomes a loot-manager record exposed by `Unit:GetLoot()` (`FUN_140659190`) and spawns a type-`18` loot unit (`FUN_14047f770`); `FUN_1403a64f0` checks `can_loot && !explicit_only` and vacuum range (`GameFormula` `0x146` = `30.0m`) each tick to drive `GameLib.CanVacuum()` / `CanVacuumChange` `[code][table]`.
- The drops wait in `owner + 0x3628` until the owner bursts, or leave at once for `local_ids == 1`, a live `Harvest` node and an owner that has burst; the fountain, the flight, the drops' looks and the walk-over are in [creature-presentation.md](../rules/creature-presentation.md) §5.3 `[code]`.
- With `local_ids` the entries' own `loot_id` may be 0: `FUN_14047f0c0` registers each under an id of the client's own.

## Evidence

- Registry entry: opcode 2034 (`struct_size = 24`, `read = FUN_1400a4b20`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a4b20`, `FUN_1400a4920`, `FUN_1400852f0`, `FUN_1403ec6a0` at `0x1403ef681`, `FUN_1403daf90`, `FUN_14047f0c0`, `FUN_14047f210`, `FUN_1405fe2f0`) matched all 5 top-level wire fields and all 14 `LootItem` fields bit-for-bit. Kept `status: derived` because `unknown_4` (`owner + 0x36A8`) and nested `LootItem.unknown_*` fields remain `[unproven]`. (`unknown_4` was read since: see the table.)
