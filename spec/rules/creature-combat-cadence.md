---
title: Creature Auto-Attack Cadence, Swing Animation & Dungeon Trash Aggro Audit
status: derived
date: 2026-11-21
client_functions:
  - FUN_14039daf0
  - FUN_14039dd70
  - FUN_1403afb10
  - FUN_1404584b0
  - FUN_1404585c0
  - FUN_1404697a0
  - FUN_14046a3d0
  - FUN_14046a760
  - FUN_14046afc0
  - FUN_14046b1e0
  - FUN_14046bb00
  - FUN_14046cdc0
  - FUN_140483d20
  - FUN_1404852b0
  - FUN_1404a2100
  - FUN_1404cd230
  - FUN_14053d1f0
  - FUN_14053dd00
  - FUN_14053e5a0
  - FUN_140540430
  - FUN_140540b30
  - FUN_140540c10
  - FUN_140541130
  - FUN_140543630
  - FUN_140546c40
  - FUN_140546e60
  - FUN_140549b90
  - FUN_140549e10
  - FUN_14054ee30
  - FUN_140568540
  - FUN_140578460
  - FUN_1405a4e60
  - FUN_1405a51a0
  - FUN_140718120
  - FUN_1407a1820
tables:
  - CCStateAdditionalData.tbl
  - CCStates.tbl
  - Class.tbl
  - Creature2.tbl
  - Creature2ArcheType.tbl
  - Creature2Difficulty.tbl
  - Creature2DisplayInfo.tbl
  - Creature2ModelInfo.tbl
  - Creature2OverrideProperties.tbl
  - Creature2Tier.tbl
  - CreatureLevel.tbl
  - GameFormula.tbl
  - ModelEvent.tbl
  - ModelSequence.tbl
  - Prerequisite.tbl
  - PrerequisiteType.tbl
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4CCConditions.tbl
  - Spell4ClientMissile.tbl
  - Spell4Effects.tbl
  - Spell4GroupList.tbl
  - Spell4Visual.tbl
  - Spell4VisualGroup.tbl
  - SpellCoolDown.tbl
  - UnitProperty2.tbl
  - VisualEffect.tbl
supporting_opcodes:
  - 0x0247
  - 0x07F4
  - 0x07FE
  - 0x07FF
  - 0x0804
  - 0x0876
  - 0x0879
  - 0x087F
  - 0x0880
  - 0x089A
  - 0x0908
  - 0x093A
---

# Creature Auto-Attack Cadence, Swing Animation & Dungeon Trash Aggro Audit

This document specifies how NPC/creature auto-attack spells are described in `ClientData.archive`, how `WildStar64.exe` (Build 16042) animates and processes creature swings, what period combat logs (`186` retail WildStar Logs reports, `74,643` deduplicated enemy cast/damage events) prove about retail server swing intervals, and what client tables and code do (and do not) hold for dungeon trash aggro radii.

---

## 1. Executive Summary & Provenance Boundary `[code][table][retail-log][unproven]`

1. **No Per-Creature Swing Timer or Spell List Exists in Client Tables (`[table][code][unproven]`):**
   - Exhaustive inspection of all 270+ `.tbl` schemas in `ClientData.archive` proves that **`Creature2.tbl` (174 columns), `Creature2ArcheType.tbl` (31 rows), `Creature2Difficulty.tbl` (24 rows), `Creature2Tier.tbl` (27 rows), `Creature2DisplayInfo.tbl`, `Creature2ModelInfo.tbl`, and `UnitProperty2.tbl` (200 rows) contain zero base attack-speed, swing-interval, or auto-attack spell-list columns** `[table]`. There is no `Spell4Behavior.tbl` in `ClientData.archive` `[table]`.
   - `Creature2.creature2FamilyId` (`+0x170`) and `creature2TractId` (`+0x174`) are foreign keys to server-only AI tables not shipped with the client and are never copied into `CCreatureDef` by `FUN_140483d20` / `FUN_1404852b0` `[code][table]`.
2. **Active NPC Auto-Attack `Spell4` Rows Have `castTime = 0`, `spellCoolDown = 0`, and a `1,500 ms` GCD (`[table]`):**
   - Almost all non-deprecated NPC auto-attack rows — including `70285` (*Arcane Bolt*), `34062` (*Arcane Bolt* shared humanoid 2H staff), `70296` (*Peck*), `70297` (*Tear*), `70286` (*Slice*), `70287` (*Slash*), `80244` (*Swing*), and `80245` (*Swipe*) — set `castTime = 0`, `spellCoolDown = 0`, `spellCoolDownId00..02 = 0`, `globalCooldownEnum = 0`, and **`spellCoolDownIdGlobal = 100`** (`SpellCoolDown[100].cooldownTime = 1500 ms`) `[table]`.
3. **Retail Swing Intervals Are Per-Creature Server AI Timers, Not `Spell4` Constants (`[retail-log]`):**
   - Period WildStar Logs prove that **different creatures casting the exact same `Spell4` ID repeat at distinct fixed intervals** `[retail-log]`:
     - `Spell4[70285]` (*Arcane Bolt*) repeats at **`1,638 ms`** on *Thundercall Disciple* (`34690`) and **`1,643 ms`** on *Thundercall Shaman* (`37145`), **`2,182–2,188 ms`** (uninterrupted back-to-back; `3,337–3,498 ms` all-gap median when weaving *Static Paroxysm*) on *Thundercall Storm-Weaver* (`36796` / `37141`), **`2,187 ms`** on *Overseer Drift-Catcher* (`33361` / `33362`), **`2,197 ms`** on *Blade-Wind the Invoker* (`17160` / `33405`), **`2,723 ms`** on *Darkwitch Gurka* (`33049` / `33050`), **`2,937 ms`** on *Blood Pit Necromancer* (`50991` / `50992`), and **`3,444 ms`** on *Voreth Darkwitch* (`32618` / `32619`) `[retail-log]`.
   - Across `50+` dungeon and raid creatures, uninterrupted retail swing intervals cluster into discrete nominal AI tiers (`1.50 s` GCD floor $\to$ **`1,570–1,680 ms`** observed; `2.00 s` $\to$ **`2,100–2,220 ms`**; `2.50–2.75 s` $\to$ **`2,600–2,850 ms`**; `3.00–3.50 s` $\to$ **`2,940–3,590 ms`**), reflecting nominal server AI timers plus `~120–190 ms` server AI decision-tick quantization `[retail-log][candidate]`.
4. **Dual-Swing (`Auto-Attack #1` + `Auto-Attack #2`) Random Alternation (`[table][retail-log]`):**
   - Melee and dual-pistol creatures commonly carry **two** auto-attack `Spell4` IDs (`#1` L2R and `#2` R2L, e.g. *Thunderbeak Fleshripper* `36861`/`37143`: `70296 Peck` + `70297 Tear`; *Thundercall Storm-Watcher* `36862`/`37144`: `70286 Slice` + `70287 Slash`) `[table][retail-log]`.
   - On each swing tick, the server picks `#1` or `#2` at random (`~50/50`: `1,091` *Peck* vs `1,024` *Tear*; `205` *Slice* vs `199` *Slash*), so single-spell-ID gaps follow a geometric mixture of $1T, 2T, 3T, \dots$ (`3,199 ms` / `2,650 ms` per-caster median on Fleshripper), whereas **combined (`#1 + #2`) swing timestamps** reveal the true **`1,636 ms`** (`p25/50/75 = 1575 / 1636 / 2166 ms`, `n = 2,138` gaps) Fleshripper and **`1,653 ms`** (`p25/50/75 = 1576 / 1642 / 2071 ms`, `n = 248` uninterrupted gaps) Storm-Watcher swing cadence `[retail-log]`.
5. **Client Animation Is Strictly One-Shot Per Server Cast (`[code][table]`):**
   - `WildStar64.exe` maintains **zero** auto-repeat loop, swing timer, or expected swing interval for creatures `[code]`. Every swing is triggered explicitly by S2C [0x07FF-SpellStart.md](../protocol/0x07FF-SpellStart.md) $\to$ [0x07F4-SpellGo.md](../protocol/0x07F4-SpellGo.md) $\to$ [0x07FE-SpellFinish.md](../protocol/0x07FE-SpellFinish.md), playing `Spell4VisualGroup.visualEffectIdPrimaryCaster` once at natural `.m3` clip speed and returning to `ModelSequence 151` (`Default_Ready`) `[code][table]`.
   - `Spell4.propertyFlags & 0x02` (`spell_desc + 0x108 & 0x01`) has **only three** `.text` readers in the entire binary (`FUN_14053dd00`, `FUN_14039dd70`, `FUN_14046cdc0`), where it controls **target auto-facing and chest-to-chest head-tracking during the swing**, never repeat timing `[code]`.
6. **Dungeon Trash Aggro Radius Is 100% Server-Only (`[code][table][retail-log][unproven]`):**
   - Neither client tables nor `WildStar64.exe` (`CConManager` `DAT_140c65a10`) contain any proximity aggro radius, level-difference aggro curve, or social assist radius for dungeon trash or open-world mobs, and WildStar Logs event payloads omit `(x, y)` unit coordinates on dungeon pulls `[code][table][retail-log][unproven]`.

---

## 2. Table Audit (`Spell4`, `Creature2`, `UnitProperty2`, `Spell4Effects`, `CCStates`) `[table][code]`

### 2.1 `Spell4.tbl` & `Spell4Base.tbl` Auto-Attack Fields `[table][code]`

Across all `66,383` rows of `Spell4.tbl`:
- **`propertyFlags & 0x02` (`+0x160`):** Set on **`18,466`** `Spell4` rows, including **`6,209` of `6,444`** rows whose internal `description` contains `"Auto-Attack"` / `"Auto Attack"` and all 6 player `Class.tbl` `spell4IdAttackPrimary00` (`55543`, `40510`, `960`, `55533`, `55198`, `55665`) and `spell4IdAttackUnarmed00/01` (`26434`/`26435`, `40595`/`40596`) rows `[table]`. In `FUN_140568540` (`0x140568540`), `Spell4.propertyFlags` (`puVar2[0x58]`) is bit-permuted into the runtime descriptor at `*(uint *)(*(spell + 0x70) + 0x108)`:
  - `Spell4.propertyFlags & 0x02` (`>> 1`) $\to$ **`spell_desc + 0x108` bit `0` (`& 0x01`)** `[code]`.
  - `Spell4.propertyFlags & 0x04` (`>> 2`) $\to$ `spell_desc + 0x108` bit `1` (`& 0x02`) `[code]`.
  - `Spell4.propertyFlags & 0x01` (`<< 2`) $\to$ `spell_desc + 0x108` bit `2` (`& 0x04`) `[code]`.
  - `Spell4.propertyFlags & 0x20` (`>> 5 << 11`) $\to$ `spell_desc + 0x108` bit `11` (`& 0x800`, post-`SpellGo` snap-face toward target for local player in `FUN_14053e5a0`) `[code]`.
- **`Spell4GroupList.tbl` (`spell4GroupListId`, `+0x138`):** **`4,881`** `Spell4` rows (`3,185` of which also set `propertyFlags & 0x02`) belong to one of **`168`** `Spell4GroupList` rows containing **`spellGroupId = 333`** (the NPC auto-attack spell group):
  - **`Spell4GroupList[656]`** (`{6, 9, 149, 26, 333}`): standard **ranged** NPC auto-attacks (`70285`, `34062`, `70196`, `51965`, `70201`, `70203`, `70213`, `38458`), where `149` = Ranged `[table]`.
  - **`Spell4GroupList[657]`** (`{6, 9, 134, 333}`): standard **melee** NPC auto-attacks (`70296`, `70297`, `70286`, `70287`, `71002`, `71003`, `39580`, `37282`, `39184`, `70193`, `70236`, `70237`), where `134` = Melee `[table]`.
- **`castTime` (`+0x1c`), `spellCoolDown` (`+0x24`), and `spellCoolDownIdGlobal` (`+0x128`):**
  - Standard NPC auto-attacks have `castTime = 0` and `spellCoolDown = 0` (`spellCoolDownId00..02 = 0`); only `58` legacy `[OLD]`/`[DELETE]`/`[DEPRECATED]` rows (`IDs 307..370` and test abilities) carry a non-zero `spellCoolDown` (`2000–3000 ms`, `SpellCoolDown[53/54/64]`) `[table]`.
  - **`15,838`** of the `18,466` `propertyFlags & 0x02` spells use `globalCooldownEnum = 0` (`spell_desc + 0x24`) and **`spellCoolDownIdGlobal = 100`** (`spell_desc + 0x28`), where **`SpellCoolDown[100].cooldownTime = 1500 ms`** `[table][code]`.
  - Specific NPC auto-attacks override `castTime` or bypass GCD: e.g. `51965` (*Arcane Bolt*, `castTime = 750 ms`), `39580` (Stormtalon *Chomp*, `castTime = 483 ms`, `castMethod = 8`, `globalCooldownEnum = 3`, `spellCoolDownIdGlobal = 0`), `52704` (*Firebolt*, `266 ms`), `52852` (*Mystical Bolt*, `333 ms`), `75578` (*Boneclaw*, `400 ms`), `56473` (*Corruption Shock*, `633 ms`), `75580` (*Crushing Blow*, `1400 ms`), and `75439` (Laveka *Spirit Shock*, `castTime = 400 ms`, `propertyFlags = 0x400000`, `spell4GroupListId = 656`, `globalCooldownEnum = 3`, `spellCoolDownIdGlobal = 0`, allowing its `1,432 ms` `< 1.5 s` cadence) `[table][retail-log]`.

#### Reference Stormtalon's Lair & Shared Auto-Attack `Spell4` Rows `[table]`

| `Spell4.ID` | UI Name (`en-US.bin`) | Internal `Spell4.description` | `castTime` | `spellCoolDown` | `GCD` (`SCD`) | `maxRange` | `pFlags` | `SGL` | `Spell4Effects` Scaling & Difficulty Gates |
|---:|---|---|---:|---:|---:|---:|---:|---:|---|
| `70285` | `Arcane Bolt` | `[STL] Trash - 2HL Staff - Auto-Attack - Tier 1` | `0 ms` | `0 ms` | `1500 ms` (`100`) | `15.0 m` | `0x2` | `656` | Magic (`dt=2`): **`1.10x`** Normal (`Prereq 14409`) / **`1.75x`** Vet (`Prereq 14893`) `[table]`. |
| `80173` | `Arcane Bolt` | `[STL] Trash - 2HL Staff - Auto-Attack - Tier 2` | `0 ms` | `0 ms` | `1500 ms` (`100`) | `5.0 m` | `0x2` | `656` | Magic (`dt=2`): **`1.10x`** Normal / **`1.75x`** Vet (melee-range fallback variant) `[table]`. |
| `34062` | `Arcane Bolt` | `[AUTO-ATTACK](ct) Humanoid Shared 2H Staff - Auto-Attack - Tier 1` | `0 ms` | `0 ms` | `1500 ms` (`100`) | `25.0 m` | `0x2` | `656` | Magic (`dt=2`): **`1.00x`** (`Prereq 30526`: `Type 179 <= 6`) / **`1.20x`** (`Prereq 30527`: `Type 179 >= 7`) — open-world shared humanoid staff swing `[table]`. |
| `70296` | `Peck` | `[STL] Trash - Vulcarrion - Auto-Attack #1 - Tier 1` | `0 ms` | `0 ms` | `1500 ms` (`100`) | `5.0 m` | `0x2` | `657` | Physical (`dt=0`): **`1.00x`** Normal (`Prereq 14409`) / **`1.20x`** Vet (`Prereq 14893`) `[table]`. |
| `70297` | `Tear` | `[STL] Trash - Vulcarrion - Auto-Attack #2 - Tier 1` | `0 ms` | `0 ms` | `1500 ms` (`100`) | `5.0 m` | `0x2` | `657` | Physical (`dt=0`): **`1.00x`** Normal (`Prereq 14409`) / **`1.20x`** Vet (`Prereq 14893`) `[table]`. |
| `70286` | `Slice` | `[STL] Trash - 1H Sword - Auto-Attack #1 - Tier 1` | `0 ms` | `0 ms` | `1500 ms` (`100`) | `5.0 m` | `0x2` | `657` | Physical (`dt=0`): **`1.00x`** Normal (`1.75x` on Sentinel `36758`/`37140` via `Prereq 33551`) / **`1.20x`** Vet (`Prereq 14893`) `[table]`. |
| `70287` | `Slash` | `[STL] Trash - 1H Sword - Auto-Attack #2 - Tier 1` | `0 ms` | `0 ms` | `1500 ms` (`100`) | `5.0 m` | `0x2` | `657` | Physical (`dt=0`): **`1.00x`** Normal (`1.75x` on Sentinel `36758`/`37140` via `Prereq 33551`) / **`1.20x`** Vet (`Prereq 14893`) `[table]`. |
| `80244` | `Swing` | `[STL] Trash - Elemental - Auto-Attack #1 - R2L - Tier 1` | `0 ms` | `0 ms` | `1500 ms` (`100`) | `7.0 m` | `0x2` | `657` | Physical `120°` `6 m` cleave: **`1.00x`** Normal / **`1.20x`** Vet `[table]`. |
| `80245` | `Swipe` | `[STL] Trash - Elemental - Auto-Attack #2 - L2R - Tier 1` | `0 ms` | `0 ms` | `1500 ms` (`100`) | `7.0 m` | `0x2` | `657` | Physical `120°` `6 m` cleave: **`1.00x`** Normal / **`1.20x`** Vet `[table]`. |
| `39580` | `Chomp` | `[STL] e314 - (N/V) Stormtalon - Auto-Attack #2 - Tier 1` | `483 ms` | `0 ms` | `None` (`gcdEnum=3`) | `7.0 m` | `0x400002` | `657` | Physical `65°` `13 m` cleave (`3.162x`) + `Effect[179092]` (`effectType = 26` Proxy on Vet `Prereq 14893` $\to$ casts `70501` *Electric Charge*) `[table]`. |

> [!NOTE]
> **Normal vs. Veteran Prerequisite Sharing (`[table][code]`):** `PrerequisiteType[143]` has error string `LocalizedText[206225] = "Difficulty requirement not met"` (`FUN_1404a2100` `case 0x8f`). Stormtalon's Lair Normal (L20) and Veteran (L50) creatures share the same auto-attack `Spell4` IDs (`70285`, `70286`, `70287`, `70296`, `70297`, `80244`, `80245`, `39580`) and switch damage multipliers via `Prerequisite[14409]` (`Type 143 == 0`, Normal) vs. `Prerequisite[14893]` (`Type 143 == 1`, Veteran) on `Spell4Effects.prerequisiteIdCasterApply` `[table][code]`.

---

### 2.2 `UnitProperty2[133]` (`NPCSpellExecutionFreqMultiplier`) & Interval Polarity `[table][code]`

`UnitProperty2.tbl` defines two timing multipliers in the 197-slot `CUnit` property array (`unit + 0x5c0 + propId * 8`; see [creature-stats.md](creature-stats.md)):

| `propId` | Enum / Description | `defaultValue` | `CreatureLevel[101]` | `Arch` / `Diff` / `Tier` | `.text` Combat Readers (`WildStar64.exe`) | Role & Polarity |
|---:|---|---:|---:|---:|---|---|
| `133` | `NPCSpellExecutionFreqMultiplier` | `1.0` | `1.0` | `1.0` (all rows) | **Zero** (`+0x9e8`/`+0x9ec` has 0 `CUnit` readers) `[code]` | **Server-only NPC attack/spell interval multiplier** (`< 1.0` = faster, `> 1.0` = slower) `[table][code]`. |
| `136` | `Spell4CooldownTimeMultiplier` | `1.0` | `1.0` | `1.0` (all rows) | 10 `CUnit` readers (`FUN_14046a810`, `FUN_14046b1e0`, `FUN_1405ea630`, etc. at `+0xa04`) `[code]` | Spell cooldown duration multiplier (`1.0 - CooldownReduction`; does **not** scale `0 ms` auto-attack cooldowns) `[code][table]`. |

#### Proof of `prop[133]` Interval Polarity (`[table]`)

Despite the word `Freq` in its internal enum name, `Spell4Effects` (`effectType = 11`, `dataBits00 = 133`) and `en-US.bin` tooltips prove that **`prop[133]` scales the delay/interval between NPC attacks** ($\text{interval}_{\text{effective}} = \text{interval}_{\text{base}} \times \text{prop}[133]$):
- **Attack-speed buffs decrease `prop[133]` below `1.0`:**
  - `Spell4[83231]` (*Rash Response*, `op = 1`, `f2 = 0.80`): *"reduces time between attacks by 20% per stack"* `[table]`.
  - `Spell4[83507]` (*Rageaholic's Resolve*, `op = 1`, `f2 = 1.00, f3 = -0.02`/stack): *"Reduces time between basic attacks by 2% per stack"* `[table]`.
  - `Spell4[61296]` / `71947` / `72044` (*Enraged*, `op = 1`, `f2 = 0.80`): *"Damage and attack speed increased by 20%"* `[table]`.
  - `Spell4[87254]` / `87574` (*Fisticuffs*, `op = 1`, `f2 = 0.80`): *"Increases attack speed by `$(eff=227894.data02pctSub)`"* (`1 - 0.80 = 20%`) `[table]`.
  - `Spell4[87639]` (*Berserk*, `op = 1`, `f2 = 0.25`): *"Increases attack speed by `$(eff=229340.data02pctSub)`"* (`1 - 0.25 = 75%`) `[table]`.
  - `Spell4[7138..7255]` (*Frenzied Acceleration* T1–T12): `f2 = 0.98` down to `0.76` `[table]`.
  - `Spell4[25855]` (*Earth Force*), `25874` (*Blood Lust*), `26199` (*Enrage*): `f2 = 0.75` `[table]`.
- **Attack-speed slows increase `prop[133]` above `1.0`:**
  - `Spell4[5552]` / `24556..24605` (*Drudge*, `op = 2`, `f2 = 1.25`): *"Drudge: Increases the amount of time it takes to perform any attack."* `[table]`.
  - *(Authoring caveat: a small group of early open-world creature spells — `6669`/`6746`/`7042` *Lethargic Attacks* `f2=0.70`, `6706`/`6919` *Crippling Attack*/*Slow* `f2=0.75`, and `6699`/`6914`/`8114` *Enrage*/*Frenzy* `f2=1.20` — were authored with inverted values in `Spell4Effects.tbl` `[table]`.)*
- **`Creature2OverrideProperties.tbl`:** Zero dungeon or raid creatures override `prop[133]`; across all `32,124` override rows, `unitPropertyIndex = 133` appears on only 8 non-combat Wilderrun/Auroria flavor creatures (`Creature2` `49549, 50516, 51314, 51315, 56035, 56060, 56926, 57104`, all set to `0.1`) `[table]`.

---

### 2.3 `Spell4Effects` `effectType = 35` (`NpcExecutionDelay`) `[table][code]`

`SpellEffectType[35]` (`NpcExecutionDelay`) appears on **`3,288`** `Spell4Effects` rows (`targetFlags = 1` self/caster) and uses the base no-op `CSpellEffect` vtable (`FUN_140718120`) on the client `[code][table]`. On the server, it pauses the casting NPC's AI spell/auto-attack scheduler for `durationTime` ms (`delayTime` ms after cast) so creatures leave telegraph recovery windows after special abilities `[table][candidate]`:
- Examples: `37282` (Grond *Chomp*: `durationTime = 1500 ms`), `70288` (*Nanite Empowerment*: `durationTime = 2000 ms`), `39633` (Stormtalon *Thunder Call*: `effectType = 35`) `[table]`.
- Standard basic auto-attack spells (`70285`, `34062`, `70296`, `70297`, `70286`, `70287`, `80244`, `80245`) have **zero** `effectType = 35` rows `[table]`.

---

### 2.4 Crowd Control States & `Spell4CCConditions` on Auto-Attacks `[code][table]`

In `FUN_1403afb10` (`0x1403afb10`), `Spell4.spell4CCConditionsIdCaster` (`spell_desc + 0x148..0x150` from `Spell4CCConditions.tbl`) gates spell execution against the caster's active CC state slots (`unit + 0x2d8 + ccStateId * 0x10`):
- Nearly all NPC auto-attacks (`70285`, `34062`, `70296`, `70297`, `70286`, `70287`, `80244`, `80245`, `39580`) reference **`Spell4CCConditions[1]`** (`ccStateMask = 0x0d0d1363`, `ccStateFlagsRequired = 0`), which blocks casting while in:
  - `Stun (0)`, `Sleep (1)`, `Polymorph (5)`, `Fear (6)`, `Hold (7)`, `Knockdown (8)`, `Vulnerability / MoO (9)`, `Disable (12)`, `Knockback (16)`, `Pull (18)`, `Position Switch (19)`, `Subdue (24)` (checked when `Spell4Base.weaponSlot != 3`), `DisableCinematic (26)`, and `Ability Restriction (27)` `[code][table]`.
- **Silence (`CCState 4`) and Disarm (`CCState 3`) nuance (`[code][table]`):**
  - `Spell4CCConditions[1]` (`0x0d0d1363`) clears bit `4` (`Silence`), so Silenced caster NPCs continue auto-attacking `[code][table]`.
  - `Spell4CCConditions[1]` also clears bit `3` (`Disarm`), whereas player weapon attacks (`55543` Warrior *Sword Strike*) use **`Spell4CCConditions[4]`** (`0x0d0d136b`, adding bit `3`) and `FUN_1403afb10` only rejects `Disarm` when `(ccStateMask & 0x08) != 0` and `Spell4Base.weaponSlot` (`spell_desc + 0xf4`) is `1` or `2` `[code][table]`. Because NPC auto-attack `Spell4Base` rows leave `weaponSlot = 0`, any Disarm suppression of NPC melee swings on retail is enforced by server AI (`Creature2` weapon flags / `CCStateAdditionalData` rows `18, 92, 93, 120`), not by `Spell4CCConditions[1]` `[code][table][unproven]`.
- **`Blind` (`CCState 15`):** Does not halt swing cadence; `CCStateAdditionalData` rows `19` (`0.20`), `178` (`0.50`), and `136` (`1.00`) apply an outgoing deflect/miss chance on the server `[table][candidate]`.
- **`Daze` (`CCState 23`):** Movement-speed reduction (`CCStateAdditionalData` `ccStatesId = 21` `dataFloat00` slow fraction); does not slow auto-attack intervals `[table]`.

---

## 3. Client Binary Execution & Auto-Attack Animation `[code][table]`

### 3.1 Complete `.text` Audit of `Spell4.propertyFlags & 0x02` (`spell_desc + 0x108 & 0x01`) `[code]`

Binary-wide instruction scanning of `WildStar64.exe`'s `.text` section (`0x140001000..0x140960000`) finds **exactly three** instructions testing bit `0` (`0x01`) of `spell_desc + 0x108` (unpacked from `Spell4.propertyFlags & 0x02` in `FUN_140568540`):

1. **`FUN_14053dd00` (`0x14053de21`, `CCastingSpell::OnStart`):**
   - When `caster == world->controlled_unit` (`+0x6490`), calls `FUN_14039dd70(world, spell, cast_dur_ms + 1000, 0)` `[code]`.
   - When `caster != world->controlled_unit` (remote players and creatures), calls `FUN_14046bb00(caster, target_unit_id, cast_dur_ms + 1000, 0)` `[code]`. Inside `FUN_14046bb00` (`0x14046bb00`), line `if (param_3 != 0 && *(int *)(caster + 0xd50) != 0 ...)` immediately exits for all server-simulated remote units (`caster + 0xd50 == 0`) `[code]`. (On locally simulated units, it emits `EntityCommand 0x12` `SetDirectionTarget` and sets `unit + 0x1620 = target_unit_id` for `cast_dur_ms + 1000` ms `[code]`.)
2. **`FUN_14039dd70` (`0x14039ddf1`):**
   - Local-player auto-face helper: checks `Combat_EnableAutoFaceTarget` / `Combat_EnableFollowTarget` CVars (`DAT_140c44d40` / `DAT_140c44d80`) and calls `FUN_14046bb00` or `FUN_14039daf0` (`EntityCommand 0x0e` yaw snap) `[code]`.
3. **`FUN_14046cdc0` (`0x14046d83e`, `CUnit` per-frame animation & head/torso look-at update):**
   - Normally, an active spell cast (`FUN_1404695e0(unit) != 0`) freezes the unit's procedural chest/head look-at vector (`unit + 0x1360..0x136c`, computed between caster and target `ModelAttachment 8` `CHEST`). When `(spell_desc->flags_108 & 0x01) != 0` (`Spell4.propertyFlags & 0x02`), `FUN_14046cdc0` **continues updating `unit + 0x1360..0x136c` toward `unit + 0x108` (`GetTarget()`) throughout the auto-attack animation** `[code]`.

**Conclusion (`[code]`):** `Spell4.propertyFlags & 0x02` is purely a **target-tracking / auto-facing basic-attack flag** on the client. Neither `FUN_14053dd00` nor any other client function schedules a follow-up swing or expects a fixed creature swing interval.

---

### 3.2 Wire-to-Animation Lifecycle of a Creature Auto-Attack `[code][table]`

Each individual creature swing is driven end-to-end by server packets:

1. **Cast Start (`S2C 0x07FF SpellStart` $\to$ `FUN_1405a51a0` $\to$ `FUN_14053d1f0` / `FUN_14053dd00` / `FUN_140540c10`):**
   - For `castTime == 0` swings (`FUN_1407a1820 == 0` and `use_target_cast_info == 0`), `FUN_14053dd00` skips `FUN_1404697a0`, so **no cast bar** (`unit + 0x1600`) is shown `[code]`. (For `castTime > 0` auto-attacks such as `51965` `750 ms` or `39580` `483 ms`, `unit + 0x1600 = casting_id` is set until `0x07F4` / `0x07FE` clears it `[code]`.)
   - `FUN_140540c10` looks up `Spell4VisualGroup[cast->visual_group_id]` (`cast + 0x348`) and plays `visualEffectIdPrimaryCaster` (`+0x94` $\to$ `VisualEffect.tbl` $\to$ `ModelSequence.tbl`) via `FUN_140543630` $\to$ `FUN_140578460` as a **one-shot** animation layer at `VisualEffect.modelScale = 1.0` (`duration = 0` = natural `.m3` clip length) `[code][table]`:
     - `70285` / `34062` (*Arcane Bolt*): `SVG[13967]` / `SVG[7377]` $\to$ `VE[31849]` $\to$ `ModelSequence[6017]` (`2HL_NPCTelegraph_Action_04a`) `[table]`.
     - `70286` / `70287` (*Slice* / *Slash*): `SVG[12711]` / `SVG[12713]` $\to$ `VE[4461]` / `VE[4464]` $\to$ `ModelSequence[1522]` (`1H_Attack_L2R`) / `ModelSequence[1523]` (`1H_Attack_R2L`) `[table]`.
     - `70296` / `70297` (*Peck* / *Tear*): `SVG[11727]` / `SVG[11728]` $\to$ `VE[1372]` / `VE[1369]` $\to$ `ModelSequence[1515]` (`Default_Attack_L2R`) / `ModelSequence[1516]` (`Default_Attack_R2L`) `[table]`.
     - `80244` / `80245` (*Swing* / *Swipe*): `SVG[12337]` / `SVG[12336]` $\to$ `VE[3408]` / `VE[3409]` $\to$ `ModelSequence[1714]` (`Default_Hover_Attack_D2U`) / `ModelSequence[1715]` (`Default_Hover_Attack_U2D`) `[table]`.
2. **Hit Resolution, Missile Release & Deferred Combat Log (`S2C 0x07F4 SpellGo` $\to$ `FUN_1405a4e60` $\to$ `FUN_14053e5a0`):**
   - `FUN_140546e60` spawns `Spell4ClientMissile` entries (`FUN_140549b90` / `FUN_140549e10`). Ranged bolts such as `SCM[10173]` / `SCM[4742]` (*Arcane Bolt*, `speedMps = 100`) set `modelEventIdDelayedBy = 2` (`ModelEvent[2] = Hit`), and melee impacts (`Spell4Visual` stage `4`) set `modelEventIdDelay = 2` (`Hit`) `[code][table]`.
   - Both query `FUN_140540b30(cast, 2)` for the `Hit` keyframe timestamp (typically `~450–550 ms` into the `.m3` attack animation) before releasing the projectile, playing target wound sequences (`ModelSequence 150` `Default_Wound`), and flushing queued [0x0247-CombatLog.md](../protocol/0x0247-CombatLog.md) damage floaters (`cast + 0x48` in `FUN_140541130`) `[code][table]`.
   - **Why retail combat logs occasionally show a `(T - ~480 ms, T + ~480 ms)` gap pair (`[code][retail-log]`):** When a creature's model is camera-culled or playing an animation without `ModelEvent 2`, `FUN_140540b30` returns `0 ms`, flushing that swing's `CombatLogDamage` Lua event immediately (`~480 ms` earlier than buffered swings) while the next rendered swing flushes at `+480 ms` — producing pairs such as `1,156 ms` followed immediately by `2,138 ms` (`1156 + 2138 = 3,294 ms = 2 × 1,647 ms`) on a rock-steady `1,644 ms` server clock `[code][retail-log]`.
3. **Cooldowns & Cast Teardown (`FUN_14046afc0`, `FUN_14046b1e0`, `S2C 0x07FE SpellFinish`):**
   - `FUN_14046afc0` only predicts GCD on `world->player` (`+0x78`), and `FUN_14046b1e0` is a no-op when `spellCoolDown == 0` and `spellCoolDownId00..02 == 0` `[code]`.
   - When the one-shot `.m3` attack sequence finishes, `FUN_14046cdc0` returns the creature to its combat idle (`ModelSequence 151` `Default_Ready` while `unit + 0x2ac != 0`) until the next server `0x07FF` arrives `[code][table]`.

---

## 4. Period Evidence: Retail WildStar Logs Cadence & Sourced Intervals `[retail-log][table]`

### 4.1 Dataset & Measurement Methodology `[retail-log]`

- **Dataset:** `186` retail WildStar Logs reports (`74,643` deduplicated enemy `begincast`, `cast`, and `damage` events across `2,036` enemy caster instances), comprising the local dungeon/raid combat-log archive plus 4 complete full-dungeon Stormtalon's Lair trash+boss runs fetched via the WildStar Logs v1 API (`kx3AJBrZaFTyvz14`, `kPALWR4pmVKtr6Gj`, `jgdtPk8x1TYrChym`, `jbZXW7TCtqwrK8MG`) `[retail-log]`.
- **Event Hygiene:**
  - Multi-target AoE cleave hits from a single swing (`< 150 ms` apart on the same caster instance, e.g. `80244` *Swing* / `80245` *Swipe* or `39580` *Chomp*) are collapsed to one swing timestamp; where `type == "cast"` events are present, exact cast-completion timestamps are used `[retail-log]`.
  - Caster timelines are segmented into separate pulls whenever silence exceeds `15,000 ms` `[retail-log]`.
  - Triggered proxy effects (such as `70501` *Electric Charge*, fired `+90..180 ms` after Stormtalon's `39580`/`41906` *Chomp* via `Effect[179092]`) and channeled/cooldown specials that happen to set `propertyFlags & 0x02` (`70148` *Rampage*, `31283` *Hookshot*, `63260` *Static Shock*, `59249` *Shred*) are excluded from basic-swing timestamps and treated as intervening special abilities `[table][retail-log]`.
- **Two Complementary Combined Metrics + Single-Spell Metric:**
  1. **Single-Spell-ID Per-Caster Median (`single_med`):** Literal median gap per caster for one `Spell4` ID in isolation. On dual-swing (`#1 + #2`) creatures, this measures the geometric return time of a 50% coin flip ($\mathbb{E}[\Delta t] = 2T$, with `p25` $\approx 1T$ back-to-back `#1 -> #1` and `p50` $\approx 1.6T\text{–}2.0T$) `[retail-log]`.
  2. **Combined (`#1 + #2`) Uninterrupted Swing Interval (`pure_med`, plus `p25 / p50 / p75`):** Median per-caster gap between consecutive auto-attacks (`#1` or `#2` combined) with **zero** intervening special-ability casts/ticks (`<= 8,000 ms`). **This is the creature's true base server auto-attack cadence** `[retail-log]`.
  3. **Combined (`#1 + #2`) All-Gap Per-Caster Median (`all_med`):** Median per-caster gap across all in-pull swings (`<= 15,000 ms`), including pauses while casting special abilities (such as *Static Paroxysm* on *Storm-Weaver* or `3,000 ms` *Hack and Slash* on *Storm-Watcher*) `[retail-log]`.

> [!NOTE]
> **Why `34062` Has Zero Dungeon-Log Hits (`[table][retail-log]`):** `Spell4[34062]` (`[AUTO-ATTACK](ct) Humanoid Shared 2H Staff - Auto-Attack`) is the open-world humanoid 2H-staff auto-attack (`targetMaxRange = 25 m`, `Prerequisite 30526/30527` `Type 179`), whereas Stormtalon's Lair 2H-staff Pell (*Thundercall Storm-Weaver*, *Shaman*, *Disciple*, *Overseer Drift-Catcher*, *Blade-Wind*) cast `[STL]` **`70285`** (`targetMaxRange = 15 m`) `[table][retail-log]`. In 2017+ Prime-scaled dungeon logs, the server's Prime spell-pool scaler occasionally substitutes visually identical cross-dungeon equivalents (`70196` `[SK]` *Arcane Bolt* or `51965` `[KV]` *Arcane Bolt*) at the **same** per-creature cadence (`2,188 ms` on *Storm-Weaver*, `1,650 ms` on *Shaman*, `1,635 ms` on *Disciple*) `[retail-log]`.

---

### 4.2 Table 4A — Per-Spell-ID Median Gaps for Target & Reference Spell IDs `[retail-log][table]`

| `Spell4.ID` | Spell Name | Creature (`Creature2` Normal / Vet) | Pulls (Casters) | Swings | Single-ID `med(caster_med)` | Single-ID Gap `p10 / p25 / p50 / p75` | Interpretation |
|---:|---|---|---:|---:|---:|---:|---|
| `70285` | `Arcane Bolt` | *Thundercall Storm-Weaver* (`36796` / `37141`) | `42` | `306` | **`3,337 ms`** | `2005 / 2180 / 2662 / 4618 ms` | Single-spell caster; weaves *Static Paroxysm* (`72358`/`39955`). Uninterrupted `70285 -> 70285` cadence = **`2,182 ms`** (`p25/50/75 = 2035/2180/2213 ms`, `n=93`) `[retail-log]`. |
| `70285` | `Arcane Bolt` | *Blade-Wind the Invoker* (`17160` / `33405`) | `36` | `306` | **`2,205 ms`** | `1727 / 2162 / 2199 / 5158 ms` | Single-spell caster; uninterrupted = **`2,194 ms`** (`n=237`) `[retail-log]`. |
| `70285` | `Arcane Bolt` | *Overseer Drift-Catcher* (`33361` / `33362`) | `7` | `57` | **`2,639 ms`** | `1705 / 2169 / 2225 / 4144 ms` | Single-spell caster; uninterrupted = **`2,177 ms`** (`n=26`) `[retail-log]`. |
| `70285` | `Arcane Bolt` | *Thundercall Shaman* (`34697` / `37145`) | `71` | `978` | **`1,643 ms`** | `1165 / 1618 / 1644 / 2110 ms` | Single-spell caster at `1.50 s` GCD floor (`1,642 ms` uninterrupted) `[retail-log]`. |
| `70285` | `Arcane Bolt` | *Thundercall Disciple* (`17154` / `34690`) | `54` | `309` | **`1,638 ms`** | `1167 / 1617 / 1638 / 1666 ms` | Single-spell caster at `1.50 s` GCD floor (`1,638 ms` uninterrupted) `[retail-log]`. |
| `70285` | `Arcane Bolt` | *Darkwitch Gurka* (`33049` / `33050`) | `6` | `96` | **`2,738 ms`** | `2532 / 2697 / 2736 / 2848 ms` | Single-spell caster at `2.50 s` AI tier (`2,723 ms` uninterrupted) `[retail-log]`. |
| `70285` | `Arcane Bolt` | *Blood Pit Necromancer* (`50991` / `50992`) | `6` | `35` | **`2,938 ms`** | `2742 / 2903 / 2943 / 2973 ms` | Single-spell caster at `2.75 s` AI tier (`2,926 ms` uninterrupted) `[retail-log]`. |
| `70285` | `Arcane Bolt` | *Voreth Darkwitch* (`32618` / `32619`) | `8` | `18` | **`3,456 ms`** | `3024 / 3359 / 3498 / 3634 ms` | Single-spell caster at `3.25 s` AI tier (`3,412 ms` uninterrupted) `[retail-log]`. |
| `34062` | `Arcane Bolt` | Open-world 2H-staff humanoids (not in dungeons) | `0` | `0` | *n/a (open-world)* | *n/a* | Identical `castTime=0, cd=0, SCD[100]=1500 ms` schema to `70285`; cadence set by caster's AI profile (`1.64 s` or `2.19 s` `[candidate]`) `[table]`. |
| `70296` | `Peck` (`#1`) | *Thunderbeak Fleshripper* (`36861` / `37143`) | `138` | `1,091` | **`3,199 ms`** | `1568 / 1627 / 3186 / 4966 ms` | Dual-swing `#1` (~50% roll); `p25 = 1,627 ms` (`#1 -> #1`), `p50 = 3,186 ms` (`2 × 1.60 s`). True `#1+#2` cadence = **`1,636 ms`** `[retail-log]`. |
| `70297` | `Tear` (`#2`) | *Thunderbeak Fleshripper* (`36861` / `37143`) | `115` | `1,024` | **`2,650 ms`** | `1520 / 1618 / 2653 / 4755 ms` | Dual-swing `#2` (~50% roll); `p25 = 1,618 ms` (`#2 -> #2`). True `#1+#2` cadence = **`1,636 ms`** `[retail-log]`. |
| `70286` | `Slice` (`#1`) | *Thundercall Storm-Watcher* (`36862` / `37144`) | `41` | `205` | **`4,904 ms`** | `1586 / 1685 / 4947 / 7906 ms` | Dual-swing `#1` + heavy `40007` *Hack and Slash* / `40006` *Rampage* weaving; `p25 = 1,685 ms`. True `#1+#2` uninterrupted cadence = **`1,653 ms`** `[retail-log]`. |
| `70287` | `Slash` (`#2`) | *Thundercall Storm-Watcher* (`36862` / `37144`) | `43` | `200` | **`5,260 ms`** | `1554 / 1654 / 4737 / 7205 ms` | Dual-swing `#2` + heavy special weaving; `p25 = 1,654 ms`. True `#1+#2` uninterrupted cadence = **`1,653 ms`** `[retail-log]`. |
| `70286` | `Slice` (`#1`) | *Thundercall Sentinel* (`36758` / `37140`) | `62` | `337` | **`3,330 ms`** | `1566 / 1636 / 3230 / 7554 ms` | Dual-swing `#1` (`p25 = 1,636 ms`, `p50 = 2 × 1.62 s`). True `#1+#2` cadence = **`1,672 ms`** `[retail-log]`. |
| `70287` | `Slash` (`#2`) | *Thundercall Sentinel* (`36758` / `37140`) | `70` | `409` | **`3,386 ms`** | `1577 / 1638 / 3233 / 8014 ms` | Dual-swing `#2` (`p25 = 1,638 ms`). True `#1+#2` cadence = **`1,672 ms`** `[retail-log]`. |
| `39580` | `Chomp` | *Stormtalon* (`17163` / `33406`) | `40` | `380` | **`3,590 ms`** | `2923 / 3460 / 3591 / 5047 ms` | Single-swing boss cleave (`483 ms` cast); uninterrupted = **`3,535 ms`** (`41906` Prime variant: **`3,570 ms`**, `646` swings) `[retail-log]`. |
| `70501` | `Electric Charge` | *Stormtalon* (`33406` Vet only) | `19` | `178` | **`3,679 ms`** | `2803 / 3446 / 3610 / 5105 ms` | **Not an independent swing** — proxy spell (`Effect[179092]`) triggered `+98..180 ms` after each Vet `39580`/`41906` *Chomp* `[table][retail-log]`. |

---

### 4.3 Table 4B — Sourced Creature Auto-Attack Cadence Table (Combined `#1 + #2`) `[retail-log][table]`

All intervals below combine dual-swing `#1 + #2` auto-attack spell IDs per caster instance. **`Pure Swing Med` (`pure_med`)** is the median across casters of uninterrupted back-to-back auto-attack gaps (no intervening special ability); **`All-Gap Med` (`all_med`)** includes special-ability cast pauses.

#### Part 1: Stormtalon's Lair (Trash & Bosses — Phase 1 Priority) `[retail-log][table]`

| Creature Name | `Creature2.ID` (Norm L20 / Vet L50) | Auto-Attack `Spell4` IDs (`#1` / `#2`) | Swing Mode | `castTime` | Pulls | Swings | Pure Swing Med (`pure_med`) | Pure Gap `p25 / p50 / p75` (`n`) | All-Gap Med (`all_med`) | Nominal AI Tier |
|---|---|---|---|---:|---:|---:|---:|---|---:|---|
| **Thundercall Acolyte** | `17153` / `34689` (`16648`, `37527`) | `70286` *Slice* + `70287` *Slash* | Dual `#1/#2` | `0 ms` | `94` | `336` | **`1,624 ms`** | `1543 / 1628 / 2040 ms` (`242`) | `1,624 ms` | `1.50 s` (GCD floor) |
| **Skyborn Gust** | `36854` / `59876` | `80244` *Swing* + `80245` *Swipe* | Dual `#1/#2` | `0 ms` | `24` | `127` | **`1,613 ms`** | `1475 / 1623 / 2066 ms` (`103`) | `1,613 ms` | `1.50 s` (GCD floor) |
| **Gust of Aethros** | `17316` / `34707` (`56577`) | `80244` *Swing* + `80245` *Swipe* | Dual `#1/#2` | `0 ms` | `102` | `655` | **`1,630 ms`** | `1508 / 1621 / 1804 ms` (`517`) | `1,650 ms` | `1.50 s` (GCD floor) |
| **Thunderbeak Fleshripper** | `36861` / `37143` | `70296` *Peck* + `70297` *Tear* (`70192`) | Dual `#1/#2` | `0 ms` | `142` | `2,292` | **`1,636 ms`** | `1575 / 1636 / 2166 ms` (`2,138`) | `1,637 ms` | `1.50 s` (GCD floor) |
| **Thundercall Disciple** | `17154` / `34690` (`37554`) | `70285` *Arcane Bolt* (`70196`) | Single | `0 ms` | `62` | `353` | **`1,638 ms`** | `1616 / 1638 / 1667 ms` (`291`) | `1,638 ms` | `1.50 s` (GCD floor) |
| **Thundercall Shaman** | `34697` / `37145` (`21372`) | `70285` *Arcane Bolt* (`70196`, `51965`) | Single | `0 ms` | `95` | `1,321` | **`1,644 ms`** | `1617 / 1645 / 2103 ms` (`1,194`) | `1,647 ms` | `1.50 s` (GCD floor) |
| **Thundercall Storm-Watcher** | `36862` / `37144` | `70286` *Slice* + `70287` *Slash* | Dual `#1/#2` | `0 ms` | `66` | `492` | **`1,653 ms`** | `1576 / 1642 / 2071 ms` (`248`) | `3,129 ms` | `1.50 s` (GCD floor; weaves `40007` + `40006`) |
| **Thundercall Sentinel** | `36758` / `37140` | `70286` *Slice* + `70287` *Slash* (`70190`) | Dual `#1/#2` | `0 ms` | `101` | `953` | **`1,672 ms`** | `1577 / 1662 / 2160 ms` (`784`) | `1,700 ms` | `1.50 s` (GCD floor) |
| **Skyborn Tempest** | `36859` / `37142` | `80244` *Swing* + `80245` *Swipe* | Dual `#1/#2` | `0 ms` | `42` | `459` | **`1,680 ms`** | `1530 / 1693 / 2116 ms` (`277`) | `2,040 ms` | `1.50 s` (GCD floor; weaves `39982`) |
| **Aethros** *(Boss 2)* | `17166` / `32703` (`32937`, `34034`) | `80244` *Swing* + `80245` *Swipe* | Dual `#1/#2` | `0 ms` | `50` | `425` | **`2,106 ms`** | `1594 / 1746 / 3047 ms` (`309`) | `2,537 ms` | `2.00 s` (`1.63 s` burst / `2.0 s` boss) |
| **Arcanist Breeze-Binder** | `24474` / `34711` | `70286` *Slice* + `70287` *Slash* | Dual `#1/#2` | `0 ms` | `6` | `62` | **`2,156 ms`** | `2077 / 2152 / 2633 ms` (`39`) | `2,341 ms` | `2.00 s` |
| **Overseer Drift-Catcher** | `33361` / `33362` | `70285` *Arcane Bolt* (`70196`, `51965`) | Single | `0 ms` | `9` | `72` | **`2,187 ms`** | `1720 / 2188 / 2639 ms` (`30`) | `2,639 ms` | `2.00 s` |
| **Thundercall Storm-Weaver** | `36796` / `37141` | `70285` *Arcane Bolt* (`70196`, `51965`) | Single | `0 ms` | `55` | `400` | **`2,188 ms`** | `2042 / 2180 / 2270 ms` (`111`) | `3,498 ms` | `2.00 s` (weaves `39955`/`72358` *Static Paroxysm*) |
| **Blade-Wind the Invoker** *(Boss 1)* | `17160` / `33405` | `70285` *Arcane Bolt* (`70196`, `80173`) | Single | `0 ms` | `39` | `329` | **`2,197 ms`** | `2154 / 2194 / 2664 ms` (`255`) | `2,208 ms` | `2.00 s` |
| **Stormtalon** *(Boss 3)* | `17163` / `33406` (`37795`, `45741`) | `39580` *Chomp* (`41906` Prime) | Single (+`70501` proxy) | `483 ms` | `110` | `1,024` | **`3,558 ms`** | `2977 / 3553 / 4210 ms` (`331`) | `3,648 ms` | `3.50 s` (`3,000 ms` post-cast + `483 ms` cast) |

#### Part 2: Reference Dungeons & Raids (KV, Skullcano, SSM, CBC, GA, RMT) `[retail-log][table]`

| Instance | Creature Name | `Creature2.ID` (Norm / Vet) | Primary Auto-Attack `Spell4` IDs | `castTime` | Pulls | Swings | Pure Swing Med | Pure Gap `p25 / p50 / p75` (`n`) | All-Gap Med | Nominal AI Tier |
|---|---|---|---|---:|---:|---:|---:|---|---:|---|
| **SSM** | *Deadringer Shallaos* | `28600` / `28599` | `42008` *Impetuous Rend* (`cm=8`) | `0 ms` | `7` | `82` | **`383 ms`** | `291 / 383 / 1362 ms` (`75`) | `383 ms` | Multi-hit combo (`~0.38 s` sub-swings) |
| **RMT** | *Laveka the Dark-Hearted* | `28507` / `34551` | `75439` *Spirit Shock* (`gcdEnum=3`) | `400 ms` | `4` | `238` | **`1,432 ms`** | `1415 / 1431 / 1465 ms` (`75`) | `1,444 ms` | `1.30 s` (bypasses `1.5 s` GCD) |
| **SSM** | *Moldwood Swarmling* | `40393` / `40396` | `42053` *Corrupting Bite* + `42054` *Claws* | `0 ms` | `97` | `501` | **`1,573 ms`** | `1542 / 1571 / 1868 ms` (`402`) | `1,573 ms` | `1.50 s` (GCD floor) |
| **SK** | *Quartermaster Gruh'ar* | `24490` / `24896` | `70201` *Shot* + `70203` *Blast* | `0 ms` | `3` | `47` | **`1,589 ms`** | `1554 / 1587 / 1654 ms` (`35`) | `1,654 ms` | `1.50 s` (GCD floor) |
| **SK** | *Redmoon Gold Guardian* | `24512` / `24910` | `70194`/`70286` *Slice* + `70195`/`70287` *Slash* | `0 ms` | `18` | `77` | **`1,599 ms`** | `1480 / 1645 / 2181 ms` (`44`) | `2,256 ms` | `1.50 s` (GCD floor) |
| **SK** | *Bosun Octog* | `24486` / `24894` | `70193` / `80245` *Swipe* | `0 ms` | `43` | `555` | **`1,618 ms`** | `1544 / 1617 / 1748 ms` (`371`) | `1,644 ms` | `1.50 s` (GCD floor) |
| **SSM** | *Lifeweaver Initiate* | `28665` / `28666` | `70236` *Punch* + `70237` *Jab* | `0 ms` | `10` | `78` | **`1,628 ms`** | `1578 / 1628 / 1816 ms` (`65`) | `1,632 ms` | `1.50 s` (GCD floor) |
| **SK** | *Redmoon Gold Hoarder* | `24514` / `24911` | `70201` *Shot* + `70203` *Blast* | `0 ms` | `20` | `99` | **`1,635 ms`** | `1590 / 1634 / 1693 ms` (`72`) | `1,646 ms` | `1.50 s` (GCD floor) |
| **KV** | *Enslaved Probe* | `37791` / `37792` | `56305` / `71005` *Barrage* | `0 ms` | `31` | `304` | **`1,640 ms`** | `1621 / 1639 / 1661 ms` (`273`) | `1,640 ms` | `1.50 s` (GCD floor) |
| **SK** | *Redmoon Sniper* | `24579` / `24914` | `70213` *Plasma Shot* | `0 ms` | `12` | `118` | **`1,640 ms`** | `1616 / 1643 / 1678 ms` (`89`) | `1,645 ms` | `1.50 s` (GCD floor) |
| **KV** | *Voreth Warhound* | `32727` / `32726` | `26386` *Bite* + `37282` *Chomp* | `0 ms` | `14` | `69` | **`1,641 ms`** | `1575 / 1620 / 1985 ms` (`54`) | `1,641 ms` | `1.50 s` (GCD floor) |
| **KV** | *Enslaved Augmentor* | `37113` / `37114` | `70286`/`71006` *Slice* + `71007` *Gouge* | `0 ms` | `11` | `71` | **`1,672 ms`** | `1583 / 1659 / 1967 ms` (`54`) | `1,672 ms` | `1.50 s` (GCD floor) |
| **SSM** | *Rayna Darkspeaker* | `28725` / `28726` | `42051` *Fireball* | `0 ms` | `2` | `196` | **`1,681 ms`** | `1596 / 1673 / 2469 ms` (`194`) | `1,681 ms` | `1.50 s` (GCD floor) |
| **SK** | *Grim-Grim Doomcaller* | `24494` / `24899` | `52852` *Mystical Bolt* | `333 ms` | `9` | `52` | **`1,988 ms`** | `1958 / 1985 / 2028 ms` (`31`) | `1,988 ms` | `2.00 s` (includes `333 ms` cast) |
| **SK** | *Grim-Grim Hexweaver* | `24495` / `24900` | `52852` *Mystical Bolt* | `333 ms` | `7` | `41` | **`1,993 ms`** | `1963 / 1983 / 2027 ms` (`31`) | `2,005 ms` | `2.00 s` (includes `333 ms` cast) |
| **KV** | *Grond the Corpsemaker* | `32534` / `32535` | `39580`/`37282` *Chomp* + `26386` *Bite* | `0–483 ms` | `9` | `86` | **`2,020 ms`** | `1957 / 2023 / 2077 ms` (`39`) | `2,099 ms` | `2.00 s` |
| **KV** | *Blood Pit Gladiator* | `51068` / `51069` | `49911` *Thump* + `42064`/`49912` *Crush* | `0 ms` | `13` | `123` | **`2,096 ms`** | `2004 / 2150 / 2312 ms` (`97`) | `2,158 ms` | `2.00 s` |
| **SSM** | *Spiritmother Selene* | `28735` / `28736` | `42378` *Malevolent Slash* + `42379` *Rend* | `0 ms` | `3` | `42` | **`2,111 ms`** | `2114 / 2163 / 2206 ms` (`33`) | `2,111 ms` | `2.00 s` |
| **KV** | *Blood Pit Slave* | `37119` / `37120` | `70236` / `51346` / `51345` *Punch* | `0 ms` | `67` | `433` | **`2,130 ms`** | `1843 / 2114 / 2261 ms` (`358`) | `2,130 ms` | `2.00 s` |
| **KV** | *Enslaved Protector* | `37110` / `37111` | `80244`/`71002` *Swing* + `71003` *Swipe* | `0 ms` | `17` | `89` | **`2,148 ms`** | `2107 / 2158 / 2210 ms` (`57`) | `2,189 ms` | `2.00 s` |
| **KV** | *Forgemaster Trogun* | `32531` / `32533` | `38793` *Clobber* + `42063` *Smash* | `0 ms` | `15` | `91` | **`2,156 ms`** | `2057 / 2175 / 2999 ms` (`65`) | `2,184 ms` | `2.00 s` |
| **GA** | *Noxmind the Insidious* | `52971` / `54027` | `70286` *Slice* + `70287` *Slash* | `0 ms` | `4` | `94` | **`2,161 ms`** | `1812 / 2163 / 2675 ms` (`83`) | `2,172 ms` | `2.00 s` |
| **GA** | *Terax Blightweaver* | `52968` | `57280` *Vile Bolt* | `0 ms` | `3` | `86` | **`2,162 ms`** | `2127 / 2163 / 2688 ms` (`45`) | `2,163 ms` | `2.00 s` |
| **KV** | *Kel Voreth Slave* | `32621` / `32622` | `51346` *Punch* + `5652`/`70237` *Jab* | `0 ms` | `66` | `294` | **`2,165 ms`** | `1887 / 2148 / 2688 ms` (`222`) | `2,174 ms` | `2.00 s` |
| **CBC** | *Soulrot Acolyte* | `75643` | `88009` *Arcane Blast* | `0 ms` | `24` | `165` | **`2,172 ms`** | `2096 / 2177 / 2255 ms` (`141`) | `2,172 ms` | `2.00 s` |
| **SK** | *Redmoon Razortail* | `25561` / `25562` | `70200` *Tail Whip* + `70193` *Swipe* | `0 ms` | `33` | `153` | **`2,186 ms`** | `2080 / 2203 / 2502 ms` (`112`) | `2,225 ms` | `2.00 s` |
| **KV** | *Voreth Mechano Slaver* | `32547` / `32549` | `49911` *Thump* + `49912` *Crush* | `0 ms` | `10` | `40` | **`2,194 ms`** | `2085 / 2209 / 2638 ms` (`20`) | `3,374 ms` | `2.00 s` |
| **KV** | *Voreth Gladiator* | `51453` / `51454` | `49911` *Thump* + `42064`/`49912` *Crush* | `0 ms` | `9` | `71` | **`2,198 ms`** | `2002 / 2196 / 2912 ms` (`57`) | `2,204 ms` | `2.00 s` |
| **SK** | *Mordechai Redmoon* | `24489` / `24895` | `38458` *Cross Shot* | `0 ms` | `13` | `73` | **`2,206 ms`** | `2065 / 2115 / 3636 ms` (`42`) | `3,474 ms` | `2.00 s` |
| **CBC** | *Krovak Bladewitch* | `75617` | `70285` *Arcane Bolt* | `0 ms` | `16` | `162` | **`2,207 ms`** | `2159 / 2207 / 2766 ms` (`139`) | `2,210 ms` | `2.00 s` |
| **GA** | *Kuralak the Defiler* | `52969` | `56473` *Corruption Shock* | `633 ms` | `3` | `65` | **`2,255 ms`** | `2034 / 2257 / 2274 ms` (`8`) | `2,308 ms` | `2.00 s` |
| **SK** | *Redmoon Prisoner* | `24507` / `24905` | `70197` *Punch* + `70198` *Jab* | `0 ms` | `25` | `129` | **`2,272 ms`** | `2125 / 2233 / 2735 ms` (`100`) | `2,280 ms` | `2.00 s` |
| **SSM** | *Ondu Lifeweaver* | `28721` / `28720` | `34236` / `43328` *Swipe* | `0 ms` | `13` | `72` | **`2,273 ms`** | `2151 / 2273 / 2901 ms` (`44`) | `2,519 ms` | `2.00 s` |
| **SSM** | *Moldwood Overlord Skash* | `28727` / `28728` | `42063` *Smash* | `0 ms` | `3` | `27` | **`2,285 ms`** | `2267 / 2285 / 2343 ms` (`13`) | `3,940 ms` | `2.00 s` |
| **CBC** | *Bound Frostguard* | `75622` | `34236` *Swipe* + `80244` *Swing* | `0 ms` | `8` | `51` | **`2,600 ms`** | `2295 / 2623 / 2787 ms` (`37`) | `2,639 ms` | `2.50 s` |
| **KV** | *Slavemaster Drokk* | `32536` / `32539` | `39184` *Bash* + `42063` *Smash* | `0 ms` | `20` | `206` | **`2,661 ms`** | `2157 / 3232 / 3850 ms` (`113`) | `3,029 ms` | `2.50–3.00 s` |
| **CBC** | *Krovak Summoner* | `75621` | `70285` *Arcane Bolt* | `0 ms` | `8` | `35` | **`2,708 ms`** | `2550 / 2708 / 2752 ms` (`20`) | `2,755 ms` | `2.50 s` |
| **KV** | *Darkwitch Gurka* | `33049` / `33050` | `70285` / `51965` *Arcane Bolt* | `0 ms` | `7` | `110` | **`2,723 ms`** | `2679 / 2722 / 2745 ms` (`82`) | `2,738 ms` | `2.50 s` |
| **KV** | *Bloodsucker Flea* | `33837` / `56485` | `40361` *Gorge* | `0 ms` | `11` | `30` | **`2,757 ms`** | `2619 / 2757 / 3201 ms` (`19`) | `2,757 ms` | `2.50 s` |
| **CBC** | *Krovak Battlesworn* | `75614` | `70235` *Slice* + `70287` *Slash* | `0 ms` | `7` | `54` | **`2,851 ms`** | `2559 / 2855 / 3661 ms` (`40`) | `2,884 ms` | `2.75 s` |
| **KV** | *Blood Pit Necromancer* | `50991` / `50992` | `70285` / `51965` *Arcane Bolt* | `0 ms` | `8` | `47` | **`2,937 ms`** | `2885 / 2945 / 2979 ms` (`36`) | `2,945 ms` | `2.75–3.00 s` |
| **SK** | *Redmoon Cannoneer* | `24578` / `24913` | `70213` *Plasma Shot* | `0 ms` | `17` | `58` | **`3,032 ms`** | `3007 / 3037 / 3074 ms` (`33`) | `3,037 ms` | `3.00 s` |
| **RMT** | *Risen Boneclaw* | `66041` | `75578` *Boneclaw* | `400 ms` | `34` | `129` | **`3,072 ms`** | `3033 / 3087 / 3120 ms` (`85`) | `3,072 ms` | `3.00 s` |
| **SK** | *Redmoon Jailor* | `24510` / `24908` | `70196` *Arcane Bolt* | `0 ms` | `9` | `38` | **`3,080 ms`** | `3003 / 3079 / 3245 ms` (`27`) | `3,104 ms` | `3.00 s` |
| **SK** | *Redmoon Necromancer* | `24581` / `24919` | `52572` *Necrotic Bolt* | `0 ms` | `10` | `32` | **`3,286 ms`** | `3097 / 3285 / 3355 ms` (`18`) | `3,322 ms` | `3.00–3.25 s` |
| **GA** | *Power-Infused Skeledroid* | `49977` | `42051` *Fireball* | `0 ms` | `46` | `183` | **`3,344 ms`** | `3068 / 3409 / 4513 ms` (`124`) | `3,714 ms` | `3.25 s` |
| **SK** | *Redmoon Furyspitter* | `24580` / `24916` | `52704` *Firebolt* | `266 ms` | `12` | `86` | **`3,357 ms`** | `3222 / 3341 / 3666 ms` (`52`) | `3,372 ms` | `3.25 s` |
| **KV** | *Voreth Darkwitch* | `32618` / `32619` | `70285` / `51965` *Arcane Bolt* | `0 ms` | `11` | `25` | **`3,444 ms`** | `3024 / 3476 / 3516 ms` (`11`) | `3,476 ms` | `3.25–3.50 s` |
| **GA** | *Tentacle of Ohmna* | `49684` | `47499` *Strain Spit* | `0 ms` | `2` | `15` | **`3,563 ms`** | `3450 / 3567 / 3737 ms` (`13`) | `3,563 ms` | `3.50 s` |
| **RMT** | *Risen Titan* | `72773` | `75580` *Crushing Blow* | `1400 ms` | `12` | `53` | **`3,592 ms`** | `3557 / 3590 / 3635 ms` (`34`) | `3,594 ms` | `3.50 s` |

---

### 4.4 Clean-Room Server Scheduling Rule `[table][code][retail-log][candidate]`

To reproduce retail NPC auto-attack cadence accurately:
1. **Per-Creature Swing Profile:** Assign each creature combat profile a `base_swing_ms` (from Table 4B where sourced; default **`1,640 ms`** for fast melee/shaman/disciple trash, **`2,180 ms`** for standard caster/heavy-melee trash & caster bosses, or **`3,550 ms`** for heavy cleave bosses such as *Stormtalon*) and an ordered auto-attack set (`[spell_1]` or `[spell_1, spell_2]`) `[retail-log][candidate]`.
2. **Dual-Swing Selection:** When `[spell_1, spell_2]` has two entries (`#1` and `#2`), choose uniformly (`50%` / `50%`) on each swing tick `[retail-log]`.
3. **Effective Swing Delay:**
   $$\Delta t_{\text{swing}} = \max\!\Big(\text{GCD}_{\text{ms}},\; \text{round}\big(\text{base\_swing\_ms} \times \text{prop}[133]\big)\Big)$$
   where $\text{GCD}_{\text{ms}} = \text{SpellCoolDown}[\text{spellCoolDownIdGlobal}].\text{cooldownTime}$ (`1,500 ms` when `globalCooldownEnum == 0` and `spellCoolDownIdGlobal == 100`; `0 ms` when `globalCooldownEnum == 3`) and $\text{prop}[133]$ is `NPCSpellExecutionFreqMultiplier` (`default = 1.0`) `[table][code][retail-log]`.
4. **Special-Ability & CC Interaction:**
   - While casting/channeling a special ability (`castTime > 0` or `channelMaxTime > 0`), under `effectType = 35` (`NpcExecutionDelay`), or in a blocking CC state (`Spell4CCConditions[1]` mask `0x0d0d1363`, e.g. Stun/Knockdown/MoO/Subdue), defer the next auto-attack until the cast + `NpcExecutionDelay` + CC expires `[code][table][retail-log]`.

---

## 5. Dungeon Trash Aggro Radius Audit `[code][table][retail-log][unproven]`

Cross-referencing [threat-and-aggro.md](threat-and-aggro.md) §2:

1. **Client Tables (`ClientData.archive`) Hold Zero Trash or Boss Aggro Radii (`[table]`):**
   - Across all 270+ `.tbl` files — specifically `Creature2.tbl` (174 cols), `Creature2ArcheType.tbl`, `Creature2Difficulty.tbl`, `Creature2Tier.tbl`, `CreatureLevel.tbl`, `LevelDifferentialAttribute.tbl`, `Faction2.tbl`, `World.tbl`, `WorldZone.tbl`, `PublicEvent.tbl`, and `GameFormula.tbl` — **no column or formula row stores creature proximity aggro radius, dungeon vs. open-world aggro multipliers, sight/FOV cones, or pack social-assist radii** `[table]`.
   - Note that `Spell4.targetMaxRange` (`5.0 m` on melee trash `70286`/`70296`, `7.0 m` on elementals `80244`, `15.0 m` on STL ranged trash `70285`, `18.0 m` on `70213`, `25.0 m` on `34062`) is the **post-aggro spell cast range** (how close the mob runs before swinging), **not** its pre-combat proximity aggro radius (`70285` *Storm-Weaver* has `targetMaxRange = 15.0 m` while melee *Storm-Watcher* in the same linked trash pack has `targetMaxRange = 5.0 m`) `[table]`.
2. **Client Binary (`WildStar64.exe`) Runs Zero Aggro Detection (`[code]`):**
   - `CConManager` (`DAT_140c65a10`, `FUN_1404cd230`) only computes UI con colors, quest XP scaling, and combat-music intensity (`world + 0x7a10`); client-synthesized `UnitProperty2[106]` (`Stealth Detection Modifier`, `1.0`) and `UnitProperty2[109]` (`Can see through stealth`, `1.0` on `436` sentry/boss `Creature2` rows) have zero `.text` readers (`+0x910`/`+0x914`, `+0x928`/`+0x92c`) and exist solely as multiplicative/boolean inputs to server AI `[code][table]`.
   - Pre-combat alert animations (`0x0879 UnitAware`), stand-down (`0x0902 UnitUnaware`), aggro stings (`0x0876 PlayUnitVoiceSound`), target assignment (`0x0908 UnitTargetThreat`), and combat entry (`0x089A UnitCombatState`) are 100% server-originated `[code]`.
3. **Period WildStar Logs Cannot Bound Proximity Aggro Radius (`[retail-log][unproven]`):**
   - Inspection of raw WildStar Logs v1 event payloads (`damage-done` and `casts`) confirms that WildStar's client `CombatLog` addon format exports `['ability', 'absorb', 'amount', 'fight', 'flags', 'hitType', 'multistrike', 'overkill', 'shielded', 'sourceID', 'sourceInstance', 'sourceIsFriendly', 'targetID', 'targetInstance', 'targetIsFriendly', 'tick', 'timestamp', 'type']` — **unit `(x, y, z)` world coordinates are absent from dungeon combat-log events** `[retail-log]`.
   - Even if coordinates were logged on first hit, dungeon trash packs are overwhelmingly pulled by player ranged openers (`20–35 m`) or linked pack social-aggro rather than passive walk-up body-pulls, and melee mobs only log their first `damage` event after closing to `targetMaxRange` (`5.0 m`) `[table][retail-log]`.
   - **Plain Provenance Statement (`[unproven]`):** Exact retail dungeon trash proximity aggro radius (and linked pack social-assist radius) is **unproven from client binary, client tables, and combat logs**; a clean-room server must configure per-spawn/per-pack aggro and assist radii in server encounter data (modulated by `prop[106]`, `prop[109]`, and `effectType 77` `AggroImmune`) `[unproven]`.
