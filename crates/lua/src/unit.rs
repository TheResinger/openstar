//! The `Unit` class: what addons see of a unit in the world (`Unit` methods table `0x140c5a770`).
//!
//! A Lua `Unit` is a handle on a unit id. The client resolves the handle on every call (`FUN_1406499e0`) and a
//! method on a unit that no longer exists returns nil; [`LuaUnit`] does the same against the [`Units`] the client
//! attaches with [`LuaRuntime::attach_units`](crate::LuaRuntime::attach_units).
//!
//! The stat methods compute with the client's combat formulas (`openstar-rules`, `spec/rules/combat-formulas.md`);
//! each cites its Lua binding.

use std::cell::{Cell, Ref, RefCell};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use mlua::{Lua, MetaMethod, UserData, UserDataMethods, Value};
use openstar_rules::unit::prop;
use openstar_rules::{CombatUnit, CreatureStats, EffectTimings, Formulas, SpellCasts, UnitProperties};

use crate::ability::Abilities;
use crate::buff::Buff;
use crate::cast::{Cast, CombatEvent, PendingCast};
use crate::combat_state::Cooldown;
use crate::death::DeathTracker;
use crate::dialog::DialogTracker;
use crate::item::ItemInstance;
use crate::money::Wallet;
use crate::ui_event::{CastResultRow, CcStateNames, UiEvent};
use openstar_wire::{ResurrectRequest, TargetUnitChanged};

/// What the client knows about one unit: its properties as the server sent them, level, kind and vitals.
///
/// Field comments name the `CUnit` offset each mirrors (`spec/protocol/0x0262-RegisterWorldUnit.md`,
/// `0x0938-UnitStatInteger.md`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitState {
    pub props: UnitProperties,
    /// `unit + 0x38`.
    pub level: u32,
    /// `unit + 0x3c`, 0 when unscaled.
    pub scaled_level: u32,
    /// `unit_kind` (`unit + 0x80`, `openstar_rules::unit::kind`).
    pub kind: u32,
    /// Current health (`unit + 0x40`). The maximum is property `BaseHealth`.
    pub health: u32,
    /// Current shield (`unit + 0x48`). The maximum is property `ShieldCapacityMax`.
    pub shield: u32,
    /// Damage absorption (`unit + 0x4c`).
    pub absorption: u32,
    /// Healing absorption (`unit + 0x50`).
    pub healing_absorption: u32,
    /// Interrupt armor (`unit + 0x4b0`).
    pub interrupt_armor: i32,
    /// Focus (`unit + 0x218`).
    pub focus: f32,
    /// Class resources 0..10 (`unit + 0x21c..0x244`, `GetResource(0..10)`).
    pub resources: [f32; 11],
    /// The stat-maximum table `{ base, value }` per stat 0..26 (`unit + 0xbe8 + stat * 8`, 0x093D UnitStatMax).
    pub stat_max: [(f32, f32); 27],
    /// Posture (`unit + 0x1b8`): a `DestructibleDoor` shows vitals only in posture 3.
    pub posture: u32,
    /// Whether the server last had the unit sheathe its weapon (stat 15, `FUN_140470650`), `None` when it never said,
    /// and how many times it said so.
    pub sheathed: Option<bool>,
    pub sheathed_told: u32,
    /// PvP flags (`unit + 0x15a8`, 0x08BD UnitPvpFlagsUpdate): bit 0 flagged, bit 1 forced.
    pub pvp_flags: u32,
    /// In combat (`unit + 0x2ac`, 0x089A UnitCombatState).
    pub in_combat: bool,
    /// Dead (`unit + 0x250`).
    pub dead: bool,
    /// `unit + 0x28`: `Creature2.uiFlags` until 0x0889 UnitDisplayFlags replaces it.
    pub ui_flags: u32,
    /// The cast the unit's cast bar shows (`unit + 0x1600`), 0 for none.
    pub casting_id: u32,
    /// The `Creature2` row the unit was registered with (0x0262 kind body; the creature def at `unit + 0x18`), 0
    /// for a kind without one.
    pub creature_id: u32,
    /// Primary tagger unit (`unit + 0x124`, 0x0262 `+0xdc` / 0x093E).
    pub tagger_unit_id: u32,
    /// Primary tagger group (`unit + 0x128`, 0x0262 `+0xe0` / 0x093E).
    pub tagger_group_id: u64,
    /// Tagged for this client (`unit + 0x130`, 0x0183).
    pub tagged_by_me: bool,
    /// The group the unit is in (`unit + 0x18a0`, 0x0936), 0 for none.
    pub group_id: u64,
    /// The unit's cluster key (`unit + 0x138`, [`crate::cluster`]), 0 for none.
    pub cluster: u64,
    /// Health ceiling (`unit + 0x248`, 0x093F), 0 for none.
    pub health_ceiling: u32,
    /// Health floor (`unit + 0x24c`, 0x0940), 0 for none.
    pub health_floor: u32,
    /// The unit's current target (`unit + 0x108`, 0x0908; for the local player, set by the client).
    pub target: u32,
    /// The units it is hostile toward with their aggro value (`unit + 0x148`, 0x0908 / 0x090A).
    pub aggro: BTreeMap<u32, u32>,
    /// Active crowd-control states (`unit + 0x2d0 + state * 0x10`).
    pub cc: Vec<CcEntry>,
    /// The counters of what it is immune to (`unit + 0x510`, 0x08F4; [`openstar_rules::cast_rules::CastRules::immunity_failure`]).
    pub immunities: [u32; openstar_rules::cast_rules::IMMUNITIES],
    /// CC states the server set before the effect that causes them arrived (`unit + 0x498`): (state, effect
    /// instance).
    pub cc_pending: Vec<(u8, u32)>,
    /// The name the client shows (`unit + 0x10`), "" for none (`FUN_14045b030`, [`crate::unit_identity`]).
    pub name: String,
    /// `Race.tbl` id (`unit + 0xd8`): 1 until the kind's setup sets it.
    pub race: u32,
    /// `Class.tbl` id (`unit + 0xdc`).
    pub class_id: u32,
    /// Sex (`unit + 0x34`): 0 male, 1 female, 2 neutral.
    pub sex: u32,
    /// For a player, the `ItemDisplay` it shows in each `ItemSlot` (0x0262, 0x0905, 0x0933) and the changes to its face's bones (`unit +
    /// 0xd28`, 0x0262 and 0x0931): what a costume window customizes ([`crate::customize`]).
    pub displays: BTreeMap<u32, u32>,
    pub face_bones: Vec<f32>,
    /// The active title (`unit + 0x168`, `CharacterTitle.tbl`), 0 for none.
    pub title: u32,
    /// The title's text (`unit + 0x170`), unset (nil) until a title is set on a named unit (`character_title`).
    pub title_text: Option<String>,
    /// The guild tag (`unit + 0x90`, `FUN_14045b940`): unset when the name it got was empty.
    pub guild_name: Option<String>,
    /// The guild's `GuildLib.GuildType_*` (`unit + 0x98`), 0 for none.
    pub guild_type: u32,
    /// The ids of the guilds it is a member of, of those the server tells of (`unit + 0xa0`, 0x04D4).
    pub guilds: Vec<u64>,
    /// Each property's base (`unit + 0x5c0 + id * 8`) as 0x0262's entries and 0x093A last set it
    /// (`unit_property`).
    pub prop_bases: HashMap<u32, f32>,
    /// The unit's path (`unit + 0x3700`, 0x08B8), [`crate::path::NO_PATH`] until it arrives.
    pub path: u32,
    /// The premium tier (`unit + 0x1b2`): a player's from its 0x0262 body, and 0x097F's for the local player.
    pub premium_tier: u8,
    /// A player's character identity: realm (`unit + 0x1a0`) and character id (`unit + 0x1a8`), from its kind-20
    /// body's `unknown_10` and `character_key_08` (`FUN_140456960` case 0x14); `None` for other units.
    pub character: Option<(u16, u64)>,
    /// The faction the unit was registered with (`unit + 0x110`, 0x0262 `initial_faction_id`, `Faction2.tbl`).
    pub initial_faction: u32,
    /// The faction its faction object holds (`unit + 0x118`, vtable `+0x18`): 0x0262 `faction_id` (`+0xd4`,
    /// `FUN_14045ab70`) when `Faction2` has it, else the initial faction when that exists, else 0 for no object.
    pub faction: u32,
    /// The unit that owns it (`unit + 0x2b0`): a mount's or scanbot's `owner_unit_id`, 0 for none.
    pub owner: u32,
    /// The vehicle, mount or taxi the unit rides (`unit + 0xc0`), 0 for none, with its seat type (`+0xc4`) and
    /// index (`+0xc8`) (`vehicle`).
    pub riding: (u32, u32, u32),
    /// A vehicle's seats (`unit + 0x190`): (seat type, seat index, rider) (`vehicle`).
    pub seats: Vec<(u32, u32, u32)>,
    /// A vehicle's `UnitVehicle.tbl` row (`unit + 0xb8`), 0 for any other unit.
    pub unit_vehicle: u32,
    /// A vendor (`unit_flags_80 & 4` of 0x0262): the `Prerequisite.tbl` row it asks for, 0 for none.
    pub vendor: Option<u32>,
    /// Which of a checklist's units it is (`unit + 0x35f8`, 0x0262 and 0x093B), -1 for none.
    pub checklist_index: i32,
    /// The second value of 0x0262's `variant_108` (`unit + 0x140`), which `TargetGroup` rows of type 9 list, 0 for none.
    pub cluster_group: u32,
    /// The public events (`unit + 0x3758`) and public event objectives (`unit + 0x3778`) it is a unit of, from 0x08BB
    /// and 0x08BC.
    pub events: std::collections::BTreeSet<u32>,
    pub event_objectives: std::collections::BTreeSet<u32>,
    /// The `MiniMapMarker.tbl` row that stands for the unit on the maps (`unit + 0x360c`, 0x0262 and 0x088A), 0 for
    /// none ([`crate::minimap_markers`]).
    pub minimap_marker: u32,
    /// Forced invisible (`unit + 0x214`, 0x08AC). Only [`crate::minimap_markers`] reads it.
    pub forced_hidden: bool,
    /// In stealth (`unit + 0x54` above 1, 0x08F5, [`crate::unit_presence`]), or `unit_flags_80 & 0x10` of 0x0262.
    pub stealthed: bool,
    /// Breath (`unit + 0x44`, stat 19), `None` until the server says.
    pub breath: Option<f32>,
    /// `unit + 0x24` from 0x0889 UnitDisplayFlags, `None` while it is the creature's `Creature2.flags`.
    pub flags: Option<u32>,
}

/// One cause of a crowd-control state on a unit (the entry `FUN_14045d440` builds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CcEntry {
    /// `CCStates.tbl` id (`entry + 0x08`).
    pub state: u8,
    /// The causing effect instance (`entry + 0x1c`).
    pub instance_id: u32,
    /// The cast the effect belongs to.
    pub casting_id: u32,
}

/// `stat` ids of the unit stat messages (0x0938 / 0x0935 / 0x093D, `FUN_1403d9a60`).
pub mod stat {
    pub const HEALTH: u8 = 0;
    pub const FOCUS: u8 = 1;
    pub const LEVEL: u8 = 10;
    pub const SCALED_LEVEL: u8 = 11;
    pub const POSTURE: u8 = 12;
    /// The `Emotes.tbl` row of the posture (unit `+0x1cc`).
    pub const EMOTE: u8 = 13;
    pub const SHEATHED: u8 = 15;
    pub const BREATH: u8 = 19;
    pub const SHIELD: u8 = 20;
    pub const INTERRUPT_ARMOR: u8 = 21;
    pub const ABSORPTION: u8 = 22;
    pub const HEALING_ABSORPTION: u8 = 26;
}

/// `unit + 0x28` 0x1 (`Creature2.uiFlags`, 0x0889): the health, shield and absorption getters answer nil.
pub(crate) const UI_FLAG_HIDE_VITALS: u32 = 0x1;
/// `unit + 0x28` 0x2: so do `GetFocus` and `GetMaxFocus`, and `GetBasicStats` leaves out the resources.
const UI_FLAG_HIDE_FOCUS: u32 = 0x2;
/// `unit + 0x28` 0x4: so do `GetLevel` and `GetLevelString`, and `GetBasicStats` leaves out the levels.
pub(crate) const UI_FLAG_HIDE_LEVEL: u32 = 0x4;
/// `unit + 0x28` 0x8: so do `GetFaction` and `GetBaseFaction`.
pub(crate) const UI_FLAG_HIDE_FACTION: u32 = 0x8;

impl UnitState {
    /// A unit with these properties and nothing else known yet.
    pub fn with_props(props: UnitProperties) -> UnitState {
        UnitState { props, path: crate::path::NO_PATH, race: 1, checklist_index: -1, ..Default::default() }
    }

    /// Stat 15: the server sheathes the unit's weapon or lets it be drawn.
    pub(crate) fn told_sheathed(&mut self, sheathed: bool) {
        self.sheathed = Some(sheathed);
        self.sheathed_told = self.sheathed_told.wrapping_add(1);
    }

    /// The breath a unit can have (`CUnit` vtable `+0x60`).
    pub fn max_breath(&self) -> f32 {
        100.0
    }

    /// The `{ base, value }` pair of stat-maximum slot `stat`.
    fn stat_max_value(&self, stat: u8) -> f32 {
        self.stat_max.get(stat as usize).map_or(0.0, |&(_, v)| v)
    }

    /// Whether the vitals getters answer for this unit (`0x14064a4e0` and its siblings): not one with
    /// [`UI_FLAG_HIDE_VITALS`], not a `Ghost` (23), and a `DestructibleDoor` (30) only in posture 3.
    pub fn shows_vitals(&self) -> bool {
        if self.ui_flags & UI_FLAG_HIDE_VITALS != 0 {
            return false;
        }
        match self.kind {
            30 => self.posture == 3,
            23 => false,
            _ => true,
        }
    }

    /// `GetAbsorptionMax` (`CUnit` vtable + 0x90 = `FUN_140466510`): `(i64)` the stat-maximum slot 22.
    pub fn absorption_max(&self) -> u32 {
        self.stat_max_value(stat::ABSORPTION) as i64 as u32
    }

    /// `GetHealingAbsorptionMax`: the stat-maximum slot 26 (`unit + 0xcbc`).
    pub fn healing_absorption_max(&self) -> u32 {
        self.stat_max_value(stat::HEALING_ABSORPTION) as i64 as u32
    }

    /// `GetInterruptArmorMax` (`FUN_140653fc0`): -1 when `InterruptArmor_Threshold` is -1 (unbreakable), else that
    /// threshold plus the stat-maximum slot 21, each truncated to an integer.
    pub fn interrupt_armor_max(&self) -> i32 {
        let innate = self.props.get(prop::INTERRUPT_ARMOR_THRESHOLD) as i32;
        if innate == -1 { -1 } else { (self.stat_max_value(stat::INTERRUPT_ARMOR) as i32).wrapping_add(innate) }
    }
}

impl CombatUnit for UnitState {
    fn prop(&self, id: u32) -> f32 {
        self.props.get(id)
    }
    fn level(&self) -> u32 {
        self.level
    }
    fn scaled_level(&self) -> u32 {
        self.scaled_level
    }
    fn unit_kind(&self) -> u32 {
        self.kind
    }
    fn health(&self) -> u32 {
        self.health
    }
    /// `CUnit` vtable + 0x48 (`FUN_1404602d0`): `(i64)` the `BaseHealth` property.
    fn max_health(&self) -> u32 {
        self.props.get(prop::BASE_HEALTH) as i64 as u32
    }
    fn shield(&self) -> u32 {
        self.shield
    }
    /// `CUnit` vtable + 0x78 (`FUN_140482420`): `(i64)` the `ShieldCapacityMax` property.
    fn max_shield(&self) -> u32 {
        self.props.get(prop::SHIELD_CAPACITY_MAX) as i64 as u32
    }
}

// The client builds the store from the game's tables on a loading thread and hands it to the main thread, so it
// must stay `Send` (no `Rc` inside: shared parts are `Arc`).
const _: () = {
    fn assert_send<T: Send>() {}
    #[allow(dead_code)]
    fn units_are_send() {
        assert_send::<Units>();
    }
};

/// The units addons can reach, by id, and the `GameFormula.tbl` rows the stat methods read.
pub struct Units {
    formulas: Formulas,
    /// What the cast rules read of each spell.
    pub(crate) spells: SpellCasts,
    /// The duration and flags of each `Spell4Effects` row, which time buffs.
    pub(crate) effect_timings: EffectTimings,
    /// The spells' names and buff tooltips (`en-US.bin`), by text id.
    pub(crate) spell_texts: HashMap<u32, String>,
    /// What the values in the spells' texts read ([`crate::spell_tokens`]).
    pub(crate) tooltip_data: openstar_rules::tooltip_data::TooltipData,
    /// Each unit's buffs, newest first (`unit + 0x15f0`).
    pub(crate) buffs: RefCell<HashMap<u32, Vec<Buff>>>,
    /// The next buff id (`DAT_140c1e664`).
    pub(crate) next_buff_id: Cell<u32>,
    /// The buff of the road the player is on, with their unit ([`Units::set_on_road`]).
    pub(crate) road_buff: Cell<Option<(u32, u32)>>,
    /// Casts in flight by `casting_id` (`DAT_140c65b70 + 0x7a0`).
    pub(crate) casts: RefCell<HashMap<u32, Cast>>,
    /// Casts the local player asked for, by client cast id, until the server answers (0x07FD / 0x07FC).
    pub(crate) pending: RefCell<HashMap<u32, PendingCast>>,
    /// The client's millisecond clock (`DAT_140c636a8`), which the host advances.
    clock: Cell<u32>,
    /// Combat events since the host last drained them.
    pub(crate) events: RefCell<Vec<CombatEvent>>,
    /// The damage and healing on its way ([`crate::hit`]).
    pub(crate) hits: RefCell<crate::hit::Hits>,
    /// The properties a newly registered unit starts from (`UnitProperty2.defaultValue`).
    defaults: UnitProperties,
    pub(crate) units: RefCell<HashMap<u32, UnitState>>,
    /// The local player's unit (`world + 0x78`), which some messages treat apart.
    player: Cell<Option<u32>>,
    /// The local player's ability list and Ability Book.
    pub(crate) abilities: RefCell<Abilities>,
    /// The action bar keys' state ([`crate::action_bar`]).
    pub(crate) action_bar: RefCell<crate::action_bar::ActionBarInput>,
    /// The interface is hidden (`DAT_140c89bb4`, [`crate::interface`]).
    pub(crate) interface_hidden: Cell<bool>,
    /// What the addons asked of the cinematics ([`crate::cinematic`]).
    pub(crate) cinematic_requests: RefCell<Vec<crate::cinematic::CinematicRequest>>,
    /// The last client cast id handed out (`DAT_140c1e71c`).
    pub(crate) next_cast_id: Cell<u32>,
    /// The local player's cooldowns (`player + 0x1608`).
    pub(crate) cooldowns: RefCell<Vec<Cooldown>>,
    /// The charges of the player's abilities ([`crate::cast_check`]).
    pub(crate) charges: RefCell<crate::cast_check::ChargeMap>,
    pub(crate) player_motion: Cell<crate::targeting::PlayerMotion>,
    /// What the action bar's buttons flash for.
    pub(crate) shortcuts: RefCell<crate::cast_check::ShortcutMemory>,
    /// The threat list of the local player's target (`world + 0x66e8`, 0x0909).
    pub(crate) threat: RefCell<Vec<(u32, i32)>>,
    /// `Creature2` rows with flag 0x40000000 (open tagging): `IsTagged` is false for their units.
    pub(crate) open_tag: HashSet<u32>,
    /// The tables a creature's base properties are synthesized from; without them every unit starts from
    /// `defaults`.
    pub(crate) creatures: Option<CreatureStats>,
    /// The faction manager's tables (`DAT_140c665d0`), for dispositions.
    pub(crate) factions: Option<openstar_rules::Factions>,
    /// The world's unit clusters by key (`world + 0x6ee8`), each its units' ids in join order.
    pub(crate) clusters: RefCell<HashMap<u64, Vec<u32>>>,
    /// The local player's death state (`world + 0x1b48..0x1b88`).
    pub(crate) death: RefCell<DeathTracker>,
    /// The NPC dialog (`DAT_140c7dc60`).
    pub(crate) dialog: RefCell<DialogTracker>,
    /// The local player's currencies (`world + 0x15f0`, account `mgr + 0xd0`).
    pub(crate) wallet: RefCell<Wallet>,
    /// The local player's items by guid (`world + 0xa0`).
    pub(crate) inventory: RefCell<HashMap<u64, ItemInstance>>,
    /// The guids of the items added since they were last seen (`item + 0x8c`, `crate::bag_window`).
    pub(crate) new_items: RefCell<std::collections::HashSet<u64>>,
    /// Messages Lua asked the client to send, until the host sends them.
    requests: RefCell<Vec<ClientRequest>>,
    /// Apollo events to fire, until the host fires them (`crate::ui_event`).
    pub(crate) ui_events: RefCell<Vec<UiEvent>>,
    /// Where among them the documents of a new UI are ready ([`Units::login_data_ends`]).
    pub(crate) documents_at: Cell<crate::ui_event::DocumentsAt>,
    /// The UI manager's throttled events (`crate::ui_throttle`).
    pub(crate) throttle: RefCell<crate::ui_throttle::Throttle>,
    /// The reward properties 0x092C changed since the last `UpdateRewardProperties` (UI manager `+0x17b0`).
    pub(crate) changed_reward_properties: RefCell<std::collections::BTreeSet<(u32, u32)>>,
    /// Whether 0x0061 WorldEntered came and the player has not logged out since (`crate::world_state`).
    pub(crate) in_world: Cell<bool>,
    /// Whether a world is loading: from 0x00AD to 0x0061 (`world + 0x7b48` other than 0x7f, `crate::world_state`).
    pub(crate) world_loading: Cell<bool>,
    /// The level-up `PlayerLevelChange` waits to announce: the level and when it was reached (`crate::xp`).
    pub(crate) level_change: Cell<Option<(u32, u32)>>,
    /// The vendors' stock and the buyback entries (`crate::vendor`).
    pub(crate) vending: RefCell<crate::vendor::Vending>,
    /// The `cmbtlog.disable*` bits (`world + 0x7ba8`).
    pub(crate) combat_log_filter: Cell<u32>,
    /// `CCStates.tbl` names (`localizedTextIdName`) by state, for the combat log's `strState`.
    pub(crate) cc_state_names: CcStateNames,
    /// `CCStates.flags` by state.
    pub(crate) cc_flags: openstar_rules::CcFlags,
    /// How long each knockdown is refused a break, and the player's running: when it began and its ms ([`crate::dash`]).
    pub(crate) knockdown_lockouts: openstar_rules::dash::KnockdownLockouts,
    /// The effects that move the player's unit ([`crate::forced_move`]).
    pub(crate) forced_moves: openstar_rules::forced_move::ForcedMoves,
    pub(crate) knockdown_lockout: Cell<Option<(u32, u32)>>,
    /// The full screen effects the spells start ([`crate::combat_state`]).
    pub(crate) spell_screen_effects: openstar_rules::screen_effect::SpellScreenEffects,
    /// Those asked for as of the last message, and what changed that is not taken yet ([`Units::screen_changes`]).
    pub(crate) screen_wanted: RefCell<Vec<openstar_rules::screen_effect::Wanted>>,
    pub(crate) screen_changes: RefCell<Vec<openstar_rules::screen_effect::ScreenChange>>,
    /// `Spell4CastResult.tbl` rows by id, for `SpellCastFailed` and `strCastResult`.
    pub(crate) cast_results: HashMap<u32, CastResultRow>,
    /// `Class.tbl` by `ID`: the `localizedTextIdResourceAlert00..07` texts.
    pub(crate) resource_alerts: HashMap<u32, [String; 8]>,
    /// `Vital.tbl` `localizedTextIdDisplayText` by `ID`, as text, for `Unit.GetVitalTable`.
    vital_names: BTreeMap<u32, String>,
    /// The names each class gives its resource vitals, by class and vital ([`crate::unit_lib`]).
    pub(crate) class_vital_names: HashMap<u32, BTreeMap<u32, String>>,
    /// `Creature2DisplayInfo.tbl`'s `(raceId, sex)` by `ID` ([`crate::unit_identity`]).
    pub(crate) display_people: HashMap<u32, (u32, u32)>,
    /// `Class.tbl`'s `vitalEnumResource00..07` by class: the vital each class resource is.
    pub(crate) class_resources: HashMap<u32, [u32; crate::unit_lib::CLASS_RESOURCES]>,
    /// `Creature2.localizedTextIdName` of each creature, as text (empty when the row has none).
    pub(crate) creature_names: HashMap<u32, String>,
    /// `Creature2.factionId` of each creature (`crate::quest`).
    pub(crate) creature_factions: HashMap<u32, u32>,
    /// Each creature's affiliation title, as text (`Unit:GetAffiliationName`).
    pub(crate) creature_affiliations: HashMap<u32, String>,
    /// `UnitProperty2.tbl` rows `GetUnitProperty` reads (`unit_property`).
    pub(crate) property_rows: HashMap<u32, crate::unit_property::PropertyRow>,
    /// The level-up unlocks (`DAT_140c659d8 + 0x48`).
    pub(crate) level_up_unlocks: HashMap<u32, crate::level_up::LevelUpUnlockRow>,
    /// `LevelUpUnlockType.tbl` in row order (`level_up`), `None` when it is not loaded.
    pub(crate) level_up_unlock_types: Option<Vec<(u32, String)>>,
    /// The level-up unlocks' viewed set (`DAT_140c659d8 + 0x60`) and the pending sets by character (`+0x88`).
    pub(crate) level_up_sets: RefCell<crate::seen_sets::SeenSets>,
    /// Whether they changed since the host last saved them, and whether it has loaded them.
    pub(crate) level_up_changed: Cell<bool>,
    pub(crate) level_up_loaded: Cell<bool>,
    /// `GameLib.ReplayLevelUp`'s send limit (statics at `DAT_140dc4c28..`), made on its first use.
    pub(crate) level_up_replay_limit: Cell<Option<crate::reward_rotation::SendLimit>>,
    /// The C.R.E.D.D. exchange manager's send limit (`+0x16c`), shared by `GetCREDDHistory` and `CancelOrder`.
    pub(crate) credd_send_limit: Cell<Option<crate::reward_rotation::SendLimit>>,
    /// The frame rate `GameLib.GetFrameRate` reads, as the host measures it.
    pub(crate) frame_rate: Cell<f32>,
    /// The reward rotation manager's send limits per content type (`DAT_140c65c20 + 0x150`).
    pub(crate) reward_send_limits: RefCell<[crate::reward_rotation::SendLimit; crate::reward_rotation::CONTENT_TYPES]>,
    /// The reward rotation tables and content index (`crate::reward_rotation`).
    pub(crate) reward_rotation_tables: crate::reward_rotation::RewardRotationTables,
    /// The bonus reward rotations, refresh times and grants (`DAT_140c65c20`, `crate::reward_rotation`).
    pub(crate) reward_rotations: RefCell<crate::reward_rotation::RewardRotations>,
    /// `BindPoint.tbl` rows' names by ID, and the player's bind point (`world + 0x1694`) (`recall`).
    pub(crate) bind_points: HashMap<u32, String>,
    pub(crate) bind_point: Cell<u32>,
    /// The character flags (`world + 0x6328`) from 0x00FE (`character_flags`).
    pub(crate) character_flags: Cell<u32>,
    /// `WorldZone.tbl` rows for zone names (`zone`).
    pub(crate) world_zones: HashMap<u32, crate::zone::ZoneRow>,
    /// `CityDirection.tbl`, for `GameLib.MarkCityDirection`.
    pub(crate) city_directions: HashMap<u32, crate::world_state::CityDirectionRow>,
    /// The player's zone (`world + 0x74ec`) and its pending `SubZoneChanged`.
    pub(crate) zone: RefCell<crate::zone::ZoneState>,
    /// `world + 0x6de8`: the client tick the local player's PvP unflag countdown ends at, 0 for none.
    pub(crate) pvp_cooldown_until: Cell<u32>,
    /// `world + 0x1c00`: the reward properties (`reward_property`).
    pub(crate) reward_properties: RefCell<crate::reward_property::RewardPropertyMap>,
    /// The reward properties' modifier lists (`node + 0x38`, `reward_property`).
    pub(crate) reward_modifiers: RefCell<crate::reward_property::RewardModifierMap>,
    /// The account's privilege restriction end times (`mgr + 0x1e8`, 0x0971, `privilege`).
    pub(crate) privilege_restrictions: Cell<[Option<crate::privilege::Restriction>; crate::privilege::PRIVILEGES]>,
    /// `TargetMarker.tbl` in row order (`group`).
    pub(crate) target_markers: Vec<crate::target_marker::TargetMarkerRow>,
    /// `GetErrorCategories`'s categories (`bug_report`).
    pub(crate) bug_categories: Vec<crate::bug_report::BugCategory>,
    /// `TicketCategory.tbl` / `TicketSubCategory.tbl` (`bug_report`).
    pub(crate) ticket_tables: crate::bug_report::TicketTables,
    /// `GetTutorialLayouts`'s rows (`tutorial`).
    pub(crate) tutorial_layouts: Vec<crate::tutorial::TutorialLayout>,
    /// `TutorialAnchor.tbl` by `ID` (`tutorial`).
    pub(crate) tutorial_anchors: std::collections::HashMap<u32, crate::tutorial::TutorialAnchor>,
    /// The tutorial manager's tutorials (`DAT_140c658d8 + 0x08`) by id (`tutorial`).
    pub(crate) tutorials: std::collections::BTreeMap<u32, crate::tutorial::Tutorial>,
    /// The tutorial sound playing (`DAT_140c658d8 + 0x60`): its `soundEventId` (`tutorial`).
    pub(crate) tutorial_sound: Cell<Option<u32>>,
    /// The mount shortcut (`world + 0x7f6c`, `shortcut`).
    pub(crate) shortcut_mount: Cell<u32>,
    /// The potion shortcut (`world + 0x7f70`, `shortcut`).
    pub(crate) shortcut_potion: Cell<u32>,
    /// The local player's duel (`world + 0x6ee0`, `duel`).
    pub(crate) duel: Cell<crate::duel::DuelState>,
    /// The local player's pets (`world + 0x6fa0`) and the pet bars' shortcuts (`pet`).
    pub(crate) pets: RefCell<crate::pet::PetState>,
    /// `tutorial.visibilityFlags` as the console variables last had it ([`Units::sync_console_variables`]).
    pub(crate) tutorial_visibility: Cell<u32>,
    /// Whether the tutorials' sets changed since the host last saved them.
    pub(crate) tutorials_changed: Cell<bool>,
    pub(crate) tutorials_loaded: Cell<bool>,
    /// The callout types the player hid (`callouts`), a bit each from type 2 on.
    pub(crate) callouts_hidden: Cell<u16>,
    /// `ui.showHintArrowDistance` as the console variables last had it ([`Units::sync_console_variables`]).
    pub(crate) hint_arrow_distance: Cell<bool>,
    /// The hint arrows' numbers (`hint_arrow`).
    pub(crate) hint_arrows: RefCell<crate::hint_arrow::HintArrows>,
    /// The `SoundContext` rows the client's own code asked to hear (`sound`).
    pub(crate) context_sounds: RefCell<Vec<crate::sound::SoundRequest>>,
    /// Whether the host plays voices and tells when one is over ([`Units::set_voices`]).
    pub(crate) voices: Cell<bool>,
    /// The tutorial manager's viewed set (`DAT_140c658d8 + 0x20`, `tutorial`) and the pending tutorials by character id, a
    /// character without a popup so far left out.
    pub(crate) tutorial_sets: RefCell<crate::seen_sets::SeenSets>,
    /// The loot manager (`world + 0x7d90`): drops and the roll set (`loot`).
    pub(crate) loot: RefCell<crate::loot::LootManager>,
    /// `world + 0x66e0`: there is loot to vacuum (`loot`).
    pub(crate) can_vacuum: Cell<bool>,
    /// Whether the host says when a loot's owner bursts, and the tables of the drops' looks (`loot`).
    pub(crate) loot_waits: Cell<bool>,
    pub(crate) loot_tables: RefCell<openstar_rules::LootTables>,
    /// The items a new one of which can raise a tutorial.
    pub(crate) item_tutorials: RefCell<HashMap<u32, crate::item::ItemTutorials>>,
    /// The exit manager (`game_exit`).
    pub(crate) game_exit: crate::game_exit::ExitManager,
    /// The customer survey manager (`customer_survey`).
    pub(crate) surveys: crate::customer_survey::SurveyCell,
    /// The local player's alternate (focus) target, `world + 0x6400`: what `Unit:SetAlternateTarget` sets and
    /// `Unit:GetAlternateTarget` reads (0: none).
    pub(crate) alternate_target: std::cell::Cell<u32>,
    /// What a command puts on the clipboard, until the host takes it ([`Units::take_clipboard`]).
    pub(crate) clipboard: RefCell<Option<String>>,
    /// The unit under the mouse, `world + 0x64c4` (0: none; `targeting`).
    pub(crate) mouse_over: std::cell::Cell<u32>,
    /// The one `MouseOverUnitChanged` last told of (`world + 0x64c8`).
    pub(crate) mouse_over_told: std::cell::Cell<u32>,
    /// The hazard manager (`hazard`).
    pub(crate) hazards: crate::hazard::HazardCell,
    /// The local player's spell threshold entries (`world + 0x1588`, `spell_threshold`).
    pub(crate) thresholds: crate::spell_threshold::ThresholdMap,
    /// The leaderboard manager (`leaderboard`).
    pub(crate) leaderboards: crate::leaderboard::LeaderboardCell,
    /// The player's macros (`world + 0x7350`, `crate::macros`), by id.
    pub(crate) macros: crate::macros::MacroCell,
    /// The achievement manager (`achievement`).
    pub(crate) achievements: crate::achievement::AchievementCell,
    /// The player's titles (`character_title`).
    pub(crate) titles: crate::character_title::TitleCell,
    /// The friendship manager's character lists (`friendship`).
    pub(crate) friendships: crate::friendship::FriendshipCell,
    /// The last targeted players and the chat report ring (`incident_report`).
    pub(crate) incidents: RefCell<crate::incident_report::IncidentState>,
    /// The chat manager's emote commands, one per `Emotes.tbl` row (`chat`).
    pub(crate) emotes: Vec<String>,
    /// The chat manager's channels (`chat`).
    pub(crate) chat: RefCell<crate::chat::ChatChannels>,
    /// The mail inbox (`mail`).
    pub(crate) mail: RefCell<crate::mail::Inbox>,
    /// The open player-to-player trade (`world + 0x6718`, `trading`).
    pub(crate) trade: RefCell<Option<crate::trading::Trade>>,
    /// The store manager's flags (`storefront`).
    pub(crate) store: crate::storefront::StoreCell,
    /// The store's catalog header, from 0x0988 (`storefront`).
    pub(crate) store_catalog: RefCell<openstar_wire::StoreCatalogHeader>,
    /// The store's offers and purchase history, from 0x098B and 0x098E, and its tables (`store_offers`).
    pub(crate) store_offers: RefCell<crate::store_offers::Offers>,
    pub(crate) store_tables: crate::store_offers::StoreTables,
    /// 0x0770 was sent and 0x0970 has not answered it.
    pub(crate) credd_redeeming: Cell<bool>,
    /// The store's window, its requests and the events its environment gets (`store_ui`).
    pub(crate) store_ui: crate::store_ui::StoreUi,
    /// The daily login counters (`daily_login`) and `DailyLoginReward.tbl`.
    pub(crate) daily_login: crate::daily_login::DailyLoginCell,
    pub(crate) daily_login_rewards: Vec<crate::daily_login::DailyLoginRewardRow>,
    /// `MatchingGameMap.tbl`, `MatchingGameType.tbl`, the worlds they name and `VeteranTier.tbl` (`content_finder`).
    pub(crate) content_finder: crate::content_finder::ContentFinderData,
    /// The C runtime's `rand()` state (`content_finder`'s shuffle).
    pub(crate) rand_state: Cell<u32>,
    /// 0x00F1's settings, the pending-removal timer and the nav point (`world_state`).
    pub(crate) world: RefCell<crate::world_state::WorldState>,
    /// `world + 0x8010`: 0x01B2's `(world id, prime level)` records (`world_state`).
    pub(crate) prime_levels: RefCell<Vec<(u32, u32)>>,
    /// The input actions' key bindings (`keybinding`).
    pub(crate) key_bindings: crate::keybinding::KeyBindings,
    pub(crate) controller: crate::controller::ControllerLink,
    /// The map tables (`map_zone`).
    pub(crate) map_zones: crate::map_zone::MapZones,
    /// The player's position (`unit + 0x11e0`) as the host last gave it.
    pub(crate) player_position: Cell<[f32; 3]>,
    /// The way the player faces (`unit + 0x12c0`), in radians from north to the west ([`Units::set_player_yaw`]).
    pub(crate) player_yaw: Cell<f32>,
    /// The world on the screen as the minimap shows it (`mini_map`).
    pub(crate) map_scene: RefCell<crate::mini_map::MapScene>,
    /// Where the units are (`unit + 0x11e0`), as the host last said ([`Units::set_unit_positions`]).
    pub(crate) unit_positions: RefCell<HashMap<u32, [f32; 3]>>,
    /// Other `en-US.bin` texts the store's events pass, by text id.
    pub(crate) ui_texts: HashMap<u32, String>,
    /// The local player's paths (`DAT_140c65970`), `None` before 0x06BC.
    pub(crate) paths: RefCell<Option<crate::path::PlayerPaths>>,
    /// `PathLevel.tbl` per path.
    pub(crate) path_levels: crate::path::PathLevels,
    /// `PathScientistScanBotProfile.tbl` by `ID` (`path`).
    pub(crate) scanbot_profiles: crate::path::ScanBotProfiles,
    /// `PathReward.tbl` in table order (`path`).
    pub(crate) path_rewards: crate::path::PathRewards,
    /// `PathEpisode.tbl` and `PathMission.tbl` (`path_episode`).
    pub(crate) path_data: crate::path_episode::PathData,
    pub(crate) quest_directions: crate::quest_direction::QuestDirectionTables,
    /// `TaxiRoute.tbl`'s legs: `ID`, source and destination node (`taxi`).
    pub(crate) taxi_routes: Vec<(u32, u32, u32)>,
    /// `TaxiNode.tbl` by `ID` (`taxi`).
    pub(crate) taxi_nodes: std::collections::BTreeMap<u32, crate::taxi::TaxiNodeRow>,
    /// The unlocked taxi nodes (`DAT_140c659d0 + 0x108`) from 0x0188 / 0x0186 / 0x0187 (`taxi`).
    pub(crate) taxi_unlocked: RefCell<std::collections::BTreeSet<u32>>,
    /// 0x01B4's explored hexes per map zone (`map_zone`).
    pub(crate) zone_exploration: RefCell<HashMap<u32, crate::map_zone::ZoneExploration>>,
    /// The characters and realms the server was asked for (`name_lookup`).
    pub(crate) name_lookups: RefCell<crate::name_lookup::NameLookups>,
    /// `InitiatePTRCharacterCopy`'s send limit, once set up (`DAT_140dc4c80`).
    pub(crate) ptr_copy_limit: RefCell<Option<crate::reward_rotation::SendLimit>>,
    /// `Spell4Tag.tbl`'s names by id (`ability_book`).
    pub(crate) spell_tag_names: HashMap<u32, String>,
    /// The last `/who` (`who`).
    pub(crate) who_search: RefCell<crate::who::WhoSearch>,
    /// The speech bubbles, the countdown and the story panels' table (`speech`).
    pub(crate) speech: RefCell<crate::speech::Speech>,
    /// The tracked things, hex groups and generic map nodes (`map_overlay`).
    pub(crate) map_overlays: RefCell<crate::map_overlay::MapOverlays>,
    /// The generic unlock manager (`DAT_140c65910`, `generic_unlock`).
    pub(crate) generic_unlocks: RefCell<crate::generic_unlock::GenericUnlocks>,
    /// `Class.tbl` name text ids by `ID` (`player_info`).
    pub(crate) class_names: HashMap<u32, crate::player_info::ClassNames>,
    /// `Race.tbl` name text ids by `ID` (`crate::quest`).
    pub(crate) race_names: HashMap<u32, crate::player_info::ClassNames>,
    /// The player's path episodes and the current one (`path_episode`).
    pub(crate) path_episodes: RefCell<crate::path_episode::Episodes>,
    /// The soldier holdouts' statuses and the active set (`soldier_event`).
    pub(crate) soldier_events: RefCell<crate::soldier_event::SoldierEvents>,
    /// The Explorer's power maps and clues (`crate::path_explorer`), and the Scientist's experiment.
    pub(crate) explorer: RefCell<crate::path_explorer::ExplorerState>,
    pub(crate) experiment: RefCell<crate::path_scientist::Experiment>,
    /// The Settler hubs' avenue totals and the infrastructures' states (`settler_hub`).
    pub(crate) settler: RefCell<crate::settler_hub::SettlerState>,
    /// `Quest2.tbl`, `QuestObjective.tbl`, `Episode.tbl` and `EpisodeQuest.tbl` (`quest_log`).
    pub(crate) quest_data: crate::quest_log::QuestData,
    /// The quest log and its episodes (`quest_log`).
    pub(crate) quest_log: RefCell<crate::quest_log::QuestLog>,
    /// The local player's reputation per `Faction2` id (`world + 0x1b90`, `crate::reputation`).
    pub(crate) reputations: RefCell<std::collections::BTreeMap<u32, f32>>,
    /// The reputations `GetReputationInfo` lists, by `Faction2` id (`world + 0x1bd0`, `crate::reputation`).
    pub(crate) reputation_list: RefCell<std::collections::BTreeMap<u32, f32>>,
    /// The joined public events (`DAT_140c65980`).
    pub(crate) public_events: RefCell<std::collections::BTreeMap<u32, crate::public_event::PublicEventState>>,
    /// The zone's active public events (`DAT_140c65988 + 0xd0`, `crate::public_event`).
    pub(crate) active_public_events: RefCell<std::collections::BTreeSet<u32>>,
    /// `PublicEvent.tbl` ids and their live events' flag 0x8 (`crate::public_event`).
    pub(crate) public_event_tables: crate::public_event::PublicEventTables,
    /// `LuaEvent.tbl` (`crate::server_event`).
    pub(crate) lua_events: crate::server_event::LuaEvents,
    /// `LiveEvent.tbl` (`crate::live_event`).
    pub(crate) live_event_tables: crate::live_event::LiveEventTables,
    /// The public event votes in arrival order (`DAT_140c65980 + 0x30`, `crate::public_event`).
    pub(crate) public_event_votes: RefCell<Vec<crate::public_event::PublicEventVote>>,
    /// The match state (`DAT_140c65b98`).
    pub(crate) matching: RefCell<crate::matching::Matching>,
    /// `PvPRatingFloor.tbl` in row order (`crate::pvp_rating`).
    pub(crate) pvp_rating_floors: Vec<crate::pvp_rating::PvpRatingFloorRow>,
    /// The groups (`world + 0x6c10`).
    pub(crate) groups: RefCell<crate::group::Groups>,
    /// The player's phase masks from 0x0171 as (occupied `world + 0x674c`, visible `world + 0x6750`); both 1 as
    /// `FUN_1403e1400` constructs the world.
    pub(crate) phase_masks: Cell<(u32, u32)>,
    /// The account's premium tier (`DAT_140c658d0 + 0x08`).
    pub(crate) premium_tier: Cell<u8>,
    /// `AccountItem.tbl` and `Entitlement.tbl` (`account_inventory`).
    pub(crate) account_item_tables: crate::account_inventory::AccountItemTables,
    /// What the unit tooltips read of the tables (`crate::unit_tooltip`).
    pub(crate) unit_tooltips: crate::unit_tooltip::UnitTooltipTables,
    /// The static per-tier reward properties' tables (`crate::reward_property`).
    pub(crate) static_reward_tables: crate::reward_property::StaticRewardTables,
    /// The active costume slot, 0-based, -1 for none (`world + 0xa40`, `crate::costume`).
    pub(crate) costume_index: Cell<i32>,
    /// The Holo-Wardrobe's unlocked items and change cooldown (`crate::costume`).
    pub(crate) wardrobe: RefCell<crate::costume::Wardrobe>,
    /// `DyeColorRamp.tbl` and the `ItemDisplay` dye channels `Game.Costume` reads (`crate::costume`).
    pub(crate) costume_tables: crate::costume::CostumeTables,
    /// The guild list (`DAT_140c7de18`, `crate::guild`).
    pub(crate) guilds: RefCell<crate::guild::Guilds>,
    /// The character names the guild logs wait for (`crate::guild_roster`).
    pub(crate) guild_names: RefCell<crate::guild_roster::GuildNames>,
    /// The addon communication channels (`crate::iccomm`).
    pub(crate) iccomm: RefCell<crate::iccomm::IcComms>,
    /// 0x010E's owned residence and privacy flags (`crate::housing`).
    pub(crate) housing_basics: Cell<crate::housing::HousingBasics>,
    /// The housing neighbors from 0x0507 / 0x0519 (`DAT_140c659f0 + 0x1f0`, `crate::housing`).
    pub(crate) housing_neighbors: RefCell<crate::housing::Neighbors>,
    /// The random residence list from 0x0527 (`DAT_140c659f0 + 0x200`).
    pub(crate) housing_random_residences: RefCell<Vec<openstar_wire::HousingSearchRecord>>,
    /// The random community list from 0x0526 (`DAT_140c659f0 + 0x220`).
    pub(crate) housing_random_communities: RefCell<Vec<openstar_wire::HousingSearchRecord>>,
    /// The plug vendor list from 0x0508 (`DAT_140c659f0 + 0xf0`): its `HousingPlugItem.tbl` ids in message order.
    pub(crate) housing_vendor_list: RefCell<Vec<u32>>,
    /// `ColorShift.tbl` and the housing decor and plug tables (`crate::housing`).
    pub(crate) housing_tables: crate::housing::HousingTables,
    /// The place in `housing_tables.decor` of each `HousingDecorInfo.tbl` id.
    pub(crate) housing_decor_rows: HashMap<u32, usize>,
    /// The listed residences with their plots and decor (`DAT_140c7dfb0`), and the edit state (`crate::residence`).
    pub(crate) residences: RefCell<crate::residence::Residences>,
    /// The realm and id of the character the world is entered with ([`Units::set_own_character`]).
    pub(crate) own_character: Cell<(u16, u64)>,
    /// `RewardTrack.tbl` types and `RewardTrackRewards.tbl` ids (`crate::reward_track`).
    pub(crate) reward_track_tables: crate::reward_track::RewardTrackTables,
    /// The reward tracks and the active one per type (`DAT_140c65a38`, `crate::reward_track`).
    pub(crate) reward_tracks: RefCell<crate::reward_track::RewardTracks>,
    /// `Challenge.tbl` types (`crate::challenge`).
    pub(crate) challenge_tables: crate::challenge::ChallengeTables,
    /// The universal schematics' materials (`DAT_140c65b90 + 0xB0`, `crate::crafting`).
    pub(crate) crafting_tables: crate::crafting::CraftingTables,
    /// The profession manager (world `+0x1698`) and the current craft (`crate::tradeskill`).
    pub(crate) professions: RefCell<crate::tradeskill::Professions>,
    /// The datacube manager's static rows (`DAT_140c659b0`, `crate::datacube`).
    pub(crate) datacube_tables: crate::datacube::DatacubeTables,
    /// The datacube manager's progress (`+0x3f0`, `+0x410`, `+0x430`).
    pub(crate) datacubes: RefCell<crate::datacube::DatacubeProgress>,
    /// The resource conversions (`DAT_140c659c8`, `crate::resource_conversion`).
    pub(crate) resource_conversions: crate::resource_conversion::ResourceConversions,
    /// The Primal Matrix node store (`DAT_140c65a50`) and reward rows (`crate::primal_matrix`).
    pub(crate) primal_matrix: crate::primal_matrix::PrimalMatrixTables,
    /// The nodes' saved ranks from 0x06DF (store record `+0x40`), by node id.
    pub(crate) primal_matrix_ranks: RefCell<HashMap<u32, u8>>,
    /// The archive's article, entry and category rows (`DAT_140c65998`, `crate::galactic_archive`).
    pub(crate) archive_tables: crate::galactic_archive::ArchiveTables,
    /// The Galactic Archive's articles (`DAT_140c65990`, `crate::galactic_archive`).
    pub(crate) archive: RefCell<crate::galactic_archive::Archive>,
    /// The challenges' live state (`DAT_140c65948`, `crate::challenge`).
    pub(crate) challenges: RefCell<crate::challenge::Challenges>,
    /// The zone completion manager (`DAT_140c65a20`).
    pub(crate) zone_completion: RefCell<crate::zone_completion::ZoneCompletion>,
    /// The account's pending items (`*(DAT_140c635f0 + 0x15d0)`, `account_inventory`).
    pub(crate) account_inventory: RefCell<crate::account_inventory::AccountInventory>,
    /// The account's and the character's entitlements (`mgr + 0x98`, `world + 0x7f58`, `crate::entitlement`).
    pub(crate) entitlements: RefCell<crate::entitlement::Entitlements>,
    /// `Prerequisite.tbl` (`prerequisite`).
    pub(crate) prerequisites: crate::prerequisite::Prerequisites,
    /// `Prerequisite.localizedTextIdFailure`'s text by prerequisite id, where it is not empty (`prerequisite`).
    pub(crate) prerequisite_failures: HashMap<u32, String>,
    /// Each class's innate tiers from `Class.tbl` (`innate`).
    pub(crate) class_innates: HashMap<u32, crate::innate::ClassInnate>,
    /// The innate record's current index (`world + 0x6d90` `+0x30`), [`crate::innate::UNSELECTED`] until 0x019F.
    pub(crate) innate_index: Cell<usize>,
    /// The world's built-in shortcuts (`GCBar`, `DAT_140c89d80`), made with the world (`gc_bar`).
    pub(crate) gc_bar: RefCell<crate::gc_bar::GcBar>,
    pub(crate) mounts: crate::collectibles::MountData,
    /// `UnitVehicle.tbl` and the riders' postures, and the wish to get off one ([`crate::vehicle`]).
    pub(crate) vehicles: openstar_rules::Vehicles,
    pub(crate) disembark: RefCell<crate::vehicle::Disembark>,
    /// `player.moveSpeed` as the console variables last had it ([`Units::sync_console_variables`]).
    pub(crate) move_speed_setting: Cell<u32>,
    /// `spell.disableAutoTargeting` as the console variables last had it ([`Units::sync_console_variables`]).
    pub(crate) auto_targeting_off: Cell<bool>,
    pub(crate) action_slot_prerequisites: Vec<u32>,
    /// The local player's XP and Elder Points (`crate::xp`).
    pub(crate) xp: RefCell<crate::xp::XpTracker>,
    /// The host's wall clock, for what the store times by it (`crate::wall_clock`).
    pub(crate) wall_clock: RefCell<Option<std::sync::Arc<dyn crate::wall_clock::WallClock + Send + Sync>>>,
    /// The pet customization records (`world + 0x7e88`) by pet type and id (`crate::collectibles`).
    pub(crate) pet_customizations: RefCell<crate::collectibles::PetCustomizations>,
    /// `PetFlair.tbl` by `ID` (`FUN_140224d00`, `crate::collectibles`).
    pub(crate) pet_flairs: crate::collectibles::PetFlairs,
    /// The unlocked pet flair by type and the unlock counts (`world + 0x7e68`, `+0x7ea8`, `crate::collectibles`).
    pub(crate) pet_flair_unlocks: RefCell<crate::collectibles::PetFlairUnlocks>,
    /// `CommunicatorMessages.tbl` and the quests' contacts (`crate::communicator`).
    pub(crate) communicator_data: crate::communicator::CommunicatorData,
    /// The communicator manager (`DAT_140c7cc70`, `crate::communicator`).
    pub(crate) communicator: RefCell<crate::communicator::Communicator>,
    /// The dialog's quest and creature texts (`crate::dialog`).
    pub(crate) dialog_data: crate::dialog::DialogData,
    /// The quests each creature gives and receives (`creatureInfo + 0x58` / `+0x60`), from `communicator_data`.
    pub(crate) creature_quests: std::sync::OnceLock<crate::dialog::CreatureQuests>,
    /// What the units' activation rows read of the tables (`crate::activation`).
    pub(crate) activation_tables: crate::activation::ActivationTables,
    /// The units' activation rows (`unit + 0x1910`).
    pub(crate) activations: RefCell<crate::activation::Activations>,
    /// The unit the Interact key acts on (`world + 0x6720`, `crate::interaction`).
    pub(crate) interact_target: Cell<u32>,
    /// The nearby candidate for it (`world + 0x6728`).
    pub(crate) interact_nearby: Cell<u32>,
    /// The walk to a unit out of reach (`world + 0x70b0`, `auto_walk`), `None` for none.
    pub(crate) auto_walk: Cell<Option<crate::auto_walk::AutoWalk>>,
    pub(crate) walk_settings: Cell<crate::auto_walk::WalkSettings>,
    /// Automatic mouse mode is on ([`Units::set_auto_look`]).
    pub(crate) auto_look: Cell<bool>,
    /// The item shortcuts the shortcut bars show ([`crate::gc_bar::refresh_bar_item`]).
    pub(crate) bar_items: RefCell<crate::gc_bar::BarItems>,
    /// The item and macro shortcuts activated, for [`crate::item_use::run_shortcut_uses`].
    pub(crate) shortcut_uses: RefCell<Vec<crate::item_use::ShortcutUse>>,
    /// The units' hit radii, as the host last said ([`Units::set_hit_radii`]).
    pub(crate) hit_radii: RefCell<HashMap<u32, f32>>,
    /// The ability waiting for a place, and the place under the mouse ([`crate::ground_reticle`]).
    pub(crate) ground_reticle: Cell<Option<crate::ground_reticle::GroundReticle>>,
    pub(crate) ground_place: Cell<Option<crate::ground_reticle::GroundPlace>>,
    /// Where the dialog's NPC has its speech bubble's point on the screen (`crate::world_window`).
    pub(crate) overhead_anchor: Cell<(u32, [f32; 2])>,
    /// The world's camera of the last frame (`world + 0x71a0`, `crate::world_window`).
    pub(crate) camera: Cell<Option<crate::world_window::ScreenCamera>>,
    /// `ClientSideInteraction.tbl` and the world's interaction (`world + 0x7188`, `crate::csi`).
    pub(crate) csi_tables: crate::csi::CsiTables,
    pub(crate) csi: RefCell<crate::csi::CsiState>,
    /// What [`crate::unit_extras`] has the tables and state of.
    pub(crate) extras: crate::unit_extras::UnitExtras,
}

/// A message a Lua call asks the client to send to the server.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientRequest {
    /// 0x00BF and 0x00C0, leaving the world ([`crate::game_exit`]).
    LogoutRequest(openstar_wire::LogoutRequest),
    LogoutConfirm(openstar_wire::LogoutConfirm),
    /// 0x04DB, an action bar press or release ([`crate::action_bar`]).
    AbilityButton(openstar_wire::AbilityButton),
    /// 0x009A, an action bar cast ([`crate::action_bar`]).
    CastAbilitySlot(openstar_wire::CastAbilitySlot),
    /// 0x009B, a cast at a place on the ground ([`crate::ground_reticle`]).
    CastAbilitySlotAtPosition(openstar_wire::CastAbilitySlotAtPosition),
    /// 0x0177, the weapon drawn or sheathed by its key ([`Units::toggle_weapon`]).
    SetWeaponSheathed(openstar_wire::SetWeaponSheathed),
    /// 0x00DE, an evade dash ([`crate::dash`]).
    Dash(openstar_wire::Dash),
    /// 0x015C, the dash that breaks a knockdown ([`crate::dash`]).
    KnockdownBreak(openstar_wire::KnockdownBreak),
    /// 0x015A, from `Unit:Resurrect`.
    Resurrect(ResurrectRequest),
    /// 0x0185, from `GameLib.SetTargetUnit` (`FUN_14055b0e0`).
    Target(TargetUnitChanged),
    /// 0x03BF, from `FriendshipLib.GetLocations` (`FUN_14070e070`).
    FriendshipGetLocations(openstar_wire::FriendshipGetLocationsRequest),
    /// 0x078E, from `CharacterTitle.SetTitle` (`FUN_14072c8c0`).
    SetCharacterTitle(openstar_wire::SetCharacterTitle),
    /// 0x057C, from `GameLib.LeavePendingRemovalInstance` (`FUN_1406f56f0`).
    LeavePendingRemoval(openstar_wire::LeavePendingRemovalInstance),
    /// 0x07CC, from `GameLib.RequestRewardUpdate` (`FUN_140636ba0`).
    RequestRewardUpdate(openstar_wire::RequestRewardRotationUpdate),
    /// 0x012B, from `GameLib.SetSharedChallengePreference` (`FUN_1407055b0`).
    PlayerPreference(openstar_wire::SetPlayerPreferenceOption),
    /// 0x082D, as the store's environment is built and from its `StorefrontLib.RequestCatalog` (`FUN_1404eae10`).
    StorefrontCatalog(openstar_wire::StorefrontCatalogRequest),
    /// 0x082A, from the store's `StorefrontLib.PurchaseOffer` (`FUN_140450720`).
    StorefrontPurchase(openstar_wire::StorefrontPurchaseOffer),
    /// 0x0828, from the same for somebody else (`FUN_1404507e0`).
    StorefrontGift(Box<openstar_wire::StorefrontGiftOffer>),
    /// 0x0839, from the store's `AccountItemLib.TakeAccountItem` (`FUN_140006d00`).
    TakeAccountItem(openstar_wire::TakeAccountItem),
    /// 0x0233, from the store's `AccountItemLib.ClaimPendingItemGroup` (`FUN_140006ba0`).
    ClaimPendingItemGroup(openstar_wire::ClaimPendingItemGroup),
    /// 0x03F1, from the store's `AccountItemLib.GiftPendingItemGroupToAccount` (`FUN_140006e50`).
    GiftPendingToAccount(openstar_wire::GiftPendingItemGroupToAccount),
    /// 0x03F2, from the store's `AccountItemLib.GiftPendingItemGroupToCharacter` (`FUN_140006d60`).
    GiftPendingToCharacter(openstar_wire::GiftPendingItemGroupToCharacter),
    /// 0x0770, from the store's `AccountItemLib.RedeemCREDD` (`FUN_140006f80`).
    RedeemCredd(openstar_wire::RedeemCREDD),
    /// 0x082E, from the store's `StorefrontLib.RequestHistory` (`FUN_1404f1d50`).
    StorefrontHistory(openstar_wire::StorefrontHistoryRequest),
    /// 0x0170, from `GameLib.SetIgnoreDuelRequests` (`FUN_140701290`).
    IgnoreDuels(openstar_wire::SetIgnoreDuelRequests),
    /// 0x015D, from `GameLib.RollOnLoot` / `PassOnLoot` (`FUN_1406ff680` / `FUN_1406ff820`).
    LootRollChoice(openstar_wire::LootRollChoice),
    /// 0x00B5, from `GameLib.AssignMasterLoot` (`FUN_140700b30`).
    LootMasterAssign(openstar_wire::LootMasterAssign),
    /// 0x0173, from `GameLib.TogglePvpFlags` (`FUN_140701090`).
    TogglePvpFlags(openstar_wire::TogglePvpFlags),
    /// 0x016F, from `GameLib.SetCurrentClassInnateAbilityIndex` (`FUN_1406f7080`).
    SetInnateIndex(openstar_wire::SetClassInnateAbilityIndex),
    /// 0x00EC, from `GameLib.InitiateDuel` (`FUN_140701120`).
    DuelInitiate(openstar_wire::DuelInitiate),
    /// 0x00E8, from `GameLib.AcceptDuel` (`FUN_140701150`).
    DuelAccept(openstar_wire::DuelAccept),
    /// 0x00E9, from `GameLib.DeclineDuel` (`FUN_140701180`).
    DuelDecline(openstar_wire::DuelDecline),
    /// 0x00EA, from `GameLib.ForfeitDuel` (`FUN_1407011b0`).
    DuelForfeit(openstar_wire::DuelForfeit),
    /// 0x082F, from `GameLib.SummonVanityPet` (`FUN_140705f90`).
    SummonVanityPet(openstar_wire::SummonVanityPet),
    /// 0x0801, from Escape (`FUN_1404d8a90` -> `FUN_14039cce0`, [`crate::escape`]).
    CancelCast(openstar_wire::CancelCast),
    /// 0x018F, from `P2PTrading.CancelTrade` (`FUN_14074bb60`).
    CancelTrade(openstar_wire::P2PTradeCancel),
    /// 0x0191, from `P2PTrading.DeclineInvite` (`FUN_14074aed0`), and for an invite the client cannot take
    /// (`FUN_1403a6e60`).
    DeclineTrade(openstar_wire::P2PTradeDeclineInvite),
    /// 0x0192, from `P2PTrading.InitiateTrade` (`FUN_14074ada0` -> `FUN_1403a6a40`).
    InitiateTrade(openstar_wire::P2PTradeInitiate),
    /// 0x018C, from `P2PTrading.AcceptInvite` (`FUN_14074ae30`).
    AcceptTrade(openstar_wire::P2PTradeAcceptInvite),
    /// 0x018D, from `P2PTrading.AddItem` (`FUN_14074af50`).
    AddTradeItem(openstar_wire::P2PTradeAddItem),
    /// 0x0194, from `P2PTrading.RemoveItem` (`FUN_14074b020` -> `FUN_1403a6c50`).
    RemoveTradeItem(openstar_wire::P2PTradeRemoveItem),
    /// 0x0197, from `P2PTrading.SetMoney` (`FUN_14074b0c0` -> `FUN_1403a6ce0`).
    SetTradeMoney(openstar_wire::P2PTradeSetMoney),
    /// 0x0190, from `P2PTrading.UnCommit` (`FUN_14074b160`) and the trade window's commit (`FUN_1403a6e00`).
    CommitTrade(openstar_wire::P2PTradeCommitToggle),
    /// 0x033F, from `Game.CustomerSurvey:SendResult` (`FUN_14073d730` -> `FUN_1404b41c0`).
    CustomerSurveySendResult(openstar_wire::CustomerSurveySendResult),
    /// 0x06D1, from the `SubmitSupportTicket` confirm button (`FUN_14051d2e0`).
    SubmitSupportTicket(Box<openstar_wire::SubmitSupportTicket>),
    /// 0x0094, from `Game.ItemAuction:Cancel` (`FUN_1406a20c0`).
    CancelItemAuction(openstar_wire::CancelItemAuction),
    /// 0x055E, from the `MarketplaceAuctionBuySubmit` confirm button (`FUN_1406a0740`).
    PlaceItemAuctionBid(openstar_wire::PlaceItemAuctionBid),
    /// 0x06DC, from the `MarketplaceAuctionSellSubmit` confirm button (`FUN_140519a00`).
    PostItemAuction(openstar_wire::PostItemAuction),
    /// 0x06DA, from the `MarketplaceCommoditiesSubmit` confirm button (`FUN_1406a0570`).
    PostCommodityOrder(openstar_wire::PostCommodityOrder),
    /// 0x0265 and 0x026B, from the `CREDDExchangeSubmit` confirm button (`FUN_1405194b0`).
    PostCreddBuyOrder(openstar_wire::PostCREDDBuyOrder),
    PostCreddSellOrder(openstar_wire::PostCREDDSellOrder),
    /// 0x00C2, from the `CastSpellService` confirm button (`FUN_140520c10` -> `FUN_1403994f0`).
    CastServiceTokenSpell(openstar_wire::CastServiceTokenSpell),
    /// 0x03E6, from `MarketplaceLib.RequestCommodityInfo` (`FUN_14075f0d0`).
    RequestCommodityInfo(openstar_wire::RequestCommodityInfo),
    /// 0x07DC, from `MarketplaceLib.RequestItemAuctionsByItems` (`FUN_140760460` -> `FUN_14075fd90`).
    RequestItemAuctions(openstar_wire::RequestItemAuctions),
    /// 0x0122, from `MailSystemLib.MarkMultipleMessagesAsRead` (`FUN_1406b5a40` -> `FUN_14062b0b0`).
    MailMarkRead(openstar_wire::MailMarkRead),
    /// 0x0125, from `MailSystemLib.TakeAllAttachmentsFromMultipleMessages` (`FUN_1406b56f0` -> `FUN_14062aa70`).
    MailTakeAll(openstar_wire::MailTakeAll),
    /// 0x011E, from `MailSystemLib.DeleteMultipleMessages` (`FUN_1406b53a0` -> `FUN_14062ad80`).
    MailDelete(openstar_wire::MailDelete),
    /// 0x0126, from `Game.MailSystem:TakeAttachment` (`FUN_1406b4ad0` -> `FUN_14062a8c0`).
    MailTakeAttachment(openstar_wire::MailTakeAttachment),
    /// 0x0127, from `Game.MailSystem:TakeMoney` (`FUN_1406b4b60` -> `FUN_14062af50`).
    MailTakeMoney(openstar_wire::MailTakeMoney),
    /// 0x0123, from `Game.MailSystem:PayCoD` (`FUN_1406b4ba0` -> `FUN_14062b000`).
    MailPayCod(openstar_wire::MailPayCod),
    /// 0x0124, from `Game.MailSystem:ReturnToSender` (`FUN_1406b4810` -> `FUN_14062acc0`).
    MailReturn(openstar_wire::MailReturn),
    /// 0x0168, from the `SendMail` confirm button (`FUN_14062a4c0` / `FUN_14062a5f0`; [`crate::mail`]).
    MailSend(Box<openstar_wire::MailSend>),
    /// 0x01C3, from `ChatChannel:Send` and the channel slash commands (`FUN_140401e40`; `chat`).
    ChatSend(openstar_wire::ChatSend),
    /// 0x01D4, the same on the Whisper channel (`FUN_140401e40`; `chat`).
    ChatWhisperSend(openstar_wire::ChatWhisperSend),
    /// 0x03E0, from the `/c` and `/cc` slash commands (`FUN_14063fb10`; `chat`).
    ServerConsoleCommand(openstar_wire::ServerConsoleCommand),
    /// 0x01D2, from `ChatChannel:RequestMembers` (`FUN_1406928b0`; `chat`).
    ChatChannelRequestMembers(openstar_wire::ChatChannelRequestMembers),
    /// 0x01BE, from `ChatChannel:Leave` (`FUN_140692bc0`).
    ChatChannelLeave(openstar_wire::ChatChannelLeave),
    /// 0x01BD, from `ChatChannel:Kick` (`FUN_140692c40`).
    ChatChannelKick(openstar_wire::ChatChannelKick),
    /// 0x01CF, from `ChatChannel:PassOwner` (`FUN_140692a60`).
    ChatChannelPassOwner(openstar_wire::ChatChannelPassOwner),
    /// 0x01CD, from `ChatChannel:SetModerator` (`FUN_1406921c0`).
    ChatChannelSetModerator(openstar_wire::ChatChannelSetModerator),
    /// 0x01CE, from `ChatChannel:SetMute` (`FUN_140692930`).
    ChatChannelSetMute(openstar_wire::ChatChannelSetMute),
    /// 0x01D0, from `ChatChannel:SetPassword` (`FUN_140692d20`).
    ChatChannelSetPassword(openstar_wire::ChatChannelSetPassword),
    /// 0x01BA, from `ChatSystemLib.JoinChannel` (`FUN_140730c30`; `chat`).
    ChatChannelJoin(openstar_wire::ChatChannelJoinRequest),
    /// 0x03ED, from `MarketplaceLib.RequestOwnedItemAuctions` (`FUN_1407607f0`).
    RequestOwnedItemAuctions(openstar_wire::RequestOwnedItemAuctions),
    /// 0x03EC, from `MarketplaceLib.RequestOwnedCommodityOrders` (`FUN_14075f110`).
    RequestOwnedCommodityOrders(openstar_wire::RequestOwnedCommodityOrders),
    /// 0x0269, from `CREDDExchangeLib.RequestExchangeInfo` (`FUN_1407123c0`).
    RequestCreddExchangeInfo(openstar_wire::RequestCREDDExchangeInfo),
    /// 0x0799, from `LeaderboardLib.GetLeaderboard` for a stale PvP board (`FUN_1404d3b40`).
    PvpLeaderboard(openstar_wire::PvpLeaderboardRequest),
    /// 0x078F, from `AccountItemLib.RequestDailyLoginRewards` (`FUN_1404e6a80` -> `FUN_1400070f0`).
    ClaimDailyLoginRewards(openstar_wire::ClaimDailyLoginRewards),
    /// 0x079E, from `AccountItemLib.RequestPremiumLockboxKey` (`FUN_1404e6aa0`).
    ClaimPremiumLockboxKey(openstar_wire::ClaimPremiumLockboxKey),
    /// 0x0105, from `GalacticArchiveArticle:SetViewed` (`FUN_14066c1a0`).
    ArchiveSetViewed(openstar_wire::GalacticArchiveSetViewed),
    /// 0x0570, for a keyset the server has not sent yet (`FUN_1404d7330`; `keybinding`).
    KeySetRequest(openstar_wire::InputKeySetRequest),
    /// 0x0571, from `GameLib.SetCurrInputKeySet` (`FUN_1406f5fe0`).
    SetKeySet(openstar_wire::SetCurrentInputKeySet),
    /// 0x056F, the current keyset's bindings that differ from the base map, from the `SaveKeyBinding` confirm
    /// button (`FUN_1405212e0` → `FUN_1404db030`).
    SaveKeySet(openstar_wire::KeyBindingSetData),
    /// 0x0400, from `GameLib.ConfirmPartialUnlock` (`FUN_1404528b0`).
    ConfirmPartialUnlock(openstar_wire::ConfirmPartialUnlockRequest),
    /// 0x0364, from `Quest:SetTracked` / `Quest:ToggleTracked` (`FUN_1405fcb80`).
    QuestTrack(openstar_wire::QuestTrack),
    /// 0x035A, from `Quest:Abandon` (`FUN_140665210`) and `QuestLib.AbandonAllPvPQuests` (`FUN_1405fd320`).
    QuestAbandon(openstar_wire::QuestAbandon),
    /// 0x07ED, from `PetCustomization:SetFlairInSlot` / `ClearFlairInSlot` (`FUN_1403a9940`).
    PetSetFlairInSlot(openstar_wire::PetSetFlairInSlot),
    /// 0x0256, from `CostumesLib.SetCostumeIndex` (`FUN_1403b8dc0`).
    SetCostumeIndex(openstar_wire::SetActiveCostumeIndex),
    /// 0x0255, from `Costume:SaveChanges` (`FUN_140740f60` -> `FUN_14073fe40`).
    CostumeSave(openstar_wire::CostumeSaveRequest),
    /// 0x0144, a costume window's customization bought ([`crate::customize`]).
    CommitCustomization(openstar_wire::CommitCharacterCustomization),
    /// 0x090F, from the `UnlockCostumeItem` confirm button (`FUN_14051f440` -> `FUN_1403b8f00`).
    CostumeUnlock(openstar_wire::CostumeUnlockItemFromInventory),
    /// 0x038B, from the `ForgetCostumeItem` confirm button (`FUN_14051fa40` -> `FUN_1403b90b0`).
    CostumeForget(openstar_wire::CostumeForgetUnlockedItem),
    /// 0x0857, from `CraftingLib.LearnTradeskill` (`FUN_140593db0`).
    TradeskillLearn(openstar_wire::TradeskillLearn),
    /// 0x0852, from `CraftingLib.CraftItem` (`FUN_1405a1970`), and 0x0851 for a coordinate profession.
    CraftingCraftItem(openstar_wire::CraftingCraftItem),
    CraftingCraftItemCatalyst(openstar_wire::CraftingCraftItemCatalyst),
    /// 0x084A, from `CraftingLib.AddAdditive` (`FUN_14059b7c0`).
    CraftingAdditive(openstar_wire::CraftingAdditive),
    /// 0x0850, from `CraftingLib.CompleteCraft` (`FUN_1405a1df0`), and 0x084F for a circuit board (`FUN_1405a1ee0`).
    CraftingComplete(openstar_wire::CraftingComplete),
    CraftingCompleteCircuit(openstar_wire::CraftingCompleteCircuit),
    /// 0x084D, from the resume prompt's Abandon button (`FUN_14051ba60`).
    CraftingAbandon(openstar_wire::CraftingAbandon),
    /// 0x084E, from `CraftingLib.PickTradeskillTalent` (`FUN_14059a900`).
    TradeskillPickTalent(openstar_wire::TradeskillPickTalent),
    /// 0x0858, from `CraftingLib.ResetTradeskillTalents` (`FUN_14059acb0`).
    TradeskillResetTalents(openstar_wire::TradeskillResetTalents),
    /// 0x052A, from `HousingLib.RequestCommunityPlacedResidencesList` (`FUN_1407365f0`).
    RequestHousingPlacedResidences(openstar_wire::RequestHousingPlacedResidences),
    /// 0x052E, from `HousingLib.RequestTakeMeHome` (`FUN_140736370`).
    RequestReturnHome(openstar_wire::RequestReturnHome),
    /// 0x00C9, from `Residence:SetResidencePrivacyLevel` (`FUN_1406ad0b0`).
    SetResidencePrivacy(openstar_wire::SetResidencePrivacy),
    /// 0x04EA, from `HousingLib.RequestCommunityRemoveResidence` (`FUN_1404b6c80`).
    RequestCommunityRemoveResidence(openstar_wire::RequestCommunityRemoveResidence),
    /// 0x04EC, from `HousingLib.CrateAllDecor` (`FUN_140732450`).
    CrateAllDecor(openstar_wire::CrateAllDecor),
    /// 0x04F5, from `Residence:DonateDecorToCommunityFromCrate` (`FUN_1406acea0` -> `FUN_1404b9ca0`).
    DonateDecorToCommunity(openstar_wire::DonateDecorToCommunity),
    /// 0x050A, from `Residence:ModifyResidenceDecor` (`FUN_1406ac5e0` -> `FUN_1404b77d0`).
    ModifyResidenceDecor(openstar_wire::ModifyResidenceDecor),
    /// 0x050B, from the methods of `Game.Decor` and the crate's (`crate::decor`).
    UpdateHousingDecor(openstar_wire::UpdateHousingDecor),
    /// 0x050D, from `Residence:PurchaseInteriorWallpaper` / `RemoveInteriorWallpaper` (`FUN_1404b79d0` /
    /// `FUN_1404b7bc0`).
    UpdateInteriorWallpaper(Box<openstar_wire::UpdateInteriorWallpaper>),
    /// 0x050E, from the residence's options (`FUN_1404b78d0`, `FUN_1404b7950`, `FUN_1406ad3e0`, `FUN_1406ad520`).
    SetResidenceOptions(openstar_wire::SetResidenceOptions),
    /// 0x0510, from the methods of `Game.HousingPlot` (`FUN_1404b73e0`, `FUN_1404b7540`, `FUN_1404b7620`).
    UpdateHousingPlug(openstar_wire::UpdateHousingPlug),
    /// 0x0525, from `HousingLib.RequestVendorList` (`FUN_1407363b0`).
    RequestPlugCatalog(openstar_wire::RequestPlugCatalog),
    /// 0x0529, from `Residence:RenameProperty` (`FUN_1406a9670` -> `FUN_1404b6d00`).
    RenameResidence(openstar_wire::RenameResidence),
    /// 0x052B, from `HousingLib.RequestCommunityPlacement` (`FUN_1404b6b90`).
    RequestCommunityPlacement(openstar_wire::RequestCommunityPlacement),
    /// 0x053C, from `HousingLib.SetEditMode` (`FUN_1404b59b0`).
    SetResidenceEditMode(openstar_wire::SetResidenceEditMode),
    /// 0x0513, from `HousingLib.NeighborInviteAccept` / `NeighborInviteDecline` (`FUN_140736050` / `FUN_140736080`).
    AnswerNeighborInvite(openstar_wire::AnswerNeighborInvite),
    /// 0x0515, from `HousingLib.NeighborEvict` (`FUN_140735fb0`).
    EvictHousingNeighbor(openstar_wire::EvictHousingNeighbor),
    /// 0x010C, from `GameLib.ShowGuildHolomark` (`FUN_1406f9c40` -> `FUN_1403cc480`).
    ShowGuildHolomark(openstar_wire::ShowGuildHolomark),
    /// 0x07A5, from `GameLib.ReplayLevelUp` (`FUN_140703b30` -> `FUN_1403c9e60` -> `FUN_1403c9df0`).
    PlayerLevelUpBroadcast(openstar_wire::PlayerLevelUpBroadcastRequest),
    /// 0x03E7, from `CREDDExchangeLib.GetCREDDHistory` (`FUN_140712490`).
    RequestCreddHistory(openstar_wire::RequestCREDDHistory),
    /// 0x0267, from `CREDDExchangeLib.CancelOrder` (`FUN_140712400`).
    CancelCreddOrder(openstar_wire::CancelCREDDOrder),
    /// 0x0416, from `GroupLib.Invite` (`FUN_140742950`).
    GroupInvite(openstar_wire::GroupInvite),
    /// 0x042E, from `GroupLib.SetLootRules` (`FUN_140743ff0`).
    GroupSetLootRules(openstar_wire::GroupSetLootRules),
    /// 0x0428, from `GroupLib.Kick` (`FUN_140742b40`).
    GroupKick(openstar_wire::GroupKick),
    /// 0x0432, from `GameLib.ClearAllTargetMarkers` (`FUN_140701950` -> `FUN_1406020b0`).
    GroupSetTargetMarker(openstar_wire::GroupSetTargetMarker),
    /// 0x0446, from `GroupLib.Promote` (`FUN_140742bd0`).
    GroupPromote(openstar_wire::GroupPromote),
    /// 0x042B, from `GroupLib.LeaveGroup` (`FUN_140743070`).
    GroupLeave(openstar_wire::GroupLeave),
    /// 0x0408, from `GroupLib.SetRoleDPS` / `SetRoleHealer` / `SetRoleTank` (`FUN_140601d20`).
    GroupSetMemberFlags(openstar_wire::GroupSetMemberFlags),
    /// 0x043E, from `GroupLib.AcceptMentoring` (`FUN_140742f20`).
    GroupAcceptMentoring(openstar_wire::GroupAcceptMentoring),
    /// 0x043B, from `GroupLib.CancelMentoring` (`FUN_140742fa0`).
    GroupCancelMentoring(openstar_wire::GroupCancelMentoring),
    /// 0x041A, from `GroupLib.AcceptInvite` / `DeclineInvite` (`FUN_1406019a0` / `FUN_140601a50`).
    GroupInviteResponse(openstar_wire::GroupInviteResponse),
    /// 0x0422, from `GroupLib.Join` (`FUN_1407427b0`).
    GroupJoinRequest(openstar_wire::GroupJoinRequest),
    /// 0x0453, from `GroupLib.AcceptRequest` / `DenyRequest` (`FUN_140742e10` / `FUN_140742ea0`).
    GroupRequestResponse(openstar_wire::GroupRequestResponse),
    /// 0x0406, from `GroupLib.ConvertToRaid`, `SetJoinRequestMethod` and `SetReferralMethod` (`FUN_140743d70`,
    /// `FUN_140601c10`, `FUN_140601c90`).
    GroupSetFlags(openstar_wire::GroupSetFlags),
    /// 0x044A, from `GroupLib.ReadyCheck` (`FUN_140602020`).
    GroupReadyCheckStart(openstar_wire::GroupReadyCheckStart),
    /// 0x0412, from `GroupLib.SetInstanceDifficulty` (`FUN_140743f30`).
    GroupSetInstanceDifficulty(openstar_wire::GroupSetInstanceDifficulty),
    /// 0x0411, from `GroupLib.GotoGroupInstance` (`FUN_140744610`).
    GroupGotoInstance(openstar_wire::GroupGotoInstance),
    /// 0x045C, from `GroupLib.SetOrder` (`FUN_140601f00`).
    GroupSetMemberOrder(openstar_wire::GroupSetMemberOrder),
    /// 0x0463, from `GroupLib.SwapOrder` (`FUN_140601df0`).
    GroupSwapMemberOrder(openstar_wire::GroupSwapMemberOrder),
    /// 0x0439, from `GroupLib.CloseMentoringAOIDialog` (`FUN_1406052d0`).
    GroupMentorAreaDialogClosed(openstar_wire::GroupMentorAreaDialogClosed),
    /// 0x03B4, from `FriendshipLib.AddByName` (`FUN_14070d1f0`).
    FriendshipAddByName(openstar_wire::FriendshipAddByName),
    /// 0x03C1, from `FriendshipLib.Remove` (`FUN_14070da00`).
    FriendshipRemove(openstar_wire::FriendshipRemoveByIdentity),
    /// 0x03BC, from `FriendshipLib.RespondToInvite` (`FUN_1405de7a0`).
    FriendshipInviteRespond(openstar_wire::FriendshipInviteRespond),
    /// 0x0531, from `HousingLib.RequestVisitPlayer` / `RequestVisitCommunityByName` (`FUN_1407367d0` /
    /// `FUN_140736890`), `VisitNeighborResidence`, `RequestRandomVisit` and `RequestRandomCommunityVisit`.
    VisitHousingResidence(openstar_wire::VisitHousingResidence),
    /// 0x04E7, from `HousingLib.AddItemToCrate` (`FUN_140733280` -> `FUN_1404b99b0`).
    DepositDecorItem(openstar_wire::DepositDecorItem),
    /// 0x0182, a bag's item dropped on another slot or equipped (`FUN_1403c17d0`, `bag_window`).
    ItemMove(openstar_wire::ItemMoveRequest),
    /// 0x017D, a part of a stack dropped on a bag's slot (`FUN_1406d50f0`, `bag_window`).
    ItemSplit(openstar_wire::ItemSplitRequest),
    /// 0x0943, an item used out of a bag (`FUN_140398cc0`, `bag_window`).
    ItemUse(openstar_wire::ItemUseRequest),
    /// 0x012A, a bag's crafting material put in the supply satchel (`FUN_1406d34c0`, `bag_window`).
    ItemToSupplySatchel(openstar_wire::ItemToSupplySatchel),
    /// 0x0802, a right click on a buff's icon (`FUN_14039cda0`, `buff_window`).
    CancelBuff(openstar_wire::CancelBuff),
    /// 0x00B6, a right click on a bank's item (`FUN_1406d34c0`, `bag_window`).
    BankQuickMove(openstar_wire::BankQuickMoveRequest),
    /// 0x015E, an item salvaged by its use or the `SalvageItem` confirm button (`FUN_1403c1460`, `bag_window`).
    ItemSalvage(openstar_wire::ItemSalvageRequest),
    /// 0x0149, from the `DeleteItem` confirm button (`FUN_1403c1360`, `confirm`).
    ItemDelete(openstar_wire::ItemDeleteRequest),
    /// 0x0512, from `HousingLib.NeighborInviteByName` (`FUN_140735eb0`).
    InviteHousingNeighbor(openstar_wire::InviteHousingNeighbor),
    /// 0x0518, from `HousingLib.NeighborSetPermission` (`FUN_1407360b0`).
    SetNeighborPermission(openstar_wire::SetNeighborPermission),
    /// 0x052D, from `HousingLib.RequestRandomResidenceList` (`FUN_140736410`).
    RequestRandomResidenceList(openstar_wire::RequestRandomResidenceList),
    /// 0x052C, from `HousingLib.RequestRandomCommunityList` (`FUN_140736500`).
    RequestRandomCommunityList(openstar_wire::RequestRandomCommunityList),
    /// 0x0538, from `HousingLib.SetCommunityPrivacyLevel` (`FUN_1407376f0`).
    SetCommunityPrivacy(openstar_wire::SetCommunityPrivacy),
    /// 0x04B1, from `HousingLib.ReserveCommunityPlot` (`FUN_140737350` -> `FUN_14057fe90`, op 0x29).
    GuildOperation(openstar_wire::GuildOperation),
    /// 0x03AC, from `FriendshipLib.SetPublicNote` (`FUN_14070eee0` -> `FUN_1405df1b0`).
    FriendshipSetPublicNote(openstar_wire::FriendshipSetPublicNote),
    /// 0x03A1, from `FriendshipLib.AccountInviteRespond` (`FUN_14070ec40` -> `FUN_1405df0e0`).
    FriendshipAccountInviteRespond(openstar_wire::FriendshipAccountInviteRespond),
    /// 0x03AF, from `FriendshipLib.AccountRemove` (`FUN_14070ecb0` -> `FUN_1405def50`).
    FriendshipAccountRemove(openstar_wire::FriendshipAccountRemove),
    /// 0x03BD, the batch `FriendshipLib.InviteMarkSeen` queues (`FUN_1405de890`, sent by `FUN_1405df820`).
    FriendshipInvitesMarkSeen(openstar_wire::FriendshipInvitesMarkSeen),
    /// 0x03A7, from `FriendshipLib.SetPersonalPresenceState` (`FUN_1405df560` -> `FUN_1405df720`).
    FriendshipSetAccountPresenceState(openstar_wire::FriendshipSetAccountPresenceState),
    /// 0x03B7, from `FriendshipLib.SetPersonalPresenceState` (`FUN_1405df560` / `FUN_1405de2e0`).
    FriendshipSetAutoResponseMessages(openstar_wire::FriendshipSetAutoResponseMessages),
    /// 0x03C7, from `FriendshipLib.SetNote` (`FUN_14070dad0` -> `FUN_1405de700`).
    FriendshipSetNote(openstar_wire::FriendshipSetNoteByIdentity),
    /// 0x03B3, from `FriendshipLib.SetType` / `AddByUnit` / `AddByGroupIndex` / `AddBySuggested` (`FUN_1405de590`).
    FriendshipAddByIdentity(openstar_wire::FriendshipAddByIdentity),
    /// 0x00B8, from `FriendshipLib.SetLock` (`FUN_14070e010`).
    FriendshipSetLock(openstar_wire::FriendshipSetLock),
    /// 0x039E, from `FriendshipLib.SetPersonalIgnoreStrangersState` (`FUN_14070e5d0`).
    FriendshipSetIgnoreStrangerInvites(openstar_wire::FriendshipSetIgnoreStrangerInvites),
    /// 0x0397, from `FriendshipLib.AccountAddByEmail` (`FUN_14070ea70` -> `FUN_1405ded30`).
    FriendshipAccountAddByEmail(openstar_wire::FriendshipAccountAddByEmail),
    /// 0x0398, from `FriendshipLib.AccountAddByUpgrade` (`FUN_14070eb50` -> `FUN_1405dee20`).
    FriendshipAccountAddByUpgrade(openstar_wire::FriendshipAccountAddByUpgrade),
    /// 0x03A2, from `FriendshipLib.AccountInviteMarkSeen` (`FUN_14070ec10` -> `FUN_1405df020`).
    FriendshipAccountInviteMarkSeen(openstar_wire::FriendshipAccountInviteMarkSeen),
    /// 0x039B, from `FriendshipLib.SetPublicDisplayName` (`FUN_14070ef30` -> `FUN_1405df280`).
    FriendshipSetPublicDisplayName(openstar_wire::FriendshipSetPublicDisplayName),
    /// 0x039D, from `FriendshipLib.SetFriendPrivateData` (`FUN_14070ef80` -> `FUN_1405df990`).
    FriendshipAccountSetPrivateData(openstar_wire::FriendshipAccountSetPrivateData),
    /// 0x0093, from `CommodityOrder:Cancel` (`FUN_1406a1270`).
    CancelCommodityOrder(openstar_wire::CancelCommodityOrder),
    /// 0x0163, from `GameLib.SetInstanceSettings` (`FUN_140701650`).
    SelectInstanceSettings(openstar_wire::SelectInstanceSettings),
    /// 0x0153, from `GameLib.ResetSingleInstance` (`FUN_1407017d0`).
    ResetSingleInstance(openstar_wire::ResetSingleInstance),
    /// 0x00D2, from `GameLib.OnClosedInstanceSettings` (`FUN_140701800`).
    CloseInstanceSettings(openstar_wire::CloseInstanceSettings),
    /// 0x07EA, from `GameLib.OnClosedInstanceSettings` ending the interaction (`FUN_1403a71f0`).
    SetInteraction(openstar_wire::SetInteraction),
    /// 0x0490, from `GuildLib.Accept` / `Decline` (`FUN_14075bcc0` / `FUN_14075bcf0`).
    GuildInviteRespond(openstar_wire::GuildInviteRespond),
    /// 0x04A6, from `Guild:Modify` (`FUN_140696a00` -> `FUN_14057e670`; `guild_object`).
    GuildModifyStandard(openstar_wire::GuildModifyStandard),
    /// 0x04CF, from `Guild:SetStandard` (`FUN_140698880`).
    GuildSetStandard(openstar_wire::GuildSetStandard),
    /// 0x04B2, from `Guild:ActivatePerk` (`FUN_14069b590` -> `FUN_14057fc00`).
    GuildActivatePerk(openstar_wire::GuildActivatePerk),
    /// 0x04B3, from `Guild:RenameBankTab` (`FUN_1406999c0` -> `FUN_14057f920`).
    GuildRenameBankTab(openstar_wire::GuildRenameBankTab),
    /// 0x04A8, from `Guild:DepositMoney` / `WithdrawMoney` (`FUN_14057fb20`).
    GuildBankTransferMoney(openstar_wire::GuildBankTransferMoney),
    /// 0x0477, from `Guild:OpenBankTab` (`FUN_14057ee50`; `guild_bank`).
    GuildBankOpenTab(openstar_wire::GuildBankOpenTab),
    /// 0x0471, an item moved within a guild's bank (`FUN_14057f0b0`; `guild_bank`).
    GuildBankMoveItem(openstar_wire::GuildBankMoveItem),
    /// 0x0473, an item moved between a guild's bank and the inventory (`FUN_14057f0b0`; `guild_bank`).
    GuildBankTransferItem(openstar_wire::GuildBankTransferItem),
    /// 0x0956, from `Guild:ListBossTokens` (`FUN_14057ef20`).
    WarPartyListBossTokens(openstar_wire::WarPartyListBossTokensRequest),
    /// 0x076F, from `GuildLib.RecruitmentSubscribe` / `RecruitmentUnsubscribe` and the subscription's end.
    GuildRecruitmentSubscribe(openstar_wire::GuildRecruitmentSubscribe),
    /// 0x094F, from `Guild:UseBossToken` (`FUN_1403991b0`).
    WarPartyUseBossToken(openstar_wire::WarPartyUseBossToken),
    /// 0x0546, from `ICCommLib.JoinChannel` (`FUN_140631010`; `iccomm`).
    ICCommJoin(openstar_wire::ICCommJoinChannelRequest),
    /// 0x0549, an addon channel nothing holds any more or the client does not know (`FUN_140630340`; `iccomm`).
    ICCommLeave(openstar_wire::ICCommLeaveChannel),
    /// 0x054B, from `ICComm:SendMessage` / `SendPrivateMessage` (`FUN_140631240`; `iccomm`).
    ICCommSend(openstar_wire::ICCommSendMessage),
    /// 0x0481, from `GuildLib.Create` (`FUN_14075bd20` -> `FUN_140584490`).
    GuildCreate(openstar_wire::GuildCreate),
    /// 0x00C5, from `ChallengesLib.ActivateChallenge` / `AbandonChallenge` (`FUN_140710c10` / `FUN_140710d60`).
    ChallengeAction(openstar_wire::ChallengeActionRequest),
    /// 0x085B, from `CraftingLib.InstallRuneIntoSlot` (`FUN_14059d250`).
    RuneInstall(openstar_wire::RuneInstall),
    /// 0x0151, from `AbilityBook.RespecEldanAugmentations` (`FUN_140749330` -> `FUN_1403d1610`).
    RespecAmps(openstar_wire::RespecAmps),
    /// C2S 0x0174 (`AbilityBook.SetCurrentSpec` / `NextSpec` / `PrevSpec`).
    SetSpec(openstar_wire::SetSpec),
    /// C2S 0x01A2 (`AbilityBook.CommitEldanAugmentationSpec`).
    CommitAmpSpec(openstar_wire::CommitAmpSpec),
    /// 0x017A, from `AbilityBook.ActivateSpell` (`FUN_140748190`).
    ActivateToggledSpell(openstar_wire::ActivateToggledSpell),
    /// 0x00B1, from `ActionSetLib.RequestActionSetChanges` (`FUN_1407580e0` -> `FUN_1403bb480`).
    RequestActionSetChanges(openstar_wire::RequestActionSetChanges),
    /// 0x00F0, from `PlayerPathLib.ScientistToggleScanBot` with the scanbot out (`FUN_1405712a0`).
    ScanBotDismiss(openstar_wire::ScanBotDismiss),
    /// 0x0180, from `PlayerPathLib.ScientistToggleScanBot` / `PathAction` with no scanbot out (`FUN_1405712a0` /
    /// `FUN_140571200`).
    ScanBotSummon(openstar_wire::ScanBotSummon),
    /// 0x015F, from `PlayerPathLib.PathAction` with the scanbot out (`FUN_140571200`).
    ScanBotAction(openstar_wire::ScanBotAction),
    /// 0x068C, from `PlayerPathLib.SetScannerName` (`FUN_1406f0800` -> `FUN_140398540`).
    ScanBotName(openstar_wire::ScanBotName),
    /// 0x00F3, 0x00F9 and 0x0099: an Explorer's or Settler's path action ([`crate::path_explorer`]).
    PathNodeActivate(openstar_wire::PathNodeActivate),
    PowerMapStart(openstar_wire::PowerMapStartRequest),
    CastTableSpell(openstar_wire::CastTableSpell),
    CastSpell(openstar_wire::CastSpell),
    /// 0x0096, the spell in a slot of a shortcut bar (`FUN_14039ac90`, `action_bar`).
    CastIndexedAction(openstar_wire::CastIndexedAction),
    /// 0x068A and 0x0073, a pet command in a slot of a shortcut bar (`FUN_1405c9b90`, `action_bar`).
    ActionBarUnitPetCommand(openstar_wire::ActionBarUnitPetCommand),
    ActionBarPetCommand(openstar_wire::ActionBarPetCommand),
    /// 0x066A, a Scientist's experiment solved ([`crate::path_scientist`]).
    ExperimentationSolved(openstar_wire::ExperimentationSolved),
    /// 0x0670, from `SettlerImprovement:BuildTier` (`FUN_140682320`).
    SettlerBuildTier(openstar_wire::SettlerBuildTier),
    /// 0x067D, from `SoldierImprovement:Build` (`FUN_140682a10`).
    SoldierBuild(openstar_wire::SoldierBuildRequest),
    /// 0x06FA, from `PublicEvent:RequestScoreboard` (`FUN_140689580`).
    PublicEventRequestScoreboard(openstar_wire::PublicEventRequestScoreboard),
    /// 0x0831, from `GameLib.SupportStuck` (`FUN_140700450` -> `FUN_14053bcc0`).
    SupportStuck(openstar_wire::SupportStuck),
    /// 0x05DA, from `MatchingGameLib.LeaveGame` (`FUN_14076a9f0`).
    LeaveGame(openstar_wire::LeaveGame),
    /// 0x05D3, from `MatchingGameLib.InitiateVoteToSurrender` (`FUN_14076a7a0` -> `FUN_1405c1480`).
    MatchVoteSurrenderInitiate(openstar_wire::MatchVoteSurrenderInitiate),
    /// 0x05B5, from `MatchMakingEntry:LeaveQueue` (`FUN_14073bf80` -> `FUN_1405c35d0`).
    LeaveQueue(openstar_wire::LeaveQueue),
    /// 0x05B6, from `MatchMakingEntry:LeaveQueueAsGroup` (`FUN_14073c040` -> `FUN_1405c3660`).
    LeaveQueueAsGroup(openstar_wire::LeaveQueueAsGroup),
    /// 0x05C8, from the ready window's buttons ([`Units::respond_to_pending_game`], `FUN_1405c3500`).
    MatchReadyResponse(openstar_wire::MatchReadyResponse),
    /// 0x0719, from `/raidinfo` (`FUN_14063d040`).
    RaidInfoRequest(openstar_wire::RaidInfoRequest),
    /// 0x07B4, from `/resetinstances` (`FUN_14063cfe0`).
    ResetInstancesSlashRequest(openstar_wire::ResetInstancesSlashRequest),
    /// 0x05B4, from `MatchMakingLib.LeaveAllQueues` (`FUN_14076c730`).
    LeaveAllQueues(openstar_wire::LeaveAllQueues),
    /// 0x05EF, from `MatchMakingLib.Queue` (`FUN_14076c830(L, 0)`): maps or a game type.
    QueueForMatch(openstar_wire::QueueForMatch),
    /// 0x05F3, from `MatchMakingLib.QueueAsGroup` (`FUN_14076c830(L, 1)`): maps or a game type.
    QueuePartyForMatch(openstar_wire::QueuePartyForMatch),
    /// 0x05F8, from `MatchMakingLib.Queue`: a random entry.
    QueueRandomMatch(openstar_wire::QueueRandomMatch),
    /// 0x05F9, from `MatchMakingLib.QueueAsGroup`: a random entry.
    QueueRandomPartyMatch(openstar_wire::QueueRandomPartyMatch),
    /// 0x0606, from `MatchingGameLib.TransferIntoMatch` (`FUN_14076ac30`).
    TransferIntoMatch(openstar_wire::TransferIntoMatch),
    /// 0x05D5, from `MatchingGameLib.LookForReplacements` (`FUN_14076aa30`).
    LookForMatchReplacements(openstar_wire::LookForMatchReplacements),
    /// 0x0602, from `MatchingGameLib.StopLookingForReplacements` (`FUN_14076abb0`).
    StopLookingForMatchReplacements(openstar_wire::StopLookingForMatchReplacements),
    /// 0x05D1, from `MatchingGameLib.InitiateVoteToKick` (`FUN_14076a6e0` -> `FUN_1405c13d0`).
    MatchVoteKickInitiate(openstar_wire::MatchVoteKickInitiate),
    /// 0x0617, from `MatchingGameLib.CastVoteKick` (`FUN_140769500`).
    MatchCastVoteKick(openstar_wire::MatchCastVoteKick),
    /// 0x0624, from `MatchingGameLib.CastVoteSurrender` (`FUN_1407695b0`).
    MatchCastVoteSurrender(openstar_wire::MatchCastVoteSurrender),
    /// 0x05B2, from `MatchingGameLib.ConfirmRole` / `DeclineRoleCheck` (`FUN_1405c36e0` / `FUN_1407697a0`).
    MatchingRoleCheckResponse(openstar_wire::MatchingRoleCheckResponse),
    /// 0x0360, when a communicator call mentions an `Unknown` quest (`FUN_14043c1a0` -> `FUN_1405fca00`), and for a
    /// remembered one that is not offered now (`FUN_1405fccb0`).
    QuestMentioned(openstar_wire::QuestMentioned),
    /// 0x035E, from `Quest:ToggleIgnored` (`FUN_1405fcad0`).
    QuestIgnore(openstar_wire::QuestIgnore),
    /// 0x045F, from `Quest:Share` (`FUN_140668520`).
    QuestShare(openstar_wire::QuestShare),
    /// 0x045E, from `Quest:AcceptShare` / `RejectShare` (`FUN_1406683d0` / `FUN_140668420`).
    QuestShareResponse(openstar_wire::QuestShareResponse),
    /// 0x0356, when an NPC dialog opens with a topic (`FUN_1405546b0`).
    DialogOpened(openstar_wire::DialogOpened),
    /// 0x035B, from `DialogResponse:Select` on a QuestAccept response (`FUN_140556b20`).
    QuestAccept(openstar_wire::QuestAccept),
    /// 0x07CE, from `RewardTrack:ClaimRewardPoint` (`FUN_1404d1490`).
    ClaimRewardTrackPoint(openstar_wire::ClaimRewardTrackPoint),
    /// 0x0365, the same for a Botched quest (`FUN_140556b20`).
    QuestRetry(openstar_wire::QuestRetry),
    /// 0x035D, from `DialogResponse:Select` on a QuestComplete response (`FUN_140557000`).
    QuestComplete(openstar_wire::QuestComplete),
    /// 0x06EE, from `PublicEvent.CastVote` (`FUN_140689480`).
    PublicEventCastVote(openstar_wire::PublicEventCastVote),
    /// 0x0830, from `GameLib.ReportBug` (`FUN_140700340`).
    ReportBug(openstar_wire::ReportBug),
    /// 0x0097, acting on a unit with an activation spell ([`crate::interaction`]).
    ActivateTarget(openstar_wire::ActivateTarget),
    /// 0x00B3, the same for a unit without one.
    ActivateUnitNoSpell(openstar_wire::ActivateUnitNoSpell),
    /// 0x0098, binding at a transmat terminal.
    ActivateUnit(openstar_wire::ActivateUnit),
    /// 0x00E3, game command 1 DefaultAttack.
    DefaultAttack(openstar_wire::HeldKeyReport),
    /// 0x00E4, resurrecting a player.
    ResurrectTarget(openstar_wire::TargetPlayerResurrectCast),
    /// 0x0103, for a unit whose creature has an archive article (`FUN_14049aa10`).
    ArchiveUnlock(openstar_wire::GalacticArchiveUnlockRequest),
    /// 0x014E, acting on a chair (`FUN_1403a0f80`).
    CorpseLootInteract(openstar_wire::CorpseLootInteractRequest),
    /// 0x014F, taking a drop or looting a unit (`FUN_14039cff0`).
    Loot(openstar_wire::LootRequest),
    /// 0x00FF, from `Unit:PurchaseFlightPath` and `Unit:TakeShuttle` (`crate::taxi`).
    TaxiTravel(openstar_wire::TaxiTravel),
    /// 0x00D7, from `Unit:ConvertResource` ([`crate::resource_conversion`]).
    ConvertResource(openstar_wire::ConvertResource),
    /// 0x0072, 0x0141, 0x06B2, 0x06BD, 0x0859, 0x085A, 0x085C, 0x059F, 0x06C5, 0x0754, 0x0788 and 0x07C6, from the confirm
    /// buttons ([`crate::feature_confirm`]).
    PrimalMatrixSave(openstar_wire::PrimalMatrixSave),
    RapidTransport(openstar_wire::RapidTransportRequest),
    PathChange(openstar_wire::PathChangeRequest),
    PathUnlock(openstar_wire::PathUnlockRequest),
    RuneSlotAdd(openstar_wire::RuneSlotAdd),
    RuneSlotClear(openstar_wire::RuneSlotClear),
    RuneSlotReroll(openstar_wire::RuneSlotReroll),
    EldanForge(openstar_wire::EldanForgeRequest),
    ReportPlayer(Box<openstar_wire::ReportPlayerSpamOrAbuse>),
    GenericMapNodeSelect(openstar_wire::GenericMapNodeSelect),
    RenameCommunity(openstar_wire::RenameCommunity),
    ReturnPendingGift(openstar_wire::ReturnPendingGift),
    /// 0x01B0, boarding a vehicle (`FUN_14039e260`).
    BoardVehicle(openstar_wire::VehicleBoardRequest),
    /// 0x01AF, getting off one (`FUN_14039e400`, [`crate::vehicle`]).
    Disembark(openstar_wire::DismountRequest),
    /// 0x00BE, 0x00BB, 0x0166, 0x0167 and 0x014C, the vendor window's requests ([`crate::vendor`]).
    VendorBuy(openstar_wire::VendorBuy),
    VendorBuyback(openstar_wire::VendorBuyback),
    VendorSell(openstar_wire::VendorSell),
    VendorSellJunk(openstar_wire::VendorSellJunk),
    VendorRepair(openstar_wire::VendorRepair),
    /// 0x01AD: take the loot around ([`Units::vacuum_loot`]).
    LootVacuum(openstar_wire::LootVacuumRequest),
    /// 0x0597 and 0x059C, who a character is and what a realm is called (`FUN_1403f8660`, `FUN_1403f87b0`; `name_lookup`).
    CharacterInfo(openstar_wire::CharacterInfoRequest),
    RealmName(openstar_wire::RealmNameLookupRequest),
    /// 0x03C2 and 0x03C8, from `/unfriend` and `/friendNote` with a name (`crate::slash`).
    FriendshipRemoveByName(openstar_wire::FriendshipRemoveByName),
    FriendshipSetNoteByName(openstar_wire::FriendshipSetNoteByName),
    /// 0x071B, from `/roll` (`FUN_14063f320`), and 0x0833, from `/suggest` (`FUN_14063b9f0`).
    RandomRoll(openstar_wire::RandomRollRequest),
    SubmitSuggestion(openstar_wire::SubmitSuggestion),
    /// 0x037E, from the emotes' commands (`FUN_140405e90`, `crate::chat`).
    Emote(openstar_wire::Emote),
    /// 0x0959 and 0x0693, from `/who` and `/played` (`FUN_140409b60`, `FUN_14063d010`; `who`).
    Who(openstar_wire::WhoRequest),
    PlayedTime(openstar_wire::PlayedTimeRequest),
    /// 0x068E, from `Pet_SetStance` (`FUN_14050a270`; `pet`).
    PetSetStance(openstar_wire::PetSetStance),
    /// 0x06E8, from `GameLib.InitiatePTRCharacterCopy` (`FUN_140707d80`).
    PtrCharacterCopy(openstar_wire::InitiatePTRCharacterCopyInWorld),
    /// 0x0150, from `GameLib.ResetAttributePoints` (`FUN_1406fed20`).
    ResetAttributePoints(openstar_wire::ResetAttributePoints),
    /// 0x0459, a ping on a minimap (`FUN_1406bfa00`, [`crate::map_overlay`]).
    MapPing(openstar_wire::MapPingRequest),
    /// 0x0805: how a client-side interaction goes ([`crate::csi`]).
    SpellInteraction(openstar_wire::SpellInteractionResult),
    /// 0x00C3, tapping out of a stun ([`crate::stun_breakout`]).
    StunBreakoutInput(openstar_wire::StunBreakoutInput),
    /// 0x0552, from `Unit:Inspect` ([`crate::inspect`]).
    InspectUnit(openstar_wire::InspectUnitRequest),
    /// 0x0184, a material out of the supply satchel ([`crate::item_methods`]).
    ItemFromSupplySatchel(openstar_wire::ItemFromSupplySatchel),
}

impl Units {
    /// A store whose new units start with every property zero.
    pub fn new(formulas: Formulas) -> Units {
        Units::with_defaults(formulas, UnitProperties::zeroed())
    }

    /// A store whose new units start from `defaults`.
    pub fn with_defaults(formulas: Formulas, defaults: UnitProperties) -> Units {
        Units {
            formulas,
            spells: SpellCasts::default(),
            effect_timings: EffectTimings::default(),
            spell_texts: HashMap::new(),
            tooltip_data: Default::default(),
            buffs: RefCell::new(HashMap::new()),
            next_buff_id: Cell::new(1),
            road_buff: Cell::new(None),
            casts: RefCell::new(HashMap::new()),
            pending: RefCell::new(HashMap::new()),
            clock: Cell::new(0),
            events: RefCell::new(Vec::new()),
            hits: RefCell::default(),
            defaults,
            units: RefCell::new(HashMap::new()),
            player: Cell::new(None),
            abilities: RefCell::new(Abilities::default()),
            action_bar: RefCell::new(crate::action_bar::ActionBarInput::default()),
            interface_hidden: Cell::new(false),
            cinematic_requests: RefCell::default(),
            next_cast_id: Cell::new(0),
            cooldowns: RefCell::new(Vec::new()),
            charges: Default::default(),
            player_motion: Default::default(),
            shortcuts: Default::default(),
            threat: RefCell::new(Vec::new()),
            open_tag: HashSet::new(),
            creatures: None,
            factions: None,
            clusters: RefCell::default(),
            death: RefCell::new(DeathTracker::default()),
            dialog: RefCell::new(DialogTracker::default()),
            wallet: RefCell::new(Wallet::default()),
            inventory: RefCell::new(HashMap::new()),
            new_items: RefCell::default(),
            requests: RefCell::new(Vec::new()),
            ui_events: RefCell::new(Vec::new()),
            documents_at: Cell::default(),
            throttle: RefCell::default(),
            changed_reward_properties: RefCell::default(),
            in_world: Cell::new(false),
            world_loading: Cell::new(false),
            level_change: Cell::new(None),
            vending: RefCell::default(),
            combat_log_filter: Cell::new(0),
            cc_state_names: HashMap::new(),
            cc_flags: Default::default(),
            knockdown_lockouts: Default::default(),
            forced_moves: Default::default(),
            knockdown_lockout: Cell::new(None),
            spell_screen_effects: Default::default(),
            screen_wanted: Default::default(),
            screen_changes: Default::default(),
            cast_results: HashMap::new(),
            resource_alerts: HashMap::new(),
            vital_names: BTreeMap::new(),
            class_vital_names: HashMap::new(),
            display_people: HashMap::new(),
            class_resources: HashMap::new(),
            ui_texts: HashMap::new(),
            creature_names: HashMap::new(),
            creature_factions: HashMap::new(),
            creature_affiliations: HashMap::new(),
            property_rows: HashMap::new(),
            level_up_unlocks: HashMap::new(),
            level_up_unlock_types: None,
            level_up_sets: RefCell::default(),
            level_up_changed: Cell::new(false),
            level_up_loaded: Cell::new(false),
            level_up_replay_limit: Cell::new(None),
            credd_send_limit: Cell::new(None),
            frame_rate: Cell::new(0.0),
            reward_send_limits: RefCell::new([crate::reward_rotation::SendLimit::new(0); crate::reward_rotation::CONTENT_TYPES]),
            reward_rotation_tables: Default::default(),
            reward_rotations: RefCell::default(),
            bind_points: HashMap::new(),
            bind_point: Cell::new(0),
            character_flags: Cell::new(0),
            world_zones: HashMap::new(),
            city_directions: HashMap::new(),
            zone: RefCell::default(),
            pvp_cooldown_until: Cell::new(0),
            reward_properties: RefCell::default(),
            reward_modifiers: RefCell::default(),
            privilege_restrictions: Cell::new([None; crate::privilege::PRIVILEGES]),
            target_markers: Vec::new(),
            bug_categories: Vec::new(),
            ticket_tables: Default::default(),
            tutorial_layouts: Vec::new(),
            tutorial_anchors: Default::default(),
            tutorials: Default::default(),
            tutorial_sound: Cell::new(None),
            shortcut_mount: Cell::new(0),
            shortcut_potion: Cell::new(0),
            duel: Cell::new(crate::duel::DuelState { opponent: 0, state: 0 }),
            pets: RefCell::default(),
            loot: RefCell::default(),
            loot_waits: Cell::default(),
            loot_tables: RefCell::default(),
            item_tutorials: RefCell::default(),
            can_vacuum: Cell::default(),
            game_exit: RefCell::default(),
            surveys: RefCell::default(),
            alternate_target: std::cell::Cell::new(0),
            clipboard: RefCell::new(None),
            mouse_over: std::cell::Cell::new(0),
            mouse_over_told: std::cell::Cell::new(0),
            hazards: RefCell::default(),
            thresholds: RefCell::default(),
            leaderboards: RefCell::default(),
            macros: Default::default(),
            achievements: RefCell::default(),
            titles: RefCell::default(),
            friendships: RefCell::default(),
            incidents: RefCell::default(),
            emotes: Vec::new(),
            chat: RefCell::default(),
            mail: RefCell::default(),
            trade: RefCell::new(None),
            store: Default::default(),
            store_ui: Default::default(),
            store_catalog: Default::default(),
            store_offers: Default::default(),
            store_tables: Default::default(),
            credd_redeeming: Cell::new(false),
            daily_login: Cell::default(),
            daily_login_rewards: Vec::new(),
            content_finder: Default::default(),
            rand_state: Cell::new(crate::content_finder::RAND_SEED),
            tutorial_visibility: Cell::new(u32::MAX),
            tutorials_changed: Cell::new(false),
            tutorials_loaded: Cell::new(false),
            callouts_hidden: Cell::new(0),
            hint_arrow_distance: Cell::new(true),
            hint_arrows: RefCell::default(),
            context_sounds: RefCell::default(),
            voices: Cell::default(),
            tutorial_sets: RefCell::default(),
            world: RefCell::default(),
            prime_levels: RefCell::default(),
            key_bindings: Default::default(),
            controller: Default::default(),
            map_zones: Default::default(),
            player_position: Cell::new([0.0; 3]),
            player_yaw: Cell::new(0.0),
            map_scene: RefCell::default(),
            unit_positions: RefCell::default(),
            paths: RefCell::new(None),
            path_levels: HashMap::new(),
            scanbot_profiles: HashMap::new(),
            path_rewards: Vec::new(),
            path_data: Default::default(),
            quest_directions: Default::default(),
            taxi_nodes: Default::default(),
            taxi_unlocked: RefCell::default(),
            zone_exploration: RefCell::default(),
            name_lookups: RefCell::default(),
            ptr_copy_limit: RefCell::default(),
            spell_tag_names: HashMap::new(),
            who_search: RefCell::default(),
            speech: RefCell::default(),
            map_overlays: RefCell::default(),
            generic_unlocks: RefCell::default(),
            class_names: HashMap::new(),
            race_names: HashMap::new(),
            path_episodes: RefCell::default(),
            soldier_events: RefCell::default(),
            explorer: RefCell::default(),
            experiment: RefCell::default(),
            settler: RefCell::default(),
            quest_data: Default::default(),
            quest_log: RefCell::default(),
            reputations: RefCell::default(),
            reputation_list: RefCell::default(),
            groups: RefCell::new(crate::group::Groups::default()),
            phase_masks: Cell::new((1, 1)),
            matching: RefCell::new(crate::matching::Matching::default()),
            pvp_rating_floors: Vec::new(),
            public_events: RefCell::new(std::collections::BTreeMap::new()),
            active_public_events: RefCell::default(),
            public_event_tables: Default::default(),
            lua_events: Default::default(),
            live_event_tables: Default::default(),
            public_event_votes: RefCell::default(),
            premium_tier: Cell::new(crate::account_item::NO_PREMIUM_TIER),
            account_item_tables: Default::default(),
            unit_tooltips: Default::default(),
            static_reward_tables: Default::default(),
            costume_index: Cell::new(-1),
            wardrobe: RefCell::default(),
            costume_tables: Default::default(),
            guilds: RefCell::default(),
            guild_names: RefCell::default(),
            iccomm: RefCell::default(),
            housing_basics: Cell::default(),
            housing_neighbors: RefCell::default(),
            housing_random_residences: RefCell::default(),
            housing_random_communities: RefCell::default(),
            housing_vendor_list: RefCell::default(),
            housing_tables: Default::default(),
            housing_decor_rows: HashMap::default(),
            residences: RefCell::default(),
            own_character: Cell::default(),
            reward_track_tables: Default::default(),
            reward_tracks: RefCell::default(),
            challenge_tables: Default::default(),
            crafting_tables: Default::default(),
            professions: RefCell::default(),
            datacube_tables: Default::default(),
            datacubes: RefCell::default(),
            resource_conversions: Default::default(),
            primal_matrix: Default::default(),
            primal_matrix_ranks: RefCell::default(),
            archive_tables: Default::default(),
            archive: RefCell::default(),
            challenges: RefCell::default(),
            zone_completion: RefCell::default(),
            account_inventory: RefCell::default(),
            entitlements: RefCell::default(),
            prerequisites: Default::default(),
            prerequisite_failures: HashMap::new(),
            class_innates: HashMap::new(),
            innate_index: Cell::new(crate::innate::UNSELECTED),
            gc_bar: RefCell::default(),
            mounts: Default::default(),
            vehicles: Default::default(),
            disembark: RefCell::default(),
            move_speed_setting: Cell::new(2),
            auto_targeting_off: Cell::new(false),
            xp: RefCell::default(),
            action_slot_prerequisites: Vec::new(),
            wall_clock: RefCell::new(None),
            pet_customizations: RefCell::default(),
            pet_flairs: Default::default(),
            pet_flair_unlocks: RefCell::default(),
            communicator_data: Default::default(),
            communicator: RefCell::default(),
            dialog_data: Default::default(),
            creature_quests: Default::default(),
            activation_tables: Default::default(),
            activations: RefCell::default(),
            interact_target: Cell::new(0),
            interact_nearby: Cell::new(0),
            auto_walk: Cell::new(None),
            walk_settings: Cell::default(),
            auto_look: Cell::default(),
            bar_items: RefCell::default(),
            shortcut_uses: RefCell::default(),
            hit_radii: RefCell::default(),
            ground_reticle: Cell::default(),
            ground_place: Cell::default(),
            taxi_routes: Vec::new(),
            overhead_anchor: Cell::default(),
            camera: Cell::default(),
            csi_tables: Default::default(),
            csi: RefCell::default(),
            extras: Default::default(),
        }
    }

    /// The same store with these crowd-control state names (`CCStates.tbl` `localizedTextIdName`, as text).
    pub fn with_cc_state_names(mut self, names: CcStateNames) -> Units {
        self.cc_state_names = names;
        self
    }

    /// The same store with these effects that move the player's unit.
    pub fn with_forced_moves(mut self, moves: openstar_rules::forced_move::ForcedMoves) -> Units {
        self.forced_moves = moves;
        self
    }

    /// The same store with these waits before a knockdown may be broken.
    pub fn with_knockdown_lockouts(mut self, lockouts: openstar_rules::dash::KnockdownLockouts) -> Units {
        self.knockdown_lockouts = lockouts;
        self
    }

    /// The same store with these full screen effects of the spells.
    pub fn with_spell_screen_effects(
        mut self,
        effects: openstar_rules::screen_effect::SpellScreenEffects,
    ) -> Units {
        self.spell_screen_effects = effects;
        self
    }

    /// The same store with these crowd-control flags (`CCStates.tbl` `flags`).
    pub fn with_cc_flags(mut self, flags: openstar_rules::CcFlags) -> Units {
        self.cc_flags = flags;
        self
    }

    /// The same store with these vital names (`Vital.tbl` `localizedTextIdDisplayText`, as text).
    pub fn with_vital_names(mut self, names: BTreeMap<u32, String>) -> Units {
        self.vital_names = names;
        self
    }

    /// The same store with these other texts (`en-US.bin`, by id) for its events.
    pub fn with_ui_texts(mut self, texts: HashMap<u32, String>) -> Units {
        self.ui_texts = texts;
        self
    }

    /// The vital names by `Vital.tbl` id.
    pub fn vital_names(&self) -> &BTreeMap<u32, String> {
        &self.vital_names
    }

    /// The same store with each class's resource alert texts (`Class.tbl`).
    pub fn with_resource_alerts(mut self, rows: HashMap<u32, [String; 8]>) -> Units {
        self.resource_alerts = rows;
        self
    }

    /// The same store with these `Spell4CastResult.tbl` rows.
    pub fn with_cast_results(mut self, rows: HashMap<u32, CastResultRow>) -> Units {
        self.cast_results = rows;
        self
    }

    /// The same store with these spells' cast rules (`Spell4.tbl` / `Spell4Base.tbl`).
    pub fn with_spells(mut self, spells: SpellCasts) -> Units {
        self.spells = spells;
        self
    }

    /// The same store timing buffs with these effects (`Spell4Effects.tbl`).
    pub fn with_effect_timings(mut self, timings: EffectTimings) -> Units {
        self.effect_timings = timings;
        self
    }

    /// The same store with these spell texts (the ids [`SpellCasts::text_ids`] names).
    pub fn with_spell_texts(mut self, texts: HashMap<u32, String>) -> Units {
        self.spell_texts = texts;
        self
    }

    /// The spells' cast rules.
    pub fn spells(&self) -> &SpellCasts {
        &self.spells
    }

    /// The same store with these `Creature2` rows tagging openly (`Creature2.flags & 0x40000000`).
    pub fn with_open_tag_creatures(mut self, creatures: impl IntoIterator<Item = u32>) -> Units {
        self.open_tag = creatures.into_iter().collect();
        self
    }

    /// The same store with the faction manager's tables, which give units their faction objects and dispositions.
    pub fn with_factions(mut self, factions: openstar_rules::Factions) -> Units {
        self.factions = Some(factions);
        self
    }

    /// The same store synthesizing creatures' base properties from these tables (`FUN_1404584b0`).
    pub fn with_creature_stats(mut self, creatures: CreatureStats) -> Units {
        self.creatures = Some(creatures);
        self
    }

    /// The properties a unit registered with `creature_id`, `unit_kind` and effective `level` starts from
    /// (`FUN_1404584b0`): synthesized for a known creature, else the defaults.
    pub fn base_props(&self, creature_id: u32, unit_kind: u32, level: u32) -> UnitProperties {
        match &self.creatures {
            Some(c) => c.base_properties(creature_id, unit_kind, level),
            None => self.defaults.clone(),
        }
    }

    /// Sets the frame rate `GameLib.GetFrameRate` gives.
    pub fn set_frame_rate(&self, fps: f32) {
        self.frame_rate.set(fps);
    }

    /// The client clock in ms (`DAT_140c636a8`).
    pub fn clock(&self) -> u32 {
        self.clock.get()
    }

    /// Advances the client clock; casts measure their elapsed time against it. Timers that end on the clock
    /// queue their events here (the group ready check, the pending game's ready timer), as do the throttled events
    /// that are due.
    /// The clock alone, for a message handled between frames: what it starts is timed from now, and what the clock
    /// has run out waits for the frame's [`set_clock`](Self::set_clock). Running that for each message cost about
    /// half a millisecond apiece with 300 units, 10 ms and more in a frame when the server sent a burst.
    pub fn set_time(&self, ms: u32) {
        self.clock.set(ms);
    }

    pub fn set_clock(&self, ms: u32) {
        self.clock.set(ms);
        self.land_hits();
        self.expire_ready_check();
        self.expire_world_removal();
        self.expire_pending_game();
        self.expire_costume_cooldown();
        self.expire_spell_thresholds();
        self.expire_friendship_timers();
        self.expire_recruitment();
        self.speech_tick();
        self.expire_level_change();
        self.fire_throttled();
        self.communicator_tick();
        self.csi_tick();
        self.update_interaction();
        self.update_loot_units();
        self.update_vacuum();
        self.update_walk_over();
        self.update_exit();
        self.step_breakout();
        self.show_worn_effects();
    }

    /// The messages Lua calls asked to send since the last call, in order.
    pub fn drain_requests(&self) -> Vec<ClientRequest> {
        std::mem::take(&mut *self.requests.borrow_mut())
    }

    pub(crate) fn push_request(&self, request: ClientRequest) {
        self.requests.borrow_mut().push(request);
    }

    /// The combat events since the last call.
    pub fn drain_events(&self) -> Vec<CombatEvent> {
        std::mem::take(&mut *self.events.borrow_mut())
    }

    /// Cast `casting_id`, if it is in flight.
    pub fn cast(&self, casting_id: u32) -> Option<Ref<'_, Cast>> {
        Ref::filter_map(self.casts.borrow(), |m| m.get(&casting_id)).ok()
    }

    /// Records a cast the local player asked for (the client's pending cast), so the server's 0x07FD can start it.
    pub fn begin_own_cast(&self, client_cast_id: u32, spell4_id: u32, target_unit_id: u32) {
        self.pending.borrow_mut().insert(client_cast_id, PendingCast { spell4_id, target_unit_id, use_target_cast_info: false });
    }

    /// The same for the activation of `target_unit_id`, whose creature has its say in the cast (`FUN_14039c430`).
    pub(crate) fn begin_activation(&self, client_cast_id: u32, spell4_id: u32, target_unit_id: u32) {
        let cast = PendingCast { spell4_id, target_unit_id, use_target_cast_info: true };
        self.pending.borrow_mut().insert(client_cast_id, cast);
    }

    pub fn formulas(&self) -> &Formulas {
        &self.formulas
    }

    /// The properties a newly registered unit starts from.
    pub fn default_props(&self) -> &UnitProperties {
        &self.defaults
    }

    /// The local player's unit id, once the server has named it.
    pub fn player(&self) -> Option<u32> {
        self.player.get()
    }

    pub fn set_player(&self, id: Option<u32>) {
        self.player.set(id);
        // 0x019B rebuilds the innate record (`FUN_1403c9f30`), whose index starts unselected.
        self.innate_index.set(crate::innate::UNSELECTED);
        // 0x019B builds the zone completion entries for the player's faction (`FUN_1404cedc0`).
        if let Some(faction) = id.and_then(|p| self.get(p)).map(|u| u.initial_faction) {
            self.build_zone_completion(faction);
        }
        // 0x019B gives the player's faction object the reputation callback and rebuilds the reputation list
        // (`FUN_1403cacd0`, `crate::reputation`).
        self.rebuild_reputations();
    }

    /// 0x019B AssignLocalPlayer (`FUN_1403b5ad0`): the player's unit, then `PlayerChanged`.
    pub fn assign_player(&self, id: u32) {
        self.set_player(Some(id));
        self.fire("PlayerChanged", Vec::new());
    }

    /// How many units are known.
    pub fn len(&self) -> usize {
        self.units.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.units.borrow().is_empty()
    }

    /// Forgets every unit and cast (a world change). Each unit is announced as destroyed ([`crate::unit_presence`]).
    pub fn clear(&self) {
        self.all_units_destroyed();
        self.drop_csi();
        self.cancel_reticle();
        self.units.borrow_mut().clear();
        self.casts.borrow_mut().clear();
        self.hits.borrow_mut().clear();
        self.buffs.borrow_mut().clear();
        self.road_buff.set(None);
        self.pending.borrow_mut().clear();
        self.vending.borrow_mut().stock.clear();
        self.loot.borrow_mut().clear();
        // 0x00AD wipes both ability containers (FUN_1403baba0, FUN_1403b7f50), not the current spec or its action set.
        self.abilities.borrow_mut().change_world();
        self.cooldowns.borrow_mut().clear();
        self.threat.borrow_mut().clear();
        // And the public events the player was in, with their votes (`FUN_140575c50`).
        self.public_events.borrow_mut().clear();
        self.public_event_votes.borrow_mut().clear();
        // PROVISIONAL: the focus target is kept on the world, whose units are gone.
        self.alternate_target.set(0);
        self.mouse_over.set(0);
        self.clear_residences();
        self.clear_unit_extras();
        self.world_changed();
    }

    /// Adds or replaces unit `id`.
    pub fn insert(&self, id: u32, state: UnitState) {
        self.units.borrow_mut().insert(id, state);
        self.activations_changed();
    }

    /// Changes unit `id` in place; false if there is no such unit.
    pub fn update(&self, id: u32, f: impl FnOnce(&mut UnitState)) -> bool {
        match self.units.borrow_mut().get_mut(&id) {
            Some(u) => {
                f(u);
                true
            }
            None => false,
        }
    }

    /// Removes unit `id` (`FUN_1403d9590`), which announces it as destroyed ([`crate::unit_presence`]) and lets go of
    /// it as the player's target; Lua handles on it then return nil.
    pub fn remove(&self, id: u32) {
        self.unit_destroyed(id);
        if id != 0 && self.player_target() == id {
            self.target_unit(0);
        }
        self.leave_cluster(id);
        self.units.borrow_mut().remove(&id);
        self.buffs.borrow_mut().remove(&id);
        self.vending.borrow_mut().stock.remove(&id);
        self.activations_changed();
    }

    pub fn get(&self, id: u32) -> Option<Ref<'_, UnitState>> {
        Ref::filter_map(self.units.borrow(), |m| m.get(&id)).ok()
    }

    /// `FUN_1403d9200`: the player's unit of that name, compared as `FUN_14018e2c0` does. **PROVISIONAL**: of several with one
    /// name the one with the lowest id, here and in [`Units::unit_named`], where the client takes the first of its map.
    pub(crate) fn player_named(&self, name: &str) -> Option<u32> {
        self.first_unit(|u| u.kind == 0x14, name)
    }

    /// `FUN_1403d9160`: the unit of that name, of any kind.
    pub(crate) fn unit_named(&self, name: &str) -> Option<u32> {
        self.first_unit(|_| true, name)
    }

    fn first_unit(&self, of: impl Fn(&UnitState) -> bool, name: &str) -> Option<u32> {
        let name = crate::chat_text::fold(name);
        let of = |u: &UnitState| of(u) && crate::chat_text::fold(&u.name) == name;
        self.units.borrow().iter().filter(|(_, u)| of(u)).map(|(&id, _)| id).min()
    }

    /// The unit of the player with character `who` (`FUN_1403d9500`, the world's player-unit map).
    pub(crate) fn unit_of_character(&self, who: (u16, u64)) -> Option<u32> {
        self.units.borrow().iter().find(|(_, u)| u.character == Some(who)).map(|(&id, _)| id)
    }
}

/// The attached units, if any.
pub(crate) fn units(lua: &Lua) -> Option<Rc<Units>> {
    lua.app_data_ref::<Rc<Units>>().map(|u| Rc::clone(&u))
}

/// A Lua `Unit`: a handle on unit `id`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaUnit(pub u32);

/// Runs `f` on the unit a handle names, or returns nil when it is gone (`FUN_1406499e0` returning null).
fn with_unit<R: mlua::IntoLua>(
    lua: &Lua,
    id: u32,
    f: impl FnOnce(&Lua, &Formulas, &UnitState) -> mlua::Result<R>,
) -> mlua::Result<Value> {
    let Some(units) = units(lua) else { return Ok(Value::Nil) };
    let Some(unit) = units.get(id) else { return Ok(Value::Nil) };
    mlua::IntoLua::into_lua(f(lua, units.formulas(), &unit)?, lua)
}

use crate::unit_stats::{AmountFn, BoolFn, NumberFn};

fn add_number<M: UserDataMethods<LuaUnit>>(m: &mut M, name: &'static str, f: NumberFn) {
    m.add_method(name, move |lua, this, ()| with_unit(lua, this.0, |_, fs, u| Ok(f(fs, u))));
}

fn add_bool<M: UserDataMethods<LuaUnit>>(m: &mut M, name: &'static str, f: BoolFn) {
    m.add_method(name, move |lua, this, ()| with_unit(lua, this.0, |_, fs, u| Ok(f(fs, u))));
}

fn add_amount<M: UserDataMethods<LuaUnit>>(m: &mut M, name: &'static str, f: AmountFn) {
    m.add_method(name, move |lua, this, ()| {
        with_unit(lua, this.0, |lua, fs, u| {
            let (amount, dr) = f(fs, u);
            let t = lua.create_table_with_capacity(0, 2)?;
            t.set("nAmount", amount)?;
            t.set("eDRState", dr)?;
            Ok(t)
        })
    });
}

/// A vitals getter: nil for a missing unit and for one that does not show vitals ([`UnitState::shows_vitals`]),
/// else the integer it reads, as a number.
fn add_vital<M: UserDataMethods<LuaUnit>>(m: &mut M, name: &'static str, f: fn(&UnitState) -> i32) {
    m.add_method(name, move |lua, this, ()| {
        with_unit(lua, this.0, |_, _, u| Ok(u.shows_vitals().then(|| f(u) as f64)))
    });
}

/// A getter that answers `missing` for a unit that does not exist instead of nil.
fn add_or<M: UserDataMethods<LuaUnit>, R>(m: &mut M, name: &'static str, missing: R, f: fn(&UnitState) -> R)
where
    R: mlua::IntoLua + Copy + 'static,
{
    m.add_method(name, move |lua, this, ()| {
        let Some(units) = units(lua) else { return mlua::IntoLua::into_lua(missing, lua) };
        let v = units.get(this.0).map_or(missing, |u| f(&u));
        mlua::IntoLua::into_lua(v, lua)
    });
}

/// The vitals: health, shield, absorption, focus, interrupt armor, combat and death.
fn add_vitals<M: UserDataMethods<LuaUnit>>(m: &mut M) {
    // 0x14064a4e0: CUnit vtable + 0x40 (`unit + 0x40`).
    add_vital(m, "GetHealth", |u| u.health as i32);
    // 0x14064a6d0: vtable + 0x48, and 0 for a `Simple` (kind 10) unit.
    add_vital(m, "GetMaxHealth", |u| if u.kind == 10 { 0 } else { u.max_health() as i32 });
    // 0x14064fa00 / 0x14064faa0: vtable + 0x70 (`unit + 0x48`) / + 0x78.
    add_vital(m, "GetShieldCapacity", |u| u.shield as i32);
    add_vital(m, "GetShieldCapacityMax", |u| u.max_shield() as i32);
    // 0x14064fb40 / 0x14064fbe0: vtable + 0x88 (`unit + 0x4c`) / + 0x90.
    add_vital(m, "GetAbsorptionValue", |u| u.absorption as i32);
    add_vital(m, "GetAbsorptionMax", |u| u.absorption_max() as i32);
    // 0x14064fc80: `unit + 0x50`.
    add_vital(m, "GetHealingAbsorptionValue", |u| u.healing_absorption as i32);
    // 0x140653210: the effective level, nil for a unit with flag 0x4.
    m.add_method("GetLevel", |lua, this, ()| {
        with_unit(lua, this.0, |_, _, u| {
            Ok((u.ui_flags & UI_FLAG_HIDE_LEVEL == 0).then(|| CombatUnit::effective_level(u) as f64))
        })
    });
    // FUN_140658f70: a player's (kind 20) path, nil for any other unit or a missing one.
    m.add_method("GetPlayerPathType", |lua, this, ()| {
        with_unit(lua, this.0, |_, _, u| Ok((u.kind == 20).then_some(u.path)))
    });
    // FUN_140662110: `unit + 0x1b2`, 0 for a missing unit.
    add_or(m, "GetPremiumTier", 0u32, |u| u.premium_tier.into());
    crate::unit_identity::add_identity_methods(m);
    crate::unit_property::add_property_methods(m);
    crate::disposition::add_disposition_methods(m);
    crate::cluster::add_cluster_methods(m);
    crate::vehicle::add_vehicle_methods(m);
    // 0x14064a770 / 0x14064a810: `unit + 0x218` and the `BaseFocusPool` property, nil for a unit with flag 0x2.
    let shows_focus = |u: &UnitState| u.ui_flags & UI_FLAG_HIDE_FOCUS == 0;
    m.add_method("GetFocus", move |lua, this, ()| {
        with_unit(lua, this.0, |_, _, u| Ok(shows_focus(u).then_some(u.focus as f64)))
    });
    m.add_method("GetMaxFocus", move |lua, this, ()| {
        with_unit(lua, this.0, |_, _, u| Ok(shows_focus(u).then(|| u.props.get(prop::MAX_FOCUS) as f64)))
    });
    // Class resources. The index argument is floored and cast to an int (`FUN_140056c40`); a missing one reads as
    // -1. 0x14064fdb0: `unit + 0x21c + i * 4` for 0..10, 0 otherwise.
    m.add_method("GetResource", |lua, this, i: Option<f64>| {
        with_unit(lua, this.0, |_, _, u| {
            let i = resource_index(i);
            Ok(usize::try_from(i).ok().and_then(|i| u.resources.get(i)).map_or(0, |&v| v as i32))
        })
    });
    // 0x140650300: `ResourceMax_i` (`FUN_140466360`); for the local player the class resource manager's
    // vtable + 0x38 (0x1405e75d0), which reads the same properties, in every class's manager.
    m.add_method("GetMaxResource", |lua, this, i: Option<f64>| {
        with_unit(lua, this.0, |_, _, u| {
            let max = usize::try_from(resource_index(i)).ok().and_then(|i| prop::RESOURCE_MAX.get(i));
            Ok(max.map_or(0, |&p| u.props.get(p) as i32))
        })
    });
    // 0x140650480: the class resource manager's vtable + 0x30 for the local player, which returns 0 in every
    // class's manager (0x1402e4200); 0 for any other unit.
    m.add_method("GetMinResource", |lua, this, _i: Option<f64>| with_unit(lua, this.0, |_, _, _| Ok(0)));
    // 0x140653f40 / 0x140653fc0: 0 for a missing unit, not nil.
    add_or(m, "GetInterruptArmorValue", 0.0, |u| u.interrupt_armor as f64);
    add_or(m, "GetInterruptArmorMax", 0.0, |u| u.interrupt_armor_max() as f64);
    // 0x140653ed0 (`unit + 0x2ac`) / 0x1406535f0 (`unit + 0x250`): false for a missing unit.
    add_or(m, "IsInCombat", false, |u| u.in_combat);
    add_or(m, "IsDead", false, |u| u.dead);
    // 0x140654160 / 0x1406540c0: false for a missing unit or one with no effective level (`unit + 0x3c`); else
    // whether the current world's `World.tbl` `type` (`world + 0x7258`, the row `FUN_1403e70d0` stores, `+0x14`)
    // is non-zero (rallied in an instance) or zero / unknown (mentoring in the open world).
    for (name, rallied) in [("IsRallied", true), ("IsMentoring", false)] {
        m.add_method(name, move |lua, this, ()| {
            let Some(u) = units(lua) else { return Ok(false) };
            if u.get(this.0).is_none_or(|unit| unit.scaled_level == 0) {
                return Ok(false);
            }
            let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
            let instanced = u.map_zones().world_type(world).is_some_and(|t| t != 0);
            Ok(instanced == rallied)
        });
    }
}

/// `Unit:GetBasicStats` (0x1406505d0): nil unless the unit is known and of kind 3, 7, 20 or 23 (the
/// `0x900088` mask over `unit + 0x80`), else a table of its name, level, health, class resources and the
/// player's death penalty, without the levels, the health or the resources of a unit with flag 0x4, 0x1 or 0x2 at
/// `unit + 0x28`.
pub(crate) fn basic_stats(lua: &Lua, units: &Units, id: u32) -> mlua::Result<Value> {
    let Some(u) = units.get(id) else { return Ok(Value::Nil) };
    if !matches!(u.kind, 3 | 7 | 20 | 23) {
        return Ok(Value::Nil);
    }
    let t = lua.create_table()?;
    t.set("strName", u.name.as_str())?;
    if u.ui_flags & UI_FLAG_HIDE_LEVEL == 0 {
        t.set("nLevel", u.level)?;
        t.set("nEffectiveLevel", u.scaled_level)?;
    }
    // CUnit vtable + 0x40 / + 0x48.
    if u.shows_vitals() {
        t.set("nHealth", u.health)?;
        t.set("nMaxHealth", u.max_health())?;
    }
    // `FUN_1403c9640` / `FUN_1403c9740`: the penalty's time left in ms and as a percentage of its length.
    let (left, total) = units.death_penalty();
    let percent = if left == 0 { 0 } else { ((left as i32 as f32 / total as f32) * 100.0) as i32 };
    t.set("bShouldShowDeathPenalty", percent != 0)?;
    t.set("nPercentageOfDeathPenaltyTimer", percent)?;
    // The client divides the ms value by 60 for "minutes" and keeps the remainder as "seconds"; mirrored as is.
    let shown = if percent != 0 { left } else { 0 };
    t.set("nDeathPenaltyMinutes", shown / 60)?;
    t.set("nDeathPenaltySeconds", shown % 60)?;
    if u.ui_flags & UI_FLAG_HIDE_FOCUS != 0 {
        return Ok(Value::Table(t));
    }
    // `unit + 0x21c + 4 * i` and the `ResourceMax_i` properties, truncated; every minimum is 0.
    for (i, (&v, &p)) in u.resources.iter().zip(prop::RESOURCE_MAX.iter()).enumerate() {
        t.set(format!("nResource{i}"), v as i32)?;
        t.set(format!("nResource{i}min"), 0)?;
        t.set(format!("nResource{i}max"), u.props.get(p) as i32)?;
    }
    Ok(Value::Table(t))
}

/// A resource index as the client reads it: floored, -1 when absent.
fn resource_index(i: Option<f64>) -> i32 {
    i.map_or(-1, |i| i.floor() as i32)
}

/// A `Unit` handle for `id`, or nil when the client does not know it (`FUN_140649870`).
pub(crate) fn push_unit(lua: &Lua, units: &Units, id: u32) -> mlua::Result<Value> {
    if units.get(id).is_some() {
        mlua::IntoLua::into_lua(LuaUnit(id), lua)
    } else {
        Ok(Value::Nil)
    }
}

/// Tagging, health limits, crowd control and targets.
fn add_combat_state<M: UserDataMethods<LuaUnit>>(m: &mut M) {
    // 0x14064a620: `unit + 0x248` when set (>= 1), else the maximum health; gated as the vitals.
    add_vital(m, "GetHealthCeiling", |u| {
        if (u.health_ceiling as i32) >= 1 { u.health_ceiling as i32 } else { u.max_health() as i32 }
    });
    // 0x14064a580: `unit + 0x24c`, 0 when not positive.
    add_vital(m, "GetHealthFloor", |u| (u.health_floor as i32).max(0));
    // 0x1406612c0 / 0x140661360: false for a missing unit.
    m.add_method("IsTagged", |lua, this, ()| Ok(units(lua).is_some_and(|u| u.is_tagged(this.0))));
    m.add_method("IsTaggedByMe", |lua, this, ()| Ok(units(lua).is_some_and(|u| u.is_tagged_by_me(this.0))));
    // FUN_140661900 / FUN_140661880: whether the unit rides a mount (kind 7) / a vehicle (kind 3) (`vehicle`).
    m.add_method("IsMounted", |lua, this, ()| {
        Ok(units(lua).is_some_and(|u| u.rides_kind(this.0, crate::vehicle::KIND_MOUNT)))
    });
    m.add_method("IsInVehicle", |lua, this, ()| {
        Ok(units(lua).is_some_and(|u| u.rides_kind(this.0, crate::vehicle::KIND_VEHICLE)))
    });
    // 0x140653e20: false for a missing unit or a state past 27.
    m.add_method("IsInCCState", |lua, this, state: i64| {
        Ok(units(lua).is_some_and(|u| (0..28).contains(&state) && u.in_cc_state(this.0, state as u8)))
    });
    // 0x140653cc0: seconds; nil for a missing unit, 0 for a state past 27.
    m.add_method("GetCCStateTimeRemaining", |lua, this, state: i64| {
        let Some(u) = units(lua) else { return Ok(None) };
        if u.get(this.0).is_none() {
            return Ok(None);
        }
        let ms = if (0..28).contains(&state) { u.cc_time_remaining_ms(this.0, state as u8) } else { 0 };
        Ok(Some(ms as f32 as f64 * 0.001))
    });
    // 0x140652bf0: `unit + 0x108`.
    m.add_method("GetTarget", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(Value::Nil) };
        let Some(target) = u.get(this.0).map(|s| s.target) else { return Ok(Value::Nil) };
        push_unit(lua, &u, target)
    });
    // 0x140652c50: the target's `unit + 0x108`; nil when the target is unknown.
    m.add_method("GetTargetOfTarget", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(Value::Nil) };
        let Some(target) = u.get(this.0).map(|s| s.target) else { return Ok(Value::Nil) };
        let Some(tot) = u.get(target).map(|s| s.target) else { return Ok(Value::Nil) };
        push_unit(lua, &u, tot)
    });
    // 0x140652ce0: whatever unit it is called on, the local player's alternate target (`world + 0x6400`), nil
    // when unknown.
    m.add_method("GetAlternateTarget", |lua, _, ()| {
        let Some(u) = units(lua) else { return Ok(Value::Nil) };
        push_unit(lua, &u, u.alternate_target.get())
    });
    // 0x140652d00: on a known unit, sets the alternate target to the argument's id (0 for anything that is not a
    // known unit) when there is a local player (`world + 0x6490`, **PROVISIONAL** reading) and it changes, and fires
    // `AlternateTargetUnitChanged` with that unit (format "U": nil for none). On an unknown unit it returns false;
    // otherwise it pushes nothing, so Lua returns the top of the stack, its last argument.
    m.add_function("SetAlternateTarget", |lua, args: mlua::Variadic<Value>| {
        let Some(u) = units(lua) else { return Ok(Value::Boolean(false)) };
        let unit_id = |v: Option<&Value>| match v {
            Some(Value::UserData(ud)) => ud.borrow::<LuaUnit>().ok().map(|x| x.0).filter(|id| u.get(*id).is_some()),
            _ => None,
        };
        if unit_id(args.first()).is_none() {
            return Ok(Value::Boolean(false));
        }
        u.set_alternate_target(unit_id(args.get(1)).unwrap_or(0));
        Ok(args.last().cloned().unwrap_or(Value::Nil))
    });
}

/// Runs `f` on the cast unit `id`'s cast bar shows (`FUN_140561c30(mgr, unit + 0x1600)`). `None` when the unit is
/// missing (the binding returns nothing), `Some(None)` when it shows no cast. PROVISIONAL: for the local player the
/// bindings also fall back to the cast it is still asking the server for (`FUN_14039df50`), which is not modelled.
fn bar_cast<R>(lua: &Lua, id: u32, f: impl FnOnce(&Units, Option<&Cast>) -> R) -> Option<R> {
    let units = units(lua)?;
    let casting_id = units.get(id)?.casting_id;
    let cast = units.cast(casting_id);
    Some(f(&units, cast.as_deref()))
}

/// The cast-bar getters (`0x140653530`, `0x140654570..0x140654740`).
fn add_cast_bar<M: UserDataMethods<LuaUnit>>(m: &mut M) {
    m.add_method("IsCasting", |lua, this, ()| Ok(bar_cast(lua, this.0, |_, c| c.is_some())));
    // 0x140654380 -> FUN_140469530: the cast's spell has a cast bar type (descriptor `+0x2c`,
    // `Spell4Base.castBarType`) and time left (`cast + 0x194` + `cast + 0x50` past the clock). False for a missing unit.
    m.add_method("ShouldShowCastBar", |lua, this, ()| {
        Ok(bar_cast(lua, this.0, |u, c| {
            c.is_some_and(|c| {
                u.spell(c.spell4_id).cast_bar_type != 0
                    && c.started_ms.wrapping_add(c.duration_ms).wrapping_sub(u.clock()) as i32 > 0
            })
        })
        .unwrap_or(false))
    });
    // FUN_140656440: the cast's spell's cast bar type (descriptor `+0x2c`, `Spell4Base.castBarType`); without a cast
    // 1 while `world + 0x1ad0` is set, else 0; nothing for a missing unit. PROVISIONAL: `world + 0x1ad0` is not
    // known, so 0.
    m.add_method("GetCastBarType", |lua, this, ()| {
        Ok(bar_cast(lua, this.0, |u, c| c.map_or(0, |c| u.spell(c.spell4_id).cast_bar_type)))
    });
    // FUN_140654400: the cast's name (`cast + 0x198`), "" without a cast; nothing for a missing unit.
    m.add_method("GetCastName", |lua, this, ()| {
        Ok(bar_cast(lua, this.0, |u, c| {
            c.map(|c| u.cast_name(c)).unwrap_or_default()
        }))
    });
    // `cast + 0x50`.
    m.add_method("GetCastDuration", |lua, this, ()| {
        Ok(bar_cast(lua, this.0, |_, c| c.map_or(0.0, |c| c.duration_ms as i32 as f64)))
    });
    // Clock minus `cast + 0x194`.
    m.add_method("GetCastElapsed", |lua, this, ()| {
        Ok(bar_cast(lua, this.0, |u, c| c.map_or(0.0, |c| u.clock().wrapping_sub(c.started_ms) as i32 as f64)))
    });
    // FUN_14053da10, truncated: elapsed over the duration in percent, 100 for a cast without one.
    m.add_method("GetCastTotalPercent", |lua, this, ()| {
        Ok(bar_cast(lua, this.0, |u, c| {
            c.map_or(0.0, |c| {
                let elapsed = u.clock().wrapping_sub(c.started_ms) as f32;
                let pct = if c.duration_ms == 0 { 100.0 } else { elapsed / c.duration_ms as f32 * 100.0 };
                pct as i32 as f64
            })
        }))
    });
}

impl UserData for LuaUnit {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // `__eq` (0x140662550): the same unit.
        m.add_meta_method(MetaMethod::Eq, |_, this, other: mlua::AnyUserData| {
            Ok(other.borrow::<LuaUnit>().map(|o| *o == *this).unwrap_or(false))
        });
        m.add_method("IsValid", |lua, this, ()| Ok(units(lua).is_some_and(|u| u.get(this.0).is_some())));
        add_vitals(m);
        add_cast_bar(m);
        add_combat_state(m);
        crate::buff::add_buff_methods(m);
        crate::item::add_inventory_methods(m);
        crate::tradeskill::add_satchel_methods(m);
        crate::unit_tooltip::add_methods(m);
        crate::taxi::add_taxi_methods(m);
        crate::resource_conversion::add_conversion_methods(m);
        crate::vendor::add_unit_methods(m);
        crate::world_window::add_overhead_anchor(m);
        // 0x140651c90: where the unit is (`unit + 0x11e0`), nil for one the client does not know. PROVISIONAL: a plain
        // table; the addons read `x`, `y` and `z`.
        m.add_method("GetPosition", |lua, this, ()| {
            let Some(at) = units(lua).filter(|u| u.get(this.0).is_some()).and_then(|u| u.unit_position(this.0)) else {
                return Ok(None);
            };
            let t = lua.create_table()?;
            for (k, v) in ["x", "y", "z"].into_iter().zip(at) {
                t.set(k, v)?;
            }
            Ok(Some(t))
        });
        // 0x140656be0: a table with an entry for each active slot of the unit's activation table (`unit + 0x1914`,
        // `crate::activation`), under the row's name: a table of the row's flags (`+0x04..+0x0c`, without `+0x08`) and
        // whether it has a handler (`+0x40`). A missing unit raises "invalid unit".
        m.add_method("GetActivationState", |lua, this, ()| {
            let Some(u) = units(lua).filter(|u| u.get(this.0).is_some()) else {
                return Err(mlua::Error::runtime("invalid unit"));
            };
            let t = lua.create_table()?;
            for row in u.activation_rows(this.0) {
                let entry = lua.create_table()?;
                entry.set("bIsActive", true)?;
                entry.set("bCanInteract", row.handler != crate::activation::Handler::None)?;
                for (key, offset) in [
                    ("bUseableWhenDead", 0x05),
                    ("bUseableWhenHostile", 0x06),
                    ("bShowCallout", 0x07),
                    ("bClickToMove", 0x09),
                    ("bIsHighlightable", 0x0a),
                    ("bShowOverhead", 0x0b),
                ] {
                    entry.set(key, row.flag(offset))?;
                }
                entry.set("bUsePlayerPath", u.row_uses_path(this.0, row))?;
                t.set(row.name, entry)?;
            }
            Ok(t)
        });
        crate::minimap_markers::add_marker_methods(m);
        crate::unit_methods::add_methods(m);
        // FUN_140661c40: for any unit the client knows (the unit itself is not read), the `player.moveSpeed`
        // console variable's current slot; nil otherwise.
        m.add_method("GetPlayerMovementSpeed", |lua, this, ()| {
            if !units(lua).is_some_and(|u| u.get(this.0).is_some()) {
                return Ok(None);
            }
            Ok(match crate::host::host(lua).cvars.borrow().get(crate::cvars::PLAYER_MOVE_SPEED) {
                Some(crate::host::CVar::Number(n)) => Some(*n),
                _ => None,
            })
        });
        // FUN_140658ec0: for a unit the client knows, argument 2 is an `XmlDoc` (`FUN_1404760f0`) or else a string
        // (`luaL_checkstring`, `FUN_140475ef0`) for the unit's speech bubble ([`crate::speech`]); returns nothing.
        // `FUN_1404760f0` tells of a document's bubble with an empty text.
        m.add_method("AddTextBubble", |lua, this, bubble: Value| {
            if !units(lua).is_some_and(|u| u.get(this.0).is_some()) {
                return Ok(());
            }
            let is_doc = matches!(&bubble, Value::UserData(ud) if ud.is::<crate::window::XmlDoc>());
            let text = if is_doc { String::new() } else { crate::chat::check_string(lua, bubble, 2, "AddTextBubble")? };
            if let Some(u) = units(lua) {
                // A document replaces the bubbles there are, a text waits for its turn.
                u.add_text_bubble(this.0, &text, is_doc, 0.0);
            }
            Ok(())
        });
        m.add_method("GetBasicStats", |lua, this, ()| match units(lua) {
            Some(u) => basic_stats(lua, &u, this.0),
            None => Ok(Value::Nil),
        });
        crate::death::add_death_methods(m);
        for &(name, f) in crate::unit_stats::NUMBERS {
            add_number(m, name, f);
        }
        for &(name, f) in crate::unit_stats::AMOUNTS {
            add_amount(m, name, f);
        }
        for &(name, f) in crate::unit_stats::BOOLS {
            add_bool(m, name, f);
        }
    }
}
