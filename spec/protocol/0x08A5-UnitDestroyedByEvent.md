---
opcode: 0x08A5
name: UnitDestroyedByEvent
direction: S2C
client_functions:
  read: FUN_1400a4c30 (nested FUN_1400a4920, FUN_1400852f0)
  handler: FUN_1403db050 (world dispatcher case 0x1403ef693)
  uses: FUN_140427d40, FUN_1405fefc0, FUN_1403da850, FUN_1403dab40, FUN_1403d9590
status: derived
date: 2026-11-19
---

# 0x08A5 UnitDestroyedByEvent (S2C)

Removes a looted world drop / pinata unit: fires `LootTakenBy`, deletes the drop from `lootMgr` (`world+0x7d90`), plays the fly-to-looter pickup effect (`FUN_1403dab40`), and destroys the loot unit (`UnitDestroyed` + `FUN_1403d9590`) `[code][lua]`.

**Where in the flow:** in world: a pinata loot drop (`LootItem` from [0x07F2 LootList](0x07F2-LootList.md)) is picked up by a unit `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `fallback_unit_id` | corpse / owner unit ID (`+0x00`): used as the fly-effect origin and pending-pinata list (`owner+0x3638`) owner when `info.removed_unit_id` (`loot_id`) is not yet spawned as a standalone unit `[code]` |
| 1 | 32 | u32 | `source_unit_id` | looter unit ID (`+0x04`): passed as the recipient unit to `FUN_140427d40` (`LootTakenBy`), `FUN_1403dab40` (fly-to-looter destination), and `LootSpell.tbl` visual `FUN_1405787d0` `[code]` |
| 2 | struct | DestroyEventInfo | `info` | looted drop record (`+0x08..+0x4f`, `FUN_1400a4920`, identical wire codec to [LootItem](_STRUCTS.md#lootitem); `removed_unit_id` is `loot_id`; see [DestroyEventInfo](_STRUCTS.md#destroyeventinfo)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_140427d40` fires `LootTakenBy` for `(loot_id, source_unit_id)` and `FUN_1405fefc0` removes `loot_id` from `lootMgr` (`world+0x7d90`) `[code][lua]`.
- `FUN_1403da850` / `FUN_1403dab40` spawns the pickup fly-to-looter missile (`Spell4ClientMissile` `3898`, or `3956` from a unit of kind `8`) from the loot unit (or `fallback_unit_id`) to `source_unit_id`, using `(info.unknown_34 >> 16) & 0xff` as the quality color index when `info.unknown_34 != 0`; when `info.cause_type == 7` (`AdventureSpell`), `FUN_140211b00` looks up `LootSpell.tbl` and plays its visual effect on `source_unit_id` `[code][table]`.
- If the loot unit (`info.removed_unit_id`) exists in the world, fires `UnitDestroyed(unit)` (`"U"`) and removes it via `FUN_1403d9590`; otherwise, if `fallback_unit_id` exists, marks matching pending entries in `fallback_unit+0x3638` (`+0x38 = 1`) `[code][lua]`.

## Evidence

- Registry entry: opcode 2213 (`struct_size = 80`, `read = FUN_1400a4c30`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a4c30`, `FUN_1400a4920`, `FUN_1400852f0`, `FUN_1403db050`, `FUN_140427d40`, `FUN_1405fefc0`, `FUN_1403da850`, `FUN_1403dab40`, `FUN_140211b00`) matched the wire layout and corrected the early batch-2 flow description ("candidate: a kill"): `0x08A5` removes a looted `LootItem` / pinata unit (`LootTakenBy` + `lootMgr` removal + fly-to-looter visual + `LootSpell.tbl` visual for type `7`). Kept `status: derived` because several `DestroyEventInfo` (`LootItem`) fields are unread by `FUN_1403db050` (`[unproven]`).
