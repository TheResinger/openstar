# Tradeskill Quest Objectives (Types 31, 33, and 38) & Capital Tradeskill Quests

Derived 2026-11-18 from `WildStar64.exe` through the read-only Ghidra project, client `.tbl` tables (`Quest2.tbl`, `QuestObjective.tbl`, `Quest2Reward.tbl`, `Creature2.tbl`, `TradeskillSchematic2.tbl`, `Tradeskill.tbl`, `TradeskillTier.tbl`, `Item2.tbl`, `CurrencyType.tbl`, `WorldLocation2.tbl`, `Prerequisite.tbl`, `en-US.bin`), stock UI Lua (`UI/TradeskillContainer/TradeskillContainer.lua`, `UI/TradeskillSchematics/TradeskillSchematics.lua`, `UI/QuestTracker/QuestTracker.lua`, `UI/QuestLog/QuestLog.lua`). Capture verification is pending.

Confidence tags used throughout: **`[code]`** = proven directly from `WildStar64.exe` machine code; **`[table]`** = proven from client `.tbl` / `en-US.bin` rows; **`[lua]`** = proven from stock UI Lua; **`[candidate]`** = inferred server-side rule consistent with all client code and table data; **`[unproven]`** = server-only state not present in client assets.

---

## 1. How the Client Counts Tradeskill Quest Objectives

### 1.1 Exhaustive binary proof: zero local counting (`[code]`)

The WildStar client **never** auto-counts any quest objective locally from item additions/removals (`0x0111`, `0x0148`, `0x017F`), supply satchel updates (`0x0199`), tradeskill learning/XP messages (`0x0856`, `0x085F`, `0x0860`), or crafting completion messages (`0x0853`, `0x0850`, `0x084F`, `0x0852`).

1. **Single objective-tracker class (`FUN_1406111a0`, vtable `0x140b6f9d0`):**
   - When a quest enters the active log (`state == 1` Accepted or `state == 2` Achieved in `FUN_1405fbdc0`), `FUN_1406111a0` allocates a `0x68`-byte active entry and constructs up to 6 objective tracker objects (`active_entry + 0x10 + idx * 8`, `0x40` bytes each), all sharing the **single vtable `0x140b6f9d0`**.
   - Each tracker stores `counter = 0` at `+0x1c` (`u32`), `quest_id` at `+0x28`, `objective->type` at `+0x30`, and `objective->data` at `+0x34`.
   - Decompiling all 26 slots (`+0x00..+0xc8`) of `0x140b6f9d0` shows only two counter readers:
     - `vt + 0x40` (`FUN_140575a80`): `return *(u32 *)(tracker + 0x1c);` (used for Types `31`, `33`, `38`, and every other non-checklist objective).
     - `vt + 0x48` (`FUN_140575a90`): 32-bit popcount of `*(u32 *)(tracker + 0x1c)` (used only when `FUN_1405517a0` returns true: checklist/bitmask types `10, 13, 14, 18` and types `27, 28` whose `PathSoldierActivate.tbl` row has `soldierActivateModeEnum` `1` or `2`).
2. **Current vs needed accessors (`FUN_1405515c0`, `FUN_140551840`):**
   - Neither `31` (`0x1f`), `33` (`0x21`), nor `38` (`0x26`) is in the raw-percentage type mask `0x400000018104` (types `2, 8, 15, 16, 46` when `count > 1` and `(flags & 0x200) == 0`).
   - Therefore, for Types `31`, `33`, and `38`:
     - `needed = FUN_140551840(quest, idx)` returns `QuestObjective.count` (`*(u32 *)(obj + 0x10)`) verbatim.
     - `current = FUN_1405515c0(quest, idx)` returns `*(u32 *)(tracker + 0x1c)` verbatim.
3. **Only two quest writers of `tracker + 0x1c` (`Xr` on `FUN_14079d700`):**
   - Across all of `WildStar64.exe`, `FUN_14079d700(tracker, 1, new_count, 0, 0)` is the **only** function that writes `*(u32 *)(tracker + 0x1c)`, and it has **only two quest callers**:
     1. **World entry — S2C [0x035F QuestInit](0x035F-QuestInit.md) (`FUN_1405fb350`):** restores `tracker + 0x1c` from `QuestInitActive.objective_counts[idx]` and `active_entry + 0x44` from `QuestInitActive.flags` (note: `0x035F` does **not** recompute completion bits via `FUN_1406115a0`, so `QuestInitActive.flags` must already have bit `1 << (idx + 2)` set for each completed objective).
     2. **Runtime progress — S2C [0x0361 QuestObjectiveProgress](0x0361-QuestObjectiveProgress.md) (`FUN_1405fb830` -> `FUN_1406115a0`):** sets `tracker + 0x1c = msg.count` (an **absolute** value, not a delta), compares `current >= needed`, sets **or clears** completion bit `1 << (objective_index + 2)` in `active_entry + 0x44`, displays `QuestFloater` (`FUN_1405512f0`), re-evaluates `Achieved` (`FUN_1405fbc40`), and fires `QuestObjectiveUpdated(quest_id, objective_index)`.
4. **Zero-objective quests (`FUN_1405fbc40`, `[code]`):**
   - Whenever `stored_state == 1` (`Accepted`) and `quest->objective_count == 0` (`*(u32 *)(quest + 0x10) == 0`), `FUN_1405fbc40` skips the objective loop (`0x1405fbd2f..0x1405fbd9f`) and **immediately returns `2` (`Achieved`)** without needing `0x0361` or a second `0x035C`.

---

## 2. Objective Types 31, 33, and 38 — Client Mechanics

Exhaustive instruction scanning (`InsGrep` for `CMP ..., 0x1f / 0x21 / 0x26` and `+ 0x98]`) and `Xr` on `FUN_140245c00` (`TradeskillSchematic2.tbl` lookup) identify every branch in `WildStar64.exe` that distinguishes Types `31`, `33`, and `38`.

| Type | Hex | `QuestObjective.tbl` rows | `flags` | `data` meaning | Role in client |
|---:|---:|---:|---|---|---|
| **31** | `0x1f` | 260 (all referenced on `Quest2.tbl`) | `0x0` | Server-only random pool ID (`38..621`, `0` on 2 rows); **unread by client** (`[code]`) | **Dynamic / random objective placeholder** (`CQuest + 0x98`), replaced on the wire by `dynamic_objective_id` in [0x035C](0x035C-QuestState.md) and [0x035F](0x035F-QuestInit.md) (`[code]`) |
| **33** | `0x21` | 215 (34 referenced on `Quest2.tbl`, 181 unreferenced legacy rows) | `0x0` | `TradeskillSchematic2.tbl` ID (`[code]`+`[table]`) | **Craft a schematic** (capital trainer tutorial crafting quests & Runecrafting intro; `count = 1` on all 34 static quests) (`[code]`+`[table]`) |
| **38** | `0x26` | 2,520 (108 referenced on `Quest2.tbl`, 2,412 unreferenced dynamic-pool rows) | `0x400` on **all** 2,520 rows (`[table]`) | `TradeskillSchematic2.tbl` ID (`[code]`+`[table]`) | **Obtain a schematic's output item (Work Orders)** — discrete `(n/m)` counter via `flag 0x400`; clicking the tracker line fires `WorkOrderLocate(idSchematic)` while `state != 2` (`[code]`+`[lua]`) |

### 2.1 Type 31 (`0x1f`) — Dynamic / Random Objective Placeholder (`[code]`+`[table]`)

- **Loader detection (`FUN_14054f290`, `0x14054f2cf..0x14054f349`, `[code]`):**
  - When `CQuest` loads a `Quest2.tbl` row, it initializes `*(i32 *)(quest + 0x98) = -1` and loops over `objective0..objective05` (`+0x78..+0x8c`).
  - If `obj_row->type == 0x1f` (`31`), it sets `*(u32 *)(quest + 0x98) = slot_index` (`0..5`).
  - (`FUN_14040d6b0` at `0x14040d787` explicitly rejects `ItemImbuement.tbl` quests if any objective has `type == 0x1f`, returning error `0x95`.)
- **Wire replacement (`FUN_1405fbdc0`, `0x1405fbe01..0x1405fbe3a`, `[code]`):**
  - Both **S2C [0x035C QuestState](0x035C-QuestState.md)** (`msg.dynamic_objective_id`) and **S2C [0x035F QuestInit](0x035F-QuestInit.md)** (`QuestInitActive.dynamic_objective_id`) pass `dynamic_objective_id` as the 4th argument to `FUN_1405fbdc0`:
    ```c
    if (*(int *)(quest + 0x98) >= 0 && dynamic_objective_id != 0) {
        longlong row = FUN_14022d0c0(dynamic_objective_id); // QuestObjective.tbl lookup
        if (row != 0) {
            quest->objectives[*(int *)(quest + 0x98)] = row; // quest + 0x18 + slot * 8
        }
    }
    ```
  - Because this runs **before** `FUN_1406111a0` constructs the active quest's tracker objects, the replaced slot inherits the **replacement `QuestObjective.tbl` row's** `type` (in capitals, **Type 38**), `flags` (`0x400`), `data` (`schematic_id`), `count` (`6` on capital armor/weapon work orders), `localizedTextIdFull`, `localizedTextIdShort`, and `worldLocationsIdIndicator00..03`.
- **Mandatory server requirement (`[code]`+`[table]`):**
  - All 260 Type 31 rows in `QuestObjective.tbl` have `localizedTextIdFull = 0` and `localizedTextIdShort = 0` (246 have `count = 1`, 14 have `count = 0`).
  - `FUN_140551d40` (objective string builder) has **no `case 0x1f`**; if `dynamic_objective_id == 0` is sent for a Type 31 quest, the slot remains Type 31, renders an empty `""` objective line in the QuestLog/QuestTracker, and `FUN_1405512f0` suppresses all `QuestFloater` popups and sounds.
  - Therefore, whenever a player accepts (`0x035C`) or logs in with (`0x035F`) a Type 31 quest, the server **must** supply a valid non-zero `dynamic_objective_id` from `QuestObjective.tbl` and persist that choice alongside the character's active quest record.
- **`QuestObjective.data` on Type 31 rows (`[table]`+`[unproven]`):**
  - Never read by `WildStar64.exe` (`[code]`). Across the 260 Type 31 rows, `data` holds 256 distinct non-zero integers (`38..621`, plus `0` on 2 rows) that act as server-side random-objective pool IDs (`[candidate]`). No client `.tbl` ships the server pool table (`[table]`), so the server maintains its own pool mapping (reconstructed for all 49 active capital Work Order Board quests in **Section 3.4** below).

### 2.2 Type 33 (`0x21`) — Craft a Schematic (`[code]`+`[table]`+`[lua]`)

- **Table profile (`[table]`):**
  - 215 rows in `QuestObjective.tbl`: **34** directly referenced by `Quest2.tbl` (10 in capitals Illium/Thayd + 24 in starter/leveling zones, all with `count = 1`, `flags = 0x0`, and valid `TradeskillSchematic2.tbl` IDs), plus 181 unreferenced legacy rows (40 referencing valid Technologist/Architect schematics, 141 referencing removed beta schematic IDs).
  - Capital objective texts use clickable schematic markup:
    `Craft a <text Link="Schematic:5599">$(schematic=5599)</text> at a crafting station in <text Link="Location:33141">Illium</text>`.
- **Client code branches for `0x21` (`[code]`+`[lua]`):**
  1. **Fallback text (`FUN_140551d40` `case 0x21`, `[code]`):** if `localizedTextIdFull` / `localizedTextIdShort` is `0`, looks up `TradeskillSchematic2[obj->data]` (`FUN_140245c00`), reads `item2IdOutput` (`+0x0c`), resolves `Item2[item2IdOutput]->localizedTextIdName` (`+0xb0`), and formats localized template `0x4c4` (`1220`).
  2. **Weasel `$objective` token (`FUN_1404dd4c0` `case 0x21`, `[code]`):** binds token `L"item"` to `Item2[TradeskillSchematic2[obj->data]->item2IdOutput]`.
  3. **`Quest:GetTradeskillSchematicsRequired()` (`FUN_140669050` -> `FUN_1405e6da0`, `[code]`):** iterates the quest's objectives and appends `obj->data` when `obj->type == 0x21` (`33`) (or `Item2[obj->data]->schematicId` at `+0x1cc` when `obj->type == 4`). (No stock UI addon calls this method directly, though third-party addons may.)
  4. **Schematic link click (`FUN_140431a00`, `[code]`+`[lua]`):** clicking `<text Link="Schematic:<id>">` in the QuestTracker or QuestLog parses `<id>` and fires Apollo event `WorkOrderLocate(idSchematic)`. Stock `TradeskillContainer:OnLocateAchievement(idSchematic)` opens the Tradeskills addon directly to that schematic (or to its tech-tree `achSource` in `TradeskillTree` if not yet unlocked). Note: clicking outside the `<text Link>` span (the tracker row background) runs `Quest:ShowHintArrow` (`FUN_140553890`), which for Type 33 spawns a normal 3D world hint arrow pointing to `worldLocationsIdIndicator00` (the nearby crafting station).
  5. **Display & sounds (`FUN_140553750`, `FUN_1405512f0`, `[code]`):** on all 34 static Type 33 quests `count == 1`, so `FUN_140553750` returns `1` (discrete `0/1` -> `1/1`). Type `33` (`0x21`) is **not** set in progress-sound bitmask `0x500000010` (bits `4, 32, 34`), so intermediate steps (`current < needed`) play no sound, while completion (`current >= needed`) plays UI sound `0x1a` (or `0x7a`) plus quest-achieved sound `0x40`.
- **What the server counts (`[candidate]` from the tradeskill handlers + quest texts):**
  - Increment the objective by `+1` and send **S2C [0x0361 QuestObjectiveProgress](0x0361-QuestObjectiveProgress.md)** `{quest_id, objective_index: 0, count: new_count}` when the player **completes a craft** of `TradeskillSchematic2.ID == obj->data`:
    - Circuit-board crafting (`Tradeskill.flags & 0x04`: Weaponsmith `1`, Armorer `12`, Outfitter `14`, Tailor `21`, including capital tutorial schematics `SCH 5599, 5707, 5815, 5923`): starts via **C2S [0x0852 CraftItemRequest](0x0852-CraftItemRequest.md)** (`cast_token = 0`) -> **S2C [0x0854 CraftState0854](0x0854-CraftState0854.md)** -> finishes on **C2S [0x084F CompleteCraftExtendedRequest](0x084F-CompleteCraftExtendedRequest.md)**, after sending **S2C [0x0853 CraftState0853](0x0853-CraftState0853.md) (`passed = 1`)** and **S2C `0x0111 ItemAdd`**.
    - Cast-backed auto-craft & Runecrafting (`(TradeskillSchematic2.flags & 0x08) != 0` or `tradeSkillId == 22`, e.g. `SCH 3526`): starts and finishes via **C2S [0x0852 CraftItemRequest](0x0852-CraftItemRequest.md)** (`cast_token != 0`) -> **S2C `0x0853` (`passed = 1`)**.
    - Coordinate crafting (`Tradeskill.flags & 0x08`: Technologist `16`, Architect `17`, Cooking `2`): starts via **C2S [0x0851 CraftItemExtendedRequest](0x0851-CraftItemExtendedRequest.md)** -> **S2C `0x0854`** -> finishes on **C2S [0x0850 CompleteCraftRequest](0x0850-CompleteCraftRequest.md)** when `passed = 1`.
  - Unlike Type 38 Work Orders, Type 33 tutorial quests say *"Craft a ..."* (not *"Obtain ... to be delivered"*), and players commonly equip or salvage the crafted tutorial gear/rune before talking to the trainer; the crafted item does not need to be consumed on `0x035D` turn-in (`[candidate]`).

### 2.3 Type 38 (`0x26`) — Obtain a Schematic's Output Item (Work Orders) (`[code]`+`[table]`+`[lua]`)

- **Table profile (`[table]`):**
  - 2,520 rows in `QuestObjective.tbl`: **108** directly referenced by `Quest2.tbl` (Technologist and Architect Work Orders across capitals and zones) and **2,412** unreferenced rows (dynamic-pool candidates for Type 31 Work Orders: 1,440 referencing valid current `TradeskillSchematic2.tbl` rows for Armorer, Outfitter, Tailor, and Weaponsmith T1–T6; 972 referencing removed pre-F2P schematic IDs).
  - **Every single one of the 2,520 rows has `flags = 0x400`** (`[table]`).
- **Client code branches for `0x26` and `flag 0x400` (`[code]`+`[lua]`):**
  1. **`flag 0x400` forces discrete `(n/m)` item counts instead of `0..100%` (`FUN_140553750`, `FUN_1405519f0`, `FUN_1406652e0`, `FUN_140665900`, `FUN_1406687a0`, `FUN_1406691b0`, `[code]`):**
     - `FUN_140553750(quest, idx)` returns `0` (percentage display) whenever `FUN_140551840(quest, idx) > 1` **and** `(obj->flags & 0x400) == 0`.
     - Without `flag 0x400`, a Work Order requiring `12` medishots (`count = 12`) or `6` chestpieces (`count = 6`) would render as a `0..100%` progress bar (`DisplayObjectiveProgressBar` returns `true` when `needed > 1 && (flags & 0x400) == 0`). Setting `flags = 0x400` forces discrete `(n/m)` counts (`(4/12)`, `(8/12)`, `(12/12)`) in `QuestTracker`, `QuestLog`, and `QuestFloater`.
  2. **`Quest:ShowHintArrow` (`FUN_140553890`, `0x1405538ef..0x140553945`, `[code]`+`[lua]`):**
     - When the player clicks an objective row in `QuestTracker` (which calls `queOwner:ShowHintArrow(tObjective.nIndex)` at `QuestTracker.lua:938`) or auto-tracks on accept (`param_2 = -1`, which falls back to `quest + 0x98` at `0x1405538ef`!):
       ```c
       if (FUN_1405fbc40(questMgr, quest->id) != 2) { // quest NOT yet Achieved
           int slot = (int)param_2;
           if (slot < 0 && *(int *)(quest + 0x98) >= 0 && quest->objectives[*(int *)(quest + 0x98)] != NULL)
               slot = *(int *)(quest + 0x98);
           if (slot >= 0 && quest->objectives[slot]->type == 0x26) {
               FireLuaEvent("WorkOrderLocate", "i", quest->objectives[slot]->data); // schematic_id
               return; // does NOT spawn a 3D world hint arrow!
           }
       }
       ```
     - Thus, while a Type 38 Work Order is `Accepted (1)`, clicking the objective anywhere in `QuestTracker` opens the Tradeskills UI straight to the required schematic (`TradeskillContainer:OnLocateAchievement`). As soon as all objectives reach `current >= needed` (`state == 2` `Achieved`), `FUN_140553890` skips the `0x26` branch and spawns the normal 3D world hint arrow to `WorldLocation2IdReceiver` (the turn-in NPC or Work Order Board)!
  3. **Completion bit & regression (`FUN_1406115a0`, `[code]`):**
     - `FUN_1406115a0` sets bit `1 << (idx + 2)` in `active_entry + 0x44` when `msg.count >= needed` and **clears** it when `msg.count < needed`.
     - If the player drops below `needed` items before turning in the Work Order, sending `0x0361` with the lower `count` automatically drops `FUN_1405fbc40` from `Achieved (2)` back to `Accepted (1)`.
- **What the server counts (`[table]`+`[candidate]`):**
  - Look up `sch = TradeskillSchematic2[obj->data]`. The required item is **`sch.item2IdOutput`** (note that `sch.outputCount` can be `> 1`: e.g. Technologist medishots `SCH 272..274` and `277..279` have `outputCount = 4` and `QuestObjective.count = 12`, so **3 crafts** produce the **12 items** required!).
  - Note also crit outputs (`[table]`+`[unproven]`): `TradeskillSchematic2.item2IdOutputCrit` (`+0x60`) is `0` on all capital Training/Prototype/Capstone/Medishot/Architect Work Order schematics checked (`SCH 272..279, 372, 376, 848, 865, 3003, 5599..6030`), so `item2IdOutput` is unambiguous.
  - On quest accept (`0x035B` -> `0x035C`) and whenever the player's bag/inventory count of `sch.item2IdOutput` changes (via craft completion `0x0850`/`0x084F`, loot, mail, bank/bag move, vendor sell, salvage, or delete), compute `owned = min(player_bag_count(sch.item2IdOutput), obj->count)` (or full `player_bag_count`) and send **S2C [0x0361 QuestObjectiveProgress](0x0361-QuestObjectiveProgress.md)** `{quest_id, objective_index: 0, count: owned}` whenever it changes (`[candidate]`).
  - On **C2S [0x035D QuestComplete](0x035D-QuestComplete.md)** turn-in, verify the player still holds at least `obj->count` of `sch.item2IdOutput`, remove `obj->count` items from inventory via **S2C `0x0148 ItemRemove` / `0x017F ItemStackCount`**, transition the quest to `Completed (3)` via **S2C `0x035C`**, and grant the `Quest2Reward.tbl` rewards (`[candidate]`).

---

## 3. Capital Tradeskill Quests (`QuestCategory = 53`)

In `Quest2.tbl`, capital tradeskill quests live in **Thayd (`worldZoneId = 122`)** and **Illium (`worldZoneId = 2191`)** under `questCategoryId = 53` (*Tradeskills*, 175 rows total across both capitals). Every reward in `Quest2Reward.tbl` for these quests uses one of three `quest2RewardTypeId` values (`[table]`):
- `quest2RewardTypeId = 1` (**Item2**): `objectId = Item2.tbl ID`, `objectAmount = stack_count` -> delivered via **S2C [0x0111 ItemAdd](0x0111-ItemAdd.md)** / **[0x017F ItemStackCount](0x017F-ItemStackCount.md)** (with `reason = 8` `QuestReward`), or **[0x0199 SupplySatchelCount](0x0199-SupplySatchelCount.md)** when placed into the Tradeskill Supply Satchel.
- `quest2RewardTypeId = 3` (**Currency**): `objectId = 4` (`CurrencyType.tbl` row `4` = **Crafting Vouchers**), `objectAmount = voucher_amount` -> delivered via **S2C [0x0919 PlayerCounterUpdate](0x0919-PlayerCounterUpdate.md)** `{type = 3, value = new_voucher_total}` (`0x0919` `type` is `CurrencyType.ID - 1`, `[code]`).
- `quest2RewardTypeId = 4` (**TradeskillTier XP `%`**): `objectId = TradeskillTier.tbl ID`, `objectAmount = xp_percent` (**percentage** of `TradeskillTier[objectId].questXp` at `+0x1C`, computed on the client by `FUN_1405be210` as `(objectAmount == 100) ? questXp : (uint32)(objectAmount * 0.01f * questXp)` `[code][table]`, e.g. `50` on Tier `1` `questXp = 18` -> **`+9` XP**; `100 / 166 / 275` on Tier `34` `questXp = 45` -> **`+45 / +74 / +123` XP**) -> updates the profession's cumulative XP via **S2C [0x0860 TradeskillRecord](0x0860-TradeskillRecord.md)** / **[0x0856 TradeskillState](0x0856-TradeskillState.md)** (see [tradeskills.md](../rules/tradeskills.md)).

### 3.1 Hub Breadcrumbs & Starter Material Quests (0 Objectives -> Instant Achieved) (`[table]`+`[code]`)

| Faction / Zone | Quest ID | Title | Giver & Receiver (`Creature2.tbl`) | Prerequisite (`Prerequisite.tbl`) | `Quest2Reward.tbl` grant on `0x035D` |
|---|---:|---|---|---|---|
| Thayd (`122`) | `10457` | Crafting for the Exiles in Thayd | `36404` Crafting Trainer Thorpe | — | *(none)* |
| Illium (`2191`) | `10458` | Crafting for the Dominion in Illium | `36446` Craftmaster Tullio | — | *(none)* |
| Illium (`2191`) | `10210` | Beginner Weaponsmith Materials | `36450` Weaponsmith Frugo | `8687` (Weaponsmith T1 `1`) | `4x` Iron Chunk (`81821`), `2x` Iron Wiring (`81866`), `1x` Basic Ferrocite Power Core (`82659`) |
| Illium (`2191`) | `10211` | Beginner Armorer Materials | `36451` Armorer Vospana | `8202` (Armorer T1 `9`) | `4x` Iron Chunk (`81821`), `2x` Lead Framework (`81867`), `1x` Basic Ferrocite Power Core (`82659`) |
| Illium (`2191`) | `10213` | Beginner Outfitter Materials | `36468` Outfitter Vekia | `8637` (Outfitter T1 `15`) | `4x` Split Leather (`81824`), `2x` Rustic Composite (`81868`), `1x` Basic Ferrocite Power Core (`82659`) |
| Illium (`2191`) | `10276` | Beginner Tailor Materials | `36453` Tailor Amphio | `8860` (Tailor T1 `66`) | `4x` Canvas (`81827`), `2x` Whimfiber Thread (`81869`), `1x` Basic Ferrocite Power Core (`82659`) |
| Thayd (`122`) | `10287` | Beginner Weaponsmith Materials | `36406` Weaponsmith Dunpepper | `8687` (Weaponsmith T1 `1`) | `4x` Iron Chunk (`81821`), `2x` Iron Wiring (`81866`), `1x` Basic Ferrocite Power Core (`82659`) |
| Thayd (`122`) | `10277` | Beginner Armorer Materials | `36407` Armorer Thaako | `8202` (Armorer T1 `9`) | `4x` Iron Chunk (`81821`), `2x` Lead Framework (`81867`), `1x` Basic Ferrocite Power Core (`82659`) |
| Thayd (`122`) | `10333` | Beginner Outfitter Materials | `36431` Outfitter Halliday | `8637` (Outfitter T1 `15`) | `1x` Basic Ferrocite Power Core (`82659`), `2x` Rustic Composite (`81868`), `4x` Split Leather (`81824`) |
| Thayd (`122`) | `10296` | Beginner Tailor Materials | `36409` Tailor Wildspring | `8860` (Tailor T1 `66`) | `4x` Canvas (`81827`), `2x` Whimfiber Thread (`81869`), `1x` Basic Ferrocite Power Core (`82659`) |

- **Wire note (`[code]`+`[table]`):** None of these rows use `pushed_itemId`. Because `objective0..05` are all `0`, sending `0x035C {quest_id, state: 1, dynamic_objective_id: 0}` on accept causes `FUN_1405fbc40` to immediately report `Achieved (2)` so the player turns the quest right back in (`0x035D`) to receive the starter materials for the paired Type 33 quest below.

### 3.2 Profession Trainer & Runecrafting Tutorial Quests — Objective Type 33 (`[table]`+`[code]`)

| Faction | Quest ID | Title | Giver / Receiver | Objective ID (`type = 33`, `cnt = 1`) | Schematic (`TradeskillSchematic2`) | Output Item (`Item2`) | Reward (`Quest2Reward`) |
|---|---:|---|---|---:|---|---|---|
| Illium | `10209` | Basic Weapon Crafting | `36450` Weaponsmith Frugo | `20172` | `5599` (Weaponsmith T1) | `81281` Novice's Training Brand (`x1`) | `+50` XP Tier `1` |
| Illium | `10212` | Basic Heavy Armor Crafting | `36451` Armorer Vospana | `20281` | `5707` (Armorer T1) | `81494` Novice's Training Hauberk (`x1`) | `+50` XP Tier `9` |
| Illium | `10214` | Basic Medium Armor Crafting | `36468` Outfitter Vekia | `20348` | `5815` (Outfitter T1) | `81602` Novice's Training Doublet (`x1`) | `+50` XP Tier `15` |
| Illium | `10215` | Basic Light Armor Crafting | `36453` Tailor Amphio | `20355` | `5923` (Tailor T1) | `81710` Novice's Training Shawl (`x1`) | `+50` XP Tier `66` |
| Thayd | `10291` | Basic Weapon Crafting | `36406` Weaponsmith Dunpepper | `20962` | `5599` (Weaponsmith T1) | `81281` Novice's Training Brand (`x1`) | `+50` XP Tier `1` |
| Thayd | `10278` | Basic Heavy Armor Crafting | `36407` Armorer Thaako | `20896` | `5707` (Armorer T1) | `81494` Novice's Training Hauberk (`x1`) | `+50` XP Tier `9` |
| Thayd | `10334` | Basic Medium Armor Crafting | `36431` Outfitter Halliday | `21003` | `5815` (Outfitter T1) | `81602` Novice's Training Doublet (`x1`) | `+50` XP Tier `15` |
| Thayd | `10297` | Basic Light Armor Crafting | `36409` Tailor Wildspring | `20967` | `5923` (Tailor T1) | `81710` Novice's Training Shawl (`x1`) | `+50` XP Tier `66` |
| Thayd | `9097` *(after 0-obj `9096`)* | Basic Rune Crafting | `36404` Crafting Trainer Thorpe | `16443` | `3526` (Runecrafting T1) | `78250` Lesser Life Rune: Health (`x1`) | *(none; `9096` gave `1x 78096` + `2x 78093`)* |
| Illium | `9101` *(after 0-obj `9100`)* | Basic Rune Crafting | `36464` Craftmaster Tiberia Marcela | `16445` | `3526` (Runecrafting T1) | `78250` Lesser Life Rune: Health (`x1`) | *(none; `9100` gave `1x 78096` + `2x 78093`)* |

**Message flow (Type 33 tutorial quest):**
1. **Accept:** C2S `0x035B {giver_item: (300, 0xFFFFFFFF), quest_id}` -> S2C `0x035C {quest_id, state: 1, dynamic_objective_id: 0}`.
2. **Craft:** Player approaches Crafting Station (`49962` Engraving Station for Runecrafting), runs circuit-board craft (`0x0852` `cast_token=0` -> `0x0854` -> `0x084F` for `SCH 5599/5707/5815/5923`) or cast-backed rune craft (`0x0852` `cast_token!=0` for `SCH 3526`). Server sends S2C `0x0853 {passed: 1, ...}` + S2C `0x0111` (output item) + **S2C `0x0361 {quest_id, objective_index: 0, count: 1}`**. Client sets bit `1 << 2` in `active_entry + 0x44`, shows `"Craft a ... (Completed)"` floater (`sound 0x1a` + `0x40`), and transitions locally to `Achieved (2)`.
3. **Complete:** C2S `0x035D {quest_id, reward_id: 0, by_communicator: 0}` -> S2C `0x035C {quest_id, state: 3, dynamic_objective_id: 0}` + S2C `0x0860` / `0x0856` (`50%` of `questXp = 18` -> **`+9` Tradeskill XP**; note the table columns above list raw `Quest2Reward.objectAmount` `%` values).

### 3.3 Static Work Order Board Quests (Technologist & Architect) — Objective Type 38 (`[table]`+`[code]`)

Technologist and Architect Work Orders on the capital boards use **static Type 38** objectives (`flags = 0x400`, `questRepeatPeriodEnum = 1` daily repeatable). Notice that **Work Order Boards are normal quest-giver creatures** (`0x07EA` `TalkTo = 0x25` -> `0x0357 DialogStart`), **not** special interaction types (`[code]`+`[table]`):
- **Level 10 Novice Boards:** Thayd `70362` (*Work Order Board*), Illium `70363` (*Work Order Board*).
- **Level 15 Apprentice Boards:** Thayd `26821` (*Work Order Board*), Illium `32276` (*Work Order Board*).

| Faction | Board (`giv`) | Quest ID | Lvl | Profession & Prereq Tier | Receiver NPC (`rec`) | Obj ID (`type=38`, `flg=0x400`) | Schematic (`data`) & Output (`Item2` x `outputCount`) | Needed `count` | Rewards (`Tier XP`, `Vouchers`) |
|---|---:|---:|---:|---|---|---:|---|---:|---|
| Illium | `70363` | `9975` | 10 | Technologist T1 (`34`) | `36464` Tiberia Marcela | `19051` | `272` -> `14840` Spirovine Medishot: Instant (`x4`) | `12` *(3 crafts)* | `+100` XP T`34`, `211` Vouchers |
| Illium | `70363` | `9976` | 10 | Technologist T1 (`34`) | `41915` Lieutenant Minor | `19052` | `273` -> `14841` Spirovine Medishot: Sustained (`x4`) | `12` *(3 crafts)* | `+166` XP T`34`, `316` Vouchers |
| Illium | `70363` | `9977` | 10 | Technologist T1 (`34`) | `36470` Technologist Corvianos | `19053` | `274` -> `14842` Spirovine Medishot: Delayed (`x4`) | `12` *(3 crafts)* | `+275` XP T`34`, `474` Vouchers |
| Illium | `70363` | `9987` | 10 | Architect T1 (`40`) | `36464` Tiberia Marcela | `19063` | `392` -> `31559` Metal Platform (`x1`) | `5` | `+100` XP T`40`, `211` Vouchers |
| Illium | `70363` | `9988` | 10 | Architect T1 (`40`) | `41915` Lieutenant Minor | `19064` | `372` -> `15290` Bramble Bush (Small) (`x1`) | `5` | `+166` XP T`40`, `316` Vouchers |
| Illium | `70363` | `9989` | 10 | Architect T1 (`40`) | `36471` Architect Cybene | `19065` | `3003` -> `31635` Long Fence (Granok) (`x1`) | `3` | `+275` XP T`40`, `474` Vouchers |
| Thayd | `70362` | `9993` | 10 | Technologist T1 (`34`) | `36426` Trainer Oaklee | `19069` | `272` -> `14840` Spirovine Medishot: Instant (`x4`) | `12` *(3 crafts)* | `+100` XP T`34`, `211` Vouchers |
| Thayd | `70362` | `9994` | 10 | Technologist T1 (`34`) | `20774` Coordinator Mills | `19070` | `273` -> `14841` Spirovine Medishot: Sustained (`x4`) | `12` *(3 crafts)* | `+166` XP T`34`, `316` Vouchers |
| Thayd | `70362` | `9995` | 10 | Technologist T1 (`34`) | `36433` Techsmith Praxa | `19071` | `274` -> `14842` Spirovine Medishot: Delayed (`x4`) | `12` *(3 crafts)* | `+275` XP T`34`, `474` Vouchers |
| Thayd | `70362` | `10005` | 10 | Architect T1 (`40`) | `36426` Trainer Oaklee | `19081` | `392` -> `31559` Metal Platform (`x1`) | `5` | `+100` XP T`40`, `211` Vouchers |
| Thayd | `70362` | `10006` | 10 | Architect T1 (`40`) | `20774` Coordinator Mills | `19082` | `372` -> `15290` Bramble Bush (Small) (`x1`) | `5` | `+166` XP T`40`, `316` Vouchers |
| Thayd | `70362` | `10007` | 10 | Architect T1 (`40`) | `36434` Contractor Drogor | `19083` | `3003` -> `31635` Long Fence (Granok) (`x1`) | `3` | `+275` XP T`40`, `474` Vouchers |
| Thayd | `26821` | `6114` | 15 | Technologist T2 (`35`) | `36426` Trainer Oaklee | `9357` | `277` -> `14845` Serpentlily Medishot: Instant (`x4`) | `12` *(3 crafts)* | `+100` XP T`35`, `342` Vouchers |
| Thayd | `26821` | `6115` | 15 | Technologist T2 (`35`) | `20774` Coordinator Mills | `9358` | `278` -> `14846` Serpentlily Medishot: Sustained (`x4`) | `12` *(3 crafts)* | `+166` XP T`35`, `513` Vouchers |
| Thayd | `26821` | `6116` | 15 | Technologist T2 (`35`) | `36433` Techsmith Praxa | `9359` | `279` -> `14847` Serpentlily Medishot: Delayed (`x4`) | `12` *(3 crafts)* | `+275` XP T`35`, `770` Vouchers |
| Thayd | `26821` | `6123` | 15 | Architect T2 (`41`) | `36426` Trainer Oaklee | `13920` | `376` -> `21482` Galeras Wall (`x1`) | `5` | `+100` XP T`41`, `342` Vouchers |
| Thayd | `26821` | `6124` | 15 | Architect T2 (`41`) | `20774` Coordinator Mills | `9364` | `865` -> `31622` Single Metal Crate (`x1`) | `5` | `+166` XP T`41`, `513` Vouchers |
| Thayd | `26821` | `6125` | 15 | Architect T2 (`41`) | `36434` Contractor Drogor | `9356` | `848` -> `35138` Wicked Fire Totem (`x1`) | `5` | `+275` XP T`41`, `770` Vouchers |
| Illium | `32276` | `7319` | 15 | Technologist T2 (`35`) | `36464` Tiberia Marcela | `13367` | `277` -> `14845` Serpentlily Medishot: Instant (`x4`) | `12` *(3 crafts)* | `+100` XP T`35`, `342` Vouchers |
| Illium | `32276` | `7320` | 15 | Technologist T2 (`35`) | `41915` Lieutenant Minor | `13368` | `278` -> `14846` Serpentlily Medishot: Sustained (`x4`) | `12` *(3 crafts)* | `+166` XP T`35`, `513` Vouchers |
| Illium | `32276` | `7321` | 15 | Technologist T2 (`35`) | `36470` Technologist Corvianos | `13369` | `279` -> `14847` Serpentlily Medishot: Delayed (`x4`) | `12` *(3 crafts)* | `+275` XP T`35`, `770` Vouchers |
| Illium | `32276` | `8540` | 15 | Architect T2 (`41`) | `36464` Tiberia Marcela | `15163` | `376` -> `21482` Galeras Wall (`x1`) | `5` | `+100` XP T`41`, `342` Vouchers |
| Illium | `32276` | `8541` | 15 | Architect T2 (`41`) | `41915` Lieutenant Minor | `15164` | `865` -> `31622` Single Metal Crate (`x1`) | `5` | `+166` XP T`41`, `513` Vouchers |
| Illium | `32276` | `8542` | 15 | Architect T2 (`41`) | `36471` Architect Cybene | `15165` | `848` -> `35138` Wicked Fire Totem (`x1`) | `5` | `+275` XP T`41`, `770` Vouchers |

### 3.4 Dynamic Work Order Board Quests (Armorer, Outfitter, Tailor, Weaponsmith) — Type 31 -> Type 38 (`[table]`+`[code]`+`[candidate]`)

All 49 active capital Work Order Board quests for the four circuit-board-crafting gear professions use **Type 31 placeholders** (`questRepeatPeriodEnum = 1`, `giver == receiver == Work Order Board`). Each quest picks **1 of 6** unreferenced **Type 38** rows (`count = 6`, `flags = 0x400`) in `QuestObjective.tbl` corresponding to that profession's 6 slots/weapon types at that tier and sub-series (*Training*, *Prototype*, *Capstone*; `objectAmount` XP values below are `%` of `TradeskillTier.questXp`):

| Profession | Tier (`TradeskillTier`) | Sub-series | Thayd Quest (`Board`) | Thayd Type 31 `Obj` (`pool`) | Thayd Candidate Type 38 `QuestObjective` IDs (`SCH` range, `cnt=6`) | Illium Quest (`Board`) | Illium Type 31 `Obj` (`pool`) | Illium Candidate Type 38 `QuestObjective` IDs (`SCH` range, `cnt=6`) | Rewards (`Vouchers`, `Tier XP`) |
|---|---|---|---|---|---|---|---|---|---|
| **Armorer** | T1 Novice (`9`) | Training | `Q10146` (`70362`) | `19380` (`381`) | `19381..19386` (`SCH 5707..5712`) | `Q10152` (`70363`) | `19422` (`387`) | `19428..19433` (`SCH 5707..5712`) | `75` Vouchers, `+75` XP T`9` |
| **Armorer** | T1 Novice (`9`) | Prototype | `Q10168` (`70362`) | `19610` (`416`) | `19630..19635` (`SCH 5713..5718`) | `Q10178` (`70363`) | `19620` (`426`) | `19690..19695` (`SCH 5713..5718`) | `100` Vouchers, `+100` XP T`9` |
| **Armorer** | T1 Novice (`9`) | Capstone | `Q10188` (`70362`) | `19888` (`436`) | `19750..19755` (`SCH 5719..5724`) | `Q10198` (`70363`) | `19898` (`446`) | `19810..19815` (`SCH 5719..5724`) | `125` Vouchers, `+125` XP T`9` |
| **Armorer** | T2 Appr. (`10`) | Training | `Q10147` (`26821`) | `19417` (`382`) | `19387..19392` (`SCH 5725..5730`) | `Q10153` (`32276`) | `19423` (`388`) | `19434..19439` (`SCH 5725..5730`) | `150` Vouchers, `+75` XP T`10` |
| **Armorer** | T2 Appr. (`10`) | Prototype | `Q10169` (`26821`) | `19611` (`417`) | `19636..19641` (`SCH 5731..5736`) | `Q10179` (`32276`) | `19621` (`427`) | `19696..19701` (`SCH 5731..5736`) | `200` Vouchers, `+100` XP T`10` |
| **Armorer** | T2 Appr. (`10`) | Capstone | `Q10189` (`26821`) | `19889` (`437`) | `19756..19761` (`SCH 5737..5742`) | `Q10199` (`32276`) | `19899` (`447`) | `19816..19821` (`SCH 5737..5742`) | `250` Vouchers, `+125` XP T`10` |
| **Outfitter** | T1 Novice (`15`) | Training | `Q10216` (`70362`) | `20356` (`553`) | `20536..20541` (`SCH 5815..5820`) | `Q10226` (`70363`) | `20366` (`563`) | `20596..20601` (`SCH 5815..5820`) | `75` Vouchers, `+75` XP T`15` |
| **Outfitter** | T1 Novice (`15`) | Prototype | `Q10236` (`70362`) | `20376` (`573`) | `20656..20661` (`SCH 5821..5826`) | `Q10246` (`70363`) | `20386` (`583`) | `20716..20721` (`SCH 5821..5826`) | `100` Vouchers, `+100` XP T`15` |
| **Outfitter** | T1 Novice (`15`) | Capstone | `Q10256` (`70362`) | `20396` (`593`) | `20776..20781` (`SCH 5827..5832`) | `Q10266` (`70363`) | `20406` (`603`) | `20836..20841` (`SCH 5827..5832`) | `125` Vouchers, `+125` XP T`15` |
| **Outfitter** | T2 Appr. (`16`) | Training | `Q10217` (`26821`) | `20357` (`554`) | `20542..20547` (`SCH 5833..5838`) | `Q10227` (`32276`) | `20367` (`564`) | `20602..20607` (`SCH 5833..5838`) | `150` Vouchers, `+75` XP T`16` |
| **Outfitter** | T2 Appr. (`16`) | Prototype | `Q10237` (`26821`) | `20377` (`574`) | `20662..20667` (`SCH 5839..5844`) | `Q10247` (`32276`) | `20387` (`584`) | `20722..20727` (`SCH 5839..5844`) | `200` Vouchers, `+100` XP T`16` |
| **Outfitter** | T2 Appr. (`16`) | Capstone | `Q10257` (`26821`) | `20397` (`594`) | `20782..20787` (`SCH 5845..5850`) | `Q10267` (`32276`) | `20407` (`604`) | `20842..20847` (`SCH 5845..5850`) | `250` Vouchers, `+125` XP T`16` |
| **Tailor** | T1 Novice (`66`) | Training | `Q10279` (`70362`) | `20951` (`407`) | `19556..19561` (`SCH 5923..5928`) | `Q10313` (`70363`) | `20983` (`451`) | `19840..19845` (`SCH 5923..5928`) | `75` Vouchers, `+75` XP T`66` |
| **Tailor** | T1 Novice (`66`) | Prototype | `Q10290` (`70362`) | `20961` (`408`) | `19562..19567` (`SCH 5929..5934`) | `Q10323` (`70363`) | `20993` (`457`) | `19876..19881` (`SCH 5929..5934`) | `100` Vouchers, `+100` XP T`66` |
| **Tailor** | T1 Novice (`66`) | Capstone | `Q10304` (`70362`) | `20974` (`409`) | `19568..19573` (`SCH 5935..5940`) | `Q10335` (`70363`) | `21004` (`458`) | `19882..19887` (`SCH 5935..5940`) | `125` Vouchers, `+125` XP T`66` |
| **Tailor** | T2 Appr. (`67`) | Training | `Q10282` (`26821`) | `20954` (`459`) | `19908..19913` (`SCH 5941..5946`) | `Q10316` (`32276`) | `20986` (`462`) | `19926..19931` (`SCH 5941..5946`) | `150` Vouchers, `+75` XP T`67` |
| **Tailor** | T2 Appr. (`67`) | Prototype | `Q10294` (`26821`) | `20965` (`460`) | `19914..19919` (`SCH 5947..5952`) | `Q10326` (`32276`) | `20996` (`464`) | `19938..19943` (`SCH 5947..5952`) | `200` Vouchers, `+100` XP T`67` |
| **Tailor** | T2 Appr. (`67`) | Capstone | `Q10306` (`26821`) | `20976` (`461`) | `19920..19925` (`SCH 5953..5958`) | `Q10338` (`32276`) | `21007` (`465`) | `19944..19948`* (`SCH 5953..5957`) | `250` Vouchers, `+125` XP T`67` |
| **Weaponsmith** | T1 Novice (`1`) | Training | `Q10345` (`70362`) | `21014` (`508`) | `20203..20208` (`SCH 5599..5604`) | `Q10375` (`70363`) | `21044` (`517`) | `20257..20262` (`SCH 5599..5604`) | `75` Vouchers, `+75` XP T`1` |
| **Weaponsmith** | T1 Novice (`1`) | Prototype | `Q10355` (`70362`) | `21024` (`509`) | `20209..20214` (`SCH 5605..5610`) | `Q10385` (`70363`) | `21054` (`518`) | `20263..20268` (`SCH 5605..5610`) | `100` Vouchers, `+100` XP T`1` |
| **Weaponsmith** | T1 Novice (`1`) | Capstone | `Q10365` (`70362`) | `21034` (`510`) | `20215..20220` (`SCH 5611..5616`) | `Q10395` (`70363`) | `21064` (`519`) | `20269..20274` (`SCH 5611..5616`) | `125` Vouchers, `+125` XP T`1` |
| **Weaponsmith** | T2 Appr. (`2`) | Training | `Q10348` (`26821`) / `Q10349` (`27676`) | `21017` (`520`) / `21018` (`526`) | `20275..20280` (`SCH 5617..5622`) | `Q10379` (`32276`) | `21048` (`523`) | `20294..20299` (`SCH 5617..5622`) | `150` Vouchers, `+75` XP T`2` |
| **Weaponsmith** | T2 Appr. (`2`) | Prototype | `Q10359` (`26821`) | `21028` (`521`) | `20282..20287` (`SCH 5623..5628`) | `Q10389` (`32276`) | `21058` (`524`) | `20300..20305` (`SCH 5623..5628`) | `200` Vouchers, `+100` XP T`2` |
| **Weaponsmith** | T2 Appr. (`2`) | Capstone | `Q10369` (`26821`) | `21038` (`522`) | `20288..20293` (`SCH 5629..5634`) | `Q10399` (`32276`) | `21068` (`525`) | `20306..20311` (`SCH 5629..5634`) | `250` Vouchers, `+125` XP T`2` |

*\*Table data quirk (`[table]`): in `QuestObjective.tbl`, `Obj 19949` (the 6th row after `19944..19948` for Illium Tailor T2 Capstone) has `data = 5952` (Prototype Boots) instead of `5958` (Capstone Boots); excluding `19949` or including `19944..19948` avoids offering a Prototype item under a Capstone work order.*

**Message flow (Type 31 -> Type 38 dynamic Work Order):**
1. **Board dialog:** C2S `0x07EA {unit_id: board_unit_id, interaction_type: 0x25}` -> S2C `0x0357 {unit_id: board_unit_id}` -> C2S `0x0356 {}`. Client checks `Prerequisite.tbl` (`PrerequisiteType == 19` Tradeskill Tier learned) locally and lists eligible Work Orders.
2. **Accept & dynamic slot assignment:**
   - C2S `0x035B {giver_item: (300, 0xFFFFFFFF), quest_id}` (e.g. `quest_id = 10146`).
   - Server selects one candidate `QuestObjective.tbl` ID from that quest's pool (e.g. `dynamic_objective_id = 19381`, `SCH 5707`, `item2IdOutput = 81494`, `needed = 6`), persists `(quest_id, dynamic_objective_id)` on the character, checks current inventory count `owned` of item `81494`, and sends:
     - **S2C `0x035C {quest_id: 10146, state: 1, dynamic_objective_id: 19381}`**
     - If `owned > 0`: **S2C `0x0361 {quest_id: 10146, objective_index: 0, count: min(owned, 6)}`**
   - Client replaces `quest->objectives[0]` (`quest + 0x98 == 0`) with `QuestObjective[19381]` (`type = 38`, `flags = 0x400`, `count = 6`); if auto-track runs `ShowHintArrow`, `FUN_140553890` fires `WorkOrderLocate(5707)` instead of a 3D arrow.
3. **Craft / item acquisition (`0..6` items):**
   - Each time the player crafts (`0x0852` -> `0x0854` -> `0x084F` -> `0x0853` + `0x0111`) or otherwise gains/loses item `81494`, server sends **S2C `0x0361 {quest_id: 10146, objective_index: 0, count: new_owned_count}`**.
   - Client displays `"Obtain Novice's Training Hauberks to be delivered to Thayd (1/6)"` .. `"(Completed)"`. At `count == 6`, bit `1 << 2` is set in `active_entry + 0x44`, `FUN_1405fbc40` returns `Achieved (2)`, and clicking the tracker row now spawns a 3D hint arrow to the Work Order Board (`WorldLocation2IdReceiver`).
4. **Relog while active (world entry):**
   - Server includes `{quest_id: 10146, state: 1, dynamic_objective_id: 19381, flags: (tracked ? 2 : 0) | (owned >= 6 ? 4 : 0), objective_count: 1, objective_counts: [owned], ...}` in **S2C `0x035F QuestInit`**.
5. **Turn-in at the Work Order Board:**
   - C2S `0x035D {quest_id: 10146, reward_id: 0, by_communicator: 0}`.
   - Server removes `6x` item `81494` (`0x0148` / `0x017F`), sends **S2C `0x035C {quest_id: 10146, state: 3, dynamic_objective_id: 0}`**, grants `+75` Crafting Vouchers via **S2C `0x0919 {type: 3, value: new_voucher_total}`**, and grants `75%` of `questXp = 18` (`+13` Armorer XP) via **S2C `0x0860` / `0x0856`**.

### 3.5 Other Capital `QuestCategory = 53` Quests & Inactive Legacy Rows (`[table]`)

- **Crafting Vouchers intro (`lvl 18`):**
  - Thayd `Q9438` (*I'll Vouch for Your Skills*, 0 objectives -> grants `250` Vouchers on turn-in) -> `Q9448` (*Vouchers: What Are They Good For?*, `Obj 18069` **`type = 5`**, `data = 0`, `count = 1`: *"Buy a Blueprint: Basic Power Core (`54409`) from Voucher Vendor (`47172`)"*, grants `250` Vouchers; server triggers `0x0361` when item `54409` is bought via `0x00BE VendorBuy`).
  - Illium `Q9469` -> `Q9449` (`Obj 18070` **`type = 5`**, vendor `47413`, identical flow).
- **Dye / Appearance Modificator intro (`lvl 14`):**
  - Thayd `Q9083` / Illium `Q9102` (*Chromatic Magnificence*, `Obj 16431` / `16446` **`type = 4`** collect `Item2 34058` from creature `53310`, grants `Item2 33856`).
- **Inactive / unoffered legacy & endgame rows in `QuestCategory = 53` (no `Creature2` giver in `.tbl`):**
  - Pre-F2P zero-objective communicator/board stubs (`Q5240..Q5242`, `Q6022..Q6024`, `Q6381..Q6382`, `Q7250..Q7252`, `Q7268..Q7269`, `Q7280..Q7285`, `Q7301..Q7303`, `Q9972..Q9974`, `Q9978..Q9986`, `Q9990..Q9992`, `Q9996..Q10004`) and legacy Type 31 rows (`Q6383`, `Q7270` with `count = 0`), plus Level 50 Master T6 *Complex / Genetic / Datascape* Type 31 rows (`Q10151, Q10157, Q10177, Q10187, Q10197, Q10207, Q10225, Q10235, Q10245, Q10255, Q10265, Q10275, Q10289, Q10302, Q10312, Q10322, Q10332, Q10344, Q10354, Q10364, Q10374, Q10384, Q10394, Q10404`, whose matching candidate pools are `Objs 19411..19416`, `19458..19463`, `19684..19689`, `19744..19749`, `19804..19809`, `19870..19875`, `20130..20165`, `20590..20895`, `20915..20950`), have **no `Creature2.tbl` giver** (`giv = []`) in stock tables (and `Q9643`/`Q9644` *What's Cookin'?* have empty text).

---

## 4. Confidence Summary & Open Questions

- **High confidence (`[code]`+`[table]`+`[lua]`):**
  - Zero local quest-objective counting in `WildStar64.exe`: `FUN_14079d700` on vtable `0x140b6f9d0` is written exclusively by S2C [0x035F](0x035F-QuestInit.md) and S2C [0x0361](0x0361-QuestObjectiveProgress.md).
  - Exact binary roles of Type `31` (`0x1f` -> `CQuest + 0x98` dynamic slot in `FUN_14054f290`, replaced by `dynamic_objective_id` in `FUN_1405fbdc0`), Type `33` (`0x21` -> schematic craft in `FUN_140551d40`, `FUN_1404dd4c0`, `FUN_1405e6da0`), and Type `38` (`0x26` -> work-order schematic output obtain with `flags = 0x400` discrete-count override in `FUN_140553750` / `FUN_1406652e0` and `WorkOrderLocate(idSchematic)` in `FUN_140553890`).
  - Complete capital quest IDs, board/trainer `Creature2` IDs, prerequisites, `TradeskillSchematic2` / `Item2` IDs, and `Quest2Reward` types (`1` Item2, `3` Currency `4` Crafting Vouchers, `4` `TradeskillTier` XP).
- **Unproven from client binary & tables alone (`[unproven]`):**
  1. **Exact server pool table for `QuestObjective.data` (`38..621`) on Type 31 rows:** not shipped in client `.tbl` files. For all 49 active capital Work Order Board quests (`Q10146..Q10399`), the contiguous 6-row Type 38 blocks in `QuestObjective.tbl` (`Objs 19381..20847`) uniquely identify each quest's candidate schematics by profession, tier, sub-series, and capital delivery location (`[candidate]`), including whether a server rolls per-character on accept or per-daily-period.
  2. **Server-side item eligibility & consumption details on Type 38 turn-in (`0x035D`):** whether items bought/traded from other players count identically to self-crafted items (the objective wording *"Obtain ... to be delivered"* and item-ID matching strongly indicate any unequipped stack of `item2IdOutput` in bags counts and is consumed on `0x035D`, whereas Type 33 *"Craft a ..."* counts craft completions without consuming the item).
