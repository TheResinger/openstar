---
title: The Prerequisite Checker and the Level-Up Unlocks That Ask It
status: partial
date: 2026-12-24
client_functions:
  - FUN_1404a1ca0
  - FUN_1404a2090
  - FUN_1404a2010
  - FUN_1404a2100
  - FUN_1404a4ec0
  - FUN_1404a4f60
  - FUN_14049bf10
  - FUN_14049f3d0
  - FUN_14049f460
  - FUN_14049f4d0
  - FUN_14049f5b0
  - FUN_14049f690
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

Openstar: `openstar-lua`'s `prerequisite` and `level_up`. Some types are also in the specs of the systems they ask about
(`dispels.md` type 93, `phasing.md` types 24 / 25 / 232, `launch-pads-and-model-poses.md` type 119).

## 1. A row's result `[code]`

`FUN_1404a1ca0(checker, context, id)` finds the `Prerequisite.tbl` row (an unknown id fails) and evaluates its up to
three conditions with `FUN_1404a2100(checker, context, condition)`, stopping at the first with a
`prerequisiteTypeId` of 0. `flags & 1` clear is AND, set is OR; either stops as soon as it is decided.

`context` is the caller's:

| offset | value |
|-------:|-------|
| `+0x00` | the unit |
| `+0x08` | the other unit, the one the caller asks about, null for none |
| `+0x2c` | the level the caller asks about, read only by types 224 and 225 |

`FUN_1404a2090(comparison, actual, value)` compares by 1 `==`, 2 `!=`, 3 `>`, 4 `>=`, 5 `<`, 6 `<=`. The conditions
marked "== / !=" below know only 1 and 2 instead: any other comparison fails.

## 2. Condition types `[code]`

`FUN_1404a2100` switches on `prerequisiteTypeId` (1 to 295, jump table `0x1404a4848`) and calls most checks through the
checker's vtable `0x140b67740`. An entry is `{ type, comparison +0x04, objectId +0x08, value +0x0c }`. A row without a
condition passes as AND and fails as OR. "Rows" is how many of the 32131 rows of `Prerequisite.tbl` have the type
(`[table]`, build 16042).

Most callers go through vtable `+0x18` (`FUN_14049bf10(checker, unit, id, about, level, creature)`), which takes the local
player when `unit` is null and fails without either. `about` is the other unit: the creature, when its activation
(`FUN_14046c4d0`, `FUN_14046c580`) or its model's sequence (`FUN_14046c700`) is asked about, with the player as the unit.

Nothing remembers a result. What depends on one is asked again when something changes: `world + 0x6f98`, or a unit's
`+0x18a8`, is set by the quest (`FUN_1405fbdc0`, `FUN_1405fb830`), spell, public event, path and item handlers, and the next
`FUN_14046c300` of each unit asks for its activation and its sequence. The communicator asks on its own scans
(`quests.md` §8).

### 2.1 Built in Openstar

| type | rows | vtable | check | passes when |
|-----:|-----:|--------|-------|-------------|
| 1 | 860 | inline | - | the unit's level (`+0x3c`, else `+0x38`) compares to `value`; no unit fails |
| 2 | 125 | `+0x30` | `FUN_14049c4e0` | == / !=: the local player's race (`+0xd8`; 17 without one) is `value`; the unit is not read |
| 3 | 327 | `+0x40` | `FUN_14049c560` | == / !=: the unit's class (`+0xdc`), or without a unit the local player's, is `value` |
| 4 | 278 | `+0x58` | `FUN_14049c620` | == / !=: the faction of the unit's faction object (`+0x118`, 0 without one) is `value`; no unit fails |
| 6 | 5831 | `+0x418` | `FUN_14049f690` | == / !=: the state of quest `objectId` (`FUN_1405fbc40`), 4 to 7 counting as 0, is `value` |
| 7 | 974 | `+0x428` | `FUN_14049f770` | == / !=: whether achievement `objectId` has a completion time (entry `+0x20`), as 0 or 1, is `value` |
| 10 | 43 | `+0x50` | `FUN_14049c5e0` | == / !=: the local player's sex (`+0x34`; 3 without one) is `value`; the unit is not read |
| 11 | 2404 | inline | - | prerequisite `objectId` passes; comparison 2 negates it |
| 12 | 168 | `+0x80` | `FUN_14049c800` | == / !=: whether the unit is dead (`+0x250`, or `+0x254`, not read, or kind 23, a ghost), as 0 or 1, is `value` |
| 13 | 21 | `+0x120` | `FUN_14049d1c0` | == / !=: the local player has item `value` (`FUN_1403ac590`) in mask 0x1, worn |
| 14 | 465 | `+0x128` | `FUN_14049d200` | the same in mask 0x303, worn or carried |
| 15 | 3220 | inline | `FUN_1404a4ec0` | == / !=: the unit has a target node (`+0x15c8`) of a cast of spell `value` (`Spell4`, the cast's vtable `+0x08`): the spell is on it; no unit fails |
| 22 | 546 | `+0x408` | `FUN_14049f4d0` | how many of quest `objectId`'s objective in slot 0 are done compares to `value`: all it needs (`FUN_140551840`) once the quest is completed, else `FUN_1406113b0`, 0 for a quest not in the log |
| 23 | 346 | `+0x408` | `FUN_14049f4d0` | the same of slot 1 |
| 33 to 36 | 138/77/66/16 | `+0x408` | `FUN_14049f4d0` | the same of slots 2 to 5 |
| 24 | 90 | `+0x290` | `0x14049e640` | == / !=: bit `value` of the phases the player sees (`world + 0x6750`) |
| 25 | 44 | `+0x298` | `0x14049e640` | the same |
| 26 | 619 | `+0x2a0` | `FUN_14049e680` | == / !=: the current zone (`world + 0x74ec`) is `value` or under it (`FUN_1403c92e0`) |
| 28 | 230 | inline (`0x1404a3045`) | - | == / !=: the unit is in combat (`+0x2ac`); `value` is not read; no unit fails |
| 39 | 200 | inline | - | == / !=: the unit is a player (`+0x80` is 20); no unit fails |
| 40 | 338 | inline | `FUN_1404a4d90` | the unit's health in percent compares to `value`, as floats; no unit fails |
| 43 | 2998 | `+0x3f8` | `FUN_14049f3d0` | == / !=: quest `objectId` is active (`FUN_140552f50`) and its objective in slot `value` is not complete (`FUN_1405510d0`) and open (`FUN_140553790`) |
| 50 | 404 | inline | `FUN_1404699f0` | as type 15, of the casts of the other unit (`cast + 0x154`); without that unit only != passes |
| 51 | 97 | `+0x138` | `FUN_14049d280` | how many of item `objectId` the local player wears and carries (`FUN_1403ac840`, mask 0x303) compares to `value` |
| 52 | 549 | `+0x478` | `FUN_14049fd50` | == / !=: the active path (`DAT_140c65970 + 0x08`) is `value`; the unit is not read, and without a path manager no path matches |
| 56 | 81 | inline (`0x1404a2523`) | - | == / !=: the unit is under crowd control state `value` (`+0x2d8`); no unit fails |
| 64 | 66 | inline (`0x1404a24ad`) | - | the unit's class resource `objectId` (`+0x21c`, 0 from 11 on) compares to `value`, as floats; no unit fails |
| 71 | 141 | inline (`0x1404a23ad`) | `FUN_1404a4e30` | vital `objectId` (`FUN_140466520`) in percent of its maximum (`FUN_1404667c0`) compares to `value`, as floats; no unit fails |
| 73 | 195 | inline (`0x1404a23cb`) | - | vital `objectId`, cut to a whole number, compares to `value`; no unit fails |
| 59 | 824 | inline | `FUN_1404a4f60` | the stacks (`node + 0x50`) of spell `objectId` on the unit, added up, compare to `value` |
| 60 | 119 | inline | `FUN_14046a110` | the same of the other unit's casts; without that unit only != passes |
| 63 | 4 | `+0x78` | `FUN_14049c7b0` | == / !=: the unit is the local player |
| 67 | 186 | `+0x490` | `FUN_14049fe10` | == / !=: the player's path mission `objectId` is complete (its vtable `+0x38`) |
| 68 | 1893 | `+0x400` | `FUN_14049f460` | == / !=: quest `objectId`'s objective in slot `value` is complete (`FUN_1405510d0`), as every one of a completed quest is |
| 69 | 394 | `+0x440` | `FUN_14049f990` | == / !=: challenge `objectId` is running (entry `+0x30`) |
| 70 | 23 | `+0x448` | `FUN_14049f9d0` | == / !=: its tier (`+0x20`) is above `value` |
| 74 | 236 | `+0x450` | `FUN_14049fa80` | == / !=: the player is where challenge `objectId` starts (`+0x2c`) |
| 80 | 8 | inline | - | the unit's health compares to `value` |
| 83, 84 | 74, 15 | `+0xe0`, `+0xe8` | `FUN_14049cbb0`, `FUN_14049ccc0` | == / !=: the unit rides a vehicle, or for 84 a mount (its `+0xc0`, kind 7), of creature `objectId` (0 for any) in seat `value` (`+0xc8`, -1 for any) |
| 91 | 137 | `+0x4b0` | `FUN_14049ffb0` | the active path's level compares to `value` |
| 94 | 750 | `+0x410` | `FUN_14049f5b0` | == / !=: quest `objectId` is active, its objective in slot `value` is a checklist and the bit of the checklist unit (`+0x35f8`) is set (`FUN_140551730`). The unit is the first of the two that is no player and no ghost; without one only != passes |
| 102 | 303 | inline (`0x1404a2cc1`) | `FUN_1404a4fe0` | == / !=: an effect of `Spell4Effects` row `objectId` (its vtable `+0x30`) is in the unit's list `+0x15d0`; no unit fails |
| 107 | 123 | `+0x4b8` | `FUN_14049fff0` | == / !=: the same bit of path mission `objectId`'s progress (vtable `+0x40`) |
| 109 | 173 | `+0x2c8` | `FUN_14049e780` | == / !=: the current world is `objectId` |
| 116 | 32 | inline | - | == / !=: the unit is in stealth (`+0x54` above 1) |
| 117 | 415 | `+0x538` | `FUN_1404a0540` | == / !=: the player is in public event `objectId` (`event + 0x18`) |
| 118 | 2065 | `+0x540` | `FUN_1404a0590` | == / !=: the status of event objective `objectId` (`+0x10`) is `value`, 0 in an event the player is not in |
| 119 | 122 | `+0x548` | `FUN_1404a0650` | == / !=: the checklist unit's bit, as in type 94, of the objective's count (`+0x18`) |
| 120 | 39 | `+0x550` | `FUN_1404a0760` | == / !=: the player is in event `objectId` and, unless `value` is 0, on its team `value` (`event + 0xb8`) |
| 123 | 130 | `+0x568` | `FUN_1404a09d0` | the objective's count, the set bits of a checklist's (types 4 and 18, `FUN_1405f76f0`), compares to `value` |
| 125 | 153 | `+0x458` | `FUN_14049fac0` | == / !=: challenge `objectId` is on cooldown (`+0x34`) |
| 129 | 136 | inline (`0x1404a2b5a`) | `0x140561d80` | == / !=: a spell on the unit (`+0x15c8`) is in spell group `objectId`, that is one of its `Spell4GroupList` row's; no unit fails |
| 131 | 3 | inline | - | the unit's level compares to the other unit's; without that one only != passes |
| 143 | 113 | `+0x3a0` | `FUN_14049ef70` | == / !=: the world's difficulty (`world + 0x6424`) is `value` |
| 155 | 145 | `+0x508` | `FUN_1404a0360` | the state of path mission `objectId` (its vtable `+0xd0`), 0 without a record, compares to `value`. Openstar cannot tell a mission of type 0x12 |
| 160 | 31 | `+0x468` | `FUN_14049fbe0` | the count of challenge `objectId` (`+0x14`) compares to `value` |
| 177 | 185 | inline | - | the unit's own level (`+0x38`) compares to `value`; no unit fails |
| 201 | 83 | `+0x430` | `FUN_14049f810` | == / !=: bit `value` (0 to 63) of achievement `objectId`'s progress words (`+0x14`, `+0x18`, `FUN_140642a00`) |
| 215 | 30 | inline | `FUN_1404a4cf0` | the unit's shield in percent, as type 40 |
| 216 | 6 | inline | - | the unit's shield compares to `value` |
| 220 | 43 | `+0x498` | `FUN_14049fe80` | == / !=: bit `value` of path mission `objectId`'s progress (its vtable `+0x50`); no unit fails |
| 224 | 1 | `+0x3b8` | `FUN_14049efc0` | == / !=: `XpPerLevel[asked level].abilityPointsPerLevel` (`+0x0c`) is not 0; an unknown level fails with either |
| 225 | 2 | `+0x3c0` | `FUN_14049f010` | == / !=: the asked level is at least `GameFormula[942].dataint0` (10; 6 without the row, cached on the first call) |
| 226 | 6 | `+0x670` | `FUN_1404a1620` | == / !=: entitlement `objectId` is held (`FUN_1403d2140`); a unit that is no player and no ghost fails |
| 227 | 18 | `+0x198` | `FUN_14049d760` | == / !=: the local player has AMP `objectId` (`EldanAugmentation`) in the current spec (`FUN_1403cdf50`, staged ones included); any other unit fails with either |
| 231 | 241 | `+0x1a0` | `FUN_14049d7b0` | == / !=: the local player has unlocked AMP `objectId` (`world + 0x6df4`); any other unit fails with either |
| 233 | 55 | `+0x1a8` | `FUN_14049d820` | == / !=: the local player's ability with the base of spell `objectId` is at that spell's tier or above; any other unit, and a player without it, fails with either |
| 246 | 792 | `+0x130` | `FUN_14049d240` | as type 13 in mask 0x707, anywhere |
| 250 | 563 | `+0x60` | `FUN_14049c6a0` | == / !=: the unit's base faction is `value`; no unit fails |
| 273 | 16 | `+0x678` | `FUN_1404a1670` | the count of entitlement `objectId` compares to `value`, as type 226 |
| 279 | 1 | inline | `FUN_1404a4ec0` | type 15 of the unit and of the other unit |
| 280 | 3 | inline | `FUN_1404a4f60` | type 59 of the unit and of the other unit |
| 292 | 10 | `+0x6c8` | `FUN_1404a18f0` | the local player's saved rank of Primal Matrix node `objectId` (`FUN_1404d6a60`) compares to `value`; any other unit fails |

"compares" takes all six comparisons (floats by `FUN_1404a2010`), "== / !=" only 1 and 2: any other fails. `value` and
`objectId` are not read by the types whose row does not name them: the AMP rows (24286..24741) fill `value` with something
else.

### 2.2 Types the client never passes

Whatever the comparison, != included. Only a server can tell these.

- No case in the switch (`0x1404a4817`): 17, 21, 32, 45, 57, 58, 72, 75, 132, 144, 156, 157, 158, 161, 165, 181, 202, 247, 249,
  257, 258, 274, 282, 284. Only 21 is used (2 rows).
- The stub check `0x140001ba0`, which returns 0:
  27 (339), 29 (10), 30 (54), 46 (7), 47 (1654), 48 (2), 49 (60), 76 (238), 96 (3), 97 (1), 98 (9), 99 (2),
  100 (1), 101 (4), 126 (72), 127 (11), 142 (9), 147 (9), 153 (87), 154 (119), 163 (2), 164, 166, 167 (18),
  168 (2), 169, 180 (139), 189 (9), 192 (3), 193 (12), 203 (7), 222 (2), 242, 243 (2), 259 (4), 271 (2), 272,
  276 (3), 277 (1), 278 (1), 283, 285 (2), 294 (1).

### 2.3 Not built in Openstar

A prerequisite that needs one of these is unknown there, and each caller says what it makes of that. Before types 2 to 280 of
§2.1 and those of §2.2 were built, 2574 of the 32131 rows could be answered; now 26979 can (rows whose conditions are all known,
not following type 11).

The most used, with what the check reads. **PROVISIONAL**: the checks were read in passing and the functions they call mostly not,
so read them again before building one.

| type | rows | check | reads |
|-----:|-----:|-------|-------|
| 38 | 919 | `FUN_14049ecc0` | the caller's creature row (context `+0x18`), 0 without one, is `value`: no caller that has one is built |
| 214 | 639 | `FUN_14049d680` | a player's unlocked thing `value` by `FUN_1403bb170`, not read |
| 190 | 292 | `FUN_1404a14d0` | the player has the pet flair `value` unlocked (`FUN_1403a9c40`, `FUN_140224d00`) |
| 275 | 281 | `FUN_1404a17e0` | `FUN_1403b91d0(world, value)`, not read |
| 5 | 280 | `0x1404a25aa` | the standing of the unit's faction object with `objectId` (vtable `+0x20`) |
| 245 | 249 | `FUN_1404a1790` | `FUN_1403c16e0(value)`: a row, its entry in a manager and its own prerequisite |
| 54 | 248 | `FUN_14049fdc0` | the path manager offers mission `value` (`FUN_1404a1950`) |
| 19 | 243 | `FUN_14049f0f0` | the tier of the tradeskill of `TradeskillTier` row `objectId` (`+0x54` of the profession, 0 when not active) against the row's tier |
| 44 | 201 | `FUN_14049ee40` | `FUN_1403b4a20` over the units, by target group `value` |
| 31 | 175 | `FUN_14049ed50` | a unit of creature `objectId` within `value` metres |
| 16 | 134 | `FUN_14049e490` | the distance to `WorldLocation2` row `objectId` |
| 37 | 117 | `0x1404a3842` | a random number up to `value` |
| 148 | 89 | `FUN_1404a0150` | a settler infrastructure's state (`FUN_1403d2d60`) |
| 108 | 72 | `FUN_14049d940` | where the unit is about the other one, by a row of `FUN_140225580` |
| 218 | 59 | `FUN_1404a1580` | the datacube `value` is found (`FUN_1404a7f50`) |
| 270 | 56 | `FUN_1404a16c0` | the account's loyalty points (`+0x110`) |
| 130 | 51 | `0x1404a2bd8` | as 129, of the other unit's casts |
| 95 | 49 | `0x1404a2f9d` | the distance to the other unit |
| 221 | 49 | `FUN_14049d6d0` | an ability with the base spell `value` is in the current action set |
| 92 | 1 | `FUN_14049d5b0` | something `objectId` names (a row of `FUN_140239cc0` with flags) happened to the player in the last `value` ms (the list at `world + 0x7178`, by kinds 4 to 8) |
| 110 | 47 | `FUN_1404a00e0` | the count of path mission `objectId` (its vtable `+0x48` or `+0x40`) |
| 111 | 47 | `FUN_1404a03e0` | hazard `objectId` is active |
| 149 | 46 | `FUN_14049c840` | the unit fights (`+0x2ac`) or has `+0x1e4` set, a field not traced |

The rest, with their rows (`PrerequisiteType.tbl` has the text each shows when it fails):

8 (25), 9 (24), 18 (17), 20 (8), 41 (14), 42 (1), 53 (32), 55 (4), 61 (25), 62 (4), 77 (9), 82 (1),
85 (14), 86 (22), 87 (26), 88 (1), 90 (9), 92 (1), 93 (5), 103 (35), 104 (3), 105 (5), 106 (10), 112 (4), 113 (27),
114 (7), 115 (15), 122 (1), 124 (7), 128 (7), 133 (13), 134 (33), 135 (31), 136 (9), 137 (21), 139 (2), 141 (26),
145 (1), 146 (34), 150 (2), 151 (2), 152 (2), 159 (1), 162 (8), 170 (14), 171 (6), 175 (1), 176 (25), 178 (2),
179 (39), 182 (2), 183 (1), 185 (7), 186 (1), 187 (3), 188 (12), 191 (11), 194 (4), 195 (4), 196 (36), 199 (14),
200 (10), 204 (4), 217 (9), 219 (3), 223 (2), 228 (1), 230 (8), 232 (10), 234 (1), 235 (2), 237 (2), 239 (10),
240 (15), 241 (6), 244 (1), 248 (2), 251 (21), 252 (27), 253 (21), 254 (21), 255 (21), 260 (1), 266 (4), 267 (2),
268 (3), 269 (1), 281 (1), 286 (2), 288 (1), 289 (3), 290 (7), 291 (1), 293 (1), 295 (1).

No row uses 65, 66, 78, 79, 81, 89, 121, 138, 140, 172 to 174, 184, 197, 198, 205 to 213, 229, 236, 238, 256, 261 to 265 and
287.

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

## 6. What the Novice tutorial asks `[table]`

| creature | `prerequisiteIdAnimState` | means |
|----------|---------------------------|-------|
| 73419 Hoverboard Projector | 41799: not type 15 (spell 85562), and type 68 of 10527 or 10532, slot 1 | the walk is done and the player is not riding |
| 73735 Combat, 73743 Mission, 73745 Cryo Projector | 43088, 43092, 43094: type 43 of the slot, or type 6 with state 2 or 3 | from the objective on, for good |
| 73463, 73667, 73668 Sim-Mines | 41818, 41828, 41829: type 43 | while its objective is open |
| 73741 Housing Projector | 41955: type 6, state not 0, of 10525 or 10526 | from the quest on |
| 73498, 74745, 74746 Circuit Switches | 43109, 43110, 43111: type 43 | while its objective is open |

The circuits 73737 to 73739 hold the first of `modelSequenceIdAnimationPriority00..04` that passes (`creature-presentation.md`
§4.2): 1118 once type 68 passes, else 150. Their model's glow colour is on the timeline of its sequences: red in 150, green in
1118. The guide's lines in `CommunicatorMessages.tbl` (7970 to 8065) ask types 22, 33, 35, 43, 6 and 68.

Checked against the unmodified client: the prompts, 0x0097 on the Interact key, the guide's lines and the circuits' colours
come at the same steps.
