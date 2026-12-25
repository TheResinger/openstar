//! What each kind of interaction does with the time and the player's input: the client's objects behind `world +
//! 0x7188` (base vtable `0x140b769c0`; `spec/rules/client-side-interactions.md`). It touches nothing outside: what it
//! asks for comes out as [`Out`]s, in the client's order.

use std::sync::Arc;

use super::{CsiEffect, CsiKind, CsiRow};
use crate::ui_event::EventArg;

/// 0x0805 `interaction_result`.
pub const FAILED: u8 = 0;
pub const SUCCEEDED: u8 = 1;
pub const CANCELLED: u8 = 2;
pub const STARTED: u8 = 3;

/// A progress or a decay the table leaves at 0, per ms (`0x3a83126f`).
const DEFAULT_RATE: f32 = 0.001;
/// How far the player may move from where a confirmation, a memory game or a keypad opened, in m, squared
/// (`0x140b7a06c`), unless the row's flag 1 is set.
const MOVE_LIMIT_SQ: f32 = 25.0;
const MAY_MOVE: u32 = 1;
/// The most swings a metronome has (`FUN_14077ab20`).
const MAX_SWINGS: u32 = 50;
/// The wait before a memory game's round shows its first step, and between two of them, in ms.
const FIRST_STEP_MS: u32 = 500;
const STEP_MS: u32 = 750;

/// The slots of an interaction's visual effects: 5 on the caster (`+0x10`), 5 on the target (`+0x18`), each at stride
/// 0x10, and the row's four own (the list at `+0x60`).
const TARGET_SLOT: u8 = 5;
const OWN_SLOT: u8 = 10;
const SLOTS: usize = 14;

/// What an interaction asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum Out {
    /// Tell the server (the callback `+0x80`).
    Result(u8),
    Event(&'static str, Vec<EventArg>),
    /// `ProgressClickWindowDisplay(true)`, and whether it already runs then.
    Shown { running: bool },
    /// `ProgressClickWindowDisplay(false)`; it is over.
    Over,
    Effect(CsiEffect),
}

/// One stretch of the bar a tap belongs in.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct TapWindow {
    from: f32,
    to: f32,
    active: bool,
    /// Tapped in time. On a metronome also missed: done with for this swing.
    hit: bool,
    /// The bar has reached it, or it was tapped.
    reached: bool,
    /// What `ProgressClickHighlightTime` shows: above 0 since the tap, growing by the ms.
    highlight: f32,
}

#[derive(Debug, Clone, PartialEq)]
enum Game {
    /// `FUN_140779d40`, `FUN_140779e40`.
    Hold { level: f32, rise: f32, fall: f32, pressed: bool, shown: bool },
    /// `FUN_14077a000`, `FUN_14077a120`.
    Tap { level: f32, gain: f32, decay: f32, tapped: bool, inverse: bool },
    /// `FUN_14077a3a0`, `FUN_14077a5c0`.
    Precision { at: f32, speed: f32, pressed: bool, windows: [TapWindow; 2] },
    /// `FUN_14077ab20`, `FUN_14077adb0`.
    Metronome { at: f32, speed: f32, swings: u32, swing: u32, pressed: bool, misses: u32, windows: [TapWindow; 2] },
    YesNo,
    /// `FUN_14077b860`, `FUN_14077ba30`, `FUN_14077bb50`.
    Memory { round: u32, steps: Vec<u32>, shown: usize, picked: usize, accepting: bool, due: Option<u32>, random: u32 },
    Keypad,
}

/// One interaction.
#[derive(Debug, Clone, PartialEq)]
pub struct Csi {
    row: Arc<CsiRow>,
    pub casting_id: u32,
    /// The cast's `Spell4Base` id.
    pub base_id: u32,
    pub caster: u32,
    pub target: u32,
    /// Where the player stood when it opened.
    pub origin: [f32; 3],
    /// `+0x08`.
    finished: bool,
    /// `+0xa8`.
    running: bool,
    /// `+0x9c`, the clock when it started.
    started_ms: Option<u32>,
    /// `+0xa0`, the clock at the last tick.
    ticked_ms: u32,
    game: Game,
    /// Which effect slots are held.
    held: [bool; SLOTS],
    outs: Vec<Out>,
}

/// Percent of the bar per ms for a bar that takes `total` ms, and that `ms` of it are.
fn percent(ms: u32, speed: f32) -> f32 {
    ms as f32 * 100.0 * speed
}

/// The two tap windows of `row` on a bar that moves at `speed`, and the arguments of `SetProgressClickTimes` but the
/// last: the width and the two centres in percent.
fn tap_windows(row: &CsiRow, speed: f32) -> ([TapWindow; 2], [f32; 3]) {
    let width = percent(row.window, speed);
    let mut shown = [width, 0.0, 0.0];
    let windows = [0, 1].map(|i| {
        let at = percent(row.tap_times[i], speed);
        let active = at > 0.0 && at < 100.0;
        if active {
            shown[i + 1] = at;
        }
        TapWindow { from: (at - width * 0.5) * 0.01, to: (at + width * 0.5) * 0.01, active, ..Default::default() }
    });
    (windows, shown)
}

impl Csi {
    pub fn new(row: Arc<CsiRow>, casting_id: u32, base_id: u32, (caster, target): (u32, u32), clock: u32) -> Csi {
        let rate = |n: u32, of: u32| if of == 0 { DEFAULT_RATE } else { n as f32 / of as f32 };
        let game = match row.kind {
            CsiKind::PressAndHold => {
                let (rise, fall) = match row.threshold {
                    0 => (DEFAULT_RATE, DEFAULT_RATE),
                    t => (rate(1, t), rate(row.decay, t) * 0.001),
                };
                Game::Hold { level: 0.0, rise, fall, pressed: false, shown: false }
            }
            CsiKind::RapidTapping | CsiKind::RapidTappingInverse => {
                let (gain, decay) = match row.threshold {
                    0 => (1.0, DEFAULT_RATE),
                    t => (rate(row.increment, t), rate(row.decay, t) * 0.001),
                };
                let inverse = row.kind == CsiKind::RapidTappingInverse;
                Game::Tap { level: if inverse { 1.0 } else { 0.0 }, gain, decay, tapped: false, inverse }
            }
            CsiKind::PrecisionTapping => {
                let speed = rate(1, row.duration_ms);
                Game::Precision { at: 0.0, speed, pressed: false, windows: tap_windows(&row, speed).0 }
            }
            CsiKind::Metronome => {
                let speed = rate(1, row.decay);
                let swings = ((row.duration_ms as f32 * speed) as u32).min(MAX_SWINGS);
                let windows = tap_windows(&row, speed).0;
                Game::Metronome { at: 0.0, speed, swings, swing: 0, pressed: false, misses: 0, windows }
            }
            CsiKind::YesNo => Game::YesNo,
            CsiKind::Memory => {
                let random = clock ^ casting_id.wrapping_mul(0x9e37_79b9);
                Game::Memory { round: 0, steps: Vec::new(), shown: 0, picked: 0, accepting: false, due: None, random }
            }
            CsiKind::Keypad => Game::Keypad,
        };
        Csi {
            row,
            casting_id,
            base_id,
            caster,
            target,
            origin: [0.0; 3],
            finished: false,
            running: false,
            started_ms: None,
            ticked_ms: 0,
            game,
            held: [false; SLOTS],
            outs: Vec::new(),
        }
    }

    pub fn row(&self) -> &Arc<CsiRow> {
        &self.row
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    /// Vtable `+0x48`.
    pub fn running(&self) -> bool {
        self.running
    }

    pub fn take_outs(&mut self) -> Vec<Out> {
        std::mem::take(&mut self.outs)
    }

    fn event(&mut self, name: &'static str, args: Vec<EventArg>) {
        self.outs.push(Out::Event(name, args));
    }

    /// `ProgressClickWindowCompletionLevel(level * 100, reversed)`.
    fn level_event(&mut self, level: f32, reversed: bool) {
        let args = vec![EventArg::Int((level * 100.0) as i64), EventArg::Bool(reversed)];
        self.event("ProgressClickWindowCompletionLevel", args);
    }

    fn times_event(&mut self, times: [f32; 3], swings: u32) {
        let args = times.iter().map(|&t| EventArg::Int(t as i64)).chain([EventArg::Int(swings.into())]).collect();
        self.event("SetProgressClickTimes", args);
    }

    /// The rest of vtable `+0x80`, once it is the world's: `FUN_1407798c0`'s event, then the kind's own.
    pub fn open(&mut self, clock: u32) {
        self.level_event(0.0, false);
        match self.row.kind {
            CsiKind::PressAndHold => {
                self.times_event([0.0; 3], 0);
                self.outs.push(Out::Shown { running: false });
            }
            CsiKind::RapidTapping => {
                self.outs.push(Out::Shown { running: false });
                self.times_event([0.0; 3], 0);
            }
            CsiKind::RapidTappingInverse => {
                self.start(clock);
                self.outs.push(Out::Shown { running: true });
                self.times_event([0.0; 3], 0);
            }
            CsiKind::PrecisionTapping | CsiKind::Metronome => {
                self.outs.push(Out::Shown { running: false });
                let (speed, swings) = match self.game {
                    Game::Metronome { speed, swings, .. } => (speed, swings),
                    Game::Precision { speed, .. } => (speed, 1),
                    _ => return,
                };
                self.times_event(tap_windows(&self.row, speed).1, swings);
            }
            CsiKind::YesNo => {
                self.outs.push(Out::Shown { running: false });
                self.start(clock);
                self.play(3);
            }
            CsiKind::Memory | CsiKind::Keypad => self.outs.push(Out::Shown { running: false }),
        }
    }

    /// Vtable `+0x50` (`FUN_140779a70`, `FUN_14077ad70`, `FUN_14077b830`).
    pub fn start(&mut self, clock: u32) {
        if self.running || self.finished {
            return;
        }
        self.outs.push(Out::Result(STARTED));
        for i in 0..self.row.effects.len() {
            self.hold(OWN_SLOT + i as u8, self.caster, self.row.effects[i]);
        }
        self.running = true;
        self.started_ms = Some(clock);
        self.ticked_ms = clock;
        match self.row.kind {
            CsiKind::Metronome => self.play(3),
            CsiKind::Memory => self.next_round(clock),
            _ => {}
        }
    }

    /// Vtable `+0x58`: 2 before it started (`FUN_140779bc0`), 0 after it; a confirmation always 0 (`FUN_14077b7b0`).
    pub fn cancel(&mut self) {
        let failed = self.running || self.row.kind == CsiKind::YesNo;
        self.finish(if failed { FAILED } else { CANCELLED });
    }

    /// `FUN_140779660`: once.
    fn finish(&mut self, result: u8) {
        if self.finished {
            return;
        }
        self.finished = true;
        self.running = false;
        self.outs.push(Out::Result(result));
        for slot in 0..SLOTS {
            self.release(slot as u8);
        }
        self.outs.push(Out::Over);
    }

    fn hold(&mut self, slot: u8, unit: u32, visual_effect: u32) {
        if visual_effect != 0 && unit != 0 && !self.held[usize::from(slot)] {
            self.held[usize::from(slot)] = true;
            self.outs.push(Out::Effect(CsiEffect::Start { slot, unit, visual_effect }));
        }
    }

    fn release(&mut self, slot: u8) {
        if std::mem::take(&mut self.held[usize::from(slot)]) {
            self.outs.push(Out::Effect(CsiEffect::Stop { slot }));
        }
    }

    /// `FUN_1407797a0(csi, 1, n)`: the caster's and the target's effect `n`.
    fn play(&mut self, n: usize) {
        self.hold(n as u8, self.caster, self.row.caster_effects[n]);
        self.hold(TARGET_SLOT + n as u8, self.target, self.row.target_effects[n]);
    }

    /// `FUN_1407797a0(csi, 0, n)`.
    fn stop(&mut self, n: usize) {
        self.release(n as u8);
        self.release(TARGET_SLOT + n as u8);
    }

    /// `CSIProcessInteraction` (vtable `+0x28` for true, `+0x20` for false).
    pub fn process(&mut self, on: bool, clock: u32) {
        if on && matches!(self.game, Game::Hold { .. } | Game::Tap { .. }) {
            self.start(clock);
        }
        match &mut self.game {
            Game::Hold { pressed, .. } => *pressed = on,
            Game::Tap { tapped, .. } if on => *tapped = true,
            Game::Precision { pressed, .. } | Game::Metronome { pressed, .. } if on => *pressed = true,
            // FUN_14077b780 / FUN_14077b750.
            Game::YesNo => {
                self.play(usize::from(!on));
                self.finish(if on { SUCCEEDED } else { FAILED });
            }
            _ => {}
        }
    }

    /// `SelectCSIOption` (vtable `+0x30`): a memory game's button (`FUN_14077bb50`), a keypad's code (`FUN_14077bc40`).
    pub fn select(&mut self, option: u32, clock: u32) {
        match &mut self.game {
            Game::Memory { steps, picked, accepting, .. } => {
                if !*accepting || *picked >= steps.len() {
                    return;
                }
                let right = steps[*picked] == option;
                *picked += 1;
                let last = *picked == steps.len();
                if !right {
                    self.play(2);
                    self.finish(FAILED);
                } else if last {
                    self.play(3);
                    self.next_round(clock);
                }
            }
            Game::Keypad => {
                let right = option == self.row.threshold;
                self.play(if right { 0 } else { 2 });
                self.finish(if right { SUCCEEDED } else { FAILED });
            }
            _ => {}
        }
    }

    /// `FUN_14077b860`: a memory game's next round, whose steps are the last one's and `incrementValue` more.
    fn next_round(&mut self, clock: u32) {
        self.event("AcceptProgressInput", vec![EventArg::Bool(false)]);
        let Game::Memory { round, steps, shown, accepting, due, random, .. } = &mut self.game else { return };
        *accepting = false;
        let done = *round;
        *round += 1;
        if done >= self.row.threshold {
            *due = None;
            self.play(0);
            self.finish(SUCCEEDED);
            return;
        }
        for _ in 0..self.row.increment {
            *random = random.wrapping_mul(214_013).wrapping_add(2_531_011);
            steps.push(1 + (((*random >> 16) & 0x7fff) >> 13));
        }
        *shown = 0;
        *due = Some(clock.wrapping_add(FIRST_STEP_MS));
    }

    /// The memory game's timer (`+0xe0`): `FUN_14077ba30` shows the next step, or lets the player in; `FUN_14077bb20` is
    /// the end of their time, `duration` for each round so far.
    fn memory_timer(&mut self, clock: u32) {
        let duration_ms = self.row.duration_ms;
        let Game::Memory { round, steps, shown, picked, accepting, due, .. } = &mut self.game else { return };
        if due.is_none_or(|d| (clock.wrapping_sub(d) as i32) < 0) {
            return;
        }
        *due = None;
        if *accepting {
            self.play(2);
            self.finish(FAILED);
        } else if let Some(&step) = steps.get(*shown) {
            *shown += 1;
            *due = Some(clock.wrapping_add(STEP_MS));
            self.event("HighlightProgressOption", vec![EventArg::Int(step.into())]);
        } else {
            *picked = 0;
            *accepting = true;
            *due = Some(clock.wrapping_add(duration_ms.wrapping_mul(*round)));
            self.event("AcceptProgressInput", vec![EventArg::Bool(true)]);
        }
    }

    /// A frame at `clock` with the player at `at` (`FUN_1407799e0`, after its range check).
    pub fn tick(&mut self, clock: u32, at: [f32; 3]) {
        if !self.running {
            return;
        }
        let ms = clock.wrapping_sub(std::mem::replace(&mut self.ticked_ms, clock));
        self.advance(ms, at);
        self.memory_timer(clock);
        let elapsed = clock.wrapping_sub(self.started_ms.unwrap_or(clock));
        if self.row.kind != CsiKind::Memory && self.row.duration_ms != 0 && elapsed > self.row.duration_ms {
            self.finish(FAILED);
        }
    }

    /// Vtable `+0x88`.
    fn advance(&mut self, ms: u32, at: [f32; 3]) {
        let ms = ms as f32;
        match &mut self.game {
            Game::Hold { level, rise, fall, pressed, shown } => {
                *level += ms * if *pressed { *rise } else { -*fall };
                let changed = (*pressed != *shown).then_some(*pressed);
                *shown = *pressed;
                *level = level.max(0.0);
                let full = *level >= 1.0;
                match changed {
                    Some(true) => {
                        self.play(0);
                        self.stop(2);
                    }
                    Some(false) => {
                        self.stop(0);
                        self.play(2);
                    }
                    None => {}
                }
                if full {
                    self.finish(SUCCEEDED);
                }
            }
            Game::Tap { level, gain, decay, tapped, inverse } => {
                *level = (*level - ms * *decay).max(0.0);
                let tap = std::mem::take(tapped);
                let gain = if tap { *gain } else { 0.0 };
                let won = if *inverse {
                    *level -= gain;
                    *level <= 0.0
                } else {
                    *level += gain;
                    *level >= 1.0
                };
                if tap {
                    self.play(0);
                }
                if won {
                    self.finish(SUCCEEDED);
                }
            }
            Game::Precision { .. } => self.advance_precision(ms),
            Game::Metronome { .. } => self.advance_metronome(ms),
            // FUN_14077b6f0, FUN_14077bc90.
            Game::YesNo | Game::Memory { .. } | Game::Keypad => {
                let moved: f32 = (0..3).map(|i| (at[i] - self.origin[i]).powi(2)).sum();
                if self.row.flags & MAY_MOVE == 0 && moved > MOVE_LIMIT_SQ {
                    if self.row.kind == CsiKind::Keypad {
                        self.play(2);
                    }
                    self.finish(FAILED);
                }
            }
        }
    }

    /// `FUN_14077a5c0`: each window the bar crosses wants a tap, and no tap may fall outside.
    fn advance_precision(&mut self, ms: f32) {
        let Game::Precision { at, speed, pressed, windows } = &mut self.game else { return };
        let before = *at;
        *at += ms * *speed;
        let now = *at;
        let tapped = std::mem::take(pressed);
        let mut hits = [false; 2];
        for (w, hit) in windows.iter_mut().zip(&mut hits) {
            if tapped && w.active && !w.hit && w.from <= now && before <= w.to {
                (w.hit, w.reached, *hit) = (true, true, true);
            }
        }
        let mut missed = tapped && hits == [false; 2];
        let mistimed = missed;
        for w in windows.iter_mut() {
            w.reached |= w.to < now;
            if w.active && w.hit && w.highlight < 100.0 {
                w.highlight += ms;
            }
            missed |= w.active && w.reached && !w.hit;
        }
        let all_hit = windows.iter().all(|w| w.hit || !w.active);
        for (i, _) in hits.iter().enumerate().filter(|(_, &hit)| hit) {
            self.play(i);
        }
        if mistimed {
            self.stop(0);
            self.stop(1);
            self.play(2);
        }
        if missed {
            self.finish(FAILED);
        } else if now >= 1.0 {
            self.finish(if all_hit { SUCCEEDED } else { FAILED });
        }
    }

    /// `FUN_14077adb0`: the bar swings up and down, each swing wants a tap in each window, and `threshold` misses are
    /// let go.
    fn advance_metronome(&mut self, ms: f32) {
        let threshold = self.row.threshold;
        let Game::Metronome { at, speed, swings, swing, pressed, misses, windows } = &mut self.game else { return };
        // The effects to start and stop, in order: (start, which).
        let mut effects = Vec::new();
        let mut failed = false;
        let mut left = ms * *speed;
        while left != 0.0 && *swing < *swings {
            let down = *swing & 1 != 0;
            // The stretch this step covers.
            let from = *at;
            let to = if down { from - left } else { from + left };
            left = if down && to < 0.0 {
                *at = 0.0;
                effects.extend([(false, 4), (true, 3)]);
                -to
            } else if !down && to > 1.0 {
                *at = 1.0;
                effects.extend([(false, 3), (true, 4)]);
                to - 1.0
            } else {
                *at = to;
                0.0
            };
            let (low, high) = if down { (*at, from) } else { (from, *at) };
            for (i, w) in windows.iter_mut().enumerate().filter(|(_, w)| w.active) {
                if w.hit {
                    continue;
                }
                if *pressed {
                    if high >= w.from && low <= w.to {
                        *pressed = false;
                        (w.hit, w.highlight) = (true, 1.0);
                        effects.extend([(false, usize::from(down)), (true, i)]);
                    }
                } else if (!down && low > w.to) || (down && high < w.from) {
                    *misses += 1;
                    failed |= *misses > threshold;
                    w.hit = true;
                }
            }
            if (!down && *at == 1.0) || (down && *at == 0.0) {
                *swing += 1;
                for w in windows.iter_mut() {
                    (w.hit, w.highlight) = (false, 0.0);
                }
            }
        }
        // A tap outside: the next window is spent with it.
        if std::mem::take(pressed) {
            *misses += 1;
            failed |= *misses > threshold;
            let (down, at) = (*swing & 1 != 0, *at);
            let next = if down {
                windows.iter_mut().rev().find(|w| w.active && at > w.to)
            } else {
                windows.iter_mut().find(|w| w.active && at < w.from)
            };
            if let Some(w) = next {
                w.hit = true;
            }
            effects.push((true, 2));
        }
        for w in windows.iter_mut().filter(|w| w.highlight > 0.0) {
            w.highlight += ms;
        }
        let over = *swing >= *swings;
        if over && !failed {
            *at = if *swings & 1 != 0 { 1.0 } else { 0.0 };
        }
        for (start, n) in effects {
            if start {
                self.play(n);
            } else {
                self.stop(n);
            }
        }
        if failed {
            self.finish(FAILED);
        } else if over {
            self.finish(SUCCEEDED);
        }
    }

    /// Vtable `+0x18`: what the window shows of it, every frame.
    pub fn show_progress(&mut self) {
        let (level, reversed, highlights) = match &self.game {
            Game::Hold { level, .. } | Game::Tap { level, .. } => (*level, false, None),
            // FUN_14077a940, FUN_14077b570.
            Game::Precision { at, windows, .. } => (*at, false, Some(windows.map(|w| w.highlight))),
            Game::Metronome { at, swing, windows, .. } => (*at, swing & 1 != 0, Some(windows.map(|w| w.highlight))),
            Game::YesNo | Game::Memory { .. } | Game::Keypad => return,
        };
        for (i, h) in highlights.into_iter().flatten().enumerate() {
            self.event("ProgressClickHighlightTime", vec![EventArg::Int(i as i64), EventArg::Int(h as i64)]);
        }
        self.level_event(level, reversed);
    }

    /// `FUN_140779980`: the ms left, all of them before the start, 0 for one without a time and for a memory game.
    pub fn remaining_ms(&self, clock: u32) -> u32 {
        match self.started_ms {
            _ if self.row.kind == CsiKind::Memory => 0,
            None => self.row.duration_ms,
            Some(s) => self.row.duration_ms.saturating_sub(clock.wrapping_sub(s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: CsiKind) -> CsiRow {
        CsiRow {
            id: 1,
            kind,
            threshold: 0,
            duration_ms: 0,
            increment: 0,
            window: 0,
            decay: 0,
            flags: 0,
            tap_times: [0; 2],
            effects: [0; 4],
            target_effects: [0; 5],
            caster_effects: [0; 5],
            context: String::new(),
        }
    }

    fn open(row: CsiRow) -> Csi {
        let mut c = Csi::new(Arc::new(row), 7, 20, (1, 2), 0);
        c.open(0);
        c
    }

    /// The results it gave since the last call.
    fn results(c: &mut Csi) -> Vec<u8> {
        c.take_outs().into_iter().filter_map(|o| if let Out::Result(r) = o { Some(r) } else { None }).collect()
    }

    #[test]
    fn holding_fills_the_bar_and_letting_go_empties_it() {
        let mut c = open(CsiRow { threshold: 1000, duration_ms: 5000, decay: 2000, ..row(CsiKind::PressAndHold) });
        c.process(true, 0);
        c.tick(500, [0.0; 3]);
        c.process(false, 500);
        c.tick(600, [0.0; 3]);
        // 0.5 up, then 0.1 s at 2000 / 1000 a second down.
        assert_eq!(results(&mut c), [STARTED]);
        c.process(true, 600);
        c.tick(1200, [0.0; 3]);
        assert!(!c.finished());
        c.tick(1301, [0.0; 3]);
        assert_eq!(results(&mut c), [SUCCEEDED]);
    }

    #[test]
    fn time_runs_out() {
        let mut c = open(CsiRow { threshold: 9000, duration_ms: 5000, ..row(CsiKind::PressAndHold) });
        assert_eq!(c.remaining_ms(900), 5000);
        c.process(true, 1000);
        assert_eq!(c.remaining_ms(2000), 4000);
        c.tick(6000, [0.0; 3]);
        assert_eq!(results(&mut c), [STARTED]);
        c.tick(6001, [0.0; 3]);
        assert_eq!(results(&mut c), [FAILED]);
        // Once only.
        c.cancel();
        assert_eq!(results(&mut c), []);
    }

    #[test]
    fn cancelling_before_the_start_is_not_failing() {
        let mut c = open(CsiRow { threshold: 9000, ..row(CsiKind::RapidTapping) });
        c.cancel();
        assert_eq!(results(&mut c), [CANCELLED]);
        let mut c = open(CsiRow { threshold: 9000, ..row(CsiKind::RapidTapping) });
        c.start(0);
        c.cancel();
        assert_eq!(results(&mut c), [STARTED, FAILED]);
    }

    #[test]
    fn taps_fill_the_bar_or_empty_it() {
        for (kind, from) in [(CsiKind::RapidTapping, 0.0), (CsiKind::RapidTappingInverse, 1.0)] {
            let mut c = open(CsiRow { threshold: 1000, duration_ms: 9000, increment: 400, ..row(kind) });
            assert!(matches!(c.game, Game::Tap { level, .. } if level == from));
            for t in 1..=3 {
                assert!(!c.finished());
                c.process(true, t);
                c.tick(t * 10, [0.0; 3]);
            }
            assert_eq!(results(&mut c), [STARTED, SUCCEEDED]);
        }
    }

    #[test]
    fn a_precise_tap_belongs_in_its_window() {
        let game = CsiRow { duration_ms: 1000, window: 200, tap_times: [300, 700], ..row(CsiKind::PrecisionTapping) };
        let play = |taps: &[u32]| {
            let mut c = open(game.clone());
            c.start(0);
            for t in (10..=1010).step_by(10) {
                if taps.contains(&t) {
                    c.process(true, t);
                }
                c.tick(t, [0.0; 3]);
            }
            results(&mut c)
        };
        assert_eq!(play(&[300, 700]), [STARTED, SUCCEEDED]);
        assert_eq!(play(&[250, 780]), [STARTED, SUCCEEDED]);
        // Too early, one left out, one too many.
        assert_eq!(play(&[100]), [STARTED, FAILED]);
        assert_eq!(play(&[300]), [STARTED, FAILED]);
        assert_eq!(play(&[300, 500, 700]), [STARTED, FAILED]);
        let shown = open(game).take_outs();
        let times = [20, 30, 70, 1].map(EventArg::Int).to_vec();
        assert!(shown.contains(&Out::Event("SetProgressClickTimes", times)), "{shown:?}");
    }

    #[test]
    fn a_metronome_swings_and_forgives_some_misses() {
        let play = |threshold, taps: &[u32]| {
            let decay = 1000;
            let mut c = open(CsiRow {
                duration_ms: 2000,
                window: 200,
                tap_times: [500, 0],
                decay,
                threshold,
                ..row(CsiKind::Metronome)
            });
            c.start(0);
            for t in (10..=2010).step_by(10) {
                if taps.contains(&t) {
                    c.process(true, t);
                }
                c.tick(t, [0.0; 3]);
            }
            results(&mut c)
        };
        assert_eq!(play(0, &[500, 1500]), [STARTED, SUCCEEDED]);
        assert_eq!(play(0, &[500]), [STARTED, FAILED]);
        assert_eq!(play(1, &[500]), [STARTED, SUCCEEDED]);
        // A tap before the window spends it: one miss, not two.
        assert_eq!(play(1, &[200, 1500]), [STARTED, SUCCEEDED]);
        assert_eq!(play(0, &[200, 1500]), [STARTED, FAILED]);
    }

    #[test]
    fn a_confirmation_starts_by_itself_and_ends_on_the_answer() {
        for (yes, result) in [(true, SUCCEEDED), (false, FAILED)] {
            let mut c = open(CsiRow { duration_ms: 60_000, ..row(CsiKind::YesNo) });
            let outs = c.take_outs();
            assert!(matches!(outs[1..], [Out::Shown { running: false }, Out::Result(STARTED)]), "{outs:?}");
            c.process(yes, 100);
            assert_eq!(results(&mut c), [result]);
        }
    }

    #[test]
    fn walking_away_refuses_a_confirmation_unless_it_may() {
        for (flags, given) in [(0, vec![STARTED, FAILED]), (MAY_MOVE, vec![STARTED])] {
            let mut c = open(CsiRow { flags, ..row(CsiKind::YesNo) });
            c.tick(10, [3.0, 0.0, 4.0]);
            assert!(!c.finished());
            c.tick(20, [3.0, 0.5, 4.0]);
            assert_eq!(results(&mut c), given);
        }
    }

    #[test]
    fn a_memory_game_grows_by_a_step_a_round() {
        let game = CsiRow { threshold: 2, increment: 2, duration_ms: 1000, ..row(CsiKind::Memory) };
        let mut c = open(game.clone());
        c.start(0);
        let mut clock = 0;
        let mut rounds = Vec::new();
        for _ in 0..2 {
            // What it shows, until it lets the player in.
            let mut steps = Vec::new();
            'show: loop {
                clock += 50;
                c.tick(clock, [0.0; 3]);
                for out in c.take_outs() {
                    match out {
                        Out::Event("HighlightProgressOption", a) => steps.push(a[0].clone()),
                        Out::Event("AcceptProgressInput", a) if a[0] == EventArg::Bool(true) => break 'show,
                        _ => {}
                    }
                }
            }
            for s in &steps {
                let EventArg::Int(n) = s else { panic!("{s:?}") };
                assert!((1..=4).contains(n));
                c.select(*n as u32, clock);
            }
            rounds.push(steps);
        }
        assert_eq!((rounds[0].len(), rounds[1].len()), (2, 4));
        assert_eq!(rounds[0], rounds[1][..2]);
        assert_eq!(results(&mut c), [SUCCEEDED]);

        // The wrong button, and no button in time.
        for wrong in [true, false] {
            let mut c = open(game.clone());
            c.start(0);
            for t in 1..=60 {
                c.tick(t * 50, [0.0; 3]);
            }
            assert!(matches!(c.game, Game::Memory { accepting: true, .. }));
            if wrong {
                c.select(9, 3000);
            } else {
                c.tick(4000, [0.0; 3]);
            }
            assert_eq!(results(&mut c), [STARTED, FAILED]);
        }
    }

    #[test]
    fn a_keypad_wants_its_code() {
        for (code, result) in [(1125, SUCCEEDED), (1, FAILED)] {
            let mut c = open(CsiRow { threshold: 1125, ..row(CsiKind::Keypad) });
            c.start(0);
            c.select(code, 10);
            assert_eq!(results(&mut c), [STARTED, result]);
        }
    }

    #[test]
    fn effects_last_until_the_end() {
        let mut c = open(CsiRow {
            effects: [5, 0, 0, 0],
            caster_effects: [6, 0, 0, 8, 0],
            target_effects: [7, 0, 0, 0, 0],
            ..row(CsiKind::YesNo)
        });
        c.process(true, 0);
        let effects: Vec<_> =
            c.take_outs().into_iter().filter_map(|o| if let Out::Effect(e) = o { Some(e) } else { None }).collect();
        let start = |slot, unit, visual_effect| CsiEffect::Start { slot, unit, visual_effect };
        let stop = |slot| CsiEffect::Stop { slot };
        assert_eq!(
            effects,
            [start(10, 1, 5), start(3, 1, 8), start(0, 1, 6), start(5, 2, 7), stop(0), stop(3), stop(5), stop(10)]
        );
    }
}
