---
title: Regeneration, Shields, Focus, Cooldowns, Innate Class Resources, and Sprint
status: derived
date: 2026-11-19
client_functions:
  - FUN_1402e4200
  - FUN_1403b5030
  - FUN_140462a90
  - FUN_140462af0
  - FUN_140466000
  - FUN_14046a3d0
  - FUN_14046a760
  - FUN_14046a810
  - FUN_14046a890
  - FUN_1404823c0
  - FUN_1405e75d0
  - FUN_1405ea630
  - FUN_1405ea720
  - FUN_1405ea980
  - FUN_14064fdb0
  - FUN_140650300
  - FUN_140650480
  - FUN_140650ca0
tables:
  - UnitProperty2.tbl
  - GameFormula.tbl
  - Class.tbl
  - Vital.tbl
  - SpellCoolDown.tbl
  - CreatureLevel.tbl
---

# Regeneration, Shields, Focus, Cooldowns, Innate Class Resources, and Sprint

This document specifies how the WildStar client (`WildStar64.exe` Build 16042) represents and computes Health, Shields, Focus, Spell Cooldowns, Class Innate Resources (`Vital.tbl`), and Sprint/Dash meters, and marks which regeneration ticks are server-authoritative (`[unproven]`).

Wire cross-references:
- [0x0937-UnitHealth.md](../protocol/0x0937-UnitHealth.md) — discrete `CurrentHealth` / `MaxHealth` sync.
- [0x0938-UnitStatInteger.md](../protocol/0x0938-UnitStatInteger.md) — discrete `ShieldCapacityMax` (`20`), `ShieldCurrent` (`21`), `AbsorbCurrent` (`22`), `InterruptArmor` (`8`), and integer vitals.
- [0x0935-UnitStatFloat.md](../protocol/0x0935-UnitStatFloat.md) — float vitals (Focus, Sprint, Class Resources `0..7`).
- [0x093A-UnitProperties.md](../protocol/0x093A-UnitProperties.md) — `UnitProperty2` updates.

---

## 1. Health Pool & Health Regeneration `[code][table][unproven]`

- **Health Pool (`prop[7]` = `BaseHealth`) `[code][table]`**:
  - `UnitProperty2[7]` (`defaultValue = 1.0`, `valuePerPoint = 18.0` HP per item stat budget point).
  - Armor items contribute flat `BaseHealth` via `GameFormula[67]` (`60.0 * effectiveItemLevel * ItemSlot.armorModifier`; see [money-and-loot.md](money-and-loot.md)).
  - Creatures synthesize `prop[7]` from `CreatureLevel[L].unitPropertyValue07 * ArcheType * Difficulty * Tier` (see [creature-stats.md](creature-stats.md)).
  - Actual `CurrentHealth` (`unit->vtable+0x40`) and `MaxHealth` (`unit->vtable+0x48`) are delivered authoritatively by the server via `0x0937 UnitHealth` and initial spawn `0x0262`.
- **Health Regeneration (`prop[8]` = `HealthRegenMultiplier`) `[table][unproven]`**:
  - `UnitProperty2[8]` defaults to `1.0` on players and `0.2` on creatures (`CreatureLevel[1..100].unitPropertyValue08 = 0.2`).
  - Incoming heals scale on the server by `prop[162]` (`HealingMultiplierOutgoing` on caster, default `1.0`) and `prop[163]` (`HealingMultiplierIncoming` on target, default `1.0`).
  - **Server-Only (`[unproven]`)**: The client does **not** predict passive HP regeneration ticks locally; it renders `0x0937` updates from the server. The exact server base HP/sec curve (in-combat vs. out-of-combat player base regen before multiplying by `prop[8]`) is **`[unproven]`**.

---

## 2. Shields & Absorb Pool `[code][table][lua]`

WildStar shields act as a secondary health buffer that intercepts a fixed percentage (`ShieldMitigationMax`) of incoming hit damage before Health is reduced, reboots after a damage-free delay (`ShieldRebootTime`), and ticks upward every `ShieldTickTime` ms.

### 2.1 Shield `UnitProperty2` & `UnitStatInteger` Mapping `[code][table]`

| Stat / Property | Source | Player Default (`UnitProperty2`) | Creature Default (`CreatureLevel[101]`) | Meaning |
|---|---|---:|---:|---|
| `ShieldCapacityMax` | `prop[41]` & `0x0938` stat `20` | `0.0` (from equipped Shield item, `GF 548`) | `CreatureLevel[L].val41 * mults` | Maximum shield points |
| `ShieldCurrent` | `0x0938` stat `21` (`vtable+0x70`) | Server-synced | Server-synced | Current shield points |
| `AbsorbCurrent` | `0x0938` stat `22` | `0` | `0` | Temporary absorb barrier |
| `ShieldMitigationMax` | `prop[175]` (`+0xb3c`) | `0.0` (`0.50` / item-set via `GF 1260`) | **`0.50`** (`50%`) | Fraction of incoming damage routed to Shield while `ShieldCurrent > 0` |
| `ShieldRegenPct` | `prop[176]` (`+0xb44`) | **`0.25`** (`25%` of max per tick) | **`0.05`** (`5%` of max per tick) | Fraction of `ShieldCapacityMax` restored per regen tick after reboot |
| `ShieldTickTime` | `prop[177]` (`+0xb4c`) | **`500.0`** ms | **`500.0`** ms | Milliseconds between shield regen ticks once rebooted |
| `ShieldRebootTime` | `prop[178]` (`+0xb54`) | **`2500.0`** ms (modified by Shield item, `GF 1261`) | **`10000.0`** ms (`10.0` s) | Delay (ms) without taking shield damage before tick regeneration resumes |
| `ShieldDamageTypes` | `prop[179]` (`+0xb5c`) | `0.0` / `-1.0` | `-1.0` (all types) | Bitmask of damage types absorbed by shield |
| `HealToShieldConversion` | `prop[111]` (`+0x93c`) | `0.0` | `0.0` | Fraction of heals converted to shield restore |
| `IgnoreShieldBase` | `prop[123]` (`+0x99c`) | `0.0` | `0.0` | Attacker shield-bypass fraction (e.g., `0.50` bypasses half of shield mitigation; `1.0` pierces shields completely) |

### 2.2 Implied Server Shield Mechanics `[code][table]`
- **Damage Split**: For an incoming hit of post-armor damage $D$ against a target with `ShieldCurrent > 0`:
  $$\text{effShieldMit} = \text{clamp}\!\left(\text{target.prop}[175] \times (1.0 - \text{attacker.prop}[123]),\; 0.0,\; 1.0\right)$$
  $$\text{shieldDmg} = \min\!\left(\text{ShieldCurrent},\; \text{round}(D \times \text{effShieldMit})\right), \qquad \text{healthDmg} = D - \text{shieldDmg}$$
  *(Exact rounding mode on odd damage integers is server-only `[unproven]`, delivered in `0x07F8`.)*
- **Reboot & Tick**: Taking shield damage resets the unit's reboot timer to `prop[178]` ms. Once `prop[178]` ms elapse without shield damage, every `prop[177]` (`500`) ms the server restores `prop[176] * ShieldCapacityMax` shield points until full (`1.0 / 0.25 = 4` ticks = `2.0s` for default `0.25` regen, or `20` ticks = `10.0s` for creatures at `0.05`).

---

## 3. Focus Pool, Focus Recovery, & Intensity Cost Scaling `[code][table][lua]`

Healers consume **Focus** (`Vital` enum `15` / `0x0f`).

### 3.1 Focus Pool & Recovery Rate (`FUN_140650ca0`, `GF[1237]`, `GF[88]`) `[code][table][lua]`

1. **Maximum Focus (`FUN_1403b5030`)**:
   $$\text{MaxFocus} = \lfloor \text{prop}[5]\text{ (`BaseFocusPool`)} \rfloor$$
   *(Players receive `1000` baseline `BaseFocusPool` from class/character baseline plus `1.5` Focus per item budget point via `UnitProperty2[5].valuePerPoint = 1.5`.)*
2. **In-Combat Focus Recovery Fraction (`GF[1237]`)**:
   Evaluates `FUN_140453b60` with `rating = prop[6]` (`RatingFocusRecovery`), `base = prop[107]` (`BaseFocusRecoveryInCombat`, default **`0.011`** = `1.1%` of `MaxFocus` per tick), `f0 = 50.0`, `f1 = 0.0002`, `softCap = 1.5%`, `drScale = 2000`, `hardCap = 100%`.
   - At level 50 with `0` rating: `0.011` (`1.1%` per tick).
   - At level 50 with `1,000` rating: `0.011 + 0.002 = 0.013` (`1.3%` per tick).
3. **Tick Interval & Focus-Per-Second (`FUN_140650ca0`, `GF[88]`) `[code][table]`**:
   `GameFormula[88].dataint0` (`0x58`, `+0x04`) = **`500`** ms (`0.5` seconds = `2` ticks/sec).
   `Unit:GetFocusRegenInCombat` (`Character.lua`) converts per-tick recovery into Focus/sec:
   $$\text{focusPerTick}_{\text{combat}} = \text{MaxFocus} \times \text{recoveryFrac}, \qquad \text{focusPerSec}_{\text{combat}} = \frac{\text{focusPerTick}_{\text{combat}}}{\text{GF}[88].\text{dataint0} \times 0.001} = 2.0 \times \text{MaxFocus} \times \text{recoveryFrac}$$
   *(Example: at `1,000` MaxFocus and `0` rating, `1,000 * 0.011 * 2 = 22.0` Focus/sec in combat.)*
4. **Out-of-Combat Focus Recovery**:
   Uses `prop[108]` (`BaseFocusRecoveryOutofCombat`, `UnitProperty2` default `0.011`, overridden higher out of combat by character baseline/buffs).

### 3.2 Focus Cost Modifier & Intensity (`FUN_140462a90`, `FUN_1405ea980`) `[code][table]`

When `Spell:GetCasterInnateCosts` (`FUN_1405ea980`, line 3565) or Weasel spell token `cost` (`FUN_1404df2c0` / `FUN_1404e1270`) evaluates a spell cost whose `Vital` type is **`15` (`0x0f` = Focus)**, it multiplies the base Focus cost by `FUN_140462a90(caster)`:
$$\text{focusCostMult} = \text{prop}[135]\text{ (`FocusCostModifier`, default } 1.0\text{)} + \text{IntensityFrac}(\text{prop}[56], \text{prop}[158], \text{GF}[1243]) \times \text{GF}[1267].\text{datafloat01}$$
where `GF[1267].datafloat01 = 1.0`.
- Reductions to Focus cost lower `prop[135]` below `1.0` (e.g., `0.90` = `-10%` Focus cost).
- Any positive `Intensity` (`prop[56]`/`158`, `GF 1243`) increases Focus cost 1-for-1 (`+10%` Intensity adds `+0.10` to `focusCostMult`).

---

## 4. Spell Cooldowns & Cooldown Reduction (`CDR`) `[code][table]`

### 4.1 Cooldown Reduction Stat (`prop[136]` & `Spell:GetCooldownTime` `FUN_1405ea630`) `[code][table]`

- `UnitProperty2[136]` (`CooldownReductionModifier`, `unit + 0xa04`) defaults to **`1.0`** (so `15%` Cooldown Reduction corresponds to `prop[136] = 0.85`).
- **Eligibility Check (`FUN_1404823c0`) `[code]`**:
  A spell is scaled by `prop[136]` if and only if at least one of its 5 spell classification/group tags at `*(int32 (*)[5])(spell descriptor + 0x198)` equals **`1`**, **`2`**, or **`7`**. `FUN_140568540` fills those five from `Spell4.spell4TagId00..04` (`Spell4 + 0xe4..0xf8`), each only when `Spell4Tag.tbl` has the row (`FUN_14023b640`); rows 1, 2 and 7 exist in build 16042 `[code][table]` (Assault, Support, and Utility LAS ability categories; gadgets, potions, and internal proc cooldowns without `1/2/7` ignore `prop[136]`).
- **Cooldown Calculation Pipeline (`FUN_1405ea630`, `FUN_14046a810`, `FUN_14046a890`) `[code]`**:
  1. Read base cooldown in milliseconds `cdMs = **(uint32 **)(spell + 0x38)`; a null pointer gives 0 before step 3. The record at `spell + 0x38` is `{ cooldown ms, cooldown id 0, 1, 2 }`: `FUN_14046a890` (target type 3) and `Spell:GetCooldownRemaining` (`FUN_1405ea720`) read words 1..3 as the spell's cooldown groups (`Spell4.spellCoolDownId00..02`), so word 0 is taken as `Spell4.spellCoolDown` `[code][table]`. Where the record is built was not traced, so that last step is **PROVISIONAL**; for the abilities checked (e.g. `Spell4` 35870: `spellCoolDown = 24000`, `spellCoolDownId00 = 175`, `SpellCoolDown[175].cooldownTime = 24000`) the two sources agree anyway.
  2. If `FUN_1404823c0(spell) != 0`:
     $$\text{cdMs} = \text{uint32}\!\left(\text{float}(\text{cdMs}) \times \text{unit->prop}[136]\right)$$
  3. Apply active per-spell / per-group / per-cooldown-ID dynamic modifiers in `unit + 0x1610` (`FUN_14046a890`, matching target type `0=spellBaseId, 1=spell4Id, 2=spellGroup, 3=cooldownGroupId` and applying op `0 = min(orig, orig * val)`, `1 = cur * val`, `2 = clamp(cur + int(val), 0, INT_MAX)`, `3 = uint(val)`).
  4. Convert to seconds for UI display: `cdSec = float(cdMs) * 0.001`.
  5. The CDR in step 2 is always the **local player's** (`world + 0x78`, `+0xa04`), and the binding returns 0 when there is no local player `[code]`. What fills the modifier list at `unit + 0x1610` (step 3) is not known.

---

## 5. Class Innate Resources (`Vital.tbl` & `Class.tbl`) `[code][table][lua]`

Each class maps up to 8 resource slots (`Class.vitalEnumResource00..07` at `+0x64..+0x80`) to `Vital.tbl` IDs, backed on `CUnit` by `ResourceMax_0..10` (`prop[9..15, 38, 50, 52, 54]`) and `ResourceRegenMultiplier_0..10` (`prop[16..22, 39, 51, 53, 55]`):

| Class (`Class.tbl` ID) | `mechanic` | `vitalEnumResource00..07` (`Class.tbl`) | Primary Class Innate Resource (`ClassResources.lua`) `[lua][table]` | Key `UnitProperty2` Hooks |
|---|---:|---|---|---|
| **Warrior (`1`)** | `5` | `5, 4, 6, 6, 4, 4, 4, 16` | **Kinetic Energy** (`Vital 4`, typically `0..1000`, decays out of combat, powers Innate/Rampage) | `ResourceMax_1` (`prop[10]`), `ResourceRegenMultiplier_1` (`prop[17]`) |
| **Engineer (`2`)** | `6` | `5, 26, 7, 7, 7, 7, 7, 16` | **Volatility** (`Vital 26` / `7`, `0..100`, sweet-spot `30..70` bonuses) | `ResourceMax_1/2` (`prop[10, 11]`), `ResourceRegenMultiplier_1/2` (`prop[17, 18]`) |
| **ESPer (`3`)** | `1` | `5, 0, 0, 0, 0, 0, 0, 16` | **Psi Points** (`Resource 1`, `0..5` combo points spent on finishers) | `ResourceMax_1` (`prop[10]`) |
| **Medic (`4`)** | `2` | `5, 18, 18, 18, 18, 18, 0, 16` | **Actuators** (`Vital 18`, `0..4` cores, partial charge/regen) | `ResourceMax_1` (`prop[10]`), `ResourceRegenMultiplier_1` (`prop[17]`) |
| **Stalker (`5`)** | `0` | `5, 13, 13, 12, 9, 10, 11, 16` | **Suit Power** (`Vital 13` / `Resource 3`, base `100`, `prop[12]` has `valuePerPoint = 0.2` for Suit Power runes!) | `ResourceMax_3` (`prop[12]`), `ResourceRegenMultiplier_3` (`prop[19]`) |
| **Spellslinger (`7`)** | `4` | `5, 0, 0, 0, 19, 0, 0, 16` | **Spell Power / Spell Surge** (`Vital 19`, `0..100` split into 4 glyphs of `25`) | `prop[117]` (`SpellMechanicEnergyRegenOrDecayMultiplier`), `prop[118]` (`SpellMechanicEnergyDecayOverdriveMultiplier`) |

For the active and passive class innate abilities (`Class.spell4IdInnateAbilityActive00..02`, `Class.spell4IdInnateAbilityPassive00..02`, `world + 0x6D90` stance manager), the mandatory `ItemLocation.location == 4` (`world + 0xA90`) `Spell4Base.tbl` entries required to display and cast the `R` (`ActionBarInnate`, `GCBar 2`) button ([0x019F StanceChanged](../protocol/0x019F-StanceChanged.md), [0x016F SetClassInnateAbilityIndex](../protocol/0x016F-SetClassInnateAbilityIndex.md)), and the `ClassResources.lua` `"CharacterCreated"` lifecycle contract, see [ui-lifecycle.md](ui-lifecycle.md) `[code][table][lua]`.

---

### 5.1 The `Unit` resource getters `[code]`

The Lua index argument is floored and cast to an integer (`FUN_140056c40`); without one it is `-1`. A unit the client does not know gives `nil`.

- `Unit:GetResource(i)` (`FUN_14064fdb0`): `(int) *(float *)(unit + 0x21c + i * 4)` for `0 <= i < 11`, else `0`. The 11 slots are the 0x0262 / 0x0935 / 0x0938 stats `2..9` (resources 0..7) and `23..25` (8..10).
- `Unit:GetMaxResource(i)` (`FUN_140650300`): for `0 <= i < 11`, `(int)` of `ResourceMax_i`, i.e. `prop[9..15, 38, 50, 52, 54]` (`FUN_140466360`); else `0`. For the local player it asks the class resource manager (`world + 0x6D90`, vtable `+0x38`) instead, `0` when there is none; every manager vtable (`0x140b6e4a0` base, `0x140b6e570`, `0x140b6e3d0`, `0x140b66550`, `0x140b66630`, `0x140b66700`) has `0x1405e75d0` there, which reads the same properties from the local player.
- `Unit:GetMinResource(i)` (`FUN_140650480`): `0` for any unit but the local player; for the local player the manager's vtable `+0x30`, which is `0x1402e4200` (`return 0`) in every manager. So it is always `0`.

On the test server (2026-12-14, a level 3 character) the player's resources read `0: 500/500` (Sprint), `3: 100/100` and `7: 200/200` (Dash), all other slots 0 `[rig]`.

## 6. Sprint & Directional Dash (Evade) Meters `[table][lua][unproven]`

Notice in §5 that **every** class in `Class.tbl` has:
- **`vitalEnumResource00 = 5`** — **Sprint Meter** (`SprintMeter.lua` polls `unitPlayer:GetResource(0)` and `unitPlayer:GetMaxResource(0)`).
- **`vitalEnumResource07 = 16`** — **Directional Dash / Evade Tokens** (`SprintMeter.lua` polls `unitPlayer:GetResource(7)` and `unitPlayer:GetMaxResource(7)`; typically `200` max = `2` dashes of `100` each).

- **Movement Multipliers**: `UnitProperty2[100]` (`MoveSpeedMultiplier`, default `1.0`) and `UnitProperty2[191]` (`MountSpeedMultiplier`, default `1.0`).
- **Out-of-Combat Infinite Sprint (Drop 6+) & Combat Drain `[lua][unproven]`**:
  `SprintMeter.lua` hides/suppresses sprint depletion display when not restricted, and renders server-synced resource `0` (`Sprint`) and resource `7` (`Dash`) values from `0x0935` / `0x0938` updates. Exact server drain/refill rates per second for Sprint (`Resource 0`) and Dash (`Resource 7`) when not overridden by buffs are **server-only (`[unproven]`)**.
