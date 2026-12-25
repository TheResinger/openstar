---
opcode: 0x0361
name: QuestObjectiveProgress
direction: S2C
client_functions:
  read: FUN_14008f100 (shared with 0x035C)
  handler: FUN_1405fb830 (world dispatcher case 0x1403eecff)
  uses: FUN_1406115a0 (set counter via FUN_14079d700, set/clear completion bit), FUN_1405515c0 (read current count), FUN_140551840 (read needed count), FUN_140553750 (discrete vs percentage display), FUN_1405512f0 (progress floater), FUN_140426240 (fires `QuestObjectiveUpdated`)
status: derived
date: 2026-11-18
---

# 0x0361 QuestObjectiveProgress (S2C)

Sets the counter of one objective of an active quest. The objective is named by its index in the quest (0..5: `Quest2.tbl` columns `objective0`..`objective05`); its type, target and required count are **not** on the wire, the client reads them from `QuestObjective.tbl`.

**Where in the flow:** in world: the player made progress on an objective (a kill, a pick-up, an interaction, a script signal).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row id (quest lookup FUN_1405a8a40). Must be in the log (an active entry), else 0xA00B0001 |
| 1 | 32 | u32 | `objective_index` | index of the objective inside the quest, 0 to 5 (`Quest.kQuestMaxObjective` objectives per quest) |
| 2 | 32 | u32 | `count` | the objective's new absolute counter value (not a delta): passed to the counter object's setter FUN_14079d700(tracker, 1, count, 0, 0) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Sole runtime writer of quest objective counters ([code]):** Exhaustive cross-referencing of `FUN_14079d700` and all 26 slots of active-tracker vtable `0x140b6f9d0` (`FUN_1406111a0`) shows that the client **never** increments or decrements quest objective counters locally from item, supply-satchel, combat, or tradeskill messages (`0x0111`, `0x0148`, `0x017F`, `0x0199`, `0x0853`, `0x0856`, `0x0860`). Outside world-entry initialization ([0x035F](0x035F-QuestInit.md)), `0x0361` is the **only** path in `WildStar64.exe` that updates `tracker + 0x1c` (`FUN_1406115a0`).
- **Completion bit & regression (`FUN_1406115a0`, [code]):** Compares `current` (`FUN_1405515c0`: `*(u32 *)(tracker + 0x1c)`, or popcount via `vt + 0x48` for checklist types `10, 13, 14, 18` and `27, 28` with `PathSoldierActivate.soldierActivateModeEnum` `1..2`) against `needed` (`FUN_140551840`: `QuestObjective.count`, or `100` for raw-percentage types `2, 8, 15, 16, 46` with `count > 1` and `(flags & 0x200) == 0`). Sets bit `1 << (objective_index + 2)` in `active_entry + 0x44` when `current >= needed` and **clears** it when `current < needed` (allowing item-obtain objectives such as Type 4 and Type 38 Work Orders to revert from Achieved `2` back to Accepted `1` if the player loses or consumes required items and the server sends a reduced `count`).
- **Discrete `(n/m)` vs `(n%)` UI formatting (`FUN_140553750`, `FUN_1405519f0`, `FUN_1406652e0`, [code]+[table]):** In the QuestTracker, QuestLog, and `QuestFloater`, **every** objective with `needed > 1` displays as `0..100%` (`FUN_140551630`, progress bar) **unless** `QuestObjective.flags & 0x400` is set (`FUN_140553750` returns `1` only when `needed <= 1 || (flags & 0x400) != 0`). All 2,520 Type 38 Work Order rows in `QuestObjective.tbl` set `flags = 0x400` so multi-item deliveries display discrete `(n/m)` counts (e.g. `(4/12)`).
- **What the player sees (`FUN_1405512f0`, [code]):** Suppresses the floater if `(flags & 0x08) != 0` or if `FUN_140551d40` produces an empty string (e.g. an unreplaced Type 31 placeholder with `dynamic_objective_id == 0`). While `current < needed`, fires `QuestFloater(unitPlayer, strText, queQuest)` (`FUN_140430b90`, `"USQ"`; `ContractFloater` when `quest->flags & 0x80000`) with `"%s (%d/%d)"` or `"%s (%d%%)"` and plays progress sound `0x19` only for types `4, 32, 34` (`0x500000010` bitmask). When `current >= needed`, shows `"%s (%s)"` (completed wording) and plays sound `0x1b` (type `5`), `0x7a` (a quest with a time limit, `Quest2.maxTimeAllowedMS` `+0x120` not 0) or `0x1a` (any other). The numbers are `SoundContext.tbl` rows (`FUN_140051af0`). Fires `QuestObjectiveUpdated(idQuest, nObjective)` (`ContractObjectiveUpdated` for `0x80000` quests).
- When the update completes the last non-optional (`(flags & 0x20) == 0`) objective, `FUN_1405fbc40` evaluates the quest as Achieved (`2`) and raises tutorial `0x40` (plus `0x42` when `quest->flags & 0x08`; [rules/tutorials.md](../rules/tutorials.md)); objectives that only become visible after this one get their start time for timers.
- **How objective types reach the client:** Through `QuestObjective.tbl` (`type`, `flags`, `data`, `count`, texts, map locations, `maxTimeAllowedMS`), optionally overridden in slot `quest + 0x98` (`type == 31`) by `dynamic_objective_id` in [0x035C](0x035C-QuestState.md) / [0x035F](0x035F-QuestInit.md). See [_QUESTING.md](_QUESTING.md#objective-types) and [_TRADESKILL-QUESTS.md](_TRADESKILL-QUESTS.md).

## Evidence

- Registry entry: opcode 865.
- Capture verification is pending.
