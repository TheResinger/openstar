---
title: Text Formatter ("Weasel" strings)
status: derived
date: 2026-12-21
client_functions:
  - FUN_1400b7d60
  - FUN_1400b7090
  - FUN_1400b7480
  - FUN_1400b67e0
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
  - FUN_1404ddaf0
  - FUN_1404ddb40
  - FUN_1404dc400
  - FUN_1404db7e0
  - FUN_1404ddfc0
  - FUN_1404de080
  - FUN_1404de160
  - FUN_1404de280
  - FUN_1404de340
  - FUN_1404de400
  - FUN_1404de480
  - FUN_14054f9e0
  - FUN_140550680
  - FUN_140550860
  - FUN_1406636b0
  - FUN_140663840
  - FUN_14072d790
  - FUN_14072d8c0
  - FUN_14041c7a0
  - FUN_14013f0d0
  - FUN_14013f3c0
  - FUN_140140390
  - FUN_1401a5420
  - FUN_140431a00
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
  - Quest2.tbl
  - Episode.tbl
  - Creature2.tbl
  - Item2.tbl
  - TradeskillSchematic2.tbl
  - Achievement.tbl
  - Race.tbl
  - Class.tbl
---

# Text Formatter (build 16042)

The client fills `$1n`, `$c(XP)`, `$?f/a/b;` and `$(spell=38779.cd)` into its localized texts. Lua reaches it through
`String_GetWeaselString` (`FUN_140040ea0`, in game `FUN_14050da00`); the client formats spell texts with it and no
arguments (`FUN_1400b7660`). This is the English formatter, vtable `0x140b564f0`. `FUN_1400b7d60` is its entry and
`FUN_1400c12b0` its main loop. Implemented in `openstar-lua` `weasel.rs` (sections 1 to 3) and `spell_tokens.rs`
(section 4) over `openstar-rules` `tooltip_data.rs`.

## 1. Arguments

An argument has a name, a count (1 unless given), a float, a sex (0 male, 1 female, 2 neither), a faction, any number
of keys (`FUN_1400b67e0` adds one) and named properties. Its position is a key too. The first argument added is the
current one until a code names another (`FUN_1400b7480`), so `$(name)` alone reads it. From Lua (`FUN_1400407f0`, `FUN_14050d3a0`):

| Value | Argument |
|---|---|
| number | count and float, no name |
| string | the name |
| table | `name`, `count`, `sex` (`"male"` / `"female"`), `key`, and any other string as a property |
| table with `strLiteral` | in game only (`FUN_14050d3a0`; the pre-game `FUN_1400407f0` does not read it): a literal argument (`FUN_1404ddb40`, vtable `0x140b69170`) named by that string, and nothing else of the table counts. Slot 1 of that vtable (`0x14013d8f0`) returns the field `+0x58`, which the constructors set to 1 and only this path clears; with 0 `FUN_1400b8980` then inserts its text as it is: not formatted again and with its `{...}` notes kept. `CombatLog.lua` builds its line templates this way (`{ strLiteral = '$1n' }`) |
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
`.property` up to the `)`. `bindpoint` inserts the bind point's name (`FUN_1404de400`; text 0x29a3b without one).

| Kind | Inserts |
|---|---|
| `item` (`FUN_1404de080`), `vitem` (`FUN_1404de280`), `creature` (`FUN_1404ddfc0`) | the row's name |
| `schematic` (`FUN_1404de160`) | `TradeskillSchematic2.localizedTextIdName`, else the name of its `item2IdOutput` |
| `achievement` (`FUN_1404de340`) | `Achievement.localizedTextIdTitle` |
| `keybinding` (`FUN_1404de480`) | the `InputAction`'s first key in its long form, else its second |
| `eff` (`FUN_1404de8d0`) | a `Spell4Effects` value, below |
| `spell` (`FUN_1404df2c0`) | a `Spell4` value, below; the spell's name when the property gives nothing |
| `cc` | `dataIntNN` / `dataFloatNN` of the `CCStateAdditionalData` row in the effect's `dataBits07` |
| `smod`, `emod` | `modNN`: `data00..03` of `Spell4Modification` / `Spell4EffectModification` |
| `thrsh` | `costNN`: `Spell4Thresholds.vitalCostValueNN` times the focus cost modifier; `ms`: its `thresholdDuration` |
| `gf` (`FUN_1404e01e0`) | `dataIntNN` / `dataFloatNN` of a `GameFormula` row |

A token without its row stays unresolved and prints nothing; a row without a text prints
`##-- Creature 12 not found -##` (`Item`, `Schematic`, `Virtual item`, `Achievement` likewise).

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

## 5. Quest texts and names

`FUN_14054f9e0` formats a quest's text with these arguments:

| Key | Argument |
|---|---|
| `self` | a creature (`FUN_1404dc400`), blank without its row: its name, the faction `Creature2.factionId`, and the properties `faction`, `name` and `race` |
| `target`, `player` | the local player (`FUN_1404db7e0`): name, sex, base faction, and the properties `faction`, `name`, `level` (the scaled level when there is one), `race` and `class` (`Race.tbl` / `Class.tbl`, `localizedTextIdNameFemale` for a female), `title`, `fulltitle` and `path` (texts 0x1b150..0x1b153) |
| `quest`, `objectiveN` | the quest and its objectives, for callers that pass one; none of the natives below does |

| Native | Text and `self` |
|---|---|
| `Quest:GetSummary` (`FUN_1406636b0`), `GetCompletedSummary` (`FUN_140663840`) | `localizedTextIdText`, `localizedTextIdCompletedSummary`; the quest's first receiver |
| `Quest:GetMoreInfoText` (`FUN_140550680`) | the `MoreInfoSay` / `MoreInfoText` pairs up to the first where either comes out empty; the first giver |
| `Quest:GetCompletionObjectiveText`, `GetCompletionObjectiveShortText` (`FUN_140550860`) | `localizedTextIdCompletionOverride`, `localizedTextIdCompletedObjectiveShort`, with no arguments; without that text, text 0x4c3 `Talk to $^$1n` with the first receiver, and nothing without receivers |
| `Episode:GetDesc` (`FUN_14072d790`), `GetSummary` (`FUN_14072d8c0`) | `localizedTextIdBriefing`, `localizedTextIdEndSummary`, with no arguments. `GetTitle` is not formatted |

What the quest, objective and episode texts of build 16042 use: the tokens `creature`, `item`, `vitem`, `schematic`,
`keybinding` and one `spell`, plain or after a letter (`$m(creature=75087)`); `$(player.name)`, `$(player.class)`,
`$(player.race)`; `$(self.visual=131)`, which prints nothing; `$2n`, `$2?g/../..;`, `$?f(player)/../..;` and `$?c/../..;`.

An item's name on its own goes through the formatter as well: `Item:GetName` (`FUN_14041c7a0`) formats `$1n` with an
argument named by the item (`FUN_1404ddaf0`), so `Outrider's Hand Warmers{p:Outrider's Hand Warmers}` loses its note and
reads in the singular. The same argument is built for `Item:GetDetailedInfo` (`FUN_14066e860`) and
`CraftingLib.GetSchematicInfo` (`FUN_140599010`).

## 6. Links

Formatted texts are drawn as AML, where a link is an element with a `Link`: `<text Link="Location:19398">Ancient
Tower</text>`. Any element takes the style attributes (`FUN_14013f0d0`, from `FUN_14013f3c0`), over its parent's style:
`Font`, then `Link`, which turns the colour to `ff8080f0` (`0x140c2c940`), then `TextColor`, which wins over the link's,
then `Align`. The link step is skipped when the window's byte `+0x33a` is set `[unproven]`: what sets it was not read.

The markup is read as XML: `FUN_14013f3c0` walks the nodes of a parsed document. Markup that leaves an element open
draws nothing. `ChallengeLog.lua`'s `DrawTierInfo` passes `<P Font="CRB_InterfaceSmall" ... Align="Right">0%` with no
`</P>` for a challenge with one tier, and the real client's row shows no progress there (Rootbrute Slayer, compared
2026-12-21). **PROVISIONAL**: that the whole text is dropped rather than the open element alone; the parser was not
read.

**Blanks between two tags are no text.** `FUN_1401a5420` tells what comes next in the markup: it passes over blanks (a space and
the characters 9 to 13), and only when neither a tag, a comment nor the end follows goes back and takes them as part of the
text `[code]`. So text keeps the blanks at its ends, but one made of blanks alone does not exist. The quest tracker writes
`<T Font="CRB_InterfaceSmall">0% </T> <T Font="CRB_InterfaceSmall">Jump through Primal Manifestations</T>` in a window whose
`Font` is `Subtitle`: the real client has the one small space of the first element, and a line of the small font's height
`[capture]`. Taken as text, the blank between them makes the line as high as `Subtitle` and the gap as wide.

A line ends at a `</P>` (`0x14013faa0` -> `FUN_140140390`), which moves down by the line's height even when the line is
empty; the start of a `<P>` breaks none `[code]`. It moves by no less than the height of the font in force at that `</P>`
(the document's `+0x2e8`), whatever the line's own text is in. So the character creation's `<P>Faction:<P>Dominion</P></P>` is one line and a
blank one.

A click on a link (`FUN_140431a00`) reads its kind: `Location:<WorldLocation2 id>` (`FUN_140426630`), `Schematic:<id>`
(the event `WorkOrderLocate`) and `Archive:<title>`. The quest texts use `Location` and `Schematic`.

## 7. Verified against live data

Quest 3480's page in the Quest Log reads like the real client's: both creatures' names, "Ancient Tower" in the link's
colour, and the reward items without their plural notes.


On the test server a level 3 Stalker's Impale reads "Deal 140 physical damage to 2 foes and reduce the cooldown of
Punish by 1.5 to 2.5s." from its `eff` and `spell` tokens, and its cost line "35 Suit Power". The numbers were not
compared with the real client's.

## Open

- What `$?c` asks.
- The columns a creature argument's sex (`+0x15b & 3`) and race (`+0x15a`) come from; Openstar leaves both out, along
  with the player's `title` and the properties named after its race and path.
- How the client reads the malformed closings some quest texts have (`< /text>`); Openstar takes them as `</text>`.
- Openstar finds no group for `$?p`, reads only the name of a unit or item argument from Lua, prints nothing for a row
  without a text, and does not act on a click on a link.
- The player's modified copy of an effect (`world + 0x7d38`) and the factor `FUN_1402479c0` gives effect type 11's item
  budget are not modelled.
