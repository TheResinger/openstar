---
opcode: 0x08A3
name: LootRollResult
direction: S2C
client_functions:
  read: FUN_1400a4e50 (nested FUN_140086e70)
  handler: FUN_1403db610 (world dispatcher case 0x1403ef6f0)
  uses: FUN_140428ac0, FUN_140428e40, FUN_140429180, FUN_140429400, FUN_1405ff370
status: derived
date: 2026-11-19
---

# 0x08A3 LootRollResult (S2C)

Delivers the final roll breakdown and winner (or master-loot assignment / all-passed outcome) for `loot_id`, firing `LootRoll` per roller followed by `LootRollAllPassed`, `LootAssigned`, or `LootRollWon` `[code][lua]`.

**Where in the flow:** in world: a loot roll or master-loot assignment concludes `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `loot_id` | drop ID (`+0x00`) `[code]` |
| 1 | struct | LootRollEntry | `winner` | winning character and roll (`+0x08..+0x1f`, `FUN_140086e70`): `character` all-zero = nobody won (`LootRollAllPassed`); `roll == 0xFFFFFFFF` (`-1`) = master-loot assignment (`LootAssigned`); else `roll > 100` = Need win (`bNeed = true`), `roll <= 100` = Greed win (`bNeed = false`) (see [LootRollEntry](_STRUCTS.md#lootrollentry)) `[code][lua]` |
| 2 | 18 | bits | `unknown_20` | 18-bit value (`+0x20`, `FUN_14006c090(..., 0x12)`); unread by `FUN_1403db610` `[code][unproven]` |
| 3 | 32 | u32 | `roll_count` | number of `LootRollEntry` records (`+0x24`) `[code]` |
| 4 | roll_count x struct | LootRollEntry[roll_count] | `rolls` | per-player rolls (`+0x28`, `FUN_140086e70`): `roll > 100` is a Need roll displayed as `roll - 100` (`bNeed = true`), else Greed roll displayed as `roll` (`bNeed = false`) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- Emits `LootRoll({nLootId, strPlayer, bNeed, nRoll, itemLoot})` (`FUN_140428ac0`) for each entry of `rolls`, then `LootRollAllPassed` (`FUN_140429400`), `LootAssigned` (`FUN_140429180`), or `LootRollWon` (`FUN_140428e40`) `[code][lua]`.
- Always removes `loot_id` from the roll (`+0x40`) and master-loot (`+0x60`) maps (`FUN_1405ff370`), leaving the drop entry in `lootMgr + 0x20` until [0x08A5 UnitDestroyedByEvent](0x08A5-UnitDestroyedByEvent.md) (`FUN_1405fefc0`) or [0x08A1 LootOwnerCleared](0x08A1-LootOwnerCleared.md) (`FUN_1405ff100`) deletes it — **`0x08A3` must therefore be sent before `0x08A5`**, or `itemLoot` resolves to `nil` `[code]`.
- Character names use `FUN_1403f82f0` kind `5` with a `NULL` callback (`{0, 0}`): if a roller's/winner's name is not already cached in `world + 0x67e8` (via [0x0262](0x0262-RegisterWorldUnit.md) `unit_kind == 20` or [0x0598](0x0598-CharacterNameLookupRecord.md)/[0x0599](0x0599-CharacterNameLookupResponse.md)), `FUN_1403f82f0` returns `0` **without sending** [0x0597](0x0597-CharacterNameLookupRequest.md) and skips that Lua event (see [_LOOT-ROLLS.md](_LOOT-ROLLS.md) and [../rules/group-finder.md](../rules/group-finder.md)) `[code]`.

## Evidence

- Registry entry: opcode 2211 (`struct_size = 48`, `read = FUN_1400a4e50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a4e50`, `FUN_140086e70`, `FUN_1403db610`) matched the wire layout and `+100` Need-roll encoding field-for-field, added `LootRollEntry` (`FUN_140086e70`) to `_STRUCTS.md` (replacing the `struct[]` stub row). Kept `status: derived` because `unknown_20` (`18b`) is unread by the client (`[unproven]`).
