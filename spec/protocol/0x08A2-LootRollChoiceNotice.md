---
opcode: 0x08A2
name: LootRollChoiceNotice
direction: S2C
client_functions:
  read: FUN_1400a4d90
  handler: FUN_1403db510 (world dispatcher case 0x1403ef6de)
  uses: FUN_1403f82f0, FUN_140428840, FUN_140428500, FUN_1405ff370
status: derived
date: 2026-11-19
---

# 0x08A2 LootRollChoiceNotice (S2C)

Announces one player's Need/Greed/Pass choice on `loot_id`, firing `LootRollPassed` or `LootRollSelected` and closing the NeedVsGreed prompt when `roller` is the local player (acknowledging C2S [0x015D LootRollChoice](0x015D-LootRollChoice.md)) `[code][lua]`.

**Where in the flow:** in world: a group member chooses Need, Greed, or Pass on a rollable drop `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `loot_id` | drop ID (`+0x00`; `0` skips firing Lua events) `[code]` |
| 1 | struct | ItemCharacterIdentity | `roller` | `(realm_id, character_id)` of the player who chose (`+0x08..+0x17`, inline `14b` + `u64`; compared against `local_player+0x1a0` / `+0x1a8`) `[code]` |
| 2 | 18 | bits | `unknown_18` | 18-bit value (`+0x18`, `FUN_14006c090(..., 0x12)`); unread by `FUN_1403db510` (the item comes from `lootMgr` entry `loot_id`) `[code][unproven]` |
| 3 | 32 | u32 | `choice` | `0` = Need (`bNeed = true`), `1` = Greed (`bNeed = false`), `2` = Pass (`+0x1c`) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- Resolves `roller` in the client character-name cache (`world + 0x67e8`, `FUN_1403f82f0` kind `5`). **Important:** `FUN_1403db510` passes a `NULL` callback (`{0, 0}`) to `FUN_1403f82f0`, so on a cache miss `FUN_1403f82f0` returns `0` **without sending** [0x0597](0x0597-CharacterNameLookupRequest.md) and silently drops the Lua event! Roller names must therefore already be in `world + 0x67e8` via AOI `Player` (`unit_kind == 20`) unit registration ([0x0262](0x0262-RegisterWorldUnit.md)) or prior [0x0598](0x0598-CharacterNameLookupRecord.md)/[0x0599](0x0599-CharacterNameLookupResponse.md) `[code]`.
- `choice == 2` fires `LootRollPassed({nLootId, strPlayer, itemLoot})` (`FUN_140428840`); otherwise fires `LootRollSelected({nLootId, strPlayer, bNeed = (choice == 0), itemLoot})` (`FUN_140428500`) `[code][lua]`.
- When `roller` matches the local player, calls `FUN_1405ff370(lootMgr, loot_id)` to remove the drop from the roll and master-loot maps (see [_LOOT-ROLLS.md](_LOOT-ROLLS.md)) `[code]`.

## Evidence

- Registry entry: opcode 2210 (`struct_size = 32`, `read = FUN_1400a4d90`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a4d90`, `FUN_1403db510`, `FUN_140428840`, `FUN_140428500`, `FUN_1405ff370`) matched all fields and behaviour field-for-field, normalized the compact stub into the standard schema-valid `ItemCharacterIdentity` table format, and added `evidence/0x08A2/notes.md`. Kept `status: derived` because `unknown_18` (`18b`) is unread by the client (`[unproven]`).
