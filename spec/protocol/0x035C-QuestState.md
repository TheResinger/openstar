---
opcode: 0x035C
name: QuestState
direction: S2C
client_functions:
  read: FUN_14008f100 (shared with 0x0361)
  handler: FUN_1405fb670 (world dispatcher case 0x1403eecdd)
  uses: FUN_1405fbdc0 (state setter & dynamic objective slot override), FUN_14054f290 (CQuest loader setting quest+0x98 for type 31), FUN_1405fbc40 (computed Achieved state), FUN_140551170 (floater), FUN_140554970 (open dialog reacts), FUN_1404261e0 (fires `QuestStateChanged`)
status: derived
date: 2026-11-18
---

# 0x035C QuestState (S2C)

Sets one quest's state. This is the server's answer to accept (0x035B), complete (0x035D), abandon (0x035A), ignore (0x035E) and retry (0x0365), and what it sends when a quest is botched or achieved by a server-side rule.

**Where in the flow:** in world, any time after 0x035F: a quest is accepted, achieved, completed, botched, abandoned, ignored or mentioned.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row id (quest lookup FUN_1405a8a40) |
| 1 | 32 | u32 | `state` | `Quest.QuestState_*` (registered by FUN_1406625d0): 0 Unknown, 1 Accepted, 2 Achieved, 3 Completed, 4 Botched, 5 Mentioned, 6 Abandoned, 7 Ignored. 1 and 2 put the quest in the log (an existing entry keeps its counters); 3 moves it to the completed set; 0 removes every trace of it; 4..7 are stored in the inactive map (manager+0x20) |
| 2 | 32 | u32 | `dynamic_objective_id` | 0, or a `QuestObjective.tbl` row id that overrides the quest's dynamic objective placeholder slot (`quest + 0x98`, populated by `FUN_14054f290` when `Quest2.tbl` contains an objective with `type == 31` / `0x1f`); ignored when `quest + 0x98 < 0` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Unknown quest id: the handler returns 0xA00B0001 and nothing changes.
- **What the player sees:** `QuestStateChanged(idQuest, eState)` (`ContractStateChanged` instead for quests with flag 0x80000). The quest log and tracker redraw from it. State 1 raises tutorial 0x3F (0x176 too with another quest active), state 2 tutorial 0x40 (0x42 too for flag 8 quests), state 4 tutorial 0x41 (`FUN_140437a10`, [rules/tutorials.md](../rules/tutorials.md)); no sound plays. A change to Botched or Abandoned shows the `QuestFloater` text.
- If the quest dialog is open it reacts to the new state (FUN_140554970: 1 -> FUN_1405549f0, 2 -> FUN_140554b30, 3 -> FUN_140554c30, others -> FUN_140554dd0): this is how the window moves on after the player pressed Accept or chose a reward. Not run when the quest was Mentioned and stays Mentioned.
- Also re-evaluates the communicator messages keyed to this quest (FUN_14043c490, FUN_14043b4e0 over `CommunicatorMessages.tbl`) and the quest's episode; with state 1 and the auto-track option on, the hint arrow is requested (FUN_140553890).
- **Dynamic objective slot (`quest + 0x98`, `QuestObjective.type == 31`, [code]+[table]):** `FUN_14054f290` initializes `*(i32 *)(quest + 0x98) = -1` and records the slot index (`0..5`) of any `QuestObjective.tbl` row whose `type == 31` (`0x1f`, 260 rows in `QuestObjective.tbl`, all with `localizedTextIdFull = 0` and `localizedTextIdShort = 0`, used by capital Work Order Board quests `Q10146..Q10404`). Before `FUN_1406111a0` constructs the active quest's objective trackers, `FUN_1405fbdc0` checks `if (*(int *)(quest + 0x98) >= 0 && dynamic_objective_id != 0)` and replaces `quest->objectives[quest->dynamic_slot]` (`quest + 0x18 + slot * 8`) with `QuestObjective.tbl[dynamic_objective_id]` (`FUN_14022d0c0`). For any Type 31 quest, the server **must** supply a non-zero `dynamic_objective_id` (e.g. the chosen Type 38 schematic objective) in `0x035C` on accept and in [0x035F](0x035F-QuestInit.md) on login; if `dynamic_objective_id == 0`, the placeholder stays Type 31 and renders an empty `""` objective line with suppressed floaters (see [_TRADESKILL-QUESTS.md](_TRADESKILL-QUESTS.md)).
- **Achieved is also computed by the client (`FUN_1405fbc40`, [code]):** a quest stored as Accepted (`state == 1`) immediately reads as Achieved (`2`) if `quest->objective_count == 0` (such as capital "Beginner ... Materials" quests `Q10210..Q10333` and hub breadcrumbs `Q10457`/`Q10458`), or as soon as every objective without flag `0x20` (optional) has its completion bit `1 << (idx + 2)` set in `active_entry + 0x44`. A server may send `state = 2` anyway; the result is the same.

## Evidence

- Registry entry: opcode 860.
- Capture verification is pending.
