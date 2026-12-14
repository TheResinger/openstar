---
opcode: 0x035F
name: QuestInit
direction: S2C
client_functions:
  read: FUN_14008f2d0 (active record FUN_14008f170)
  handler: FUN_1405fb350 (world dispatcher case 0x1403eed21)
  uses: FUN_1405fbdc0 (set a quest's state & dynamic objective override), FUN_14079d700 (set active objective counter), FUN_1406118a0 (timers), FUN_1405fccb0, fires `QuestInit`
status: derived
date: 2026-11-18
---

# 0x035F QuestInit (S2C)

The whole quest log in one message: the quests the character has completed, the quests in a remembered inactive state (botched, mentioned, abandoned, ignored) and the active quests with their objective counts, flags and timers. The client keeps no quest state of its own between sessions.

**Where in the flow:** world entry: once after 0x00AD, before the quest log, tracker or any NPC dialog is useful. `QuestLib.IsInitialized()` (`0x140749de0`, which returns `manager+0x94 != 0`) is false until it arrives.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `completed_count` | number of QuestInitCompleted records |
| 1 | completed_count x struct | QuestInitCompleted[completed_count] | `completed` | quests in state Completed (3) |
| 2 | 32 | u32 | `inactive_count` | number of QuestInitInactive records |
| 3 | inactive_count x struct | QuestInitInactive[inactive_count] | `inactive` | quests that are not in the log but have a remembered state |
| 4 | 32 | u32 | `active_count` | number of QuestInitActive records |
| 5 | active_count x struct | QuestInitActive[active_count] | `active` | the quest log: accepted and achieved quests |
| 6 | 64 | u64 | `periodic_reset_time` | stored at DAT_140c65938: the stamp of the current periodic (daily / weekly) quest period. 0x0362 later compares against it; the unit of the value is not used by the client beyond equality |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sets manager+0x94 to 0, processes the three lists in order, then fires the Apollo event `QuestInit()` and sets manager+0x94 to 1. QuestTracker and FloatText wait for that event.
- A quest id that is not in `Quest2.tbl` aborts the handler with 0xA00B0001 (the rest of the message is ignored).
- Completed list: a quest whose `questRepeatPeriodEnum` is 0, or whose record has `counts_for_period` = 1, goes through the normal state setter with state 3; a repeatable quest with the bit clear is only inserted into the completed set (manager+0x60).
- Active list: the state setter `FUN_1405fbdc0` runs first with the record's `state` and `dynamic_objective_id` (replacing `quest + 0x18 + slot * 8` when `quest + 0x98 >= 0` was marked by `QuestObjective.type == 31` in `FUN_14054f290`, **before** `FUN_1406111a0` constructs the 6 objective trackers; for any Type 31 quest such as capital Work Orders `Q10146..Q10404`, the server must persist and resend the chosen `dynamic_objective_id` in `QuestInitActive`), then the entry's flag word (`active_entry + 0x44`, including tracked bit `1` and per-objective completion bits `1 << (idx + 2)`), objective counters (`FUN_14079d700(tracker[idx], 1, count, 0, 0)`), and timers (`FUN_1406118a0`) are filled. Note that `0x035F` writes `active_entry + 0x44` directly from `QuestInitActive.flags` rather than recomputing completion bits via `FUN_1406115a0`, so the server must set bit `1 << (idx + 2)` in `QuestInitActive.flags` for every already-satisfied objective (see [_TRADESKILL-QUESTS.md](_TRADESKILL-QUESTS.md)). Every setter call also recomputes the quest's episode (FUN_140553410 -> FUN_140724340), which is where `EpisodeStateChanged` comes from: **episode and zone-story state has no message of its own**, the client derives it from quest states and `Episode.tbl` / `EpisodeQuest.tbl`.

## Evidence

- Registry entry: opcode 863.
- Capture verification is pending.
