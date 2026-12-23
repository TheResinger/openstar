---
title: The Prerequisite Checker and the Level-Up Unlocks That Ask It
status: partial
date: 2026-12-21
client_functions:
  - FUN_1404a1ca0
  - FUN_1404a2090
  - FUN_1404a2100
  - FUN_14049c560
  - FUN_14049fd50
  - FUN_14049d760
  - FUN_14049efc0
  - FUN_14049f010
  - FUN_1404a18f0
  - FUN_1404af7d0
  - FUN_1404af8c0
  - FUN_1404b36e0
  - FUN_1404b37e0
  - FUN_1404b38e0
  - FUN_1404b39c0
---

# The Prerequisite Checker and the Level-Up Unlocks That Ask It (`WildStar64.exe` Build 16042)

Openstar: `openstar-lua`'s `prerequisite` and `level_up`. Only the condition types listed in §2 are written up here.
Others are in the specs of the systems they ask about (`dispels.md` type 93, `phasing.md` types 24 / 25 / 232,
`launch-pads-and-model-poses.md` type 119).

## 1. A row's result `[code]`

`FUN_1404a1ca0(checker, context, id)` finds the `Prerequisite.tbl` row (an unknown id fails) and evaluates its up to
three conditions with `FUN_1404a2100(checker, context, condition)`, stopping at the first with a
`prerequisiteTypeId` of 0. `flags & 1` clear is AND, set is OR; either stops as soon as it is decided.

`context` is the caller's:

| offset | value |
|-------:|-------|
| `+0x00` | the unit |
| `+0x2c` | the level the caller asks about, read only by types 224 and 225 |

`FUN_1404a2090(comparison, actual, value)` compares by 1 `==`, 2 `!=`, 3 `>`, 4 `>=`, 5 `<`, 6 `<=`. The conditions
marked "== / !=" below know only 1 and 2 instead: any other comparison fails.

## 2. Condition types `[code]`

`FUN_1404a2100` switches on `prerequisiteTypeId` and calls most checks through the checker's vtable `0x140b67740`.

| type | vtable | check | passes when |
|-----:|--------|-------|-------------|
| 1 | inline | - | the unit's level (`+0x3c`, else `+0x38`) compares to `value`; no unit fails |
| 3 | `+0x40` | `FUN_14049c560` | == / !=: the unit's class (`+0xdc`), or without a unit the local player's, is `value` |
| 11 | inline | - | prerequisite `objectId` passes; comparison 2 negates it |
| 12 | `+0x80` | `FUN_14049c800` | == / !=: whether the unit is dead (`+0x250`, or `+0x254`, not read, or kind 23, a ghost), as 0 or 1, is `value` |
| 28 | inline (`0x1404a3045`) | - | == / !=: the unit is in combat (`+0x2ac`); `value` is not read; no unit fails |
| 52 | `+0x478` | `FUN_14049fd50` | == / !=: the active path (`DAT_140c65970 + 0x08`) is `value`; the unit is not read, and without a path manager no path matches |
| 177 | inline | - | the unit's own level (`+0x38`) compares to `value`; no unit fails |
| 224 | `+0x3b8` | `FUN_14049efc0` | == / !=: `XpPerLevel[asked level].abilityPointsPerLevel` (`+0x0c`) is not 0; an unknown level fails with either |
| 225 | `+0x3c0` | `FUN_14049f010` | == / !=: the asked level is at least `GameFormula[942].dataint0` (10; 6 without the row, cached on the first call) |
| 227 | `+0x198` | `FUN_14049d760` | == / !=: the local player has AMP `objectId` (`EldanAugmentation`) in the current spec (`FUN_1403cdf50`, staged ones included); any other unit fails with either |
| 250 | `+0x60` | `FUN_14049c6a0` | == / !=: the unit's base faction is `value`; no unit fails |
| 292 | `+0x6c8` | `FUN_1404a18f0` | the local player's saved rank of Primal Matrix node `objectId` (`FUN_1404d6a60`) compares to `value`; any other unit fails |

`value` and `objectId` are not read by the types whose row does not name them: the AMP rows (24286..24741) fill `value`
with something else.

## 3. The unlocks' own test `[code]`

`FUN_1404af7d0(unlock, level)` decides whether a level-up unlock applies to the local player:

1. With a prerequisite (`+0x20`): no player fails; else it must pass, with the player as the unit and `level` at
   `context + 0x2c`.
2. With a path (`+0x24`) other than 4: it must be the player's (`unit + 0x3700`).
3. With a class (`+0x28`) other than 0x17: it must be the player's (`unit + 0xdc`).

`level` is the player's in `GetLevelUpUnlock` (`FUN_1407032b0`, 0 without a player), the unlock's own in the pending set
(`FUN_1404b0e70`) and the asked one in `GetUnlocksForLevel` (`FUN_1404b1290`), for the unlocks at level -1 too. So a
level -1 unlock such as "+1 AMP Power" is listed at the levels that grant it.

## 4. Where the unlocks come from `[code][table]`

`FUN_1404af8c0` builds them once, in this order, and `FUN_1404b39c0` gives Lua a table of each (its numbers as signed
32-bit ones, so `nLevel` is -1 there and a class ability's `nId` is negative):

| source | id | system | level | type | text | icon | extra |
|--------|----|-------:|-------|------|------|------|-------|
| `LevelUpUnlock.tbl` (`FUN_1404b36e0`), any path and class | `ID` | row | row | row | `localizedTextIdDescription` | `displayIcon` | `levelUpUnlockValue` |
| path level rewards (`FUN_1404b37e0`), one per object | `(1 << (30 - kind)) \| PathReward.ID` | 1 | path level | below | the object's name | below | the object's id |
| `SpellLevel.tbl` rows of a class below 0x17, a level below 100 and a known spell (`FUN_1404b38e0`) | `0x80000000 \| ID` | 0 | `characterLevel` | 22 | `Spell4Base.localizedTextIdName` | `Spell4Base.icon` | `spell4Id` |

The path rewards' kinds: 0 item (type 0x24, the item's icon), 1 spell (0x25, its base spell's icon), 2 title (0x26) and
4 scanbot profile (0x28), both with `ClientSprites:Icon_ItemMisc_letter_0001`, and 3 quest (0x27). Each keeps the
reward's `prerequisiteId` and path. Openstar does not build these.

## 5. What the shipped unlocks ask `[table]`

| prerequisites | types | used by |
|---------------|-------|---------|
| 18, 19 | 250 | zones, dungeons and cities per faction |
| 2966 | 52 (Scientist) | "Scanbot Customization" |
| 4106 | 1 (level < 1: never) | retired unlocks |
| 23556 | 224 | "+1 Ability Tier Point" at every level |
| 23592, 38331 | 225 and 1 | "+1 AMP Power" from level 11, "+7 AMP Power" at level 10 |
| 29672, 29673 | 3 | "Tank Stance", "Hybrid Stance" |
| 24286..24741 (18 rows) | 227 | the abilities unlocked by AMPs (level 16) |
| 44234, 44245, 44249, 44250, 44251, 44255 | 292, some through 11 | the abilities unlocked by the Primal Matrix (level 50) |

Checked against the unmodified client: a level 3 Esper's "Level 4" lists "Concentrated Blade" (`SpellLevel` 648) and
"4th Slot Open" (`LevelUpUnlock` 30), and neither level -1 unlock.
