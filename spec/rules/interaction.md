---
title: Interacting with units: the activation table, the interact target and what an activation sends
status: derived
date: 2026-12-23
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
  - FUN_14047a060
  - FUN_1405a8d40
  - FUN_1405592f0
  - FUN_1405598d0
  - FUN_140559920
  - FUN_1403ebe80
  - FUN_1403ad690
  - FUN_140396940
  - FUN_140459330
---

# Interacting with units

How the client decides what a unit offers, which unit the Interact key acts on, and what acting on it does. Which
activations a unit has (`FUN_140479560`) is in `creature-presentation.md` §3.5; the keys and clicks that lead here
are in `key-bindings.md` §6.10.4.

**In Openstar**: `openstar-lua`'s `activation` (the rows), `interaction` (§2, §3) and `auto_walk` (§3.4); the head of
`interaction.rs` lists what differs.

## 1. The activation table (`0x140c48150`)

102 rows of 0x48 bytes, read from the binary `[data]`. Each unit holds its own copy at `unit + 0x1910`
(`FUN_14046c300` copies the whole table, then `FUN_140479560` turns rows on), and `unit + 0x1908` points at the
row that currently stands for the unit, the last row (101, no name) when it offers nothing.

| Offset | Type | Meaning |
|--------|------|---------|
| `+0x00` | i32 | the row's index, the activation id sent in 0x07EA |
| `+0x04` | u8 | on for this unit (0 in the static table, set by `FUN_140479560`) |
| `+0x05..+0x0d` | u8 each | flags, the nine digits in the table below, in order. `+0x05` (first): the row also serves a dead unit, and `+0x06` (second) one hostile to the player (§1.3). `+0x08` (fourth): the unit pulses, and `+0x0a` (sixth): it may be outlined ([unit-highlight.md](unit-highlight.md)). `+0x09` (fifth digit): out of range, the player is sent toward the unit instead of failing (§3). `+0x0b` (seventh): the row shows an overhead icon (`FUN_140478fd0`). `+0x0c` (eighth): the row belongs to a path: its icon model is the player's path's, and so is the end of its name on the maps ([minimap-markers.md](minimap-markers.md) §1). `+0x0d` (ninth): `FUN_1403dd1c0(world, unit)` runs after a successful activation. `+0x07` (third) shows the callout (`FUN_1404792b0`) |
| `+0x10` | f32 | the range in metres; 0 or less means 5 |
| `+0x18` | wchar* | the overhead icon model (`UI\Interface\Overheads\...`) |
| `+0x20`, `+0x28` | wchar* | the cursor's name in range and out of range ([mouse-cursors.md](mouse-cursors.md) §3) |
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

Which rows a unit has on is §1.1 to §1.1b, and which of them stands for it §1.3. What the quests' own rows (37, 39, 95, 96)
ask of an objective is in [quests.md](quests.md) §2.4, and the public events' (25, 37, 97, 98) in
[public-events.md](public-events.md) §5.1.

### 1.1 Which `Creature2.activationFlags` bit is which row

`FUN_140479560`, on `unit + 0x2c` `[code]`:

| Bit | Row | Bit | Row |
|-----|-----|-----|-----|
| `0x1` | 66 `Bank` | `0x40000` | 76 `ItemAuctionhouse`, unless `world + 0x7f68` bit 0 |
| `0x2` | 5 `HousingBroker` | `0x80000` | 73 `WarPartyBank` |
| `0x4` | 6 `HousingDoor` | `0x100000` | 80 `HousingMannequin` |
| `0x8` | 7 `HousingVendor` | `0x200000` | 78 `Chair` |
| `0x10` | 42 `Trainer` | `0x400000` | 79 `EngravingStation` |
| `0x20` | 34 `ExplorerInterest`, for an Explorer | `0x800000` | 81 `CityDirections`, when the unit has directions (`FUN_1403a9da0`) |
| `0x40` | 26 `Collect`, for a Settler, with the row's `+0x07` and `+0x0c` set too | `0x1000000` | 88 `Fortune` |
| `0x100` | 70 `GuildRegistrar` | `0x4000000` | 84 `CommunityRegistrar` |
| `0x200` | 71 `WarPartyRegistrar` | `0x8000000` | 85 `ContractBoard` |
| `0x1000` | 69 `Dye` | `0x10000000` | 67 `SharedRealmBank` |
| `0x2000` | 8 `HousingGuildBroker` | `0x20000000` | 86 `Barber` |
| `0x4000` | 9 `HousingUpkeep` | `0x40000000` | 87 `MasterCraftsman` |
| `0x8000` | 72 `GuildBank` | `0x80000000` | 99 `Discovery` |
| `0x10000` | 74 `SettlerMinfrastructure`, for a Settler | `0x800` | none: takes 39 `Interact` (from a prerequisite) and 50 `Spell` away |
| `0x20000` | 75 `CommodityMarketplace`, unless `world + 0x7f68` bit 1 | | |

It reads neither `0x80`, `0x400` (a vendor that repairs) nor `0x2000000`. The creatures with `0x2000000` are the C.R.E.D.D.
exchanges `[table]`, but no instruction in the client writes row 82's `+0x04` (`unit + 0x3024`), so that row is never on.

### 1.1a The other rows (`FUN_140479560`) `[code]`

In the order the function takes them; "ends" leaves the rows after it off:

1. 64 `Loot` for a drop the loot manager lets the player take. A player (kind 20) then has only 77 `Resurrect`, when
   friendly, dead and `world + 0x1b6c & 4` with `world + 0x1b84` 0. A unit without a creature row ends here.
2. 89 and 90 for a Scientist, by what is left to scan (`FUN_140570c90`, [0x08B3](../protocol/0x08B3-PathMessage08B3.md)). 95 `QuestKill` or 96 `QuestTarget` (`FUN_1405a92c0`): an active
   quest without `Quest2.flags` 0x80000 has an open objective with flag 0x80 that wants the unit (`FUN_140550c50`):
   95 for types 2 (its creature), 8 and 16 (its target group), 15 (what `unit + 0x138` names) and 46 (a hostile unit of
   that level); 96 for types 3, 9, 12 and 21 (its creature), 23 (its target group) and an objective's group at `+0x30`.
   100 `InstanceLockbox` for `Creature2.uiFlags` 0x100000 or 0x200000.
3. Ends for a unit another player has tagged (`FUN_140482450`), `uiFlags` 0x4000, and an animation condition that
   failed (`unit + 0x1900` 1).
4. The path rows, by the player's path: Settler 28 (not read) and 30 for a depot of a live hub (`FUN_1403d3950`);
   Soldier 32 and 33 (`FUN_140570810`, below, or `FUN_140570990` without a mission of its own); Explorer 2
   (`FUN_140722830`) and 34 or the one `FUN_140571850` gives; Scientist 29 for an experimentation whose mission (type
   0x16) the player holds and has not completed. Then 1 `MTXChest` for kind 36, unless it is tagged by another and holds
   (`FUN_14045bd30`).
5. Ends when `FUN_14046c6a0` holds the unit back; the path rows of step 4 are among those that let it through.
6. The quest rows (`FUN_1405a8d40`, §1.1b). 37 `TalkTo` (`FUN_1405fc800`, `FUN_140553110`) only for the open objective of an
   active quest that sends the player to talk to the unit: type 3 its creature, type 18 its target group (any unit for
   `data` 0) while the unit has a bit of its own and it is not set. **No column of the creature turns 37 on**: `gossipSetId`
   and the greetings do not. 39 `Interact` (`FUN_1405fc900`) for an open objective of type 9 with its creature.
7. 25, 97 and 98 of the public events (`FUN_1405f5860`; an event's objective can also give 37). 10 `ProgressClick` for `def + 0x130` while a CSI runs.
8. 43 `TradeskillTrainer` for a player of level 10, 44 `CraftingStation` for one of level 10 with that tradeskill active
   (`FUN_1403a0e80`; a station of all ones takes any). 49 `Vendor`, its prerequisite passing. 45..48 by the taxi node.
   40 for a conversion group of kind 0, 41 for kinds 1 and 3, a group with flag 1 only for a Settler.
9. 24 `MissionGiver` (`FUN_140480580`). 3 `Door` for a creature of `CreationTypeEnum` 4, or by its `PathExplorerDoor` row
   (`FUN_140722930`). 94 `SoldierKill`. 26 `Collect` for `CreationTypeEnum` 8. 64 for kind 1. 27 `Vehicle`.
   36 `InstancePortal` for `instancePortalTypeEnum` 1 and 3.
10. 50 `Spell` when the activation spell (§3.1) is not 0 and the unit has no datacube. 39 once more for `questAnimStateId`
    (`FUN_1405a8b30`: the quest active, not achieved, the objective not done) and for `prerequisiteIdAnimState` passing. 38 `Datacube`
    while not found. 4 `BindPoint` (`FUN_14045b830`). 65 for `uiFlags` 0x20000, 68 for `CreationTypeEnum` 12, 83 for kind 5
    with a `tradeskillHarvestingInfoId`.

A player in a raid (`world + 0x6c50`, `+0x08` bit 1) is only shown the quests with `Quest2.flags` 0x40000 in steps 2, 6 and 10.

`FUN_140570810`, on `pathMissionIdSoldier` (`def + 0x148`), a mission of the current episode: for a holdout (type 0) by its
event's mode, 0 and not complete gives 32, or 33 for a tower defense (event type 4), and 1 (setup) gives 33 for a tower
defense; for any other type 32 while neither complete nor with state bit 0.

### 1.1b The quest rows (`FUN_1405a8d40`) `[code]`

For each quest the creature receives: 11 when it is achieved, or with `Quest2.flags` 1 when it could be taken; else 61 while
it is active, 63 for a tradeskill quest (type 5).

For each quest it gives, with the check `FUN_140552550(quest, 0xffffdfff)`:

- Flag 0x800: 12 `QuestInstant` when the check passes, nothing otherwise.
- Flag 0x400 and passing, but not in the inactive list (quest manager `+0x28`, [quests.md](quests.md)): nothing.
- Active or achieved: by type 5 62, type 3 60; in an episode (other than 1, `FUN_1405533c0`) 57, 58 or 59; flag 0x20 52; else by
  `questRepeatPeriodEnum` 51, 53, 54, 55, 56.
- Passing: the same way 17, 18, 13 (14, 15), 19, 16, 20, 21, 22, 23.
- Failing, but within 5 levels of the player and passing with only the level left out (mask 0xfffffffd): 93 for type 5, 91 in
  an episode, else 92.

A quest its giver also receives turns on both its rows. A quest with `subMissionPathType` below 4 sets the row's path flag
`+0x0c`, but for 51 and 62: they keep it off, and their icon (`+0x18`) becomes the player's path's for a quest in progress
(`0x140b03988`, `0x1405a924b`..`0x1405a9278`).

So a path's quest that is taken and handed in at once (`Quest2.flags` 1, the Scientist's 10076) has 11 on beside 16, with the
path flag on both: 11 stands for the giver, and shows the path's icon and callout instead of the tick and none (real-client
capture of 2026-12-25).

`Unit:GetActivationState` (`FUN_140656be0`) gives a table for each row that is on, by its name (`+0x38`), of booleans:
`bIsActive` (`+0x04`), `bCanInteract` (a handler at `+0x40`), `bUseableWhenDead` (`+0x05`), `bUseableWhenHostile` (`+0x06`),
`bShowCallout` (`+0x07`), `bClickToMove` (`+0x09`), `bIsHighlightable` (`+0x0a`), `bShowOverhead` (`+0x0b`) and
`bUsePlayerPath` (`+0x0c`). A missing unit raises "invalid unit".

### 1.2 Prompt texts

The rows' text ids (`+0x30`), read from the table `[data]`, with their English text `[table]`:

| Text | Rows |
|---|---|
| 166604 "Talk to $n" | 8, 9, 11 to 23 (a quest's receiver and givers), 25, 37, 39, 51 to 63, 70 to 73, 82, 84 |
| 164997 "Activate" | 1, 4, 24, 26, 28, 29, 31, 50, 65 to 67, 69, 74, 78 to 80, 85 to 88, 99 |
| 166834 "Open $n" | 2, 3, 6 |
| 166841 "Buy / Sell" | 5, 7, 40, 41, 49 |
| 166606 "Examine" | 34, 35, 38 |
| 282565 "Take Taxi" | 45 to 48 |
| 166838 "Activate Beacon" | 32, 33 |
| 166843 "Scan" | 89, 90 |
| one row each | 27 166836 "Embark", 30 166837 "Deposit Resources in Depot", 36 166839 "Activate Portal", 42 166840 "Train", 43 282564 "Train Tradeskill", 44 235150 "Craft", 64 166842 "Loot", 68 264776 "Mail", 75 374579 "Commodities Exchange", 76 407854 "Auction House", 77 386458 "Resurrect Target", 81 470547 "Get Directions", 83 628856 "Harvest" |
| none | 0, 10, 91 to 98, 100, 101 |

The unmodified client shows "Talk to Scout Frostfield" at a quest's receiver (recorded 2026-12-24). The creature row's own
text comes from its `genericStringGroupsIdInteractContext` (§2).

### 1.3 The row that stands for the unit (`FUN_14047a060`) `[code]`

At the end of each rebuild, from the lowest row up: one that is on is turned off when the unit is dead (`+0x250`) and the row's
`+0x05` is 0, or when the unit is hostile to the player (`FUN_14045a950` below 1) and the row's `+0x06` is 0. The first left
on is `unit + 0x1908`; the rows above it stay as they are. With none it is row 101. With one, a unit in combat (`+0x2ac`) or
with `unit + 0x1e4` set gets row 0 `Busy` on and in its place. So a dead or hostile NPC offers no quest, a hostile one can still
be a `QuestKill`, and an NPC in combat offers nothing.

### 1.4 The stations in range (`world + 0x66c8`) `[code]`

`FUN_1405a4850(key)` tells whether a station of a kind is in range, off a map that `FUN_1404824c0` keeps from each unit's
frame update (`FUN_14045a640`). It reads five of the unit's rows (row `n` at `unit + 0x1910 + 0x48 * n`): the byte `+0x04`
says that the row is on, `+0x10` is its range, 5 when not positive, and `FUN_1403ad690` compares that with the player's
distance. The keys are the rows' ids:

| Key | Row | On | Asked by |
|-----|-----|----|----------|
| `0x2c` | 44 `CraftingStation` | `unit + 0x2574` | `CraftingLib.IsAtCraftingStation`, crafting |
| `0x43` | 67 `SharedRealmBank` | `unit + 0x2bec` | not read |
| `0x4f` | 79 `EngravingStation` | `unit + 0x2f4c` | `CraftingLib.IsAtEngravingStation`, Runecrafting |
| `0x55` | 85 `ContractBoard` | `unit + 0x30fc` | `ContractsLib.IsAtContractBoard`, `Contract:Accept`, `Contract:Complete` |
| `0x57` | 87 `MasterCraftsman` | `unit + 0x318c` | `CraftingLib.IsAtMasterCraftsman`, universal schematics |

In Openstar: `Units::at_station` (`crates/lua/src/interaction.rs`), which asks the units instead of keeping the map.

## 2. The interact target (`world + 0x6720`)

`FUN_140396a00` runs each frame for a living player and ends in `FUN_1403971c0`. A unit qualifies when its row is
on (`+0x04`) and has a handler (`+0x40`).

1. **The nearby candidate, `world + 0x6728`** (`FUN_140396a00`). The player's target goes first: when it qualifies, and
   either `player.moveToActivate` is on or it is in reach (§3's test), it is the candidate if it lies in the wide cone.
   Else, from the list of units at `world + 0x6738` (count `+0x6740`), a
   unit qualifies if it lies in the narrow cone ahead (GameFormula 0x1B6 degrees wide, 30 by default, out to
   GameFormula 0x1B8 metres, 20) or in the wide cone (GameFormula 0x1B7, 160 degrees, out to GameFormula 0x1B9,
   5 m; the shipped table has 6 m for both reaches `[table]`, so only a target is ever out of a 6 m row's reach here), measured from the player's facing (`unit + 0x12c0`). One in the narrow cone beats one only in the wide
   cone; between two of the same kind the nearer wins. A unit whose model's `vtable + 0x108` test is set is
   skipped. With none, the target is the candidate wherever it is. The list at `+0x6738` holds the units whose row has a
   handler: each unit's frame update (`FUN_140459330`, at `0x140459784`) puts itself on it by `FUN_140396940`, but for the
   player and the unit they control, and `FUN_1403e86c8` empties it each frame `[code]`.
2. **The choice** (`FUN_1403971c0`). Outside automatic mouse mode (`FUN_14055a260` false): the unit under the
   mouse (`world + 0x64c4`) if it qualifies and is within its row's range; else the nearby candidate; else the
   current target if it qualifies. In automatic mouse mode: the unit under the mouse, else the current target,
   else the nearby candidate, with no range test here.
3. When the choice changes (`world + 0x6724` remembers it), `InteractiveUnitChanged` (`US`) fires with the unit
   and the prompt text, formatted with the unit as its argument: `localizedTextId` of the `GenericStringGroups` row
   (`FUN_140200ee0`) that `Creature2.genericStringGroupsIdInteractContext` (`def + 0x134`) names, or without that row
   the activation row's (`+0x30`) `[code][table]`. Checked against the unmodified client: "Summon" (90) at the
   Hoverboard Projector 73419, "Upload" (24) at the Combat Projector 73735, "Detonate $n" (8) at a Sim-Mine, "Activate"
   (2) at a Circuit Switch 74745. `localizedTextIdActivateSpellText` ("Uploading Combat") is not the prompt. With no unit it fires with nil and an empty string.

`GameLib.GetInteractiveUnit` returns this unit.

## 3. Acting on it (`FUN_14039d2c0(world, unitId)`)

Input action 12 Interact (`FUN_1404d9450(world, down)`), for a living player with no placement or cinematic
pending: if there is a CSI that takes the key (`world + 0x7188`, vtable `+0x60`; `client-side-interactions.md` §5) it fires `CSIKeyPressed` (`b`) and stops. With an interact target,
it becomes the target if it is not already, and on the press `FUN_14039d2c0` runs. With none, the prompt at
`world + 0x7f20` (`GameLib.SetInteractHintArrowObject`) is answered instead, on the press and on the release: the arrow of
the object is shown, by its kind (jump table `0x1404d9668`) a path mission's (`FUN_14056f370`), a quest's (`FUN_140553890`
with the extra data `+0x7f28` as the objective), a public event's or its objective's, a unit's (`FUN_14047ea60`), a
challenge's (`FUN_14048d680`) or the nav point's (`FUN_1403aa0a0`).

`FUN_14039d2c0`:

1. Nothing happens unless the player can act (`FUN_1403ad600`), the unit's row is on and has a handler, the row is
   not 101, and the unit is not the CSI's.
2. The range is the row's (`+0x10`, 5 when not positive). `FUN_1403ebe80(world, unit, range, &min, &max, spell)` tests it.
   With an activation spell (`FUN_14046c580`; for row 77 `Resurrect` the player's class row's at `+0x54`) the least and most
   distance are the spell's instead: `activateSpellMinRange` / `activateSpellMaxRange` of the creature (`FUN_1407a1680`; a most of 0 falls back), else
   `Spell4.targetMinRange` / `targetMaxRange`. A spell without a row fails. The distance is `FUN_1403ad690`'s: between the
   two positions, each less its height at `+0x1324`, less both units' hit radii (the display's `hitRadius` at the unit's size, else the race's), and at least 0 `[code]`.
3. Out of range: if the row's `+0x09` is set the player is moved toward the unit (`FUN_1405592f0(world + 0x70b0,
   unit, 3, _, max, _, row == 77)`, §3.4), else the call fails.
4. In range: the handler runs. If it succeeds: `FUN_1403dd1c0(world, unitId)`, the unit's hello ([audio.md](audio.md)), when the row's `+0x0d` is set, the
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
3. The interaction before is closed by its row with an event ([interaction-windows.md](interaction-windows.md) §2 and §3
   have which).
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

### 3.3 Talking `[code]`

The dialog of [0x0357](../protocol/0x0357-DialogStart.md) opens in TopicChoice with the unit's quests and a Goodbye. For a unit
that has only the Goodbye, `FUN_1405546b0` closes it as it builds it, and the closing 0x07EA `{0, 0x65}` goes out with no
window shown.

### 3.4 The walk to a unit out of reach (`world + 0x70b0`) `[code]`

`FUN_1405592f0(mover, unit, command, _, range, _, resurrect)` refuses unless a console variable is on: `player.moveToActivate`
(`0x140c4d250`, on by default), or with `resurrect` `player.moveToTargetOnSelfAOE` (`0x140c4d290`, off by default). Else it resets
the mover, sets kind 2, the unit, the range and the game command (3, ActivateTarget), and runs `FUN_140559920` once.

| Offset | Meaning |
|--------|---------|
| `+0x00` | `player.clickToMove` as last seen (`key-bindings.md` §6.10.4) |
| `+0x04` | kind: -1 none, 0 a point, 1 a unit to follow, 2 a game command, 3 an item, 4 an ability, 5 and 6 a shortcut bar's spell, 7 a context spell |
| `+0x08` | walk this frame |
| `+0x0c` | the unit's id |
| `+0x20` | where to; the unit's place each frame |
| `+0x30`, `+0x34` | the yaw and pitch toward it |
| `+0x3c` | the range |
| `+0x40`, `+0x44` | the action is due, and the ticks before it runs (2) |
| `+0x54` | the game command |
| `+0x5c` | the forward weight, 1 but for kind 1 |
| `+0x60`, `+0x70`, `+0x80` | when to look again whether the figure moved, where it was, whether that is set |

`FUN_140559920`, each world frame:

1. No walking this frame, until step 6 says so. With the player in the air (state bit 0x4) nothing else happens.
2. An action counts down its ticks, then runs and resets the mover: for kind 2 `DAT_140c89d80[command]`'s `vtable + 0x40`. ActivateTarget's
   (`0x14077e2c0`) resurrects a dead friendly player that is the target, when out of combat and the class spell is known, and else calls `FUN_14039d2c0` on the
   player's **target**.
3. The unit gone resets the mover.
4. Every 500 ms the figure counts as stuck if it moved less than sqrt(0.1) m since the last look.
5. In range (`FUN_1403ad690`, from edge to edge) the action is due. Else, stuck, or with the unit more than
   `max(4, 10 d²)` (squared) above or below while the squared distance along the ground `d²` is at most the range itself, the mover resets.
6. Else it walks. On the ground (mode not 1 or 3) the direction leaves the height out.

While it walks, the movement update (`FUN_1403a25c0`) moves the figure forward as MoveForward does and faces it to `+0x30`; the
camera's offset takes up the turn, so the view does not jump. What resets the mover:

- a move key, autorun or a turn key (`0x1403a2edd`). **A jump on the ground does not**: up and down count as a move only while
  swimming or flying. In the air the walk waits;
- the player dead, or crowd control that stops both the move and the turn (that branch clears the fields itself);
- another target (`FUN_14055b0e0`, `0x14055b447`, for kinds above 1);
- an activation in range that succeeds, an attack (`FUN_140397850`), and a trade opening (`FUN_1403a6a40`).

`FUN_140397850` (command 1, `DefaultAttack`) and `FUN_140397ce0` walk to their target the same way, asked of
`player.moveToTargetOnSelfAOE`; Openstar does not build these two.

**A cast out of range** (105) walks as well, and returns 2 (`MovingToCast`), of which nothing is told `[code]`:

| Kind | Started by | Allowed by | Walks into | On arrival |
|---|---|---|---|---|
| 3 | `FUN_1405593e0`, an item (0x0943) | `player.moveToActivate` | the spell's `targetMaxRange` | `FUN_1403998e0` at the same place |
| 4 | `FUN_140559500`, an ability | `player.moveToTargetOnSelfAOE` | `GameFormula` 434 `datafloat0` of it, 0.85 without the row | `FUN_14039a040` |
| 5, 6 | `FUN_140559650`, a shortcut bar's spell | the same | `targetMaxRange` | `FUN_14039ac90`, always of bar 0, or 7 past slot 11, with the player as caster |
| 7 | `FUN_1405597b0`, a context spell | the same | `targetMaxRange` | `FUN_14039b340` |

Only the cast walks. The press of an ability's key asks first (`FUN_1405c9900` state 2, `FUN_14039a040` with its fourth argument
1) and tells the 105, whether `spell.holdToContinueCasting` is on or not; with it off the release then casts, and walks.

With `player.moveToTargetOnSelfAOE` on, a harmful spell round its caster (`targetType` 2) is asked for the range to the caster's
target first, so it walks there too. An ability's walk is left out while `FUN_1405a4ce0` gives something, which is not read.
On arrival the client does not look whether the item is still the one it was; Openstar does.

`FUN_14047a140(unit)`, which the talk handler calls first, sets `unit + 0x18a8` to 1 and `unit + 0x3608` to
`GameFormula` `0x178`'s value in seconds (3 when the row is missing), and `world + 0x6f98` to 1 when the unit is the
player. `FUN_140459330` counts `+0x3608` down each frame and sets `+0x18a8` again when it runs out, so the unit's rows are rebuilt then too `[code]`.

## Not read

`FUN_140480840`, `FUN_1404818e0`, `FUN_140571850`'s other rows, what sets `unit + 0x1e4`, and the prompts at `world + 0x7f20`.
`FUN_14045a950` gives a unit's disposition: 0 hostile, 1 neutral, 2 friendly ([0x0908](../protocol/0x0908-UnitTargetThreat.md)).
