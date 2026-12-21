---
title: Text Formatter ("Weasel" strings)
status: derived
date: 2026-12-20
client_functions:
  - FUN_1400b7d60
  - FUN_1400c12b0
  - FUN_1400c1980
  - FUN_1400b7780
  - FUN_1400b86f0
  - FUN_1400b8980
  - FUN_1400b8010
  - FUN_1400b7660
  - FUN_1400c2500
  - FUN_1400c2830
  - FUN_140040ea0
  - FUN_14050da00
  - FUN_1400407f0
  - FUN_14050d3a0
  - FUN_1404de8d0
  - FUN_1404df2c0
  - FUN_1404e01e0
  - FUN_1404de6f0
  - FUN_1404de760
  - FUN_1404de7d0
  - FUN_14041f1b0
  - FUN_140565aa0
tables:
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4Effects.tbl
  - Spell4AoeTargetConstraints.tbl
  - Spell4StackGroup.tbl
  - SpellPhase.tbl
  - Spell4Thresholds.tbl
  - Spell4Modification.tbl
  - Spell4EffectModification.tbl
  - CCStateAdditionalData.tbl
  - GameFormula.tbl
---

# Text Formatter (build 16042)

The client fills `$1n`, `$c(XP)`, `$?f/a/b;` and `$(spell=38779.cd)` into its localized texts. Lua reaches it through
`String_GetWeaselString` (`FUN_140040ea0`, in game `FUN_14050da00`); the client formats spell texts with it and no
arguments (`FUN_1400b7660`). This is the English formatter, vtable `0x140b564f0`. `FUN_1400b7d60` is its entry and
`FUN_1400c12b0` its main loop. Implemented in `openstar-lua` `weasel.rs` (sections 1 to 3) and `spell_tokens.rs`
(section 4) over `openstar-rules` `tooltip_data.rs`.

## 1. Arguments

An argument has a name, a count (1 unless given), a float, a sex (0 male, 1 female, 2 neither), a faction, an optional
key and named properties. From Lua (`FUN_1400407f0`, `FUN_14050d3a0`):

| Value | Argument |
|---|---|
| number | count and float, no name |
| string | the name |
| table | `name`, `count`, `sex` (`"male"` / `"female"`), `key`, and any other string as a property |
| table with `strLiteral` | in game only (`FUN_14050d3a0`; the pre-game `FUN_1400407f0` does not read it): a literal argument (`FUN_1404ddb40`, vtable `0x140b69170`) named by that string, and nothing else of the table counts. Its slot 1 says 0, where an ordinary argument's (`0x140b69300`) says 1, and `FUN_1400b8980` then inserts its text as it is: not formatted again and with its `{...}` notes kept. `CombatLog.lua` builds its line templates this way (`{ strLiteral = '$1n' }`) |
| object | its name |
| nil, boolean | none: it takes no position |

## 2. Grammar

`\n` in a text is a line break, `$$` a dollar sign. After a `$`, in any order until one ends it:

| Code | Meaning |
|---|---|
| `^`, `~` | the next letter is upper / lower case |
| `i` | the next insertion gets an indefinite article (`FUN_1400c2500`): its `{i:...}` note, else `an` before a vowel, else `a` |
| `1`..`9` | the argument at that position; one letter of the table below follows |
| `(...)` | inserts a token (section 4), an argument by key or position, `argument.property`, or a property of the current argument (`FUN_1400b7780`) |
| `x(...)` | letter `x` for the argument in the parentheses |
| `?x/a/b/c;` | one of the parts (section 3) |

The letters (`FUN_1400c1980`; case does not matter):

| Letter | Inserts |
|---|---|
| `n` | the name |
| `p` | the possessive: `'` after an s, else `'s` |
| `#` | the name, plural unless the count is 1 |
| `+` | the count, a no-break space and the name for that count; the count alone without a name |
| `f`, `f0`..`f9` | the float with that many decimals and grouped thousands, then the name as `+` does |
| `c` | the count |
| `m` | the plural name |
| `t` | the count in milliseconds as `mm:ss`, `hh:mm:ss` or `Nd hh:mm:ss` |
| `o`, `s`, `r`, `h`, `a` | him / he / himself / his / his by sex: `her, she, herself, hers, her`; `it, it, itself, its, its`; for a count of 2 or more `them, they, themselves, theirs, their` |

A plural (`FUN_1400c2830`) is the name's `{p:...}` note; else a name that ends in s stays, y becomes `ies`, and any
other gets an `s`. An insertion drops the `{...}` notes (`FUN_1400b8980`): `Vital.tbl` 12 is
`Suit Power{p:Suit Power}` and shows as "35 Suit Power". Inserted names and tokens are formatted themselves, seven
levels deep at most, except a literal argument's (section 1).

## 3. Choices: `$?x/a/b/c;` (`FUN_1400b86f0`)

The condition picks a part from 0; past the end, the last one.

| `x` | Part |
|---|---|
| `b` | 0 with a bind point, else 1 |
| `e(arg)` | 0 when the argument exists, else 1 |
| `f` | 0 for faction 166, 1 for 167, else 2 |
| `g`, `g(arg)` | the argument's sex |
| `p` | 0 in a group, 1 in an instance group, 2 in none |
| `q` | 1 when the count is not 0 |
| `c` | `[unproven]` a flag that is not identified |

## 4. Tokens (`FUN_1400b8010`)

`kind=id`, tried in this order. The first six take no property, and the text goes on after the digits; the others read
`.property` up to the `)`. `bindpoint` inserts the bind point's name.

| Kind | Inserts |
|---|---|
| `item`, `schematic`, `vitem`, `creature`, `achievement`, `keybinding` | the name |
| `eff` (`FUN_1404de8d0`) | a `Spell4Effects` value, below |
| `spell` (`FUN_1404df2c0`) | a `Spell4` value, below; the spell's name when the property gives nothing |
| `cc` | `dataIntNN` / `dataFloatNN` of the `CCStateAdditionalData` row in the effect's `dataBits07` |
| `smod`, `emod` | `modNN`: `data00..03` of `Spell4Modification` / `Spell4EffectModification` |
| `thrsh` | `costNN`: `Spell4Thresholds.vitalCostValueNN` times the focus cost modifier; `ms`: its `thresholdDuration` |
| `gf` (`FUN_1404e01e0`) | `dataIntNN` / `dataFloatNN` of a `GameFormula` row |

Properties are searched for inside the text after the dot, ignoring case, so one property carries its modifiers:
`abs` (absolute), `ms` (a number of ms as seconds), `rawint`, and for a float `pctadd` (v − 1), `pctsub` (1 − v) or
`pct` as a percentage. Numbers print with at most three decimals (`FUN_1404de6f0`), seconds with at most two
(`FUN_1404de760`), without zeros at the end; percentages with one decimal unless it is 0 (`FUN_1404de7d0`).

**`eff`**: `inputN` is the effect's tooltip magnitude for the player (`combat-formulas.md` §4) with the item budget of
the player's level (`FUN_14041f1b0`), rounded; `dataNN` is `dataBitsNN`, as a float unless `ms` or `rawint` (`msf`: a
float of ms); then `tickTimeMs`, `durationMs`, `durationM`, `durationH`, `delayMs` and `threat` (a percentage).

**`spell`**, in the order tested:

| Property | Value |
|---|---|
| `castTime` | `tooltipCastTime`, else `castTime`, in seconds |
| `cd` | the cooldown |
| `sc` | `Spell4StackGroup.stackCap` |
| `auraDuration` | `spellDuration` |
| `chargeTotal`, `rechargeTime`, `rechargeAmount` | the ability charges |
| `totalDuration` | `thresholdTime` |
| `cost0`, `cost1` | the innate costs |
| `minRange`, `maxRange` | the target range |
| `channelMax`, `channelPulse`, `channelDelay` | the channel's times |
| `lasDataNN` | `Spell4Base.lasTierPointTooltipDataNN`; `asdmg`, `admg` and `sdmg` take that share of Assault and Support Power (`FUN_140565aa0`), `cost` applies the focus cost modifier |
| `aoeMax`, `aoeMin`, `aoeTC` | `Spell4AoeTargetConstraints` `maxRange`, `minRange`, `targetCount` |
| `cTooltip`, `ptTooltip`, `stTooltip`, `abTooltip` | the caster, primary target, secondary target and action bar texts |
| `mpMs`, `mpN` | the `SpellPhase` delays summed, all or through phase N |

## 5. Verified against live data

On the test server a level 3 Stalker's Impale reads "Deal 140 physical damage to 2 foes and reduce the cooldown of
Punish by 1.5 to 2.5s." from its `eff` and `spell` tokens, and its cost line "35 Suit Power". The numbers were not
compared with the real client's.

## Open

- What `$?c` asks.
- Arguments whose text is inserted as it is are not told apart from the others.
- Openstar leaves `schematic`, `achievement` and `keybinding` tokens unresolved, finds no group for `$?p`, and reads
  only the name of a unit or item argument.
- The player's modified copy of an effect (`world + 0x7d38`) and the factor `FUN_1402479c0` gives effect type 11's item
  budget are not modelled.
