//! Playing with a controller (`docs/CONTROLLER.md`).
//!
//! **DELIBERATE DEVIATION**: the real client knows the keyboard and the mouse alone (`spec/rules/key-bindings.md` §1), so
//! all of this is ours. The buttons press the client's own input actions; the sticks go to the world session as they are.
//! Nothing here is part of a keyset, and none of it is sent to the server.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use gilrs::{Axis, GamepadId, Gilrs, GilrsBuilder};
use glam::Vec2;
use openstar_lua::controller::{ControllerRequest, ControllerState, Setting};
use openstar_lua::keybinding::{PadLabel, PadLabels};
use openstar_lua::targeting::Cone;
use openstar_lua::openstar_ui::step::Way;
use serde::Deserialize;

use crate::pad_glyphs::Family;

/// The settings file, in the user folder.
const FILE: &str = "Openstar.Controller.toml";

/// How often the settings file is looked at for a change.
const LOOK_AGAIN: Duration = Duration::from_secs(1);

/// What a first start writes. [`Settings::default`] reads this same text, so the two cannot differ.
const DEFAULT_FILE: &str = include_str!("controller.toml");

/// The mouse's movement in one report (counts) that makes the keyboard and mouse the active device again.
const MOUSE_WAKES: f64 = 4.0;

/// How long after the controller was touched the mouse's movement does not: a knock of the table is not to take the cursor
/// from the stick.
const STAYS: Duration = Duration::from_millis(500);

/// How long an addon's wait for a button lasts.
const CAPTURE_WAITS: Duration = Duration::from_secs(10);

/// How far the left stick goes for a Stun Breakout direction to count as pressed, and back for it to be let go.
const FLICK: (f32, f32) = (0.6, 0.4);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Button {
    A,
    B,
    X,
    Y,
    LB,
    RB,
    LT,
    RT,
    L3,
    R3,
    View,
    Menu,
    Up,
    Down,
    Left,
    Right,
}

const BUTTONS: [(Button, &str, gilrs::Button); 16] = [
    (Button::A, "A", gilrs::Button::South),
    (Button::B, "B", gilrs::Button::East),
    (Button::X, "X", gilrs::Button::West),
    (Button::Y, "Y", gilrs::Button::North),
    (Button::LB, "LB", gilrs::Button::LeftTrigger),
    (Button::RB, "RB", gilrs::Button::RightTrigger),
    (Button::LT, "LT", gilrs::Button::LeftTrigger2),
    (Button::RT, "RT", gilrs::Button::RightTrigger2),
    (Button::L3, "L3", gilrs::Button::LeftThumb),
    (Button::R3, "R3", gilrs::Button::RightThumb),
    (Button::View, "View", gilrs::Button::Select),
    (Button::Menu, "Menu", gilrs::Button::Start),
    (Button::Up, "Up", gilrs::Button::DPadUp),
    (Button::Down, "Down", gilrs::Button::DPadDown),
    (Button::Left, "Left", gilrs::Button::DPadLeft),
    (Button::Right, "Right", gilrs::Button::DPadRight),
];

/// The button's name in the settings file.
pub fn button_name(button: Button) -> &'static str {
    BUTTONS.iter().find(|b| b.0 == button).map_or("", |b| b.1)
}

/// The buttons' names in the settings file.
#[cfg(test)]
pub fn button_names() -> impl Iterator<Item = &'static str> {
    BUTTONS.iter().map(|b| b.1)
}

/// Cursor mode's own actions, which are not the game's input actions: the buttons of the mouse, and the mode on and off.
pub const CURSOR_LEFT: &str = "CursorLeft";
pub const CURSOR_RIGHT: &str = "CursorRight";
pub const CURSOR_MODE: &str = "CursorMode";

/// And the D-pad's, which takes the cursor to the next control that way.
const CURSOR_STEPS: [(Button, &str, Way); 4] = [
    (Button::Up, "CursorStepUp", Way::Up),
    (Button::Down, "CursorStepDown", Way::Down),
    (Button::Left, "CursorStepLeft", Way::Left),
    (Button::Right, "CursorStepRight", Way::Right),
];

/// The way of one of those.
pub fn cursor_step(action: &str) -> Option<Way> {
    CURSOR_STEPS.iter().find(|s| s.1 == action).map(|s| s.2)
}

/// How long a direction is held before it goes on by itself, and the time between its steps then, in seconds.
const STEP_AGAIN: (f32, f32) = (0.35, 0.11);

/// The game's input action 2, which nothing of the game answers: here it is Escape, but for the main menu in place of the
/// Options screen (`ControllerConfig`, [`crate::builtin_addon`]).
pub const MAIN_MENU: &str = "Options";

/// What a button does in cursor mode instead of what it is bound to.
fn cursor_action(button: Button) -> Option<&'static str> {
    Some(match button {
        Button::A => CURSOR_LEFT,
        Button::X => CURSOR_RIGHT,
        Button::B => "Escape",
        _ => return CURSOR_STEPS.iter().find(|s| s.0 == button).map(|s| s.1),
    })
}

/// The button that is the layer: held, it changes what the others do, and it cannot be bound itself.
const LAYER: Button = Button::LB;

/// A button, alone or with the layer held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Chord {
    layer: bool,
    button: Button,
}

impl Chord {
    /// `RT` or `LB+RT`.
    fn parse(text: &str) -> Option<Chord> {
        let text = text.trim();
        let (layer, name) = match text.split_once('+') {
            Some((with, name)) if with.trim().eq_ignore_ascii_case(openstar_lua::controller::LAYER) => (true, name.trim()),
            Some(_) => return None,
            None => (false, text),
        };
        let button = BUTTONS.iter().find(|b| b.1.eq_ignore_ascii_case(name))?.0;
        (button != LAYER).then_some(Chord { layer, button })
    }

    /// As [`Self::parse`] reads it.
    fn text(self) -> String {
        let name = button_name(self.button);
        if self.layer { format!("{}+{name}", openstar_lua::controller::LAYER) } else { name.to_owned() }
    }
}

/// The settings file as it is written.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    enabled: Option<bool>,
    dead_zone_left: Option<f32>,
    dead_zone_right: Option<f32>,
    trigger_point: Option<f32>,
    walk_below: Option<f32>,
    turn_speed: Option<[f32; 2]>,
    turn_curve: Option<f32>,
    invert_y: Option<bool>,
    glyphs: Option<String>,
    aim_speed: Option<f32>,
    cursor_speed: Option<f32>,
    cursor_slow: Option<f32>,
    scroll_speed: Option<f32>,
    target_cone: Option<f32>,
    target_range: Option<f32>,
    auto_target: Option<bool>,
    crosshair_target: Option<String>,
    #[serde(default)]
    bindings: BTreeMap<String, String>,
}

/// What the unit under the crosshair is for ([`openstar_lua::controller::CROSSHAIR_TARGET`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrosshairTarget {
    Off,
    /// The nearest enemy's button and an attack with no target take it.
    Button,
    /// That, and it becomes the target by itself.
    Auto,
}

impl CrosshairTarget {
    const ALL: [CrosshairTarget; 3] = [CrosshairTarget::Off, CrosshairTarget::Button, CrosshairTarget::Auto];

    fn name(self) -> &'static str {
        openstar_lua::controller::CROSSHAIR_TARGET[self as usize]
    }
}

/// How long the crosshair is on a unit before it is the target by itself: what it only sweeps over is not meant.
const CROSSHAIR_RESTS: Duration = Duration::from_millis(150);

/// How long a unit stays the one under the crosshair once that is on none: it slips between a figure's arms and off its edge.
const CROSSHAIR_LEAVES: Duration = Duration::from_millis(200);

/// The unit the crosshair is on.
#[derive(Debug, Default)]
pub struct Crosshair {
    over: u32,
    /// When it came onto that unit, until it was told of in [`Self::rests_on`].
    since: Option<Instant>,
    /// When it was last seen on it.
    seen: Option<Instant>,
}

impl Crosshair {
    /// The unit that counts as under the crosshair, `over` being the one that is now, 0 for none.
    pub fn stays_on(&mut self, over: u32, now: Instant) -> u32 {
        if over != 0 {
            self.seen = Some(now);
        } else if self.seen.is_some_and(|s| now.saturating_duration_since(s) < CROSSHAIR_LEAVES) {
            return self.over;
        }
        over
    }

    /// The unit to target now, `over` being the one under the crosshair. Once each time it comes onto one, so that a target
    /// cancelled or changed with a button stays so.
    pub fn rests_on(&mut self, over: u32, now: Instant) -> Option<u32> {
        if over != self.over {
            (self.over, self.since) = (over, (over != 0).then_some(now));
        }
        self.since.filter(|&s| now.saturating_duration_since(s) >= CROSSHAIR_RESTS)?;
        self.since = None;
        Some(over)
    }
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub enabled: bool,
    dead_zone: [f32; 2],
    trigger_point: f32,
    walk_below: f32,
    /// Radians a second, sideways and up and down.
    turn_speed: Vec2,
    turn_curve: f32,
    invert_y: bool,
    /// Whose buttons are shown; `None` goes by the device.
    glyphs: Option<Family>,
    /// How fast the ground circle goes (m/s).
    pub aim_speed: f32,
    /// How fast the cursor goes at full tilt (the window's height a second), and how much of that is left over a control.
    cursor_speed: f32,
    pub cursor_slow: f32,
    /// How fast the right stick turns the wheel in cursor mode (notches a second).
    scroll_speed: f32,
    pub cone: Cone,
    /// Whether an attack pressed with no target takes the enemy in the cone.
    pub auto_target: bool,
    pub crosshair_target: CrosshairTarget,
    bindings: HashMap<Chord, String>,
}

impl Default for Settings {
    fn default() -> Settings {
        let file: File = toml::from_str(DEFAULT_FILE).expect("the default controller settings");
        let mut s = Settings {
            enabled: true,
            dead_zone: [0.2, 0.15],
            trigger_point: 0.35,
            walk_below: 0.5,
            turn_speed: Vec2::ZERO,
            turn_curve: 1.0,
            invert_y: false,
            glyphs: None,
            aim_speed: 0.0,
            cursor_speed: 1.0,
            cursor_slow: 1.0,
            scroll_speed: 1.0,
            cone: Cone { half_angle: 1.0, range: 0.0 },
            auto_target: true,
            crosshair_target: CrosshairTarget::Button,
            bindings: HashMap::new(),
        };
        s.lay(&file);
        s
    }
}

impl Settings {
    /// The settings of a file's text: what it leaves out keeps its default.
    fn parse(text: &str) -> Result<Settings, toml::de::Error> {
        let file: File = toml::from_str(text)?;
        let mut s = Settings::default();
        s.lay(&file);
        Ok(s)
    }

    fn lay(&mut self, f: &File) {
        // A file may hold anything a player types, `nan` and `inf` included.
        let num = |to: &mut f32, from: Option<f32>, least: f32, most: f32| {
            if let Some(v) = from.filter(|v| v.is_finite()) {
                *to = v.clamp(least, most);
            }
        };
        let on = |to: &mut bool, from: Option<bool>| *to = from.unwrap_or(*to);
        on(&mut self.enabled, f.enabled);
        on(&mut self.invert_y, f.invert_y);
        on(&mut self.auto_target, f.auto_target);
        num(&mut self.dead_zone[0], f.dead_zone_left, 0.0, 0.9);
        num(&mut self.dead_zone[1], f.dead_zone_right, 0.0, 0.9);
        num(&mut self.trigger_point, f.trigger_point, 0.05, 0.95);
        num(&mut self.walk_below, f.walk_below, 0.0, 1.0);
        num(&mut self.turn_curve, f.turn_curve, 0.2, 5.0);
        num(&mut self.aim_speed, f.aim_speed, 1.0, 100.0);
        num(&mut self.cursor_speed, f.cursor_speed, 0.1, 10.0);
        num(&mut self.cursor_slow, f.cursor_slow, 0.1, 1.0);
        num(&mut self.scroll_speed, f.scroll_speed, 1.0, 100.0);
        num(&mut self.cone.range, f.target_range, 1.0, openstar_lua::targeting::TAB_RANGE);
        let mut degrees = [self.turn_speed.x, self.turn_speed.y, self.cone.half_angle * 2.0].map(f32::to_degrees);
        num(&mut degrees[0], f.turn_speed.map(|t| t[0]), 10.0, 1000.0);
        num(&mut degrees[1], f.turn_speed.map(|t| t[1]), 10.0, 1000.0);
        num(&mut degrees[2], f.target_cone, 10.0, 360.0);
        let [x, y, cone] = degrees.map(f32::to_radians);
        (self.turn_speed, self.cone.half_angle) = (Vec2::new(x, y), cone / 2.0);
        if let Some(name) = &f.glyphs {
            self.glyphs = Family::parse(name);
            if self.glyphs.is_none() && !name.trim().eq_ignore_ascii_case("auto") {
                log::warn!("{FILE}: glyphs: {name:?} is none of auto, xbox, playstation and steamdeck");
            }
        }
        if let Some(name) = &f.crosshair_target {
            match CrosshairTarget::ALL.iter().find(|c| c.name().eq_ignore_ascii_case(name.trim())) {
                Some(c) => self.crosshair_target = *c,
                None => log::warn!("{FILE}: crosshair_target: {name:?} is none of off, button and auto"),
            }
        }
        // An action the file names is where the file has it, and no default keeps a button the file gives away.
        self.bindings.retain(|_, action| !f.bindings.keys().any(|a| a.eq_ignore_ascii_case(action)));
        let mut given: HashMap<Chord, &str> = HashMap::new();
        for (action, text) in f.bindings.iter().filter(|(_, text)| !text.trim().is_empty()) {
            let Some(chord) = Chord::parse(text) else {
                log::warn!("{FILE}: {action}: no button {text:?}");
                continue;
            };
            if let Some(first) = given.insert(chord, action) {
                log::warn!("{FILE}: {text} is bound to both {first} and {action}; {action} has it");
            }
            self.bindings.insert(chord, action.clone());
        }
    }

    /// The values of `openstar_lua::controller::SETTINGS`, in its order.
    fn values(&self) -> Vec<Setting> {
        let num = |v: f32| Setting::Number(tidy(v));
        let on = Setting::Bool;
        let glyphs = self.glyphs.map_or("auto", Family::name);
        vec![
            on(self.enabled),
            Setting::Text(glyphs.into()),
            num(self.dead_zone[0]),
            num(self.dead_zone[1]),
            num(self.trigger_point),
            num(self.walk_below),
            num(self.turn_speed.x.to_degrees()),
            num(self.turn_speed.y.to_degrees()),
            num(self.turn_curve),
            on(self.invert_y),
            num(self.aim_speed),
            num(self.cursor_speed),
            num(self.cursor_slow),
            num(self.scroll_speed),
            num(self.cone.half_angle.to_degrees() * 2.0),
            num(self.cone.range),
            on(self.auto_target),
            Setting::Text(self.crosshair_target.name().into()),
        ]
    }

    /// The bound actions' buttons, as the characters for a text and as sprites, and the D-pad's for Stun Breakout, which it
    /// does whatever else is on it.
    fn labels(&self, family: Family) -> PadLabels {
        let of = |(chord, action): (&Chord, &String)| {
            let buttons = chord.layer.then_some(LAYER).into_iter().chain([chord.button]);
            let (text, sprites): (String, Vec<_>) = buttons.map(|b| (family.symbol(b), family.sprite(button_name(b)))).unzip();
            (action.to_lowercase(), PadLabel { text, sprites: sprites.into() })
        };
        let breakout = WAYS.map(|button| (Chord { layer: false, button }, breakout_of(button).unwrap_or_default().to_owned()));
        // The player's own binding of one comes later and is the one shown.
        breakout.iter().map(|(c, a)| (c, a)).chain(&self.bindings).map(of).collect()
    }

    /// The action of `button`, with the layer held or not. A button with nothing on it does there what it does alone.
    fn action(&self, button: Button, layer: bool) -> Option<&str> {
        let find = |layer| self.bindings.get(&Chord { layer, button }).map(String::as_str);
        find(layer).or_else(|| find(false))
    }
}

/// A stick past its dead zone: the same way, from 0 at the zone's edge to 1 at the rim.
fn shaped(stick: Vec2, dead_zone: f32) -> Vec2 {
    let tilt = stick.length();
    if !tilt.is_finite() || tilt <= dead_zone {
        return Vec2::ZERO;
    }
    stick / tilt * ((tilt - dead_zone) / (1.0 - dead_zone)).min(1.0)
}

/// What a device holds: its buttons by [`Button`]'s bit, the triggers' pull apart, and the sticks (right and up positive).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Held {
    buttons: u16,
    triggers: [f32; 2],
    left: Vec2,
    right: Vec2,
    /// A script's: the keyboard is used.
    keyboard: bool,
}

fn bit(button: Button) -> u16 {
    1 << button as u16
}

/// What the sticks ask of the world this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sticks {
    /// Whether the controller is the active device.
    pub active: bool,
    /// The way to go: `x` right, `y` forward, of length 1, or zero.
    pub go: Vec2,
    /// The stick is tilted so little that the figure walks.
    pub walk: bool,
    /// The turn (radians a second): `x` up, `y` left.
    pub turn: Vec2,
    /// The right stick as it is tilted (`x` right, `y` up), which moves the ground circle while one is armed.
    pub aim: Vec2,
    /// How fast it does at full tilt (m/s).
    pub aim_speed: f32,
}

/// A button's press or release, as the action it is bound to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Press {
    pub button: Button,
    pub action: String,
    pub down: bool,
}

/// A frame of the controller.
#[derive(Debug, Clone, Default)]
pub struct Frame {
    /// At rest in cursor mode.
    pub sticks: Sticks,
    pub presses: Vec<Press>,
    /// Cursor mode's sticks: the cursor's way (the window's height a second, right and down) and the wheel's (notches a
    /// second, up).
    pub cursor: Vec2,
    pub wheel: f32,
    /// Whether anything of it is held.
    pub touched: bool,
}

/// The buttons' state between frames, and what it makes of a device's.
#[derive(Debug, Default)]
struct Mapper {
    was: u16,
    /// The action each button down has pressed, which its release ends whatever the layer does meanwhile.
    pressed: Vec<(Button, String)>,
    /// The Stun Breakout direction held, on the D-pad or the left stick.
    breakout: Option<Button>,
    /// Its prompt is up: the D-pad does nothing else.
    breakout_asked: bool,
    /// The button that began the sprint, which goes on until the stick is let go.
    sprint: Option<Button>,
}

const SPRINT: &str = "SprintModifier";

impl Mapper {
    /// `cursor`: cursor mode is on, where A, B and X are the mouse's buttons and Escape, and the sticks the cursor's and the
    /// wheel's.
    fn frame(&mut self, held: Held, s: &Settings, cursor: bool) -> Frame {
        let now = self.down(held, s);
        let layer = now & bit(LAYER) != 0;
        let (went_down, went_up) = (now & !self.was, self.was & !now);
        self.was = now;
        let mut presses = Vec::new();
        self.break_out(now, if cursor { Vec2::ZERO } else { held.left }, &mut presses);
        for (button, ..) in BUTTONS {
            if went_up & bit(button) != 0 {
                while let Some(i) = self.pressed.iter().position(|p| p.0 == button) {
                    let action = self.pressed.remove(i).1;
                    // The sprint is let go with the stick, below.
                    if !action.eq_ignore_ascii_case(SPRINT) {
                        presses.push(Press { button, action, down: false });
                    }
                }
            }
            if went_down & bit(button) != 0 && !(self.breakout_asked && WAYS.contains(&button)) {
                let own = cursor_action(button).filter(|_| cursor && !layer);
                let action = own.or_else(|| s.action(button, layer)).map(str::to_owned);
                if let Some(action) = action {
                    let sprint = action.eq_ignore_ascii_case(SPRINT);
                    if !(sprint && self.sprint.is_some()) {
                        presses.push(Press { button, action: action.clone(), down: true });
                    }
                    if sprint {
                        self.sprint = self.sprint.or(Some(button));
                    }
                    self.pressed.push((button, action));
                }
            }
        }
        let [left, right] = [(held.left, s.dead_zone[0]), (held.right, s.dead_zone[1])].map(|(v, d)| shaped(v, d));
        let (go, aim) = if cursor { (Vec2::ZERO, Vec2::ZERO) } else { (left, right) };
        if let Some(button) = self.sprint.filter(|&b| go == Vec2::ZERO && now & bit(b) == 0) {
            self.sprint = None;
            presses.push(Press { button, action: SPRINT.into(), down: false });
        }
        let curved = |v: Vec2| v.normalize_or_zero() * v.length().powf(s.turn_curve);
        let rate = curved(aim) * s.turn_speed;
        let sticks = Sticks {
            active: false,
            go: go.normalize_or_zero(),
            walk: go != Vec2::ZERO && go.length() < s.walk_below,
            turn: Vec2::new(if s.invert_y { -rate.y } else { rate.y }, -rate.x),
            aim,
            aim_speed: s.aim_speed,
        };
        let (way, wheel) = if cursor { (curved(left), curved(right).y) } else { (Vec2::ZERO, 0.0) };
        Frame {
            sticks,
            presses,
            cursor: Vec2::new(way.x, -way.y) * s.cursor_speed,
            wheel: wheel * s.scroll_speed,
            touched: false,
        }
    }

    /// The buttons that are down, the triggers among them by their pull.
    fn down(&self, held: Held, s: &Settings) -> u16 {
        let mut now = held.buttons & !(bit(Button::LT) | bit(Button::RT));
        for (pull, button) in held.triggers.into_iter().zip([Button::LT, Button::RT]) {
            // Let go a little below where it was pressed, so a finger at rest there does not press it again and again.
            let point = if self.was & bit(button) != 0 { s.trigger_point * 0.8 } else { s.trigger_point };
            if pull >= point {
                now |= bit(button);
            }
        }
        now
    }

    /// The Stun Breakout key held: the D-pad's, or else the left stick's. Only one at a time, as another beside the one
    /// asked for makes a miss of it (`spec/rules/stun-breakout.md`), and the thumb may still be on the stick from running.
    fn break_out(&mut self, now: u16, stick: Vec2, presses: &mut Vec<Press>) {
        let down = |b: &Button| now & bit(*b) != 0;
        let way = if stick.x.abs() > stick.y.abs() {
            if stick.x > 0.0 { Button::Right } else { Button::Left }
        } else if stick.y > 0.0 {
            Button::Up
        } else {
            Button::Down
        };
        let point = if self.breakout == Some(way) { FLICK.1 } else { FLICK.0 };
        let flick = (stick.abs().max_element() > point).then_some(way);
        let next = self.breakout.filter(down).or_else(|| WAYS.into_iter().find(down)).or(flick);
        if next != self.breakout {
            // Each with its own button, by which the release finds its press.
            let press = |b: Button, down| breakout_of(b).map(|a| Press { button: b, action: a.into(), down });
            presses.extend(self.breakout.and_then(|b| press(b, false)));
            presses.extend(next.and_then(|b| press(b, true)));
            self.breakout = next;
        }
    }

    /// Whether the device has anything a player does: what makes it the active one.
    fn touched(&self, held: Held, s: &Settings) -> bool {
        let pulled = held.triggers.iter().any(|&t| t >= s.trigger_point);
        let [left, right] = [(held.left, s.dead_zone[0]), (held.right, s.dead_zone[1])].map(|(v, d)| shaped(v, d));
        held.buttons != 0 || pulled || left != Vec2::ZERO || right != Vec2::ZERO
    }
}

/// The D-pad.
const WAYS: [Button; 4] = [Button::Up, Button::Down, Button::Left, Button::Right];

/// The Stun Breakout action (200 to 203) of a direction.
fn breakout_of(button: Button) -> Option<&'static str> {
    Some(match button {
        Button::Up => "StunBreakoutUp",
        Button::Down => "StunBreakoutDown",
        Button::Left => "StunBreakoutLeft",
        Button::Right => "StunBreakoutRight",
        _ => return None,
    })
}

/// `OPENSTAR_PAD`: what a device holds over time, in place of one (`docs/agents/debugging.md`).
#[derive(Debug)]
struct Script {
    /// From when (ms), in order.
    steps: Vec<(u64, Held)>,
    /// It begins on the login screen, not in the world.
    from_login: bool,
    began: Option<Instant>,
}

impl Script {
    /// `<ms>:<held>;...`, after `login;` to begin on the login screen, `held` being buttons and sticks (`L0,1` the left one forward) with `+` between, `keyboard`, or nothing.
    fn parse(text: &str) -> Option<Script> {
        let mut steps = Vec::new();
        let later = text.trim_start().strip_prefix("login;");
        for step in later.unwrap_or(text).split(';').map(str::trim).filter(|s| !s.is_empty()) {
            let (at, what) = step.split_once(':')?;
            let mut held = Held::default();
            for word in what.split('+').map(str::trim).filter(|w| !w.is_empty()) {
                if word.eq_ignore_ascii_case("keyboard") {
                    held.keyboard = true;
                    continue;
                }
                if let Some(b) = BUTTONS.iter().find(|b| b.1.eq_ignore_ascii_case(word)) {
                    match b.0 {
                        Button::LT => held.triggers[0] = 1.0,
                        Button::RT => held.triggers[1] = 1.0,
                        b => held.buttons |= bit(b),
                    }
                    continue;
                }
                let (x, y) = word.get(1..)?.split_once(',')?;
                let stick = Vec2::new(x.parse().ok()?, y.parse().ok()?);
                match word.get(..1)? {
                    "L" | "l" => held.left = stick,
                    "R" | "r" => held.right = stick,
                    _ => return None,
                }
            }
            steps.push((at.trim().parse().ok()?, held));
        }
        steps.sort_by_key(|s| s.0);
        Some(Script { steps, from_login: later.is_some(), began: None })
    }

    fn held(&mut self) -> Held {
        let ms = self.began.get_or_insert_with(Instant::now).elapsed().as_millis() as u64;
        self.steps.iter().rev().find(|s| s.0 <= ms).map(|s| s.1).unwrap_or_default()
    }
}

pub struct Controller {
    pub settings: Settings,
    path: Option<PathBuf>,
    /// The settings file's time as last read, and when it was last looked at.
    read: Option<SystemTime>,
    looked: Instant,
    device: Option<Gilrs>,
    /// The pad last touched.
    pad: Option<GamepadId>,
    script: Option<Script>,
    mapper: Mapper,
    active: bool,
    /// When it was last touched.
    touched: Option<Instant>,
    /// The settings file's text that the settings are from, and whether the file now has one that cannot be read.
    text: String,
    broken: bool,
    /// An addon's wait for a button, when it gives up, and what the last one came to.
    capture: Option<(Capture, Instant)>,
    captured: Option<Option<String>>,
    /// What the addons were last told; `None` after a change of the settings.
    state: Option<Arc<ControllerState>>,
    /// The labels last made, and for which family.
    labels: Option<(Family, Arc<PadLabels>)>,
}

impl Controller {
    pub fn new() -> Controller {
        let script = std::env::var("OPENSTAR_PAD").ok().filter(|s| !s.is_empty()).and_then(|text| {
            let script = Script::parse(&text);
            if script.is_none() {
                log::warn!("OPENSTAR_PAD: cannot read {text:?}");
            }
            script
        });
        let mut c = Controller {
            settings: Settings::default(),
            path: crate::user_data::user_dir().map(|d| d.join(FILE)),
            read: None,
            looked: Instant::now(),
            device: None,
            pad: None,
            script,
            mapper: Mapper::default(),
            active: false,
            touched: None,
            text: DEFAULT_FILE.into(),
            broken: false,
            capture: None,
            captured: None,
            state: None,
            labels: None,
        };
        c.read_settings();
        c.open();
        c
    }

    /// Opens the system's controllers, unless they are turned off or a script stands in for one.
    fn open(&mut self) {
        if !self.settings.enabled {
            self.device = None;
        } else if self.device.is_none() && self.script.is_none() {
            // Our own dead zones, and the sticks as they are.
            self.device = match GilrsBuilder::new().with_default_filters(false).build() {
                Ok(g) => Some(g),
                Err(e) => {
                    log::warn!("no controllers: {e}");
                    None
                }
            };
        }
    }

    fn read_settings(&mut self) {
        self.looked = Instant::now();
        let Some(path) = &self.path else { return };
        let changed = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        if changed == self.read {
            return;
        }
        self.read = changed;
        (self.labels, self.state) = (None, None);
        let mut text = std::fs::read_to_string(path).unwrap_or_else(|_| DEFAULT_FILE.into());
        let mut old = false;
        for (brought_over, what) in [
            (layer_moved as fn(&str) -> Option<String>, "LB is the layer now, and LT a button like the others"),
            (menu_moved, "the Menu button opens the main menu now"),
        ] {
            if let Some(new) = brought_over(&text) {
                log::info!("{}: {what}", path.display());
                (text, old) = (new, true);
            }
        }
        if old && !crate::user_data::saving_off() {
            if let Err(e) = write_new(path, &text) {
                log::warn!("{}: {e}", path.display());
            }
            self.read = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        }
        let settings = Settings::parse(&text);
        self.broken = settings.is_err();
        self.settings = match settings {
            Ok(s) => s,
            // What was in effect stays, so a slip while the game runs does not take the controller away.
            Err(e) => return log::warn!("{}: {e}", path.display()),
        };
        self.text = text;
        log::info!("controller settings read from {}", path.display());
    }

    /// The first use of a controller leaves the settings file for the player to edit.
    fn write_settings(&mut self) {
        let Some(path) = self.path.as_deref().filter(|p| !p.exists() && !crate::user_data::saving_off()) else { return };
        match write_new(path, DEFAULT_FILE) {
            Ok(()) => log::info!("controller settings written to {}", path.display()),
            Err(e) => log::warn!("{}: {e}", path.display()),
        }
        self.read = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    }

    /// What an addon asked for (`OpenstarControllerLib`): a change goes into effect and into the settings file.
    pub fn asked(&mut self, request: ControllerRequest) {
        if let ControllerRequest::Capture(on) = request {
            let waits = self.capture.is_some();
            self.capture = (on || waits).then(|| (Capture::Release(!on), Instant::now() + CAPTURE_WAITS));
            return;
        }
        // The player's own change of a moment ago first.
        self.read_settings();
        if self.broken && request != ControllerRequest::Reset {
            return log::warn!("{FILE} cannot be read, so it is not changed: {request:?}");
        }
        let text = match edited(&self.text, &self.settings, &request) {
            Ok(text) => text,
            Err(e) => return log::warn!("{FILE}: {e}"),
        };
        match Settings::parse(&text) {
            Ok(s) => self.settings = s,
            Err(e) => return log::warn!("{FILE}: {request:?}: {e}"),
        }
        (self.text, self.labels, self.state) = (text, None, None);
        let Some(path) = self.path.as_deref().filter(|_| !crate::user_data::saving_off()) else { return };
        match write_new(path, &self.text) {
            Ok(()) => self.broken = false,
            Err(e) => log::warn!("{}: {e}", path.display()),
        }
        self.read = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    }

    /// What a wait for a button came to, once: the buttons, or none when it gave up.
    pub fn take_captured(&mut self) -> Option<Option<String>> {
        self.captured.take()
    }

    /// What `OpenstarControllerLib` tells the addons. The same `Arc` until that changes.
    pub fn state(&mut self) -> Arc<ControllerState> {
        let family = self.settings.glyphs.unwrap_or_else(|| self.family()).name();
        let connected = self.script.is_some() || self.device.as_ref().is_some_and(|g| g.gamepads().next().is_some());
        if let Some(s) = self.state.as_ref().filter(|s| (s.family, s.active, s.connected) == (family, self.active, connected)) {
            return Arc::clone(s);
        }
        let mut bindings: Vec<_> = self.settings.bindings.iter().map(|(c, action)| (action.clone(), c.text())).collect();
        bindings.sort();
        let (settings, defaults) = (self.settings.values(), Settings::default().values());
        let state = Arc::new(ControllerState { settings, defaults, bindings, family, active: self.active, connected });
        self.state = Some(Arc::clone(&state));
        state
    }

    /// The buttons while an addon waits for one, which are then held by nobody else.
    fn capture(&mut self, held: Held) -> Held {
        let Some((capture, until)) = self.capture else { return held };
        let (next, pressed) = capture.step(self.mapper.down(held, &self.settings));
        self.capture = next.map(|c| (c, until));
        if let Some(chord) = pressed {
            self.captured = Some(Some(chord.text()));
        } else if next.is_some_and(|c| c != Capture::Release(true)) && Instant::now() >= until {
            (self.capture, self.captured) = (Some((Capture::Release(true), until)), Some(None));
        }
        Held::default()
    }

    /// Whether the controller was used last, not the keyboard or the mouse.
    pub fn active(&self) -> bool {
        self.active
    }

    /// The buttons to show in place of keys while the controller is the active device. The same `Arc` until that changes.
    pub fn labels(&mut self) -> Option<Arc<PadLabels>> {
        if !self.active {
            return None;
        }
        let family = self.settings.glyphs.unwrap_or_else(|| self.family());
        if self.labels.as_ref().is_none_or(|l| l.0 != family) {
            log::debug!(target: "input", "buttons of {family:?}");
            self.labels = Some((family, Arc::new(self.settings.labels(family))));
        }
        self.labels.as_ref().map(|l| Arc::clone(&l.1))
    }

    fn family(&self) -> Family {
        let pad = self.pad.zip(self.device.as_ref()).and_then(|(id, g)| g.connected_gamepad(id));
        // Steam sets it for the games it starts on a Deck.
        let on_deck = std::env::var_os("SteamDeck").is_some_and(|v| v == "1");
        Family::of(pad.and_then(|p| p.vendor_id()), pad.and_then(|p| p.product_id()), on_deck)
    }

    /// A key, a button of the mouse or its movement (counts): the keyboard and mouse are the active device.
    pub fn others_used(&mut self, moved: Option<(f64, f64)>) {
        let in_use = || self.touched.is_some_and(|t| t.elapsed() < STAYS);
        if self.active && !self.scripted() && moved.is_none_or(|(x, y)| x.hypot(y) >= MOUSE_WAKES && !in_use()) {
            log::debug!(target: "input", "keyboard and mouse");
            self.active = false;
        }
    }

    /// This frame's sticks and presses. `hears` is false where the game is not to hear it: everything is let go. `world`: a
    /// world is in. `cursor`: cursor mode is on. `breakout`: a Stun Breakout prompt is up.
    pub fn poll(&mut self, hears: bool, world: bool, cursor: bool, breakout: bool) -> Frame {
        if self.looked.elapsed() >= LOOK_AGAIN {
            self.read_settings();
            self.open();
        }
        let held = self.read_device();
        let held = match &mut self.script {
            Some(script) if hears && (world || script.from_login || script.began.is_some()) => script.held(),
            _ => held,
        };
        if held.keyboard {
            self.active = false;
        }
        let used = hears && self.settings.enabled;
        let held = if used { held } else { Held::default() };
        let touched = used && self.mapper.touched(held, &self.settings);
        if touched {
            self.touched = Some(Instant::now());
        }
        if touched && !self.active {
            log::debug!(target: "input", "controller");
            self.active = true;
            self.write_settings();
        }
        let held = self.capture(held);
        self.mapper.breakout_asked = breakout;
        let mut frame = self.mapper.frame(held, &self.settings, cursor);
        frame.sticks.active = self.active;
        frame.touched = touched;
        frame
    }

    fn read_device(&mut self) -> Held {
        let Some(g) = &mut self.device else { return Held::default() };
        while let Some(e) = g.next_event() {
            match e.event {
                gilrs::EventType::Connected => log::info!("controller connected: {}", g.gamepad(e.id).name()),
                gilrs::EventType::Disconnected => {
                    log::info!("controller gone: {}", g.gamepad(e.id).name());
                    if self.pad == Some(e.id) {
                        self.pad = None;
                    }
                    continue;
                }
                _ => {}
            }
            // A second pad takes over by its buttons, not by a stick that is never quite still.
            if self.pad.is_none() || matches!(e.event, gilrs::EventType::ButtonPressed(..)) {
                self.pad = Some(e.id);
            }
        }
        let Some(pad) = self.pad.and_then(|id| g.connected_gamepad(id)) else { return Held::default() };
        let pull = |b| pad.button_data(b).map_or(0.0, |d| d.value());
        let mut buttons = dpad(Vec2::new(pad.value(Axis::DPadX), pad.value(Axis::DPadY)));
        for (button, _, theirs) in BUTTONS {
            if pad.is_pressed(theirs) {
                buttons |= bit(button);
            }
        }
        Held {
            // The triggers count by their pull.
            buttons: buttons & !(bit(Button::LT) | bit(Button::RT)),
            triggers: [pull(gilrs::Button::LeftTrigger2), pull(gilrs::Button::RightTrigger2)],
            left: Vec2::new(pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY)),
            right: Vec2::new(pad.value(Axis::RightStickX), pad.value(Axis::RightStickY)),
            keyboard: false,
        }
    }

    /// Whether a script plays the controller, which then needs no focus.
    pub fn scripted(&self) -> bool {
        self.script.is_some()
    }
}

/// The D-pad's buttons of one that is two axes (right and up positive), as most pads, Steam's among them, have it on Linux.
fn dpad(at: Vec2) -> u16 {
    let ways = [(at.x > 0.5, Button::Right), (at.x < -0.5, Button::Left), (at.y > 0.5, Button::Up), (at.y < -0.5, Button::Down)];
    ways.into_iter().filter(|w| w.0).map(|w| bit(w.1)).sum()
}

/// An addon waiting for a button to be pressed (`OpenstarControllerLib.StartCapture`). Until it ends nothing else hears them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Capture {
    /// The button that began it, or that ended it (`true`), is to be let go first.
    Release(bool),
    Armed,
}

impl Capture {
    /// What comes of the buttons `now` down: the next state, and what was pressed.
    fn step(self, now: u16) -> (Option<Capture>, Option<Chord>) {
        let layer = now & bit(LAYER) != 0;
        let pressed = BUTTONS.iter().map(|b| b.0).find(|&b| b != LAYER && now & bit(b) != 0);
        match (self, pressed) {
            (Capture::Release(over), None) if now == 0 => ((!over).then_some(Capture::Armed), None),
            (Capture::Armed, Some(button)) => (Some(Capture::Release(true)), Some(Chord { layer, button })),
            _ => (Some(self), None),
        }
    }
}

/// Sets `key` in `table`, as it is spelled there and with the comments beside it.
fn put(table: &mut toml_edit::Table, key: &str, mut value: toml_edit::Value) {
    let key = table.iter().map(|(k, _)| k).find(|k| k.eq_ignore_ascii_case(key)).unwrap_or(key).to_owned();
    if let Some(old) = table.get(&key).and_then(|i| i.as_value()) {
        *value.decor_mut() = old.decor().clone();
    }
    table.insert(&key, toml_edit::Item::Value(value));
}

/// The text of a settings file with `request` done to it. `now` are the settings it gives. What else the file holds stays,
/// comments included.
fn edited(text: &str, now: &Settings, request: &ControllerRequest) -> Result<String, toml_edit::TomlError> {
    let mut doc: toml_edit::DocumentMut = text.parse()?;
    match request {
        ControllerRequest::Set(name, value) => {
            let value = match value {
                Setting::Bool(b) => (*b).into(),
                Setting::Number(n) => ((n * 1e4).round() / 1e4).into(),
                Setting::Text(s) => s.as_str().into(),
            };
            let axis = ["turn_speed_x", "turn_speed_y"].iter().position(|n| n == name);
            let Some(axis) = axis else {
                put(&mut doc, name, value);
                return Ok(doc.to_string());
            };
            let mut both = [now.turn_speed.x, now.turn_speed.y].map(|v| tidy(v.to_degrees()));
            both[axis] = value.as_float().unwrap_or(both[axis]);
            put(&mut doc, "turn_speed", toml_edit::Array::from_iter(both).into());
        }
        ControllerRequest::Bind(action, buttons) => {
            let bindings = doc.entry("bindings").or_insert_with(toml_edit::table);
            let Some(bindings) = bindings.as_table_mut() else { return Ok(doc.to_string()) };
            let chord = buttons.as_deref().and_then(Chord::parse);
            // No two actions have the same buttons: the one that had them is left without.
            for (_, had) in now.bindings.iter().filter(|(c, had)| Some(**c) == chord && !had.eq_ignore_ascii_case(action)) {
                put(bindings, had, "".into());
            }
            put(bindings, action, buttons.as_deref().unwrap_or_default().into());
        }
        ControllerRequest::Reset => return Ok(DEFAULT_FILE.into()),
        ControllerRequest::Capture(_) => {}
    }
    Ok(doc.to_string())
}

/// The buttons of the eight abilities in the file that was written when LT was the layer, with LB in its place.
const FIRST_ABILITIES: [&str; 8] = ["RT", "RB", "LT", "Y", "LB+RT", "LB+RB", "LB+LT", "LB+Y"];

/// The same in the file written now.
const ABILITIES: [&str; 8] = ["LT", "RT", "RB", "Y", "LB+LT", "LB+RT", "LB+RB", "LB+Y"];

/// A settings file from when LT was the layer, with LT and LB changing places in its bindings; `None` for any other. Such a
/// file has a binding with LT held, or one of LB alone, neither of which there is now. Where the eight abilities had the
/// buttons they came with, they get the ones they come with now.
fn layer_moved(text: &str) -> Option<String> {
    let old = |b: &str| b.split_once('+').map_or(b, |(with, _)| with).trim().to_ascii_uppercase();
    let swapped = |b: &str| {
        let swap = |name: &str| match name.trim().to_ascii_uppercase().as_str() {
            "LT" => "LB".to_owned(),
            "LB" => "LT".to_owned(),
            _ => name.trim().to_owned(),
        };
        b.split('+').map(swap).collect::<Vec<_>>().join("+")
    };
    let mut doc: toml_edit::DocumentMut = text.parse().ok()?;
    let bindings = doc.get_mut("bindings")?.as_table_mut()?;
    let values = || bindings.iter().filter_map(|(_, v)| v.as_str());
    let (held, alone) = (|name| values().any(|b| b.contains('+') && old(b) == name), |name| values().any(|b| !b.contains('+') && old(b) == name));
    if held("LB") || alone("LT") || !(held("LT") || alone("LB")) {
        return None;
    }
    for (_, item) in bindings.iter_mut() {
        let Some(value) = item.as_value_mut() else { continue };
        let Some(new) = value.as_str().map(swapped) else { continue };
        let decor = value.decor().clone();
        *value = new.into();
        *value.decor_mut() = decor;
    }
    let ability = |i: usize| format!("LimitedActionSet{}", i + 1);
    if (0..8).all(|i| bindings.get(&ability(i)).and_then(|v| v.as_str()) == Some(FIRST_ABILITIES[i])) {
        for (i, buttons) in ABILITIES.iter().enumerate() {
            put(bindings, &ability(i), (*buttons).into());
        }
    }
    // What the file says of it, as it was written.
    let said = "# Action = button. Buttons: A B X Y LB RB RT L3 R3 View Menu Up Down Left Right, each also with \"LT+\" before it.";
    let says = "# Action = button. Buttons: A B X Y RB LT RT L3 R3 View Menu Up Down Left Right, each also with \"LB+\" before it.";
    Some(doc.to_string().replace(said, says))
}

/// A settings file from before there was a main menu, with the Menu button on that instead of Escape, which it had; `None` for
/// any other. A file since then names [`MAIN_MENU`], also when no button has it.
fn menu_moved(text: &str) -> Option<String> {
    let mut doc: toml_edit::DocumentMut = text.parse().ok()?;
    let bindings = doc.get_mut("bindings")?.as_table_mut()?;
    let menu = |v: &toml_edit::Item| v.as_str().and_then(Chord::parse) == Some(Chord { layer: false, button: Button::Menu });
    let escape = bindings.iter().any(|(action, v)| action.eq_ignore_ascii_case("Escape") && menu(v));
    if !escape || bindings.iter().any(|(action, _)| action.eq_ignore_ascii_case(MAIN_MENU)) {
        return None;
    }
    put(bindings, "Escape", "".into());
    put(bindings, MAIN_MENU, "Menu".into());
    Some(doc.to_string())
}

/// A setting as a player would write it: what an `f32` makes of it has more places.
fn tidy(v: f32) -> f64 {
    (f64::from(v) * 1e3).round() / 1e3
}

/// Cursor mode in the world, and the cursor it moves.
#[derive(Debug, Default)]
pub struct Cursor {
    pub on: bool,
    /// Whether a window wanted the mouse last frame.
    wanted: bool,
    /// Where the stick has it (the window's pixels), finer than the window reports it.
    at: Option<(f64, f64)>,
    /// The part of a wheel's notch not turned yet.
    wheel: f32,
    /// The direction held on the D-pad, and the seconds to its next step.
    step: Option<(Way, f32)>,
}

impl Cursor {
    /// A window that wants the mouse turns the mode on when it comes, and off when the last one goes. In between the player
    /// has the say.
    pub fn follow(&mut self, wanted: bool) {
        if wanted != self.wanted {
            (self.on, self.wanted) = (wanted, wanted);
        }
    }

    /// Where the cursor goes, `step` pixels on from where it is (`now`, `None` outside the window) in a window of `size`;
    /// `None` when it stays.
    pub fn go(&mut self, now: Option<(f64, f64)>, step: Vec2, size: (f64, f64)) -> Option<(f64, f64)> {
        // The window has it at whole pixels; the mouse may have moved it since.
        let near = |a: &(f64, f64)| now.is_some_and(|n| (a.0 - n.0).abs() <= 1.0 && (a.1 - n.1).abs() <= 1.0);
        let from = self.at.filter(near).or(now).unwrap_or((size.0 / 2.0, size.1 / 2.0));
        let within = |v: f64, size: f64| v.clamp(0.0, (size - 1.0).max(0.0));
        let to = (within(from.0 + step.x as f64, size.0), within(from.1 + step.y as f64, size.1));
        self.at = Some(to);
        (now != Some(to) && (step != Vec2::ZERO || now.is_none())).then_some(to)
    }

    /// Put where a step took it.
    pub fn put(&mut self, to: (f64, f64)) {
        self.at = Some(to);
    }

    /// A direction of the D-pad went down or up. The last one down counts.
    pub fn hold(&mut self, way: Way, down: bool) {
        if down {
            self.step = Some((way, 0.0));
        } else if self.step.is_some_and(|(held, _)| held == way) {
            self.step = None;
        }
    }

    /// The step due after `dt` more seconds: at once, and again and again while the direction is held.
    pub fn step(&mut self, dt: f32) -> Option<Way> {
        let (way, left) = self.step.as_mut()?;
        let first = *left == 0.0;
        *left -= dt;
        if !first && *left > 0.0 {
            return None;
        }
        // What a frame was late by counts for the next one.
        *left = if first { STEP_AGAIN.0 } else { (*left + STEP_AGAIN.1).max(0.001) };
        Some(*way)
    }

    /// The whole notches the wheel has turned, `by` more of them.
    pub fn turn(&mut self, by: f32) -> i32 {
        // Let go, it starts anew.
        self.wheel = if by == 0.0 { 0.0 } else { self.wheel + by };
        let whole = self.wheel.trunc();
        self.wheel -= whole;
        whole as i32
    }
}

fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(text: &str) -> Held {
        Script::parse(&format!("0:{text}")).unwrap().steps[0].1
    }

    fn told(m: &mut Mapper, s: &Settings, text: &str) -> Vec<String> {
        let sign = |down| if down { '+' } else { '-' };
        m.frame(held(text), s, false).presses.iter().map(|p| format!("{}{}", sign(p.down), p.action)).collect()
    }

    #[test]
    fn in_cursor_mode_the_pad_is_a_mouse() {
        let (s, mut m) = (Settings::default(), Mapper::default());
        let mut told = |text: &str, cursor| {
            let f = m.frame(held(text), &s, cursor);
            (f.presses.iter().map(|p| (p.action.clone(), p.down)).collect::<Vec<_>>(), f)
        };
        let press = |a: &str, down| (a.to_owned(), down);
        // Interact opens a window, and its release is still Interact's.
        assert_eq!(told("X", false).0, [press("Interact", true)]);
        assert_eq!(told("", true).0, [press("Interact", false)]);
        assert_eq!(told("A", true).0, [press(CURSOR_LEFT, true)]);
        // The click closes the window.
        assert_eq!(told("", false).0, [press(CURSOR_LEFT, false)]);
        assert_eq!(told("B", true).0, [press("Escape", true)]);
        let (presses, f) = told("LB+X+L1,0+R0,1", true);
        assert_eq!(presses, [press("Escape", false), press("CastInnateAbility", true)], "the layer stays, and no breakout");
        assert_eq!((f.sticks.go, f.sticks.turn), (Vec2::ZERO, Vec2::ZERO));
        assert!((f.cursor - Vec2::new(s.cursor_speed, 0.0)).length() < 1e-4 && (f.wheel - s.scroll_speed).abs() < 1e-3);
        // Up on the stick is up on the screen.
        assert!(told("L0,1", true).1.cursor.y < 0.0);
    }

    #[test]
    fn the_d_pad_steps_in_cursor_mode() {
        let (s, mut m) = (Settings::default(), Mapper::default());
        let mut told = |text: &str, cursor| -> Vec<String> {
            m.frame(held(text), &s, cursor).presses.into_iter().filter(|p| p.down).map(|p| p.action).collect()
        };
        assert_eq!(told("Right", true), ["StunBreakoutRight", "CursorStepRight"]);
        assert_eq!(told("", true), [""; 0]);
        let layered = told("LB+Right", true);
        assert!(layered.iter().all(|a| cursor_step(a).is_none()), "the layer's own: {layered:?}");
        told("", false);
        assert!(told("Right", false).iter().all(|a| cursor_step(a).is_none()));
        assert_eq!(cursor_step("CursorStepUp"), Some(Way::Up));

        let mut c = Cursor::default();
        assert_eq!(c.step(0.02), None);
        c.hold(Way::Down, true);
        let steps = (0..60).filter(|_| c.step(0.02).is_some()).count();
        assert_eq!(steps, 9, "one, and after 0.35 s about nine a second");
        c.hold(Way::Left, true);
        c.hold(Way::Down, false);
        assert_eq!(c.step(0.02), Some(Way::Left));
        c.hold(Way::Left, false);
        assert_eq!(c.step(1.0), None);
    }

    #[test]
    fn a_window_brings_cursor_mode_and_takes_it() {
        let mut c = Cursor::default();
        c.follow(true);
        assert!(c.on);
        // Turned off by hand, it stays off while the window is there.
        c.on = false;
        c.follow(true);
        assert!(!c.on);
        c.follow(false);
        c.on = true;
        c.follow(false);
        assert!(c.on, "turned on by hand with no window");
    }

    #[test]
    fn the_cursor_keeps_its_fractions_and_stays_in_the_window() {
        let (mut c, size) = (Cursor::default(), (800.0, 600.0));
        assert_eq!(c.go(None, Vec2::ZERO, size), Some((400.0, 300.0)), "from outside it comes to the middle");
        let mut now = Some((400.0, 300.0));
        for _ in 0..10 {
            // The window gives whole pixels back.
            now = c.go(now, Vec2::new(0.25, 0.0), size).map(|(x, y)| (x.trunc(), y.trunc())).or(now);
        }
        assert_eq!(c.at, Some((402.5, 300.0)));
        assert_eq!(c.go(Some((10.0, 10.0)), Vec2::ZERO, size), None);
        assert_eq!(c.go(Some((10.0, 10.0)), Vec2::new(-50.0, 900.0), size), Some((0.0, 599.0)), "from where the mouse put it");
    }

    #[test]
    fn the_crosshair_targets_once_it_rests() {
        let (mut c, t) = (Crosshair::default(), Instant::now());
        let at = |ms| t + Duration::from_millis(ms);
        assert_eq!([(7, 0), (7, 100), (8, 140), (8, 200)].map(|(u, ms)| c.rests_on(u, at(ms))), [None; 4], "swept over");
        assert_eq!([(8, 300), (8, 900)].map(|(u, ms)| c.rests_on(u, at(ms))), [Some(8), None], "once");
        assert_eq!([(0, 1000), (0, 2000), (8, 2100), (8, 2300)].map(|(u, ms)| c.rests_on(u, at(ms))), [None, None, None, Some(8)]);
        // Off it for a moment it stays on it, but another takes its place at once.
        assert_eq!([(8, 2400), (0, 2500), (9, 2550)].map(|(u, ms)| c.stays_on(u, at(ms))), [8, 8, 9]);
        c.rests_on(9, at(2550));
        assert_eq!([(0, 2700), (0, 2760)].map(|(u, ms)| c.stays_on(u, at(ms))), [9, 0]);
        let s = |text: &str| Settings::parse(text).unwrap().crosshair_target;
        assert_eq!([s(""), s("crosshair_target = \"Auto\""), s("crosshair_target = \"x\"")], [CrosshairTarget::Button, CrosshairTarget::Auto, CrosshairTarget::Button]);
    }

    #[test]
    fn the_wheel_turns_by_whole_notches() {
        let mut c = Cursor::default();
        assert_eq!([0.6, 0.6, 0.9].map(|by| c.turn(by)), [0, 1, 1]);
        assert_eq!([0.0, -0.9, -0.2].map(|by| c.turn(by)), [0, 0, -1]);
    }

    #[test]
    fn a_dpad_of_two_axes_gives_buttons() {
        assert_eq!(dpad(Vec2::ZERO), 0);
        assert_eq!((dpad(Vec2::Y), dpad(-Vec2::Y)), (bit(Button::Up), bit(Button::Down)));
        assert_eq!(dpad(Vec2::new(-1.0, 1.0)), bit(Button::Left) | bit(Button::Up));
    }

    #[test]
    fn the_addons_settings_are_the_files() {
        use openstar_lua::controller::{Kind, BUTTONS as THEIRS, SETTINGS};
        let s = Settings::default();
        assert_eq!(s.values().len(), SETTINGS.len());
        for (i, (name, kind)) in SETTINGS.iter().enumerate() {
            let asked: Vec<Setting> = match kind {
                Kind::Bool => vec![Setting::Bool(true), Setting::Bool(false)],
                Kind::Number(least, most) => vec![Setting::Number(*least), Setting::Number(*most)],
                Kind::Choice(of) => of.iter().map(|c| Setting::Text((*c).into())).collect(),
            };
            for v in asked {
                let text = edited(DEFAULT_FILE, &s, &ControllerRequest::Set(name, v.clone())).unwrap();
                let mut want = s.values();
                want[i] = v;
                assert_eq!(Settings::parse(&text).unwrap().values(), want, "{name}");
                assert!(text.contains("# how fast the right stick moves a ground circle"), "the comments stay");
            }
        }
        let own: Vec<_> = BUTTONS.iter().map(|b| b.1).filter(|b| *b != "LB").collect();
        assert_eq!(own, THEIRS);
    }

    #[test]
    fn a_button_bound_anew_leaves_its_old_action() {
        let bind = |text: &str, action: &str, buttons: Option<&str>| {
            let request = ControllerRequest::Bind(action.into(), buttons.map(Into::into));
            edited(text, &Settings::parse(text).unwrap(), &request).unwrap()
        };
        let text = bind(DEFAULT_FILE, "Jump", Some("LB+Up"));
        let s = Settings::parse(&text).unwrap();
        assert_eq!(s.action(Button::Up, true), Some("Jump"));
        assert_eq!(s.action(Button::A, false), None);
        assert!(!s.bindings.values().any(|a| a == "Mount"));
        let s = Settings::parse(&bind(&text, "Jump", None)).unwrap();
        assert!(!s.bindings.values().any(|a| a == "Jump"));
        // A file that names little: the defaults' owner of the buttons is named to be left without.
        let s = Settings::parse(&bind("invert_y = true", "Jump", Some("B"))).unwrap();
        assert_eq!((s.action(Button::B, false), s.invert_y), (Some("Jump"), true));
        assert!(!s.bindings.values().any(|a| a == "DirectionalDash"));
    }

    #[test]
    fn a_file_with_lt_as_the_layer_is_brought_over() {
        let old = "# Mine.\ninvert_y = true\n[bindings]\nLimitedActionSet3 = \"LB\"\nLimitedActionSet7 = \"LT+LB\"   # big one\nMount = \"lt + Up\"\nJump = \"A\"\nEscape = \"\"\n";
        let new = layer_moved(old).unwrap();
        assert_eq!(new, "# Mine.\ninvert_y = true\n[bindings]\nLimitedActionSet3 = \"LT\"\nLimitedActionSet7 = \"LB+LT\"   # big one\nMount = \"LB+Up\"\nJump = \"A\"\nEscape = \"\"\n");
        assert_eq!(layer_moved(&new), None, "once");
        assert_eq!(layer_moved(DEFAULT_FILE), None);
        // The file a first start wrote becomes what one writes now.
        let swap = |t: &str| t.replace("LB", "@").replace("LT", "LB").replace('@', "LT");
        let mut first = DEFAULT_FILE.replace("\r\n", "\n");
        for (i, (now, then)) in ABILITIES.iter().zip(FIRST_ABILITIES).enumerate() {
            let line = |b: &str| format!("LimitedActionSet{} = \"{b}\"\n", i + 1);
            assert!(first.contains(&line(now)), "{now}");
            first = first.replace(&line(now), &line(then));
        }
        let first = swap(&first).replace("X Y RB LB RT", "X Y LB RB RT");
        assert_eq!(layer_moved(&first).unwrap(), DEFAULT_FILE.replace("\r\n", "\n"));
        assert_eq!(menu_moved(DEFAULT_FILE), None);
        // A slip in a new file does not turn it round.
        assert_eq!(layer_moved("[bindings]\nMount = \"LT+Up\"\nUsePotion = \"LB+B\""), None);
    }

    #[test]
    fn the_menu_button_goes_from_escape_to_the_main_menu_once() {
        let on_menu = |text: &str| Settings::parse(text).unwrap().action(Button::Menu, false).map(str::to_owned);
        assert_eq!(on_menu(DEFAULT_FILE).as_deref(), Some(MAIN_MENU));
        let new = menu_moved("[bindings]\nescape = \"menu\"   # mine\nJump = \"A\"\n").unwrap();
        assert_eq!(new, "[bindings]\nescape = \"\"   # mine\nJump = \"A\"\nOptions = \"Menu\"\n");
        assert_eq!((menu_moved(&new), on_menu(&new).as_deref()), (None, Some(MAIN_MENU)));
        // Who puts Escape back on it keeps it, and so does who had something else there.
        let request = ControllerRequest::Bind("Escape".into(), Some("Menu".into()));
        let back = edited(&new, &Settings::parse(&new).unwrap(), &request).unwrap();
        assert_eq!((menu_moved(&back), on_menu(&back).as_deref()), (None, Some("escape")), "as the file spells it");
        for own in ["[bindings]\nInventory = \"Menu\"\nEscape = \"LB+Menu\"", "invert_y = true", "[bindings]\nEscape = \"\""] {
            assert_eq!(menu_moved(own), None, "{own}");
        }
    }

    #[test]
    fn a_capture_takes_the_next_button_and_waits_for_its_release() {
        let (a, lb, up) = (bit(Button::A), bit(Button::LB), bit(Button::Up));
        let began = Capture::Release(false);
        assert_eq!(began.step(a), (Some(began), None), "the click that began it");
        assert_eq!(began.step(0), (Some(Capture::Armed), None));
        assert_eq!(Capture::Armed.step(lb), (Some(Capture::Armed), None), "LB alone is no binding");
        let (over, chord) = Capture::Armed.step(lb | up);
        assert_eq!((over, chord.unwrap().text().as_str()), (Some(Capture::Release(true)), "LB+Up"));
        assert_eq!(Capture::Release(true).step(lb), (Some(Capture::Release(true)), None));
        assert_eq!(Capture::Release(true).step(0), (None, None));
    }

    #[test]
    fn the_triggers_and_lb_give_the_eight_abilities() {
        let s = Settings::default();
        for (i, chord) in ABILITIES.iter().enumerate() {
            let c = Chord::parse(chord).unwrap();
            assert_eq!(s.action(c.button, c.layer), Some(format!("LimitedActionSet{}", i + 1).as_str()), "{chord}");
        }
    }

    #[test]
    fn a_button_ends_what_it_began_whatever_lb_does() {
        let (s, mut m) = (Settings::default(), Mapper::default());
        assert_eq!(told(&mut m, &s, "LB+RT"), ["+LimitedActionSet6"]);
        // LB is let go first.
        assert!(told(&mut m, &s, "RT").is_empty());
        assert_eq!(told(&mut m, &s, ""), ["-LimitedActionSet6"]);
        assert_eq!(told(&mut m, &s, "RT"), ["+LimitedActionSet2"]);
    }

    #[test]
    fn the_sprint_lasts_until_the_stick_is_let_go() {
        let (s, mut m) = (Settings::default(), Mapper::default());
        let sprints = |v: Vec<String>| v.into_iter().filter(|a| a.ends_with(SPRINT)).collect::<Vec<_>>();
        assert_eq!(sprints(told(&mut m, &s, "L3+L0,1")), ["+SprintModifier"]);
        assert!(sprints(told(&mut m, &s, "L0,1")).is_empty());
        assert!(sprints(told(&mut m, &s, "L3+L0,1")).is_empty(), "it is on already");
        assert!(sprints(told(&mut m, &s, "L0,1")).is_empty());
        assert_eq!(sprints(told(&mut m, &s, "")), ["-SprintModifier"]);
    }

    #[test]
    fn a_flick_breaks_out_once() {
        let (s, mut m) = (Settings::default(), Mapper::default());
        assert_eq!(told(&mut m, &s, "L0,0.7"), ["+StunBreakoutUp"]);
        assert!(told(&mut m, &s, "L0,0.5").is_empty());
        assert_eq!(told(&mut m, &s, "L0.9,0"), ["-StunBreakoutUp", "+StunBreakoutRight"]);
        assert_eq!(told(&mut m, &s, ""), ["-StunBreakoutRight"]);
    }

    #[test]
    fn a_breakout_direction_is_let_go_by_the_button_that_pressed_it() {
        let (s, mut m) = (Settings::default(), Mapper::default());
        let mut down = Vec::new();
        for step in ["L0,1", "L1,0", "L1,0+Up", "Up", "", "L-1,0", "L0,-1", ""] {
            for p in m.frame(held(step), &s, false).presses.into_iter().filter(|p| p.action.starts_with("StunBreakout")) {
                match down.iter().position(|d| *d == (p.button, p.action.clone())) {
                    Some(i) if !p.down => drop(down.remove(i)),
                    None if p.down => down.push((p.button, p.action)),
                    at => panic!("{step}: {p:?} {at:?}"),
                }
            }
            assert_eq!(down.len(), usize::from(!step.is_empty()), "{step}: {down:?}");
        }
    }

    #[test]
    fn the_d_pad_answers_a_breakout_over_the_stick_and_does_nothing_else() {
        let (s, mut m) = (Settings::default(), Mapper { breakout_asked: true, ..Default::default() });
        assert_eq!(told(&mut m, &s, "L0,1"), ["+StunBreakoutUp"]);
        assert_eq!(told(&mut m, &s, "L0,1+Left"), ["-StunBreakoutUp", "+StunBreakoutLeft"]);
        assert!(told(&mut m, &s, "L0,1+Left+Down").is_empty(), "one at a time");
        assert_eq!(told(&mut m, &s, "L0,1"), ["-StunBreakoutLeft", "+StunBreakoutUp"]);
        m.breakout_asked = false;
        assert_eq!(told(&mut m, &s, "Left"), ["-StunBreakoutUp", "+StunBreakoutLeft", "+TargetPreviousEnemy"]);
    }

    #[test]
    fn the_breakout_prompt_shows_the_d_pad() {
        let of = |s: &Settings| s.labels(Family::Xbox)["stunbreakoutleft"].text.clone();
        assert_eq!(of(&Settings::default()), Family::Xbox.symbol(Button::Left).to_string());
        let own = Settings::parse("[bindings]\nStunBreakoutLeft = \"Y\"").unwrap();
        assert_eq!(of(&own), Family::Xbox.symbol(Button::Y).to_string());
    }

    #[test]
    fn the_sticks_are_still_in_the_dead_zone_and_walk_at_little_tilt() {
        let (s, mut m) = (Settings::default(), Mapper::default());
        assert_eq!(m.frame(held("L0.1,0.1+R0.1,0"), &s, false).sticks, Sticks { aim_speed: s.aim_speed, ..Default::default() });
        let little = m.frame(held("L0,0.4"), &s, false).sticks;
        assert!(little.walk && little.go == Vec2::Y);
        let full = m.frame(held("L-1,0+R1,0"), &s, false).sticks;
        assert!(!full.walk && full.go == -Vec2::X);
        // To the right is a negative yaw, and at full tilt the whole speed.
        assert!((full.turn - Vec2::new(0.0, -s.turn_speed.x)).length() < 1e-4, "{:?}", full.turn);
    }

    #[test]
    fn a_file_lays_over_the_defaults() {
        let s = Settings::parse("target_cone = 60\n[bindings]\nJump = \"X\"\nInteract = \"\"\nMount = \"Q\"").unwrap();
        assert_eq!(s.action(Button::X, false), Some("Jump"));
        assert_eq!(s.action(Button::A, false), None, "Jump has moved");
        assert!((s.cone.half_angle.to_degrees() - 30.0).abs() < 1e-3);
        assert_eq!(s.turn_speed, Settings::default().turn_speed);
        // LB+Up fell back to what Up does, as Mount has no such button.
        assert_eq!(s.action(Button::Up, true), Some("TargetNextFriend"));
        assert!(Settings::parse("dead_zone = 1").is_err(), "a misspelled setting is told");
        assert_eq!(Settings::parse("turn_curve = nan").unwrap().turn_curve, Settings::default().turn_curve);
    }

    #[test]
    fn a_bound_action_has_its_buttons_names_and_pictures() {
        let s = Settings::parse("glyphs = \"PlayStation\"").unwrap();
        let labels = s.labels(s.glyphs.unwrap());
        let six = &labels["limitedactionset6"];
        assert_eq!(*six.sprites, ["OpenstarPad:playstation_LB", "OpenstarPad:playstation_RT"]);
        assert_eq!(six.text, [Button::LB, Button::RT].map(|b| Family::PlayStation.symbol(b)).iter().collect::<String>());
        assert_eq!(labels["jump"].text.chars().count(), 1);
        assert!(Settings::parse("glyphs = \"auto\"").unwrap().glyphs.is_none());
    }

    #[test]
    fn a_script_gives_what_is_held() {
        let s = Script::parse("500:LT+Y+L0,-1; 100:A;900:").unwrap();
        assert_eq!(s.steps.iter().map(|s| s.0).collect::<Vec<_>>(), [100, 500, 900]);
        let h = s.steps[1].1;
        assert_eq!((h.buttons, h.triggers, h.left), (bit(Button::Y), [1.0, 0.0], -Vec2::Y));
        assert!(Script::parse("100:Q").is_none());
    }
}
