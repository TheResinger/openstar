---
title: Client Challenges, Medals, Timers, Sharing, Challenge Reward Tracks, Zone Completion, and UI Presentation (Phase 1)
status: derived
date: 2026-11-19
client_functions:
  - FUN_14007fb40
  - FUN_14008eb30
  - FUN_14008ec20
  - FUN_14008ecb0
  - FUN_14008fcb0
  - FUN_14008fe80
  - FUN_1400aa550
  - FUN_1400aa930
  - FUN_1400aacb0
  - FUN_140200220
  - FUN_1403f7480
  - FUN_1403f7530
  - FUN_1403f7580
  - FUN_14048ca80
  - FUN_14048cb50
  - FUN_14048d060
  - FUN_14048d120
  - FUN_14048d200
  - FUN_14048d370
  - FUN_14048d3d0
  - FUN_14048d5a0
  - FUN_14048d610
  - FUN_14048d7a0
  - FUN_14048d9b0
  - FUN_14048daf0
  - FUN_14048dbc0
  - FUN_14048dd20
  - FUN_14048dde0
  - FUN_14048ded0
  - FUN_14048e2b0
  - FUN_14048f880
  - FUN_14048f900
  - FUN_14048f960
  - FUN_14048f9f0
  - FUN_1404cf010
  - FUN_1404d1230
  - FUN_1404d13a0
  - FUN_1404d16d0
  - FUN_1404d18e0
  - FUN_1404d1910
  - FUN_1404d1d50
  - FUN_140684f50
  - FUN_1406850e0
  - FUN_140685170
  - FUN_140685210
  - FUN_1406853c0
  - FUN_140685480
  - FUN_140685540
  - FUN_140685600
  - FUN_1406857d0
  - FUN_140685950
  - FUN_140685a10
  - FUN_140685ad0
  - FUN_140685be0
  - FUN_140685d00
  - FUN_1406864e0
  - FUN_140686840
  - FUN_140686c20
  - FUN_140686e20
  - FUN_1406b9560
  - FUN_1406b9b80
  - FUN_1406ba350
  - FUN_1407109c0
  - FUN_140710c10
  - FUN_140710ce0
  - FUN_140710d60
  - FUN_140710e00
  - FUN_140710ec0
  - FUN_140710f40
  - FUN_140711110
  - FUN_140711220
  - FUN_1407113b0
  - FUN_140711470
  - FUN_14075f5b0
  - FUN_14079d2f0
tables:
  - AccountItem.tbl
  - Challenge.tbl
  - ChallengeTier.tbl
  - GameFormula.tbl
  - Item2.tbl
  - MapZone.tbl
  - MapZoneHexGroup.tbl
  - Prerequisite.tbl
  - RewardTrack.tbl
  - RewardTrackRewards.tbl
  - Spell4.tbl
  - TargetGroup.tbl
  - VirtualItem.tbl
  - WorldLocation2.tbl
  - WorldZone.tbl
  - ZoneCompletion.tbl
related_opcodes:
  - 0x00A9
  - 0x00AA
  - 0x00C5
  - 0x00C6
  - 0x00C7
  - 0x00E0
  - 0x00E1
  - 0x012B
  - 0x07CD
  - 0x07CE
  - 0x07CF
  - 0x07D3
  - 0x07D5
---

# Client Challenges & Challenge Reward Tracks (`WildStar64.exe` Build 16042)

In WildStar Reloaded (F2P / Build 16042), **Challenges** are timed or area-scoped solo/group mini-objectives with Bronze/Silver/Gold tiers that feed per-zone **Challenge Reward Tracks** (`RewardTrack.tbl` where `rewardTrackTypeEnum == 3`) and **Zone Completion** (`ZoneCompletion.tbl` counter type `2`). Every claim below carries a provenance tag (`[code]`, `[table]`, `[lua]`, `[candidate]`, `[unproven]`) per [README.md](README.md).

---

## 1. Client Runtime Architecture & Managers `[code]`

1. **`CChallengeManager` (`DAT_140c65948`, initialized in `FUN_14048ca80` / `FUN_14048cb50`):**
   - `mgr + 0x10`: RB-tree of static `CChallengeDef` (`0x50`B) definitions loaded from `Challenge.tbl` + `ChallengeTier.tbl`.
   - `mgr + 0x30`: RB-tree of live `ChallengeEntry` (`0x60`B = 24 `u32` words) runtime records populated by [0x00C7 ChallengeStateList](../protocol/0x00C7-ChallengeStateList.md) (`FUN_14048ded0`).
   - `mgr + 0x68 + 8 * challenge_type` (`6` slots for wire `challenge_type` `0..5`): pointer to the currently active `ChallengeEntry` in that type slot (only one challenge per wire `challenge_type` slot is tracked as active at a time; attempting to start a second fires `0x00C6` `event_type = 10` `ChallengeTypeAlreadyActive`).
   - `mgr + 0xd0`: per-challenge UI/display state map (`FUN_14048dde0`). `FUN_14048ded0` seeds it with the entry's `current_tier` (`+0x20`, `MOV R8D, [RBX+0x20]` at `0x14048e0e0`) on an id's first `0x00C7`; `FUN_14048dde0` stores it only for an id with a definition and a tier below 4.
   - `mgr + 0x48`: `map<u32 zone, u32 reward_track_id>` (`0x28`-byte nodes, `FUN_14048c8a0`), read only by `ChallengesLib.GetRewardTrackByZone` (`FUN_140711010`: nil for zone 0, a missing zone or a 0 track, else `FUN_1406b9790` pushes the `Game.RewardTrack`) and cleared with the entries by `FUN_14048d060` when the world is set up (`FUN_1403e3350`). None of the references to `DAT_140c65948` inserts into it `[code]`, but it does not stay empty: the real client's Challenge Log shows "Reward Track - Introductory Zones (Level 3-6)" (track 16) for Northern Wilds (zone 35), a panel `ChallengeLog.lua:UpdateRewardTracker` shows only for a track this native returns. Track 16 is the `rewardTrackId` of every `Challenge.tbl` row of that zone, and every zone's rows name a single track `[table]`. **PROVISIONAL**: which function inserts, and when; Openstar adds a definition's zone and track with its first 0x00C7 entry.
   - `FUN_14048ded0` (0x00C7) keeps an entry for every `challenge_id`, `Challenge.tbl` row or not, and fires `ChallengeTimeUpdated(id)` for each. Then by the entry's `challenge_type` slot: when the slot holds this entry, `is_activated == 0` empties it (and on `completion_count == 1` counts zone completion) while `is_activated != 0` fires `ChallengeUpdated(id)`; when it holds another entry or none, `is_activated != 0` takes the slot and fires `ChallengeUpdated(id)`. The slot index is not bounds-checked. `[code]`
   - `ChallengesLib.GetActiveChallengeList` (`FUN_1407109c0`) returns `{ [id] = Game.Challenges }` for the entries with a definition at `mgr + 0x10` whose `in_start_area` (`+0x2c`) or `is_activated` (`+0x30`) is set. `Game.Challenges:GetId` / `GetType` (`FUN_1406850e0` / `FUN_140685170`) return 0 when there is no player (`DAT_140c65898 + 0x78`). `[code]`
2. **`CRewardTrackManager` (`DAT_140c65a38`, `FUN_1404d1230..1404d1d50`):**
   - Stores static `RewardTrack.tbl` and `RewardTrackRewards.tbl` definitions (`mgr + 0x30`) and live `RewardTrackEntry` states (`0x07D3`, `0x07CD`, `0x07D5`), tracking one active `RewardTrack` per `rewardTrackTypeEnum` at `mgr + 0xb8 + 8 * type` (`type == 3` is `RewardTrackType_Challenge`).
   - `FUN_1404d16d0` (0x07CD, and 0x07D3 with `silent = 1`) keeps an entry only for a `RewardTrack.tbl` row whose `rewardTrackTypeEnum < 6`; when any `reward_ids` entry is not a `RewardTrackRewards.tbl` row (`FUN_1404d1230` returns `0x80004005`) the entry is deleted (`FUN_1404d2cb0`). With `is_active` the track replaces its type's slot, whatever was there, and when not silent fires `RewardTrackActive(type, track, previous)` (`FUN_1404318f0`; `previous` nil for an empty slot). An entry with `is_active = 0` leaves the slot as it was. `[code]`
   - `FUN_1404d1570` (0x07D3) clears the entries and the five slots `+0xb8..+0xd8`. `[code]`
   - `FUN_1404d18e0` (0x07D5) ignores a track with no entry; otherwise `FUN_1404d13a0` stores mask, points and completion count and fires `RewardTrackUpdated(track)` (plus a points-gained notice through `FUN_1404283d0` when the points rose and the type is not 2, Loyalty); with `is_active`, when the slot is empty or holds another track, the track takes it and `RewardTrackActive(type, track, previous)` fires. `[code]`
   - `RewardTrackLib.GetActiveRewardTracks` (`FUN_1406f2e90`, `FUN_1404d1c80`) returns nil when all five slots are empty, else `{ [1..n] = Game.RewardTrack }` in type order; `GetActiveRewardTrackByType(n)` (`FUN_1406f2fd0`) returns the slot's track for `n < 5`, else nil. `Game.RewardTrack:IsActive` (`FUN_1406ba190`) is false for a type above 4. `[code]`
3. **Zone Completion Manager (`DAT_140c659b0`, `FUN_1404cf010`):**
   - Tracks completed challenges per `WorldZone.tbl` under Zone Completion category `2` (`Challenges`).
4. **Lua Bindings:**
   - Userdata `Challenges` (`Game.Challenges`, registered in `FUN_140684f50`, methods `FUN_1406850e0..140686e20`).
   - Global library `ChallengesLib` (`0x140b73890`, registered in `FUN_1407109c0..140711470`, plus `ChallengeType` `0x140c35ac0`, `ChallengeTier` `0x140c37900`, `ChallengeTimerFlags` `0x140c37ad0`).
   - Userdata `RewardTrack` (`Game.RewardTrack`, `0x140c5e160`) and global library `RewardTrackLib` (`0x140b725f0`, `FUN_14075f5b0`).

---

## 2. Client Tables & `GameFormula.tbl` Constants `[code][table]`

### 2.1 `Challenge.tbl` (`643` rows) & `ChallengeTier.tbl` (`1,684` rows) `[code][table]`

`FUN_14048cb50` loads every `Challenge.tbl` row whose `challengeTierId00` (`+0x28`) resolves in `ChallengeTier.tbl` (all `643` rows in Build 16042 pass validation; `0` rejected):

| `.tbl` Offset | Column | Type | Client Usage (`FUN_14048cb50`, `CChallengeDef`) |
|---|---|---|---|
| `+0x00` | `ID` | `u32` | `Challenges:GetId()`; wire 14-bit `challenge_id`. |
| `+0x04` | `challengeTypeEnum` | `u32` | Raw type `0, 1, 2, 4, 5, 7` (see §3.1 for **`5 -> 4` coercion**!). |
| `+0x08` | `target` | `u32` | `TargetGroup.tbl` ID (`types 0, 7`), `Spell4.tbl` ID (`type 1`), or `0`. |
| `+0x0c` | `challengeFlags` | `u32` | Behavior/UI bitfield (see §4.1). |
| `+0x10` | `worldZoneId` | `u32` | `WorldZone.tbl` FK (`GetZoneInfo()`, `GetRewardTrack()`, Zone Completion category `2`). |
| `+0x14` | `prerequisiteIdRestriction` | `u32` | `Prerequisite.tbl` FK (server/unlock gate). |
| `+0x18` | `triggerVolumeIdRestriction` | `u32` | Server area volume ID (`in_start_area` / `left_area_flag`). |
| `+0x1c` | `vector3TriggerVolumeOffset0..2` | `f32[3]` | Trigger volume offset. |
| `+0x24` (`def+0x18`) | `completionCount` | `s32` | Max rewarded completions: `-1` (`0xffffffff`) on `638` rows (unlimited repeatable), `3` on `2` rows, `6` on `2` rows, `10` on `1` row (`IsFullyComplete()` `FUN_140685be0`). |
| `+0x28..+0x30` | `challengeTierId00..02` | `u32[3]` | `ChallengeTier.tbl` FKs (`1` tier: `211` rows; `2` tiers: `40` rows; `3` tiers: `392` rows). |
| `+0x34` | `virtualItemIdDisplay` | `u32` | Static `VirtualItem.tbl` ID (`FUN_14048d3d0`; if `0` and `challengeTypeEnum == 5`, synthesized dynamically from `entry.target_or_item_id`). |
| `+0x38` | `startLocation` | `u32` | `WorldLocation2.tbl` FK (`GetStartLocation()`, `ShowHintArrow()`). |
| `+0x3c..+0x40` | `mapZoneHexGroupId00..01` | `u32[2]` | `MapZoneHexGroup.tbl` FKs (`GetMapRegions()`). |
| `+0x44` | `localizedTextIdName` | `u32` | `GetName()`. |
| `+0x48` | `localizedTextIdDescription` | `u32` | `GetDescription()`. |
| `+0x4c` | `localizedTextIdProgress` | `u32` | Counter label (`GetProgressText()`). |
| `+0x50` | `localizedTextIdAreaRestriction` | `u32` | Subzone requirement label (`GetAreaRestrictionText()`). |
| `+0x54` | `rewardTrackId` | `u32` | Explicit `RewardTrack.tbl` FK (`GetRewardTrack()`, e.g. `RT 15..28, 31..34, 36`). |

**Correction (`FUN_14048cb50`, checked against the Build 16042 `Challenge.tbl` header) `[code][table]`:** the column list above does not match the table, whose columns in order are `ID`, `challengeTypeEnum`, `target`, `challengeFlags`, `worldZoneIdRestriction`, `triggerVolume2IdRestriction`, `worldZoneId`, `worldLocation2IdIndicator`, `worldLocation2IdStartLocation`, `completionCount`, `challengeTierId00..02`, `localizedTextIdName`, `localizedTextIdProgress`, `localizedTextIdAreaRestriction`, `localizedTextIdLocation`, `virtualItemIdDisplay`, `targetGroupIdRewardPane`, `questDirectionIdActive`, `questDirectionIdInactive`, `rewardTrackId`. `FUN_14048cb50` copies them into a `0x60`-byte `CChallengeDef` (the methods' `def`):

| `def` offset | Column |
|---|---|
| `+0x00` / `+0x04` / `+0x08` / `+0x0c` | `ID` / `challengeTypeEnum` / `target` / `challengeFlags` |
| `+0x14` | `rewardTrackId` |
| `+0x18` | `completionCount` (`GetCompletionTotal`, `FUN_140685740`) |
| `+0x1c` / `+0x20` | `worldZoneIdRestriction` / `triggerVolume2IdRestriction` |
| `+0x24` | `worldLocation2IdStartLocation` |
| `+0x28` | number of tiers: `challengeTierId00..02` looked up in order, stopping at the first that `ChallengeTier.tbl` lacks; a row whose `challengeTierId00` is missing is not loaded |
| `+0x2c..+0x34` | each found tier's `count` (`0xffffffff` past the last) |
| `+0x38` / `+0x3c` | `worldZoneId` / `worldLocation2IdIndicator` |
| `+0x40` | `virtualItemIdDisplay` |
| `+0x44` / `+0x48` / `+0x4c` / `+0x50` | `localizedTextIdName` (`GetName`, `FUN_140685cf0`) / `localizedTextIdProgress` / `localizedTextIdAreaRestriction` / `localizedTextIdLocation` |
| `+0x54` / `+0x58` / `+0x5c` | `targetGroupIdRewardPane` / `questDirectionIdActive` / `questDirectionIdInactive` |

The `Game.Challenges` getters (`FUN_1406850e0..`) return their "no value" result when there is no player (`DAT_140c65898 + 0x78`). `GetTimer` (`FUN_1406862d0`) is nil without a live entry, else `FUN_14048dd20`'s seconds left of the run (`+0x3c`) when `is_activated`, of the cooldown (`+0x44`) when `is_in_cooldown`, else 0, computed as `(float)(uint)(deadline - DAT_140c636a8) * 0.001f`; `GetDuration` (`FUN_1406863e0`) is `(float)duration_ms * 0.001f`; `IsInCooldown` (`FUN_140685ad0`) is true when `def.challengeFlags & 0x10` and `remaining_charges == 0`, else `is_in_cooldown`; `IsTimeTiered` (`FUN_140685950`) is `challengeFlags & 0x8`; `GetCurrentTier` / `GetCompletionCount` read the entry's `+0x20` / `+0x28` (0 without one). `GetDisplayTier` (`FUN_140685540`) reads the display-state map at `mgr + 0xd0`, not the entry. `GetZoneInfo` (`FUN_140685f70`) is `{ idZone = def+0x38, strZoneName }` and `GetZoneRestrictionInfo` (`FUN_1406860c0`) `{ idSubZone = def+0x1c, strLocationName = text(def+0x50), strSubZoneName }`, the zone names from `WorldZone.tbl` (`FUN_14024db80`, text id at row `+0x04`) and every missing text `""`; both are nil with no player. `GetDescription` (`FUN_140685db0`) passes `localizedTextIdProgress` (`def+0x48`) through the text formatter `FUN_1400b6f30` with no arguments; the texts sampled carry no tokens. `[code][table]`
- `Game.Challenges:GetDistance` (`FUN_1406876b0`) is `FLT_MAX` unless the entry's `in_start_area` is set (`FUN_14048d5a0`); then the straight distance (no radius subtracted) from the player (`unit + 0x11e0`) to the `WorldLocation2` row `FUN_14048d940(mgr, id)` picks, when that row is in the world (`FUN_1403f8270(world, id, 0)`), else `FLT_MAX`. `FUN_14048d940`: a running challenge tries `questDirectionIdActive` (`def+0x58`), a stopped one with `worldZoneIdRestriction` `questDirectionIdInactive` (`def+0x5c`) through `FUN_140487750(id, 1)` (an id the manager lacks gives its empty id-0 object, so only the fallback runs) and `FUN_140487e40(object, 0, nullptr, 0, 0, 0, nullptr)`: no progress, no candidates, as active, fallback allowed ([quests.md](quests.md) §11), a nonzero answer being the location; failing that, a challenge with a restriction zone or trigger volume (`def+0x20`) that is not running points at `worldLocation2IdStartLocation` (`def+0x24`) when set; everything else at `worldLocation2IdIndicator` (`def+0x3c`). In Build 16042, 19 rows have an active and 11 an inactive quest direction. `[code][table]`

**`ChallengeTier.tbl` (`rsz = 0x08`):**
- `+0x00`: `ID` (`u32`)
- `+0x04`: `count` (`u32`) — static tier goal count (or milliseconds when `challengeFlags & 0x0008` `IsTimeTiered()`, divided by `1000` in `GetAllTierCounts()` `FUN_1406864e0`). Overwritten at runtime by `ChallengeEntry.tier_goal_counts[0..numTiers-1]` (`+0x54..+0x5f`) on initial `0x00C7` receipt!

### 2.2 `RewardTrack.tbl` (`31` rows; `21` with `type == 3`) & `RewardTrackRewards.tbl` (`490` rows) `[code][table]`

- **`RewardTrack.tbl`:**
  - `ID`, `rewardTrackTypeEnum` (`3` = `RewardTrackType_Challenge`, `21` rows: `RT 15..34, 36`), `flags`, `prerequisiteId`, `rewardTrackIdParent` (parent track for repeatable child tracks; checked against `parent.completion_count > 0` in `FUN_1404d1d50`), `localizedTextIdName`, `localizedTextIdSummary`, `strAssetButtonPath`, and `rewardPointCost00..09` (`u32[10]` milestone point thresholds; non-zero slots define milestone count `3` or `4`).
- **`RewardTrackRewards.tbl`:**
  - `ID`, `rewardTrackId`, `rewardPointFlags` (bitmask `1 << milestone_index`: `0x1` = milestone 1, `0x2` = milestone 2, `0x4` = milestone 3, `0x8` = milestone 4), `prerequisiteId`, `flags` (`0x1` = Casque / major milestone icon, `0x2` = soulbound preview `local_4e0 = (flags >> 1) & 1` in `FUN_1406ba350`, `0x4` = auto-claim / non-choice), `moneyAmount`, and up to 3 reward choice tuples `(rewardChoiceTypeEnum00..02, rewardChoiceId00..02, rewardChoiceCount00..02)` where `type == 0` is `Item2.tbl` and `type == 1` is `AccountItem.tbl`.

### 2.3 Challenge `GameFormula.tbl` Constants `[code][table]`

| `GameFormula` ID | Build 16042 Values | Code Fallback | Client Reader & Meaning |
|---|---|---|---|
| `331` (`0x14b`) | `dataint0 = 7000` | `5000` ms | `FUN_14048e2b0` case `0`: `ChallengeUnlocked` banner/floater duration (`7,000` ms). |
| `333` (`0x14d`) | `dataint0 = 10000` | `5000` ms | `FUN_14048e2b0` case `7`: `ChallengeAreaRestriction` message duration (`10.0` s). |
| `334` (`0x14e`) | `dataint0 = 5000` | `5000` ms | `FUN_14048e2b0` cases `4, 5, 6, 17`: `ChallengeFail*` banner duration (`5,000` ms). |
| `335` (`0x14f`) | `dataint0 = 8000` | `10000` ms | `FUN_14048e2b0` case `8`: `ChallengeCompleted` banner duration (`8,000` ms). |
| `338` (`0x152`) | `dataint0 = 5000` | `5000` ms | `FUN_14048e2b0` case `11`: `ChallengeCooldownActive` warning duration (`5,000` ms). |
| `435` (`0x1b3`) | `dataint0 = 30000` | `30000` ms | `FUN_14048e2b0` case `7`: World area-restriction visual indicator duration (`30,000` ms). |
| `1015` (`0x3f7`) | `dataint0 = 1000` | `1000` ms | `CChallengeManager` tick/throttle interval (`1,000` ms). |
| `1046` (`0x416`) | `dataint0 = 30000` | `30000` ms | `FUN_14048f960` (`0x00A9`): Shared challenge accept prompt timeout (`30,000` ms -> `30` s). |
| `1268` (`0x4f4`) | `i0=100, i1=100, i2=100`, `f0=0.25` | `0` | `FUN_14079d2f0` / `FUN_140711110` (`ChallengesLib.GetRewardTrackPoints`): Incremental reward-track points per tier (`+100` Bronze = `100`, `+100` Silver = `200`, `+100` Gold = `300`); `datafloat0 = 0.25` `[candidate]` server repeat-completion multiplier. |

---

## 3. Enumerations & Type Coercion `[code][table]`

### 3.1 `ChallengesLib.ChallengeType_*` (`0x140c35ac0`) & Type `5 -> 4` Coercion `[code][table]`

| `.tbl` `challengeTypeEnum` | Rows | `Challenges:GetType()` Return (`FUN_140685170`) | Lua Constant & Client Semantics |
|---|---|---|---|
| `0` | `286` | `0` | `ChallengeType_Combat` (`target` = `TargetGroup.tbl`; uses percentage progress normalization unless `flags & 0x140`). |
| `1` | `47` | `1` | `ChallengeType_Ability` (`target` = `Spell4.tbl` or `0`). |
| `2` | `214` | `2` | `ChallengeType_General` (scripted / platforming / environmental). |
| `3` | `0` | `3` | `ChallengeType_UNUSED01` (unused). |
| `4` | `5` | `4` | `ChallengeType_Item` (static item challenge). |
| **`5`** | **`75`** | **`4` (`ChallengeType_Item`!)** | **Dynamic Item / VirtualItem Challenge:** `FUN_140685170` explicitly maps `challengeTypeEnum == 5` to `4` (`if (type == 5) type = 4`), while on the wire (`ChallengeEntry.challenge_type` `0..5`) it occupies its own active slot `mgr + 0x68 + 5*8` and synthesizes a temporary `VirtualItem` from `entry.target_or_item_id` (`+0x08`) and `entry.current_count` (`+0x14`) when `virtualItemIdDisplay == 0` (`FUN_14048d3d0`)! |
| `7` | `16` | `7` | `ChallengeType_ChecklistActivate` (`target` = `TargetGroup.tbl`; `entry.progress_or_checklist_bits` `+0x1c` is a 32-bit target checklist bitmask tested by `FUN_14048d610` `(bits >> idx) & 1`). |

### 3.2 `ChallengeTier` (`0..2` vs `1..3`) & `ChallengeTimerFlags` `[code][lua]`

- **`ChallengesLib.ChallengeTier_*` (`0x140c37900`):**
  - `0` = `ChallengeTier_Bronze`, `1` = `ChallengeTier_Silver`, `2` = `ChallengeTier_Gold`.
  - **1-Based vs 0-Based Indexing Contract `[code]`:**
    - `Challenges:GetCurrentTier()` (`entry + 0x20`) returns **`0` when no tier is earned yet**, and **`1` (Bronze), `2` (Silver), `3` (Gold)** during/after a run! Likewise `0x00C6` cases `8` (`ChallengeCompleted`) and `9` (`ChallengeTierAchieved`) receive 0-based `value` (`0..2`) on the wire and pass **`value + 1` (`1..3`)** to Lua!
    - `Challenges:GetDisplayTier()` (`FUN_140685540` / `57d0`, reading `entry + 0x24`) returns `-1` (`nil`) when uncompleted, or **`0..2` (`ChallengeTier_Bronze..Gold`)** (`entry.display_tier`, highest medal achieved).
- **`ChallengesLib.ChallengeTimerFlags_*` (`0x140c37ad0`, `ChallengesLib.GetTimeRemaining(id, flags)` `FUN_14048dd20`):**
  - `1` (`0x1`) = `ChallengeTimerFlags_StartLocation`
  - `2` (`0x2`) = `ChallengeTimerFlags_Active` -> returns `(entry.active_deadline_ms - now_ms) * 0.001` if `entry.is_activated != 0`
  - `4` (`0x4`) = `ChallengeTimerFlags_Cooldown` -> returns `(entry.cooldown_deadline_ms - now_ms) * 0.001` if `entry.is_in_cooldown != 0`
  - `8` (`0x8`) = `ChallengeTimerFlags_LeftArea` -> returns `(entry.left_area_deadline_ms - now_ms) * 0.001` if `entry.left_area_flag != 0`
  - `15` (`0xf`) = `ChallengeTimerFlags_All` (evaluates `Active`, then `Cooldown`, then `LeftArea` in priority order).

---

## 4. `challengeFlags`, Progress Math, & `ChallengeEntry` Runtime State `[code][table]`

### 4.1 `Challenge.challengeFlags` Bitmask (`Challenge.tbl` `+0x0c`) `[code][table]`

| Bit (Hex) | Rows | Client / Server Semantics |
|---|---|---|
| `0x0001` (bit 0) | `7` | `[table]` Server trigger/rule flag (`[unproven]` exact server check). |
| `0x0002` (bit 1) | `7` | `[table]` Server ability/combat rule flag (`[unproven]`). |
| `0x0004` (bit 2) | `227` | `[candidate]` Auto-activate / passive trigger without manual Start click (`44/47` Ability, `146/214` General). |
| `0x0008` (bit 3) | `80` | **`[code]` `Challenges:IsTimeTiered()`** (`FUN_140685950`): tier goals in `ChallengeTier.tbl` are milliseconds (`GetAllTierCounts()` divides by `1000`); `GetCurrentCount()` reads `entry + 0x1c` (`progress_or_checklist_bits`). |
| `0x0010` (bit 4) | `76` | **`[code]` Charge-Gated Cooldown** (`FUN_140685ad0` `IsInCooldown()`): returns `true` whenever `entry.is_in_cooldown != 0` **OR** `((challengeFlags & 0x10) != 0 && entry.remaining_charges == 0)`! |
| `0x0020` (bit 5) | `131` | `[table]` Common `Combat` (`114` rows) server credit/group flag (`[unproven]`). |
| `0x0040` (bit 6) | `21` | **`[code]` Suppress Combat Percent Display (A)** (`FUN_14048f880`, see §4.2). |
| `0x0080` (bit 7) | `27` | `[table]` Server rule flag (`[unproven]`). |
| `0x0100` (bit 8) | `10` | **`[code]` Suppress Combat Percent Display (B)** (`FUN_14048f880`, see §4.2). |
| `0x0200` (bit 9) | `8` | `[table]` Checklist/order flag (`7` `ChecklistActivate` rows, `[unproven]`). |
| `0x0400` (bit 10) | `5` | `[table]` Rare test/special flag (`[unproven]`). |

### 4.2 Combat Percentage vs Discrete Progress Math (`FUN_14048f880`, `FUN_14048f9f0`) `[code]`

`Challenges:ShouldDisplayPercentProgress()` (`FUN_140685a10` -> `FUN_14048f880`) returns `true` iff **all three** hold:
1. `challengeTypeEnum == 0` (`ChallengeType_Combat`),
2. `(challengeFlags & 0x0140) == 0` (neither `0x0040` nor `0x0100` is set), and
3. `entry.total_count > 1` (`+0x18`).

When `ShouldDisplayPercentProgress()` is `true` and `!IsTimeTiered()`:
- **`Challenges:GetTotalCount()` (`FUN_1406853c0`)** returns `100` (and `GetAllTierCounts()` normalizes tier goals to `100%` milestones).
- **`Challenges:GetCurrentCount()` (`FUN_140685210` -> `FUN_14048f9f0`)** reads `entry.progress_or_checklist_bits` (`+0x1c`) as **hundredths of points** (`float pts = *(u32*)(entry + 0x1c) * 0.01f`), interpolates across `tier_goal_counts[0..numTiers-1]`, and returns `0..100`!
  - **Server consequence:** For standard `Combat` (`type == 0`) challenges without `0x0040`/`0x0100` where `total_count > 1`, the server **must** populate `entry + 0x1c` (`progress_or_checklist_bits`) scaled by `100` (`count * 100`, e.g. `1500` for `15.00` progress points toward `tier_goal_counts`), not just `entry + 0x14` (`current_count`)!

### 4.3 Complete `ChallengeEntry` (`0x00C7`, `598` bits -> `0x60`B) Layout `[code]`

| Mem Offset | Wire Bits | Field Name | Client Readers (`WildStar64.exe`) |
|---|---|---|---|
| `+0x00` | `14` | `challenge_id` | `Challenge.tbl` row ID (`GetId`). |
| `+0x04` | `4` | `challenge_type` | Active-slot index `0..5` (`mgr + 0x68 + 8 * type`). |
| `+0x08` | `32` | `target_or_item_id` | Dynamic `Item2.tbl` ID when `challengeTypeEnum == 5` and `virtualItemIdDisplay == 0` (`FUN_14048d3d0`). |
| `+0x0c` | `32` | `reserved_0c` | Copied into runtime entry (`FUN_14048ded0`), unread on client. |
| `+0x10` | `32` | `reserved_10` | Copied into runtime entry (`FUN_14048ded0`), unread on client. |
| `+0x14` | `32` | `current_count` | Discrete progress count (`GetCurrentCount` for non-percent/non-time-tiered; synthesized `VirtualItem` stack count in `FUN_14048d3d0`). |
| `+0x18` | `32` | `total_count` | Current tier target count (`GetTotalCount`; `> 1` check in `FUN_14048f880`). |
| `+0x1c` | `32` | `progress_or_checklist_bits` | Multi-role word: (a) time-tiered current value when `flags & 0x8` (`FUN_140685210`); (b) Combat percent hundredths (`val * 0.01f`) in `FUN_14048f9f0`; (c) 32-bit target checklist mask for `type == 7` (`FUN_14048d610`). |
| `+0x20` | `32` | `current_tier` | Current run tier: `0` = none, `1` = Bronze, `2` = Silver, `3` = Gold (`GetCurrentTier`). |
| `+0x24` | `32` | `display_tier` | Best achieved `ChallengeTier` (`0..2` = Bronze..Gold, or `-1`/`0xffffffff` if never completed; `GetDisplayTier` `FUN_140685540`). |
| `+0x28` | `32` | `completion_count` | Total completions (`GetCompletionCount`, `IsFullyComplete`; increments `ZoneCompletion` category `2` via `FUN_1404cf010` on initial receipt if `> 0` or on active->inactive transition when `== 1`). |
| `+0x2c` | `1` | `in_start_area` | **`1` when player is inside the challenge start/eligible area** (`FUN_14048d5a0`, `AtChallengeStartLocation` `FUN_140710f40`, gates map regions/markers & item collection). |
| `+0x30` | `1` | `is_activated` | `1` while challenge is running (`IsActivated`, timer flag `0x2`). |
| `+0x34` | `1` | `is_in_cooldown` | `1` while challenge is on cooldown (`IsInCooldown`, timer flag `0x4`). |
| `+0x38` | `1` | `left_area_flag` | `1` while out-of-bounds warning countdown is running (timer flag `0x8` in `FUN_14048dd20`). |
| `+0x3c` | `32` | `active_time_remaining_ms` | Converted on receipt to `val + now_ms` (`GetTimeRemaining` flag `0x2`). |
| `+0x40` | `32` | `duration_ms` | Total challenge time limit in ms (`GetDuration()` returns `val * 0.001` s). |
| `+0x44` | `32` | `cooldown_remaining_ms` | Converted on receipt to `val + now_ms` (`GetTimeRemaining` flag `0x4`). |
| `+0x48` | `32` | `remaining_charges` | Remaining activations before cooldown when `challengeFlags & 0x10` (`FUN_140685ad0`). *(Note: server must send `> 0` for unlocked non-cooldown challenges that have `flags & 0x10`, else `IsInCooldown()` returns `true`!)* |
| `+0x4c` | `32` | `left_area_remaining_ms` | Converted on receipt to `val + now_ms` (`GetTimeRemaining` flag `0x8` `LeftArea`!). |
| `+0x50` | `32` | `reserved_50` | Copied into runtime entry, unread on client. |
| `+0x54..+0x5f` | `96` (`u8[12]`) | `tier_goal_counts[3]` | Three `u32` tier targets copied into `CChallengeDef + 0x2c..+0x34` on first `0x00C7` receipt and read by `FUN_14048f9f0` / `GetAllTierCounts`. |

---

## 5. Challenge Protocol Lifecycle (`0x00C5`, `0x00C6`, `0x00A9`, `0x00AA`, `0x012B`) `[code]`

### 5.1 Client-to-Server Actions ([0x00C5 ChallengeActionRequest](../protocol/0x00C5-ChallengeActionRequest.md)) `[code]`

| `action` | Lua Caller | Behavior |
|---|---|---|
| `1` | `ChallengesLib.ActivateChallenge(nId)` (`FUN_140710c10` -> `FUN_14048d9b0`) | Requests activation of unlocked `nId` (blocked locally if player is dead/incapacitated). |
| `2` | `ChallengesLib.AbandonChallenge(nId)` (`FUN_140710d60` -> `FUN_14048daf0`) | Abandons active `nId` (`ShowAbandonChallenge` `FUN_140710ce0` fires `ChallengeAbandonConfirm` first). |
| `14` (`0x0e`) | `ChallengesLib.AcceptSharedChallenge(nId)` (`FUN_140711ea0` -> `FUN_14048dbc0`) | Accepts a party-shared challenge ([0x00A9](../protocol/0x00A9-ChallengeSharedPrompt.md)). |
| `15` (`0x0f`) | `ChallengesLib.RejectSharedChallenge(nId)` (`FUN_140711f10` -> `FUN_14048dbc0`) | Declines a party-shared challenge ([0x00A9](../protocol/0x00A9-ChallengeSharedPrompt.md)). |

### 5.2 Server-to-Client Events (`0x00C6 ChallengeEventNotify`, `FUN_14048e2b0`) `[code]`

Every handled `0x00C6` case (except `13` without a definition; `16` does too, `0x14048f799`) finishes by firing `ChallengeUpdated(challengeId)`:

| `event_type` | `value` (`u32`) | Client Side Effects & Apollo Events (`FUN_14048e2b0`) |
|---|---|---|
| `0` | `0` | **Unlock:** formats `'New Challenge: $n'` (`0x238dd`), fires `ChallengeUnlocked(clg)` (`GF 331` = `7,000` ms) and tutorial/sound `0x44`. |
| `1` | `0` | **Activate:** clears UI fail state (`FUN_14048dde0(..., 0)`), fires `ChallengeActivate(clg)`. |
| `3` | `0` | **Abandon:** fires `ChallengeAbandon(id, "")`, clears local active slot (`FUN_14048d7a0`). |
| `4` | `0` | **Time Expired:** if `entry.current_tier > 0` (at least Bronze earned before timer hit `0`), plays `ChallengeCompletedSound` and formats `'Time Expired: $^$1n Achieved'` (`0x2fd92`); otherwise plays `ChallengeFailSound` and formats `'Time Expired!'` (`0x238de`); fires `ChallengeFailTime` (`GF 334` = `5,000` ms). |
| `5` | `0` | **Left Area Fail:** if `entry.current_tier > 0`, formats `'$n Complete!'` (`0x238e0`) + `ChallengeCompletedSound`; else `'You have left the challenge area.'` (`0x24cba`) + `ChallengeFailSound`; fires `ChallengeFailArea` (`GF 334` = `5,000` ms). |
| `6` | `localizedTextId` (`0` = default) | **Generic Fail:** optional custom `LocalizedText.tbl` failure string in `value`, plays `ChallengeFailSound`, fires `ChallengeFailGeneric` (`GF 334` = `5,000` ms). |
| `7` | `0` | **Area Restriction:** shows world restriction indicator (`GF 435` = `30,000` ms) and fires `ChallengeAreaRestriction(id, strHeader, strDesc, 10.0)` (`GF 333` = `10,000` ms). |
| `8` | `0..2` (`ChallengeTier`) | **Completed:** sets `uiTier = value + 1` (`1..3`), plays `ChallengeCompletedSound` & tutorial `0x46`, fires `ChallengeCompleted(id, strHeader, strDesc, fDuration=8.0, nTier)` (`GF 335` = `8,000` ms). |
| `9` | `0..2` (`ChallengeTier`) | **Tier Achieved (mid-run):** fires `ChallengeTierAchieved(id, value + 1)` (`1` Bronze, `2` Silver, `3` Gold). |
| `10` | `active_challenge_id` | **Type Already Active:** fires `ChallengeTypeAlreadyActive(requestedId, activeId)`. |
| `11` | `0` | **Cooldown Active:** formats `'Challenge Cooldown Active'` (`0x24361`), fires `ChallengeCooldownActive` (`GF 338` = `5,000` ms). |
| `12` | `0` | **Left Area Warning:** formats `'Return to Challenge Area!'` (`0x2437b`), fires `ChallengeLeftArea` using `left_area_flag` / `left_area_remaining_ms`. |
| `13` (`0x0d`) | `0` | **Clear All Challenges:** calls `FUN_14048d060` (allowed even when `challenge_id == 0`). |
| `16` (`0x10`) | `0` | **Remove Single Challenge:** calls `FUN_14048d120(mgr, challenge_id)`. |
| `17` (`0x11`) | `0` | **Ended — Joined Raid Group:** formats `'This challenge has ended because you joined a raid group.'` (`0xa2dde` / `0xa2de1`), fires `ChallengeFailTime` (`GF 334` = `5,000` ms). |

### 5.3 Challenge Sharing (`0x00A9`, `0x00AA`, `0x00C5`, `0x012B`) `[code]`

- **[0x00A9 ChallengeSharedPrompt](../protocol/0x00A9-ChallengeSharedPrompt.md) (S2C, `FUN_14048f960`):** `14`-bit `challenge_id` + `u32 sharer_unit_id`; fires `ChallengeShared(challengeId, sharerUnitId, 30)` (`GF 1046` = `30,000` ms -> `30` s), answered by C2S [0x00C5](../protocol/0x00C5-ChallengeActionRequest.md) `action = 14` (`AcceptSharedChallenge`) or `15` (`RejectSharedChallenge`).
- **[0x00AA ChallengeShareTimedOut](../protocol/0x00AA-ChallengeShareTimedOut.md) (S2C, `0x1403ef279`):** `14`-bit `challenge_id`; fires `ChallengeShareTimedOut(challengeId)` when the 30-second offer expires.
- **[0x012B SetPlayerPreferenceOption](../protocol/0x012B-SetPlayerPreferenceOption.md) (C2S, `FUN_1403f7480`/`530`/`580`):** syncs player option bits at `[world + 0x7ba0]` (`0x2`, `0x4`, `0x8` auto-accept/share preferences).

---

## 6. Scoring, Challenge Reward Tracks (`0x07CD..0x07D5`), & Entitlement Math `[code][table][lua]`

### 6.1 Challenge Points & Signature / Loyalty Multiplier (`GF 1268`, `FUN_14079d2f0`, `FUN_140711220`) `[code][table]`

`ChallengesLib.GetRewardTrackPoints()` (`FUN_140711110`) returns `{ tBase, tFinal, nBonusMultiplier }`:
1. **`tBase` (`FUN_14079d2f0` reading `GameFormula 1268`):**
   - `dataint0 = 100` -> `tBase[0]` (Bronze) = **`100`**
   - `dataint01 = 100` -> `tBase[1]` (Silver) = `100 + 100` = **`200`**
   - `dataint02 = 100` -> `tBase[2]` (Gold) = `200 + 100` = **`300`**
   - *(Note: `GF 1268` also carries `datafloat0 = 0.25`, unread on client — `[candidate]` server multiplier for repeat completions or incremental tier-ups.)*
2. **Entitlement Bonus Multiplier (`FUN_140711220`, `RewardPropertyPremiumModifier.tbl` category `4`, sub `3`):**
   - Sums bonus multipliers `M = 1.0 + sum(bonuses)` from active Signature (`source == 6`) and Cosmic/Loyalty (`source == 5`, `id == 44`) entitlements.
   - **Per-step integer truncation `[code]`:** Each tier delta is multiplied by `M` and truncated to `int` **before** cumulative summation:
     $$\text{Final}_{\text{Bronze}} = \lfloor 100 \cdot M \rfloor, \quad \text{Final}_{\text{Silver}} = \lfloor 100 \cdot M \rfloor + \lfloor 100 \cdot M \rfloor, \quad \text{Final}_{\text{Gold}} = 3 \cdot \lfloor 100 \cdot M \rfloor$$

### 6.2 Challenge Reward Track Protocol & Dynamic `reward_ids[]` Selection `[code][table]`

- **Login & Unlock (`0x07D3 RewardTracksSnapshot`, `0x07CD RewardTrackEntryUpdate`):**
  - Sends `RewardTrackEntry`: `reward_track_id` (`14`b), `progress_points` (`u32`), `claimed_reward_mask` (`u32` bitmask `1 << milestone_idx`), `reward_count` (`u32`), `aux_state` (`u32` = **`completion_count`**, stored at `track + 0x28` and tested `> 0` by `FUN_1404d1d50` to unlock child repeatable tracks!), `reward_ids[reward_count]` (`u32[]` `RewardTrackRewards.tbl` row IDs), and `is_active` (`bool`).
  - **CRITICAL Server Requirement for `reward_ids[]` (`RT 17..28`) `[code][table]`:**
    - While `RT 15` (Capital), `RT 16` (Intro), and `RT 33` (Housing) have exactly 1 `RewardTrackRewards.tbl` row per milestone (`4`, `3`, and `4` rows respectively), every full leveling zone track (`RT 17` Algoroc through `RT 28` Pocket Cap) has **12 `RewardTrackRewards.tbl` rows** across its 4 milestones (`[300, 600, 900, 1200]` pts):
      - Milestone 1 (`rewardPointFlags = 0x1`, `300` pts): **4 candidate rows** (each offering Crafter's Bag, Runecrafting Bag, or one of 4 minor gear bags: Shield / Weapon Attachment / Support System / Implant).
      - Milestone 2 (`rewardPointFlags = 0x2`, `600` pts): **4 candidate rows** (Boots / Gloves / Shoulders / Helm).
      - Milestone 3 (`rewardPointFlags = 0x4`, `900` pts): **3 candidate rows** (Pants / Chestpiece / Weapon).
      - Milestone 4 (`rewardPointFlags = 0x8`, `1200` pts, `flags = 0x3` Casque): **1 row** (Crafter's Hoard / Lesser Rune Cache / Challenger's Gear Crate).
    - `RewardTrack:GetAllRewards()` (`FUN_1406ba350`) builds the milestone UI **strictly from the `reward_ids[]` array sent in `0x07D3` / `0x07CD`**! Therefore, when initializing a zone track `RT 17..28` (and whenever rolling over a completed track), the server **must pick 1 row ID per milestone** (`reward_count = 4`: one `0x1` row, one `0x2` row, one `0x4` row, and the `0x8` casque row) and send those 4 concrete `RewardTrackRewards.tbl` IDs in `reward_ids[4]`.
- **Selecting Active Track (`0x07CF ChooseActiveRewardTrack` C2S):**
  - Sent by `RewardTrack:Activate()` (`FUN_1406b9b80`, `14`-bit `reward_track_id`); server confirms via `0x07D5` with `is_active = 1`.
- **Progress Gain & Claiming Milestones (`0x07D5 RewardTrackProgressUpdate` S2C, `0x07CE ClaimRewardTrackPoint` C2S):**
  - Earning a medal adds points to the zone's `RewardTrack` (`Challenge.rewardTrackId`) via `0x07D5` (`FUN_1404d13a0` emits `ChannelUpdate_Progress` chat/floater notification and `RewardTrackUpdated`).
  - Player clicks Claim in `ChallengeDisplay.lua` / `ChallengeLog.lua`, calling `rt:ClaimRewardPoint(nMilestoneIdx, nChoiceIdx)` (`FUN_1406bb960` -> `FUN_1404d1490`), which sends [0x07CE ClaimRewardTrackPoint](../protocol/0x07CE-ClaimRewardTrackPoint.md) with the resolved `14`-bit `RewardTrackRewards.tbl` `reward_id` (from `reward_ids[]`) and 0-based `choice_index` (`0..2`, or `0xffffffff` when no choice).
  - Server grants the `Item2` / `AccountItem` + `moneyAmount`, sets the bit in `claimed_reward_mask` (or resets `progress_points = overflow`, `claimed_reward_mask = 0`, `aux_state = completion_count + 1` and re-rolls `reward_ids[]` via `0x07CD` when all milestones are claimed `[candidate]`).

---

## 7. How the Client Shows Challenges (`UI/*.lua`) `[code][lua]`

1. **`ChallengeTracker.lua` (inside `ObjectiveTracker`) & `ChallengeDisplay.lua` (HUD Toast / Active Panel):**
   - Displays in-area eligible challenges (`AtChallengeStartLocation()` / `in_start_area == 1`), active challenges (`IsActivated()`), running timers (`ChallengesLib.GetTimeRemaining(id, ChallengeTimerFlags_All)`), live Bronze/Silver/Gold tier bars (`GetCurrentCount()`, `GetTotalCount()`, `GetAllTierCounts()`), `VirtualItem` clickables for `type == 5` (`ChallengeType_Item`), and the parent zone's `RewardTrack` progress bar (`clg:GetRewardTrack()`).
2. **`ChallengeLog.lua` (Codex / Progression Window):**
   - Groups all unlocked challenges (`ChallengesLib.GetActiveChallengeList()`) by `GetZoneInfo()`, showing best medal (`GetDisplayTier()`), `GetCompletionCount()`, cooldown timers, Locate (`ShowHintArrow()`), Start (`ActivateChallenge()`), Abandon (`AbandonChallenge()`), and the zone's `RewardTrack` milestone picker (`rt:GetAllRewards()`).
3. **`ZoneCompletion.lua`, `ZoneMap.lua`, & `MiniMap.lua`:**
   - `ZoneCompletion.lua` compares completed challenges in each `MapZone` (`DAT_140c65a20` category `2`) against `ZoneCompletion.tbl` (`challengeCount`).
   - `ZoneMap.lua` and `MiniMap.lua` plot `clg:GetStartLocation()` pins and `clg:GetMapRegions()` hex highlights when undiscovered/eligible.

---

## 8. Phase-1 Zone, Challenge, ZoneCompletion, & RewardTrack Census `[table]`

| Tier | Zone (`WorldZone.tbl` ID) | Valid `Challenge.tbl` Rows | Type Breakdown (`0:Combat, 1:Abil, 2:Gen, 4/5:Item, 7:Check`) | `ZoneCompletion` Target (`Exile` / `Dom`) | `RewardTrack` ID & Milestones (`RewardTrackRewards` Rows) |
|---|---|---|---|---|---|
| Intro (L3–6) | Northern Wilds (`WZ 35`, +sub `2438`) | `3` (`+1` Adv) | `0:3` (`+2:1`) | `Exile: 3` | **`RT 16`** `[100, 200, 300]` (`3` rows: `320, 321, 324`) |
| Intro (L3–6) | Everstar Grove (`WZ 1414`, +sub `1420`) | `3` (`+1` sub) | `0:2, 2:1` (`+0:1`) | `Exile: 3` | **`RT 16`** `[100, 200, 300]` (`3` rows: `320, 321, 324`) |
| Intro (L3–6) | Crimson Isle (`WZ 622`, +sub `1219`) | `3` (`+1` sub) | `0:2, 2:1` (`+0:1`) | `Dom: 3` | **`RT 16`** `[100, 200, 300]` (`3` rows: `320, 321, 324`) |
| Intro (L3–6) | Levian Bay (`WZ 1304`, +sub `1307`) | `3` (`+1` sub) | `0:2, 5:1` (`+0:1`) | `Dom: 3` | **`RT 16`** `[100, 200, 300]` (`3` rows: `320, 321, 324`) |
| L6–14 | Algoroc (`WZ 13`, +sub `27`) | `30` (`+1` sub) | `0:11, 1:1, 2:13, 4:1, 5:4` | `Exile: 25` | **`RT 17`** `[300, 600, 900, 1200]` (`12` rows: `391..402`) |
| L6–14 | Celestion (`WZ 248`, +sub `1570`) | `28` (`+1` sub) | `0:13, 1:2, 2:9, 5:4` | `Exile: 28` | **`RT 18`** `[300, 600, 900, 1200]` (`12` rows: `403..414`) |
| L6–14 | Deradune (`WZ 483`) | `30` | `0:19, 1:1, 2:6, 5:3, 7:1` | `Dom: 26` | **`RT 19`** `[300, 600, 900, 1200]` (`12` rows: `415..426`) |
| L6–14 | Ellevar (`WZ 37`, +subs `388, 391`) | `31` (`+3` sub) | `0:11, 1:2, 2:15, 5:2, 7:1` | `Dom: 29` | **`RT 20`** `[300, 600, 900, 1200]` (`12` rows: `427..438`) |
| L14–22 | Galeras (`WZ 29`, +sub `2388`) | `44` (`+1` Adv) | `0:22, 1:3, 2:13, 5:6` | `Exile: 40` | **`RT 21`** `[300, 600, 900, 1200]` (`12` rows: `439..450`) |
| L14–22 | Auroria (`WZ 36`, +subs `697, 2592`) | `44` (`+2` sub/Adv) | `0:18, 1:3, 2:16, 5:5, 7:2` | `Dom: 34` | **`RT 22`** `[300, 600, 900, 1200]` (`12` rows: `451..462`) |
| Capitals | Thayd (`WZ 122`) / Illium (`WZ 2191`) | `7` / `8` | Thayd `1:2, 2:3, 5:2`; Illium `1:2, 2:5, 7:1` | `Exile: 6` / `Dom: 6` | **`RT 15`** `[300, 600, 900, 1200]` (`4` rows: `315..317, 319`) |
| Housing | Housing (`WZ 1630`) | `34` | `0:2, 1:4, 2:27, 5:1` | — | **`RT 33`** `[300, 600, 900, 1200]` (`4` rows: `385..387, 389`) |
| Instances / BGs | STL (`WZ 271`), Astrovoid (`WZ 2621`), Walatiki (`WZ 2176`), Bloodsworn (`WZ 2177`) | `2`, `1`, `13`, `13` | Combat & General instance challenges | — | *(Direct / no zone `RewardTrack`)* |

---

## 9. Server Implementation Checklist & `[unproven]` Boundaries

### 9.1 Must-Match Client Contracts `[code][table][lua]`

1. **Send `tier_goal_counts[3]` (`+0x54..+0x5f`) on the very first `0x00C7` packet for each challenge:** `FUN_14048ded0` only copies `tier_goal_counts[0..numTiers-1]` into `CChallengeDef` when `bVar2 == true` (first insertion into `mgr + 0x30`)! Initialize them from `ChallengeTier.tbl` (`count` for `challengeTierId00..02`).
2. **Respect 0-based vs 1-based tier conventions:**
   - `ChallengeEntry.current_tier` (`+0x20`): `0` = unearned, `1..3` = Bronze..Gold.
   - `ChallengeEntry.display_tier` (`+0x24`): `0xffffffff` (`-1`) = never completed, `0..2` = Bronze..Gold.
   - `0x00C6` `value` (`+0x08`) for `event_type` `8` (`ChallengeCompleted`) and `9` (`ChallengeTierAchieved`): **0-based `0..2`** (client adds `+ 1` when firing Lua events!).
3. **Populate `progress_or_checklist_bits` (`+0x1c`) accurately by type:**
   - Standard `Combat` (`type == 0`, `(flags & 0x140) == 0`, `total_count > 1`): send `progress * 100` (hundredths) so `FUN_14048f9f0` computes `0..100%`!
   - `ChecklistActivate` (`type == 7`): send the 32-bit target checklist bitmask.
   - `IsTimeTiered` (`flags & 0x8`): send the elapsed/current time-tier value.
4. **Initialize `remaining_charges >= 1` (`+0x48`) on challenges with `challengeFlags & 0x10`** unless the challenge is genuinely out of charges/on cooldown; otherwise `IsInCooldown()` returns `true` even when `is_in_cooldown == 0`!
5. **Maintain `in_start_area` (`+0x2c` = `0` or `1`) as the player enters/leaves the challenge trigger volume**, and when an active player leaves a bounded challenge area, set `left_area_flag = 1` (`+0x38`) + `left_area_remaining_ms` (`+0x4c`) in `0x00C7` and send `0x00C6` `event_type = 12` (`ChallengeLeftArea`), followed by `event_type = 5` (`ChallengeFailArea`) if the grace timer expires.
6. **End active non-raid challenges with `0x00C6` `event_type = 17` if the player converts to/joins a raid group.**
7. **Always populate 4 concrete `RewardTrackRewards.tbl` row IDs (`0x1`, `0x2`, `0x4`, `0x8`) in `RewardTrackEntry.reward_ids[]`** for zone Challenge Reward Tracks (`RT 17..28`) in `0x07D3` / `0x07CD`.

### 9.2 Server-Only (`[unproven]`) Rules

- **Per-challenge server trigger scripts & exact `duration_ms` / `cooldown_remaining_ms` / `left_area_remaining_ms` values:** `Challenge.tbl` does **not** store active duration or cooldown length on the client; those timers live in server challenge definitions and arrive on the wire in `ChallengeEntry` (`+0x3c..+0x4c`).
- **Combat (`type == 0`) per-kill credit weights** when `tier_goal_counts` represent weighted kill points (e.g. normal vs prime/elite mobs in the `TargetGroup`).
- **Repeat-completion reward-track point scaling:** whether completing an already-Gold challenge grants full `100/200/300` points or applies `GF 1268` `datafloat0 = 0.25` (`25%` `[candidate]`), and whether improving Bronze -> Gold in a later run grants only the tier difference (`+200`) or full points.
- **Exact server RNG/rotation rule choosing which 1 of the 4/4/3 `RewardTrackRewards` rows** is rolled per milestone on `RT 17..28` (and how track rollover resets `claimed_reward_mask` and increments `aux_state` `completion_count`).
