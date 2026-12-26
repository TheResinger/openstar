---
title: Experience, Con Differentials, Quest XP, Elder Points, and Path XP
status: derived
date: 2026-11-19
client_functions:
  - FUN_140029820
  - FUN_1403c6d80
  - FUN_1403d9a60
  - FUN_14045edd0
  - FUN_1404ccce0
  - FUN_1404cd1b0
  - FUN_1404cd220
  - FUN_1404cd230
  - FUN_14050cbf0
  - FUN_14050ccb0
  - FUN_14050cce0
  - FUN_1405534b0
  - FUN_140709460
tables:
  - XpPerLevel.tbl
  - LevelDifferentialAttribute.tbl
  - Quest2.tbl
  - Quest2Difficulty.tbl
  - PathLevel.tbl
  - GameFormula.tbl
  - Creature2Difficulty.tbl
  - RewardPropertyPremiumModifier.tbl
---

# Experience, Con Differentials, Quest XP, Elder Points, and Path XP

This specification documents every experience-related curve and formula proven from the WildStar client (`WildStar64.exe` Build 16042), its `.tbl` data tables, and `XPBar.lua`, and explicitly marks what only the server computed (`[unproven]`).

Wire cross-references:
- [0x01AC-ExperienceGained.md](../protocol/0x01AC-ExperienceGained.md) — non-kill XP gain notification (quests, exploration, general awards) and total/rested XP sync.
- [0x091B-UnitExperienceGainList.md](../protocol/0x091B-UnitExperienceGainList.md) — combat/kill XP gain breakdown (`base`, `rested`, `group`, `guild`, `item/buff`) per killed unit.
- [0x01A4-ElderPointsGained.md](../protocol/0x01A4-ElderPointsGained.md) — Elder Points state update at level cap.
- [_QUESTING.md](../protocol/_QUESTING.md) — quest lifecycle, objective progression, and turn-in messages.

---

## 1. Player Level Cap & Cumulative XP Curve `[code][table][lua]`

### 1.1 Level Cap & XP-to-Level Lookup `[code][table]`

- **Maximum Player Level**: `GameFormula[145].dataint0` (`0x91`, `+0x04`) = **`50`** (`[code]` `FUN_1403c6d80`, `FUN_140029820`; fallback `50` in `XPBar.lua` `knMaxLevel`).
- **Cumulative Player XP State**: stored on the client world object (`DAT_140c65898`) at:
  - `*(uint32 *)(gWorld + 0x1678)` — `GetXp()` (cumulative lifetime XP up to the level-50 threshold).
  - `*(uint32 *)(gWorld + 0x167c)` — `GetXpToCurrentLevel()` (`XpPerLevel[level].minXpForLevel`).
  - `*(uint32 *)(gWorld + 0x1680)` — `GetXpToNextLevel()` (`XpPerLevel[level + 1].minXpForLevel - XpPerLevel[level].minXpForLevel`, or `0xFFFFFFFF` at level cap).
  - `*(float *)(gWorld + 0x1684)` — `GetXpPercentToNextLevel()` (`(curXp - curStart) / (nextStart - curStart)`).
- **Binary Search (`FUN_140029820`) `[code]`**:
  Given cumulative `totalXp`, `FUN_140029820` binary-searches `XpPerLevel.tbl` rows `1 .. GameFormula[145].dataint0` (`1..50`) for the highest row `ID` whose `minXpForLevel` (`+0x04`) satisfies `minXpForLevel <= totalXp`.
- **Level-Up Point Grants (`FUN_1403d9a60`, `FUN_14045edd0`) `[code][table]`**:
  When the player's base level increases to `L`, the client fires Apollo event `"PlayerLevelChange"` with `(L, XpPerLevel[L].attributePointsPerLevel [+0x10], XpPerLevel[L].abilityPointsPerLevel [+0x0c])`.
  - In Build 16042 (post-Drop 6 Free-to-Play revamp), `attributePointsPerLevel = 0` for all levels `1..50`, while `abilityPointsPerLevel = 0` for levels `1..9` and `1` per level for levels `10..50` (`41` level-based ability tier points total).

### 1.2 Complete `XpPerLevel.tbl` Table (`ID 1..50`) `[table]`

Schema of `XpPerLevel.tbl`:
`ID` (`+0x00`), `minXpForLevel` (`+0x04`), `baseQuestXpPerLevel` (`+0x08`), `abilityPointsPerLevel` (`+0x0c`), `attributePointsPerLevel` (`+0x10`), `baseRepRewardPerLevel` (`+0x14`).
*(Row `51` exists as a sentinel with `minXpForLevel = 2,147,483,647`.)*

| Level | `minXpForLevel` (Cumulative) | XP to Next Level | `baseQuestXpPerLevel` | `abilityPoints` | `baseRepReward` | Level | `minXpForLevel` (Cumulative) | XP to Next Level | `baseQuestXpPerLevel` | `abilityPoints` | `baseRepReward` |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **1** | 0 | 655 | 100 | 0 | 0 | **26** | 1,123,510 | 216,650 | 13,326 | 1 | 266 |
| **2** | 655 | 1,055 | 100 | 0 | 0 | **27** | 1,340,160 | 250,040 | 13,326 | 1 | 266 |
| **3** | 1,710 | 1,150 | 152 | 0 | 0 | **28** | 1,590,200 | 286,530 | 13,326 | 1 | 266 |
| **4** | 2,860 | 1,460 | 152 | 0 | 0 | **29** | 1,876,730 | 327,560 | 17,212 | 1 | 362 |
| **5** | 4,320 | 1,960 | 152 | 0 | 0 | **30** | 2,204,290 | 372,600 | 17,212 | 1 | 362 |
| **6** | 6,280 | 2,640 | 245 | 0 | 376 | **31** | 2,576,890 | 422,380 | 17,212 | 1 | 362 |
| **7** | 8,920 | 3,590 | 245 | 0 | 376 | **32** | 2,999,270 | 476,720 | 24,771 | 1 | 362 |
| **8** | 12,510 | 4,820 | 245 | 0 | 376 | **33** | 3,475,990 | 536,960 | 24,771 | 1 | 362 |
| **9** | 17,330 | 6,530 | 537 | 0 | 376 | **34** | 4,012,950 | 601,820 | 24,771 | 1 | 362 |
| **10** | 23,860 | 8,610 | 537 | 1 | 376 | **35** | 4,614,770 | 673,320 | 34,632 | 1 | 362 |
| **11** | 32,470 | 11,360 | 537 | 1 | 376 | **36** | 5,288,090 | 750,630 | 34,632 | 1 | 362 |
| **12** | 43,830 | 14,740 | 968 | 1 | 376 | **37** | 6,038,720 | 834,730 | 34,632 | 1 | 362 |
| **13** | 58,570 | 18,950 | 968 | 1 | 376 | **38** | 6,873,450 | 925,290 | 47,209 | 1 | 362 |
| **14** | 77,520 | 24,010 | 1,035 | 1 | 226 | **39** | 7,798,740 | 1,024,140 | 47,209 | 1 | 362 |
| **15** | 101,530 | 30,290 | 1,035 | 1 | 226 | **40** | 8,822,880 | 1,129,420 | 47,209 | 1 | 362 |
| **16** | 131,820 | 37,560 | 1,447 | 1 | 226 | **41** | 9,952,300 | 1,243,840 | 55,114 | 1 | 294 |
| **17** | 169,380 | 46,370 | 1,447 | 1 | 226 | **42** | 11,196,140 | 1,366,210 | 55,114 | 1 | 294 |
| **18** | 215,750 | 56,600 | 2,617 | 1 | 226 | **43** | 12,562,350 | 1,497,790 | 55,114 | 1 | 294 |
| **19** | 272,350 | 68,600 | 2,617 | 1 | 226 | **44** | 14,060,140 | 1,638,080 | 55,183 | 1 | 294 |
| **20** | 340,950 | 82,350 | 3,283 | 1 | 226 | **45** | 15,698,220 | 1,789,450 | 55,183 | 1 | 294 |
| **21** | 423,300 | 98,470 | 3,283 | 1 | 226 | **46** | 17,487,670 | 1,949,340 | 71,423 | 1 | 294 |
| **22** | 521,770 | 116,480 | 3,648 | 1 | 266 | **47** | 19,437,010 | 2,121,310 | 71,423 | 1 | 333 |
| **23** | 638,250 | 137,330 | 3,648 | 1 | 266 | **48** | 21,558,320 | 2,303,690 | 71,423 | 1 | 333 |
| **24** | 775,580 | 160,730 | 6,155 | 1 | 266 | **49** | 23,862,010 | 2,498,080 | 71,423 | 1 | 333 |
| **25** | 936,310 | 187,200 | 6,155 | 1 | 266 | **50** | 26,360,090 | *(cap)* | 75,000 | 1 | 100 |

---

## 2. Rested XP & Creature Kill Bonus Formula `[code][table][lua]`

- **Client State**: `GetRestXp()` reads `*(int32 *)(gWorld + 0x1688)`.
- **`GetRestXpKillCreaturePool()` (`FUN_14050cbf0`) `[code][table]`**:
  Reads `b = GameFormula[341].datafloat0` (`0x155`, `+0x18`; Build 16042 value **`0.5`**; `datafloat01 = 0.5`, `datafloat02 = 0.5`):
  $$\text{restKillCreaturePool} = \begin{cases} \left\lfloor \text{float}(\text{restXp}) \times \left(\dfrac{1.0}{b} + 1.0\right) \right\rfloor & \text{if } b > 0 \\ 0 & \text{if } b \le 0 \end{cases}$$
  With `b = 0.5`, `restKillCreaturePool = 3 * restXp`.
- **Implied Server Rule for Rested Kill XP `[code][lua]`**:
  In `XPBar.lua` (`RedrawXP` lines 517–527 and `ConfigureXPTooltip` lines 543–553):
  - `wndRestXPBarFill` renders `nCurrentXP + nRestedXP` (the raw stored rested bonus XP).
  - `wndRestXPBarGoal` renders `nCurrentXP + nRestedXPPool` (the exact point on the XP bar where rested XP will run out if the player levels solely by killing creatures).
  - Algebraically, for `nRestedXPPool = (1/b + 1) * restXp = 3 * restXp` to be the point where `restXp` hits `0`, each creature kill granting un-rested XP $X_{\text{kill}}$ must grant **`restedBonus = b * X_kill = 0.5 * X_kill`** (`+50%` bonus kill XP), deducting `restedBonus` (`1:1`) from `restXp` (`totalGain = 1.5 * X_kill`, so `restXp` is `1/3` of `totalGain`).
- **Rested XP Accrual Rate `[unproven]`**:
  How fast `restXp` accumulates while logged out in normal zones vs. sanctuaries vs. player housing decor bonuses (Housing rest XP buffs) is computed solely by the server and delivered in `0x01AC` / character login state (`[unproven]`).

---

## 3. Elder Points & Elder Gems at Level 50 `[code][table][lua]`

Once `unitPlayer:GetLevel() == 50`, `XPBar.lua` switches the main XP bar to **Elder Points (EP)** (`0x01A4 ElderPointsGained`):

- **Client State**:
  - `GetElderPoints()` (`FUN_14050ccb0`): `*(uint32 *)(gWorld + 0x168c)` — progress toward the next Elder Gem (`0 .. 74,999`).
  - `GetLifetimeElderPoints()` (`FUN_14050cce0`): `*(uint32 *)(gWorld + 0x1690)`.
  - `GetPeriodicElderPoints()`: weekly accumulated Elder Points toward the weekly cap.
- **When the bar shows `[lua][code]`** (at every level): `XPBar.lua` (`RedrawAllPastCooldown`) goes by the console variable
  `hud.xpBarDisplay` (home layer Character, default 0): 1 always, 2 never, 3 in combat, 4 out of combat, and at 0 the bar
  is hidden. `OnXpChanged` (`UI_XPChanged`, `UpdatePathXp`, `ElderPointsGained`) has the Options addon set it to 1 the first
  time, which the settings files keep. The `UI_XPChanged` of a login's 0x025E comes before `XPBar` has its handlers
  ([ui-lifecycle.md](ui-lifecycle.md) §1.1), so a character without a saved value has no bar until its first experience, path
  experience or Elder Points. That case itself was not seen on the real client: in the captures of 2026-12-25 and -26 the
  account's `Realm.<account>.<realm>.ini` already held `hud.xpBarDisplay=1`, and the bar was there from the login.
- **`GameFormula[645]` (`0x285`) Constants (`FUN_140709460` `@0x14070b4a4..0x14070b55a`) `[code][table][lua]`**:
  - **`GameLib.ElderPointsPerGem`** = `GameFormula[645].dataint0` (`+0x04`, fallback `10,000`) = **`75,000`** EP per Elder Gem (`CurrencyType` `3`). Note that `75,000` equals `XpPerLevel[50].baseQuestXpPerLevel`.
  - **`GameLib.ElderPointsDailyMax`** *(UI tooltip key `BaseBar_ElderPointsWeeklyMax` — weekly periodic cap)* = `GameFormula[645].dataint01` (`+0x08`, fallback `15,000`) = **`18,750,000`** EP (`250` Elder Gems per reset period).
  - **Rested EP**: `XPBar.lua` (`RedrawEP` lines 427–453) applies the exact same `GetRestXp()` and `GetRestXpKillCreaturePool()` (`3 * restXp`) to Elder Point gains below the periodic cap.
- **EP Gain Ratio & Cap Overflow Conversion `[candidate][unproven]`**:
  - `GameFormula[645].datafloat0 = 1.0` (`[table][candidate]`: `1.0` EP per `1` XP that would have been earned at level 50).
  - `GameFormula[645].datafloat01 = 0.12` (`[table][candidate]`: candidate Copper-per-XP overflow conversion rate once the player reaches the periodic Elder Point cap or currency cap; exact server overflow payout formula is `[unproven]`).

---

## 4. Con Differential System (`LevelDifferentialAttribute.tbl`) `[code][table][lua]`

The client's Con Manager singleton (`DAT_140c65a10`, vtable `0x140b68f28`, initialized in `FUN_1404ccce0`) indexes `LevelDifferentialAttribute.tbl` into an RB-tree keyed by `levelDifferentialValue` (`+0x08`).

### 4.1 Con Band Lookup (`FUN_1404cd220`, `FUN_1404cd1b0`) `[code][table]`

1. `GetLevelDifferential` (`vtable + 0x18`, `FUN_1404cd220`):
   $$\Delta L = \text{targetEffLevel} - \text{playerEffLevel}$$
2. `GetConRow` (`vtable + 0x10`, `FUN_1404cd1b0`):
   Clamps $\Delta L$ to $[\Delta L_{\min}, \Delta L_{\max}]$ across loaded rows in `LevelDifferentialAttribute.tbl`, then returns the `lower_bound` row (first row with `row.levelDifferentialValue >= clampedDiff`).

In Build 16042, `LevelDifferentialAttribute.tbl` has 9 contiguous rows covering `[-4, +4]`:

| `ID` (`conId`) | `levelDifferentialValue` ($\Delta L$ Range) | Con Name (`localizedTextId`) | Stock UI Con Color (`TargetFrame.lua`) `[lua]` | `questXpMultiplier` (`+0x0c`) `[table]` |
|---:|---|---|---|---:|
| `1` | `<= -4` (clamped to `-4`) | Trivial (`295458`) | Grey (`ff666666`) | `1.0` |
| `2` | `-3` | Inferior (`295459`) | Green (`ff00ff00`) | `1.0` |
| `3` | `-2` | Minor (`295460`) | Cyan (`ff00ffff`) | `1.0` |
| `4` | `-1` | Easy (`295461`) | Blue (`ff8080f0`) | `1.0` |
| `5` | `0` | Average (`295462`) | White (`ffffffff`) | `1.0` |
| `6` | `+1` | Moderate (`295463`) | Yellow (`ffffff00`) | `1.0` |
| `7` | `+2` | Tough (`295464`) | Orange (`ffff8050`) | `1.0` |
| `8` | `+3` | Hard (`295465`) | Red (`ffff0000`) | `1.0` |
| `9` | `>= +4` (clamped to `+4`) | Impossible (`295469`) | Purple (`ff8d38c9`) | `1.0` |

> **Build 16042 Note `[table]`**: Earlier WildStar builds had wider con thresholds (`-7..+5`) and decaying `questXpMultiplier` (`0.0` at Trivial up to `1.4` at Impossible). In Build 16042, Carbine compressed `levelDifferentialValue` to `-4..+4` and set `questXpMultiplier = 1.0` on all 9 rows so outleveled quests grant full XP, while preserving the multiplication in `FUN_1405534b0`.

### 4.2 Unit-vs-Unit Combat Con Differential (`FUN_1404cd230`) `[code][table]`

`ConManager::vtable + 0x20` (`FUN_1404cd230(conMgr, unitA, unitB, includeRank)`) computes the effective combat level differential from `unitA` against `unitB`:
$$\Delta L_{\text{combat}} = \text{clamp}\!\left(\text{effLevel}(B) - \text{effLevel}(A) + (\text{includeRank} \text{ ? } \text{CreatureRank}(B) : 0),\; \text{GF}[780].\text{dataint0},\; \text{GF}[781].\text{dataint0}\right)$$
where `GameFormula[780].dataint0 = -7` and `GameFormula[781].dataint0 = +7` (`CreatureRank` is `Creature2Difficulty.rankValue`; see [creature-stats.md](creature-stats.md)).

---

## 5. Quest XP & Reputation Formulas `[code][table]`

### 5.1 Quest XP (`Quest:GetRewardXp` / `CalcQuestXp`, `FUN_1405534b0`) `[code][table]`

Given a `Quest2.tbl` row (`conLevel` at `+0x10`, `reward_xpOverride` at `+0x40`, `quest2DifficultyId` at `+0x11c`) and the player's current `playerEffLevel`:

1. **Explicit Override**: If `Quest2.reward_xpOverride != 0`, return `Quest2.reward_xpOverride` directly (no difficulty or level-differential scaling).
2. **Standard Formula**:
   Let `conId = ConManager->GetConRow(Quest2.conLevel - playerEffLevel).ID`. Look up:
   - `baseXp = XpPerLevel[Quest2.conLevel].baseQuestXpPerLevel` (`+0x08`)
   - `diffMult = Quest2Difficulty[Quest2.quest2DifficultyId].xpMultiplier` (`+0x04`)
   - `conMult = LevelDifferentialAttribute[conId].questXpMultiplier` (`+0x0c`, `1.0` for all `conId` in Build 16042)

   $$\text{questXP} = \text{int32}\!\left(\text{float}(\text{baseXp}) \times \text{diffMult} \times \text{conMult}\right)$$
   *(Truncated toward zero via C `CVTTSS2SI`.)*

### 5.2 `Quest2Difficulty.tbl` Multipliers `[table]`

| `ID` | Typical Quest Usage | `xpMultiplier` (`+0x04`) | `cashRewardMultiplier` (`+0x08`) | `repRewardMultiplier` (`+0x0c`) |
|---:|---|---:|---:|---:|
| `1` | Breadcrumb / trivial | `0.25` | `1.0` | `0.25` |
| `2` | Light / quick task | `0.50` | `2.5` | `0.50` |
| `3` | Standard solo quest | `1.00` | `10.0` | `1.00` |
| `4` | 2+ Group / elite quest | `1.50` | `15.0` | `1.50` |
| `5` | 5+ Group / dungeon quest | `2.00` | `25.0` | `2.00` |
| `6` | Zero-reward / scripted | `0.00` | `0.0` | `0.00` |

**Worked Examples (Build 16042)**:
- Level 10 standard solo quest (`conLevel = 10`, `difficulty = 3`): `int(537 * 1.0 * 1.0) = 537 XP`.
- Level 20 2-player group quest (`conLevel = 20`, `difficulty = 4`): `int(3283 * 1.5 * 1.0) = 4,924 XP`.
- Level 50 5-player quest (`conLevel = 50`, `difficulty = 5`): `int(75000 * 2.0 * 1.0) = 150,000 XP` (`2` Elder Gems worth of EP before modifiers).

### 5.3 Quest Reputation Base `[table][candidate]`

`XpPerLevel[conLevel].baseRepRewardPerLevel` (`+0x14`) and `Quest2Difficulty[diffId].repRewardMultiplier` (`+0x0c`) provide the parallel reputation reward curve (`226..376 * repRewardMultiplier` when `Quest2` does not specify an explicit reputation override).

---

## 6. Path Experience Curve (`PathLevel.tbl`) `[code][table][lua]`

`PlayerPathLib.GetPathXPAtLevel` (`XPBar.lua` line 413) indexes `PathLevel.tbl` (`pathTypeEnum` at `+0x04`: `0=Soldier, 1=Settler, 2=Scientist, 3=Explorer`; `pathLevel` `1..30` at `+0x08`; cumulative `pathXP` at `+0x0c`). All four paths share the identical 30-level cumulative Path XP curve in Build 16042:

| Path Level | Cumulative `pathXP` | Needed for Next | Path Level | Cumulative `pathXP` | Needed for Next | Path Level | Cumulative `pathXP` | Needed for Next |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **1** | 0 | 30 | **11** | 3,000 | 630 | **21** | 15,150 | 1,920 |
| **2** | 30 | 90 | **12** | 3,630 | 690 | **22** | 17,070 | 3,000 |
| **3** | 120 | 150 | **13** | 4,320 | 750 | **23** | 20,070 | 3,300 |
| **4** | 270 | 210 | **14** | 5,070 | 1,080 | **24** | 23,370 | 3,600 |
| **5** | 480 | 270 | **15** | 6,150 | 1,200 | **25** | 26,970 | 3,900 |
| **6** | 750 | 330 | **16** | 7,350 | 1,320 | **26** | 30,870 | 4,200 |
| **7** | 1,080 | 390 | **17** | 8,670 | 1,440 | **27** | 35,070 | 4,500 |
| **8** | 1,470 | 450 | **18** | 10,110 | 1,560 | **28** | 39,570 | 4,800 |
| **9** | 1,920 | 510 | **19** | 11,670 | 1,680 | **29** | 44,370 | 5,100 |
| **10** | 2,430 | 570 | **20** | 13,350 | 1,800 | **30** | 49,470 | *(cap)* |

Outgoing Path XP awards scale on the server by `UnitProperty2[181]` (`PathXpMultiplier`, default `1.0`) and `RewardProperty` `7` (`data=7`, Signature `+50%` Path XP in `RewardPropertyPremiumModifier.tbl` row `13`).

---

## 7. Creature Kill XP: Client Multipliers vs. Server-Only Base `[table][unproven]`

### 7.1 What IS in the Client Tables `[table]`

1. **Creature Difficulty XP Multiplier (`UnitProperty2[131]` = `XpMultiplier`)**:
   `Creature2Difficulty.tbl` populates `unitPropertyMultiplier131` (synthesized into `creature->prop[131]` by `FUN_1404585c0`):
   - Solo difficulties (`ID 1..6`): `ID 1` (Minion) = `0.20`, `ID 2` (Grunt) = `0.30`, `ID 3` (Challenger) = `0.50`, `ID 4` (Normal) = `1.00`, `ID 5` (Superior) = `1.75`, `ID 6` (Prime/2-man) = `3.20`.
   - 5-player group difficulties (`ID 7..12`): `0.50`, `1.00`, `2.25`, `5.00`, `10.00`, `25.00`.
   - 20-player raid difficulties (`ID 13..15+`): `2.00`, `4.00`, `9.00`, ...
2. **Player XP Multipliers**:
   - `UnitProperty2[131]` (`XpMultiplier`, default `1.0`) — flask/potion/guild/housing XP buffs.
   - `UnitProperty2[114]` (`PvPXPMultiplier`, default `1.0`) — battleground/PvP XP buffs.
   - `RewardProperty` `7` (`data=1`, Signature tier 1 `+25%` character XP in `RewardPropertyPremiumModifier.tbl` row `14`; delivered via [0x092C-RewardProperties.md](../protocol/0x092C-RewardProperties.md)).
   - Rested kill bonus: `+50%` of base kill XP (`GameFormula[341].datafloat0 = 0.5`), deducted `1:1` from `restXp`.
3. **Wire Breakdown (`0x091B UnitExperienceGainList`)**:
   The client receives per-kill integers `{ baseXp, restedXp, groupBonusXp, guildBonusXp, itemBuffBonusXp }` in [0x091B-UnitExperienceGainList.md](../protocol/0x091B-UnitExperienceGainList.md) and displays combat floaters/chat log lines directly from those server-computed numbers.

### 7.2 What Is Server-Only (`[unproven]`)

Neither `XpPerLevel.tbl` nor `CreatureLevel.tbl` contains a `baseKillXp` column, and no function in `WildStar64.exe` computes creature kill XP. Consequently, the following are **server-only (`[unproven]`)**:
- The **base normal-creature kill XP curve** by creature level `1..50` (before multiplying by `Creature2Difficulty.unitPropertyMultiplier131`).
- The **level-difference kill XP modifier** when `creatureLevel != playerEffLevel` (including the grey-con Trivial cutoff where kills award `0 XP`).
- **Tagging / tap-sharing / contribution split** rules (open-tagging damage share vs. party split and `groupBonusXp` percentage per party member).
