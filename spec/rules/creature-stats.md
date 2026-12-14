---
title: Creature Stat Synthesis by Level, Archetype, Difficulty, Tier, and Resist
status: derived
date: 2026-11-19
client_functions:
  - FUN_1401f9bd0
  - FUN_1401f9c20
  - FUN_140456960
  - FUN_1404584b0
  - FUN_1404585c0
  - FUN_140462930
  - FUN_140462980
  - FUN_1404825a0
  - FUN_140482ea0
  - FUN_1404835c0
  - FUN_1404cd230
  - FUN_140566d40
tables:
  - Creature2.tbl
  - CreatureLevel.tbl
  - Creature2ArcheType.tbl
  - Creature2Difficulty.tbl
  - Creature2Tier.tbl
  - Creature2OverrideProperties.tbl
  - Creature2Resist.tbl
  - UnitProperty2.tbl
  - GameFormula.tbl
  - Spell4Effects.tbl
---

# Creature Stat Synthesis by Level, Archetype, Difficulty, Tier, and Resist

Unlike many MMOs where non-player stats exist only on the server, the WildStar client **synthesizes all 197 `UnitProperty2` base values locally** when a creature `CUnit` registers (`FUN_1404584b0` and `FUN_1404585c0`), and only applies wire `UnitPropertyValue` entries from [0x0262-RegisterWorldUnit.md](../protocol/0x0262-RegisterWorldUnit.md) and [0x093A-UnitProperties.md](../protocol/0x093A-UnitProperties.md) on top of that baseline.

If the server's creature stat calculation diverges from `FUN_1404585c0` without sending explicit `0x0262` / `0x093A` overrides, client tooltips, target frames, shield/interrupt-armor displays, and client-predicted values will disagree with the server.

---

## 1. The 4-Step `CUnit` Property Synthesis Algorithm `[code][table]`

`FUN_1404584b0(unit, creature2Id, overridesPtr, overridesCount)` (`0x1404584b0..0x1404585b5`) resolves `CCreatureDef = FUN_1404835c0(DAT_140c65918, creature2Id)` and iterates `propId` from `0` to `196` (`< 0xc5`):
- If `CCreatureDef == NULL` (e.g., `Player` `unit_kind == 20`, `Ghost` `unit_kind == 23` passing `creature2Id = 0`) **or** `unit_kind == 24` (`0x18`, `"Pet"`), `FUN_1404584b0` initializes `fBase = fValue = UnitProperty2[propId].defaultValue` (`1.0` on `prop[0..4, 7, 40]`, `0.0` on `prop[35, 36]`) `[code][table]`.
- For all other `Creature2`-backed units (`NonPlayer` `0`, `Vehicle` `3`, `Esper Pet` `25`, etc.), `FUN_1404584b0` calls `FUN_1404585c0(unit, creatureDef, propId)` (`0x1404585c0..0x1404586d6`) to compute baseline `fBase` (`unit + 0x5c0 + propId * 8`) and initial `fValue` (`unit + 0x5c4 + propId * 8`) `[code]`.

**When it runs `[code]`**: `FUN_1404584b0`'s only caller is the unit-creation routine `FUN_140456960` (called from the 0x0262 handler `FUN_1403d9760` and from `FUN_14047f770`), right after the 0x0262 stat list (`FUN_140458140`), so the unit's level is already set. Nothing calls it on a later level change. The creature id is the kind body's `creature_record_id` (`param_2[2]`) for every kind that carries one; kinds 15, 20, 22 and 23 pass 0 and get the defaults.

For a creature referencing `Creature2.tbl` row `C` at effective level $L$ (`unit + 0x3c`, the scaled level, when non-zero, else `unit + 0x38`), `FUN_1404585c0` resolves `propId` in strict precedence order. **$L$ is not clamped `[code]`**: `FUN_1401f9c20(L)` is a plain row lookup, and when `CreatureLevel` has no row for $L$ (level 0, or past the table) the property keeps `UnitProperty2.defaultValue` with no multipliers. A `propId` with no `UnitProperty2` row is 0.

### Step 1: Per-Creature Property Override (`Creature2OverrideProperties.tbl`, `FUN_140482ea0` & `FUN_1404825a0`) `[code][table]`
`Creature2OverrideProperties.tbl` has schema `{ ID (+0x00), creature2Id (+0x04), unitPropertyIndex (+0x08), unitPropertyValue (+0x0c) }`, where **`ID` is a sequential row key (`1..N`), NOT a composite key** `[table]`:
- At client startup, `FUN_140482ea0` iterates every row of `Creature2OverrideProperties.tbl` and inserts it into the runtime hash table at `DAT_140c65918 + 0x90` under composite key:
  $$\text{hashKey} = \text{row.creature2Id} \times 1024 + \text{row.unitPropertyIndex}$$
- `FUN_1404585c0` calls `FUN_1404825a0(unit, C.ID, propId)` (`key = C.ID * 1024 + propId`). If a matching `(creature2Id == C.ID, unitPropertyIndex == propId)` row exists, it returns **`row.unitPropertyValue` (`+0x0c`) unscaled** (archetype, difficulty, tier, and level curves are bypassed) `[code][table]`. *(A server loading the `.tbl` directly must index by `(creature2Id, unitPropertyIndex)`, never by `row.ID`.)*

### Step 2: Non-Scaling Global Property Flag (`UnitProperty2.flags & 1`) `[code][table]`
Look up `UnitProperty2[propId]`. If `(UnitProperty2[propId].flags & 0x1) != 0`, return `UnitProperty2[propId].defaultValue` **unscaled**.
- In Build 16042, `flags & 1` is set on properties `181..191` (`PathXpMultiplier`, Scientist Scan Bot multipliers, `CreatureScientistScanMultiplier`, `MountSpeedMultiplier`).

### Step 3: Multiplicative Synthesis (`Level * ArcheType * Difficulty * Tier`) `[code][table]`
Otherwise, compute the product of four table lookups:
$$\text{baseValue}(\text{propId}) = B_{\text{level}}(L, \text{propId}) \times M_{\text{arch}}(\text{propId}) \times M_{\text{diff}}(\text{propId}) \times M_{\text{tier}}(\text{propId})$$

where:
1. **`CreatureLevel.tbl` Two-Row Split (`B_level`) `[code][table]`**:
   `CreatureLevel.tbl` has only 100 float columns (`unitPropertyValue00`..`unitPropertyValue99`), so Carbine split properties `0..99` and `100..196` across rows `1..100` and special row **`101`**:
   - If `0 <= propId <= 99`: read `CreatureLevel[L].unitPropertyValue{propId:02d}` (no clamping, see above).
   - If `100 <= propId <= 196`: read **`CreatureLevel[101].unitPropertyValue{propId - 100:02d}`** (level-invariant baseline rates/offsets!). The row id comes from `FUN_1401f9bd0` (the table interface's `+0x28` method); in build 16042 the table's row count and its last `ID` are both 101, so which of the two it returns is not settled.
2. **`Creature2ArcheType.tbl` (`M_arch`)**: `Creature2ArcheType[C.creature2ArcheTypeId].unitPropertyMultiplier{propId:03d}` (or `1.0` if `archetypeId == 0`). The archetype, difficulty and tier ids are read from the creature def at `+0x10`, `+0x14`, `+0x18` (`param_2[4..6]`); a missing row in any of the three tables counts as `1.0`.
3. **`Creature2Difficulty.tbl` (`M_diff`)**: `Creature2Difficulty[C.creature2DifficultyId].unitPropertyMultiplier{propId:03d}` (or `1.0` if `difficultyId == 0`).
4. **`Creature2Tier.tbl` (`M_tier`)**: `Creature2Tier[C.creature2TierId].unitPropertyMultiplier{propId:03d}` (or `1.0` if `tierId == 0`).

### Step 4: Wire Overrides, Health/Shield Sync, & Resist Profile `[code][table][retail-log]`
- Any `UnitPropertyValue` sent in `0x0262 RegisterWorldUnit` or `0x093A UnitProperties` (`FUN_140466a90`) overwrites the client's `fBase` and `fValue` for that `propId`.
- **Discrete Health & Shield Sync**: `0x0937 UnitHealth` sets current Health only (`unit + 0x40`, `CUnit` vtable `+0x50` = `FUN_1404602e0`), and `0x0938 UnitStatInteger` stats `20`, `21`, `22` set `ShieldCurrent` (`unit + 0x48`, vtable `+0x80` = `FUN_140482210`), `InterruptArmor` (`unit + 0x4b0`), and `AbsorbCurrent` (`unit + 0x4c`, vtable `+0x98` = `FUN_140482200`). The maxima are properties, not separate fields: `GetMaxHealth` (vtable `+0x48` = `FUN_1404602d0`) returns `(i64) prop[7].fValue` (`unit + 0x5fc`) and `GetShieldCapacityMax` (vtable `+0x78` = `FUN_140482420`) returns `(i64) prop[41].fValue` (`unit + 0x70c`), so a server changes them with [0x093A](../protocol/0x093A-UnitProperties.md) (`CUnit` vtable `0x140b66fd0`, set in `FUN_1404550d0`) `[code]`.
  - **Retail Server Creature `MaxHealth` Formula (`[retail-log]`, `[unproven]` in client binary)**: Base-Veteran Stormtalon's Lair retail combat logs (`public Stormtalon's Lair retail combat logs`) match **`MaxHealth = floor(prop[7] + 14.0 * prop[40])`** (`BaseHealth + 14 * Stamina`) to the **exact single hit point**:
    - Veteran Blade-Wind (`33405`, overrides `prop[7] = 1,150,000.0` and `prop[40] = 1.0`): $\lfloor 1,150,000 + 14 \times 1.0 \rfloor = \mathbf{1,150,014}$ (logged: **`1,150,014`**).
    - Veteran Aethros (`32703`) & Veteran Stormtalon (`33406`, override `prop[7] = 1,000,000.0`, synthesized `prop[40] = 17,600.684`): $\lfloor 1,000,000 + 14 \times 17,600.684 \rfloor = \mathbf{1,246,409}$ (logged: **`1,246,409`**).
    - Normal Stormtalon (`17163`, L20, override `prop[7] = 185,630.0`, synthesized `prop[40] = 2,812.19`): $\lfloor 185,630 + 14 \times 2,812.19 \rfloor = \mathbf{225,000}$ (2014 patch notes: **`225,000`**).
    This also explains why `prop[40]` (`Stamina`) is the 3rd most overridden property in `Creature2OverrideProperties.tbl` (`1,244` rows, often `0.0` or `1.0` when designers wanted exact flat HP).

---

### Checked on the test server (2026-12-14) `[rig]`

Openstar's implementation (`openstar-rules::creature`) was compared with the properties of five creatures the test server registered near the Everstar Grove start (Creature2 52367, 27878, 28318, 45467 at levels 3-4, and 45639 at level 50). The server's 0x0262 property list carried only `BaseHealth` (`prop[7]`); every other property shown (`Stamina`, `Strength`, `AssaultRating`, `Armor`, `BaseAvoidChance`, `BaseCritChance`, `CriticalHitSeverityMultiplier`) was the client's synthesis, and the synthesized values were the ones the client then held. The `BaseHealth` the server sent was `floor(synthesized prop[7] + 14 * synthesized prop[40])` for all five (e.g. 52367: `floor(311.593 + 14 * 10.049) = 452`), the same relation as the `MaxHealth` note in Step 4. This shows only what this server sends; the client still never computes it.

## 2. `CreatureLevel.tbl` Baseline Curves (`ID 1..100` & Row `101`) `[table]`

### 2.1 Level-Scaled Properties (`propId 0..99` from `CreatureLevel[L]`) `[table]`

Only the following columns in `CreatureLevel[1..100]` are non-zero in Build 16042 (rows `50..100` hold identical level-50 values):

| Level $L$ | Primary Stats `prop[0..4]` | `BaseHealth` `prop[7]` | `HealthRegenMult` `prop[8]` | `Assault/Support` Rating `prop[35, 36]` | Effective AP/SP ($\times 0.25$) | `Stamina` `prop[40]` | `ShieldCapacityMax` `prop[41]` | `Armor` `prop[42]` | Interrupt Armor `prop[44]` (`45` ms) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| **1** | 15.39 | 135.97 | 0.20 | 61.57 | 15.39 | 5.00 | 135.97 | 80.08 | `1` (`1000` ms) |
| **10** | 100.51 | 2,777.49 | 0.20 | 402.04 | 100.51 | 61.00 | 2,777.49 | 700.70 | `1` (`1000` ms) |
| **20** | 240.47 | 10,341.63 | 0.20 | 961.87 | 240.47 | 133.79 | 10,341.63 | 1,603.15 | `1` (`1000` ms) |
| **30** | 421.74 | 17,350.00 | 0.20 | 1,686.96 | 421.74 | 224.30 | 17,350.00 | 2,758.06 | `1` (`1000` ms) |
| **40** | 610.53 | 25,488.09 | 0.20 | 2,442.11 | 610.53 | 332.16 | 25,488.09 | 3,593.92 | `1` (`1000` ms) |
| **50** | 880.71 | 39,706.18 | 0.20 | 3,522.83 | 880.71 | 500.38 | 39,706.18 | 4,625.40 | `1` (`1000` ms) |

*(Note: `prop[23]=1000.0` ms, `prop[24]=1.0`, `prop[44]=1.0`, `prop[45]=1000.0` ms, `prop[46]=1.0` across all levels `1..100` — note that most normal mobs suppress active Interrupt Armor unless `Creature2` / `Difficulty` / buff enables it.)*

### 2.2 Level-Invariant Creature Properties (`propId 100..196` from `CreatureLevel[101]`) `[code][table]`

Row `101` of `CreatureLevel.tbl` supplies `prop[100 + col]`:

| `CreatureLevel[101]` Col | Maps to `propId` (`UnitProperty2.enumName`) | Baseline Value | Meaning |
|---|---|---:|---|
| `unitPropertyValue00` | `100` (`MoveSpeedMultiplier`) | `1.00` | Normal movement speed |
| `unitPropertyValue01` | `101` (`BaseAvoidChance`) | **`0.05`** | **5% base Deflect chance** (before Difficulty/Tier multipliers) |
| `unitPropertyValue02` | `102` (`BaseCritChance`) | **`0.05`** | **5% base Critical Hit chance** |
| `unitPropertyValue06` | `106` (`StealthDetectionModifier`) | `1.00` | Normal stealth detection |
| `unitPropertyValue10` | `110` (`FrictionMax`) | `1.00` | Ground friction |
| `unitPropertyValue24` | `124` (`MaxThreatVsCreature`) | `40.00` | Threat parameter |
| `unitPropertyValue26` | `126` (`CCPower`) | `1.00` | Crowd-control power |
| `unitPropertyValue27` | `127` (`CriticalHitSeverityMultiplier`) | **`1.50`** | **150% base Critical Hit severity** |
| `unitPropertyValue29` | `129` (`JumpHeight`) | `2.50` | Jump height (m) |
| `unitPropertyValue30` | `130` (`GravityMultiplier`) | `0.80` | Creature gravity scalar |
| `unitPropertyValue31..36` | `131..136` (`XpMultiplier`, `ThreatMultiplier`, `NPCSpellExecutionFreqMultiplier`, `FallingDamageMultiplier`, `FocusCostModifier`, `CooldownReductionModifier`) | `1.00` | Baseline `1.0` multipliers |
| `unitPropertyValue38..43` | `138..143` (`DamageDealtMultiplier*`) | `1.00` | Outgoing Melee/Ranged/Spell/Phys/Tech/Magic multipliers |
| `unitPropertyValue59..63` | `159..163` (`DamageTakenMultiplier*`, `HealingMultiplier*`) | `1.00` | Incoming damage & healing multipliers |
| `unitPropertyValue65` | `165` (`CCDurationModifier`) | `1.00` | Baseline CC duration multiplier |
| `unitPropertyValue71` | `171` (`KillSpreeCCVMulitplier`) | `6.67` | Public event / kill-spree CCV scalar |
| `unitPropertyValue75` | `175` (`ShieldMitigationMax`) | **`0.50`** | **50% damage absorbed by creature shields** |
| `unitPropertyValue76` | `176` (`ShieldRegenPct`) | **`0.05`** | **5% of max shield regenerated per tick** |
| `unitPropertyValue77` | `177` (`ShieldTickTime`) | **`500.0`** | **500 ms per shield regen tick** |
| `unitPropertyValue78` | `178` (`ShieldRebootTime`) | **`10000.0`** | **10,000 ms (10s) creature shield reboot delay** |
| `unitPropertyValue79` | `179` (`ShieldDamageTypes`) | `-1.0` | All damage types bitmask |
| `unitPropertyValue80` | `180` (`SlowFallMultiplier`) | `1.00` | Slow-fall scalar |

---

## 3. Difficulty, Archetype, Tier, and Resist Multipliers `[table][lua]`

### 3.1 `Creature2Difficulty.tbl` (24 Rows: Solo, 5-Player, 20-Player) `[table][lua]`

`Creature2Difficulty.tbl` controls both target-frame classification (`rankValue` at `+0x10`, `groupValue` at `+0x14`, `clusterContributionValueDifficulty` at `+0x0c`) and per-property stat multipliers (`+0x18` onward):

| `ID` | Tier / Group (`groupValue`) | `rankValue` | Health & Shield `mult[7, 40, 41]` | AP/SP & Primary `mult[0..4, 35, 36]` | Armor & Resist `mult[26..28, 42]` | Deflect `mult[101]` | Crit & Strikethrough `mult[102, 104]` | Interrupt Armor `mult[44]` | `XpMultiplier` `mult[131]` |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **1** | Solo Minion (`0`) | `-3` | `0.387` | `0.68` | `1.00` | `0.32` | `0.32` | `1.0` | `0.20` |
| **2** | Solo Grunt (`0`) | `-2` | `0.520` | `0.86` | `1.00` | `0.40` | `0.40` | `1.0` | `0.30` |
| **3** | Solo Challenger (`0`) | `-1` | `0.6483` | `1.03` | `1.00` | `0.53` | `0.53` | `1.0` | `0.50` |
| **4** | Solo Normal (`0`) | `0` | `0.7717` | `1.66` | `1.00` | `0.75` | `0.75` | `1.0` | `1.00` |
| **5** | Solo Superior (`0`) | `0` | `0.9627` | `1.75` | `1.20` | `1.00` | `1.00` | `1.0` | `1.75` |
| **6** | Prime / 2-Player (`0`) | `+2` | `3.500` | `2.65` | `1.40` | `1.00` | `1.00` | `2.0` | `3.20` |
| **7** | 5-Man Minion (`5`) | `-3` | `2.500` | `0.70` | `1.00` | `0.32` | `2.00` | `1.0` | `0.50` |
| **8** | 5-Man Grunt (`5`) | `-2` | `6.120` | `1.20` | `1.00` | `0.40` | `2.00` | `1.0` | `1.00` |
| **9** | 5-Man Challenger (`5`) | `-1` | `6.550` | `1.75` | `1.00` | `0.53` | `2.00` | `1.0` | `2.25` |
| **10** | 5-Man Normal (`5`) | `0` | `7.090` | `3.50` | `1.00` | `0.75` | `2.00` | `2.0` | `5.00` |
| **11** | 5-Man Superior (`5`) | `0` | `10.510` | `3.75` | `1.75` | `1.00` | `2.00` | `2.0` | `10.00` |
| **12** | 5-Man Boss (`5`) | `+2` | `21.020` | `3.75` | `2.00` | `1.00` | `2.00` | `2.0` | `25.00` |
| **13** | 20-Man Minion (`20`) | `-3` | `18.000` | `0.90` | `1.00` | `1.44` | `4.00` | `1.0` | `2.00` |
| **14** | 20-Man Grunt (`20`) | `-2` | `23.800` | `1.25` | `1.00` | `1.44` | `4.00` | `1.0` | `4.00` |
| **15** | 20-Man Challenger (`20`) | `-1` | `26.000` | `1.85` | `1.00` | `1.44` | `4.00` | `3.0` | `9.00` |

*(Rows `16..24` continue the 20-player raid boss and world-boss tiers with higher HP, AP, Deflect `1.44x` = `7.2%` base deflect before Tier, and Strikethrough `4.0x` = `20%`.)*

### 3.2 `Creature2ArcheType.tbl` Role Tradeoffs `[table]`

`Creature2ArcheType.tbl` (31 rows) shapes a creature's combat role around the difficulty baseline:
- **Bruiser (`ID 1, 2`)**: `0.90x` Armor/Resist; `ID 2` splits `0.75x` Health + `0.25x` Shield (`total EHP = 1.0x`).
- **Critter / Non-Combat Swarm (`ID 3`, `286` `Creature2` rows)**: `0.10x` `BaseHealth`, **`0.0x` `AssaultRating` / `SupportRating` / `Stamina` / `Armor` / `Resist` / `Deflect` / `Crit` / `XpMultiplier`**, while leaving **`prop[0..4]` (`Strength..Wisdom`) at `1.0x`** (the sole archetype row where `mult[0..4] != mult[35]`).
- **Offensive Healer (`ID 4, 5`)**: `1.03x` AP/SP & Primary, `0.50x` Armor/Resist (`ID 4`: `0.96x` HP, `1.00x` Shield; `ID 5`: `0.73x` HP, `0.23x` Shield).
- **Defensive Healer (`ID 7, 8`)**: `0.94x` AP/SP & Primary, `0.60x` Armor/Resist (`ID 7`: `0.76x` HP + `0.26x` Shield; `ID 8`: `0.98x` HP).
- **Melee DPS (`ID 10, 11`)**: `1.06x` AP/SP & Primary, `0.45x` Armor/Resist (`ID 10`: `0.96x` HP; `ID 11`: `0.73x` HP + `0.23x` Shield).
- **Ranged DPS (`ID 13, 14`)**: `1.10x` AP/SP & Primary, `0.40x` Armor/Resist (`ID 13`: `0.72x` HP + `0.22x` Shield; `ID 14`: `0.94x` HP).
- **Tank / Heavy (`ID 12`)**: `0.55x` AP/SP & Primary, `2.175x` HP, `0.725x` Shield (`1.00x` Armor).
- **Dungeon Boss (`ID 17`, used by Stormtalon's Lair bosses)**: `1.00x` AP/SP & Primary, `0.84x` `BaseHealth`, `1.00x` `Stamina`, `1.00x` Armor.

### 3.3 `Creature2Tier.tbl` Endgame Progression (`ID 1..27`) `[table]`

`Creature2Tier.tbl` scales endgame dungeon, raid, and Prime dungeon tiers above base level 50:
- `ID 1` (open-world & normal-dungeon baseline): `1.0x` HP/AP/Primary/Deflect, `0.85x` `CriticalHitSeverityMultiplier` (`1.5 * 0.85 = 1.275` = `127.5%` crit damage!).
- `ID 2..16`: scales `BaseHealth` & `Shield` from `1.3159x` (`ID 2`) up to `3.0285x` (`ID 16`; `ID 5` veteran 5-man = `1.674x` HP, `1.3945x` AP/SP & Primary), `AP/SP` & `prop[0..4]` identically from `1.0966x` up to `2.5238x`, and `BaseAvoidChance` (`Deflect`) from `1.876x` up to `3.624x` (`rows 17..27` continue into higher tiers).

### 3.4 `Creature2Resist.tbl` Damage-Type Resistance Profiles `[table][candidate]`

`Creature2.tbl` references `Creature2Resist.tbl` (`ID 1..4`):

| `ID` | `resistPhysicalMultiplier` (`+0x04`) | `resistTechMultiplier` (`+0x08`) | `resistMagicMultiplier` (`+0x0c`) | Profile |
|---:|---:|---:|---:|---|
| `1` | `1.00` | `1.00` | `1.00` | Balanced |
| `2` | `1.30` | `0.85` | `0.85` | Physical-resistant / Tech & Magic weak |
| `3` | `0.85` | `0.85` | `1.30` | Magic-resistant / Physical & Tech weak |
| `4` | `0.85` | `1.30` | `0.85` | Tech-resistant / Physical & Magic weak |

*(Note `[candidate]`: In `CreatureLevel.tbl`, `prop[26..28]` (`ResistPhysical/Tech/Magic`) are `0.0` while `prop[42]` (`Armor`) is non-zero. On the server, `Creature2Resist` either multiplies effective `Armor + Resist` per school or sets `Resist_{Phys/Tech/Magic} = (mult - 1.0) * Armor`; exact server application is `[candidate]` / `[unproven]`, whereas any resulting `prop[26..28]` sent via `0x0262`/`0x093A` is displayed exact-to-the-point by `FUN_140464240`.)*

---

## 4. Primary Stats (`prop[0..4]`) vs. Assault/Support Power & Creature Spell Damage `[code][table][retail-log]`

### 4.1 Does a Creature's `Strength`..`Wisdom` (`prop[0..4]`) Equal Its `AP`? `[code][table]`

In Step 3 multiplicative synthesis (`FUN_1404585c0`), **yes — `prop[0..4]` equals `AP` (`prop[35] * 0.25`) and `SP` (`prop[36] * 0.25`) identically down to float32 precision**, with **two explicit table exceptions** where they diverge:

1. **Exact Equality Across the Four Scaling Tables (`Step 3`) `[table]`**:
   - **`CreatureLevel.tbl` (`ID 1..100`)**: Across all 100 levels, `unitPropertyValue00..04` (`Strength`, `Dexterity`, `Technology`, `Magic`, `Wisdom`) are bit-for-bit identical to one another and equal to `unitPropertyValue35 * 0.25` (`AP`) and `unitPropertyValue36 * 0.25` (`SP`) (`max |prop[0..4] - prop[35] * 0.25| == 0.00000000`, e.g., `15.392292` at L1, `240.468613` at L20, `880.706970` at L50). *(Note: `prop[40]` `Stamina` follows its own distinct curve: `5.00` at L1, `133.79` at L20, `500.38` at L50.)*
   - **`Creature2Difficulty.tbl` (all 24 rows)** and **`Creature2Tier.tbl` (all 27 rows)**: `mult[0..4] == mult[35] == mult[36]` in every single row.
   - **`Creature2ArcheType.tbl` (30 of 31 rows, all `ID != 3`)**: `mult[0..4] == mult[35] == mult[36]`.
2. **Exception A — `Creature2ArcheType.tbl` Row `3` (`286` `Creature2` rows) `[table]`**:
   - Sets `mult[35] = mult[36] = 0.0` (`AP = SP = 0.0`) while leaving `mult[0..4] = 1.0` (`prop[0..4] = B_level * M_diff * M_tier`).
3. **Exception B — Per-Creature Overrides in `Creature2OverrideProperties.tbl` (`Step 1`) `[code][table][retail-log]`**:
   - Build 16042 `Creature2OverrideProperties.tbl` contains `263` `Strength` (`0`), `222` `Dexterity` (`1`), `292` `Technology` (`2`), `218` `Magic` (`3`), `201` `Wisdom` (`4`), `347` `AssaultRating` (`35`), `196` `SupportRating` (`36`), and `1,244` `Stamina` (`40`) override rows.
   - While some creatures override all primary stats symmetrically with `AP` (e.g., `20413` *Thirsty Pricklevine*: `prop[0..4] = 2000.0`, `prop[35..36] = 8000.0`), **dozens override specific primary stats asymmetrically from `AP`**, including:
     - **Veteran Blade-Wind the Invoker (`33405`, Stormtalon's Lair Boss 1)**: row `ID 6046` overrides **`Magic` (`prop[3]`) = `2,000.0`**, row `ID 19192` overrides `BaseHealth` = `1,150,000.0`, and row `ID 19193` overrides `Stamina` = `1.0`, while `Strength` (`prop[0]`) and `AP` remain un-overridden at **`4,605.49`** (`880.707 * 1.0 * 3.75 * 1.3945`)!
     - `19512` *Jabbermaw* (`minL 19`): overrides `prop[0..4] = 750.0` without overriding `prop[35]`.
     - `23503` *"Twitchy" Groo* (`minL 15`): overrides `Technology` (`prop[2]`) = `1,100.0` vs `AssaultRating` (`prop[35]`) = `1,900.0` (`AP = 475.0`).
     - `22288` *Esper Alderblade* (`minL 30`): `Magic` (`prop[3]`) = `280.0`, `AssaultRating` = `1,120.0` (`AP = 280.0`), `SupportRating` = `4,000.0` (`SP = 1,000.0`).
     - `19516` *Blisterbone Freak* (`minL 45`): overrides `prop[1..3] = 546.0` and `prop[35] = 2,184.0` (`AP = 546.0`) while leaving `prop[0, 4]` on the level curve.

### 4.2 Mandatory Creature Spell Damage & Healing Formula (`Stat * coeff + AP * coeff`) `[code][table][retail-log]`

Creature auto-attacks and abilities are standard `Spell4` / `Spell4Effects` rows evaluated by the unified formula in [combat-formulas.md](combat-formulas.md) §4:
- Across non-player (`Spell4Base.classIdPlayer` $\notin \{1..5, 7\}$) `Damage` (`8`) and `Heal` (`10`) rows in `Spell4Effects.tbl`, **`7,530` rows** (`7,443` `Damage` + `87` `Heal`) carry **both** a primary-stat parameter (`parameterType` `1..5` -> `prop[0..4]`) **and** `AP`/`SP` (`parameterType` `12`/`13`), with equal coefficients ($c_{\text{stat}} = c_{\text{ap}}$) on **`7,426` (`99.8%`, `7,374` excluding `[TEST]`/`[DEPRECATED]`)** of those `Damage` rows; `1,676` rows carry `AP`/`SP` alone and `729` carry `1..5` alone `[table]`.
- **Server Requirement `[code][table][retail-log]`**:
  1. Synthesize and store `prop[0..4]` and `prop[40]` per creature via `FUN_1404585c0` (§1), including `Creature2OverrideProperties.tbl` keyed by `(creature2Id, unitPropertyIndex)`.
  2. In `Spell4Effects` evaluation, add **`caster.prop[pt - 1] * parameterValue`** for `parameterType` `1..5` (and `caster.prop[40] * parameterValue` for `11`) alongside `AP * parameterValue` (`12`) and `SP * parameterValue` (`13`), with **no `GF[712]` power softcap** ([combat-formulas.md](combat-formulas.md) §3.2, §4.3).
  3. For standard non-overridden creatures (`prop[0..4] == AP`), a `c Stat + c AP` ability deals **`2 * c * AP`** pre-mitigation raw damage (twice an AP-only implementation), while AP-only abilities (`c AP`, e.g., Stormtalon's *Thunder Call* `39633` = `4.0 AP`) deal **`c * AP`**, and overridden creatures (`33405` Veteran Blade-Wind `Magic = 2,000` vs `AP = 4,605.49`) deal **`c * prop[pt - 1] + c * AP`**.

---

## 5. Worked Synthesis & Spell-Damage Examples `[code][table][retail-log]`

### 5.1 Level 20 Open-World Mob (`Creature2Difficulty = 4`, `Creature2ArcheType = 10`, `Creature2Tier = 1`) `[code][table]`

1. **`BaseHealth` (`prop[7]`) & `Stamina` (`prop[40]`)**:
   $$\text{prop}[7] = 10341.6348 \times 0.96 \times 0.7717 \times 1.0 = \mathbf{7,661.4}, \qquad \text{prop}[40] = 133.786 \times 0.96 \times 0.7717 \times 1.0 = \mathbf{99.12}$$
2. **Primary Stats (`prop[0..4]`) & Effective Assault Power (`prop[35] * 0.25`)**:
   $$\text{prop}[0..4] = 240.4686 \times 1.06 \times 1.66 \times 1.0 = \mathbf{423.13}, \qquad \text{AP} = (961.8745 \times 1.06 \times 1.66 \times 1.0) \times 0.25 = \mathbf{423.13}$$
3. **`Armor` (`prop[42]`) & Physical Mitigation (`GF[1234]`)**:
   $$\text{Armor} = 1603.1479 \times 0.45 \times 1.0 \times 1.0 = \mathbf{721.42} \implies \text{Mitigation} = 721.42 \times 0.02\% \times \cos\!\left(\frac{721.42}{721.42 + 7250}\cdot\frac{\pi}{2}\right) = \mathbf{14.28\%}$$
4. **`BaseAvoidChance` / Deflect (`prop[101]`) & `CriticalHitSeverityMultiplier` (`prop[127]`)**:
   $$\text{Deflect} = 0.05 \times 1.0 \times 0.75 \times 1.0 = \mathbf{3.75\%}, \qquad \text{CritSev} = 1.50 \times 1.0 \times 1.0 \times 0.85 = \mathbf{127.5\%}$$

### 5.2 Stormtalon's Lair Normal (L20) vs. Veteran (L50) Boss Raw Damage `[code][table][retail-log]`

- **Normal Stormtalon (`17163`, L20, `Arch 17`, `Diff 12`, `Tier 1`)**: `prop[0..4] = AP = 240.4686 * 1.0 * 3.75 * 1.0 = 901.76`:
  - *Chomp* (`39580`, Normal row: `1.1 Strength + 1.1 AP`): $1.1 \times 901.76 + 1.1 \times 901.76 = \mathbf{1,983.9}$ raw Physical.
  - *Thunder Call* (`39633`, AP-only: `4.0 AP`): $4.0 \times 901.76 = \mathbf{3,607.0}$ raw Magic.
- **Veteran Blade-Wind (`33405`, L50, `Arch 17`, `Diff 12`, `Tier 5`, `Creature2OverrideProperties[6046]` `Magic = 2,000.0`)**: `Strength = AP = 880.707 * 1.0 * 3.75 * 1.3945 = 4,605.49`, `Magic = 2,000.0`:
  - *Arcane Bolt* (`70285`, Veteran row: `1.75 Strength + 1.75 AP`): $1.75 \times (4605.49 + 4605.49) = \mathbf{16,119.2}$ raw.
  - *Thunder Cross* (`63231`, Veteran row: `3.75 Magic + 3.75 AP`): $3.75 \times (2000.0 + 4605.49) = \mathbf{24,770.6}$ raw.

---

## 6. Server-Only Creature Rules & Remaining Estimates (`[unproven]` / `[estimate]`)

- **Auto-Attack & Spell Random Damage Spread (`[unproven]`)**: Whether the server applies any `±%` random variance to creature `Spell4Effects` damage rows (or evaluates exact deterministic `c_stat * Stat + c_ap * AP` before hit-table rolls) is **`[unproven]`**.
- **Creature `MaxHealth` Stamina Coefficient (`[retail-log]`, `[unproven]` in client binary)**: Retail Base-Veteran logs fit `MaxHealth = floor(prop[7] + 14.0 * prop[40])` to the exact integer HP (`1,150,014` on `33405`, `1,246,409` on `32703`/`33406`; see §1 Step 4), but the client itself only receives `MaxHealth` via `0x0937` and never executes `prop[7] + 14 * prop[40]`.
- **Veteran Prime (`Prime > 0`) Scaling (`[unproven]`)**: Prime-level dungeons multiply boss HP (`7.67M–12.74M` vs `1.15M–1.25M` base veteran) and outgoing damage (`~5.5x–6x` on *Thunder Call* `[estimate]` from single-ability retail logs) on the server without changing logged `assaultPower` (`4,605`) or `Creature2Tier.tbl`; the exact per-Prime-level curve is **`[unproven]`**.
- **Normal-Mode Level-20 STL `% HP` Calibration (`[estimate]`)**: Because no retail Normal-mode Stormtalon's Lair logs exist, Normal-mode `% HP` hit comparisons normalized from Level-50 Base-Veteran logs remain **`[estimate]`**.
- **Leash / Evade & Reset Regen (`[unproven]`)**: Tether distance, evade pathing timeout, and instant/rapid HP+Shield restoration on evade are **server-only (`[unproven]`)**.
- **Dynamic Group / Public Event Scaling (`[unproven]`)**: How public-event bosses scale HP or `KillSpreeCCVMulitplier` (`prop[171]`) by nearby player count is **server-only (`[unproven]`)**.
