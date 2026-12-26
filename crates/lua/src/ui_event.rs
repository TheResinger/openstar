//! The Apollo events the client fires into the UI's Lua from what the server sends about units and casts.
//!
//! [`Units`] cannot reach a Lua state, so as it applies a message it queues each event the client would fire, with
//! its arguments captured then ([`UiEvent`]); [`LuaRuntime::fire_unit_events`](crate::LuaRuntime::fire_unit_events)
//! fires the queue. The gates the client tests (whose unit, which option) are evaluated when the event is queued,
//! except the buff windows one, which the window system answers when the event fires.
//!
//! What fires, by the client function that fires it:
//!
//! - 0x0247 `CombatLog*`, `Floater*` (`FUN_1403c3190`; [`crate::combat_log`]);
//! - `DamageOrHealingDone` (`FUN_140429630`, from `FUN_1405d79f0` / `FUN_1405d8350` via `FUN_140563930` and
//!   `FUN_140563ad0`), `AttackMissed` (`FUN_1404296f0`), `SpellCastFailed` for 0x07FC (`FUN_1403a12a0`);
//! - `ApplyCCState` / `RemoveCCState` (`FUN_14045d440` / `FUN_14045d9c0`), `TargetThreatListUpdated`
//!   (`FUN_14042e1f0`), `UnitEnteredCombat` / `EnteredCombat` (`FUN_14042e120`), `CasterResurrectedPlayer`
//!   (0x015B, `0x1403ef871`);
//! - `ShowResurrectDialog` (`FUN_140425850`, 0x01B3, dying and coming back) / `UpdateResurrectDialog`
//!   (`FUN_140425910`, 0x01AB while the player is dead; both [`crate::death`]);
//! - `BuffAdded` / `BuffUpdated` / `BuffRemoved` (`FUN_1405bbc70` / `FUN_1405bc0d0` / `FUN_1405bbef0`);
//! - what `spec/rules/ui-events.md` lists for items, stats, levels, abilities, quests and world entry, each in the
//!   module that keeps the state, and the UI manager's throttled events (`crate::ui_throttle`);
//! - `UnitCreated` / `UnitDestroyed` ([`crate::unit_presence`]).

use std::collections::HashMap;

use mlua::{IntoLua, Lua, MultiValue, Value};

use crate::buff::{Buff, LuaSpell};
use crate::cast::CombatEvent;
use crate::death::DeathState;
use crate::item::LuaItem;
use crate::unit::{LuaUnit, Units};
use crate::unit_presence::Departed;

/// One argument of a [`UiEvent`], or one value of a table argument.
#[derive(Debug, Clone, PartialEq)]
pub enum EventArg {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    /// A `Unit` handle. Queued only for a unit the client knows, as the client pushes nothing for one it does not.
    Unit(u32),
    /// A `Game.Spell` (`Spell4` id), queued only for a spell the tables have.
    Spell(u32),
    /// A `Game.ItemData` (`Item2` id).
    Item(u32),
    /// A `Game.ItemData` (`Item2` id) with a stack count.
    ItemStack(u32, u32),
    /// A `Game.ItemData` over one of the local player's items (its guid).
    ItemInstance(u64),
    /// The durability in points of an `Item2` row's item with this fraction of it left (`crate::item::durability`).
    ItemDurability(u32, f32),
    /// A `Game.Guild` (guild id).
    Guild(u64),
    /// A `Game.RewardTrack` (`RewardTrack.tbl` id).
    RewardTrack(u32),
    /// A `Game.GalacticArchiveArticle` (`ArchiveArticle.tbl` id).
    ArchiveArticle(u32),
    /// A `Game.GalacticArchiveEntry` (`ArchiveEntry.tbl` id).
    ArchiveEntry(u32),
    /// A `Game.PublicEvent` (`PublicEvent.tbl` id).
    PublicEvent(u32),
    /// A `Game.Challenges` (`Challenge.tbl` id).
    Challenge(u32),
    /// A `Game.Quest` (`Quest2.tbl` id), queued only for a quest the client has a record for.
    Quest(u32),
    /// A `Game.ChatChannel` handle: (type, unique id).
    ChatChannel(u32, u64),
    /// A `Game.PetCustomization`: (pet type, pet id).
    PetCustomization(u32, u32),
    /// A `Game.PetFlair` (`PetFlair.tbl` id).
    PetFlair(u32),
    /// A `Game.PathMission` (`PathMission.tbl` id).
    PathMission(u32),
    /// A `Game.PathEpisode` (`PathEpisode.tbl` id).
    PathEpisode(u32),
    /// A `Game.SoldierEvent` (`PathSoldierEvent.tbl` id).
    SoldierEvent(u32),
    /// A `Game.SettlerImprovement` (`PathSettlerImprovementGroup.tbl` id).
    SettlerImprovement(u32),
    /// The `tDeathState` table (`FUN_14050e830`), over the state as it was when queued.
    DeathState(DeathState),
    /// A table with string keys; `Nil` values are left out.
    Table(Vec<(&'static str, EventArg)>),
    /// A list (`{ [1] = ..., [2] = ... }`).
    List(Vec<EventArg>),
    /// A `Game.CommodityOrder` over its own copy of the record.
    CommodityOrder(Box<openstar_wire::CommodityOrderRecord>),
    /// A `Game.Money`.
    Money(crate::money::Money),
    /// `"<objective> (<progress>)"`: the short text of the quest's objective in slot `index` with how far it is
    /// (`FUN_1405512f0`); nil for an objective without a text, and then the event is not fired ([`fire`]).
    ObjectiveProgress { quest: u32, index: u32, progress: String },
}

impl EventArg {
    /// The value of table key `key`, if set.
    pub fn get(&self, key: &str) -> Option<&EventArg> {
        match self {
            EventArg::Table(fields) => fields.iter().find(|(k, _)| *k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub(crate) fn into_value(self, lua: &Lua) -> mlua::Result<Value> {
        Ok(match self {
            EventArg::Nil => Value::Nil,
            EventArg::Bool(b) => Value::Boolean(b),
            EventArg::Int(i) => i.into_lua(lua)?,
            EventArg::Float(f) => Value::Number(f),
            EventArg::Str(s) => s.into_lua(lua)?,
            EventArg::Unit(id) => Value::UserData(lua.create_userdata(LuaUnit(id))?),
            EventArg::Spell(id) => Value::UserData(lua.create_userdata(LuaSpell(id))?),
            EventArg::ItemStack(id, count) => Value::UserData(lua.create_userdata(LuaItem::Stack(id, count))?),
            EventArg::Item(id) => Value::UserData(lua.create_userdata(LuaItem::Data(id))?),
            EventArg::ItemInstance(guid) => Value::UserData(lua.create_userdata(LuaItem::Instance(guid))?),
            EventArg::ItemDurability(id, fraction) => {
                let d = crate::item::data(lua);
                let points = d.items.get(&id).map_or(0, |i| {
                    crate::item::durability(i.max_durability(d.durability_bonus), fraction)
                });
                points.into_lua(lua)?
            }
            EventArg::Guild(id) => Value::UserData(lua.create_userdata(crate::guild::LuaGuild(id))?),
            EventArg::RewardTrack(id) => Value::UserData(lua.create_userdata(crate::reward_track::LuaRewardTrack(id))?),
            EventArg::ArchiveArticle(id) => {
                Value::UserData(lua.create_userdata(crate::galactic_archive::LuaArchiveArticle(id))?)
            }
            EventArg::PublicEvent(id) => Value::UserData(lua.create_userdata(crate::public_event::LuaPublicEvent(id))?),
            EventArg::Challenge(id) => Value::UserData(lua.create_userdata(crate::challenge::LuaChallenge(id))?),
            EventArg::Quest(id) => Value::UserData(lua.create_userdata(crate::quest::LuaQuest(id))?),
            EventArg::ArchiveEntry(id) => Value::UserData(lua.create_userdata(crate::galactic_archive::LuaArchiveEntry(id))?),
            EventArg::ChatChannel(kind, unique_id) => {
                Value::UserData(lua.create_userdata(crate::chat::LuaChatChannel { kind, unique_id })?)
            }
            EventArg::PetCustomization(pet_type, pet_id) => {
                Value::UserData(lua.create_userdata(crate::collectibles::LuaPetCustomization { pet_type, pet_id })?)
            }
            EventArg::PetFlair(id) => Value::UserData(lua.create_userdata(crate::collectibles::LuaPetFlair(id))?),
            EventArg::PathMission(id) => Value::UserData(lua.create_userdata(crate::path_episode::LuaPathMission(id))?),
            EventArg::PathEpisode(id) => Value::UserData(lua.create_userdata(crate::path_episode::LuaPathEpisode(id))?),
            EventArg::SoldierEvent(id) => {
                Value::UserData(lua.create_userdata(crate::soldier_event::LuaSoldierEvent(id))?)
            }
            EventArg::SettlerImprovement(id) => {
                Value::UserData(lua.create_userdata(crate::settler_hub::LuaSettlerImprovement(id))?)
            }
            EventArg::DeathState(d) => Value::Table(crate::gamelib::death_state_table(lua, &d)?),
            EventArg::CommodityOrder(o) => crate::commodity_order::order_value(lua, *o)?,
            EventArg::Table(fields) => {
                let t = lua.create_table()?;
                for (k, v) in fields {
                    if v != EventArg::Nil {
                        t.set(k, v.into_value(lua)?)?;
                    }
                }
                Value::Table(t)
            }
            EventArg::Money(m) => Value::UserData(lua.create_userdata(m)?),
            EventArg::ObjectiveProgress { quest, index, progress } => {
                match crate::quest::objective_text(lua, quest, index, true) {
                    text if text.is_empty() => Value::Nil,
                    text => format!("{text} ({progress})").into_lua(lua)?,
                }
            }
            EventArg::List(items) => {
                let t = lua.create_table()?;
                for (i, v) in items.into_iter().enumerate() {
                    t.set(i + 1, v.into_value(lua)?)?;
                }
                Value::Table(t)
            }
        })
    }
}

/// Runs `f`, then fires at once the events it queued (and those their handlers queue), as the client fires them
/// from inside a native before it returns. Buff window events stay queued for the host, which gates them.
pub(crate) fn fire_now<R>(lua: &Lua, units: &Units, f: impl FnOnce() -> R) -> R {
    let mark = units.ui_events.borrow().len();
    let out = f();
    // Handlers that keep queuing are cut off; what is left fires with the host's next round.
    for _ in 0..16 {
        let tail = {
            let mut q = units.ui_events.borrow_mut();
            if q.len() <= mark {
                break;
            }
            let tail = q.split_off(mark);
            let (now, later): (Vec<UiEvent>, Vec<UiEvent>) =
                tail.into_iter().partition(|e| e.buff_window_unit.is_none());
            q.extend(later);
            now
        };
        if tail.is_empty() {
            break;
        }
        for e in tail {
            fire(lua, units, e);
        }
    }
    out
}

/// Fires one event; returns whether its arguments could be built. The unit an event says is gone is there again while
/// its handlers run, as the client fires before it lets the unit go.
pub(crate) fn fire(lua: &Lua, units: &Units, mut event: UiEvent) -> bool {
    let name = event.name;
    let held = event.departed.take().map(|d| units.swap_departed(*d));
    let csi = event.csi.take().map(|v| units.swap_csi_view(Some(v)));
    let progress = event.args.iter().position(|a| matches!(a, EventArg::ObjectiveProgress { .. }));
    let args = event.lua_args(lua);
    match &args {
        Ok(args) if progress.is_some_and(|i| args.get(i).is_none_or(Value::is_nil)) => {}
        Ok(args) => {
            crate::host::host(lua).fire(lua, name, args);
        }
        Err(err) => log::warn!("{name}: could not build the event's arguments: {err}"),
    }
    if let Some(before) = held {
        units.swap_departed(before);
    }
    if let Some(before) = csi {
        units.swap_csi_view(before);
    }
    args.is_ok()
}

/// One Apollo event to fire, with its arguments.
#[derive(Debug, Clone, PartialEq)]
pub struct UiEvent {
    pub name: &'static str,
    pub args: Vec<EventArg>,
    /// For a buff event of a unit outside the player's group: it fires only while a `BuffContainerWindow` shows
    /// this unit (`FUN_1405bbc70`'s map at `+0x30`, filled by `SetUnit`, `FUN_1405bac80`).
    pub buff_window_unit: Option<u32>,
    /// For `UnitDestroyed`: the unit as it was, which its handlers still read ([`fire`]).
    pub(crate) departed: Option<Box<Departed>>,
    /// For `ProgressClickWindowDisplay`: what `CSIsLib` answers its handlers ([`crate::csi`]).
    pub(crate) csi: Option<Box<crate::csi::CsiView>>,
}

impl UiEvent {
    pub fn new(name: &'static str, args: Vec<EventArg>) -> UiEvent {
        UiEvent { name, args, buff_window_unit: None, departed: None, csi: None }
    }

    /// The arguments as Lua values.
    pub(crate) fn lua_args(self, lua: &Lua) -> mlua::Result<MultiValue> {
        self.args.into_iter().map(|a| a.into_value(lua)).collect::<mlua::Result<Vec<_>>>().map(MultiValue::from_vec)
    }
}

/// One `Spell4CastResult` row as `SpellCastFailed` reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CastResultRow {
    /// `combatMessageTypeEnum` (the row's `+0x10`): `eMessageType`.
    pub message_type: u32,
    /// `localizedTextIdDisplayText` as text: `strMessage`. **PROVISIONAL**: unformatted, without the `target`
    /// substitution `FUN_1405648a0` makes.
    pub text: String,
}

/// The effect types whose handler shows damage (`FUN_1405d79f0`: 8, 12, 33, 138) and healing (`FUN_1405d8350`: 10,
/// 118) numbers (`spec/protocol/0x0247-CombatLog.md`).
const DAMAGE_EFFECTS: [u32; 4] = [8, 12, 33, 138];
const HEAL_EFFECTS: [u32; 2] = [10, 118];
/// `DamageDescription.combat_result` 1: `bCritical`.
const CRITICAL: u8 = 1;

/// When the ready callbacks of the addons' documents run against the events of the messages that came with the UI.
///
/// The client's callbacks are a timer of 0 ms, which runs with the UI's next tick. The UI is built inside 0x00AD, and what
/// the server sent with it, up to the quest log and the professions, is handled in the same frame (real-client capture
/// of 2026-12-25: one clock value from 0x00AD to 0x084C, the answers to the client's 0x00F2 in later frames). So
/// a handler registered in `OnDocumentReady` misses the login's `CharacterCreated` and `QuestInit`, and the stock addons
/// look for the player and `QuestLib.IsInitialized` there themselves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum DocumentsAt {
    /// Before any event: nothing of a login is waiting.
    #[default]
    First,
    /// After all there are: 0x035F came, and nothing yet of the frames after it.
    Last,
    /// Before the event with this index, the first of a later frame.
    Event(usize),
}

impl Units {
    /// A message that the client gets in a frame after the login's own ([`DocumentsAt`]): another unit's 0x0262 or 0x0061.
    pub(crate) fn login_data_ends(&self) {
        if self.documents_at.get() == DocumentsAt::Last {
            self.documents_at.set(DocumentsAt::Event(self.ui_events.borrow().len()));
        }
    }

    /// How many of `events` queued events are fired before the documents' ready callbacks run.
    pub(crate) fn events_before_documents(&self, events: usize) -> usize {
        match self.documents_at.take() {
            DocumentsAt::First => 0,
            DocumentsAt::Last => events,
            DocumentsAt::Event(at) => at.min(events),
        }
    }

    /// The events queued since the last call, oldest first.
    pub fn drain_ui_events(&self) -> Vec<UiEvent> {
        std::mem::take(&mut *self.ui_events.borrow_mut())
    }

    /// The `cmbtlog.disable*` words (`world + 0x7ba8`): a set bit drops that combat-log kind (see
    /// `spec/protocol/0x0247-CombatLog.md`). All clear by default.
    pub fn set_combat_log_filter(&self, bits: u32) {
        self.combat_log_filter.set(bits);
    }

    /// Queues `event` for the environments the client fires it in: the in-game one, the store's
    /// ([`Units::queue_store_event`]) or both.
    pub(crate) fn queue(&self, event: UiEvent) {
        if self.queue_store_event(&event) {
            self.ui_events.borrow_mut().push(event);
        }
    }

    pub(crate) fn fire(&self, name: &'static str, args: Vec<EventArg>) {
        self.queue(UiEvent::new(name, args));
    }

    /// A `Unit` argument, or nil for a unit the client does not know.
    pub(crate) fn unit_arg(&self, id: u32) -> EventArg {
        if self.get(id).is_some() {
            EventArg::Unit(id)
        } else {
            EventArg::Nil
        }
    }

    /// A `Game.Spell` argument, or nil (`FUN_1403d3470` finds no spell for id 0 or an unknown id).
    pub(crate) fn spell_arg(&self, spell4_id: u32) -> EventArg {
        if spell4_id != 0 && self.spells.get(spell4_id).is_some() {
            EventArg::Spell(spell4_id)
        } else {
            EventArg::Nil
        }
    }

    /// The name of a spell (`Spell4Base.localizedTextIdName`), "" when unknown.
    pub(crate) fn spell_name(&self, spell4_id: u32) -> String {
        self.spells.get(spell4_id).map_or("", |s| self.spell_text(s.name_text_id)).to_owned()
    }

    /// Queues what the client fires for the combat events a message pushed (`events`, oldest first).
    pub(crate) fn queue_for(&self, events: &[CombatEvent]) {
        for e in events {
            match e {
                CombatEvent::CastRefused { spell4_id, reason, .. } => self.cast_failed(*spell4_id, *reason),
                CombatEvent::Damage { spell4_id, effect_id, caster, target, reflected, damage, .. } => {
                    // 0x07F6 goes through FUN_14053f3f0, which gives the clone effect type 8 and makes no
                    // combat-log entry (0x0247 kind 5 logs a reflect).
                    let effect = self.effect_timings.get(*effect_id);
                    let kind = if *reflected { 8 } else { effect.effect_type };
                    self.damage_or_healing(*spell4_id, kind, *caster, *target, damage);
                    if !*reflected {
                        self.log_effect(*spell4_id, kind, *caster, *target, damage, effect.tick_ms > 0);
                    }
                }
                CombatEvent::Missed { spell4_id, caster, target, .. } => {
                    // FUN_1404296f0: needs the local player and the cast; the miss type is always 0. PROVISIONAL:
                    // the first unit is taken to be the caster, as FloatText's `OnMiss(unitCaster, unitTarget)`.
                    if self.player().is_some() {
                        let name = self.spell_name(*spell4_id);
                        let args =
                            vec![self.unit_arg(*caster), self.unit_arg(*target), EventArg::Int(0), EventArg::Str(name)];
                        self.fire("AttackMissed", args);
                    }
                }
                // "iU" (0x14045d5ab / 0x14045dcbb).
                CombatEvent::CcApplied { unit, state } => {
                    self.fire("ApplyCCState", vec![EventArg::Int((*state).into()), self.unit_arg(*unit)]);
                }
                CombatEvent::CcRemoved { unit, state } => {
                    self.fire("RemoveCCState", vec![EventArg::Int((*state).into()), self.unit_arg(*unit)]);
                }
                CombatEvent::ThreatList { .. } => self.fire("TargetThreatListUpdated", Vec::new()),
                // The combat-log records 0x16 / 0x17 the client makes itself (FUN_14045ec90).
                CombatEvent::Died { unit } => self.log_unit_record(22, *unit),
                CombatEvent::Resurrected { unit, .. } => self.log_unit_record(23, *unit),
                // "S": the caster's name (`unit + 0x10`), "" for a unit the client does not know. PROVISIONAL: unit
                // names are not kept yet, so it is always "".
                CombatEvent::ResurrectOffered { .. } => {
                    self.fire("CasterResurrectedPlayer", vec![EventArg::Str(String::new())]);
                }
                // Buff events are queued where the entry changes, while it is still there (crate::buff).
                CombatEvent::BuffAdded { .. } | CombatEvent::BuffUpdated { .. } | CombatEvent::BuffRemoved { .. } => {}
                CombatEvent::CastStarted { .. } | CombatEvent::CastStopped { .. } => {}
            }
        }
    }

    /// `FUN_1403a12a0` for 0x07FC: nothing for reasons 0, 2, 3 and 317, without a local player or for a spell the
    /// tables lack; else `SpellCastFailed("iiUUSS")` = message type, reason, the player twice, the row's text and
    /// the spell's name, when the text is not empty. **PROVISIONAL**: the `SpellCastWithServiceToken` branch
    /// (reasons 15 / 16 on a service-token spell) and the extra test of reasons 0x43 / 0x45 on the player's state
    /// (`FUN_14047bfd0`) are not modelled.
    fn cast_failed(&self, spell4_id: u32, reason: u16) {
        if matches!(reason, 0 | 2 | 3 | 0x13d) {
            return;
        }
        let (Some(player), Some(_)) = (self.player(), self.spells.get(spell4_id)) else { return };
        let Some(row) = self.cast_results.get(&u32::from(reason)) else { return };
        // A cost the caster cannot pay in one of their class's resources (reasons 50..56 and 177, the eighth) is
        // told in the class's own words where it has them (`Class.localizedTextIdResourceAlert00..07`,
        // `FUN_1405648a0`): every class's eighth is "Dash is not ready". A prerequisite (151 and 281..283) is told in its
        // own words (descriptor `+0x168..+0x174`): "You must be in combat" for an Esper's Spectral Form.
        let alert = match reason {
            50..=56 => Some(usize::from(reason) - 50),
            177 => Some(7),
            _ => None,
        };
        let class = self.get(player).map_or(0, |u| u.class_id);
        let alert = alert.and_then(|i| self.resource_alerts.get(&class)?.get(i).filter(|t| !t.is_empty()).cloned());
        let rules = self.spells.cast_rules.get(spell4_id);
        let prerequisite = match reason {
            151 => self.spells.get(spell4_id).map_or(0, |s| s.caster_prerequisite),
            281 => rules.target_prerequisite,
            282 => rules.persistence[0],
            283 => rules.persistence[1],
            _ => 0,
        };
        let failure = self.prerequisite_failure_text(prerequisite);
        let own = Some(failure).filter(|t| !t.is_empty()).map(str::to_owned);
        let text = alert.or(own).unwrap_or_else(|| row.text.clone());
        if text.is_empty() {
            return;
        }
        let args = vec![
            EventArg::Int(row.message_type.into()),
            EventArg::Int(reason.into()),
            self.unit_arg(player),
            self.unit_arg(player),
            EventArg::Str(text),
            EventArg::Str(self.spell_name(spell4_id)),
        ];
        self.fire("SpellCastFailed", args);
    }

    /// `FUN_1405d79f0` / `FUN_1405d8350` -> `FUN_140563930` -> `FUN_140563ad0` -> `FUN_140429630`:
    /// `DamageOrHealingDone("UUiiiibS")` = caster, target, damage type (4 for effect 10, 5 for 118), amount
    /// (`adjusted_damage`, 0 for effect 138), shield, absorption, critical, spell name. Only for a damage or heal
    /// effect between units that involve the local player, and never for result 0 (`Avoid`).
    ///
    /// **PROVISIONAL**: the client also counts the unit it controls and the player's pets as involved; it delays the
    /// event by the effect's delay; it scales the amounts for a target with flag 8 at `unit + 0x24`; and effect 118
    /// on a unit with Shield Overload fires `SpellCastFailed` instead. None of those states is kept here. The heal
    /// handler's own involvement test is taken to be the damage handler's.
    fn damage_or_healing(
        &self,
        spell4_id: u32,
        effect_type: u32,
        caster: u32,
        target: u32,
        d: &openstar_wire::DamageDescription,
    ) {
        let heal = HEAL_EFFECTS.contains(&effect_type);
        if !heal && !DAMAGE_EFFECTS.contains(&effect_type) {
            return;
        }
        let Some(player) = self.player() else { return };
        if caster != player && target != player {
            return;
        }
        if d.combat_result == 0 {
            return;
        }
        let damage_type = match effect_type {
            10 => 4,
            118 => 5,
            _ => i64::from(d.damage_type),
        };
        let amount = if effect_type == 138 { 0 } else { d.adjusted_damage };
        let args = vec![
            self.unit_arg(caster),
            self.unit_arg(target),
            EventArg::Int(damage_type),
            EventArg::Int(amount.into()),
            EventArg::Int(d.shield_absorbed_amount.into()),
            EventArg::Int(d.absorbed_amount.into()),
            EventArg::Bool(d.combat_result == CRITICAL),
            EventArg::Str(self.spell_name(spell4_id)),
        ];
        self.fire("DamageOrHealingDone", args);
    }

    /// `BuffAdded` / `BuffUpdated` / `BuffRemoved` ("UT": the unit and the buff's table, `FUN_1405bc680`). They fire
    /// for a unit in the local player's group (`unit + 0x18a0`, not 0), else only while a `BuffContainerWindow`
    /// shows the unit.
    pub(crate) fn queue_buff_event(&self, name: &'static str, unit: u32, b: &Buff) {
        let grouped = match (self.player().and_then(|p| self.get(p).map(|u| u.group_id)), self.get(unit)) {
            (Some(g), Some(u)) => g != 0 && u.group_id == g,
            (_, None) => return,
            _ => false,
        };
        let args = vec![EventArg::Unit(unit), EventArg::Table(self.buff_fields(b))];
        self.queue(UiEvent { buff_window_unit: (!grouped).then_some(unit), ..UiEvent::new(name, args) });
    }
}

/// `CCStates.tbl` names by state id, for `strState`.
pub type CcStateNames = HashMap<u32, String>;
