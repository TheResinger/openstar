---
title: Threat, Aggro, Leash/Evade & In-Combat Client Rules
status: derived
date: 2026-11-20
client_functions:
  - 0x140044840
  - FUN_1403a2060
  - FUN_1403a2550
  - FUN_1403a25c0
  - FUN_1403afb10
  - FUN_1403db7f0
  - FUN_1403db920
  - FUN_1403dc300
  - FUN_1403dc650
  - FUN_1403dc950
  - FUN_1403ec6a0
  - FUN_140425ba0
  - FUN_140427f00
  - FUN_14042e1f0
  - FUN_1404340e0
  - FUN_1404341e0
  - FUN_1404584b0
  - FUN_1404585c0
  - FUN_140458a40
  - FUN_14045a950
  - FUN_14045bac0
  - FUN_14045bdc0
  - FUN_14045bed0
  - FUN_14045c500
  - FUN_14045ec90
  - FUN_14045f080
  - FUN_14046cdc0
  - FUN_14046e720
  - FUN_140470540
  - FUN_1404705d0
  - FUN_140472f70
  - FUN_1404792b0
  - FUN_14047a060
  - FUN_140482370
  - FUN_140482a00
  - FUN_140483d20
  - FUN_1404cd230
  - FUN_14055afc0
  - FUN_14055b0e0
  - FUN_14055bac0
  - FUN_14055bdc0
  - FUN_14055c0f0
  - FUN_1405b45e0
  - FUN_1406139c0
  - FUN_14062d3f0
  - FUN_14062d5c0
  - FUN_140649cc0
  - FUN_14064ebd0
  - FUN_140650ca0
  - FUN_140653ed0
tables:
  - CCStateAdditionalData.tbl
  - CCStates.tbl
  - Creature2.tbl
  - Creature2Action.tbl
  - Creature2ActionSet.tbl
  - Creature2ActionText.tbl
  - Creature2ArcheType.tbl
  - Creature2Difficulty.tbl
  - Creature2OverrideProperties.tbl
  - Creature2Tier.tbl
  - CreatureLevel.tbl
  - Faction2.tbl
  - GameFormula.tbl
  - LevelDifferentialAttribute.tbl
  - ModelSequence.tbl
  - SoundCombatLoop.tbl
  - SoundEvent.tbl
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4Conditions.tbl
  - Spell4Effects.tbl
  - UnitProperty2.tbl
  - UnitRace.tbl
supporting_opcodes:
  - 0x0183
  - 0x0185
  - 0x0247
  - 0x037E
  - 0x0469
  - 0x0876
  - 0x0879
  - 0x087F
  - 0x0880
  - 0x0897
  - 0x089A
  - 0x0902
  - 0x0908
  - 0x0909
  - 0x090A
  - 0x093E
---

# Threat, Aggro, Leash/Evade & In-Combat Client Rules

This document specifies everything the unmodified WildStar client (`WildStar64.exe` Build 16042, `ClientData.archive` tables, and stock Carbine UI Lua) knows, computes, displays, plays, and gates for **creature aggro**, **social aggro**, **leash and evade**, **threat tables**, and **"in combat" state**, separating client-proven mechanics (`[code]`, `[table]`, `[lua]`) from server-only AI rules (`[unproven]`).

---

## 1. Architecture, Wire Inventory & Memory Layout `[code][table][lua]`

The WildStar client runs **zero** creature AI, proximity aggro checks, social assist checks, threat accumulation math, or leash timers locally `[code]`. Instead:

1. Client tables ship **per-unit threat/stealth properties** (`UnitProperty2` IDs `106`, `109`, `124`, `132`, `173`) and **per-spell threat/taunt descriptors** (`Spell4Effects.threatMultiplier`, `effectType` `46`/`47`/`77`, `CCStates` `13`/`14`) that the server's AI evaluates `[table][code]`.
2. The server drives every awareness, aggro, threat-entry, threat-list, evade, and combat-state transition on the client over explicit world packets `[code]`.

### 1.1 Supporting Wire Messages `[code]`

| Opcode | Dir | Spec | Handler / Sender | Client Role |
|---|---|---|---|---|
| `0x0879` | S2C | [0x0879-UnitAware.md](../protocol/0x0879-UnitAware.md) | `FUN_1403dc300` | Plays `soundEventIdAware` and triggers `Creature2Action.event = 4` (`OnAware`) `[code][table]`. |
| `0x0902` | S2C | [0x0902-UnitUnaware.md](../protocol/0x0902-UnitUnaware.md) | `FUN_1403dc650` | Returns creature `Creature2ActionSet` to `event = 5` (`OnUnaware`) `[code][table]`. |
| `0x0876` | S2C | [0x0876-PlayUnitVoiceSound.md](../protocol/0x0876-PlayUnitVoiceSound.md) | `FUN_1403dc950` | Plays creature aggro sting (`soundEventIdAggro` / `Play_GlobalAggro` `44598`) when `listener_unit_id == local_player->id` `[code][table]`. |
| `0x0908` | S2C | [0x0908-UnitTargetThreat.md](../protocol/0x0908-UnitTargetThreat.md) | `FUN_1403db7f0` -> `FUN_14045bdc0` | Updates `unit + 0x148` threat RB-tree **and** sets `unit`'s primary target (`unit + 0x108` = `GetTarget()`) `[code]`. |
| `0x090A` | S2C | [0x090A-UnitThreatEntry.md](../protocol/0x090A-UnitThreatEntry.md) | `0x1403ed698` -> `FUN_14045bdc0` | Updates `unit + 0x148` threat RB-tree (per-player hostility override) **without** changing `unit + 0x108` `[code]`. |
| `0x0185` | C2S | [0x0185-TargetUnitChanged.md](../protocol/0x0185-TargetUnitChanged.md) | `FUN_14055b0e0` | Notifies server of local player's selected target so the server streams `0x0909` for that unit `[code]`. |
| `0x0909` | S2C | [0x0909-TargetThreatList.md](../protocol/0x0909-TargetThreatList.md) | `FUN_14055c0f0` -> `FUN_14042e1f0` | Streams up to 5 `(unit_id, threat_value)` pairs for `ctrl->target_unit_id` and fires `TargetThreatListUpdated` `[code]`. |
| `0x089A` | S2C | [0x089A-UnitCombatState.md](../protocol/0x089A-UnitCombatState.md) | `FUN_14045c500` | Sets `unit + 0x2ac` (`in_combat`), unsheathes/sheathes weapons, fires `UnitEnteredCombat` / `EnteredCombat`, and wipes `unit + 0x148` on `0` `[code]`. |
| `0x0897` | S2C | [0x0897-UnitEvaded.md](../protocol/0x0897-UnitEvaded.md) | `FUN_1403db920` | On `kind == 4`, fires `UnitEvaded` with `LocalizedText 391517` (`"OUT OF RANGE"`) for `FloatText.lua`; mutates zero unit state `[code][table][lua]`. |
| `0x093E` / `0x0183` | S2C | [0x093E-UnitTaggerUpdate.md](../protocol/0x093E-UnitTaggerUpdate.md), [0x0183-UnitTaggedByMe.md](../protocol/0x0183-UnitTaggedByMe.md) | `FUN_14045bcd0`, `FUN_1403df570` | Sets/clears unit tap ownership (`+0x124`, `+0x128`, `+0x130`, `+0xdc`, `+0xe0`), read by nameplates and combat music `[code]`. |
| `0x087F` / `0x0880` / `0x0247` | S2C | [0x087F-UnitCCStateSet.md](../protocol/0x087F-UnitCCStateSet.md), [0x0247-CombatLog.md](../protocol/0x0247-CombatLog.md) | `FUN_14045d440` | Applies/removes `CCState 13` (`Taunt`) and `CCState 14` (`DeTaunt` / `"Pacify"`), plus `0x0247` kind `1` combat floaters `[code][table][lua]`. |
| `0x0469` | S2C | [0x0469-GroupMemberPositions.md](../protocol/0x0469-GroupMemberPositions.md) | `FUN_140744a60` | Carries `bInCombatPvp` (`flags & 0x01`) and `bInCombatPve` (`flags & 0x02`) for out-of-AOI group members `[code][lua]`. |

### 1.2 `CUnit` and `CWorld` Threat / Combat Offsets `[code]`

| Struct + Offset | Type | Writer(s) | Reader(s) & Meaning |
|---|---|---|---|
| `unit + 0x108` | `u32` | `FUN_1403db7f0` (`0x0908`), `FUN_14055b0e0` (local `SetTarget`), `FUN_1403dffa0` (`0x0262`) | Primary target unit ID (`Unit:GetTarget()` in `FUN_140649cc0`, creature auto-facing in `FUN_14046cdc0`, slot-0 pin in `FUN_14055c0f0`) `[code]`. |
| `unit + 0x10c` | `u32` | `FUN_140454380` (init `1`), `FUN_1403db7f0` (`FUN_14045a950`), `FUN_14055b0e0` | Target tracking mode (`1` = track/face `unit + 0x108`; `2` = suppress auto-facing toward `unit + 0x108` in `FUN_14046cdc0`) `[code]`. |
| `unit + 0x148` / `+0x150` | RB-tree (`key=u32`, `val=u32`) | `FUN_14045bdc0` (`0x0908`, `0x090A`), cleared by `FUN_14045c500` on `0x089A` `in_combat=0` | Per-unit active threat map (`other_unit_id -> aggro_value > 0`). Queried by `FUN_14045bed0`: any non-zero entry forces `FUN_14045bac0` (`GetDispositionTo`) to return `Hostile (0)` between the two units `[code]`. |
| `unit + 0x2ac` | `u32` (`bool`) | `FUN_14045c500` (`0x089A`), `0x0262` spawn | Authoritative in-combat flag (`Unit:IsInCombat()` in `FUN_140653ed0`, global `IsInCombat()` at `0x140044840`) `[code]`. |
| `world + 0x6630` | `ptr` | `FUN_14055bac0` | Ground selection ring visual (`Selection_{Friendly,Neutral,Hostile}_{Sml,Med,Lrg}.m3`) under `ctrl->target_unit_id` `[code][table]`. |
| `world + 0x66e8` / `+0x66f0` | `struct[5]` + `u64 count` | `FUN_14055c0f0` (`0x0909`), cleared by `FUN_14055b0e0` (`0x0185`) | Active target's cached 5-slot `{ u32 unit_id, u32 threat }` array `[code]`. |
| `world + 0x7968` | `CCombatMusicManager` | `FUN_14062d1c0`, `FUN_14062d3f0`, `FUN_14062d5c0` | Per-`SoundCombatLoop.tbl` engaged-unit counter and 5-slot Wwise loop controller (`Combat Loop 1..5`) `[code][table]`. |
| `world + 0x7a10` | `i32` | Init/reset `10`; min-clamped in `FUN_140472f70`; switched in `FUN_1406139c0` | Lowest `LevelDifferentialAttribute` ID (`1..9`, or `10` out of combat) among engaged enemies; drives Wwise battle-music intensity state group `4` (`0x98..0x9d`) `[code][table]`. |

---

## 2. Aggro Radius, Social Aggro & Pre-Combat Awareness `[code][table][unproven]`

### 2.1 Aggro Radius & Social Aggro (Assist Radius) Are 100% Server-Only `[code][table][unproven]`

> [!IMPORTANT]
> Exhaustive schema inspection across all 270+ `.tbl` files in `ClientData.archive` and full cross-reference analysis of `WildStar64.exe` prove that **aggro radius, level-difference aggro scaling, creature-difficulty aggro modifiers, sight/FOV detection cones, and social aggro (assist / call-for-help radius) do not exist anywhere in the client binary or client data tables** (`[unproven]`):
>
> 1. **`Creature2.tbl` (174 columns, `0x2b8` bytes), `Creature2Difficulty.tbl` (24 rows), `Creature2ArcheType.tbl` (31 rows), `Creature2Tier.tbl` (27 rows), `CreatureLevel.tbl` (101 rows), `LevelDifferentialAttribute.tbl` (9 rows), and `Faction2.tbl`** contain **zero** aggro-radius, detection-range, assist-radius, or leash-distance columns `[table]`. (`Creature2.creature2FamilyId` `+0x170` and `creature2TractId` `+0x174` are foreign keys to server-side tables not shipped in `ClientData.archive` and are never copied into `CCreatureDef` by `FUN_140483d20` / `FUN_1404852b0` `[code][table]`.)
> 2. **`CConManager` (`DAT_140c65a10`, backed by `LevelDifferentialAttribute.tbl` and `GF 780/781 = ±7` in `FUN_1404cd230`)** has **only** UI/Lua con-color callers (`FUN_14050be00`, `FUN_140654900`, `FUN_140654a90`, `FUN_140654b50`, `FUN_140665be0`, `FUN_14072da50`), `Quest:GetRewardXp` (`FUN_1405534b0`), and combat-music Con intensity (`FUN_140472f70` -> `world + 0x7a10`) `[code]`. The client never computes an aggro radius from level difference or `Creature2Difficulty` `[code]`. (See also [creature-combat-cadence.md](creature-combat-cadence.md) §5 for the dungeon trash aggro-radius and combat-log coordinate audit.)

#### Client Radii That Must Not Be Confused With Creature Aggro or Leash `[code][table]`

| Constant / Column | Build 16042 Value | Actual Client Meaning |
|---|---|---|
| `Creature2.donutDrawDistance` (`+0x29c`) / `GF[429].f0` (`0x1ad`) | `0.0` (uses fallback `40.0 m`) | `CCalloutManager` (`FUN_140608850`, `FUN_1404792b0`) maximum camera distance for overhead quest/interact/loot callouts `[code][table]`. |
| `GF[325].f0` (`0x145`) | `5.0 m` | `FUN_14055bdc0` maximum distance at which an untargeted melee attacker auto-populates an empty player target (`unit + 0x108 == 0`) `[code][table]`. |
| `GF[570].f0` (`0x23a`) | `20.0 m` | `FUN_1403a25c0` dead-player Ghost tether radius around corpse before `WakeHere` `[code][table]`. |
| `GF[988].f0` (`0x3dc`) | `10.0 m` | `FUN_14045d440` default spell-tether anchor radius for `CCState 20` (`Tether`) via `0x0881` `[code][table]`. |
| `GF[499/500/503]` (`0x1f3/0x1f4/0x1f7`) | `10.0 m` / `50.0 m` / `30.0 m` | Friendly `NPCGreeting.tbl` proximity bark trigger, reset, and max radii (`FUN_140722d30`) `[code][table]`. |

### 2.2 Client-Table Properties Synthesized for Server Aggro & Stealth AI `[code][table]`

Although the client does not run AI detection, `FUN_1404584b0` and `FUN_1404585c0` synthesize five aggro/stealth/threat `UnitProperty2` slots on every `CUnit` (`unit + 0x5c0 + propId * 8`) from `CreatureLevel.tbl` $\times$ `Creature2ArcheType.tbl` $\times$ `Creature2Difficulty.tbl` $\times$ `Creature2Tier.tbl` and `Creature2OverrideProperties.tbl` (see [creature-stats.md](creature-stats.md)):

| `propId` | Name (`en-US.bin`) | `defaultValue` (Player) | `CreatureLevel[101]` Base | `Diff` / `Arch` / `Tier` Mults | `Creature2OverrideProperties` Usage & Server Meaning |
|---|---|---|---|---|---|
| `106` | `Stealth Detection Modifier` (`543681`) | `1.0` | `1.0` | `1.0` | Scalar on server stealth-detection radius (`[candidate]`; overridden to `1.5` on Warplot Landmines `22912` and `3.0`–`5.0` on sentries/spotlights; zero `.text` readers at `unit + 0x910`/`0x914`) `[table][code]`. |
| `109` | `Can see through stealth` (`543680`) | `0.0` | `0.0` | `1.0` | Boolean (`1.0` on **436** `Creature2` rows: tutorial/quest spotlights `39102`/`53216`, sentries, dungeon/raid bosses, world bosses `24740`/`26190`/`26732`/`29688`; zero `.text` readers at `unit + 0x928`/`0x92c`) `[table][code]`. |
| `124` | `Max Threat vs Creature` | `0.0` | `40.0` | `1.0` | **NPC-vs-NPC threat cap on friendly protectees** (`[candidate]` proven by `Creature2OverrideProperties` join across **134** rows: Soldier Holdout / quest defend targets carry level-tiered caps so players can peel attackers off them in one hit — `120.0` at L1–4 e.g. `13142`/`26696`/`28297`, `250.0` at L7–11 e.g. `13691`/`14060`/`24527`, `488.0` at L14–20 e.g. `16908`/`21746`/`22321`/`24650`/`26143`/`26414`, `1170.0` at L36–50, `1830.0` at L50; `0.0` on adventure bosses `25967..25970`, `39151`, `39362`; zero `.text` readers at `unit + 0x9a0`/`0x9a4`) `[table][code]`. |
| `132` | `Threat Multiplier` (`543647`) | `1.0` | `1.0` | `1.0` | Unit-wide outgoing threat multiplier (`[table]`; overridden to `0.1`–`0.2` on friendly escort troopers `17284`/`21845`/`23645` and `3.0`–`5.0` on tank NPCs; modified on players by tank stances, AMPs, and buffs via `effectType = 11`, zero `.text` combat readers at `unit + 0x9e0`/`0x9e4`) `[table][code]`. |
| `173` | `Menace` (`766116`) | `0.0` | `0.0` | `0.0` | Primal Matrix / endgame world threat stat (`flags = 0x24`; read only by Lua `Unit:GetMenace()` in `FUN_14064ebd0` at `unit + 0xb2c`; zero Phase-1 overrides) `[code][table]`. |

Additionally, `Spell4Effects` **`effectType = 77` (`AggroImmune`, 67 rows, 10 in Phase 1)** — e.g. *Spectral Escape* (`42580`), *Beverage Endorsement* (`47274`) — is a client base no-op (`FUN_140718120`) that suppresses server proximity aggro while active `[code][table]`.

### 2.3 Pre-Combat Awareness (`0x0879`, `0x0902`) & Aggro Sting (`0x0876`) `[code][table]`

Retail creatures distinguish **pre-combat awareness** (a player enters a warning perimeter, causing a mob to perk up, stand, unburrow, or growl) from **actual aggro** (pulling the mob):

1. **Awareness (`S2C 0x0879 UnitAware`, `FUN_1403dc300`):**
   - Plays `Creature2.soundEventIdAware` (`+0x1b0` -> `CCreatureDef + 0x10c`, non-zero on 46 `Creature2` rows such as `5660` `Play_Rat_Aware`, `radius = 40.0 m`) or fallback `UnitRace.soundEventIdAware` (`+0x14`) on `unit + 0x1588` `[code][table]`.
   - Switches `Creature2ActionSet` to **`Creature2Action.event = 4` (`OnAware`, 93 rows, fallback `event = 6`)**, playing alert animations/VFX such as `'Stand'` (`1023`), `'Rider - OnAware'` (`1060`), or `'Scuba Tank - OnAware'` (`1180`) `[code][table]`.
2. **Stand-Down (`S2C 0x0902 UnitUnaware`, `FUN_1403dc650`):**
   - Switches `Creature2ActionSet` to **`Creature2Action.event = 5` (`OnUnaware`, 109 rows, fallback `event = 6`)**, e.g. `'OnUnaware Sleepy'` (`1016`) or `'Grove Rootbrute burrowed - on unaware'` (`1024`) `[code][table]`.
3. **Aggro Audio Sting (`S2C 0x0876 PlayUnitVoiceSound`, `FUN_1403dc950`):**
   - Sent with `{ source_unit_id = creature_id, listener_unit_id = aggroed_player_id }` `[code]`.
   - When `listener_unit_id == *(int *)(*(world + 0x78) + 8)` (`local_player->id`), plays `Creature2.soundEventIdAggro` (`+0x1ac` -> `CCreatureDef + 0x110`, overridden on **2,156** `Creature2` rows such as `5659` `Play_Rat_Aggro`), or if `0`, falls back to `UnitRace.soundEventIdAggro` (`+0x10`), which across standard creature `UnitRace.tbl` rows is **`SoundEvent 44598` (`Play_GlobalAggro`, `radius = 0.0`)** — the 2D aggro sting heard by the player who pulled or took threat `[code][table]`.

---

## 3. Threat Generation, Modifiers, Taunt & Pacify `[code][table][unproven]`

### 3.1 Base Threat Formula & Pull Hysteresis (`[unproven]`) vs. Table Multipliers (`[table]`)

- **Base threat per point of damage / effective healing** and **aggro target-switch hysteresis** (for example whether pulling threat off an existing tank requires `110%` melee / `130%` ranged threat or `100%+1`) are **100% server-evaluated** (`[unproven]`); the client simply displays the integer `aggro_value` / `threat_values[5]` sent in `0x0908`, `0x090A`, and `0x0909` `[code]`.
- What client data **does** prove is the multiplicative/additive threat metadata attached to spells, stances, AMPs, and CC states `[table][code]`:

#### A. Per-Effect `Spell4Effects.threatMultiplier` (`+0x64`, `f32`) `[table]`

Across all 131,010 rows of `Spell4Effects.tbl`:

| `threatMultiplier` | Row Count | Representative Build 16042 Spells & Role |
|---|---|---|
| `1.0` | `115,550` | Standard damage/utility baseline `[table]`. |
| `0.0` | `13,797` | Non-threat procs, cosmetic/script effects, self-utility `[table]`. |
| `0.35` | `1,017` | Standard heals, shields, and absorbs (e.g. Medic/Spellslinger heals & shield restores) `[table]`. |
| `0.25` | `86` | Esper heals/absorbs (*Bolster* `32821`, *Phantasmal Armor* `32823`, *Epiphany* `87963`) `[table]`. |
| `0.50` | `70` | Reduced-threat attacks/procs `[table]`. |
| `1.5` | `131` | Tank threat builders: Warrior *Menacing Strike* (`61053`), *Jolt* (`54342`), *Bolstering Strike* (`70181`), *Shield Burst* (`57694`); Engineer *Ricochet* (`41429`), *Shock Pulse* (`42590`), *Disruptive Module* (`41815`) `[table]`. |
| `2.0` | `87` | High-threat builders: Warrior *Atomic Spear* (`70157`), Engineer *Zap* (`41438`) `[table]`. |
| `3.0` | `53` | Tank pet skills: Engineer *Bruiser Bot* *Crush* (`49907`), *Blitz* (`79841`) `[table]`. |
| `4.0` | `19` | Esper *Geist* tank-pet attacks (*Geist Strike* `36174` / `39044`) `[table]`. |

#### B. `UnitPropertyModifier` (`effectType = 11`, `dataBits00 = 132`) on `Threat Multiplier` `[table]`

Player tank stances, cooldowns, and AMPs scale `prop[132]` (`Threat Multiplier`):
- **Tank Stances / Innates:** Warrior *Stance: Juggernaut* (`44932`) / legacy *Stance: Bulwark* (`32596`), Engineer *Mode: Provoke* (`41504`), Stalker *Nano Skin: Evasive* (`45058`) `[table]`.
- **Active Threat Buffs:** Warrior *Atomic Surge* (`57616`), *Full Force* (`60926`) `[table]`.
- **AMPs:** Warrior *Threat Generation I–III* (`59172..59174`), Medic *Threat Reduction I–III* (`58920..58922`) `[table]`.

#### C. Direct Threat Spells (`effectType = 46` & `47`, Server-Evaluated) `[code][table]`

Both `46` and `47` use the base `CSpellEffect` no-op vtable on the client (`FUN_140718120`):
- **`effectType = 46` (`ThreatModification`, 152 rows, 9 in Phase 1):** `dataBits00` selects the operation (`0` = multiply existing threat by `f32(dataBits01)` and/or add flat `dataBits02`/`dataBits03`, e.g. Medic *Calm* `41603` `0.75x`; `2` = drop/wipe threat, e.g. Stalker *Tactical Retreat* *Drop Threat* `34298`) `[table][candidate]`.
- **`effectType = 47` (`ThreatTransfer`, 32 rows, 10 in Phase 1):** transfers fraction `f32(dataBits01)` under mode `dataBits00` (`0..3`), e.g. Engineer *Code Red* (`41602`, `0.25`), Esper *Geist* *Enrage* (`36737`, `0.75`), Stalker *Nano Spike* (`88335`, `0.02`), Engineer *Portable Black Hole* (`88385`, `0.05`) `[table][candidate]`.

### 3.2 `Taunt` (`CCState 13`) and `Pacify` / `DeTaunt` (`CCState 14`) `[code][table][lua]`

Intimidate/Taunt and Pacify/DeTaunt are implemented as real **Crowd Control states** in `CCStates.tbl`, applied via `Spell4Effects` `effectType = 4` (`CCStateSet`):

| `CCStates.ID` | Enum / `en-US.bin` Name | `flags` | DR Group (`diminishingReturnsGroup`) | Visual / Icon | Referenced `CCStateAdditionalData` Rows (`[table][candidate]`) |
|---|---|---|---|---|---|
| `13` | `Taunt` (`264205` = `'Taunt'`) | `0x160` | `10` | `ccVisualEffect = 0`, `iconAsset = 'icon_cc_taunt'` | `AD 36` (`i0=0, f0=0.75`), `41` (`i0=0, f0=0.50`), `42` (`i0=1, f0=0.75, f1=1.20`), `43` (`i0=1, f0=0.50, f1=1.20`), `95` (`i0=0, f0=0.90`), `171` (`i0=1, f0=1.0`) — used by Warrior *Plasma Blast* (`32342`), *Atomic Surge* (`32351`), Stalker *Reaver* (`39941`), *Razor Storm* (`44602`), Engineer *Hyper Wave* (`41275`), *Code Red* (`41623`), Bruiser Bot *Blitz* (`51322`). (`f0` = non-taunter damage/threat multiplier or taunt effect parameter; `i0=1` + `f1=1.2` = top-threat match/lead multiplier `[candidate]`.) |
| `14` | `DeTaunt` (`264206` = `'Pacify'`) | `0x160` | `5` | `ccVisualEffect = 0`, `iconAsset = 'icon_cc_detaunt'` | `AD 56` (`i0=0, f0=0.75`), `57` (`i0=0, f0=0.50`), `58` (`i0=1, f0=0.75, f1=0.25`), `59` (`i0=1, f0=0.50, f1=0.25`) — used by Esper *Fade Out* (`33081`), Medic *Calm* (`41603`). |

**Client presentation of Taunt & Pacify (`[code][lua]`):**
- S2C [0x087F-UnitCCStateSet.md](../protocol/0x087F-UnitCCStateSet.md) / [0x0880-UnitCCStateRemove.md](../protocol/0x0880-UnitCCStateRemove.md) (`FUN_14045d440`) sets bit `1 << 13` / `1 << 14` in the target's active CC state mask (readable by `Unit:IsInCCState(Unit.CodeEnumCCState.Taunt / DeTaunt)` and `TargetFrame.lua` / `Nameplates.lua` CC bars) `[code][lua]`.
- S2C [0x0247-CombatLog.md](../protocol/0x0247-CombatLog.md) kind `1` (`CombatLogCCState`) fires `CombatLogCCState`, which `FloatText.lua` (`OnCombatLogCCState`) renders as an overhead `"Taunt"` or `"Pacify"` combat floater (or `"Immune"` / `"Interrupt Armor"` when blocked by Interrupt Armor) `[code][lua]`.

---

## 4. Threat Display Messages & How the Client Shows Threat `[code][lua]`

### 4.1 Stock UI Has No Threat Meter Addon `[lua]`

Inspection of all 198 stock Carbine `.lua` files in `ClientData.archive` proves that **zero stock Carbine addons subscribe to `TargetThreatListUpdated`, `TargetedByUnit`, or `UnTargetedByUnit`** `[lua]`. Carbine implemented the full C++/wire threat pipeline (`0x0185`, `0x0908`, `0x0909`, `0x090A`) for third-party Apollo threat-meter addons, while stock UI communicates aggro through four direct visual cues:

1. **Target-of-Target (`TargetFrame.lua:862` `UpdateToTFrame`):** polls `unitTarget:GetTarget()` (`unit + 0x108`, written by `0x0908`) to show which player/pet currently holds primary aggro `[code][lua]`.
2. **Creature Auto-Facing (`FUN_14046cdc0` at `0x14046d7f8`):** rotates a creature toward `unit + 0x108` whenever `unit + 0x10c != 2` `[code]`.
3. **Per-Player Hostility Color Override (`unit + 0x148` -> `FUN_14045bac0`):** any non-zero entry for `(creature, player)` in `creature + 0x148` (inserted by `0x0908` or `0x090A`) forces `creature:GetDispositionTo(player)` to return **`Disposition.Hostile (0)`**, turning a yellow **`Neutral (1)`** creature's nameplate (`Nameplates.lua`), target frame (`TargetFrame.lua`), mouseover ring (`FUN_1403a2060`, VFX `1225`), and ground selection ring (`FUN_14055bac0`, `Selection_Hostile_{Sml,Med,Lrg}.m3`) **red** for every player on its threat table `[code][table][lua]`.
4. **Empty-Target Melee Auto-Acquire (`FUN_14055bdc0`):** when `ctrl->target_unit_id == 0` and an enemy within `GF[325].f0 = 5.0 m` engages, the client can auto-select that attacker (sending C2S `0x0185`) `[code][table]`.

### 4.2 Per-Unit Target & Threat RB-Tree (`0x0908` vs. `0x090A`) `[code]`

Both S2C `0x0908 UnitTargetThreat` (`{ unit_id, target_unit_id, aggro_value }`, `FUN_1403db7f0`) and S2C `0x090A UnitThreatEntry` (`{ unit_id, other_unit_id, aggro_value }`, world case `0x1403ed698`) call **`FUN_14045bdc0(unit, other_unit_id, aggro_value)`** (`0x14045bdc0`, size 260):

1. **RB-tree mutation (`unit + 0x148`):**
   - Checks `was_present = (FUN_14045bed0(unit, other_unit_id) != 0)` `[code]`.
   - If `aggro_value == 0`: erases key `other_unit_id` from `unit + 0x148` (`FUN_140488500`) `[code]`.
   - If `aggro_value != 0`: inserts/updates `tree[other_unit_id] = aggro_value` (`FUN_1404878f0`) `[code]`.
2. **Local-player events & selection ring refresh (only when `other_unit_id == ctrl->id`):**
   - If `!was_present && aggro_value != 0`: fires **`TargetedByUnit(unit)`** (`FUN_140427f00`) `[code]`.
     > [!WARNING]
     > **Client bug in `FUN_14045bdc0` (`0x14045be25`):** on the `TargetedByUnit` branch, `WildStar64.exe` executes `MOV R10D, EBP` (`ctrl->target_unit_id`) instead of `*(unit + 8)` (`unit->id`). Consequently, when the player has no target (`EBP == 0`), `TargetedByUnit` passes `nil`; when targeting another unit, it passes that target instead of the newly aggroed `unit` `[code]`. `UnTargetedByUnit` (`0x14045be3e`) correctly passes `*(unit + 8)` when `was_present && aggro_value == 0 && ctrl->target_unit_id == unit->id` `[code]`.
   - If `ctrl->target_unit_id == unit->id`: calls **`FUN_14055bac0(world, unit)`** to swap the ground selection ring model (`world + 0x6630`) immediately between `Neutral` and `Hostile` `[code]`.
3. **Why both `0x0908` and `0x090A` exist (`FUN_1403db7f0` tail):**
   - `0x090A` stops after `FUN_14045bdc0` — it adds/updates/removes a **secondary** combatant in `unit + 0x148` without changing `unit + 0x108` (`GetTarget()`) `[code]`.
   - `0x0908` additionally sets `unit + 0x108 = target_unit_id` and `unit + 0x10c = FUN_14045a950(unit, target_unit_id)` (for any non-controlled unit) `[code]`.
   - **Critical consequence:** sending `0x0908 { creature, 0, 0 }` clears `creature + 0x108 = 0`, **but passes `other_unit_id = 0` to `FUN_14045bdc0`, leaving the player's entry in `creature + 0x148` intact!** Clearing a player's entry from `creature + 0x148` requires either `0x090A { creature, player_id, 0 }` or `0x089A { creature, 0 }` `[code]`.

### 4.3 Active-Target Top-5 Threat List (`0x0185` -> `0x0909`) `[code]`

1. **Subscription (`C2S 0x0185 TargetUnitChanged`, `FUN_14055b0e0`):** whenever the local player changes target, the client zeroes `world + 0x66f0 = 0`, fires `TargetThreatListUpdated(nil, 0, ...)` locally (`FUN_1404340e0`), and sends `0x0185 { target_unit_id }` `[code]`.
2. **Streaming (`S2C 0x0909 TargetThreatList`, `FUN_14055c0f0`):** 44-byte payload `{ u32 unit_id, u32 threat_unit_ids[5], u32 threat_values[5] }`.
   - Dropped unless `msg->unit_id == ctrl->target_unit_id` (`*(ctrl + 0x108)`) `[code]`.
   - **Slot-0 primary-target pin:** reads `primary_id = *(unit + 0x108)`. If `primary_id != 0`, slot `0` of `world + 0x66e8` is **always** pinned to `primary_id` (using `threat_values[k]` if `primary_id` appears in `threat_unit_ids[0..4]`, else `0`) `[code]`.
   - **Contiguous packing rule:** iterates `i = 0..4` over `threat_unit_ids[i]`, **breaking at the first `0`**, skipping any duplicate of `primary_id`, and appending up to `5` total entries into `world + 0x66e8` (`count` at `world + 0x66f0`) `[code]`. Servers **must** pack non-zero `threat_unit_ids` contiguously from index `0` `[code]`.
   - **Signed 32-bit Lua marshalling:** `FUN_14042e1f0` dispatches `TargetThreatListUpdated` with signature **`"UiUiUiUiUi"`** (`Unit`, signed `int32` $\times 5$), so server threat values should stay within `0..0x7fffffff` (`2,147,483,647`) to avoid negative wrap in Lua addons `[code]`.

---

## 5. Leash, Evade (`0x0897`) & Mandatory Combat-Exit Ordering `[code][table][lua][unproven]`

### 5.1 Server-Only Leash Triggers (`[unproven]`) vs. Client `0x0897` Handler (`[code][table][lua]`)

- **Leash distance from spawn/home, pathfinding-unreachable evade timeout, and evade regeneration speed** are **100% server-controlled** (`[unproven]`).
- On the wire, S2C [0x0897-UnitEvaded.md](../protocol/0x0897-UnitEvaded.md) (`{ u32 unit_id, u32 kind }`, `FUN_1403db920` at `0x1403db920..0x1403db98c`) does **one** thing:
  - Resolves `unitSource = FUN_1403d90d0(world, unit_id)`.
  - Checks **`if (kind == 4)`** (`CMP dword ptr [RBX + 4], 4; JNZ`); **every other `kind` value (`0..3`, `5+`) is silently ignored** (`[code][unproven]`).
  - Resolves **`LocalizedText.tbl` ID `0x5F95D` (`391517` = `"OUT OF RANGE"` in `en-US.bin`)** via `FUN_14034bdd0` `[code][table]`.
  - Fires Apollo event **`UnitEvaded(unitSource, unitTarget, 4, "OUT OF RANGE")`** (`"UUiS"`) with `local_player` (`*(world + 0x78)`) as `unitTarget` `[code]`.
  - **`FloatText.lua` (`lines 43, 260–280`)** is the sole stock consumer: `FloatText:OnUnitEvaded` draws `"OUT OF RANGE"` over `unitSource`'s chest (`CodeEnumFloaterLocation.Chest`, `CRB_FloaterSmall`, pale ice-blue `0xbaeffb`, 1.3 s drift) `[lua]`. (`0x0247 CombatLog` has **no** creature-evade entry kind; player dodge/evade momentum uses `0x0919`, and `Telegraph_Evade` in `TargetFrame.lua:1066` is a `Spell4Base.castBarType` icon via `FUN_140656440` `[code][lua]`.)

### 5.2 Order-Sensitive Evade / Reset Packet Sequence `[code]`

Because `0x0897` mutates **zero** `CUnit` state, and `0x089A { creature, 0 }` (`FUN_14045c500`) clears `creature + 0x2ac = 0` and wipes `creature + 0x148` **without** clearing `creature + 0x108`, firing `UnTargetedByUnit`, refreshing the ground selection ring, clearing `world + 0x66e8`, or clearing `0x093E` tap ownership, the server **must** emit the evade reset in this order (consistent with [_COMBAT.md](../protocol/_COMBAT.md)):

```mermaid
sequenceDiagram
    participant S as World Server
    participant C as WildStar Client (CUnit / HUD)
    Note over S,C: Creature hits leash / unreachable target -> Evade begins
    S->>C: 1. 0x0897 UnitEvaded {creature, kind=4}
    Note right of C: FloatText draws "OUT OF RANGE" (0x5F95D)
    S->>C: 2. 0x0908 UnitTargetThreat {creature, 0, 0}
    Note right of C: Clears creature+0x108=0 (+0x10c=1) while +0x148 still holds player
    S->>C: 3. 0x090A UnitThreatEntry {creature, player, 0}
    Note right of C: Removes player from +0x148 -> UnTargetedByUnit + Neutral ring (FUN_14055bac0)
    S->>C: 4. 0x089A UnitCombatState {creature, false} + 0x0937/0x0938 full HP/Shield/IA
    Note right of C: creature+0x2ac=0, sheathes weapon, event=3 Leave Combat
    S->>C: 5. 0x0909 TargetThreatList {creature, [0..0], [0..0]} (if targeted)
    Note right of C: Clears world+0x66e8 (slot 0 stays empty because step 2 cleared +0x108!)
    S->>C: 6. 0x093E UnitTaggerUpdate {creature, 0, 0}
    Note right of C: Untags creature (+0x124/+0x128/+0x130 = 0)
    S->>C: 7. 0x089A UnitCombatState {player, false} (when player's combat list is empty)
    Note right of C: Player leaves combat (+0x2ac=0, HUD & music reset)
```

- **Why Step 2 (`0x0908 {c, 0, 0}`) + Step 3 (`0x090A {c, p, 0}`) must precede Step 4 (`0x089A {c, 0}`):** if `0x089A {c, 0}` arrives first, `FUN_14045c500` bulk-wipes `c + 0x148` silently, so `UnTargetedByUnit` never fires and a still-targeted `Neutral` creature keeps its red `Selection_Hostile_*` ground ring until re-selected `[code]`.
- **Why Step 5 (`0x0909` zeroed) must follow Step 2 (`0x0908 {c, 0, 0}`):** `FUN_14055c0f0` pins `*(c + 0x108)` into slot `0` of `world + 0x66e8` even when all five wire slots are `0` `[code]`.
- **Contrast with Creature Death (`0x088C` / `0x0937` `HP=0`, `FUN_14045ec90`):** the client locally deselects/cycles dead targets (`FUN_14055afc0`), destroys any quest `ShowHintArrow` (`unit + 0x3798`, `FUN_14047ea60`), and stops combat music; the server still sends `0x0908 {c, 0, 0}` and `0x089A {c, 0}`, **but must NOT send `0x093E {c, 0, 0}` on death**, because corpse loot/quest/scan callouts (`FUN_140609d70`) require tap ownership until `0x0355` despawn `[code]`.

---

## 6. What the Client Draws, Plays & Gates for "In Combat" (`0x089A`) `[code][table][lua]`

S2C [0x089A-UnitCombatState.md](../protocol/0x089A-UnitCombatState.md) (`{ u32 unit_id, bool in_combat }`, world case `0x1403ed716`) calls **`FUN_14045c500(unit, in_combat)`** (`0x14045c500`, size 3,349), setting `unit + 0x2ac` (`Unit:IsInCombat()` in `FUN_140653ed0`, global `IsInCombat()` at `0x140044840`) and firing **`UnitEnteredCombat(unit, bInCombat)`** (`"Ub"`, `FUN_140425ba0`) plus, for `local_player`, **`EnteredCombat()`** (`""`, `FUN_1404341e0`) `[code]`.

### 6.1 3D World Animations, Barks & Overhead Icons `[code][table]`

1. **Weapon Unsheathing / Sheathing & Ready Idle (`FUN_14045c500`, `FUN_140482370`, `FUN_14046e720`):**
   - Entering combat (`0 -> 1`) clears sheath bit `0x02` in `unit + 0x142c` and moves the weapon to the hands after 150 ms, with no unsheathe sequence (`0x14045ce2b`; [spell-animation.md](spell-animation.md) §4.2); leaving combat (`1 -> 0`) sets `0x02` and plays sheathe **`6708`** (`0x1a34` via `FUN_140470540`) `[code][table]`.
   - `FUN_140482370` returns `1` (weapons drawn) whenever `unit + 0x2ac != 0`, and `FUN_14046e720` switches Stand posture (`0`) base idle from `ModelSequence 150` (`Default_Stand`) to **`151` (`Default_Ready`)**, remapping animations through `ModelSequenceByWeapon.tbl` (`FUN_1401db470`) `[code][table]`.
2. **Stand-Up / Emote Cancellation (`0x1403ed716`, `FUN_1403a2550`, `FUN_14046cdc0`):**
   - If the controlled unit enters combat while in a persistent emote/sit (`*(ctrl + 0x1cc) != 0`), `FUN_1403a2550` cancels it locally and sends C2S [0x037E-Emote.md](../protocol/0x037E-Emote.md) `{ emote_id = 0 }`; `FUN_14046cdc0` (`0x14046cff6`) terminates active emote visuals (`unit + 0x1d8`) `[code]`.
3. **`Creature2ActionSet` & `Creature2ActionText` Aggro Speech Bubbles (`FUN_14045c500`, `FUN_14045f080`):**
   - `0 -> 1` runs `Creature2Action.event = 2` (`Enter Combat`, 221 rows) and sets action `state = 1`; `1 -> 0` runs `event = 3` (`Leave Combat`, 255 rows) and sets `state = 0` `[code][table]`.
   - On `0 -> 1`, if `Creature2.creature2ActionTextId` (`def + 0xdc`) is present, rolls `rand(0, 100) <= chanceToSayOnEnterCombat` and spawns an overhead NPC chat bubble + VO from `localizedTextIdOnEnterCombat00..03` (substituting `$self`) `[code][table]`.
4. **Hiding NPC Quest / Service Icons (`Activation 0x00 = Busy`, `FUN_14047a060`):**
   - Whenever `unit + 0x2ac != 0` (`0x14047a10d`), `FUN_14047a060` overrides `unit + 0x1908` to activation slot `0x00` (`Busy`), suppressing overhead quest, vendor, trainer, and dialog icons/callouts (`FUN_1404792b0`, `FUN_140609d70`) until combat ends `[code]`.

### 6.2 Dynamic Combat Music & Con Intensity (`CCombatMusicManager`) `[code][table][lua]`

1. **`SoundCombatLoop.tbl` 5-Slot Loops (`FUN_140472f70` -> `FUN_14062d3f0` / `FUN_14062d5c0`):** every tick, `FUN_140472f70` counts live, in-combat (`+0x2ac != 0`) units of `kind` `0` (`Creature`), `13`, `24`, `25` that either target `ctrl`/`local_player` (`+0x108`) **or** are tagged by `local_player`/their party (`+0x130`, `+0x124`, `+0x128`). For each unit's `Creature2.soundCombatLoopId` (fallback `UnitRace.soundCombatLoopId`), `FUN_14062d5c0` starts/stops up to 5 concurrent Wwise loops (`Combat Loop 1..5`, `soundEventIdStart` / `soundEventIdStop`, driving RTPC `soundParameterIdUnitsInCombat`, e.g. row `1`: `7016` / `7017` / RTPC `22`) `[code][table]`.
2. **Global Wwise Combat & Con-Intensity States (`FUN_1406139c0` lines `7789–7847`):**
   - Wwise state group `0`: **`0x6b`** when `*(local_player + 0x2ac) != 0`, **`0x6c`** when `0` `[code]`.
   - Wwise state group `4`: `FUN_140472f70` tracks the highest `LevelDifferentialAttribute` ID (`1..9`) among engaged enemies in `world + 0x7a10` (`10` when out of combat), mapped by `FUN_1406139c0` to `1..2 -> 0x99`, `3..4 -> 0x9a`, `5..6 -> 0x9b`, `7..8 -> 0x9c`, `9 -> 0x9d`, `default (10) -> 0x98` (toggled by `sound.intenseBattleMusic` in `Options.lua:2453`) `[code][table][lua]`.

### 6.3 Movement, Resource & Gameplay Gates `[code][table]`

- **Out-of-Combat Passive Sprint Disabled (`GF[1072]` in `FUN_1403a25c0` at `0x1403a4559`):** when `*(ctrl + 0x2ac) == 0`, forward running receives `GF[1072].f0 = 1.12x` (`f1 = 1.07x` on mounts/vehicles) and passive sprint FX (`FUN_1403a0b80`); when `*(ctrl + 0x2ac) != 0`, that multiplier is stripped (`FUN_1403a0c50`) and sprinting requires spending Sprint meter (`Vital 6`) `[code][table]`.
- **Pet Out-of-Combat Follow Boost Disabled (`GF[1279]` in `FUN_1405b45e0` at `0x1405b4652`):** applies only while `*(pet + 0x2ac) == 0` `[code][table]`.
- **Focus Regeneration (`FUN_140650ca0`):** switches from `prop[108]` (out-of-combat Focus recovery) to `prop[107]` (in-combat Focus recovery) `[code][table]`.
- **`Spell4Conditions` Bit `0x002` (`InCombat`, `FUN_1403afb10` at `0x1403afd5d`):** blocks spells carrying `casterConditionMask & 0x002` (such as Mount summon `0x3EF`, out-of-combat food/drinks, and revives) `[code][table]`.
- **Build / Gear / Mentor Locks:** blocks LAS ability/tier edits (`0x00B1`), AMP resets (`0x0174`), spec swaps (`0x01A2`), Path swaps (`GF 2366`), and Mentoring (`0x0151`) `[code][lua]`.

### 6.4 2D Stock HUD Visuals Drawn for "In Combat" `[lua][code]`

| Addon (`ClientData.archive`) | Exact Visual Change When `bInCombat == true` (`unit + 0x2ac != 0`) |
|---|---|
| `ClassResources.lua` (**Esper**) | Shows `FocusProgressCover` + `EsperBaseFrame_InCombat`; swaps combo numeral sprites from `sprEsper_ComboNumDull_*` to `sprEsper_ComboNumPurple_*`; holds `ComboBits` alpha at `1.0` instead of fading `[lua]`. |
| `ClassResources.lua` (**Spellslinger**) | Shows `SlingerBaseFrame_InCombat` (`sprSlinger_Base_InCombatOrange`/`Red`), `sprSlinger_LargeSigil_InCombat`, `sprSlinger_ManaBar_InCombat` (`ffffc757`), and active `InCombatOrange`/`Red` + `LargeSurgeGlow` on the 4 Spell Surge nodes `[lua]`. |
| `ClassResources.lua` (**Medic**) | Shows `MedicBaseFrame_InCombat` (`sprMedic_Base_InCombatGreen`/`Red`), `sprMedic_ProgBar_InCombat`, and `sprMedic_Anim_BrightGreenGrow`/`Fade` Actuator cores `[lua]`. |
| `ClassResources.lua` (**Stalker**) | Swaps `Base` from `Base:OutOfCombat` to `Base:Innate` / `Base:Full` (and `Innate:OutOfCombat` -> `Innate:InCombat`), `CenterMeter1` -> `CenterMeter2`, `Dot1/2` -> `Dot3`, and `CenterMeterText` to `"Lightblue"` `[lua]`. |
| `ClassResources.lua` (**Warrior**) | Swaps `Base` from `spr_CM_Warrior_Base_OutOfCombatFade` to `spr_CM_Warrior_Base_InCombat`, forces `BarBG` + `InsetFrameDivider` visible even at `0` Kinetic Energy, and illuminates `Skulls:Skull0..3` (`floor(KE / 250)`) `[lua]`. |
| `ClassResources.lua` (**Engineer**) | Swaps `MainResourceFrame` sprite from `spr_CM_Engineer_Base_OutOfCombat` to `spr_CM_Engineer_Base_InCombat` (or `spr_CM_Engineer_Base_Innate` while Volatility Rising is active) `[lua]`. |
| `SprintMeter.lua` (`lines 125–126`) | Swaps `IndicatorIcon` sprite from `sprSprint` to `sprRun` on `UnitEnteredCombat` `[lua]`. |
| HUD Display CVars (`TargetFrame`, `CastBar`, `ActionBarFrame`, `RecallFrame`, `XPBar`, `PathFrame`, `Nameplates`) | Evaluates console display modes (`1`=Always On, `2`=Always Off, `3`=On In Combat, `4`=On Out of Combat, `5`=With Target/Damaged) across `hud.myUnitFrameDisplay`, `hud.TargetOfTargetFrameDisplay`, `hud.skillsBarDisplay`, `hud.resourceBarDisplay`, `hud.secondaryLeftBarDisplay`, `hud.secondaryRightBarDisplay`, `hud.mountButtonDisplay`, `hud.xpBarDisplay`, plus `Nameplates.lua` per-category `bHideInCombat` `[lua]`. |
| Auto-Close / Lockout Windows (`Options`, `TaxiMap`, `CustomerSurvey`, `RaidFrameBase`, `AbilitiesBuilder`, `AbilityAMPs`, `PlayerPath`, `PrimalMatrix`) | `EnteredCombat` / `UnitEnteredCombat` closes the ESC `Options` menu, `TaxiMap`, and `CustomerSurvey`, locks `RaidFrameBase` (`bLockInCombat`), and disables LAS/AMP/Path/Matrix commit & swap buttons `[lua]`. |
| `ZoneMap.lua` (`line 3309`, via `0x0469`) | When a party member's `0x0469 GroupMemberPositions` `flags & 0x01` (`bInCombatPvp`) is set, draws their edge-clamped `sprMM_Group` marker in bright green `CColor(0, 1, 0, 1)` (`flags & 0x02` = `bInCombatPve`) `[code][lua]`. |

---

## 7. Provenance Summary `[code][table][lua][unproven]`

| Rule / Parameter | Status | Source |
|---|---|---|
| Aggro radius by level diff / `Creature2Difficulty`, sight cone, social aggro (assist radius) | **`[unproven]`** (100% server-only) | Absent from all 270+ `.tbl` schemas & `CConManager` (`DAT_140c65a10`) callers |
| Leash distance, unreachable-target timer, evade regen policy, `0x0897` `kind != 4` meanings | **`[unproven]`** (100% server-only) | `FUN_1403db920` ignores all `kind != 4` |
| Base threat per damage/heal & aggro target-switch hysteresis (`110%`/`130%`) | **`[unproven]`** (100% server-only) | Server sends resulting `u32` threat in `0x0908` / `0x0909` / `0x090A` |
| Stealth & NPC-threat properties (`prop[106, 109, 124, 132, 173]`, `effectType 46, 47, 77`, `Spell4Effects.threatMultiplier`, `CCStates 13/14`) | **`[code][table]`** (`AD` params `[candidate]`) | `FUN_1404584b0`, `UnitProperty2.tbl`, `Creature2OverrideProperties.tbl`, `Spell4Effects.tbl`, `CCStates.tbl` |
| Awareness (`0x0879`), stand-down (`0x0902`), aggro sting (`0x0876` `Play_GlobalAggro` `44598`) | **`[code][table]`** | `FUN_1403dc300`, `FUN_1403dc650`, `FUN_1403dc950`, `Creature2.tbl`, `UnitRace.tbl`, `Creature2Action.tbl`, `SoundEvent.tbl` |
| Per-unit threat RB-tree (`unit+0x148`), `Neutral -> Hostile` override, 5-slot `0x0909` list, `"OUT OF RANGE"` evade floater & 7-step reset order | **`[code][table][lua]`** | `FUN_14045bdc0`, `FUN_14045bac0`, `FUN_14055c0f0`, `FUN_1403db920`, `FloatText.lua`, `TargetFrame.lua` |
| In-combat (`unit+0x2ac`) 3D weapons/postures/barks, `SoundCombatLoop` + Con music, sprint/focus/condition gates, & 6-class HUD swaps | **`[code][table][lua]`** | `FUN_14045c500`, `FUN_1403a25c0`, `FUN_140472f70`, `FUN_1406139c0`, `ClassResources.lua`, `SprintMeter.lua` |
