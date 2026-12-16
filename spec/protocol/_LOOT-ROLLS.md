# Loot rolls

Client-derived, cross-checked against the final WildStar64.exe registry and codec entry points. CharacterIdentity is defined in [_GROUPS.md](_GROUPS.md#characteridentity-read-fun_1400852f0--write-fun_140085170-16-bytes).

## 3. Loot rolls

### How a roll window starts: 0x07F2 LootList, LootItem fields
There is **no separate "roll started" message**. The loot manager (world+0x7D90) keeps three maps keyed by `loot_id`: drops
(+0x20), rolls (+0x40), master loot (+0x60). The LootList handler part FUN_1405fe2f0 fills them from each LootItem
(`_STRUCTS.md` LootItem, `read FUN_1400a4920`):

| LootItem field (spec name) | offset | derived meaning here |
|---|---|---|
| `unknown_14` (1 bit) | +0x14 | **`needs_roll`**: 1 puts the drop in the roll map, 0 removes it. Either change fires the throttled `LootRollUpdate()` |
| `time_left_ms` (u32) | +0x20 | the roll window: entry+0x54 = receive time + this; Lua `nTimeLeft` (ms) |
| `unknown_18` (1 bit) | +0x18 | entry+0x50: `GetMasterLoot`'s `bIsMaster` (FUN_1406fed70 reads the map node's `+0x78` = entry `+0x50` for it) |
| `eligible_count` / `eligible` | +0x38 / +0x40 | **non-empty puts the drop in the master-loot map** with this looter list; empty removes it. Either fires the throttled `MasterLootUpdate()` |

- `GameLib.GetLootRolls()` (FUN_1406ff290, row builder FUN_1406fed70): rows `{nLootId, nTimeLeft, itemDrop}`. NeedVsGreed shows the roll with the least time left; `GameLib.IsNeedRollAllowed(nLootId)` (FUN_1406ff510) is a client-side item check: false unless the drop is in the roll set (`+0x40`) and the drops map has it with an `Item2` row (`entry + 0x10`), then FUN_14070cce0 on that row (the item usable now or once higher level, and for armour the character's heaviest weight; see [group-finder.md](../rules/group-finder.md) "Mandatory Loot Roll Invariants" 3).
- `GameLib.GetMasterLoot()` (FUN_1406ff970): rows `{nLootId, itemDrop, bIsMaster, tLooters, tLootersOutOfRange}` in `loot_id` order over the master-loot map (`+0x60`); FUN_1406fed70 skips a drop the drops map lacks or that has no `Item2` row. An eligible identity whose unit is known (FUN_1403d9500) goes to `tLooters` (unit), else its name from the name cache (kind `0x21`, FUN_1403f82f0) to `tLootersOutOfRange`, which is only set when one was found. Each LootList replaces a drop's looter list.
- `GameLib.AssignMasterLoot(nLootId, unitLooter)` (FUN_140700b30) looks the drop up in the drops map (`+0x20`, not the master-loot map) and needs a known unit; it returns nothing.
- A LootList that changed the roll set fires `LootRollUpdate`, one that changed the master-loot map `MasterLootUpdate` (no arguments), each through a throttle timer in `world + 0x7340` (FUN_140195960); FUN_1405ff370 (0x08A2 own roll, 0x08A3) fires the same for the map it changed.
- 0x08A1 LootOwnerCleared removes an owner's drops from all three maps.

### 0x015D LootRollChoice (C2S)
- write FUN_1400889f0, selector 3. Senders: `GameLib.RollOnLoot(nLootId, bNeed)` FUN_1406ff680, `GameLib.PassOnLoot(nLootId)` FUN_1406ff820. Only sent for a drop that is in the roll map.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `owner_unit_id` | the drop's owner (entry+4), as in 0x014F |
| 1 | 32 | u32 | `loot_id` | |
| 2 | 2 | bits | `choice` | **0 need, 1 greed, 2 pass** |

- Status: derived.

### 0x00B5 LootMasterAssign (C2S)
- write FUN_140088c00, selector 3. Sender: `GameLib.AssignMasterLoot(nLootId, unitLooter)` FUN_140700b30.
- Fields: `owner_unit_id` u32, `loot_id` u32, `target` CharacterIdentity (the unit's +0x1A0 / +0x1A8). Status: derived.

### 0x08A2 LootRollChoiceNotice (S2C)
- read FUN_1400a4d90; handler FUN_1403db510 (case 0x1403ef6de).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `loot_id` | 0 = no event |
| 1 | struct | CharacterIdentity | `roller` | |
| 2 | 18 | bits | `unknown_18` | not read by the handler (the item comes from the loot manager entry) |
| 3 | 32 | u32 | `choice` | 0 need, 1 greed, 2 pass |

- choice 2: `LootRollPassed({nLootId, strPlayer, itemLoot})`; else `LootRollSelected({nLootId, strPlayer, bNeed = choice == 0, itemLoot})`.
- **When `roller` is the local player the roll is removed from the roll and master maps** (FUN_1405ff370), which closes the NeedVsGreed window: this is the acknowledgement of 0x015D.
- The name is looked up in the client's name cache (`world+0x67E8`, FUN_1403f82f0, kind 5) with a **NULL callback (`{0, 0}`)**; when it is missing `FUN_1403f82f0` does **not** send C2S [0x0597](0x0597-CharacterNameLookupRequest.md) and **silently skips the event** (populate `world+0x67E8` beforehand via AOI `Player` `0x0262` or [0x0598](0x0598-CharacterNameLookupRecord.md)).
- Status: derived.

### 0x08A3 LootRollResult (S2C)
- read FUN_1400a4e50 (FUN_140086e70); handler FUN_1403db610 (case 0x1403ef6f0).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `loot_id` | |
| 1 | struct | CharacterIdentity | `winner` | all zero = nobody |
| 2 | 32 | u32 | `winner_roll` | 0xFFFFFFFF = assigned by the master looter; else the roll, **+100 when it was a need roll** |
| 3 | 18 | bits | `unknown_20` | not read by the handler |
| 4 | 32 | u32 | `roll_count` | |
| 5 | roll_count x (14 + 64 + 32) | struct[] | `rolls` | {CharacterIdentity roller, u32 roll}; roll > 100 = need, shown value is roll - 100 |

- Per roll: `LootRoll({nLootId, strPlayer, bNeed, nRoll, itemLoot})`. Then: no winner -> `LootRollAllPassed({nLootId, itemLoot})`; `winner_roll == -1` -> `LootAssigned({nLootId, strPlayer, itemLoot})`; else `LootRollWon({nLootId, strPlayer, bNeed = winner_roll > 100, itemLoot})`.
- Always removes the drop from the roll (`+0x40`) and master (`+0x60`) maps while keeping `+0x20` (`drop_map`) intact. **Must be sent strictly before [0x08A5 UnitDestroyedByEvent](0x08A5-UnitDestroyedByEvent.md) (`FUN_1405fefc0`) or [0x08A1 LootOwnerCleared](0x08A1-LootOwnerCleared.md)**, which erase `loot_id` from `+0x20`. Names use a NULL callback in `FUN_1403f82f0` as in 0x08A2 (unknown name = that event is skipped without sending `0x0597`).
- Status: derived.

### 0x089F LootItemLootable (S2C)
- read FUN_14007ab50 (one u32 `loot_id`); handler FUN_1403db4a0 (case 0x1403ef6cc). Sets the drop's `can_loot` to 1 (entry+0x4C). Candidate use: the roll winner may now pick the drop up. Status: derived (layout and effect), candidate (when it is sent).
