//! Client-side interactions (CSI): the confirmations, key presses, taps, memory games and keypads the client runs by
//! itself for a cast whose `Spell4Base.castMethod` is 5, and `CSIsLib` (preloaded, `FUN_140755330`), through which the
//! stock `CSI` addon shows them and passes on what the player does (`spec/rules/client-side-interactions.md`).
//!
//! - **Start** (`FUN_14053dd00` -> `FUN_14077bd10`; [`Units::start_csi`]): the player's own cast of such a spell
//!   starts the `ClientSideInteraction.tbl` row its base names. It becomes the world's one interaction (`world +
//!   0x7188`), cancelling the one before; a tapping one within a second of the last change is refused.
//! - **Running** ([`game`]): what each kind does with the time and the player's input.
//! - **Results** (`FUN_1405465a0`): 0x0805 SpellInteractionResult, 3 when it starts, then 1 (succeeded) or 0
//!   (failed), or 2 alone for one cancelled before it started.
//! - **End**: its own result, `CancelActiveCSI`, the target out of the spell's range (`FUN_140779be0`), the player's
//!   death, or the server ending the cast (0x07F9, 0x07FA, 0x07FE; [`Units::end_csi`]).
//! - The Interact key goes to it as `CSIKeyPressed` in place of what it does otherwise ([`crate::interaction`]), and the
//!   shortcut of an item whose spell it is for is its input too ([`crate::item_use`]).
//!
//! The events are queued and fire after the state has moved on, where the client fires them in the middle of its
//! work. What `CSIsLib` answers then is kept with the event ([`CsiView`]): the addon asks for the interaction when it
//! is told to close the window of one that is over.
//!
//! Not built: the tutorial popup each kind but `YesNo` asks for (`FUN_140437a10`, 0xa4..0xa9, `crate::tutorial`), the
//! ability key of the spell itself as input (`0x1405c9636`), the effect of an open interaction on the units' `ProgressClick`
//! row and on prerequisites (`0x14047999e`, `0x14049c8b1`), and the client's own refusal of a second tapping cast
//! within a second (`0x14039c515`, `Spell4CastResult` 0x106).
//!
//! **PROVISIONAL**: an interaction still open when the world changes closes without a message; the client's cast
//! destructor (`0x14053c9a5`) would report 0, if it runs before the connection has moved on.

use std::collections::HashMap;
use std::sync::Arc;

use mlua::{Lua, MultiValue, Table, Value};
use openstar_wire::SpellInteractionResult;

use crate::module::ApiModule;
use crate::ui_event::{fire_now, EventArg, UiEvent};
use crate::unit::{units, ClientRequest, Units};

pub mod game;

use game::{Csi, Out};

/// `Spell4Base.castMethod` of a cast the client runs an interaction for.
const CAST_METHOD: u32 = 5;
/// How long after the last change of the world's interaction a tapping one is refused, in ms (`FUN_14039ce20`).
const REOPEN_MS: u32 = 1000;

/// `ClientSideInteraction.interactionType`, as `CSIsLib.ClientSideInteractionType_*` names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsiKind {
    PressAndHold = 0,
    RapidTapping = 1,
    PrecisionTapping = 2,
    Metronome = 3,
    YesNo = 4,
    Memory = 5,
    Keypad = 6,
    RapidTappingInverse = 7,
}

impl CsiKind {
    /// The kind of `interactionType` `n`; `FUN_14077bd10` starts nothing past 7.
    pub fn new(n: u32) -> Option<CsiKind> {
        use CsiKind::*;
        [PressAndHold, RapidTapping, PrecisionTapping, Metronome, YesNo, Memory, Keypad, RapidTappingInverse]
            .get(n as usize)
            .copied()
    }

    /// Whether it is refused right after another (`FUN_14039ce20`).
    fn throttled(self) -> bool {
        use CsiKind::*;
        matches!(self, RapidTapping | PrecisionTapping | Metronome | RapidTappingInverse)
    }

    /// Whether the Interact key is its input (vtable `+0x60`).
    fn takes_key(self) -> bool {
        !matches!(self, CsiKind::YesNo | CsiKind::Memory)
    }
}

/// One `ClientSideInteraction.tbl` row.
#[derive(Debug, Clone, PartialEq)]
pub struct CsiRow {
    pub id: u32,
    pub kind: CsiKind,
    pub threshold: u32,
    /// `duration`, in ms.
    pub duration_ms: u32,
    pub increment: u32,
    pub window: u32,
    pub decay: u32,
    pub flags: u32,
    pub tap_times: [u32; 2],
    /// `visualEffectId0..3`: on the player from the start to the end.
    pub effects: [u32; 4],
    pub target_effects: [u32; 5],
    pub caster_effects: [u32; 5],
    /// `localizedTextIdContext` as text.
    pub context: String,
}

/// The tables the interactions read.
#[derive(Debug, Clone, Default)]
pub struct CsiTables {
    /// `ClientSideInteraction.tbl` by `ID`.
    pub rows: HashMap<u32, Arc<CsiRow>>,
    /// `Spell4Base.clientSideInteractionId` by `Spell4Base` id, where it is not 0.
    pub by_base: HashMap<u32, u32>,
}

/// A visual effect an interaction starts or ends, for the host to show. `slot` names it until it is stopped; the
/// client keeps one in each and starts no other while it plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsiEffect {
    Start { slot: u8, unit: u32, visual_effect: u32 },
    Stop { slot: u8 },
}

/// What `CSIsLib` answers while an event fires that the client fires before the interaction has moved on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CsiView {
    row: Arc<CsiRow>,
    remaining_ms: u32,
    /// It is over: nothing Lua does reaches it.
    over: bool,
}

/// The world's interaction and what the host has yet to show of it.
#[derive(Debug, Default)]
pub(crate) struct CsiState {
    /// `world + 0x7188`.
    active: Option<Csi>,
    /// `world + 0x7190`: the clock when that last changed.
    changed_ms: u32,
    view: Option<Box<CsiView>>,
    effects: Vec<CsiEffect>,
}

impl Units {
    /// The same store with these interactions.
    pub fn with_csi_tables(mut self, tables: CsiTables) -> Units {
        self.csi_tables = tables;
        self
    }

    /// What the interactions did with visual effects since the last call.
    pub fn drain_csi_effects(&self) -> Vec<CsiEffect> {
        std::mem::take(&mut self.csi.borrow_mut().effects)
    }

    /// `FUN_14053dd00`: the interaction of cast `casting_id`, when it is the player's own and its method is 5.
    pub(crate) fn start_csi(&self, casting_id: u32) {
        let Some((spell4_id, caster, target)) = self.cast(casting_id).map(|c| (c.spell4_id, c.caster, c.target)) else {
            return;
        };
        let spell = self.spell(spell4_id);
        if spell.cast_method != CAST_METHOD || self.player() != Some(caster) {
            return;
        }
        let id = self.csi_tables.by_base.get(&spell.base_id).copied().unwrap_or(0);
        let Some(row) = self.csi_tables.rows.get(&id) else {
            log::warn!(target: "csi", "spell {spell4_id}: no client-side interaction {id}");
            return;
        };
        // FUN_14077b7c0: a memory game without rounds or steps is not one.
        if row.kind == CsiKind::Memory && (row.threshold == 0 || row.increment == 0) {
            return;
        }
        log::debug!(target: "csi", "cast {casting_id} of spell {spell4_id}: interaction {id} ({:?})", row.kind);
        // FUN_14039ce20.
        let clock = self.clock();
        let had_one = self.csi.borrow().active.is_some();
        self.with_csi(Csi::cancel);
        let mut csi = Csi::new(Arc::clone(row), casting_id, spell.base_id, (caster, target), clock);
        if !had_one && row.kind.throttled() && clock.wrapping_sub(self.csi.borrow().changed_ms) < REOPEN_MS {
            // It never was the world's: only its result goes out, and no window is told.
            csi.cancel();
            for out in csi.take_outs() {
                if let Out::Result(r) = out {
                    self.send_csi_result(&csi, r);
                }
            }
            return;
        }
        csi.origin = self.player_position.get();
        {
            let mut state = self.csi.borrow_mut();
            state.active = Some(csi);
            state.changed_ms = clock;
        }
        self.with_csi(|c| c.open(clock));
    }

    /// The server ended cast `casting_id`: its interaction is cancelled if it still runs (`FUN_14053df40`,
    /// `FUN_14053e1b0`).
    pub(crate) fn end_csi(&self, casting_id: u32) {
        if self.csi.borrow().active.as_ref().is_some_and(|c| c.casting_id == casting_id) {
            self.with_csi(Csi::cancel);
        }
    }

    /// The world is left (see the module's note).
    pub(crate) fn drop_csi(&self) {
        let mut state = self.csi.borrow_mut();
        state.effects.clear();
        state.view = None;
        let Some(csi) = state.active.take() else { return };
        drop(state);
        self.queue(over_event(&csi));
    }

    /// Runs `f` on the world's interaction, if there is one, and does what it asks for.
    fn with_csi(&self, f: impl FnOnce(&mut Csi)) {
        let Some(mut csi) = self.csi.borrow_mut().active.take() else { return };
        f(&mut csi);
        for out in csi.take_outs() {
            match out {
                Out::Result(r) => self.send_csi_result(&csi, r),
                Out::Event(name, args) => self.fire(name, args),
                // The addon asks for the interaction while it builds the window: as it is now.
                Out::Shown { running } => {
                    let remaining_ms = if running { csi.remaining_ms(self.clock()) } else { csi.row().duration_ms };
                    let view = CsiView { row: Arc::clone(csi.row()), remaining_ms, over: false };
                    let csi = (!running).then(|| Box::new(view));
                    self.queue(UiEvent { csi, ..UiEvent::new("ProgressClickWindowDisplay", vec![EventArg::Bool(true)]) });
                }
                Out::Over => self.queue(over_event(&csi)),
                Out::Effect(e) => self.csi.borrow_mut().effects.push(e),
            }
        }
        let mut state = self.csi.borrow_mut();
        if csi.finished() {
            state.changed_ms = self.clock();
        } else {
            state.active = Some(csi);
        }
    }

    /// `FUN_1405465a0`.
    fn send_csi_result(&self, csi: &Csi, result: u8) {
        log::debug!(target: "csi", "cast {}: interaction result {result}", csi.casting_id);
        self.push_request(ClientRequest::SpellInteraction(SpellInteractionResult {
            casting_id: csi.casting_id,
            interaction_result: result,
            spell4_base_id_plus_one: csi.base_id.wrapping_add(1),
        }));
    }

    /// Once a frame: `FUN_1407799e0`, and the events that show how far it is (vtable `+0x18`).
    pub(crate) fn csi_tick(&self) {
        let Some((casting_id, caster, target)) =
            self.csi.borrow().active.as_ref().map(|c| (c.casting_id, c.caster, c.target))
        else {
            return;
        };
        // FUN_14045ec90 -> FUN_140540070: a dying unit's casts stop.
        let dead = self.get(caster).is_some_and(|u| u.dead);
        if dead || !self.csi_in_range(casting_id, target) {
            self.with_csi(Csi::cancel);
            return;
        }
        let (clock, at) = (self.clock(), self.player_position.get());
        self.with_csi(|c| c.tick(clock, at));
        self.with_csi(Csi::show_progress);
    }

    /// `FUN_140779be0`: whether `target` is in the reach of the cast's spell, the creature's own reach where the cast
    /// goes by it (`FUN_1403ad860`, `FUN_1403ad8f0`). True for a spell without a reach and for units not known.
    /// **PROVISIONAL**: a spell with a vertical reach alone (`descriptor + 0x74`) counts as one without.
    fn csi_in_range(&self, casting_id: u32, target: u32) -> bool {
        let Some((spell4_id, by_target)) = self.cast(casting_id).map(|c| (c.spell4_id, c.use_target_cast_info)) else {
            return true;
        };
        let spell = self.spell(spell4_id);
        if spell.max_range <= 0.0 || self.player() == Some(target) || self.get(target).is_none() {
            return true;
        }
        let own = self.creature_activation(target).spell_range;
        let (min, max) = if by_target && own.1 != 0.0 { own } else { (spell.min_range, spell.max_range) };
        self.edge_distance(target).is_none_or(|d| (min <= 0.0 || d >= min) && d <= max)
    }

    /// `FUN_1404d9450`: the Interact key goes to the interaction, if it has one for it. Returns whether it did.
    pub(crate) fn csi_key(&self, down: bool) -> bool {
        let takes = self.csi.borrow().active.as_ref().is_some_and(|c| c.row().kind.takes_key());
        if takes {
            self.fire("CSIKeyPressed", vec![EventArg::Bool(down)]);
        }
        takes
    }

    /// The unit the interaction is with (vtable `+0x70`), which cannot be acted on meanwhile (`FUN_14039d2c0`).
    pub(crate) fn csi_unit(&self) -> Option<u32> {
        self.csi.borrow().active.as_ref().map(|c| c.target)
    }

    /// The `CSIsLib` answers while an event fires ([`crate::ui_event::fire`]). Returns those before.
    pub(crate) fn swap_csi_view(&self, view: Option<Box<CsiView>>) -> Option<Box<CsiView>> {
        std::mem::replace(&mut self.csi.borrow_mut().view, view)
    }

    /// `GetActiveCSI`'s row.
    fn csi_row(&self) -> Option<Arc<CsiRow>> {
        let state = self.csi.borrow();
        let view = state.view.as_ref().map(|v| &v.row);
        view.or_else(|| state.active.as_ref().map(Csi::row)).cloned()
    }

    fn csi_running(&self) -> bool {
        let state = self.csi.borrow();
        state.view.is_none() && state.active.as_ref().is_some_and(Csi::running)
    }

    /// The time left in ms (`FUN_140779980`), `None` without an interaction.
    fn csi_remaining_ms(&self) -> Option<u32> {
        let state = self.csi.borrow();
        match &state.view {
            Some(v) if v.row.kind == CsiKind::Memory => Some(0),
            Some(v) => Some(v.remaining_ms),
            None => state.active.as_ref().map(|c| c.remaining_ms(self.clock())),
        }
    }

    /// The interaction in words, for the headless client.
    pub fn describe_csi(&self) -> String {
        match &self.csi.borrow().active {
            None => "no interaction".into(),
            Some(c) => {
                let (row, state) = (c.row(), if c.running() { "running" } else { "not started" });
                let left = c.remaining_ms(self.clock());
                format!("cast {}: {:?} (row {}), {state}, {left} ms left: {}", c.casting_id, row.kind, row.id, row.context)
            }
        }
    }

    /// What Lua or the headless client does to the interaction; nothing for one whose closing event is firing.
    pub fn csi_input(&self, input: CsiInput) {
        if self.csi.borrow().view.as_ref().is_some_and(|v| v.over) {
            return;
        }
        let clock = self.clock();
        self.with_csi(|c| match input {
            CsiInput::Start => c.start(clock),
            CsiInput::Cancel => c.cancel(),
            CsiInput::Process(on) => c.process(on, clock),
            CsiInput::Select(option) => c.select(option, clock),
        });
    }
}

/// `StartActiveCSI`, `CancelActiveCSI`, `CSIProcessInteraction` and `SelectCSIOption`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsiInput {
    Start,
    Cancel,
    Process(bool),
    Select(u32),
}

/// `ProgressClickWindowDisplay(false)`, fired while the interaction that is over is still the world's (`FUN_140779660`).
fn over_event(csi: &Csi) -> UiEvent {
    // Its start is forgotten: the time left is what a new one has.
    let view = CsiView { row: Arc::clone(csi.row()), remaining_ms: csi.row().duration_ms, over: true };
    UiEvent { csi: Some(Box::new(view)), ..UiEvent::new("ProgressClickWindowDisplay", vec![EventArg::Bool(false)]) }
}

/// The number the client reads of a Lua argument as an option (`FUN_140755220`): a number or a numeric string,
/// truncated as `cvttsd2si` does, 0 for anything else.
fn option_of(v: Option<&Value>) -> u32 {
    let n = match v {
        Some(Value::Integer(i)) => *i as f64,
        Some(Value::Number(n)) => *n,
        Some(Value::String(s)) => s.to_string_lossy().trim().parse().unwrap_or(0.0),
        _ => 0.0,
    };
    let n = n.trunc();
    let n = if n >= f64::from(i32::MIN) && n <= f64::from(i32::MAX) { n as i32 } else { i32::MIN };
    n as u32
}

/// `CSIsLib`.
#[derive(Default)]
pub struct CsisLib;

impl ApiModule for CsisLib {
    fn name(&self) -> &'static str {
        "CSIsLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `FUN_140755130`: false with no world or no interaction at world `+0x7188`, else its vtable `+0x48`.
        t.set("IsCSIRunning", lua.create_function(|lua, _: MultiValue| Ok(units(lua).is_some_and(|u| u.csi_running())))?)?;
        // `FUN_140755000`: nil with no interaction, else a table of its row (vtable `+0x68`).
        let active = lua.create_function(|lua, _: MultiValue| {
            let Some(row) = units(lua).and_then(|u| u.csi_row()) else { return Ok(Value::Nil) };
            let t = lua.create_table()?;
            t.set("eType", row.kind as u32)?;
            t.set("strContext", row.context.as_str())?;
            if row.kind == CsiKind::Metronome {
                t.set("nThreshold", row.threshold as i32)?;
            }
            Ok(Value::Table(t))
        })?;
        t.set("GetActiveCSI", active)?;
        // `FUN_1407550d0` / `FUN_140755100` / `FUN_1407551c0` / `FUN_140755220` (vtable `+0x50` / `+0x58` /
        // `+0x20` or `+0x28` / `+0x30`): no results. The events fire before they return.
        type Input = fn(&MultiValue) -> CsiInput;
        let inputs: [(&str, Input); 4] = [
            ("StartActiveCSI", |_| CsiInput::Start),
            ("CancelActiveCSI", |_| CsiInput::Cancel),
            ("CSIProcessInteraction", |a| {
                CsiInput::Process(!matches!(a.front(), None | Some(Value::Nil | Value::Boolean(false))))
            }),
            ("SelectCSIOption", |a| CsiInput::Select(option_of(a.front()))),
        ];
        for (name, input) in inputs {
            let f = lua.create_function(move |lua, args: MultiValue| {
                if let Some(u) = units(lua) {
                    fire_now(lua, &u, || u.csi_input(input(&args)));
                }
                Ok(())
            })?;
            t.set(name, f)?;
        }
        // `FUN_1407552c0`: the time left in seconds (vtable `+0x40`), no result without an interaction.
        let left = lua.create_function(|lua, _: MultiValue| {
            let left = units(lua).and_then(|u| u.csi_remaining_ms());
            Ok(left.map_or_else(MultiValue::new, |ms| {
                MultiValue::from_vec(vec![Value::Number(f64::from(ms as f32 * 0.001))])
            }))
        })?;
        t.set("GetTimeRemainingForActiveCSI", left)?;
        crate::catalog::set_library_constants(lua, &t, "CSIsLib")?;
        Ok(t)
    }
}
