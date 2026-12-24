//! The 3D stage of the PreGame screens: `PreGameLib.uScene`, a `Client.ScreenModelManager` (`FUN_14004dcf0`), and its
//! actors, each a `Client.ScreenModelActor` (`FUN_140049d20`). See `spec/rules/screen-model-stage.md`.
//!
//! [`Stage`] keeps what the scripts ask for: the map and its time of day, the camera, and by the script's number each
//! actor's model, place, sequences and clothes. Nothing here reads a file or draws. The host lends its models as a
//! [`StageHost`], poses and draws the actors each frame, and writes back where the followers came to stand
//! ([`Stage::set_world`]) and what the mouse is over ([`Stage::set_mouse_over`]); [`Stage::advance`] ends the
//! sequences, and [`LuaRuntime::fire_stage_events`] tells the scripts.
//!
//! `Apollo.ActorFixedWindow` hangs a window from an actor's attachment point ([`LuaRuntime::place_actor_windows`]).
//!
//! A figure's looks, sliders and slider codes are [`openstar_rules::customization`]'s
//! (`spec/rules/character-customization.md`): the natives here give them to the scripts, and put the looks' displays
//! among what the figure wears.

use std::cell::{Cell, Ref, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use mlua::{Lua, MetaMethod, Table, UserData, UserDataMethods, Value};
use openstar_rules::customization::{self, Availability, CodeError, CodeReport, Customizations};
use openstar_ui::WindowId;

use crate::window::{color_arg, ui};
use crate::world_window::ScreenPoint;
use crate::LuaRuntime;

/// An actor, whatever number the script gave it: a number is taken again by the next actor added under it, and the
/// handles to the one before then name nothing.
pub type ActorId = u64;

/// A transform, by columns.
pub type Matrix = [f32; 16];

pub const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// `Default_Stand`: the default sequence (`+0x13e8`, set in `FUN_140048490`).
pub const DEFAULT_SEQUENCE: u32 = 150;
/// The sequence slots an actor has (`+0x13f0`, 0x18 bytes each).
pub const SLOTS: usize = 4;
/// `ItemSlot.tbl` 20 `WeaponPrimary`.
const WEAPON_SLOT: u32 = 20;
/// The gear slots a creation row or gear set clears first (`FUN_140049cd0`).
const GEAR_SLOTS: std::ops::RangeInclusive<u32> = 1..=20;

/// What an actor is drawn as.
#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    /// `AddActorByFile`: a model file.
    File(Rc<str>),
    /// `AddActorByRaceGenderClass`: a race's body, dressed.
    Figure,
}

/// An item shown on a figure, by `ItemDisplay` id with its colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Dress {
    pub display: u32,
    pub color_set: u32,
    pub dye: u32,
}

/// Everything a figure is built from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Figure {
    /// The customization (`+0x20`): its race, sex and faction (`+0x1314`, `+0x1318`, `+0x131c`), the looks chosen and
    /// the sliders.
    pub custom: customization::Figure,
    /// By `ItemSlot`, the body's own (skin, face, hair) with the gear.
    pub dress: BTreeMap<u32, Dress>,
    /// The changes to the face's bones a roster character came with (`+0x1328`), in place of the sliders'.
    pub character_bones: Option<Vec<f32>>,
}

impl Figure {
    /// A new actor's (`FUN_1400488d0`): of no faction until a script gives it one.
    fn new(tables: &Customizations, race: u32, gender: u32) -> Figure {
        let mut out = Figure { custom: customization::Figure::new(tables, race, gender, 0), ..Figure::default() };
        out.show_customization(tables);
        out
    }

    /// A roster character's, in these clothes and with these changes to its face's bones.
    pub fn character(race: u32, gender: u32, dress: impl IntoIterator<Item = (u32, Dress)>, bones: Vec<f32>) -> Figure {
        Figure {
            custom: customization::Figure::new(&Customizations::default(), race, gender, 0),
            dress: dress.into_iter().filter(|(_, d)| d.display != 0).collect(),
            character_bones: Some(bones),
        }
    }

    /// Give the costume the displays of the looks and the sliders' changes (`FUN_14002f5d0`, `FUN_14002fe90`,
    /// `FUN_140030080`): a slot the looks can fill but do not now is emptied, and one they have no display for stays.
    fn show_customization(&mut self, tables: &Customizations) {
        for shown in self.custom.visuals(tables) {
            match shown.display {
                0 => self.dress.remove(&shown.slot),
                display => self.dress.insert(shown.slot, Dress { display, ..Dress::default() }),
            };
        }
        self.character_bones = None;
    }
}

/// What an actor hangs from (`+0x13b0`, `+0x13dc`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leader {
    pub actor: ActorId,
    /// `ModelAttachment` id.
    pub point: u32,
    /// `FollowActor` (`+0x13d8`) rather than `AttachToActor`.
    pub follows: bool,
}

/// A sequence in one of an actor's slots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Play {
    /// `ModelSequence.tbl` id.
    pub sequence: u32,
    /// The bone priority class it plays with (the play's parameter 4).
    pub class: u32,
    /// Played again at its end (`+0x13f8`), and whether its end is told (`+0x13fc`).
    pub loops: bool,
    pub tells: bool,
    pub speed: f32,
    /// How far in it starts, 0 to 1 of its length.
    pub from: f32,
    /// Which of the model's variants of the sequence plays.
    pub seed: u16,
    /// Grows with every play of the stage's, so that a sequence started over is told from the one before.
    pub serial: u64,
    /// The actor's default sequence, which its weapon changes (`FUN_140048880`).
    pub default: bool,
}

impl Play {
    /// Where the sequence starts and how long it takes to end, ms, for one of `length` ms (`FUN_140049a80` and
    /// `FUN_1402f80c0`): backwards at a negative speed, from the end when it was to start at 0, and never ending at 0.
    pub fn span(&self, length: f32) -> (f32, Option<f32>) {
        let last = (length - 1.0).max(0.0);
        let mut from = if self.from > 0.0 { (last * self.from).trunc().min(last) } else { 0.0 };
        if self.speed < 0.0 && from == 0.0 {
            from = length;
        }
        let left = match self.speed {
            s if s > 1e-5 => Some((length - from) / s),
            s if s < -1e-5 => Some(from / -s),
            _ => None,
        };
        (from, left)
    }
}

/// An actor on the stage.
#[derive(Debug, Clone)]
pub struct Actor {
    pub id: ActorId,
    /// The number the script gave it.
    pub number: i32,
    pub body: Body,
    pub figure: Figure,
    /// Where it stands (`+0x1350`): as `SetPosition` put it, or where its leader's point was last.
    pub world: Matrix,
    pub leader: Option<Leader>,
    pub plays: [Option<Play>; SLOTS],
    /// When each of `plays` began on the stage's clock, ms; `None` until the host has its model.
    begun: [Option<(u64, f64)>; SLOTS],
    pub default_sequence: u32,
    /// The weapon in the hand rather than put away.
    pub weapon_drawn: bool,
    /// `SetMouseInteraction` (`+0x13d0`).
    pub mouse: bool,
    /// `SetHighlightColor`, R, G, B, A.
    pub highlight: [f32; 4],
}

impl Actor {
    /// One that has just been added, standing at `world`.
    pub fn standing(id: ActorId, number: i32, leader: Option<Leader>, world: Matrix) -> Actor {
        Actor {
            id,
            number,
            body: Body::Figure,
            figure: Figure::default(),
            world,
            leader,
            plays: [None; SLOTS],
            begun: [None; SLOTS],
            default_sequence: DEFAULT_SEQUENCE,
            weapon_drawn: false,
            mouse: false,
            highlight: [1.0; 4],
        }
    }

    /// When what plays in `slot` began on the stage's clock, ms, once it has.
    pub fn began(&self, slot: usize) -> Option<f64> {
        let (play, (serial, at)) = (self.plays[slot]?, self.begun[slot]?);
        (serial == play.serial).then_some(at)
    }
}

/// The view the stage is seen from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub eye: [f32; 3],
    pub at: [f32; 3],
    pub up: [f32; 3],
}

/// The manager's camera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StageCamera {
    /// `AttachCamera`: the actor whose model's camera (by `ModelCamera` id) it is (`+0x18`, `+0x20`).
    pub attached: Option<(ActorId, u32)>,
    /// `SetCameraPosition`'s view (`+0x30`), or the last an attached camera gave.
    pub view: View,
    /// The vertical field of view, radians, and the planes (`+0x24`, `+0x28`, `+0x2c`).
    pub fov: f32,
    pub near: f32,
    pub far: f32,
}

/// What the stage has to tell the scripts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StageEvent {
    /// `AnimationFinished(actor, nSlot, nSequence)`.
    Finished { actor: ActorId, slot: usize, sequence: u32 },
    /// `ActorClicked(actor, bDoubleClick)`.
    Clicked { actor: ActorId, double: bool },
    /// `ActorMouseEnter(actor)`, `ActorMouseExit(actor)`.
    Entered(ActorId),
    Left(ActorId),
}

/// What the host lends the stage: its data and the models as it last posed them.
pub trait StageHost {
    /// Whether `World.tbl` map `id` can be shown.
    fn has_map(&self, id: u32) -> bool;
    /// Whether the model file at `path` can be read.
    fn has_file(&self, path: &str) -> bool;
    /// Whether `Race.tbl` has a body for this race and sex.
    fn has_body(&self, race: u32, gender: u32) -> bool;
    /// The gear of a `CharacterCreation.tbl` row, as (`ItemSlot`, `ItemDisplay`): its equippable items.
    fn creation_gear(&self, id: u32) -> Option<Vec<(u32, u32)>>;
    /// The gear of the `CharacterCreationArmorSet.tbl` row of a `creationGearSetEnum` and class.
    fn gear_set(&self, set: u32, class: u32) -> Option<Vec<(u32, u32)>>;
    /// Whether the actor's model is up.
    fn is_drawable(&self, actor: ActorId) -> bool;
    /// Attachment point `point` of the actor's model in the world, `None` without one.
    fn point(&self, actor: ActorId, point: u32) -> Option<Matrix>;
    /// The length, ms, of what the actor's model plays for `play`; `None` while it has no model.
    fn length(&self, actor: ActorId, play: &Play) -> Option<f32>;
    /// Where a place of the stage is on the screen.
    fn project(&self, at: [f32; 3]) -> ScreenPoint;
    /// The customization tables, empty ones without the data.
    fn customizations(&self) -> Rc<Customizations>;
    /// The races and classes the account can create, for `SetBySliderCodes`.
    fn availability(&self) -> Rc<Availability>;
    /// A `LocalizedText.tbl` text.
    fn text(&self, id: u32) -> String;
}

struct State {
    map: Option<u32>,
    time_of_day: u32,
    camera: StageCamera,
    /// By the script's number, which is also the order the client goes through them.
    actors: BTreeMap<i32, Actor>,
    events: Vec<StageEvent>,
    /// The number of the actor under the mouse this frame and last (`+0x1c8`, `+0x1cc`).
    over: Option<i32>,
    told_over: Option<i32>,
    last_id: ActorId,
    last_serial: u64,
    seed: u32,
}

impl State {
    fn actor(&self, id: ActorId) -> Option<&Actor> {
        self.actors.values().find(|a| a.id == id)
    }

    fn actor_mut(&mut self, id: ActorId) -> Option<&mut Actor> {
        self.actors.values_mut().find(|a| a.id == id)
    }

    /// `FUN_1401ae6a0(0, 0xffff)`.
    fn seed(&mut self) -> u16 {
        self.seed = self.seed.wrapping_mul(214_013).wrapping_add(2_531_011);
        (self.seed >> 16) as u16
    }

    fn play(&mut self, sequence: u32) -> Play {
        self.last_serial += 1;
        let (seed, serial) = (self.seed(), self.last_serial);
        Play { sequence, class: 1, loops: true, tells: false, speed: 1.0, from: 0.0, seed, serial, default: false }
    }

    fn default_play(&mut self, sequence: u32) -> Play {
        Play { default: true, ..self.play(sequence) }
    }

    /// `FUN_140049770`: the actor lets its leader go and stays where it is, its own transform taken along with the
    /// point's. A follower's transform is the point's already, so it ends up at the point's applied twice, as in the
    /// client.
    fn let_go(&mut self, host: &dyn StageHost, id: ActorId) {
        let Some(leader) = self.actor(id).and_then(|a| a.leader) else { return };
        let point = if leader.point != 0 { host.point(leader.actor, leader.point) } else { None };
        let Some(a) = self.actor_mut(id) else { return };
        a.leader = None;
        if let Some(point) = point {
            a.world = product(&point, &a.world);
        }
    }

    /// `FUN_1400485e0`: the actor goes, and lets go of what it hangs from, what hangs from it and the camera.
    fn destroy(&mut self, host: &dyn StageHost, number: i32) {
        let Some(id) = self.actors.get(&number).map(|a| a.id) else { return };
        let hanging: Vec<ActorId> =
            self.actors.values().filter(|a| a.leader.is_some_and(|l| l.actor == id)).map(|a| a.id).collect();
        for a in hanging {
            self.let_go(host, a);
        }
        self.actors.remove(&number);
        if self.camera.attached.is_some_and(|(a, _)| a == id) {
            self.camera.attached = None;
        }
    }
}

/// The stage and its host.
pub struct Stage {
    state: RefCell<State>,
    host: RefCell<Rc<dyn StageHost>>,
    /// `set_lead`.
    lead: Cell<f64>,
}

impl Default for Stage {
    fn default() -> Stage {
        Stage::new(Rc::new(EmptyHost))
    }
}

/// The host of a stage nothing shows: no map, so no actors.
struct EmptyHost;

impl StageHost for EmptyHost {
    fn has_map(&self, _: u32) -> bool {
        false
    }
    fn has_file(&self, _: &str) -> bool {
        false
    }
    fn has_body(&self, _: u32, _: u32) -> bool {
        false
    }
    fn creation_gear(&self, _: u32) -> Option<Vec<(u32, u32)>> {
        None
    }
    fn gear_set(&self, _: u32, _: u32) -> Option<Vec<(u32, u32)>> {
        None
    }
    fn is_drawable(&self, _: ActorId) -> bool {
        false
    }
    fn point(&self, _: ActorId, _: u32) -> Option<Matrix> {
        None
    }
    fn length(&self, _: ActorId, _: &Play) -> Option<f32> {
        None
    }
    fn project(&self, _: [f32; 3]) -> ScreenPoint {
        ScreenPoint::default()
    }
    fn customizations(&self) -> Rc<Customizations> {
        Rc::default()
    }
    fn availability(&self) -> Rc<Availability> {
        Rc::default()
    }
    fn text(&self, _: u32) -> String {
        String::new()
    }
}

impl Stage {
    pub fn new(host: Rc<dyn StageHost>) -> Stage {
        // FUN_14004c8c0: 65 degrees, 0.1 to 300, looking at the origin.
        let camera = StageCamera {
            attached: None,
            view: View { eye: [0.0, 0.0, 3.0], at: [0.0; 3], up: [0.0, 1.0, 0.0] },
            fov: 65f32.to_radians(),
            near: 0.1,
            far: 300.0,
        };
        Stage {
            state: RefCell::new(State {
                map: None,
                time_of_day: 0,
                camera,
                actors: BTreeMap::new(),
                events: Vec::new(),
                over: None,
                told_over: None,
                last_id: 0,
                last_serial: 0,
                seed: 1,
            }),
            host: RefCell::new(host),
            lead: Cell::new(0.0),
        }
    }

    fn host(&self) -> Rc<dyn StageHost> {
        Rc::clone(&self.host.borrow())
    }

    /// `SetMap`'s map, if it can be shown.
    pub fn map(&self) -> Option<u32> {
        self.state.borrow().map
    }

    /// Seconds from midnight.
    pub fn time_of_day(&self) -> u32 {
        self.state.borrow().time_of_day
    }

    pub fn camera(&self) -> StageCamera {
        self.state.borrow().camera
    }

    /// The view an attached camera gave: it stays when the camera is let go.
    pub fn set_view(&self, view: View) {
        self.state.borrow_mut().camera.view = view;
    }

    /// Have the sequences that loop begin `ms` in, for captures of a certain moment.
    pub fn set_lead(&self, ms: f64) {
        self.lead.set(ms);
    }

    /// The actors, by the script's numbers.
    pub fn actors(&self) -> Ref<'_, BTreeMap<i32, Actor>> {
        Ref::map(self.state.borrow(), |s| &s.actors)
    }

    /// Where the host found a follower to stand.
    pub fn set_world(&self, actor: ActorId, world: Matrix) {
        if let Some(a) = self.state.borrow_mut().actor_mut(actor) {
            a.world = world;
        }
    }

    /// `RemoveAllActors` (`FUN_14004ce60`), which also lets the camera go.
    pub fn clear(&self) {
        let mut s = self.state.borrow_mut();
        s.actors.clear();
        s.camera.attached = None;
    }

    /// The actor's figure in the clothes of a roster character: every slot's visual and the body's bone values
    /// (`CharacterScreenLib.ApplyCharacterToActor`, `FUN_140027380`).
    pub fn apply_character(&self, actor: ActorId, character: &Figure) {
        if let Some(a) = self.state.borrow_mut().actor_mut(actor) {
            a.figure.dress.clone_from(&character.dress);
            a.figure.character_bones.clone_from(&character.character_bones);
        }
    }

    /// The figure of an actor that is one, for `CreateCharacter` and the costume windows.
    pub fn figure(&self, actor: ActorId) -> Option<Figure> {
        let s = self.state.borrow();
        s.actor(actor).filter(|a| a.body == Body::Figure).map(|a| a.figure.clone())
    }

    /// What a `CharacterCreation.tbl` row wears.
    pub(crate) fn creation_gear(&self, id: u32) -> Option<Vec<(u32, u32)>> {
        self.host().creation_gear(id)
    }

    /// The customization tables the figures are of.
    pub fn customizations(&self) -> Rc<Customizations> {
        self.host().customizations()
    }

    /// The actor under the mouse, to highlight.
    pub fn mouse_over(&self) -> Option<ActorId> {
        let s = self.state.borrow();
        s.over.and_then(|n| s.actors.get(&n)).map(|a| a.id)
    }

    /// What the mouse is over this frame: an actor that takes the mouse, or nothing (`FUN_14004d900`,
    /// `FUN_14004c470`). The change is told, the one left first (`FUN_14004d360`).
    pub fn set_mouse_over(&self, actor: Option<ActorId>) {
        let s = &mut *self.state.borrow_mut();
        s.over = actor.and_then(|id| s.actor(id)).filter(|a| a.mouse).map(|a| a.number);
        if s.over == s.told_over {
            return;
        }
        let id = |n: Option<i32>| n.and_then(|n| s.actors.get(&n)).map(|a| a.id);
        let (left, entered) = (id(s.told_over), id(s.over));
        s.events.extend(left.map(StageEvent::Left));
        s.events.extend(entered.map(StageEvent::Entered));
        s.told_over = s.over;
    }

    /// The left mouse button came up, or went down for a double click, where no window took it
    /// (`FUN_14004d2b0`: `WM_LBUTTONUP` and `WM_LBUTTONDBLCLK`).
    pub fn click(&self, double: bool) {
        if let Some(actor) = self.mouse_over() {
            self.state.borrow_mut().events.push(StageEvent::Clicked { actor, double });
        }
    }

    /// Move the clock on to `now_ms`: a sequence that comes to its end starts over, or gives way to the actor's
    /// default one (`FUN_140048710`). One whose model is still loading begins when it is there (`FUN_1400493b0`).
    pub fn advance(&self, now_ms: f64) {
        let host = self.host();
        let s = &mut *self.state.borrow_mut();
        let mut ended = Vec::new();
        for a in s.actors.values_mut() {
            for slot in 0..SLOTS {
                let Some(play) = a.plays[slot] else { continue };
                let Some(length) = host.length(a.id, &play) else { continue };
                let begun = match a.begun[slot] {
                    Some((serial, at)) if serial == play.serial => at,
                    _ => {
                        let lead = if play.loops { self.lead.get().rem_euclid(f64::from(length.max(1.0))) } else { 0.0 };
                        a.begun[slot] = Some((play.serial, now_ms - lead));
                        now_ms - lead
                    }
                };
                if play.span(length).1.is_some_and(|left| now_ms - begun >= f64::from(left)) && now_ms > begun {
                    ended.push((a.number, slot, play));
                }
            }
        }
        for (number, slot, play) in ended {
            let default = s.actors[&number].default_sequence;
            let next = if play.loops {
                let next = s.play(play.sequence);
                Some(Play { class: play.class, tells: play.tells, speed: play.speed, default: play.default, ..next })
            } else if slot == 0 {
                Some(s.default_play(default))
            } else {
                None
            };
            let actor = s.actors.get_mut(&number).expect("listed");
            actor.plays[slot] = next;
            if play.tells {
                s.events.push(StageEvent::Finished { actor: actor.id, slot, sequence: play.sequence });
            }
        }
    }

    fn take_events(&self) -> Vec<StageEvent> {
        std::mem::take(&mut self.state.borrow_mut().events)
    }

    /// `FUN_14004cf30`: the actors go and the map is loaded.
    fn set_map(&self, id: u32) {
        self.clear();
        let shown = self.host().has_map(id);
        self.state.borrow_mut().map = shown.then_some(id);
    }

    /// An actor under `number`, in place of the one that has it. None without a map.
    fn add(&self, number: i32, body: Body, figure: Figure) -> Option<ActorId> {
        let host = self.host();
        let s = &mut *self.state.borrow_mut();
        if number == 0 || s.map.is_none() {
            return None;
        }
        s.destroy(&*host, number);
        s.last_id += 1;
        let id = s.last_id;
        let stand = s.default_play(DEFAULT_SEQUENCE);
        let plays = [Some(stand), None, None, None];
        let actor = Actor { body, figure, plays, ..Actor::standing(id, number, None, IDENTITY) };
        s.actors.insert(number, actor);
        Some(id)
    }

    /// `FUN_140049900`: hang the actor from `leader`'s point, or from nothing at the origin.
    fn hang(&self, actor: ActorId, leader: Option<ActorId>, point: u32, follows: bool) {
        let s = &mut *self.state.borrow_mut();
        let leader = leader.filter(|&l| s.actor(l).is_some()).map(|actor| Leader { actor, point, follows });
        if let Some(a) = s.actor_mut(actor) {
            (a.world, a.leader) = (IDENTITY, leader);
        }
    }

    /// The gear of a creation row or gear set in place of what the figure wears.
    fn wear(&self, actor: ActorId, gear: Option<Vec<(u32, u32)>>) {
        let mut s = self.state.borrow_mut();
        let (Some(gear), Some(a)) = (gear, s.actor_mut(actor)) else { return };
        a.figure.dress.retain(|slot, _| !GEAR_SLOTS.contains(slot));
        let gear = gear.into_iter().filter(|&(_, display)| display != 0);
        a.figure.dress.extend(gear.map(|(slot, display)| (slot, Dress { display, ..Dress::default() })));
    }
}

/// `a` after `b`.
fn product(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|i| (0..4).map(|k| a[i % 4 + 4 * k] * b[i / 4 * 4 + k]).sum())
}

/// `SetPosition`'s transform (`FUN_14004a040`): scaled, turned about x, y and z in turn by degrees, and moved.
fn placed(scale: f32, at: [f32; 3], turn: [f32; 3]) -> Matrix {
    let [(sx, cx), (sy, cy), (sz, cz)] = turn.map(|a| a.to_radians().sin_cos());
    let s = scale;
    [
        s * cz * cy, s * sz * cy, s * -sy, 0.0,
        s * (cz * sy * sx - sz * cx), s * (sz * sy * sx + cz * cx), s * cy * sx, 0.0,
        s * (sz * sx + cz * sy * cx), s * (sz * sy * cx - cz * sx), s * cy * cx, 0.0,
        at[0], at[1], at[2], 1.0,
    ]
}

// --- Lua ---

/// A `Client.ScreenModelActor`. On an actor that is gone every method does nothing.
#[derive(Clone)]
struct LuaActor {
    stage: Rc<Stage>,
    id: ActorId,
}

/// A `Client.ScreenModelManager`.
struct LuaManager(Rc<Stage>);

/// `PreGameLib.uScene`.
pub(crate) fn manager(lua: &Lua, stage: &Rc<Stage>) -> mlua::Result<Value> {
    lua.set_app_data(Rc::clone(stage));
    lua.create_userdata(LuaManager(Rc::clone(stage))).map(Value::UserData)
}

/// The actor a value names, if it is still there.
pub fn actor_arg(v: &Value) -> Option<ActorId> {
    let Value::UserData(ud) = v else { return None };
    let actor = ud.borrow::<LuaActor>().ok()?;
    let there = actor.stage.state.borrow().actor(actor.id).is_some();
    there.then_some(actor.id)
}

fn push(lua: &Lua, stage: &Rc<Stage>, id: Option<ActorId>) -> mlua::Result<Value> {
    let Some(id) = id else { return Ok(Value::Nil) };
    lua.create_userdata(LuaActor { stage: Rc::clone(stage), id }).map(Value::UserData)
}

/// A `Vector3` argument.
fn vector(v: &Value) -> Option<[f32; 3]> {
    let Value::Table(t) = v else { return None };
    Some([t.get("x").ok()?, t.get("y").ok()?, t.get("z").ok()?])
}

fn vector3(lua: &Lua, [x, y, z]: [f32; 3]) -> mlua::Result<Value> {
    lua.globals().get::<Table>("Vector3")?.get::<mlua::Function>("New")?.call((x, y, z))
}

/// A number argument, `None` for another value.
fn given(v: &Value) -> Option<f64> {
    match v {
        Value::Integer(i) => Some(*i as f64),
        Value::Number(n) => Some(*n),
        _ => None,
    }
}

/// An integer argument as the client reads it, 0 for another value.
fn number(v: &Value) -> i64 {
    given(v).map_or(0, |n| n as i64)
}

/// Lua's truth of a value.
fn truth(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

impl UserData for LuaManager {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_14004dfc0: nil when the file cannot be read.
        m.add_method("AddActorByFile", |lua, this, (n, path): (Value, Option<String>)| {
            let path = path.unwrap_or_default();
            if !this.0.host().has_file(&path) {
                log::warn!(target: "lua", "AddActorByFile: no model {path:?}");
                return Ok(Value::Nil);
            }
            push(lua, &this.0, this.0.add(number(&n) as i32, Body::File(path.into()), Figure::default()))
        });
        // FUN_14004e250. The class does not reach the customization, whose own stays 0x17, none: `SetBySliderCodes`
        // is told it by the script. PROVISIONAL: it is told apart as 1, 10, 11 and 12 or any other (the display's
        // `+0x14`), whose use was not read; it changes nothing here.
        m.add_method("AddActorByRaceGenderClass", |lua, this, (n, race, gender, _class): (Value, Value, Value, Value)| {
            let (race, gender) = (number(&race) as u32, number(&gender) as u32);
            if !this.0.host().has_body(race, gender) {
                log::warn!(target: "lua", "AddActorByRaceGenderClass: no body for race {race}, gender {gender}");
                return Ok(Value::Nil);
            }
            let figure = Figure::new(&this.0.customizations(), race, gender);
            push(lua, &this.0, this.0.add(number(&n) as i32, Body::Figure, figure))
        });
        // FUN_14004e540.
        m.add_method("GetActor", |lua, this, n: Value| {
            let id = this.0.actors().get(&(number(&n) as i32)).map(|a| a.id);
            push(lua, &this.0, id)
        });
        // FUN_14004e640: lets an attached camera go.
        m.add_method("SetCameraPosition", |_, this, (eye, at, up): (Value, Value, Value)| {
            let camera = &mut this.0.state.borrow_mut().camera;
            camera.attached = None;
            camera.view = View {
                eye: vector(&eye).unwrap_or([0.0, 0.0, 3.0]),
                at: vector(&at).unwrap_or_default(),
                up: vector(&up).unwrap_or([0.0, 1.0, 0.0]),
            };
            Ok(())
        });
        // FUN_14004eb60: degrees, then the two planes.
        m.add_method("SetCameraFoVNearFar", |_, this, (fov, near, far): (f32, f32, f32)| {
            let camera = &mut this.0.state.borrow_mut().camera;
            (camera.fov, camera.near, camera.far) = (fov.to_radians(), near, far);
            Ok(())
        });
        // FUN_14004ec40.
        m.add_method("SetMap", |_, this, id: Value| {
            this.0.set_map(number(&id) as u32);
            Ok(())
        });
        // FUN_14004ece0.
        m.add_method("RemoveAllActors", |_, this, ()| {
            this.0.clear();
            Ok(())
        });
        // FUN_14004ed30: the map's, so nothing without one.
        m.add_method("SetMapTimeOfDay", |_, this, seconds: Value| {
            let s = &mut *this.0.state.borrow_mut();
            if s.map.is_some() {
                s.time_of_day = number(&seconds) as u32;
            }
            Ok(())
        });
    }
}

impl LuaActor {
    /// `f` on the actor, `None` when it is gone.
    fn with<R>(&self, f: impl FnOnce(&mut Actor) -> R) -> Option<R> {
        self.stage.state.borrow_mut().actor_mut(self.id).map(f)
    }

    /// `f` on the actor when it is a figure (the display at `+0x10`), `None` for a file's.
    fn figure<R>(&self, f: impl FnOnce(&mut Actor) -> R) -> Option<R> {
        self.with(|a| (a.body == Body::Figure).then(|| f(a))).flatten()
    }
}

impl UserData for LuaActor {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_140049fb0: the same actor.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            let id = |v: &Value| match v {
                Value::UserData(ud) => ud.borrow::<LuaActor>().ok().map(|a| a.id),
                _ => None,
            };
            Ok(id(&a).is_some() && id(&a) == id(&b))
        });
        // FUN_14004a040: nothing without a place. The actor lets its leader go.
        m.add_method("SetPosition", |_, this, (scale, at, turn): (Value, Value, Value)| {
            let Some(at) = vector(&at) else { return Ok(()) };
            let world = placed(given(&scale).unwrap_or(1.0) as f32, at, vector(&turn).unwrap_or_default());
            this.with(|a| (a.world, a.leader) = (world, None));
            Ok(())
        });
        // FUN_14004a520 and FUN_14004a620, both FUN_140049900.
        m.add_method("FollowActor", |_, this, (leader, point): (Value, Value)| {
            this.stage.hang(this.id, actor_arg(&leader), number(&point) as u32, true);
            Ok(())
        });
        m.add_method("AttachToActor", |_, this, (leader, point): (Value, Value)| {
            this.stage.hang(this.id, actor_arg(&leader), number(&point) as u32, false);
            Ok(())
        });
        // FUN_14004a720 -> FUN_140049a80: Animate(nSlot, nSequence, nPriorityClass, bLoop, bTellEnd, fSpeed, fFrom).
        m.add_method(
            "Animate",
            |_, this, (slot, sequence, class, loops, tells, speed, from): (Value, Value, Value, Value, Value, Value, Value)| {
                let slot = given(&slot).unwrap_or(1.0) as usize;
                let is = |v: &Value| matches!(v, Value::Boolean(true));
                let s = &mut *this.stage.state.borrow_mut();
                if slot >= SLOTS || s.actor(this.id).is_none() {
                    return Ok(());
                }
                let play = Play {
                    class: given(&class).unwrap_or(1.0) as u32,
                    loops: is(&loops),
                    tells: is(&tells),
                    speed: given(&speed).unwrap_or(1.0) as f32,
                    from: given(&from).unwrap_or(0.0) as f32,
                    ..s.play(given(&sequence).map_or(DEFAULT_SEQUENCE, |n| n as u32))
                };
                let host = this.stage.host();
                let a = s.actor_mut(this.id).expect("checked");
                // A slot above the first takes only what the model has.
                if slot != 0 && host.length(a.id, &play).is_none() && host.is_drawable(a.id) {
                    return Ok(());
                }
                a.plays[slot] = Some(play);
                Ok(())
            },
        );
        // FUN_14004bc80. It shows once a sequence gives way to it.
        m.add_method("SetDefaultSequence", |_, this, sequence: Value| {
            let sequence = Some(number(&sequence) as u32).filter(|&s| s != 0).unwrap_or(DEFAULT_SEQUENCE);
            this.with(|a| a.default_sequence = sequence);
            Ok(())
        });
        // FUN_14004ad10.
        m.add_method("AttachCamera", |_, this, camera: Value| {
            let s = &mut *this.stage.state.borrow_mut();
            if s.actor(this.id).is_some() {
                s.camera.attached = Some((this.id, number(&camera) as u32));
            }
            Ok(())
        });
        // FUN_14004b040.
        m.add_method("Remove", |_, this, ()| {
            let host = this.stage.host();
            let s = &mut *this.stage.state.borrow_mut();
            if let Some(number) = s.actor(this.id).map(|a| a.number) {
                s.destroy(&*host, number);
            }
            Ok(())
        });
        // FUN_14004b0a0.
        m.add_method("IsDrawable", |_, this, ()| Ok(this.with(|_| ()).map(|()| this.stage.host().is_drawable(this.id))));

        // FUN_14004adb0 and FUN_14004aed0. A row that is not there changes nothing.
        m.add_method("SetItemsByCreationId", |_, this, id: Value| {
            if this.figure(|_| ()).is_some() {
                this.stage.wear(this.id, this.stage.host().creation_gear(number(&id) as u32));
            }
            Ok(())
        });
        m.add_method("SetItemsByCreationGearSet", |_, this, (set, class): (Value, Value)| {
            if this.figure(|_| ()).is_some() {
                this.stage.wear(this.id, this.stage.host().gear_set(number(&set) as u32, number(&class) as u32));
            }
            Ok(())
        });
        // FUN_14004b2b0: true puts the weapon in the hand, whatever the name says (the display's sheathed bits,
        // `+0xc44`, are cleared for true and set for false or nil).
        m.add_method("SetWeaponSheath", |_, this, drawn: Value| {
            this.figure(|a| a.weapon_drawn = truth(&drawn));
            Ok(())
        });
        // FUN_14004bd20: nil for a file's.
        m.add_method("IsWeaponEquipped", |_, this, ()| {
            Ok(this.figure(|a| a.figure.dress.contains_key(&WEAPON_SLOT)))
        });

        // FUN_14004bdc0: pixels, and the depth 0 to 1; the origin's for a point the model lacks.
        m.add_method("GetAttachPointOnScreen", |lua, this, point: Value| {
            if this.with(|_| ()).is_none() {
                return Ok(Value::Nil);
            }
            let host = this.stage.host();
            let at = host.point(this.id, number(&point) as u32).map_or([0.0; 3], |m| [m[12], m[13], m[14]]);
            let p = host.project(at);
            vector3(lua, [p.x, p.y, p.depth])
        });
        // FUN_14004c020 and FUN_14004c0b0.
        m.add_method("SetMouseInteraction", |_, this, on: Value| {
            this.with(|a| a.mouse = truth(&on));
            Ok(())
        });
        m.add_method("SetHighlightColor", |lua, this, colour: Value| {
            let colour = color_arg(lua, &colour).map_or([1.0; 4], |c| c.to_array());
            this.with(|a| a.highlight = colour);
            Ok(())
        });

        // FUN_14004b1d0 and the getters FUN_14004c150, FUN_14004c1d0 and FUN_14004c250. The looks are the faction's
        // first again, the sliders stay.
        m.add_method("SetFaction", |_, this, faction: Value| {
            let tables = this.stage.customizations();
            this.with(|a| {
                a.figure.custom.set_faction(&tables, number(&faction) as u32);
                if a.body == Body::Figure {
                    a.figure.show_customization(&tables);
                }
            });
            Ok(())
        });
        m.add_method("GetFaction", |_, this, ()| Ok(this.with(|a| a.figure.custom.faction())));
        m.add_method("GetRace", |_, this, ()| Ok(this.with(|a| a.figure.custom.race())));
        m.add_method("GetGender", |_, this, ()| Ok(this.with(|a| a.figure.custom.sex())));

        // The customization. FUN_14004a960: not clamped; nothing for another slider, and no answer.
        m.add_method("SetBone", |_, this, (slider, value): (Value, Value)| {
            let slider = given(&slider).map_or(-1, |n| n as i64);
            this.figure(|a| {
                if usize::try_from(slider).is_ok_and(|s| a.figure.custom.set_bone(s, given(&value).unwrap_or(0.0) as f32)) {
                    a.figure.character_bones = None;
                }
            });
            Ok(())
        });
        // FUN_14004aad0: whether the figure changed by it.
        m.add_method("SetLook", |_, this, (slider, value): (Value, Value)| {
            let tables = this.stage.customizations();
            Ok(this.figure(|a| {
                let changed = a.figure.custom.set_look(&tables, number(&slider) as u32, number(&value) as u32);
                if changed {
                    a.figure.show_customization(&tables);
                }
                changed
            }))
        });
        // FUN_14004aa60.
        m.add_method("GetBones", |lua, this, ()| {
            let (host, tables) = (this.stage.host(), this.stage.customizations());
            let Some(bones) = this.figure(|a| a.figure.custom.bones(&tables)) else { return Ok(None) };
            let list = lua.create_table()?;
            for bone in bones {
                let t = lua.create_table()?;
                t.set("sliderId", bone.slider_id)?;
                t.set("name", host.text(bone.name))?;
                t.set("value", bone.value)?;
                list.push(t)?;
            }
            Ok(Some(list))
        });
        // FUN_14004ac30.
        m.add_method("GetLooks", |lua, this, ()| {
            let (host, tables) = (this.stage.host(), this.stage.customizations());
            let Some(looks) = this.figure(|a| a.figure.custom.looks(&tables)).flatten() else { return Ok(None) };
            let list = lua.create_table()?;
            for look in looks {
                let t = lua.create_table()?;
                t.set("sliderId", look.slider_id)?;
                t.set("name", host.text(look.name))?;
                t.set("nDisplayIndex", look.display_index)?;
                t.set("count", look.values.len())?;
                t.set("values", look.values)?;
                t.set("valueIdx", look.value_index)?;
                list.push(t)?;
            }
            Ok(Some(list))
        });
        // FUN_14004aca0.
        m.add_method("GetLookIndexes", |_, this, ()| {
            let tables = this.stage.customizations();
            Ok(this.figure(|a| a.figure.custom.look_indexes(&tables)).flatten())
        });
        // FUN_14004b360.
        m.add_method("GetSliderCodes", |_, this, ()| Ok(this.figure(|a| a.figure.custom.slider_codes())));
        // FUN_14004bb50.
        m.add_method("GetPresetSliderCodes", |lua, this, ()| {
            let tables = this.stage.customizations();
            let codes = this.figure(|a| a.figure.custom.preset_slider_codes(&tables));
            codes.map(|c| lua.create_sequence_from(c)).transpose()
        });
        // FUN_14004b450(strCode, eClass). Whether the figure takes the code or not is told in the table.
        m.add_method("SetBySliderCodes", |lua, this, (code, class): (Option<mlua::LuaString>, Value)| {
            let (tables, available) = (this.stage.customizations(), this.stage.host().availability());
            let code = code.map(|c| c.to_string_lossy()).unwrap_or_default();
            let class = given(&class).map(|c| c as i64 as u32);
            let report = this.figure(|a| {
                let report = a.figure.custom.set_by_slider_codes(&tables, &code, class, &available);
                if report.is_ok_and(|r| r.applied()) {
                    a.figure.show_customization(&tables);
                }
                report
            });
            report.map(|r| code_report(lua, r)).transpose().map(Option::flatten)
        });
    }
}

/// What `SetBySliderCodes` answers: nothing for what is not a code.
fn code_report(lua: &Lua, report: Result<CodeReport, CodeError>) -> mlua::Result<Option<Table>> {
    let t = lua.create_table()?;
    match report {
        Err(CodeError::Invalid) => return Ok(None),
        Err(CodeError::UnsupportedVersion) => t.set("bUnsupportedVersion", true)?,
        Ok(r) => {
            t.set("nRace", r.race)?;
            t.set("nGender", r.sex)?;
            t.set("nFaction", r.faction)?;
            let flags = [
                ("bRaceUnavailable", r.race_unavailable),
                ("bRaceDoesntMatch", r.race_differs),
                ("bGenderDoesntMatch", r.sex_differs),
                ("bFactionDoesntMatch", r.faction_differs),
            ];
            for (name, _) in flags.into_iter().filter(|f| f.1) {
                t.set(name, true)?;
            }
            if r.required_entitlement != 0 {
                t.set("nRequiredEntitlementId", r.required_entitlement)?;
            }
        }
    }
    Ok(Some(t))
}

// --- Apollo.ActorFixedWindow ---

/// The class of the windows that hang from actors (`FUN_1400016d0`).
pub(crate) const WINDOW_CLASS: &str = "ActorFixedWindow";

/// What an `ActorFixedWindow` keeps.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ActorWindow {
    /// The actor it hangs from (`+0x420`), `None` for nowhere (`+0x42c`), when it stays where it is.
    actor: Option<ActorId>,
    /// `ModelAttachment` id (`+0x428`).
    point: u32,
}

/// `ActorFixedWindow:SetUnit(actor, nPoint)` (`FUN_140001470`), point 1 when it names none; `SetNowhere`
/// (`FUN_140001420`) is the same without an actor.
pub(crate) fn hang_window(lua: &Lua, id: WindowId, actor: &Value, point: Option<f64>) -> mlua::Result<()> {
    let window = ActorWindow { actor: actor_arg(actor), point: point.map_or(1, |p| p as u32) };
    ui(lua)?.actor_windows.borrow_mut().insert(id, window);
    Ok(())
}

/// `ActorFixedWindow:GetUnit` (`FUN_140001580`).
pub(crate) fn window_actor(lua: &Lua, id: WindowId) -> mlua::Result<Value> {
    let Some(stage) = lua.app_data_ref::<Rc<Stage>>().map(|s| Rc::clone(&s)) else { return Ok(Value::Nil) };
    let actor = ui(lua)?.actor_windows.borrow().get(&id).and_then(|w| w.actor);
    let actor = actor.filter(|&a| stage.state.borrow().actor(a).is_some());
    push(lua, &stage, actor)
}

impl LuaRuntime {
    /// Tell the scripts what happened on the stage since the last call.
    pub fn fire_stage_events(&self) {
        let Some(stage) = self.lua().app_data_ref::<Rc<Stage>>().map(|s| Rc::clone(&s)) else { return };
        for event in stage.take_events() {
            let handle = |id| push(self.lua(), &stage, Some(id));
            let fired = match event {
                StageEvent::Finished { actor, slot, sequence } => {
                    handle(actor).map(|a| self.fire_event("AnimationFinished", (a, slot, sequence)))
                }
                StageEvent::Clicked { actor, double } => {
                    handle(actor).map(|a| self.fire_event("ActorClicked", (a, double)))
                }
                StageEvent::Entered(actor) => handle(actor).map(|a| self.fire_event("ActorMouseEnter", a)),
                StageEvent::Left(actor) => handle(actor).map(|a| self.fire_event("ActorMouseExit", a)),
            };
            match fired {
                Ok(Ok(_)) => {}
                Ok(Err(e)) => log::warn!(target: "lua", "{event:?}: {e}"),
                Err(e) => log::warn!(target: "lua", "{event:?}: {e}"),
            }
        }
    }

    /// Move the `ActorFixedWindow`s to where their actors' points are on the screen (`FUN_1400012e0` ->
    /// `FUN_140001070`): the actor's own place for a point its model lacks or a model that is not up. One whose actor
    /// is gone stays where it was.
    pub fn place_actor_windows(&self) {
        let (Ok(ui), Some(stage)) = (ui(self.lua()), self.lua().app_data_ref::<Rc<Stage>>()) else { return };
        let host = stage.host();
        let mut tree = ui.tree.borrow_mut();
        for (&id, w) in ui.actor_windows.borrow_mut().iter_mut() {
            let Some(actor) = w.actor else { continue };
            let Some(own) = stage.state.borrow().actor(actor).map(|a| a.world) else {
                w.actor = None;
                continue;
            };
            let at = host.point(actor, w.point).unwrap_or(own);
            let p = host.project([at[12], at[13], at[14]]);
            tree.set_world_anchor(id, [p.x, p.y, p.depth]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Models with a sequence of 1000 ms for every id, and points where `points` says.
    #[derive(Default)]
    struct Models {
        points: RefCell<BTreeMap<(ActorId, u32), Matrix>>,
        loading: Cell<bool>,
        tables: Rc<Customizations>,
        available: Rc<Availability>,
    }

    impl StageHost for Models {
        fn has_map(&self, id: u32) -> bool {
            id == 1559
        }
        fn has_file(&self, path: &str) -> bool {
            path.ends_with(".m3")
        }
        fn has_body(&self, race: u32, _: u32) -> bool {
            race == 1
        }
        fn creation_gear(&self, id: u32) -> Option<Vec<(u32, u32)>> {
            (id == 530).then(|| vec![(1, 100), (20, 200), (2, 0)])
        }
        fn gear_set(&self, set: u32, class: u32) -> Option<Vec<(u32, u32)>> {
            (class == 1).then(|| vec![(3, 300 + set)])
        }
        fn is_drawable(&self, _: ActorId) -> bool {
            !self.loading.get()
        }
        fn point(&self, actor: ActorId, point: u32) -> Option<Matrix> {
            self.points.borrow().get(&(actor, point)).copied()
        }
        fn length(&self, _: ActorId, _: &Play) -> Option<f32> {
            (!self.loading.get()).then_some(1000.0)
        }
        fn project(&self, at: [f32; 3]) -> ScreenPoint {
            ScreenPoint { x: at[0] * 10.0, y: at[1] * 10.0, depth: 0.5, on_screen: true }
        }
        fn customizations(&self) -> Rc<Customizations> {
            Rc::clone(&self.tables)
        }
        fn availability(&self) -> Rc<Availability> {
            Rc::clone(&self.available)
        }
        fn text(&self, id: u32) -> String {
            format!("text {id}")
        }
    }

    fn stage() -> (Lua, Rc<Stage>, Rc<Models>) {
        let lua = Lua::new();
        let models = Rc::new(Models::default());
        let stage = Rc::new(Stage::new(Rc::clone(&models) as Rc<dyn StageHost>));
        let scene = manager(&lua, &stage).unwrap();
        lua.globals().set("scene", scene).unwrap();
        lua.load(
            "Vector3 = { New = function(x, y, z) return { x = x, y = y, z = z } end }
             scene:SetMap(1559)
             a = scene:AddActorByFile(1, 'a.m3')
             b = scene:AddActorByFile(2, 'b.m3')",
        )
        .exec()
        .unwrap();
        (lua, stage, models)
    }

    fn moved(x: f32) -> Matrix {
        placed(1.0, [x, 0.0, 0.0], [0.0; 3])
    }

    #[test]
    fn an_actor_needs_a_map_and_a_file() {
        let (lua, stage, _) = stage();
        let ok = lua.load("return scene:AddActorByFile(3, 'c.txt') == nil and scene:AddActorByFile(0, 'c.m3') == nil");
        assert!(ok.eval::<bool>().unwrap());
        lua.load("scene:SetMap(7)").exec().unwrap();
        assert!(stage.actors().is_empty() && stage.map().is_none());
        assert!(lua.load("return scene:AddActorByFile(3, 'c.m3') == nil").eval::<bool>().unwrap());
    }

    #[test]
    fn a_number_taken_again_leaves_the_old_handle_empty() {
        let (lua, stage, _) = stage();
        lua.load("old = scene:GetActor(1) assert(old == a and old ~= b)").exec().unwrap();
        lua.load("a:AttachCamera(6) new = scene:AddActorByRaceGenderClass(1, 1, 1, 0) assert(new ~= old)").exec().unwrap();
        // The camera went with the actor it was on.
        assert_eq!(stage.camera().attached, None);
        lua.load("old:SetFaction(166) assert(old:GetRace() == nil and new:GetFaction() == 0 and new:GetGender() == 1)")
            .exec()
            .unwrap();
    }

    #[test]
    fn positions_turn_about_x_then_y_then_z() {
        let at = |m: &Matrix, v: [f32; 3]| -> [f32; 3] {
            std::array::from_fn(|i| (0..3).map(|k| m[i + 4 * k] * v[k]).sum::<f32>() + m[12 + i])
        };
        let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5);
        let m = placed(2.0, [1.0, 2.0, 3.0], [90.0, 0.0, 90.0]);
        // Up turns to +z about x, which z leaves; +x turns to up about z.
        assert!(near(at(&m, [0.0, 1.0, 0.0]), [1.0, 2.0, 5.0]));
        assert!(near(at(&m, [1.0, 0.0, 0.0]), [1.0, 4.0, 3.0]));
        assert_eq!(product(&moved(1.0), &moved(2.0)), moved(3.0));
        // The left one last.
        let turned = placed(1.0, [0.0; 3], [0.0, 90.0, 0.0]);
        assert!(near(at(&product(&turned, &moved(1.0)), [0.0; 3]), [0.0, 0.0, -1.0]));
    }

    #[test]
    fn a_follower_stays_when_its_leader_goes() {
        let (lua, stage, models) = stage();
        lua.load("b:AttachToActor(a, 17)").exec().unwrap();
        let (a, b) = (stage.actors()[&1].id, stage.actors()[&2].id);
        assert_eq!(stage.actors()[&2].leader, Some(Leader { actor: a, point: 17, follows: false }));
        models.points.borrow_mut().insert((a, 17), moved(4.0));
        lua.load("a:Remove()").exec().unwrap();
        assert_eq!((stage.actors()[&2].world, stage.actors()[&2].leader), (moved(4.0), None));
        // Following nothing is standing at the origin.
        lua.load("b:FollowActor(nil, 15)").exec().unwrap();
        assert_eq!(stage.actors()[&2].world, IDENTITY);
        stage.set_world(b, moved(2.0));
        lua.load("b:SetPosition(1, Vector3.New(5, 0, 0))").exec().unwrap();
        assert_eq!(stage.actors()[&2].world, moved(5.0));
    }

    #[test]
    fn a_sequence_ends_in_the_default_one_and_tells() {
        let (lua, stage, models) = stage();
        let playing = || stage.actors()[&1].plays[0].unwrap();
        lua.load("a:SetDefaultSequence(1120) a:Animate(0, 1109, 0, false, true)").exec().unwrap();
        models.loading.set(true);
        stage.advance(0.0);
        stage.advance(5000.0);
        // It begins once the model is there.
        models.loading.set(false);
        stage.advance(6000.0);
        stage.advance(6999.0);
        assert_eq!((playing().sequence, stage.take_events().len()), (1109, 0));
        stage.advance(7000.0);
        let actor = stage.actors()[&1].id;
        assert_eq!(stage.take_events(), [StageEvent::Finished { actor, slot: 0, sequence: 1109 }]);
        assert!(playing().sequence == 1120 && playing().default && playing().loops);
        // That one loops, each time as a new play, and says nothing.
        let serial = playing().serial;
        stage.advance(7000.0);
        stage.advance(8000.0);
        assert!(playing().serial > serial && playing().sequence == 1120 && stage.take_events().is_empty());
        // At speed 0 none ends.
        lua.load("a:Animate(0, 7725, 0, false, true, 0, 0.5)").exec().unwrap();
        stage.advance(8000.0);
        stage.advance(1e9);
        assert_eq!(playing().sequence, 7725);
        assert_eq!(playing().span(1000.0), (499.0, None));
    }

    #[test]
    fn a_play_backwards_starts_where_it_is_told_and_ends_at_the_beginning() {
        let play = Play {
            sequence: 1, class: 0, loops: false, tells: true, speed: -6.0, from: 1.0, seed: 0, serial: 1, default: false,
        };
        assert_eq!(play.span(3301.0), (3300.0, Some(550.0)));
        assert_eq!(Play { from: 0.0, ..play }.span(3000.0), (3000.0, Some(500.0)));
        assert_eq!(Play { speed: 6.0, from: 0.0, ..play }.span(3000.0), (0.0, Some(500.0)));
    }

    #[test]
    fn a_creation_row_dresses_a_figure_anew() {
        let (lua, stage, _) = stage();
        let dress = || stage.actors()[&5].figure.dress.iter().map(|(s, d)| (*s, d.display)).collect::<Vec<_>>();
        lua.load("f = scene:AddActorByRaceGenderClass(5, 1, 0, 1)").exec().unwrap();
        let id = stage.actors()[&5].id;
        let body = Dress { display: 9, color_set: 1, dye: 2 };
        let worn = Figure::character(1, 0, [(24, body), (5, body), (6, Dress::default())], vec![0.5]);
        stage.apply_character(id, &worn);
        assert_eq!(dress(), [(5, 9), (24, 9)]);
        lua.load("assert(f:IsWeaponEquipped() == false) f:SetItemsByCreationId(530)").exec().unwrap();
        // The gear goes, the body's own stays, and a slot without a display is empty.
        assert_eq!(dress(), [(1, 100), (20, 200), (24, 9)]);
        lua.load("assert(f:IsWeaponEquipped()) f:SetItemsByCreationId(7) f:SetItemsByCreationGearSet(2, 1)").exec().unwrap();
        assert_eq!(dress(), [(3, 302), (24, 9)]);
        // A model file wears nothing.
        lua.load("a:SetItemsByCreationId(530) assert(a:IsWeaponEquipped() == nil and a:GetBones() == nil)").exec().unwrap();
        assert!(stage.actors()[&1].figure.dress.is_empty());
        lua.load("f:SetWeaponSheath(true)").exec().unwrap();
        assert!(stage.actors()[&5].weapon_drawn);
    }

    /// Customization tables of a race 1 woman: skins 1 and 6 (label 2) and a face (21) of faction 166 alone, and two
    /// sliders.
    fn customized_models() -> Models {
        use openstar_rules::customization::CustomizationTables;
        use openstar_tables::format::{Cell, ColType, Model, Tbl};
        let tbl = |name: &str, columns: &[&str], rows: &[&[u32]]| {
            let model = Model {
                name: name.into(),
                columns: columns.iter().map(|c| (c.to_string(), ColType::U32, 0)).collect(),
                record_size: columns.len() * 4,
                cells: rows.iter().flat_map(|r| r.iter().map(|&v| Cell::W(v))).collect(),
            };
            Tbl::parse(model.to_bytes()).unwrap()
        };
        let looks = [
            "ID", "raceId", "gender", "itemSlotId", "itemDisplayId", "flags", "characterCustomizationLabelId00",
            "characterCustomizationLabelId01", "value00", "value01",
        ];
        let rows: [&[u32]; 4] = [
            &[1, 1, 1, 24, 100, 2, 2, 0, 1, 0], &[2, 1, 1, 24, 101, 2, 2, 0, 6, 0], &[3, 1, 1, 25, 200, 2, 21, 0, 1, 0],
            &[4, 1, 0, 0, 0, 6, 27, 0, 1, 0],
        ];
        let customization = tbl("CharacterCustomization", &looks, &rows);
        let label = ["ID", "localizedTextId", "faction2Id", "displayIndex"];
        let label = tbl("CharacterCustomizationLabel", &label, &[&[2, 1002, 0, 24], &[21, 1021, 166, 2], &[27, 1027, 166, 0]]);
        let selection = ["ID", "characterCustomizationLabelId", "value"];
        let selection = tbl("CharacterCustomizationSelection", &selection, &[&[1, 27, 1]]);
        let parameter = [
            "ID", "localizedTextId", "sclX", "sclY", "sclZ", "rotX", "rotY", "rotZ", "posX", "posY", "posZ",
        ];
        let parameter = tbl("CustomizationParameter", &parameter, &[
            &[7, 2007, 1, 0, 0, 0, 0, 0, 0, 0, 0], &[9, 2009, 0, 1, 0, 0, 0, 0, 0, 0, 0],
        ]);
        let map = ["ID", "raceId", "genderEnum", "modelBoneId", "customizationParameterId", "dataOrder", "flags"];
        let parameter_map = tbl("CustomizationParameterMap", &map, &[&[1, 1, 1, 80, 7, 0, 0], &[2, 1, 1, 81, 9, 1, 0]]);
        let preset = tbl("CharacterCreationPreset", &["ID", "raceId", "gender", "faction2Id", "stringPreset"], &[]);
        let tables = CustomizationTables {
            customization: &customization, label: &label, selection: &selection, parameter: &parameter,
            parameter_map: &parameter_map, preset: &preset,
        };
        let tables = Customizations::from_tables(&tables).unwrap();
        let creation = ["ID", "classId", "raceId", "enabled", "entitlementIdRequired"];
        let creation = tbl("CharacterCreation", &creation, &[&[1, 3, 1, 1, 0], &[2, 5, 1, 1, 12]]);
        let available = Availability::from_table(&creation, &tables, |_| 0).unwrap();
        Models { tables: Rc::new(tables), available: Rc::new(available), ..Models::default() }
    }

    #[test]
    fn a_figure_is_customized_by_its_natives() {
        let lua = Lua::new();
        let stage = Rc::new(Stage::new(Rc::new(customized_models())));
        lua.globals().set("scene", manager(&lua, &stage).unwrap()).unwrap();
        let run = |code: &str| lua.load(code).exec().unwrap_or_else(|e| panic!("{code}: {e}"));
        let dress = |n: i32| stage.actors()[&n].figure.dress.iter().map(|(s, d)| (*s, d.display)).collect::<Vec<_>>();
        run("scene:SetMap(1559) a = scene:AddActorByRaceGenderClass(1, 1, 1, 3) b = scene:AddActorByRaceGenderClass(2, 1, 1, 3)");
        // Of no faction, a figure has everybody's looks alone; its faction's come with it.
        assert_eq!(dress(1), [(24, 100)]);
        run("a:SetFaction(166) b:SetFaction(166)");
        assert_eq!(dress(1), [(24, 100), (25, 200)]);
        run("l = a:GetLooks() assert(#l == 1 and l[1].sliderId == 2 and l[1].name == 'text 1002' and l[1].nDisplayIndex == 24)
             assert(l[1].count == 2 and l[1].values[2] == 6 and l[1].valueIdx == 1 and a:GetLookIndexes()[2] == 1)
             assert(a:SetLook(2, 6) == true and a:SetLook(2, 6) == false and a:SetLook(2, 5) == false)
             assert(a:GetLookIndexes()[2] == 2)");
        assert_eq!(dress(1), [(24, 101), (25, 200)]);
        // The sliders count from 0.
        run("a:SetBone(1, 0.5) a:SetBone(2, 1) a:SetBone(-1, 1) s = a:GetBones()
             assert(#s == 2 and s[1].sliderId == 0 and s[1].value == 0 and s[2].sliderId == 1 and s[2].value == 0.5)
             assert(s[2].name == 'text 2009')");
        // The code of one is taken by the other, for a class the race can be of.
        run("code = a:GetSliderCodes() r = b:SetBySliderCodes(code) assert(r.bRaceUnavailable and not r.nRequiredEntitlementId)
             r = b:SetBySliderCodes(code, 5) assert(r.bRaceUnavailable and r.nRequiredEntitlementId == 12)");
        assert_eq!(dress(2), [(24, 100), (25, 200)]);
        run("r = b:SetBySliderCodes(code, 3) assert(r.nRace == 1 and r.nGender == 1 and r.nFaction == 166 and not r.bRaceUnavailable)
             assert(b:GetSliderCodes() == code and b:SetBySliderCodes('nonsense', 3) == nil and #b:GetPresetSliderCodes() == 0)");
        assert_eq!(dress(2), dress(1));
        // A new faction keeps the sliders alone.
        run("a:SetFaction(166)");
        let figure = stage.actors()[&1].figure.clone();
        assert_eq!((dress(1), figure.custom.sliders()), (vec![(24, 100), (25, 200)], &[(7, 0.0), (9, 0.5)][..]));
    }

    #[test]
    fn the_mouse_finds_the_actors_that_take_it() {
        let (lua, stage, _) = stage();
        let (a, b) = (stage.actors()[&1].id, stage.actors()[&2].id);
        stage.set_mouse_over(Some(a));
        stage.click(false);
        assert!(stage.take_events().is_empty());
        lua.load("a:SetMouseInteraction(true) b:SetMouseInteraction(true)").exec().unwrap();
        stage.set_mouse_over(Some(a));
        stage.set_mouse_over(Some(a));
        stage.click(true);
        stage.set_mouse_over(Some(b));
        stage.set_mouse_over(None);
        let expected = [
            StageEvent::Entered(a), StageEvent::Clicked { actor: a, double: true }, StageEvent::Left(a),
            StageEvent::Entered(b), StageEvent::Left(b),
        ];
        assert_eq!(stage.take_events(), expected);
    }

    #[test]
    fn a_point_is_given_on_the_screen() {
        let (lua, stage, models) = stage();
        models.points.borrow_mut().insert((stage.actors()[&1].id, 15), moved(3.0));
        lua.load("p = a:GetAttachPointOnScreen(15) assert(p.x == 30 and p.y == 0 and p.z == 0.5)").exec().unwrap();
        lua.load("assert(a:GetAttachPointOnScreen(16).x == 0 and a:IsDrawable())").exec().unwrap();
    }
}
