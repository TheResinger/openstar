---
title: Launch Pads, Skinned Prop Poses, Ground-Normal Alignment & SetRotation 3D Gating (STL World 382)
status: derived
date: 2026-11-22
client_functions:
  - FUN_1401afb10
  - FUN_1401b3170
  - FUN_140300fd0
  - FUN_140306eb0
  - FUN_140307280
  - FUN_1403073a0
  - FUN_140307720
  - FUN_140307830
  - FUN_14030dbb0
  - FUN_140456960
  - FUN_140458140
  - FUN_14045bf30
  - FUN_14046c300
  - FUN_14046c4d0
  - FUN_14046c6a0
  - FUN_14046c700
  - FUN_14046cdc0
  - FUN_14046e720
  - FUN_1404792b0
  - FUN_140479560
  - FUN_1404a0590
  - FUN_1404a0650
  - FUN_1404a2100
  - FUN_1405b5070
  - FUN_140608850
  - FUN_140715350
tables:
  - Creature2.tbl
  - Creature2DisplayGroupEntry.tbl
  - Creature2DisplayInfo.tbl
  - ModelBone.tbl
  - ModelSequence.tbl
  - Prerequisite.tbl
  - PrerequisiteType.tbl
  - PublicEvent.tbl
  - PublicEventObjective.tbl
  - Spell4.tbl
  - WorldLocation2.tbl
related_opcodes:
  - 0x0112
  - 0x0132
  - 0x0134
  - 0x0262
  - 0x0638
  - 0x093B
  - 0x093C
---

# Launch Pads, Skinned Prop Poses, Ground-Normal Alignment & `SetRotation` 3D Gating (Stormtalon's Lair World 382)

This document specifies how the WildStar client (`WildStar64.exe` Build 16042) poses, positions, orients, highlights, and animates skinned interactive props such as **Stormtalon's Lair (`World 382`, `PublicEvent 145`) Launch Pad `Creature2 31587` (`"e559 - Launch Pad - Event - Stormtalon"`)**, answering three questions directly from client code, tables, and `.m3`/`.dgn` assets:

1. **Posed `.m3` bounds, origin offset, `Prerequisite 11436`, and `ModelSequence` selection (`OFF` vs `ON`)** — exact floor offset `y` to send so `PRP_Quest_JumpPad_001.m3` sits flat on the floor, why unskinned conversion stretches the mesh to `73.9 m`, what `Prerequisite 11436` (`PublicEventObjective 559`) actually gates (the orange interactable rim outline & `"Activate the Launch Pad"` prompt, **not** `ModelSequence`), and which wire posture drives `AP_State0_Idle` (`1118`) vs `AP_State1_Idle` (`1120`).
2. **Ground-normal alignment & ground-height clamping** — exact unit-level (`FUN_1405b5070` `unit + 0x133c` & `unit + 0x1380`) and bone-level (`FUN_140300fd0` `bone.flags & 0x2100`) gates, proving zero `Creature2`/`Creature2DisplayInfo` columns toggle terrain tilt and proving the client **never** tilts `Creature2 31587` (`PRP_Quest_JumpPad_001.m3`) to a slope.
3. **Why `unit_kind = 10` (`Simple`) Launch Pads drew diagonally tilted & sunk** — negative proof that no missing sequence/stat/posture tilts `PRP_Quest_JumpPad_001.m3`, paired with positive machine-code proof (`FUN_1401b3170`, `FUN_1405b5070` at `0x1405b5c51..0x1405b5df5`) that `EntityCommand` `type 14` (`SetRotation`) wire order is **`{ x = yaw, y = pitch, z = roll }`**: `unit_kind = 0` (`unit + 0x133c == 1`) ignores `y` and `z`, whereas `unit_kind = 10` (`unit + 0x133c == 0`) applies `y` as **X-axis pitch**, tilting the `6.48 m` board diagonally into the sand if `yaw` is placed in `y` (`{ 0, yaw, 0 }`).

---

## 1. `Creature2 31587`, `Prerequisite 11436`, Orange Rim Highlight & Sequence Selection `[code][table]`

### 1.1 `Creature2 31587` & `Creature2DisplayInfo 26896` Schema Audit `[table]`

| Table & Row | Field | Value | Client Meaning |
|---|---|---|---|
| **`Creature2 31587`** | `description` | `"e559 - Launch Pad - Event - Stormtalon"` | Editor tag linking to `PublicEventObjective 559` `[table]`. |
| | `localizedTextIdName` | `279504` (`"Launch Pad"`) | Unit display name (`en-US.bin`) `[table]`. |
| | **`CreationTypeEnum`** | **`10` (`Simple`)** | Spawns via `0x0262` **`unit_kind = 10`** (`FUN_140095fb0`, non-mortal bitmask `0x1042ce5d12` bit `10 = 1`) `[code][table]`. |
| | `creature2DisplayGroupId` | `29072` -> entry `27617` (`weight = 1`) -> **`CDI 26896`** | Single deterministic display row; server sends **`display_info_id = 26896`** in `0x0262` `[code][table]`. |
| | `modelScale` | `1.0` | Base scale $S_{\text{base}} = 1.0 \times 1.0 = 1.0$ (`FUN_1401dab50`) `[code][table]`. |
| | `factionId` | `219` (`Neutral`) | Neutral disposition (`initial_faction_id = faction_id = 219`) `[table]`. |
| | `flags` / `uiFlags` / `activationFlags` | `78003` (`0x130B3`) / `6191` (`0x182F`) / `0` | Hides vitals, focus, level, nameplate (`0x20`), and gibs (`0x1000`) `[code][table]`. |
| | `donutDrawDistance` | `35.0` m | Overrides `GF 429` (`40.0 m`) callout distance in `FUN_140608850` `[code][table]`. |
| | `spell4IdActivate00` | `34512` (`Spell4Base 1817`) | `"Generic Quest Spell (1817) - Instant Activate + Busy - Tier 1"`, `activateSpellCastTime = 2500 ms`, `activateSpellMaxRange = 6.0 m`, prompt `279684` (`"Activate the Launch Pad"`), visual group `17609` `[table]`. |
| | **`prerequisiteIdAnimState`** | **`11436`** | Cached at `CCreatureDef + 0x9c` (`Creature2 + 0x148`); gates **interactability & orange rim outline** (`Activation 0x27`), **not** `ModelSequence` (see §1.2) `[code][table]`. |
| | `questAnimStateId` / `questAnimObjectiveIndex` | `0` / `0` | Unset (`CCreatureDef + 0xa0`, `+0xa4`) `[table]`. |
| | `prerequisiteIdPriority00..04` / `modelSequenceIdAnimationPriority00..04` | all `0` | Unset (`CCreatureDef + 0xd0`). *(Contrast always-on jump pads `Creature2 38965, 39001, 39048`, which set `modelSequenceIdAnimationPriority00 = 1120` `AP_State1_Idle` with `prerequisiteIdPriority00 = 0` `[table]`.)* |
| **`Creature2DisplayInfo 26896`** | `assetPath` | `"Art\\Prop\\Constructed\\Quest\\PRP_Quest_JumpPad_001.m3"` | Skinned 44-bone, 5-sequence, 18-visGroup prop `.m3` `[table]`. |
| | `scale` / `hitRadius` | `1.0` / `1.0` m | World hit radius $R_{\text{hit}} = 1.0\text{ m}$ `[table]`. |
| | `walkLand` / `runLand` | `3.0` / `10.0` | Unused on stationary `Simple` prop `[table]`. |
| | `groundOffsetHover` / `groundOffsetFly` | `-1.0` / `-1.0` | Sentinel (`0.0 m` hover/fly offset) `[code][table]`. |

### 1.2 What `Prerequisite 11436` (`PublicEventObjective 559`) Actually Gates `[code][table]`

Binary-wide instruction search of `WildStar64.exe` for `CCreatureDef + 0x9c` (`prerequisiteIdAnimState`), `+0xa0` (`questAnimStateId`), and `+0xa4` (`questAnimObjectiveIndex`) proves that **neither `FUN_14046c700` (`unit + 0x35d0` idle sequence override) nor `FUN_14046e720` ever reads `prerequisiteIdAnimState`** `[code]`:

1. **Evaluation into `unit + 0x1900` (`FUN_14046c4d0` & `FUN_14046c6a0`) `[code]`**:
   - Whenever quests, public events, or prerequisites update (`FUN_14046c300`), `FUN_14046c4d0` (`0x14046c4d0..0x14046c572`) evaluates `def->prerequisiteIdAnimState` (`11436`) via `CPrerequisiteManager::Check(mgr, localPlayer, thisUnit, 11436)` (`FUN_1404a2100`) and stores:
     - `*(uint32 *)(unit + 0x1900) = 1` when `Prerequisite 11436` **fails** (`ok == 0`);
     - `*(uint32 *)(unit + 0x1900) = 2` when `Prerequisite 11436` **passes** (`ok != 0`);
     - `*(uint32 *)(unit + 0x1900) = 0` when neither `prerequisiteIdAnimState` nor `questAnimStateId` is set.
   - `FUN_14046c6a0(unit)` (`0x14046c6a0`) returns **`0` ("allowed")** when `unit + 0x1900 == 2`; otherwise **`1` ("interaction & highlight suppressed")** when `uiFlags` (`unit + 0x28`) has `0x80` and none of activation slots 0x02, 0x1C..0x23, 0x59, 0x5A is active, or (without `0x80`) for a `DestructibleDoor` (kind 30) out of posture 3, else `0` `[code]` (`spec/rules/key-bindings.md` §6.10.3). For a pad (`uiFlags` 0x80) with `+0x1900 == 1` that makes it suppressed.
2. **Orange Rim Outline & Callout (`Activation 0x27` `"Interact"`, `FUN_140479560` & `FUN_1404792b0`) `[code]`**:
   - In `FUN_140479560` (`0x140479d4b`), when `def->prerequisiteIdAnimState != 0` passes (`FUN_14046c6a0(unit) == 0`) and `(unit->activationFlags_2c & 0x800) == 0`, the client enables **Activation Slot `0x27` (`39`, `"Interact"`, static descriptor `0x140c48c48`, runtime byte `unit + 0x240c = 1`)**, alongside `spell4IdActivate00 = 34512` enabling slot `0x01`/`0x32` (`"Spell"`).
   - Static descriptor `0x140c48c48` has `+0x08..+0x0a = { 1, 1, 1 }` (`bCanInteract = 1`, `bIsHighlightable = 1`, `bShowCallout = 1`). When `FUN_14046c6a0(unit) == 0`, `FUN_1404792b0` (`0x1404792b0`, `CUnit::UpdateRimHighlight`) sets **`*(uint8 *)(unit + 0x35c0) = 1`** — **drawing the persistent orange interactable rim outline seen on the unactivated pad in `stl20.mp4` 9:26–9:29** — and `FUN_140608850` shows the interaction callout within `35.0 m` `[code][table]`.
   - Conversely, when `Prerequisite 11436` **fails** (either `PublicEventObjective 559` has not started yet, or this pad has already been activated!), `unit + 0x1900 == 1` (`FUN_14046c6a0 == 1`) **clears `unit + 0x35c0 = 0` and suppresses F-key/click activation**, removing the orange outline once the pad is turned on `[code]`.
3. **Exact Clauses of `Prerequisite 11436` (`PublicEventObjective 559` + `0x0262.quest_objective_bit_index`) `[code][table]`**:
   - **`PublicEventObjective 559`** (`PublicEvent 145` Stormtalon's Lair): `publicEventObjectiveFlags = 516` (`0x204` = `IsOptional | IsHidden`), `publicEventObjectiveTypeEnum = 4` (SWAR-popcounted 32-bit checklist; see [public-events.md](public-events.md)), `count = 2` (the two Launch Pads), `objectId = 3679`, `worldLocation2Id = 20747` `(-259.475, 0.310, 137.177, r = 80.0)`, text `235294` (`"Activate the Launch Pads to reach hidden areas!"`) / `235295` (`"Reach hidden areas with the Launch Pads!"`) `[table]`.
   - **`Prerequisite 11436`** (`flags = 0`, logical **AND** of 2 clauses in `FUN_1404a2100`):
     - **Clause 1 (`prerequisiteTypeId01 = 118` / `0x76`, `prerequisiteComparisonId01 = 1` `==`, `objectId01 = 559`, `value01 = 1`)**: calls `FUN_1404a0590` (`vt[+0x540]`, failure string `175855` `"Public event objective requirement not met"`), which looks up `PublicEventObjective 559` in `g_PublicEventMgr` (`DAT_140c65980`) and requires **`peo->GetStatus() == 1` (`Active`)** (sent via [0x0112 PublicEventJoin](../protocol/0x0112-PublicEventJoin.md), [0x0132 PublicEventObjectiveSnapshot](../protocol/0x0132-PublicEventObjectiveSnapshot.md), or [0x0134 PublicEventObjectiveStateUpdate](../protocol/0x0134-PublicEventObjectiveStateUpdate.md)) `[code][table]`.
     - **Clause 0 (`prerequisiteTypeId00 = 119` / `0x77`, `prerequisiteComparisonId00 = 2` `!=`, `objectId00 = 559`, `value00 = 0`)**: calls `FUN_1404a0650` (`vt[+0x548]`, failure string `175856` `"Public event objective object requirement not met"`). Inside `FUN_1404a2100` (`case 0x77`), the client passes **`thisUnit` (`Creature2 31587`)** as `param_2`! `FUN_1404a0650` checks `*(int32 *)(unit + 0x35f8)` (`0x0262` `quest_objective_bit_index`, `0..31`) against `PEO 559`'s active checklist bitmask (`uVar2 = 1` if bit `(1u << bit_index)` is set in `PEO 559`'s `current` mask, `0` if clear or `bit_index < 0`), and under `cmp == 2` (`!=` inverted against `value = 0`, i.e. `uVar2 == 0` at `0x1404a26df`) returns **`true` iff this pad's checklist bit is `0` (not yet activated)** `[code][table]`!
   - **Mandatory `quest_objective_bit_index` Rule `[code]`**: Spawn `s0000330` and `s0000331` with distinct **`quest_objective_bit_index = 0` and `1`** (not `-1`) in `0x0262` (or update via [0x093B UnitAuxiliaryValueUpdate](../protocol/0x093B-UnitAuxiliaryValueUpdate.md)). If `quest_objective_bit_index == -1`, `FUN_1404a0650` always sets `uVar2 = 0`, leaving an activated pad's orange outline stuck on until **both** pads finish `PEO 559` (`status = 2`) `[code]`.

### 1.3 Which `ModelSequence` Plays for `OFF` vs `ON` (`FUN_14046e720` & `FUN_14045bf30`) `[code][table]`

Because `FUN_14046c700(unit)` returns `0` on `Creature2 31587` (`unit + 0x35d0 = 0`), `FUN_14046e720` selects the pad's `ModelSequence.tbl` ID **solely from wire posture (`unit + 0x1b8`)** set at spawn by `0x0262.entries_88` (`stat_id = 12`, tag `0`) and transitioned live by [0x093C UnitPostureStateUpdate](../protocol/0x093C-UnitPostureStateUpdate.md) (`FUN_14045bf30`) `[code][table]`:

| Pad Logical State | Wire Posture (`0x0262` `stat_id = 12` / `0x093C.state_enum`) | One-Shot Transition (`prev -> cur`) | Looping `ModelSequence` | `.m3` Timeline Window | Visual State in `PRP_Quest_JumpPad_001.m3` |
|---|---:|---|---|---|---|
| **Unactivated (`OFF`, canonical)** | **`3` (`AP_State0`)** | `1112` (`AP_State1_State0`, from `4`) | **`1118` (`AP_State0_Idle`)** | `[43333 .. 43367 ms]` | Front runway `Bone[43]` retracted (`s0.z = 0.0080`, `t0.z = -2.0241`); all 16 energy/ring visGroups (`VG[2..17]`) hidden (`alpha = 0`) `[code]`. |
| *(Unactivated fallback if `stat_id = 12` omitted)* | `0` (`Stand`) | *(none -> snaps directly to `1120` on `0 -> 4`!)* | **`150` (`Default_Stand`)** | `[40000 .. 40033 ms]` | **Identical posed geometry & `alpha = 0` VFX to `1118`**, but `0 -> 4` skips the 3.0 s `1109` power-up animation! Always seed `stat_id = 12, value = 3` at spawn `[code]`. |
| **Powering On (`OFF -> ON`)** | `3 -> 4` (`0x093C` `state_enum = 4`) | **`1109` (`AP_State0_State1`)** | advances to `1120` | `[33333 .. 36333 ms]` (`3.0 s`) | `Bone[43]` deploys front runway to `Z = +3.0211 m`; `VG[2..17]` flicker/ramp `alpha` from `0` to `191..255` `[code]`. |
| **Activated (`ON`, ready to launch)** | **`4` (`AP_State1`)** | `1109` (`AP_State0_State1`, from `3`) | **`1120` (`AP_State1_Idle`)** | `[0 .. 10000 ms]` (`10.0 s` loop) | Front runway deployed (`Z = [-3.4610, +3.0211]`); green/cyan ground grid (`VG[2..5]`) & 3 rising energy rings (`VG[6..17]`, `Bones[16, 23, 33]`) pulsing up to `Y = +3.2231 m` `[code]`. |

---

## 2. Exact Posed Bounds, Skinning Math & Floor Offset `y` (`PRP_Quest_JumpPad_001.m3`) `[code]`

### 2.1 Why Offline Unskinned Conversion Stretches `PRP_Quest_JumpPad_001.m3` to `73.9 m` `[code]`

`PRP_Quest_JumpPad_001.m3` (`LDOM` v100, `259,280` B; `Mesh[0]`: `3,021` vertices, `v_stride = 34`, `v_flags = 0x035f`, `17` submeshes, `24`-bone skinning palette at `hdr + 0x1b0`) uses **1-bone rigid skinning** (`submesh.dw[5] & 0xffff == 1`: `f32[3]` position at `+0..11`, packed tangent/normal/bitangent at `+12..17`, **`u8` palette index at `+18` with implicit weight `1.0`**, RGBA vertex color `[128,128,128,255]` at `+22..25`, UV0/UV1 at `+26..33`) `[code]`.

In `FUN_140300fd0` (`0x140302680..0x140303b00`), each bone `i`'s skinning matrix is **`skin_m[i] = inv_bind_m[i] * world_m[i]`** (`bone + 0x110` $\times$ `runtime_bone + 0x120`, row-vector convention `v_posed = v_raw * skin_m[i]`) `[code]`:
- Several submeshes (`SM[0]` on `Bone[43]`, `SM[2]` on `Bone[4]`, `SM[4]` on `Bones[6, 11]`, `SM[5..7]` on `Bones[13..15]`) were authored in overscaled bind space spanning **`X = [-33.7255, +70.2071]`, `Y = [-0.9223, +4.5433]`, `Z = [-73.1917, +6.2537]`** (`73.9 m` long!).
- In the real client (`FUN_140300fd0`), `inv_bind_m` on `Bones[4, 6, 11]` (`scale = (0.2832, 0.1915, 0.2832)`, `trans = (0, +0.1089, +18.4064)`) and `world_m` on `Bone[43]` compress every vertex into the exact `6.16 m x 1.11 m x 6.48 m` pad! Any offline `.m3` converter that drops `inv_bind_m` / `Bone[43]` produces a `73.9 m`-long, `5.47 m`-tall distorted plank (explaining why `y = nav_floor + 2.2 m` was guessed from `4.54 m / 2`) `[code]`.

### 2.2 Exact Posed Model-Space Bounds & Vertical Profile (`S_world = 1.0`) `[code]`

Evaluating `FUN_140300fd0` across all `44` bones and `3,021` vertices matches Carbine's authored `.m3` header bounds (`hdr + 0x390` and `hdr + 0x4b0`) and per-sequence AABBs (`m3_seq + 0x20..0x3c`) to `0.0002 m` `[code]`:

| Component / State | `X` Range (m) | `Y` Range (m) | `Z` Range (m) | Dimensions (`W x H x L`) & Notes |
|---|---|---|---|---|
| **Solid emitter base `SM[1]` (`Bone[0]`, always visible)** | `[-3.0807, +3.0807]` | **`[-0.5541, +0.5541]`** | `[-3.4610, +0.6847]` | `6.1614 x 1.1082 x 4.1457 m`. Main `-Z` housing & pad body (`PRP_Quest_JumpPad_001_Color.tex`) `[code]`. |
| **Deployable front runway `SM[0]` (`Bone[43]`) — `OFF` (`1118` / `150`)** | `[-2.6252, +2.6252]` | `[+0.0675, +0.0684]` | `[-2.6104, -2.4593]` | Retracted inside `SM[1]` when `OFF` (`40000..43367 ms`) `[code]`. |
| **Deployable front runway `SM[0]` (`Bone[43]`) — `ON` (`1120` / `1109`)** | `[-2.6252, +2.6252]` | **`[+0.0675, +0.0684]`** | **`[-2.3217, +3.0211]`** | Deployed forward along `+Z` when `ON` (`0..39667 ms`); total solid pad length becomes `6.4821 m` (`hdr + 0x4b0`) `[code]`. |
| **Ground glow planes `SM[2, 4..7]` (`VG[2, 4, 5]`, `ON` only)** | `[-2.6255, +2.6255]` | `[-0.0688, +0.0802]` | `[-2.3242, +3.0211]` | `alpha = 0` when `OFF`; glowing green tech-square runway decals flush with `+0.0684 m` deck when `ON` `[code]`. |
| **Back `-Z` emitter cone `SM[3]` (`VG[3]`, `ON` only)** | `[-0.9527, +0.9527]` | `[+0.5055, +1.2755]` | `[-2.5719, -0.7203]` | `alpha = 0` when `OFF`; sits atop `-Z` emitter housing when `ON` `[code]`. |
| **3 rising energy rings `SM[8..16]` (`VG[6..17]`, `ON` only)** | `[-0.5489, +0.5489]` | **`[+0.8593, +3.2231]`** | `[-1.6952, -1.5942]` | `alpha = 0` when `OFF`; oscillate upward on `Bones[16, 23, 33]` above `-Z` pad core during `Seq 1120` (`hdr + 0x390`) `[code]`. |

**Vertical Landmarks Relative to Model Origin `(0, 0, 0)` (Identical in `OFF` `1118`/`150` and `ON` `1120`!) `[code]`:**
- **Underside bottom face (`y_min`)**: **`-0.5541 m`** (`181` bottom vertices in `[-0.5541, -0.3080]`, median `-0.4445 m`).
- **Model origin**: **`0.0000 m`** (`+0.5541 m` above bottom face).
- **Flat walking / runway deck (`y_deck`)**: **`+0.0684 m`** (`+0.6225 m` above bottom face).
- **Raised `-Z` emitter housing crest (`y_rim`)**: **`+0.5541 m`** (`+1.1082 m` above bottom face).

### 2.3 Normative `y` to Send in `0x0262` (`SetPosition`) `[code]`

Because **`unit_kind = 10` (`Simple`) sets `unit + 0x133c = 0`** in `FUN_1405b5070` (`0x1405b523d`, see §3.1), **the client performs zero terrain raycasting or ground-height clamping on `Creature2 31587`** (`unit + 0x1324` is forced to `0.0f` at `0x1405b5646`) — the model origin renders at the **exact** `SetPosition.y` sent by the server `[code]`:

1. **Exact Flat-Floor Tangent Formula**:
   $$y_{\text{send}} = y_{\text{floor}} + 0.5541\text{ m}$$
   places `y_min = -0.5541 m` flush on a flat floor $y_{\text{floor}}$ (with the flat runway surface at $y_{\text{floor}} + 0.6225\text{ m}$ and `-Z` housing rim at $y_{\text{floor}} + 1.1082\text{ m}$) `[code]`.
2. **Uneven Sand / Rock Floor Bedding (Stormtalon's Lair `World 382`)**:
   On gently sloped cave sand where a `6.16 m x 6.48 m` rigid slab would otherwise show a gap under its downhill edge, send:
   $$y_{\text{send}} \in \big[\,y_{\text{floor}} + 0.35\text{ m},\; y_{\text{floor}} + 0.5541\text{ m}\,\big]$$
   so the bevelled lower skirt (`[-0.5541, -0.3080]`) beds cleanly into the sand while keeping the `+0.0684 m` deck and `+0.5541 m` rim proud of the ground (matching `stl20.mp4` 9:26–9:29). **Remove the `+2.2 m` guess** (which is `+1.65 m` too high above a true floor) `[code]`.
3. **Stormtalon's Lair (`World 382`) Cave Floor Reference at `s0000330` & `s0000331` `[table][code]`**:
   Both `s0000330 (-233, y, 153)` and `s0000331 (-232, y, 74)` lie inside the subterranean `.i3` cave mesh `STR_Micro_Earthrender_000.i3` (where outer `.area` terrain `EthnDunon.3f40.area` is cut out). Surrounding lower-floor `.3.dgn`/`.5.dgn` props (`cid 4037` at `(-235.56, -32.55, 145.96)`, `cid 4480` at `(-240.95, -31.97, 142.21)`, `cid 4433` at `(-233.26, -31.51, 78.63)`) and jump-pad `WorldLocation2` rows (`48771` `(-222.27, -31.59, 135.35)`, `48772` `(-216.94, -31.45, 85.94)`) place the sandy cave floor at **$y_{\text{floor}} \approx -31.5\text{ to }-32.6\text{ m}$** (whereas the hidden upper destination ledge sits ~46 m above at $y \approx +14.15\text{ m}$, e.g. `cid 7488` `(-233.45, +14.15, 74.90)`). Verify that `nav_floor` at `(-233, 153)` and `(-232, 74)` resolves to this `~ -31.5 .. -32.6 m` `.i3` cave floor rather than an underlying chasm or upper ledge `[table][code]`.

### 2.4 Comparison Across All Shipped Jump Pad `.m3` Assets `[code][table]`

| `.m3` Asset | `CDI` Examples | Authored Solid Bounds (`hdr + 0x4b0`) | Geometry Type |
|---|---|---|---|
| **`PRP_Quest_JumpPad_001.m3`** | **`26896` (`Creature2 31587` STL)**, `31325` (`"Jump Pad"`) | `(-3.0807, -0.5541, -3.4610) .. (+3.0807, +0.5541, +3.0211)` | **Flat horizontal pad** (`y_min = -0.5541 m`, vertical launch rings) `[code][table]`. |
| `PRP_Quest_JumpPad_002.m3` | `31331`, `33818` (`"Jump Pad 45"` / `"Jump Pad Angle"`) | `(-3.1580, -0.4587, -0.3627) .. (+3.1580, +3.1192, +5.2650)` | **Authored 45° angled ramp** (`SM[1]` rises to `Y = +2.20 m`, `SM[0]` to `Y = +3.12 m`; **not** used by `Creature2 31587`) `[code][table]`. |
| `PRP_Quest_JumpPad_003.m3` | `31329` (`"Jump Pad Delux"`) | `(-3.0807, -0.5541, -3.4610) .. (+3.0807, +0.5541, +3.0211)` | **Flat horizontal pad** (`y_min = -0.5541 m`, forward-stepped rings) `[code][table]`. |
| `PRP_Racing_JumpPad_002.m3` | `35761` | `(-3.1580, -0.4587, -2.8627) .. (+3.1580, +3.1192, +2.7264)` | Angled racing booster ramp (`y_min = -0.4587 m`) `[code][table]`. |

---

## 3. Ground-Normal Alignment & Ground-Height Clamping Rules `[code][table]`

### 3.1 Zero `Creature2` / `Creature2DisplayInfo` Columns Toggle Ground-Normal Tilt `[code][table]`

Exhaustive audit of `CCreatureDataManager` (`FUN_1404852b0`), `ActorDesc` (`FUN_1401dab50`), `FUN_1405b5070`, and `FUN_140300fd0` proves **no column or flag bit in `Creature2.tbl` or `Creature2DisplayInfo.tbl` turns ground-normal alignment on or off** `[code][table]`. Instead, terrain alignment is governed solely by **wire `unit_kind` + `.m3` sequence `groundAlignMode` (`m3_seq + 0x04`)** at the unit level, and **`.m3` `bone.flags & 0x2100`** at the bone level `[code]`:

### 3.2 Unit-Level Gate (`FUN_1405b5070`: `unit + 0x133c` & `unit + 0x1380`) `[code]`

1. **`unit + 0x133c` (`bIsUprightGroundUnit`, computed at `0x1405b523d..0x1405b52cf` via jump table `0x1405b8274`) `[code]`**:
   - **`unit + 0x133c = 1`** **ONLY** when:
     - `unit_kind == 27` (`Scanner`), **OR**
     - `unit_kind` is in **`{ 0 (NonPlayer), 3 (Vehicle), 5 (Harvest), 6 (Corpse), 7 (Mount), 20 (Player), 23 (Ghost), 24 (Pet), 25 (EsperPet) }`** AND `mode` (`unit + 0x1088`) is `0` (`Land`) or (`mode == 2` `Hover` with `UnitVehicle.vehicleTypeEnum != 6`).
   - **`unit + 0x133c = 0` UNCONDITIONALLY** for **`unit_kind = 10` (`Simple` — `Creature2 31587` Launch Pad!)**, `1` (`Chest`), `2` (`Destructible`), `4` (`Door`), `8` (`Collectible`), `9` (`Taxi`), `11` (`Platform`), `12` (`Mailbox`), `13` (`Turret`), `14` (`InstancePortal`), `15..19`, `21..22`, `26`, `28..36` (`SimpleCollidable`, etc.) `[code]`.
   - When **`unit + 0x133c == 0`**, `FUN_1405b5070`:
     1. **Skips terrain raycasting & ground-height clamping (`0x1405b54c1 -> 0x1405b5646`)**: `unit + 0x1324 = 0.0f` (`wire_pos.y` is used verbatim; contrast `unit + 0x133c == 1` with `SetState` `0x100` `Grounded`, which clamps `unit + 0x1324` downward by up to **`-2.0 m` (`DAT_140b7a260` at `0x1405b558a`)** onto terrain!).
     2. **Applies full 3D `(yaw, pitch, roll)` `SetRotation` (`0x1405b5c51 -> 0x1405b5cbc`)** instead of yaw-only (`0x1405b5c53`; see §4.2).
     3. **Skips unit-level terrain-normal tilt (`0x1405b798b`)** `[code]`.
2. **`unit + 0x1380` (`.m3` Sequence `groundAlignMode`, `*(uint16 *)(m3_seq + 0x04)`) `[code]`**:
   - Copied from `.m3` sequence header `+0x04` into `seq_desc + 0x10` (`FUN_14030dbb0`) and into `unit + 0x1380` (`FUN_14046cdc0` at `0x14046dc18`):
     - **`0` or `1`**: **No terrain-normal tilt** (unit remains upright along world `+Y`).
     - **`2`**: **Pitch-along-facing slope align** (tilts forward/back along terrain slope; used on quadruped walk/run clips).
     - **`3`**: **Full 2-axis terrain-normal align** (`unit + 0x1740` normal slerp at `0x1405b75f0..0x1405b7a50`).
   - All 5 sequences (`150, 1109, 1112, 1118, 1120`) in `PRP_Quest_JumpPad_001.m3` (and `002.m3` / `003.m3`) have **`m3_seq[+0x04] = 1`** `[code]`. Thus even if spawned as `unit_kind = 0`, unit-level slope tilt is **OFF**!

### 3.3 Bone-Level Terrain Alignment (`FUN_140300fd0`: `bone.flags & 0x2100`) `[code]`

In `FUN_140300fd0` (`0x1403036ac..0x140303a21`), each `.m3` bone's `uint16 flags` (`bone + 0x02`) supports two terrain-conforming bits via `CWorld::vt[+0x1b8]` (`scene + 0x1e8`):
- **`0x0100`**: snaps the bone's world `Y` translation to terrain height at its pivot (`bone + 0x150`).
- **`0x2000`**: rotates the bone's basis vectors to align with the terrain surface normal.

Across all `44` bones of `PRP_Quest_JumpPad_001.m3`, **`Bone[0].flags = 0x1000` and `Bone[1..43].flags = 0x0000` — `(bone.flags & 0x2100) == 0` on every bone** `[code]`. **Conclusion**: The client **never** tilts `PRP_Quest_JumpPad_001.m3` to terrain normals at either the unit or bone level `[code]`.

---

## 4. Root Cause of the Diagonal Tilt: Missing-State Proof vs. `SetRotation` `{ yaw, pitch, roll }` `[code]`

### 4.1 Negative Proof: No Missing State, Stat, or Posture Tilts `PRP_Quest_JumpPad_001.m3` `[code]`

Every bone (`Bone[0..43]`) in `PRP_Quest_JumpPad_001.m3` has **`R = 0/0` (zero rotation keyframes)** and axis-aligned `inv_bind_m` matrices across the entire `0 .. 43,367 ms` timeline `[code]`:
- Omitting `entries_88` `stat_id = 12` (`posture = 0` -> `Seq 150` `Default_Stand`), omitting `SetState` (`unit + 0x1070 = 0`), omitting `SetMode` (`unit + 0x1088 = 0`), omitting `quest_objective_bit_index`, or failing `Prerequisite 11436` renders the pad **100% horizontal** (`Y = [-0.5541, +0.5541]`) — never diagonal `[code]`.

### 4.2 Positive Proof: `SetRotation` (`type 14`) Wire Order Is `{ x = yaw, y = pitch, z = roll }` (`FUN_1401b3170` & `FUN_1405b5070`) `[code]`

Disassembly of **`FUN_1401b3170`** (`0x1401b3170..0x1401b324b`, which builds `EntityCommand` `type 14` `SetRotation` from a unit's 3D facing vector `dir = {dx, dy, dz}`) and **`FUN_1405b5070`** (`0x1405b5c51..0x1405b5df5`, which consumes `RSI = unit + 0x10a0 = { x, y, z }`) establishes the exact wire component order of `CommandVector` in `SetRotation` (`type 14`) and `SetRotationKeys` (`type 15`) `[code]`:

| `CommandVector` Field | Offset in `unit + 0x10a0` | Producer (`FUN_1401b3170`) | Consumer when `unit + 0x133c == 1` (`unit_kind = 0, 20, ...` @ `0x1405b5c53`) | Consumer when `unit + 0x133c == 0` (`unit_kind = 10 Simple`, `4 Door`, `11 Platform`, ... @ `0x1405b5cbc`) |
|---|---|---|---|---|
| **`x` (float `#0`)** | `RSI + 0x00` | **`atan2f(-dir.x, -dir.z)` = `yaw`** (`0` faces `-Z`) (`0x1401b31f8 -> [rbx+0x00]`) `[code]` | **Used as `yaw`** (`cos x`, `sin x` around `+Y` axis) `[code]` | **Used as `yaw`** (`XMM8 = [RSI+0x00]`, Y-axis half-angle at `0x1405b5d12`) `[code]` |
| **`y` (float `#1`)** | `RSI + 0x04` | **`asinf(clamp(dir.y, -1, 1))` = `pitch`** (`0x1401b321e -> [rbx+0x04]`) `[code]` | **IGNORED (`0.0` forced)** `[code]` | **Used as `pitch`!** (`XMM7 = [RSI+0x04]`, **X-axis** half-angle at `0x1405b5d08`) `[code]` |
| **`z` (float `#2`)** | `RSI + 0x08` | **`0.0f` = `roll`** (`0x1401b3230 -> [rbx+0x08]`) `[code]` | **IGNORED (`0.0` forced)** `[code]` | **Used as `roll`!** (`XMM6 = [RSI+0x08]`, **Z-axis** half-angle at `0x1405b5d0d`) `[code]` |

**Why This Tilts `Creature2 31587` (`unit_kind = 10`) Diagonally Into the Sand With the Yellow Light End Up `[code]`:**
1. Earlier, [locomotion.md](locomotion.md) §6.1 had an erratum listing `SetRotation` as `pitch = 0, yaw, roll = 0` (`{ 0.0f, yaw, 0.0f }`).
2. On **`unit_kind = 0` (`NonPlayer`)** and **`unit_kind = 20` (`Player`)**, `unit + 0x133c == 1` **ignores `y` and `z`**, so `{ 0.0f, yaw, 0.0f }` left every ordinary creature flat and upright!
3. On **`Creature2 31587` (`unit_kind = 10` `"Simple"`)**, **`unit + 0x133c == 0`**, so `0x1405b5d08` applies **`y` as X-axis pitch** (`y' = y cos(pitch) - z sin(pitch)`):
   - A non-zero angle in `y` pitches the `6.48 m`-long board (`Z = [-3.4610, +3.0211]`) diagonally around its lateral `X` axis!
   - When `y > 0` (e.g. `+0.7 .. +1.2 rad`), the `+Z` runway (`z = +3.02 m`) plunges **downward** (`y' ≈ -2.0 .. -2.8 m`, burying most of the board under the sand), while the `-Z` emitter housing (`z = -3.46 m`, carrying the yellow/amber light strip) pitches **upward** (`y' ≈ +2.2 .. +3.2 m`) into the air!
   - *(Similarly, if a spawn converter extracted Euler angles in `(pitch, yaw, roll)` order or passed quaternion components into `{x, y, z}`, `y` and `z` tilt `unit_kind = 10` props while leaving `unit_kind = 0` mobs upright.)*

---

## 5. Normative Server Spawn & Activation Contract (`Creature2 31587` in World `382`) `[code][table]`

### 5.1 Initial Spawn (`0x0262 RegisterWorldUnit`) for `s0000330` & `s0000331` `[code][table]`

- **`unit_kind`**: **`10`** (`Simple`, `FUN_140095fb0`):
  - `creature_record_id = 31587`
  - **`quest_objective_bit_index = 0`** on `s0000330` and **`1`** on `s0000331` (required by `Prerequisite 11436` clause `Type 119` `FUN_1404a0650` so each pad's orange outline clears independently on activation!) `[code][table]`.
- **`display_info_id`**: **`26896`** (`PRP_Quest_JumpPad_001.m3`), `outfit_info_id = 0` `[table]`.
- **`faction_id` / `initial_faction_id`**: **`219` / `219`** (`Neutral`) `[table]`.
- **`entries_88` (`count_81 >= 1`)**:
  - **`{ stat_id = 12, tag = 0, value = 3 }`** while unactivated (`OFF` -> `Seq 1118` `AP_State0_Idle`), or **`value = 4`** if spawning already activated (`ON` -> `Seq 1120` `AP_State1_Idle`) `[code][table]`.
- **`entries_98` (`EntityCommand[]`)**:
  1. `SetTime` (`type 0`): `spawn_server_time_ms` `[code]`.
  2. **`SetPosition` (`type 2`)**: `{ x, y = y_floor + 0.5541f /* or +0.35..+0.5541f on uneven sand */, z }`, **`blend = 0`** (where the `.i3` cave sand floor at `(-233, 153)` and `(-232, 74)` is around `y_floor ≈ -31.5 .. -32.6 m`, **not** `+2.2 m` above it) `[code][table]`.
  3. **`SetRotation` (`type 14`)**: **`{ x = yaw_radians, y = 0.0f, z = 0.0f }`**, **`blend = 0`** (**`x` is yaw; `y` and `z` MUST be `0.0f` so `unit_kind = 10` lies flat!** Note `yaw = 0` points the `-Z` emitter housing North/`-Z` and deploys the `+Z` runway South/`+Z`) `[code]`.

### 5.2 Public Event & Activation Transition (`PEO 559` + `0x093C`) `[code][table]`

1. **Make Pads Interactable & Orange-Outlined**: Activate hidden/optional **`PublicEventObjective 559`** (`status = 1`, `current = 0`, `required = 2`) in `PublicEvent 145` via [0x0112 PublicEventJoin](../protocol/0x0112-PublicEventJoin.md) / [0x0132 PublicEventObjectiveSnapshot](../protocol/0x0132-PublicEventObjectiveSnapshot.md) / [0x0134 PublicEventObjectiveStateUpdate](../protocol/0x0134-PublicEventObjectiveStateUpdate.md). Both clauses of `Prerequisite 11436` now pass (`unit + 0x1900 = 2`), turning **ON** the orange rim outline (`unit + 0x35c0 = 1`) and `"Activate the Launch Pad"` (`Spell 34512`, `2500 ms` cast, `6.0 m` range) `[code][table]`.
2. **On Player Completing `Spell 34512` on Pad `i` (`i` in `{0, 1}`)**:
   - Broadcast **[0x093C UnitPostureStateUpdate](../protocol/0x093C-UnitPostureStateUpdate.md)** `{ unit_id = pad_unit_id, state_enum = 4 }` -> plays **`1109` (`AP_State0_State1`, 3.0 s)** then loops **`1120` (`AP_State1_Idle`)** (deploying `Bone[43]` runway and lighting up `VG[2..17]` rising green/cyan energy rings) `[code][table]`.
   - Set bit `(1 << i)` in `PEO 559`'s checklist bitmask via **`0x0134 PublicEventObjectiveStateUpdate`** (and `status = 2` once mask `== 0x3`) -> `Prerequisite 11436` flips to `false` on pad `i`, clearing its orange outline and preventing re-activation `[code][table]`.
   - Enable the server proximity launch trigger on pad `i` (e.g. `Spell4 43731` / `43732` `"Jump Pad to Target"` toward the upper hidden ledge `y ≈ +14.15 m` `[candidate][table]`).

---

## 6. Proven vs. Server-Only (`[unproven]`) Summary

| Topic | Client-Proven (`[code]` / `[table]`) | Server-Only (`[unproven]`) |
|---|---|---|
| **Posed `.m3` bounds & floor offset `y`** | `PRP_Quest_JumpPad_001.m3` posed solid base `(-3.0807, -0.5541, -3.4610) .. (+3.0807, +0.5541, +3.0211)` (`ON` `1120`) / `.. (+3.0807, +0.5541, +0.6847)` (`OFF` `1118`/`150`); bottom `-0.5541 m`, flat deck `+0.0684 m`, active rings `+3.2231 m`; zero client Y-clamp on `unit_kind = 10` (`y_send = y_floor + 0.5541 m`, or `+0.35..+0.5541 m` bedded in sand) `[code]`. | Exact retail `SetPosition` `(x, y, z, yaw)` floats of `s0000330` and `s0000331` in Carbine's server spawn DB `[unproven]`. |
| **`Prerequisite 11436` & `OFF`/`ON` sequences** | `Prerequisite 11436` (`Type 118` `PEO 559 == Active` AND `Type 119` `unit+0x35f8` checklist bit clear) gates `unit + 0x1900` -> `Activation 0x27` (`unit + 0x35c0 = 1` orange outline & interactability), **not** `ModelSequence`; wire posture `3` (`1118`) -> `4` (`1109 -> 1120`) drives `OFF`/`ON` animations `[code][table]`. | Exact retail Ravel trigger timing when `PEO 559` transitions to `Active (1)` upon entering the canyon `[unproven]`. |
| **Ground-normal tilt & diagonal pose root cause** | Zero `Creature2`/`CDI` tilt flags; `unit_kind = 10` forces `unit + 0x133c = 0`, `.m3` `m3_seq[+0x04] = 1` across all 5 sequences, `(bone.flags & 0x2100) == 0` across all 44 bones, and zero tilted keyframes exist; `SetRotation` (`type 14`) wire order is **`{ x = yaw, y = pitch, z = roll }`** (`FUN_1401b3170`), so non-zero `y` pitches `unit_kind = 10` props around `X` `[code]`. | Exact launch arc spell (`Spell4 43731`/`43732` vs custom `SetPositionBallistic` `0x0638`) fired when a player steps onto an active STL Launch Pad `[unproven]`. |
