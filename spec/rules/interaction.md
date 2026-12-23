---
title: Interacting with units: the activation table, the interact target and what an activation sends
status: derived
date: 2026-12-22
client_functions:
  - FUN_14046c300
  - FUN_140479560
  - FUN_140478fd0
  - FUN_140396a00
  - FUN_1403971c0
  - FUN_1404d9450
  - FUN_14039d2c0
  - FUN_14039d4a0
  - FUN_14039d5a0
  - FUN_14039d5d0
  - FUN_14039d0f0
  - FUN_14046c580
  - FUN_1403a71f0
  - FUN_1403add00
  - FUN_14047a140
---

# Interacting with units

How the client decides what a unit offers, which unit the Interact key acts on, and what acting on it does. Which
activations a unit has (`FUN_140479560`) is in `creature-presentation.md` §3.5; the keys and clicks that lead here
are in `key-bindings.md` §6.10.4.

## 1. The activation table (`0x140c48150`)

102 rows of 0x48 bytes, read from the binary `[data]`. Each unit holds its own copy at `unit + 0x1910`
(`FUN_14046c300` copies the whole table, then `FUN_140479560` turns rows on), and `unit + 0x1908` points at the
row that currently stands for the unit, the last row (101, no name) when it offers nothing.

| Offset | Type | Meaning |
|--------|------|---------|
| `+0x00` | i32 | the row's index, the activation id sent in 0x07EA |
| `+0x04` | u8 | on for this unit (0 in the static table, set by `FUN_140479560`) |
| `+0x05..+0x0d` | u8 each | flags, the nine digits in the table below, in order. `+0x09` (fifth digit): out of range, the player is sent toward the unit instead of failing (§3). `+0x0b` (seventh): the row shows an overhead icon (`FUN_140478fd0`). `+0x0c` (eighth): the row belongs to a path: its icon model is the player's path's, and so is the end of its name on the maps ([minimap-markers.md](minimap-markers.md) §1). `+0x0d` (ninth): `FUN_1403dd1c0(world, unit)` runs after a successful activation. The others were not read |
| `+0x10` | f32 | the range in metres; 0 or less means 5 |
| `+0x18` | wchar* | the overhead icon model (`UI\Interface\Overheads\...`) |
| `+0x20`, `+0x28` | wchar* | the cursor's name in range and out of range |
| `+0x30` | u32 | the prompt's text id, unless the creature row gives its own (`Creature2` at `def + 0x134`) |
| `+0x38` | wchar* | the name `Unit:GetActivationState` uses |
| `+0x40` | fn | the handler, `handler(unit, row)`; none means the row cannot be acted on |

| Row | Name | Range | Cursor | Overhead model | Handler | Flags `+5..+0xd` |
|-----|------|-------|--------|----------------|---------|------------------|
| 0 | `Busy` | 0 |  |  | - | `000001000` |
| 1 | `MTXChest` | 3 | Loot |  | chest | `001011000` |
| 2 | `ExplorerDoor` | 0 | PathExplorer |  | spell | `001111010` |
| 3 | `Door` | 0 | Hammer |  | spell | `001111000` |
| 4 | `BindPoint` | 0 | Recall |  | bind | `001011000` |
| 5 | `HousingBroker` | 6 | Feather |  | housing contributions | `000011001` |
| 6 | `HousingDoor` | 8 | Interact |  | housing door | `000010001` |
| 7 | `HousingVendor` | 500 | Vendor |  | nothing | `110000001` |
| 8 | `HousingGuildBroker` | 6 | Interact | UI_CRB_Overhead_A_Vendor.M3 | service | `000011101` |
| 9 | `HousingUpkeep` | 6 | Interact | UI_CRB_Overhead_A_Vendor.M3 | housing upkeep | `000011100` |
| 10 | `ProgressClick` | 5 | Interact |  | spell | `000011000` |
| 11 | `QuestReward` | 6 | QuestReward | UI_CRB_Overhead_T_Turnin.M3 | talk | `000011100` |
| 12 | `QuestInstant` | 0 | NewQuest |  | spell | `000011000` |
| 13 | `QuestNewMain` | 6 | NewQuest | UI_CRB_Overhead_A_QuestEpisode.M3 | talk | `000011100` |
| 14 | `QuestNewMain` | 6 | NewQuest | UI_CRB_Overhead_A_ZoneStory.M3 | talk | `000011100` |
| 15 | `QuestNewMain` | 6 | NewQuest | UI_CRB_Overhead_A_WorldStory.M3 | talk | `000011100` |
| 16 | `QuestNew` | 6 | NewQuest | UI_CRB_Overhead_A_Quest.M3 | talk | `000011100` |
| 17 | `QuestNewTradeskill` | 6 | NewQuest | UI_CRB_Overhead_A_QuestTradeskill.M3 | talk | `000011100` |
| 18 | `QuestNewPVP` | 6 | NewQuest | UI_CRB_Overhead_A_PVP.M3 | talk | `000011100` |
| 19 | `QuestNewRepeatable` | 6 | NewQuest | UI_CRB_Overhead_A_QuestRepeat.M3 | talk | `000011100` |
| 20 | `QuestNewDaily` | 6 | NewQuest | UI_CRB_Overhead_A_QuestRepeat.M3 | talk | `000011100` |
| 21 | `QuestNewWeekly` | 6 | NewQuest | UI_CRB_Overhead_A_QuestRepeat.M3 | talk | `000011100` |
| 22 | `QuestNewMonthly` | 6 | NewQuest | UI_CRB_Overhead_A_QuestRepeat.M3 | talk | `000011100` |
| 23 | `QuestNewYearly` | 6 | NewQuest | UI_CRB_Overhead_A_QuestRepeat.M3 | talk | `000011100` |
| 24 | `MissionGiver` | 0 | Interact |  | spell | `001011011` |
| 25 | `Public Event` | 0 | Interact |  | spell | `001111000` |
| 26 | `Collect` | 0 | Interact |  | collect | `001111000` |
| 27 | `Vehicle` | 5 | Interact |  | vehicle | `001011000` |
| 28 | `SettlerActivate` | 0 | PathSettler |  | spell | `001111010` |
| 29 | `ScientistActivate` | 6 | PathScientist |  | service | `001111010` |
| 30 | `SettlerImprovement` | 6 | PathSettler |  | service | `001111010` |
| 31 | `ExplorerActivate` | 0 | PathExplorer |  | spell | `001111010` |
| 32 | `SoldierActivate` | 0 | PathSoldier |  | spell | `001111010` |
| 33 | `SoldierBuild` | 0 | PathSoldier |  | service | `001111010` |
| 34 | `ExplorerInterest` | 0 | PathExplorer |  | spell | `001111010` |
| 35 | `ExplorerInterest` | 0 | PathExplorer |  | spell | `001111010` |
| 36 | `InstancePortal` | 6 | Instance |  | spell | `001011000` |
| 37 | `TalkTo` | 6 | Gossip | UI_CRB_Overhead_A_Chat.M3 | talk | `000011101` |
| 38 | `Datacube` | 0 | Interact |  | spell | `001111000` |
| 39 | `Interact` | 0 | Interact |  | spell | `001111000` |
| 40 | `ConvertItem` | 6 | Vendor | UI_CRB_Overhead_A_ResourceConversion.M3 | service | `000011101` |
| 41 | `ConvertRep` | 6 | Vendor | UI_CRB_Overhead_A_ReputationConversion.M3 | service | `000011101` |
| 42 | `Trainer` | 6 | Loot | UI_CRB_Overhead_A_Trainer.M3 | service | `000011101` |
| 43 | `TradeskillTrainer` | 6 | Vendor | UI_CRB_Overhead_A_Tradeskill.M3 | service | `000011101` |
| 44 | `CraftingStation` | 6 | Interact | UI_CRB_Overhead_A_Tradeskill.M3 | crafting station | `000011100` |
| 45 | `Shuttle` | 6 | Interact | UI_CRB_Overhead_A_Shuttlemaster.m3 | service | `000011101` |
| 46 | `FlightPathSettler` | 6 | Interact | UI_CRB_Overhead_A_SettlerFlightmaster.M3 | service | `000011101` |
| 47 | `FlightPathNew` | 6 | Interact | UI_CRB_Overhead_A_Flightmaster.M3 | service | `000011101` |
| 48 | `FlightPath` | 6 | Interact | UI_CRB_Overhead_AC_Flightmaster.M3 | service | `000011101` |
| 49 | `Vendor` | 6 | Vendor | UI_CRB_Overhead_A_Vendor.M3 | service | `000011101` |
| 50 | `Spell` | 3 | Interact |  | spell | `100011000` |
| 51 | `QuestGiving` | 6 | Gossip | UI_CRB_Overhead_AC_Quest.M3 | talk | `000011100` |
| 52 | `QuestGivingRepeatable` | 6 | Gossip | UI_CRB_Overhead_AC_QuestRepeat.M3 | talk | `000011100` |
| 53 | `QuestGivingDaily` | 6 | Gossip | UI_CRB_Overhead_AC_QuestRepeat.M3 | talk | `000011100` |
| 54 | `QuestGivingWeekly` | 6 | Gossip | UI_CRB_Overhead_AC_QuestRepeat.M3 | talk | `000011100` |
| 55 | `QuestGivingMonthly` | 6 | Gossip | UI_CRB_Overhead_AC_QuestRepeat.M3 | talk | `000011100` |
| 56 | `QuestGivingYearly` | 6 | Gossip | UI_CRB_Overhead_AC_QuestRepeat.M3 | talk | `000011100` |
| 57 | `QuestGivingEpisode` | 6 | Gossip | UI_CRB_Overhead_AC_QuestEpisode.M3 | talk | `000011100` |
| 58 | `QuestGivingZoneEpisode` | 6 | Gossip | UI_CRB_Overhead_AC_ZoneStory.M3 | talk | `000011100` |
| 59 | `QuestGivingWorldEpisode` | 6 | Gossip | UI_CRB_Overhead_AC_WorldStory.M3 | talk | `000011100` |
| 60 | `QuestGivingPVP` | 6 | Gossip | UI_CRB_Overhead_AC_PVP.M3 | talk | `000011100` |
| 61 | `QuestReceiving` | 6 | QuestContinue | UI_CRB_Overhead_AC_Quest.M3 | talk | `000011100` |
| 62 | `QuestGivingTradeskill` | 6 | Gossip | UI_CRB_Overhead_AC_QuestTradeskill.M3 | talk | `000011100` |
| 63 | `QuestReceivingTradeskill` | 6 | QuestContinue | UI_CRB_Overhead_AC_QuestTradeskill.M3 | talk | `000011100` |
| 64 | `Loot` | 0 | Loot |  | loot | `000011000` |
| 65 | `Mannequin` | 6 | Interact |  | service | `000011000` |
| 66 | `Bank` | 6 | Interact | UI_CRB_Overhead_A_Bank.M3 | service | `000011100` |
| 67 | `SharedRealmBank` | 6 | Interact | UI_CRB_Overhead_A_Bank_Shared.M3 | service | `000011100` |
| 68 | `Mail` | 6 | Interact | UI_CRB_Overhead_A_Mailbox.M3 | service | `000011100` |
| 69 | `Dye` | 6 | Interact | UI_CRB_Overhead_A_DyeSpecialist.M3 | service | `000011101` |
| 70 | `GuildRegistrar` | 6 | Interact | UI_CRB_Overhead_A_GuildRegistrar.M3 | service | `000011101` |
| 71 | `WarPartyRegistrar` | 6 | Interact | UI_CRB_Overhead_A_GuildRegistrar.M3 | service | `000011101` |
| 72 | `GuildBank` | 6 | Interact | UI_CRB_Overhead_A_GuildBank.M3 | service | `000011101` |
| 73 | `WarPartyBank` | 6 | Interact | UI_CRB_Overhead_A_GuildBank.M3 | service | `000011101` |
| 74 | `SettlerMinfrastructure` | 0 | PathSettler |  | spell | `001111100` |
| 75 | `CommodityMarketplace` | 6 | Interact | UI_CRB_Overhead_A_CommoditesExchange.M3 | service | `000011101` |
| 76 | `ItemAuctionhouse` | 6 | Interact | UI_CRB_Overhead_A_AuctionHouse.M3 | service | `000011101` |
| 77 | `Resurrect` | 20 | Interact |  | resurrect | `100011000` |
| 78 | `Chair` | 0.1 | Interact |  | chair | `001011000` |
| 79 | `EngravingStation` | 6 | Interact | UI_CRB_Overhead_A_RuneCraftingStation.M3 | service | `000011100` |
| 80 | `HousingMannequin` | 6 | Interact |  | service | `000011000` |
| 81 | `CityDirections` | 6 | Interact | UI_CRB_Overhead_A_CityDirections.M3 | service | `000011100` |
| 82 | `CREDDExchange` | 6 | Interact | UI_CRB_Overhead_A_Vendor.m3 | service | `000011101` |
| 83 | `TradeskillNode` | 6 | Interact |  | tradeskill node | `010011000` |
| 84 | `CommunityRegistrar` | 6 | Interact | UI_CRB_Overhead_A_HousingTeleporter.M3 | service | `000011101` |
| 85 | `ContractBoard` | 6 | NewQuest | UI_CRB_Overhead_A_Contracts.M3 | service | `000011100` |
| 86 | `Barber` | 6 | Interact | UI_CRB_Overhead_A_DyeSpecialist.M3 | service | `000011100` |
| 87 | `MasterCraftsman` | 6 | Interact | UI_CRB_Overhead_A_Tradeskill.M3 | service | `000011100` |
| 88 | `Fortune` | 6 | Interact | UI_CRB_Overhead_A_Vendor_Lopp.M3 | service | `000011100` |
| 89 | `ScientistScannable` | 0 |  |  | - | `110001010` |
| 90 | `ScientistRawScannable` | 0 |  |  | - | `110001010` |
| 91 | `QuestNewMainSoon` | 0 |  | UI_CRB_Overhead_U_Quest.M3 | - | `000000100` |
| 92 | `QuestNewSoon` | 0 |  | UI_CRB_Overhead_U_Quest.M3 | - | `000000100` |
| 93 | `QuestNewSoonTradeskill` | 0 |  | UI_CRB_Overhead_U_Tradeskill.M3 | - | `000000100` |
| 94 | `SoldierKill` | 0 |  |  | - | `010000010` |
| 95 | `QuestKill` | 0 |  |  | - | `010000000` |
| 96 | `QuestTarget` | 0 |  |  | - | `010000000` |
| 97 | `PublicEventKill` | 0 |  |  | - | `010000000` |
| 98 | `PublicEventTarget` | 0 |  |  | - | `010000000` |
| 99 | `Discovery` | 0 | Interact |  | - | `001111000` |
| 100 | `InstanceLockbox` | 0 |  |  | - | `000001000` |
| 101 | `` | 0 |  |  | - | `000001000` |

`FUN_14046c300(unit, force, quiet)` rebuilds the unit's rows when forced or when `unit + 0x18a8` is set, and fires
`UnitActivationTypeChanged` (`U`) when the row at `unit + 0x1908` differs from the one before (a 0x48-byte
compare), unless `quiet`. `FUN_140478fd0` then loads the overhead icon: the creature row's own model
(`def + 0x100`) if any, else the row's `+0x18`; with flag `+0x0c` it is picked from one of two lists of four models (rows 51..53, 57..59
and 62 use the second) by the player's path, `DAT_140c65970 + 8` (0 Soldier, 1 Settler, 2 Scientist, 3 Explorer:
`FUN_1406586f0` names them by it).

**Which row stands for the unit** (`FUN_14047a060`, at the end of each rebuild) `[code]`. It goes through the rows that
are on, from row 0. On a dead unit (`unit + 0x250`) one without flag `+0x05` is turned off, and on a unit hostile to the
player (`FUN_14045a950` below 1) one without flag `+0x06`. The first one that stays becomes `unit + 0x1908`, and those
behind it stay on as they are; with none it is row 101. Then, if the unit is in combat (`+0x2ac`) or `+0x1e4` is set, row 0
`Busy` is turned on and takes its place. So a dead or hostile NPC offers no quest, a hostile one can still be a
`QuestKill`, and an NPC in combat offers nothing.

The quests' own rows (13..23, 37, 39, 51..63, 95, 96) are in [quests.md](quests.md) §2.4. Which `QuestNew` or `QuestGiving`
row a quest is (`FUN_1405a8d40`) `[code]`, for each quest the creature gives:

- `Quest2.flags & 0x800`: row 12 `QuestInstant` when it can be taken, else nothing. `flags & 0x400`: nothing while it can be
  taken but is not in the inactive list.
- Accepted or Achieved: 62 for `type` 5, 60 for 3; in an episode other than the tasks' (1): 59 for a world story, 58 for
  a zone story, else 57; else 52 with `flags & 0x20`, else 51, 53, 54, 55 or 56 by `questRepeatPeriodEnum` 0..4.
- It can be taken (`FUN_140552550` with `0xffffdfff`): 17, 18, 15, 14, 13, 19, or 16, 20, 21, 22 or 23, in the same order.
- Not yet: with the player at most 5 levels short of `preq_level` and nothing else missing, 93 for `type` 5, 91 in an
  episode, else 92.

For each quest the creature takes: 11 `QuestReward` when it is Achieved, or with `flags & 0x1` when it can be taken; else 61,
63 for `type` 5, when it is Accepted. A quest with `subMissionPathType` below 4 sets the row's path flag `+0x0c`.
Openstar has these rows but 12, 17, 62, 63, 91..93 and the path flag, and leaves out a giver's row for a quest it also takes.

### 1.1 Which `Creature2.activationFlags` bit is which row

Read off the creatures that carry each bit (their names and descriptions in `Creature2.tbl`), not off
`FUN_140479560` `[table]`:

| Bit | Row | Bit | Row |
|-----|-----|-----|-----|
| `0x1` | 66 `Bank` | `0x100000` | 80 `HousingMannequin` |
| `0x2` | 5 `HousingBroker` | `0x200000` | 78 `Chair` |
| `0x4` | 6 `HousingDoor` | `0x400000` | 79 `EngravingStation` |
| `0x8` | 7 `HousingVendor` | `0x800000` | 81 `CityDirections` |
| `0x10` | 42 `Trainer` | `0x1000000` | 88 `Fortune` |
| `0x100` | 70 `GuildRegistrar` | `0x2000000` | 82 `CREDDExchange` |
| `0x800` | none: neither 50 `Spell` nor 39 `Interact` by `prerequisiteIdAnimState` `[code]` | `0x4000000` | 84 `CommunityRegistrar` |
| `0x1000` | 69 `Dye` | `0x8000000` | 85 `ContractBoard` |
| `0x2000` | 8 `HousingGuildBroker` | `0x10000000` | 67 `SharedRealmBank` |
| `0x4000` | 9 `HousingUpkeep` | `0x20000000` | 86 `Barber` (**PROVISIONAL**) |
| `0x8000` | 72 `GuildBank` | `0x40000000` | 87 `MasterCraftsman` |
| `0x20000` | 75 `CommodityMarketplace` | `0x80000000` | 99 `Discovery` |
| `0x40000` | 76 `ItemAuctionhouse` | `0x80000` | 73 `WarPartyBank` |

The bits `0x20`, `0x40`, `0x80`, `0x200`, `0x400` and `0x10000` were not identified.

### 1.2 Prompt texts

The rows' text ids (`+0x30`) were not read. By their wording in the text tables, five are 166604 "Talk to $n" (37), 166606
"Examine" (38), 166842 "Loot" (64), 164997 "Activate" and 264776 "Mail" (68) `[table]`. The creature row's own text is
`localizedTextIdActivateSpellText`.

## 2. The interact target (`world + 0x6720`)

`FUN_140396a00` runs each frame for a living player and ends in `FUN_1403971c0`. A unit qualifies when its row is
on (`+0x04`) and has a handler (`+0x40`).

1. **The nearby candidate, `world + 0x6728`.** From the list of units at `world + 0x6738` (count `+0x6740`), a
   unit qualifies if it lies in the narrow cone ahead (GameFormula 0x1B6 degrees wide, 30 by default, out to
   GameFormula 0x1B8 metres, 20) or in the wide cone (GameFormula 0x1B7, 160 degrees, out to GameFormula 0x1B9,
   5 m), measured from the player's facing (`unit + 0x12c0`). One in the narrow cone beats one only in the wide
   cone; between two of the same kind the nearer wins. A unit whose model's `vtable + 0x108` test is set is
   skipped. **PROVISIONAL**: the branch that handles a qualifying current target first (it compares the
   activation spell's range) was only partly read, and what fills the list at `+0x6738` was not read.
2. **The choice** (`FUN_1403971c0`). Outside automatic mouse mode (`FUN_14055a260` false): the unit under the
   mouse (`world + 0x64c4`) if it qualifies and is within its row's range; else the nearby candidate; else the
   current target if it qualifies. In automatic mouse mode: the unit under the mouse, else the current target,
   else the nearby candidate, with no range test here.
3. When the choice changes (`world + 0x6724` remembers it), `InteractiveUnitChanged` (`US`) fires with the unit
   and the prompt text: the creature row's text (`def + 0x134`) or the activation row's (`+0x30`), formatted with
   the unit as its argument. With no unit it fires with nil and an empty string.

`GameLib.GetInteractiveUnit` returns this unit.

## 3. Acting on it (`FUN_14039d2c0(world, unitId)`)

Input action 12 Interact (`FUN_1404d9450(world, down)`), for a living player with no placement or cinematic
pending: if a CSI is running (`world + 0x7188`) it fires `CSIKeyPressed` (`b`) and stops. With an interact target,
it becomes the target if it is not already, and on the press `FUN_14039d2c0` runs. With none, the prompt at
`world + 0x7f20` is answered instead (a quest, a path mission, a challenge, a public event and so on by its kind).

`FUN_14039d2c0`:

1. Nothing happens unless the player can act (`FUN_1403ad600`), the unit's row is on and has a handler, the row is
   not 101, and the unit is not the CSI's.
2. The range is the row's (`+0x10`, 5 when not positive). `FUN_1403ebe80(world, unit, range, ...)` tests it; for
   row 77 (`Resurrect`) it is given the player's class row's value at `+0x54`.
3. Out of range: if the row's `+0x09` is set the player is moved toward the unit (`FUN_1405592f0(world + 0x70b0,
   unit, 3)`), else the call fails.
4. In range: the handler runs. If it succeeds: `FUN_1403dd1c0(world, unitId)` when the row's `+0x0d` is set, the
   Galactic Archive request (`FUN_14049aa10`, 0x0103) when the creature row has an article (`def + 0x170`), and
   any automatic move is ended (`FUN_1405598d0`).

### 3.1 The handlers

| Handler | Rows | What it does |
|---------|------|--------------|
| service, `FUN_14039d5a0` | 8, 29, 30, 33, 40..43, 45..49, 65..73, 75, 76, 79..82, 84..88 | `FUN_1403a71f0(world, unitId, row, 1)` (§3.2) |
| talk, `FUN_14039d5d0` | 11, 13..23, 37, 51..63 | `FUN_14047a140()`, then `FUN_1403a71f0(world, unitId, 0x25)`: every quest and talk row opens as TalkTo |
| spell, `FUN_14039d4a0` | 2, 3, 10, 12, 24, 25, 28, 31, 32, 34..36, 38, 39, 50, 74 | the activation spell from `FUN_14046c580`; with none, sends 0x00B3 `{unit id}`; else the unit becomes the target and `FUN_14039c430(world, spell)` sends 0x0097 ActivateTarget, a failure showing the cast error |
| collect, `FUN_14039d640` | 26 | `FUN_14039d0f0`: `PendingLootInteract` (`U`) if the loot manager holds the unit back (`FUN_140396750`); else with no activation spell 0x014F LootRequest `{unit, unit, 0}`, with one the spell path above |
| loot, `FUN_14039d620` | 64 | `FUN_14039cff0(unit, unitId)`, the 0x014F sender |
| chest, `FUN_14039d9d0` | 1 | the spell path if the player holds either of the creature row's two key items (`def + 0x88`), else the store is opened at the item's offer (`FUN_1403fa580`) |
| bind, `FUN_14039d840` | 4 | `FUN_14039c1e0(world, unitId)`, 0x0098 |
| resurrect, `FUN_14039d890` | 77 | `FUN_140397ce0(world)`, 0x00E4 TargetPlayerResurrectCast |
| chair, `0x14039d8b0` | 78 | `FUN_1403a0f80(world, unit)` |
| crafting station, `0x14039d880` | 44 | `FUN_1403a0d80()` |
| vehicle, `FUN_14039d600` | 27 | `FUN_14039e260(unit, unit)` |
| tradeskill node, `FUN_14039d8c0` | 83 | by the node's tradeskill: DefaultAttack for type 0x14, else the gathering shortcut after a prerequisite check |
| housing | 5, 6, 9 | `HousingContributionsOpen`, 0x052F for a door, `HousingPropertyUpkeepOpen` |
| nothing | 7 | `FUN_140001ba0`, an empty function |

`FUN_14046c580(unit, player)`, the activation spell: GameFormula 0x19E's value (Spell4 8) by default; for a
player unit that `FUN_14045a950` accepts, the player's class row's spell at `+0x54`; for a creature whose row has
neither `def + 0x6c` nor `def + 0x148`, the first of its four activate spells (`def + 0xc0`, four ids then four
prerequisites) whose prerequisite is 0 or passes, and 0 when the creature has either of those two columns.

### 3.2 `FUN_1403a71f0(world, unitId, row, send)`: the interaction

The current interaction is `world + 0x6640` (unit) and `+0x6644` (row).

1. With a unit: nothing happens if `FUN_1403add00(player, unit, range)` refuses (either is dead, out of the row's
   range plus 3, or `FUN_14045a950` is below 1), or if a trade is open (`world + 0x6718`).
2. If unit and row are those already open and the row is one that opens a window, nothing happens.
3. The interaction before is closed by its row with an event: `Dialog_Close` for the talk rows (11..19, 37, 51,
   61..63), `CloseVendorWindow` for 49, and the matching `...Close` for the others (`ResourceConversionClose`,
   `AbilitiesWindowClose`, `CraftingStationClose`, `ShuttlePromptClose`, `TaxiWindowClose`, `HideDye`,
   `GuildRegistrarClose`, `GuildBankerClose`, `MarketplaceWindowClose`, `AuctionWindowClose`,
   `TradeskillEngravingStationClose`, `HousingMannequinClose`, `CityDirectionsClose`, `CREDDExchangeWindowClose`,
   `CommunityRegistrarClose`, `ContractBoardClose`, `BarberClose`, `MasterCraftsmanClose`, and so on).
4. If `send`, 0x07EA SetInteraction `{unitId, row}` goes out. Closing is the same call with unit 0 and row 0x65.
5. With a unit, the new row opens its window at once: 40, 41 `ResourceConversionOpen` (`U`); 42
   `ToggleAbilitiesWindow`; 43 `InvokeTradeskillTrainerWindow` (`U`); 45 `InvokeShuttlePrompt` (`U`); 46..48
   `InvokeTaxiWindow` (unit, and 1 for row 46); 65 `MannequinWindowOpen`; 66 `ShowBank`; 67 `ShowRealmBank`; 68
   `MailBoxActivate`; 69 `ShowDye`; 70 `GuildRegistrarOpen`; 71 `WarPartyRegistrarOpen`; 72 `GuildBankerOpen`; 73
   `WarPartyBankerOpen`; 75 `ToggleMarketplaceWindow`; 76 `ToggleAuctionWindow`; 79
   `TradeskillEngravingStationOpen`; 80 `HousingMannequinOpen`; 81 the city directions list; 82
   `ToggleCREDDExchangeWindow`; 84 `CommunityRegistrarOpen`; 85 `ContractBoardOpen`; 86 `BarberOpen`; 87
   `MasterCraftsmanOpen`; 88 the Fortunes screen.

Rows 37 (TalkTo) and 49 (Vendor) open nothing here: the client waits for the server's 0x0357 DialogStart and
0x090B VendorItems (`InvokeVendorWindow`, `ui-events.md` §7).

### 3.3 Talking, on the test server `[capture]`

Seen on 2026-12-22 with Openstar headless in Northern Wilds (the trace log of the connection):

- 0x07EA `{unit, 0x25}` is answered with 0x0357 DialogStart for a quest giver and for a plain `TalkTo` unit alike.
- A quest giver (creature 50668, row 16 `QuestNew`) opens in TopicChoice with its quest and a Goodbye. Choosing the
  quest and then its accept response sends 0x035B QuestAccept; 0x035C QuestState comes back and the unit's row
  becomes 57 `QuestGivingEpisode`.
- A plain unit (creature 12537, for which Openstar then had row 37 by its greeting; the client has none, §1) has only the
  Goodbye, so the build closes the dialog (`FUN_1405546b0`,
  `0x0357-DialogStart.md`) and the closing 0x07EA `{0, 0x65}` goes out. No window shows; this is the client's rule,
  not a missing request.

`FUN_14047a140(unit)`, which the talk handler calls first, sets `unit + 0x18a8` to 1 and `unit + 0x3608` to
`GameFormula` `0x178`'s value in seconds (3 when the row is missing), and `world + 0x6f98` to 1 when the unit is the
player. What reads them was not traced `[unproven]`.

## Not read

`FUN_1403ebe80` (the range test's other outputs), `FUN_1405592f0` (the move toward the unit), `FUN_1403dd1c0`,
what reads `FUN_14047a140`'s fields (§3.3), the list at `world + 0x6738`, the prompts at `world + 0x7f20`, and what `FUN_14045a950` returns
beyond "below 1 refuses".
