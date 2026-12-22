---
title: Tradeskills, Crafting Flows (Coordinate Grid, Additives, Circuit Overcharge), Gathering & Tier Progression (Tiers 1–2, Level <= 20)
status: derived
date: 2026-11-20
client_functions:
  - FUN_140397740
  - FUN_140397850
  - FUN_140399630
  - FUN_140399780
  - FUN_1403998e0
  - FUN_14039d8c0
  - FUN_1403abfe0
  - FUN_1403ac840
  - FUN_1403c0d70
  - FUN_140419e70
  - FUN_140419ef0
  - FUN_14041a050
  - FUN_14041a270
  - FUN_14041aa90
  - FUN_14041bf80
  - FUN_14051ba60
  - FUN_140591490
  - FUN_1405917b0
  - FUN_1405918a0
  - FUN_140591bd0
  - FUN_140591cd0
  - FUN_140591d80
  - FUN_140591e40
  - FUN_140591f30
  - FUN_140592020
  - FUN_140592140
  - FUN_140592380
  - FUN_1405926f0
  - FUN_140592910
  - FUN_140593cb0
  - FUN_140593db0
  - FUN_140593ec0
  - FUN_140593f30
  - FUN_1405940b0
  - FUN_140598d90
  - FUN_140599010
  - FUN_14059a060
  - FUN_14059a900
  - FUN_14059aaa0
  - FUN_14059acb0
  - FUN_14059ada0
  - FUN_14059b230
  - FUN_14059b270
  - FUN_14059b2b0
  - FUN_14059b2f0
  - FUN_14059b7c0
  - FUN_14059bb20
  - FUN_14059bb60
  - FUN_14059bc00
  - FUN_14059be70
  - FUN_14059c210
  - FUN_14059c630
  - FUN_14059d130
  - FUN_14059d250
  - FUN_14059d660
  - FUN_14059e9a0
  - FUN_14059f9c0
  - FUN_14059ff20
  - FUN_1405a0050
  - FUN_1405a0660
  - FUN_1405a1790
  - FUN_1405a1970
  - FUN_1405a1df0
  - FUN_1405a1ee0
  - FUN_1405a20d0
  - FUN_1405a24f0
  - FUN_1405a3000
  - FUN_1405a3be0
  - FUN_1405a3c40
  - FUN_1405a3ca0
  - FUN_1405a3cf0
  - FUN_1405a3d50
  - FUN_1405a3e60
  - FUN_1405bcf90
  - FUN_1405be150
  - FUN_1405be210
  - FUN_1405be260
  - FUN_1405be2c0
  - FUN_1405be320
  - FUN_1405be550
  - FUN_1405be7d0
  - FUN_1405e47c0
  - FUN_1405e48c0
  - FUN_1405e4cd0
  - FUN_1405e52f0
  - FUN_1405e57f0
  - FUN_1405e5900
  - FUN_1405e5b90
  - FUN_1405e5f20
  - FUN_1405e6000
  - FUN_1405e6140
  - FUN_1405e6230
  - FUN_1405e6300
  - FUN_1405e6430
  - FUN_1405e6480
  - FUN_1405e65b0
  - FUN_1405e6690
  - FUN_1405e67d0
  - FUN_1405e6ec0
  - FUN_14065d2f0
  - FUN_14065efc0
  - FUN_1406d50f0
  - FUN_14079e710
  - FUN_14079e860
tables:
  - Tradeskill.tbl
  - TradeskillTier.tbl
  - TradeskillSchematic2.tbl
  - TradeskillTalentTier.tbl
  - TradeskillBonus.tbl
  - TradeskillAdditive.tbl
  - TradeskillCatalyst.tbl
  - TradeskillCatalystOrdering.tbl
  - TradeskillHarvestingInfo.tbl
  - TradeskillMaterial.tbl
  - TradeskillMaterialCategory.tbl
  - TradeskillAchievementLayout.tbl
  - TradeskillAchievementReward.tbl
  - Achievement.tbl
  - AchievementCategory.tbl
  - Creature2.tbl
  - CurrencyType.tbl
  - Entitlement.tbl
  - GameFormula.tbl
  - Item2.tbl
  - ItemBudget.tbl
  - ItemSpecial.tbl
  - ItemStat.tbl
  - LevelUpUnlock.tbl
  - Prerequisite.tbl
  - Quest2Reward.tbl
  - RewardProperty.tbl
  - RewardPropertyPremiumModifier.tbl
  - Spell4.tbl
  - Spell4Effects.tbl
  - UnitProperty2.tbl
---

# Tradeskills, Crafting Flows, Gathering & Tier Progression (Tiers 1–2, Level <= 20)

This specification defines the client-side rules, `.tbl` schemas, mathematical formulas, UI state machines, and network wire contracts for **Tradeskills through Tier 1 (*Novice*) and Tier 2 (*Apprentice*, character level $\le 20$)** in `WildStar64.exe` (Build 16042). Where a spec in `../protocol/` applies, it is authoritative. Tradeskill quest objectives (`QuestObjective.type` `31`, `33`, `38`) and capital Work Order Board pools are cross-referenced in [_TRADESKILL-QUESTS.md](../protocol/_TRADESKILL-QUESTS.md).

Every statement is tagged with its provenance: **`[code]`**, **`[table]`**, **`[lua]`**, **`[candidate]`**, or **`[unproven]`** (defined in [README.md](README.md#1-confidence-marks--provenance-boundary)).

---

## 1. Client Architecture, Professions (`Tradeskill.tbl`), Unlock & Slot Rules

### 1.1 Static Tradeskill Database (`DAT_140c65b90`) & Runtime `CProfessionManager` (`world + 0x1698`) `[code][table]`

At client startup, `FUN_1405bcf90` and `FUN_1405be7d0` build the read-only static tradeskill database at **`DAT_140c65b90`**:

| Offset | Type | Built From | Client Accessor / Purpose `[code]` |
|---|---|---|---|
| `+0x10` | RB-tree `tradeskillId -> STradeskillStatic` (`0x238` B) | `Tradeskill.tbl`, `TradeskillTier.tbl`, `TradeskillTalentTier.tbl` | `FUN_1405be150`: `+0x0C` `maxTier`, `+0x10` `flags`, `+0x14` `tutorialId`, `+0x18` `maxAdditives`, `+0x20` `tiers[10]` (stride `0x30`), `+0x200..+0x20C` `axisTextIds[4]`, `+0x210..+0x234` `talentTierIds[10]`. |
| `+0x30` | RB-tree `achievementId -> TradeskillAchievementReward*` | `TradeskillAchievementReward.tbl` | `FUN_1405be1b0`: tech-tree schematic & talent-point rewards. |
| `+0x50` | RB-tree `achievementId -> vector<TradeskillBonus*>` | `TradeskillBonus.tbl` (`achievementId != 0`) | Passive tech-tree bonuses (such as Architect FABkit tier unlocks). |
| `+0x70` | RB-tree `parentSchematicId -> vector<TradeskillSchematic2*>` | `TradeskillSchematic2.tbl` (`flags & 0x02`) | Discoverable sub-schematics under a coordinate root schematic. |
| `+0x90` | RB-tree `parentSchematicId -> vector<TradeskillSchematic2*>` | `TradeskillSchematic2.tbl` (`parentId != 0`) | `FUN_1405be260`: all child sub-schematics in **ascending table row order** (used for hit priority in `FUN_1405a0050` and multi-craft eligibility in `FUN_1405e47c0`). |
| `+0xB0` | RB-tree `material0ItemId -> vector<TradeskillSchematic2*>` | `TradeskillSchematic2.tbl` (`flags & 0x04`) | `FUN_1405be2c0`: one-use & universal Master Craftsman schematics (`GetUniversalSchematicsOwned`, `FUN_140598d90`: the `Game.ItemData` of each item in world `+0xb8` / `+0xd0` / `+0xe8` (`FUN_1403d6710`, that order) whose id keys a list holding a schematic with `tier` (`+0x1c`) 0). Rows with `item2IdMaterial00 == 0` are not added. |
| `+0xD0` | RB-tree `schematicId -> achievementId` | `TradeskillAchievementReward.tbl` | `FUN_140599010`: populates `achSource` in `CraftingLib.GetSchematicInfo`. |
| `+0xE8..+0x110` | Vectors (`schematics`, `powerLevels`, `runeSetIds`) | `TradeskillSchematic2.tbl` (`tradeSkillId == 22`, output item family (`+0x140`) `== 0x21`) | Filled by `FUN_1405be7d0` (after `FUN_1405bcf90`), which reads every `TradeskillSchematic2.tbl` row in table order with **no** currency filter: the runecrafting schematic list (`+0xE8`), the sorted unique output `powerLevel`s (`+0xF8`), and the sorted unique rune set ids (`+0x108`: item record `+0x124`, `ItemRuneInstance.itemSetId`, inserted only when the set power `+0x128` is also non-zero). Read by `CraftingLib.GetRunecraftingLevels` / `GetRuneSets` / `GetRunecraftingSchematicList` (`FUN_140597a20` / `FUN_140597c90` / `FUN_140596fb0`). |

> [!NOTE]
> **Schematic Loader Currency Filter (`FUN_1405bcf90`, `[code]`):** While indexing `TradeskillSchematic2.tbl`, `FUN_1405bcf90` skips any schematic whose `item2IdOutput` (`+0x0C`) or `item2IdOutputCrit` (`+0x60`) has a non-zero vendor buy price in a currency other than Credits (`currencyAmount0 != 0 && currencyTypeId0 != 1`).

Per-character runtime state lives in **`CProfessionManager` at `world + 0x1698`** (`FUN_1405e48c0`):

- **`world + 0x1698 / +0x16A0`**: `vector<SProfessionState*>` (`0x88` bytes per profession, created on demand by `FUN_1405e6000`):
  - `+0x08` `u32 tradeskillId`; `+0x0C` `u32 isActive` (`flags & 1` from [0x0856](../protocol/0x0856-TradeskillState.md) / [0x0860](../protocol/0x0860-TradeskillRecord.md)); `+0x10` `u32 unknown_0c` (flags: `CraftingLib.GetAvailableProperties`, `FUN_14059c210`, keeps a `UnitProperty2` row only when its `profiencyFlagEnum` is all in them); `+0x14` `u32 talentPoints`; `+0x18..+0x3F` `u32 talentIds[10]`; `+0x40/+0x48` `vector<u32> knownSchematics`; `+0x50` `u32 xp`; `+0x54` `u32 currentTier`; `+0x58/+0x60` `vector<{u32 schematicId, f32 x, f32 y}> knownCoords`; `+0x68/+0x70` `vector<TradeskillSchematic2*> allSchematics`; `+0x78/+0x80` bitset of schematics crafted/seen.
- **`world + 0x16A8..+0x18B7`**: 66 persistent `TradeskillBonus` accumulators (populated by [0x084C TradeskillTalentRecords](../protocol/0x084C-TradeskillTalentRecords.md) in `FUN_1405e57f0`).
- **`world + 0x18B8..+0x1ACF`**: `u32 hasActiveSessionBonuses` (`+0x18B8`) + 66 per-craft session `TradeskillBonus` accumulators (`+0x18C0..+0x1ACF`, reset by `FUN_1405e65b0`).
- **`world + 0x1AD0..+0x1B33`**: Active craft session (`+0x1AD0` `schematicId`, `+0x1AD4` `craftCount`, `+0x1AD8` `startTick`, `+0x1ADC..+0x1AE7` `packedSocketProps[8]` + `hasSocketProps`, `+0x1AE8..+0x1AFF` `hasGroups` + `socketGroupMasks[5]`, `+0x1B00` `globalCatalystItemId`, `+0x1B04..+0x1B13` `trialCatalystItemIds[4]`, `+0x1B18` `additiveCount`, `+0x1B1C` `usedCatalystCount`, `+0x1B20/+0x1B24` `curX / curY`, `+0x1B28` `craftRadiusMod`, `+0x1B2C` `critRadiusMod`, `+0x1B30` `discoverRadiusMod`).
- **`world + 0x1B34 / +0x1B38`**: `u32 hasRelearnCooldown` and `u32 relearnCooldownEndTick` (`relearn_cooldown_sec * 1000 + curTick` from `0x0856`; `CraftingLib.GetRelearnCooldown` `FUN_140593ec0` returns `(endTick - curTick) * (1.0 / 86400000.0)` in fractional **days**, constant `0x140b79ca8 = 1.1574074e-8f`).

### 1.2 Complete `Tradeskill.tbl` Catalog (`13` Rows) `[code][table]`

`Tradeskill.tbl` (`0x2C` bytes/row, accessed via `FUN_140242cf0` / `FUN_140242da0`) defines 13 professions using a 5-bit `flags` mask (`+0x0C`):
- `0x01`: **`bIsHobby`** (`GetTradeskillInfo` `FUN_140592910`)
- `0x02`: **`bIsHarvesting`**
- `0x04`: **`bIsCircuitBoardCrafting`**
- `0x08`: **`bIsCoordinateCrafting`**
- `0x10`: **`bIsAutoLearn`**

| `ID` | Name (`CodeEnumTradeskill`) | `flags` | Category / Craft UI | `maxAdditives` | Axis Names (`+N, +E, -S, -W`) | Root `AchCategory` |
|---:|---|---|---|---:|---|---:|
| `1` | **Weaponsmith** | `0x04` | Primary — Circuit Board | `0` | — | `15` |
| `2` | **Cooking** | `0x09` | Hobby — Coordinate Grid | `3` | *Savory, Spicy, Sweet, Sour* | `76` |
| `12` | **Armorer** | `0x04` | Primary — Circuit Board | `0` | — | `16` |
| `13` | **Mining** | `0x02` | Primary — Gathering | `0` | — | `282` |
| `14` | **Outfitter** | `0x04` | Primary — Circuit Board | `0` | — | `17` |
| `15` | **Survivalist** | `0x02` | Primary — Gathering | `0` | — | `284` |
| `16` | **Technologist** | `0x08` | Primary — Coordinate Grid | `3` | *Water, Air, Earth, Fire* | `298` |
| `17` | **Architect** | `0x08` | Primary — Coordinate Grid | `3` | *Function, Synthetic, Organic, Aesthetic* | `299` |
| `18` | **Relic Hunter** | `0x02` | Primary — Gathering | `0` | — | `283` |
| `19` | **Fishing** *(unreleased)* | `0x03` | Hobby — Gathering | `0` | — | `0` |
| `20` | **Farmer** | `0x13` | Hobby — Gathering (`AutoLearn`) | `0` | — | `0` |
| `21` | **Tailor** | `0x04` | Primary — Circuit Board | `0` | — | `18` |
| `22` | **Runecrafting** | `0x10` | System (`AutoLearn`) | `0` | — | `0` |

### 1.3 Level Unlock, Two-Primary-Profession Cap, Swap & Relearn Rules `[code][table][lua]`

1. **Feature Unlock Levels (`LevelUpUnlock.tbl`, `[table]`):**
   - **Level 10**: `LUU 128` (*Tradeskills*). Capital hub breadcrumbs (`Q10457` Thayd / `Q10458` Illium) and starter zone trainers become available at L10.
   - **Level 15**: `LUU 131` (*Runecrafting*, tutorial quests `Q9096 -> Q9097` Thayd / `Q9100 -> Q9101` Illium). (`LUU 133` *Rune Sets* is L30.)
2. **Primary Profession Cap (`knMaxTradeskills = 2`) & Hobbies (`[code][table][lua]`):**
   - Universal trainers (`Creature2.tradeSkillIdTrainer == -1` at `+0x40` in `Unit:GetTrainerTradeskills`, `FUN_14065efc0`) list the **9** professions where `(flags & 0x01) == 0 && (flags & 0x10) == 0`: Weaponsmith (`1`), Armorer (`12`), Mining (`13`), Outfitter (`14`), Survivalist (`15`), Technologist (`16`), Architect (`17`), Relic Hunter (`18`), and Tailor (`21`).
   - Stock `TradeskillTrainer.lua` enforces **`knMaxTradeskills = 2`** active primary professions. Learning a 1st or 2nd sends **C2S [0x0857 LearnTradeskillRequest](../protocol/0x0857-LearnTradeskillRequest.md)** `{ tradeskill_id = new_id, swapped_tradeskill_id = 0 }` (`CraftingLib.LearnTradeskill`, `FUN_140593db0`). Selecting a 3rd requires picking one of the 2 active professions to abandon/swap out (`swapped_tradeskill_id = old_id`).
   - **Hobbies & Auto-Learned Professions bypass the 2-slot cap (`[code][table]`):**
     - **Farmer (`20`)** and **Runecrafting (`22`)** carry `flags & 0x10` (`bIsAutoLearn`): the server includes both as active (`flags = 1`) in [0x0856 TradeskillState](../protocol/0x0856-TradeskillState.md) for every character.
     - **Cooking (`2`)** (`flags = 0x09`) is learned from a dedicated Cooking trainer (`Creature2.tradeSkillIdTrainer == 2`) via `0x0857 { tradeskill_id = 2, swapped_tradeskill_id = 0 }` or via `SpellEffectType 41` (*Learn Tradeskill*, `Spell4 34699` -> `dataBits00 = 2`).
3. **Abandoning, Relearning Cost & Cooldown (`FUN_140593f30`, `FUN_1405e6ec0`, `GF 1071`, `[code][table]`):**
   - Abandoning a primary profession via `0x0857` preserves its `xp`, `talent_points`, `talent_ids`, `knownSchematics`, and `knownCoords` on the character, clearing only bit `0` of `flags` (`isActive = 0` via `0x0860`, which triggers localized floater `215978` in `FUN_1405e52f0`).
   - **`CraftingLib.GetRelearnCost(tradeskillId)` (`FUN_140593f30`):** when `isActive == 0` and `currentTier >= 1`, reads `TradeskillTier[currentTier].relearnCost` (`+0x30`, `u64` Copper in `CurrencyType 1` Credits):
     - **Tier 1 (*Novice*)**: **`0c`** (free for all 9 primary professions).
     - **Tier 2 (*Apprentice*)**: **`10,000c` (`1g`)** for all 9 primary professions (T3 = `25g`, T4 = `50g`, T5–T6 = `2p 50g`).
   - **Expected Relearn Cooldown Curve (`FUN_1405e6ec0`, `GameFormula 1071` `{f0=1.5, f1=0.7, f2=0.8, f3=-2.9}`):**
     $$\text{cooldownDays}(\text{tier}) = \left\lceil 1.5 \cdot \ln(\text{tier} + 0.7) - 2.9 \right\rceil$$
     For **Tier 1** ($\lceil 1.5 \ln(1.7) - 2.9 \rceil = -2$) and **Tier 2** ($\lceil 1.5 \ln(2.7) - 2.9 \rceil = -1$), the formula evaluates to $\le 0$ (**0 days cooldown at Tiers 1–2** `[code][table]`). Even at Tier 6 ($\lceil 1.5 \ln(6.7) - 2.9 \rceil = 0$), Build 16042 constants yield `<= 0` days unless the server sends a non-zero `relearn_cooldown_sec` in `0x0856`.

### 1.4 World Station, Trainer & Node Interaction Types (`0x07EA` / `world + 0x66C8`) `[code][table]`

| Interaction Hex (Dec) | Role | `Creature2` Column / Filter | Client Check / Cancel Message `[code]` |
|---|---|---|---|
| `0x2B` (`43`) | Tradeskill Trainer | `Creature2.tradeSkillIdTrainer` (`+0x40`: `-1` all 9 primary, `>0` single ID) | `Event_CancelTradeskillTraining` (`FUN_14042f0b0` -> C2S [0x07EA SetInteraction](../protocol/0x07EA-SetInteraction.md) `{0, 0x65}`) |
| `0x2C` (`44`) | Crafting Station | `Creature2.tradeSkillIdStation` (`+0x44`: `-1` universal station e.g. `21793`/`23172`, `2` Cooking Grill `6999` / Fire Pit `27394`, `1` Weapons `56722`, `12` Armor `56724`) | `CraftingLib.IsAtCraftingStation` (`FUN_14059b270`), `Event_CancelCrafting` (`FUN_14042f0e0` -> `0x0237`) |
| `0x4F` (`79`) | Engraving Station | Runecrafting (`tradeSkillId == 22`, e.g. `49962`) | `CraftingLib.IsAtEngravingStation` (`FUN_14059b2b0`), `Event_CancelEngravingStation` -> `0x07EA {0, 0x65}` |
| `0x53` (`83`) | Harvesting Node | `Creature2.tradeskillHarvestingInfoId` (`+0xA8` -> `TradeskillHarvestingInfo.tbl`) | `FUN_14039d8c0` -> C2S [0x0943](../protocol/0x0943-ItemUseRequest.md) (`WeaponTool`) or [0x00E3](../protocol/0x00E3-DefaultAttackRequest.md) (Farmer) |
| `0x57` (`87`) | Master Craftsman | Universal (`tier == 0 && (flags & 0x04) != 0`) blueprint NPC | `CraftingLib.IsAtMasterCraftsman` (`FUN_14059b230`), `Event_CancelMasterCraftsman` (`FUN_14042f410` -> `0x07EA {0, 0x65}`) |

---

## 2. `TradeskillTier.tbl`, XP Sources, Auto-Learn Invariant & Tier-Up Rules (Tiers 1–2)

### 2.1 `TradeskillTier.tbl` Schema & Complete Tiers 1–2 Progression Table `[table]`

`TradeskillTier.tbl` (`0x40` bytes/row, `56` rows, looked up via `FUN_140246480`) stores cumulative `requiredXp` (`+0x0C`), `learnXp` (`+0x10`, `0` on all 56 rows), `craftXp` (`+0x14`), `firstCraftXp` (`+0x18`, `0` on all 56 rows), `questXp` (`+0x1C`), `failXp` (`+0x20`), `itemLevelMin` (`+0x24`), `maxAdditives` (`+0x28`, `0` on all T1–T2 rows, deferring to `Tradeskill.maxAdditives`), `relearnCost` (`+0x30`, `u64` Copper), and `achievementCategoryId` (`+0x38`).

| Profession (`ID`) | T1 `ID` (*Novice*) | T1 `reqXp` | T1 `craftXp / questXp / failXp` | T1 `ilvlMin` | T2 `ID` (*Apprentice*) | T2 `reqXp` (Tier-Up) | T2 `craftXp / questXp / failXp` | T2 `ilvlMin` | T2 `relearnCost` | T3 `reqXp` (End of T2) |
|---|---:|---:|---|---:|---:|---:|---|---:|---:|---:|
| **Weaponsmith (`1`)** | `1` | `0` | `10 / 18 / 2` | `10` | `2` | **`270`** | `20 / 72 / 4` | `20` | `10,000c` (`1g`) | `1,710` |
| **Armorer (`12`)** | `9` | `0` | `10 / 18 / 2` | `10` | `10` | **`270`** | `20 / 72 / 4` | `20` | `10,000c` (`1g`) | `1,710` |
| **Outfitter (`14`)** | `15` | `0` | `10 / 18 / 2` | `10` | `16` | **`270`** | `20 / 72 / 4` | `20` | `10,000c` (`1g`) | `1,710` |
| **Tailor (`21`)** | `66` | `0` | `10 / 18 / 2` | `10` | `67` | **`270`** | `20 / 72 / 4` | `15` | `10,000c` (`1g`) | `1,710` |
| **Technologist (`16`)** | `34` | `0` | `10 / 45 / 2` | `10` | `35` | **`450`** | `40 / 180 / 8` | `3` | `10,000c` (`1g`) | `2,160` |
| **Architect (`17`)** | `40` | `0` | `2 / 10 / 0` | `5` | `41` | **`25`** | `4 / 40 / 0` | `15` | `10,000c` (`1g`) | `150` |
| **Mining (`13`)** | `8` | `0` | `60 / 60 / 0` | `0` | `21` | **`1,200`** | `180 / 180 / 0` | `0` | `10,000c` (`1g`) | `4,500` |
| **Survivalist (`15`)** | `28` | `0` | `50 / 50 / 0` | `0` | `29` | **`1,200`** | `150 / 150 / 0` | `0` | `10,000c` (`1g`) | `4,500` |
| **Relic Hunter (`18`)** | `46` | `0` | `50 / 50 / 0` | `0` | `47` | **`1,200`** | `100 / 100 / 0` | `0` | `10,000c` (`1g`) | `4,400` |
| **Cooking (`2`)** | `65` | `0` | `0 / 0 / 0` | `1` | — | — | *(Single tier `1` in `TradeskillTier.tbl`)* | — | `0c` | — |
| **Farmer (`20`)** | `58` | `0` | `0 / 0 / 0` | `1` | — | — | *(Single tier `1` in `TradeskillTier.tbl`)* | — | `0c` | — |
| **Runecrafting (`22`)** | `76` | `0` | `0 / 0 / 0` | `0` | — | — | *(Single tier `1` in `TradeskillTier.tbl`)* | — | `0c` | — |

*(Note: Unreleased Fishing `19` has `Tier 52` `tier=1` `0 XP` and an orphan `Tier 80` `tier=7` `100 XP` `[table]`.)*

### 2.2 Client Tier Derivation & Mandatory `bIsAutoLearn` Non-Duplication Invariant `[code][table]`

The wire protocol (`0x0856` and `0x0860`) **never** transmits a tier number. Instead, both `FUN_1405e4cd0` (`0x0856` snapshot) and `FUN_1405e52f0` (`0x0860` update) compute `prof->currentTier` (`1..maxTier`) as the highest `tier` whose `TradeskillTier.requiredXp <= prof->xp`.

> [!IMPORTANT]
> **Mandatory Server Non-Duplication Invariant for `bIsAutoLearn` (`TradeskillSchematic2.flags & 0x01`) `[code]`:**
> 1. On world login (`0x0856`, `FUN_1405e4cd0`), after copying `msg.schematic_ids` verbatim into `prof->knownSchematics`, the client walks all `TradeskillSchematic2.tbl` rows and **unconditionally appends** every schematic with `(flags & 0x01) != 0` and `tier <= prof->currentTier` without checking for duplicates!
> 2. On tier-up (`0x0860`, `FUN_1405e52f0` at `0x1405e5674..0x1405e56ed`), whenever `newTier > oldTier`, the client walks `TradeskillSchematic2.tbl` and calls `FUN_1405e5900` locally for every schematic of that profession with `(flags & 0x01) != 0`, `tier <= newTier`, and not already in `knownSchematics` (firing `CraftingSchematicLearned` locally).
> 3. `FUN_1405e5900` (also the handler for [0x085F TradeskillState085F](../protocol/0x085F-TradeskillState085F.md)) appends directly to `prof->knownSchematics` **without deduplicating**.
>
> **Therefore, the server MUST:**
> - **Omit** all `bIsAutoLearn` (`(flags & 0x01) != 0`) schematics from `0x0856.schematic_ids` (persist and send only schematics unlocked via Tech-Tree achievements, schematic items/`SpellEffectType 38`, quests/`Quest2Reward type 5`, or coordinate discovery).
> - **Never** send `0x085F` for `bIsAutoLearn` schematics when a player learns a profession or advances to a new tier.

### 2.3 Tradeskill XP Sources, Quest Percentage Formula & Packet Ordering `[code][table][lua]`

1. **Crafting & Gathering XP (`TradeskillTier.craftXp` / `failXp`, `[table][candidate]`):**
   - Completing a schematic of tier $t$ awards `TradeskillTier[t].craftXp` on success (`passed = 1`, scaled by `craft_count` on multi-craft `[candidate]`) or `TradeskillTier[t].failXp` on failure (`passed = 0`) `[table][candidate]`.
   - Depleting a gathering node whose `TradeskillHarvestingInfo.tradeSkillTierId` references tier row $T$ awards `TradeskillTier[T].craftXp` (`60 / 180` Mining, `50 / 150` Survivalist, `50 / 100` Relic Hunter) `[table][candidate]`. Whether crafting grey/lower-tier schematics after advancing to a higher tier grants full `craftXp` or caps/decays is server-only `[unproven]`.
2. **Quest Tradeskill XP Formula (`Quest2Reward` `quest2RewardTypeId == 4`, `FUN_1405be210`, `[code][table]`):**
   - In `Quest2Reward.tbl`, `objectId` is a `TradeskillTier.tbl` ID and **`objectAmount` is a percentage (`100` = `100%`) of `TradeskillTier[objectId].questXp` (`+0x1C`)**, **not** a raw XP integer! `FUN_1405be210` computes the exact XP displayed in QuestLog/Trainer UI:
     $$\Delta\text{XP}_{\text{quest}} = \begin{cases} \text{tier.questXp} & \text{if } \text{objectAmount} = 100 \\ \left\lfloor \text{objectAmount} \times 0.01 \times \text{tier.questXp} \right\rfloor & \text{otherwise} \end{cases}$$
   - **Worked Capital Quest Examples (`[code][table]`):**
     - Capital Type 33 trainer tutorials (`Q10209`, `Q10212`, `Q10214`, `Q10215`, `Q10278`, `Q10291`, `Q10297`, `Q10334`): `objectAmount = 50`, `questXp = 18` -> $\lfloor 50 \times 0.01 \times 18 \rfloor = \mathbf{9\text{ XP}}$.
     - Capital T1 Gear Work Orders (*Training / Prototype / Capstone*, e.g. `Q10146 / Q10168 / Q10188`): `objectAmount = 75 / 100 / 125`, `questXp = 18` -> **`13 / 18 / 22` XP** (at T2 `questXp = 72` -> **`54 / 72 / 90` XP**).
     - Capital T1 Technologist Work Orders (`Q9975..Q9977`, `Q9993..Q9995`): `objectAmount = 100 / 166 / 275`, `questXp = 45` -> **`45 / 74 / 123` XP** (at T2 `questXp = 180` -> **`180 / 298 / 495` XP**).
     - Capital T1 Architect Work Orders (`Q9987..Q9989`, `Q10005..Q10007`): `objectAmount = 100 / 166 / 275`, `questXp = 10` -> **`10 / 16 / 27` XP** (at T2 `questXp = 40` -> **`40 / 66 / 110` XP**).
3. **Craft Completion Packet Ordering (`CraftingSummaryScreen.lua`, `[code][lua]`):**
   - On craft completion, the server **must** send **S2C [0x0853 CraftState0853](../protocol/0x0853-CraftState0853.md) strictly before S2C [0x0860 TradeskillRecord](../protocol/0x0860-TradeskillRecord.md)** so `CraftingSummaryScreen.lua` snapshots pre-craft XP on `TradeskillEngravingUpdated` / `CraftingCompleted` (`FUN_1405e6690`) before `0x0860` (`FUN_1405e52f0`) updates `prof->xp` and fires `TradeskillLearnedXP`.
4. **Tier Gate vs. XP Threshold (`FUN_140599010`, `FUN_1405e52f0`, `[code][table][unproven]`):**
   - `GetSchematicInfo` (`FUN_140599010`) exposes `achTier` (`FUN_140644e10` — the tier meta-achievement in `Achievement.tbl`, e.g. *Novice Weaponsmith*) on `bIsAutoLearn` schematics for UI progress display, while `FUN_1405e52f0` advances `prof->currentTier` purely on `prof->xp >= requiredXp` (`TradeskillTier.tbl` has no `prerequisiteId` column). Whether retail servers capped `xp` at `requiredXp - 1` until a tech-tree gate was met or allowed pure XP tier-ups is `[unproven]`; pure `xp >= requiredXp` matches all client checks.

---

## 3. `TradeskillSchematic2.tbl`, Tech Tree, Talents & 66-Slot `TradeskillBonus` Engine

### 3.1 `TradeskillSchematic2.tbl` Schema & Flags (`2,867` Rows) `[code][table]`

`TradeskillSchematic2.tbl` (`0x80` bytes/row, looked up via `FUN_140245c00`) drives all crafting recipes:
- **Core & Output (`+0x00..+0x20`)**: `ID` (`+0x00`), `localizedTextIdName` (`+0x04`), `tradeSkillId` (`+0x08`), `item2IdOutput` (`+0x0C`), `item2IdOutputFail` (`+0x10`), `outputCount` (`+0x14`), `lootId` (`+0x18`, server-only `[candidate]`), `tier` (`+0x1C`, `0` = universal Master Craftsman, `1..6` = Novice..Master), `flags` (`+0x20`).
- **Materials (`+0x24..+0x48`)**: up to 5 slots `item2IdMaterial00..04` (`+0x24..+0x34`) and `materialCost00..04` (`+0x38..+0x48`).
- **Coordinate Grid & Discovery (`+0x4C..+0x7C`)**: `tradeskillSchematic2IdParent` (`+0x4C`), `vectorX` (`+0x50`, `f32`), `vectorY` (`+0x54`, `f32`), `radius` (`+0x58`, `f32`), `critRadius` (`+0x5C`, `f32`), `item2IdOutputCrit` (`+0x60`), `outputCountCritBonus` (`+0x64`), `priority` (`+0x68`), `maxAdditives` (`+0x6C`), `discoverableQuadrant` (`+0x70`, `0..3`), `discoverableRadius` (`+0x74`, `f32`), `discoverableAngle` (`+0x78`, `f32`), `tradeskillCatalystOrderingId` (`+0x7C`).

**Schematic `flags` (`+0x20`, decoded in `FUN_140599010` lines 8635–8745, `[code]`):**

| Bit | Lua Field (`GetSchematicInfo`) | Client Meaning `[code][table]` |
|---|---|---|
| `0x01` | `bIsAutoLearn` | Automatically added to `knownSchematics` when `tier <= currentTier` (`FUN_1405e4cd0`, `FUN_1405e52f0`). |
| `0x02` | *(discoverable variant)* | Sub-schematic (`parent != 0`) hidden on the coordinate grid until revealed via [0x085E TradeskillState085E](../protocol/0x085E-TradeskillState085E.md) / `0x0856.known_coordinates`. |
| `0x04` | `bIsOneUse` (`bIsUniversal` if `tier == 0`) | Consumes schematic blueprint item (`item2IdMaterial00`); when `tier == 0 && (flags & 0x04) != 0`, `bIsUniversal = true` and requires Master Craftsman `0x57` (`FUN_1405a1df0`, `FUN_1405a1ee0`). |
| `0x08` | `bIsAutoCraft` | Skips coordinate/circuit minigame UI and casts spell `70386` directly via [0x0852](../protocol/0x0852-CraftItemRequest.md) (`cast_token != 0`), e.g. Technologist *Medishots* `SCH 270`, *Extracts/Serums* `SCH 2954..2965`, *Power Cores* `SCH 2991/2982`. |

**Tiers 1–2 Gear Schematic Structure (`[table]`):**
- In Weaponsmith (`1`), Armorer (`12`), Outfitter (`14`), and Tailor (`21`), each tier has **18 schematics** (`6` weapon types or `6` armor slots $\times$ 3 quality sub-series):
  - **Training** (`flags = 0x01` `bIsAutoLearn`, Green `q=3`, T1 `ilvl=10 reqLvl=4`, T2 `ilvl=20 reqLvl=14`; `4x` base mat + `2x` vendor component).
  - **Prototype** (`flags = 0x00` tech-tree unlock, Blue `q=4`, T1 `ilvl=12 reqLvl=6`, T2 `ilvl=22 reqLvl=16`; `6x` base + `2x` uncommon + `3x` vendor component).
  - **Capstone** (`flags = 0x00` tech-tree unlock, Purple `q=5`, T1 `ilvl=14 reqLvl=8`, T2 `ilvl=24 reqLvl=18`; `8x` base + `4x` uncommon + `2x` rare + `4x` vendor component).
  - T1 items use `ItemBudget 60` (`[1.0]`) + `ItemStat 440` (1 socket `(4, 0x3F)`); T2 items use `ItemBudget 61` (`[0.5, 0.5]`) + `ItemStat 441` (2 sockets `(4, 0x3F)`). Weapons have `supportPowerPercentage = -0.5` (AP/SP split slider active); armor has `-1.0`.

### 3.2 Tech Tree (`TradeskillAchievement*`) & Talent System (`TradeskillTalentTier.tbl`) `[code][table][lua]`

1. **Tech Tree (`TradeskillTree.lua`, `FUN_140693ff0`, `FUN_140694fe0`):**
   - Tech-tree nodes are standard `Achievement.tbl` rows under `AchievementCategory` group `5` / `46` (`FUN_14074f1e0`), synchronized via [0x00AE AchievementSnapshot](../protocol/0x00AE-AchievementSnapshot.md) and [0x00AF AchievementUpdate](../protocol/0x00AF-AchievementUpdate.md).
   - `TradeskillAchievementLayout.tbl` defines parent prerequisite arrows (`achievementIdParent00..04`) and `(gridX, gridY)` layout.
   - Completing a node grants its `TradeskillAchievementReward.tbl` row on the server:
     - `talentPoints` -> added to `TradeskillRecord.talent_points` (`0x0860` `+0x10`).
     - `tradeskillSchematic2Id00..07` -> learned via **S2C [0x085F TradeskillState085F](../protocol/0x085F-TradeskillState085F.md)** and persisted in `0x0856.schematic_ids`.
     - Passive `TradeskillBonus.tbl` rows with `achievementId == ach.ID` -> added to active modifiers and pushed in **S2C [0x084C TradeskillTalentRecords](../protocol/0x084C-TradeskillTalentRecords.md)**.
2. **Tiers 1–2 Talent Point Budgets & `TradeskillTalentTier.tbl` (`92` Rows, `[code][table]`):**
   - Each profession has up to 10 talent tiers (`tier_index = 0..9` in `STradeskillStatic + 0x210`), each offering up to 5 `TradeskillBonus.tbl` choices (`tradeSkillBonusId00..04`).
   - **Picking a talent (`CraftingLib.PickTradeskillTalent`, `FUN_14059a900`):** converts 1-based Lua `nLevel` to `tier_index = nLevel - 1`, checks `prof->isActive != 0`, `tier_index < 10`, `prof->talentIds[tier_index] == 0`, `prof->talentPoints >= tierRow.pointsToUnlock`, and `talent_id` in `tradeSkillBonusId00..04`, then sends **C2S [0x084E PickTradeskillTalent](../protocol/0x084E-PickTradeskillTalent.md)** `{ tradeskill_id, tier_index, talent_id }`. Note that `pointsToUnlock` is a **cumulative earned threshold**, **not** spent/deducted when picking a talent (`[code][table]`).
   - **Respec Cost (`CraftingLib.GetTradeskillTalentRespecCost`, `FUN_14059aaa0`) & Reset (`0x0858`):**
     - `FUN_14059aaa0` iterates `i = 0..9` and **overwrites** `cost = tierRow[i].respecCost` whenever `prof->talentIds[i] != 0` — i.e., the respec cost is the **`respecCost` of the highest talent tier index with an active selection** (not a sum across tiers!) `[code]`.
     - Currency type is **`CurrencyType 1` (Credits / Copper)** when `(Tradeskill.flags & 0x01) != 0` (`bIsHobby`, i.e. Cooking `2`), and **`CurrencyType 4` (Crafting Vouchers)** for all non-hobby professions `[code]`.
     - Confirming respec (`FUN_14059acb0`) sends **C2S [0x0858 ResetTradeskillTalents](../protocol/0x0858-ResetTradeskillTalents.md)** `{ tradeskill_id }`; server deducts currency (`0x0919`), zeroes `talent_ids[0..9]` (`0x0860`), and refreshes `0x084C`. It sends only for an active profession (`+0x0c`) with at least one `talentIds[i] != 0`; it does **not** check the player's balance (corrected 2026-12-17 from the decompilation; the stock `TradeskillTalents` addon compares `monRespecCost:GetAmount()` with the player's currency before offering the button).
   - **`CraftingLib.GetTradeskillTalents(eTradeskill)` (`FUN_14059a060`):** nothing (zero values) without the tradeskill's static entry; else a list over `talentTierIds[0..9]` that stops at the first id that is 0 or has no `TradeskillTalentTier.tbl` row, each `{ nPointsRequired = pointsToUnlock, tTalents = { { nTalentId, bActive, strIcon = iconPath, strName = text(localizedTextIdName), strTooltip = text(localizedTextIdTooltip) }, ... } }` over the tier's non-zero `tradeSkillBonusId00..04` that have a `TradeskillBonus.tbl` row. `bActive` is `prof->talentIds[i] == bonus` (any profession record, active or not). A truthy second argument also logs the tiers to the client console `[code]`.

| Profession(s) | T1 Tech-Tree Pts | T2 Tech-Tree Pts | T1–T2 Cumulative Pts | Talent Tiers Reachable at L20 (`tier_index`: `pointsToUnlock` -> `respecCost`) `[table]` |
|---|---:|---:|---:|---|
| **WS (`1`), Armorer (`12`), Outfitter (`14`), Tailor (`21`)** | `6` *(21 achs)* | `6` *(21 achs)* | **`12`** | `0`: `3 pts` (`100` Vouchers), `1`: `6 pts` (`200`), `2`: `9 pts` (`300`), `3`: `12 pts` (`400`) *(Tiers `4..9` need `15..30 pts`)* |
| **Technologist (`16`)** | `8` *(13 achs)* | `6` *(12 achs)* | **`14`** | `0`: `4 pts` (`200` Vouchers), `1`: `8 pts` (`400`), `2`: `10 pts` (`400`), `3`: `12 pts` (`1,600`) *(Tier `4` needs `16 pts`)* |
| **Architect (`17`)** | `1` *(14 achs)* | `1` *(20 achs)* | **`2`** | `0`: `1 pt` (`200` Vouchers), `1`: `2 pts` (`400` Vouchers) *(Tiers `2..4` need `3..5 pts`)* |
| **Cooking (`2`)** | `40` *(40 achs)* | — | **`40`** | `0..7`: `5, 10, 15, 20, 25, 30, 35, 40 pts` (`100c, 200c, 400c, 800c, 16s, 32s, 64s, 1g 28s` Credits) |
| **Mining (`13`), Survivalist (`15`), Relic Hunter (`18`)** | `0` | `0` | **`0`** | *(No rows in `TradeskillTalentTier.tbl`)* |

### 3.3 The 66-Slot `TradeskillBonus` Accumulator Engine (`0x084C`) `[code][table]`

Each `TradeskillBonus.tbl` row (`248` rows) carries up to 3 effects `(tradeskillBonusEnum00..02, objectIdPrimary00..02, objectIdSecondary00..02, objectIdTertiary00..02, value00..02, valueInt00..02)`. The server flattens all active talent and passive tech-tree effects into `TradeskillTalentBonusEntry` records (`slot_index 0..65`, `filter_1..3`, `float_modifier`, `int_modifier`) in **S2C [0x084C TradeskillTalentRecords](../protocol/0x084C-TradeskillTalentRecords.md)**.

`FUN_14079e860` initializes 66 accumulator slots per bank (`world + 0x16A8` persistent and `world + 0x18C0` session) with 4 accumulation modes:
- **Mode `0` (Boolean OR, default `0`)**: slots `12, 13, 25`.
- **Mode `1` (Replace ID `int_modifier`, queried via `FUN_14079e710`)**: slots `4, 7, 63`.
- **Mode `2` (Additive `int`/`float`, default `0`)**: slots `0..3, 6, 8, 9, 11, 21, 23, 24, 26..62, 64`.
- **Mode `3` (Multiplicative `float`, default `1.0f`)**: slots `5, 10, 14, 15, 16, 17, 18, 19, 20, 22, 65`.

Matching rules (`FUN_1405e6140` float, `FUN_1405e6300` int, `FUN_1405e6230` directional): an entry in `0x084C` applies when each non-zero `filter_k` (`1..3`) equals the caller's argument (`filter_k == 0` is a wildcard). For directional additive bonuses (`FUN_1405e6230`), `filter_3` is matched against the additive's dominant axis (`0` = zero vector, `1` = $+X$ East, `2` = $+Y$ North, `3` = $-X$ West, `4` = $-Y$ South, breaking ties by $|X| \ge |Y|$ vs $|Y| > |X|$).

**Exhaustive Catalog of All 17 `TradeskillBonus` Slots Read by Client C++ Code (`[code][table]`):**

| Slot (`Hex`) | Mode | `(filter_1, filter_2, filter_3)` | Client Reader(s) | Exact Client Formula & Effect `[code]` |
|---:|---:|---|---|---|
| `1` (`0x01`) | `2` Add | `(tradeskillId, outItemType, 0)` | `FUN_1405a3e60` | **Circuit Fail Chance Buff (`%` pts)**: `fFailChanceBuff = slot1 * 0.01f`; `failChance = unbuffedFail * (1.0f - fFailChanceBuff)`. |
| `2` (`0x02`) | `2` Add | `(tradeskillId, outItemType, 0)` | `FUN_1405a3e60` | **Circuit Extra Fail Cap (`%` pts)**: `baseFailCap = min(0.80f, 0.30f + slot2 * 0.01f)` (`GF 1246`). |
| `3` (`0x03`) | `2` Add | `(tradeskillId, outItemType, 0)` | `FUN_1405a3e60` | **Circuit Extra Max Charge Steps**: `nChargeCap = min(512, 128 + slot3 * 32)` (`GF 1229`). |
| `6` (`0x06`) | `2` Add | `(tradeskillId, outItemType, matItemType)` | `FUN_140599010`, `FUN_1405e5b90`, `FUN_1405a1970` | **Material Cost Reduction**: flat integer subtracted from `materialCost[i]` (floored at `min(baseCost, GF1257.i0/i1)` = `0`, hiding materials reduced to `0` in `GetSchematicInfo`). |
| `7` (`0x07`) | `1` Repl | `(tradeskillId, outItemType, matItemId)` | `FUN_140599010`, `FUN_1405e5b90`, `FUN_1405e6430` | **Material Item Substitution**: replaces `item2IdMaterial[i]` with `int_modifier` (`Item2.tbl` ID). |
| `8` (`0x08`) | `2` Add | `(tradeskillId, outItemType, 0)` | `FUN_1405a3e60` | **Circuit Socket Mismatch Penalty Reduction (`%` pts)**: `fMismatchPenalty = max(0.05f, 0.25f - slot8 * 0.01f)` (`GF 1246`). |
| `9` (`0x09`) | `2` Add | `(tradeskillId, outItemType, 0)` | `FUN_1405a3e60` | **Circuit Charge Step Precision Exponent**: `nChargeIncrement = max(1, 32 >> slot9)` (`0 -> 32`, `1 -> 16`, `2 -> 8`; `GF 1229`). |
| `10` (`0x0A`) | `3` Mul | `(tradeskillId, outItemType, 0)` | `FUN_140599010`, `FUN_14059e9a0` | **Output Stack Multiplier**: `nCount = (uint32)(schematic.outputCount * slot10)`. |
| `14` (`0x0E`) | `3` Mul | `(tradeskillId, 0, axisDir 1..4)` | `FUN_14059b7c0`, `FUN_14041bf80`, `FUN_140675320` | **Additive Copper Cost Multiplier** (directional): `cost = (uint64)(additiveBuyPrice * slot14)`. |
| `15` (`0x0F`) | `3` Mul | `(tradeskillId, 0, axisDir 1..4)` | `FUN_14041a270`, `FUN_1406744d0` | **Additive Vector `(vectorX, vectorY)` Multiplier** (directional). |
| `16` (`0x10`) | `3` Mul | `(tradeskillId, 0, axisDir 1..4)` | `FUN_14041a270`, `FUN_1406744d0` | **Additive Scatter `radius` Multiplier** (directional). |
| `17` (`0x11`) | `3` Mul | `(tradeskillId, outItemType, 0)` | `FUN_14059e9a0` | **Coordinate Target Circle `radius` Multiplier**. |
| `20` (`0x14`) | `3` Mul | `(tradeskillId, outItemType, 0)` | `FUN_14059e9a0` | **Coordinate Discovery Band Half-Width Multiplier**: `halfWidth = slot20 * sub.radius * discover_radius_mod`. |
| `21` (`0x15`) | `2` Add | `(tradeskillId, outItemType, 0)` | `FUN_1405a3e60` | **Circuit AP/SP Split Slider Precision Exponent**: `stepsEachWay = 1 << slot21` (`0 -> 1`, `1 -> 2`, `2 -> 4`). |
| `22` (`0x16`) | `3` Mul | `(tradeskillId, outItemType, 0)` | `FUN_14059f9c0`, `FUN_1405a0660` | **Circuit Copper Crafting Fee Multiplier**: `monCraftingCost = (int64)(buyPrice * 0.125f * slot22)`. |
| `26` (`0x1A`) | `2` Add | `(tradeskillId, outItemType, 0)` | `FUN_14059b7c0`, `FUN_14059e9a0` | **Bonus Max Additives**: `maxAdditives = baseMaxAdditives + slot26`. |
| `27` (`0x1B`) | `2` Add | `(0, 0, 0)` | `FUN_14059b7c0`, `FUN_14059bc00` | **Hobby Additive Tier Unlock** (Cooking `2`): unlocks additives up to `tier <= 1 + slot27` (`0..4 -> Tiers 1..5`). |

All remaining `TradeskillBonusEnum` IDs present in `TradeskillBonus.tbl` (such as `18` coordinate crit radius multiplier — reflected on the wire via `0x0854.crit_radius_mod` — `19` material refund chance, `24` catalyst save chance, `25` Architect FABkit tier unlock, etc.) have **zero client C++ readers** and are evaluated exclusively on the server `[code][table][candidate]`.

---

## 4. Supply Satchel (`0x012A`, `0x0184`, `0x0199`) & Crafting Container Consumption

1. **`TradeskillMaterial.tbl` (`300` Rows, IDs `1..378`) & `item2IdStatRevolution` (`[code][table]`):**
   - Stored in `world + 0x148` as `u16 counts[512]` (seeded on login from `0x025E` `block_f0`, updated live by **S2C [0x0199 SupplySatchelCount](../protocol/0x0199-SupplySatchelCount.md)** in `FUN_1403c0d70`).
   - `FUN_1403c0d70` (`lVar2 + 0x04`), `Unit:GetSupplySatchelItems` (`FUN_14065d2f0`), and `GetAvailablePowerCores` (`FUN_14059c630`) all read **`TradeskillMaterial.item2IdStatRevolution` (`+0x04`)**, **never** legacy `item2Id` (`+0x08`)! For example, `TradeskillMaterial 1` maps to `78089` (*Sign of Fire*, Runecrafting) whereas legacy `item2Id = 12542` was pre-F2P *Iron Chunk*; F2P *Iron Chunk* (`81821`) is `TradeskillMaterial 165` (`item2IdStatRevolution = 81821`). Rows with `item2IdStatRevolution == 0` are deprecated and hidden.
2. **Per-Material Satchel Capacity (`RewardProperty 25` + `Entitlement 71`, `[code][table]`):**
   - `FUN_14065d2f0` queries `FUN_1403abfe0(world + 0x1BF8, 0x19, 0)` (`RewardProperty 25`, synced via `0x092C RewardProperties`).
   - In `RewardPropertyPremiumModifier.tbl` (`premiumSystemEnum = 1` F2P/Hybrid):
     $$\text{SatchelCap} = 250 + 1 \times \text{count}(\text{Entitlement } 71)$$
     Base capacity is **`250` per material** (`RPPM 85`), expandable up to **`1,250`** via *Extra Supply Satchel Slots* (`Entitlement 71`, `maxCount = 1000`, `RPPM 224`; wire `u16` max `65,535`).
   - `Unit:GetSupplySatchelItems([nMinCount])` (`FUN_14065d2f0`) always returns one table, empty unless the unit is the local player. `nMinCount` is `lua_tointeger` of the argument, `1` when absent or nil; rows with a smaller count are skipped, as are rows whose item has no record or no material (`Item + 0x1c8`, `FUN_1404422f0`: the last row below ID `512` naming the item). The table is keyed by `TradeskillMaterialCategory` name; each value is an array of `{ idLocation, itemMaterial (Game.ItemData), nCount, nMaxStackCount (reward property 25) }`. Rows are walked in table order: the list so far is stored under its category's name when a row of another category starts, a category without a row is dropped, and rows of category `0` join the next category's list.
3. **Deposit (`0x012A`), Withdraw (`0x0184`) & Client `DDSupplySatchelItem` 8-Bit Truncation Bug (`[code][lua]`):**
   - `Item:CanMoveToSupplySatchel` (`FUN_140419e70`) returns `true` iff `item->tradeskillMaterialId != 0` (`+0x1C8`). `Item:MoveToSupplySatchel` (`FUN_140419ef0`) sends **C2S [0x012A ItemToSupplySatchel](../protocol/0x012A-ItemToSupplySatchel.md)** `{ item_guid, count }`.
   - Withdrawing via `Item:TakeFromSupplySatchel` (`FUN_14041a050`, double-click / Take button in `SupplySatchel.lua`) sends **C2S [0x0184 ItemFromSupplySatchel](../protocol/0x0184-ItemFromSupplySatchel.md)** with the full 14-bit `material_id` (`1..378`) and `destination = {300, 0xFFFFFFFF}`.
   - **Client Bug (`FUN_14065d2f0` -> `FUN_1406d50f0`, `[code]`):** `GetSupplySatchelItems` packs `idLocation = (count << 16) | 0x0600 | (material_id & 0xFF)`, and `DDSupplySatchelItem` (`FUN_1406d50f0`) masks `material_id = idLocation & 0xFF` (`0..255`). Dragging any of the 39 materials with `ID >= 256` onto a bag slot sends a truncated `material_id` modulo 256!
4. **Container Scan Masks During Crafting (`FUN_1403ac840`, `[code]`):**
   - `FUN_1403ac840(world + 0xa0, mask, item_id)` sums the stacks (`item + 0x78`, `0` counted as `1`) of the item in each container whose bit is set: `0x001` equipped (`+0x00`, location 0), `0x002` inventory (`+0x18`, location 1), `0x004` bank (`+0x30`, location 2), `0x400` shared realm bank (`+0x48`, location 10), `0x020` location 5 (`+0x60`), `0x100` location 8 (`+0x78`), `0x200` location 9 (`+0x90`); and when `mask & 0x42` the Supply Satchel count of the item's tradeskill material (`Item + 0x1c8`, `world + 0x148`). (Corrected 2026-12-16 from the decompilation: `0x400` is the shared realm bank, not location 5, and the satchel is counted for bit `0x02` too.)
   - **Schematic Materials** (`FUN_140599010`, `FUN_1405e5b90`, `FUN_1405a1970`) scan mask **`0x406`**: the inventory, the Supply Satchel, the character bank — players can craft using materials stored in their personal bank without withdrawing them — and the shared realm bank.
   - **Coordinate Catalysts** (`GetAvailableCatalysts` `FUN_14059be70` and `CraftItem` `FUN_1405a1970`) pass mask **`0x002`** (**Player Inventory Bags ONLY** — Catalysts in the Bank are not usable!).

---

## 5. Client Craft Flows — Auto/Runecrafting, Coordinate Grid & Circuit Overcharge

### 5.1 Dispatch Rule (`FUN_140599010`, `FUN_1405a1970`) & Cast Spell `70386` `[code][table]`

When `CraftingLib.CraftItem(schematicId [, itemCatalyst [, nCraftCount]])` (`FUN_14059bb20` -> `FUN_1405a1970`) runs:
1. Verifies `world + 0x1AD0 == 0` (no active craft session), schematic is in `prof->knownSchematics` (or `bIsOneUse` `flags & 0x04` with `item2IdMaterial00` owned), `tier <= prof->currentTier` (unless `tier == 0`), required station (`0x4F` if `tradeSkillId == 22`, `0x57` if `tier == 0 && (flags & 0x04) != 0`, else `0x2C`), and material counts across mask `0x406` $\ge \text{adjustedCost}_i \times \text{craftCount}$.
2. Routes into **exactly one of three flows**:
   - **Flow 1 (Direct Cast-Backed Craft)**: `(schematic.flags & 0x08) != 0` (`bIsAutoCraft`) **OR** `schematic.tradeSkillId == 22` (*Runecrafting*).
   - **Flow 2 (Coordinate Crafting Grid)**: `(Tradeskill.flags & 0x08) != 0` (*Technologist `16`*, *Architect `17`*, *Cooking `2`*) when `(schematic.flags & 0x08) == 0`.
   - **Flow 3 (Circuit Board Crafting)**: `(Tradeskill.flags & 0x04) != 0` (*Weaponsmith `1`*, *Armorer `12`*, *Outfitter `14`*, *Tailor `21`*, including Universal Master Craftsman `tier == 0 && (flags & 0x04) != 0`).

Every cast-backed craft step (`0x0852` in Flow 1, `0x0850` in Flow 2, `0x084F` in Flow 3) casts **`Spell4` ID `70386`** (*Crafting*, `2,500 ms` cast time, `SpellEffectType 49`, read from **`GameFormula 417`** in `FUN_1405a3ca0`). Moving or cancelling the cast (`0x07F9` / `0x07FA`) fires `CraftingInterrupted` and clears `world + 0x1AD0` (`[code]`).

```mermaid
sequenceDiagram
    participant C as Client (UI Lua + C++)
    participant S as World Server

    alt Flow 1: Auto-Craft (flags & 0x08) or Runecrafting (id == 22)
        C->>S: C2S 0x0852 CraftItemRequest (cast_token != 0, count)
        S-->>C: S2C 0x07FD SpellStartOwn (spell 70386, 2500 ms)
        S-->>C: S2C 0x07FE SpellFinish + Item/Satchel/Money deltas
        S-->>C: S2C 0x0853 CraftState0853 -> S2C 0x0860 TradeskillRecord
    else Flow 2: Coordinate Crafting Grid (Tradeskill.flags & 0x08)
        C->>S: C2S 0x0851 CraftItemExtendedRequest (cast_token = 0, count, global_catalyst_id)
        S-->>C: S2C 0x0854 CraftState0854 (x=0, y=0, radius_mods)
        loop 0 .. maxAdditives (3 + slot 26)
            C->>S: C2S 0x084A AddCraftingAdditive (station, additive_id, trial_catalyst_id)
            S-->>C: S2C 0x0919 Copper delta + S2C 0x0854 CraftState0854 (new curX, curY)
        end
        C->>S: C2S 0x0850 CompleteCraftRequest (cast_token != 0, station, schematic_id)
        S-->>C: S2C 0x0853 CraftState0853 (+ 0x085E/0x085F if discovered) -> S2C 0x0860
    else Flow 3: Circuit Board Crafting (Tradeskill.flags & 0x04)
        C->>S: C2S 0x0852 CraftItemRequest (cast_token = 0, count = 1)
        S-->>C: S2C 0x0854 CraftState0854 (default socket_props & group_masks)
        Note over C: Player sockets Power Core, Microchips, AP/SP & Charge sliders
        C->>S: C2S 0x084F CompleteCraftExtendedRequest (cast_token != 0, core_id, props, ap_sp, deltas[5])
        S-->>C: S2C 0x0853 CraftState0853 -> S2C 0x0860 TradeskillRecord
    end
```

---

### 5.1a Additive and Catalyst Lists (`CraftingLib.GetAvailableAdditives` / `GetAvailableCatalysts`) `[code]` (partial)

- The item database (`DAT_140c658f0`, built by `FUN_1404422f0`) keeps two RB-tree maps keyed by tradeskill id: `+0x188` (`param_1[0x31]`) the items whose `Item2` `tradeskillAdditiveId` (`+0x68`) has a `TradeskillAdditive.tbl` row, keyed by that row's `tradeSkillId` (`+0x04`); `+0x1a8` (`param_1[0x35]`) the same for `tradeskillCatalystId` (`+0x6c`) and `TradeskillCatalyst.tbl` (`+0x04`). Only items that pass the database's own validity filter, and not the ones flagged `0x4000` (`Item2 + 0x7c`, appended after the rest), are listed.
- Each additive list is sorted with `FUN_140029250(list, FUN_1404420b0)`: additive `tier` (`+0x08`) descending, then `Item2 + 0x3c` (`powerLevel`) descending, then the vector length descending as the comparator computes it, `x_a² + y_a²` against `x_a² + y_b²` (the first item's `vectorX` on both sides, so only `vectorY` separates two additives), then `radius` (`+0x14`) descending. Each catalyst list with `FUN_140442220`: catalyst `tier` descending, then `powerLevel` descending. **PROVISIONAL**: a comparator result of -1 is taken to put the first item first (the order these descriptions give); ties keep the item id order in Openstar.
- `GetAvailableAdditives(eTradeskill, schematic)` (`FUN_14059bc00`) lists, for an existing static entry and schematic, the items of map `+0x188` whose additive `tier` (`+0x08`) is at most the schematic's tier (`+0x1c`), or, for a hobby (`flags & 1`), talent bonus 0x1b plus 1 (`FUN_1405e6300`); each pushed as a `Game.ItemData` (`FUN_140415c70`). `GetAvailableCatalysts` (`FUN_14059be70`) walks map `+0x1a8` for items the player holds (`FUN_1403ac840(world + 0xa0, 2)`) whose catalyst `tier` (`+0x08`) equals the schematic's tier, skipping the ones already in the current craft (`world + 0x1ad0` the schematic, `+0x1b04..` the catalysts, count `+0x1b1c`), as `{ nCount, itemCatalyst }` (the count from `FUN_1403ac840`; the key name is the stock `CraftingGrid` addon's). The used list is 0x0854's `additive_ids`, its count `additive_list_count`, not clamped to five.
- `AddAdditive(item[, catalyst])` (`FUN_14059b7c0`) needs the item's additive row, the current craft's schematic and its tradeskill with `flags & 8`, then the schematic's station in range (`FUN_1403a0d20`) before the checks of [0x084A](../protocol/0x084A-AddCraftingAdditive.md); the price it compares with the credits is record `+0x30` (`FUN_14040d160`: the base value when `Item2.currencyTypeId0` and `..1` are both 0, else `currencyAmount0`).
- Built in Openstar (`crates/lua/src/crafting.rs`), without the validity filter (`FUN_140444550`, any item with a record passes) and with the 0x084C bonuses taken as none.

### 5.2 Flow 1: Auto-Craft (`flags & 0x08`) & Runecrafting (`tradeSkillId == 22`) `[code][table][lua]`

1. **Craft Execution (`0x0852`):**
   - `FUN_1405a1970` dismounts (`FUN_14039e400`), starts cast spell `70386` via `FUN_140399630`, sets `world + 0x1AD0 = schematic_id` and `world + 0x1AD4 = craft_count`, and sends **C2S [0x0852 CraftItemRequest](../protocol/0x0852-CraftItemRequest.md)** `{ cast_token = cast_ctx+0x60, station_unit_id, schematic_id, craft_count }`.
   - **Runecrafting Copper Fee (`FUN_14059ff20`, `FUN_1405a1790`, `GameFormula 1257` `datafloat01 = 1.0`, `[code][table]`):**
     $$\text{monCraftingCost}_{\text{rune}} = \left\lfloor 1.0 \times \text{outputItem.buyPriceCopper} \right\rfloor \times \text{craft\_count}$$
     where `outputItem.buyPriceCopper` (`item + 0x90`) uses explicit `currencyAmount0` if non-zero, else the standard `GF 1078` curve $\lfloor 7.5 \cdot P^2 \cdot M_{\text{type}} \cdot M_{\text{qual}} \rfloor$ (see [money-and-loot.md](money-and-loot.md)). Auto-craft schematics (`flags & 0x08`, `tradeSkillId != 22`) have **no copper fee** (`0c`).
2. **Related Engraving Station Operations (`Runecrafting.lua`, `[code][table]`):**
   - **Install Runes (`FUN_14059d250`)**: sends **C2S [0x085B InstallRuneIntoSlotRequest](../protocol/0x085B-InstallRuneIntoSlotRequest.md)** `{ item_guid, runes[] }`.
   - **Add Rune Slot (`FUN_1405a20d0`, `FUN_140513f30`, `GF 962` `{f0=1.0}`)**: sends **C2S [0x0859 RuneSlotAddRequest](../protocol/0x0859-RuneSlotAddRequest.md)**; base success chance in `GF 962` is `1.0` (`100%`).
   - **Clear / Reroll Rune Slot (`FUN_1405a2a60`, `FUN_1405a24f0`, `FUN_140514170`, `GF 964` `{f0=1.0}`)**: sends **C2S [0x085A RuneSlotClearRequest](../protocol/0x085A-RuneSlotClearRequest.md)** / **C2S [0x085C RuneSlotRerollRequest](../protocol/0x085C-RuneSlotRerollRequest.md)**; base reroll success chance in `GF 964` is `1.0` (`100%`), and Engraving Station results arrive via **S2C [0x085D TradeskillNotification085D](../protocol/0x085D-TradeskillNotification085D.md)** (`TradeSkillSigilResult`).

---

### 5.3 Flow 2: Coordinate Crafting Grid (`Technologist 16`, `Architect 17`, `Cooking 2`) `[code][table][lua]`

#### A. Multi-Craft Gate (`nCraftAtOnceMax`) & Session Start (`0x0851` -> `0x0854`) `[code][table]`
- **Multi-Craft Gate (`FUN_1405e47c0`, `GameFormula 1091` `dataint0 = 10`):**
  - `FUN_1405e47c0(prof, rootSchematicId)` checks every child schematic in `DAT_140c65b90 + 0x90` (`FUN_1405be260`). If **all** children of `rootSchematicId` are already in `prof->knownSchematics` (including any discoverable variants), `nCraftAtOnceMax = 10`; if even one child is unknown, `nCraftAtOnceMax = 1`!
- **Global Catalyst Validation (`FUN_1405a1970`, `FUN_1405be550`):**
  - Optional `catalyst_item_id` (`0` if none) must have `TradeskillCatalyst.tier == schematic.tier`, matching `tradeSkillId` (`0` or `schematic.tradeSkillId`), at least one `tradeskillCatalystEnum` in **`{11, 12, 13, 15, 16}`**, and Player Bag (`0x002`) count $\ge \text{craft\_count}$.
  - Sends **C2S [0x0851 CraftItemExtendedRequest](../protocol/0x0851-CraftItemExtendedRequest.md)** `{ header: {cast_token = 0, station_unit_id, schematic_id, craft_count}, catalyst_item_id }`.
  - Server initializes the craft session at `(current_x, current_y) = (0.0, 0.0)`, applies any Global Catalyst multipliers (`11 -> crit_radius_mod`, `12 -> craft_radius_mod`, `13 -> discover_radius_mod`), and replies with **S2C [0x0854 CraftState0854](../protocol/0x0854-CraftState0854.md)**. Client fires `CraftingUpdateCurrent` and opens `CraftingGrid.lua`.

#### B. Grid Geometry, Bonus Radii, Variant Hit Priority & Polar Discovery Bands `[code][table]`
1. **Target Radii & Account Bonuses (`FUN_14059e9a0`):**
   - Root target circle sits at `(schematic.vectorX, schematic.vectorY)` with effective radius:
     $$r_{\text{eff}} = \text{schematic.radius} \times \text{bonus}[17] \times \text{craft\_radius\_mod}$$
   - Critical inner circle (when `critRadius > 0`): $r_{\text{crit}} = \text{schematic.critRadius} \times \text{crit\_radius\_mod}$.
   - **Signature & Cosmic Loyalty Radius Additions (`FUN_14059e9a0`):**
     - `fBonusSignatureRadius`: read from **`GameFormula 1281`** (`{f0=0.0, f1=0.0, f2=0.1}`): **`+0.10`** when `Entitlement 22` (*Signature Player: Benefits*) is active (`0.0` otherwise).
     - `fBonusLoyaltyRadius`: **`0.01 * count(Entitlement 32)`** (*Cosmic Reward: Coordinate Crafting Bonus*, `maxCount = 10` -> up to **`+0.10`**).
     - Stock `CraftingGrid.lua` draws these expanded rings around targets, so the server hit check should add `fBonusSignatureRadius + fBonusLoyaltyRadius` to $r_{\text{eff}}$ `[code][lua][candidate]`.
2. **Known Sub-Schematics & Hit Resolution Order (`FUN_1405e5f20`, `FUN_1405a0050`):**
   - Static sub-schematics (`(flags & 0x02) == 0`) use `(sub.vectorX, sub.vectorY)` directly from `TradeskillSchematic2.tbl`.
   - Known discoverable sub-schematics (`(flags & 0x02) != 0` and in `prof->knownSchematics`) override `(vectorX, vectorY)` with the per-character coordinates stored in `prof->knownCoords` (received via `0x0856.known_coordinates` or [0x085E TradeskillState085E](../protocol/0x085E-TradeskillState085E.md))!
   - `GetCurrentCraft` (`FUN_1405a0050`) iterates known children in **ascending `TradeskillSchematic2.ID` table order** (`FUN_1405be260`) and selects the **first** child satisfying $\sqrt{(x - x_{\text{sub}})^2 + (y - y_{\text{sub}})^2} \le r_{\text{eff,sub}}$ (`nSubSchematicId`, or `0` for the root schematic; note `TradeskillSchematic2.priority` is `0` on all T1–T2 rows and unread by `FUN_1405a0050`).
3. **Undiscovered Sub-Schematics (`(flags & 0x02) != 0` and NOT in `knownSchematics`, `FUN_14059e9a0` at `0x14059f540..0x14059f608`):**
   - On every discoverable (`flags & 0x02`) row in `TradeskillSchematic2.tbl`, **`vectorX` (`+0x50`) and `vectorY` (`+0x54`) store the polar radial distance band `[r_min, r_max]` from `(0, 0)`**, **not** Cartesian `(x, y)`! For example:
     - `SCH 280` (*Serpentlily Medispray*, Tech T2): `vector = (3.0, 3.0)`, `radius = 1.0`, `discoverableAngle = 315.0°`.
     - `SCH 394` (*Tablet Computer*, Arch T1): `vector = (2.6, 3.1)`, `radius = 0.5`, `discoverableAngle = 90.0°`.
     - `SCH 396 / 398` (*Succulent Pig Platter / Marbled Meat Drumstick*, Arch T2): `vector = (2.9, 3.4)` at `180°` and `(4.1, 4.6)` at `270°`, `radius = 0.6`.
     - `SCH 2949` (*Sensory Overloader Field*, Tech T2): `vector = (3.0, 6.0)`, `radius = 1.0`, `discoverableAngle = 315.0°`.
   - `FUN_14059e9a0` computes the compass hint sector displayed on `CraftingGrid.lua`:
     $$\theta_{\text{deg}} = \begin{cases} \text{sub.discoverableAngle} & \text{if } \text{sub.discoverableAngle} > 0 \\ 90^\circ \cdot \text{sub.discoverableQuadrant} + 45^\circ & \text{otherwise} \end{cases}$$
     $$\text{halfWidth} = \text{bonus}[20] \times \text{sub.radius} \times \text{discover\_radius\_mod}$$
     $$\text{fDiscoveryDistanceMin} = \text{sub.vectorX} - \text{halfWidth}, \qquad \text{fDiscoveryDistanceMax} = \text{sub.vectorY} + \text{halfWidth}$$
   - The server generates (per character or per realm `[unproven]`) a Cartesian center $(x_{\text{disc}}, y_{\text{disc}})$ at polar radius $d \in [\text{sub.vectorX}, \text{sub.vectorY}]$ near $\theta_{\text{deg}}$ `[candidate]`.

#### C. Additives (`TradeskillAdditive.tbl`) & Catalysts (`TradeskillCatalyst.tbl`) `[code][table]`
1. **Additives (`FUN_14059bc00`, `FUN_14059b7c0`, `FUN_14041a270`):**
   - Additives are **not** inventory items; `GetAvailableAdditives` (`FUN_14059bc00`) lists all `Item2` rows linked to `TradeskillAdditive.tbl` (`item + 0x1C0`) matching `tradeSkillId` with `additive.tier <= schematic.tier` (or `additive.tier <= 1 + bonus[27]` for Cooking `2`).
   - **Max Additives per Craft**: `baseMax + bonus[26]`, where `baseMax` is the first non-zero of `(schematic.maxAdditives, tier.maxAdditives, tradeskill.maxAdditives)` = **`3`** for Technologist, Architect, and Cooking (`[code][table]`).
   - **Additive Copper Cost (`FUN_14059b7c0`, `FUN_14041bf80`):** paid immediately in Credits (`CurrencyType 1`) when clicked:
     $$\text{additiveCostCopper} = \left\lfloor \text{additiveItem.buyPriceCopper} \times \text{bonus}_{14}(\text{axisDir}) \right\rfloor$$
     (Additive items have `currencyAmount0 = 0`, so `buyPriceCopper` is `GF 1078` $\lfloor 7.5 \cdot P^2 \cdot M_{\text{type}} \cdot M_{\text{qual}} \rfloor$ from the additive item's `powerLevel` and `itemQualityId`!)
   - **Tiers 1–2 Additive Catalog (`TradeskillAdditive.tbl`, `[table]`):**
     - **Technologist (`16`)**:
       - T1 Cardinal (`ilvl=10, q=2`): `18010` *Weak Aether* `(0, +1.0) r=0.4`, `18022` *Weak Hydros* `(+1.0, 0) r=0.4`, `18034` *Weak Petrus* `(0, -1.0) r=0.4`, `18046` *Weak Ignis* `(-1.0, 0) r=0.4`; Long-jump (`ilvl=12`): `23309` *Seething River Clay* `(+2.5, -1.0) r=1.0`, `23310` *Life Tree Compost* `(+1.0, -2.5) r=1.0`.
       - T2 Diagonal (`ilvl=15, q=2`): `18016` *Weak Lunos* `(+1.0, +1.0) r=0.6`, `18028` *Weak Vitae* `(+1.0, -1.0) r=0.6`, `18040` *Weak Fraxinus* `(-1.0, -1.0) r=0.6`, `18052` *Weak Solarus* `(-1.0, +1.0) r=0.6`; Long-jump (`ilvl=17, q=3`): `23311` *Polished Obsidian* `(-1.0, -2.5) r=1.0`, `23312` *Volcanic Ash* `(-2.5, -1.0) r=1.0`.
     - **Architect (`17`)**:
       - T1 (`ilvl=1, q=2`): `17760` *Heartwood Peg* `(-0.87, -0.50) r=0.25`, `17761` *Iron Nail* `(0, +1.0) r=0.25`, `17762` *Iron Screw* `(+0.87, +0.50) r=0.25`, `17763` *Medusa Glue* `(0, -1.0) r=0.25`; (`ilvl=4, q=3`): `20620` *Copper Filigree* `(-1.0, 0) r=0.25`, `20622` *Blinking Lights* `(+1.0, 0) r=0.25`.
       - T2 (`ilvl=11, q=2`): `17981` *Titanium Sawblade* `(-1.73, +1.0) r=0.50`, `17982` *Ironbark Framework* `(+1.73, -1.0) r=0.50`, `17983` *Flex Capacitor* `(+1.0, +1.73) r=0.50`, `17984` *Wonderglue* `(-1.0, -1.73) r=0.50`; (`ilvl=14, q=3`): `20624` *Extension Cord* `(+2.0, 0) r=0.25`, `20623` *Gossamer Lace* `(-2.0, 0) r=0.25`.
     - **Cooking (`2`)**: T1 (`ADD 2..17`, `ilvl=2/5, q=2` pinches & base spices, `r=0.25..0.60`), T2 (`ADD 96..99, 104..107`, `ilvl=8, q=2`, tight `r=0.10..0.15`, unlocked when `bonus[27] >= 1`).

2. **Additive Displacement & All `TradeskillCatalystEnum` (`1..16`) Effects (`FUN_14041a270`, `FUN_1405be320`, `FUN_14041aa90`, `[code][table]`):**
   - Starting from `(vx, vy) = (additive.vectorX * bonus[15], additive.vectorY * bonus[15])`, `fRadiusMin = 0.0`, `fRadiusMax = additive.radius * bonus[16]`, `fStartAngle = 0.0`, `fMaxRotation = 2 * pi`, the client applies any active Global Catalyst (`world + 0x1B00`) and optional Trial Catalyst (`arg 2`, up to 4 distinct items per session tracked in `world + 0x1B04..+0x1B13`):

   | `Enum` | Category | Exact Transformation in `FUN_1405be320` / `FUN_14041aa90` (`val = value00..04`) `[code]` |
   |---:|---|---|
   | `1` | Trial (`0x084A`) | `vx = vx * val` |
   | `2` | Trial (`0x084A`) | `vy = vy * val` |
   | `3` | Trial (`0x084A`) | Swap axes: `(vx, vy) = (vy, vx)` |
   | `4` | Trial (`0x084A`) | Rotate `(vx, vy)` by $\alpha = \text{val} \cdot \frac{\pi}{180}$: $(vx', vy') = (vx\cos\alpha - vy\sin\alpha,\; vx\sin\alpha + vy\cos\alpha)$ |
   | `5` | Trial (`0x084A`) | Invert vector: `(vx, vy) = (-vx, -vy)` |
   | `6` | Trial (`0x084A`) | Scale outer scatter radius: `fRadiusMax = fRadiusMax * val` (e.g. `29568` *Fumustar Solution* `val = 0.667`) |
   | `7` | Trial (`0x084A`) | Raise inner scatter radius: `fRadiusMin = fRadiusMin + (fRadiusMax - fRadiusMin) * val` |
   | `8` | Trial (`0x084A`) | Set scatter sector start angle: `fStartAngle = val * (pi / 180)` |
   | `9` | Trial (`0x084A`) | Set scatter sector arc width: `fMaxRotation = val * (pi / 180)` |
   | `11` | Global (`0x0851`) | `fCritMultiplier *= val` -> sent back in `0x0854.crit_radius_mod` |
   | `12` | Global (`0x0851`) | `fCraftMultiplier *= val` -> sent back in `0x0854.craft_radius_mod` (e.g. `29569`/`29572` `1.25x`/`1.50x`) |
   | `13` | Global (`0x0851`) | `fDiscoveryMultiplier *= val` -> sent back in `0x0854.discover_radius_mod` (e.g. `42488`/`42465` `1.50x`) |
   | `14` | Trial (`0x084A`) | Uniform vector scale: `(vx, vy) = (vx * val, vy * val)` |
   | `15` | Global (`0x0851`) | Accepted as Global Catalyst (`FUN_1405be550`); server-only effect (material/additive refund on fail `[candidate]`) |
   | `16` | Global (`0x0851`) | Accepted as Global Catalyst (`FUN_1405be550`); server-only effect (guaranteed discovery / zero scatter `[candidate]`) |

   - Clicking an additive sends **C2S [0x084A AddCraftingAdditive](../protocol/0x084A-AddCraftingAdditive.md)** `{ station_unit_id, additive_item_id, catalyst_item_id }`. The server deducts `additiveCostCopper` (and `1x` trial catalyst if non-zero), samples $r \in [\text{fRadiusMin}, \text{fRadiusMax}]$ and $\phi \in [\text{fStartAngle}, \text{fStartAngle} + \text{fMaxRotation}]$, updates $(x', y') = (x + vx + r\cos\phi,\; y + vy + r\sin\phi)$, increments `additive_count`, and sends **S2C `0x0854`**.

#### D. Coordinate Completion, Discovery & Hot/Cold Hints (`0x0850` -> `0x0853`) `[code][lua]`
- Clicking **Craft** (`FUN_14059bb60` -> `FUN_1405a1df0`) casts `2,500 ms` spell `70386` and sends **C2S [0x0850 CompleteCraftRequest](../protocol/0x0850-CompleteCraftRequest.md)** `{ cast_token, station_unit_id, schematic_id }`.
- Server evaluates the final marker `(current_x, current_y)`:
  - **Hit**: marker lies inside a known sub-schematic circle (first match in table order) or the root target circle (or an undiscovered `flags & 0x02` variant's hidden circle!). If an undiscovered variant is hit, the server reveals it via **S2C [0x085E TradeskillState085E](../protocol/0x085E-TradeskillState085E.md)** `{ schematic_id, x, y }` + **S2C [0x085F TradeskillState085F](../protocol/0x085F-TradeskillState085F.md)** `{ tradeskill_id, schematic_id }`, consumes materials ($\times \text{craft\_count}$), grants output items (`item2IdOutputCrit` / `+outputCountCritBonus` if inside $r_{\text{crit}}$), and sends **S2C `0x0853 { passed = 1, ... }`** then **S2C `0x0860`**.
  - **Hot / Warm / Cold Discovery Hint (`FUN_1405e6690`, `[code]`):** in `FUN_1405e6690` (`0x0853` handler), `CraftingDiscoveryHotCold(hot_cold, direction)` fires **only when `passed != 0 && hot_cold != 3`**! That is, completing a **successful** craft while an undiscovered variant exists on the grid gives the player a temperature (`0` Hot, `1` Cold, `2` Warm; `3` suppresses hint when none remain or just discovered) and 8-way compass `direction` (`1..8` toward the nearest undiscovered variant; exact distance cutoffs between Hot/Warm/Cold are server-only `[unproven]`).
  - **Miss (`passed = 0`)**: marker outside all hit circles -> consumes materials (unless saved by talent/catalyst), awards `item2IdOutputFail` (if non-zero) and `failXp`, and sends **S2C `0x0853 { passed = 0, hot_cold = 3 }`** -> **S2C `0x0860`**.

---

### 5.4 Flow 3: Circuit Board Crafting & Overcharge (`WS 1`, `Armorer 12`, `Outfitter 14`, `Tailor 21`, `Master Craftsman`) `[code][table][lua]`

#### A. Session Start (`0x0852` `cast_token = 0` -> `0x0854`)
- `FUN_1405a1970` sends **C2S [0x0852 CraftItemRequest](../protocol/0x0852-CraftItemRequest.md)** `{ cast_token = 0, station_unit_id (0x2C or 0x57), schematic_id, craft_count = 1 }`.
- Server initializes the 5 socket slots from `outputItem.itemStatId` (`ItemStat.tbl`) and replies with **S2C [0x0854 CraftState0854](../protocol/0x0854-CraftState0854.md)** carrying `packed_socket_properties` (five 8-bit property indices packed into `u64`, shifted by `8 * i` in `FUN_1405e67d0`) and `packed_group_settings` (five 3-bit crafting-group values `0..7`). Client opens `Crafting.lua` (or `MasterCraftsman.lua` when `bIsUniversal`).

#### B. Power Cores, Microchip Sockets, AP/SP Split & Charge Sliders `[code][table]`
1. **Power Cores (`CraftingLib.GetAvailablePowerCores`, `FUN_14059c630`):**
   - The schematic argument goes through `FUN_1405925d0` (an id, or a `Game.ItemData` naming its first one-use schematic); `0` means the current craft's (`world + 0x1ad0`). Returns nil unless the schematic's tradeskill entry has `flags & 4` (circuit board) and its output item exists.
   - Lists the inventory, character bank and shared realm bank items (`world + 0xb8`, `+0xd0`, `+0xe8`, `FUN_1403d6710`), then each `TradeskillMaterial.tbl` row (`id < 512`) with a Supply Satchel count as a `Game.ItemData` of that stack (`FUN_140415e70`), that have `item2CategoryId == 143` (`+0x148`), `core.powerLevel` (`+0x160`) `<= outputItem.requiredItemLevel` (`+0x164`, `Item2.tbl` column 17), and slot flags (`+0x180`) `0` or sharing a bit with the output's.
   - **Tiers 1–2 F2P Power Core Catalog (`Item2.tbl`, `[table]`):**
     - **Tier 1 (*Ferrocite*)**: `84106` *Weak Ferrocite* (`q=2` White, `ilvl=8`, vendor `10c`), `82641` *Novice's Training* / `82659` *Basic Ferrocite* (`q=3` Green, `ilvl=10`), `82642` *Novice's Prototype* / `82660` *Advanced Ferrocite* (`q=4` Blue, `ilvl=12`), `82643` *Novice's Capstone* (`q=5` Purple, `ilvl=14`, crafted via Tech `SCH 2991`).
     - **Tier 2 (*Coranium*)**: `84107` *Weak Coranium* (`q=2` White, `ilvl=18`, vendor `50c`), `82644` *Apprentice's Training* / `82661` *Basic Coranium* (`q=3` Green, `ilvl=20`), `82645` *Apprentice's Prototype* / `82662` *Advanced Coranium* (`q=4` Blue, `ilvl=22`), `82646` *Apprentice's Capstone* (`q=5` Purple, `ilvl=24`, crafted via Tech `SCH 2982`).
   - Selecting a Power Core sets the item's effective item level and total stat budget **`nBudget`** (`param_2 + 0x1E4`, computed by the standard item stat budget curve `C_F(P)` in [money-and-loot.md](money-and-loot.md)).
2. **Microchip Sockets & Element Mismatch Penalty (`FUN_14059c210`, `FUN_140591cd0`, `FUN_140591d80`):**
   - Up to 5 slots (`ItemBudget.budget00..04` weights; `ItemStat.itemStatTypeEnum00..04`: `1` = locked `UnitProperty2` stat, e.g. Field Generator shield stats `41, 175, 176, 178`; `4` = player-selectable microchip socket with 7-bit `itemStatData` element mask, `0x3F` = any of the 6 elements).
   - Valid `UnitProperty2` choices (`GetAvailableProperties`, `FUN_14059c210`) require `(UnitProperty2.flags & 0x204) == 0x204` and matching `equippedSlotFlags` (`+0x34`).
   - **Element Mismatch Penalty (`GF 1246` `{f0=0.25, f3=0.05}`):** if the chosen `UnitProperty2.itemCraftingGroupFlagBitMask` (`+0x30`) lacks bit `1 << (socketGroup - 1)`, that socket's budget consumption is multiplied by $(1 + f_{\text{MismatchPenalty}})$ where:
     $$f_{\text{MismatchPenalty}} = \max\!\left(0.05,\; 0.25 - 0.01 \cdot \text{bonus}[8]\right)$$
3. **AP / SP Split Slider (`FUN_1405918a0`, `FUN_1405917b0`):**
   - `fApSpSplitCap = |outputItem.supportPowerPercentage|` (`0.5` on weapons when adjustable; `nApSpSplitMaxDelta = 1 << apSpExp`, where `apSpExp = bonus[21]` on normal crafts or `3` -> `8` steps on Master Craftsman; `fApSpSplitIncrement = (2.0 * fApSpSplitCap) / nApSpSplitMaxDelta` when active).
4. **Socket Charge Sliders (`FUN_140591bd0`, `FUN_140591e40`, `GameFormula 1229` `{i0=32, i1=128, i2=32, i3=512, f0=4.0}`):**
   $$\text{nChargeIncrement} = \max\!\left(1,\; 32 \gg \text{exp}_{9}\right), \qquad \text{nChargeCap} = \min\!\left(512,\; 128 + 32 \cdot \text{extra}_{3}\right), \qquad \text{nChargeMaxDelta} = \left\lfloor \frac{\text{nChargeCap}}{\text{nChargeIncrement}} \right\rfloor$$
   For integer slider tick $\Delta_i \in [-\text{nChargeMaxDelta},\; +\text{nChargeMaxDelta}]$, the socket's raw charge is $c_i = \text{clamp}(\Delta_i \cdot \text{nChargeIncrement}, -\text{nChargeCap}, +\text{nChargeCap})$, scaling that socket's stat budget by:
   $$m_{\text{socket}}(c_i) = \max\!\left(\frac{1}{128 \times 4.0},\; 1.0 + \frac{c_i}{128 \times 4.0}\right) = \max\!\left(\frac{1}{512},\; 1.0 + \frac{c_i}{512}\right)$$
   At default `nChargeIncrement = 32` and `nChargeCap = 128` (`nChargeMaxDelta = 4`), each slider tick shifts a socket's stat weight by `32 / 512 = ±6.25%` (`±25%` at `±4` ticks)!

#### C. Exact Overcharge Failure Chance, Fail Cap & Copper Fee Formulas `[code][table]`

Let $f_{\text{CraftedBudget}} = \sum_{i=0}^{4} B_{\text{used},i} \cdot \left(1 + \mathbb{I}_{\text{mismatch},i} \cdot f_{\text{MismatchPenalty}}\right)$ (`FUN_140592020`).

1. **Normal vs. Universal Master Craftsman Parameter Source (`FUN_1405a3e60` vs `FUN_140591490`):**
   - **Normal Circuit Craft (`bIsUniversal == false`)**: $\text{exp}_9 = \text{bonus}[9]$, $\text{extra}_3 = \text{bonus}[3]$, $f_{\text{FailChanceBuff}} = 0.01 \cdot \text{bonus}[1]$, and account overcharge bonus (`FUN_1405e6480`, **`GameFormula 1316`** `f0 = 0.15`):
     $$f_{\text{OverchargeBonus}} = \text{clamp}_{[0, 1]}\!\left(0.01 \cdot \text{count}(\text{Entitlement } 39) + \begin{cases} 0.15 & \text{if Entitlement } 22\text{ (Signature)} \\ 0.0 & \text{otherwise} \end{cases}\right)$$
   - **Universal Master Craftsman (`tier == 0 && (flags & 0x04) != 0`, `FUN_140591490`, `GameFormula 1324` `{i0=2, i1=75, i2=3, i3=4}`)**: ignores profession talents and sets $\text{exp}_9 = 2$ (`nChargeIncrement = 8`), $f_{\text{MismatchPenalty}} = 0.25$, $f_{\text{OverchargeBonus}} = 0$, $f_{\text{FailChanceBuff}} = 0.75$, `apSpExp = 3` (`8` steps), $\text{extra}_3 = 4$ (`nChargeCap = 256`, `nChargeMaxDelta = 32`), and **`nFailCap = 0`**.
2. **Power Core Quality Factor (`FUN_140592140`, `GameFormula 1247` `{i0=3, f0=0.05}`):**
   $$f_{\text{CoreQuality}} = \begin{cases} 1.0 - 0.05 \cdot (\text{core.itemQualityId} - 2) & \text{if } \text{core.itemQualityId} \ge 3 \\ 1.0 & \text{otherwise} \end{cases}$$
   (`White q=2 -> 1.00`, `Green q=3 -> 0.95`, `Blue q=4 -> 0.90`, `Purple q=5 -> 0.85`, `Orange q=6 -> 0.80`.)
3. **Unbuffed & Buffed Overcharge Fail Chance (`FUN_140592140`, `GameFormula 1246` `f4 = 5.0`, `GameFormula 1253` `f0 = 1.10`):**
   If $f_{\text{CraftedBudget}} \le n_{\text{Budget}}$ (or if `bIsUniversal` and $f_{\text{CraftedBudget}} / n_{\text{Budget}} < 1.10$, giving Master Craftsman blueprints a free **`+10%` zero-fail overcharge grace**!), $f_{\text{fail}} = 0$. Otherwise:
   $$f_{\text{unbuffed}} = \text{clamp}_{[0, 1]}\!\left(\left(\frac{f_{\text{CraftedBudget}}}{n_{\text{Budget}}} - 1.0\right) \times 5.0 \times f_{\text{CoreQuality}} \times \left(1.0 - f_{\text{OverchargeBonus}}\right)\right)$$
   $$f_{\text{fail}} = \text{clamp}_{[0, 1]}\!\left(f_{\text{unbuffed}} \times \left(1.0 - f_{\text{FailChanceBuff}}\right)\right)$$
4. **Overcharge Fail Cap & `bIsValidCraft` (`FUN_140591f30`, `FUN_1405a0660` at `0x1405a1566..0x1405a16e8`, `GF 1246` `{f1=0.30, f2=0.80}`):**
   - Normal crafts:
     $$f_{\text{UnbuffedFailCap}} = \min\!\left(0.80,\; 0.30 + 0.01 \cdot \text{bonus}[2]\right) \times \left(1.0 - f_{\text{OverchargeBonus}}\right), \qquad f_{\text{FailCap}} = f_{\text{UnbuffedFailCap}} \times \left(1.0 - f_{\text{FailChanceBuff}}\right)$$
     UI displays truncated integer percentages $\lfloor 100 \cdot f \rfloor$ (`CVTTSS2SI` at `0x1405a14b0`), and **`bIsValidCraft`** requires valid socket properties/deltas (`FUN_140592380`) **and** $f_{\text{fail}} \le f_{\text{FailCap}}$.
   - Universal Master Craftsman (`bIsUniversal`): `nFailCap = 0`, and **`bIsValidCraft` requires $f_{\text{fail}} \le 0.0$** (`0x1405a15fb` — any overcharge past the `1.10x` `GF 1253` threshold disables the Craft button!).
   - **Worked Overcharge Example (`[code][table]`):** T1 *Novice's Training Brand* (`SCH 5599`, 1 socket `budget00 = 1.0`) with *Basic Ferrocite Power Core* (`82659`, Green `q=3` -> $f_{\text{CoreQuality}} = 0.95$), no talents/Signature, slider pushed to `+1` tick ($c_0 = +32 \Rightarrow f_{\text{CraftedBudget}} / n_{\text{Budget}} = 1 + 32/512 = 1.0625$):
     $$f_{\text{fail}} = (1.0625 - 1.0) \times 5.0 \times 0.95 = 0.296875 \le f_{\text{FailCap}} (0.30) \implies \text{displayed } \mathbf{29\%}\text{ fail chance (valid!)}$$
     At `+2` ticks ($1.125$), $f_{\text{fail}} = 0.125 \times 5.0 \times 0.95 = 0.59375 > 0.30 \implies \mathbf{59\%}$ (blocked untilFail-Cap/Fail-Buff talents or Signature are active).
5. **Circuit Copper Crafting Fee (`FUN_14059f9c0`, `FUN_1405a0660`, `GameFormula 1257` `datafloat0 = 0.125`):**
   - Waived (`0c`) when `bIsUniversal` (`tier == 0 && (flags & 0x04) != 0`).
   - Otherwise **`12.5%`** of the previewed crafted item's base vendor buy price (`lVar12 + 0x88`):
     $$\text{monCraftingCost}_{\text{circuit}} = \left\lfloor \text{craftedItem.buyPriceCopper} \times 0.125 \times \text{bonus}[22] \right\rfloor$$

#### D. Circuit Completion (`0x084F` -> `0x0853`), Session Resume & Abandon (`0x084D`) `[code]`
- Clicking **Craft** (`FUN_14059bb60` -> `FUN_1405a1ee0`) parses `tCraftInfo` (`FUN_14059d660`), casts `2,500 ms` spell `70386` via `FUN_140399780`, and sends **C2S [0x084F CompleteCraftExtendedRequest](../protocol/0x084F-CompleteCraftExtendedRequest.md)** `{ header: {cast_token, station_unit_id, schematic_id}, power_core_item_id, packed_socket_properties, ap_sp_split_delta, charge_deltas[5] }`.
- Server re-verifies `bIsValidCraft`, deducts materials + `1x` Power Core + `monCraftingCost`, rolls $U(0, 1) \ge f_{\text{fail}}$, creates the customized item instance on pass (`passed = 1`) or `item2IdOutputFail` on botch (`passed = 0`), and sends **S2C `0x0853`** followed by **S2C `0x0860`**.
- **Session Resume & Abandon**: sending **S2C `0x0854`** on world login restores an interrupted coordinate or circuit session (`CraftingResume.lua`). Abandoning sends 0-bit **C2S [0x084D CraftRequest084D](../protocol/0x084D-CraftRequest084D.md)** (`FUN_14051ba60`), firing `CraftingBotched` locally.

---

## 6. Gathering Nodes, Prerequisites & Tool Tiers (Tiers 1–2, Level <= 20)

### 6.1 `TradeskillHarvestingInfo.tbl` & Client Harvest Dispatch (`0x0943` vs `0x00E3`) `[code][table]`

Harvestable world units have activation `0x53` (`TradeskillNode`, table `0x140c48150`) and a non-zero `Creature2.tradeskillHarvestingInfoId` (`+0xA8` -> `FUN_140244b00` in `TradeskillHarvestingInfo.tbl`: `ID`, `tradeSkillTierId`, `prerequisiteId`, `miniMapMarkerId`).

Both right-clicking a node (`FUN_14039d8c0`) and pressing basic attack while targeting a node (`FUN_140397850` at `0x140397880..0x140397910`) run the **identical two-way branch** `[code]`:
1. **`TradeskillTier.tradeSkillId != 20` (Mining `13`, Survivalist `15`, Relic Hunter `18`)**:
   - Evaluates `TradeskillHarvestingInfo.prerequisiteId` (`+0x08`) via `DAT_140c659a0`; if unmet, aborts (`PrereqFailureMessage`).
   - Resolves equipped `WeaponTool` at **`ItemLocation { location = 0, slot = 6 }`** and calls `FUN_1403998e0` -> sends **C2S [0x0943 ItemUseRequest](../protocol/0x0943-ItemUseRequest.md)** (`client_cast_id`, `item_location = (0, 6)`, `target_unit_id = node_id`).
2. **`TradeskillTier.tradeSkillId == 20` (Farmer)**:
   - Bypasses `WeaponTool` and calls `FUN_14077df60` -> `FUN_140397850` -> sends **C2S [0x00E3 DefaultAttackRequest](../protocol/0x00E3-DefaultAttackRequest.md)** (`continue_attack`). Farmer crops are `Creature2Difficulty = 2` (*Minion*) units harvested by destroying them with weapon swings or combat abilities.

> [!TIP]
> **Combat-Spell Harvesting & Tool Tiers (`[table][candidate]`):** Because gathering nodes (`Mining`, `Survivalist`, `Relic Hunter`) are spawned with `maxHealth > 0` (`Creature2Difficulty = 3` Normal), players can also damage them with normal combat spells, while `WeaponTool` (`slot 6`) activation spells (`1,250 ms` channel/cast, `10 m` range, `Prereq 35898..35900` / `40034..40045`) deal heavy bonus harvesting damage that scales up by tool tier. Intermediate health thresholds and final node death spawn loot (`0x07F2` pinatas / `0x0199` satchel / `0x0111`), and node death awards `TradeskillTier.craftXp` via `0x0860` `[candidate]`.

### 6.2 Complete Tiers 1–2 Gathering Nodes, Prerequisites & Tools Catalog `[table]`

| Profession (`ID`) | Tier (`TierID`, `XP/node`) | Node `Prerequisite.tbl` Gate | Phase-1 (`L1–20`) Node `Creature2` IDs & Variants `[table]` | Matching `WeaponTool` (`ItemLocation(0, 6)`) `[table]` |
|---|---|---|---|---|
| **Mining (`13`)** | **T1 Novice** (`8`, `60 XP`) | `Prereq 8038` (`Mining >= T1`) | **Iron Node** (`18563, 24518, 32036, 35612`, L6–10), *Copper Node* (`23339`), *Bloodstone Node* (`27966`), **Disguises 1–3** (`18564..18566` hostile mimics, `diff=2`), **Iron Wurm** (`22763`, `diff=4` rare tunnel spawn) | `12631` *Laser Pickaxe* (L1, `15c`, spell `21287`, `1,250 ms`, `10 m`) or `81893` *Tradeskill Multi-Tool* (spell `82080`) |
| **Mining (`13`)** | **T2 Apprentice** (`21`, `180 XP`) | `Prereq 35190` (**`Mining >= T2` AND `Level >= 15`**; `12730` `Mining >= T2` on `32037/32039`) | **Titanium Node** (`20408, 24582, 27968, 32037, 32039, 34032, 35673, 35674`, L12–20), **Disguises 1–3** (`22365..22367, 34216..34219`), **Titanium Wurm** (`34004, 36602`, `diff=4`) | `19023` *Novice's Laser Pickaxe* (L10, `32s 56c`, `Mining >= T2`, spell `23462`, `1,250 ms`, `10 m`) |
| **Survivalist (`15`)** | **T1 Novice** (`28`, `50 XP`) | `Prereq 8766` (`Survivalist >= T1`) | **Azure Ash Tree** (`24861`, Algoroc), **Celestion Tree** (`29552`), **Savannah Palm** (`27161`, Deradune), **Blazing Pine** (`29506`, Ellevar) + zone **Disguises** (`diff=2`) -> drops *Knotted Heartwood* (`14700`); beasts also drop *Split Leather* (`81824`) & *Tough Meat* (`14279`) | `16051` *Laser Chainsaw* (L1, `15c`, spell `19584`, `1,250 ms`, `10 m`) or `81893` *Tradeskill Multi-Tool* |
| **Survivalist (`15`)** | **T2 Apprentice** (`29`, `150 XP`) | `Prereq 11732` (`Survivalist >= T2`) | **Whimlarch Tree** (`29503`, Galeras L16), **Peaked Elm** (`29515`, Auroria L16), **Frosty Elm** (`27281`, Whitevale L24) + **Disguises** (`29501, 29502`) -> drops *Ironbark Wood* (`14701`); beasts drop *grain leather* (`81833`) | `22158` *Novice's Laser Chainsaw* (L10, `32s 56c`, `Survivalist >= T2`, spell `23467`, `1,250 ms`, `10 m`) |
| **Relic Hunter (`18`)** | **T1 Novice** (`46`, `50 XP`) | `Prereq 9180` (`Relic Hunter >= T1`) | **Standard Relic Node** (`26369, 26567..26570, 31989, 68954`, L10), **Active Standard Relic Node** (`26456, 68975`, `diff=4` hostile guardian) -> drops *Standard Omni-Plasm* (`14781`) & *Eldan Transformer* (`14774`) | `17978` *Relic Blaster* (L1, `15c`, spell `21803`, `1,250 ms`, `10 m`) or `81893` *Tradeskill Multi-Tool* |
| **Relic Hunter (`18`)** | **T2 Apprentice** (`47`, `100 XP`) | `Prereq 11776` (`Relic Hunter >= T2`) | **Accelerated Relic Node** (`27265, 31936..31939, 31990, 69458`, L15), **Active Accelerated Relic Node** (`27266, 69459`, `diff=4`) -> drops *Accelerated Omni-Plasm* (`14782`) & *Eldan Emitter* (`14775`) | `22154` *Novice's Relic Blaster* (L10, `32s 56c`, `Relic Hunter >= T2`, spell `23472`, `1,250 ms`, `10 m`) |
| **Farmer (`20`)** | **T1 Hobby** (`58`, `0 XP`) | `prerequisiteId = 0` (`AutoLearn` `0x13`) | **T1 Zone Herbs** (L6–14): *Spirovine* (`12816`), *Yellowbell* (`14426`), *Bladeleaf* (`14181`), *Pummelgranate* (`14615`) + *Overgrown* variants (`26130, 26151, 27924, 27927`); **T2 Zone Herbs** (L15–22): *Serpentlily* (`14196`), *Goldleaf* (`15624`), *Honeywheat* (`3908`), *Crowncorn* (`14649`), *Logicleaf* + *Overgrown* (`26179, 26216, 27847, 27932, 27964`) & *Small Growthshroom/Harvestshroom/Renewshroom* (`28243..28916`, L15); seeds planted in Housing Garden plugs via `SpellEffectType 135` (`32695..32703`) | Basic weapon attack via **C2S `0x00E3`** (no `WeaponTool` required) |

---

## 7. Provenance Boundary: Client-Proven vs. Server-Only (`[unproven]`)

| Rule / Parameter | Status | Notes |
|---|---|---|
| Profession flags, L10/L15 unlocks, `knMaxTradeskills = 2` primary cap, `0x0857` swap, `relearnCost` (`0c` T1, `1g` T2) & `GF 1071` cooldown (`0d` at T1–T2) | **Proven** `[code][table][lua]` | `FUN_1405bcf90`, `FUN_14065efc0`, `FUN_140593f30`, `FUN_1405e6ec0`, `TradeskillTrainer.lua`. |
| Tier thresholds (`270 / 450 / 25 / 1,200` XP), `bIsAutoLearn` (`flags & 0x01`) non-duplication invariant, `0x0853 -> 0x0860` send order, & `Quest2Reward type 4` `% * questXp` formula | **Proven** `[code][table][lua]` | `FUN_1405e4cd0`, `FUN_1405e52f0`, `FUN_1405be210`, `CraftingSummaryScreen.lua`. |
| Tech-tree rewards, `TradeskillTalentTier` thresholds & highest-tier `respecCost`, and all 17 client-read `TradeskillBonus` slots (`0x084C`) | **Proven** `[code][table]` | `FUN_14059a900`, `FUN_14059aaa0`, `FUN_14079e860`, `FUN_1405a3e60`. |
| Supply Satchel `item2IdStatRevolution` (`+0x04`), `RewardProperty 25` (`250 + Ent 71`), `0x406` (Bags+Satchel+Bank) vs `0x002` (Bags) scan masks, & `DDSupplySatchelItem` 8-bit `ID >= 256` truncation bug | **Proven** `[code][table]` | `FUN_1403c0d70`, `FUN_14065d2f0`, `FUN_1406d50f0`, `FUN_1403ac840`. |
| Coordinate grid geometry, polar `[vectorX, vectorY]` discovery bands, `nCraftAtOnceMax = 10` (`GF 1091`), `GF 1281` & `Ent 32`, `TradeskillAdditive` copper cost, & `TradeskillCatalyst` `1..16` | **Proven** `[code][table]` | `FUN_14059e9a0`, `FUN_1405a0050`, `FUN_14041a270`, `FUN_1405be320`, `FUN_1405e47c0`. |
| Circuit-board sockets, charge multiplier `1 + charge / 512` (`GF 1229`), overcharge fail chance & fail cap (`GF 1246, 1247, 1253, 1316, 1324`), & copper fees (`GF 1257`: `0.125x` circuit, `1.0x` rune) | **Proven** `[code][table]` | `FUN_140591490..140592380`, `FUN_1405a0660`, `FUN_14059f9c0`, `FUN_14059ff20`. |
| Gathering node `0x53` dispatch (`0x0943` `WeaponTool (0, 6)` vs Farmer `0x00E3`), T1–T2 node prerequisites (`Prereq 8038, 35190`, etc.) & tool tiers | **Proven** `[code][table]` | `FUN_14039d8c0`, `FUN_140397850`, `TradeskillHarvestingInfo.tbl`, `Prerequisite.tbl`. |
| Server RNG distribution ($U$ vs $\sqrt{U}$ uniform-disk) for additive scatter, per-character discovery coordinate seeding inside `[vectorX, vectorY]`, & exact `hot_cold` (`0/1/2`) distance bands | **Server-only** `[unproven]` | Client receives resolved `(curX, curY)`, `(discX, discY)`, and `(hot_cold, direction)` from server. |
| Server-only `TradeskillBonus` slots (`18, 19, 24, 25`, etc.), `TradeskillCatalyst` `15/16` exact proc rates, & grey-tier schematic XP decay | **Server-only** `[unproven]` | Unreferenced by client C++ readers; evaluated on server. |
| Harvest node HP/yield curves, intermediate loot pinata thresholds, Disguise/Wurm spawn rates, Survivalist passive beast pelt drop rates, & `Entitlement 46` (*Harvesting Boost*) yield bonus | **Server-only** `[unproven]` | Driven by server spawn/loot tables (`0x0262`, `0x07F2`, `0x0199`). |
