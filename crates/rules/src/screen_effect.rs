//! The full screen effects (`spec/rules/full-screen-effects.md`): the overlays of `FullScreenEffect.tbl` over the world
//! and what they take from its colour. The world holds a list of them (`world + 0x73c0`): the two of low health, which it
//! starts with (`FUN_1403e5de0`), and those that crowd control, spells and cinematics start and stop.
//!
//! This module is the list ([`ScreenEffects`]): what is in it and in which order (`FUN_1403eb430`, `FUN_1403eb690`),
//! and each frame how strong each one is (`FUN_1403eb750`). What draws it is the client's.
//!
//! The two of low health are for the living: a dead player's world has a sky of its own instead
//! ([`crate::client_event`]).

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error, Formulas};

/// The `GameFormula` rows of the two low health effects: `dataint0` the `FullScreenEffect` row, `datafloat0` the part
/// of the health it starts at. [`Drive::LowHealth`] reads the first's, [`Drive::VeryLowHealth`] the second's.
pub const LOW_HEALTH_FORMULA: u32 = 605;
pub const VERY_LOW_HEALTH_FORMULA: u32 = 1062;
/// The row whose `dataint0` a blinded player sees when the effect that blinds them names none.
const BLIND_FORMULA: u32 = 615;
/// `CCStates.tbl` 15.
pub const CC_BLIND: u8 = 15;
/// `Spell4Effects.effectType` of the effects that start one (`FullScreenEffect`), and of those that put a unit in a
/// crowd-control state (`CCStateSet`).
const EFFECT_FULL_SCREEN: u32 = 95;
const EFFECT_CC_STATE_SET: u32 = 4;
/// Below this an effect is not drawn (`0x140b79d20`).
const LEAST_ALPHA: f32 = 1.0 / 255.0;

/// What moves an effect from its `Start` values to its `End` ones (`fullScreenEffectTypeEnum`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drive {
    /// 0: the player's health, from [`LOW_HEALTH_FORMULA`]'s part down to none.
    LowHealth,
    /// 1: the time since it began, over the duration it was started with.
    Time,
    /// 2: as 0, from [`VERY_LOW_HEALTH_FORMULA`]'s part.
    VeryLowHealth,
    /// Any other: it stays at its start.
    Still,
}

/// A value at the start and the end of an effect's range.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Span {
    pub start: f32,
    pub end: f32,
}

impl Span {
    fn at(self, progress: f32) -> f32 {
        (self.end - self.start) * progress + self.start
    }
}

/// A `FullScreenEffect.tbl` row.
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenEffectRow {
    pub id: u32,
    /// `texturePath` and `modelPath`; the model goes first where both are set.
    pub texture: String,
    pub model: String,
    /// The lower, the further back.
    pub priority: u32,
    pub drive: Drive,
    /// The pulse's lowest and highest opacity, and how often it goes round in a second.
    pub alpha_min: Span,
    pub alpha: Span,
    pub hz: Span,
    /// What is left of the world's colour.
    pub saturation: Span,
}

impl ScreenEffectRow {
    /// Every row of `FullScreenEffect.tbl`.
    pub fn from_tbl(tbl: &Tbl) -> Result<Vec<ScreenEffectRow>, Error> {
        let (id, texture, model) = (column(tbl, "ID")?, column(tbl, "texturePath")?, column(tbl, "modelPath")?);
        let (priority, kind) = (column(tbl, "priority")?, column(tbl, "fullScreenEffectTypeEnum")?);
        let alpha_min = (column(tbl, "alphaMinStart")?, column(tbl, "alphaMinEnd")?);
        let alpha = (column(tbl, "alphaStart")?, column(tbl, "alphaEnd")?);
        let hz = (column(tbl, "hzStart")?, column(tbl, "hzEnd")?);
        let saturation = (column(tbl, "saturationStart")?, column(tbl, "saturationEnd")?);
        Ok((0..tbl.row_count)
            .map(|r| {
                let span = |(start, end)| Span { start: tbl.f32(r, start), end: tbl.f32(r, end) };
                ScreenEffectRow {
                    id: tbl.u32(r, id),
                    texture: tbl.str(r, texture),
                    model: tbl.str(r, model),
                    priority: tbl.u32(r, priority),
                    drive: match tbl.u32(r, kind) {
                        0 => Drive::LowHealth,
                        1 => Drive::Time,
                        2 => Drive::VeryLowHealth,
                        _ => Drive::Still,
                    },
                    alpha_min: span(alpha_min),
                    alpha: span(alpha),
                    hz: span(hz),
                    saturation: span(saturation),
                }
            })
            .collect())
    }
}

/// The full screen effects of the spells: which `FullScreenEffect` row a `Spell4Effects` row starts on its target, if
/// that is the player.
#[derive(Debug, Clone, Default)]
pub struct SpellScreenEffects {
    /// By effect of type 95 its `dataBits00` (`FUN_1405da280`).
    effects: HashMap<u32, u32>,
    /// By effect that blinds the `dataInt00` of its `CCStateAdditionalData` row (`dataBits07`), where it has one
    /// (`FUN_14045de60`).
    blinds: HashMap<u32, u32>,
}

impl SpellScreenEffects {
    /// From `Spell4Effects.tbl` and `CCStateAdditionalData.tbl`.
    pub fn from_tbls(effects: &Tbl, additional: &Tbl) -> Result<SpellScreenEffects, Error> {
        let (a, e) = (additional, effects);
        let (id, data) = (column(a, "ID")?, column(a, "dataInt00")?);
        let rows: HashMap<u32, u32> = (0..a.row_count).map(|r| (a.u32(r, id), a.u32(r, data))).collect();
        let (id, kind) = (column(e, "ID")?, column(e, "effectType")?);
        let (data, extra) = (column(e, "dataBits00")?, column(e, "dataBits07")?);
        let mut spells = SpellScreenEffects::default();
        for r in 0..e.row_count {
            match e.u32(r, kind) {
                EFFECT_FULL_SCREEN => {
                    spells.effects.insert(e.u32(r, id), e.u32(r, data));
                }
                EFFECT_CC_STATE_SET if e.u32(r, data) == u32::from(CC_BLIND) => {
                    if let Some(&row) = rows.get(&e.u32(r, extra)) {
                        spells.blinds.insert(e.u32(r, id), row);
                    }
                }
                _ => {}
            }
        }
        Ok(spells)
    }

    /// From (`Spell4Effects` id, `FullScreenEffect` id) of the effects that start one and of those that blind (tests).
    pub fn from_rows(
        effects: impl IntoIterator<Item = (u32, u32)>,
        blinds: impl IntoIterator<Item = (u32, u32)>,
    ) -> SpellScreenEffects {
        SpellScreenEffects { effects: effects.into_iter().collect(), blinds: blinds.into_iter().collect() }
    }

    /// What `Spell4Effects` row `effect` starts, `None` for one of another type.
    pub fn of_effect(&self, effect: u32) -> Option<u32> {
        self.effects.get(&effect).copied()
    }

    /// What a player blinded by `Spell4Effects` row `effect` sees, 0 for nothing.
    pub fn of_blind(&self, effect: u32, formulas: &Formulas) -> u32 {
        self.blinds.get(&effect).copied().unwrap_or_else(|| formulas.int(BLIND_FORMULA, 0, 2))
    }
}

/// An effect something on the player asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wanted {
    pub id: u32,
    pub duration_ms: u32,
    pub source: Source,
}

/// What the spells do to the list, in the order their messages came.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenChange {
    /// [`ScreenEffects::start`].
    Start(Wanted),
    /// [`ScreenEffects::stop`], by who started it.
    Stop(Wanted),
}

/// Who started an effect: the cast and the unit it is on for a spell's (`FUN_1405da300`), 0 and 0 for any other.
pub type Source = (u32, u32);

/// The player as the effects see them.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vitals {
    pub health: u32,
    pub max_health: u32,
    /// `unit + 0x250`.
    pub dead: bool,
}

/// Where an effect is in its life (`entry + 0x48`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// 0: its picture is not there yet.
    Loading,
    /// 1: ready, and not shown.
    Hidden,
    /// 2: shown.
    Shown,
    /// 3: stopped, while its model plays its death.
    Ending,
}

/// One effect of the list (`0x78` bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenEffect {
    pub row: ScreenEffectRow,
    /// Tells it from any other the list ever held.
    pub key: u32,
    source: Source,
    /// `+0x0c`, ms.
    duration_ms: u32,
    state: State,
    /// `+0x4c`: when it was last shown.
    since_ms: u32,
    /// `+0x50`: how far it was last frame.
    progress: f32,
    /// `+0x54`: the pulse's phase, which keeps it whole as its speed changes.
    phase: f32,
    /// `+0x58`: the pulse's speed last frame.
    hz: f32,
    /// `+0x5c`: its opacity.
    alpha: f32,
}

impl ScreenEffect {
    /// Its opacity this frame, `None` while there is nothing of it to draw.
    pub fn shown(&self) -> Option<f32> {
        (matches!(self.state, State::Shown | State::Ending) && self.alpha >= LEAST_ALPHA).then_some(self.alpha)
    }

    /// Whether it is over and only plays its model's death.
    pub fn ending(&self) -> bool {
        self.state == State::Ending
    }

    /// When it was last shown, on the clock given to [`ScreenEffects::advance`]: its model plays its birth from then.
    pub fn since_ms(&self) -> u32 {
        self.since_ms
    }

    /// How far it is along its range at `now_ms`, `None` when it does not show.
    fn progress(&self, now_ms: u32, player: Option<Vitals>, formulas: &Formulas) -> Option<f32> {
        let health = |formula| {
            let v = player.filter(|v| !v.dead && v.max_health != 0)?;
            let from = formulas.float(formula, 0, 1.0);
            let part = v.health as f32 / v.max_health as f32;
            (part <= from).then(|| if from > 0.0 { ((from - part) / from).clamp(0.0, 1.0) } else { 1.0 })
        };
        match self.row.drive {
            Drive::LowHealth => health(LOW_HEALTH_FORMULA),
            Drive::VeryLowHealth => health(VERY_LOW_HEALTH_FORMULA),
            Drive::Time if self.duration_ms == 0 => Some(1.0),
            Drive::Time => Some((now_ms.wrapping_sub(self.since_ms) as f32 / self.duration_ms as f32).clamp(0.0, 1.0)),
            Drive::Still => Some(0.0),
        }
    }

    /// One frame of `FUN_1403eb750`; what it leaves of the world's colour, `None` when it does not show.
    fn advance(&mut self, now_ms: u32, player: Option<Vitals>, formulas: &Formulas) -> Option<f32> {
        if self.state == State::Loading {
            return None;
        }
        if self.state == State::Hidden {
            self.since_ms = now_ms;
        }
        let Some(progress) = self.progress(now_ms, player, formulas) else {
            self.state = State::Hidden;
            return None;
        };
        if self.state == State::Hidden {
            (self.state, self.progress, self.phase, self.hz) = (State::Shown, progress, 0.0, 0.0);
        }
        const TURN: f32 = std::f32::consts::TAU;
        let seconds = now_ms.wrapping_sub(self.since_ms) as f32 * 0.001;
        let hz = self.row.hz.at(progress);
        if progress != self.progress {
            self.progress = progress;
            self.phase += seconds * (self.hz - hz) * TURN;
        }
        self.hz = hz;
        let (low, high) = (self.row.alpha_min.at(progress), self.row.alpha.at(progress));
        self.alpha = ((seconds * hz * TURN + self.phase).sin() + 1.0) * 0.5 * (high - low) + low;
        Some(self.row.saturation.at(progress))
    }
}

/// The full screen effects of a world.
#[derive(Debug, Clone)]
pub struct ScreenEffects {
    rows: Vec<ScreenEffectRow>,
    /// In the order they are drawn, the furthest back first.
    list: Vec<ScreenEffect>,
    next_key: u32,
    /// `world + 0x73c8`: the least colour any effect leaves.
    colour: f32,
}

impl ScreenEffects {
    /// Those a world starts with (`FUN_1403e5de0`). Without its formula a row's id is 1.
    pub fn new(rows: Vec<ScreenEffectRow>, formulas: &Formulas) -> ScreenEffects {
        let mut effects = ScreenEffects { rows, list: Vec::new(), next_key: 0, colour: 1.0 };
        for formula in [LOW_HEALTH_FORMULA, VERY_LOW_HEALTH_FORMULA] {
            effects.start(formulas.int(formula, 0, 1), 0, (0, 0));
        }
        effects
    }

    /// Start row `id` (`FUN_1403eb430`). Nothing happens while it is in the list, whoever started it, unless it is
    /// ending.
    pub fn start(&mut self, id: u32, duration_ms: u32, source: Source) {
        if let Some(at) = self.list.iter().position(|e| e.row.id == id) {
            if !self.list[at].ending() {
                return;
            }
            self.list.remove(at);
        }
        let Some(row) = self.rows.iter().find(|r| r.id == id).cloned() else { return };
        // Before those of its own priority, so it is drawn under them.
        let at = self.list.iter().position(|e| row.priority <= e.row.priority).unwrap_or(self.list.len());
        self.next_key += 1;
        let effect = ScreenEffect {
            key: self.next_key,
            row,
            source,
            duration_ms,
            state: State::Loading,
            since_ms: 0,
            progress: 0.0,
            phase: 0.0,
            hz: 0.0,
            alpha: 0.0,
        };
        self.list.insert(at, effect);
    }

    /// Stop row `id` as `source` started it (`FUN_1403eb690`). With `death`, its model has a death to play first if it
    /// is on screen: [`ScreenEffects::ended`] ends it. Any other is gone at once.
    pub fn stop(&mut self, id: u32, source: Source, death: bool) {
        let Some(at) = self.list.iter().position(|e| e.row.id == id && e.source == source) else { return };
        let e = &mut self.list[at];
        if death && matches!(e.state, State::Shown | State::Ending) {
            e.state = State::Ending;
        } else {
            self.list.remove(at);
        }
    }

    /// Effect `key`'s picture is there: it may show.
    pub fn loaded(&mut self, key: u32) {
        if let Some(e) = self.list.iter_mut().find(|e| e.key == key && e.state == State::Loading) {
            e.state = State::Hidden;
        }
    }

    /// Effect `key`'s model has played its death (`FUN_1403eb3c0`).
    pub fn ended(&mut self, key: u32) {
        self.list.retain(|e| e.key != key || !e.ending());
    }

    /// One frame at `now_ms`, `player` being the player's unit.
    pub fn advance(&mut self, now_ms: u32, player: Option<Vitals>, formulas: &Formulas) {
        let left = self.list.iter_mut().filter_map(|e| e.advance(now_ms, player, formulas));
        self.colour = left.fold(1.0, f32::min);
    }

    /// What the grade's saturation is multiplied by: the least of the shown effects'. **PROVISIONAL**: a dead player's
    /// world leaves it out altogether (`0x1403e9db3`), those of crowd control included, which take none anyway.
    pub fn saturation(&self) -> f32 {
        self.colour
    }

    /// The effects, in the order they are drawn.
    pub fn list(&self) -> &[ScreenEffect] {
        &self.list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FormulaRow;

    fn span(start: f32, end: f32) -> Span {
        Span { start, end }
    }

    fn row(id: u32, priority: u32, drive: Drive) -> ScreenEffectRow {
        let one = span(1.0, 1.0);
        let (texture, model) = (String::new(), String::new());
        ScreenEffectRow { id, texture, model, priority, drive, alpha_min: one, alpha: one, hz: one, saturation: one }
    }

    /// The shipped low health rows, and two that are started.
    fn rows() -> Vec<ScreenEffectRow> {
        let low = |id, drive| ScreenEffectRow {
            alpha_min: span(0.25, 0.75),
            alpha: span(0.5, 1.0),
            hz: span(0.75, 2.0),
            saturation: span(1.0, 0.6),
            ..row(id, 1, drive)
        };
        vec![low(1, Drive::LowHealth), row(2, 5, Drive::Time), row(3, 1, Drive::Time), low(12, Drive::VeryLowHealth)]
    }

    fn formulas() -> Formulas {
        let row = |id, int, float| {
            (id, FormulaRow { ints: [int, 0, 0, 0, 0], floats: [float, 0.0, 0.0, 0.0, 0.0] })
        };
        Formulas::from_rows([row(605, 1, 0.4), row(1062, 12, 0.2)])
    }

    fn world() -> ScreenEffects {
        let mut e = ScreenEffects::new(rows(), &formulas());
        load(&mut e);
        e
    }

    fn load(e: &mut ScreenEffects) {
        for key in e.list().iter().map(|e| e.key).collect::<Vec<_>>() {
            e.loaded(key);
        }
    }

    fn player(health: u32) -> Option<Vitals> {
        Some(Vitals { health, max_health: 100, dead: false })
    }

    fn shown(e: &ScreenEffects) -> Vec<u32> {
        e.list().iter().filter(|e| e.shown().is_some()).map(|e| e.row.id).collect()
    }

    #[test]
    fn low_health_brings_in_one_effect_and_then_the_other() {
        let (mut e, f) = (world(), formulas());
        let steps: [(u32, &[u32], f32); 6] =
            [(100, &[], 1.0), (41, &[], 1.0), (40, &[1], 1.0), (30, &[1], 0.9), (20, &[12, 1], 0.8), (10, &[12, 1], 0.7)];
        for (health, ids, saturation) in steps {
            e.advance(1000, player(health), &f);
            assert_eq!(shown(&e), ids, "at {health} %");
            assert!((e.saturation() - saturation).abs() < 1e-5, "at {health} %: {}", e.saturation());
        }
        // Healed, both go.
        e.advance(2000, player(100), &f);
        assert!(shown(&e).is_empty() && e.saturation() == 1.0);
    }

    #[test]
    fn a_dead_player_sees_none_of_low_health() {
        let (mut e, f) = (world(), formulas());
        e.advance(0, player(10), &f);
        e.advance(10, Some(Vitals { health: 0, max_health: 100, dead: true }), &f);
        assert!(shown(&e).is_empty());
        assert_eq!(e.saturation(), 1.0);
        // Without a player there is nothing to go by.
        e.advance(20, None, &f);
        assert!(shown(&e).is_empty());
        assert_eq!(e.saturation(), 1.0);
    }

    #[test]
    fn an_effect_pulses_between_its_two_opacities() {
        let (mut e, f) = (world(), formulas());
        // At 40 % the first is at its start: 0.25 to 0.5, three times in four seconds.
        let mut alpha = |ms| {
            e.advance(ms, player(40), &f);
            e.list().iter().find_map(|e| e.shown()).unwrap()
        };
        assert!((alpha(5000) - 0.375).abs() < 1e-4);
        assert!((alpha(5333) - 0.5).abs() < 1e-4);
        assert!((alpha(6000) - 0.25).abs() < 1e-4);
    }

    #[test]
    fn the_pulse_does_not_jump_as_its_speed_changes() {
        let (mut e, f) = (world(), formulas());
        e.advance(0, player(40), &f);
        e.advance(7100, player(40), &f);
        let angle = |e: &ScreenEffects| {
            let e = e.list().iter().find(|e| e.row.id == 1).unwrap();
            7.1 * e.hz * std::f32::consts::TAU + e.phase
        };
        let before = angle(&e);
        e.advance(7100, player(21), &f);
        assert!((angle(&e) - before).abs() < 1e-3);
    }

    #[test]
    fn effects_are_drawn_by_their_priority_the_newer_under_its_equals() {
        let mut e = world();
        e.start(2, 0, (0, 0));
        e.start(3, 0, (7, 8));
        let ids = |e: &ScreenEffects| e.list().iter().map(|e| e.row.id).collect::<Vec<_>>();
        assert_eq!(ids(&e), [3, 12, 1, 2]);
        // One already there is not started again, and an unknown one never.
        e.start(3, 0, (9, 8));
        e.start(99, 0, (0, 0));
        assert_eq!(ids(&e), [3, 12, 1, 2]);
        // Only who started it stops it.
        e.stop(3, (9, 8), false);
        assert_eq!(ids(&e), [3, 12, 1, 2]);
        e.stop(3, (7, 8), false);
        assert_eq!(ids(&e), [12, 1, 2]);
    }

    #[test]
    fn spells_name_the_effects_they_start() {
        use crate::spell_visual::tests::tbl;
        let effects = tbl(
            "Spell4Effects",
            &["ID", "effectType", "dataBits00", "dataBits07"],
            &[&[1, 95, 6, 0], &[2, 4, 15, 123], &[3, 4, 15, 0], &[4, 4, 8, 123], &[5, 8, 6, 0]],
        );
        let additional = tbl("CCStateAdditionalData", &["ID", "dataInt00"], &[&[123, 7]]);
        let s = SpellScreenEffects::from_tbls(&effects, &additional).unwrap();
        assert_eq!([1, 2, 3, 4, 5].map(|e| s.of_effect(e)), [Some(6), None, None, None, None]);
        assert_eq!([2, 3, 4].map(|e| s.of_blind(e, &Formulas::default())), [7, 2, 2]);
    }

    #[test]
    fn a_stopped_effect_on_screen_plays_its_death_first() {
        let (mut e, f) = (world(), formulas());
        e.start(2, 1000, (0, 0));
        // Not on screen yet: gone at once.
        e.stop(2, (0, 0), true);
        assert_eq!(e.list().len(), 2);
        e.start(2, 1000, (0, 0));
        load(&mut e);
        e.advance(0, player(100), &f);
        assert_eq!(shown(&e), [2]);
        e.stop(2, (0, 0), true);
        e.advance(100, player(100), &f);
        let key = e.list().iter().find(|e| e.ending()).unwrap().key;
        assert_eq!(shown(&e), [2]);
        // Started again meanwhile, it begins anew, and the old one's end does not end it.
        e.start(2, 1000, (0, 0));
        e.ended(key);
        assert_eq!(e.list().len(), 3);
        assert!(!e.list().iter().any(|e| e.ending()));
    }
}
