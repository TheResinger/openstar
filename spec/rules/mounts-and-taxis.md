---
title: Mounts, Mount Bar, Riding Progression & Client-Side Taxis (Level 1–20)
status: derived
date: 2026-11-19
client_functions:
  - FUN_14039a040
  - FUN_14039de90
  - FUN_14039def0
  - FUN_14039e0a0
  - FUN_14039e210
  - FUN_14039e400
  - FUN_14039e4d0
  - FUN_1403a25c0
  - FUN_1403a6590
  - FUN_1403a8810
  - FUN_1403a8920
  - FUN_1403a8d60
  - FUN_1403a9940
  - FUN_1403a9cd0
  - FUN_1403afb10
  - FUN_1403bb170
  - FUN_1403bd3d0
  - FUN_1403bd6d0
  - FUN_1403c1780
  - FUN_1403c2020
  - FUN_1403c9500
  - FUN_1403c95e0
  - FUN_1403d8c10
  - FUN_14042efb0
  - FUN_140458db0
  - FUN_140466d20
  - FUN_140466ec0
  - FUN_1404674c0
  - FUN_140479560
  - FUN_1404acfa0
  - FUN_1404ad250
  - FUN_1404ad310
  - FUN_1404ad660
  - FUN_1404ad9b0
  - FUN_1404ae270
  - FUN_1404ac000
  - FUN_1404acac0
  - FUN_1404acb30
  - FUN_140706ce0
  - FUN_140706f90
  - FUN_140707020
  - FUN_1404ada70
  - FUN_1404adb70
  - FUN_1404adf20
  - FUN_1404adfe0
  - FUN_1404ae170
  - FUN_1404af1e0
  - FUN_1404af440
  - FUN_1404af6b0
  - FUN_1404ce430
  - FUN_1404e1d10
  - FUN_1404eeec0
  - FUN_14055e180
  - FUN_1405b45e0
  - FUN_1405b4780
  - FUN_1405c9900
  - FUN_1405c9b90
  - FUN_14065d8f0
  - FUN_14065e6c0
  - FUN_14065e720
  - FUN_14065e760
  - FUN_140661900
  - FUN_140661980
  - FUN_140661a30
  - FUN_140661ae0
  - FUN_140661b90
  - FUN_1406b69b0
  - FUN_1406b7040
  - FUN_1406b7140
  - FUN_1406b7550
  - FUN_1406c9280
  - FUN_1406f3de0
  - FUN_140703ce0
  - FUN_1407056b0
  - FUN_140706140
  - FUN_140766e20
  - FUN_14077fc00
  - FUN_14077fc70
  - FUN_1407814e0
  - FUN_140781780
  - FUN_1407819a0
  - FUN_1407a5920
  - FUN_1407a5a70
  - FUN_1407a6e40
tables:
  - Creature2.tbl
  - Creature2DisplayGroupEntry.tbl
  - Creature2DisplayInfo.tbl
  - GameFormula.tbl
  - InputAction.tbl
  - Item2.tbl
  - Item2Type.tbl
  - ItemDisplay.tbl
  - ItemSpecial.tbl
  - PetFlair.tbl
  - Prerequisite.tbl
  - PrerequisiteType.tbl
  - Spline2.tbl
  - Spline2Node.tbl
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4CastResult.tbl
  - Spell4Conditions.tbl
  - Spell4Effects.tbl
  - Spell4GroupList.tbl
  - Spell4Tag.tbl
  - TaxiNode.tbl
  - TaxiRoute.tbl
  - UnitProperty2.tbl
  - UnitVehicle.tbl
  - WorldLocation2.tbl
  - WorldZone.tbl
opcodes:
  - 0x009A
  - 0x00AD
  - 0x00FF
  - 0x0111
  - 0x0129
  - 0x012E
  - 0x012F
  - 0x0141
  - 0x016A
  - 0x017B
  - 0x0186
  - 0x0187
  - 0x0188
  - 0x019B
  - 0x01A0
  - 0x01AF
  - 0x0237
  - 0x0247
  - 0x025E
  - 0x0262
  - 0x0355
  - 0x04DB
  - 0x0635
  - 0x0636
  - 0x0637
  - 0x0638
  - 0x0639
  - 0x063A
  - 0x063B
  - 0x068B
  - 0x068D
  - 0x07EA
  - 0x07ED
  - 0x07FC
  - 0x07FD
  - 0x07FE
  - 0x0804
  - 0x083A
  - 0x086F
  - 0x089B
  - 0x08C7
  - 0x0908
  - 0x0933
  - 0x0937
  - 0x093A
  - 0x0943
---

# Mounts, Mount Bar, Riding Progression & Client-Side Taxis (Level 1–20)

This specification audits our existing vehicle, mount, and taxi documentation — [vehicles.md](vehicles.md), [../protocol/_MOUNTS.md](../protocol/_MOUNTS.md), and [../protocol/_TAXI.md](../protocol/_TAXI.md) — against `WildStar64.exe` (Build 16042), client `.tbl` data, and stock Carbine UI addons (`Collectables.lua`, `MountCustomization.lua`, `ActionBarFrame.lua`, `SprintMeter.lua`, `TargetFrame.lua`, `FloatText.lua`, `CombatLog.lua`, `TaxiMap.lua`), filling every remaining client-side gap for Phase 1 (Levels 1–20).

---

## 1. Audit Summary: Existing Coverage vs. Gaps & Corrections

### 1.1 Already Specified (Not Repeated in Full Here)

- **`kind == 3` vs. `kind == 7` vs. `kind == 9` unit architecture, seat bones, `ModelSequenceBySeatPosture.tbl` (`0`/`1` swap), `VehicleBar`, and World `3460` Novice Tutorial hoverboards:** see [vehicles.md](vehicles.md) and [../protocol/_VEHICLES.md](../protocol/_VEHICLES.md).
- **Transmat Terminal binding (`0x0098` -> `GF 472` `Spell4 8566` -> `0x016D`) and `RecallFrame` (`GCBar 18/19/21/28/29` -> `SpellEffectType 65`):** see [../protocol/_TAXI.md](../protocol/_TAXI.md) §§6–7.
- **Individual wire codecs:** [0x0129](../protocol/0x0129-MountUnlocked.md), [0x012E](../protocol/0x012E-PetCustomizationSnapshot.md), [0x012F](../protocol/0x012F-PetCustomizationUpdate.md), [0x068B](../protocol/0x068B-PetCustomizationFailed.md), [0x068D](../protocol/0x068D-PetFlairUnlocked.md), [0x07ED](../protocol/0x07ED-PetSetFlairInSlot.md), [0x00FF](../protocol/0x00FF-TaxiTravel.md), [0x0141](../protocol/0x0141-RapidTransportRequest.md), [0x0186](../protocol/0x0186-TaxiNodeUnlocked.md), [0x0187](../protocol/0x0187-TaxiNodesCleared.md), [0x0188](../protocol/0x0188-TaxiNodeList.md), [0x083A](../protocol/0x083A-TaxiRideEffect.md), [0x086F](../protocol/0x086F-VehiclePassengerAdd.md), [0x089B](../protocol/0x089B-UnitMountLink.md), [0x08C7](../protocol/0x08C7-VehiclePassengerRemove.md), and [0x01AF](../protocol/0x01AF-VehicleDisembarkRequest.md).

### 1.2 Corrections Applied During This Audit

1. **`protocol/_TAXI.md` aligned with `WildStar64.exe` (`[code][table]`):**
   - Corrected `TaxiNode.tbl` column offsets (`+0x04 localizedTextId`, `+0x08 taxiNodeTypeEnum`, `+0x0C flags`, `+0x10 flightPathTypeEnum`, `+0x14 taxiNodeFactionEnum`, `+0x18 worldLocation2Id`, `+0x1C contentTier`, `+0x20 autoUnlockLevel`, `+0x24 recommendedMinLevel`, `+0x28 recommendedMaxLevel`).
   - Added condition #3 of `FUN_1404ad9b0`: regular taxi kiosks (`taxiNodeTypeEnum` in `{0, 1}`) with `autoUnlockLevel != 0` **auto-unlock** for flight-path travel once `player->level (+0x38) >= autoUnlockLevel` (`FUN_1404af6b0(..., 1)`).
   - Corrected multi-hop pathfinding (`FUN_1404ad310` -> `FUN_1404ad660`): takes any direct 1-leg edge immediately, else runs a DFS branch-and-bound search **minimizing copper cost (`FUN_1404ae170`)** through **unlocked (`FUN_1404ad9b0`) and faction-valid (`FUN_1404adb70`)** intermediate nodes.
2. **`GCBar 26` (`Mount`) vs. `GCBar 6` (`ToggleWalk`) (`[code]`):**
   - Corrected `0x01AF-VehicleDisembarkRequest.md`, `protocol/_VEHICLES.md`, and `rules/vehicles.md`: `FUN_14077ef10` is `GCBar 6` (`ToggleWalk`; `FUN_1405b3270` stores its vtable `0x140b6d390` in `DAT_140c89db0`, slot 6, and `GameLib.CodeEnumGameCommandType.ToggleWalk` is 6; slot 7 is never built), whereas `GCBar 26` (`MountFlyout` / `InputAction 0xC5` `Mount`) is `FUN_14077fc00` / `FUN_14077fc70`.
3. **`PetCustomizationLib` Enums & `0x07ED` Slot Indexing (`[code][table][lua]`):**
   - Resolved the previously unproven 2-bit `pet_type` (`0 = Scanbot`, `1 = GroundMount`, `2 = HoverBoard` in `FUN_1406f3de0`) and documented that `PetCustomization:SetFlairInSlot(pcFlair, eSlotId)` (`FUN_1406b7040`) already passes a **0-based** `eSlotId` (`0..3`).
4. **`UnitVehicle.flags & 0x00400` (`bit 10`) Promoted from `[unproven]` to `[code]`:**
   - Proven in `FUN_1403a6590` -> `FUN_1403c95e0` -> `FUN_1403c9500`: gates automatic `0x01AF` dismount when crossing into a subzone whose `WorldZone.flags` forbids that vehicle archetype (`0x10` for ground mounts & hoverboards).

---

## 2. Mount Catalog, Collectibles UI & Level 1–20 Progression `[code][table][lua]`

### 2.1 How the Client Builds the Mount Catalog (`CSpellManager + 0x7f0` & `FUN_140766e20`) `[code][table]`

There is **no `Mount.tbl`** in the client archives. Instead:

1. **Startup collection (`FUN_14055e180`, `[code][table]`):** `CSpellManager` (`DAT_140c65b70`) scans `Spell4.tbl` at startup; every valid `Spell4` row carrying **`Spell4Tag == 5` (`Mount`)** in `spell4TagId00..04` (`225` spells in Build 16042) appends its `Spell4Base` record to **`DAT_140c65b70 + 0x7f0`** (`count` at `+0x7f8`) and indexes its tier-1 `Spell4.ID` in `DAT_140c65b70 + 0x618`. *(Nine test/quest/event `SpellEffectType == 36` rows omit `Spell4Tag 5` — e.g. `Glider` `47245`, `Q5535` `30768`, `BOGO Board` `77256`, `Winterfest Hoverboard` `82822` — and are therefore excluded from the Collectibles UI.)*
2. **`CollectiblesLib.GetMountList()` (`FUN_140766e20`, `[code][table][lua]`):** iterates `DAT_140c65b70 + 0x7f0` and builds a Lua array read by `Collectables.lua` and `ActionBarFrame.lua`:

| Lua Key | Source (`FUN_140766e20`) | Exact Rule (`[code][table]`) |
|---|---|---|
| `nId` | `Spell4Base.ID` | Base spell ID (`*(u32 *)spell4Base`). |
| `nSpellId` | Tier-1 `Spell4.ID` | Looked up via `DAT_140c65b70 + 0x618` (`tierIndex == 1`). |
| `bIsKnown` | `world + 0xAA8` (`AbilityBook`) | Looks up `Spell4Base.ID` in `world + 0xAA8` (`0x01A0` / `0x017B`) and tests **`*(u8 *)(record + 8) != 0`** (spec `0`'s tier byte!). **Critical server rule:** unlike unslotted class combat spells (`tier = 0`), unlocked mount entries in `0x01A0` / `0x017B` **must** carry **`tier = 1`** in spec `0` (send `spec_index = 4` all-specs in `0x017B`), or `bIsKnown` stays `false`! |
| *(Hidden filter)* | `Spell4.spell4TagId00..04 == 11` | If `bIsKnown == false` and the tier-1 `Spell4` has **`Spell4Tag == 11`** (`176` store/promo/drop mounts), `FUN_140766e20` skips the entry completely even when `"Show Unknown"` is checked in `Collectables.lua` (`49` non-tag-`11` mounts remain visible while unknown). |
| `bIsRentalMount` | `Spell4.spell4TagId00..04 == 9` | `true` on the `3` Provisionary/rental mounts (`Spell4` `77358`, `77504`, `80222`). `Collectables.lua:121` sorts rental mounts above permanent mounts and prefixes `"(Rented)"`. |
| `bCanUseOnSecondaryBars` | `(desc+0x108 & 0x40000000) == 0` | `true` when bit 0 of the tier-1 `Spell4.uiFlags` (row `+0x164`) is clear: `FUN_140568540` copies it to descriptor bit `30`. (Earlier read as `Spell4Base.targetingFlags`; corrected from `FUN_140568540`.) |
| `nPreviewCreatureId` | `Spell4Effects` (`effectType == 36`) | `dataBits03` if nonzero, else `dataBits00` (`Creature2.ID`; hoverboards use `dataBits03 = 62426` mannequin rig while `dataBits00 = 58978` / `34552` is the world vehicle). |
| `nPreviewHoverboardItemDisplay` | `Spell4Effects` (`effectType == 36`) | `dataBits04` (`ItemDisplay.tbl` ID of the hoverboard deck model; `0` on ground mounts). |
| `bIsHoverboard` | `Creature2[dataBits00].unitVehicleId -> UnitVehicle` | `true` iff `UnitVehicle.vehicleTypeEnum == 4` (`71` spells in Build 16042). |
| `bCanCustomize` | `FUN_1404ce430` | `true` iff `UnitVehicle != NULL` and **`(UnitVehicle.flags & 0x4000) == 0`** (`false` on `UV 536` `Hoverboard (Flux)` and `UV 568` `Provisionary` rental mounts; `true` on `UV 1, 167, 411, ...`). |
| `custPetCustomization` | `world + 0x7E88` (`FUN_1403a8810`) | `PetCustomization` userdata keyed by `(pet_type = bIsHoverboard ? 2 : 1, pet_id = nSpellId)`. |
| `splObject` | `Spell` userdata | Wraps the tier-1 `Spell4` record (`splObject:GetId() == nSpellId`). |

### 2.2 Mandatory Two-Container Server Rule & Item Unlock Flow (`0x0943`) `[code][table][lua]`

To make a mount appear in `Collectables`, populate `MountFlyout`, drag onto secondary action bars, and cast when clicked, the server **must** maintain the mount in **two** client containers simultaneously (`[code]`):

1. **`world + 0xAA8` (`AbilityBook`):** send `Spell4Base.ID` at **`tier = 1`** in [0x01A0 AbilityBook](../protocol/0x01A0-AbilityBook.md) on world entry, and [0x017B AbilityUpdate](../protocol/0x017B-AbilityUpdate.md) (`{spell4_base_id, tier = 1, spec_index = 4}`) when learned live. `0x017B` fires `"AbilityBookChange"`, which `ActionBarFrame.lua` (`line 48`) listens to in order to reveal `MountFlyout` (`ActionBarFrame.lua` does **not** subscribe to `"MountUnlocked"`!).
2. **`world + 0xA90` (`location = 4` Ability Item Container):** include an `ItemRecord` with `location = 4` (`slot = unique_ability_slot`, `spell4_base_id` at `+0x40`, item type `4`) in [0x025E CharacterInitialize](../protocol/0x025E-CharacterInitialize.md) on world entry, and send [0x0111 InventoryUpdate](../protocol/0x0111-ItemAdd.md) (`location = 4`) when learned live. Both `GCBar 26` (`FUN_1405c9900`) and `DDNonCombat` drag-to-bar (`FUN_1403c1780 -> FUN_1403c2020`) look up `entry + 0x40 == Spell4Base.ID` in `world + 0xA90` and abort silently if missing!
3. **Unlock Toast ([0x0129 MountUnlocked](../protocol/0x0129-MountUnlocked.md)):** when newly learned in world, also send `0x0129 {spell_id = tier1_spell4_id}` (`18` bits) to fire Lua `"MountUnlocked"(spellId)`.

**Consumable Mount Unlock Items (`ItemSpecial.spell4IdOnActivate`, `[code][table]`):**
- `Item:GetActivateSpell` / tooltip classification (`FUN_1404e1d10`) sets `bIsMountUnlock = true` when `ItemSpecial.spell4IdOnActivate` has **`SpellEffectType == 125` (`UnlockMount`, `221` spells)**, where **`dataBits00` = tier-1 `Spell4.ID`** (`220` of `221` rows; `Spell4Base.ID = Spell4[dataBits00].spell4BaseIdBaseSpell`), or **`SpellEffectType == 123` (`UnlockPetFlair`)** with `PetFlair[dataBits00].type` in `2..7`.
- Permanent mount unlock items (`237` rows in `Item2.tbl`, all **`requiredLevel = 0`**) guard against duplicate consumption via `ItemSpecial.prerequisiteIdGeneric00` (`PrerequisiteType 214`, `comparison = 2` NotEqual, `objectId = Spell4Base.ID` — `"You have already unlocked this mount"` / `"You have already unlocked this hoverboard"`).
- When the player uses a mount item via [0x0943 ItemUse](../protocol/0x0943-ItemUseRequest.md): validate prerequisites, consume 1 charge/item, persist the mount unlock, send `0x0111` (removing the bag item + adding the `location = 4` ability entry), send `0x017B {spell4_base_id, tier = 1, spec_index = 4}`, and send `0x0129 {tier1_spell4_id}`.

### 2.3 Level 1–20 Mounts, Rental Vendors & Riding Licenses in Build 16042 `[table][code]`

In Build 16042 (F2P Reloaded), **all `237` mount items have `requiredLevel = 0`** (`CPlayerUnit`'s default `UnitProperty2[191]` `MountSpeedMultiplier` is `1.0`), so account/promotional mounts work at **Level 1**, starter-zone rental mounts bridge **Levels 6–14**, and capital-city permanent mounts + Riding Licenses are sold in **Thayd / Illium**:

| Tier / Source | `Item2.ID` (`Price`) | Activate `Spell4` | Mount `Spell4` / `Spell4Base` | `Creature2` / `UnitVehicle` (`vt`, `flags`) | Base `runLand` / `prop 191` | Notes & Vendor `Creature2` (`[table]`) |
|---|---|---|---|---|---|---|
| **Exile 2h Rental (L6–14)** `Equivar (Provisionary) License` | `49979` (`500c` = `5s`, `curr=1`) | `77503` (`dur = 7,200,000 ms`, `SGL 576`) | `77504` / `53434` (`tags 5,6,9`, `Prereq 36098`) | `C2=68393` / `UV 568` (`vt=0`, `0x64440` no-cust) | `12.8 m/s` / `1.00x` | Algoroc `68589..68591`, Celestion `68601..68603, 69764`. `Prereq 36102` blocks re-use while `SGL 576` active; remove mount when 2h aura expires. |
| **Dominion 2h Rental (L6–14)** `Velocirex (Provisionary) License` | `49854` (`500c` = `5s`, `curr=1`) | `77357` (`dur = 7,200,000 ms`, `SGL 576`) | `77358` / `53339` (`tags 5,6,9`, `Prereq 36098`) | `C2=68284` / `UV 568` (`vt=0`, `0x64440` no-cust) | `12.8 m/s` / `1.00x` | Deradune `68607..68609`, Ellevar `68610..68612`. Same 2h temporary grant via `SGL 576`. |
| **Exile Racial Vendor Mounts** (`Equivar`, `Trask`, `Grinder`, `Woolie`) | `5923`, `13130`, `4101`, `38766` (`100,000c` = `10g` each) | `48517`, `53787`, `47437`, `63325` | `2823/2823`, `29347/15823`, `18990/8740`, `63323/41441` | `C2=8725, 5212, 56827` (`UV 1` `vt=0`); `C2=11085` (`UV 167` `vt=1` Bike) | `12.8 m/s` / `1.00x` | Thayd: `Shopkeeper Vic` (`6520`), `Importer Tanaxa` (`69357`). Customizable (`0x4000` clear). |
| **Dominion Racial Vendor Mounts** (`Velocirex`, `Warpig`, `Uniblade`, `Orbitron`) | `37109`, `22123`, `29002`, `32904` (`100,000c` = `10g` each) | `60473`, `53789`, `53788`, `54352` | `60471/38934`, `29348/15824`, `46554/30543`, `54351/35475` | `C2=54261, 22297` (`UV 1` `vt=0`); `C2=48178, 52319` (`UV 167` `vt=1` Bike) | `12.8 m/s` / `1.00x` | Illium: `Velocitus` (`40654`), `Importer Kinaad` (`69346`). Customizable. |
| **Starter Vendor Hoverboard** `Hoverboard (Flux)` | `49468` (`100,000c` = `10g`; promo `19183` `0c`) | `53790` | `38544` / `23046` | `C2=34552` / `UV 536` (`vt=4`, `0x84c40` water-skim + no-cust, `hbDisp=6976`) | `12.8 m/s` (`runHover=12.8`) | Thayd `Importer Gideon` (`69358`), Illium `Importer Hermian` (`69355`). (`Bulldog` `41488` `10p` & `Vortex` `41490` `35k` Renown use `C2=58978`, `UV 411` customizable, `hbDisp=7130/7132`.) |
| **Base Riding Passive** `Riding License` (Tier 1) | *(innate / legacy)* | — | `52539` / `34464` (`tier 1`) | — | `prop 191 = 1.00x` | `Eff 124215` (`op=1`, `1.0`). *(Legacy tiers `2`/`3` `52542`/`52543` superseded by `75441`/`75442`.)* |
| **Speed Upgrade 1** `Advanced Riding License` | `49296` (`500,000c` = `50g`, `reqLvl=0`, `pwrLvl=40`) | `60333` (`et=57` ApplySpell + `et=132` `d0=3` dismount) | Permanent passive `75441` / `51704` | — | `prop 191` **`+0.15`** (`1.15x` -> **`14.72 m/s`**) | `Eff 194612` (`db0=191, db1=4, db3=0.15f`, `uiFlags=0x5` hidden passive). |
| **Speed Upgrade 2** `Expert Riding License` | `49297` (`80,000,000c` = `8p`, `reqLvl=0`, `pwrLvl=50`) | `60338` (`et=57` ApplySpell + `et=132` `d0=3` dismount) | Permanent passive `75442` / `51705` | — | `prop 191` **`+0.35`** (`1.35x` -> **`17.28 m/s`**) | `Eff 194613` (`db0=191, db1=4, db3=0.35f`); replaces `75441` (does not stack). *(Note: `8` store/Collector mounts have `17.28 m/s` baked directly into `Creature2DisplayInfo.runLand`.)* |

---

## 3. The Mount Bar (`MountFlyout`), Secondary Bars & Summon Flow `[code][table][lua]`

### 3.1 `ActionBarFrame` Mount Button, Picker Flyout & `GCBar 26` `[code][lua]`

1. **Stock UI setup (`ActionBarFrame.lua:48, 399–448`, `[lua][code]`):**
   - `ActionBarFrame` hosts `MountFlyout` containing an `ActionBarButton` with `ContentType="GCBar" ContentId="26"` (`GCBar 26`, `DAT_140c89e50`, refreshed by `FUN_14077fc00` and triggered by `FUN_14077fc70`) plus a popup mount-picker list (`MountPortraitBtn` entries).
   - Visibility is controlled by console variable `hud.mountButtonDisplay`: `2` = Always Off, `3` = Show Only In Combat, `4` = Show Only Out of Combat, default (`1`) = Always On whenever `#arMounts > 0` (`bIsKnown == true`).
   - Selecting a mount in the flyout (or auto-selecting the first known mount when `nSelectedMount` is unset) calls `GameLib.SetShortcutMount(splSelected:GetId())` (`FUN_1407056b0 -> FUN_1403a9cd0`), which verifies `Spell4Tag == 5` and `FUN_1403bb170` (`world + 0xAA8` active) and writes the tier-1 `Spell4.ID` into **`world + 0x7F6C`**. This selection is **client-local** (`ActionBarFrame:OnSave` persists `nSelectedMount` in character addon save data; no C2S packet is sent when changing the selected mount).
2. **Dragging Mounts to Secondary Action Bars (`DDNonCombat` -> `C2S 0x016A`, `[code][lua]`):**
   - Dragging a mount from `Collectables.lua` (`OnBeginDrag`, `bCanUseOnSecondaryBars == true`) carries payload type `"DDNonCombat"` with `Spell4Base.ID` (`FUN_1406c9280 -> FUN_1403c1780 -> FUN_1403c2020`).
   - Dropping onto a floating/secondary action bar slot (`12..47`, `slot >= 0x0C`) validates `Spell4Base.ID` in **both** `world + 0xAA8` and `world + 0xA90` (`vt+0x70 == 4`) and sends **[0x016A SetActionBarShortcut](../protocol/0x016A-ActionBarShortcutSet.md)** with `slot_index = 12..47`, **`shortcut_type = 4`**, `object_id = Spell4Base.ID`.

### 3.2 Summon Cast Opcode (`0x009A`), Cast Conditions (`0x3EF`), Water Gate & Swap Deferral `[code][table]`

1. **Why Mount Summon Sends `0x009A CastAbilitySlot` (`FUN_1403d8c10`, `[code]`):**
   - `FUN_1403d8c10(spell)` returns `1` whenever a spell carries `Spell4Tag == 5` (`Mount`).
   - In `FUN_1405c9900` and `FUN_1403bd3d0`, `FUN_1403d8c10 != 0` suppresses `0x04DB` on mouse-down (`param_2 == 2`) and instead executes `FUN_1403bd6d0 -> FUN_14039a040(..., param_4 = 0)` on button click (`param_2 == 3`) or `Mount` keybind (`InputAction 0xC5`, `param_2 == 0`), sending **C2S [0x009A CastAbilitySlot](../protocol/0x009A-CastAbilitySlot.md)** `{u32 client_cast_id, u16 slot, u32 target_unit_id, bool flag}` where `slot` is the mount's `*(u16 *)(ability_item + 0x24)` in `world + 0xA90`. *(The server's unified ability-slot handler should accept both `0x009A` and `0x04DB` so the 9 tagless `effectType == 36` spells also work.)*
2. **Cast Time, `Spell4Conditions 9` (`0x3EF`), `Prereq 16018`, & Deep-Water Gate (`GF 1173`) (`[code][table]`):**
   - **Cast time:** **`1500 ms`** (`1.5 s`) on all `225` collectible mounts (`Spell4.castTime = 1500`, `spellCoolDown = 0`), interruptible on movement/jumping/damage.
   - **`Spell4Conditions.tbl` evaluator (`FUN_1403afb10`, `[code][table]`):** `229` of `234` mount spells use `spell4ConditionsIdCaster = 9` (`conditionMask = 1007 = 0x3EF`, `conditionValue = 0`). Each bit of `conditionMask` tests a live caster state (`(state & mask) == (value & mask)`):

| Mask Bit | Caster Field Tested (`FUN_1403afb10`) | Fail `Spell4CastResult` (`value == 0`) | In `Cond 9` (`0x3EF`)? |
|---|---|---|---|
| `0x001` | `is_dead (+0x250 != 0) \|\| kind == 23 (Ghost)` | `57` `Caster_CannotBeDead` (`"You are dead"`) | **Yes** |
| `0x002` | **`in_combat (+0x2ac != 0)`** (`0x0908`) | **`59` `Caster_CannotBeInCombat` (`"You are in combat"`)** | **Yes** |
| `0x004` | `(state_flags (+0x1070) & 0x004) != 0` | `310` `Caster_CannotBe_Falling` (`"You are falling"`) | **Yes** |
| `0x008` | `move_state (+0x1320) != 2` (not stationary) | `63` `Caster_CannotBe_Moving` (`"You are moving"`) | **Yes** |
| `0x010` | `stealth_state (+0x54) > 1` | `65` `Caster_CannotBe_Stealth` | **No** (can mount in Stealth!) |
| `0x020` | `seat_type (+0xc4) == 0 \|\| FUN_14047bd80` | `67` `Caster_CannotBe_Piloting` (`"You are mounted"`) | **Yes** (after toggle check) |
| `0x040` | `FUN_14047be00` (vehicle passenger) | `69` `Caster_CannotBe_Embarked` (`"You are a passenger"`) | **Yes** |
| `0x080` | `FUN_14047bdc0` (taxi / gunner) | `71` `Caster_CannotBe_Taxi` (`"You are on a taxi"`) | **Yes** |
| `0x100` | `locomotion_mode (+0x1088) == 1` (Swim) | `279` `Caster_CannotBe_Swimming` (`"You are swimming"`) | **Yes** |
| `0x200` | `(state_flags (+0x1070) & 0x840) != 0` | `171` `Caster_CannotBe_Jumping` (`"You are jumping"`) | **Yes** |
| `0x400` | `FUN_140469990` (sprinting) | `314` `Caster_CannotBe_Sprinting` | **No** |

   - **`Prerequisite 16018` (`217` mounts, `"You can't use a mount now"`, `[table]`):** requires no active aura in `Spell4GroupList 343` or `12`, not in plane `4` (*Void Slip*, `PrerequisiteType 232`), and child `Prereq 35184` (`PrerequisiteType 194` ground mounts allowed & `195` hoverboards allowed in current `WorldZone`).
   - **Shallow- vs. deep-water check (`GameFormula 1173`, `FUN_14039a040`, `[code][table]`):** even before `locomotion_mode` flips to `1` (`Swim`), if `controlled_unit + 0x1070` has bit `0x200` (wading in water) and `pos.y + GameFormula[1173].datafloat0 (1.0 m) < water_surface_y (+0x17d0)`, `FUN_14039a040` blocks any `SpellEffectType == 36` spell locally with `279` (`Caster_CannotBe_Swimming`).
3. **Already-Mounted Toggle vs. Mount-to-Mount Swap (`FUN_14039a040`, `[code]`):**
   - Before `FUN_1403afb10` checks bit `0x020`, `FUN_14039a040` tests `FUN_14039e0a0(world)` (riding a `kind == 7` personal mount):
     - Always sends **[0x01AF VehicleDisembarkRequest](../protocol/0x01AF-VehicleDisembarkRequest.md)** (`FUN_14039e400`).
     - Compares the current mount's `Creature2.ID` (`*(int **)(mount + 0x18)`) against the new spell's `dataBits00`: if **equal**, returns `0` immediately (pure toggle dismount); if **different**, queues deferred cast `world + 0x6648 = 4` (`world + 0x66a0 = slot`) so the client automatically sends `0x009A` for the new mount as soon as `0x08C7` detaches the old one!
4. **Canonical S2C Mount Summon & Dismount Wire Sequences (`[code][lua][inferred]`):**
   - **Summon completion (after `1500 ms` `0x07FD`/`0x0807` -> `0x07FE`):**
     1. Spawn the `kind == 7` mount via **[0x0262 RegisterWorldUnit](../protocol/0x0262-RegisterWorldUnit.md)**: `creature2_id = dataBits00`, `unit_vehicle_id = dataBits01 != 0 ? dataBits01 : Creature2.unitVehicleId`, `owner_unit_id = player_unit_id` (`+0x2b0`), `display_info_id` from `Creature2DisplayGroupEntry`, **`health > 0` and `maxHealth > 0`** (§5.2), `passenger_count = 0` (inline `passengers` for later AOI observers), and `entries_b8` `Visual16` attachments for hoverboard deck `slot 65` + equipped flairs `slots 66..69` (§4.2).
     2. Seat the rider via **[0x086F VehiclePassengerAdd](../protocol/0x086F-VehiclePassengerAdd.md)** `{mount_unit_id, seat_type = 0, seat_index = 0, rider_unit_id = player_unit_id}` (populates **both** `mount + 0x190` for `prop 191` speed and `player + 0xc0..+0xc8`, resets `0x01AF` 3000 ms debounce, runs indoor capsule check, and fires Lua `"Mount"(true)`).
     3. Hand movement authority to the mount via **[0x0636 SetControlledUnit](../protocol/0x0636-SetControlledUnit.md)** `{token, reset_commands = true, unit_id = mount_unit_id}` (client replies `0x0635` and streams `0x0637` on `mount_unit_id`).
   - **Dismount (`0x01AF`, spell/hazard `SpellEffectType 132`, or mount HP `0`):**
     1. **[0x08C7 VehiclePassengerRemove](../protocol/0x08C7-VehiclePassengerRemove.md)** `{mount_unit_id, player_unit_id}` (fires `"Mount"(false)` and triggers any queued mount-swap cast).
     2. **[0x0636 SetControlledUnit](../protocol/0x0636-SetControlledUnit.md)** `{token, reset_commands = true, unit_id = player_unit_id}` (syncing server player position to mount exit point).
     3. **[0x0355 UnitDestroy](../protocol/0x0355-UnitDestroy.md)** `{mount_unit_id}` **after** `0x08C7` and `0x0636`.

---

## 4. Mount Customization, Flair UI & 3D World Visual Slots (`65..69`) `[code][table][lua]`

### 4.1 `PetCustomizationLib` Enums (`FUN_1406f3de0`) & `PetFlair.tbl` (`336` Rows) `[code][table][lua]`

`FUN_1406f3de0` registers the exact Lua constants read by `MountCustomization.lua` and Scientist scanbot UI:

- **`PetCustomizationLib.PetType` (`2`-bit `pet_type` in `0x012E` / `0x012F` / `0x068B` / `0x07ED`):**
  - `0 = Scanbot` (`pet_id` = `PathScientistScanBotProfile.tbl` ID),
  - `1 = GroundMount` (`pet_id` = tier-1 `Spell4.tbl` ID),
  - `2 = HoverBoard` (`pet_id` = tier-1 `Spell4.tbl` ID).
- **`PetCustomizationLib.PetFlairType` (`PetFlair.type` `+0x0C`):**
  - `0 = ScanBotRom` (`7` rows), `1 = ScanBotVanity` (`13` rows),
  - `2 = GroundMountFront` (`39` rows), `3 = GroundMountBack` (`40` rows), `4 = GroundMountSide` (`38` rows),
  - `5 = HoverMountFront` (`66` rows), `6 = HoverMountBack` (`66` rows), `7 = HoverMountSide` (`67` rows).
- **Slot Indices (`0`-based in both Lua `SetFlairInSlot(pcFlair, eSlotId)` `FUN_1406b7040` and wire `0x07ED`):**
  - `MountSlot`: `Front = 0` (`type 2`), `Back = 1` (`type 3`), `Left = 2` (`type 4`), `Right = 3` (`type 4`).
  - `HoverboardSlot`: `Front = 0` (`type 5`), `Back = 1` (`type 6`), `Sides = 2` (`type 7`, single combined attachment covering both rails; slot `3` unused).
- **512-Bit Unlock Bitmap (`0x012E` / `0x068D`, `FUN_1403a8920`, `[code][table]`):**
  - `PetFlair.tbl` carries **two** bit columns (`unlockBitIndex00` `+0x04`, max `375`; `unlockBitIndex01` `+0x08`, max `369`): ground-mount side flairs (`type == 4`) unlock a 2-copy pair (`Left` + `Right`) when both bits are set in the 64-byte MSB-first bitmap (`byte[bit >> 3] & (1 << (7 - (bit & 7)))`), whereas 1-copy unlocks allow equipping on one side until the second bit is unlocked.
  - Consumable flair items cast `SpellEffectType == 123` (`UnlockPetFlair`, `332` spells, `dataBits00 = PetFlair.ID`); server sets the flair's bit(s) and sends [0x068D PetFlairUnlocked](../protocol/0x068D-PetFlairUnlocked.md) `{flair_id}`.

### 4.2 World Hoverboard Deck (`Slot 65`) & Flair (`Slots 66..69`) Rendering Rule `[code][table][lua]`

Exhaustive xref analysis of `FUN_140466d20` (called only from `0x0262` `entries_b8` `FUN_140458db0`, `FUN_1404674c0`, `0x0905` `FUN_1403dbb70`, `0x0933` `FUN_1403da490`, and spell visuals `FUN_1405d9be0`) proves that **the client does NOT automatically read `world + 0x7E88` onto spawned `kind == 7` world mounts** — `world + 0x7E88` only drives the 3D preview `CostumeWindow:SetOverlayAttachment` in `MountCustomization.lua`! Instead, both `Item2Type.itemSlotId` (`[table]`) and `PetCustomizationLib` (`FUN_1406f3de0` / `FUN_1406b7550`, `[code]`) map hoverboard decks and mount flairs directly onto **`Visual16` slots `65..69`**:

| `Visual16` `slot` | `PetCustomizationLib` / `Item2Type` | `item_display_id` to Send in `0x0262` `entries_b8` & Live `0x0933` (`[code][table]`) |
|---|---|---|
| **`65` (`0x41`)** | `HoverboardAttachmentPoint` (`Item2Type 367`) | **`Spell4Effects[effectType == 36].dataBits04`** (`ItemDisplay.tbl` ID) on every `vehicleTypeEnum == 4` hoverboard! *(Almost all hoverboard spells share `Creature2 58978` — an invisible rig — so omitting `Visual16` slot `65` spawns an invisible board!)* The slot is the **rider's**, not the mount's: a recorded summon carries 8581 in slot 65 of the rider's [0x0905](../protocol/0x0905-UnitModelUpdate.md) and none in the mount's 0x0262, and `FUN_1401e6820` hangs the model on the rider's own attachment 89 (`BOARD`) `[code][capture]`. |
| **`66` (`0x42`)** | `MountSlot.Front` / `HoverboardSlot.Front` (`Item2Type 372 / 368 / 376`) | `PetFlair[slot_0].itemDisplayId00` (`FUN_1406b69b0`, `0` = clear) |
| **`67` (`0x43`)** | `MountSlot.Back` / `HoverboardSlot.Back` (`Item2Type 373 / 369`) | `PetFlair[slot_1].itemDisplayId00` (`0` = clear) |
| **`68` (`0x44`)** | `MountSlot.Left` / `HoverboardSlot.Sides` (`Item2Type 374 / 370`) | `PetFlair[slot_2].itemDisplayId00` (`0` = clear) |
| **`69` (`0x45`)** | `MountSlot.Right` (`Item2Type 375`, ground mounts only) | **`PetFlair[slot_3].itemDisplayId01`** (`+0x1C` right-side mirror mesh; `0` = clear) |

When the owner equips or clears a flair via [0x07ED PetSetFlairInSlot](../protocol/0x07ED-PetSetFlairInSlot.md), the server updates persistence, replies [0x012F PetCustomizationUpdate](../protocol/0x012F-PetCustomizationUpdate.md) to the owner, and — if the owner currently has that `kind == 7` mount spawned — broadcasts **[0x0933 UnitVisualUpdate](../protocol/0x0933-UnitVisualSlotsUpdate.md)** on `mount_unit_id` for slot `66 + flair_slot_index` so all players in AOI see the flair change live (`[code][inferred]`).

---

## 5. Mount Speed, Mounted Sprint, Combat / Mount Health & Auto-Dismount `[code][table][lua]`

### 5.1 Effective Mount Speed & Out-of-Combat vs. In-Combat Sprint `[code][table][lua]`

1. **Base & Passive Speed (`FUN_1405b45e0` & `FUN_1405b4780`, `[code][table]`):**
   $$\text{v}_{\text{mount}} = \text{Creature2DisplayInfo.run}_{\text{domain}} \times \text{rider.prop}[191]\;(\text{MountSpeedMultiplier}) \times \text{mount.prop}[100]\;(\text{MoveSpeedMultiplier})$$
   - Requires `mount->pCreature2->CreationTypeEnum == 7` and `(seat_type = 0, seat_index = 0, rider_unit_id)` in `mount + 0x190` (`0x086F`).
   - Standard `Creature2DisplayInfo` speeds: ground mounts `(runLand = 12.8, runHover = 10.0, runWater = 7.5)`; hoverboards `(runLand = 12.8, runHover = 12.8, runWater = 7.5)`.
2. **Two Distinct Mounted Sprint Regimes (`FUN_1403a25c0`, `SprintMeter.lua`, `Spell4 56476 / 56621`, `[code][table][lua]`):**
   - **Out-of-Combat Sprint (Infinite Endurance):** `SprintMeter.lua` hides the Endurance bar while out of combat and full; holding `Sprint` (`0x063B`) sets `unit + 0x1778` bit `0`, and `FUN_1403a25c0` multiplies velocity client-side by **`GameFormula[1072].datafloat01 = 1.07`** (`+7%`, vs. `1.12` on foot):
     - Base (`1.00x`): `12.8 * 1.07 =` **`13.696 m/s`**
     - `Advanced Riding License` (`1.15x`): `14.72 * 1.07 =` **`15.7504 m/s`**
     - `Expert Riding License` (`1.35x`): `17.28 * 1.07 =` **`18.4896 m/s`**
   - **In-Combat Mounted Sprint (Endurance-Draining Burst):** `Spell4.tbl` defines `Mount Sprint` (`Spell4 56476` / tier-2 `80530`, `Base 36122`) and `Hoverboard Sprint` (`Spell4 56621` / tier-2 `80531`, `Base 36240`), whose `Spell4Effects` (`134727..134729` / `135097..135099`) apply **`prop 191` `op = 3` (`1.50x` multiplier)**, disable Endurance regen (`prop 16` `op = 3` `0.0`), and drain **`-25` Endurance (`vital 5`) every `250 ms`** (`100/s`) while sprinting in combat (`[table][candidate]`).

### 5.2 Entering Combat Does NOT Auto-Dismount: The Mount Health Pool (`ClusterTargetMini`) `[code][lua]`

A keyWildStar mechanic proven across all callers of `FUN_14039e400` and UI Lua (`TargetFrame.lua`, `FloatText.lua`, `CombatLog.lua`):

1. **No automatic dismount on `0x0908 UnitCombatState` (`[code][lua]`):**
   - Entering combat (`UnitEnteredCombat` / `unit + 0x2ac != 0`) **never** causes the client to send `0x01AF`! While `Spell4Conditions` bit `0x002` prevents **summoning** a mount once already in combat, a player who rides *into* aggro remains mounted until they cast a player ability, manually dismount, or have their mount's HP depleted / knocked off by the server.
2. **Mount Health & Shield Bar (`TargetFrame.lua:468–469, 1634–1725`, `FloatText.lua:732`, `CombatLog.lua:1555`, `[code][lua]`):**
   - Unlike `kind == 3` vehicles (which swap onto the primary player frame), riding a `kind == 7` mount keeps the player on the primary frame and displays `unitPlayer:GetUnitMount()` (`FUN_140661b90`) in the **`ClusterTargetMini` satellite mount health/shield frame** whenever `unitPlayer:ShouldDisplayMountHealth()` (`FUN_140661ae0`: `(*(u8 *)(mount + 0x28) & 1) == 0`) is `true` and **`mount:GetMaxHealth() > 0`**!
   - `FloatText.lua:732` renders incoming combat damage numbers when `tEventArgs.unitTarget == GameLib.GetPlayerMountUnit()`, and [0x0247 CombatLogMessage](../protocol/0x0247-CombatLog.md) variant `25` fires `CombatLogMount` (`bDismounted = true` -> `"You are dismounted!"`).
   - **Server combat rule (`[code][lua]` + `[unproven]` tuning):** spawn every `kind == 7` mount in `0x0262` with positive `health` / `maxHealth` (updated via `0x0937`). When hostile attacks hit a mounted player (or their `mount_unit_id`) and deplete the mount's HP pool to `0`, force-dismount (`0x08C7` -> `0x0636` -> `0x0355`, plus `0x0247` kind `25` `bDismounted = true`). Exact retail mount MaxHP scaling by rider level and whether forced dismount also applies a brief slow/daze (`Spell4 25444 'Dazed'` is a Q4048 `0.80x` `MoveSpeedMultiplier` debuff; no universal player mount-daze `GameFormula` exists in client tables) are **`[unproven]`** server tuning parameters.

### 5.3 Client Auto-Dismount Triggers Specific to Personal Mounts (`kind == 7`) `[code][table]`

Beyond explicit `Dismount` (`InputAction 0x25` / `GCBar 8`), `Mount` toggle (`InputAction 0xC5` / `GCBar 26`), casting any non-mounted player ability/item/path/interact/duel/revive, crafting, sitting in a chair/emote, or `/stuck` (all documented in [vehicles.md](vehicles.md) §4.3), three automatic environmental checks in `WildStar64.exe` send `0x01AF` on `kind == 7` mounts:

1. **Subzone Mount Restriction (`UnitVehicle.flags & 0x00400`, `FUN_1403a6590 -> FUN_1403c95e0 -> FUN_1403c9500`, `[code][table]`):**
   - Every personal mount `UnitVehicle` row (`UV 1, 167, 411, 536, 568, ...`) sets bit `10` (`0x00400`).
   - Whenever the controlled unit crosses a `WorldZone.tbl` boundary (`FUN_1403a6590`), if `(UnitVehicle.flags & 0x400) != 0`, `FUN_1403c9500` walks the enclosing `WorldZone` parent chain from innermost subzone outward, testing `WorldZone.flags` (`+0x1C`):
     - For `vehicleTypeEnum` in **`{0, 1, 4, 8, 9}`** (Ground Mounts, Bikes, Hoverboards, MechWalkers, Special Mounts): **forbid mask = `0x010`** (`281` zones: dungeons, caves, indoor complexes), **explicit-allow mask = `0x100`** (`6` zones inside otherwise restricted maps, e.g. Warplots, *SuperMall-In-The-Sky*).
     - For `vehicleTypeEnum == 6` (Glider): forbid = `0x040`, allow = `0x200`.
     - For `vehicleTypeEnum == 7` (Starship): forbid = `0x080`, allow = `0x400`.
   - If **any** enclosing `WorldZone` has the forbid bit set — or if the world defaults to disallowing mounts (`param_3 != 0`) and no enclosing `WorldZone` sets the explicit-allow bit — `FUN_1403c9500` returns `0` and `FUN_1403a6590` immediately sends **`C2S 0x01AF`**.
2. **Tight-Space / Indoor Ceiling Capsule Check (`FUN_14039e4d0`, `[code]`):**
   - Immediately upon attachment (`0x086F`) to a `kind == 7` mount, expands the collision capsule (skipped when `vehicleTypeEnum == 4` Hoverboard) and fires 5 vertical clearance raycasts; if obstructed, auto-sends `0x01AF`.
3. **Deep-Water Submersion (`FUN_1403a25c0`, `[code]`):**
   - When a `kind == 7` mount with **`vehicleTypeEnum != 4`** enters `Swim` mode, `FUN_1403a25c0` auto-sends `0x01AF`. Hoverboards (`vt == 4`, `flags & 0x80000`) skim across water surfaces without dismounting.

---

## 6. Client-Side Taxis: `CTaxiManager`, `TaxiMap.lua`, Flight & Phase-1 Catalog `[code][table][lua]`

### 6.1 `CTaxiManager` (`DAT_140c659d0`), Faction Ordering & Node Usability `[code][table]`

1. **Table Schemas (`[code][table]`):** see [../protocol/_TAXI.md](../protocol/_TAXI.md) §2.1 for the verified 11-column `TaxiNode.tbl` (`261` rows) and 4-column `TaxiRoute.tbl` (`238` rows) schemas.
2. **World-Entry Ordering Invariant (`world + 0x1BF0`, `[code]`):** `0x0188 TaxiNodeList` (`FUN_1404accf0`) and `0x0186 TaxiNodeUnlocked` (`FUN_1404aceb0`) validate node faction against `*(world + 0x1BF0)`, which is populated **only** when [0x019B AssignLocalPlayer](../protocol/0x019B-AssignLocalPlayer.md) copies `player_unit + 0x110` (`initial_faction_id` from `0x0262`: `167` Exile, `166` Dominion). **Always send `0x0262` -> `0x019B` before `0x0188`**, or every faction-specific node is silently discarded!
3. **Node Usability Predicates (`FUN_1404ad9b0` vs. `FUN_1404ada70`, `[code][table]`):**
   - **Flight Path / Shuttle (`FUN_1404ad9b0`):** usable when **any** of the following holds. *(Correction,
     2026-12-15: `FUN_1404ad9b0` itself makes no faction check; it returns 0 for id 0, then 1 when the id is in
     `T + 0x108` or the raw `TaxiNode` row (`FUN_1402413c0`) has type below 2 and `flags & 0x1`, else
     `FUN_1404af6b0(player, id, player + 0x38 or 0, 1)`. The faction filter is the caller's: `FUN_140706ce0`
     drops other-faction nodes before listing, and the unlock messages only admit own-faction ids.)*
     1. `(flags & 0x1) != 0` and `taxiNodeTypeEnum` in `{0, 1}` (e.g. `Thayd` `6`, `Illium` `69`, `Skymap` `35/56`, `Neighborhood` `37/57`),
     2. `node.ID` is in `T + 0x108` (`0x0188` / `0x0186`),
     3. `taxiNodeTypeEnum` in `{0, 1}`, `autoUnlockLevel != 0`, and **`player_unmentored_level (+0x38) >= autoUnlockLevel`** (`FUN_1404af6b0(..., 1)` — note starter-zone standard kiosks have `autoUnlockLevel = 3` and Galeras/Auroria kiosks have `autoUnlockLevel = 11`, so players at or above zone level automatically have them unlocked even before first visit!), or
     4. **Settler Taxi Network (`(origin.flags & 0x4) != 0 && (dest.flags & 0x4) != 0`):** forced `bUnlocked = true` in `Unit:GetFlightPaths` (`FUN_14065d8f0`) and allowed in `PurchaseFlightPath` (`FUN_1404acfa0`) without `T + 0x108`.
   - **Rapid Transport (`FUN_1404ada70`):** ignores `T + 0x108`; usable when `taxiNodeTypeEnum` in `{0, 2}` (`T + 0x30`), faction matches, and either `(flags & 0x1) != 0` or `player_unmentored_level (+0x38) >= autoUnlockLevel`.

4. **The manager's lists (`FUN_1404ae270`, `FUN_1404ac000`, `[code]`):** every `TaxiNode` row with a nonzero `ID`
   and a `WorldLocation2` row goes into the taxi map (`T + 0x10`) unless its type is 2, and into the rapid
   transport map (`T + 0x30`) unless its type is 1. Each map is grouped by the location's `worldId` in `ID` order:
   `T + 0x130` (`FUN_1404acac0`) and `T + 0x150` (`FUN_1404acb30`). `0x0188` (`FUN_1404accf0`) clears `T + 0x108`
   and adds the ids that are in the taxi map with a matching faction; `0x0186` (`FUN_1404aceb0`) adds one the same
   way; `0x0187` clears the set. Each fires `FlightPathUpdate` and asks for a kiosk refresh (`world + 0x6F98`).
5. **`GameLib.GetTaxisForWorld([idWorld])` (`FUN_140706f90`, `[code]`):** the argument's world (`FUN_140056d60`)
   or the current one; nil when `T + 0x130` has no list or it is empty; else `FUN_140706ce0(L, list, 1)`: the
   nodes without `flags & 0x2` / `0x4`, of the player's faction (`taxiNodeFactionEnum` 0, 1 with faction 167, 2
   with 166) and with a location, each `FUN_140706140(..., 1)`, whose `bUnlocked` is `FUN_1404ad9b0` (with 0 it is
   `FUN_1404ada70`; the other fields are those of `GetRapidTransportDestinationsForWorld`).
6. **`GameLib.GetNearestRapidTransportNodeForWorldLocation(idWorld, tPosition)` (`FUN_140707020`, `[code]`):** the
   world is a checked number; argument 2 must be a table whose `x` and `z` (`0x1409f86c4`, `0x1409f881c`) are Lua
   numbers (type 3), else `luaL_argerror(2, "Invalid position table")`. Over the `T + 0x150` list, the nodes that
   pass the filter of item 5, it keeps the first with the smallest `(x - position0)^2 + (z - position2)^2` (strict
   `<`) and returns its `FUN_140706140(..., 0)` table, or nil.

### 6.2 `TaxiMap.lua` Modes, Routing, Pricing & Close Quirk `[code][table][lua]`

1. **Three UI Modes in `TaxiMap.lua` (`[lua][code]`):**
   - **Vendor / Kiosk Mode (`unitTaxi ~= nil`, opened by `0x07EA` `0x2E` Settler / `0x2F` FlightPathNew / `0x30` FlightPath, range `6.0 m`):** calls `unitTaxi:GetFlightPaths()` (`FUN_14065d8f0`), draws continent/zone map markers and route lines (`flags & 0x2` hidden nodes skipped unless custom), displays copper price in `CashWindow` (hidden if `<= 0`), and on click calls `unitTaxi:PurchaseFlightPath(idNode)` -> **C2S [0x00FF TaxiTravel](../protocol/0x00FF-TaxiTravel.md)** `{u32 count, u32[count] taxi_route_ids}`. *(On `0x2F`, server persists discovery and sends `0x0186 {taxi_node_id}` so `FlightPathUpdate` refreshes the open map.)*
   - **Shuttle Prompt Mode (`0x07EA` `0x2D` when `TaxiNode.flightPathTypeEnum == 1`):** opens `ShuttlePrompt` (`InvokeShuttlePrompt`), calls `unitTaxi:GetTransferDestination()` (`FUN_14065e760`), and on `Yes` calls `unitTaxi:TakeShuttle()` -> **C2S `0x00FF`** `{count = 1, [route_id]}`.
   - **Rapid Transport Mode (`unitTaxi == nil`, opened from `InterfaceMenuList` / map):**
     - Blocked in tutorial zones when `GameLib.IsTutorialZone()` (`FUN_140703ce0`: `(WorldZone.flags >> 2) & 1 != 0`, bit `0x4`) is `true` (`"RapidTransport_Disabled"`), while in combat (`unitPlayer:IsInCombat()`), or within **`GameFormula[1323].datafloat0 = 200.0 m`** of a same-world node (`FUN_1404adfe0` -> `bOrigin`, `Spell4CastResult 330`).
     - Clicking `ActionConfirmButton` sends **C2S [0x0141 RapidTransportRequest](../protocol/0x0141-RapidTransportRequest.md)** `{14b taxi_node_id, u32 client_cast_id}` (`GF 1307`: `Spell4 82922` Cash `5s` cast / `1h` CD, or `82956` Service Tokens bypass when `82922` is on cooldown).
2. **Route Search (`FUN_1404ad310` -> `FUN_1404ad660`) & Exact Pricing (`[code][table]`):**
   - **Routing:** if a direct 1-leg `TaxiRoute` `(origin -> dest)` exists in `T + 0x60`, selects that 1-leg route immediately; otherwise runs DFS branch-and-bound (`FUN_1404ad660`) minimizing copper cost across intermediate nodes that pass `FUN_1404ad9b0` and `FUN_1404adb70`.
   - **Flight Path Copper Cost (`FUN_1404ae170`, `TaxiRoute.price = 100` ignored!):**
     $$\text{cost}_{\text{copper}} = \sum_{i=1}^{k} \left\lfloor \text{dest}(L_i).\text{contentTier}^2 \times 132.75 \right\rfloor \quad (\text{GameFormula}[952].\text{datafloat0} = 132.75)$$
     *(`contentTier`: `0 -> 0c`, `1 -> 132c`, `2 -> 531c`, `3 -> 1194c`, `4 -> 2124c` per leg.)*
   - **Rapid Transport Cost (`GF 1310` + `GF 952`, `FUN_1404af1e0` / `FUN_1404af440`):**
     - Same-world Cash: $\lfloor \text{dist}_{3\text{D}} + 5310.0 \times \text{contentTier} \rfloor$ copper.
     - Cross-world Cash: $7810 \times \text{contentTier}$ copper.
     - Cooldown-bypass Service Tokens (currency `9`): $\min(10,\; 2 + \max(0,\; \text{contentTier} - 1))$ tokens.
3. **`Event_CancelTaxiVendor` Client Bug (`FUN_14042efb0`, `[code]`):** only sends `0x07EA {0, 0x65}` when `world + 0x6644` is `0x30` or `0x2E`, **omitting `0x2F` (`FlightPathNew`) and `0x2D` (`Shuttle`)**! Always send **S2C [0x0237 InteractionClose](../protocol/0x0237-InteractionClose.md)** `{npc_unit_id}` when starting a flight/shuttle on `0x00FF`.

### 6.3 The Taxi Flight Itself (`kind == 9` Spline Execution & Touchdown) `[code][table][inferred]`

1. **Takeoff (`0x00FF` validated, copper deducted):**
   - `0x0237 {npc_unit_id}` -> dismount any `kind == 7` mount -> **`0x0639 ControlRevoked`** (clears `player + 0xd50` so `0x0637` ticks stop and landing `0x0638` is accepted) -> **`0x0262` (`kind = 9`)** (`C2=6578` Dropship / `37280` Speeder with `UV 335`, or `C2=26671` Settler Taxi with `UV 473`; `vehicleTypeEnum = 5`, `passenger_count = 0`, `health = 100`) -> **`0x086F`** `{taxi_unit_id, seat_type = 1, seat_index = 0, player_unit_id}` (plays `soundEventIdTakeoff`) -> **`0x0638 UnitCommands`** on `taxi_unit_id`:
     - **1-leg route:** `SetTime(0)` + `SetPositionSpline(5)` + `SetRotationSpline(16)` (`speed = -1.0f` / `0xBC00` for authored `Spline2Node.frameTime`, `spline_mode = 0`).
     - **Multi-leg route (`count >= 2`):** `SetTime(0)` + `SetPositionSplineChain(6)` + `SetRotationSplineChain(17)` (`FUN_1407a5920` stitches `spline2_ids[0..count-1]` seamlessly; `end_param = -1.0f`).
   - While seated (`kind == 9`), `FUN_14039e400` blocks `0x01AF` and `GameLib.CanDisembarkVehicle()` returns `false`.
2. **Arrival & Touchdown (`C2S 0x063A SplineEnd` / server timer):**
   - **[0x083A TaxiRideEffect](../protocol/0x083A-TaxiRideEffect.md)** `{}` (plays `soundEventIdLanding` while `player + 0xc0 == taxi_unit_id`) -> **`0x08C7`** `{taxi_unit_id, player_unit_id}` -> **`0x0638`** on `player_unit_id` (`SetTime` + `SetPosition(dest)` + `SetRotation(dest_rot)`) -> **`0x0636`** `{token, reset_commands = 1, player_unit_id}` -> **`0x0355`** `{taxi_unit_id}`.

### 6.4 Phase-1 (Level 1–20) Taxi Nodes, Routes, Shuttles & Geometric `Spline2` Matches `[table]`

#### A. Cross-World Starter / Housing Shuttles (`flightPathTypeEnum == 1` -> `0x00AD`) `[table]`

| `TaxiRoute` | Origin `TaxiNode` (`World`, NPC `Creature2`) | Destination `TaxiNode` (`World`, Zone) | Faction |
|---|---|---|---|
| `51` | `35` `Skymap` (`w=1229`, `C2=27096` *Flight Master Halloran*) | `38` `Gallow` (`w=51`, Algoroc) | Exile (`1`) |
| `53` | `37` `Neighborhood` (`w=1221`, `C2=26950` *Flight Master Eva*) | `38` `Gallow` (`w=51`, Algoroc) | Exile (`1`) |
| `52` | `32` `Exiles Neighborhood` (`w=1221`) | `35` `Skymap` (`w=1229`) | Neutral (`0`) |
| `77` | `56` `Skymap` (`w=1229`, `C2=30695` *Flight Master Herminius*) | `55` `Deradune - Bloodfire Village` (`w=22`, Deradune) | Dominion (`2`) |
| `78` | `57` `Neighborhood` (`w=1221`, `C2=30690` *Flight Master Aava*) | `55` `Deradune - Bloodfire Village` (`w=22`, Deradune) | Dominion (`2`) |
| `11` / `12` | `8` `Quest Test Island` (`w=625`) $\leftrightarrow$ `9` `Designer Island` (`w=170`, `C2=23531`) | Test cross-world shuttles | Neutral (`0`) |

*(Note: Northern Wilds / Everstar Grove / Crimson Isle / Levian Bay / World `3460` Arkships have no local flight-path networks; players reach Algoroc/Celestion or Deradune/Ellevar via tutorial completion transfer and then use standard kiosks, Settler taxis, and Rapid Transport.)*

#### B. Standard Kiosk Flight-Path Network (Olyssia `World 51` Exile & Alizar `World 22` Dominion, L6–20+) `[table]`

Every Phase-1 standard `TaxiRoute` below resolves unambiguously (`< 26 m` endpoint error at both kiosk and landing pad) to a directional `Spline2.tbl` path in the same `worldId`:

| Continent (`worldId`) | `TaxiRoute` (`Fwd` / `Rev`) | Node A (`ID`, Kiosk `C2`, `tier`, `autoLvl`) $\leftrightarrow$ Node B (`ID`, Kiosk `C2`, `tier`, `autoLvl`) | Copper (`Fwd` / `Rev`) | Matched `Spline2.ID` (`Fwd` / `Rev`) `[candidate]` |
|---|---|---|---|---|
| **Exile (`w=51`)** Algoroc | `113` / `114` | `80` *Tremor Ridge* (`34460`, `t=2, L3`) $\leftrightarrow$ `5` *Gallow* (`3107`, `t=2, L3`) | `531c` / `531c` | `10457` / `10458` |
| **Exile (`w=51`)** Algoroc–Thayd | `7` / `8` | `5` *Gallow* (`3107`, `t=2, L3`) $\leftrightarrow$ `6` *Thayd* (`19580`, `type=1, flags=0x39, t=1, L3`) | `132c` / `531c` | `1435` / `6141` |
| **Exile (`w=51`)** Celestion | `122` / `121` | `87` *Woodhaven* (`34676`, `t=2, L3`) $\leftrightarrow$ `88` *Sylvan Glade* (`34677`, `t=2, L3`) | `531c` / `531c` | `10510` / `10509` |
| **Exile (`w=51`)** Celestion | `120` / `119` | `88` *Sylvan Glade* (`34677`, `t=2, L3`) $\leftrightarrow$ `89` *Grimhold* (`34678`, `t=2, L3`) | `531c` / `531c` | `10508` / `10507` |
| **Exile (`w=51`)** Celestion–Thayd | `123` / `124` | `88` *Sylvan Glade* (`t=2`) $\leftrightarrow$ `6` *Thayd* (`t=1`) | `132c` / `531c` | `10511` / `10512` |
| **Exile (`w=51`)** Celestion–Thayd | `235` / `236` | `89` *Grimhold* (`t=2`) $\leftrightarrow$ `6` *Thayd* (`t=1`) | `132c` / `531c` | `20230` / `20236` |
| **Exile (`w=51`)** Thayd–Galeras | `10` / `9` | `6` *Thayd* (`t=1`) $\leftrightarrow$ `7` *Tempest Refuge* (`6605`, `t=3, L11`) | `1194c` / `132c` | `5120` / `5119` |
| **Exile (`w=51`)** Thayd–Galeras | `234` / `233` | `6` *Thayd* (`t=1`) $\leftrightarrow$ `92` *Skywatch* (`35057`, `t=3, L11`) | `1194c` / `132c` | `20192` / `20193` |
| **Exile (`w=51`)** Galeras | `140` / `141` | `7` *Tempest Refuge* (`t=3`) $\leftrightarrow$ `90` *Windspire Vigil* (`35055`, `t=3, L11`) | `1194c` / `1194c` | `11329` / `11330` |
| **Exile (`w=51`)** Galeras | `142` / `143` | `7` *Tempest Refuge* (`t=3`) $\leftrightarrow$ `91` *Camp Dustdevil* (`35056`, `t=3, L11`) | `1194c` / `1194c` | `11331` / `11332` |
| **Exile (`w=51`)** Galeras | `125` / `126` | `90` *Windspire Vigil* (`t=3`) $\leftrightarrow$ `91` *Camp Dustdevil* (`t=3`) | `1194c` / `1194c` | `10570` / `10571` |
| **Exile (`w=51`)** Galeras | `135` / `136` | `91` *Camp Dustdevil* (`t=3`) $\leftrightarrow$ `92` *Skywatch* (`t=3`) | `1194c` / `1194c` | `10968` / `10970` |
| **Exile (`w=51`)** Thayd–Whitevale | `155` / `154` | `6` *Thayd* (`t=1`) $\leftrightarrow$ `109` *Thermock Hold* (`38114`, `t=4, L20`) | `2124c` / `132c` | `11652` / `11651` |
| **Dominion (`w=22`)** Deradune | `93` / `94` | `68` *Bloodfire Village* (`10892`, `t=2, L3`) $\leftrightarrow$ `67` *Feralplain Testing Range* (`11546`, `t=2, L3`) | `531c` / `531c` | `2858` / `2859` |
| **Dominion (`w=22`)** Deradune | `95` / `96` | `67` *Feralplain Testing Range* (`t=2`) $\leftrightarrow$ `64` *Endless Vigil* (`12373`, `t=2, L3`) | `531c` / `531c` | `3022` / `3021` |
| **Dominion (`w=22`)** Deradune | `98` / `97` | `68` *Bloodfire Village* (`t=2`) $\leftrightarrow$ `64` *Endless Vigil* (`t=2`) | `531c` / `531c` | `3024` / `3023` |
| **Dominion (`w=22`)** Deradune–Illium | `102` / `101` | `67` *Feralplain Testing Range* (`t=2`) $\leftrightarrow$ `69` *Illium* (`33134`, `type=1, flags=0x39, t=1, L3`) | `132c` / `531c` | `9790` / `9791` |
| **Dominion (`w=22`)** Ellevar | `242` / `241` | `70` *Lightreach Mission* (`33199`, `t=2, L3`) $\leftrightarrow$ `184` *Mistymurk Camp* (`62932`, `t=2, L3`) | `531c` / `531c` | `20431` / `20430` |
| **Dominion (`w=22`)** Ellevar–Illium | `103` / `104` | `184` *Mistymurk Camp* (`t=2`) $\leftrightarrow$ `69` *Illium* (`t=1`) | `132c` / `531c` | `9808` / `9814` |
| **Dominion (`w=22`)** Ellevar–Auroria | `231` / `232` | `184` *Mistymurk Camp* (`t=2`) $\leftrightarrow$ `60` *Hycrest* (`31975`, `t=3, L11`) | `1194c` / `531c` | `20120` / `20119` |
| **Dominion (`w=22`)** Illium–Auroria | `99` / `100` | `69` *Illium* (`t=1`) $\leftrightarrow$ `60` *Hycrest* (`t=3`) | `1194c` / `132c` | `9784` / `9785` |
| **Dominion (`w=22`)** Auroria | `80` / `81` | `60` *Hycrest* (`t=3`) $\leftrightarrow$ `61` *Protostar Cubig Farms* (`31976`, `t=3, L11`) | `1194c` / `1194c` | `9511` / `9512` |
| **Dominion (`w=22`)** Auroria | `82` / `83` | `60` *Hycrest* (`t=3`) $\leftrightarrow$ `62` *Gildgrass Airfield* (`31980`, `t=3, L11`) | `1194c` / `1194c` | `8816` / `9517` |
| **Dominion (`w=22`)** Auroria | `91` / `92` | `60` *Hycrest* (`t=3`) $\leftrightarrow$ `63` *Fort Glory* (`31978`, `t=3, L11`) | `1194c` / `1194c` | `9738` / `9739` |
| **Dominion (`w=22`)** Auroria | `84` / `85` | `62` *Gildgrass Airfield* (`t=3`) $\leftrightarrow$ `63` *Fort Glory* (`t=3`) | `1194c` / `1194c` | `9532` / `9537` |
| **Dominion (`w=22`)** Auroria | `87` / `86` | `61` *Protostar Cubig Farms* (`t=3`) $\leftrightarrow$ `63` *Fort Glory* (`t=3`) | `1194c` / `1194c` | `9540` / `9539` |

#### C. Phase-1 Settler Taxi Networks (`flags & 0x4`, `132c` per Leg) & Rapid-Transport-Only Nodes (`taxiNodeTypeEnum == 2`) `[table]`

- **Settler Taxis (`0x07EA` `0x2E` `FlightPathSettler`, `contentTier = 1 -> 132c`):**
  - **Algoroc (`w=51`):** Nodes `10..13` (`Routes 13..16`, `Splines 5532/5572, 5529/5573`, Speeder Vendors `14135, 14156, 20500, 20501`) and XAS Base/Vikoli `101..104` (`Routes 133/134`, `Splines 10914/10913`, NPCs `36242, 36243`).
  - **Celestion (`w=51`):** Nodes `71..79, 81..86` (`Routes 105..112, 115..118`, `Splines 9854, 9855, 10195, 10201, 10205, 10213, 10324, 10326, 10463..10466`, NPCs `33335, 34010, 34014, 34015, 34382, 34484, 34486, 34487`).
  - **Galeras (`w=51`):** Nodes `16, 17, 105` (`Routes 18, 137`, `Splines 4834, 10988`, NPCs `23954, 36536`).
  - **Deradune (`w=22`):** Nodes `93..100` (`Routes 127..132`, `Splines 10584..10589`, NPCs `11703, 35088, 35089, 35091`).
  - **Ellevar (`w=22`):** Nodes `65..66` (`Route 90`, `Spline 10597`) and `153..161` (`Routes 198..204`, `Splines 14661, 14663, 14666, 14668..14670, 14673`, NPCs `47783, 47788..47790`).
  - **Auroria (`w=22`):** Nodes `26..31, 33, 34, 36` (`Routes 37..42, 44, 45, 47..50, 54`, `Splines 7135, 7138, 7139, 7141..7143, 7430, 7431, 7565, 7566, 7568, 7569, 7581`, NPCs `25210..25212, 26676, 26707, 26708`) and KV Borderlands `58 -> 59` (`Route 79`, `Spline 9502`, NPC `31962` -> *Assault on Kel Voreth*).
- **Phase-1 Rapid-Transport-Only Destinations (`taxiNodeTypeEnum == 2`, auto-unlocked at `autoUnlockLevel`):**
  - **Exile (`w=51`):** Algoroc `207..211` (`L3, L4, L5, L7, L7`), Celestion `212..214` (`L5, L7, L8`), Thayd `215, 253, 264, 265` (`L10`), Galeras `216..219` (`L12, L15, L17, L17`), Whitevale `220..224` (`L20`).
  - **Dominion (`w=22`):** Deradune `228..230` (`L3, L5, L7`), Ellevar `231..233` (`L3, L7, L5`), Illium `234, 254, 262, 263` (`L10`), Auroria `235..237` (`L15, L13, L13`), Whitevale (`w=51`) `223..227` (`L20`).

---

## 7. Proven vs. Server-Only (`[unproven]`) Summary

| Topic | Proven on Client (`[code]` / `[table]` / `[lua]`) | Server-Only (`[unproven]`) |
|---|---|---|
| **Mount Catalog & Unlocks** | `CSpellManager + 0x7f0` (`Spell4Tag == 5`, `225` mounts), `GetMountList` (`FUN_140766e20`), mandatory `world + 0xAA8` (`tier = 1`) + `world + 0xA90` (`location = 4`) dual-container sync, `SpellEffectType 125` (`dataBits00 = Spell4.ID`), `Prereq Type 214`, L6–14 `500c` 2h `Provisionary` rentals (`SGL 576`), Thayd/Illium `10g` racial & Flux hoverboard vendor items, `Advanced` (`50g`, `+15%`) & `Expert` (`8p`, `+35%`) Riding Licenses. | Exact vendor inventory lists per NPC (`VendorItem` server table) beyond `Creature2` descriptions and `Item2` currency prices. |
| **Mount Bar & Summon Cast** | `ActionBarFrame` `"AbilityBookChange"` -> `SetShortcutMount` (`world + 0x7F6C`), `GCBar 26` (`FUN_14077fc00`/`14077fc70`), `DDNonCombat` -> `0x016A` (`type = 4`, slots `12..47`), `FUN_1403d8c10` -> `0x009A` cast (`1500 ms`), `Spell4Conditions` 11-bit mask (`0x3EF`: blocks `InCombat 0x002`, `Moving 0x008`, `Swimming 0x100`, `Jumping 0x200`, `Falling 0x004`, allows `Stealth 0x010`), `Prereq 16018`/`35184`, `GF 1173 = 1.0 m` water gate, toggle vs. `world + 0x6648 = 4` mount-swap deferral. | — |
| **Mount Flair & World Visuals** | `PetCustomizationLib` (`PetType 0..2`, `PetFlairType 0..7`, 0-based `MountSlot 0..3` / `HoverboardSlot 0..2`), 512-bit MSB-first `0x012E`/`0x068D` bitmap (`unlockBitIndex00/01`), `0x07ED` -> `0x012F`/`0x068B`, `Visual16` world attachments (`slot 65` hoverboard `dataBits04`, `slots 66..69` `PetFlair.itemDisplayId00/01` via `0x0262` `entries_b8` & `0x0933`). | Exact failure enum values (`0..15`) in `0x068B.result`. |
| **Speed, Combat & Auto-Dismount** | `12.8 m/s * rider.prop[191] * mount.prop[100]`, out-of-combat sprint `GF 1072 = 1.07x`, in-combat `Mount/Hoverboard Sprint` (`56476`/`56621` `1.50x`, `-25` Endurance / `250 ms`), no client `0x01AF` on `0x0908` combat entry, `ClusterTargetMini` Mount HP bar (`maxHealth > 0`) + `FloatText` + `0x0247` kind `25`, `UnitVehicle.flags & 0x400` subzone `WorldZone.flags` `0x10`/`0x100` auto-`0x01AF` (`FUN_1403c9500`), indoor capsule & non-hoverboard deep-water auto-`0x01AF`. | Exact retail mount MaxHP curve by rider level and whether mount HP depletion applies an additional brief slow/daze alongside `0x0247` kind `25` forced dismount. |
| **Client-Side Taxis & Flight** | `TaxiNode.tbl` / `TaxiRoute.tbl` schemas, `0x0262 -> 0x019B -> 0x0188` ordering, `FUN_1404ad9b0` / `FUN_1404ada70` (`autoUnlockLevel`), `FUN_1404ad310` / `FUN_1404ad660` min-copper DFS routing, `GF 952 = 132.75` & `GF 1307/1310/1323` pricing, `IsTutorialZone` (`WorldZone.flags & 0x4`), `Event_CancelTaxiVendor` `0x2F`/`0x2D` close bug -> `0x0237`, `EntityCommand` `5/16` & `6/17` flight + `0x083A` landing, Phase-1 nodes/routes/shuttles. | Authoritative server `TaxiRoute -> Spline2` table (geometrically matched to `< 26 m` in §6.4B `[candidate]`), retail `speed` (`-1.0f` vs constant) and `endpoint_flags` (`0x5` vs `0`) in `CommandPosition6`. |
