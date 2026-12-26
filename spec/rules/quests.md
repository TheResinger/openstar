---
title: Client Quest System, Objective Types, Tracker, Checklists, Timers, Escorts, Communicator, Share, and Abandon (Phase 1)
status: derived
date: 2026-11-19
client_functions:
  - FUN_140200220
  - FUN_140223380
  - FUN_1403b4a20
  - FUN_1403b9620
  - FUN_1403ba420
  - FUN_14043b1b0
  - FUN_14043b3f0
  - FUN_14043b4a0
  - FUN_14043b7b0
  - FUN_14043b880
  - FUN_14043bd20
  - FUN_14043be50
  - FUN_14043bf30
  - FUN_14043c1a0
  - FUN_14043c700
  - FUN_14043ca00
  - FUN_14043d1f0
  - FUN_14043d3d0
  - FUN_14043d650
  - FUN_14043d7e0
  - FUN_14043d870
  - FUN_140489aa0
  - FUN_14048a1f0
  - FUN_14048a2b0
  - FUN_1404dd4c0
  - FUN_140485e90
  - FUN_140486340
  - FUN_140486dc0
  - FUN_140486f10
  - FUN_140487270
  - FUN_140553890
  - FUN_140553da0
  - FUN_140553fd0
  - FUN_14054f290
  - FUN_14054f3a0
  - FUN_14054f710
  - FUN_140550c50
  - FUN_140550f70
  - FUN_1405510d0
  - FUN_140551170
  - FUN_1405512f0
  - FUN_1405515c0
  - FUN_140551630
  - FUN_140551730
  - FUN_1405517a0
  - FUN_140551840
  - FUN_1405519f0
  - FUN_140551d40
  - FUN_140552490
  - FUN_140552550
  - FUN_140552930
  - FUN_1405529c0
  - FUN_140552a70
  - FUN_140552c80
  - FUN_140552d80
  - FUN_140552e30
  - FUN_140552eb0
  - FUN_140552f50
  - FUN_140553110
  - FUN_140553230
  - FUN_1405532d0
  - FUN_140553410
  - FUN_140553630
  - FUN_1405536c0
  - FUN_140553750
  - FUN_140553790
  - FUN_140553890
  - FUN_140553bd0
  - FUN_140554580
  - FUN_140556b20
  - FUN_140557000
  - FUN_140575a90
  - FUN_1405a8e40
  - FUN_1405a92c0
  - FUN_1405e6da0
  - FUN_1405f9e30
  - FUN_1405faee0
  - FUN_1405fb040
  - FUN_1405fb350
  - FUN_1405fb670
  - FUN_1405fb830
  - FUN_1405fbc40
  - FUN_1405fbdc0
  - FUN_1405fc680
  - FUN_1405fc800
  - FUN_1405fc900
  - FUN_1405fca00
  - FUN_1405fcad0
  - FUN_1405fccb0
  - FUN_1405fcd70
  - FUN_1405fd320
  - FUN_140603610
  - FUN_1406110b0
  - FUN_1406111a0
  - FUN_140611310
  - FUN_1406113b0
  - FUN_140611490
  - FUN_1406115a0
  - FUN_140611680
  - FUN_1406118a0
  - FUN_140611e30
  - FUN_140655100
  - FUN_1406625d0
  - FUN_140663eb0
  - FUN_140664880
  - FUN_140664ea0
  - FUN_140665060
  - FUN_140665210
  - FUN_1406652e0
  - FUN_140667f00
  - FUN_140667f70
  - FUN_140668040
  - FUN_1406683d0
  - FUN_140668420
  - FUN_140668470
  - FUN_140668520
  - FUN_1406689f0
  - FUN_140668cc0
  - FUN_140669050
  - FUN_1406691b0
  - FUN_140669350
  - FUN_14066a040
  - FUN_140723ce0
  - FUN_140724050
  - FUN_140724100
  - FUN_1407241f0
  - FUN_140724340
  - FUN_14072d5b0
  - FUN_14072e210
  - FUN_14072e500
  - FUN_14074a270
  - FUN_14074a700
  - FUN_14074a960
  - FUN_1407575a0
  - FUN_140787bd0
  - FUN_140787d10
  - FUN_1407887c0
  - FUN_1407887c0
  - FUN_14079d700
  - FUN_14079f070
  - FUN_14079f6f0
  - FUN_14079f9c0
  - FUN_14079fc20
tables:
  - Quest2.tbl
  - QuestObjective.tbl
  - QuestObjectiveChecklistItem.tbl
  - QuestCategory.tbl
  - QuestDirection.tbl
  - QuestDirectionEntry.tbl
  - QuestDirectionRegion.tbl
  - QuestDirectionFaction.tbl
  - QuestGroup.tbl
  - DailyQuestGroup.tbl
  - Episode.tbl
  - EpisodeQuest.tbl
  - CommunicatorMessages.tbl
  - TargetGroup.tbl
  - Creature2.tbl
  - Item2.tbl
  - VirtualItem.tbl
  - TradeskillSchematic2.tbl
  - PathSoldierActivate.tbl
  - WorldZone.tbl
  - WorldLocations2.tbl
  - Prerequisite.tbl
  - GameFormula.tbl
  - LocalizedText.tbl
related_opcodes:
  - 0x012C
  - 0x0171
  - 0x0172
  - 0x0176
  - 0x0237
  - 0x0262
  - 0x0356
  - 0x0357
  - 0x0358
  - 0x035A
  - 0x035B
  - 0x035C
  - 0x035D
  - 0x035E
  - 0x035F
  - 0x0360
  - 0x0361
  - 0x0362
  - 0x0363
  - 0x0364
  - 0x0365
  - 0x045E
  - 0x045F
  - 0x0461
  - 0x073A
  - 0x0755
  - 0x0757
  - 0x07E5
  - 0x07EA
  - 0x0848
  - 0x0849
  - 0x093B
  - 0x0943
---

# Client Quest System, Objective Types, Tracker, Checklists, Timers, Escorts, Communicator, Share, and Abandon (Phase 1)

This document specifies how `WildStar64.exe` (Build 16042) represents quests, evaluates every `QuestObjective.tbl` type, drives the Quest Tracker / Quest Log / Zone Map / Hint Arrow / Overhead Icon UI, tracks checklists, counts down quest and objective timers, handles Phase-1 escorts, triggers Datachron communicator calls, and executes quest-share and abandon flows. Quest XP and reputation reward formulas are covered in [experience.md](experience.md) (`§5`), quest cash payout in [money-and-loot.md](money-and-loot.md) (`§4.1`), and packet bit layouts in [../protocol/_QUESTING.md](../protocol/_QUESTING.md) and [../protocol/_TRADESKILL-QUESTS.md](../protocol/_TRADESKILL-QUESTS.md).

**Phase-1 scope in `Quest2.tbl` / `QuestObjective.tbl` `[table]`:** `Quest2.tbl` contains **5,194** quests, of which **1,701** are Phase-1 relevant (`0 < conLevel <= 25`, or `conLevel == 0` with `reqLevel <= 25`), referencing **3,125** non-empty objective slots across `QuestObjective.tbl` (**10,031** total rows; **40** non-zero `type` IDs total, **32** used in Phase 1).

---

## 1. Client vs. Server Quest Architecture & State Machine `[code][table][lua]`

### 1.1 Zero Local Objective Counting `[code]`

Every active quest (`ActiveQuestEntry`, allocated by `FUN_1406110b0`) owns up to 6 objective tracker objects (`vtable 0x140b6f9d0`, stored at `entry + 0x10 + 8*i` / RB-node `+0x38 + 8*i`). Each tracker's raw progress word `*(uint32 *)(tracker + 0x1c)` is written **only** by `FUN_14079d700`, which has exactly two callers in the binary `[code]`:

1. **`FUN_1406118a0`** <- **`FUN_1405fb350`** — login snapshot **S2C [0x035F-QuestInit.md](../protocol/0x035F-QuestInit.md)**.
2. **`FUN_1406115a0`** <- **`FUN_1405fb830`** — live update **S2C [0x0361-QuestObjectiveProgress.md](../protocol/0x0361-QuestObjectiveProgress.md)**.

The client **never** increments objective progress locally on creature death, bag item gain, spell cast, zone entry, crafting completion, or NPC dialog `[code]`. Instead, the client uses `Quest2.tbl` and `QuestObjective.tbl` locally for:

- **Eligibility & Prerequisite Gating** (`FUN_140552550`) for NPC quest markers, communicator calls, and callback lists.
- **Dynamic `Achieved (2)` Transition** (`FUN_1405fbc40`) once all required objectives have their completion bits set.
- **Unit & World Object Highlighting** (`Unit:GetRewardInfo` `FUN_140655100`, `FUN_140550c50`, `FUN_1405a8e40`, `FUN_1405a92c0`, `FUN_140553110`, `FUN_140553230`, `FUN_140551730`, and `0x093B`).
- **Progress Scaling & Checklist Popcount** (converting per-mille `0..1000` kill progress or 32-bit checklist masks into UI counts/percentages).
- **Client-Side Visual Timers** (`entry + 0x4c` and `entry + 0x50 + 4*i`) that count down to `0:00` without locally failing the quest.
- **Client-Auto Communicator Triggers** (`FUN_14043d3d0` for `CommunicatorMessages.tbl` rows with `(flags & 0x01) == 0`).
- **Virtual Item Inventory Synthesis** (`FUN_1405fcd70`) and **Quest Action Bar Shortcuts** (`FUN_140668cc0`, `0x0176`).

### 1.2 `QuestState` Enum & `CQuestManager` Containers `[code]`

`Game.Quest` (`FUN_1406625d0`) exports the following constants `[code]`:

| Constant | Value | Meaning & Storage in `CQuestManager` (`*DAT_140c65b80`) |
|---|---:|---|
| `QuestState_Unknown` | `0` | Not present in any `CQuestManager` container. |
| `QuestState_Accepted` | `1` | Stored in **Active Quests RB-tree** (`mgr + 0x08`, count at `mgr + 0x10`) with `node + 0x30 = 1` and at least one required objective incomplete. |
| `QuestState_Achieved` | `2` | Stored in **Active Quests RB-tree** (`mgr + 0x08`). Either `node + 0x30 == 2` explicitly, **or** `node + 0x30 == 1` and `FUN_1405fbc40` sees completion bits `1 << (idx + 2)` set in `entry + 0x44` (`node + 0x6c`) for every required (`!(obj.flags & 0x20)`) objective `0 .. count-1`. (A quest with `count == 0` objectives evaluates to `2` immediately upon accept.) |
| `QuestState_Completed` | `3` | Stored in **Completed Quests hash set** (`mgr + 0x60..0x88`). Removed from active/inactive/callback trees. |
| `QuestState_Botched` | `4` | **Removed from Active Quests RB-tree** (`FUN_1405fbdc0` `case 4` erases from `+0x08`) and stored in **Inactive Quests RB-tree** (`mgr + 0x28`, `node + 0x24 = 4`). Kept visible in `QuestTracker` and `QuestLog` so the player can retry (`0x0365`) or abandon (`0x035A`). |
| `QuestState_Mentioned` | `5` | Stored in **Inactive Quests RB-tree** (`mgr + 0x28`, `node + 0x24 = 5`); also inserted into **Callback RB-tree** (`mgr + 0x48`) if `(Quest2.flags & 0x04) != 0`. |
| `QuestState_Abandoned` | `6` | Stored in **Inactive Quests RB-tree** (`mgr + 0x28`, `node + 0x24 = 6`); also in `+0x48` if `(Quest2.flags & 0x04) != 0`. |
| `QuestState_Ignored` | `7` | Stored in **Inactive Quests RB-tree** (`mgr + 0x28`, `node + 0x24 = 7`); also in `+0x48` if `(Quest2.flags & 0x04) != 0`. |

Additional `Game.Quest` constants (`FUN_1406625d0`) `[code]`:
- `kQuestMaxObjective = 6` (`Quest2.tbl` columns `objective0..5`).
- `kQuestInvalidQuestId = 0`, `kQuestInvalidObjectiveIdx = -1`, `kQuestInvalidChecklistIndex = -1`.
- `kQuestShareAcceptTimeoutMs = 10000` (`10 s` share prompt timeout).

**Periodic Repeat Quests on Login (`0x035F`) & Reset (`0x0362`) `[code][table]`:**
- `Quest2.questRepeatPeriodEnum` (`quest2 + 0x1b4`): `0` = not periodic (4,956 rows), `1` = Daily (224 rows), `2` = Weekly/Bi-Daily (5 rows), `3` = Weekly (8 rows), `4` = Monthly/Event (1 row) `[table]`.
- In `FUN_1405fb350` (`0x035F QuestInit`), each `QuestInitCompleted` record has `{ quest_id: u15, counts_for_period: bool }`. If `questRepeatPeriodEnum == 0 || counts_for_period != 0`, the client calls `FUN_1405fbdc0(..., 3)`, inserting into the completed set **and** registering completion against `DailyQuestGroup.tbl` (`FUN_14048a1f0`). If `questRepeatPeriodEnum != 0 && counts_for_period == 0`, the client inserts `quest_id` directly into `+0x60` (`FUN_1405a96f0`) **without** calling `FUN_14048a1f0`, so historical completion is preserved while allowing re-acceptance in the current period `[code]`.
- On periodic reset (**S2C [0x0362-QuestPeriodicReset.md](../protocol/0x0362-QuestPeriodicReset.md)**, `FUN_140611e30` -> `FUN_140489aa0`), completed quests matching the reset `periods` bits are erased from `+0x60` (`FUN_1405fd0b0`) and their episode/communicator/overhead states refresh `[code]`.

### 1.3 Active Quest Cap & Client Prerequisite Evaluator (`FUN_140552550`) `[code][table]`

- **Max Active Quests (`GameFormula.tbl` ID `655` / `0x28f`)**: `dataint0 = 40` (hardcoded fallback `0x28 = 40` in `FUN_140552550` and `QuestLib.GetMaxCount` `FUN_14074a700`) `[code][table]`.
- `FUN_1405fc680` counts active quests in `mgr + 0x08` where `(Quest2.flags & 0x80000) == 0` — **Contracts (`0x80000`) do not count toward the 40-quest cap** `[code]`.

`FUN_140552550(CQuest *quest, uint32 mask)` evaluates up to 16 client-side eligibility checks enabled by bits in `mask`, returning `0` on pass or the first failing error code below `[code]`:

| `mask` Bit | Return Code | Client Check (`Quest2` offset / helper) |
|---:|---:|---|
| — | `1` | Controlled local player `*(world + 0x78)` is `NULL` `[code]`. |
| `bit 9` (`0x0200`) | `11` (`0x0b`) | `(Quest2.flags & 0x400) != 0` and `FUN_140552fd0() == 0` (the quest is not in the inactive tree, `mgr + 0x28`) unless completed and repeatable (`flags & 0x20`) or periodic `[code]`. |
| `bit 0` (`0x0001`) | `2` | `FUN_140552490`: Quest already active (`state in {1, 2}`), or already `Completed (3)` and neither repeatable (`flags & 0x20`) nor periodic (`questRepeatPeriodEnum != 0`) `[code]`. |
| `bit 12` (`0x1000`) | `14` (`0x0e`) | `FUN_1405529c0`: Player faction check via `Quest2 + 0x34` (`0` requires Exile `167` / `0xa7`; `1` requires Dominion `166` / `0xa6`; `2` = Both) `[code][table]`. |
| `bit 2` (`0x0004`) | `4` | `Quest2.preq_race != 0` (`+0x2c`) and `player.raceId != preq_race` `[code]`. |
| `bit 3` (`0x0008`) | `5` | `Quest2.preq_class != 0` (`+0xa8`) and `player.classId != preq_class` `[code]`. |
| `bit 8` (`0x0100`) | `10` (`0x0a`) | `FUN_140552d80`: Quest belongs to `Episode.tbl` (`CQuest + 0x68 != 0`) and no parent episode unlocks this quest yet `[code]`. |
| `bit 1` (`0x0002`) | `3` | `player.baseLevel < Quest2.reqLevel` (`+0x18`). *(Note: if `(Quest2.preq_flags & 0x02) != 0` (`+0x1c`), level and `preq_quests` form an **OR** condition: failing `reqLevel` only returns `3` if `preq_quests` also fails!)* `[code]`. |
| `bit 6` (`0x0040`) | `8` | `FUN_140552a70`: `Quest2.preq_quests0..2` (`+0x20..0x28`) not satisfied. Requires `Completed (3)`: a quest in the active list fails, with its objectives met too (`0x140552bca..0x140552c2e` works out `Achieved (2)` for it and compares that with 3), so a quest that follows another is not offered until that one is handed in (6296 and 8804 in the real-client capture of 2026-12-25). If `(Quest2.preq_flags & 0x01) == 0` -> **AND** (all non-zero required); if `& 0x01 != 0` -> **OR** (any non-zero suffices) `[code]`. |
| `bit 7` (`0x0080`) | `9` | `FUN_140552c80`: `Quest2.excl_quests0..2` (`+0xd4..0xdc`) exclusion check (`preq_flags & 0x20` selects AND vs OR exclusion) `[code]`. |
| `bit 4` (`0x0010`) | `6` | `FUN_140552eb0`: Reputation thresholds `Quest2 + 0xb0..0xd0` (3 faction slots, `<` or `>` comparison) `[code]`. |
| `bit 5` (`0x0020`) | `7` | `Quest2 + 0x30 != 0` and player lacks world/housing permission `0x303` (`FUN_1403ac840`) `[code]`. |
| `bit 10` (`0x0400`) | `12` (`0x0c`) | `Quest2.prerequisiteId != 0` (`+0x124`) and `Prerequisite.tbl` evaluator returns `0` `[code]`. |
| `bit 11` (`0x0800`) | `13` (`0x0d`) | `Quest2.playerPathType < 4` (`+0x12c`: `0` Soldier, `1` Settler, `2` Scientist, `3` Explorer; `4`/`5` = Any) and player's active Path does not match `[code][table]`. |
| `bit 13` (`0x2000`) | `15` (`0x0f`) | Non-contract quest (`!(flags & 0x80000)`) and active non-contract count >= `GameFormula 655` (`40`) `[code][table]`. |
| `bit 14` (`0x4000`) | `16` (`0x10`) | `FUN_140552e30`: Periodic quest (`questRepeatPeriodEnum != 0`) not currently offered/remaining in `DailyQuestGroup` pool `[code]`. |
| `bit 15` (`0x8000`) | `17` (`0x11`) | Contract quest (`flags & 0x80000`) and contract pool limit reached (`FUN_14048a2b0 == 0`) `[code]`. |

Callers mask out specific bits when appropriate: e.g. `Quest:GetContactInfo` (`FUN_140663eb0`) passes `0xffffdfff` (skips `bit 13` quest-log-full check), overhead low-level quest icons (`FUN_1405a8e40`) pass `0xfffffffd` (skips `bit 1` `reqLevel`), and communicator quest-offer validation (`FUN_14043d650`) passes `0xfffffdff` (skips `bit 9`) `[code]`.

`Quest:GetContactInfo` (`FUN_140663eb0`), the Quest Log's "Contact" panel with its "Call Now" button, returns
`{idUnit = creature id, strName, strSprite}` or nil `[code]`:

1. While the quest can be turned in by communicator (`FUN_140553030(quest, 1)`): its first receiver (`quest + 0x88`), with
   `Icon_QuestComplete`.
2. Else, with `flags & 0x4`, a state other than 0, and either state 1 or `FUN_140552550(quest, 0xffffdfff) == 0`: its
   first giver (`quest + 0x78`), with `Icon_QuestIncomplete` in state 1 and `Icon_QuestNewEpisode` otherwise.

Either takes the first creature whose `Creature2.factionId` the player's faction object (`unit + 0x118`, vtable `+0x30`,
`FUN_140787830`) is not hostile to. Quest 3480 (`flags` 0x4, giver 11061) shows Commander Durek while Mentioned (5).

### 1.4 The Content Finder's Suggested Quest (`FUN_140764a20`) `[code]`

`ContentFinderLib.GetSuggestedContent` (`FUN_140765b00`) returns `tQuestInfo` for one episode, which the Welcome window
shows as "Quest Hub". `FUN_140764640` looks at the episodes on the episode manager's (`DAT_140c665d8`) state lists `+0x38`,
`+0x58` and `+0x68`, and keeps one when:

- its level (vtable `+0x18`) is within `GameFormula` `0x4cc` `dataint0` (`2`, also the fallback) of the player's;
- its hub for the player's faction (vtable `+0x80`) has a `WorldLocation2` row;
- it has a quest with `questContentFinderTypeEnum` (`+0x1b8`) `0`, in state 0, 1 or 5, with `reqLevel` at most the
  player's level plus that margin, and `FUN_140552550(quest, 0xffffddfc) == 0` (all checks but bits 0, 1, 9 and 13).

The candidates are sorted by `FUN_140766060` and the first is taken. **PROVISIONAL**: the order is the distance from the
player to the hub. For a level 3 Exile at (4100, -666, -5166) in Northern Wilds that gives episode 314's hub 22, "Crash
Site", which the unmodified client shows there.

### 1.4 Quest Wire Message Summary `[code]`

| Opcode | Dir | Name | Role in Quest Lifecycle |
|---|---|---|---|
| [0x035F](../protocol/0x035F-QuestInit.md) | S2C | `QuestInit` | Full login sync of active (`Accepted`/`Achieved` + objective counts + `dynamic_objective_id` + remaining timers), inactive (`4..7`), and completed (`3` + `counts_for_period`) quests (`FUN_1405fb350`). |
| [0x07EA](../protocol/0x07EA-SetInteraction.md) | C2S | `SetInteraction` | Right-click NPC/prop (`{ unit_id, interaction_type }`; `0x25 = TalkTo` or quest activation entry `0x0B, 0x0D..0x17, 0x33..0x3F`; `0x65 = None` on close). |
| [0x0357](../protocol/0x0357-DialogStart.md) / [0x0356](../protocol/0x0356-DialogOpened.md) / [0x0358](../protocol/0x0358-DialogEnd.md) / [0x0237](../protocol/0x0237-InteractionClose.md) / [0x0755](../protocol/0x0755-UnitDialogBlocked.md) | Both | `Dialog*` | `0x0357` opens local NPC dialog (`Creature2.questIdGiven00..24` / `questIdReceive00..24`), client confirms open with `0x0356`, server closes with `0x0358`/`0x0237` or blocks with `0x0755`. |
| [0x035B](../protocol/0x035B-QuestAccept.md) | C2S | `QuestAccept` | Requests quest accept from NPC dialog, Datachron communicator, quest-starting item (`ItemLocation`), or Contract board. |
| [0x035C](../protocol/0x035C-QuestState.md) | S2C | `QuestState` | Authoritative state transition (`Unknown=0`, `Accepted=1`, `Achieved=2`, `Completed=3`, `Botched=4`, `Mentioned=5`, `Abandoned=6`, `Ignored=7`) + `dynamic_objective_id` (`FUN_1405fb670`). |
| [0x0361](../protocol/0x0361-QuestObjectiveProgress.md) | S2C | `QuestObjectiveProgress` | Updates `quest_id`, `objective_index` (`0..5`), absolute `count` (discrete, `0..1000` per-mille, or 32-bit checklist mask), and completion bit (`FUN_1405fb830`). |
| [0x035D](../protocol/0x035D-QuestComplete.md) | C2S | `QuestComplete` | Submits turn-in with `quest_id` (`u15`), chosen `Quest2Reward.tbl` `reward_id` (`u15`), and `by_communicator` (`bool`) (`FUN_140557000`, `FUN_1406a3ba0`). |
| [0x035A](../protocol/0x035A-QuestAbandon.md) / [0x035E](../protocol/0x035E-QuestIgnore.md) / [0x0365](../protocol/0x0365-QuestRetry.md) | C2S | `QuestAbandon` / `Ignore` / `Retry` | Abandons active/botched quest (`0x035A`), toggles callback ignore (`0x035E`), or restarts a `Botched` quest (`0x0365`). |
| [0x0360](../protocol/0x0360-QuestMentioned.md) | C2S | `QuestMentioned` | Sent automatically when a client-evaluated communicator call reveals an `Unknown (0)` quest as `Mentioned (5)` (`FUN_1405fca00`). |
| [0x0362](../protocol/0x0362-QuestPeriodicReset.md) | S2C | `QuestPeriodicReset` | Advances `periodic_reset_time` (`DAT_140c65938`) and clears completed periodic quests for the 4-bit `periods` mask (`FUN_140611e30`). |
| [0x0364](../protocol/0x0364-QuestTrack.md) | C2S | `QuestTrack` | Persists the quest's tracker pin bit (`entry + 0x44 & 0x02`, `FUN_1405fcb80`). |
| [0x012C](../protocol/0x012C-QuestObjectiveLocationUpdate.md) / [0x07E5](../protocol/0x07E5-DestinationArrowUpdate.md) / [0x0849](../protocol/0x0849-MapTrackedUnitUpdate.md) / [0x0848](../protocol/0x0848-MapTrackedUnitDisable.md) / [0x0171](../protocol/0x0171-PlayerPhaseMasks.md) / [0x0172](../protocol/0x0172-QuestWorldStateUpdate.md) | S2C | Map, Arrow, Phase & Plane Updates | Overrides objective map coordinates (`0x012C`), updates destination arrow (`0x07E5`), streams long-range tracked unit positions (`0x0849`/`0x0848`), or updates world phase (`0x0171`) and plane (`0x0172`) bitmasks (see [phasing.md](phasing.md)). |
| [0x0176](../protocol/0x0176-ContextSpellShortcut.md) / [0x0943](../protocol/0x0943-ItemUseRequest.md) | S2C / C2S | `ContextSpellShortcut` / `ItemUseRequest` | Pushes/clears floating quest spell shortcut bar (`0x0176`, bar `1`) or casts a quest bag/virtual item (`0x0943`). |
| [0x093B](../protocol/0x093B-UnitAuxiliaryValueUpdate.md) | S2C | `UnitAuxiliaryValueUpdate` | Sets `unit + 0x35f8` (`reward_state_index`, `0..31` checklist bit index on world units, `FUN_1403dc280`). |
| [0x0757](../protocol/0x0757-CommunicatorMessage.md) / [0x073A](../protocol/0x073A-CommunicatorText.md) | S2C | `CommunicatorMessage` / `Text` | Triggers a server-gated `CommunicatorMessages.tbl` row (`0x0757`) or pushes an ad-hoc communicator `LocalizedMessage` (`0x073A`). |
| [0x045F](../protocol/0x045F-QuestShare.md) / [0x0363](../protocol/0x0363-QuestShareOffer.md) / [0x045E](../protocol/0x045E-QuestShareResponse.md) / [0x0461](../protocol/0x0461-QuestShareResult.md) | Both | `QuestShare*` | Full group quest-share request, 10s recipient prompt, accept/reject response, and System chat result. |

---

## 2. `QuestObjective.tbl` Schema & Every Objective Type (`2..48`) `[code][table]`

### 2.1 `QuestObjective.tbl` In-Memory Row Layout `[code][table]`

`CQuest` (`FUN_14054f3a0`) resolves `Quest2.objective0..5` into up to 6 `QuestObjective.tbl` pointers at `CQuest + 0x18 + 8*idx` (`count` at `CQuest + 0x10`). Each `QuestObjective.tbl` row has layout `[code][table]`:

| Offset | Column | Type | Client Usage |
|---:|---|---|---|
| `+0x00` | `ID` | `u32` | Row primary key; also indexed by `QuestObjectiveChecklistItem.questObjectiveId` and `Spell4` quest-objective spell map (`FUN_1403ba420(2, obj_id)`). |
| `+0x04` | `type` | `u32` | Objective type enum (`0` = empty/unused, `2..48` active; see `§2.2`). |
| `+0x08` | `flags` | `u32` | Objective behavior bitmask (`0x001..0x800`; see `§3.1`). |
| `+0x0c` | `data` | `u32` | Foreign-key ID whose target `.tbl` depends on `type` (e.g. `Creature2`, `TargetGroup`, `Item2`, `WorldZone`, `Quest2`, `VirtualItem`, `TradeskillSchematic2`, `PathSoldierActivate`). |
| `+0x10` | `count` | `u32` | Target count (`nNeeded`), or `100` on UI when raw-percentage kill mode applies (`§2.3`), or `0` for boolean/achievement-style objectives. |
| `+0x14` | `localizedTextIdFull` | `u32` | Long description (`LocalizedText.tbl`), used by `FUN_140551d40(..., bShort=0)` in QuestTracker / QuestLog. |
| `+0x18` | `worldLocationsIdIndicator0..3` | `u32[4]` | Up to 4 `WorldLocation2.tbl` pins for the map (`+0x18..+0x24`), and the candidates of `questDirectionId` (§4.4). |
| `+0x28` | `maxTimeAllowedMS` | `u32` | Per-objective countdown timer in milliseconds (`0` = untimed; see `§6`). |
| `+0x2c` | `localizedTextIdShort` | `u32` | Short tracker/floater label (`LocalizedText.tbl`), used by `FUN_140551d40(..., bShort=1)`. Without it the text by type (§4.2) follows, not `localizedTextIdFull`. |
| `+0x30` | `targetGroupIdRewardPane` | `u32` | **Universal `TargetGroup.tbl` unit-indicator override**: when non-zero, `FUN_140550c50` highlights any matching world unit in `Unit:GetRewardInfo` regardless of `type`! |
| `+0x34` | `questDirectionId` | `u32` | `QuestDirection.tbl` row that leads to the objective (`FUN_140553bd0`, §4.4), on 867 rows. The table has no spell column: what `Quest:GetSpell(idx)` gives comes from 0x0176. |

### 2.2 Complete `QuestObjective.type` Matrix (`WildStar64.exe` + `QuestObjective.tbl`) `[code][table]`

All **32 Phase-1 objective types** are listed first (marked **Yes** in the **P1** column), followed by the **8 non-Phase-1 types** (`P1 = 0`, L50 endgame or unreferenced rows) for completeness across all 10,031 rows:

| `type` (Hex) | `.tbl` Rows / **P1 Refs** | `data` Foreign Key | Client Local Evaluation (`FUN_140550c50` Unit Indicator / `FUN_140551d40` Fallback / `$objective` / UI) | Wire `0x0361` `count` Mode & Server Trigger | Phase-1 Quest Examples (`Quest2` ID) |
|---|---:|---|---|---|---|
| **`2`** (`0x02`) | 598 / **249** | `Creature2.tbl` `[code][table]` | **Kill indicator** (`*is_kill=1`) when `unit.creature2Id == data` `[code]`. Fallback `0x4c2` (`"Kill $^$1# "`); `$objective.creature` `[code]`. | **Per-mille `0..1000`** if `count > 1` & `!(flags & 0x200)`, else discrete `0..count` `[code]`. Server increments on matching mob kill/assist `[unproven: credit split]`. | `Q6793` (*Scrapper Squasher*, `c=6`), `Q6735` (`flags=0x203` discrete `c=4`) |
| **`3`** (`0x03`) | 350 / **169** | `Creature2.tbl` `[code][table]` | **Talk indicator** (`0x200208` mask + NPC talk icon `FUN_140553110`) when `unit.creature2Id == data` `[code]`. Fallback `0x4c3` (`"Talk to $^$1n"`); `$objective.creature` `[code]`. | Discrete (`0..1`, rarely `>1`). Server advances on NPC interaction / dialog (`0x07EA` -> `0x0357`) `[code][table]`. | `Q6791`, `Q7018` (*Seizing the Saboteur* slot 3) |
| **`4`** (`0x04`) | 327 / **161** | `Item2.tbl` `[code][table]` | Fallback `0x4c4` (`"Collect $^$1# "`); `$objective.item`; crafting schematic lookup `FUN_1405e6da0`; plays item-tick sound `0x19` on partial progress (`FUN_1405512f0`) `[code]`. *(Unit highlight uses `targetGroupIdRewardPane` if set.)* | Discrete `0..count`. Server syncs with player bag count of `Item2[data]` `[table]`. | `Q6803` (*Salvage Right*, `c=6`), `Q7620` |
| **`5`** (`0x05`) | 1,556 / **781** | `0` (most rows) or server event/script ID `[table]` | **Generic / Scripted Objective.** No `data` table lookup on client; plays completion sound `0x1b` (`FUN_1405512f0`); highlights units via `targetGroupIdRewardPane` `[code][table]`. | Discrete `0..count`. Server script increments on custom encounter/cutscene/escort/holdout event `[unproven]`. | `Q5101` (*Escort Duty*), `Q6588` (*Fair Trade*) |
| **`8`** (`0x08`) | 498 / **214** | `TargetGroup.tbl` `[code][table]` | **Kill indicator** (`*is_kill=1`) when `TargetGroup[data]` matches `unit` `[code]`. Fallback `0x4c2` (`"Kill $^$1# "`) `[code]`. | **Per-mille `0..1000`** if `count > 1` & `!(flags & 0x200)`, else discrete `0..count` `[code]`. Server increments on kill of any unit in `TargetGroup[data]` `[table]`. | `Q6794`, `Q6884` (`flags=0x204` discrete `c=8`) |
| **`9`** (`0x09`) | 18 / **6** | `Creature2.tbl` `[code][table]` | **Deliver / Escort / Interact NPC indicator** (`0x200208` mask + `FUN_140553110` / `FUN_140553230` activation) when `unit.creature2Id == data`; `$objective.creature` `[code]`. | Discrete `0..count`. Server advances on item delivery / NPC interaction `[table]`. | `Q3965`, `Q4115` |
| **`10`** (`0x0a`) | 52 / **18** | `TargetGroup.tbl` (or `0` when scripted) `[code][table]` | **Checklist** (`FUN_1405517a0 == true`). Highlights `unit` if `TargetGroup[data]` matches and bit `(1 << (checklistIdx & 0x1f))` is `0` in `tracker + 0x1c` `[code]`. | **32-bit checklist bitmask** in `0x0361`; `nCompleted = popcount32(mask)` `[code]`. | `Q4103`, `Q6818` |
| **`11`** (`0x0b`) | 128 / **60** | `Spell4.tbl` (or server spell/event ID) `[candidate][table]` | Client does not dereference `data` directly; highlights targets via `targetGroupIdRewardPane` `[code][table]`. | Discrete `0..count`. Server increments when player casts/lands target spell or triggers spell event `[candidate]`. | `Q6799`, `Q6948` |
| **`12`** (`0x0c`) | 1,187 / **558** | `Creature2.tbl` `[code][table]` | **Interact / Use Unit indicator** when `unit.creature2Id == data` (`FUN_140550c50` line 1424) `[code]`. Fallback `0x4230` (`"Use $^$1n"`); `$objective.creature` `[code]`. | Discrete `0..count`. Server increments when player interacts (`0x07EA` / `0x0098`) or activates prop/creature `Creature2[data]` `[table]`. | `Q4749` (*Deliver the Supplies*), `Q6795` |
| **`13`** (`0x0d`) | 3 / **1** | `TargetGroup.tbl` / scan group `[code][table]` | **Checklist** (`FUN_1405517a0 == true`). Unit highlight uses `TargetGroup[data]` + uncompleted `unit.checklistIdx` bit `[code]`. | **32-bit checklist bitmask** in `0x0361` `[code]`. | `Q3890` |
| **`14`** (`0x0e`) | 426 / **162** | `TargetGroup.tbl` `[code][table]` | **Checklist (Interact / Collect)** (`FUN_1405517a0 == true`). Highlights `unit` when `TargetGroup[data]` matches and `unit.checklistIdx` bit is unset in `tracker + 0x1c` `[code]`. | **32-bit checklist bitmask** in `0x0361` `[code]`. Server sets bit `i` when checklist target `i` is activated `[table]`. | `Q6878`, `Q6921` |
| **`15`** (`0x0f`) | 26 / **12** | Specific world spawn / object ID (`u32`) `[code]` | **Kill indicator** (`*is_kill=1`) when `*(uint64 *)(unit + 0x138) == (uint64)data` (`FUN_140550c50`; that field is the unit's cluster key, whose upper half is its faction, so only a unit without a faction object can match) `[code]`. | **Per-mille `0..1000`** if `count > 1` & `!(flags & 0x200)`, else discrete `0..count` `[code]`. | `Q3952`, `Q4218` |
| **`16`** (`0x10`) | 55 / **28** | `TargetGroup.tbl` `[code][table]` | **Kill indicator** (`*is_kill=1`) when `TargetGroup[data]` matches `unit` (`FUN_140550c50` line 1407); fallback `0x4c2` (`"Kill $^$1# "`) `[code]`. | **Per-mille `0..1000`** if `count > 1` & `!(flags & 0x200)`, else discrete `0..count` `[code]`. | `Q4122`, `Q6840` |
| **`17`** (`0x11`) | 199 / **95** | `WorldZone.tbl` `[code][table]` | Fallback `0xad94` (`"Visit $^$1n"` -> `WorldZone[data].localizedTextIdName`) `[code][table]`. | Discrete (`0..1`). Server completes when player enters `WorldZone[data]` `[table]`. | `Q6485` (*Unstable Accelerite*), `Q6792` |
| **`18`** (`0x12`) | 35 / **18** | `TargetGroup.tbl` `[code][table]` | **Checklist (Talk to NPCs)** (`FUN_1405517a0 == true` + NPC talk icon `FUN_140553110`). Matches `TargetGroup[data]` + uncompleted `unit.checklistIdx` bit `[code]`. *(Quirk: `$objective.creature` in `FUN_1404dd4c0` treats `data` as `Creature2`, so authored rows always supply explicit `localizedTextId`.)* | **32-bit checklist bitmask** in `0x0361` `[code]`. Server sets bit `i` on dialog/interaction with NPC `i` `[table]`. | `Q4312`, `Q6855` |
| **`20`** (`0x14`) | 11 / **11** | Cooking / Crafting recipe ID (`TradeskillSchematic2` / server ID) `[table]` | Client displays authored text (`count=1`); no world unit highlight `[code][table]`. | Discrete (`0..1`). Server completes when minigame crafting recipe succeeds `[table]`. | `Q5638`, `Q5642` (Cooking quests) |
| **`21`** (`0x15`) | 10 / **9** | `Creature2.tbl` (Tradeskill harvest node) `[code][table]` | **Harvest Node indicator** (`0x200208` bitmask in `FUN_140550c50` line 1419) when `unit.creature2Id == data` `[code][table]`. | Discrete `0..count`. Server increments when player harvests/destroys tradeskill node `Creature2[data]` `[table]`. | `Q7499` (*Mining Basics*), `Q7502` (*Relic Hunter Basics*) |
| **`22`** (`0x16`) | 511 / **224** | Server trigger-volume / location ID `[table][unproven]` | Client does not dereference `data`; uses `QuestDirection` / `worldLocationsIdIndicator` for map pin & hint arrow `[code][table]`. | Discrete (`0..1`, or `0..count`). Server completes when player enters trigger volume `data` `[unproven]`. | `Q6790`, `Q6812` |
| **`23`** (`0x17`) | 96 / **38** | `TargetGroup.tbl` `[code][table]` | **Interact / Use `TargetGroup` indicator** when `TargetGroup[data]` matches `unit` (`FUN_140550c50` line 1427) `[code]`. | Discrete `0..count`. Server increments on interact/spell activation against any unit in `TargetGroup[data]` `[table]`. | `Q6831`, `Q7004` |
| **`24`** (`0x18`) | 39 / **19** | `Quest2.tbl` (39/39 rows match valid `Quest2.ID`) `[table]` | Meta-quest / breadcrumb completion objective; client displays authored text `[code][table]`. | Discrete (`0..1` or `0..count`). Server increments when sub-quest `Quest2[data]` reaches `Completed (3)` `[table]`. | `Q6990`, `Q7480` |
| **`25`** (`0x19`) | 152 / **34** | `PublicEvent.tbl` / `PublicEventObjective.tbl` ID `[table]` | Highlights units if `targetGroupIdRewardPane != 0` `[code][table]`. | Discrete `0..count` (often `1` or `100`). Server advances from Public Event / Holdout participation or completion `[table]`. | `Q4909`, `Q6606`, `Q6900` (Holdout escorts/defenses) |
| **`28`** (`0x1c`) | 5 / **3** | `PathSoldierActivate.tbl` `[code][table]` | `FUN_1405517a0` looks up `PathSoldierActivate[data]` (`FUN_140223380`): **Checklist** iff `soldierActivateModeEnum in {1, 2}`! Highlights `TargetGroup` / `targetGroupIdRewardPane` `[code][table]`. | Checklist bitmask (when mode `1` or `2`) or discrete `0..count` `[code]`. | `Q4711`, `Q6892` |
| **`31`** (`0x1f`) | 260 / **179** | Server random-objective pool ID (`38..621`; unread by client) `[code][table]` | **Dynamic Objective Placeholder** (`FUN_14054f290` records slot at `CQuest + 0x98`). Replaced at accept/login in `FUN_1405fbdc0` by `dynamic_objective_id` from `0x035C` / `0x035F` (swapping in e.g. one of the 2,412 dynamic Type `38` work-order rows; see [../protocol/_TRADESKILL-QUESTS.md](../protocol/_TRADESKILL-QUESTS.md) `§2.1`) `[code][table]`. | Server **must** send non-zero `dynamic_objective_id` in `0x035C`/`0x035F`, then update `0x0361` using the replacement row's rules `[code]`. | Capital & zone Work Order Board quests (`_TRADESKILL-QUESTS.md`) |
| **`32`** (`0x20`) | 709 / **227** | `VirtualItem.tbl` `[code][table]` | **Virtual Item Collect.** Fallback `0x4c4` (`"Collect $^$1# "`); `$objective.item = VirtualItem[data]`; plays sound `0x19` on partial progress; **populates Quest Virtual Item Depot** (`Item.GetVirtualItems` `FUN_1405fcd70`, see `§2.4`) `[code][table]`. | Discrete `0..count`. Server increments when virtual quest item is looted/granted `[code][table]`. | `Q6809`, `Q6862` |
| **`33`** (`0x21`) | 215 / **34** | `TradeskillSchematic2.tbl` `[code][table]` | **Craft Schematic.** Fallback `0x4c4` using `TradeskillSchematic2[data].item2IdOutput -> Item2`; `$objective.item`; returned by `Quest:GetTradeskillSchematicsRequired` (`FUN_1405e6da0`) `[code][table]`. | Discrete `0..count`. Server increments when player crafts `TradeskillSchematic2[data]` (`0x0850` / `0x0852`) `[table]`. | Crafting tutorial & tier-unlock quests (`_TRADESKILL-QUESTS.md`) |
| **`35`** (`0x23`) | 10 / **2** | `Spell4.tbl` `[table]` | Highlights targets via `targetGroupIdRewardPane` `[code][table]`. | Discrete `0..count`. Server increments on proxy spell cast `[table]`. | `Q6975` |
| **`36`** (`0x24`) | 6 / **3** | `Spell4.tbl` `[table]` | Highlights targets via `targetGroupIdRewardPane` `[code][table]`. | Discrete `0..count`. Server increments on targeted proxy spell hit `[table]`. | `Q6976` |
| **`37`** (`0x25`) | 4 / **4** | `0` (all 4 rows have `data = 0`, `count = 2`) `[table]` | `"Learn Two Tradeskills"` tutorial objective; highlights trainers via `targetGroupIdRewardPane` `[code][table]`. | Discrete `0..2`. Server sets count to number of learned primary tradeskills (`0x0857`) `[table]`. | `Q7482` / `Q7483` (*Learning the Trade*) |
| **`38`** (`0x26`) | 2,520 / **60** (+dyn) | `TradeskillSchematic2.tbl` `[code][table]` | **Work Order Craft** (108 static quest refs + 2,412 dynamic pool rows swapped into Type `31` slots; all 2,520 set `flags = 0x400`). Clicking Hint Arrow (`FUN_140553890` line 3746) while `state != 2` fires Lua event **`WorkOrderLocate(data)`** instead of spawning a 3D world arrow `[code][table][lua]`. | Discrete `0..count`. Server increments when Work Order schematic `data`'s output item is crafted/acquired `[table]`. | Crafting Work Orders (`_TRADESKILL-QUESTS.md` `§2.3`) |
| **`41`** (`0x29`) | 2 / **1** | PvP kill filter / `0` `[table]` | PvP player-kill objective `[table]`. | Discrete `0..count`. Server increments on enemy player kill/assist `[table]`. | Low-level Battleground intro / PvP |
| **`44`** (`0x2c`) | 7 / **4** | Combat feat subtype (`Multi-Kill`, `Interrupt`, `Evade`) `[table]` | Combat mastery/contract objective; client displays authored text & discrete/bar progress `[table]`. | Discrete `0..count`. Server increments on double-kill, interrupt, or dash-evade `[table]`. | Combat training / Contract objectives |
| **`47`** (`0x2f`) | 2 / **2** | `0` (`data = 0`) `[table]` | `"Complete Challenges"` objective `[table]`. | Discrete `0..count`. Server increments when any Challenge completes `[table]`. | Challenge intro / Contract quests |
| *`19`* (`0x13`) | 2 / *0* | Unreferenced (`0` quests link these 2 rows) `[table]` | No special client case `[code]`. | Unused in Phase 1 `[table]`. | *(Unreferenced `.tbl` rows)* |
| *`27`* (`0x1b`) | 1 / *0* | `PathSoldierActivate.tbl` `[code][table]` | Handled identically to Type `28` in `FUN_1405517a0` `[code]`. | Unreferenced in `Quest2.tbl` `[table]`. | *(Unreferenced `.tbl` row)* |
| *`29`* (`0x1d`) | 2 / *0* | `Quest2.tbl` `[table]` | Unreferenced in `Quest2.tbl` `[table]`. | Unused `[table]`. | *(Unreferenced `.tbl` row)* |
| *`39`* (`0x27`) | 2 / *0* | `0` (`L50` only) `[table]` | Complete max-level quests (L50 Contract) `[table]`. | Discrete `0..count` (L50 only) `[table]`. | L50 Contracts |
| *`40`* (`0x28`) | 2 / *0* | `0` (`L50` only) `[table]` | Earn Elder Gem / PvE / PvP contract points `[table]`. | Discrete `0..count` (L50 only) `[table]`. | L50 Contracts |
| *`42`* (`0x2a`) | 2 / *0* | `CurrencyType.tbl` (`2`=Renown, `5`=Prestige) `[table]` | Earn currency (`L50` Contracts) `[table]`. | Discrete `0..count` (L50 only) `[table]`. | L50 Contracts |
| *`46`* (`0x2e`) | 1 / *0* | `Creature2Difficulty` min rank (`L50` `Q9940`) `[code][table]` | **Kill indicator** (`*is_kill=1`) when the unit's difficulty (`unit` vtable `+0x10`, `0x14045ba40`: its `creature2DifficultyId`, 25 for none) is at least `data` and the unit is hostile (`FUN_140550c50`); included in `0x400000018104` per-mille mask `[code]`. | `Q9940` sets `flags=0x600` -> discrete count `[code][table]`. | `Q9940` (L50 only) |
| *`48`* (`0x30`) | 2 / *0* | Primal Matrix / Essence (`L50` only) `[table]` | L50 Primal Matrix endgame quests `[table]`. | Discrete `0..count` (L50 only) `[table]`. | L50 Primal Matrix |

*(Note: `FUN_140551d40` and `FUN_1405512f0` also contain a legacy switch branch for `type == 34` (`0x22`, `"Collect $^$1# "` + sound `0x19`), which has **0 rows** in Build 16042 `QuestObjective.tbl` `[code][table]`.)*

### 2.3 Wire Scaling Rule: Raw-Percentage (`0..1000` Per-Mille) vs. Discrete Count `[code]`

Four client functions — `FUN_140551840` (`GetObjectiveNeeded`), `FUN_1405515c0` (`GetObjectiveCompletedDiscrete`), `FUN_140551630` (`GetObjectiveCompletedPercent`), and `FUN_1406652e0` (`Quest:GetVisibleObjectiveData`) — test the 64-bit type mask **`0x400000018104`**, which selects **Kill Objective Types `{2, 8, 15, 16, 46}`** `[code]`:

1. **Per-Mille Wire Mode** (`type in {2, 8, 15, 16, 46}` **AND** `QuestObjective.count > 1` **AND** `(QuestObjective.flags & 0x200) == 0`) `[code]`:
   - **Server wire contract**: `count` in `0x035F` and `0x0361` (`tracker + 0x1c`) MUST be sent in **per-mille (`0 .. 1000`, where `1000 = 100.0%`)**, *not* `0 .. QuestObjective.count`! (This allows server encounters to award weighted kill credit per creature while `QuestObjective.count` stores the baseline kill count.)
   - `FUN_140551840` overrides `nNeeded` to **`100`** `[code]`.
   - In percentage display mode (`(flags & 0x400) == 0`), `FUN_140551630` computes `nCompleted = trunc(wire_count * 0.1f)` (`0..100`, using `DAT_140b79da4 = 0.1f`) `[code]`.
   - If `(flags & 0x400) != 0` (force discrete `(n/m)` display), `FUN_1405515c0` computes `nCompleted = trunc(nNeeded * wire_count * 0.001f)` (`DAT_140b79d04 = 0.001f`) `[code]`.
2. **Discrete Wire Mode** (all other objective types, **or** `QuestObjective.count <= 1`, **or** `(QuestObjective.flags & 0x200) != 0`, except checklists in `§5`) `[code]`:
   - **Server wire contract**: `count` in `0x035F` and `0x0361` is the **raw integer count `0 .. QuestObjective.count`**.
   - If `QuestObjective.count > 1` and `(flags & 0x400) == 0`, `GetVisibleObjectiveData` (`FUN_1406652e0` -> `FUN_140551630`) still presents a `0..100%` progress bar to Lua by computing `nNeeded = 100` and `nCompleted = trunc(wire_count * (100.0f / QuestObjective.count))` (`DAT_140b7a0dc = 100.0f`) `[code]`.
3. **What the scaling tests** `[code]`: `FUN_1405515c0` returns 0 without an active entry (`mgr + 0x08`), so a Completed quest's objectives read 0. It takes the count, or the set bits of a checklist (`FUN_1405517a0`), and applies `trunc(needed * value * 0.001f)` when the **value** is over 1, the type is in the mask and `flags & 0x200` is clear. It does not test `QuestObjective.count > 1`: a kill of one reads `1` at 1000 as at 1. `FUN_1406115a0` compares this result with `FUN_140551840`, so a per-mille objective completes at a wire count of 1000, not 100. `FUN_140551630` does test `count > 1` for its `* 0.1f`; otherwise it is 100 when nothing is needed, else `trunc(FUN_1406113b0(..) * (100.0f / needed))`. `FUN_1406113b0` counts as `FUN_1405515c0` does: the set bits of a checklist, else the raw counter, scaled by the same test.
   - If `QuestObjective.count == 1` or `(flags & 0x400) != 0`, `GetVisibleObjectiveData` returns raw `nCompleted = wire_count` and `nNeeded = QuestObjective.count` `[code]`.

### 2.4 Unit Quest Indicators, Quest Spells, & Virtual Item Depot `[code][lua]`

- **`Unit:GetRewardInfo()` (`FUN_140655100`)** `[code][lua]`:
  - For each active quest where `FUN_140552f50 != 0` and (when in a raid group `(*(group + 8) & 2) != 0`) `(Quest2.flags & 0x40000) != 0` (`IsAbleToAdvanceInRaid`), iterates objectives `0 .. count-1` that are incomplete (`FUN_1405510d0 == 0`), completable (`FUN_140553790 != 0`), and visible (`FUN_140550f70(quest, idx, 1) != 0`) `[code]`.
  - When `FUN_140550c50` matches `unit`, it emits a `type = "Quest"` reward table (`idQuest`, `nCompleted`, `nNeeded`, `strTitle`, `iObjective`, `bIsKill`, `splObjective`), which `RewardIcons.lua`, `TargetFrame.lua`, and `Nameplates` render as quest badges/plates `[code][lua]`.
- **The rows a quest turns on for a unit** ([interaction.md](interaction.md) §1; `FUN_140479560`) `[code]`. All three go through the active quests in the order of their ids, with the raid test above, and take the objectives that are incomplete and completable; a hidden one counts too:

  | Row | Function | On for |
  |---|---|---|
  | 95 `QuestKill`, 96 `QuestTarget` | `FUN_1405a92c0` | the first objective **with `flags & 0x80`** that `FUN_140550c50` matches: 95 when it is to be killed, else 96. Contracts (`Quest2.flags & 0x80000`) do not count. The other objectives mark no unit on the maps; they show by their places |
  | 37 `TalkTo` | `FUN_1405fc800` -> `FUN_140553110` | type 3 with the unit's creature as `data`; type 18 with `data` 0 or a group the unit is in, for a unit whose index is 0 or more and whose bit is clear |
  | 39 `Interact` | `FUN_1405fc900` -> `FUN_140553230` | type 9 with the unit's creature as `data`. The row is also on by `questAnimStateId` (`FUN_1405a8b30`) and `prerequisiteIdAnimState` |

  Rows 95 and 96 are set before the tests that hold a unit back (tagged by another, `uiFlags & 0x4000`, a failed animation condition, `FUN_14046c6a0`), so they stand without the others. Only the public events (`FUN_1405f5860`) turn row 37 on besides: a creature with a `gossipSetId` or a greeting alone has no row to talk to it by.
- **What an objective matches (`FUN_140550c50(quest, unit, idx, &kill)`)** `[code]`: a unit with a creature row, when any of these holds:
  - to kill (`kill` = 1): type 2 its creature; 8 and 16 a group it is in; 15 its cluster key; 46 its difficulty, if hostile;
  - a checklist (§5.1) with a group it is in and the bit `unit + 0x35f8 & 0x1f` clear, which for a unit without an index (-1) is bit 31;
  - types 3, 9, 12 and 21 its creature; 23 a group it is in;
  - `targetGroupIdRewardPane` a group it is in, whatever the type.
- **`TargetGroup.tbl` (`FUN_1403b4a20`)** `[code][table]`: `type` at `+0x08` says what `data0..6` (`+0x0c`, 0 for none) list. The unit's side comes through the vtable `0x140b66440`.

  | `type` | Rows | In the group |
  |---:|---:|---|
  | 1, 2 | 7,980, 39 | a unit whose creature is listed; whose creature is not |
  | 3, 4 | 224, 18 | its faction (`unit + 0x118`) is; is not |
  | 5, 6 | 11, 0 | its race (`unit + 0xd8`) |
  | 7, 8 | 7, 0 | its class (`unit + 0xdc`) |
  | 9 | 314 | `unit + 0x140`, the 18-bit value of 0x0262's `variant_108` |
  | 10, 11 | 22, 853 | it is in all of the listed groups; in any of them. The row's own id is skipped |
  | 12, 13 | 173, 3 | its `UnitRace` row (`unit + 0xd0`, `Creature2.unitRaceId`) |

  Openstar: `crates/lua/src/quest_target.rs`.
- **Quest Spells (`Quest:GetSpell(idx)` `FUN_140668cc0` & `0x0176`)** `[code][lua]`:
  - Objective-level spell: looked up via `FUN_1403ba420(2, obj.ID)` (the shortcut 0x0176 gave the objective, active while `state != Achieved (2)`).
  - Quest-level spell: looked up via `FUN_1403ba420(1, quest.ID)` (active while `state != Achieved (2)` **or** `(Quest2.flags & 0x2000) != 0`).
  - Rendered as an inline cast button (`QuestItemBtn`) on the Quest Tracker row (`QuestTracker.lua`) and/or on the floating shortcut bar when the server sends [0x0176-ContextSpellShortcut.md](../protocol/0x0176-ContextSpellShortcut.md) (`which_bar = 1`) `[code][lua]`.
- **Virtual Item Inventory (`Item.GetVirtualItems` `FUN_1405fcd70`)** `[code][table]`:
  - Scans all active quests (`mgr + 0x08`) and synthesizes the client's Quest Item / Virtual Item bag from two sources without separate inventory packets:
    1. **Pushed Quest Virtual Items (`Quest2 + 0x160..0x18c`)**: up to 4 slots `{ virtualItemId, count, objectiveMask }`. Included when `objectiveMask == 0`, or `(objectiveMask & 0x40) != 0` while `state == Achieved (2)`, or `(objectiveMask & (1 << i)) != 0` for any incomplete, completable, visible objective `i` (with `(obj.flags & 0x100)` bypassing the hidden check) `[code]`.
    2. **Collected Type `32` Objective Virtual Items**: walks objectives `count-1` down to `0`; for incomplete `type == 32` objectives with `nCompleted > 0`, adds `{ obj.data, count = nCompleted }`. If it encounters a **completed** objective with `(obj.flags & 0x800) != 0`, it stops scanning earlier objectives so consumed stage-1 virtual items disappear once a barrier objective completes `[code]`.

---

## 3. `QuestObjective.flags` & `Quest2.flags` (Optional, Hidden, Sequential) `[code][table][lua]`

### 3.1 `QuestObjective.flags` (`obj + 0x08`) Complete Bit Table `[code][table]`

| Bit (Hex) | Rows (Total / P1) | Client Meaning & Exact Code Path |
|---|---:|---|
| `0x001` (bit 0) | 1,038 / 322 | **Sequential Visibility Gate** (`FUN_140550f70`, `FUN_1406652e0`, `FUN_140553790`): hides objective until earlier stage unlocks (see truth table in `§3.2`) `[code]`. |
| `0x002` (bit 1) | 945 / 293 | **Sequential Completion Barrier** (`FUN_140553790`, `FUN_140550f70`, `FUN_1406652e0`): cannot be completed until **all** prior required (`!(flags & 0x020)`) objectives `0 .. idx-1` are completed `[code]`. |
| `0x004` (bit 2) | 406 / 138 | Not read by `CQuest` UI methods; server-side objective behavior flag (e.g. shared/party credit or persist-on-fail) `[candidate][unproven]`. |
| `0x008` (bit 3) | 661 / 172 | **Hidden (`bIsHidden`)**: excluded from `Quest:GetVisibleObjectiveData` (`FUN_1406652e0`), but not from `Quest:GetMapRegions` (`FUN_140669350`, §4.3), and excluded from `QuestFloater` (`FUN_1405512f0`), and normal `Unit:GetRewardInfo` (`FUN_140550f70(..., 1)`). **Still required for `Achieved (2)` unless `0x020` (`Optional`) is also set!** `[code]` |
| `0x010` (bit 4) | 262 / 77 | Not read by `CQuest` UI methods; server-side objective flag `[candidate][unproven]`. |
| `0x020` (bit 5) | 506 / 121 | **Optional (`!bIsRequired`)**: skipped by `FUN_1405fbc40` (`Achieved` check) and skipped by `0x002` sequential barriers on later objectives (`FUN_140553790`). Exposes `bIsRequired = false` in `GetVisibleObjectiveData`; `QuestTracker.lua` and `QuestLog.lua` prepend localized `(Optional)` `[code][lua]`. |
| `0x040` (bit 6) | 19 / 12 | Authored on tradeskill harvest/tutorial objectives (e.g. `Q7499` *Mining Basics*); server-side flag `[candidate][unproven]`. |
| `0x080` (bit 7) | 145 / 44 | **Force Overhead Unit Indicator While Hidden**: checked by `FUN_1405a92c0` so an objective with `0x008` (`Hidden`) still displays a quest target indicator on matching world units (`e.g. Q6588` `flags = 0xa8`) `[code][table]`. |
| `0x100` (bit 8) | 18 / 5 | **Keep Pushed Virtual Item When Objective Hidden**: in `FUN_1405fcd70`, passes `check_hidden = 0` to `FUN_140550f70` when evaluating `Quest2` pushed virtual-item objective masks `[code]`. |
| `0x200` (bit 9) | 63 / 19 | **Disable Per-Mille (`0..1000`) Wire Scaling** on kill types `{2, 8, 15, 16, 46}` (`FUN_140551840`, `FUN_1405515c0`, `FUN_140551630`, `FUN_1406652e0`): server sends discrete `0 .. count` instead of `0 .. 1000` `[code]`. |
| `0x400` (bit 10) | 1,750 / 618 | **Force Discrete `(n/m)` Counter Instead of Progress Bar** when `nNeeded > 1` (`FUN_140553750` `DisplayObjectiveProgressBar`, `FUN_1406652e0`, `FUN_1405512f0`) `[code]`. |
| `0x800` (bit 11) | 41 / 12 | **Virtual Item Stage-Clear Barrier**: in `FUN_1405fcd70`, once an objective with `0x800` is completed, earlier `type == 32` virtual items are omitted from `Item.GetVirtualItems` `[code]`. |

### 3.2 Exact Sequential / Multi-Stage Truth Table (`flags & 0x03`) `[code][table]`

Multi-stage quests combine bits `0x001` and `0x002` across `IsObjectiveVisible` (`FUN_140550f70`) and `CanCompleteObjective` (`FUN_140553790`) `[code]`:

| `flags & 0x03` | P1 Rows | `IsObjectiveVisible` (`FUN_140550f70`) | `CanCompleteObjective` (`FUN_140553790`) | Authored Multi-Stage Pattern |
|---|---:|---|---|---|
| `0x00` | 2,792 | Visible immediately (unless `0x008` Hidden). | Completable immediately. | Standard parallel Phase-1 objective. |
| **`0x03`** (`0x01\|0x02`) | **282** (910 total) | Hidden until **all** prior required (`!(flags & 0x20)`) objectives `0 .. idx-1` are **completed**. | Locked until **all** prior required objectives `0 .. idx-1` are **completed**. | **First objective of a new sequential stage** (unlocks & reveals when previous stage finishes). |
| **`0x01`** (`0x01` only) | **40** (128 total) | Hidden until **all** prior non-hidden (`!(flags & 0x08)`) objectives `0 .. idx-1` are **visible**. | Completable iff every prior objective `k` is either completed or itself completable. | **Additional parallel objective in the same stage** placed immediately after a `0x03` barrier objective: reveals and unlocks simultaneously with that `0x03` objective! |
| **`0x02`** (`0x02` only) | **11** (35 total) | Visible immediately from quest accept (unless `0x008` Hidden). | Locked until **all** prior required objectives `0 .. idx-1` are **completed**. | **Up-front previewed final step** whose unit indicators and timers stay locked until prior steps complete. |

### 3.3 `Quest2.flags` (`quest2 + 0x0c`) Client-Read Bits `[code][table][lua]`

| Bit (Hex) | Rows | Client Reader & Behavior |
|---|---:|---|
| `0x000002` | 387 | **Suppress Synthetic Turn-In Row**: omits the `idx == count` (`bIsReward = true`) turn-in objective row from `GetVisibleObjectiveData` (`FUN_1406652e0`) and `GetMapRegions` (`FUN_140669350`) (used when the final objective *is* the turn-in talk step or auto-completes) `[code]`. |
| `0x000004` | 1,289 | **Communicator Offer / Callback Eligible**: inserts inactive (`4..7`) quest into `mgr + 0x48` callback list (`FUN_1405fbdc0`), allows `Quest:GetContactInfo` (`FUN_140663eb0`), and permits communicator quest-offer calls (`FUN_14043d650`) `[code]`. |
| `0x000008` | 817 | **`Quest:IsCommunicatorReceived()`** (`FUN_1406645d0`): plays communicator-ready sound `0x42` on `Achieved (2)` and allows remote Datachron turn-in via `CommunicatorLib.CallContact` (`FUN_14043c700`) `[code][lua]`. |
| `0x000020` | 305 | **Repeatable / `Quest:IsMoreInfoNonSequential()`**: allows re-accept when `Completed (3)` (`FUN_140552490`), uses repeatable quest icon `0x13` (`FUN_1405a8e40`), and suppresses first-time completion fanfare (`FUN_1405fbdc0`) `[code]`. |
| `0x000400` | 12 | **Special Unlock Gate**: checked by `FUN_140552550` bit `9` -> `FUN_140552fd0` `[code]`. |
| `0x002000` | 64 | **Keep Quest `splAbility` Active When `Achieved (2)`** (`Quest:GetSpell` `FUN_140668cc0`) `[code]`. |
| `0x004000` | 184 | **Cannot Abandon While Active (`Accepted` / `Achieved`)** (`FUN_140552930`; overridden when `state == 4 Botched`) `[code]`. |
| `0x008000` | 91 | **Cannot Abandon Once `Achieved (2)`** (`FUN_140552930`; overridden when `state == 4 Botched`) `[code]`. |
| `0x010000` | 367 | **`Quest:IsCommunicatorReceivedFromRec()`** (`FUN_140664620`): requires a matching `CommunicatorMessages.tbl` delivery row (`FUN_14043d1f0` / `FUN_14043d650`) before remote communicator turn-in is enabled `[code]`. |
| `0x040000` | 418 | **`Quest:IsAbleToAdvanceInRaid()`** (`FUN_140664670`): permits quest unit indicators (`FUN_140655100`, `FUN_1405a8e40`, `FUN_1405a92c0`) while the player is in a raid group (`(*(group + 8) & 2) != 0`) `[code]`. |
| `0x080000` | 132 | **Contract (`Quest:IsContract()` `FUN_140669ea0`)**: excluded from the 40-quest cap (`FUN_1405fc680`), excluded from `QuestLib.GetTrackedEpisodes` (`FUN_14074a270`), fires `ContractStateChanged` / `ContractObjectiveUpdated` / `ContractFloater` instead of `Quest*` events `[code]`. |
| `0x200000` | 88 | **`Quest:IgnoreProximityFilter()`** (`FUN_140669f90`): exempts quest from tracker distance/proximity culling `[code][lua]`. |
| `0x800000` | 219 | **`Quest:ShouldHideFromQuestLog()`** (`FUN_14066a250`): hidden from both `QuestTracker.lua` and `QuestLog.lua` (used for silent breadcrumb/tracking quests) `[code][lua]`. |

---

## 4. Tracker, Quest Log, Episodes, Map Regions, & Hint Arrows `[code][table][lua]`

### 4.1 Episodes (`Episode.tbl` & `EpisodeQuest.tbl`) `[code][table]`

- `Episode.tbl` (**723** rows) groups quests via `EpisodeQuest.tbl` (**3,991** links `{ episodeId, questId, orderIdx, flags }`). (The `Patch` data read on 2026-12-14 has 300 `Episode.tbl` rows and 1,497 `EpisodeQuest.tbl` rows; the counts above were not rechecked.) `(Episode.flags & 0x01) != 0` marks **World Story / Regional Story** episodes (`Episode:IsWorldStory()`), while `(flags & 0x04) != 0` marks Zone/Task sub-headers `[code][table]`.
- **Building the episodes** (`FUN_140723ce0`, from `FUN_14048bef0`, which creates the manager `DAT_140c665d8`, `FUN_140723a50`) `[code]`: one `CEpisode` (`FUN_140787970`, vtable `0x140b77ed0`) per `Episode.tbl` row, in a hash by ID (`mgr + 0x10..0x28`) and on the state-0 list (`mgr + 0x68`). Then for each `EpisodeQuest.tbl` row whose episode and quest exist, `FUN_1405532d0` adds the episode to the quest's set (`CQuest + 0x58`, a tree by episode ID; `CQuest + 0x68` is its count) and `FUN_140787bd0` puts the quest on the episode's list (`CEpisode + 0x28`, nodes `{ EpisodeQuest row, CQuest, distance }`), **before the first entry whose `orderIdx` is the same or higher** (an entry with no row counts as order 1). The episode's ID (vtable `+0x08`) is its row's `ID`.
- **Quests no row links** go to **episode 1**, not a synthetic episode 0: 0x035F (for each completed, inactive and active record) and 0x035C call `FUN_1407241f0` for a quest whose episode set is empty, which adds it to episode `1`'s list with no `EpisodeQuest` row (order 1) `[code]`.
- **Episode state** (vtable `+0xc0`, `0x140788b50`): each episode keeps a state per quest category (`CEpisode + 0x48`, keyed by `Quest2.questCategoryId` at `quest2 + 0x1a4`, `1` when that is 0). The episode's state is the highest category state other than 3, or `3` when every category is 3 (or there are none, as before the first recompute) `[code]`.
- **Recompute** (`FUN_140787d10`, per episode): every category state is reset to 0; then for each quest on the list, in order, with `s = FUN_1405fbc40(quest)`: `0` -> the category is not complete unless the quest is optional (`EpisodeQuest.flags & 0x01`); `1`, `2`, `4` -> same, and the category becomes at least 2; `3` -> the category becomes at least 2; `5`, `6`, `7` -> not complete unless optional, and at least 1. A category whose every required quest was `3` (or that has only optional quests) becomes 3. If the episode's state changed it fires `EpisodeStateChanged(id, oldState, newState)` (`iii`) `[code]`.
- **The state lists** (`FUN_140724340`, called by `FUN_140553410` for each of a quest's episodes in ID order at the end of every `FUN_1405fbdc0` state set): it reads the state, recomputes, and when the state changed removes the episode from the old state's list and appends it to the new one's: state 0 `mgr + 0x68`, 1 `mgr + 0x58`, **2 `mgr + 0x38`**, 3 `mgr + 0x48`. So the state-2 list holds the active episodes in the order they became active. `FUN_140724100` clears the lists at `+0x38`, `+0x48` and `+0x58` and recomputes every episode without relisting them (callers `0x1403b5f80`, `0x1403e3350`) `[code]`. `0x1403b5f80` is the [0x025E CharacterInitialize](../protocol/0x025E-CharacterInitialize.md) handler, so once logged in an episode the character has not touched holds its computed category states, not the empty 3: `MatchMaker.lua` counts the episodes reading complete for its zone progress. The other caller is not read.
- **`QuestLib.GetAllEpisodes(bShowCompleted, bShowUnstarted)`** (`FUN_140749e70`) `[code]`: the state-2 list, then the state-1 list, then (first argument truthy) the state-3 list, then (second argument truthy) each episode on the state-0 list for which vtable `+0x80` (`0x140787ce0`) with the faction from `world + 0x1bf0` (vtable `+0x18`) is non-zero: `Episode.tbl` `questHubIdDominion` (`+0x20`) for faction 166, `questHubIdExile` (`+0x1c`) for 167, else 0. Because `FUN_140724340` removes an episode only from its **old** state's list and a fresh episode reads state 3 (no categories) while sitting on the state-0 list, the state-0 list keeps every episode that has never been in state 0, and an episode can appear twice in the result.
- **Quest categories** `[code]`: the quest manager (`DAT_140c65b80`) holds a category object per `QuestCategory.tbl` row (list `mgr + 0x58`, map `mgr + 0x68`; object `+0x00` the row, `+0x10` all its episodes, `+0x20` the known ones). `FUN_140723ce0` adds each linked episode once to its quest's category (`FUN_14077d790`). When an episode's state for a category changes (`FUN_140787d10` -> `FUN_14077d8b0`) the episode is on the known list exactly while that state (vtable `+0xc8`, `0x140788be0`) is non-zero and the episode has a quest of the category with a state, not a contract (vtable `+0xa0`, `FUN_140788910`). `QuestLib.GetKnownCategories` (`FUN_14074a7e0`) lists the categories with a known episode; `Game.QuestCategory:GetEpisodes` (`FUN_14069f510`) the known episodes.
- **`QuestLib.GetTrackedEpisodes([bByDistance])`** (`FUN_14074a270`) `[code]`: for each episode on the state-2 list, in order, the first quest on its list (in its order) with `FUN_1405fbc40` state `1`, `2` or `4`, `Quest2.flags & 0x80000 == 0` (not a contract), and **either** an active entry whose flag word has the tracked bit (`entry + 0x44 & 0x02`), **or** an active entry whose deadline `entry + 0x48` is non-zero and later than the clock (`(int)(deadline - DAT_140c636a8) > 0`), **or** state `4`, puts the episode on the result. With a truthy argument (anything but nil and false) it first measures the episode's distance (vtable `+0xe0`, `FUN_1407887c0`: the nearest of its started quests' positions to the player) and, when the result is non-empty, sorts by it (`FUN_14074a9f0`). It returns a 1-based array of `Game.Episode` (`FUN_14072d5b0`).
- **The 10-second deadline**: a new active entry starts with flag word `2` (tracked) (`FUN_1405fbdc0`); `FUN_1406111a0` (new entry) and `FUN_140611310` (existing entry) set the entry's state and, when it changes to `1` (Accepted), set `entry + 0x48 = clock + 10000` and `entry + 0x4c = clock`. 0x035F then overwrites the flag word with the record's `flags` and sets `entry + 0x48 = 0` `[code]`.
- `Episode:GetTrackedQuests(bShowCallback)` (`FUN_14072e210`) returns quests in `EpisodeQuest` order whose state is **`Accepted (1)`, `Achieved (2)`, or `Botched (4)`** (plus `Mentioned (5)` callbacks if `bShowCallback` is true) and whose `Quest:IsTracked()` bit (`entry + 0x44 & 0x02`, synced via C2S [0x0364-QuestTrack.md](../protocol/0x0364-QuestTrack.md)) is set `[code]`.

### 4.2 `QuestTracker.lua` & `GetVisibleObjectiveData` Display Rules `[code][lua]`

1. **Quest Filtering & Ordering (`QuestTracker.lua`)** `[lua]`:
   - Calls `QuestLib.GetTrackedEpisodes()`, skips quests where `Quest:ShouldHideFromQuestLog()` (`0x800000`) is true, and groups rows into *World Story*, *Zone Story*, *Regional Story*, and *Tasks* (plus Imbuements / Challenges / Public Events).
   - Supports sorting by proximity (`Quest:GetDistance()`, unless `IgnoreProximityFilter` `0x200000`) or episode order.
   - Colour-codes quest titles/numbers by `Quest:GetColoredDifficulty()` con brackets (see [experience.md](experience.md) `§4.1`), except **`Botched (4)`** quests which render in bright red (`kstrRed`) with `"Click to retry"` `[lua]`.
2. **Objective Rows & Synthetic Turn-In Row (`FUN_1406652e0`)** `[code][lua]`:
   - `Quest:GetVisibleObjectiveData()` iterates `idx = 0 .. count` (note inclusive upper bound `count`!):
     - Indices `0 .. count-1` emit `{ nIndex = idx, strDescription, nNeeded, nCompleted, bIsReward = false, bIsRequired = !(flags & 0x20) }` for every objective passing `FUN_140550f70(quest, idx, 1)` (`!Hidden` and sequential stage unlocked) `[code]`.
     - Index **`idx == count`** emits the **synthetic turn-in row** (`bIsReward = true`, `bIsRequired = false`, `nCompleted = 0`, `nNeeded = 0`, description from `FUN_140550860`: `Quest2.localizedTextIdCompletionOverride`, else `"Talk to <Receiver>"`) iff `(Quest2.flags & 0x02) == 0` and every objective with a type and without `0x008` is visible by the same `FUN_140550f70(quest, idx, 1)`. A quest with no objectives emits only this row `[code]`.
     - With `QuestObjective.count > 1` and `(flags & 0x400) == 0`, `nNeeded = 100` and `nCompleted = FUN_140551630`; otherwise `FUN_140551840` and `FUN_1405515c0` (`§2.3`) `[code]`. For anything but a `Game.Quest` it returns the number `0` `[code]`.
     - The decompilation loses the name of the string field; `QuestTracker.lua`, `QuestLog.lua` and `ZoneMap.lua` read `strDescription` `[lua]`.
     - **The arguments** `[code]`: `quest` has the title as its name, `cash`, `giver0..`, `receiver0..` and one per reward (`choice..`, `given..`, `FUN_1404dc7f0`); `objective0..` count what the objective needs (`FUN_140551840`) and have the full text as their name, `questname`, `needed`, `completed` (`FUN_1406113b0`) and, by type, `creature` (2, 3, 9, 12, 18) or `item` (4, 32, 33).
     - **An objective's description** (`FUN_140551d40`) `[code]`: `localizedTextIdFull` (`obj + 0x14`) formatted with a blank argument, the player as `target`, the quest as `quest` (`FUN_1404dd130`), its objectives as `objective0..` (`FUN_1405518e0`) and this one as `objective` (`FUN_1404dd4c0`). No objective text of build 16042 names `quest` or `objective` `[table]`. With its last argument set (`Quest:GetObjectiveShortDescription`, `FUN_1406689f0`, which gives `""` for the turn-in's slot) the text is `localizedTextIdShort` (`+0x2c`) instead, and the turn-in's `localizedTextIdCompletedObjectiveShort`; nothing else changes. Without the text asked for, one by type with the name of `data` as its argument, which counts `QuestObjective.count` (`FUN_1404ddc40`); any other type gives an empty string:

       | `type` | Text | Name |
       |---|---|---|
       | `2` | `0x4c2` `Kill $^$1# ` | the creature |
       | `3` | `0x4c3` `Talk to $^$1n` | the creature |
       | `4` | `0x4c4` `Collect $^$1# ` | the item |
       | `8`, `16` | `0x4c2` | `TargetGroup.localizedTextIdDisplayString` (`+0x04`) |
       | `12` | `0x4230` `Use $^$1n` | the creature |
       | `17` | `0xad94` `Visit $^$1n` | the `WorldZone` |
       | `32` | `0x4c4` | the `VirtualItem` |
       | `33` | `0x4c4` | `TradeskillSchematic2.item2IdOutput`'s item |
       | `34` | `0x4c4` | none |
   - `Quest:IsQuestTimed()` (`FUN_140667ea0`) is `Quest2.maxTimeAllowedMS` (`+0x120`) `!= 0`; false for anything but a quest `[code]`.
   - `Quest:GetColoredDifficulty()` (`FUN_140665be0`) is the `LevelDifferentialAttribute` ID for `conLevel` against the player's level (`unit + 0x3c`, else `+0x38`), the computation `Episode:GetColoredDifficulty` does; nil without a player `[code]`.
   - `QuestTracker.lua` (`BuildObjectiveTitleString` / `DrawObjective`) renders:
     - When `queQuest:GetState() == QuestState_Achieved (2)`: shows the `bIsReward = true` turn-in row (with a clickable communicator icon if `IsCommunicatorReceived()` and available) and hides completed required objectives `[lua]`.
     - When `queQuest:GetState() == QuestState_Accepted (1)`: shows incomplete visible objectives (plus `(Optional)` tag when `not bIsRequired`). If `Quest:DisplayObjectiveProgressBar(nIndex)` (`FUN_1406691b0` -> `FUN_140553750 == 0`, i.e. `nNeeded > 1` and `(obj.flags & 0x400) == 0`) is true, draws a `0..100%` fill bar; otherwise prefixes discrete `(nCompleted/nNeeded)` when `nNeeded > 1` `[code][lua]`.
3. **On-Screen Floaters & Audio (`FUN_1405512f0`, `FUN_140551170`, `FUN_1405fb670`, `FUN_1405fb830`)** `[code]`:
   - `0x0361` always announces the objective, but for a `Hidden` (`0x008`) one; `0x035C` announces only a quest that fails (text `0x100b`) or is abandoned (`0x1008`). The text is the objective's short one.
   - Partial progress formats `"%s (%d%%)"` (bar mode) or `"%s (%d/%d)"` (discrete mode); plays sound `0x19` for collect types `{4, 32, 34}`. Objective completion formats `"%s (Completed)"` and plays sound `0x1b` (`type == 5`), `0x7a` (timed quest), or `0x1a` (default). The sounds are `SoundContext.tbl` rows. A quest's state plays none: `0x3f` to `0x42` and `0x176` there are tutorials ([tutorials.md](tutorials.md) §3) `[code]`.

### 4.3 Map Regions (`GetMapRegions`) & Hint Arrows (`ShowHintArrow`) `[code][table][lua]`

- **`Quest:GetMapRegions()` (`FUN_140669350`)** `[code]`: one flat 1-based array over `idx = 0 .. count`, empty for anything but a quest. It takes no objective and reads no quest direction, `0x012C` override or tracked unit:
  - The turn-in (`idx == count`), when the state is `Achieved (2)` and its row shows (`§4.2`): the locations of `FUN_14054f5e0`. That is `WorldLocation2IdReceiver` (`+0xe8`) if nonzero, then each nonzero `worldLocation2IdAltReceiver00..02` (`+0xec`) whose `prerequisiteIdAltReceiver00..02` (`+0xf8`) is 0 or passes for the player.
  - An objective of a quest with an active entry (`FUN_140552f50`) that is not complete (`FUN_1405510d0`) and is completable (`FUN_140553790`): its `worldLocationsIdIndicator00..03` (`+0x18`). Hidden (`0x008`) objectives count too.
  - Each location that passes `FUN_1403f8270` (current world and phase, [phasing.md](phasing.md) `§2.2`) and whose hex set (`FUN_140449b10`, [map-zones.md](map-zones.md) `§2.1`) is not empty gives `{ tRegions = { Vector2, .. }, tIndicator = Vector3, nWorldZoneId, nWorldId }`, the last two from the row's `+0x2c` and `+0x28`. The name `nWorldId` is taken from `ZoneMap.lua`, which reads it `[lua]`.
- **Quest directions** `[code][table]`: `QuestObjective.questDirectionId` (`+0x34`), `Quest2.questDirectionIdAltReceiver00..02` (`+0x104`) and `questDirectionIdCompletion` (`+0x190`) -> `QuestDirection.tbl` (1,255 rows) -> `QuestDirectionEntry.tbl` (2,520 rows), resolved as §11 says. §4.4 is what the distance makes of them.
- **`Quest:ShowHintArrow(iObjective)` (`FUN_140668e00` -> `FUN_140553890`)** `[code][lua]`; without an objective, or with a negative one, it is for wherever the quest leads (§4.4). 0x035C to Accepted, and 0x0361 for a quest still Accepted or now Achieved, call it so too when a console variable is on. The three (`0x140c4df40`, `0x140c4df80`, `0x140c4dfc0`) have no name and are off, so nothing turns them on:
  - Suppressed in worlds with `(World.flags & 0x10) != 0` (the row of `world + 0x48`, `FUN_14024acc0`).
  - If `state != Achieved (2)` and the target objective has **`type == 38` (`Work Order`)**, fires Lua event **`WorkOrderLocate(obj.data)`** instead of spawning a 3D arrow `[code]`.
    Without an objective asked for it is the quest's dynamic one (`quest + 0x98`) that is tested.
  - Otherwise the quest's arrow (`quest + 0x00`) is replaced, for a quest with an active entry and a controlled unit. An objective must be open and not complete (`FUN_140550c00`); it leads where 0x012C put it, else where its quest direction resolves (§4.4) `[code]`.
  - The arrow is `Destination_Arrow_01_BLU.m3` on the controlled unit when the player is at the `WorldLocation2` (`FUN_140485fa0`: within `maxVerticalDistance`, when it is not 0, and within `radius` over the ground), else `Explorer_Arrow_01_BLU.m3` toward it `[code]`.
  - **The explorer's arrow** plays its model's sequence 150 once (4.3 s), which is how long it shows. Every frame (`FUN_140486340`) it is put 1.2 m above the controlled unit's feet and a metre toward the place, its +Z that way, and with `ui.showHintArrowDistance` on (the default) `HintArrowDistanceUpdate` fires with the distance less the place's radius; as the arrow ends, with -1. **The destination's** is put where the unit stands and plays 150 there once (6.2 s) `[code][data]`.
  - Before that (`FUN_140487270`, vtable `+0x10`) its owner's callback decides: for an objective `FUN_140553da0`, for an Achieved quest's turn-in `FUN_140553fd0`. An objective that is done or no longer open, or a quest that is not Achieved any more, ends the arrow; a place that is another now gets a new explorer's arrow; at the place (`FUN_140485e90`) the destination's takes over, which has no callback. Without an objective asked for the callback has the first that has a way. One ended early (vtable `+0x08`) plays 165 `[code]`.

### 4.4 Where a Quest Leads (`Quest:GetDistance`, `FUN_14066a040`) `[code]`

`Quest:GetDistance()` is the distance in 3D from the player (`unit + 0x11e0`) to the `WorldLocation2` row the quest leads to, or the largest float when there is no player, the quest has no state, there is no such row or it is in another world. The row's radius and phase are not looked at. The episodes sort by the same places (`FUN_1407887c0`), without the test of the world.

**While the quest is Achieved (2)** (`FUN_14054f710`):
1. The candidates start with `WorldLocation2IdReceiver`, if any.
2. For each `worldLocation2IdAltReceiver00..02` that is not 0 and whose `prerequisiteIdAltReceiver` is 0 or passes: `questDirectionIdAltReceiver` is resolved (§11: not inactive, no goals passed, no candidates, no fallback). A place it gives is the answer at once; else the receiver becomes a candidate.
3. `questDirectionIdCompletion` is resolved with the candidates and the fallback.
4. If that gives nothing, the nearest candidate (`FUN_1403f7e50`).

**In any other state** (`FUN_140553bd0`), for a quest with an active entry: the first objective that is incomplete and completable and has an answer: the place 0x012C gave it (its object's `+0x38`, set by `FUN_1403b9620` only for a location in the world and phase), else its `questDirectionId` resolved with its counter as the goals passed, its four `worldLocationsIdIndicator` as candidates and the fallback.

A `questDirectionId` that is 0 or has no row stands for the manager's empty object (`FUN_140487750` with its last argument set), which has the fallback only: the exits of the player's zones first, then the nearest candidate.


---

## 5. Checklists `[code][table]`

### 5.1 Which Objective Types Are Checklists (`FUN_1405517a0`) `[code][table]`

`CQuest::IsObjectiveChecklist(obj_idx)` (`FUN_1405517a0`, exposed to Lua as `Quest:IsObjectiveChecklist`) returns `true` for **only** `[code]`:

1. **`type == 10` (`0x0a`)** — Generic / `TargetGroup` checklist (49 rows, 18 in Phase 1).
2. **`type == 13` (`0x0d`)** — Scan / spell `TargetGroup` checklist (6 rows, 1 in Phase 1).
3. **`type == 14` (`0x0e`)** — Interact / collect `TargetGroup` checklist (378 rows, 162 in Phase 1).
4. **`type == 18` (`0x12`)** — Talk-to-NPCs `TargetGroup` checklist (64 rows, 18 in Phase 1).
5. **`type == 27` (`0x1b`) or `type == 28` (`0x1c`)** — **only when** `PathSoldierActivate.tbl[obj.data].soldierActivateModeEnum` (`row + 0x10`; `FUN_140223380` looks the row up in the table whose descriptor, `0x140a6c0e8`, is named `PathSoldierActivate`) is **`1` or `2`** (`*(int*)(row + 0x10) - 1U < 2`) `[code][table]`.

`QuestObjectiveChecklistItem.tbl` (**1,026** rows: `ID`, `questObjectiveId`, `localizedTextId`) defines the ordered sub-item labels (`0 .. N-1`, up to 32 bits) displayed when expanding a checklist objective `[table]`.

### 5.2 Bitmask Wire Contract & Per-Unit Highlighting (`0x0361`, `0x0262`, `0x093B`, `0x0943`) `[code]`

- **Wire `count` is a 32-bit Bitmask `[code]`**:
  - For checklist objectives, `count` in S2C `0x035F` and `0x0361` (`tracker + 0x1c`) is **not** an integer counter — bit `k` (`1 << k`, `k in 0..31`) records whether sub-item `k` has been completed!
  - Tracker virtual slot `+0x48` (`FUN_140611430`) computes `nCompleted = popcount32(*(uint32 *)(tracker + 0x1c))` via SWAR popcount `FUN_140575a90`, which `FUN_1405515c0` returns whenever `IsObjectiveChecklist` is true `[code]`.
  - Example: for a 4-item checklist (`QuestObjective.count = 4`), completing item `2` (`0`-based) sends `0x0361` with `count = 0x04` (`0b0100`, `completed = 0`); completing all 4 items sends `count = 0x0F` (`0b1111`, `completed = 1`) `[code]`.
- **Per-Unit Checklist Bit Index (`unit + 0x35f8`) `[code]`**:
  - Every `CUnit` stores a signed 32-bit checklist / auxiliary reward index at `unit + 0x35f8` (`param_2[0x6bf]` as `uint32*` in `FUN_140550c50`), initialized to `-1` and set by **S2C [0x0262-RegisterWorldUnit.md](../protocol/0x0262-RegisterWorldUnit.md)** or live **S2C [0x093B-UnitAuxiliaryValueUpdate.md](../protocol/0x093B-UnitAuxiliaryValueUpdate.md)** (`reward_state_index`) `[code]`.
  - Both `FUN_140550c50` (`Unit:GetRewardInfo` / overhead icons) and the `CUnit` quest-target activation evaluator (`FUN_1405a8b30` -> `FUN_140551730` / `FUN_140611680`) check `TargetGroup[obj.data]` **and** verify `(tracker_bitmask & (1 << unit_checklist_idx)) == 0`. As soon as bit `k` is set in `0x0361`, the specific unit with `checklistIdx == k` immediately loses its quest indicator and interactability while remaining unvisited checklist units stay highlighted `[code]`.

---

## 6. Timed Quests, Timed Objectives, Failure (`Botched`), & Retry `[code][table][lua]`

### 6.1 Quest-Level vs. Objective-Level Timers `[code][table]`

- **Quest-Level Timer (`Quest2.maxTimeAllowedMS`, `quest2 + 0x120`)**: **22** quests total, **12** in Phase 1 (e.g. `Q4012`, `Q5204`, `Q6722`, `Q6944`, ranging from `45,000 ms` to `300,000 ms`) `[table]`.
  - Started when `ActiveQuestEntry` enters `Accepted (1)` (`FUN_1406111a0` / `FUN_140611310`): sets `entry + 0x4c` (`node + 0x74`) = `tick_ms` (`DAT_140c636a8`), and `entry + 0x48` (`pulseTime`) = `tick_ms + 10000` `[code]`.
  - Restored on login `0x035F QuestInit` (`FUN_1406118a0`): if `time_remaining_ms != 0 && maxTimeAllowedMS != 0`, reconstructs `start_ms = (tick_ms - maxTimeAllowedMS) + time_remaining_ms` `[code]`.
  - `Quest:GetQuestTimeRemaining()` (`FUN_140667f00` -> `FUN_140553630`) returns `maxTimeAllowedMS - (tick_ms - start_ms)` while `tick_ms - start_ms <= maxTimeAllowedMS`, else `0` `[code]`.
- **Objective-Level Timer (`QuestObjective.maxTimeAllowedMS`, `obj + 0x28`)**: **45** objectives total, **28** in Phase 1 (e.g. `Q6485` *Unstable Accelerite* `60,000 ms` `Type 17`) `[table]`.
  - Stored per objective at `entry + 0x50 + 4*idx` (`6 x uint32`).
  - On quest accept (`FUN_1406111a0`), `entry + 0x50 + 4*idx` is initialized to `tick_ms` **only** for objectives where `CanCompleteObjective` (`FUN_140553790`) is initially non-zero; sequential-locked (`0x02`) later-stage objectives start at `0` `[code]`.
  - **Sequential Unlock Start (`FUN_1405fb830`)**: whenever S2C `0x0361` completes objective `k`, the client loops over `j = k+1 .. count-1` and sets `entry + 0x50 + 4*j = tick_ms` for any newly completable objective whose start timestamp was `0` `[code]`.
  - Restored on `0x035F QuestInit` (`FUN_1406118a0`) via `(obj_time_remaining_ms[idx] - maxTimeAllowedMS) + tick_ms`, and read via `Quest:GetObjectiveTimeRemaining(idx)` (`FUN_140668040` -> `FUN_1405536c0`) `[code]`.

### 6.2 Timer Expiration, `Botched (4)`, & `0x0365 QuestRetry` `[code][lua]`

- **No Client-Side Auto-Failure `[code][lua]`**: When `GetQuestTimeRemaining()` or `GetObjectiveTimeRemaining()` reaches `0`, both C++ (`FUN_140553630` / `FUN_1405536c0`) and Lua (`QuestTracker.lua` 1-second `QuestTrackerTimer`) simply clamp the displayed clock at `0:00`. The client **never** transitions a quest to `Botched (4)` on its own `[code][lua]`.
- **Server-Authoritative Failure**: The server must run the authoritative timer (and any death/leash/failure condition) and send **S2C [0x035C-QuestState.md](../protocol/0x035C-QuestState.md)** with `state = 4` (`Botched`) `[code]`.
- **Client Handling of `state = 4 (Botched)` & Retry**:
  1. `FUN_1405fbdc0` raises tutorial `0x41`, removes the quest from active tree `mgr + 0x08`, inserts `state = 4` into inactive tree `mgr + 0x28`, displays the `"Quest Failed: %s"` floater (`FUN_140551170`), and fires `QuestStateChanged(quest, 4)` `[code]`.
  2. `QuestLib.GetTrackedEpisodes` (`FUN_14074a270`) and `Episode:GetTrackedQuests` (`FUN_14072e210`) explicitly retain `state == 4` quests in the Quest Tracker, where `QuestTracker.lua` renders the quest in red (`"Click to retry"`). Clicking retry (or clicking **Restart** in `QuestLog.lua` / re-accepting in dialog, item, or contract) enters the quest-accept path (`FUN_140556b20`, `FUN_14039c8a0`, `FUN_1406a3760`), which checks `FUN_1405fbc40 == 4` (`Botched`) and emits **C2S [0x0365-QuestRetry.md](../protocol/0x0365-QuestRetry.md) `{ quest_id }`** instead of `0x035B QuestAccept` `[code][lua]`.
  3. Server responds to `0x0365` (if retry is allowed without walking back to the giver, e.g. communicator/timed quests, or re-offers via communicator/giver) with `0x035C { state = 1 Accepted }` (resetting all objective counts and restarting `entry + 0x4c` / `entry + 0x50` timers on the client) `[code][unproven: server per-quest remote-retry eligibility]`.

---

## 7. Escorts in Phase 1 `[code][table][unproven]`

`QuestObjective.tbl` has **no dedicated "Escort" objective type** `[code][table]`. Across all **42 Phase-1 escort, follow, prisoner-delivery, and moving-defense quests**, escorts are authored out of standard objective types combined with server AI splines/follow behavior `[table]`:

1. **`Type 5` (Scripted Spline / Follow Escort — most common)**: NPC walks a waypoint spline or follows the player; server script sends `0x0361` when the NPC reaches the destination (`Q5101` *Escort Duty*, `Q6588` *Fair Trade*, `Q6878`, `Q4945`, `Q5014`, `Q9170`) `[table]`.
2. **`Type 12` (Interact `Creature2` to Start or Deliver)**: Player activates a captive/pack animal (`0x0356`) to begin or finish escorting (`Q4749` *Deliver the Supplies* — `Creature2 = 16629 'Pack Kurg'`; `Q7018` *Seizing the Saboteur* slot 2) `[table]`.
3. **`Type 3` (Talk `Creature2` at Destination)**: Follower accompanies the player (often via a server follower buff/pet); talking to the turn-in officer completes the step (`Q7018` slot 3) `[table]`.
4. **`Type 25` (`PublicEvent` Holdout / Wave Escort)**: Multi-wave defense while an NPC repairs or advances (`Q4909`, `Q6606`, `Q6648`, `Q6900`, `Q6995`, `Q7013`) `[table]`.
5. **Timed `Type 17` / `Type 22` Delivery**: Escort/carry before `maxTimeAllowedMS` expires (`Q6485` *Unstable Accelerite*, `60,000 ms`) `[table]`.
6. **Hidden Companion Objectives (`flags = 0x28` or `0xa8`)**: Several escorts attach hidden+optional objectives (`0x08 | 0x20`, plus `0x80` when unit overhead markers should still appear, e.g. `Q6588` `Creature2 = 31320 'Lifter'` with `flags = 0xa8`, `Q6878` hidden `Type 14` `'invis - updates checklist'`) so the client highlights escort-related entities without cluttering the Quest Tracker `[code][table]`.

**Client Tracking & Failure Contract for Escorts `[code][unproven]`:**
- To keep the Zone Map pin and Hint Arrow locked onto a moving escort NPC, the server updates coordinates via **S2C `0x012C QuestObjectiveLocationUpdate`** (`FUN_1405faee0`) and/or **S2C `0x0849 MapTrackedUnitUpdate`** `[code]`.
- Escort NPC HP, ambush wave spawns, player tether/leash distance, and failure-on-NPC-death are **100% server-side** `[unproven]`. If the escorted NPC dies or the player abandons range on the server, the server fails the quest via **S2C `0x035C { state = 4 Botched }`** `[code][unproven]`.

---

## 8. Communicator Calls & Their Triggers `[code][table][lua]`

### 8.1 `CommunicatorMessages.tbl` Schema & Population (`4,105` Rows) `[code][table]`

`CommunicatorMessages.tbl` (**4,105** rows) drives both Datachron quest calls (`questIdDelivered != 0`: **1,210** rows) and NPC portrait VO / lore "spam" messages (`questIdDelivered == 0`: **2,895** rows) `[code][table]`:

| Offset | Column | Type | Client Evaluator (`FUN_14043d3d0`, `FUN_14043bf30`, `FUN_14043c1a0`) |
|---:|---|---|---|
| `+0x00` | `ID` | `u32` | Message ID (sent on wire in S2C `0x0757`, chained by `communicatorMessagesIdNext`). |
| `+0x04` | `localizedTextIdMessage` | `u32` | Portrait/Datachron speech text (`LocalizedText.tbl`). |
| `+0x08` | `delay` | `u32` | Delay in **milliseconds** queued in `DAT_140c7cd28` (`FUN_14043bd20`, ticked by `FUN_14043b1b0`) before the call fires (`>0` on 1,148 rows) `[code][table]`. |
| `+0x0c` | `flags` | `u32` | **`0x01` = Server-Triggered Only** (2,031 rows; the client auto-scan never sees these rows — 2,074 rows have the flag clear — because `FUN_14043add0` leaves them out of its scan indexes, while `FUN_14043d3d0` itself does not read `flags`; whereas S2C `0x0757` handler `FUN_14043b7b0` requires `(flags & 0x01) != 0`!). **`0x02` = Repeatable Spam** (420 rows; bypasses per-session seen-spam set `DAT_140c7cc88`). **`0x04`** (31 rows): not read on the call path; the `bPriority` argument of `Communicator_ShowSpamMsg` is the call record's `+0x3c`, which `FUN_14043cc10` sets to `0` for every row (only the NPC speech path `FUN_14043ba60` sets it to `1`) `[code][table][unproven: meaning of 0x04]`. |
| `+0x10` | `creatureId` | `u32` | Caller `Creature2.tbl` ID (portrait model, name, and quest giver/receiver validation). |
| `+0x14` | `worldId` | `u32` | Required current `World.tbl` map ID (`0` = any) `[code]`. |
| `+0x18` | `worldZoneId` | `u32` | Required `WorldZone.tbl` ID (`0` = any; `FUN_14043d7e0` walks the `parentZoneId` chain so subzones match parent zone triggers!) `[code]`. |
| `+0x1c..0x20` | `minLevel`, `maxLevel` | `u32` | Player `baseLevel` bounds (`0` = unbounded) `[code]`. |
| `+0x24..0x2c` | `quest00..02` | `u32[3]` | Up to 3 condition `Quest2.tbl` IDs (`0` = unused) `[code]`. |
| `+0x30..0x38` | `state00..02` | `u32[3]` | Required state code (`0..19`) for each corresponding `quest00..02` (see `§8.2`) `[code]`. |
| `+0x3c..0x44` | `factionId`, `raceId`, `classId` | `u32[3]` | Player faction/race/class filters (`0` = any; `factionId = 2` also means Both) `[code]`. |
| `+0x48..0x50` | `factionIdReputation`, `reputationMin`, `reputationMax` | `u32[3]` | Reputation range filter (`0` = any) `[code]`. |
| `+0x54` | `questIdDelivered` | `u32` | `0` = Spam/VO message; non-zero = `Quest2.tbl` offered or turned in by this call `[code]`. |
| `+0x58` | `prerequisiteId` | `u32` | `Prerequisite.tbl` ID (`0` = none) `[code]`. |
| `+0x5c` | `displayDuration` | `u32` | Spam display time in **milliseconds**; `CommunicatorLib.GetMessageLayoutForSpam` returns it as `fDuration` = value * 0.001, falling back to `GameFormula 486` `dataint0` when `0` (`FUN_140757670`) `[code][table]`. |
| `+0x60` | `communicatorMessagesIdNext` | `u32` | Chained follow-up `CommunicatorMessages.tbl` ID (251 rows), queued automatically via `CommunicatorLib.QueueNextCall(idMsg)` (`FUN_14043be50`) when VO finishes (`Communicator_SpamVOEnded`) `[code][lua]`. |
| `+0x64` | `communicatorPortraitPlacementEnum` | `u32` | `ePortraitPlacement` of `GetMessageLayoutForSpam` / `GetMessageLayoutForQuest` (`FUN_140757670`, `FUN_1407575a0`) `[code][table]`. |
| `+0x68` | `communicatorOverlayEnum` | `u32` | `eOverlay` of the same layout tables `[code][table]`. |
| `+0x6c` | `communicatorBackgroundEnum` | `u32` | `eBackground` of the same layout tables `[code][table]`. |

### 8.2 Client Auto-Trigger Hooks & `state00..02` (`0..19`) Codes `[code]`

The client automatically runs `FUN_14043d3d0` across candidate `(flags & 0x01) == 0` rows on **five local events** `[code]`. `FUN_14043add0` builds the indexes at load: every row **without** flag 1 is listed under its `worldZoneId` (`DAT_140c7ccb0`), `minLevel` (`DAT_140c7ccd0`), `factionIdReputation` (`DAT_140c7ccf0`) and each of `quest00..02` (`DAT_140c7cd10`); every row with a non-zero `questIdDelivered`, flag 1 or not, is listed under it (`DAT_140c7cd30`, the list the world-ready scan `FUN_14043aff0` walks). The scan `FUN_14043b4e0(mgr, key, index, filter)` looks the key up and, for each listed row, needs the filter's slot 0 to return non-zero, the scan-enabled flag `DAT_140c7cd60` to be set and `FUN_14043d3d0 == 0`; it then schedules a row with a `delay` (`FUN_14043bd20`) or builds and shows it (`FUN_14043cc10`, `FUN_14043bf30`). The filter of the zone and level hooks (vtable `0x140b66f70`, slot 0 `FUN_14001d310`) returns 1.
1. **Quest state change** (`FUN_1405fb670`, S2C `0x035C`; prunes the pending calls with `FUN_14043c490` first).
2. **Quest objective progress** (`FUN_1405fb830`, S2C `0x0361`).
3. **WorldZone change** (`FUN_14043b3f0`): the zone, then each ancestor `WorldZone.tbl` ID, looked up in `DAT_140c7ccb0`.
4. **Unit level change** (`FUN_14045edd0` -> `FUN_14043b4e0` with key `unit + 0x38`, the new level, in `DAT_140c7ccd0`): only rows whose `minLevel` **equals** the new level are offered.
5. **Reputation change** (`FUN_1403cae70`): the faction ID in `DAT_140c7ccf0`, with its own filter (vtable `0x140b66f78`, holding the old value) `[unproven: what the filter compares]`.

`FUN_14043d3d0(mgr, row)` returns `0` when the row may play, else the first failing check's code: `1` no row; `2` `worldId` not the current world; `3` `worldZoneId` not the current zone or an ancestor (`FUN_14043d7e0`); `4` no player; `5` `classId`; `6` `raceId`; `7` `factionId`; `8` the reputation of `factionIdReputation` outside `[reputationMin, reputationMax]` (`0` = open) or no such faction; `10` (`0xa`) above `maxLevel`; `9` below `minLevel`; `0xb` a `quest00..02` / `state00..02` pair fails (`FUN_14043d870`); `0xc` `prerequisiteId` fails; `0xd` a row with a `delay` and a `questIdDelivered` that already waits in the delayed list `DAT_140c7cd58`; else the delivery check `FUN_14043d650(mgr, questIdDelivered, creatureId, 0)` (`0` for no quest; `0xe` inactive-tree gate, `0xf`..`0x11` receiver checks, `0x12` / `0x13` giver checks, §8.3). It does **not** read `flags`.

The scan-enabled flag `DAT_140c7cd60` and the world-ready flag `DAT_140c7cd64` are cleared together (one 8-byte store at `0x14043afc8` / `0x14043afda`) by the manager reset `FUN_14043af30`, which the world object's destructor `FUN_1403e3350` calls. `[unproven: whether the world object is destroyed on relog or on a world change]`.

Meanwhile, the server triggers `(flags & 0x01) != 0` rows via **S2C [0x0757-CommunicatorMessage.md](../protocol/0x0757-CommunicatorMessage.md)** (`FUN_14043b7b0`), or pushes an arbitrary `(quest_id, creature_id, localized_text_id)` call via **S2C [0x073A-CommunicatorText.md](../protocol/0x073A-CommunicatorText.md)** (`FUN_14043b880`) `[code]`.

`FUN_14043d870(quest_id, state_code)` evaluates `state00..02` as follows (normalizing inactive states `5 Mentioned`, `6 Abandoned`, `7 Ignored` to `0`) `[code]`:

| `state00..02` | Meaning in `FUN_14043d870` `[code]` |
|---:|---|
| `0` | Quest is unaccepted/inactive (`Unknown=0`, `Mentioned=5`, `Abandoned=6`, or `Ignored=7`). |
| `1` | Quest is `Accepted (1)`. |
| `2` | Quest is `Achieved (2)`. |
| `3` | Quest is `Completed (3)`. |
| `4` | Quest is `Botched (4)`. |
| **`5 .. 10`** | Quest is active **and** Objective `(state_code - 5)` (`0 .. 5`) **is completed** (`FUN_1405510d0 != 0`). |
| `11` (`0x0b`) | Quest is available to accept: `state in {0, 4}`, or (`state == 3` and `(Quest2.flags & 0x20) != 0` repeatable). |
| `12` (`0x0c`) | Quest is in progress: `state in {1, 2}` (`Accepted` or `Achieved`). |
| `13` (`0x0d`) | Quest is `Achieved (2)` or `Completed (3)`. |
| **`14 .. 19`** (`0x0e..0x13`) | Quest is active **and** Objective `(state_code - 14)` (`0 .. 5`) **is NOT completed** (`FUN_1405510d0 == 0`). |

### 8.3 Delivery Validation, `0x0360 QuestMentioned`, & Remote Turn-In (`GameFormula 562`) `[code][table][lua]`

When `questIdDelivered != 0`, `FUN_14043d650(creatureId, questId)` enforces `[code]`:
- **If quest is active (`Accepted`/`Achieved`)**: requires `(Quest2.flags & 0x10000) != 0` (`IsCommunicatorReceivedFromRec`), `creatureId` in the quest's **receiver** list (`CQuest + 0x88`), and `state == Achieved (2)` (`state != 1`).
- **If quest is inactive**: requires `creatureId` in the quest's **giver** list (`CQuest + 0x78`), `(Quest2.flags & 0x04) != 0`, and `FUN_140552550(quest, 0xfffffdff) == 0`.

**In-world drop of an already-mentioned quest (`0x14043bfd7`)** `[code][unproven: server consequence]`: `FUN_14043bf30` (the immediate-row path of the [0x0757](../protocol/0x0757-CommunicatorMessage.md) handler `FUN_14043b7b0`, called with `this = 0x140c7cc70`) first calls `FUN_140552fd0(quest)`, which is `1` when the delivered quest is in the **inactive tree** (`CQuestManager + 0x28`: `Botched 4`, `Mentioned 5`, `Abandoned 6`, `Ignored 7`). At `0x14043bfd7` it compares `[this + 0xf4]` (`0x140c7cd64`, set to `1` by `FUN_14043aff0` at `0x14043b192`; `FUN_14043aff0` is called from `FUN_1403e8000`, the world-ready check that sends the client's `0x00F2`, and the only other write is the manager reset `FUN_14043af30`, which clears it from the world object's destructor `FUN_1403e3350` (§8.2): it is set at the first world load and stays set until the world object is destroyed `[unproven: whether that happens on camp, relog or a world change]`) with zero; when the quest is inactive **and** the flag is set it jumps to the epilogue `0x14043c18b`: no `FUN_14043c1a0`, no ring, no `Communicator_ShowQuestMsg`, no `0x0360`, nothing logged. (With the flag clear, an inactive quest instead needs `FUN_14054f3a0(quest) != 0`, which is "in the inactive tree and its state is not `7 Ignored`": until that first `0x00F2`, every remembered call that is not `Ignored` rings again, through the auto-scan's zone change while the client loads.) An `Unknown (0)` quest is not in the tree and continues to the delivery checks above.
- Consequence for the server: a quest that a communicator row delivers (`questIdDelivered`, `NEEDS_MENTION 0x400` quests such as Q4526 / CM 2082, Q5860 / CM 2596) must still be **`Unknown`** on the client when its `0x0757` arrives in world. Mentioning it first (`0x035C state 5`, or `5` in the login/`QuestResync` inactive list) silently cancels the call. The call's own C2S `0x0360` is what makes it `Mentioned`; a server-side mention belongs only after a call that went unanswered (stock client, na-rig69b: the 2.5 s post-`QuestResync` CM 2082 to a Mentioned Q4526 left `Datachron.strCurrentState = NoCalls`).
- Consequence at login (#395, stock client, 2026-12-07): the first login of a client process rings each remembered (`Mentioned`) call whose `CommunicatorMessages` row still holds, and an unanswered ring ends as the Datachron's red "Missed Call" (`Communicator_EndIncoming` with a non-empty `Quest.GetCallbackList`). Without a quest log at that point a quest is `Unknown` and rings as well, so the log has to reach the client before its zone scan to make any difference. A player silences a call for good with Deny / `Quest:ToggleIgnored` (`0x035E`, state `7`). A server keeps a call the player cannot take silent by telling it `Ignored` in `0x035F` (the client then neither rings it nor lists it: `Datachron:BuildCallbackList` keeps `Mentioned` quests only).

When the call fires (`FUN_14043c1a0`) `[code][lua]`:
1. If the delivered quest was `Unknown (0)`, the client sets its local state to **`5 (Mentioned)`** (`FUN_1405fbdc0`) **and immediately sends C2S [0x0360-QuestMentioned.md](../protocol/0x0360-QuestMentioned.md) `{ quest_id, mentioned = 1 }`** (`FUN_1405fca00`) so the server records the callback state `[code]`.
2. Plays incoming call sound `0x3e`, fires `Communicator_ShowQuestMsg(idMsg, creatureId, quest, strText)` and `Communicator_UpdateCallback`, and, unless the communicator dialog is open, starts a **15 s** incoming-call ring timer (`FUN_14043bf30` stores `15.0f` (`0x41700000`) in `DAT_140c7cd6c`; `FUN_14043b1b0`, called from the world tick `FUN_1403e85d0` with the frame time, counts it down, plays ringing sound `0x38` each time it crosses a multiple of 5 unless `DAT_140c7cd70` is set, and on expiry fires `Communicator_EndIncoming` + sound `0x92`) `[code]`. The frame time is taken to be in seconds `[unproven]`.
3. Clicking the Datachron button (`CommunicatorLib.CallContact(quest)` `FUN_140757950` / `CallbackLastContact` `FUN_140757980` -> `FUN_14043c700`) opens a **local communicator dialog** (`FUN_140554580`, playing visual effect **`GameFormula.tbl` ID `562` / `0x232` = `14936`**) **without** sending C2S `0x0356 Interact`. Accepting sends `0x035B QuestAccept`; completing sends `0x035D QuestComplete` with **`by_communicator = 1`** `[code][table]`.
   What it opens on (`FUN_14043c700`, nothing for a dead player) `[code]`: without a quest, the oldest pending call while one rings (`DAT_140c7cd6c > 0`); else the first Achieved quest, by id, with `Quest2.flags` `0x8` or `0x10000`; else the oldest pending call even though it no longer rings. With a quest: an Achieved one goes to its first receiver the player's faction object is not hostile to (vtable `+0x30`), and with `0x10000` it also needs a row that delivers it (`DAT_140c7cd38`) and to pass `FUN_14043d650` (`FUN_14043d1f0` with its last argument 0, which does not look at the row's own conditions); any other must be in the inactive tree and goes to its first such giver, if `FUN_14043d650` lets it.
   A pending call goes when 0x035C changes its quest's state (`FUN_14043c490`; not for Mentioned to Mentioned): it is taken off the list, with state 0, 4 or 6 the spam of the rows under the quest is forgotten too, so that it may play again, and `Communicator_UpdateCallback(bPending, false)` (`"bb"`) fires with whether any call is left. Then come the check of the callbacks (`FUN_1405fccb0`, [0x0360](../protocol/0x0360-QuestMentioned.md)), the rows under the quest, the open dialog and last `QuestStateChanged`.
4. Missed or ignored offer calls remain accessible in `Quest:GetCallbackList(bShowOutleveled)` (`FUN_140664880`, backed by `mgr + 0x48`, which `FUN_1405fbdc0` fills with the quests that go to states 4 to 7 and have `Quest2.flags & 0x04` and empties for states 0 to 3, hiding quests with `conLevel < effectiveLevel - 10` unless `bShowOutleveled` is true) `[code]`.

---

## 9. Quest-Share & Abandon `[code][table][lua]`

### 9.1 Group Quest-Share (`0x045F` -> `0x0363` -> `0x045E` -> `0x0461`) `[code][table][lua]`

1. **Client `Quest:CanShare()` (`FUN_140668470`)** returns `true` iff all three hold `[code][table]`:
   - Player is in a group (`*(uint64 *)(world + 0x6c50) != 0`).
   - `Quest2.questShareEnum != 0` (`quest2 + 0x128`: `0` = Not shareable on 2,066 rows; `1` = Shareable on 3,120 rows; `4` on 7 rows; `6` on 1 row).
   - Local quest `state` (`FUN_1405fbc40`) is **`1` (`Accepted`), `2` (`Achieved`), or `3` (`Completed`)** *(note: `WildStar64.exe` allows sharing a just-completed quest with party members if `CanShare` is invoked from a retained handle!)* `[code]`.
2. **Share Request & 10-Second Recipient Prompt** `[code][lua]`:
   - Sharer calls `Quest:Share()` (`FUN_140668520`) -> sends **C2S [0x045F-QuestShare.md](../protocol/0x045F-QuestShare.md) `{ quest_id }`**.
   - Server validates group membership, range, and per-member eligibility, then sends eligible party members **S2C [0x0363-QuestShareOffer.md](../protocol/0x0363-QuestShareOffer.md) `{ sharer_unit_id, quest_id }`** -> fires `Dialog_QuestShare(unit, quest)`, displayed for **`10,000 ms`** (`kQuestShareAcceptTimeoutMs`) `[code][lua]`.
   - Recipient calls `Quest:AcceptShare()` (`FUN_1406683d0`) or `Quest:RejectShare()` (`FUN_140668420`) -> sends **C2S [0x045E-QuestShareResponse.md](../protocol/0x045E-QuestShareResponse.md) `{ quest_id = 0, accepted = 1/0 }`**. **Critical server requirement**: the client **always writes `quest_id = 0`** in `0x045E`, so the server MUST track the pending shared `quest_id` (and sharer) per recipient and time it out after ~10s `[code]`!
3. **Share Outcome Messages (`0x0461 QuestShareResult`)** `[code][table]`:
   - On accept, the server grants the quest via S2C `0x035C { state = 1 Accepted }` and sends **S2C [0x0461-QuestShareResult.md](../protocol/0x0461-QuestShareResult.md) `{ quest_id, kind, code, unit_id }`** to print localized System chat feedback (`FUN_140603610` -> `FUN_14079fc20`, binding `unit_id` as `$1n`/`$1p` and `quest_id` as `$2n` quest link).
   - The three RB-trees initialized by `FUN_14079f070` (`kind = 1`: to sharer about target `unit_id`), `FUN_14079f6f0` (`kind = 2`: to recipient about sharer `unit_id`), and `FUN_14079f9c0` (`kind = 3`: direct/auto-share to recipient) contain the following exact `(code -> LocalizedText.tbl)` mappings `[code][table]`:

| `kind` | `code` | `LocalizedText` ID | English Format String (`en-US.bin`) |
|---:|---:|---:|---|
| **`1`** (Sharer view) | `3` | `99852` (`0x1860c`) | `"$1n cannot accept the quest (character level is too low)."` |
| **`1`** (Sharer view) | `7, 8, 11, 12` | `99853` (`0x1860d`) | `"$1n does not meet the prerequisites for that quest."` |
| **`1`** (Sharer view) | `19` (`0x13`) | `99904` (`0x18640`) | `"$1n is waiting on another shared quest"` |
| **`1`** (Sharer view) | `20` (`0x14`) | `100597` (`0x188f5`) | `"You are not in a group."` |
| **`1`** (Sharer view) | `23` (`0x17`) | `99851` (`0x1860b`) | `"$1n is already on that quest."` |
| **`1`** (Sharer view) | `24` (`0x18`) | `99854` (`0x1860e`) | `"$1n has completed that quest."` |
| **`1`** (Sharer view) | `25` (`0x19`) | `100621` (`0x1890d`) | `"That quest cannot be shared."` |
| **`1`** (Sharer view) | `26` (`0x1a`) | `99905` (`0x18641`) | `"$1n was offered the quest $2n."` |
| **`1`** (Sharer view) | `27` (`0x1b`) | `99890` (`0x18632`) | `"$1n rejects your quest."` |
| **`1`** (Sharer view) | `28` (`0x1c`) | `99849` (`0x18609`) | `"$1n accepts your quest."` |
| **`1`** (Sharer view) | `30` (`0x1e`) | `99850` (`0x1860a`) | `"$1p Quest Log is full."` |
| **`1`** (Sharer view) | `31` (`0x1f`) | `308780` (`0x4b62c`) | `"$1n is too far away to receive the quest."` |
| **`2`** (Recipient view) | `3` | `99857` (`0x18611`) | `"Your character level is too low to accept $1p quest."` |
| **`2`** (Recipient view) | `12` (`0x0c`) | `99858` (`0x18612`) | `"You do not meet the prerequisites for $1p quest."` |
| **`2`** (Recipient view) | `20` (`0x14`) | `100597` (`0x188f5`) | `"You are not in a group."` |
| **`2`** (Recipient view) | `27` (`0x1b`) | `99908` (`0x18644`) | `"You reject $1p quest."` |
| **`2`** (Recipient view) | `28` (`0x1c`) | `99855` (`0x1860f`) | `"You accept $1p quest."` |
| **`2`** (Recipient view) | `30` (`0x1e`) | `99856` (`0x18610`) | `"You cannot accept $1p quest (Quest Log is full)."` |
| **`3`** (Auto-share view) | `0` | `99855` (`0x1860f`) | `"You accept $1p quest."` |
| **`3`** (Auto-share view) | `3` | `99857` (`0x18611`) | `"Your character level is too low to accept $1p quest."` |
| **`3`** (Auto-share view) | `12` (`0x0c`) | `99858` (`0x18612`) | `"You do not meet the prerequisites for $1p quest."` |
| **`3`** (Auto-share view) | `20` (`0x14`) | `100597` (`0x188f5`) | `"You are not in a group."` |
| **`3`** (Auto-share view) | `25` (`0x19`) | `100621` (`0x1890d`) | `"That quest cannot be shared."` |

*(Notice that codes `3`, `7`, `8`, `11`, `12` match the exact failure return codes of `FUN_140552550` in `§1.3` `[code]`!)*

### 9.2 Abandon (`0x035A`) & Callback Ignore (`0x035E`) `[code][lua]`

- **`Quest:CanAbandon()` (`FUN_140665060` -> `FUN_140552930`)** `[code]`:
  - Requires `state in {1 Accepted, 2 Achieved, 4 Botched}` (`((state - 1U) & 0xfffffffc) == 0 && state != 3`).
  - **If `state == 4 (Botched)`**: **always returns `true`**, overriding both `0x4000` and `0x8000` so players can never be soft-locked on a failed quest `[code]`.
  - **If `state in {1, 2}`**: returns `false` if `(Quest2.flags & 0x4000) != 0`, and returns `false` if `state == 2 (Achieved)` and `(Quest2.flags & 0x8000) != 0`; otherwise `true` `[code]`.
- **`Quest:Abandon()` (`FUN_140665210`)**: sends **C2S [0x035A-QuestAbandon.md](../protocol/0x035A-QuestAbandon.md) `{ quest_id }`**. The server removes quest-bound items/followers, resets progress, and replies with **S2C `0x035C { state = 6 Abandoned }`** (sound `0x40`, moved from `+0x08` to `+0x28`, and added to `+0x48` callback list if `Quest2.flags & 0x04`) `[code]`.
- **`QuestLib.AbandonAllPvPQuests()` (`FUN_14074a960` -> `FUN_1405fd320`)**: iterates active quests where `Quest2.type == 3` (`PvP`), `state != 2 (Achieved)`, and `CanAbandon() != 0`, sending `0x035A` for each `[code]`.
- **`Quest:ToggleIgnoredQuest()` (`FUN_140664ea0` -> `FUN_1405fcad0`)**: for communicator-callback quests (`Quest2.flags & 0x04`), sends **C2S [0x035E-QuestIgnore.md](../protocol/0x035E-QuestIgnore.md) `{ quest_id, ignore }`** -> server updates state between `7 (Ignored)` and `5 (Mentioned)` / `6 (Abandoned)` via `0x035C` `[code]`.

---

## 10. Provenance Summary & Server-Only (`[unproven]`) Boundary

### Proven from Client (`[code]` / `[table]` / `[lua]`)
- Complete `QuestState` (`0..7`) container architecture, dynamic `Achieved (2)` calculation, `GameFormula 655` (`40`) non-contract active cap, and all 16 checks in `FUN_140552550`.
- All 40 non-zero `QuestObjective.type` values (32 Phase-1 + 8 non-Phase-1), their `.tbl` joins, unit-indicator rules (`FUN_140550c50` + `targetGroupIdRewardPane`), fallback strings (`FUN_140551d40`), `$objective` tokens (`FUN_1404dd4c0`), virtual item synthesis (`FUN_1405fcd70`), and `WorkOrderLocate` (`Type 38`).
- The exact `0..1000` per-mille wire scaling rule for multi-kill Types `{2, 8, 15, 16, 46}` without `flags & 0x200` vs. discrete counts (`FUN_140551840`, `FUN_1405515c0`, `FUN_140551630`, `FUN_1406652e0`).
- All client-read `QuestObjective.flags` (`0x001..0x800`, including sequential `0x00/0x01/0x02/0x03` truth table and `0x080` hidden-unit-indicator opt-in) and `Quest2.flags` (`0x000002..0x800000`).
- Checklist objective types (`10, 13, 14, 18` + `27/28` modes `1..2`), 32-bit bitmask popcount in `0x0361`/`0x035F`, and `unit + 0x35f8` per-unit bit masking.
- Client timer countdown/resume/sequential-unlock math (`entry + 0x4c`, `entry + 0x50 + 4*i`), `0:00` clamp without local auto-fail, `Botched (4)` tracker retention, and `0x0365` retry flow.
- `CommunicatorMessages.tbl` client-auto (`!(flags & 1)`) vs server-only (`flags & 1` via `0x0757`) split, `state00..02` (`0..19`) evaluator, `0x0360 QuestMentioned` auto-send, `GameFormula 562` (`14936`), and remote `by_communicator = 1` turn-in.
- `Quest:CanShare`, `0x045E` hardcoded `quest_id = 0`, all 23 `(kind, code) -> LocalizedText` mappings for `0x0461 QuestShareResult`, and `Quest:CanAbandon`.

### Unproven / Server-Only (`[unproven]`)
1. **Per-mob kill-credit weights for per-mille (`0..1000`) kill objectives**: when `QuestObjective.type in {2, 8, 15, 16, 46}` has `count > 1` and `(flags & 0x200) == 0`, the default baseline increment per normal mob is `round(1000 / QuestObjective.count)`, but exact per-creature elite/minion weight overrides (if any) live on the server `[unproven]`.
2. **Party / raid kill & interact credit-sharing radius and rules**, and exact server semantics of `QuestObjective.flags` bits `0x004`, `0x010`, and `0x040` `[unproven]`.
3. **Server-only `data` IDs on scripted/volume objectives** (`Type 5` when `data != 0`, `Type 22` trigger volume geometries, and `Type 11` server spell/event hooks) `[unproven]`.
4. **Escort AI splines, ambush spawns, leash radii, and `questShareEnum` values `1` vs `4` vs `6` server distance/auto-share rules** (e.g. what distance triggers `0x0461` `kind=1, code=31` `"too far away"`, and when `kind=3` auto-share is used) `[unproven]`.

## 11. The Quest Direction Manager (`DAT_140c65928`) `[code][table]`

Where a `questDirectionId` points the map and the hint arrow. Quests, challenges, public events, datacubes and path missions all hold such ids; path missions resolve them through `FUN_14056cff0`.

**Build (`FUN_1404873e0` -> `FUN_140487570`, at startup).** A map keyed by `QuestDirection.tbl` `ID`. Key 0 is inserted first, holding an empty object (no row). Each row's object (`FUN_140487c50`) is `{ row, vector<entry*> }`. The entries are `questDirectionEntryId00..15` in column order, up to the first id `QuestDirectionEntry.tbl` lacks. Each entry (`FUN_140487800`) is `{ +0x08 set<zone>, +0x10 set size, +0x20 QuestDirectionEntry row }`. The set holds the entry's `worldZoneId` and every zone below it in the world's zone tree; it is empty when the zone has no node. The zone tree (`world + 0x7158`, map at `+0x7160`) is built by `FUN_1403fc4a0` from every `WorldZone.tbl` row. Each node is `{ +0x08 row, +0x10 parent node, +0x18 children }`, linked under the node of its `parentZoneId`.

Row offsets:
- `QuestDirection`: `+0x04` `questDirectionFlags`, `+0x08..+0x44` the entry ids, `+0x48` `worldZoneIdExcludedZone`.
- `QuestDirectionEntry`: `+0x04` `worldLocation2Id`, `+0x08` `worldLocation2IdInactive`, `+0x0c` `worldZoneId`, `+0x10` `questDirectionEntryFlags`, `+0x14` `questDirectionFactionEnum`.
- `WorldZone`: `+0x18` `worldLocation2IdExit`, `+0x1c` `flags`.

**Lookup (`FUN_14056cff0(mission, id, candidates, count, &exit)`).** Finds the id's object, or returns 0 when the map has no such key. It then calls `FUN_140487e40(object, progress, candidates, count, inactive, no_fallback = 0, &exit)`. Here `progress` is the mission record's progress (vtable `+0x40`), and `inactive` is true unless the mission's state (vtable `+0xd0`) is 3.

**`FUN_140487e40`.** It first clears `exit`. If the object has a row:
1. **Excluded zone.** If `+0x48` is nonzero and is `world + 0x7150` or a zone above it (`FUN_1403c9450`, which walks `parentZoneId`), the result is the nearest candidate (`FUN_1403f7e50`), or 0 without the player (`world + 0x78`). Nothing else runs.
2. **Route or goals.** If flags bit 0 is clear, run the route (`FUN_140487f50`); if set, run the goals (`FUN_1404880f0`). A nonzero result is returned.
3. **Fallback.** If there is no row, or step 2 gave 0, and `no_fallback` is 0, run the fallback (`FUN_1404883b0`).

**Shared rules for route and goals.** Both need the player's unit (`world + 0x6490`).
- An entry counts only if `questDirectionFactionEnum` passes (`FUN_140487bc0`): 0 any faction, 1 the Exile (167), 2 the Dominion (166), anything else none. The faction is from `world + 0x1bf0`.
- An entry gives `+0x04`, or `+0x08` when `inactive`.
- **Next holds the player:** there is a next entry, its flags bit 0 is clear, and the player (`+0x11e0`) is strictly inside its `worldLocation2Id`'s radius (`FUN_140487b40`, squared distances).

**Route (`FUN_140487f50`).** The player's zone is `unit + 0x17e8`. It returns the first entry that:
- has an empty zone set, or
- whose set holds the player's zone (`FUN_140487390`), or
- whose next entry holds the player.

Exception: when the last entry has an empty set and the player's zone (`world + 0x74ec`, `FUN_14043ed60`) has a `worldLocation2IdExit` with a row (`FUN_14024b980`), it gives that exit instead and sets `exit`.

**Goals (`FUN_1404880f0`).** The player's zone is `world + 0x74ec`. It goes through the entries whose bit `i` of `progress` is clear:
- If the next entry holds the player, that entry is returned at once.
- Otherwise the entry's location goes on a zoned list (its set holds the player's zone) or an unzoned list (its set is empty).

The result is the nearest of the zoned list, or of the unzoned list when the zoned one is empty.

**Fallback (`FUN_1404883b0`).** It needs the player's unit and the zone node of `world + 0x74ec`. It goes up the zone tree. For each zone whose `worldLocation2IdExit` is nonzero and has a row, it sets `exit`. It returns that exit if the zone's `flags` bit 0 is set, or if the player is not inside its radius; otherwise it remembers the exit and goes on. At the top it returns the nearest candidate if there is one, else the last exit remembered.

**Nearest (`FUN_1403f7e50`).** Only candidates whose `WorldLocation2` row is in the current world (`+0x28`) and phase mask (`+0x30 & world + 0x674c`) count. It takes the smallest `|p - player|² - r²`; strictly less wins, so the first one wins a tie.

**`FUN_14056c320` (path mission locations) around it.**
- A mission's own `questDirectionId` (`+0x50`), when nonzero, is resolved with no candidates; a nonzero answer is the only location.
- For each slot, node or datacube: the location becomes the candidate when it is in the world (`FUN_1403f8270`). A nonzero answer is added as is (`FUN_140003460`, no world check); otherwise the location is added when it counted.
- The function returns nothing without `world + 0x6490`.
- **[unproven]** The datacube types' `nearest` branch also asks the `CScene` (`world + 0x7248`, vtable `+0x1c8` at the player's position, then `+0x18`). That test decides whether answers that are not exits go out at once and the rest are held back until nothing else was added.
