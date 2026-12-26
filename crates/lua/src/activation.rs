//! What a unit offers to do (`unit + 0x1908`, `unit + 0x1910`): the client's 102 activation rows and which of them
//! are on for each unit (`spec/rules/interaction.md` §1, `spec/rules/creature-presentation.md` §3.5).
//!
//! The table at `0x140c48150` is [`ACTIVATION_TABLE`]. `FUN_140479560` turns a unit's rows on from its `Creature2`
//! row and what the player is and has done ([`Units::offered_rows`]); then `FUN_14047a060` picks the one that stands for
//! the unit ([`Units::primary_activation`], [`NONE`] when there is none): the lowest that is on, once those are off that
//! do not serve a dead unit (flag `+0x05` clear) or one hostile to the player (`+0x06` clear), or `Busy` in its place
//! while the unit fights. `FUN_14046c300` rebuilds the rows and fires
//! `UnitActivationTypeChanged` when that row changes. Here every message but the units' movement marks the rows
//! stale, and they are rebuilt once a frame ([`Units::update_interaction`]) or when next asked for. A unit's first
//! build is quiet.
//!
//! What acts on the rows is [`crate::interaction`].
//!
//! **PROVISIONAL / not modelled:**
//! - The rows nothing here decides: 2 `ExplorerDoor`, 24 `MissionGiver`, 28 `SettlerActivate`, 31 and 35 of the Explorer, 32 for a creature without a mission of its own
//!   (`FUN_140570990`), 34 from an Explorer mission (`FUN_140571850`), 89 and 90 of the scanbot (`FUN_140570c90`) and 94
//!   `SoldierKill`. 10 `ProgressClick` needs a running CSI, and none runs here. Nothing in the client turns 82
//!   `CREDDExchange` on.
//! - Doors in `PathExplorerDoor.tbl` (`FUN_140722930`) are taken as any other door.
//! - 81 `CityDirections` needs an entry in the unit's list of directions, which is not checked, nor are the switches
//!   at `world + 0x7f68` that turn 75 and 76 off.
//! - 1 `MTXChest` for a lockbox another player has tagged, 40 and 41 for a conversion group for Settlers only, and the
//!   state at `unit + 0x1e4` that makes a unit `Busy` out of combat.
//! - A prerequisite the store cannot check ([`Units::check_prerequisite`] `None`) counts as passed for an activation
//!   spell and a vendor, and leaves an animation state unknown.

use std::collections::{BTreeSet, HashMap};

use crate::quest_target::OpenObjectives;
use crate::ui_event::EventArg;
use crate::unit::Units;

/// The row for a unit that offers nothing (`0x65`).
pub const NONE: u32 = 101;

/// A row's handler (`+0x40`), by what it does (`spec/rules/interaction.md` §3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handler {
    /// No handler: the row cannot be acted on.
    None,
    Chest,
    Spell,
    Bind,
    HousingContributions,
    HousingDoor,
    Nothing,
    Service,
    HousingUpkeep,
    Talk,
    Collect,
    Vehicle,
    CraftingStation,
    Loot,
    Resurrect,
    Chair,
    TradeskillNode,
}

/// A row of the activation table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActivationRow {
    /// `+0x00`: the activation id 0x07EA carries.
    pub id: u32,
    /// `+0x38`: the key in `Unit:GetActivationState`'s table.
    pub name: &'static str,
    /// `+0x10`: the range in metres; 0 means 5 ([`ActivationRow::reach`]).
    pub range: f32,
    /// `+0x20`: the cursor in range.
    pub cursor: &'static str,
    /// `+0x18`: the overhead icon model, under `UI\Interface\Overheads\`.
    pub icon: &'static str,
    /// `+0x40`.
    pub handler: Handler,
    /// `+0x05..+0x0d`, the first the highest of nine bits.
    flags: u16,
}

impl ActivationRow {
    /// The flag byte at `offset` (`0x05..=0x0d`).
    pub fn flag(&self, offset: u32) -> bool {
        self.flags >> (0x0d - offset) & 1 != 0
    }

    /// How far the row reaches, in metres.
    pub fn reach(&self) -> f32 {
        if self.range > 0.0 { self.range } else { 5.0 }
    }
}

const fn row(
    id: u32,
    name: &'static str,
    range: f32,
    cursor: &'static str,
    icon: &'static str,
    handler: Handler,
    flags: u16,
) -> ActivationRow {
    ActivationRow { id, name, range, cursor, icon, handler, flags }
}

use Handler as H;

/// `0x140c48150`, read from the binary.
#[rustfmt::skip]
pub static ACTIVATION_TABLE: [ActivationRow; 102] = [
    row(0, "Busy", 0.0, "", "", H::None, 0b000001000),
    row(1, "MTXChest", 3.0, "Loot", "", H::Chest, 0b001011000),
    row(2, "ExplorerDoor", 0.0, "PathExplorer", "", H::Spell, 0b001111010),
    row(3, "Door", 0.0, "Hammer", "", H::Spell, 0b001111000),
    row(4, "BindPoint", 0.0, "Recall", "", H::Bind, 0b001011000),
    row(5, "HousingBroker", 6.0, "Feather", "", H::HousingContributions, 0b000011001),
    row(6, "HousingDoor", 8.0, "Interact", "", H::HousingDoor, 0b000010001),
    row(7, "HousingVendor", 500.0, "Vendor", "", H::Nothing, 0b110000001),
    row(8, "HousingGuildBroker", 6.0, "Interact", "UI_CRB_Overhead_A_Vendor.M3", H::Service, 0b000011101),
    row(9, "HousingUpkeep", 6.0, "Interact", "UI_CRB_Overhead_A_Vendor.M3", H::HousingUpkeep, 0b000011100),
    row(10, "ProgressClick", 5.0, "Interact", "", H::Spell, 0b000011000),
    row(11, "QuestReward", 6.0, "QuestReward", "UI_CRB_Overhead_T_Turnin.M3", H::Talk, 0b000011100),
    row(12, "QuestInstant", 0.0, "NewQuest", "", H::Spell, 0b000011000),
    row(13, "QuestNewMain", 6.0, "NewQuest", "UI_CRB_Overhead_A_QuestEpisode.M3", H::Talk, 0b000011100),
    row(14, "QuestNewMain", 6.0, "NewQuest", "UI_CRB_Overhead_A_ZoneStory.M3", H::Talk, 0b000011100),
    row(15, "QuestNewMain", 6.0, "NewQuest", "UI_CRB_Overhead_A_WorldStory.M3", H::Talk, 0b000011100),
    row(16, "QuestNew", 6.0, "NewQuest", "UI_CRB_Overhead_A_Quest.M3", H::Talk, 0b000011100),
    row(17, "QuestNewTradeskill", 6.0, "NewQuest", "UI_CRB_Overhead_A_QuestTradeskill.M3", H::Talk, 0b000011100),
    row(18, "QuestNewPVP", 6.0, "NewQuest", "UI_CRB_Overhead_A_PVP.M3", H::Talk, 0b000011100),
    row(19, "QuestNewRepeatable", 6.0, "NewQuest", "UI_CRB_Overhead_A_QuestRepeat.M3", H::Talk, 0b000011100),
    row(20, "QuestNewDaily", 6.0, "NewQuest", "UI_CRB_Overhead_A_QuestRepeat.M3", H::Talk, 0b000011100),
    row(21, "QuestNewWeekly", 6.0, "NewQuest", "UI_CRB_Overhead_A_QuestRepeat.M3", H::Talk, 0b000011100),
    row(22, "QuestNewMonthly", 6.0, "NewQuest", "UI_CRB_Overhead_A_QuestRepeat.M3", H::Talk, 0b000011100),
    row(23, "QuestNewYearly", 6.0, "NewQuest", "UI_CRB_Overhead_A_QuestRepeat.M3", H::Talk, 0b000011100),
    row(24, "MissionGiver", 0.0, "Interact", "", H::Spell, 0b001011011),
    row(25, "Public Event", 0.0, "Interact", "", H::Spell, 0b001111000),
    row(26, "Collect", 0.0, "Interact", "", H::Collect, 0b001111000),
    row(27, "Vehicle", 5.0, "Interact", "", H::Vehicle, 0b001011000),
    row(28, "SettlerActivate", 0.0, "PathSettler", "", H::Spell, 0b001111010),
    row(29, "ScientistActivate", 6.0, "PathScientist", "", H::Service, 0b001111010),
    row(30, "SettlerImprovement", 6.0, "PathSettler", "", H::Service, 0b001111010),
    row(31, "ExplorerActivate", 0.0, "PathExplorer", "", H::Spell, 0b001111010),
    row(32, "SoldierActivate", 0.0, "PathSoldier", "", H::Spell, 0b001111010),
    row(33, "SoldierBuild", 0.0, "PathSoldier", "", H::Service, 0b001111010),
    row(34, "ExplorerInterest", 0.0, "PathExplorer", "", H::Spell, 0b001111010),
    row(35, "ExplorerInterest", 0.0, "PathExplorer", "", H::Spell, 0b001111010),
    row(36, "InstancePortal", 6.0, "Instance", "", H::Spell, 0b001011000),
    row(37, "TalkTo", 6.0, "Gossip", "UI_CRB_Overhead_A_Chat.M3", H::Talk, 0b000011101),
    row(38, "Datacube", 0.0, "Interact", "", H::Spell, 0b001111000),
    row(39, "Interact", 0.0, "Interact", "", H::Spell, 0b001111000),
    row(40, "ConvertItem", 6.0, "Vendor", "UI_CRB_Overhead_A_ResourceConversion.M3", H::Service, 0b000011101),
    row(41, "ConvertRep", 6.0, "Vendor", "UI_CRB_Overhead_A_ReputationConversion.M3", H::Service, 0b000011101),
    row(42, "Trainer", 6.0, "Loot", "UI_CRB_Overhead_A_Trainer.M3", H::Service, 0b000011101),
    row(43, "TradeskillTrainer", 6.0, "Vendor", "UI_CRB_Overhead_A_Tradeskill.M3", H::Service, 0b000011101),
    row(44, "CraftingStation", 6.0, "Interact", "UI_CRB_Overhead_A_Tradeskill.M3", H::CraftingStation, 0b000011100),
    row(45, "Shuttle", 6.0, "Interact", "UI_CRB_Overhead_A_Shuttlemaster.m3", H::Service, 0b000011101),
    row(46, "FlightPathSettler", 6.0, "Interact", "UI_CRB_Overhead_A_SettlerFlightmaster.M3", H::Service, 0b000011101),
    row(47, "FlightPathNew", 6.0, "Interact", "UI_CRB_Overhead_A_Flightmaster.M3", H::Service, 0b000011101),
    row(48, "FlightPath", 6.0, "Interact", "UI_CRB_Overhead_AC_Flightmaster.M3", H::Service, 0b000011101),
    row(49, "Vendor", 6.0, "Vendor", "UI_CRB_Overhead_A_Vendor.M3", H::Service, 0b000011101),
    row(50, "Spell", 3.0, "Interact", "", H::Spell, 0b100011000),
    row(51, "QuestGiving", 6.0, "Gossip", "UI_CRB_Overhead_AC_Quest.M3", H::Talk, 0b000011100),
    row(52, "QuestGivingRepeatable", 6.0, "Gossip", "UI_CRB_Overhead_AC_QuestRepeat.M3", H::Talk, 0b000011100),
    row(53, "QuestGivingDaily", 6.0, "Gossip", "UI_CRB_Overhead_AC_QuestRepeat.M3", H::Talk, 0b000011100),
    row(54, "QuestGivingWeekly", 6.0, "Gossip", "UI_CRB_Overhead_AC_QuestRepeat.M3", H::Talk, 0b000011100),
    row(55, "QuestGivingMonthly", 6.0, "Gossip", "UI_CRB_Overhead_AC_QuestRepeat.M3", H::Talk, 0b000011100),
    row(56, "QuestGivingYearly", 6.0, "Gossip", "UI_CRB_Overhead_AC_QuestRepeat.M3", H::Talk, 0b000011100),
    row(57, "QuestGivingEpisode", 6.0, "Gossip", "UI_CRB_Overhead_AC_QuestEpisode.M3", H::Talk, 0b000011100),
    row(58, "QuestGivingZoneEpisode", 6.0, "Gossip", "UI_CRB_Overhead_AC_ZoneStory.M3", H::Talk, 0b000011100),
    row(59, "QuestGivingWorldEpisode", 6.0, "Gossip", "UI_CRB_Overhead_AC_WorldStory.M3", H::Talk, 0b000011100),
    row(60, "QuestGivingPVP", 6.0, "Gossip", "UI_CRB_Overhead_AC_PVP.M3", H::Talk, 0b000011100),
    row(61, "QuestReceiving", 6.0, "QuestContinue", "UI_CRB_Overhead_AC_Quest.M3", H::Talk, 0b000011100),
    row(62, "QuestGivingTradeskill", 6.0, "Gossip", "UI_CRB_Overhead_AC_QuestTradeskill.M3", H::Talk, 0b000011100),
    row(63, "QuestReceivingTradeskill", 6.0, "QuestContinue", "UI_CRB_Overhead_AC_QuestTradeskill.M3", H::Talk, 0b000011100),
    row(64, "Loot", 0.0, "Loot", "", H::Loot, 0b000011000),
    row(65, "Mannequin", 6.0, "Interact", "", H::Service, 0b000011000),
    row(66, "Bank", 6.0, "Interact", "UI_CRB_Overhead_A_Bank.M3", H::Service, 0b000011100),
    row(67, "SharedRealmBank", 6.0, "Interact", "UI_CRB_Overhead_A_Bank_Shared.M3", H::Service, 0b000011100),
    row(68, "Mail", 6.0, "Interact", "UI_CRB_Overhead_A_Mailbox.M3", H::Service, 0b000011100),
    row(69, "Dye", 6.0, "Interact", "UI_CRB_Overhead_A_DyeSpecialist.M3", H::Service, 0b000011101),
    row(70, "GuildRegistrar", 6.0, "Interact", "UI_CRB_Overhead_A_GuildRegistrar.M3", H::Service, 0b000011101),
    row(71, "WarPartyRegistrar", 6.0, "Interact", "UI_CRB_Overhead_A_GuildRegistrar.M3", H::Service, 0b000011101),
    row(72, "GuildBank", 6.0, "Interact", "UI_CRB_Overhead_A_GuildBank.M3", H::Service, 0b000011101),
    row(73, "WarPartyBank", 6.0, "Interact", "UI_CRB_Overhead_A_GuildBank.M3", H::Service, 0b000011101),
    row(74, "SettlerMinfrastructure", 0.0, "PathSettler", "", H::Spell, 0b001111100),
    row(75, "CommodityMarketplace", 6.0, "Interact", "UI_CRB_Overhead_A_CommoditesExchange.M3", H::Service, 0b000011101),
    row(76, "ItemAuctionhouse", 6.0, "Interact", "UI_CRB_Overhead_A_AuctionHouse.M3", H::Service, 0b000011101),
    row(77, "Resurrect", 20.0, "Interact", "", H::Resurrect, 0b100011000),
    row(78, "Chair", 0.1, "Interact", "", H::Chair, 0b001011000),
    row(79, "EngravingStation", 6.0, "Interact", "UI_CRB_Overhead_A_RuneCraftingStation.M3", H::Service, 0b000011100),
    row(80, "HousingMannequin", 6.0, "Interact", "", H::Service, 0b000011000),
    row(81, "CityDirections", 6.0, "Interact", "UI_CRB_Overhead_A_CityDirections.M3", H::Service, 0b000011100),
    row(82, "CREDDExchange", 6.0, "Interact", "UI_CRB_Overhead_A_Vendor.m3", H::Service, 0b000011101),
    row(83, "TradeskillNode", 6.0, "Interact", "", H::TradeskillNode, 0b010011000),
    row(84, "CommunityRegistrar", 6.0, "Interact", "UI_CRB_Overhead_A_HousingTeleporter.M3", H::Service, 0b000011101),
    row(85, "ContractBoard", 6.0, "NewQuest", "UI_CRB_Overhead_A_Contracts.M3", H::Service, 0b000011100),
    row(86, "Barber", 6.0, "Interact", "UI_CRB_Overhead_A_DyeSpecialist.M3", H::Service, 0b000011100),
    row(87, "MasterCraftsman", 6.0, "Interact", "UI_CRB_Overhead_A_Tradeskill.M3", H::Service, 0b000011100),
    row(88, "Fortune", 6.0, "Interact", "UI_CRB_Overhead_A_Vendor_Lopp.M3", H::Service, 0b000011100),
    row(89, "ScientistScannable", 0.0, "", "", H::None, 0b110001010),
    row(90, "ScientistRawScannable", 0.0, "", "", H::None, 0b110001010),
    row(91, "QuestNewMainSoon", 0.0, "", "UI_CRB_Overhead_U_Quest.M3", H::None, 0b000000100),
    row(92, "QuestNewSoon", 0.0, "", "UI_CRB_Overhead_U_Quest.M3", H::None, 0b000000100),
    row(93, "QuestNewSoonTradeskill", 0.0, "", "UI_CRB_Overhead_U_Tradeskill.M3", H::None, 0b000000100),
    row(94, "SoldierKill", 0.0, "", "", H::None, 0b010000010),
    row(95, "QuestKill", 0.0, "", "", H::None, 0b010000000),
    row(96, "QuestTarget", 0.0, "", "", H::None, 0b010000000),
    row(97, "PublicEventKill", 0.0, "", "", H::None, 0b010000000),
    row(98, "PublicEventTarget", 0.0, "", "", H::None, 0b010000000),
    row(99, "Discovery", 0.0, "Interact", "", H::None, 0b001111000),
    row(100, "InstanceLockbox", 0.0, "", "", H::None, 0b000001000),
    row(101, "", 0.0, "", "", H::None, 0b000001000),
];

/// The rows of `ACTIVATION_TABLE` this module and `crate::interaction` name.
pub mod rows {
    pub const BUSY: u32 = 0;
    pub const MTX_CHEST: u32 = 1;
    pub const DOOR: u32 = 3;
    pub const BIND_POINT: u32 = 4;
    pub const QUEST_REWARD: u32 = 11;
    pub const QUEST_INSTANT: u32 = 12;
    pub const QUEST_NEW_EPISODE: u32 = 13;
    pub const QUEST_NEW_ZONE_STORY: u32 = 14;
    pub const QUEST_NEW_WORLD_STORY: u32 = 15;
    pub const QUEST_NEW: u32 = 16;
    pub const QUEST_NEW_TRADESKILL: u32 = 17;
    pub const QUEST_NEW_PVP: u32 = 18;
    pub const QUEST_NEW_REPEATABLE: u32 = 19;
    pub const QUEST_NEW_DAILY: u32 = 20;
    pub const PUBLIC_EVENT: u32 = 25;
    pub const COLLECT: u32 = 26;
    pub const VEHICLE: u32 = 27;
    pub const SCIENTIST_ACTIVATE: u32 = 29;
    pub const SETTLER_IMPROVEMENT: u32 = 30;
    pub const SOLDIER_ACTIVATE: u32 = 32;
    pub const SOLDIER_BUILD: u32 = 33;
    pub const EXPLORER_INTEREST: u32 = 34;
    pub const INSTANCE_PORTAL: u32 = 36;
    pub const TALK_TO: u32 = 37;
    pub const DATACUBE: u32 = 38;
    pub const INTERACT: u32 = 39;
    pub const CONVERT_ITEM: u32 = 40;
    pub const CONVERT_REP: u32 = 41;
    pub const TRAINER: u32 = 42;
    pub const TRADESKILL_TRAINER: u32 = 43;
    pub const CRAFTING_STATION: u32 = 44;
    pub const SHUTTLE: u32 = 45;
    pub const FLIGHT_PATH_SETTLER: u32 = 46;
    pub const FLIGHT_PATH_NEW: u32 = 47;
    pub const FLIGHT_PATH: u32 = 48;
    pub const VENDOR: u32 = 49;
    pub const SPELL: u32 = 50;
    pub const QUEST_GIVING: u32 = 51;
    pub const QUEST_GIVING_REPEATABLE: u32 = 52;
    pub const QUEST_GIVING_DAILY: u32 = 53;
    pub const QUEST_GIVING_EPISODE: u32 = 57;
    pub const QUEST_GIVING_ZONE_STORY: u32 = 58;
    pub const QUEST_GIVING_WORLD_STORY: u32 = 59;
    pub const QUEST_GIVING_PVP: u32 = 60;
    pub const QUEST_RECEIVING: u32 = 61;
    pub const QUEST_GIVING_TRADESKILL: u32 = 62;
    pub const QUEST_RECEIVING_TRADESKILL: u32 = 63;
    pub const LOOT: u32 = 64;
    pub const MANNEQUIN: u32 = 65;
    pub const BANK: u32 = 66;
    pub const REALM_BANK: u32 = 67;
    pub const MAIL: u32 = 68;
    pub const DYE: u32 = 69;
    pub const GUILD_REGISTRAR: u32 = 70;
    pub const WAR_PARTY_REGISTRAR: u32 = 71;
    pub const GUILD_BANK: u32 = 72;
    pub const WAR_PARTY_BANK: u32 = 73;
    pub const SETTLER_MINFRASTRUCTURE: u32 = 74;
    pub const RESURRECT: u32 = 77;
    pub const TRADESKILL_NODE: u32 = 83;
    pub const BARBER: u32 = 86;
    pub const QUEST_NEW_EPISODE_SOON: u32 = 91;
    pub const QUEST_NEW_SOON: u32 = 92;
    pub const QUEST_NEW_TRADESKILL_SOON: u32 = 93;
    pub const QUEST_KILL: u32 = 95;
    pub const QUEST_TARGET: u32 = 96;
    pub const PUBLIC_EVENT_KILL: u32 = 97;
    pub const PUBLIC_EVENT_TARGET: u32 = 98;
    pub const DISCOVERY: u32 = 99;
    pub const SCIENTIST_SCANNABLE: u32 = 89;
    pub const SCIENTIST_RAW_SCANNABLE: u32 = 90;
    pub const INSTANCE_LOCKBOX: u32 = 100;
}

/// `Creature2.activationFlags` (`+0x158`, `unit + 0x2c`) bits and the row each turns on for any player
/// (`FUN_140479560`). It reads neither 0x80 (see [`Units::callout`]) nor 0x2000000, and 0x400 turns no row on (every vendor repairs: `spec/protocol/0x014C-VendorRepair.md`).
pub const FLAG_ROWS: [(u32, u32); 24] = [
    (0x1, 66),
    (0x2, 5),
    (0x4, 6),
    (0x8, 7),
    (0x10, rows::TRAINER),
    (0x100, rows::GUILD_REGISTRAR),
    (0x200, rows::WAR_PARTY_REGISTRAR),
    (0x1000, 69),
    (0x2000, 8),
    (0x4000, 9),
    (0x8000, 72),
    (0x2_0000, 75),
    (0x4_0000, 76),
    (0x8_0000, 73),
    (0x10_0000, 80),
    (FLAG_CHAIR, 78),
    (0x40_0000, 79),
    (0x80_0000, 81),
    (0x100_0000, 88),
    (0x400_0000, 84),
    (0x800_0000, 85),
    (0x1000_0000, 67),
    (0x2000_0000, 86),
    (0x4000_0000, 87),
];
/// `Creature2.activationFlags` 0x200000: 78 `Chair`.
pub const FLAG_CHAIR: u32 = 0x20_0000;
/// `Creature2.activationFlags` 0x80000000: 99 `Discovery`.
const FLAG_DISCOVERY: u32 = 0x8000_0000;
/// `Creature2.activationFlags` for a player on the Explorer's path (34) and the Settler's (26 and 74).
const FLAG_EXPLORER: u32 = 0x20;
const FLAG_SETTLER_COLLECT: u32 = 0x40;
const FLAG_SETTLER_MINFRASTRUCTURE: u32 = 0x1_0000;
/// `Creature2.activationFlags` 0x400, `Repair`: no callout; and 0x80, which gives any row the path's
/// (`FUN_1404792b0`).
const FLAG_REPAIR: u32 = 0x400;
const FLAG_PATH_CALLOUT: u32 = 0x80;
/// `Creature2.activationFlags` 0x800: neither its spells nor its prerequisite turn a row on (50, 39).
const FLAG_NO_SPELL_ROW: u32 = 0x800;
/// `Creature2.uiFlags` 0x100000 and 0x200000: 100 `InstanceLockbox`.
const UI_FLAG_INSTANCE_LOCKBOX: u32 = 0x30_0000;
/// `Creature2.uiFlags` 0x4000: cannot be a target, and offers nothing but the quests' marks and row 100.
pub(crate) const UI_FLAG_UNTARGETABLE: u32 = 0x4000;
/// `Creature2.uiFlags` 0x20000: 65 `Mannequin`.
const UI_FLAG_MANNEQUIN: u32 = 0x2_0000;
/// `Creature2.uiFlags` 0x80: held back unless one of [`GATE_ROWS`] is on (`FUN_14046c6a0`).
const UI_FLAG_CONDITIONAL_INTERACT: u32 = 0x80;

/// The u32 list at `0x140c593f0`.
const GATE_ROWS: [u32; 11] = [0x02, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x59, 0x5a];

/// Unit kinds (`unit + 0x80`).
const KIND_CHEST: u32 = 1;
const KIND_DOOR: u32 = 4;
const KIND_HARVEST: u32 = 5;
const KIND_COLLECTIBLE: u32 = 8;
const KIND_MAILBOX: u32 = 12;
pub(crate) const KIND_PINATA_LOOT: u32 = 18;
const KIND_PLAYER: u32 = 20;
/// `AP_State0_Idle` and `AP_State1_Idle` (`ModelSequence.tbl`).
const AP_STATE0: u32 = 1118;
const AP_STATE1: u32 = 1120;
const KIND_DESTRUCTIBLE_DOOR: u32 = 30;
const KIND_LOCKBOX: u32 = 36;

/// `Quest2.type` 3 and 5.
const QUEST_TYPE_PVP: u32 = 3;
const QUEST_TYPE_TRADESKILL: u32 = 5;
/// `Quest2.flags`: 0x20 repeatable, 0x800 taken with a spell instead of a talk.
const QUEST_REPEATABLE: u32 = 0x20;
const QUEST_INSTANT: u32 = 0x800;
/// `Quest2.flags` 0x400: its givers have no mark for it until it is in the inactive list (quest manager `+0x28`).
const QUEST_UNANNOUNCED: u32 = 0x400;
/// `Quest2.flags` 0x40000: goes on in a raid.
const QUEST_IN_RAIDS: u32 = 0x4_0000;
/// The episode id that stands for none (`FUN_1405533c0`).
const EPISODE_NONE: u32 = 1;
/// How many levels ahead of the player a quest shows as coming soon.
const SOON_LEVELS: u32 = 5;
/// The level from which the tradeskill trainers and the crafting stations serve.
const TRADESKILL_LEVEL: u32 = 10;
/// `PathMission.pathMissionTypeEnum` 22: an experimentation.
pub(crate) const MISSION_EXPERIMENTATION: u32 = 0x16;
/// `PathSoldierEvent.pathSoldierEventType` 4: a tower defense.
const SOLDIER_EVENT_TOWER_DEFENSE: u32 = 4;
/// The active path (`DAT_140c65970 + 8`).
const PATH_SOLDIER: u32 = 0;
const PATH_SETTLER: u32 = 1;
const PATH_SCIENTIST: u32 = 2;
const PATH_EXPLORER: u32 = 3;
/// `Episode.flags`.
const EPISODE_WORLD_STORY: u32 = 0x20;
const EPISODE_ZONE_STORY: u32 = 0x40;

/// `FUN_140552550`'s mask for an NPC's offer ([`crate::dialog`]).
const NPC_CHECK_MASK: u32 = !0x2000;
/// The same with the level left out, for a quest coming soon.
const SOON_CHECK_MASK: u32 = !0x2;

/// The factions `bindPointFactionEnum` 1 and 2 ask for.
const EXILE: u32 = 167;
const DOMINION: u32 = 166;

/// What the activation rows read of a `Creature2.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CreatureActivation {
    /// `activationFlags` (`+0x158`).
    pub flags: u32,
    /// `spell4IdActivate00..03` with `prerequisiteIdActivateSpell00..03`.
    pub spells: [(u32, u32); 4],
    /// `activateSpellMinRange` and `activateSpellMaxRange`, which go before the spell's own unless the latter is 0.
    pub spell_range: (f32, f32),
    /// `activateSpellCastTime`, `localizedTextIdActivateSpellText` and `spell4VisualGroupIdActivateSpell`: how long a cast
    /// of those spells at it takes, what its bar says and what it shows (`FUN_14053d1f0`), each 0 for the spell's own.
    pub cast_time_ms: u32,
    pub cast_text: u32,
    pub cast_visuals: u32,
    /// The prompt's text, 0 for the row's own: the `localizedTextId` of the `GenericStringGroups` row that
    /// `genericStringGroupsIdInteractContext` (`def + 0x134`) names (`0x140397405`).
    pub prompt: u32,
    /// `tradeSkillIdTrainer`.
    pub tradeskill_trainer: u32,
    /// `tradeSkillIdStation`, all ones for any tradeskill's.
    pub tradeskill_station: u32,
    /// `questAnimStateId`, `questAnimObjectiveIndex`.
    pub quest_anim: (u32, u32),
    /// `prerequisiteIdAnimState`.
    pub anim_prerequisite: u32,
    /// `modelSequenceIdAnimationPriority00..04` with `prerequisiteIdPriority00..04` (`def + 0xd0`).
    pub sequences: [(u32, u32); 5],
    /// `bindPointId`.
    pub bind_point: u32,
    /// `resourceConversionGroupId`.
    pub conversion_group: u32,
    /// `taxiNodeId`.
    pub taxi_node: u32,
    /// `pathScientistExperimentationId`.
    pub experimentation: u32,
    /// `pathMissionIdSoldier` (`def + 0x148`).
    pub soldier_mission: u32,
    /// `datacubeId`.
    pub datacube: u32,
    /// `datacubeVolumeId`.
    pub datacube_volume: u32,
    /// `instancePortalId`.
    pub instance_portal: u32,
    /// Its `InstancePortal.instancePortalTypeEnum`, `None` without the row.
    pub instance_portal_type: Option<u32>,
    /// `Creature2Affiliation.miniMapMarkerId` of `creature2AffiliationId` (`def + 0x108`), 0 for none
    /// ([`crate::minimap_markers`]).
    pub affiliation_marker: u32,
    /// `creature2AffiliationId` (`def + 0x100`'s icon, [`ActivationTables::affiliation_icons`]).
    pub affiliation: u32,
    /// `spell4VisualGroupIdAttached` (`def + 0x168`): the visuals it carries, 0 for none.
    pub attached_visuals: u32,
    /// `donutDrawDistance` (`def + 0x16c`): how far off its callout shows, `None` (-1) for the rows' own range.
    pub callout_range: Option<f32>,
    /// `archiveArticleIdInteractUnlock`.
    pub archive_article: u32,
    /// `item2IdMTXKey00..01`.
    pub key_items: [u32; 2],
    /// `tradeskillHarvestingInfoId`'s row (`def + 0xa8`) and the tradeskill of its tier.
    pub harvest: Option<Harvest>,
    /// How many seats `unitVehicleId`'s `UnitVehicle` row has.
    pub seats: u32,
}

/// What harvesting a node asks for (`TradeskillHarvestingInfo.tbl`, `TradeskillTier.tbl`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Harvest {
    /// `TradeskillTier.tradeSkillId`.
    pub tradeskill: u32,
    /// `TradeskillHarvestingInfo.prerequisiteId`.
    pub prerequisite: u32,
    /// `TradeskillHarvestingInfo.miniMapMarkerId` ([`crate::minimap_markers`]).
    pub marker: u32,
}

/// The tables the activation rows read.
#[derive(Debug, Clone, Default)]
pub struct ActivationTables {
    /// The `Creature2.tbl` rows that offer anything, by id.
    pub creatures: HashMap<u32, CreatureActivation>,
    /// The texts of the prompts (the creatures' and [`PROMPT_TEXTS`]) and of the creatures' cast bars, by id.
    pub prompts: HashMap<u32, String>,
    /// `Creature2.unitRaceId` (`unit + 0xd0`) by creature, without the 0s ([`crate::quest_target`]).
    pub unit_races: HashMap<u32, u32>,
    /// `BindPoint.bindPointFactionEnum` by id.
    pub bind_point_factions: HashMap<u32, u32>,
    /// `MiniMapMarker.luaName` by id ([`crate::minimap_markers`]).
    pub minimap_markers: HashMap<u32, String>,
    /// `Creature2Affiliation.overheadIconAssetPath` by id, without the empty ones.
    pub affiliation_icons: HashMap<u32, String>,
}

/// The paths' part of the icons' names (`0x140b03968`, `0x140b03988`), by path.
const PATH_ICONS: [&str; 4] = ["Soldier", "Colonist", "Scientist", "Explorer"];
/// The rows whose path icon is the one of a quest in progress (the mask 0x4e38000000000000 in `FUN_140478fd0`).
const PATH_GIVING_ROWS: [u32; 7] = [51, 52, 53, 57, 58, 59, 62];

/// The folder of the rows' icon models.
const OVERHEAD_FOLDER: &str = "UI\\Interface\\Overheads\\";

/// The `GameFormula` row whose `datafloat0` is how far off a callout shows without a range of the creature's own
/// (`0x140454153` puts it into every row's `+0x34`), and what it is without the row.
const CALLOUT_RANGE_FORMULA: u32 = 429;
const CALLOUT_RANGE: f32 = 100.0;

/// The mark on a line that a unit something can be done with has on the screen, by the client's callout types
/// (`0x140c391a0`). The types before these are the friendly and the hostile target's reticle, which are not built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Callout {
    /// The gear.
    Interact = 2,
    Soldier,
    Settler,
    Scientist,
    Explorer,
    SettlerMinfrastructure,
    RawScan,
    InstancePortal,
    /// A player to bring back, with [`Callout::Interact`]'s model.
    Resurrect,
    Lore,
    Discovery,
}

impl Callout {
    /// Its model (`0x140c391a0`).
    pub fn model(self) -> &'static str {
        match self {
            Callout::Interact | Callout::Resurrect => {
                "UI\\Interface\\Targeting\\Reticle_Overlay\\Reticle_Overlay_Interact_000.m3"
            }
            Callout::Soldier => "UI\\Interface\\Targeting\\Reticle_Overlay\\Reticle_Overlay_Soldier_000.m3",
            Callout::Settler => "UI\\Interface\\Targeting\\Reticle_Overlay\\Reticle_Overlay_Settler_000.m3",
            Callout::Scientist => "UI\\Interface\\Targeting\\Reticle_Overlay\\Reticle_Overlay_Scientist_000.m3",
            Callout::Explorer => "UI\\Interface\\Targeting\\Reticle_Overlay\\Reticle_Overlay_Explorer_000.m3",
            Callout::SettlerMinfrastructure => {
                "UI\\Interface\\Targeting\\Reticle_Overlay\\Reticle_Overlay_Settler_001.m3"
            }
            Callout::RawScan => "UI\\Interface\\Targeting\\Reticle_Overlay\\Reticle_Overlay_Scientist_001.m3",
            Callout::InstancePortal => {
                "UI\\Interface\\Targeting\\Reticle_Overlay\\Reticle_Overlay_PortalSwirl_000.m3"
            }
            Callout::Lore => "UI\\Interface\\Targeting\\Reticle_Overlay\\Reticle_Overlay_Lore_000.m3",
            Callout::Discovery => "UI\\Interface\\Targeting\\Reticle_Overlay\\Reticle_Overlay_Discovery_000.m3",
        }
    }

    /// Its bit in `ToggleQuestUnitCallouts`'s flags ([`crate::callouts`]).
    pub(crate) fn hidden_bit(self) -> u16 {
        1 << (self as u16 - Callout::Interact as u16)
    }
}

/// The rows' own prompt texts (`+0x30` of each, read from the binary): 166604 "Talk to $n" for every row of a quest's
/// giver or receiver, 164997 "Activate", 166841 "Buy / Sell" and so on. A row without one gives an empty prompt, for
/// which HUDInteract shows its own "Interact".
#[rustfmt::skip]
pub static PROMPT_TEXTS: [u32; 102] = [
    0, 164997, 166834, 166834, 164997, 166841, 166834, 166841, 166604, 166604, 0, 166604, 166604, 166604,
    166604, 166604, 166604, 166604, 166604, 166604, 166604, 166604, 166604, 166604, 164997, 166604, 164997, 166836,
    164997, 164997, 166837, 164997, 166838, 166838, 166606, 166606, 166839, 166604, 166606, 166604, 166841, 166841,
    166840, 282564, 235150, 282565, 282565, 282565, 282565, 166841, 164997, 166604, 166604, 166604, 166604, 166604,
    166604, 166604, 166604, 166604, 166604, 166604, 166604, 166604, 166842, 164997, 164997, 164997, 264776, 164997,
    166604, 166604, 166604, 166604, 164997, 374579, 407854, 386458, 164997, 164997, 164997, 470547, 166604, 628856,
    166604, 164997, 164997, 164997, 164997, 166843, 166843, 0, 0, 0, 0, 0, 0, 0,
    0, 164997, 0, 0,
];

/// A unit's rows, bit `n` for row `n`.
#[derive(Debug, Default, Clone, Copy)]
struct UnitRows {
    on: u128,
    /// Those a path's quest gave the path flag (`+0x0c`).
    path: u128,
    /// Those a path's quest gave the path's icon alone: 51 and 62.
    path_icon: u128,
}

/// The units' rows as last built.
#[derive(Debug, Default)]
pub(crate) struct Activations {
    rows: HashMap<u32, UnitRows>,
    /// Something changed since they were built.
    stale: bool,
}

/// The rows of a unit that are a path's quests' ([`UnitRows::path`], [`UnitRows::path_icon`]).
#[derive(Default)]
struct PathRows {
    rows: BTreeSet<u32>,
    icons: BTreeSet<u32>,
}

/// The lowest row in a mask.
fn primary(mask: u128) -> u32 {
    if mask == 0 { NONE } else { mask.trailing_zeros() }
}

impl Units {
    /// The same store with the tables the activation rows read.
    pub fn with_activation_tables(mut self, tables: ActivationTables) -> Units {
        self.activation_tables = tables;
        self
    }

    /// Marks the units' rows for rebuilding (`unit + 0x18a8`).
    pub fn activations_changed(&self) {
        self.activations.borrow_mut().stale = true;
    }

    /// Rebuilds the units' rows if anything changed, and fires `UnitActivationTypeChanged(unit)` for each whose
    /// primary row is another one (`FUN_14046c300`).
    pub(crate) fn refresh_activations(&self) {
        if !std::mem::take(&mut self.activations.borrow_mut().stale) {
            return;
        }
        let mut ids: Vec<u32> = self.units.borrow().keys().copied().collect();
        ids.sort_unstable();
        let wants = self.quest_wants();
        let built: HashMap<u32, UnitRows> = ids.iter().map(|&id| (id, self.build_rows(id, &wants))).collect();
        let before = std::mem::replace(&mut self.activations.borrow_mut().rows, built.clone());
        for id in ids {
            if before.get(&id).is_some_and(|old| primary(old.on) != primary(built[&id].on)) {
                self.fire("UnitActivationTypeChanged", vec![EventArg::Unit(id)]);
            }
        }
    }

    fn unit_rows(&self, unit: u32) -> UnitRows {
        self.refresh_activations();
        self.activations.borrow().rows.get(&unit).copied().unwrap_or_default()
    }

    /// The rows on for `unit`, bit `n` for row `n`.
    fn activation_mask(&self, unit: u32) -> u128 {
        self.unit_rows(unit).on
    }

    /// Whether `row` of `unit` is the player's path's (`+0x0c`): by itself, or by a path's quest.
    pub(crate) fn row_uses_path(&self, unit: u32, row: &ActivationRow) -> bool {
        row.flag(0x0c) || self.unit_rows(unit).path >> row.id & 1 != 0
    }

    /// The rows on for `unit`, lowest first.
    pub fn activation_rows(&self, unit: u32) -> Vec<&'static ActivationRow> {
        let mask = self.activation_mask(unit);
        ACTIVATION_TABLE.iter().filter(|r| r.id != NONE && mask >> r.id & 1 != 0).collect()
    }

    /// Whether row `row` is on for `unit`.
    pub fn activation_on(&self, unit: u32, row: u32) -> bool {
        row < NONE && self.activation_mask(unit) >> row & 1 != 0
    }

    /// The row that stands for `unit` (`unit + 0x1908`), row [`NONE`] when it offers nothing.
    pub fn primary_activation(&self, unit: u32) -> &'static ActivationRow {
        &ACTIVATION_TABLE[primary(self.activation_mask(unit)) as usize]
    }

    /// The `Spell4VisualGroup` `unit`'s creature carries, 0 for none.
    pub fn attached_visuals(&self, unit: u32) -> u32 {
        self.creature_activation(unit).attached_visuals
    }

    /// `FUN_140478fd0`: the model over `unit`'s head (at attachment 1, `NAME`), as a data path: when the row that stands for
    /// it has flag `+0x0b`, its creature's affiliation's own icon, else the player's path's for a row that is the path's
    /// (`0x140b03988` for one of [`PATH_GIVING_ROWS`], `0x140b03968` for the others), else the row's.
    pub fn overhead_icon(&self, unit: u32) -> Option<String> {
        let path = self.paths().map(|p| p.active).filter(|&p| p <= PATH_EXPLORER)?;
        let row = self.primary_activation(unit);
        if row.id == NONE || !row.flag(0x0b) {
            return None;
        }
        let affiliation = self.creature_activation(unit).affiliation;
        let own = self.activation_tables.affiliation_icons.get(&affiliation).cloned();
        let rows = self.unit_rows(unit);
        let of_path = |giving: bool| {
            let way = if giving { "AC" } else { "A" };
            format!("UI_CRB_Overhead_{way}_{}.M3", PATH_ICONS[path as usize])
        };
        let icon = if self.row_uses_path(unit, row) {
            of_path(PATH_GIVING_ROWS.contains(&row.id))
        } else if rows.path_icon >> row.id & 1 != 0 {
            of_path(true)
        } else {
            row.icon.to_owned()
        };
        own.or_else(|| (!icon.is_empty()).then(|| format!("{OVERHEAD_FOLDER}{icon}")))
    }

    /// `FUN_1404792b0`: the callout `unit` has and how far off it shows, `None` for none or one that is hidden
    /// ([`crate::callouts`]). A row with flag `+0x07` has [`Callout::Interact`]; an instance portal, a lore object and a
    /// discovery have their own, and so has a row of the player's path (flag `+0x0c`) and what a scientist can scan.
    ///
    /// A dead unit has none but for a scan and a dead player to bring back (`FUN_140609d70`). **PROVISIONAL**: whether the
    /// player can bring back anyone (`world + 0x1b6c`, `+0x1b84`) is not asked, only that they do not fight; and who tagged a
    /// dead creature is not.
    pub fn callout(&self, unit: u32) -> Option<(Callout, f32)> {
        let path = self.paths().map(|p| p.active).filter(|&p| p <= PATH_EXPLORER)?;
        let player = self.player()?;
        let row = self.primary_activation(unit);
        let c = self.creature_activation(unit);
        if row.id == NONE || unit == player {
            return None;
        }
        let on = |r: u32| self.activation_on(unit, r);
        let mut callout = None;
        if !self.held_back(unit) {
            if c.flags & FLAG_REPAIR == 0 {
                callout = row.flag(0x07).then_some(Callout::Interact);
                if self.row_uses_path(unit, row) || c.flags & FLAG_PATH_CALLOUT != 0 {
                    callout = Some(match path {
                        PATH_SOLDIER => Callout::Soldier,
                        PATH_SETTLER if c.flags & FLAG_SETTLER_MINFRASTRUCTURE != 0 => Callout::SettlerMinfrastructure,
                        PATH_SETTLER => Callout::Settler,
                        PATH_SCIENTIST => Callout::Scientist,
                        _ => Callout::Explorer,
                    });
                } else if on(rows::INSTANCE_PORTAL) {
                    callout = Some(Callout::InstancePortal);
                } else if on(rows::DATACUBE) {
                    callout = Some(Callout::Lore);
                } else if on(rows::DISCOVERY) {
                    callout = Some(Callout::Discovery);
                }
            }
            if path == PATH_SCIENTIST && c.flags & FLAG_REPAIR == 0 {
                if on(rows::SCIENTIST_SCANNABLE) {
                    callout = Some(Callout::Scientist);
                } else if on(rows::SCIENTIST_RAW_SCANNABLE) {
                    callout = Some(Callout::RawScan);
                }
            }
        }
        let fights = self.get(player).is_some_and(|p| p.in_combat);
        if on(rows::RESURRECT) && !fights {
            callout = Some(Callout::Resurrect);
        }
        let callout = callout.filter(|c| self.callouts_hidden.get() & c.hidden_bit() == 0)?;
        let scan = matches!(row.id, rows::SCIENTIST_SCANNABLE | rows::SCIENTIST_RAW_SCANNABLE);
        if self.get(unit).is_none_or(|u| u.dead) && !scan && callout != Callout::Resurrect {
            return None;
        }
        let range = c.callout_range.unwrap_or_else(|| self.formulas().float(CALLOUT_RANGE_FORMULA, 0, CALLOUT_RANGE));
        (range > 1e-5).then_some((callout, range))
    }

    /// The `Creature2` columns of `unit`'s creature.
    pub(crate) fn creature_activation(&self, unit: u32) -> CreatureActivation {
        let creature = self.get(unit).map_or(0, |u| u.creature_id);
        self.activation_tables.creatures.get(&creature).copied().unwrap_or_default()
    }

    /// Whether the creature's `questAnimStateId` holds (`FUN_1405a8b30`): the quest is active and not achieved, and
    /// the objective `questAnimObjectiveIndex` (all ones for none) is not done.
    fn quest_anim_holds(&self, c: &CreatureActivation) -> bool {
        let (quest, objective) = c.quest_anim;
        let raid = !self.quest_goes_on(quest);
        !raid && self.quest_state(quest) == 1 && !self.quest_objective_done(quest, objective as usize)
    }

    /// `unit + 0x1900` (`FUN_14046c4d0`): 2 when the creature's animation condition passed, 1 when it failed, 0 for
    /// none. Its quest is asked first, then its prerequisite.
    fn anim_state(&self, unit: u32, c: &CreatureActivation) -> u32 {
        let quest = c.quest_anim.0 != 0;
        if quest && !self.quest_anim_holds(c) {
            return 1;
        }
        if c.anim_prerequisite != 0 {
            let player = self.player().unwrap_or(0);
            return match self.check_prerequisite_about(player, unit, c.anim_prerequisite) {
                Some(true) => 2,
                Some(false) => 1,
                None => 0,
            };
        }
        if quest { 2 } else { 0 }
    }

    /// `FUN_14046c6a0`: whether `unit` with rows `mask` is held back from the mouse and the Interact key.
    fn gate_holds(&self, unit: u32, anim_state: u32, mask: u128) -> bool {
        match anim_state {
            1 => return true,
            2 => return false,
            _ => {}
        }
        let Some(u) = self.get(unit) else { return false };
        let ui_flags = self.creatures.as_ref().and_then(|c| c.ui_flags(u.creature_id)).unwrap_or(u.ui_flags);
        if ui_flags & UI_FLAG_CONDITIONAL_INTERACT != 0 {
            return !GATE_ROWS.iter().any(|&r| mask >> r & 1 != 0);
        }
        u.kind == KIND_DESTRUCTIBLE_DOOR && u.posture != 3
    }

    /// [`Self::gate_holds`] for the rows `unit` has now.
    pub(crate) fn held_back(&self, unit: u32) -> bool {
        let state = self.anim_state(unit, &self.creature_activation(unit));
        let mask = self.activation_mask(unit);
        self.gate_holds(unit, state, mask)
    }

    /// The activation spell (`FUN_14046c580`): the first of the creature's activate spells whose prerequisite is 0 or
    /// passes, `GameFormula` 0x19E's (Spell4 8) for a unit without a creature row, 0 for none, a bind point and a
    /// soldier's mission.
    pub fn activation_spell(&self, unit: u32) -> u32 {
        if self.get(unit).is_none_or(|u| u.creature_id == 0) {
            return self.formulas().int(0x19e, 0, 8);
        }
        let c = self.creature_activation(unit);
        if c.bind_point != 0 || c.soldier_mission != 0 {
            return 0;
        }
        self.passing_spell(unit, &c)
    }

    fn passing_spell(&self, unit: u32, c: &CreatureActivation) -> u32 {
        let player = self.player().unwrap_or(0);
        let passes = |preq: u32| preq == 0 || self.check_prerequisite_about(player, unit, preq) != Some(false);
        c.spells.iter().find(|&&(spell, preq)| spell != 0 && passes(preq)).map_or(0, |s| s.0)
    }

    /// `FUN_14046c700` (`unit + 0x35d0`): the `ModelSequence.tbl` row the unit's model holds in place of its stand, for
    /// this player; 0 for none. A door (kinds 4 and 30) has none. A bind point is in AP_State1 while it is the
    /// player's and a datacube until the player has it, else in AP_State0. Any other creature holds the first of
    /// `modelSequenceIdAnimationPriority00..04` whose `prerequisiteIdPriority` is 0 or passes; one of its sequences may
    /// be 0 only with a prerequisite.
    ///
    /// **PROVISIONAL**: a soldier's mission (AP_State0 to 2 by its holdout, `FUN_140570810`) holds none here.
    pub fn held_sequence(&self, unit: u32) -> u32 {
        let (kind, checklist) = match self.get(unit) {
            Some(u) if u.creature_id != 0 => (u.kind, u.checklist_index),
            _ => return 0,
        };
        let c = self.creature_activation(unit);
        if kind == KIND_DOOR || kind == KIND_DESTRUCTIBLE_DOOR || c.soldier_mission != 0 {
            return 0;
        }
        if c.datacube != 0 || c.datacube_volume != 0 {
            return if self.datacube_found(&c, checklist.max(0) as u32) { AP_STATE0 } else { AP_STATE1 };
        }
        if c.bind_point != 0 {
            return if c.bind_point == self.bind_point() { AP_STATE1 } else { AP_STATE0 };
        }
        let player = self.player().unwrap_or(0);
        for &(sequence, preq) in &c.sequences {
            match preq {
                0 if sequence == 0 => {}
                0 => return sequence,
                // A condition not built leaves the pose unknown, not the next slot's.
                preq => match self.check_prerequisite_about(player, unit, preq) {
                    Some(true) => return sequence,
                    Some(false) => {}
                    None => return 0,
                },
            }
        }
        0
    }

    /// `FUN_14046c300`: the rows on for `unit`: `FUN_140479560`'s, less those that do not go with its state
    /// ([`Self::settle_rows`]).
    fn build_rows(&self, unit: u32, wants: &OpenObjectives) -> UnitRows {
        let Some(player) = self.player().filter(|&p| p != unit) else { return UnitRows::default() };
        let mask = |rows: &BTreeSet<u32>| rows.iter().fold(0u128, |m, r| m | 1 << r);
        let mut path = PathRows::default();
        let on = mask(&self.offered_rows(unit, player, wants, &mut path));
        UnitRows { on: self.settle_rows(unit, player, on), path: mask(&path.rows), path_icon: mask(&path.icons) }
    }

    /// `FUN_14047a060`: goes through the rows that are on, lowest first, and turns off those without flag `+0x05` on a
    /// dead unit and those without flag `+0x06` on a hostile one, up to the first that stays, which stands for the unit.
    /// In combat [`rows::BUSY`] takes its place.
    fn settle_rows(&self, unit: u32, player: u32, mut mask: u128) -> u128 {
        let Some((dead, in_combat)) = self.get(unit).map(|u| (u.dead, u.in_combat)) else { return 0 };
        let hostile = self.disposition(player, unit) < 1;
        while mask != 0 {
            let row = &ACTIVATION_TABLE[primary(mask) as usize];
            if (!dead || row.flag(0x05)) && (!hostile || row.flag(0x06)) {
                return if in_combat { mask | 1 << rows::BUSY } else { mask };
            }
            mask &= mask - 1;
        }
        0
    }

    /// `FUN_140479560`: the rows `unit` offers the player (module docs), with what the player's quests want
    /// ([`Units::quest_wants`]). `path_rows` takes those of a path's quests.
    fn offered_rows(&self, unit: u32, player: u32, wants: &OpenObjectives, path_rows: &mut PathRows) -> BTreeSet<u32> {
        let mut rows = BTreeSet::new();
        let (kind, creature, dead, ui_flags, vendor, checklist, seated) = {
            let Some(u) = self.get(unit) else { return rows };
            let taken = u.seats.iter().filter(|s| s.2 != 0).count() as u32;
            (u.kind, u.creature_id, u.dead, u.ui_flags, u.vendor, u.checklist_index, taken)
        };
        if kind == KIND_PINATA_LOOT && self.loot_takeable(unit) {
            rows.insert(rows::LOOT);
        }
        if kind == KIND_PLAYER && dead && self.disposition(player, unit) == 2 {
            rows.insert(rows::RESURRECT);
        }
        if kind == KIND_PLAYER || creature == 0 {
            return rows;
        }
        let c = self.creature_activation(unit);
        let path = self.paths().map(|p| p.active);
        // The quests' marks stand whatever else holds the unit back.
        if let Some(kill) = self.quest_mark(wants, unit) {
            rows.insert(if kill { rows::QUEST_KILL } else { rows::QUEST_TARGET });
        }
        if ui_flags & UI_FLAG_INSTANCE_LOCKBOX != 0 {
            rows.insert(rows::INSTANCE_LOCKBOX);
        }
        let anim_state = self.anim_state(unit, &c);
        let anothers = self.is_tagged(unit) && !self.is_tagged_by_me(unit);
        if anothers || ui_flags & UI_FLAG_UNTARGETABLE != 0 || anim_state == 1 {
            return rows;
        }
        if path == Some(PATH_SETTLER) && self.settler_depot_hub(creature).is_some() {
            rows.insert(rows::SETTLER_IMPROVEMENT);
        }
        if path == Some(PATH_SOLDIER) && c.soldier_mission != 0 {
            rows.extend(self.soldier_mission_row(c.soldier_mission));
        }
        if path == Some(PATH_EXPLORER) && c.flags & FLAG_EXPLORER != 0 {
            rows.insert(rows::EXPLORER_INTEREST);
        }
        if path == Some(PATH_SCIENTIST) && self.open_experiment(c.experimentation).is_some() {
            rows.insert(rows::SCIENTIST_ACTIVATE);
        }
        if kind == KIND_LOCKBOX {
            rows.insert(rows::MTX_CHEST);
        }
        if self.gate_holds(unit, anim_state, rows.iter().fold(0u128, |m, r| m | 1 << r)) {
            return rows;
        }
        self.quest_rows(unit, &mut rows, path_rows);
        let event = self.event_marks(unit);
        if self.quest_talks_to(wants, unit) || event.talk {
            rows.insert(rows::TALK_TO);
        }
        if event.use_it {
            rows.insert(rows::PUBLIC_EVENT);
        }
        if event.kill {
            rows.insert(rows::PUBLIC_EVENT_KILL);
        }
        if event.target {
            rows.insert(rows::PUBLIC_EVENT_TARGET);
        }
        let asked = c.anim_prerequisite != 0
            && c.flags & FLAG_NO_SPELL_ROW == 0
            && self.check_prerequisite_about(player, unit, c.anim_prerequisite) == Some(true);
        if asked || c.quest_anim.0 != 0 || self.quest_delivers_to(wants, unit) {
            rows.insert(rows::INTERACT);
        }
        self.service_rows(&c, &mut rows);
        if vendor.is_some_and(|preq| preq == 0 || self.check_prerequisite(player, preq) != Some(false)) {
            rows.insert(rows::VENDOR);
        }
        if kind == KIND_DOOR {
            rows.insert(rows::DOOR);
        }
        if path == Some(PATH_SETTLER) {
            if c.flags & FLAG_SETTLER_COLLECT != 0 {
                rows.insert(rows::COLLECT);
            }
            if c.flags & FLAG_SETTLER_MINFRASTRUCTURE != 0 {
                rows.insert(rows::SETTLER_MINFRASTRUCTURE);
            }
        }
        if kind == KIND_COLLECTIBLE {
            rows.insert(rows::COLLECT);
        }
        if kind == KIND_CHEST {
            rows.insert(rows::LOOT);
        }
        if self.boardable(player, kind, &c, seated) {
            rows.insert(rows::VEHICLE);
        }
        if matches!(c.instance_portal_type, Some(1 | 3)) {
            rows.insert(rows::INSTANCE_PORTAL);
        }
        let lore = c.datacube != 0 || c.datacube_volume != 0;
        if self.activation_spell(unit) != 0 && c.flags & FLAG_NO_SPELL_ROW == 0 && !lore {
            rows.insert(rows::SPELL);
        }
        if lore && !self.datacube_found(&c, checklist.max(0) as u32) {
            rows.insert(rows::DATACUBE);
        }
        if ui_flags & UI_FLAG_MANNEQUIN != 0 {
            rows.insert(rows::MANNEQUIN);
        }
        if kind == KIND_MAILBOX {
            rows.insert(rows::MAIL);
        }
        if kind == KIND_HARVEST && c.harvest.is_some() {
            rows.insert(rows::TRADESKILL_NODE);
        }
        rows
    }

    /// Whether the player's quests go on: a quest without flag 0x40000 rests in a raid (`world + 0x6c50`, `+0x08` bit 1).
    pub(crate) fn quest_goes_on(&self, quest: u32) -> bool {
        let raid = self.groups().primary.as_ref().is_some_and(|g| g.flags & crate::group::FLAG_RAID != 0);
        !raid || self.quest_flags(quest) & QUEST_IN_RAIDS != 0
    }

    /// `FUN_1404804a0(paths, object, 0x16)`: the player's mission of the experimentation `object`, while it is not
    /// complete.
    pub(crate) fn open_experiment(&self, object: u32) -> Option<u32> {
        if object == 0 {
            return None;
        }
        let held = self.path_episodes();
        held.episodes.values().flatten().find_map(|(&id, record)| {
            let row = self.path_data().mission(id)?;
            let found = row.mission_type == MISSION_EXPERIMENTATION && row.object_id == object;
            (found && !record.complete).then_some(id)
        })
    }

    /// The row a creature of the Soldier mission `mission` offers (`FUN_140570810`): 32 to start it, or 33 to build
    /// while its tower defense can be set up. Only a mission of the current episode counts.
    fn soldier_mission_row(&self, mission: u32) -> Option<u32> {
        let row = self.path_data().mission(mission)?;
        let record = self.mission_record(mission)?;
        if self.path_episodes().current != Some(row.episode) {
            return None;
        }
        let open = !record.complete;
        if row.mission_type != 0 {
            return (open && record.state & 1 == 0).then_some(rows::SOLDIER_ACTIVATE);
        }
        let event = self.soldier_event(row.object_id)?;
        let tower_defense = event.kind == SOLDIER_EVENT_TOWER_DEFENSE;
        match self.holdout_status(row.object_id).mode {
            0 if open => Some(if tower_defense { rows::SOLDIER_BUILD } else { rows::SOLDIER_ACTIVATE }),
            1 if tower_defense => Some(rows::SOLDIER_BUILD),
            _ => None,
        }
    }

    /// The rows the creature row alone names: the services, the taxi and the bind point.
    fn service_rows(&self, c: &CreatureActivation, rows: &mut BTreeSet<u32>) {
        rows.extend(FLAG_ROWS.iter().filter(|(bit, _)| c.flags & bit != 0).map(|(_, r)| *r));
        if c.flags & FLAG_DISCOVERY != 0 {
            rows.insert(99);
        }
        let level = self.player().and_then(|p| self.get(p).map(|u| u.level)).unwrap_or(0);
        if level >= TRADESKILL_LEVEL {
            if c.tradeskill_trainer != 0 {
                rows.insert(rows::TRADESKILL_TRAINER);
            }
            // FUN_1403a0e80. PROVISIONAL: the tradeskill must also craft (`flags` 0x4 or 0x8), which any at a station does.
            let mine = |p: &crate::tradeskill::Profession| {
                p.active && (c.tradeskill_station == u32::MAX || c.tradeskill_station == p.tradeskill)
            };
            if c.tradeskill_station != 0 && self.professions.borrow().list.iter().any(mine) {
                rows.insert(rows::CRAFTING_STATION);
            }
        }
        if c.conversion_group != 0 {
            // The kind of the group's conversions (`FUN_1403ac530`, group `+0x28`).
            match self.resource_conversions.group(c.conversion_group).next().map(|r| r.kind) {
                Some(0) => drop(rows.insert(rows::CONVERT_ITEM)),
                Some(1 | 3) => drop(rows.insert(rows::CONVERT_REP)),
                _ => {}
            }
        }
        if let Some(row) = self.taxi_row(c.taxi_node) {
            rows.insert(row);
        }
        if c.bind_point != 0 && c.bind_point != self.bind_point() {
            let faction = self.player().and_then(|p| self.get(p)).map_or(0, |p| p.initial_faction);
            let allowed = match self.activation_tables.bind_point_factions.get(&c.bind_point) {
                Some(0) => true,
                Some(1) => faction == EXILE,
                Some(2) => faction == DOMINION,
                _ => false,
            };
            if allowed {
                rows.insert(rows::BIND_POINT);
            }
        }
    }

    /// The quest rows of `unit`'s creature (`FUN_1405a8d40`): a quest to turn in or on its way here, then for each it
    /// gives the offer, the quest in progress, or one the player is a few levels short of. A quest with a
    /// `subMissionPathType` below 4 makes its row the path's.
    fn quest_rows(&self, unit: u32, rows: &mut BTreeSet<u32>, path: &mut PathRows) {
        let creature = self.get(unit).map_or(0, |u| u.creature_id);
        let level = self.player().and_then(|p| self.get(p).map(|u| u.level)).unwrap_or(0);
        let row = |q: u32| self.quest_data.quests.get(&q);
        let (gives, receives) = self.creature_quests(creature);
        let mut turn_on = |q: u32, r: u32| {
            rows.insert(r);
            if row(q).is_some_and(|q| q.gates.path < 4) {
                let icon_only = matches!(r, rows::QUEST_GIVING | rows::QUEST_GIVING_TRADESKILL);
                if icon_only { path.icons.insert(r) } else { path.rows.insert(r) };
            }
        };
        for &q in &receives {
            if self.can_turn_in(q, false) {
                turn_on(q, rows::QUEST_REWARD);
            } else if self.quest_state(q) == 1 {
                let tradeskill = row(q).is_some_and(|r| r.kind == QUEST_TYPE_TRADESKILL);
                turn_on(q, if tradeskill { rows::QUEST_RECEIVING_TRADESKILL } else { rows::QUEST_RECEIVING });
            }
        }
        for &q in &gives {
            let refused = self.quest_accept_check(q, NPC_CHECK_MASK) != 0;
            let flags = self.quest_flags(q);
            if flags & QUEST_INSTANT != 0 {
                if !refused {
                    turn_on(q, rows::QUEST_INSTANT);
                }
            } else if flags & QUEST_UNANNOUNCED != 0 && !refused && self.quest_inactive_state(q).is_none() {
                continue;
            } else if matches!(self.quest_state(q), 1 | 2) {
                turn_on(q, self.quest_kind_row(q, true));
            } else if !refused {
                turn_on(q, self.quest_kind_row(q, false));
            } else if row(q).is_some_and(|r| level + SOON_LEVELS >= r.min_level)
                && self.quest_accept_check(q, SOON_CHECK_MASK) == 0
            {
                turn_on(q, match row(q).map_or(0, |r| r.kind) {
                    QUEST_TYPE_TRADESKILL => rows::QUEST_NEW_TRADESKILL_SOON,
                    _ if self.story_episode(q).is_some() => rows::QUEST_NEW_EPISODE_SOON,
                    _ => rows::QUEST_NEW_SOON,
                });
            }
        }
    }

    /// The episode a quest is told in, `None` for none and for episode 1 (`FUN_1405533c0`).
    fn story_episode(&self, quest: u32) -> Option<u32> {
        self.quest_episode(quest).filter(|&e| e != EPISODE_NONE)
    }

    /// The `QuestNew*` row for a quest on offer, or with `giving` the `QuestGiving*` one for it in progress: by its
    /// type, then its episode, then how it repeats.
    fn quest_kind_row(&self, quest: u32, giving: bool) -> u32 {
        let pick = |new: u32, given: u32| if giving { given } else { new };
        let Some(q) = self.quest_data.quests.get(&quest) else { return pick(rows::QUEST_NEW, rows::QUEST_GIVING) };
        match q.kind {
            QUEST_TYPE_TRADESKILL => return pick(rows::QUEST_NEW_TRADESKILL, rows::QUEST_GIVING_TRADESKILL),
            QUEST_TYPE_PVP => return pick(rows::QUEST_NEW_PVP, rows::QUEST_GIVING_PVP),
            _ => {}
        }
        // PROVISIONAL: which flag the episode's `vtable + 0x68` and `+0x70` read, by the rows' icons.
        match self.story_episode(quest).map(|e| self.quest_data.episode_flags.get(&e).copied().unwrap_or(0)) {
            Some(f) if f & EPISODE_WORLD_STORY != 0 => pick(rows::QUEST_NEW_WORLD_STORY, rows::QUEST_GIVING_WORLD_STORY),
            Some(f) if f & EPISODE_ZONE_STORY != 0 => pick(rows::QUEST_NEW_ZONE_STORY, rows::QUEST_GIVING_ZONE_STORY),
            Some(_) => pick(rows::QUEST_NEW_EPISODE, rows::QUEST_GIVING_EPISODE),
            None if q.flags & QUEST_REPEATABLE != 0 => pick(rows::QUEST_NEW_REPEATABLE, rows::QUEST_GIVING_REPEATABLE),
            None if (1..=4).contains(&q.repeat_period) => {
                q.repeat_period - 1 + pick(rows::QUEST_NEW_DAILY, rows::QUEST_GIVING_DAILY)
            }
            None => pick(rows::QUEST_NEW, rows::QUEST_GIVING),
        }
    }

    /// `FUN_1404a8180`: whether the datacube, the chronicle's piece `checklist` or the journal's page `checklist` this
    /// unit holds is already found.
    fn datacube_found(&self, c: &CreatureActivation, checklist: u32) -> bool {
        let bit = 1u32 << (checklist & 0x1f);
        let d = self.datacube_progress();
        if c.datacube_volume != 0 {
            return d.volumes.get(&c.datacube_volume).is_some_and(|m| m & bit != 0);
        }
        self.is_datacube_complete(c.datacube) || d.partial.get(&c.datacube).is_some_and(|m| m & bit != 0)
    }

    /// Whether the player may board a unit of `kind` with `taken` of its seats held.
    fn boardable(&self, player: u32, kind: u32, c: &CreatureActivation, taken: u32) -> bool {
        use crate::vehicle::{KIND_MOUNT, KIND_TAXI, KIND_VEHICLE};
        let rides = self.get(player).map_or(0, |p| p.riding.0);
        let free = rides == 0 || self.rides_kind(player, KIND_MOUNT);
        matches!(kind, KIND_VEHICLE | KIND_TAXI) && free && c.seats > taken
    }

    /// The text of `unit`'s prompt: its creature's own, else its row's, with the unit's name.
    pub(crate) fn activation_prompt(&self, unit: u32) -> String {
        let own = self.creature_activation(unit).prompt;
        let row = self.primary_activation(unit).id;
        let id = if own != 0 { own } else { PROMPT_TEXTS.get(row as usize).copied().unwrap_or(0) };
        let Some(text) = self.activation_tables.prompts.get(&id) else { return String::new() };
        let name = self.get(unit).map(|u| u.name.clone()).unwrap_or_default();
        self.format_text(text, &[("n", name)])
    }
}
