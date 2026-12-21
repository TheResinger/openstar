---
opcode: 0x0247
name: CombatLog
direction: S2C
client_functions:
  read: FUN_14009fac0 (tag, then body reader from the table at 0x140c1e870, 36 entries)
  dispatch_case: 0x1403ee510
  handler: FUN_1403c3190 (switch on the tag; one emitter per tag, FUN_14060b510 .. FUN_140610e70)
  filters: FUN_1403c2ee0 (client option gate), FUN_14060b170 (is a player involved)
status: derived
date: 2026-12-20
---

# 0x0247 CombatLog (S2C)

One combat-log entry: a 6-bit kind and a body that depends on it. The client turns each entry into one Apollo event
(`CombatLogDamage`, `CombatLogHeal`, ...) whose Lua table the `CombatLog` addon prints to the combat chat channel. A few
kinds also feed floating text (`FloaterMultiHit`, `FloaterMultiHeal`, `FloaterTransference`, and FloatText listens to
`CombatLogCCState` and `CombatLogImmunity`). In-memory struct: 72 bytes, kind at +0, body at +8.

**Where in the flow:** in world, any time. It changes no unit state: health, shields, buffs and the ordinary damage
numbers over a unit's head come from other messages (see Behaviour). A fight works without it; only the combat log
window and the floaters named above stay empty.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 6 | bits | `type` | entry kind 0..35; the reader rejects 36..63 (returns 0x80004005) |
| 1 | union | CombatLogBody[type] | `body` | the body struct selected by `type` in the table below: the reader calls `table[type]` (0x140c1e870) with the destination message+8 |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

Body per type. `name` is ours, taken from the Apollo event the emitter fires. `gate` is the client option that drops
the entry (console variable; all default off, see Behaviour); `self` means the entry is dropped unless its unit (or its
caster) is the local player's own unit.

| type | body struct | name | read | emitter | Apollo event | gate | needs |
|---|---|---|---|---|---|---|---|
| 0 | CombatLogAmount | `Absorption` | FUN_14009f120 | FUN_14060b510 | `CombatLogAbsorption` | `cmbtlog.disableAbsorption` | player involved |
| 1 | CombatLogCCState | `CCState` | FUN_14009f170 | FUN_14060b750 | `CombatLogCCState` | `cmbtlog.disableCCState` | player involved |
| 2 | CombatLogCCStateBreak | `CCStateBreak` | FUN_14009f220 | FUN_14060bbc0 | `CombatLogCCStateBreak` | self | unit is player kind |
| 3 | CombatLogDamage | `Damage` | FUN_14009f280 | FUN_14060bd50 | `CombatLogDamage` | `cmbtlog.disableDamage` | none (see the header quirk) |
| 4 | CombatLogDamage | `DamageShields` | FUN_14009f280 | FUN_14060c2b0 | `CombatLogDamageShields` | none | none |
| 5 | CombatLogReflect | `Reflect` | FUN_14009f3c0 | FUN_14060c810 | `CombatLogReflect` | none | none |
| 6 | CombatLogDamage | `MultiHit` | FUN_14009f280 | FUN_14060cbd0 | `CombatLogMultiHit`, then `FloaterMultiHit` | none | none |
| 7 | CombatLogDamage | `MultiHitShields` | FUN_14009f280 | FUN_14060d120 | `CombatLogMultiHitShields` | none | none |
| 8 | CombatLogFallingDamage | `FallingDamage` | FUN_14007a040 | FUN_14060d630 | `CombatLogFallingDamage` | `cmbtlog.disableFallingDamage` | unit is player kind |
| 9 | CombatLogLifeSteal | `LifeSteal` | FUN_140080bf0 | FUN_14060d880 | `CombatLogLifeSteal` | `cmbtlog.disableHeal` | unit is player kind |
| 10 | CombatLogSpellHeader | `DelayDeath` | FUN_14009f4f0 | FUN_14060da40 | `CombatLogDelayDeath` | `cmbtlog.disableDelayDeath` | player involved |
| 11 | CombatLogDispel | `Dispel` | FUN_14009f500 | FUN_14060db10 | `CombatLogDispel` | `cmbtlog.disableDispel` | player involved |
| 12 | CombatLogHeal | `Heal` | FUN_14009f580 | FUN_14060dd20 | `CombatLogHeal` | `cmbtlog.disableHeal` | player involved |
| 13 | CombatLogHeal | `MultiHeal` | FUN_14009f580 | FUN_14060df10 | `CombatLogMultiHeal`, then `FloaterMultiHeal` | none | none |
| 14 | CombatLogAmount | `ModifyInterruptArmor` | FUN_14009f120 | FUN_14060e210 | `CombatLogModifyInterruptArmor` | `cmbtlog.disableModifyInterruptArmor` | player involved |
| 15 | CombatLogTransference | `Transference` | FUN_14009f6b0 | FUN_14060e330 -> FUN_14060e4e0 | `CombatLogTransference`, then `FloaterTransference` | `cmbtlog.disableTransference` | player involved |
| 16 | CombatLogVitalModifier | `VitalModifier` | FUN_14009f820 | FUN_14060f170 | `CombatLogVitalModifier` | `cmbtlog.disableVitalModifier` | player involved |
| 17 | CombatLogFlag | `Deflect` | FUN_14009f8a0 | FUN_14060f390 | `CombatLogDeflect` | `cmbtlog.disableDeflect` | player involved |
| 18 | CombatLogSpellHeader | `Immunity` | FUN_14009f4f0 | FUN_14060f530 | `CombatLogImmunity` | `cmbtlog.disableImmunity` | player involved |
| 19 | CombatLogInterrupted | `Interrupted` | FUN_14009f8f0 | FUN_14060f600 | `CombatLogInterrupted` | `cmbtlog.disableInterrupted` | player involved |
| 20 | CombatLogKillStreak | `KillStreak` | FUN_140097620 | FUN_14060f7b0 | `CombatLogKillStreak` | self | unit is player kind |
| 21 | CombatLogSpellHeader | `KillPvp` | FUN_14009f4f0 | FUN_14060f970 | `CombatLogKillPVP` | self | player involved |
| 22 | CombatLogUnit | `Death` | FUN_14007ab50 | FUN_14060fa40 | `CombatLogDeath` | `cmbtlog.disableDeath` | unit is player kind |
| 23 | CombatLogUnit | `Resurrect` | FUN_14007ab50 | FUN_14060fb80 | `CombatLogResurrect` | self | unit is player kind |
| 24 | CombatLogStealth | `Stealth` | FUN_14007c340 | FUN_14060fcc0 | `CombatLogStealth` | self | unit is player kind |
| 25 | CombatLogFlag | `Mount` | FUN_14009f8a0 | FUN_14060fec0 | `CombatLogMount` | self | player involved |
| 26 | CombatLogPet | `Pet` | FUN_14009f960 | FUN_140610060 | `CombatLogPet` | self | player involved |
| 27 | CombatLogExperience | `Experience` | FUN_1400819b0 | FUN_1406102d0 | `CombatLogExperience` | self | unit is player kind |
| 28 | CombatLogModifying | `Modifying` | FUN_14009f9d0 | FUN_140610670 | `CombatLogModifying` | self | unit is player kind |
| 29 | CombatLogDurabilityLoss | `DurabilityLoss` | FUN_14009c990 | FUN_140610850 | `CombatLogDurabilityLoss` | self | unit is player kind |
| 30 | CombatLogItem | `ItemDestroyed` | FUN_140080e80 | FUN_140610a50 -> FUN_140427fa0 | `ChannelUpdate_Loot` (type 3, key `itemDestroyed`) | self | unit is player kind |
| 31 | CombatLogUnit | `ActionSetChanged` | FUN_14007ab50 | FUN_140610bb0 | `CombatLogLAS` | self | unit is player kind |
| 32 | CombatLogBuildSwitch | `BuildSwitch` | FUN_140098160 | FUN_140610cf0 | `CombatLogBuildSwitch` | self | unit is player kind |
| 33 | CombatLogDatacube | `Datacube` | FUN_14009fa50 | FUN_140610e70 | `CombatLogDatacube` | self | unit is player kind |
| 34 | CombatLogUnit | `Unused34` | FUN_14007ab50 | none | none: the handler's jump table sends 34 to its exit | - | - |
| 35 | CombatLogAmount | `HealingAbsorption` | FUN_14009f120 | FUN_14060b630 | `CombatLogHealingAbsorption` | self | player involved |

## Enums the bodies carry

- `combat_result` (4 bits, in CombatLogSpellHeader) = `GameLib.CodeEnumCombatResult`, values from the client's Lua
  registration (FUN_140709460 at 0x14070af36): 0 `Avoid`, 1 `Critical`, 2 `Hit`, 3 `NeedsTelegraphEvaluation`,
  4 `OutsideTelegraph`, 5 `OutsideTelegraphInvalid`, 6 `InsideTelegraph`, 7 `NeedsHitResultCalc`. The client's "not set"
  default is 8. The UI Lua tests only `Critical` (crit wording and colour) and, once, `Avoid`; a deflect is its own entry
  kind (17), not a result value.
- `damage_type` (3 bits) = `GameLib.CodeEnumDamageType` (same function, 0x14070adc1): 1 `Physical`, 2 `Tech`, 3 `Magic`,
  4 `Heal`, 5 `HealShields`, 6 `Fall`, 7 `Suffocate`; 0 has no name. The value goes to Lua unchanged. The client table
  `Spell4Effects.damageType` uses the same numbering (its damage effects hold only 1, 2, 3).
- `effect_type` (8 bits) = `Spell.CodeEnumSpellEffectType`, by range the `Spell4Effects.effectType` value of the effect
  that produced the entry (the table's values run to 151; the client's "not set" default is 0x98 = 152). CombatLog.lua
  uses it only to pick the "distance dependent" and "distributed" damage wordings.
- `vital` (5 bits) = `GameLib.CodeEnumVital` (table at 0x140c2d580): 0 `Invalid`, 1 `Health`, 2 `Breath`,
  3 `ShieldCapacity`, 4 `KineticCell`, 5..11 `Resource0`..`Resource6`, 12..14 `StalkerA`..`StalkerC`, 15 `Focus`,
  16 `Resource7`, 18 `MedicCore`, 19 `SpellSurge`, 20 `InterruptArmor`, 21 `Absorption`, 22..24 `PublicResource0`..`2`,
  26 `Volatility`, 27 `Resource8`, 28 `Resource9`, 29 `Resource10`, 30 `HealingAbsorption`; "not set" default 0x1F.
- `cc_state` (5 bits) = a row of the client's crowd-control state table (`Unit.CodeEnumCCState`; the emitter requires
  a value below 28 with a loaded row at DAT_140c65a08 and shows that row's name as `strState`).
- `cc_result` (4 bits) = `CombatFloater.CodeEnumCCStateApplyRulesResult` (registered at `0x140753940..0x140753caf`):
  `0` `Ok`, `1` `InvalidCCState`, `2` `NoTargetSpecified`, `3` `Target_Immune`, `4` `Target_InfiniteInterruptArmor`,
  `5` `Target_InterruptArmorReduced`, `6` `Target_InterruptArmorBlocked`, `7` `Stacking_DoesNotStack`,
  `8` `Stacking_ShorterDuration`, `9` `DiminishingReturns_TriggerCap` `[code]`. The emitter sets `bHideFloater` for results 3 and 4, and for every result when
  `floattext.disableOtherPlayers` is on, unless the caster (or its owner) is the unit the player controls.
- `cast_result` (9 bits, kind 19) = a `Spell4CastResult` row id (below 0x14C, the same enum 0x0801 and the cast-failure
  messages use); default 0x14C = none. The emitter also builds `strCastResult` from it (FUN_1405648a0).

## Behaviour

- **Client-side gates.** `FUN_1403c2ee0(kind, unit id)` runs first for every kind except 4, 5, 6, 7 and 13. It needs a
  local player unit. With `cmbtlog.disableOtherPlayers` on (world+0x7BA4 bit 0) it drops entries whose unit is another
  unit with unit+0xD50 set. Then it tests one bit of world+0x7BA8 per kind: 0x1 Absorption (kind 0), 0x2 CCState (1),
  0x4 Damage (3), 0x8 Deflect (17), 0x10 DelayDeath (10), 0x20 Dispel (11), 0x40 FallingDamage (8), 0x80 Heal (9, 12),
  0x100 Immunity (18), 0x200 Interrupted (19), 0x400 ModifyInterruptArmor (14), 0x800 Transference (15),
  0x1000 VitalModifier (16), 0x2000 Death (22). Every other kind passes only when the unit id is the local player's.
  The two words are the console variables `cmbtlog.disable*` (descriptors at 0x140c4e078 .. 0x140c4e3f8, loaded by
  FUN_1403c2ca0), and they are also what the client reports to the server in fields 1 and 2 of
  [0x00D5](0x00D5-ClientOptionFlags.md): a server may use them to skip entries the client would drop.
- **Which unit the gate tests.** Headered kinds pass the header's `caster_unit_id` as the gate's unit (R8 at every
  call site, e.g. `MOV R8D, [RBX + 0x34]` at `0x1403c33c6` for kind 3, `[RBX + 0xc]` at `0x1403c4182` for kind 25,
  `[RBX + 0x10]` at `0x1403c420a` for kind 26); header-less kinds pass their `unit_id`. So kinds 21, 25, 26 and 35
  pass only when the local player is the caster `[code]`.
- **Event arguments.** Every emitter fires its event with one table (format `"T"` at `0x1409eb1ec`, through
  `FUN_1400ea3e0`) `[code]`.
- **"Player involved"** (`FUN_14060b170`): the caster or the target must be a unit whose kind (unit+0x80) is 0x14 or
  0x17, or a unit owned (unit+0x2B0) by one. "Unit is player kind" is the same test on the single unit of a
  header-less body. Entries between two creatures are dropped for every kind marked so.
- **Header quirk of kind 3.** In `FUN_1403c3190` case 3 the test is the other way round: the header's `spell_id` and
  `combat_result` are copied into the event only when `FUN_14060b170` returns 0 (no player involved). When a player is
  involved the event keeps its defaults, spell 0 and combat result 8, so `CombatLogDamage` reaches Lua without
  `splCallingSpell` and never with `eCombatResult == Critical`. Kinds 4, 6 and 7 use the same body and always copy the
  header. This is what the code does (JNZ at 0x1403c3435); whether retail relied on it is not known. Check against a capture
  before choosing which kind a server sends for ordinary damage.
- **Result 0 is silent.** The emitters of kinds 3, 4, 6, 7, 12 and 13 return without an event when `combat_result` is 0
  (`Avoid`). Kind 27 fires only when at least one of its four amounts is non-zero.
- **Lua table.** Headered kinds get `unitCaster`, `unitTarget`, `eCombatResult`, `splCallingSpell` from the header
  (FUN_14060b380) plus `unitCasterOwner` / `unitTargetOwner`, which the client adds itself when the unit has an owner.
  Header-less kinds get `unitCaster` (and `unitCasterOwner`) from their unit id (FUN_14060b0c0). Body keys are in the
  struct tables in `_STRUCTS.md`.
- **Floaters.** Kinds 6, 13 and 15 fire a second event (`FloaterMultiHit`, `FloaterMultiHeal`, `FloaterTransference`)
  with the same table when either `caster_unit_id` or `target_unit_id` equals the local player's unit ID (`*(u32 *)(*(u64 *)(world + 0x78) + 8)`, verified in `FUN_14060cbd0`, `FUN_14060df10`, and `FUN_14060e4e0`) `[code]`. FloatText also shows kind 1 (`CombatLogCCState`, unless `bRemoved` or `bHideFloater`) and
  kind 18 (`CombatLogImmunity`).
- **The entries the client makes itself.** Ordinary damage and heals reach the combat log without this message:
  the spell-effect handlers `FUN_1405d79f0` (damage) and `FUN_1405d8350` (heals) call `FUN_140563a00` with the same
  record they give `FUN_140563930` (the floater), and it runs `FUN_140563dc0` after the effect's delay. That builds the
  event object a kind would (vtables `0x140b6f970` damage, `0x140b6f880` heal): kind 12 (`CombatLogHeal`) for effect
  types 10 and 118, kind 4 (`CombatLogDamageShields`) for 138, else kind 3 (`CombatLogDamage`). It always copies the
  spell and the combat result, so the kind 3 header quirk below does not touch these. `nDamageAmount` is
  `adjusted_damage - overkill_amount` (kind 3) or `adjusted_damage` (kind 4); `bTargetVulnerable` comes from the target
  (unit+0x368 / +0x378 non-zero, `0x1405d7e92`) and `bPeriodic` from a field of the effect's row (`[row + 0x24] > 0`,
  `0x1405d7e6b`) `[code]`. Then `FUN_14060b2b0`: a player involved (`FUN_14060b170`), the gate on the caster plus the
  spell's descriptor bit 31 at +0x108 clear (`FUN_14060b250`), then `FUN_14060afe0` for the caster's player and for
  the target's player (each the unit, or its owner, of kind 0x14 / 0x17; the target's only when it is another player
  and not in the caster's group). `FUN_14060afe0` fires the event (vtable +0x18) when that player is the local player,
  or is in the local player's group (unit+0x18a0), after the gate for that unit `[code]`. A multi-hit component
  (`DamageDescription.components[0]`) adds `CombatLogMultiHit` / `MultiHitShields` / `MultiHeal` or a
  `CombatLogDeflect` with `bMultiHit` (`_STRUCTS.md`). Checked live 2026-12-20: the test server sends 0x0247 for
  deflects but never kind 3, so these entries are the only damage and heal lines its combat log gets.
- **What this message does not drive.** FloatText's ordinary damage and heal numbers come from the Apollo event
  `DamageOrHealingDone`. Its emitter `FUN_140429630` is a listener on world+0x6CB8 / +0x6CC0 that
  `FUN_140563ad0` calls, and that is reached primarily via `FUN_140563930` from `CSpellEffect` damage (`FUN_1405d79f0` for
  `effectType` `8, 12, 33, 138`) and heal (`FUN_1405d8350` for `effectType` `10, 118`) handlers when [0x07F4](0x07F4-SpellGo.md),
  [0x0818](0x0818-SpellTargetAdded.md), or [0x07F8](0x07F8-SpellEffectDamageList.md) delivers a `DamageDescription`
  (and secondarily from [0x07F6](0x07F6-SpellReflectedDamage.md) `FUN_1405a5800` -> `FUN_14053f3f0` for reflected damage) `[code]`.
  **0x092F** (`FUN_1403da0b0`) sets the local player's own health, fires `UI_HealthChanged` and
  `RefreshHealthShieldBar`, and fires `DamageOrHealingDone` itself only for fall (flag 0x40, type 6) and suffocation
  (flag 0x200, type 7) losses. So: unit frames follow the health / vital messages, ordinary damage/heal numbers follow
  `0x07F4` / `0x07F8` (plus `0x07F6` for reflects), and `0x0247` writes the combat log (plus `FloaterMultiHit`,
  `FloaterMultiHeal`, `FloaterTransference`, `CombatLogCCState`, and `CombatLogImmunity`).

## Still unknown

- Kind 3's header quirk (above): capture check `[unproven]`.
- Kind 34: layout only (one u32). The handler ignores it. Candidate: the retired trigger of
  `CombatLogElderPointsLimitReached`, whose emitter `FUN_140610530` sits between the kind 27 and 28 emitters and is
  referenced only from vtable `0x140b6f580` (`+0x18`) `[inferred]`.
- Kind 5 field `unknown_1c` (a 1-bit flag the handler never reads; by position the `periodic` flag of the damage body) `[unproven]`.
- Unit kind 0x17 in the "player involved" test; unit+0xD50 in the other-players gate `[unproven]`.
- `cc_result` numeric values; the `stat_type` enum of kind 20 (`CombatFloater.CodeEnumCombatMomentum`, 5 bits) `[unproven]`.

## Evidence

- Registry entry: opcode 583 (`struct_size = 72`, `read = FUN_14009fac0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14009fac0`, all 36 readers in `0x140c1e870`, `FUN_1403ec6a0` at `0x1403ee510`, `FUN_1403c3190`, and all 36 vtables `0x140b6f310..0x140b6f9a0` / emitters `FUN_14060b510..FUN_140610e70`) matched the 6-bit `type` tag and all 36 `CombatLog*` body layouts in `_STRUCTS.md` bit-for-bit, and confirmed that kinds 6, 13, and 15 compare against the local player's unit ID (`*(u32 *)(*(u64 *)(world + 0x78) + 8)`). Kept `status: derived` because kind 34 (`Unused34`), kind 5 `unknown_1c`, and the kind 3 header quirk remain `[unproven]`.
