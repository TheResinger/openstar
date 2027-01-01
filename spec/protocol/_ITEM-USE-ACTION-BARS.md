# Item Use, Quest Tools, Context Spell Shortcuts & Floating Action Bars

Derived 2026-11-18 from `WildStar64.exe` through the read-only Ghidra project, client `.tbl` tables (`Item2.tbl`, `ItemSpecial.tbl`, `Quest2.tbl`, `QuestObjective.tbl`, `VirtualItem.tbl`, `ActionBarShortcutSet.tbl`, `Spell4.tbl`, `Spell4Base.tbl`, `Spell4Effects.tbl`, `Spell4CastResult.tbl`, `Prerequisite.tbl`), localized strings (`en-US.bin`), stock UI Lua (`UI/ActionBarShortcut/`, `UI/ActionBarFrame/`, `UI/Inventory/`, `UI/QuestTracker/`, `UI/QuestLog/`, `UI/ContractTracker/`, `UI/PublicEventTracker/`, `UI/ChallengeTracker/`, `UI/PathTracker/`, `UI/ClassResources/`, `UI/RewardIcons/`).

Confidence markers used throughout: **[code]** = verified directly in `WildStar64.exe`; **[table]** = verified in client `.tbl` assets; **[lua]** = verified in stock client addon Lua/XML; **[inferred]** = server-side pairing deduced from client handlers/senders; **[unproven]** = server-authored data or retail behaviour that requires a live packet capture.

---

## 1. Message Map & Architectural Overview

### 1.1 Protocol Message Map

| Opcode | Dir | Spec | Role |
|---|---|---|---|
| **`0x0943`** | **C2S** | [0x0943-ItemUseRequest.md](0x0943-ItemUseRequest.md) | Requests activation of a real `Item2.tbl` item instance (`ItemSpecial.spell4IdOnActivate != 0`) from a bag, equipped slot, or item shortcut (`{u32 client_cast_id, ItemLocation item_location, u32 target_unit_id, ItemLocation target_item_location, Vector3 position}`). |
| `0x0111` | S2C | [0x0111-ItemAdd.md](0x0111-ItemAdd.md) | Delivers real inventory items (`ItemRecord`), including quest-pushed tool items (`Quest2.pushed_itemId00..05`, `reason = 8 Quest`). |
| **`0x00CA`** | **S2C** | [0x00CA-ItemCharges.md](0x00CA-ItemCharges.md) | Updates remaining charges (`item + 0x7c`, `Item:GetCharges()`) on an existing item instance (`{u64 item_guid, u32 charges}`). |
| `0x017F` | S2C | [0x017F-ItemStackCount.md](0x017F-ItemStackCount.md) | Updates stack count (`item + 0x78`) when a multi-stack consumable or reagent is spent (`reason = 1 ConsumeCharge` or `2 SpellReagent`). |
| `0x0148` | S2C | [0x0148-ItemRemove.md](0x0148-ItemRemove.md) | Deletes an item instance (`{u64 item_guid, 6b reason}`) when its final charge/stack is spent (`1 ConsumeCharge`) or its owning quest completes/abandons (`8 Quest`). |
| `0x016A` | C2S | [0x016A-ActionBarShortcutSet.md](0x016A-ActionBarShortcutSet.md) | Assigns or clears a player action-bar slot `0..47` (`shortcut_type = 1` with `object_id = Item2.ID` on auxiliary slots `12..47`). |
| `0x019D` | S2C | [0x019D-ActionSet.md](0x019D-ActionSet.md) | Populates one of the 4 persistent player action sets (`world + 0xac0`, 48 slots each) via `FUN_1403c1bf0`. |
| **`0x0176`** | **S2C** | [0x0176-ContextSpellShortcut.md](0x0176-ContextSpellShortcut.md) | Adds or removes a temporary context spell shortcut (`{18b spell4_id, 3b owner_type, u32 owner_id, bool add}`) for a Path Mission (`0`), Quest (`1`), Quest Objective (`2`), Public Event Objective (`3`), or Challenge (`4`). |
| **`0x009D`** | **C2S** | [0x009D-CastSpell.md](0x009D-CastSpell.md) | Casts a context spell shortcut registered in `world + 0x1480` (`{u32 client_cast_id, 18b spell_id, u32 target_unit_id, Vector3 position}`). |
| **`0x016C`** | **S2C** | [0x016C-ActionBarShortcutBar.md](0x016C-ActionBarShortcutBar.md) | Shows, replaces, or hides one of the 9 temporary/auxiliary shortcut bars (`world + 0x10e8[bar_index][0..11]`) from an `ActionBarShortcutSet.tbl` row (`{4b bar_index, 14b shortcut_set_id, u32 unit_id}`). |
| **`0x016B`** | **S2C** | [0x016B-ActionBarShortcutDynamic.md](0x016B-ActionBarShortcutDynamic.md) | Shows, replaces, or hides one of the 9 temporary/auxiliary shortcut bars from an ad-hoc list of `(object_id, shortcut_type)` pairs (`{4b bar_index, u32 unit_id, 4b count, u32[count] object_ids, u32[count] shortcut_types}`). |
| **`0x0096`** | **C2S** | [0x0096-CastIndexedAction.md](0x0096-CastIndexedAction.md) | Casts a spell slot on a floating, vehicle, or pet shortcut bar (`{u32 client_cast_id, 4b slot_index, 4b bar_group, u32 target_unit_id, Vector3 position}`). |
| **`0x068A`** | **C2S** | [0x068A-ActionBarUnitPetCommand.md](0x068A-ActionBarUnitPetCommand.md) | Executes a unit-bound pet command (`shortcut_type = 11`, Attack/Stop/Recharge) when the bar's `unit_id` exists (`{u32 bar_index, u32 slot_index}`). |
| **`0x0073`** | **C2S** | [0x0073-ActionBarPetCommand.md](0x0073-ActionBarPetCommand.md) | Executes a generic pet command (`shortcut_type = 12`, Attack/Stop/Recharge) without unit lookup (`{u32 bar_index, u32 slot_index}`). |
| `0x01AF` | C2S | [0x01AF-VehicleDisembarkRequest.md](0x01AF-VehicleDisembarkRequest.md) | Empty-body disembark/cancel request sent by `GCBar` built-in `8` (`Disembark`), used on 57 `ActionBarShortcutSet.tbl` rows as the bar's "Exit / Leave" button. |
| `0x035B` / `0x0365` | C2S | [0x035B-QuestAccept.md](0x035B-QuestAccept.md) / [0x0365-QuestRetry.md](0x0365-QuestRetry.md) | Sent when using a quest-starting item (`Item2.quest2IdActivation != 0`, `spell4IdOnActivate == 0`). |
| `0x07FD` / `0x07FC` / `0x07F4` / `0x07FE` / `0x0804` | S2C | [_COMBAT.md](_COMBAT.md) | Standard cast start / fail / result / end / cooldown lifecycle shared by `0x0943`, `0x009D`, and `0x0096`. |

### 1.2 The Three Quest-Tool & Temporary-Ability Mechanisms [code]+[table]+[lua]

Quests, path missions, public events, challenges, and buff encounters present temporary tools or abilities through **three distinct client pipelines**. They do not share wire opcodes:

| Mechanism | Client State | How Delivered S2C | Where Shown in Stock UI | Keybind / Click | C2S Sent |
|---|---|---|---|---|---|
| **1. Real Inventory Quest Tool** | `ItemRecord` in `world + 0xa0` (`Item2.tbl` + `ItemSpecial.tbl`) | `0x0111 ItemAdd` (`Quest2.pushed_itemId00..05` on accept, or looted) | `InventoryBag` (and optional `ABar` slots `12..47` via `0x016A` type `1`) | Bag right-click, cursor target (`DDUseItemWithTarget` / `DDUseItemWithInventory`), or `ABar` button | **`0x0943 ItemUseRequest`** |
| **2. Context Spell Shortcut** *(often paired with a display-only `VirtualItem`)* | RB-tree `world + 0x1478` (head `world + 0x1480`), shortcut type `9` | `0x0176 ContextSpellShortcut` (`owner_type` `0..4`, `add = 1`) | Tracker button (`TSQBar`, `TSQOBar`, `TSPEOBar`, `TSCBar`, `TSMBar`) + `RewardIcons` on valid target units | Tracker button click, `CastObjectiveAbility` (`0x30`, default `'T'`), or `PathAction` (`0x23`) | **`0x009D CastSpell`** |
| **3. Floating / Temporary Action Bar** | `world + 0x10e8[bar_index][0..11]` & `world + 0x10c0[bar_index]` (`bar_index` `7` or `8`; `0` for `VehicleBar`) | `0x016C ActionBarShortcutBar` (static `ActionBarShortcutSet.tbl`) or `0x016B ActionBarShortcutDynamic` | `ActionBarShortcut.lua` popup bar (`SBar`, up to 8 buttons `0..7`; `ActionBarFrame.lua` for `0`) | Bar button click or `FloatingActionBar_Slot1..7` (`0x86..0x8b, 0xda`) | **`0x0096 CastIndexedAction`** (type `6`/`7`/`10`), **`0x0943`** (type `1`), **`0x01AF`** (`GCBar 8`), **`0x068A`**/`0x0073` (types `11`/`12`) |

---

## 2. Real Inventory Item Use & Quest Tool Items (`0x0943`)

### 2.1 Authored Table Structure (`Item2.tbl`, `ItemSpecial.tbl`, `Quest2.tbl`) [table]+[code]

Across `71,918` rows in `Item2.tbl`:
- **Activation spell (`Item2.itemSpecialId00` -> `ItemSpecial.spell4IdOnActivate`, `+0x80` in `ItemSpecial`):** defines the `Spell4.tbl` cast when the item is used (`FUN_1403ad4b0`).
- **Quest-gated tool items (`350` rows in `Item2.tbl`):**
  - `Item2.quest2IdActivationRequired` (in-memory `item_def + 0x1b4`): `Quest2.tbl` ID required to activate the item (`350` rows nonzero).
  - `Item2.questObjectiveActivationRequired` (in-memory `item_def + 0x1b8`, signed `i32`): `-1` when usable at any time while the quest is `Accepted` (`94` of the `350` rows), or `0..N` naming the 0-based quest objective slot index (`256` rows).
  - `Item2.maxCharges` (in-memory `item_def + 0x1a4`): maximum charge count (`0` = unlimited uses while the item remains in bags, e.g. reusable quest tools; `>= 1` = finite charges stored per instance in `ItemRecord.charges` at `item + 0x7c`, e.g. `Item 6081` Mine Kit `maxCharges = 3` for Q3222).
- **Quest-pushed real items (`114` rows in `Quest2.tbl`):** `Quest2.pushed_itemId00..05` and `pushed_itemCount00..05` name real `Item2.tbl` items that the server grants via [0x0111 ItemAdd](0x0111-ItemAdd.md) (`reason = 8 Quest`) when the quest is accepted and removes via [0x0148 ItemRemove](0x0148-ItemRemove.md) (`reason = 8 Quest`) when the quest is turned in or abandoned **[table]+[inferred]**.
- **Quest-starting items (`169` rows in `Item2.tbl`):** `Item2.quest2IdActivation` (in-memory `item_def + 0x1b0`) names a `Quest2.tbl` offered by right-clicking the item when `spell4IdOnActivate == 0`.

### 2.2 Central Item-Use Router (`FUN_1403998e0`) [code]

Every bag right-click (`FUN_1406d34c0`), drag-onto-world (`FUN_1406d9bf0`), item-on-item drop (`FUN_1406d50f0`), unit-cursor click (`FUN_1406d5750`), action-bar item shortcut (`FUN_1405c9590`), Gadget keybind (`GCBar 0`), Potion keybind (`GCBar 27`), and tradeskill harvesting tool check (`FUN_14039d8c0`) enters **`FUN_1403998e0(world, &item_loc, mode, target_ptr)`**:

1. **Lookup:** resolves `item = FUN_1403ae7e0(world + 0xa0, *item_loc)` and `item_def = Item2[*(u32 *)(item + 0x50)]`. Returns `Spell4CastResult` `0x16` (`22`, `ItemBadId`) if missing.
2. **Unusable salvageable item:** if `FUN_1403ad020(item) == 0` (the item has `(item_def->flags & 0x100) != 0` Salvageable and no usable activation), calls `FUN_1403c1460` to send [0x015E ItemSalvageRequest](0x015E-ItemSalvageRequest.md) and returns `0`.
3. **Equippable item in non-equipped container:** if `(item_def->flags & 0x400) != 0` (`Equippable`), `item_def->equippedSlotFlags != 0`, and `item_loc.location != 0` (not already equipped), calls `FUN_140399de0` -> [0x0182 ItemMoveRequest](0x0182-ItemMoveRequest.md) to equip it.
   - **Important nuance [code]:** once an item **is** in the equipped container (`item_loc.location == 0`, such as an equipped Gadget at `(0, 11)` or WeaponTool at `(0, 6)`), or if `(item_def->flags & 0x200) != 0` ("use without equipping"), execution skips step 3 and proceeds to cast `spell4IdOnActivate`.
4. **Active mount toggle:** if the player is currently mounted (`FUN_14039def0`) and `spell4IdOnActivate == *(u32 *)(world + 0x67b0)` (the active mount spell), calls `FUN_14039e400` ([0x01AF VehicleDisembarkRequest](0x01AF-VehicleDisembarkRequest.md)) to dismount instead of re-casting.
5. **Item prerequisite (`item_def + 0x198`, `Item2.prerequisiteId`):** validated via `FUN_1405a0ca0(DAT_140c659a0, prereq_id, controlled_unit, controlled_unit)`. On failure, fires `"PrereqFailureMessage"` and `"SpellCastFailed"` (`0x11 = 17`, `SpellPreRequisites`).
6. **Spell activation (`spell4IdOnActivate != 0`):**
   - Resolves `Spell4` via `FUN_1407a0fd0`.
   - If `Spell4TargetMechanics.targetType == 4` (freeform ground reticle) and `world + 0x6cf4 != 1` (reticle not yet confirmed), arms **ground-reticle mode `1`** (in `FUN_1403998e0` itself; [ground-reticle.md](../rules/ground-reticle.md)): sets `world + 0x6cf4 = 1`, stores `item_loc` (`u64`) at `world + 0x6cf8`, keeps the spell at `world + 0x6ce8`, and returns `0` without sending a packet yet.
   - Otherwise calls **`FUN_140398cc0`** to validate and transmit **`C2S 0x0943 ItemUseRequest`**.
7. **Non-spell fallbacks (`spell4IdOnActivate == 0`):**
   - **`item_def->quest2IdActivation != 0` (`+0x1b0`):** calls `FUN_14039c8a0(world, item)`:
     - Checks quest prerequisites (`FUN_1405f9360`); if unmet, returns `0x1c` (`ItemQuestRequirementsNotMet`). If quest state is `1` (`Accepted`), `2` (`Achieved`), `3` (`Completed`), or `5`, returns `0x1e` (`30`).
     - If `(Quest2.flags & 0x800) != 0` (auto-accept) and `Quest2.type < 4`, immediately sends [0x0365 QuestRetry](0x0365-QuestRetry.md) (when state is `4 Botched`) or [0x035B QuestAccept](0x035B-QuestAccept.md) (`giver_item = item_loc`).
     - Otherwise stores `item_loc` in `DAT_140c7dc6c` and opens the local quest offer UI (`FUN_1405fbb10`), which sends `0x035B` with `giver_item = DAT_140c7dc6c` if accepted.
   - **`item_def->housingDecorInfoId != 0` (`+0x1d0`):** calls `FUN_1404b99b0` -> [0x04E7 DepositDecorItem](0x04E7-DepositDecorItem.md).
   - **`item_def->genericUnlockSetId != 0` (`+0x1d8`):** calls `FUN_1404528b0` -> sends `C2S 0x0400` (`GenericUnlockItem`) or fires `"ConfirmPartialUnlock"` when some entries in the unlock set are already unlocked.
   - **Otherwise:** fails locally with `0x17` (`23`, `ItemNoSpellId`).

### 2.3 All Four Item Targeting Modes (`MainBagWindow` + World Input) [code]

Before or during `FUN_1403998e0`, the client handles four distinct `Spell4Base.castMethod` flows so `0x0943` carries the right target fields:

| `Spell4Base.castMethod` | Client Entry Path | How Target Is Chosen | `0x0943` Target Fields Populated |
|---|---|---|---|
| `0` (Self / Instant / Aura / Directional) | `FUN_1406d34c0` -> `FUN_1403998e0(world, &loc, 0, NULL)` | Current target unit (`controlled + 0x108`) if spell allows/uses one, else `0` | `target_unit_id = cast+0x158` (`0` or unit), `target_item_location = (300, -1)`, `position = world+0x6d10` |
| `1` (Unit-targeted, e.g. Q3619 Surveying Device) | `FUN_1406d34c0` tests current target via `FUN_1403986f0` | If current target is valid, casts immediately (`mode = 2`); else starts `"DDUseItemWithTarget"` cursor mode (`FUN_1406d5750` world click on hovered unit `world + 0x6708`, `mode = 3`) | `target_unit_id = chosen_unit_id`, `target_item_location = (300, -1)`, `position = world+0x6d10` |
| `4` (Ground-reticle AoE, e.g. thrown quest bomb/trap) | `FUN_1403998e0` arms reticle mode `1` (`world + 0x6cf4 = 1`, `world + 0x6cf8 = loc`) | World left-click in `FUN_1404d8db0` re-calls (`FUN_14053a210` keeps `world + 0x6d10..+0x6d18`) `FUN_1403998e0(world, world+0x6cf8, 0, NULL)` | `target_unit_id = 0`, `target_item_location = (300, -1)`, `position = ground_hit_xyz` |
| `6` (Item-targeted, e.g. dye, rune/unlock tool) | `FUN_1406d34c0` starts `"DDUseItemWithInventory"` drag | Clicking a target bag slot in `FUN_1406d50f0` resolves target item (`0x5a TargetUnknown` if empty) and calls `FUN_1403998e0(world, &src_loc, 1, &dst_loc)` (`0x05`/`0x5b` if not `castMethod 6`) | `target_unit_id = 0`, `target_item_location = dst_loc`, `position = world+0x6d10` |

### 2.4 Quest, Objective & Checklist Validation in `FUN_140398cc0` [code]

Inside `FUN_140398cc0` (the `0x0943` sender), before the generic spell-cast validator `FUN_1403988d0` runs:

1. **Charges check:** if `item_def->maxCharges != 0` (`+0x1a4`) and `item->charges == 0` (`+0x7c`), returns `0x19` (`25`, `ItemCharges`).
2. **Required level check:** if `player_level < FUN_1403ad6d0(item)`, returns `0x1a` (`26`, `ItemTooHighLevel`).
3. **Quest & objective requirement check (`quest_id = item_def->quest2IdActivationRequired` at `+0x1b4`, `obj_idx = item_def->questObjectiveActivationRequired` at `+0x1b8`):**
   - If `quest_id != 0`:
     - Queries `quest_state = FUN_14054ec00(DAT_140c65b80, quest_id)`.
     - **Case A (`obj_idx == -1`, quest-wide tool):** requires `quest_state == 1` (`Accepted`). If `quest_state` is `2` (`Achieved`) or `3` (`Completed`), fails with `0x1d` (`29`, `ItemObjectiveComplete`); otherwise fails with `0x1c` (`28`, `ItemQuestRequirementsNotMet`).
     - **Case B (`obj_idx >= 0`, objective-scoped tool):**
       - If `FUN_1405510d0(DAT_140c65b80, quest_id, obj_idx) != 0` (objective already completed (`count >= required`) or quest state in `{2, 3}`), fails with `0x1d` (`ItemObjectiveComplete`).
       - If `FUN_140550c00(DAT_140c65b80, quest_id, obj_idx) == 0` (quest not `Accepted` or objective not currently unlocked/revealed), fails with `0x1c` (`ItemQuestRequirementsNotMet`).
       - **Per-unit checklist check (`FUN_1405517a0` & `FUN_140551730`):** if the objective is a checklist type (`QuestObjective.type` in `{10, 13, 14, 18}`, or `{27, 28}` with subtype `1` or `2`) **and** the resolved target unit `target != controlled_unit`:
         - Reads the target unit's checklist index `bit_idx = *(i32 *)(target + 0x35f8)`.
         - If `bit_idx == -1` or `FUN_140551730(DAT_140c65b80, quest_id, obj_idx, bit_idx) != 0` (that specific unit/prop bit has already been credited in the objective's bitmask at `active_obj + 0x10`), fails locally with `0x1c` (`ItemQuestRequirementsNotMet`).
4. **Deferral & approach handling:**
   - **Mounted:** if the spell cannot be cast while mounted (`(spell_flags & 0x200) == 0` while mounted), dismounts (`FUN_14039e400` -> `0x01AF`) and queues deferred action **`world + 0x6648 = 1`** (storing `item->guid` at `world + 0x6678`, `item_loc` at `world + 0x66a0`, `mode` at `world + 0x66a8`, `target_item_loc` at `world + 0x66b0`, `target_unit_id` at `world + 0x6668`). When `FUN_14039eaf0` resumes case `1`, it verifies the item at `item_loc` still has the exact `guid` (`FUN_1403ad650`) before re-invoking `FUN_1403998e0`.
   - **Sitting / emoting:** if `controlled + 0x1cc != 0`, sends stand-up (`FUN_1403a2550`) and queues the same case `1` deferral.
   - **Out of range (`0x69`):** if `param_3 == 2` and auto-approach is enabled, starts the walk with kind **`3`** (`FUN_1405593e0`; [interaction.md](../rules/interaction.md) §3.4), which re-invokes `FUN_1403998e0` once in range, and returns 2 (`MovingToCast`). The listing check `FUN_14056a070`, asked first, ignores the caster conditions 0x60 (steering and riding) but refuses 105 itself, so only a range it does not find starts the walk.

### 2.5 Dragging Items to Action Bars, Gadget Slot & Potion Shortcut [code]+[lua]

1. **Player Action Bar Item Shortcuts (`ABar` slots `12..47`):**
   - Dragging a `DDBagItem` onto an `ActionBarButton` (`FUN_1406c9280`) is **rejected on LAS slots `0..11`** (`ActionBarNonSpellShortcutAddFailed` fires). On auxiliary bar slots **`12..47`**, `FUN_1403c2020` sends [0x016A ActionBarShortcutSet](0x016A-ActionBarShortcutSet.md) with `{slot = 12..47, shortcut_type = 1, object_id = Item2.ID, action_set_index = *(u8 *)(world + 0x6dec)}`.
   - Note that `object_id` is the **`Item2.tbl` static definition ID**, **not** an instance GUID or bag slot **[code]**.
   - Shortcut type `1` (`FUN_1405c7ad0` / `FUN_1405c8ec0` / `FUN_1405c9590`):
     - Displays the total stack count across equipped + inventory bags (`FUN_1403ae990(world + 0xa0, item2_id, 0x303)`).
     - When clicked or pressed on key-up (`param_2 == 0`), searches containers in order **`+0xa0` (equipped `0`), `+0xb8` (inventory bags `2`), `+0x118` (location `8`), `+0x130` (location `9`)** for the first stack matching `item2_id` (`FUN_1405c8ec0`) and calls `FUN_1403998e0(world, &found_loc, 0, NULL)` -> **`C2S 0x0943`**.
     - **CSI forwarding (`FUN_1405c9590`):** if a Client Spell Interaction (`world + 0x7188`) is currently active for that item's activation spell (`*(i32 *)(csi + 0x08) == spell4_id`), pressing/releasing the item shortcut forwards input directly to the active CSI (`FUN_14056a070` / `FUN_14056a030`) instead of starting a new `0x0943` cast.
     - An item without an activation spell makes no shortcut: the slot is empty. A refused use raises `SpellCastFailed` twice, in `FUN_1403998e0`'s caller and for the shortcut (Openstar once).
     - **Warplot Boss Token special case (`FUN_1405c9b90` lines 753–775):** if `shortcut + 0x144 != 0` (built on `ContentType="BTBar"` with `Item2.housingWarplotBossTokenId != 0`), clicking calls `FUN_140399d40` -> **`C2S 0x094F`** rather than `0x0943`.
2. **Gadget Slot (`GCBar 0`, keybind `CastGadgetAbility` `0x39`):**
   - `FUN_14077e0c0` wraps equipped `ItemLocation(0, 11)` (`CodeEnumEquippedItems.Gadgets`) as a type-1 item shortcut; pressing `CastGadgetAbility` (`FUN_1404da3e0`) activates `GCBar 0` -> `FUN_1403998e0` -> **`C2S 0x0943`** with `item_location = (0, 11)`.
3. **Potion / Medishot Shortcut (`GCBar 27`, keybind `UsePotion` `0xc6`):**
   - `ActionBarFrame.lua` calls `GameLib.SetShortcutPotion(idItem)` (`FUN_140705730`), which writes the chosen `Item2.tbl` ID to **`world + 0x7f70`** (`GameLib.SetShortcutMount` `FUN_1407056b0` writes `world + 0x7f6c`). **Neither setter sends a C2S packet** (saved client-side in character/addon settings) **[code]+[lua]**.
   - `GCBar 27` (`FUN_14077fce0` / `FUN_14077fd20`) dynamically mirrors `*(u32 *)(world + 0x7f70)` as a type-1 item shortcut; pressing `UsePotion` sends **`C2S 0x0943`** for the first matching stack in bags.

### 2.6 Server Replies for `0x0943` [code]+[inferred]

1. **Spell cast lifecycle:** identical to ability casts ([_COMBAT.md](_COMBAT.md)): [0x07FD CastStartSelf](0x07FD-SpellStartOwn.md) (or [0x07FC CastFailed](0x07FC-SpellCastResult.md) on rejection), [0x07F4 CastResult](0x07F4-SpellGo.md) on impact/channel tick, [0x07FE CastEnd](0x07FE-SpellFinish.md) on completion, and [0x0804 SpellCooldown](0x0804-SpellCooldown.md) when server-managed cooldowns apply.
2. **Charge / stack consumption:**
   - Multi-charge item with charges remaining (`1 <= new_charges < maxCharges`): send **[0x00CA ItemCharges](0x00CA-ItemCharges.md)** `{item_guid, charges = new_charges}` (writes `item + 0x7c` in place via `FUN_1403c0f90`). Re-sending [0x0111 ItemAdd](0x0111-ItemAdd.md) (`reason = 1 ConsumeCharge`) also overwrites `item + 0x7c`.
   - Stackable consumable (`stackCount > 1`): send [0x017F ItemStackCount](0x017F-ItemStackCount.md) `{item_guid, stack_count = new_count, reason = 1 ConsumeCharge}`.
   - Single-use or final charge/stack spent: send [0x0148 ItemRemove](0x0148-ItemRemove.md) `{item_guid, reason = 1 ConsumeCharge}`.

---

## 3. Context Spell Shortcuts & Pushed Virtual Items (`0x0176` -> `0x009D`)

### 3.1 `S2C 0x0176 ContextSpellShortcut` & All Five `owner_type` Domains [code]+[lua]

[0x0176 ContextSpellShortcut](0x0176-ContextSpellShortcut.md) (`FUN_14008dd40` -> `FUN_1403b9fb0`, world case `0x1403ef051`) manages the red-black tree at **`world + 0x1478`** (sentinel head `*(world + 0x1480)`), keyed by the 12-byte tuple `(spell4_id, owner_type, owner_id)`. Each active node holds a `0x210`-byte shortcut object of **shortcut type `9`** (`FUN_1405c7150(obj, 9)`, `FUN_1405c7960(obj, spell)`).

All five client-consumed `owner_type` values (`0..4` in the 3-bit wire field) are verified across `FUN_1403b9fb0`, `ActionBarButton` content resolution (`FUN_1406c5440` / `FUN_1406ca350`), Lua getters, and input handlers:

| `owner_type` | Domain | `owner_id` Table | `ActionBarButton` `ContentType` | Lua Getter / Binding | Post-Update Refresh in `FUN_1403b9fb0` |
|---|---|---|---|---|---|
| `0` | **Path Mission** | `PathMission.tbl` ID | `TSMBar` | `PathMission:GetSpell()` (`FUN_140680ec0`), `SetContentId(pmMission)` | Fires `PlayerPathMissionUpdate` (`FUN_14056fc80`) |
| `1` | **Quest (or Contract)** | `Quest2.tbl` ID | `TSQBar` | `Quest:GetSpell()` (`FUN_140668cc0`), `SetContentId(queQuest)` | Plays sound `0x7E` on add; fires `ContractStateChanged` if `(Quest2.flags & 0x80000) != 0`, else `QuestStateChanged(idQuest, state)` |
| `2` | **Quest Objective** | `QuestObjective.tbl` **row ID** *(not 0-based index)* | `TSQOBar` | `Quest:GetSpell(nIndex)` (`FUN_140668cc0`), `SetContentId(queQuest, nIndex)` | Plays sound `0x7E` on add; resolves parent quest & objective index (`FUN_14054ebc0`), fires `ContractObjectiveUpdated` (`flags & 0x80000`) or `QuestObjectiveUpdated(idQuest, nIndex)` |
| `3` | **Public Event Objective** | `PublicEventObjective.tbl` ID | `TSPEOBar` | `PublicEventObjective:GetSpell()` (`FUN_14068dc10`), `SetContentId(peoObjective)` | **None** in `FUN_1403b9fb0` — `PublicEventTracker.lua:894` listens directly to `AddSpellShortcut` / `RemoveSpellShortcut` |
| `4` | **Challenge** | `Challenges.tbl` ID | `TSCBar` | `SetContentId(clgChallenge)` (`ChallengeTracker.lua:476` when `ChallengeType_Ability`) | **None** in `FUN_1403b9fb0` — `ChallengeTracker.lua` binds `TSCBar` on draw |

`owner_type` values `5..7` fit in the 3-bit field and would be inserted into `world + 0x1480` if sent, but no UI control, Lua getter, or keybind mask reads them **[code]**.

#### Important `Quest:GetSpell` State Gate (`FUN_140668cc0`) [code]
- **Objective-level (`owner_type == 2`, `Quest:GetSpell(nIndex)`):** returns `nil` whenever the quest's state is `2` (`Achieved` / ready for turn-in), even if the server has not yet sent `add = 0`.
- **Quest-level (`owner_type == 1`, `Quest:GetSpell()`):** returns `nil` when quest state is `2` (`Achieved`) **unless** `(Quest2.flags & 0x2000) != 0` (which explicitly keeps quest-level spells usable during the `Achieved` state).

### 3.2 How Context Spell Shortcuts Are Cast (`0x009D CastSpell`) [code]+[lua]

1. **Clicking a tracker `ActionBarButton` (`TSMBar` / `TSQBar` / `TSQOBar` / `TSPEOBar` / `TSCBar`):**
   - Calls `FUN_1405c9b90` `case 9` -> `vtable + 0x58` (`FUN_1405c97a0`):
   - On `param_2 == 0` (click / key-up), calls **`FUN_14039b340(world, shortcut->spell4_id)`** -> **`C2S 0x009D CastSpell`**.
2. **Pressing `CastObjectiveAbility` (input action `0x30`, default `'T'`):**
   - `FUN_1404d7a10` (`0x1404d8028`) calls **`FUN_14039b930(world, 0x1e)`**, where mask `0x1e = 0b11110` selects **`owner_type` `1, 2, 3, 4`** (Quest, QuestObjective, PublicEventObjective, Challenge).
   - When multiple context shortcuts are active simultaneously, `FUN_14039b930` selects among them in three priority passes:
     1. **Targeted / non-self, non-reticle spells (`(Spell4TargetMechanics.targetType & ~4) != 0`):** tries entries matching `mask` in tree order; the first spell whose target/range/prereq check (`FUN_1403988d0`) succeeds (or returns `0x13d`) is cast via `FUN_14039b340`. (Target-unit nameplates/icons in `RewardIcons.lua` via `Unit:GetRewardInfo` `FUN_140655100` surface `TSpell` prompts on units eligible for these spells.)
     2. **Self (`targetType == 0`) or ground-reticle (`targetType == 4`) spells on tracked quests or events/challenges:** prefers entries where `owner_type` is `3` or `4`, or `owner_type` is `1` or `2` and the owning quest is **tracked** (`(active_quest + 0x6c) & 2 != 0` via `FUN_14054f480`).
     3. **Fallback:** untrackable/untracked self or ground-reticle entries matching `mask`.
3. **Pressing `PathAction` (input action `0x23`):**
   - `FUN_14056f9f0` calls **`FUN_14039b930(world, 0x01)`** (`mask = 0b00001`, `owner_type == 0` `PathMission` only) for a Soldier alone; the other paths have actions of their own ([paths.md](../rules/paths.md) §1.3).
4. **Checks & ground-reticle handling inside `FUN_14039b340` (`0x009D` sender):**
   - **Shortcut-tree membership gate:** `FUN_14039b340` scans `world + 0x1480` for `node->spell4_id == spell4_id`; if the spell is not currently registered by `0x0176`, it aborts locally with error `1` (`UnableToCreateSpell`) without sending `0x009D`.
   - **Debounce:** enforces a `200` ms per-`Spell4Base` cast debounce (`FUN_1403a1630` / `FUN_1403a1690`).
   - **Ground reticle (`targetType == 4`):** arms **ground-reticle mode `5`** (`world + 0x6cf4 = 5`, `world + 0x6cfc = spell4_id`); left-clicking the world in `FUN_1404d8db0` re-calls `FUN_14039b340` and sends `0x009D` with `target_unit_id = 0` and `position = world + 0x6d10`.
   - **Stand-up / dismount deferral & auto-approach:** queues executor action **`world + 0x6648 = 5`** (`world + 0x6650 = spell4_id`) when sitting/mounted, and uses auto-approach mode **`7`** (`FUN_140559920`) on out-of-range `0x69`.
   - **Wire payload ([0x009D CastSpell](0x009D-CastSpell.md)):** `{u32 client_cast_id, 18b spell_id, u32 target_unit_id, Vector3 position}` (`target_unit_id` and `target->position` when targeted, else `0` and `world + 0x6d10`). No `owner_type` or `owner_id` is sent on the wire; the server resolves encounter/quest credit from `spell_id` and target/location **[code]+[inferred]**.

### 3.3 Pushed Virtual Items (`VirtualItem.tbl` / `Item.GetVirtualItems`) [code]+[table]+[lua]

- **No wire packet & no cast path:** `VirtualItem.tbl` contains display metadata only (`ID`, icon, quality, itemType, name/flavor text IDs — no spell column). `InventoryBag.lua:492-519` renders `Item.GetVirtualItems()` purely as informational quest-bag tokens with no click or drag-cast handler **[code]+[table]+[lua]**.
- **How `Item.GetVirtualItems()` (`FUN_1404165e0`) is synthesized locally [code]:** gathers `(virtualItemId, count, ownerKey)` dynamically from four client subsystems:
  1. **Quest manager (`FUN_1405fcd70`, `queOwner`):**
     - For every active quest in state `1` (`Accepted`) or `2` (`Achieved`), iterates `i = 0..3` over `Quest2.virtualItemIdPushed00..03` (`quest_def + 0x188`) and `virtualItemPushedCount00..03` (`+0x198`), gated by `mask = Quest2.virtualItemPushedObjectiveFlagsEnum00..03` (`+0x1a8`):
       - When quest state is `1` (`Accepted`): shown if any bit `b` (`0..5`) of `mask` corresponds to a currently visible/active objective (`FUN_140550c00`).
       - When quest state is `2` (`Achieved`): shown only if **bit `6` (`0x40`)** of `mask` is set (`mask == 0xffffffff` sets all bits, keeping the virtual item visible until turn-in).
     - Also collects virtual items accumulated via `QuestObjective.type == 32` (`CollectVirtualItem`, `obj_def + 0x08 == 0x20`) when current objective progress count `> 0`.
  2. **Path manager (`FUN_140570660`, `pmOwner`):** active Path Mission virtual items.
  3. **Challenges manager (`FUN_14048d3d0`, `clgOwner`):** active Challenge virtual items.
  4. **Public Event manager (`FUN_1405f6560`, `peoOwner`):** active Public Event Objective virtual items.
- **Server rule:** whenever a quest gives a pushed `VirtualItem` whose tooltip tells the player to "use" it (for example Q6672 *Spirit Stone*, `VirtualItem 942`), the client will display the virtual item automatically from `Quest2.tbl`, **and** the server must send `S2C 0x0176 ContextSpellShortcut` (`add = 1`) for the authored tool `Spell4` so the player gets a clickable button **[code]+[table]+[inferred]**.

---

## 4. Floating & Temporary Action Bars (`0x016C` & `0x016B`)

### 4.1 Client Bar Array & `ActionSetLib.CodeEnumShortcutSet` [code]+[lua]

In addition to the 4 persistent 48-slot player action sets at `world + 0xac0` (populated by [0x019D ActionSet](0x019D-ActionSet.md)), the client maintains **9 temporary / auxiliary 12-slot bars**:
- **`world + 0x10e8`**: `Shortcut*[9][12]` (`9 * 12 * 8 = 0x360` bytes, `0x10e8..0x1447`).
- **`world + 0x10c0`**: `u32 is_visible[9]` (`0x10c0..0x10e3`), queried by `ActionSetLib.IsActionBarSetVisible(eBar)` (`FUN_14050c310`).
- **`world + 0x1498`**: active main-bar override index (`0` when `VehicleBar` is visible, **`9` = none** otherwise).
- **`world + 0x149c`**: active floating-bar keybind target (**`7`** or **`8`** when a floating spell bar is visible, **`9` = none** otherwise).

`FUN_140758630` registers `ActionSetLib.CodeEnumShortcutSet`:

| `bar_index` | Enum Name | Stock UI Consumer | Keybind Handler | Notes |
|---|---|---|---|---|
| `0` | `VehicleBar` | `ActionBarFrame.lua` (`SBar` `0..5` + `GCBar 8` Disembark) | `FUN_1404da740`: overrides `LimitedActionSet1..8` (`0x31..0x38`) when `world + 0x1498 == 0`! | Used by mounts/vehicles and full-bar transformations; see [_VEHICLES.md](_VEHICLES.md) for vehicle seats/control. |
| `1` | `PrimaryPetBar` | `ClassResources.lua` (Engineer bot bar) | `FUN_1404da610`: `PrimaryPetActionBar_Slot1..6` (`0xbe..0xc3`) reads `world + 0x1148` (`bar_index = 1`, slots `0..5`). | Engineer primary pet commands & abilities. |
| `2` | `PetMiniBar0` | *(Reserved pet mini-bar)* | Mouse / addon `SBar` `24..35` | — |
| `3` | `PetMiniBar1` | *(Reserved pet mini-bar)* | Mouse / addon `SBar` `36..47` | — |
| `4` | `PetMiniBar2` | `ActionBarShortcut.lua` (`idx = 4`) | Mouse click (`SBar` `48..55`) | Rendered as floating popup bar without overriding `world + 0x149c`. |
| `5` | `PetMiniBar3` | `ActionBarShortcut.lua` (`idx = 5`) | Mouse click (`SBar` `60..67`) | Rendered as floating popup bar without overriding `world + 0x149c`. |
| `6` | `PetMiniBar4` | `ActionBarShortcut.lua` (`idx = 6`) | Mouse click (`SBar` `72..79`) | Rendered as floating popup bar without overriding `world + 0x149c`. |
| **`7`** | **`FloatingSpellBar`** | `ActionBarShortcut.lua` (`idx = 7`, `SBar` `84..91`) | `FUN_1404da4e0`: `FloatingActionBar_Slot1..7` (`0x86..0x8b, 0xda`) when `world + 0x149c == 7` | Primary quest / encounter / buff temporary floating action bar. |
| **`8`** | **`FloatingDynamicSpellBar`** | `ActionBarShortcut.lua` (`idx = 8`, `SBar` `96..103`) | `FUN_1404da4e0`: `FloatingActionBar_Slot1..7` (`0x86..0x8b, 0xda`) when `world + 0x149c == 8` | Secondary / dynamic quest or encounter floating action bar. |
| `9` | `Count` | *(Sentinel)* | — | Stored in `world + 0x1498` and `world + 0x149c` when no override/floating bar is active; also passed to `FUN_1403c1bf0` by `0x019D` (`ABar`). |

### 4.2 Proof That Only `0x016C` and `0x016B` Populate Floating Bars (`SpellEffectType 23`) [code]+[table]

1. **Exhaustive cross-reference & instruction scan (`Xr` on `FUN_1401eae20` + `InsGrep` on `0x10e8`, `0x10c0`, `0x1498`, `0x149c`):**
   - `FUN_1401eae20` (`ActionBarShortcutSet.tbl` row lookup) has **exactly one caller in the entire client binary**: `FUN_1403b9920` (`S2C 0x016C` handler).
   - Aside from world constructor/cleanup (`FUN_1403a3dc0`, `FUN_1403a4b50`, `FUN_1403ba240`), **only `FUN_1403b9920` (`S2C 0x016C`) and `FUN_1403b9c60` (`S2C 0x016B`) write to `world + 0x10e8`, `world + 0x10c0`, `world + 0x1498`, or `world + 0x149c`**.
   - Every emitter of the `"ShowActionBarShortcut"` Apollo event was also traced: `FUN_1403b9920` (`0x016C`), `FUN_1403b9c60` (`0x016B`), `FUN_1403c2230` (re-emits current `world + 0x10c0` state on UI reload), and `FUN_14053a990` (tutorial preview).
2. **Consequence for `SpellEffectType 23` (`ActionBarSet`, `405` rows in `Spell4Effects.tbl`) [code]+[table]+[inferred]:**
   - `Spell4Effects.tbl` has `405` rows with `effectType == 23` (`ActionBarSet`, enum table `0x140c34140`), where `dataBits00` names an `ActionBarShortcutSet.tbl` ID (`541` rows in `ActionBarShortcutSet.tbl`; `dataBits02` is `0` on `352` rows and `1` on `53` rows).
   - **Applying a buff with `SpellEffectType == 23` via `0x07F4` / `0x0262` does NOT populate a bar on the client by itself.** The server **must** send [0x016C ActionBarShortcutBar](0x016C-ActionBarShortcutBar.md) `{bar_index, shortcut_set_id = dataBits00, unit_id}` when the aura/state applies, and send `{bar_index, shortcut_set_id = 0, unit_id = 0}` when the aura expires or is cancelled (e.g. via `GCBar 8 Disembark` -> `0x01AF`) **[code]+[inferred]**.
   - Whether `SpellEffectType 23` `dataBits02` (`0` vs `1`) selects `bar_index = 7` (`FloatingSpellBar`) vs `0` (`VehicleBar`) or `8` (`FloatingDynamicSpellBar`) on the server is server-side logic (**[unproven]** without capture; see §5). Note that `ActionBarShortcutSet.tbl` rows whose slots use `shortcutType == 6` (`1,039` non-empty slots across the table, e.g. Set `12` *Bomb Deployment Bar*, Set `16` *Debug Teleport*, Set `688` *Augmented Blade*) are player floating-bar spells, whereas rows using `shortcutType == 7` (`127` slots, e.g. Set `1` *Tank Siege Mode*) are vehicle-caster spells **[table]+[code]**.

### 4.3 Static (`0x016C`) vs Dynamic (`0x016B`) Bar Messages & Client Quirks [code]+[table]

#### `S2C 0x016C ActionBarShortcutBar` (`FUN_14008dbc0` -> `FUN_1403b9920`)
- **Wire fields (`50` bits):** `4b bar_index`, `14b shortcut_set_id`, `u32 unit_id`.
- **`ActionBarShortcutSet.tbl` layout (`0x64` bytes per row):** `+0x00 ID`, `+0x04..+0x30 shortcutType00..11` (`u32[12]`), `+0x34..+0x60 objectId00..11` (`u32[12]`).
- When `shortcut_set_id == 0`: sets `world + 0x10c0[bar_index] = 0`, cancels any active ground-reticle mode whose spell matches a cleared slot (`FUN_1403a1600` / `FUN_1403a1510`), destroys all 12 slot objects, updates `world + 0x1498` / `world + 0x149c` to `9` if `bar_index` was `0` / `7..8`, and fires `ShowActionBarShortcut(bar_index, false, 0)`.
- When `shortcut_set_id != 0`: looks up the row via `FUN_1401eae20` (missing row logs an error and returns `0x80004005` without firing `ShowActionBarShortcut`!). For `slot = 0..11`, `shortcutType == 0` clears that slot, while `shortcutType != 0` constructs `FUN_1403c1bf0(world, bar_index, shortcutType[slot], objectId[slot], &ItemLocation(4, slot), unit_id)` and increments `non_empty_count`. Updates `world + 0x1498` (`0` if `bar_index == 0`) or `world + 0x149c` (`bar_index` if `bar_index in {7, 8}`) and fires `ShowActionBarShortcut(bar_index, true, non_empty_count)`.

#### `S2C 0x016B ActionBarShortcutDynamic` (`FUN_14008dc30` -> `FUN_1403b9c60`)
- **Wire fields (`40 + 64 * count` bits):** `4b bar_index`, `u32 unit_id`, `4b count`, `u32[count] object_ids` (raw byte block), `u32[count] shortcut_types` (raw byte block).
- Populates slots `0 .. count - 1` via `FUN_1403c1bf0` and clears slots `count .. 11`.
- **Critical client invariants & bugs in `FUN_1403b9920` / `FUN_1403b9c60` [code]:**
  1. **No `bar_index` bounds check:** `bar_index` is 4 bits (`0..15`), but `world + 0x10c0` and `world + 0x10e8` have **only 9 entries (`0..8`)**. Sending `bar_index >= 9` writes out-of-bounds into adjacent `world` fields! Servers **must** clamp/validate `bar_index <= 8`.
  2. **No `count` bounds check in `0x016B`:** `count` is 4 bits (`0..15`), and while the loop stops at `12` when `count <= 12`, `count > 12` executes `uVar11 < count` past slot `11` (`do ... while (uVar11 + 1 < 0xc)` exits after 12 iterations, so `count > 12` wastes wire bytes and reports `non_empty_count = 12`). Servers **must** send `count <= 12` (`<= 8` for `ActionBarShortcut.lua`).
  3. **Nonzero `object_ids[i]` requirement in `0x016B`:** when `count > 0`, `FUN_1403b9c60` (`0x1403b9d68..0x1403b9d7b`) scans `object_ids[0 .. count-1]` and **aborts with `0x80004005` if ANY `object_ids[i] == 0`**! That means:
     - Dynamic bars cannot leave empty interior gaps (`object_id = 0`).
     - Dynamic bars cannot carry `GCBar 0` (`Gadget`) or `PetCommand 0` (`Attack`, `object_id = 0`) because `object_id == 0` trips the zero check! Static `ActionBarShortcutSet.tbl` (`0x016C`) has no such check and **can** carry `object_id = 0` (`shortcutType = 11/12, objectId = 0` is used in `ActionBarShortcutSet.tbl` for Pet Attack).
  4. **Held-ability release (`FUN_1403bda00`):** whenever `bar_index` is `0`, `7`, or `8`, both `0x016C` and `0x016B` call `FUN_1403bda00(world)` first, sending `0x04DB` release (`pressed = false`) for any currently held LAS abilities in `world + 0x6368`.
  5. **Simultaneous bar `7` and bar `8`:** `world + 0x149c` holds a single `int`, overwritten by whichever of bar `7` or `8` arrived most recently (and set to `9` if *either* bar `7` or `8` is cleared, even if the other is still visible!). Avoid showing bars `7` and `8` simultaneously if keybinds should remain active when one closes.

### 4.4 Stock UI (`ActionBarShortcut.lua`) & Floating Bar Keybinds [lua]+[code]

- **`ActionBarShortcut.lua`:** creates container windows for **`idx = 4..8`** (`PetMiniBar2..4`, `FloatingSpellBar`, `FloatingDynamicSpellBar`). Each bar contains **8** `ActionBarButton` controls (`nButton = 0..7`) with `ContentType="SBar"` and `ContentId = idx * 12 + nButton` (`84..91` for bar `7`, `96..103` for bar `8`). Slots `8..11` exist in `world + 0x10e8` (`0..11`) but are not shown by stock `ActionBarShortcut.lua` (`539` of `541` rows in `ActionBarShortcutSet.tbl` use `<= 8` slots) **[lua]+[table]**.
- **Floating Bar Keybinds (`FUN_1404da4e0`):** input actions `FloatingActionBar_Slot1..6` (`0x86..0x8b`) and `FloatingActionBar_Slot7` (`0xda`, added later in the enum table) map to indices **`0..6`** of `world + 0x10e8[*(world + 0x149c)]` when `*(world + 0x149c) != 9`. Note that **slot `7` (the 8th button)** has no keybind action in `FUN_1404da4e0` and is mouse-click only in stock UI **[code]**.

### 4.5 Complete Shortcut Class Table (`FUN_1403c1bf0` & `FUN_1405c9b90`) [code]+[table]

`FUN_1403c1bf0(world, bar_index, shortcut_type, object_id, &location, unit_id)` is shared by `S2C 0x019D` (`bar_index = 9`), `C2S 0x016A` (`bar_index = 9`), `S2C 0x016C` (`bar_index = 0..8`), and `S2C 0x016B` (`bar_index = 0..8`). Every 4-bit `shortcut_type` (`0..15`) is accounted for in `WildStar64.exe`:

| `shortcut_type` | Meaning | `object_id` | Builder Function | C2S Sent on Activate (`FUN_1405c9b90`) | Count in `ActionBarShortcutSet.tbl` |
|---|---|---|---|---|---|
| `0` | Empty slot | `0` | Returns `NULL` | None | *(empty slots)* |
| `1` | **Item** | `Item2.tbl` ID | `FUN_1405c7ad0` | **`0x0943 ItemUseRequest`** (`FUN_1405c9590` -> `FUN_1403998e0`; `0x094F` on `BTBar`) | `0` *(used on player `ABar` `12..47` via `0x016A`/`0x019D`)* |
| `2` | **Macro** | Client macro ID | `FUN_1405c7a20` | Runs macro locally (`FUN_1407784c0`) | `0` *(used on player `ABar` `12..47`)* |
| `3` | **Built-in `GCBar`** | `0..35` (`DAT_140c89d80`) | Clones `GCBar[object_id]` (`vtable + 0x18`) | Depends on `GCBar` entry: **`8` (`Disembark`) -> `0x01AF VehicleDisembarkRequest`**; `0` (`Gadget`) -> `0x0943`; `18,19,21,28,29` (`Recall`) -> `0x04DB`/`0x009A`; `30..35` -> Housing UI | **`57` slots** (all `57` are `object_id = 8` `Disembark`!) |
| `4` | **LAS Ability** | `Spell4Base.tbl` ID (must be in `world + 0xa90`) | `FUN_1405c7900` (tier from `world + 0xa90`, fallback `FUN_1405c79c0`) | **`0x04DB AbilityButton`** / **`0x009A CastAbilitySlot`** / **`0x009B`** (`FUN_1405c9900`) | `0` *(primary type in `0x019D` LAS slots `0..11`)* |
| `5` | *(Unused / invalid)* | — | Returns `NULL` | — | `0` |
| **`6`** | **Floating / Player Bar Spell** | `Spell4.tbl` ID | `FUN_1405c7b80` (stores `bar_index` at `+0x1f8`, `slot` at `+0x1fc`) | **`0x0096 CastIndexedAction`** (`bar_group = bar_index`, `slot_index = slot % 12`, caster = local player) | **`1,039` slots** |
| **`7`** | **Vehicle Bar Spell** | `Spell4.tbl` ID | `FUN_1405c8040` (stores `bar_index * 12 + slot` at `+0x1fc`) | **`0x0096 CastIndexedAction`** (`bar_group = raw_slot / 12`, `slot_index = raw_slot % 12`, caster = kind-`3`/`9` vehicle else player) | **`127` slots** |
| `8` | *(Unused / invalid)* | — | Returns `NULL` | — | `0` |
| `9` | *(Reserved for `0x0176`)* | `Spell4.tbl` ID | Rejected (`NULL`) in `FUN_1403c1bf0`; built only by `FUN_1403b9fb0` | **`0x009D CastSpell`** (`FUN_1405c97a0`) | `0` |
| **`10`** | **Unit / Pet Bar Spell** | `Spell4.tbl` ID | `FUN_1405c7d00` (stores `bar_index`, `slot`, `unit_id` at `+0x1f8..+0x200`) | **`0x0096 CastIndexedAction`** (`bar_group = bar_index`, `slot_index = slot % 12`, caster = `unit(unit_id)`) | `0` *(used dynamically via `0x016B` for Engineer bots/pets)* |
| **`11`** | **Unit Pet Command** | `0` = Attack (`Icon_PowerSlash`), `1` = Stop (`Icon_SkillMisc_UI_misc_dshbck`), `2` = Recharge (`Icon_SkillMisc_UI_ss_recharge`) | `FUN_1405c7de0` | **`0x068A ActionBarUnitPetCommand`** `{u32 bar_index, u32 slot_index}` (requires `unit(unit_id) != NULL`) | `0` |
| **`12`** | **Pet Command** | `0` = Attack, `1` = Stop, `2` = Recharge | `FUN_1405c7f20` | **`0x0073 ActionBarPetCommand`** `{u32 bar_index, u32 slot_index}` (no unit check) | `3` slots (Set `29`: `0, 1, 2`) |
| `13` | **Tier-1 Base Ability** | `Spell4Base.tbl` ID (no `world + 0xa90` requirement; resolves tier `1` via `FUN_1407a1440`) | `FUN_1405c79c0` | **`0x04DB`** / **`0x009A`** (`FUN_1405c9900`) | `0` *(non-combat / gadget / path ability slots in `0x019D`)* |
| `14..15` | *(Unused / invalid)* | — | Returns `NULL` | — | `0` |

#### `0x0096` Activation & Ground-Reticle Modes (`2`, `3`, `4`) [code]
- Shortcut types `6`, `7`, and `10` fire **on mouse click or key-up (`param_2 == 0`)**, never sending a press/release pair like `0x04DB`. Before calling `FUN_14039ac90`, types `6` and `10` copy the controlled unit's current target (`*(u32 *)(*(world + 0x6490) + 0x108)`) onto the player unit (`player + 0x108`).
- When a bar spell has `Spell4TargetMechanics.targetType == 4` (ground-reticle AoE, e.g. Set `12` *Bomb Deployment Bar*):
  - `FUN_14039ac90` arms **ground-reticle mode `2`** (when `caster == local_player`), **`3`** (when the caster is one of the player's pets in `world + 0x6fa8`, storing `caster_unit_id` at `world + 0x6cf0`), **`4`** (when it is the kind-`3` vehicle the player rides) or **`6`** (any other; a click then casts nothing), saving the slot at `world + 0x6cfc`, the bar group at `world + 0x6d00` and the spell at `world + 0x6ce8`.
  - World left-click in `FUN_1404d8db0` writes the ground hit position to `world + 0x6d10..+0x6d18` and re-invokes `FUN_14039ac90`, sending **`C2S 0x0096 CastIndexedAction`** with `position = ground_hit_xyz`.
- Notice the **wire field order difference** between spell slots and pet command slots on the same bar **[code]**:
  - `0x0096 CastIndexedAction`: `4b slot_index` **first**, `4b bar_group` **second**.
  - `0x068A` / `0x0073` Pet Commands: `u32 bar_index` **first**, `u32 slot_index` **second**.

---

## 5. Open / Unproven Details Requiring Server Data or Packet Capture

1. **`SpellEffectType 23` (`ActionBarSet`) server bar-index convention (`[unproven]`):** the client has no handler for `SpellEffectType == 23` (`405` rows in `Spell4Effects.tbl`), proving the server sends `0x016C`. On `Spell4Effects.tbl`, `dataBits00` is the `ActionBarShortcutSet.tbl` ID and `dataBits02` is `0` (`352` rows) or `1` (`53` rows). Whether retail mapped `dataBits02` or the shortcut set's `shortcutType` (`6` vs `7`) to `bar_index = 7` (`FloatingSpellBar`), `8` (`FloatingDynamicSpellBar`), or `0` (`VehicleBar`) requires a retail capture; sending `bar_index = 7` for player temporary bars (`shortcutType == 6`) and `bar_index = 0` for vehicle-override bars (`shortcutType == 7` or full-LAS overrides) matches all client UI and keybind expectations.
2. **Authored pairing for `0x0176` quest spells (`[unproven]`):** `Quest2.tbl` and `QuestObjective.tbl` have no `spell4IdShortcut` column, so which `Spell4` IDs are pushed via `0x0176` (and whether a specific quest used `owner_type = 1` Quest vs `owner_type = 2` QuestObjective) is server-authored encounter data. Objective scope (`owner_type = 2`) cleanly scopes button lifetime to the active objective in `QuestTracker.lua`.
3. **Retail choice between `0x00CA` and `0x0111` when decrementing item charges (`[unproven]`):** the client implements both dedicated `S2C 0x00CA ItemCharges` (`{u64 item_guid, u32 charges}` -> `item + 0x7c`, silent in-place update) and `S2C 0x0111 ItemAdd` (`reason = 1 ConsumeCharge`). Either updates `Item:GetCharges()` cleanly; a capture of a multi-charge item (`maxCharges > 1`) would show which retail emitted.
