---
title: Dispels, Cleanses, Purges, Buff Cancellation, and Aura Removal (Phase 1)
status: derived
date: 2026-11-21
client_functions:
  - FUN_14007d000
  - FUN_14007d010
  - FUN_14009f0a0
  - FUN_14009f500
  - FUN_14009fac0
  - FUN_14039cda0
  - FUN_1403c2ee0
  - FUN_1403c3190
  - FUN_140453d90
  - FUN_140453ee0
  - FUN_1404692d0
  - FUN_1404a2100
  - FUN_1404a4f60
  - FUN_1404de8d0
  - FUN_14053d680
  - FUN_14053e5a0
  - FUN_140561c30
  - FUN_1405a5700
  - FUN_1405a5760
  - FUN_1405a57b0
  - FUN_1405a5940
  - FUN_1405a5aa0
  - FUN_1405a5ae0
  - FUN_1405a5b30
  - FUN_1405b98a0
  - FUN_1405b9d00
  - FUN_1405ba010
  - FUN_1405ba0b0
  - FUN_1405bac80
  - FUN_1405bb3c0
  - FUN_1405bbc70
  - FUN_1405bbef0
  - FUN_1405bcf50
  - FUN_1405e8230
  - FUN_14060b170
  - FUN_14060b380
  - FUN_14060db10
  - FUN_1406538a0
  - FUN_1407177b0
  - FUN_140717990
  - FUN_140717df0
  - FUN_140717fa0
  - FUN_140718120
tables:
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4Effects.tbl
  - Spell4HitResults.tbl
  - Spell4StackGroup.tbl
  - Spell4GroupList.tbl
  - Spell4CastResult.tbl
  - Spell4Modification.tbl
  - Spell4EffectModification.tbl
  - Prerequisite.tbl
  - PrerequisiteType.tbl
supporting_opcodes:
  - 0x0247
  - 0x07F4
  - 0x07F5
  - 0x07F7
  - 0x07F9
  - 0x07FA
  - 0x07FB
  - 0x07FC
  - 0x07FE
  - 0x07FF
  - 0x0802
  - 0x080F
  - 0x0810
  - 0x0811
  - 0x0812
  - 0x0813
  - 0x0818
  - 0x0819
  - 0x0880
  - 0x0885
  - 0x08F4
  - 0x08F5
  - 0x0938
  - 0x093A
  - 0x093D
---

# Dispels, Cleanses, Purges, Buff Cancellation, and Aura Removal (Phase 1)

This specification defines how `WildStar64.exe` (Build 16042) represents dispels (`Spell4Effects.effectType = 53`, `SpellDispel`), forced aura removals (`effectType = 80`, `SpellForceRemove`), dispellable vs. non-dispellable aura categories (`Spell4Base.spellClass`), smart AoE cleanse/purge targeting, player right-click buff cancellation ([0x0802-CancelBuff.md](../protocol/0x0802-CancelBuff.md)), S2C aura-removal packets, and dispel combat-log announcements ([0x0247-CombatLog.md](../protocol/0x0247-CombatLog.md) kind `11`).

Related specifications:
- [spell-effects.md](spell-effects.md) — client `CSpellEffect` execution split (`FUN_140718120`), CC states, absorbs, and aura visibility (`Spell4.uiFlags`).
- [_COMBAT.md](../protocol/_COMBAT.md) — cast object and target-node lifecycle.

---

## 1. Client vs. Server Execution & Prediction (`FUN_140718120`, `FUN_1404de8d0`) `[code][table]`

### 1.1 Zero Client-Side Dispel Prediction (`FUN_140718120`) `[code]`

1. **Enum registration:** `FUN_1405e8230` (`0x1405e8453`) registers `Spell.CodeEnumSpellEffectType.SpellDispel = 53` (`0x35`, UTF-16 `W"SpellDispel"` at `0x140abba80`), distinct from `SpellForceRemoveChanneled = 51` (`0x33`, `0x140abbac8`) and `SpellForceRemove = 80` (`0x50`, `0x140abbef8`) `[code]`.
2. **Base no-op `CSpellEffect`:** When [0x07F4-SpellGo.md](../protocol/0x07F4-SpellGo.md) (`FUN_14053e5a0 -> FUN_14053d680 -> FUN_140717990`) or [0x0818-SpellTargetAdded.md](../protocol/0x0818-SpellTargetAdded.md) instantiates effects through `FUN_140718120(target_node, spell_effect_info)`, the switch on `*(uint32 *)(effect_rec + 0x10)` (`Spell4Effects.effectType`) has **no case** for `53` (`0x35`), `51` (`0x33`), or `80` (`0x50`) `[code]`. All three fall into `default:`, allocating the base `CSpellEffect` (`vtable 0x140b6e240`), whose apply and remove methods perform **zero aura inspection, selection, or local removal** `[code]`.
3. **Consequence for the server:** Casting a cleanse or purge never strips a `CBuff` locally on the client. Every aura removal, stack decrement, companion state revert (CC, absorb, stat modifier, stealth), proc/refund sub-cast, and combat-log line **must be sent explicitly by the server** `[code]`.

### 1.2 Client Tooltip Reader (`FUN_1404de8d0`) & Absence of Effect Modifiers `[code][table]`

- The **only** function in `WildStar64.exe` that reads `Spell4Effects.dataBits00..09` (`effect_rec + 0x40 + idx * 4`) on an `effectType == 53` row is the Weasel spell-tooltip token resolver `FUN_1404de8d0` (`0x1404de8d0`) `[code]`:
  - `$(eff=<id>.data00rawInt)` and `$(eff=<id>.data01rawInt)` format `*(int32 *)(effect_rec + 0x40)` (`dataBits00`) and `*(int32 *)(effect_rec + 0x44)` (`dataBits01`) with `W"%d"` `[code][table]`.
  - `$(eff=<id>.data00rawintabs)` (`0x1404df490`) computes `abs(v)` (`(v ^ (v >> 31)) - (v >> 31)`) so remove-all dispels authored with `dataBits00 = -1` (such as `29317` / `65831` *Face in the Crowd* and `43923` *Void Slip*) format `|-1| = 1` instead of `"-1"` `[code][table]`.
- Across all rows in `Spell4Modification.tbl` and `Spell4EffectModification.tbl` (Build 16042), **zero** rows target any `effectType == 53` row `[table]`. Tier upgrades on player cleanses/purges (e.g. *Catharsis* T4 raising max debuffs from `2` to `3`, *Antidote* T8 raising max debuffs from `2` to `4`) are authored directly on each tier's own `Spell4Effects.tbl` row `[table]`.

---

## 2. `Spell4Effects.tbl` Schema for `effectType 53` (`SpellDispel`) `[code][table]`

Build 16042 contains **168** `Spell4Effects.tbl` rows with `effectType == 53` across **162** distinct `Spell4.tbl` spells (`damageType = 0`, `parameterType00..03 = 0`, `parameterValue00..03 = 0`, and `dataBits07..09 = 0` on all 168 rows) `[table]`.

### 2.1 Complete Column & `dataBits` Reference `[code][table]`

| Column | Build 16042 Values (`168` rows) | Meaning | Provenance & Evidence |
|---|---|---|---|
| `targetFlags` | `4` (`74`), `2` (`53`), `1` (`31`), `5` (`10`) | **Which unit's auras are dispelled:** `1` = caster (`Self`), `2` = primary target, `4` = AoE targets (`Spell4HitResults` friendly or hostile telegraph/party list), `5` = caster + AoE targets (`1 \| 4`). | `[table]` — proves `effectType 53` is **not** hardcoded to friendly or harmful targets; a single spell can carry one `targetFlags=1/5, db3=38` self/ally cleanse **and** a second `targetFlags=4, db3=36` enemy AoE purge (*Expulsion* T4–T8 `50258..50262`, *Catharsis* T8 `55230`). |
| `delayTime` | `0` (`157`), `150..1000` ms (`11`) | Delay in ms from `SpellGo` (`0x07F4`) before the server evaluates the dispel (e.g. `250` ms on *Catharsis* `36806..55230` and *Expulsion* `47214..50262`; `500` ms on *Arcane Shock* `46160..51631`). | `[table]` |
| `tickTime` / `durationTime` | `0 / 0` (`163`); periodic (`5` rows) | Instant one-shot dispel when `0 / 0`; periodic dispel pulse every `tickTime` ms over `durationTime` ms when `> 0` (`5366`: `2000 / 10000` ms; `76312` *Mending Presence*: `500` ms; `78962`: `250 / 5000` ms). | `[table]` |
| `dataBits00` | `-1` (`3`), `0` (`6`), `1` (`144`), `2` (`3`), `3` (`4`), `4` (`1`), `50` (`6`), `99` (`1`) | **Minimum / guaranteed dispel count (`min_count`, signed `i32`):** paired with `dataBits01` (`max_count`). Fixed-count dispels set `(N, N)` (e.g. `(1, 1)` on *Arcane Shock* T0–T7; `(3, 3)` on `5368` and Stalker *Tactical Retreat* T8 `59732`), while player multi-cleanses use `(1, N)` (`N = 2, 3, 4`) and variable test dispels use `(0, N)` (`5369`: *"Removes between 0 and 3 low power buffs from your target"*). Negative `-1` (`(-1, -1)` on `29317`, `43923`, `65831`) is a sentinel for **remove all matching auras**. | `[table][code]` — `Spell4 5368` vs `5369` text; `FUN_1404de8d0` `data00rawInt` / `data00rawintabs`. Exact server RNG distribution when `0 <= db0 < db1` on non-player spells vs deterministic `up to db1` on `(1, N)` player cleanses is `[unproven]` (see §2.2). |
| `dataBits01` | `-1` (`3`), `1` (`100`), `2` (`36`), `3` (`14`), `4` (`2`), `5` (`2`), `10` (`2`), `99` (`1`), `100` (`1`), `128` (`6`), `999` (`1`) | **Maximum dispel count (`max_count`, signed `i32`):** upper bound on matching auras removed per target (`data01rawInt` in Weasel tooltips: *Catharsis* `"Dispels 2 debuffs"` -> T4 `"Dispels 3 debuffs"`; *Antidote* `"Dispels 2 debuffs"` -> T8 `"Dispels 4 debuffs"`; *Dematerialize* `"Dispels 1 beneficial buff"` -> T4 `"Dispels 2 beneficial buffs"`). Large values (`50..999`) or `-1` strip all matching auras. | `[table][code]` — `FUN_1404de8d0` `data01rawInt` across all player cleanse/purge tooltips. |
| `dataBits02` | `0` (`65`), `2` (`39`), `3` (`33`), `1` (`30`), `4` (`1`) | **Aura selection / ordering mode:**<br>• `1` = **Random** (`5366`: *"Removes a random high power or lower buff"*; `8572/8574/8576`: *"Cures a ... Debuff at random"*).<br>• `2` = **Highest power / priority first** (`5364/5365`: *"Removes a medium/high power or lower buff from your target, most powerful first"*).<br>• `0` = Default mode on modern player cleanses/purges (65 rows; exact tie-break order `[unproven]`).<br>• `3` = Used on `5371`, `73073`, and 31 creature `[Anti-Paladin]/[Neutralizer] Cancel Buff` rows (all 31 carry `Spell4.spell4GroupListId` `504` etc.; exact order `[unproven]`).<br>• `4` = Used once on `76312` *Mending Presence* (`[unproven]`). | `1` and `2`: `[table]`; `0`, `3`, `4`: `[candidate]` / `[unproven]`. |
| `dataBits03` | `38` (`90`), `36` (`76`), `14` (`1`), `39` (`1`) | **Target `Spell.CodeEnumSpellClass` (`Spell4Base.spellClass`, `CSpellBase + 0xf8`):**<br>• `38` (`0x26`) = `DebuffDispellable` (harmful cleanses).<br>• `36` (`0x24`) = `BuffDispellable` (beneficial purges).<br>• `14` (`0x0e`) = `BuffNonDispelRightClickOk` (`27183` *Incite Rebellion* only).<br>• `39` (`0x27`) = `DebuffNonDispellable` (`83871` PvP *Cleanse* only, paired with a second `db3=38` effect). | `[code][table]` — `FUN_1405e8230` (`0x140c2e730`), `FUN_140717990` (`CSpellBase + 0xf8`). |
| `dataBits04` | `0` (`146`), `1` (`21`), `2` (`1`) | `0` on 146 rows; `1` on Warrior *Expulsion* (`47214`, `50255..50262`, except `50260` `eff=177338` which has `2`), `6630`, `8572/8574/8576` (*Cure Corruption/Affliction/Magic*), `37179` (*PvP Remove Buffs*), `71776` (*Soothing Touch*), `76636` (*Dematerialize*), and `82492` (*Clean Coat*). | `[unproven]` — never read by client code (see §2.3). |
| `dataBits05` | `3` (`84`), `2` (`78`), `1` (`6`) | **Maximum dispellable power tier (`1..3`):**<br>• `1` = Low power only (`5363`: *"Removes a low power buff"*).<br>• `2` = Medium or lower power (`5364`: *"Removes a medium or lower power buff"*; used on self-cleanses like *Void Slip* T4+ `58440..58444`, *Homeward Bound* `56975`, *Tactical Retreat* T8 `59732`).<br>• `3` = High or lower power (`5365`: *"Removes a high power or lower buff"*; used on all primary healer/support cleanses and enemy purges). | `[table]` — proven by `Spell4 5363..5366`, `57695` (*Generic Dispel*, three `effectType 53` rows with `db5 = 1, 2, 3`), and `en-US.bin` `71293..71298` (`Low/Mid/High Power buff Test`). Server mapping from aura fields to tier `1..3` is `[unproven]` (§4.2). |
| `dataBits06` | `0` (`164`), `3` (`2`), `23731` (`2`) | `0` on 164 rows; `3` on `37179` (*PvP Remove Buffs*) and `71776` (*Soothing Touch*); `23731` (`Prerequisite.tbl` row `23731`: `type=93, objectId=38`) on Warrior *Expulsion* T4/T5 (`50258`, `50259`) only, cleared back to `0` on T6–T8 (`50260..50262`). | `[unproven]` — never read by client code. |
| `dataBits07..09` | `0` (`168`) | Unused (`0` on every `effectType 53` row). | `[table]` |

### 2.2 Count Semantics (`dataBits00` vs. `dataBits01`) `[table][unproven]`

- **Test spells vs. player tooltips:** Carbine's test spells (`5368` `db0=3, db1=3` *"Removes three low power buffs"* vs `5369` `db0=0, db1=3` *"Removes between 0 and 3 low power buffs"*) establish that `(dataBits00, dataBits01)` was designed as `(min_count, max_count)` `[table]`.
- **Player cleanses with `(1, N)`:** Every multi-aura player cleanse/purge (*Catharsis* `(1, 2)` / `(1, 3)`, *Purify* `(1, 2)` / `(1, 3)`, *Antidote* `(1, 2)` / `(1, 4)`, *Dematerialize* T4+ `(1, 2)`, *Arcane Shock* T8 `(1, 2)`, *Shatter Impairment* T8 `(1, 2)`) sets `dataBits00 = 1` and `dataBits01 = N`, and its tooltip prints **`data01rawInt` (`N`)** unconditionally (*"Dispels 2 debuffs"*, *"Dispels 4 debuffs"*) with no `"1 to N"` range wording `[table][code]`. Whether the server treats `db0 >= 1` with `db2 == 0` as deterministic `"remove up to db1"` (using random `[db0, db1]` only on random test spells like `5369`) is `[unproven]` on the client; deterministic `min(eligible_count, max_count)` when `max_count > 0` (and `eligible_count` when `max_count < 0`) matches every player tooltip `[candidate]`.

### 2.3 Contrast: `effectType 53` (`SpellDispel`) vs. `effectType 80` (`SpellForceRemove`) & `51` (`SpellForceRemoveChanneled`) `[code][table]`

| `effectType` | Enum Name | Global Rows | How Targets Are Matched (`[table]`) | Typical Use |
|---:|---|---:|---|---|
| `53` | `SpellDispel` | `168` | Matches any active aura on the affected unit(s) whose `Spell4Base.spellClass == dataBits03` (`38`, `36`, `14`, or `39`) within power ceiling `dataBits05`, up to count `dataBits01`. | Player cleanses & purges, creature `[Neutralizer]` buff strips, PvP cleanse gadgets. |
| `80` | `SpellForceRemove` | `2,053` (`405` P1) | Matches specific spells regardless of `spellClass` (`37`, `39`, `40`, `0` included): `dataBits00 = 1` (`Spell4Group.tbl` ID in `db1`), `dataBits00 = 2` (`Spell4.tbl` ID in `db1`), `dataBits00 = 3` (`Spell4Base.tbl` ID in `db1`). | *Cancel Sprint* (`26194`), stance/mode swaps, encounter scripts stripping `BuffNonDispellable` (`37`) mechanics (e.g. Datascape *Red/Green/Blue Matrix* `44950..44959` stripped by `44983..44985` -> `423539` *Matrix Dispelled Proxy*). |
| `51` | `SpellForceRemoveChanneled` | `8` P1 | Same ID matching (`db0 = 2` `Spell4`, `db0 = 3` `Spell4Base`, `db1 = ID`), restricted to active channeled casts. | STL *Thunder Call* (`39633`), Medic *Quantum Cascade* (`81649`). |

---

## 3. Player Cleanse & Purge Catalog, Smart AoE Targeting, Procs, & STL Auras `[code][table]`

### 3.1 All Player Class, PvP, & Gadget Cleanses / Purges (Build 16042) `[table]`

Note that several player abilities cast an outer `Spell4` (telegraph/carrier) which triggers a child/sub-spell via `effectType 26` (`Proxy`) that actually holds the `effectType 53` row(s) `[table]`:

| Class / Source | Ability (`Spell4Base`) | Cast `Spell4` -> Dispel `Spell4` (Base / T4 / T8) | `targetFlags` | `(db0, db1, db2, db3, db4, db5, db6)` | AoE Preferred Prereq & Linked Procs (`[table][code]`) |
|---|---|---|---|---|---|
| **Medic** | *Antidote* (`25311`) | `41420` / `52485` (T4) / `52489` (T8) (`tierIndex 1..9`) | `5` (Self + AoE Allies) | Base–T7: `(1, 2, 0, 38, 0, 3, 0)`<br>T8 (`52489`): `(1, 4, 0, 38, 0, 3, 0)` | `prereqAoePref = 43043` (`spellClass == 38`). T4+ (`52485..52489`) restores Focus (`52484`, `59930..59933`) when a debuff is dispelled; AMP *Cleaner* (`57258`) triggers `60817` shield heal on dispel. |
| **Medic** | *Dematerialize* (`25368`) | `41539..52499` -> `79747` (Base–T3); `52496..52500` (T4–T8) | `2` / `4` (Foes) | Base (`79747`): `(1, 1, 0, 36, 0, 3, 0)`<br>T4–T8 (`52496..52500`): `(1, 2, 0, 36, 0, 3, 0)` | `prereqAoePref = 24119` (`spellClass == 36`). Purges enemy `BuffDispellable` (`36`); T8 (`52500`) triggers bonus effect on purge. |
| **Spellslinger** | *Purify* (`23577`) | `38881` / `49751` (T4) / `49755` (T8) (`tierIndex 1..9`; Surged `38882..49764`) | `5` (Self + AoE Allies) | Base–T7: `(1, 2, 0, 38, 0, 3, 0)`<br>T8 (`49755`, `49764`): `(1, 3, 0, 38, 0, 3, 0)` | `prereqAoePref = 43043` (`spellClass == 38`). |
| **Spellslinger** | *Arcane Shock* (`28246`) | `46160` / `51627` (T4) / `51631` (T8) (Surged `46161..51640`) | `4` (AoE Foes, `delay=500ms`) | Base–T7: `(1, 1, 0, 36, 0, 3, 0)`<br>T8 (`51631`, `51640`): `(1, 2, 0, 36, 0, 3, 0)` | Purges enemy `BuffDispellable` (`36`) alongside `Interrupt` (`CCState 22`). |
| **Spellslinger** | *Void Slip* T4–T8 (`21549`) & AMP *Homeward Bound* | `58440..58444` (T4–T8); `56975` (*Homeward Bound*) | `1` (Self) | `(50, 128, 0, 38, 0, 2, 0)` | Strips all medium-or-lower (`db5 = 2`) `DebuffDispellable` (`38`) auras on caster when shifting planes. |
| **Esper** | *Catharsis* (`19991`) | `33270..55221` -> sub-spells `36806` (Base) / `55226` (T4) / `55230` (T8) | `5` (Allies, `delay=250ms`) + T8 `4` (Foes) | Base–T3 (`36806..55225`): `(1, 2, 0, 38, 0, 3, 0)`<br>T4–T8 (`55226..55230`): `(1, 3, 0, 38, 0, 3, 0)`<br>**T8 2nd row (`55230`):** `(1, 1, 0, 36, 0, 3, 0)` | `prereqAoePref = 43043` (`spellClass == 38`). **T8 (`55230`) carries two `effectType 53` rows:** cleanses 3 debuffs on self/allies (`tf=5, db3=38`) AND purges 1 buff on enemies (`tf=4, db3=36`). |
| **Warrior** | *Expulsion* (`29086`) | `47214` (Base) / `50258` (T4) / `50262` (T8) (`tierIndex 1..9`) | `1` / `4` (Allies, `delay=250ms`) + T4–T8 `4` (Foes) | Cleanse (all tiers): `(1, 1, 0, 38, 1, 3, 0)` *(note `50258/50259` `db6=23731`, `50260` `db4=2`)*<br>**T4–T8 2nd row (`50258..50262`):** `(1, 1, 0, 36, 1, 3, 0)` | **T4–T8 carry both cleanse (`db3=38`) and enemy purge (`db3=36`)**. **T8 (`50262`)** stacks counter `58396` per dispelled debuff and triggers `58398 -> 70104/70105/70106` (*Bonus Damage* at `1/2/3` stacks via `Prereq 23734..23736`). |
| **Engineer** | *Shatter Impairment* T8 (`24457`) | `55212` | `1` (Self) | `(1, 2, 0, 38, 0, 3, 0)` | Cleanses 2 `DebuffDispellable` (`38`) auras on self in addition to `CCStateBreak`. |
| **Stalker** | *Stim Drone* T4–T8 (`24354`) | `59605..59609` -> `59613..59617` | `1` (Self) | `(1, 1, 0, 38, 0, 3, 0)` | Cleanses 1 `DebuffDispellable` (`38`) on self. |
| **Stalker** | *Tactical Retreat* T8 (`24192`) | `59732` | `1` (Self) | `(3, 3, 0, 38, 0, 2, 0)` | Cleanses 3 medium-or-lower (`db5 = 2`) `DebuffDispellable` (`38`) auras on self. |
| **Gadget / Rune / PvP** | *Soothing Touch* (`71776`), *Clean Coat* (`82492`), PvP *Cleanse* (`83871`) | `71776`; `82492`; `83871` | `1` / `5` | `71776`: `(1, 1, 0, 38, 1, 3, 3)`<br>`82492`: `(1, 1, 0, 38, 1, 3, 0)`<br>`83871`: `(99, 99, 0, 38, 0, 3, 0)` + `(99, 99, 0, 39, 0, 3, 0)` | `83871` is the **only** spell in Build 16042 with `db3 = 39` (`DebuffNonDispellable`). |

### 3.2 Smart AoE Cleanse / Purge Target Selection (`PrerequisiteType 93`, `FUN_1404a2100`) `[code][table]`

Player AoE cleanses (*Catharsis*, *Purify*, *Antidote*) cap at 5 party/raid targets (`Spell4TargetMechanics`), yet in raids they must prefer allies who actually have a dispellable debuff:

1. **Binary proof (`FUN_1404a2100` `case 0x5d`, `0x1404a2100`):** `PrerequisiteType.tbl` row `93` (`localizedTextIdFailed = 158824`, `"Spell conditions not met"`) walks the candidate unit's active target-node list (`unit + 0x15c8`, `node + 0x18`) and tests `[code][table]`:
   ```c
   // FUN_1404a2100 case 0x5d (PrerequisiteType 93):
   // node -> cast (+0x38) -> Spell4 (+0x138) -> CSpellBase (+0x70) -> spellClass (+0xf8)
   return *(int *)(*(*(*(node + 0x38) + 0x138) + 0x70) + 0xf8) == prereq.objectId00;
   ```
2. **`Spell4.prerequisiteIdAoePreferredTarget`:**
   - *Catharsis* (`36806..55230`), *Purify* (`38881..49755`), and *Antidote* (`41420..52489`) all set `Spell4.prerequisiteIdAoePreferredTarget = 43043`, where `Prerequisite[43043]` is `{ prerequisiteTypeId00 = 93, prerequisiteComparisonId00 = 1, objectId00 = 38 }` (`unit has an active DebuffDispellable aura`) `[table][code]`.
   - Medic *Dematerialize* (`41539..52500`) sets `Spell4.prerequisiteIdAoePreferredTarget = 24119`, where `Prerequisite[24119]` is `{ prerequisiteTypeId00 = 93, prerequisiteComparisonId00 = 1, objectId00 = 36 }` (`unit has an active BuffDispellable aura`) `[table][code]`.
   - Server rule: when selecting up to `maxTargets` units inside an AoE telegraph, the server **must partition candidates passing `prerequisiteIdAoePreferredTarget` ahead of candidates failing it** `[code][table]`.

### 3.3 Stormtalon's Lair (Phase-1 Dungeon) Dispellable Debuffs & Buffs `[table]`

| Encounter / Trash | Spell Name | `Spell4.ID` (`Spell4Base.ID`) | `spellClass` | `tierIndex` / `stackPriority` | `Spell4StackGroup` (`stackCap`, `type`) | Dispel Role |
|---|---|---|---:|---:|---|---|
| **Blade-Wind the Invoker** | *Static Paroxysm* (Normal) | `39955` (`24180`) | `38` (`DebuffDispellable`) | `1` / `100` | `2040` (`cap = 1`, per-unit `1`) | Party cleanse (`db3 = 38`). |
| **Blade-Wind the Invoker** | *Static Paroxysm* (Veteran) | `72358` (`24180`) | `38` (`DebuffDispellable`) | `2` / `200` | `3278` (`cap = 100`, per-unit `1`) | Party cleanse (`db3 = 38`), multi-stacking (`stackCap = 100`). |
| **Stormtalon / Trash** | *Thunderclap* | `70504` (`24178`) | `38` (`DebuffDispellable`) | `1` / `100` | `0` (unstacked) | Party cleanse (`db3 = 38`). |
| **Aethros / Storm-Weaver** | *Electric Charge* | `82986` (`50892`) | `38` (`DebuffDispellable`) | `1` / `100` | `0` (unstacked) | Party cleanse (`db3 = 38`). |
| **Stormtalon's Lair Trash** | *Static Shock* | `83332` (`51133`) | `38` (`DebuffDispellable`) | `1` / `100` | `0` (unstacked) | Party cleanse (`db3 = 38`). |
| **Pell / Invoker Trash** | *Defense Grid* | `29201` (`17488`) | `36` (`BuffDispellable`) | `1` / `100` | `0` (unstacked) | Enemy purge (`db3 = 36`, *Arcane Shock* / *Dematerialize* / *Expulsion* T4+). |
| **Pell / Invoker Trash** | *Charged Shield* | `36042` (`21821`) | `36` (`BuffDispellable`) | `1` / `100` | `0` (unstacked) | Enemy purge (`db3 = 36`). |

---

## 4. Dispel Immunity, Priority Fields, Ordering, & Stack Rules `[code][table][unproven]`

### 4.1 Dispel Immunity Layers `[code][table]`

1. **Innate aura dispel immunity (`Spell4Base.spellClass`, `CSpellBase + 0xf8`):** Across all `41,574` `Spell4Base.tbl` rows in Build 16042 `[code][table]`:
   - `36` `BuffDispellable` (`2,598` rows) — **dispellable** by `db3 = 36` purges **and** right-click cancellable by the player (`0x0802`).
   - `38` `DebuffDispellable` (`1,777` rows) — **dispellable** by `db3 = 38` cleanses (never right-clickable).
   - `14` `BuffNonDispelRightClickOk` (`1,148` rows) — **immune to normal `db3 = 36` purges** (only quest spell `27183` targets `db3 = 14`), **right-click cancellable** by the player (`0x0802`).
   - `37` `BuffNonDispellable` (`5,921` rows) — **100% immune to `effectType 53` AND immune to right-click cancel** (removable only by expiry or explicit `effectType 80 SpellForceRemove`).
   - `39` `DebuffNonDispellable` (`3,023` rows) — **immune to all standard cleanses** (matched only by PvP test/brawl `83871`).
   - `0` (`10,701` rows) and `40` (`18,107` rows, unregistered internal/passive class) — **100% immune to `effectType 53` and right-click cancel**.
2. **Absence of `SpellEffectImmunity` (`effectType 79`) for dispels:** Across all `229` `effectType == 79` rows in `Spell4Effects.tbl`, `dataBits00` (the blocked `effectType`) takes values only in `{0, 1, 2, 3, 4, 8, 10, 12, 27, 29, 31, 32, 33, 46, 60, 64, 118}` — **never `53`** `[table]`. Build 16042 has no buff that grants "dispel protection" to otherwise dispellable auras via `effectType 79` `[table]`.
3. **Unit-level spell/school immunity (`effectType 32` / `0x08F4`):** If an enemy target is invulnerable or immune to the purge spell's `Spell4` school (`0x08F4 UnitIndexedValue` indices `3..9`), the purge cast itself fails to hit that unit and emits [0x0247-CombatLog.md](../protocol/0x0247-CombatLog.md) kind `18` (`CombatLogImmunity`, shown as `"Immune"` by `FloatText.lua`) `[code][lua]`.
4. **Spell-group whitelist on creature purges (`Spell4.spell4GroupListId`):** All 31 creature `[Anti-Paladin]/[Neutralizer] Cancel Buff` spells (`dataBits02 = 3`) carry a non-zero `Spell4.spell4GroupListId` (e.g. `504`), whereas player cleanses/purges leave `spell4GroupListId = 0` `[table]`.

### 4.2 Priority Fields, Selection Order, & Stack Handling (`[table]` vs. `[unproven]`)

What the client tables prove (`[table]`) vs. what remains server-only (`[unproven]`):

1. **Candidate priority column (`Spell4.stackPriority`):**
   - `Spell4.tbl` has column `stackPriority` (`uint32`, loaded at `Spell4 + 0x234`). Across all `Spell4.tbl` rows, `stackPriority` spans `0..1500` (`100` on `72,000+` rows, `200..900` on tiered player/veteran spells where `stackPriority == tierIndex * 100` on ~99% of rows, and `1000..1500` on high-priority boss/raid spells) `[table]`. For example, Normal *Static Paroxysm* (`39955`) has `tierIndex = 1, stackPriority = 100`, whereas Veteran *Static Paroxysm* (`72358`) has `tierIndex = 2, stackPriority = 200` `[table]`.
   - `Spell4.stackPriority` is a `[candidate]` backing input for `dataBits02 = 2` (*"most powerful first"*) and/or `dataBits05` (`1 = low`, `2 = medium`, `3 = high` power ceiling), **but `WildStar64.exe` never reads `Spell4 + 0x234` in any dispel path** `[code][candidate]`. Because almost all combat cleanses/purges use `dataBits05 = 3` (all power tiers allowed), only `dataBits05 = 2` self-cleanses (*Void Slip* T4+, *Homeward Bound*, *Tactical Retreat* T8) depend on the tier `2` vs. tier `3` cutoff (`[unproven]`).
2. **Selection order when multiple eligible auras exist:**
   - `dataBits02 == 1`: uniform random choice among eligible auras (`[table]`).
   - `dataBits02 == 2`: descending power/priority order (`[table]`, tie-breaker `[unproven]`).
   - `dataBits02 == 0` (all player cleanses/purges): exact server ordering (e.g. oldest-applied FIFO, newest-applied LIFO, or `stackPriority` descending then FIFO) is **never evaluated on the client (`[unproven]`)**. Note that on the client UI (`FUN_140717990`), new `CBuff` nodes are prepended at the head of `unit + 0x15f0` (newest-first in `Unit:GetBuffs` and `BuffContainerWindow`) `[code]`.
3. **Stacking auras (`Spell4StackGroup.tbl`) vs. dispel count:**
   - `Spell4StackGroup.tbl` defines `stackCap` and `stackTypeEnum` (`1` = shared stack across casters on target, `2` = independent stack per caster) `[table]`.
   - On the wire, **both** whole-aura removal ([0x0811](../protocol/0x0811-SpellTargetsRemoved.md) + `CombatLogDispel` `removes_single_instance = 0`) and single/partial-stack removal ([0x0813](../protocol/0x0813-SpellTargetStackRemoved.md) + `CombatLogDispel` `removes_single_instance = 1`, `instances_removed = k`) are first-class client paths `[code][lua]`.
   - Whether retail `effectType 53` strips **an entire `casting_id` (all stacks at once)** as 1 dispelled aura or consumes `1` stack per `dataBits01` count (or whether `dataBits04` selects between whole-aura vs. per-instance removal) is **server-only (`[unproven]`)**. Notably, on Veteran *Static Paroxysm* (`72358`, `stackCap = 100`), stripping only 2–4 stacks per cleanse cooldown would not clear a high stack count, strongly favoring whole-aura removal (`0x0811`, `removes_single_instance = 0`, `instances_removed = stack_count`) as the default when `dataBits04 == 0` `[candidate]`.

---

## 5. Client UI, Right-Click Cancel (`0x0802`), & Wire Aura-Removal Contract `[code][lua]`

### 5.1 Client `CBuff` Flags, Borders, Containers, & Tooltips `[code][lua]`

1. **`CBuff + 0x14` bitmask (`FUN_140717990`, `0x140717b90..0x140717c80`):** When a target node creates a visible `CBuff` (`0x60` bytes, prepended to `unit + 0x15f0`), `FUN_140717990` builds `*(uint32 *)(buff + 0x14)` `[code]`:
   - **Polarity (`bits 0..1`):** `0x01` (`Beneficial`) if `(*(uint32 *)(CSpellBase + 0x10c) & 0x04000000) != 0`, else `0x02` (`Harmful`) `[code]`.
   - **Dispel / cancel class (`bits 2..6` from `*(int32 *)(CSpellBase + 0xf8)` = `Spell4Base.spellClass`):**
     - `36` (`BuffDispellable`) -> `0x04`
     - `37` (`BuffNonDispellable`) -> `0x08`
     - `38` (`DebuffDispellable`) -> `0x10`
     - `39` (`DebuffNonDispellable`) -> `0x20`
     - `14` (`BuffNonDispelRightClickOk`) -> `0x40`
     - `0` or `40` -> `0x00` *(important: a buff/debuff with `spellClass` `0` or `40` has `(flags & 0x7c) == 0` and will **not** appear in any `BuffContainerWindow` unless the spell uses `14` or `36..39`!)* `[code]`.
2. **UI container filtering & borders (`FUN_1405ba0b0`, `FUN_1405b98a0`, `FUN_1404692d0`):**
   - `BuffContainerWindow` (`FUN_1405ba0b0` / `FUN_1405bac80`) builds a filter mask from XML attributes (`BeneficialBuffs -> 0x01`, `HarmfulBuffs -> 0x02`, `BuffDispellable -> 0x04`, `BuffNonDispellable -> 0x08`, `DebuffDispellable -> 0x10`, `DebuffNonDispellable -> 0x20`, `BuffNonDispelRightClickOk -> 0x40`) and matches a buff that has one of the sides (`0x03`) asked for and one of the classes (`0x7c`) asked for; a group of which **nothing** is asked for is not tested (`FUN_1404692d0`) `[code]`. The whole window is in [buff-windows.md](buff-windows.md).
   - Stock `RaidFrameBase.lua`, `GroupDisplay.lua`, and `TargetFrame.xml` highlight cleansable debuffs on party/raid members by placing a dedicated `BuffContainerWindow` configured with `HarmfulBuffs="1" DebuffDispellable="1" DebuffNonDispellable="0"` `[lua]`.
   - `BuffWindow::OnRender` (`FUN_1405b98a0` at `0x1405b9b80..0x1405b9c30`): when `ShowBuffTypeBorder` (`wnd + 0x298` bit `11`) is set, draws `BuffOverlaySprite` (`+0x4a0`) for `(flags & 0x4c) != 0` (`14, 36, 37`) and `DebuffOverlaySprite` (`+0x4d0`) for `(flags & 0x30) != 0` (`38, 39`) `[code]`.
   - `ToolTips.lua:2719–2726` calls `splEffect:GetClass()` and prints `Apollo.GetString("Tooltips_Dispellable")` (`"Dispellable"`, `en-US.bin` `469292`) iff `eClass == Spell.CodeEnumSpellClass.BuffDispellable (36)` or `DebuffDispellable (38)` `[lua][table]`.

### 5.2 Player Right-Click Buff Cancellation (C2S `0x0802 CancelBuff`) `[code]`

Right-clicking a buff icon in a `BuffWindow` (`BeneficialBuffBar`, `TargetFrame` player buffs, etc.) does **not** send `0x0801 CancelCast` and does **not** call `GameLib.CancelPlayerBuff` (`GameLib.CancelPlayerBuff` appears in `LuaDocData/data.xml` only and has **zero** string or symbol occurrences in `WildStar64.exe`) `[code]`:

1. **`BuffWindow` mouse-up handler (`FUN_1405ba010`, `0x1405ba010`):** On right-click (`param_2 == 1`), if the window is interactive (`*(byte *)(wnd + 0x1c) & 0x80`), not mid-pulse (`FUN_1405bcf50(wnd) == 0`), and bound to a `CBuff` (`lVar2 = FUN_1405ba0b0(wnd)`) with at least one active `casting_id` (`*(uint64 *)(buff + 0x48) != 0`), it looks up the **last** `casting_id` in the `CBuff`'s cast array (`*(uint32 *)(*(uint64 *)(buff + 0x40) + (*(uint64 *)(buff + 0x48) - 1) * 4)`) in `CSpellManager` (`DAT_140c65b70`, `FUN_140561c30`) and calls **`FUN_14039cda0(world, cast)`** — `FUN_1405ba010` is the **sole caller** of `FUN_14039cda0` in the entire binary `[code]`.
2. **Sender gates in `FUN_14039cda0` (`0x14039cda0`):**
   - Reads `spell_class = *(int32 *)(CSpellBase + 0xf8)` and requires **`spell_class == 14` (`0x0e`, `BuffNonDispelRightClickOk`) OR `spell_class == 36` (`0x24`, `BuffDispellable`)** (`37`, `38`, `39`, `0`, and `40` cannot be right-clicked off) `[code]`.
   - Reads `cast_method = *(int32 *)(CSpellBase + 0x18)` (`Spell4Base.castMethod`). If `cast_method == 10` (`Aura`, persistent radial/group aura), it additionally requires `(uint32)cast[0x2b]` (`*(uint32 *)(cast + 0x158)`, the cast's `caster_unit_id`) `== *(uint32 *)(local_player + 0x08)` — i.e., a player can right-click cancel their **own** `castMethod == 10` aura, but cannot cancel an aura radiated onto them by another unit `[code]`.
   - Sends C2S **[0x0802-CancelBuff.md](../protocol/0x0802-CancelBuff.md)** (`{ u32 casting_id }` from `*(uint32 *)(cast + 0x5c)`) via `FUN_1403f4900` (`0x038C` selector `3`) and makes **no** local change until the server replies `[code]`.
3. **Required server response to `0x0802`:** Validate that `casting_id` currently has a target node on the requesting player (and, if `castMethod == 10`, that the player is its caster) and has `Spell4Base.spellClass` in `{14, 36}`; then remove the player's target node via S2C [0x0811-SpellTargetsRemoved.md](../protocol/0x0811-SpellTargetsRemoved.md) (plus [0x07FE-SpellFinish.md](../protocol/0x07FE-SpellFinish.md) if no targets remain on the cast, and any companion stat/absorb/mount/visual revert messages) `[code]`.

### 5.3 S2C Aura-Removal Messages & Absence of Wire Removal Reason Codes `[code][table]`

When an aura is dispelled by `effectType 53`, stripped by `effectType 80`, or cancelled via `0x0802`, **none of the aura-removal S2C packets carries a dispel/expiry reason enum** (`Spell4CastResult 9 = SpellCountered` is only deserialized by cast-failure/interrupt messages `0x07F9`, `0x07FA`, and `0x07FC`; `0x07FE SpellFinish` hardcodes `reason = 8` `SpellRemoved` in `FUN_1405a5700`) `[code][table]`:

| Scenario | S2C Packet(s) to Send | Exact Client Handler Behaviour (`[code]`) |
|---|---|---|
| **Whole aura cast dispelled / stripped on unit(s)** | 1. **[0x0811-SpellTargetsRemoved.md](../protocol/0x0811-SpellTargetsRemoved.md)** `{ casting_id, unit_count, unit_ids[] }`<br>2. **[0x07FE-SpellFinish.md](../protocol/0x07FE-SpellFinish.md)** `{ casting_id }` *(if cast has 0 remaining targets)*<br>3. Companion state resets (`0x0880`, `0x0938`+`0x093D`, `0x093A`, `0x08F5`, `0x0885`)<br>4. **[0x0247-CombatLog.md](../protocol/0x0247-CombatLog.md)** kind `11` (`CombatLogDispel`, dispels only) | `FUN_1405a5aa0 -> FUN_14053e120 -> FUN_1407177b0`: calls `FUN_140717df0(node, 0)`, subtracting `node->stack_count` (`+0x50`) from `CBuff->stack_count` (`+0x1c`) and removing `casting_id` from `CBuff + 0x40`. If `CBuff` has no casts left, unlinks `CBuff` from `unit + 0x15f0` and fires Apollo **`BuffRemoved(unitTarget, tBuff)`** (`FUN_1405bbef0`, triggering `BuffWindow`'s `BuffRemoved` shrink animation in `FUN_1405b9d00`); if another `casting_id` of the same `(spell4_id, caster_unit_id)` still remains on that `CBuff`, fires **`BuffUpdated`** instead! Destroys the target node and its `CSpellEffect` instances (`FUN_140717fa0`). |
| **Single stack dispelled from a multi-stack cast (without refreshing duration)** | 1. **[0x0813-SpellTargetStackRemoved.md](../protocol/0x0813-SpellTargetStackRemoved.md)** `{ casting_id, target_unit_id }` *(repeat or use `0x0811` if last stack)*<br>2. Recomputed `0x093A` / vitals for `new_stacks`<br>3. **[0x0247-CombatLog.md](../protocol/0x0247-CombatLog.md)** kind `11` (`removes_single_instance = 1`, `instances_removed = k`) | `FUN_1405a5ae0 -> FUN_14053e250 -> FUN_140715870`: decrements `node + 0x50` (`stack_count`) by `1` (clamped at `0`), updates `CBuff + 0x1c`, and fires **`BuffUpdated(unitTarget, tBuff)`** **without** resetting remaining effect/buff timers (`FUN_140453ee0`). *(Do **not** use [0x0810-SpellTargetStacks.md](../protocol/0x0810-SpellTargetStacks.md) to remove stacks on dispel unless the aura's duration is intentionally refreshed, because `0x0810` calls `FUN_1407157f0` which restarts all effect timers!)* |
| **One `CSpellEffect` removed while sibling effects of the same cast stay on target** | **[0x07F5-SpellEffectRemoved.md](../protocol/0x07F5-SpellEffectRemoved.md)** `{ casting_id, target_unit_id, effect_instance_id }` (or **[0x07F7-PlayerEffectRemoved.md](../protocol/0x07F7-PlayerEffectRemoved.md)** on local player) | `FUN_1405a5760` / `FUN_1405a57b0`: removes only the matching `effect_instance_id` (`effect + 0x64`) from the target node and recomputes `CBuff` remaining time from surviving effects. |
| **Natural timed-effect expiry on `castMethod == 10` (`Aura`)** | **[0x0819-SpellTargetEffectsExpired.md](../protocol/0x0819-SpellTargetEffectsExpired.md)** `{ target_unit_id, casting_id }` | `FUN_1405a5b30`: cleans up timed effects (`delay_ms + duration_ms != 0`) on a `castMethod == 10` target node without detaching persistent `duration == 0` effects. Not used for dispels. |

### 5.4 Dispel Combat-Log Announcement (`0x0247 CombatLog` Kind `11` = `CombatLogDispel`) `[code][lua]`

The **sole** wire message that tells the client an aura was *dispelled* (rather than naturally expiring) is S2C **[0x0247-CombatLog.md](../protocol/0x0247-CombatLog.md)** with `type = 11` (`CombatLogDispel`) `[code][lua]`:

1. **Exact wire bit layout (`FUN_14009f500` -> `FUN_14009f0a0`, `143` bits after 6-bit `type = 11`):**

   | # | Bits | Type | Struct Offset (`msg + 8`) | Wire Field | Lua Table Key (`FUN_14060db10`) | Meaning (`[code][lua]`) |
   |---:|---:|---|---|---|---|---|
   | 0 | `1` | `bool` | `+0x00` | `removes_single_instance` | **`bRemovesSingleInstance`** (`0x140b269f0`) | `0` (`false`): whole aura removed (`CombatLog_DispelSingle`, prints spell name `$5n` without count).<br>`1` (`true`): stack/instance count wording (`CombatLog_DispelMultiple`, prints `$+(5)` pluralized with `nInstancesRemoved`). *(Note: `LuaDocData/data.xml:1019` misspells this key as `bRemoveSingleInstance`; both `FUN_14060db10` and `CombatLog.lua:773,794` use **`bRemovesSingleInstance`** with an `s`!)* |
   | 1 | `32` | `u32` | `+0x04` | `instances_removed` | `nInstancesRemoved` (`0x140b26a20`) | Count of instances/stacks removed (`tSpellCount.count` when `bRemovesSingleInstance == true`; pass `1` or removed stack count). |
   | 2 | `18` | `bits` | `+0x08` | `removed_spell_id` | `splRemovedSpell` (`0x140b26a48`) | `Spell4.tbl` ID of the **dispelled buff/debuff** (`FUN_1403d3470` wraps as `Game.Spell` userdata; `CombatLog.lua:765` calls `splRemovedSpell:GetName()`). |
   | 3a | `32` | `u32` | `+0x0c` | `header.caster_unit_id` | `unitCaster` (+ `unitCasterOwner`) | Unit that cast the cleanse/purge spell. |
   | 3b | `32` | `u32` | `+0x10` | `header.target_unit_id` | `unitTarget` (+ `unitTargetOwner`) | Unit from whom the buff/debuff was dispelled. |
   | 3c | `18` | `bits` | `+0x14` | `header.spell_id` | `splCallingSpell` | `Spell4.tbl` ID of the **cleanse/purge spell** (e.g. `41420` *Antidote*, `38881` *Purify*, `36806` *Catharsis*). |
   | 3d | `4` | `bits` | `+0x18` | `header.combat_result` | `eCombatResult` | `GameLib.CodeEnumCombatResult` (`2 = Hit`). |

2. **Client gates (`FUN_1403c3190` at `0x1403c3990..0x1403c39d8`):**
   - `FUN_1403c2ee0(11, caster_unit_id)` drops the entry if `cmbtlog.disableDispel` (`world + 0x7BA8 & 0x20`, synced to the server in [0x00D5-ClientOptionFlags.md](../protocol/0x00D5-ClientOptionFlags.md)) is enabled, or if `cmbtlog.disableOtherPlayers` is enabled and `caster_unit_id` is another controlled unit `[code]`.
   - `FUN_14060b170(&evt)` drops the entry unless either `caster_unit_id` or `target_unit_id` (or either unit's `owner` at `unit + 0x2b0`) is a player/ghost (`unit + 0x80` in `{20, 23}`) `[code]`.
3. **UI presentation (`CombatLog.lua:757–804`, `FloatText.lua`):**
   - `CombatLog:OnCombatLogDispel` formats `CombatLog_BaseSkillUse` (`caster`, bold `splCallingSpell:GetName()`, `target`) followed by `CombatLog_DispelMultiple` (`$+(5)` using `{ name = splRemovedSpell:GetName(), count = nInstancesRemoved }`) when `bRemovesSingleInstance` is `true`, or `CombatLog_DispelSingle` (`$5n` spell name) when `false`, and posts it to `ChatSystemLib.ChatChannel_Combat` `[lua]`.
   - Emit **one `CombatLogDispel` (`0x0247` kind `11`) per dispelled `Spell4` per target** (e.g. if *Purify* strips 2 distinct debuffs from an ally, send two `CombatLogDispel` entries naming each `removed_spell_id`) `[code][lua]`.
   - `FloatText.lua` registers **no** listener for `CombatLogDispel` — dispelling an aura produces a combat-log line and removes/updates the buff icon (`BuffRemoved` / `BuffUpdated`), with no overhead floater text `[lua]`.

---

## 6. Summary of Proven vs. Server-Only (`[unproven]`) Rules

| Aspect | Status | Rule / Finding |
|---|---|---|
| `effectType 53` client execution & prediction | `[code]` | Base `CSpellEffect` (`0x140b6e240`) no-op in `FUN_140718120`; zero client prediction. |
| Harmful vs. beneficial side | `[code][table]` | `targetFlags` (`1, 2, 4, 5`) chooses which unit(s) are checked; `dataBits03` (`Spell4Base.spellClass`: `38` harmful debuffs, `36` beneficial buffs, `14`, `39`) chooses aura category. Single spells (*Expulsion* T4+, *Catharsis* T8) combine both. |
| Dispel count (`dataBits00`, `dataBits01`) | `[code][table]` | `(min_count, max_count)`; `(-1, -1)` or `(50..99, 99..999)` removes all matching auras; Weasel tooltips read `data00rawInt` / `data01rawInt` / `data00rawintabs` (`FUN_1404de8d0`). |
| Selection modes `db2 = 1` & `db2 = 2` | `[table]` | `1` = random; `2` = highest power/priority first. |
| Power ceiling `dataBits05` (`1..3`) | `[table]` | `1` = low, `2` = medium or lower, `3` = high or lower (`Spell4 5363..5366`, `57695`). |
| Smart AoE target preference | `[code][table]` | `Spell4.prerequisiteIdAoePreferredTarget` (`43043` for `spellClass 38`, `24119` for `spellClass 36`) evaluated via `PrerequisiteType 93` (`FUN_1404a2100` `case 0x5d`). |
| Dispel immunity | `[code][table]` | `Spell4Base.spellClass` in `{37, 39, 0, 40}` (and `14` vs `db3=36`); `effectType 79` (`SpellEffectImmunity`) never uses `db0 = 53`; unit `SpellImmunity` (`32` / `0x08F4`) blocks hostile purge hits (`0x0247` kind `18`). |
| Right-click player buff cancel | `[code]` | `BuffWindow` right-click (`FUN_1405ba010 -> FUN_14039cda0`) sends C2S **`0x0802 CancelBuff`** (`u32 casting_id`) iff `spellClass` in `{14, 36}` and (`castMethod != 10` or `caster == local_player`). |
| Dispel wire removal & announcement | `[code][lua]` | Whole cast: `0x0811` (+ `0x07FE` + companion state resets); single stack: `0x0813` (no timer reset); no wire reason code on `0x0811`/`0x07FE`; combat log via `0x0247` kind `11` (`CombatLogDispel`, `bRemovesSingleInstance`). |
| Selection order for `db2 = 0, 3, 4`, `db4` / `db6`, `db5` formula, & multi-stack count consumption | `[unproven]` | Server-only: exact tie-breaker for `db2 = 0` (FIFO vs LIFO vs `Spell4.stackPriority`), exact formula mapping an aura (`Spell4.stackPriority` `[candidate]`) to `db5` power tier `1..3`, meaning of `db4` (`1`/`2` on *Expulsion*) and `db6` (`3`/`23731`), and whether multi-stack `Spell4StackGroup` auras always strip whole-cast (`0x0811`) or 1 stack per count (`0x0813`). |
