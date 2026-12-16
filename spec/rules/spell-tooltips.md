---
title: Spell Tooltip Getters (Game.Spell)
status: derived
date: 2026-12-14
client_functions:
  - FUN_14055e180
  - FUN_140568540
  - FUN_140561340
  - FUN_140560b20
  - FUN_1403acd90
  - FUN_1403b4ec0
  - FUN_1405e9d50
  - FUN_1405e9e30
  - FUN_1405e9f00
  - FUN_1405ea130
  - FUN_1405ea360
  - FUN_1405ea490
  - FUN_1405ea560
  - FUN_1405ea980
  - FUN_1405eb7d0
  - FUN_1405ed640
  - FUN_1405eb3c0
  - FUN_1405eedb0
  - FUN_1405eaec0
  - FUN_1405ee640
  - FUN_1405ee7b0
  - FUN_1405ee4a0
  - FUN_1405eecf0
  - FUN_1405edff0
  - FUN_1405ee870
  - FUN_1405eeab0
tables:
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4TargetMechanics.tbl
  - Spell4Thresholds.tbl
  - SpellLevel.tbl
  - Spell4ServiceTokenCost.tbl
---

# Spell Tooltip Getters (`Game.Spell`, build 16042)

Sources: decompilation of the natives listed below, `FUN_140568540` (descriptor builder), `FUN_14055e180` (the spell
table loader that builds every spell object), `FUN_140561340` (Spell4Thresholds), `FUN_140560b20` (SpellLevel),
the `.tbl` headers (column names verbatim from `tbldump`), and `ToolTips.lua` `GenerateSpellTooltipForm`.

## 0. Common machinery

### 0.1 Resolving the spell (`FUN_1403acd90(spellMgr = DAT_140c65b70, spell4Id, unit)`)

Every method takes `self` (`FUN_140056ab0(L, 1, "Game.Spell")`, Spell4 id at `ud+8 -> +8`) and resolves it with
`FUN_1403acd90`. Most pass `unit = player` (`*(DAT_140c65898 + 0x78)`):

- if `unit` is the player (or `world+0x6490`), first `FUN_1405a5b90(world, id)`: a per-player spell-object override map
  at `world + 0x7d18` keyed by Spell4 id. **UNCONFIRMED**: what fills `world+0x7d18` was not traced (probably the
  player's modified copies of spells; with it empty the global object is used).
- else / then `FUN_1407a0fd0(spellMgr, id)`: hash map at `spellMgr + 0x540`, Spell4 id -> spell object (0x80 bytes).
  The object exists only for Spell4 rows whose Spell4Base, Spell4TargetMechanics, Spell4TargetAngle,
  Spell4ValidTargets, Spell4HitResults, Spell4Prerequisites (if set), Spell4AoeTargetConstraints (if set),
  SpellCoolDown (each set id), TargetGroup (cast/aoe groups, if set) and Spell4StackGroup (if set) rows all exist and
  `FUN_140568260` validates it (`FUN_14055e180`).

`GetCastInfoString`, `GetCostInfoString`, `GetLasTierDesc`, `GetLasBonusEachTierDesc`, `GetRequiredLevel` call it
with no unit argument in Ghidra's view (global lookup only); the rest pass the player.

### 0.2 The spell object (0x80 bytes, array at `spellMgr + 0x10`)

| offset | content | built by |
|---|---|---|
| `+0x08` | text/UI record (0x70 bytes, array at `spellMgr+0x18`) | `FUN_14055e180` (see 0.3) |
| `+0x38` | cooldown record `{ms, cd ids 0..2}` (map `spellMgr+0x548`) | `FUN_1407a1120` |
| `+0x40` | caster-innate record, 0x24 bytes (map `spellMgr+0x550`) | `FUN_1407a11c0`, see GetCasterInnateRequirements |
| `+0x48` | AoE-constraint record (map `+0x558`, only when `Spell4.spell4AoeTargetConstraintsId != 0`) | `FUN_1407a1260` |
| `+0x50` | channel record, 0x10 bytes (map `+0x560`) | `FUN_1407a1300`, see GetChannelData |
| `+0x58` | phase record (map `+0x568`, castMethod 8, SpellPhase.tbl) | `FUN_1407a13a0` |
| `+0x70` | descriptor (0x1b0 bytes) | `FUN_140568540` |

`FUN_140569480` fills a builder from those maps; `FUN_140569630` copies the builder (`+0x08..`) and the descriptor
into the spell object.

### 0.3 Text record (`spell + 0x08`), written in `FUN_14055e180` (Spell4 row = `puVar19`, Spell4Base row = `lVar23`)

| rec off | column |
|---|---|
| `+0x00`/`+0x08` | `Spell4Base.icon` (copied wide strings) |
| `+0x10` | `Spell4Base.localizedTextIdName` |
| `+0x14` / `+0x18` | `Spell4Base.modelSequencePriorityCaster` / `modelSequencePriorityTarget` |
| `+0x1c` | `Spell4.spell4VisualGroupId` |
| `+0x20` | `Spell4.localizedTextIdActionBarTooltip` (Spell4 idx 0x1f) |
| `+0x24` / `+0x28` / `+0x2c` | `Spell4.localizedTextIdCasterIconSpellText` / `...PrimaryTargetIconSpellText` / `...SecondaryTargetIconSpellText` |
| `+0x30` | `Spell4Base.clientSideInteractionId` |
| `+0x34` | `Spell4.localizedTextIdLASTier` (idx 0x41) |
| `+0x38` | `Spell4Base.localizedTextIdLASTierPoint` (Base `+0x84`) |
| `+0x40` | ptr to `Spell4Base.lasTierPointTooltipData00..09` (allocated only if any is non-zero) |
| `+0x48` | `Spell4.tooltipCastTime` (idx 0x44) |
| `+0x4c` | `Spell4.localizedTextIdTooltipCastInfo` (idx 0x42) |
| `+0x50` | `Spell4.localizedTextIdTooltipCostInfo` (idx 0x43) |
| `+0x54..+0x68` | `Spell4.spell4RunnerId00/01`, `runnerTargetTypeEnum00/01`, `prerequisiteIdRunner00/01` |
| `+0x6c` | `Spell4Base.telegraphFlagsEnum` |

This confirms the text ids at `+0x20`, `+0x34` and `+0x38` (`localizedTextIdActionBarTooltip`,
`localizedTextIdLASTier`, `localizedTextIdLASTierPoint`).

### 0.4 Descriptor fields used here (`FUN_140568540`; Spell4 row `puVar2`, index = u32 slot)

Spell4 u32 slot -> column (computed from the `.tbl` header: `ID`@0, `description` Str@8, then u32s from `0x10`):

| desc off | source |
|---|---|
| `+0x00` | `Spell4.ID` |
| `+0x04` | `Spell4.spell4BaseIdBaseSpell` |
| `+0x18` | `Spell4Base.castMethod` |
| `+0x1c` | `Spell4.castTime` (ms) |
| `+0x6c` / `+0x70` / `+0x74` | `Spell4.targetMinRange` / `targetMaxRange` / `targetVerticalRange` (F32, slots 10/11/12) |
| `+0x7c` | `Spell4TargetMechanics.targetType` (of `Spell4Base.spell4TargetMechanicId`) |
| `+0x9c` | `Spell4Base.creature2IdPositionalAoe` |
| `+0xa8` / `+0xac` | `Spell4.innateCostType0` / `innateCostType1` (slots 0x16/0x17) |
| `+0xb0` / `+0xb4` | `Spell4.innateCost0` / `innateCost1` (slots 0x18/0x19) |
| `+0xb8` / `+0xbc` | `Spell4.innateCostEMMId0` / `innateCostEMMId1` |
| `+0x108` | bit-scatter of `Spell4.propertyFlags` (P, slot 0x58) and `uiFlags` (U, slot 0x59): bit0=P1, 1=P2, 2=P0, 3=P4, 4=P8, 5=P6, **6=P9**, 7=P10, 8=P11, 9=P12, 10=P3, 11=P5, 12=P15, 13=P17, 14=P18, 15=P19, 16=P20, 17=P21, 18=P22, 19=P23, 20=P24, 21=P25, **22=P26**, 23=P27, 24=P28, 25=P29, 26=P30, 27=P7, 28=P13, **29=P31**, 30=U0, 31=U1 |
| `+0x10c` | bit0=U2, 1=U5, 2=U6, 3=U7, 4=U4, 5=U8, 6=U3, 7=U9, 8=U10, **9=U11**, 10=U12, 11..20=`Spell4Base.targetingFlags` bits 0..9, 21..25 Spell4HitResults flags, 26 = `Spell4TargetMechanics.flags` bit0, 27..31 TargetMechanics flags |
| `+0x184` | `Spell4.thresholdTime` (slot 0x32) |

## 1. GetCastTime — `0x1405e9d50`

`FUN_14054e340(desc, desc+0x00, player)`: re-resolves the spell; if the unit's `+0x18` record exists and
`FUN_1407a1680(spellMgr, **(unit+0x18), spellId)` (map `spellMgr+0x598`) has an entry whose 4 spell slots contain this
spell and whose `[0]` and `[5]` are non-zero, returns `[5]`; else **`desc+0x1c` = `Spell4.castTime`**.
Returns number `float(ms) * 0.001` (seconds). Unknown spell / no Game.Spell arg -> `0` (number, not nil).
The `+0x598` record is the Creature2 activate-spell data (`Creature2.spell4IdActivate00..03`,
`activateSpellCastTime`, `activateSpellMinRange`, `activateSpellMaxRange`; see `spec/protocol/0x01B0` and `0x07FF`
`use_target_cast_info`). **PROVISIONAL**: the exact record layout and that the local player's `unit+0x18` is null
(so the player path always returns `Spell4.castTime`) were not traced.

UI: cast time for Normal/Multiphase/Aura/RapidTap tooltips when there is no cast-info string.

## 2. GetCastTimeOverride — `0x1405e9e30`

`text record +0x48` = **`Spell4.tooltipCastTime`** (ms) `* 0.001` -> number. `0` if unknown spell or no text record.
UI: used as the cast time when `GetCastInfoString()` is non-empty.

## 3. GetCastInfoString — `0x1405e9f00`

Text of **`Spell4.localizedTextIdTooltipCastInfo`** (`text record +0x4c`) via `FUN_14034bdd0`, run through the
Weasel formatter object (`FUN_1400b6f30`, vtable `0x140b69230`; `FUN_1400b7660` calls `DAT_140c63648` with no
arguments), converted to UTF-8 (`FUN_14018f0e0`) and pushed as a string. `FUN_14034bdd0` never returns null: a
missing/zero id gives the empty wide string `DAT_140b7b704`, so the result is `""` for spells without the text.
Unknown spell -> `0` pushed as a number (`*(L->top) = 0; tt = 3`), i.e. **0, not nil**. (Same for 4.)
UI: if non-empty it replaces the generated "Instant / X sec cast" line.

## 4. GetCostInfoString — `0x1405ea130`

Same as 3 with **`Spell4.localizedTextIdTooltipCostInfo`** (`text record +0x50`). Unknown spell -> number `0`.
UI: "always use the override string if available"; else the cost line is built from GetCasterInnateCosts /
GetCasterInnateRequirements.

## 5. GetThresholdTime — `0x1405ea360`

`t = desc+0x184` (**`Spell4.thresholdTime`**, ms). If `desc+0x18` (castMethod) `== 7` (ChargeRelease), instead
`t = Σ thresholdDuration` over all **`Spell4Thresholds`** rows with `spell4IdParent == this spell's ID`
(`FUN_140564fb0` count, `FUN_140564f40` i-th record `+0x10`). Returns `float(t) * 0.001`. Unknown spell -> `0`.
Threshold records (`FUN_140561340`, map `spellMgr+0x788` keyed by `spell4IdParent`): `+0x00 spell4IdParent`,
`+0x04 spell4IdToCast`, `+0x0c orderIndex`, `+0x10 thresholdDuration`, `+0x14 vitalEnumCostType00`, … ; each list is
heap-sorted by `orderIndex` (`FUN_140566940`).
UI: used for PressHold (2) and ChargeRelease (7) cast times.

## 6. GetMinimumRange — `0x1405ea490`

`FUN_1403ad860(spellMgr, spellId, player)`: Creature2 activate override (`[8]`, as in 1) else **`desc+0x6c` =
`Spell4.targetMinRange`** (F32). Number; `0` for an unknown spell.

## 7. GetMaximumRange — `0x1405ea560`

`FUN_1403ad8f0`: override `[9]` if non-zero, else **`desc+0x70` = `Spell4.targetMaxRange`** (F32). Number; `0` unknown.
UI: max 0 -> no range line; min 0 -> "Range X m"; else "Range min-max m".

## 8. GetCasterInnateCosts — `0x1405ea980`

Unknown spell -> **nil**. Otherwise a new table, then for `i = 0, 1`: `type = desc+0xa8+4i`
(**`Spell4.innateCostType0/1`**), `value = desc+0xb0+4i` (**`Spell4.innateCost0/1`**); skipped unless
`type != 0 && type < 31 && value != 0`. If `type == 15` (Focus) `value = (int)(float(value) * FUN_140462a90(player))`
(`spec/rules/regen-and-resources.md` §3.2: `prop[135] + IntensityFrac * GF[1267].datafloat01`). Each kept entry is a
subtable `{ eVital = type, nValue = value }` (keys set in that order; wide key strings `0x140b23708` "eVital",
`0x140b23718` "nValue") appended at index 1, 2 (`FUN_1400fb1d0` counter starting at 1). Empty table when none.
`innateCostEMMId*` is not used here.

## 9. GetCasterInnateRequirements — `0x1405eb7d0`

Unknown spell -> **nil**. Otherwise a table; if `spell+0x40` (caster-innate record) is null it stays empty.
Record (built in `FUN_14055e180` only for Spell4 rows with `casterInnateRequirement0 != 0 ||
casterInnateRequirement1 != 0 || targetBeginInnateRequirement != 0`):
`+0x00/+0x04 casterInnateRequirement0/1`, `+0x08/+0x0c casterInnateRequirementEval0/1`,
`+0x10/+0x14 casterInnateRequirementValue0/1`, `+0x18 targetBeginInnateRequirement`,
`+0x1c targetBeginInnateRequirementEval`, `+0x20 targetBeginInnateRequirementValue`.
For `i = 0, 1` where `(int)Value_i > 0`: subtable `{ eVital = casterInnateRequirement_i, nValue =
casterInnateRequirementValue_i, eEval = casterInnateRequirementEval_i }` (key order eVital `0x140b23650`, nValue
`0x140b238d0`, eEval `0x140b238e0`), appended at 1, 2.
UI: used for the cost line when GetCasterInnateCosts is empty.

## 10. GetChannelData — `0x1405ed640`

Unknown spell, or `spell+0x50 == NULL` -> **nil**. The channel record exists only when **`Spell4Base.castMethod`
is 1 (Channeled) or 3 (ChanneledField)** (`(m-1) & ~2 == 0` in `FUN_14055e180`):
`+0x00 Spell4.channelInitialDelay`, `+0x04 channelMaxTime`, `+0x08 channelPulseTime`, `+0x0c spellChannelFlags`.
Returns `{ fMaxTime = maxTime*0.001, fInitialDelay = initialDelay*0.001, fPulseTime = pulseTime*0.001 }` (keys
pushed as strings in that order via `lua_settable`).
UI: `tChannelData.fMaxTime` is the channel time for Channeled / ChanneledField.

## 11. GetRequiredLevel — `0x1405eb3c0`

Needs the player unit; `class = *(player + 0xdc)` (< 23). Scans `spellMgr + 0x58 + class*0x10` (vector of 0x18-byte
entries `{spell*, characterLevel:u32, (int)costMultiplier:u32, prerequisiteId}` built by `FUN_140560b20` from
**`SpellLevel.tbl`** rows with `classId < 23`, `characterLevel < 100` and a resolvable `spell4Id`, in table order)
for the first entry whose spell's `desc+0x00` equals this spell's id; returns that **`SpellLevel.characterLevel`**
as a number. No player, no match, unknown spell -> **nil**. (Not affected by `prerequisiteId`.)
UI: "Requires level N" when `> unitPlayer:GetLevel()`.

## 12. GetSpellServiceTokenCost — `0x1405eedb0`

If `desc+0x108 & 0x20000000` (= **`Spell4.propertyFlags` bit 31, 0x80000000**): linear scan of
**`Spell4ServiceTokenCost.tbl`** for `spell4Id == desc+0x00` -> `serviceTokenCost` (0 if no row,
`FUN_1405a4d90`), pushed as a `Game.Money` (`FUN_140501210`) = `{ amount, type 15 GroupCurrency, alt 0, item 0,
account currency 9 = ServiceToken }`. Flag clear or unknown spell -> **nil**.
UI: `monCost:GetAmount() > 0` -> "can be cast with N service tokens".

## 13. GetTooltips — `0x1405eaec0`

Unknown spell or no text record -> **nil**. Else a table with four string fields, each the Weasel-formatted text
(as in 3) of a text-record id, set in this order (wide key strings at the listed addresses):
1. `strLASTooltip` (`0x140b236b8`) = `Spell4.localizedTextIdActionBarTooltip` (rec `+0x20`)
2. `strCasterTooltip` (`0x140b23660`) = `Spell4.localizedTextIdCasterIconSpellText` (rec `+0x24`)
3. `strPrimaryTargetTooltip` (`0x140b23688`) = `...PrimaryTargetIconSpellText` (rec `+0x28`)
4. `strSecondaryTargetTooltip` (`0x140b23618`) = `...SecondaryTargetIconSpellText` (rec `+0x2c`)

The null checks after `FUN_14034bdd0` never fail (it returns `""` for a missing id), so all four keys are always
present (possibly `""`). Weasel `$` token evaluation: `spec/rules/combat-formulas.md` §4.
UI: `strLASTooltip` is the general description.

## 14. IsFreeformTarget — `0x1405ee640`

Bool. `desc+0x108` bit 22 (0x400000) = **`Spell4.propertyFlags` bit 26 (0x4000000)**. If castMethod == 7, the flag
is read from the spell of the **first `Spell4Thresholds` row by `orderIndex`** (`spell4IdToCast`, global lookup
`FUN_1407a0fd0`) when there is one. Unknown spell -> `false`.

## 15. IsMovingInterrupted — `0x1405ee7b0`

Bool: `desc+0x108` bit 6 (0x40) = **`Spell4.propertyFlags` bit 9 (0x200)**. Unknown -> `false`.
UI: "Stationary" vs "Mobile" (only for spells with a cast time or non-instant methods).

## 16. IsSelfSpell — `0x1405ee4a0`

Bool, `FUN_1403b4ec0` on the spell (or, for castMethod 7, on the first threshold spell as in 14, resolved with the
player): `t = desc+0x7c` (**`Spell4TargetMechanics.targetType`** of `Spell4Base.spell4TargetMechanicId`):
`true` if `t ∈ {0, 2, 7}`, or (`castMethod == 3` (ChanneledField) && `desc+0x9c` (`Spell4Base.creature2IdPositionalAoe`)
`== 0` && `t ∈ {4, 8}`). Unknown -> `false`.
UI: "Freeform" (14) takes precedence, then "Self", else "Targeted".

## 17. ShouldHideCooldownInTooltip — `0x1405eecf0`

Bool: `desc+0x10c` bit 9 (0x200) = **`Spell4.uiFlags` bit 11 (0x800)**. Unknown -> `false`.

## 18. GetAbilityCharges — `0x1405edff0`

`spellId = desc+0`, `baseId = desc+4`. Returns **nil** when: unknown spell, no player, no charge record
`FUN_1407a16f0(spellId)` (map `spellMgr + 0x5b8` keyed by Spell4 id, record at node `+0x24`), or
`bonus + rec[0] == 0` where `bonus = FUN_1405a76a0(world, baseId)` (`world+0x6db8` map, bonus max charges from spell
effect 90 ModifyAbilityCharges, `spec/rules/spell-effects.md`). Otherwise a table, keys in this order:

| key | value |
|---|---|
| `nChargesRemaining` | `FUN_1405a6c30(world, baseId)`: charges in `world+0x6d98` (set by 0x0914 AbilityCharges), 0 if none |
| `nChargesMax` | `rec[0] + bonus` |
| `fRechargeTime` | `(uint)(rec[1] * player+0xa04 (CDR, prop 136)) * 0.001` seconds |
| `nRechargeCount` | `rec[2]` |
| `fRechargePercentRemaining` | `FUN_1405a6f40`: 100.0 when no charge entry for `baseId`; 0.0 when its timer is not running; else `elapsed(timer) / (rec[1] * cdr)` (`FUN_140195f70`) — note it is a 0..1 fraction of elapsed time despite the name **(UNCONFIRMED semantics of FUN_140195f70)** |

Record `rec` = `{ Spell4.abilityChargeCount, Spell4.abilityRechargeTime, Spell4.abilityRechargeCount }`.
**PROVISIONAL**: the builder of `spellMgr+0x5b8` was not traced; mapping follows column order and
`spec/protocol/0x0914-AbilityCharges.md` (which names `abilityChargeCount` / `abilityRechargeTime`).
Key strings: `0x140b23b88` nChargesRemaining, `0x140b23b38` nChargesMax, `0x140b23b50` fRechargeTime,
`0x140b23ae0` nRechargeCount, `0x140b23b00` fRechargePercentRemaining.
UI: when present, the cooldown line uses `fRechargeTime` and `nRechargeCount`; `nChargesMax > 1` shows a charges line.

## 19. GetLasTierDesc — `0x1405ee870`

Weasel-formatted text (as in 3) of **`Spell4.localizedTextIdLASTier`** (text record `+0x34`). Unknown spell / no
text record -> **nil** (error path sets only the type tag to 0).
UI: tier 5 and tier 9 bonus lines from `AbilityBook.GetAbilityInfo(...).tTiers[5/9].splObject`.

## 20. GetLasBonusEachTierDesc — `0x1405eeab0`

Same with **`Spell4Base.localizedTextIdLASTierPoint`** (text record `+0x38`). UI: "next tier bonus" from tier 1's
spell. (The `lasTierPointTooltipData00..09` floats at rec `+0x40` are presumably the formatter's arguments elsewhere;
this native passes none.)

## Open points

- `world + 0x7d18` per-player spell override map (0.1): filler not traced.
- `spellMgr + 0x598` Creature2 activate record layout and whether the player's `unit+0x18` is ever non-null (1, 6, 7).
- `spellMgr + 0x5b8` charge record builder (18).
- Error paths: 1, 2, 3, 4, 5, 6, 7 push number `0` (`value = 0, tt = 3`); 8, 9, 10, 11, 12, 13, 18, 19, 20 push nil
  (`tt = 0`); 14-17 push `false`.
