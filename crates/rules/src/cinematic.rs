//! A scripted cinematic: a scene the server lays out as commands with times and the client plays in the world
//! (`spec/rules/cinematics.md`). [`Director`] is the client's object at `world + 0x7198` with the scripted camera at
//! `world + 0x71a8`, the bars and the cover over the screen (`world + 0x7400..0x7498`): it keeps the commands until
//! their time, holds what they set, and gives what is for others to do as [`Act`]s.
//!
//! Times are milliseconds on a clock of the caller's.

use std::collections::{HashSet, VecDeque};

type Vec3 = [f32; 3];

/// How long the bars slide and the cover fades where nothing says (`world + 0x747c`, `+ 0x7478`, `0x1403e2fd0`).
pub const SLIDE_MS: u32 = 500;
pub const FADE_MS: u32 = 500;
/// `GameFormula` 561, whose `dataint0` is how long the cover of a relocation fades.
pub const RELOCATION_FORMULA: u32 = 561;
/// The ids of the units and effects a cinematic makes have these top bits.
pub const ACTOR_BITS: u32 = 0x4000_0000;
/// `LocalizedText` "Press ESC to Skip" (`0x1403ea839`), and the UI font it and the texts are in.
pub const SKIP_TEXT: u32 = 0xb807c;
pub const FONT: &str = "Subtitle";
/// `CinematicsNotify`'s first argument (`FUN_1405cd990`).
pub const NOTICE: &str = "There is a cinematic view beginning.";
/// The `SoundContext` rows, events, as the scripted camera comes and goes and as a cinematic does (`FUN_1406139c0`).
pub const SOUND_CAMERA: [u32; 2] = [0x87, 0x88];
pub const SOUND_CINEMATIC: [u32; 2] = [0x85, 0x86];

/// Whether `id` is of a unit a cinematic made.
/// What the render passes of 0x0227 draw, by bit (`FUN_1405cee40` gives each the bit of the scene's own mask, `scene +
/// 0x80`, that `0x14035fff4` goes by).
pub mod pass {
    /// `0x4`: the land (`FUN_1403613f0`, `FUN_140361a10`).
    pub const LAND: u32 = 1;
    /// `0x8`: the land past the view distance (`FUN_140362750`).
    pub const FAR_LAND: u32 = 1 << 1;
    /// `0x10`: the water (`FUN_1403638c0`) and its shore.
    pub const WATER: u32 = 1 << 2;
    /// `0x20`: the placed props (`0x1403645de`).
    pub const PROPS: u32 = 1 << 3;
    /// `0x100`: the telegraphs (`FUN_140366270`).
    pub const TELEGRAPHS: u32 = 1 << 6;
    /// `0x1000`: the structures (`FUN_1402c89c0`).
    pub const STRUCTURES: u32 = 1 << 9;
    /// `0x4000`: the clutter (`FUN_1403621e0`), which needs the land's as well.
    pub const CLUTTER: u32 = 1 << 11;
    /// `0x10000`: the fog by distance (`fog.md` §1).
    pub const FOG: u32 = 1 << 13;
}

pub fn is_actor(id: u32) -> bool {
    id & 0xc000_0000 == ACTOR_BITS
}

/// `CinematicBegin.flags`.
pub mod begin {
    /// Start one; without it, end the one there is at a time.
    pub const START: u16 = 1;
    /// Without asking the player.
    pub const AT_ONCE: u16 = 4;
}

/// `CinematicCamera.flags`.
pub mod camera {
    pub const CREATE: u32 = 1;
    /// It keeps out of the world.
    pub const COLLIDES: u32 = 2;
    /// Its fade out waits for the server at its darkest.
    pub const WAITS: u32 = 4;
    /// Sent back as it is made.
    pub const ECHOED: u32 = 8;
}

/// `CinematicActor.actor_flags`.
pub mod actor {
    /// It looks like the player.
    pub const PLAYER: u16 = 1;
    /// Its weapon is drawn.
    pub const DRAWN: u16 = 8;
}

/// What Escape does while a cinematic plays (`CinematicBegin.skip_mode`, `FUN_1404d8a90`).
mod skip {
    pub const CAMERA: u32 = 1;
    pub const ALL: u32 = 2;
}

/// How one view gives way to the next (`FUN_1405d3870`), or the scripted camera to the game's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Change {
    /// 0 at once, 1 moving over, 2 through black, 3 through white.
    pub kind: u32,
    /// The move, or the fade out.
    pub out_ms: u32,
    pub hold_ms: u32,
    pub in_ms: u32,
}

/// Where the camera is, or what it looks at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Track {
    /// A point that moves by so much a second.
    Point { at: Vec3, velocity: Vec3 },
    /// With a unit.
    Unit(u32),
    /// Along a `Spline2`, `scale` times as fast as its nodes say. With `faces`, the camera looks where the path says.
    Spline { id: u32, mode: u32, scale: f32, faces: bool },
    /// With a camera of a unit's model, or one of its attachment points; with `faces` it looks as that does.
    Model { unit: u32, attachment: bool, id: u32, faces: bool },
}

impl Track {
    fn fixed(at: Vec3) -> Track {
        Track::Point { at, velocity: [0.0; 3] }
    }
}

/// A view.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pose {
    pub eye: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
    /// Radians.
    pub fov_y: f32,
}

/// A unit made for the cinematic (`FUN_1405caf20`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Actor {
    pub id: u32,
    /// `Creature2`, 0 for one that looks like the player.
    pub creature: u32,
    pub flags: u16,
    /// `SetMode`: 3 stays where it is put, the others stand on the ground or the water.
    pub mode: u32,
    pub at: Vec3,
    /// The world's prop it takes the place of, 0 for none.
    pub prop: (u64, u32),
}

/// A `VisualEffect` on a unit, or at a place without one.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Effect {
    pub instance: u32,
    pub effect: u32,
    pub unit: u32,
    pub at: Vec3,
    /// It ends with the scripted camera.
    pub with_camera: bool,
}

/// What happens at a time (`FUN_1405cd200`, its kinds in order).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    End,
    Letterbox { on: bool, animate: bool },
    HideStoryPanel,
    CreateCamera { flags: u32, exit: Change },
    ReleaseCamera,
    Eye(Track),
    Subject(Track),
    Transition(Change),
    ScreenEffect(u32),
    EndScreenEffect(u32),
    PlayEffect(Effect),
    EndEffect(u32),
    Missile { instance: u32, from: u32, to: u32, missile: u32 },
    EndMissile(u32),
    Actor(Actor),
    RemoveActor(u32),
    /// Radians.
    Turn { unit: u32, yaw: f32 },
    /// Metres a second, or as its nodes say below 0.
    Follow { unit: u32, spline: u32, mode: u32, speed: f32, faces: bool },
    Mode { unit: u32, mode: u32 },
    /// The game's own camera (yaw, pitch).
    GameCamera { yaw: f32, pitch: f32 },
    Visibility { unit: u32, hide: bool, players_only: bool },
    /// The place the world is kept loaded around.
    Anchor(Vec3),
    Attach { unit: u32, parent: u32, attachment: u32 },
    Detach { unit: u32 },
    AmbientEffects(bool),
    /// A `LocalizedText`, 0 for none, and whether it shows with subtitles off.
    Text { id: u32, force: bool },
    AllowInput(bool),
    /// The times of what is queued from now on count from here.
    Rebase,
    /// The world's render passes that are on, by bit.
    RenderPasses(u32),
}

/// What the director has others do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Act {
    /// Ask the player ([`NOTICE`]).
    Notify,
    /// 0x0720.
    State { state: u8, flag: bool },
    /// What the camera is about to look at, for the server (0x071D, 0x071E, 0x071F).
    Report(Track),
    /// 0x0721.
    Covered,
    HideStoryPanel,
    ScreenEffect { id: u32, on: bool },
    PlayEffect(Effect),
    EndEffect(u32),
    Missile { instance: u32, from: u32, to: u32, missile: u32 },
    EndMissile(u32),
    /// Get an actor ready: it is not to be seen before its own command.
    Prepare(Actor),
    Actor(Actor),
    RemoveActor(u32),
    Turn { unit: u32, yaw: f32 },
    Follow { unit: u32, spline: u32, mode: u32, speed: f32, faces: bool },
    Mode { unit: u32, mode: u32 },
    GameCamera { yaw: f32, pitch: f32 },
    /// Show an actor or not.
    ShowActor { unit: u32, show: bool },
    Attach { unit: u32, parent: u32, attachment: u32 },
    Detach { unit: u32 },
    /// The voice of a text.
    Speak(u32),
    StopSpeaking,
}

/// Something between 0 and 1 on its way to one of them (`FUN_1400c3230`, `FUN_1400f9c30`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Slide {
    from: f32,
    to: f32,
    since: u64,
    /// For the whole way, 0 to 1.
    ms: u32,
}

impl Slide {
    fn at(&self, now: u64) -> f32 {
        let gone = now.saturating_sub(self.since) as f32;
        let way = self.to - self.from;
        if self.ms == 0 || gone >= way.abs() * self.ms as f32 { self.to } else { self.from + way.signum() * gone / self.ms as f32 }
    }

    fn go(&mut self, to: f32, ms: u32, now: u64) {
        *self = Slide { from: self.at(now), to, since: now, ms };
    }
}

/// The colour over the picture, by what it is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cover {
    Coming,
    There,
    Going,
}

/// What a fade to another view waits for (`FUN_1405d3270`, `FUN_1405d3310`, `FUN_1405d3380`, `0x1405d3360`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fade {
    Out(u64),
    Hold(u64),
    /// For 0x021F.
    Server,
    In(u64),
}

/// The scripted camera (`FUN_14062cd90`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub flags: u32,
    exit: Change,
    /// On its way out (`+0x2b0`).
    exiting: bool,
    /// Whether it is what is seen through (`+0x2b8`).
    pub shows: bool,
    pub eye: Track,
    pub subject: Track,
    /// When the two tracks began.
    pub since: u64,
    /// What the next [`Command::Transition`] takes up.
    next: (Track, Track),
    change: Change,
    fade: Option<Fade>,
    /// The view it is moving over from, and from when to when.
    pub blend: Option<(Pose, u64, u64)>,
    /// The view it was last seen to have.
    pub shown: Pose,
    /// The place the world is kept loaded around.
    pub anchor: Option<Vec3>,
}

impl Camera {
    /// Whether it moves back to where the game's camera is, which moves too.
    pub fn returns(&self) -> bool {
        self.exiting
    }

    /// How far the move to its tracks is, 1 for there.
    pub fn moved(&self, now: u64) -> f32 {
        let Some((_, from, to)) = self.blend else { return 1.0 };
        let part = if to > from { (now.saturating_sub(from) as f32 / (to - from) as f32).min(1.0) } else { 1.0 };
        0.5 - 0.5 * (part * std::f32::consts::PI).cos()
    }
}

/// A cover before the start (0x0222).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hold {
    fade_type: u32,
    out_ms: u32,
    hold_ms: u32,
    /// `None` until the world is there and the last camera is gone.
    until: Option<u64>,
}

/// A server that takes the player elsewhere under a cover (0x022D, 0x022C).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Relocation {
    /// When to tell the server that all is covered.
    covered_at: Option<u64>,
    /// When the cover goes.
    uncover_at: Option<u64>,
    /// The cover is the camera's own, and the server has let that go meanwhile (`+0x48`, `+0x4c`).
    over_camera: bool,
    released: bool,
}

/// What is over the picture ([`Director::overlay`]).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Overlay {
    /// How much is left of the interface, 0 to 1.
    pub interface: f32,
    /// A colour over all of the picture.
    pub cover: Option<[f32; 4]>,
    /// Black bars at the top and the bottom, and at the sides, in pixels, and their alpha.
    pub bars: (f32, f32),
    pub bars_alpha: f32,
    /// The text that shows, and whether it does with subtitles off.
    pub text: Option<(u32, bool)>,
    /// Whether Escape would end it.
    pub skips: bool,
}

/// The cinematics of a world.
#[derive(Debug, Clone, Default)]
pub struct Director {
    skip_mode: u32,
    duration: u32,
    /// `Cinematic.tbl`, 0 while there is none.
    pub cinematic: u32,
    /// The server has said all there is before the start (0x0210), and is waited for.
    ready: bool,
    /// Asked for and not over (`+0x78`).
    accepted: bool,
    started: Option<u64>,
    ends_at: Option<u64>,
    base: u32,
    /// By time, then as they came.
    queue: VecDeque<(u32, Command)>,
    hold: Option<Hold>,
    /// The commands of the start, under the cover of [`Hold`].
    held: Vec<Command>,
    hold_in_ms: u32,
    camera: Option<Camera>,
    game_view: Pose,
    /// `+0x7448`, `+0x7450`: the bars are drawn; they are to be.
    bars_drawn: bool,
    bars_on: bool,
    bars: Slide,
    cover: Option<Cover>,
    cover_color: [f32; 3],
    cover_alpha: Slide,
    relocation: Relocation,
    text: Option<(u32, bool)>,
    hide_players: bool,
    hide_others: bool,
    /// The units still seen while the rest are not, and those hidden with the camera that is there.
    kept: HashSet<u32>,
    hidden: HashSet<u32>,
    pub allows_input: bool,
    quiet_units: bool,
    passes_off: u32,
    /// The actors, those whose time has not come too.
    actors: Vec<u32>,
    effects: Vec<Effect>,
    missiles: Vec<u32>,
    screen_effects: Vec<u32>,
    acts: Vec<Act>,
}

impl Director {
    /// 0x0232 (`FUN_1405cd990`).
    pub fn begin(&mut self, flags: u16, skip_mode: u16, duration_ms: u32, cinematic: u32, now: u64) {
        if flags & begin::START == 0 {
            self.queue(duration_ms, Command::End, now);
            return;
        }
        (self.skip_mode, self.duration, self.cinematic) = (skip_mode.into(), duration_ms, cinematic);
        self.queue.clear();
        self.clear_stage();
        (self.started, self.ends_at, self.ready, self.base) = (None, None, false, 0);
        (self.hide_players, self.hide_others) = (false, false);
        self.kept.clear();
        self.hidden.clear();
        (self.relocation.over_camera, self.relocation.released) = (false, false);
        // `FUN_14062cc70`: a camera still there is let go, at once or as it was to be.
        self.release_camera(now);
        if flags & begin::AT_ONCE != 0 {
            self.accept();
        } else {
            self.acts.push(Act::Notify);
        }
    }

    /// The player said yes (`Cinematics_Play`, `FUN_14050bd70`).
    pub fn accept(&mut self) {
        self.accepted = true;
        self.acts.push(Act::State { state: 0, flag: false });
    }

    /// Do `command` that long after the start (`FUN_1405ccf20`).
    pub fn queue(&mut self, after_ms: u32, command: Command, now: u64) {
        if let Command::Actor(actor) = command {
            self.actors.push(actor.id);
            self.acts.push(Act::Prepare(actor));
        }
        let at = after_ms.wrapping_add(self.base);
        let place = self.queue.partition_point(|(t, _)| *t <= at);
        self.queue.insert(place, (at, command));
        self.run_due(now);
    }

    /// 0x0222 (`FUN_1405cdaf0`): cover the picture, do what is to be done at the start under it, and start then.
    pub fn hold(&mut self, fade_type: u32, out_ms: u32, hold_ms: u32, in_ms: u32) {
        while self.queue.front().is_some_and(|(at, _)| *at == 0) {
            self.held.extend(self.queue.pop_front().map(|(_, c)| c));
        }
        self.hold = Some(Hold { fade_type, out_ms, hold_ms, until: None });
        self.hold_in_ms = in_ms;
    }

    /// 0x0210: the server has sent all that is to be there at the start.
    pub fn set_ready(&mut self) {
        self.ready = true;
    }

    /// 0x021F: the camera's way out goes on from its darkest.
    pub fn release(&mut self, now: u64) {
        if self.relocation.over_camera {
            self.relocation.released = true;
        } else if self.camera.is_some_and(|c| c.fade == Some(Fade::Server)) {
            self.change_view(now);
        }
    }

    /// 0x022D (`FUN_1405ce1b0`): the server takes the player elsewhere; `fade_ms` is of [`RELOCATION_FORMULA`].
    pub fn relocate(&mut self, fade_ms: u32, now: u64) {
        let covered = self.camera.is_some_and(|c| c.fade == Some(Fade::Server) && matches!(c.exit.kind, 2 | 3));
        if covered {
            self.relocation.over_camera = true;
            self.relocation.covered_at = Some(now);
        } else {
            self.cover_with([0.0; 3], fade_ms, now);
            self.relocation.covered_at = Some(now + u64::from(fade_ms));
        }
        self.relocation.uncover_at = None;
    }

    /// 0x022C (`FUN_1405ce360`): the player is there.
    pub fn relocated(&mut self, angles: Option<(f32, f32)>, fade_ms: u32, now: u64) {
        if let Some((yaw, pitch)) = angles {
            self.acts.push(Act::GameCamera { yaw, pitch });
        }
        if !std::mem::take(&mut self.relocation.over_camera) {
            self.relocation.uncover_at = Some(now + u64::from(fade_ms));
        } else if std::mem::take(&mut self.relocation.released) {
            self.release(now);
        }
    }

    /// Go on to `now`. `world_ready`: the world is loaded; `stage_ready`: so are the actors.
    pub fn tick(&mut self, world_ready: bool, stage_ready: bool, now: u64) {
        // The client brings the cover and waits under it; ours waits before, under the loading screen.
        if world_ready && stage_ready {
            self.tick_hold(now);
        }
        if self.ready && self.hold.is_none() && self.held.is_empty() && world_ready && stage_ready {
            self.start(now);
        }
        self.run_due(now);
        self.tick_camera(now);
        if self.ends_at.is_some_and(|end| end <= now) {
            self.end(true, now);
        }
        if self.relocation.covered_at.is_some_and(|at| at <= now) {
            self.relocation.covered_at = None;
            self.acts.push(Act::Covered);
        }
        if self.relocation.uncover_at.is_some_and(|at| at <= now) {
            self.relocation.uncover_at = None;
            self.uncover(FADE_MS, now);
        }
        let alpha = self.cover_alpha.at(now);
        match self.cover {
            Some(Cover::Coming) if alpha >= 1.0 => self.cover = Some(Cover::There),
            Some(Cover::Going) if alpha <= 0.0 => self.cover = None,
            _ => {}
        }
        if !self.bars_on && self.bars.at(now) <= 0.0 {
            self.bars_drawn = false;
        }
    }

    fn tick_hold(&mut self, now: u64) {
        let camera = self.camera.is_some();
        let Some(hold) = &mut self.hold else { return };
        match hold.until {
            None if !camera => {
                hold.until = Some(now + u64::from(hold.out_ms) + u64::from(hold.hold_ms));
                let (kind, out_ms) = (hold.fade_type, hold.out_ms);
                if let Some(color) = fade_color(kind) {
                    self.cover_with(color, out_ms, now);
                }
            }
            Some(until) if until <= now => {
                self.hold = None;
                for command in std::mem::take(&mut self.held) {
                    self.run(command, now);
                }
            }
            _ => {}
        }
    }

    /// `FUN_1405cca00`.
    fn start(&mut self, now: u64) {
        self.ready = false;
        self.relocation.uncover_at = None;
        // With no cover there is nothing to see of this.
        let in_ms = std::mem::take(&mut self.hold_in_ms);
        self.uncover(in_ms, now);
        self.started = Some(now);
        self.ends_at = (self.duration != 0).then(|| now + u64::from(self.duration));
        self.run_due(now);
    }

    /// `FUN_1405cd070`.
    fn run_due(&mut self, now: u64) {
        while let Some(started) = self.started {
            match self.queue.front() {
                Some(&(at, command)) if u64::from(at) <= now.saturating_sub(started) => {
                    self.queue.pop_front();
                    self.run(command, now);
                }
                _ => return,
            }
        }
    }

    fn run(&mut self, command: Command, now: u64) {
        // Its tracks are not to be changed once the camera is on its way out.
        let camera = self.camera.as_mut().filter(|c| !c.exiting);
        match command {
            Command::End => self.end(true, now),
            // `FUN_1405ce730`
            Command::Letterbox { on, animate } => self.set_bars(on, if animate { SLIDE_MS } else { 0 }, now),
            Command::HideStoryPanel => self.acts.push(Act::HideStoryPanel),
            // `FUN_14062cd90`: it begins as the game's.
            Command::CreateCamera { flags, exit } => {
                let at = self.game_view;
                let track = Track::fixed(at.eye);
                let ahead = Track::fixed(std::array::from_fn(|k| at.eye[k] + at.forward[k]));
                self.camera = Some(Camera {
                    flags,
                    exit,
                    exiting: false,
                    shows: true,
                    eye: track,
                    subject: ahead,
                    since: now,
                    next: (track, ahead),
                    change: Change::default(),
                    fade: None,
                    blend: None,
                    shown: at,
                    anchor: None,
                });
                self.hidden.clear();
                self.acts.push(Act::State { state: 2, flag: flags & camera::ECHOED != 0 });
            }
            Command::ReleaseCamera => self.release_camera(now),
            Command::Eye(track) => {
                if let Some(c) = camera {
                    c.next.0 = track;
                }
            }
            Command::Subject(track) => {
                if let Some(c) = camera {
                    c.next.1 = track;
                }
            }
            // `FUN_1405d3700`
            Command::Transition(change) => {
                let Some(c) = camera else { return };
                if c.anchor.is_none() {
                    let looks = if matches!(c.next.0, Track::Spline { faces: true, .. }) { c.next.0 } else { c.next.1 };
                    if !matches!(looks, Track::Model { .. }) {
                        self.acts.push(Act::Report(looks));
                    }
                }
                self.change_to(change, now);
            }
            Command::ScreenEffect(id) => {
                self.screen_effects.push(id);
                self.acts.push(Act::ScreenEffect { id, on: true });
            }
            Command::EndScreenEffect(id) => {
                if let Some(i) = self.screen_effects.iter().position(|&e| e == id) {
                    self.screen_effects.remove(i);
                }
                self.acts.push(Act::ScreenEffect { id, on: false });
            }
            Command::PlayEffect(e) => {
                if self.effects.iter().all(|other| other.instance != e.instance) {
                    self.effects.push(e);
                    self.acts.push(Act::PlayEffect(e));
                }
            }
            Command::EndEffect(instance) => self.end_effects(|e| e.instance == instance),
            Command::Missile { instance, from, to, missile } => {
                self.missiles.push(instance);
                self.acts.push(Act::Missile { instance, from, to, missile });
            }
            Command::EndMissile(instance) => {
                self.missiles.retain(|&m| m != instance);
                self.acts.push(Act::EndMissile(instance));
            }
            Command::Actor(actor) => self.acts.push(Act::Actor(actor)),
            Command::RemoveActor(id) => {
                self.actors.retain(|&a| a != id);
                self.acts.push(Act::RemoveActor(id));
            }
            Command::Turn { unit, yaw } => self.acts.push(Act::Turn { unit, yaw }),
            Command::Follow { unit, spline, mode, speed, faces } => {
                self.acts.push(Act::Follow { unit, spline, mode, speed, faces })
            }
            Command::Mode { unit, mode } => self.acts.push(Act::Mode { unit, mode }),
            Command::GameCamera { yaw, pitch } => self.acts.push(Act::GameCamera { yaw, pitch }),
            Command::Visibility { unit, hide, players_only } => self.set_visibility(unit, hide, players_only),
            Command::Anchor(at) => {
                if let Some(c) = &mut self.camera {
                    c.anchor = Some(at);
                    self.acts.push(Act::Report(Track::fixed(at)));
                }
            }
            Command::Attach { unit, parent, attachment } if is_actor(unit) => {
                self.acts.push(Act::Attach { unit, parent, attachment });
            }
            Command::Detach { unit } if is_actor(unit) => self.acts.push(Act::Detach { unit }),
            Command::Attach { .. } | Command::Detach { .. } => {}
            Command::AmbientEffects(allowed) => self.quiet_units = !allowed,
            // `FUN_1405cecb0`: a text that goes leaves its voice.
            Command::Text { id: 0, .. } => self.text = None,
            Command::Text { id, force } => {
                self.text = Some((id, force));
                self.acts.push(Act::Speak(id));
            }
            Command::AllowInput(allowed) => self.allows_input = allowed,
            Command::Rebase => self.base = self.started.map_or(0, |s| (now - s) as u32),
            Command::RenderPasses(on) => self.passes_off = !on & 0x3_ffff,
        }
    }

    /// `FUN_1405cf640`. With no unit it is for the players, and without `players_only` for every other unit as well: the
    /// byte for the players is stored before the question is asked (`0x1405cf662`).
    fn set_visibility(&mut self, unit: u32, hide: bool, players_only: bool) {
        if unit == 0 {
            self.hide_players = hide;
            if !players_only {
                self.hide_others = hide;
                if hide {
                    self.kept.clear();
                }
            }
        } else if is_actor(unit) {
            self.acts.push(Act::ShowActor { unit, show: !hide });
        } else if hide {
            self.kept.insert(unit);
            if self.camera.is_some() {
                self.hidden.insert(unit);
            }
        } else {
            self.kept.remove(&unit);
            self.hidden.remove(&unit);
        }
    }

    /// Whether a unit that is not an actor is left out of the picture (`FUN_140459330`, `0x140459aef`).
    pub fn hides(&self, unit: u32, player: bool) -> bool {
        if is_actor(unit) || !self.camera.is_some_and(|c| c.shows) {
            return false;
        }
        let all = if player { self.hide_players } else { self.hide_others };
        all && !self.kept.contains(&unit) || self.hidden.contains(&unit)
    }

    /// `FUN_14062cf20`. What it goes by was said as the camera was made.
    fn release_camera(&mut self, now: u64) {
        let Some(c) = &mut self.camera else { return };
        if c.exiting {
            return;
        }
        if c.exit.kind == 0 {
            self.uncover(FADE_MS, now);
            self.camera_gone();
            self.end_camera_effects();
            if self.bars_on {
                self.set_bars(false, SLIDE_MS, now);
            }
            return;
        }
        // `FUN_1405d31f0`
        let (exit, back) = (c.exit, Track::fixed(c.shown.eye));
        c.next = (back, back);
        c.exiting = true;
        self.change_to(exit, now);
    }

    /// `FUN_1405d3870`: the camera takes up its next tracks.
    fn change_to(&mut self, change: Change, now: u64) {
        let Some(c) = &mut self.camera else { return };
        (c.change, c.fade, c.blend) = (change, None, None);
        match change.kind {
            0 => {
                (c.eye, c.subject) = c.next;
                c.since = now;
            }
            1 => {
                (c.eye, c.subject) = c.next;
                c.since = now;
                c.blend = Some((c.shown, now, now + u64::from(change.out_ms)));
                if c.exiting {
                    c.shows = false;
                    self.end_camera_effects();
                    if self.bars_on {
                        self.set_bars(false, SLIDE_MS, now);
                    }
                } else {
                    c.shows = true;
                }
            }
            2 | 3 => {
                c.fade = Some(Fade::Out(now + u64::from(change.out_ms)));
                self.cover_with(fade_color(change.kind).unwrap_or_default(), change.out_ms, now);
            }
            _ => {}
        }
    }

    fn tick_camera(&mut self, now: u64) {
        while let Some(c) = &mut self.camera {
            if c.blend.is_some_and(|(.., end)| end <= now) {
                c.blend = None;
                if c.exiting {
                    self.camera_gone();
                }
                return;
            }
            match c.fade {
                Some(Fade::Out(at)) if at <= now && c.change.hold_ms > 0 => {
                    c.fade = Some(Fade::Hold(at + u64::from(c.change.hold_ms)));
                }
                Some(Fade::Out(at) | Fade::Hold(at)) if at <= now => {
                    if c.exiting && c.flags & camera::WAITS != 0 {
                        c.fade = Some(Fade::Server);
                        self.acts.push(Act::State { state: 4, flag: false });
                        return;
                    }
                    self.change_view(now);
                }
                Some(Fade::In(at)) if at <= now => {
                    c.fade = None;
                    if c.exiting {
                        self.camera_gone();
                    }
                    return;
                }
                _ => return,
            }
        }
    }

    /// `FUN_1405d3380`: under the full cover the next view is taken up and the cover goes.
    fn change_view(&mut self, now: u64) {
        let Some(c) = &mut self.camera else { return };
        let in_ms = c.change.in_ms;
        (c.eye, c.subject) = c.next;
        (c.since, c.shows) = (now, !c.exiting);
        c.fade = Some(Fade::In(now + u64::from(in_ms)));
        if c.exiting {
            if self.bars_on {
                self.set_bars(false, in_ms, now);
            }
            self.end_camera_effects();
        }
        self.uncover(in_ms, now);
    }

    fn camera_gone(&mut self) {
        self.camera = None;
        self.hidden.clear();
        self.acts.push(Act::State { state: 3, flag: false });
    }

    /// `FUN_1405cc9a0`: what was to end with the camera, or, the cinematic being over, everything.
    fn end_camera_effects(&mut self) {
        if self.started.is_none() {
            self.clear_stage();
        } else {
            self.end_effects(|e| e.with_camera);
        }
    }

    fn end_effects(&mut self, ends: impl Fn(&Effect) -> bool) {
        let acts = &mut self.acts;
        self.effects.retain(|e| {
            let end = ends(e);
            if end {
                acts.push(Act::EndEffect(e.instance));
            }
            !end
        });
    }

    /// `FUN_1405ccb20`: the actors, effects, voice and text go.
    fn clear_stage(&mut self) {
        self.acts.extend(self.actors.drain(..).map(Act::RemoveActor));
        self.end_effects(|_| true);
        self.acts.extend(self.missiles.drain(..).map(Act::EndMissile));
        self.acts.extend(self.screen_effects.drain(..).map(|id| Act::ScreenEffect { id, on: false }));
        self.acts.push(Act::StopSpeaking);
        self.text = None;
        (self.quiet_units, self.allows_input, self.passes_off) = (false, false, 0);
        self.base = 0;
    }

    /// `FUN_1405ce500`. `at_once`: what is on the stage goes now, though the camera is still on its way out; when it is
    /// skipped it goes with the camera.
    fn end(&mut self, at_once: bool, now: u64) {
        if self.started.take().is_none() {
            return;
        }
        self.ends_at = None;
        // The server is told of the camera it never came to.
        if self.camera.is_none() {
            let camera = self.queue.iter().find_map(|(_, c)| match c {
                Command::CreateCamera { flags, .. } => Some(*flags),
                _ => None,
            });
            if let Some(flags) = camera {
                let flag = flags & camera::ECHOED != 0;
                self.acts.push(Act::State { state: 2, flag });
                if flags & camera::WAITS != 0 {
                    self.acts.push(Act::State { state: 4, flag });
                }
                self.acts.push(Act::State { state: 3, flag });
            }
        }
        self.queue.clear();
        let had_camera = self.camera.is_some();
        self.release_camera(now);
        if at_once || !had_camera {
            self.clear_stage();
        }
        self.cinematic = 0;
        self.accepted = false;
        self.acts.push(Act::State { state: 1, flag: false });
    }

    /// Whether Escape ends something now.
    fn skips(&self) -> bool {
        self.started.is_some()
            && match self.skip_mode {
                skip::ALL => true,
                skip::CAMERA => self.camera.is_some(),
                _ => false,
            }
    }

    /// Escape (`FUN_1404d8a90`); whether it was for the cinematic.
    pub fn escape(&mut self, now: u64) -> bool {
        if self.skips() {
            match self.skip_mode {
                skip::ALL => self.end(false, now),
                _ => self.release_camera(now),
            }
            return true;
        }
        self.is_locked(now)
    }

    /// Whether the keys do nothing but Escape (`FUN_1405ccde0`).
    pub fn is_locked(&self, now: u64) -> bool {
        let covered = || {
            let waits = self.ready || self.hold.is_some() || self.relocation.uncover_at.is_some();
            waits && self.cover.is_some() && self.cover_alpha.at(now) > 0.0
        };
        !self.allows_input && (self.camera.is_some() || covered())
    }

    /// Whether one is being got ready or played.
    pub fn is_active(&self) -> bool {
        self.ready || self.started.is_some() || self.camera.is_some() || self.hold.is_some()
    }

    /// Whether the loading screen is to stay for it (`0x1405cc773`).
    pub fn is_waiting(&self) -> bool {
        self.ready || self.hold.is_some()
    }

    pub fn camera(&self) -> Option<&Camera> {
        self.camera.as_ref()
    }

    /// Say what the game's own camera sees, which a scripted one begins as.
    pub fn set_game_view(&mut self, pose: Pose) {
        self.game_view = pose;
    }

    /// Say what the scripted camera sees, which it moves on from.
    pub fn set_shown(&mut self, pose: Pose) {
        if let Some(c) = &mut self.camera {
            c.shown = pose;
        }
    }

    /// Whether the models of the units are to be heard and to show what hangs on their sequences.
    pub fn quiets_units(&self) -> bool {
        self.quiet_units && self.camera.is_some_and(|c| c.shows)
    }

    /// Whether the sound is a cinematic's, and whether a scripted camera's (`FUN_1406139c0`).
    pub fn sounds(&self) -> (bool, bool) {
        let heard = !self.allows_input;
        (heard && self.accepted, heard && self.camera.is_some())
    }

    /// The bits of the render passes that are off, 0 with no camera to see it.
    pub fn passes_off(&self) -> u32 {
        if self.camera.is_some_and(|c| c.shows) { self.passes_off } else { 0 }
    }

    pub fn take_acts(&mut self) -> Vec<Act> {
        std::mem::take(&mut self.acts)
    }

    /// `GameLib.UIStartCinematics` and `UIExitCinematics` (`FUN_14053b5c0`).
    pub fn set_bars(&mut self, on: bool, ms: u32, now: u64) {
        (self.bars_drawn, self.bars_on) = (true, on);
        self.bars.go(if on { 1.0 } else { 0.0 }, ms, now);
    }

    /// `FUN_14053b920`.
    pub fn cover_with(&mut self, color: [f32; 3], ms: u32, now: u64) {
        (self.cover, self.cover_color) = (Some(Cover::Coming), color);
        self.cover_alpha.go(1.0, ms, now);
    }

    /// `FUN_14053b9c0`.
    pub fn uncover(&mut self, ms: u32, now: u64) {
        if self.cover.is_some() {
            self.cover = if ms == 0 { None } else { Some(Cover::Going) };
        }
        self.cover_alpha.go(0.0, ms, now);
    }

    /// What is over the picture in a window of this size (`FUN_1403ea100`).
    pub fn overlay(&self, (width, height): (f32, f32), now: u64) -> Overlay {
        let slide = self.bars.at(now);
        let alpha = self.cover_alpha.at(now);
        let cover = self.cover;
        let mut out = Overlay {
            interface: if self.bars_drawn { 1.0 - slide } else { 1.0 },
            cover: cover.map(|_| [self.cover_color[0], self.cover_color[1], self.cover_color[2], alpha]),
            ..Overlay::default()
        };
        if !self.bars_drawn {
            return out;
        }
        // Not while a cover comes or goes over bars that are not all there.
        let moving = matches!(cover, Some(Cover::Coming | Cover::Going));
        if !(moving && slide < 1.0) {
            let (top, side) = bars((width, height));
            let shown = if cover.is_some() { 1.0 } else { slide };
            out.bars = ((top * shown).floor(), (side * shown).floor());
            out.bars_alpha = if cover.is_some() && slide < 1.0 { alpha } else { 1.0 };
        }
        if self.bars_on {
            out.text = self.text;
            out.skips = self.skips();
        }
        out
    }

    /// How much wider the picture is seen for its bars (`world + 0x744c`, `FUN_1405d2cc0`): what the tangent of half the
    /// field of view is multiplied by.
    pub fn widening(&self, size: (f32, f32), now: u64) -> f32 {
        let (top, _) = self.overlay(size, now).bars;
        if top > 0.0 && size.1 > 2.0 * top { size.1 / (size.1 - 2.0 * top) } else { 1.0 }
    }
}

/// The colour of a fade by its kind.
fn fade_color(kind: u32) -> Option<[f32; 3]> {
    match kind {
        2 => Some([0.0; 3]),
        3 => Some([1.0; 3]),
        _ => None,
    }
}

/// The bars at the top and at the sides that leave 16 to 9 of a window, the wider of the two being at least 8 % of its
/// height or 5 % of its width.
fn bars((width, height): (f32, f32)) -> (f32, f32) {
    const WIDE: f32 = 16.0 / 9.0;
    let (mut top, mut side) = (0.0, 0.0);
    if width / height.max(1.0) > WIDE {
        side = ((width - (height * WIDE).floor()) / 2.0).floor();
    } else {
        top = ((height - (width / WIDE).floor()) / 2.0).floor();
    }
    if side > top {
        side = side.max((width * 0.05).floor());
    } else {
        top = top.max((height * 0.08).floor());
    }
    (top, side)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: (f32, f32) = (1920.0, 1080.0);

    fn states(d: &mut Director) -> Vec<(u8, bool)> {
        let states = d.take_acts().into_iter().filter_map(|a| match a {
            Act::State { state, flag } => Some((state, flag)),
            _ => None,
        });
        states.collect()
    }

    fn exit(kind: u32) -> Change {
        Change { kind, out_ms: 1000, hold_ms: 0, in_ms: 1500 }
    }

    /// The shape of the Aurins' landing: two shots, a fade out a second before the end.
    fn landing(d: &mut Director) {
        d.begin(7, 2, 15333, 35, 0);
        d.queue(0, Command::CreateCamera { flags: 1, exit: exit(2) }, 0);
        d.queue(0, Command::Letterbox { on: true, animate: false }, 0);
        d.queue(0, Command::Visibility { unit: 0, hide: true, players_only: false }, 0);
        d.queue(4000, Command::Text { id: 578488, force: false }, 0);
        d.queue(6400, Command::Text { id: 0, force: false }, 0);
        for (at, id) in [(0, 10822), (4133, 10823)] {
            d.queue(at, Command::Eye(Track::Spline { id, mode: 0, scale: 1.0, faces: true }), 0);
            d.queue(at, Command::Transition(Change { kind: 0, out_ms: 1500, hold_ms: 0, in_ms: 1500 }), 0);
        }
        d.queue(14333, Command::ReleaseCamera, 0);
        d.begin(0, 0, 15333, 0, 0);
        d.set_ready();
    }

    #[test]
    fn a_landing_plays_from_the_worlds_first_frame_to_the_hand_back() {
        let mut d = Director::default();
        landing(&mut d);
        assert_eq!(states(&mut d), [(0, false)]);
        assert!(d.is_waiting());
        d.tick(false, true, 900);
        assert!(d.camera().is_none(), "the world is still loading");
        d.tick(true, false, 950);
        assert!(d.camera().is_none(), "an actor is");
        d.tick(true, true, 1000);
        assert!(!d.is_waiting() && d.is_locked(1000));
        assert_eq!(d.camera().unwrap().eye, Track::Spline { id: 10822, mode: 0, scale: 1.0, faces: true });
        assert!(d.hides(5, true) && d.hides(6, false) && !d.hides(ACTOR_BITS | 1, false));
        let o = d.overlay(SCREEN, 1000);
        assert_eq!((o.interface, o.bars, o.text, o.skips), (0.0, (86.0, 0.0), None, true));
        assert_eq!(states(&mut d), [(2, false)]);

        d.tick(true, true, 5133);
        let camera = d.camera().unwrap();
        assert_eq!((camera.since, camera.eye), (5133, Track::Spline { id: 10823, mode: 0, scale: 1.0, faces: true }));
        assert_eq!(d.overlay(SCREEN, 5133).text, Some((578488, false)));
        d.tick(true, true, 7401);
        assert_eq!(d.overlay(SCREEN, 7401).text, None);

        // It goes to black, and the game's camera is there when it comes back.
        d.tick(true, true, 15333);
        assert!(d.camera().unwrap().shows);
        assert_eq!(d.overlay(SCREEN, 15833).cover, Some([0.0, 0.0, 0.0, 0.5]));
        d.tick(true, true, 16333);
        assert!(!d.camera().unwrap().shows);
        assert_eq!(states(&mut d), [(1, false)]);
        assert!(!d.hides(5, true) && d.is_locked(16333));
        let o = d.overlay(SCREEN, 17083);
        assert!((o.cover.unwrap()[3] - 0.5).abs() < 1e-5 && (o.interface - 0.5).abs() < 1e-5);
        d.tick(true, true, 17833);
        assert_eq!(states(&mut d), [(3, false)]);
        assert!(!d.is_active() && !d.is_locked(17833));
        assert_eq!(d.overlay(SCREEN, 17833), Overlay { interface: 1.0, ..Overlay::default() });
    }

    #[test]
    fn escape_ends_it_and_the_actors_stay_until_the_picture_is_dark() {
        let mut d = Director::default();
        landing(&mut d);
        d.queue(0, Command::Actor(Actor { id: ACTOR_BITS | 1, ..Actor::default() }), 0);
        d.tick(true, true, 0);
        d.take_acts();
        assert!(d.escape(3000));
        let gone = Act::RemoveActor(ACTOR_BITS | 1);
        let acts = d.take_acts();
        assert!(acts.contains(&Act::State { state: 1, flag: false }) && !acts.contains(&gone));
        assert!(d.escape(3100), "nothing else hears it meanwhile");
        d.tick(true, true, 4000);
        assert!(d.take_acts().contains(&gone));
        d.tick(true, true, 5500);
        assert_eq!(states(&mut d), [(3, false)]);
        assert!(!d.escape(5500));
    }

    #[test]
    fn a_camera_that_waits_stays_dark_until_the_server_says() {
        let mut d = Director::default();
        d.begin(5, 0, 0, 0, 0);
        d.queue(0, Command::CreateCamera { flags: 1 | 4 | 8, exit: exit(3) }, 0);
        d.queue(100, Command::ReleaseCamera, 0);
        d.set_ready();
        d.tick(true, true, 0);
        assert_eq!(states(&mut d), [(0, false), (2, true)]);
        d.tick(true, true, 100);
        d.tick(true, true, 1100);
        assert_eq!(states(&mut d), [(4, false)]);
        d.tick(true, true, 9000);
        assert_eq!(d.overlay(SCREEN, 9000).cover, Some([1.0; 4]));
        // The player is moved meanwhile.
        d.relocate(1000, 9000);
        d.tick(true, true, 9000);
        assert_eq!(d.take_acts(), [Act::Covered]);
        d.release(9100);
        d.tick(true, true, 9200);
        assert!(d.camera().unwrap().shows, "not before the player is there");
        d.relocated(None, 1000, 9300);
        assert!(!d.camera().unwrap().shows);
        d.tick(true, true, 10800);
        assert_eq!(states(&mut d), [(3, false)]);
        assert!(d.is_active(), "with no length it goes on until it is ended");
    }

    #[test]
    fn a_camera_moves_over_and_an_end_makes_up_for_one_never_made() {
        let mut d = Director::default();
        d.begin(5, 1, 0, 0, 0);
        d.queue(0, Command::CreateCamera { flags: 1, exit: exit(1) }, 0);
        d.queue(10, Command::Transition(Change { kind: 1, out_ms: 1000, ..Change::default() }), 0);
        d.set_ready();
        d.tick(true, true, 0);
        d.tick(true, true, 10);
        assert!((d.camera().unwrap().moved(510) - 0.5).abs() < 1e-3);
        d.tick(true, true, 1010);
        assert_eq!(d.camera().unwrap().moved(1010), 1.0);
        // This one's Escape is for the camera alone.
        assert!(d.escape(2000) && d.camera().unwrap().returns());
        d.tick(true, true, 3000);
        assert!(d.camera().is_none() && d.is_active());

        let mut d = Director::default();
        d.begin(5, 2, 0, 0, 0);
        d.queue(500, Command::CreateCamera { flags: 1 | 4 | 8, exit: exit(0) }, 0);
        d.set_ready();
        d.tick(true, true, 0);
        d.take_acts();
        d.escape(1);
        assert_eq!(states(&mut d), [(2, true), (4, true), (3, true), (1, false)]);
    }

    #[test]
    fn a_hold_covers_the_picture_before_the_start() {
        let mut d = Director::default();
        d.begin(5, 0, 1000, 0, 0);
        d.queue(0, Command::AmbientEffects(false), 0);
        d.hold(2, 250, 300, 500);
        d.set_ready();
        d.tick(false, true, 0);
        assert_eq!(d.overlay(SCREEN, 0).cover, None);
        d.tick(true, true, 100);
        assert_eq!(d.overlay(SCREEN, 225).cover, Some([0.0, 0.0, 0.0, 0.5]));
        d.tick(true, true, 500);
        assert!(d.is_waiting());
        d.tick(true, true, 650);
        assert!(!d.is_waiting());
        d.tick(true, true, 1150);
        assert_eq!(d.overlay(SCREEN, 1150).cover, None);
    }

    #[test]
    fn times_can_count_from_a_later_start_and_units_can_be_kept() {
        let mut d = Director::default();
        d.begin(5, 0, 0, 0, 0);
        d.queue(0, Command::Visibility { unit: 0, hide: true, players_only: false }, 0);
        d.queue(0, Command::Visibility { unit: 7, hide: true, players_only: false }, 0);
        d.queue(0, Command::CreateCamera { flags: 1, exit: exit(0) }, 0);
        d.set_ready();
        d.tick(true, true, 100);
        assert!(!d.hides(7, false) && d.hides(8, false));
        d.queue(1000, Command::Rebase, 100);
        d.tick(true, true, 1100);
        d.queue(500, Command::ReleaseCamera, 1100);
        d.tick(true, true, 1599);
        assert!(d.camera().is_some());
        d.tick(true, true, 1600);
        assert!(d.camera().is_none() && !d.hides(8, false));
    }

    #[test]
    fn bars_leave_the_picture_wide() {
        assert_eq!(bars((1920.0, 1080.0)), (86.0, 0.0));
        assert_eq!(bars((1600.0, 1200.0)), (150.0, 0.0));
        assert_eq!(bars((2560.0, 1080.0)), (0.0, 320.0));
        let mut d = Director::default();
        d.set_bars(true, 500, 0);
        assert!((d.overlay(SCREEN, 250).interface - 0.5).abs() < 1e-5);
        assert!((d.widening(SCREEN, 600) - 1080.0 / 908.0).abs() < 1e-5);
        d.set_bars(false, 500, 1000);
        d.tick(true, true, 1500);
        assert_eq!(d.overlay(SCREEN, 1500).interface, 1.0);
    }
}
