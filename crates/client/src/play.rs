//! The windowed client in the world: after 0x00AD WorldEntryPrepare it streams
//! the world's tiles around the player ([`crate::world::Streamer`]), shows
//! the world's loading screen until the ground and its props are up and the
//! server has said 0x0061 WorldEntered, then lets the player walk with
//! the keyboard and look around with the mouse, telling the server where we
//! are as the headless client does (`headless.rs`).
//!
//! What is real and what is not:
//! - World.tbl, the tiles, the props and the cell's sky are the client's data.
//! - The movement messages are the headless client's, verified against the
//!   test server (docs/WORLD_LOADING.md).
//! - The player is drawn as its costume, the one character select showed,
//!   playing the `ModelSequence.tbl` sequence for how it moves (stand, run,
//!   walk backwards, strafe; see [`Motion`]).
//! - It collides as the client's mover does ([`crate::collision`]): the
//!   terrain's triangles and the props' collision meshes, with a swept
//!   ellipsoid that slides, steps and falls, in the client's box for it,
//!   under the controller's gravity and on the slopes it holds on.
//! - Keys and buttons reach it as the game's input actions, through the
//!   input map's bindings (`openstar_lua::input_dispatch`,
//!   `spec/rules/key-bindings.md` §6): it polls MoveForward, MoveBackward,
//!   StrafeLeft / StrafeRight and TurnLeft / TurnRight, turns the figure while
//!   MouseTurn is down, looks around it while MouseLook is, and zooms on
//!   CameraIn / CameraOut. The speeds, autorun, ToggleWalk and the jump follow
//!   the client's movement update (`FUN_1403a25c0`,
//!   `spec/rules/key-bindings.md` §6.7), the turning and the camera
//!   `spec/rules/camera.md` (`world_camera.rs`).
//! - The units' spells, steps and cries sound from where they are ([`crate::unit_sound`]), heard from the camera.
//! - A scripted cinematic takes the camera, the keys and the units over while it lasts ([`cutscene`]).
//! - A unit that damage reaches flashes, white for the player and red for the others ([`crate::highlight`]).

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use glam::{Mat4, Vec2, Vec3};
use openstar_lua::openstar_ui::draw::{DrawList, Quad, TexRef};
use openstar_lua::openstar_ui::geom::Rect;
use openstar_net::{NetEvent, NetHandle, Status};
use openstar_protocol::commands::{last_position, movement_batch, Movement};
use openstar_protocol::wire::{
    AnyMessage, ClientUnitCommands, LootList, RegisterUnitEntries88, RegisterUnitEntries88Body, RegisterUnitEntries88Tag0,
    UnitVisualEffect, VisualEffectInstance,
};
use openstar_vfs::area::{self, Area};

use crate::collision::{
    floor_under, Body, CollisionWorld, GroundRule, LandTriangles, Mover, ViewTriangles, WorldTriangles, LOOSE_AFTER, PUSH,
};
use crate::camera_shake::{CameraShake, Shake};
use crate::cast_anim::{self, CastAnimations};
use crate::world_camera::{self, CameraSettings, Steer, Surroundings, WorldCamera};
use crate::telegraph::{GroundTelegraphs, TelegraphSettings};
use crate::outline::{Marked, Outline};
use crate::unit_sound::{NO_STEPS, UnitAudio, UnitHere, UnitSounds};
use crate::entities::{self, EmoteCue, Entities, BODY_TURN_RATE};
use crate::highlight::Highlights;
use crate::particles::StateValue;
use crate::stealth::Stealths;
use crate::loot::GroundLoot;
use crate::server_reports::ZoneReport;
use crate::unit_track::ease_angle;
use openstar_vfs::tbl::Tbl;
use openstar_vfs::FileSystem;
use openstar_lua::auto_walk::{WalkInput, WalkSettings};
use openstar_lua::csi::CsiEffect;
use openstar_lua::input_dispatch::ActionEvent;
use openstar_lua::keybinding::KeyBindings;
use openstar_lua::targeting::{PlayerMotion, TabUnit};
use openstar_lua::{ScreenCamera, ScreenPoint, Units, WorldView};
use winit::event::WindowEvent;

use crate::backdrop::CameraPose;
use crate::renderer::GfxContext;
use crate::scene::{ModelCue, Scene, UnitDraw, WeaponSequences, WeaponUse, SHEATH_SEQUENCES};
use openstar_lua::openstar_rules::camera::{AutoLook, AutoLookSettings};
use openstar_lua::openstar_rules::dash::{STATE_ROLL, STATE_ROLL_BACK, STATE_ROLL_RECOVERY};
use openstar_lua::openstar_rules::death::SEQ_DEATH;
use openstar_lua::openstar_rules::locomotion::{
    self, stance_one_shot, stance_sequence, BodyTurn, Motion, Stance, TurnPose, GEAR_IDLE, SEQ_DOUBLE_JUMP_START, SEQ_STAND,
    SEQ_STRAFE_LEFT,
};
use openstar_lua::openstar_rules::spell_visual::locomotion_class;
use openstar_lua::openstar_rules::swim::STATE_IN_WATER;
use openstar_lua::openstar_rules::vehicle::Drive;
use openstar_lua::openstar_rules::unit::kind::{GHOST, PLAYER};
use openstar_lua::openstar_rules::CcHold;
use crate::world::{self, Loaded, LoadedModel, Streamer, TileId, WorldDef};

pub mod cutscene;
mod dash;
mod fall;
mod forced;
mod pad;
mod platform;
mod ride;
mod swim;

/// The player's run (m/s) on land (`spec/rules/locomotion.md` §4.1): a player has no `Creature2DisplayInfo`, so it is
/// `DAT_140b21328[0]`. What the player moves goes by [`Drive`]. **PROVISIONAL**: hovering and flying are not modelled.
pub const RUN_SPEED: f32 = 8.0;
/// `player.moveSpeed`'s walk and its default, run.
const MOVE_SPEED_WALK: u32 = 0;
const MOVE_SPEED_RUN: u32 = 2;
/// The camera's distance and pitch as a world starts (`FUN_1405cfed0`, `0x1405cfcb0`).
const CAMERA_DISTANCE: f32 = 10.0;
/// How far a click looks for the world.
const CLICK_REACH: f32 = 500.0;
const CAMERA_PITCH: f32 = -std::f32::consts::FRAC_PI_6;
/// How far the cursor strays, in pixels, before it is put back where a mouse look took hold of it.
const CURSOR_LEASH: f64 = 40.0;

// `InputAction.tbl` IDs the world reads.
const ACTION_MOVE_FORWARD: u32 = 24;
const ACTION_MOVE_BACKWARD: u32 = 25;
const ACTION_STRAFE_LEFT: u32 = 26;
const ACTION_STRAFE_RIGHT: u32 = 27;
const ACTION_TURN_LEFT: u32 = 28;
const ACTION_TURN_RIGHT: u32 = 29;
const ACTION_MOUSE_TURN: u32 = 32;
const ACTION_JUMP: u32 = 36;
/// Its game command is the host's to run ([`openstar_lua::Units::dismount_key`]).
pub const ACTION_DISMOUNT: u32 = 37;
/// Its game command is run by the host ([`toggle_walk`]), as the console variables are the host's.
pub const ACTION_TOGGLE_WALK: u32 = 39;
const ACTION_TOGGLE_AUTORUN: u32 = 40;
/// `InputAction.tbl` 119, ToggleWeapons.
pub const ACTION_TOGGLE_WEAPONS: u32 = 119;
const ACTION_CAMERA_UP: u32 = 41;
const ACTION_CAMERA_DOWN: u32 = 42;
const ACTION_CAMERA_LEFT: u32 = 43;
const ACTION_CAMERA_RIGHT: u32 = 44;
const ACTION_CAMERA_IN: u32 = 45;
const ACTION_CAMERA_OUT: u32 = 46;
const ACTION_MOUSE_LOOK: u32 = 47;
/// They turn automatic mouse mode off: until the next press, and while it is down.
const ACTION_EXPLICIT_MOUSE_LOOK: u32 = 118;
const ACTION_EXPLICIT_MOUSE_LOOK_HOLD: u32 = 205;
/// Down in the water (`0x1403a2de7`). No input map binds it.
const ACTION_MOVE_DOWN: u32 = 150;
/// The player's collision box as `GameFormula` 1059 has it in the shipped table: half its width and its height
/// (docs/WORLD_LOADING.md, "The mover"). For where the table is not at hand; the player in the world is moved in the
/// row's own (`vehicle::player_box`).
pub const PLAYER_HALF_WIDTH: f32 = 0.8;
pub const PLAYER_HEIGHT: f32 = 2.6;
/// How tall a figure is taken to be that the camera looks after, or that steps on something. **PROVISIONAL**.
const FIGURE_HEIGHT: f32 = 1.8;
/// Movement send interval until 0x00F1 WorldSettings gives one.
const DEFAULT_INTERVAL: Duration = Duration::from_millis(125);
/// The most time a frame spends taking tiles and the models made for it (`scene/builder.rs`) once the world is shown,
/// and the least; the loading screen allows more. Between them it is a quarter of the last frame's time
/// ([`upload_budget`]).
const UPLOAD_BUDGET: Duration = Duration::from_millis(6);
const UPLOAD_BUDGET_LEAST: Duration = Duration::from_millis(2);
const LOADING_UPLOAD_BUDGET: Duration = Duration::from_millis(60);
/// The loading screen gives up waiting for the props after this long.
const LOADING_TIMEOUT: Duration = Duration::from_secs(90);

/// The movement controller's drag, the control value it is given on land (`FUN_1403a25c0` from the object at
/// `0x140c44860`, a static 0.25 clamped to 0..2): the velocity eases toward the (still) air at this rate.
pub const AIR_DRAG: f32 = 0.25;
/// How long the unit has been off the ground when it counts as falling (state bit 0x10, `FUN_1407ba940`), and how long it
/// has then been when bit 0x20 joins.
const FALLS_AFTER: f32 = LOOSE_AFTER;
const FALLS_LONG_AFTER: f32 = 0.5;
/// How long after leaving the ground, but for a jump, [`PUSH`] still pulls (seconds).
const PUSH_TIME: f32 = 0.5;
/// `GameFormula.tbl` row whose `dataint0` is the blend (ms) back to
/// Default_Stand (`FUN_14046cdc0`, stand state 0x28; 250 in the data).
const FORMULA_STAND_BLEND: u32 = 270;

/// The Options screen's camera and turning settings, from the console variables.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaySettings {
    pub camera: CameraSettings,
    /// When the mouse turns the figure with no button held.
    pub auto_look: AutoLookSettings,
    /// `player.moveSpeed` (0..2), which ToggleWalk cycles: 0 walks, 1 sprints, 2 runs (`FUN_1403a25c0` picks the
    /// walk gear for 0, `FUN_1403980a0` casts the sprint spell for 1). **PROVISIONAL**: 1 runs; the sprint spell is
    /// not cast.
    pub move_speed: u32,
    /// Whether the character walks to what is out of reach.
    pub walk: WalkSettings,
    /// `player.doubleTapToDash` and `player.directionalDashBackward` (`play/dash.rs`).
    pub double_tap_to_dash: bool,
    pub dash_backward: bool,
}

impl Default for PlaySettings {
    /// The client's defaults.
    fn default() -> Self {
        PlaySettings {
            camera: CameraSettings::default(),
            auto_look: AutoLookSettings::default(),
            move_speed: MOVE_SPEED_RUN,
            walk: WalkSettings::default(),
            double_tap_to_dash: true,
            dash_backward: false,
        }
    }
}

impl PlaySettings {
    /// The variables a change of which is read again.
    pub fn affected_by(name: &str) -> bool {
        const NAMES: [&str; 16] = [
            "camera.fovY",
            "camera.distanceMax",
            "camera.invertMouse",
            "camera.reorient",
            "camera.shake",
            "camera.lean",
            "player.mouseLookWhileIdle",
            "player.mouseLookWhileMoving",
            "player.mouseLookWhileCombat",
            "player.mouseLookWhileUI",
            "player.mouseLookWhilePositionalAOESpell",
            "player.turningSpeedKeyboard",
            "player.turningSpeedMouse",
            "player.moveSpeed",
            "player.doubleTapToDash",
            "player.directionalDashBackward",
        ];
        NAMES.iter().chain(&WalkSettings::NAMES).any(|n| n.eq_ignore_ascii_case(name))
    }

    pub fn read(cvars: &openstar_lua::ConsoleVariables) -> PlaySettings {
        use openstar_lua::CVar;
        let walk = WalkSettings::read(cvars);
        let cvars = cvars.borrow();
        let d = PlaySettings::default();
        let num = |name: &str, default: f32| match cvars.value(name) {
            Some(CVar::Number(n)) => *n as f32,
            _ => default,
        };
        let on = |name: &str| matches!(cvars.value(name), Some(CVar::Bool(true)));
        PlaySettings {
            auto_look: AutoLookSettings {
                idle: on("player.mouseLookWhileIdle"),
                moving: on("player.mouseLookWhileMoving"),
                combat: on("player.mouseLookWhileCombat"),
                ui: on("player.mouseLookWhileUI"),
                placing: on("player.mouseLookWhilePositionalAOESpell"),
            },
            camera: CameraSettings {
                fov_y_deg: num("camera.fovY", d.camera.fov_y_deg),
                distance_max: num("camera.distanceMax", d.camera.distance_max),
                invert_mouse: matches!(cvars.value("camera.invertMouse"), Some(CVar::Bool(true))),
                reorient: !matches!(cvars.value("camera.reorient"), Some(CVar::Bool(false))),
                shake: !matches!(cvars.value("camera.shake"), Some(CVar::Bool(false))),
                lean: !matches!(cvars.value("camera.lean"), Some(CVar::Bool(false))),
                turn_keyboard: num("player.turningSpeedKeyboard", d.camera.turn_keyboard),
                turn_mouse: num("player.turningSpeedMouse", d.camera.turn_mouse),
            },
            move_speed: num("player.moveSpeed", d.move_speed as f32) as u32,
            walk,
            double_tap_to_dash: !matches!(cvars.value("player.doubleTapToDash"), Some(CVar::Bool(false))),
            dash_backward: matches!(cvars.value("player.directionalDashBackward"), Some(CVar::Bool(true))),
        }
    }
}

/// `ModelSequence.tbl` `FallBackID` by ID: the sequence a model plays when it
/// lacks one (0 = none).
pub(crate) fn sequence_fallbacks(fs: &FileSystem) -> HashMap<u16, u16> {
    let Some(tbl) = fs.read("ClientData://DB/ModelSequence.tbl").ok().and_then(|b| Tbl::parse(&b).ok()) else {
        log::warn!("world: ModelSequence.tbl unavailable");
        return HashMap::new();
    };
    let (Some(id), Some(fallback)) = (tbl.field_index("ID"), tbl.field_index("FallBackID")) else {
        return HashMap::new();
    };
    (0..tbl.record_count())
        .map(|r| (tbl.get_uint(r, id) as u16, tbl.get_uint(r, fallback) as u16))
        .filter(|&(_, f)| f != 0)
        .collect()
}

/// `ModelSequenceTransition.tbl` as (`modelSequenceIdFrom`,
/// `modelSequenceIdTo`) → `modelSequenceIdTransition`: the sequence played
/// once between two others. A from of 0 is kept as "from any" (row 24, any →
/// 1213 via 165; **PROVISIONAL** reading).
fn sequence_transitions(fs: &FileSystem) -> HashMap<(u16, u16), u16> {
    let Some(tbl) = fs.read("ClientData://DB/ModelSequenceTransition.tbl").ok().and_then(|b| Tbl::parse(&b).ok()) else {
        log::warn!("world: ModelSequenceTransition.tbl unavailable");
        return HashMap::new();
    };
    let (Some(from), Some(to), Some(via)) = (
        tbl.field_index("modelSequenceIdFrom"),
        tbl.field_index("modelSequenceIdTo"),
        tbl.field_index("modelSequenceIdTransition"),
    ) else {
        return HashMap::new();
    };
    (0..tbl.record_count())
        .map(|r| ((tbl.get_uint(r, from) as u16, tbl.get_uint(r, to) as u16), tbl.get_uint(r, via) as u16))
        .filter(|&((_, to), via)| to != 0 && via != 0)
        .collect()
}

/// `GameFormula.tbl` row [`FORMULA_STAND_BLEND`]'s `dataint0`: how long
/// (ms) the figure takes to blend back to standing.
fn stand_blend_ms(fs: &FileSystem) -> Option<f32> {
    let tbl = fs.read("ClientData://DB/GameFormula.tbl").ok().and_then(|b| Tbl::parse(&b).ok())?;
    let row = tbl.record_for_id(FORMULA_STAND_BLEND)?;
    Some(tbl.get_uint(row, tbl.field_index("dataint0")?) as f32)
}

/// `id` followed by its `FallBackID` chain (stopping at a repeat).
pub(crate) fn sequence_chain(fallbacks: &HashMap<u16, u16>, id: u16) -> Vec<u16> {
    let mut chain = vec![id];
    while let Some(&next) = fallbacks.get(chain.last().unwrap()) {
        if chain.contains(&next) {
            break;
        }
        chain.push(next);
    }
    chain
}

/// Whether `unit`'s legs are ready to fight: in combat, or while `held`, its actions keep the weapon drawn
/// (`FUN_140482370`; for the stand only a player's do, `FUN_14046e720`).
///
/// **PROVISIONAL**: `held` counts for players alone, moving as well; in the client it counts for the moving legs of
/// every unit. A unit twisting toward its target (`+0x1354`) is ready too in the client, not here.
fn ready(units: Option<&openstar_lua::Units>, unit: u32, held: bool) -> bool {
    units.and_then(|u| u.get(unit).map(|u| u.in_combat || (held && u.kind == PLAYER))).unwrap_or(false)
}

/// How `unit` stands, of what the scene says of its figure ([`Scene::unit_stance`]).
fn stance(units: Option<&openstar_lua::Units>, unit: u32, ready: bool, figure: Stance) -> Stance {
    let casting = units.is_some_and(|u| {
        let casting_id = u.get(unit).map_or(0, |unit| unit.casting_id);
        casting_id != 0 && u.cast(casting_id).is_some()
    });
    Stance { ready, casting, ..figure }
}

/// What decides whether `unit`'s weapon, of `class`, is drawn ([`crate::scene::WeaponUse`]). `offline` is whether it
/// fights in a world with no server, where units stand with their weapons sheathed, as if registered so (0x0262 stat
/// 15).
fn weapon_use(
    units: Option<&openstar_lua::Units>,
    unit: u32,
    class: u32,
    sequences: &[WeaponSequences],
    offline: Option<bool>,
) -> WeaponUse {
    let sequences = sequences.get(class as usize).copied().unwrap_or_default();
    let resting = WeaponUse { class, sequences, sheathed: Some(true), ..WeaponUse::default() };
    if let Some(in_combat) = offline {
        return WeaponUse { in_combat, ..resting };
    }
    units.and_then(|u| u.get(unit)).map_or(resting, |u| WeaponUse {
        sheathed: u.sheathed,
        told: u.sheathed_told,
        in_combat: u.in_combat,
        stealthed: u.stealthed,
        posture: u.posture,
        ..resting
    })
}

/// What each weapon class (0 to 10) plays to sheathe and to draw: its own sequence, then the one of another weapon
/// that falls back to (a heavy gun's is the two-handed gun's).
///
/// **PROVISIONAL**: whether the client's test for the sequence (vtable `+0x198`) follows `FallBackID` was not read.
/// The fallbacks that only stand are left out: they would hold the unit still.
fn sheath_sequences(by_weapon: impl Fn(u16, u32) -> u16, fallbacks: &HashMap<u16, u16>) -> Vec<WeaponSequences> {
    let all = SHEATH_SEQUENCES.map(|id| (1..=WEAPON_CLASSES).map(|class| by_weapon(id, class)).collect::<Vec<_>>());
    let of = |class: u32| {
        let mut i = 0;
        SHEATH_SEQUENCES.map(|id| {
            let own = by_weapon(id, class);
            let other = fallbacks.get(&own).copied().filter(|f| all[i].contains(f)).unwrap_or(0);
            i += 1;
            [own, other]
        })
    };
    (0..=WEAPON_CLASSES).map(of).collect()
}

/// The last weapon class ([`crate::costume::weapon_class`]).
const WEAPON_CLASSES: u32 = 10;

/// How a unit's legs play a motion's sequences.
struct Legs<'a> {
    ready: bool,
    /// In stealth: it goes crouched, with its weapon drawn.
    stealthed: bool,
    weapon: u32,
    /// How the unit moves (`SetMode`): one that swims has sequences of its own.
    mode: u32,
    casts: &'a CastAnimations,
    fallbacks: &'a HashMap<u16, u16>,
}

impl Legs<'_> {
    /// What to play for `id`, best first: ready or in stealth, that stance's sequence as the weapon has it, before `id`
    /// itself.
    fn chain(&self, id: u16) -> Vec<u16> {
        let plain = sequence_chain(self.fallbacks, self.casts.sequence(id, self.mode, 0));
        if self.plain() {
            return plain;
        }
        let own = stance_sequence(id, self.ready, self.stealthed);
        let mut chain = sequence_chain(self.fallbacks, self.casts.sequence(own, self.mode, self.weapon));
        chain.extend(plain);
        chain
    }

    /// The same for a one-shot, empty for one the stance skips.
    fn one_shot(&self, id: u16) -> Vec<u16> {
        if stance_one_shot(id, self.ready, self.stealthed).is_none() { Vec::new() } else { self.chain(id) }
    }

    /// Whether it plays the plain sequences.
    fn plain(&self) -> bool {
        !self.ready && !self.stealthed
    }
}

/// What a unit whose death is `id` may play, in order: its chain, then `Default_Death`'s (`0x14046ce8e`).
fn death_chain(fallbacks: &HashMap<u16, u16>, id: u16) -> Vec<u16> {
    let mut chain = sequence_chain(fallbacks, id);
    chain.extend(sequence_chain(fallbacks, SEQ_DEATH));
    chain
}

/// A world being played.
pub struct WorldSession {
    pub def: WorldDef,
    /// The world's map files as the minimap names them ([`WorldDef::map_stem`]).
    pub map_stem: Arc<str>,
    streamer: Streamer,
    /// Tiles read but not yet in the scene: one goes in per frame once loading is over, each costing several
    /// milliseconds of uploads.
    tiles: VecDeque<world::LoadedTile>,
    /// The skies, and what is read of them.
    skies: crate::world_sky::WorldSkies,
    /// The zone of the building's room the player is in, `None` for the ground's.
    room_zone: Option<u32>,
    /// Loaded tiles, for heights and skies.
    areas: HashMap<TileId, Arc<Area>>,
    /// Which of what they place is near enough to be there.
    near: crate::near::Near,
    /// The props' collision meshes placed around the player.
    collision: CollisionWorld,
    /// The player's shape and its state between moves.
    mover: Mover,
    body: Body,
    /// Models read and waiting for the scene, how many the scene is making into meshes, and how many it has taken.
    models: VecDeque<LoadedModel>,
    models_making: usize,
    models_uploaded: usize,
    /// The scene is still making the terrain of tiles handed to it.
    terrain_making: bool,
    /// The tiles that went out of range and are still to be taken out.
    leaving: VecDeque<TileId>,
    /// Humanoid units' assembled figures and creature units' held items waiting for the scene, by key.
    figures: VecDeque<(String, entities::Assembled)>,
    /// The tiles that must arrive before the loading screen goes.
    spawn_tiles: Vec<TileId>,
    loading: bool,
    loading_since: Instant,
    /// 0x0061 WorldEntered arrived (or there is no server).
    server_ready: bool,
    /// The loading screen texture (UI path) and its size.
    loading_screen: Option<(Arc<str>, f32, f32)>,

    position: Vec3,
    yaw: f32,
    camera: WorldCamera,
    /// The Options screen's camera and turning settings.
    pub settings: PlaySettings,
    /// `lod.viewDistance`: tiles are streamed within it ([`crate::graphics`]).
    pub view_distance: f32,
    /// `lod.farFogDistance`: the far land is streamed within it.
    pub far_fog_distance: f32,
    /// Scan codes `OPENSTAR_WORLD_HOLD` presses once the bindings are at hand.
    hold: Vec<u32>,
    /// How long after `OPENSTAR_WORLD_CAST`'s first cast it does (`OPENSTAR_WORLD_HOLD=<keys>@<ms>`).
    hold_delay: Option<Duration>,
    /// MouseTurn or MouseLook is down, or automatic mouse mode on: the mouse moves the camera, not the cursor.
    dragging: bool,
    /// Automatic mouse mode, whether it is on, and what it goes by: whether a window wants the mouse or covers the world,
    /// and whether the game has the keys.
    auto_look: AutoLook,
    auto_looks: bool,
    interrupted: bool,
    covered: bool,
    focused: bool,
    /// `OPENSTAR_DRIVEN`: a script has the keys, whoever has the focus.
    driven: bool,
    cursor: Option<(f64, f64)>,
    /// The ray under it as of the last [`WorldSession::unit_under_cursor`]: from the camera's near plane to its far one.
    cursor_ray: std::cell::Cell<Option<(Vec3, Vec3)>>,
    /// Where this tick put each unit it draws, with its model's key, for the cursor's ray
    /// ([`unit_under_cursor`](Self::unit_under_cursor)); `None` when it drew none.
    placed: Option<Vec<(u32, glam::Mat4, Arc<str>)>>,
    /// The cursor's trail for the camera drag, which a put-back does not break (`CursorTrack`).
    cursor_track: crate::world_input::CursorTrack,
    /// Where the cursor was when that began, and stays.
    cursor_hold: Option<(f64, f64)>,
    /// ToggleAutoRun's flag (`DAT_140c89aa0`): moves forward as MoveForward does.
    autorun: bool,
    /// Jump's flag (world `+0x75d8`): set while the key is down, spent by the jump.
    jump: bool,
    /// When the figure last jumped, from the ground or in the air (world `+0x70a0`): the double jump's window and
    /// the wait before the next jump run from it.
    jumped_at: Instant,
    /// In the air after a jump from the ground (controller `+0xa0`, state bit 0x40), until it lands.
    jumping: bool,
    /// Jumped again in the air (controller `+0xb0`, state bit 0x800): one double jump per jump.
    double_jumped: bool,
    /// The double jump's start to play over the jump loop.
    replay_jump_start: bool,
    /// The figure's horizontal velocity: brought to the move on the ground, carried and steered in the air.
    velocity: Vec3,
    /// The velocity of a slide down ground too steep to stand on, along that ground; `None` when not sliding.
    slide: Option<Vec3>,
    /// The velocity the move steers toward (controller state `+0x50`, sent as `SetMove`), whether a move key is
    /// held, and how long the figure has been off the ground (state `+0x8c`).
    move_target: Vec3,
    move_input: bool,
    air_time: f32,
    /// What the player hits and falls on, for the server.
    fall: fall::PlayerFall,
    /// The evade dash or knockdown break under way.
    dash: dash::PlayerDash,
    /// The moves spells make the player do.
    forced: forced::PlayerForced,
    /// The unit that carries the figure along, which it stands on.
    platform: Option<platform::Aboard>,
    /// The player in the water.
    swimming: swim::Swimming,
    /// A controller's sticks this frame, and where they have the armed ground circle (`play/pad.rs`).
    pad: crate::controller::Sticks,
    pad_aim: Option<Vec3>,
    /// The actions a script holds down ([`WorldSession::hold_action`]).
    held_actions: std::collections::HashSet<u32>,
    /// A move key or autorun is down, whether or not crowd control lets it move the figure.
    move_keys: bool,

    /// How long the unit has been falling or jumping (controller `+0xb8`), `None` while it stands firm (`+0xb4`).
    falling: Option<f32>,
    /// The state flags of the last move (unit `+0x1070`).
    state: u32,

    unit: Option<u32>,
    /// The unit the server lets the player move (world `+0x6490`), `None` while it lets them move none (`+0x7040`).
    control: Option<u32>,
    /// How that unit goes, and which vehicle it is when it is one (`play/ride.rs`).
    drive_by: Drive,
    steering: Option<u32>,
    /// What the player rides, and what the figure plays to get on or off it.
    ride: Option<ride::Ride>,
    interval: Duration,
    started: Instant,
    last_send: Instant,
    /// What the server last heard from us (its time cleared), and whether the next position starts a new track
    /// (after the server placed us).
    sent: Option<Movement>,
    snap_next: bool,
    last_tick: Instant,
    /// The figure's movement and the sequences it can fall back on.
    motion: Motion,
    /// The gear of what the player moves (unit `+0x1320`), in the air too.
    gear: u8,
    /// How fast (m/s) the figure goes ahead of its body, which its legs keep step with ([`locomotion::going`]).
    going: f32,
    fallbacks: HashMap<u16, u16>,
    /// `ModelSequenceTransition.tbl`, see [`sequence_transitions`].
    transitions: HashMap<(u16, u16), u16>,
    /// The blend (ms) back to standing, from `GameFormula.tbl`.
    stand_blend_ms: Option<f32>,
    /// Whether the figure has strafe sequences (learned on the first
    /// strafe); without them it turns and runs sideways.
    can_strafe: Option<bool>,
    /// How far the figure's body is turned from its facing, toward its move or by the turn it holds standing (unit
    /// `+0x12c8`), and how the figure shows that. Only drawn: the facing the server gets is `yaw`.
    body_turn: BodyTurn,
    turn_pose: TurnPose,
    /// How the figure stood on the last frame: only one ready to fight (`FUN_140482370`) strafes.
    stance: Stance,
    /// What the key that draws and sheathes would ask for ([`crate::scene::Scene::weapon_toggle`]).
    weapon_toggle: Option<bool>,
    /// `OPENSTAR_WORLD_TURN`: how far to turn the facing, once, when the figure stands (radians).
    turn_once: Option<f32>,
    /// `OPENSTAR_WORLD_TIME`: the time of day the sky is shown at, in seconds from midnight, whatever the clock.
    fixed_time: Option<u32>,
    /// `OPENSTAR_WORLD_EYE`: where the camera stands and which way it looks, whatever the player does.
    fixed_eye: Option<(Vec3, Vec3)>,
    move_speed_sent: MoveSpeedSent,
    /// The zone told to the server, and what 0x0636 has it told next.
    zone_report: ZoneReport,
    zone_due: Option<openstar_protocol::wire::ZoneChanged>,
    /// When the zone was last looked at, once a movement interval.
    zone_checked: Instant,
    /// Whether the server was last told the player sprints (world `+0x6820`).
    sprinting: bool,
    /// The other units the server registers, drawn with their creature models.
    entities: Entities,
    /// What the units' spells play on them.
    casts: CastAnimations,
    /// The camera's own model, and what it does to the view this frame.
    shake: CameraShake,
    shaken: Shake,
    /// The lean of what the player moves, and where it faced when that was last worked out.
    lean: (f32, f32),
    /// The colours added to the units' models: the flash of a unit that is hit.
    highlights: Highlights,
    stealths: Stealths,
    /// The effect models those spells hold at the units' attachment points or put in the world.
    spell_fx: crate::spell_fx::SpellEffects,
    marks: crate::unit_marks::UnitMarks,
    /// The effects the server keeps on units.
    unit_effects: crate::unit_effects::UnitEffects,
    /// The effects of the emotes units stand in ([`CastAnimations::start_effect_on`]).
    emote_effects: HashMap<u32, u32>,
    /// The units whose carried visuals were started ([`CastAnimations::start_attached`]).
    carriers: std::collections::HashSet<u32>,
    /// The missiles those spells launch.
    missiles: crate::spell_missile::SpellMissiles,
    /// The scripted cinematics, and whether the world around is there for one to start.
    cutscene: cutscene::Cutscene,
    world_ready: bool,
    /// The skies' snow, rain, dust and the like around the camera.
    weather: crate::weather::Weather,
    /// The ground's clutter around the camera, `None` with `OPENSTAR_NO_CLUTTER`, and the wind that moves it.
    clutter: Option<crate::clutter::Field>,
    winds: crate::wind::Winds,
    /// The full screen effects: low health, crowd control.
    screen_fx: crate::screen_fx::ScreenFx,
    /// The telegraphs those spells draw on the ground.
    pub telegraphs: GroundTelegraphs,
    /// The units' sounds, and this frame's for the sound system.
    sounds: UnitSounds,
    audio: Option<UnitAudio>,
    /// What the ground's layers are made of, for the units' steps.
    materials: HashMap<u32, world::LayerMaterial>,
    /// Whether the player's figure was last drawn dead; `None` before the first time.
    was_dead: Option<bool>,
    offline: bool,
    /// The colour of the outline around the marked unit, and the disposition `OPENSTAR_WORLD_OUTLINE` gives the player.
    outline: Outline,
    /// How long the last tick moved on by, seconds.
    frame_dt: f32,
    debug_outline: Option<u32>,
    /// `OPENSTAR_WORLD_FX`: a model's effects played over and over at the player, and how high above its feet.
    fx: Option<(crate::particles::FxInstance, f32)>,
    /// [`sheath_sequences`], empty until the tables are read.
    sheath_sequences: Vec<WeaponSequences>,
    /// `OPENSTAR_WORLD_COMBAT=1`: the units of an offline world fight.
    fighting: bool,
    /// `OPENSTAR_WORLD_CREATURE`: the creature still to be stood before the player, and how far.
    creature: Option<(u32, f32)>,
    /// The drops on the ground, and `OPENSTAR_WORLD_LOOT`'s still to be dropped.
    loot: GroundLoot,
    /// The visual effects of the client-side interaction, by its slot ([`CsiEffect`]): their keys in `casts`.
    csi_effects: HashMap<u8, u32>,
    offline_loot: Vec<openstar_protocol::wire::LootItem>,
    /// `OPENSTAR_WORLD_HEALTH`: the part of the player's health to leave them, percent, until it is done.
    offline_health: Option<u32>,
}

/// `OPENSTAR_WORLD_FX=<m3 path> [<height>]` plays that model's particle effects and its own mesh over and over at the
/// player, that high above its feet (1.5 m by default), to capture them.
fn world_fx(fs: &Arc<FileSystem>) -> Option<(crate::particles::FxInstance, f32)> {
    let value = std::env::var("OPENSTAR_WORLD_FX").ok()?;
    let mut words = value.split_whitespace();
    let path = words.next()?;
    let height = words.next().and_then(|h| h.parse().ok()).unwrap_or(1.5);
    match crate::particles::FxInstance::load(fs, path) {
        Ok(fx) => Some((fx, height)),
        Err(e) => {
            log::warn!("OPENSTAR_WORLD_FX {path}: {e:#}");
            None
        }
    }
}

/// `OPENSTAR_WORLD_CREATURE=<Creature2 id> [<distance>]` stands that creature so many metres before the player (6 by
/// default), facing it, in an offline world.
fn world_creature() -> Option<(u32, f32)> {
    let value = std::env::var("OPENSTAR_WORLD_CREATURE").ok()?;
    let mut words = value.split_whitespace();
    let creature = words.next().and_then(|id| id.parse().ok());
    if creature.is_none() {
        log::warn!("OPENSTAR_WORLD_CREATURE={value}: expected <Creature2 id> [<distance>]");
    }
    Some((creature?, words.next().and_then(|d| d.parse().ok()).unwrap_or(6.0)))
}

/// The player's unit id in an offline world, where no server names one (for `OPENSTAR_WORLD_CAST`).
pub const OFFLINE_PLAYER: u32 = u32::MAX;

/// The unit id of `OPENSTAR_WORLD_CREATURE`'s creature.
pub const OFFLINE_CREATURE: u32 = OFFLINE_PLAYER - 1;

impl cast_anim::Stage for WorldStage<'_> {
    fn weapon_class(&self, unit: u32) -> u32 {
        self.entities.weapon_class(unit)
    }
    fn mode(&self, unit: u32) -> u32 {
        if Some(unit) == self.player { self.mode } else { self.entities.mode(unit) }
    }
    fn place(&self, unit: u32) -> Option<(Vec3, f32)> {
        if Some(unit) == self.player { Some(self.place) } else { self.entities.place(unit) }
    }
    fn ground_normal(&self, at: Vec3) -> Vec3 {
        terrain_normal(self.areas, at.x, at.z)
    }
    fn player(&self) -> Option<u32> {
        self.player
    }
    fn fallbacks(&self) -> &HashMap<u16, u16> {
        self.fallbacks
    }
    fn passes(&self, unit: u32, id: u32) -> bool {
        self.units.is_some_and(|u| u.check_prerequisite(unit, id) == Some(true))
    }
    fn event_ms(&self, delay: &crate::scene::EventDelay, seed: u16) -> Option<f32> {
        self.scene?.event_delay_ms(delay, seed, self.player)
    }
    fn rolling(&self, unit: u32) -> bool {
        let state = if Some(unit) == self.player { self.state } else { self.entities.state(unit) };
        state & (STATE_ROLL | STATE_ROLL_BACK | STATE_ROLL_RECOVERY) != 0
    }
}

/// Whether the figure can move at `at`: the tile there is in, with what is solid on it.
///
/// After its physics step the client's movement update (`FUN_1403a25c0`, `0x1403a595a`) asks the scene about the point
/// the step led to (`CScene` vtable `+0x1b8`, `FUN_14036d040`, mask `0xa0041`) and leaves the figure where it was when
/// that fails. It fails for a point outside the world's tiles (`scene + 0x88c..+0x898`) and for a tile that is not in
/// the scene (`scene + 0x8e0`); whether the tile has terrain is not asked, so a hall made of props alone is walked like
/// any ground. A tile or an object that is still being read is waited for on the spot (`FUN_14037cb70`,
/// `FUN_14036bea0`), where ours arrive later: the figure is held until they do. **PROVISIONAL**: a tile with neither
/// cells nor props is taken for one the map has no file for.
fn tile_is_in(areas: &HashMap<TileId, Arc<Area>>, collision: &mut CollisionWorld, near: &HashSet<u32>, at: Vec3) -> bool {
    let Some(tile) = area::tile_at(at.x, at.z) else { return false };
    areas.get(&tile).is_some_and(|a| !a.cells.is_empty() || !a.props.is_empty()) && collision.tile_settled(tile, near)
}

/// Terrain height under world `(x, z)` from the loaded tiles.
fn terrain_height(areas: &HashMap<TileId, Arc<Area>>, x: f32, z: f32) -> Option<f32> {
    let tile = area::tile_at(x, z)?;
    areas.get(&tile)?.height_at(x - area::tile_origin(tile.0), z - area::tile_origin(tile.1))
}

/// The terrain's normal under world `(x, z)`, from the heights half a metre to each side; straight up where a
/// height is missing. **PROVISIONAL**: the client keeps the normal its ground query found under the unit (unit
/// `+0x1740`), which may be a prop's; this is the terrain's alone.
fn terrain_normal(areas: &HashMap<TileId, Arc<Area>>, x: f32, z: f32) -> Vec3 {
    const STEP: f32 = 0.5;
    let h = |dx: f32, dz: f32| terrain_height(areas, x + dx, z + dz);
    match (h(-STEP, 0.0), h(STEP, 0.0), h(0.0, -STEP), h(0.0, STEP)) {
        (Some(w), Some(e), Some(n), Some(s)) => Vec3::new(w - e, 2.0 * STEP, n - s).normalize_or(Vec3::Y),
        _ => Vec3::Y,
    }
}

/// The units as the spell effects see them: their points as the scene last posed them.
struct FxStage<'a> {
    stage: &'a WorldStage<'a>,
    scene: &'a crate::scene::Scene,
    view: crate::scene::View,
}

impl crate::spell_fx::FxUnits for FxStage<'_> {
    fn view(&self) -> Option<crate::scene::View> {
        Some(self.view)
    }
    fn attachment(&self, unit: u32, id: u16, item: (u16, u8)) -> Option<glam::Mat4> {
        self.scene.unit_attachment(unit, self.stage.player, id, item)
    }
    fn item_model(&self, unit: u32, item: (u16, u8)) -> Option<(Arc<str>, Arc<[u16]>)> {
        self.scene.unit_item_model(unit, self.stage.player, item)
    }
    fn position(&self, unit: u32) -> Option<Vec3> {
        cast_anim::Stage::place(self.stage, unit).map(|(at, _)| at)
    }
    fn reach(&self, unit: u32) -> f32 {
        // The player's figure is drawn from its race, at its own size.
        let other = (Some(unit) != self.stage.player).then(|| self.stage.entities.reach(unit)).flatten();
        other.unwrap_or(crate::telegraph::HIT_RADIUS)
    }
    fn size(&self, unit: u32) -> f32 {
        let other = (Some(unit) != self.stage.player).then(|| self.stage.entities.size(unit)).flatten();
        other.unwrap_or(1.0)
    }
    fn frame(&self, unit: u32) -> Option<glam::Mat4> {
        let (at, yaw) = cast_anim::Stage::place(self.stage, unit)?;
        Some(glam::Mat4::from_rotation_translation(glam::Quat::from_rotation_y(yaw), at))
    }
    fn ground_normal(&self, at: Vec3) -> Vec3 {
        cast_anim::Stage::ground_normal(self.stage, at)
    }
    fn mesh(&self, unit: u32) -> Option<crate::spell_fx::UnitMesh> {
        self.scene.unit_mesh(unit, self.stage.player)
    }
    fn state(&self, unit: u32, id: u16, item: (u16, u8)) -> Option<crate::particles::StateValue> {
        self.scene.unit_point_state(unit, self.stage.player, id, item)
    }
}

/// The units as their marks see them, with the effects on them.
struct MarkedUnits<'a>(&'a FxStage<'a>, &'a crate::spell_fx::SpellEffects);

impl crate::unit_marks::MarkStage for MarkedUnits<'_> {
    fn point(&self, unit: u32, id: u16) -> Option<glam::Mat4> {
        self.0.scene.unit_attachment(unit, self.0.stage.player, id, (0, 0))
    }
    fn place(&self, unit: u32) -> Option<Vec3> {
        self.0.scene.unit_place(unit)
    }
    fn extent(&self, unit: u32) -> (f32, f32) {
        let size = crate::spell_fx::FxUnits::size(self.0, unit);
        // The player's figure is drawn from its race, at its own size.
        let other = (Some(unit) != self.0.stage.player).then(|| self.0.stage.entities.radius(unit)).flatten();
        (other.unwrap_or(crate::telegraph::HIT_RADIUS), size)
    }
    fn overlay(&self, unit: u32) -> StateValue {
        self.1.overlay(unit)
    }
}

/// The ray under pixel `at` of a screen of `size` pixels, from the camera's near plane to its far one.
fn screen_ray(camera: &CameraPose, at: (f32, f32), size: (f32, f32)) -> (Vec3, Vec3) {
    let aspect = size.0 / size.1;
    let proj = glam::Mat4::perspective_rh(camera.fov_for_aspect(aspect), aspect, 0.1, 1000.0);
    let inv = (proj * camera.view()).inverse();
    let (x, y) = (2.0 * at.0 / size.0 - 1.0, 1.0 - 2.0 * at.1 / size.1);
    (inv.project_point3(Vec3::new(x, y, 0.0)), inv.project_point3(Vec3::new(x, y, 1.0)))
}

/// The first of `units` that the ray meets and `pickable` lets through, 0 for none, with its model key.
fn unit_on_ray(
    units: &[(u32, glam::Mat4, Arc<str>)],
    (near, far): (Vec3, Vec3),
    shape: &dyn Fn(&str) -> Option<Arc<crate::scene::PickShape>>,
    pickable: &dyn Fn(u32) -> bool,
) -> (u32, String) {
    let _hits = crate::frame_profile::span("    cursor: hits");
    // Those whose box the ray goes through, by where it enters it: a unit is crossed no nearer than that, so
    // once one is hit, those entered further off need no look. Trying every one's triangles took 2 ms a frame
    // in a town.
    let mut entered = Vec::new();
    for (unit, world, key) in units.iter().filter(|p| pickable(p.0)) {
        let to_model = world.inverse();
        let (o, e) = (to_model.transform_point3(near), to_model.transform_point3(far));
        let shape = shape(key);
        // The same t along the ray in model and world space.
        let entry = match &shape {
            Some(s) => s.entry(o, e - o),
            None => figure_hit(o, e - o),
        };
        if let Some(entry) = entry {
            entered.push((entry, o, e - o, shape, *unit, key));
        }
    }
    entered.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best: Option<(f32, u32, &Arc<str>)> = None;
    for (entry, o, d, shape, unit, key) in entered {
        if best.as_ref().is_some_and(|(bt, _, _)| entry >= *bt) {
            break;
        }
        let t = match shape {
            Some(s) => s.hit(o, d),
            None => Some(entry),
        };
        if let Some(t) = t.filter(|&t| best.as_ref().is_none_or(|(bt, _, _)| t < *bt)) {
            best = Some((t, unit, key));
        }
    }
    best.map_or((0, String::new()), |(_, id, key)| (id, key.to_string()))
}

/// Where a ray, from the camera's near plane toward its far one, first meets the world within [`CLICK_REACH`].
fn ray_meets(world: &impl crate::collision::TriangleSource, (near, far): (Vec3, Vec3)) -> Option<[f32; 3]> {
    let to = near + (far - near).normalize_or_zero() * CLICK_REACH;
    crate::collision::sweep_sphere(world, 0.02, near, to).map(|t| near.lerp(to, t).to_array())
}

/// Whether a figure of hit radius `radius` standing at `from` sees the place `to` (`FUN_14047d830`): from eyes 2 m up, or
/// the radius when that is more, to the place or a metre over it.
fn sees_place(world: &impl crate::collision::TriangleSource, from: Vec3, radius: f32, to: Vec3) -> bool {
    let eye = from + Vec3::Y * radius.max(2.0);
    [to, to + Vec3::Y].iter().any(|&p| crate::collision::sweep_sphere(world, 0.01, eye, p).is_none())
}

/// The world as the text floaters see it, through this frame's camera.
pub struct FloaterView<'a> {
    scene: &'a crate::scene::Scene,
    entities: &'a Entities,
    player: Option<u32>,
    position: Vec3,
    camera: CameraPose,
    view_proj: glam::Mat4,
    size: (f32, f32),
}

impl FloaterView<'_> {
    /// Where the model of `unit` has attachment point `id`, `None` without one.
    pub fn point(&self, unit: u32, id: u16) -> Option<[f32; 3]> {
        let at = self.scene.unit_attachment_facing(unit, self.player, id, self.camera.eye, self.camera.up);
        at.map(|p| p.to_array())
    }
}

impl openstar_lua::floater::FloaterStage for FloaterView<'_> {
    fn anchor(&self, unit: u32, attachment: i32) -> Option<[f32; 3]> {
        let stands = if Some(unit) == self.player { Some(self.position) } else { self.entities.place(unit).map(|p| p.0) };
        let point = u16::try_from(attachment).ok().and_then(|id| self.point(unit, id));
        // The model of a unit that is gone may still be posed.
        stands.map(|at| point.unwrap_or(at.to_array()))
    }

    fn project(&self, at: [f32; 3], [right, up]: [f32; 2]) -> Option<(f32, f32)> {
        let side = self.camera.forward.cross(self.camera.up).normalize_or(Vec3::X);
        let above = side.cross(self.camera.forward).normalize_or(Vec3::Y);
        let clip = self.view_proj * (Vec3::from_array(at) + side * right + above * up).extend(1.0);
        let ndc = (clip.x / clip.w, clip.y / clip.w);
        (clip.w > 0.0).then(|| ((ndc.0 + 1.0) / 2.0 * self.size.0, (1.0 - ndc.1) / 2.0 * self.size.1))
    }
}

/// The session as [`CastAnimations`] sees it.
struct WorldStage<'a> {
    entities: &'a Entities,
    player: Option<u32>,
    place: (Vec3, f32),
    /// The player's `SetMode`.
    mode: u32,
    /// The player's `SetState` bits of a dash.
    state: u32,
    fallbacks: &'a HashMap<u16, u16>,
    areas: &'a HashMap<TileId, Arc<Area>>,
    units: Option<&'a Units>,
    /// The scene the units are drawn in, for what waits on their animations as a message comes.
    scene: Option<&'a crate::scene::Scene>,
}

impl WorldSession {
    /// Start loading `def` with the player at `position` facing `yaw`.
    /// `offline`: no server to wait for (`OPENSTAR_WORLD`).
    pub fn new(
        fs: Arc<FileSystem>,
        def: WorldDef,
        position: [f32; 3],
        yaw: f32,
        offline: bool,
        view_distance: f32,
    ) -> WorldSession {
        let position = Vec3::from_array(position);
        let mut streamer = Streamer::new(fs.clone(), def.asset_path.clone());
        // Ask for the spawn's tiles now, not at the first tick: the workers read them (and the models they place)
        // while the main thread is still building the game state and loading the in-game addons.
        streamer.update(position.x, position.z, view_distance);
        let loading_screen = loading_screen(&fs, def.loading_screen());
        let fs_for_tables = fs.clone();
        let now = Instant::now();
        // `OPENSTAR_WORLD_CAMERA=<distance> <pitch radians> [<yaw radians>]`
        // sets the starting camera orbit, for captures (looking down by the
        // pitch; the yaw turns the camera from behind the player).
        let orbit: Vec<f32> = std::env::var("OPENSTAR_WORLD_CAMERA")
            .unwrap_or_default()
            .split([' ', ','])
            .filter_map(|s| s.parse().ok())
            .collect();
        WorldSession {
            spawn_tiles: world::tiles_within(position.x, position.z, view_distance),
            view_distance,
            far_fog_distance: world::FAR_RADIUS,
            map_stem: def.map_stem().into(),
            skies: crate::world_sky::WorldSkies::new(fs.clone(), def.id),
            room_zone: None,
            def,
            tiles: VecDeque::new(),
            streamer,
            areas: HashMap::new(),
            near: Default::default(),
            collision: CollisionWorld::default(),
            mover: Mover::new(PLAYER_HALF_WIDTH, PLAYER_HEIGHT),
            body: Body { position, grounded: true, ..Default::default() },
            models: VecDeque::new(),
            models_making: 0,
            models_uploaded: 0,
            terrain_making: false,
            leaving: VecDeque::new(),
            figures: VecDeque::new(),
            loading: true,
            loading_since: now,
            server_ready: offline,
            loading_screen,
            position,
            yaw,
            camera: WorldCamera::new(
                yaw,
                orbit.get(2).copied().unwrap_or(0.0),
                orbit.get(1).map_or(CAMERA_PITCH, |down| -down),
                orbit.first().copied().unwrap_or(CAMERA_DISTANCE),
            ),
            settings: PlaySettings::default(),
            // `OPENSTAR_WORLD_HOLD=<keys>` (some of w, a, s, d, q, e, f, space and 1..8) holds those
            // keys once the world is in, to capture the figure moving or casting: pressed through
            // the bindings like any key (W forward, A / D turn, Q / E strafe,
            // F interact, space jump, 1..8 the action bar's first slots).
            // `<keys>@<ms>` presses them that long after `OPENSTAR_WORLD_CAST`'s first cast.
            hold_delay: std::env::var("OPENSTAR_WORLD_HOLD")
                .ok()
                .and_then(|v| v.split_once('@')?.1.parse().ok())
                .map(Duration::from_millis),
            hold: std::env::var("OPENSTAR_WORLD_HOLD")
                .unwrap_or_default()
                .split('@')
                .next()
                .unwrap_or_default()
                .chars()
                .filter_map(|c| match c.to_ascii_lowercase() {
                    'w' => Some(0x11),
                    'a' => Some(0x1e),
                    's' => Some(0x1f),
                    'd' => Some(0x20),
                    'q' => Some(0x10),
                    'e' => Some(0x12),
                    'f' => Some(0x21),
                    ' ' => Some(0x39),
                    // The digits' scan codes run 0x02 ('1') to 0x09 ('8').
                    d @ '1'..='8' => Some(0x02 + (d as u32 - '1' as u32)),
                    _ => None,
                })
                .collect(),
            dragging: false,
            auto_look: AutoLook::default(),
            auto_looks: false,
            interrupted: false,
            covered: false,
            focused: true,
            driven: std::env::var_os("OPENSTAR_DRIVEN").is_some(),
            cursor: None,
            cursor_ray: Default::default(),
            placed: None,
            cursor_track: Default::default(),
            cursor_hold: None,
            autorun: false,
            jump: false,
            jumped_at: now,
            jumping: false,
            double_jumped: false,
            replay_jump_start: false,
            velocity: Vec3::ZERO,
            slide: None,
            move_target: Vec3::ZERO,
            move_input: false,
            air_time: 0.0,
            dash: dash::PlayerDash::new(offline),
            forced: Default::default(),
            platform: None,
            swimming: swim::Swimming::default(),
            pad: Default::default(),
            pad_aim: None,
            held_actions: Default::default(),
            move_keys: false,
            unit: None,
            control: None,
            drive_by: Drive::ON_FOOT,
            steering: None,
            ride: None,
            falling: None,
            state: 0x101,
            interval: DEFAULT_INTERVAL,
            started: now,
            last_send: now,
            sent: None,
            snap_next: true,
            last_tick: now,
            motion: Motion::Idle,
            gear: GEAR_IDLE,
            going: 0.0,
            fall: Default::default(),
            fallbacks: sequence_fallbacks(&fs_for_tables),
            transitions: sequence_transitions(&fs_for_tables),
            stand_blend_ms: stand_blend_ms(&fs_for_tables),
            can_strafe: None,
            body_turn: BodyTurn::default(),
            turn_pose: TurnPose::default(),
            turn_once: std::env::var("OPENSTAR_WORLD_TURN").ok().and_then(|v| v.parse().ok()).map(f32::to_radians),
            fixed_time: std::env::var("OPENSTAR_WORLD_TIME").ok().and_then(|v| v.parse().ok()),
            fixed_eye: std::env::var("OPENSTAR_WORLD_EYE").ok().and_then(|v| {
                let v: Vec<f32> = v.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                let [x, y, z, along_x, along_y, along_z] = v[..] else { return None };
                Some((Vec3::new(x, y, z), Vec3::new(along_x, along_y, along_z).try_normalize()?))
            }),
            stance: Stance::default(),
            weapon_toggle: None,
            move_speed_sent: MoveSpeedSent::NotYet,
            zone_report: ZoneReport::default(),
            zone_due: None,
            zone_checked: now,
            sprinting: false,
            casts: CastAnimations::new(fs_for_tables.clone(), offline),
            shake: CameraShake::new(&fs_for_tables),
            shaken: Shake::default(),
            lean: (0.0, 0.0),
            highlights: Highlights::new(),
            stealths: Stealths::new(),
            sounds: UnitSounds::new(fs_for_tables.clone()),
            audio: None,
            materials: world::layer_materials(&fs_for_tables),
            spell_fx: crate::spell_fx::SpellEffects::new(fs_for_tables.clone()),
            marks: crate::unit_marks::UnitMarks::new(fs_for_tables.clone()),
            unit_effects: Default::default(),
            emote_effects: HashMap::new(),
            carriers: Default::default(),
            missiles: crate::spell_missile::SpellMissiles::new(fs_for_tables.clone()),
            cutscene: cutscene::Cutscene::new(fs_for_tables.clone()),
            world_ready: false,
            weather: crate::weather::Weather::new(fs_for_tables.clone()),
            clutter: crate::clutter::Field::new(fs_for_tables.clone()),
            winds: crate::wind::Winds::new(&fs_for_tables),
            screen_fx: crate::screen_fx::ScreenFx::new(fs_for_tables.clone()),
            telegraphs: GroundTelegraphs::new(
                fs_for_tables.clone(),
                TelegraphSettings::read(&openstar_lua::new_console_variables()),
            ),
            was_dead: None,
            offline,
            outline: Outline::load(&fs_for_tables),
            frame_dt: 0.0,
            debug_outline: crate::outline::debug_disposition(),
            fx: world_fx(&fs_for_tables),
            sheath_sequences: Vec::new(),
            fighting: offline && std::env::var_os("OPENSTAR_WORLD_COMBAT").is_some(),
            creature: world_creature().filter(|_| offline),
            loot: GroundLoot::default(),
            csi_effects: HashMap::new(),
            offline_loot: if offline { crate::loot::offline_loot() } else { Vec::new() },
            offline_health: if offline { crate::screen_fx::env_number("OPENSTAR_WORLD_HEALTH") } else { None },
            entities: Entities::new(fs_for_tables),
        }
    }

    /// `particle.envParticleScale`: how much of its particles the weather spawns ([`crate::graphics`]).
    pub fn set_particle_scale(&mut self, scale: f32) {
        self.weather.amount = scale;
    }

    pub fn is_loading(&self) -> bool {
        self.loading
    }

    /// Dress the player of an offline world, which no server registers, in `gear`.
    pub fn stand_in(&mut self, gear: impl IntoIterator<Item = crate::costume::Visual>) {
        self.entities.stand_in(OFFLINE_PLAYER, gear);
    }

    /// Whether there is no server, and so no unit for the player.
    pub fn is_offline(&self) -> bool {
        self.offline
    }

    /// The units around the player and what they and it look like.
    pub fn entities(&self) -> &Entities {
        &self.entities
    }

    /// Where the player stands.
    pub fn position(&self) -> [f32; 3] {
        self.position.to_array()
    }

    /// The way the player faces, in radians from north (-z) to the west.
    pub fn yaw(&self) -> f32 {
        self.yaw
    }

    /// The `WorldZone.tbl` id where the player is: that of the building's room they are in, which goes before the ground's
    /// (`FUN_1402d1210`), else from the streamed tile it stands on (`Area::zone_at`, as
    /// [`world::ZoneProbe`] reads it); `None` until that tile has loaded.
    pub fn player_zone(&self) -> Option<u32> {
        if self.room_zone.is_some() {
            return self.room_zone;
        }
        let (x, z) = (self.position.x, self.position.z);
        let id = area::tile_at(x, z)?;
        let tile = self.areas.get(&id)?;
        Some(tile.zone_at(x - area::tile_origin(id.0), z - area::tile_origin(id.1)))
    }

    /// This frame's camera: a scripted cinematic's, or the one behind the player (`world_camera.rs`).
    pub fn camera(&self) -> CameraPose {
        // The camera's own model moves a scripted one's place alone (`0x1405d598b` on).
        let scripted = self.cutscene.view.map(|view| {
            let offset = if self.settings.camera.shake { self.shaken.offset } else { Vec3::ZERO };
            CameraPose { eye: view.eye + view.view().inverse().transform_vector3(offset), ..view }
        });
        let pose = scripted.unwrap_or_else(|| self.camera.pose());
        self.fixed_eye.map_or(pose, |(eye, forward)| CameraPose { eye, forward, up: Vec3::Y, ..pose })
    }

    /// Whether this frame's camera is under water.
    pub fn eye_under_water(&self) -> bool {
        self.eye_in().is_some()
    }

    /// The water this frame's camera is in.
    fn eye_in(&self) -> Option<openstar_vfs::area::WaterPoint> {
        let eye = self.camera().eye;
        self.sheet_at(eye).filter(|w| w.height > eye.y)
    }

    /// Lean into the turn made in the last `dt` seconds ([`openstar_rules::camera::lean`]). The camera alone shows it.
    ///
    /// **PROVISIONAL**: a passenger has none; the client takes the vehicle's.
    ///
    /// [`openstar_rules::camera::lean`]: openstar_lua::openstar_rules::camera::lean
    fn lean_into_the_turn(&mut self, dt: f32) {
        let (lean, faced) = self.lean;
        let turned = world_camera::wrap(self.yaw - faced);
        let to = self.move_target.with_y(0.0);
        let ahead = to.dot(Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos()));
        let (run, swims) = (self.drive_by.run, self.swimming.on);
        let lean = openstar_lua::openstar_rules::camera::lean(lean, dt, turned, ahead, to.length(), run, swims);
        self.lean = (lean, self.yaw);
    }

    /// Bring the camera along once the figure has moved.
    fn follow_with_camera(&mut self, dt: f32, focus: [Option<f32>; 2]) {
        if self.loading {
            // Nothing to keep out of yet: start over once the world is there.
            self.camera.cut();
        }
        self.shaken = self.shake.tick(dt);
        let solid = WorldTriangles { areas: &self.areas, props: &self.collision };
        let ground = |at: Vec3, depth: f32| floor_under(&solid, at, depth);
        let water = |at: Vec3| self.sheet_at(at).map(|w| (w.height, w.normal[1]));
        let at = Surroundings {
            feet: self.position,
            height: FIGURE_HEIGHT,
            focus,
            world: &ViewTriangles { areas: &self.areas, props: &self.collision },
            ground: &ground,
            water: &water,
            radius: camera_radius(self.settings.camera.fov_y_deg),
            lean: self.lean.0,
            shake: self.shaken,
        };
        let mut camera = self.camera.clone();
        camera.follow(dt, &self.settings.camera, &at);
        self.camera = camera;
        let pose = self.camera.pose();
        log::trace!(
            target: "camera",
            "t {} eye {:.4?} forward {:.4?} fov {:.3} lean {:.4} shake {:.4?} fov {:.3} facing {:.4}",
            self.started.elapsed().as_millis(),
            pose.eye.to_array(),
            pose.forward.to_array(),
            pose.fov_y.to_degrees(),
            self.lean.0,
            self.shaken.offset.to_array(),
            self.shaken.fov_y_deg,
            self.yaw
        );
    }

    /// The unit under the cursor (`FUN_1403a1b40`), 0 for none, with its model key: the cursor's ray through the
    /// camera against each drawn unit's model triangles in bind pose, the nearest hit. `shape` gives a model's
    /// triangles by its key; a figure has none and stands in a box a metre wide and two high.
    ///
    /// **PROVISIONAL**: the client casts the ray into its physics world (`world + 0x7248`, vtable `+0x1a8`), first
    /// exactly (flags 0x1011) and then as a 0.25 m sphere (flags 0x1000), against the units' collision shapes, and
    /// filters the unit hit with `FUN_1403a2290` (`pickable`, `Units::pickable`); the units have no
    /// collision shapes here, and the models are not posed.
    pub fn unit_under_cursor(
        &self,
        size: (u32, u32),
        shape: &dyn Fn(&str) -> Option<std::sync::Arc<crate::scene::PickShape>>,
        pickable: &dyn Fn(u32) -> bool,
    ) -> (u32, String) {
        let (Some((cx, cy)), true) = (self.cursor, size.0 > 0 && size.1 > 0) else { return (0, String::new()) };
        let (near, far) = screen_ray(&self.camera(), (cx as f32, cy as f32), (size.0 as f32, size.1 as f32));
        self.cursor_ray.set(Some((near, far)));
        unit_on_ray(&self.units_drawn(), (near, far), shape, pickable)
    }

    /// Where the tick put the units it draws, each with its model's key; made anew when it drew none
    /// (`OPENSTAR_HIDE_UNITS`).
    fn units_drawn(&self) -> std::borrow::Cow<'_, [(u32, glam::Mat4, Arc<str>)]> {
        match &self.placed {
            Some(placed) => placed.into(),
            None => self.entities.placements().into_iter().map(|p| (p.unit, p.world, p.key)).collect::<Vec<_>>().into(),
        }
    }

    /// Where a click under the mouse meets the world (`FUN_1404d8db0` casts into `world + 0x7248`), `None` for the sky.
    /// **PROVISIONAL**: along the ray of the last [`WorldSession::unit_under_cursor`], as far as [`CLICK_REACH`].
    pub fn world_under_cursor(&self) -> Option<[f32; 3]> {
        let world = ViewTriangles { areas: &self.areas, props: &self.collision };
        self.cursor_ray.get().and_then(|ray| ray_meets(&world, ray))
    }

    /// The place of the armed ground reticle under the mouse, on a screen of `size` pixels, told to `units`, and what to
    /// draw there (`FUN_14053a210`, `spec/rules/ground-reticle.md`); nothing is drawn while the mouse is on the sky.
    ///
    /// The ray and the sight (flags 0x4041) meet what a mover collides with: the ground, the props' collision meshes and the
    /// units that collide, which are doors, platforms and `SimpleCollidable` units; a unit one walks through stops neither.
    fn aim_reticle(&self, units: &Units, size: (f32, f32)) -> Option<crate::telegraph::Reticle> {
        /// How far along the ray to the ground the place is.
        const SHORT_OF: f32 = 0.99;
        let armed = units.ground_reticle()?;
        let world = WorldTriangles { areas: &self.areas, props: &self.collision };
        let under_mouse = || {
            let (x, y) = self.cursor?;
            let (near, far) = screen_ray(&self.camera(), (x as f32, y as f32), size);
            Some(near.lerp(Vec3::from_array(ray_meets(&world, (near, far))?), SHORT_OF))
        };
        let place = self.pad_aim.or_else(under_mouse);
        units.set_ground_place(place.map(|at| openstar_lua::ground_reticle::GroundPlace {
            at: at.to_array(),
            in_sight: sees_place(&world, self.position, crate::telegraph::HIT_RADIUS, at),
        }));
        let valid = units.ground_place_valid();
        place.map(|at| crate::telegraph::Reticle { spell4_id: armed.spell4_id, at, yaw: self.yaw, valid })
    }

    /// Outline the unit `units` marks this frame (`spec/rules/unit-highlight.md`), once its mouse-over unit is set; none
    /// while the mouse is over a window (`over_window`) or the world loads.
    pub fn mark_unit(&mut self, units: &Units, over_window: bool, scene: &mut Scene) {
        let player = self.unit.or(self.offline.then_some(OFFLINE_PLAYER));
        let marked = match (self.debug_outline, player) {
            _ if self.loading => None,
            (Some(disposition), Some(unit)) => Some(Marked { unit, disposition: Some(disposition), models: vec![unit] }),
            _ => Some(units.marked_unit(over_window)).filter(|&u| u != 0).map(|unit| Marked {
                unit,
                disposition: units.marked_disposition(unit),
                models: units.marked_models(unit).into_iter().chain(self.entities.part_of(unit)).collect(),
            }),
        };
        scene.set_outline(self.outline.tick(self.frame_dt, marked), player);
    }

    /// The world as the windows that follow units see it ([`openstar_lua::WorldView`]), on a screen of `size` pixels:
    /// the models as `scene` last posed them and this frame's camera. `None` while the world loads, when the client
    /// leaves those windows alone (`world + 0x7b48`, `spec/rules/nameplate-placement.md` §2.3).
    pub fn world_view<'a>(&self, scene: &'a Scene, size: (u32, u32)) -> Option<SceneView<'a>> {
        if self.loading || size.0 == 0 || size.1 == 0 {
            return None;
        }
        let size = (size.0 as f32, size.1 as f32);
        let (camera, aspect) = (self.camera(), size.0 / size.1);
        let proj = glam::Mat4::perspective_rh(camera.fov_for_aspect(aspect), aspect, 0.1, 1000.0);
        Some(SceneView { scene, player: self.unit, view_proj: proj * camera.view(), size })
    }

    /// The world for the text floaters on a screen of `size` pixels; `None` while it loads.
    pub fn floater_view<'a>(&'a self, scene: &'a crate::scene::Scene, size: (f32, f32)) -> Option<FloaterView<'a>> {
        if self.loading || size.0 <= 0.0 || size.1 <= 0.0 {
            return None;
        }
        let camera = self.camera();
        let aspect = size.0 / size.1;
        let proj = glam::Mat4::perspective_rh(camera.fov_for_aspect(aspect), aspect, 0.1, 1000.0);
        Some(FloaterView {
            scene,
            entities: &self.entities,
            player: self.unit.or(self.offline.then_some(OFFLINE_PLAYER)),
            position: self.position,
            view_proj: proj * camera.view(),
            camera,
            size,
        })
    }

    /// The drawn units `keep` accepts within the tab range of the player, in camera space, and the player's own
    /// position there (`FUN_14055a5f0`: the camera's view matrix at `camera + 0x60`, `FUN_140401060`).
    pub fn tab_units(&self, keep: &dyn Fn(u32) -> bool) -> (Vec<TabUnit>, [f32; 3]) {
        let view = self.camera().view();
        let range = openstar_lua::targeting::TAB_RANGE;
        let units = self
            .entities
            .placements()
            .into_iter()
            .filter(|p| keep(p.unit))
            .filter_map(|p| {
                let at = p.world.w_axis.truncate();
                let dist_sq = at.distance_squared(self.position);
                (dist_sq <= range * range)
                    .then(|| TabUnit { id: p.unit, view: view.transform_point3(at).to_array(), dist_sq })
            })
            .collect();
        (units, view.transform_point3(self.position).to_array())
    }

    /// What the player's character is doing, for the input context (`openstar_lua::targeting::PlayerMotion`).
    /// **PROVISIONAL**: there is no sitting or lying down here yet, one who steers a vehicle runs with any move, and moving is
    /// any motion of the legs but standing.
    pub fn player_motion(&self) -> PlayerMotion {
        let gear = gear_of(self.motion);
        let steers = self.steering.is_some() && self.move_input;
        let running = gear == 4 || steers;
        let moving = steers || self.motion != Motion::Idle;
        let surface = self.water_at(self.position + Vec3::Y * self.swimming.extent.middle);
        PlayerMotion {
            jumping: self.jumping,
            swimming: self.swimming.on,
            depth: surface.map_or(0.0, |y| (y - self.position.y).max(0.0)),
            running,
            sprinting: gear == 5,
            in_air: self.state & 0x4 != 0,
            moving,
            ..Default::default()
        }
    }

    /// The key that draws and sheathes the weapon (`FUN_1404da9d0`): the server is asked (0x0177), and the weapon goes at
    /// once.
    /// On a mount or in a vehicle it only sheathes.
    pub fn toggle_weapon(&self, units: &openstar_lua::Units) {
        let rides = units.player().and_then(|p| units.get(p).map(|u| u.riding.0 != 0)).unwrap_or(true);
        if let Some(sheathe) = self.weapon_toggle.filter(|&sheathe| !rides || sheathe) {
            units.toggle_weapon(sheathe);
        }
    }

    /// Whether a window wants the mouse ([`openstar_ui::WindowTree::interrupts`]), and whether the Options screen or the
    /// store covers the world.
    pub fn set_covered(&mut self, interrupted: bool, covered: bool) {
        (self.interrupted, self.covered) = (interrupted, covered);
    }

    /// Whether automatic mouse mode is on: the mouse turns the figure with no button held.
    pub fn auto_looking(&self) -> bool {
        self.auto_looks
    }

    /// Automatic mouse mode this frame (`FUN_14055a3f0`, `FUN_14055a260`), and the mouse with it.
    ///
    /// **PROVISIONAL**: what else holds it off (`0x140c659f0`) was not followed; and a passenger's vehicle does not
    /// count as moving.
    fn look_by_itself(&mut self, units: &openstar_lua::Units, input: &KeyBindings, locked: bool) {
        let set = self.settings.auto_look;
        let moving = self.state & 0x2 != 0;
        let focused = self.focused || self.driven;
        self.auto_look.update(&set, self.interrupted, focused, moving, self.in_combat(units));
        self.auto_look.set_placing(units.ground_reticle().is_some());
        let on = focused && !self.covered && !locked && !self.loading && self.auto_look.is_on(&set);
        if on != self.auto_looks {
            log::debug!("automatic mouse mode {}", if on { "on" } else { "off" });
            self.auto_looks = on;
            units.set_auto_look(on);
            if !locked {
                self.capture_mouse(input);
            }
            input.set_mouse_look(self.dragging);
        }
    }

    fn in_combat(&self, units: &openstar_lua::Units) -> bool {
        self.unit.and_then(|id| units.get(id).map(|u| u.in_combat)).unwrap_or(false)
    }

    /// The mouse is the camera's while a button or automatic mouse mode has it (`FUN_1404d7830`).
    fn capture_mouse(&mut self, input: &KeyBindings) {
        let down = |action| input.is_action_down(action);
        self.dragging = self.auto_looks || down(ACTION_MOUSE_TURN) || down(ACTION_MOUSE_LOOK);
        self.cursor_hold = if self.dragging { self.cursor_hold.or(self.cursor) } else { None };
    }

    /// Whether the turn keys strafe (`FUN_1404dac20`): MouseTurn is down, or automatic mouse mode does the turning.
    fn turn_keys_strafe(&self, units: Option<&openstar_lua::Units>, mouse_turn: bool) -> bool {
        let fights = units.is_some_and(|u| self.in_combat(u));
        mouse_turn || self.auto_looks && !self.settings.auto_look.keys_turn(fights)
    }

    /// Whether the mouse holds the camera (the input manager's mouse look, `mgr + 0x6a874`).
    pub fn mouse_captured(&self) -> bool {
        self.dragging
    }

    /// Terrain height under world `(x, z)` from the loaded tiles.
    pub fn height_at(&self, x: f32, z: f32) -> Option<f32> {
        terrain_height(&self.areas, x, z)
    }

    /// The player's emote as it goes out ([`Entities::own_emote`]).
    pub fn own_emote(&mut self, m: &openstar_protocol::wire::Emote) {
        self.entities.own_emote(m);
    }

    /// Take a message for the units' animations, once `units` has applied it: the cast it starts and whether a unit
    /// is dead are read from there. `scene` tells when a hit falls in its caster's animation.
    pub fn on_spell_message(&mut self, m: &AnyMessage, units: &openstar_lua::Units, scene: Option<&crate::scene::Scene>) {
        self.entities.follow_deaths(m, units);
        let stage = WorldStage {
            entities: &self.entities,
            player: self.unit,
            place: (self.position, self.yaw),
            state: self.dash.state,
            mode: self.swimming.mode(),
            fallbacks: &self.fallbacks,
            areas: &self.areas,
            units: Some(units),
            scene,
        };
        self.casts.on_message(m, units, &stage);
        self.telegraphs.on_message(m, units, &stage);
        units.forced_moves(m).into_iter().for_each(|cause| self.forced_by(cause));
        self.unit_effects.on_message(m);
        // Nothing here reads them.
        drop(units.drain_events());
        let now = self.cinematic_now();
        self.cutscene.on_message(m, now);
        match m {
            // `FUN_1403dc950`: only the player hears the cry at them.
            AnyMessage::PlayUnitVoiceSound(v) if Some(v.listener_unit_id) == self.unit => self.sounds.cry(v.source_unit_id, true),
            AnyMessage::UnitAware(a) => self.sounds.cry(a.unit_id, false),
            _ => {}
        }
    }

    /// Take the in-world part of a network event.
    pub fn on_net_event(&mut self, ev: &NetEvent) {
        self.entities.on_net_event(ev);
        match ev {
            NetEvent::Status(Status::InWorld) => self.server_ready = true,
            NetEvent::PlayerUnit(u) => self.unit = Some(*u),
            NetEvent::ChangeWorld(_) => {
                self.forced.stop();
                self.zone_report = ZoneReport::default();
                self.casts.clear();
                self.shake.clear();
                self.highlights.clear();
                self.stealths.clear();
                self.loot.clear();
                self.csi_effects.clear();
                self.spell_fx.clear();
                self.marks.clear();
                self.carriers.clear();
                self.unit_effects.clear();
                self.emote_effects.clear();
                self.missiles.clear();
                self.cutscene.clear();
                self.weather.clear();
                self.screen_fx.clear();
                self.telegraphs.clear();
                self.sounds.clear();
            }
            NetEvent::InstanceSettings(s) => {
                if s.movement_send_interval_ms > 0 {
                    self.interval = Duration::from_millis(s.movement_send_interval_ms.into());
                }
                // `FUN_1403b67e0` answers every 0x00F1 with `player.moveSpeed` (0x063B): the next tick sends it.
                self.move_speed_sent = MoveSpeedSent::Due;
            }
            NetEvent::MovementControl(m) => {
                self.control = (m.unit_id != 0).then_some(m.unit_id);
                if self.control != self.unit {
                    self.dash.stop();
                    self.forced.stop();
                } else if self.control.is_some() {
                    self.zone_due = self.zone_report.given();
                }
                match self.control {
                    Some(c) if self.control != self.unit => log::info!("world: movement control of unit {c:#x}"),
                    c => log::info!("world: movement control {}", if c.is_some() { "ours" } else { "not ours" }),
                }
            }
            // `FUN_1403ea660`'s other half (0x0639): the client sends no more moves until it is given control again.
            NetEvent::Message(m) if matches!(**m, AnyMessage::ControlRevoked(_)) => {
                self.control = None;
                self.zone_report.revoked();
                self.dash.stop();
                self.forced.stop();
                log::info!("world: movement control revoked");
            }
            NetEvent::EntityCommand(c) if Some(c.unit_id) == self.unit || Some(c.unit_id) == self.steering => {
                // `FUN_14057a830` drops what is said of a unit the client moves itself (unit `+0xd50`): to put the player
                // elsewhere the server takes the control first (0x0639). So a spell's forced move, which the client has
                // made against the world by then (`play/forced.rs`), is not undone by where the server thinks it ends
                // (`spec/rules/forced-movement.md` §1.2).
                if self.control == Some(c.unit_id) {
                    let to = last_position(&c.commands);
                    return log::debug!(target: "move", "0x0638 for the unit we move, to {to:?}: ignored");
                }
                // The server moving our own unit, or the one we steer, while it has it. A place on a platform is in that
                // unit's space, and ours is where the unit we ride is (`play/ride.rs`).
                let aboard = c.commands.iter().rev().find_map(|c| match &c.body {
                    openstar_protocol::wire::EntityCommandBody::SetPlatform(p) => Some(p.value),
                    _ => None,
                });
                if let Some(p) = last_position(&c.commands).filter(|_| aboard.unwrap_or(0) == 0) {
                    log::info!("world: the server moved us to {p:?}");
                    self.put(Vec3::from_array(p));
                }
            }
            _ => {}
        }
    }

    /// Put the player at `position`, wherever it was.
    pub fn put(&mut self, position: Vec3) {
        self.position = position;
        self.body = Body { position, grounded: true, ..Default::default() };
        self.platform = None;
        self.sent = None;
        self.snap_next = true;
    }

    /// An input action going down or up (`spec/rules/key-bindings.md` §6).
    /// **PROVISIONAL**: what each does is ours; see the module comment.
    pub fn input_action(&mut self, ev: &ActionEvent, input: &KeyBindings) {
        match ev.action {
            ACTION_MOUSE_TURN | ACTION_MOUSE_LOOK => self.capture_mouse(input),
            // The first is bound Click, which has no release.
            ACTION_EXPLICIT_MOUSE_LOOK => self.auto_look.toggle(&self.settings.auto_look),
            ACTION_EXPLICIT_MOUSE_LOOK_HOLD => self.auto_look.hold(ev.down, &self.settings.auto_look),
            // MoveForward and MoveBackward going down stop autorun (`FUN_1404d97a0`, `FUN_1404d9870`); the strafes
            // and turns do not.
            ACTION_MOVE_FORWARD | ACTION_MOVE_BACKWARD if ev.down => self.autorun = false,
            // Flipped on each dispatch, as the listener does: the action is bound Click, which has no release.
            ACTION_TOGGLE_AUTORUN => self.autorun = !self.autorun,
            // Neither down nor up is heard while a dash is under way (`FUN_1404d9f20`).
            ACTION_JUMP if !self.dash.active() => (self.jump, self.swimming.rise) = (ev.down, ev.down),
            ACTION_CAMERA_IN if ev.down => self.camera.zoom_in(),
            ACTION_CAMERA_OUT if ev.down => self.camera.zoom_out(self.settings.camera.distance_max),
            _ => {}
        }
    }

    /// `OPENSTAR_DRIVE` (`drive.rs`): turn toward `to`, with the camera at a pitch if one is given, and run or stop.
    pub fn drive(&mut self, to: Option<(Vec3, Option<f32>)>, run: bool) {
        self.autorun = run;
        if let Some((to, pitch)) = to.filter(|(to, _)| to.x != 0.0 || to.z != 0.0) {
            self.yaw = (-to.x).atan2(-to.z);
            match pitch {
                Some(pitch) => self.camera.look_along(self.yaw, pitch),
                None => self.camera.face(self.yaw),
            }
        }
    }

    /// `OPENSTAR_DRIVE`: hold an input action down for the figure's move, or let it go.
    pub fn hold_action(&mut self, action: u32, down: bool) {
        if down { self.held_actions.insert(action) } else { self.held_actions.remove(&action) };
        if action == ACTION_JUMP {
            (self.jump, self.swimming.rise) = (down, down);
        }
    }

    /// `OPENSTAR_DRIVE`: the state, the mode and the velocity the server is told.
    pub fn told(&self) -> String {
        let v = [self.velocity.x, self.body.fall_speed, self.velocity.z];
        format!("state {:#x} mode {} velocity {v:.2?} water {:?}", self.state, self.swimming.mode(), self.water_at(self.position))
    }

    /// `OPENSTAR_WORLD_HOLD`'s scan codes, once: the caller presses them through the bindings as real keys.
    pub fn take_held_keys(&mut self) -> Vec<u32> {
        let due = self.hold_delay.is_none_or(|d| self.casts.demo_began().is_some_and(|at| at.elapsed() >= d));
        if due { std::mem::take(&mut self.hold) } else { Vec::new() }
    }

    /// Whether a capture is still to wait for the cast that `OPENSTAR_WORLD_HOLD`'s delay runs from, so that its
    /// frames count from there.
    pub fn awaits_first_cast(&self) -> bool {
        self.hold_delay.is_some() && self.casts.demo_began().is_none()
    }

    /// `OPENSTAR_MOUSE` holds the cursor at `at`, for the unit under it.
    pub fn hold_cursor(&mut self, at: (f32, f32)) {
        self.cursor = Some((f64::from(at.0), f64::from(at.1)));
    }

    /// The mouse moved by `(dx, dy)` counts, as the device reports it: the camera's drag while a mouse look holds
    /// the cursor.
    ///
    /// A deviation, kept on purpose: the client measures the held cursor's own movement (it captures the mouse,
    /// `FUN_1404d7830`). Ours is put back by the window, and telling the put-back's move from the mouse's own
    /// ([`crate::world_input::CursorTrack`]) is a guess that fails when the mouse turns back within a frame, which
    /// at a low frame rate made a quick left and right swing stutter. The device's movement has no such gap. It is
    /// the cursor's at the system's default pointer speed with its acceleration off, and differs from it otherwise.
    pub fn mouse_motion(&mut self, dx: f32, dy: f32) {
        if self.dragging && self.focused && (dx, dy) != (0.0, 0.0) {
            self.camera.drag(dx, dy);
        }
    }

    /// The cursor, for the camera drag. Returns whether the event was used.
    pub fn window_event(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                let now = (position.x, position.y);
                let (dx, dy) = self.cursor_track.moved(now);
                // With the focus the mouse's own movement turns the camera ([`Self::mouse_motion`]); the cursor's does
                // only in a window without it, whose cursor a script moves (`OPENSTAR_DRIVEN`).
                if self.dragging && !self.focused && (dx, dy) != (0.0, 0.0) {
                    self.camera.drag(dx, dy);
                }
                // A held cursor counts as where it was taken from: the window keeps it elsewhere meanwhile.
                if !(self.dragging && self.focused && self.cursor_hold.is_some()) {
                    self.cursor = Some(now);
                }
                true
            }
            // Every key and button is let go with no action going up (`KeyBindings::release_all`).
            WindowEvent::Focused(focused) => {
                self.focused = *focused;
                if !focused {
                    (self.dragging, self.cursor_hold) = (false, None);
                }
                false
            }
            _ => false,
        }
    }

    /// Where the cursor was when the mouse look that holds it took it.
    pub fn cursor_held_at(&self) -> Option<(f64, f64)> {
        self.cursor_hold
    }

    /// Where the held cursor is to be put back, when a mouse look has taken it off its place, so it never meets the
    /// screen's edge (the client captures the mouse meanwhile, `FUN_1404d7830`). Follow it with
    /// [`WorldSession::cursor_put_back`].
    pub fn cursor_strayed(&self) -> Option<(f64, f64)> {
        // One put-back at a time: until it is heard of, the cursor is still reported where it strayed to. And none in a
        // window without the focus, whose cursor a script moves (`OPENSTAR_DRIVEN`).
        if self.cursor_track.waiting() || !self.focused {
            return None;
        }
        let (hold, now) = (self.cursor_hold?, self.cursor?);
        ((now.0 - hold.0).hypot(now.1 - hold.1) > CURSOR_LEASH).then_some(hold)
    }

    /// The window was asked to put the cursor back at `at`: the way there is not the player's, once it is heard of.
    pub fn cursor_put_back(&mut self, at: (f64, f64)) {
        self.cursor_track.put_back(at);
    }

    /// One frame: stream tiles around the player, upload what arrived, walk,
    /// tell the server, and hand the camera to the scene.
    pub fn tick(&mut self, gfx: &mut GfxContext, net: Option<&NetHandle>, units: Option<&openstar_lua::Units>) {
        let input = units.map(|u| u.key_bindings());
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32().min(0.25);
        self.last_tick = now;
        self.frame_dt = dt;
        let was = self.motion;
        self.mount_up(units);
        // 0x063B ClientOptionValue: `player.moveSpeed` after each 0x00F1 and whenever it changes in the world
        // (`FUN_1404dafb0`). The server's out-of-combat sprint hangs on it: told 2, the test server casts a spell
        // on the player that raises `prop[100]` to 1.5 (seen live 2026-12-22), which scales the speed ([`Drive`]).
        if let Some(net) = net {
            let due = match self.move_speed_sent {
                MoveSpeedSent::NotYet => false,
                MoveSpeedSent::Due => true,
                MoveSpeedSent::Sent(value) => value != self.settings.move_speed,
            };
            if due {
                net.send(&move_speed_option(self.settings.move_speed));
                // Only the change fires the event, not the answer to 0x00F1 (`FUN_1403b67e0`).
                if let (MoveSpeedSent::Sent(_), Some(units)) = (self.move_speed_sent, units) {
                    units.move_speed_changed(self.settings.move_speed);
                }
                self.move_speed_sent = MoveSpeedSent::Sent(self.settings.move_speed);
            }
        }
        // The sprint key, each frame (`FUN_140398360`): wanted while a move key is down with SprintModifier, held by
        // crowd control or not.
        if let Some(net) = net {
            let key = input.as_ref().is_some_and(|i| i.is_action_down(openstar_lua::input_dispatch::ACTION_SPRINT_MODIFIER));
            let in_combat = units.zip(self.unit).and_then(|(units, id)| units.get(id).map(|u| u.in_combat));
            let wanted = self.has_control() && self.move_keys && key;
            match sprint_step(self.sprinting, wanted, in_combat.unwrap_or(false), self.settings.move_speed) {
                Some(on) => {
                    net.send(&openstar_protocol::wire::Sprint { sprinting: on });
                    self.sprinting = on;
                }
                None => {}
            }
        }
        // What crowd control keeps the player from (`spec/rules/spell-effects.md` §5.4).
        let cc = units.zip(self.unit).map(|(units, id)| units.cc_hold(id)).unwrap_or_default();
        // Nor does the figure move by itself while a cinematic has the keys (`FUN_1403a25c0`).
        let locked = self.is_locked() || !self.has_control();
        self.ride_platform(units);
        if !self.loading {
            self.begin_forced();
        }
        // Nor do the keys while a spell has it on a way.
        let cc = if locked || self.forced.is_under_way() { CcHold { no_move: true, no_turn: true } } else { cc };
        if locked {
            (self.dragging, self.cursor_hold, self.autorun) = (false, None, false);
        }
        if let (Some(units), Some(input)) = (units, &input) {
            self.look_by_itself(units, input, locked);
        }
        let walk_span = crate::frame_profile::span("tick: walk");
        if !self.loading {
            self.dash.demo(dt, units);
        }
        self.motion = match (self.loading, input) {
            (false, Some(input)) => self.walk(dt, input, cc, units),
            _ => Motion::Idle,
        };
        self.go_along(units);
        self.lean_into_the_turn(dt);
        drop(walk_span);
        log::trace!(
            target: "figure",
            "t {} at {:?} v {:?} mode {} state {:x} pitch {:.4} lay {:.4} lift {:.4} camera {:.4} {:.4}",
            self.started.elapsed().as_millis(),
            self.position.to_array(),
            [self.velocity.x, self.body.fall_speed, self.velocity.z],
            self.swimming.mode(),
            self.state,
            self.swimming.lie.pitch,
            self.swimming.lie.lay,
            self.swimming.lift,
            self.camera.facing(),
            self.camera.pitch()
        );
        let stream_span = crate::frame_profile::span("tick: stream");
        self.stream(gfx, units);
        self.drop_offline_loot(units);
        self.set_offline_health(units);
        drop(stream_span);
        // Where the figure's model has the camera look, in the sequence it plays (a player's size is 1).
        let focus = gfx.scene_mut().map_or([None; 2], |scene| scene.player_focus());
        self.follow_with_camera(dt, focus);
        self.aim_with_pad(units, dt);
        if let Some(scene) = gfx.scene_mut() {
            self.tick_cinematic(self.world_ready || !self.loading, scene, net, units);
        }
        self.send_movement(net, units);
        self.send_zone(net, units);
        let _scene_span = crate::frame_profile::span("tick: scene");
        let aspect = gfx.aspect();
        let screen = (gfx.height() * aspect, gfx.height());
        if let Some(scene) = gfx.scene_mut() {
            let span = crate::frame_profile::span("  scene: player");
            scene.set_world_camera(self.camera());
            // The camera looks at the player, and only where that is on the ground's plane counts.
            scene.set_world_focus(self.interest());
            // The sky and its light follow the server's clock (0x0845). **PROVISIONAL**: with no clock (offline, or
            // before the message) the client's own runs from midnight; ours stays at the login scenes' 06:00, which
            // keeps the offline captures as they were. `OPENSTAR_WORLD_TIME=<seconds>` sets it for captures.
            let time = self.fixed_time.or_else(|| units.and_then(|u| u.time_of_day()).map(|t| t as u32));
            let time = time.unwrap_or(crate::backdrop::SCENE_TIME_OF_DAY);
            scene.world_set_time_of_day(time);
            let player = self.unit.or(self.offline.then_some(OFFLINE_PLAYER));
            // What the player rides holds it, turned as that is.
            let ride = units.zip(player).and_then(|(units, player)| ride::Ride::of(units, player, &self.entities, scene));
            let turned = if ride.is_some() { 0.0 } else { self.body_turn.offset };
            let yaw = ride.as_ref().and_then(|r| self.entities.place(r.vehicle)).map_or(self.yaw, |p| p.1);
            let lean = if ride.is_some() { (0.0, 0.0) } else { self.swimming.lean() };
            scene.set_world_player(self.position + Vec3::Y * self.swimming.lift, yaw + turned, lean);
            let moved = self.steering.or(player);
            if let Some((extent, lies)) = moved.and_then(|unit| scene.unit_afloat(unit, player)) {
                let size = self.steering.and_then(|v| self.entities.size(v)).unwrap_or(1.0);
                // A race's own `swimWaterDepth` allows deeper than any of its bodies floats.
                self.swimming.extent = openstar_lua::openstar_rules::swim::Extent::new(extent[0], extent[1], None, size);
                self.swimming.lies = lies;
            }
            scene.hang_world_player(ride.as_ref().and_then(|r| Some((r.vehicle, r.point?))));
            scene.set_world_player_turn(&if ride.is_some() { TurnPose::default() } else { self.turn_pose });
            let director = &self.cutscene.director;
            let looked_through = self.cutscene.view.is_none() && self.camera.first_person();
            scene.set_world_passes_off(director.passes_off());
            scene.hide_world_player(looked_through || director.hides(player.unwrap_or(0), true));
            if let Some(units) = units {
                for strength in self.highlights.on_landed(&units.drain_landed(), units) {
                    self.shake.wound(openstar_lua::openstar_rules::camera::wound_sequence(strength));
                }
            }
            self.highlights.tick(dt, units, self.entities.positions().map(|(unit, ..)| unit));
            // What the effects on the units did to their colours on the last frame.
            let over = player.map_or(StateValue::DEFAULT, |p| self.spell_fx.overlay(p));
            let added = self.highlights.player(player) + over.add.truncate();
            scene.set_world_player_colours(added, over.colour.truncate());
            let others = self.entities.positions().map(|(unit, at, _)| (unit, at)).filter(|&(unit, _)| Some(unit) != player);
            self.stealths.tick(dt, units, player, others.chain(player.map(|p| (p, self.position))));
            scene.set_world_player_opacity(player.map_or(1.0, |p| self.stealths.opacity(p)) * over.opacity);
            if self.sheath_sequences.is_empty() && self.casts.has_tables() {
                self.sheath_sequences = sheath_sequences(|id, class| self.casts.by_weapon(id, class), &self.fallbacks);
            }
            let fighting = self.fighting;
            let offline = self.offline.then_some(fighting);
            // `OPENSTAR_HIDE_UNITS=1` leaves the other units out, to compare captures.
            drop(span);
            if std::env::var_os("OPENSTAR_HIDE_UNITS").is_none() {
                let _s = crate::frame_profile::span("tick: units");
                let span = crate::frame_profile::span("    units: loot");
                if let Some(units) = units.filter(|_| !self.loading) {
                    units.wait_for_bursts();
                    let (entities, fallbacks) = (&self.entities, &self.fallbacks);
                    self.loot.burst_late(dt, units, |owner| {
                        let sequences = death_chain(fallbacks, entities.death(owner)?);
                        let event = crate::scene::EventDelay { unit: owner, event: crate::loot::EVENT_BURST, sequences };
                        scene.event_delay_ms(&event, 0, player)
                    });
                    let world = WorldTriangles { areas: &self.areas, props: &self.collision };
                    self.loot.sync(units, &mut self.entities, &world, player.map(|p| (p, self.position)));
                }
                drop(span);
                let span = crate::frame_profile::span("    units: entities");
                self.entities.set_stance(|unit| {
                    let ready = fighting || ready(units, unit, scene.unit_ready(unit, player));
                    stance(units, unit, ready, scene.unit_stance(unit, player))
                });
                self.entities.set_afloat(|unit| scene.unit_afloat(unit, player));
                self.float_units();
                self.entities.set_held_in_place(|unit| units.is_some_and(|u| u.cc_hold(unit).no_move));
                self.entities.set_player_position(self.position);
                self.entities.player_mode = self.swimming.mode();
                self.entities.set_riders(|unit| {
                    units.and_then(|u| u.get(unit).map(|u| u.riding.0)).filter(|&vehicle| vehicle != 0)
                });
                self.entities.fit_vehicles(|vehicle| {
                    let units = units?;
                    let rider = units.unit_vehicle(vehicle)?.fits(&units.get(vehicle)?.seats)?;
                    units.get(rider).filter(|r| r.riding.0 == vehicle).map(|_| rider)
                });
                self.entities.set_stealthed(|unit| {
                    let units = units.filter(|_| self.stealths.hides(unit))?;
                    let player = units.get(unit).is_some_and(|u| crate::telegraph::PLAYER_KINDS.contains(&u.kind));
                    Some(locomotion::stealth_factor(units.formulas(), player))
                });
                self.bind_props();
                self.entities.tick();
                // Each unit's loop, its one-shot and the stand's blend, as the player's figure plays them.
                drop(span);
                let span = crate::frame_profile::span("    units: draws");
                let placed = crate::frame_profile::span("      draws: placements");
                let placements = self.entities.placements();
                drop(placed);
                let draws = placements.into_iter().map(|mut p| {
                    let ride = units.and_then(|units| ride::Ride::of(units, p.unit, &self.entities, scene));
                    if let Some((ride, units)) = ride.as_ref().zip(units) {
                        if let Some((motion, one_shot, stopped)) = self.entities.legs(ride.vehicle) {
                            let legs = ride.legs(units.vehicles(), motion, one_shot, stopped);
                            (p.sequences, p.one_shot, p.stopped) = (legs.loops, legs.one_shot, false);
                            p.turn = TurnPose::default();
                        }
                    }
                    let hangs = ride.as_ref().and_then(|r| Some((r.vehicle, r.point?)));
                    let class = self.entities.weapon_class(p.unit);
                    // What the player has done can hold it in a pose of its own while it stands (a switch, a shrine).
                    let held = units.map_or(0, |u| u.held_sequence(p.unit)) as u16;
                    // It comes before its posture (`FUN_14046e720`).
                    let stands = p.sequences.last() == Some(&SEQ_STAND);
                    let sequences = if held != 0 && stands { vec![held, SEQ_STAND] } else { p.sequences };
                    let legs = Legs {
                        ready: fighting || ready(units, p.unit, scene.unit_ready(p.unit, player)),
                        stealthed: self.stealths.hides(p.unit),
                        weapon: class,
                        mode: self.entities.mode(p.unit),
                        casts: &self.casts,
                        fallbacks: &self.fallbacks,
                    };
                    let over = self.spell_fx.overlay(p.hangs.map_or(p.unit, |h| h.0));
                    UnitDraw {
                        unit: p.unit,
                        key: p.key,
                        world: p.world,
                        sequences: sequences.iter().flat_map(|&id| legs.chain(id)).collect(),
                        legs_class: sequences.first().map_or(1, |&id| locomotion_class(id)),
                        going: ride.as_ref().map_or(p.going, |r| self.entities.going(r.vehicle)),
                        one_shot: p.one_shot.map(|(id, _)| legs.one_shot(id)).unwrap_or_default(),
                        replay: p.one_shot.is_some_and(|(_, replay)| replay),
                        // Into the plain stand alone (`FUN_14046cdc0`, state 0x28).
                        blend_ms: (p.stopped && legs.plain()).then_some(self.stand_blend_ms).flatten(),
                        death: p.death.map(|id| death_chain(&self.fallbacks, id)).unwrap_or_default(),
                        held: p.held,
                        weapon: weapon_use(units, p.unit, class, &self.sheath_sequences, offline),
                        turn: p.turn,
                        added: self.highlights.other(p.hangs.map_or(p.unit, |h| h.0)) + over.add.truncate(),
                        tint: over.colour.truncate(),
                        opacity: self.stealths.opacity(p.unit) * over.opacity,
                        outline: p.outline,
                        shown: p.actor.is_none_or(|a| a.shown)
                            && !self.cutscene.director.hides(p.unit, self.entities.is_player(p.unit)),
                        acts: p.actor.is_some(),
                        attached: p.actor.and_then(|a| a.attached).or(hangs).or(p.hangs),
                        rides: hangs.is_some(),
                        prop: p.prop,
                    }
                });
                let draws: Vec<UnitDraw> = draws.collect();
                self.placed = Some(draws.iter().map(|d| (d.unit, d.world, Arc::clone(&d.key))).collect());
                drop(span);
                let _span = crate::frame_profile::span("    units: to scene");
                scene.set_world_units(draws, &self.transitions);
                scene.carry_attached();
            }
            let span = crate::frame_profile::span("  scene: player legs");
            if self.can_strafe.is_none() {
                self.can_strafe = scene.character_has_sequence(SEQ_STRAFE_LEFT);
                if self.can_strafe == Some(false) {
                    log::info!("world: the player's figure has no strafe sequences; it turns and runs sideways");
                }
            }
            let class = player.map_or(0, |p| self.entities.weapon_class(p));
            let legs = Legs {
                ready: fighting || player.is_some_and(|p| scene.unit_ready(p, player) || ready(units, p, false)),
                stealthed: player.is_some_and(|p| self.stealths.hides(p)),
                weapon: class,
                mode: if self.steering.is_some() { 0 } else { self.swimming.mode() },
                casts: &self.casts,
                fallbacks: &self.fallbacks,
            };
            self.weapon_toggle = scene.weapon_toggle();
            self.stance = player.map_or(Stance { ready: legs.ready, ..Stance::default() }, |p| {
                stance(units, p, legs.ready, scene.unit_stance(p, player))
            });
            // Riding, what the vehicle does decides (`play/ride.rs`).
            let riding = ride.as_ref().zip(units).and_then(|(ride, units)| {
                let (motion, one_shot, stopped) = self.entities.legs(ride.vehicle)?;
                Some(ride.legs(units.vehicles(), motion, one_shot, stopped))
            });
            let base = riding.as_ref().map_or_else(|| self.motion.sequences(), |r| r.loops.clone());
            let going = ride.as_ref().map_or(self.going, |r| self.entities.going(r.vehicle));
            let chain: Vec<u16> = base.iter().flat_map(|&id| legs.chain(id)).collect();
            // The starts, landings and ends of dashes, as for any other unit. The client's Default_Stand_Stop (556, on a
            // condition not traced) is not used. Crowd control goes to standing at once (`FUN_14046cdc0`, state 0x27), and
            // none of them belong to a swimmer (state bit 0x80).
            let lead_in = if cc.no_move || self.swimming.on { None } else { locomotion::one_shot(was, self.motion, false) };
            let dashed = matches!(was, Motion::Dash(_));
            let lead_in = lead_in.and_then(|(id, _)| {
                legs.one_shot(id).into_iter().find(|&id| scene.character_has_sequence(id) == Some(true))
            });
            if was != self.motion {
                log::debug!(target: "move", "legs {was:?} -> {:?} by {lead_in:?} at {:.2?}", self.motion, self.position);
            }
            let own = |id: u16| sequence_chain(&self.fallbacks, id).into_iter()
                .find(|&id| scene.character_has_sequence(id) == Some(true));
            let lead_in = match (&self.ride, &ride, &riding) {
                (None, Some(on), _) if on.on().is_some() => on.on().and_then(own),
                (Some(off), None, _) => own(off.off()),
                (_, _, Some(r)) => r.one_shot.and_then(|(id, _)| own(id)),
                _ => lead_in,
            };
            let changed = self.ride.is_some() != ride.is_some();
            // Only coming to the plain stand blends over that time (state 0x28); it and the other stands trade places over
            // their own.
            let stops = self.motion == Motion::Idle && was != Motion::Idle && legs.plain();
            let blend = (stops && !cc.no_move && !dashed && !changed && !self.swimming.on)
                .then_some(self.stand_blend_ms)
                .flatten();
            let death = self.entities.player_death();
            if death.is_none() {
                let class = locomotion_class(base[0]);
                scene.play_character_sequence(&chain, &self.transitions, lead_in, blend, class, going);
                self.was_dead = Some(false);
            }
            // A double jump plays Default_DoubleJump_Start (or its fallback, the jump start) over the loop.
            // **PROVISIONAL**: the data names the sequence; where the client starts it is not traced.
            let again = riding.as_ref().and_then(|r| r.one_shot).filter(|o| o.1).map(|o| o.0);
            if std::mem::take(&mut self.replay_jump_start) && (self.motion == Motion::Jump || again.is_some()) {
                let start = sequence_chain(&self.fallbacks, again.unwrap_or(SEQ_DOUBLE_JUMP_START));
                scene.replay_character_lead_in(&start, &chain);
            }
            self.ride = ride;
            drop(span);
            let span = crate::frame_profile::span("  scene: casts");
            let emotes = self.entities.take_emotes();
            let stage = WorldStage {
                entities: &self.entities,
                player,
                place: (self.position, self.yaw),
                state: self.dash.state,
                mode: self.swimming.mode(),
                fallbacks: &self.fallbacks,
                areas: &self.areas,
                units,
                scene: None,
            };
            if let Some(units) = units {
                if let Some(player) = player.filter(|_| std::mem::take(&mut self.dash.began)) {
                    let group = units.formulas().int(openstar_lua::openstar_rules::camera::DASH_VISUALS_FORMULA, 0, 0);
                    self.casts.start_attached(player, group, &stage);
                }
                self.loot.start_effects(units, &mut self.casts, &stage);
                let there: HashMap<u32, u32> = self
                    .entities
                    .positions()
                    .map(|(unit, ..)| (unit, units.attached_visuals(unit)))
                    .filter(|&(unit, group)| group != 0 && scene.unit_there(unit))
                    .collect();
                self.carriers.retain(|unit| there.contains_key(unit));
                for (&unit, &group) in &there {
                    if !self.carriers.contains(&unit) && self.casts.start_attached(unit, group, &stage) {
                        self.carriers.insert(unit);
                    }
                }
                for cue in emotes {
                    match cue {
                        EmoteCue::Stand { unit, effect } => {
                            if let Some(key) = self.emote_effects.remove(&unit) {
                                self.casts.end_effect(key);
                            }
                            if effect != 0 {
                                self.emote_effects.insert(unit, self.casts.start_effect_on(unit, effect, &stage));
                            }
                        }
                        EmoteCue::Once { unit, sequence, effect, seed } => {
                            if sequence != 0 {
                                self.casts.play_once(unit, sequence, seed, &stage);
                            }
                            if effect != 0 {
                                self.casts.start_effect_on(unit, effect, &stage);
                            }
                        }
                    }
                }
                self.unit_effects.tick(dt, &mut self.casts, &stage, units, |unit| scene.unit_there(unit));
                for e in units.drain_csi_effects() {
                    match e {
                        CsiEffect::Start { slot, unit, visual_effect } => {
                            let key = self.casts.start_effect_on(unit, visual_effect, &stage);
                            if let Some(old) = self.csi_effects.insert(slot, key) {
                                self.casts.end_effect(old);
                            }
                        }
                        CsiEffect::Stop { slot } => {
                            if let Some(key) = self.csi_effects.remove(&slot) {
                                self.casts.end_effect(key);
                            }
                        }
                    }
                }
            }
            if self.offline && !self.loading && scene.character_has_sequence(SEQ_STAND).is_some() {
                self.casts.hold_demo_cc(&stage);
            }
            if let Some((commands, bones)) = self.casts.take(&stage, self.loading) {
                scene.set_world_bones(bones);
                if let Some(player) = player {
                    let weapon = weapon_use(units, player, class, &self.sheath_sequences, offline);
                    scene.set_world_player_weapon(&weapon);
                }
                if let (Some(id), true) = (death, self.was_dead != Some(true)) {
                    let chain = death_chain(&self.fallbacks, id);
                    if scene.character_dies(&chain, self.was_dead.is_none(), bones) {
                        self.was_dead = Some(true);
                    }
                }
                if !commands.is_empty() {
                    scene.play_actions(&commands, player, bones);
                }
            }
            drop(span);
            let span = crate::frame_profile::span("  scene: sounds, events");
            for sound in self.casts.take_sounds() {
                let event_ms = match &sound {
                    cast_anim::CastSound::Play(f) => {
                        f.event.as_ref().map_or(0.0, |delay| scene.event_time(delay, player, f.seed))
                    }
                    cast_anim::CastSound::Stop { .. } => 0.0,
                };
                self.sounds.cast_sound(&sound, event_ms, player);
            }
            for (unit, event) in scene.take_model_events(player) {
                if let (ModelCue::Event(crate::loot::EVENT_BURST), Some(units)) = (event, units) {
                    units.burst_loot(unit);
                }
                if self.cutscene.director.quiets_units() {
                    continue;
                }
                let event = match event {
                    ModelCue::Event(event) => event,
                    ModelCue::Sound(event) => {
                        self.sounds.model_sound(unit, event);
                        continue;
                    }
                    ModelCue::Loop { start, stop } => {
                        self.sounds.model_loop(unit, start, stop);
                        continue;
                    }
                };
                let (at, size) = if Some(unit) == player {
                    (Some(self.position), 1.0)
                } else {
                    (self.entities.place(unit).map(|p| p.0), self.entities.size(unit).unwrap_or(1.0))
                };
                let middle = scene.unit_afloat(unit, player).map_or(FIGURE_HEIGHT * 0.5, |(extent, _)| extent[0].max(0.5)) * size;
                let ground = at.and_then(|at| self.material_at(at, middle));
                let footing = at.map_or(Default::default(), |at| self.footing(at, middle));
                self.sounds.model_event(unit, event, ground, footing);
            }
            drop(span);
            let span = crate::frame_profile::span("  scene: telegraphs");
            let reticle = units.and_then(|u| self.aim_reticle(u, screen));
            self.telegraphs.set_reticle(reticle);
            let draws = self.telegraphs.tick(units.filter(|_| !self.offline), &stage, self.casts.take_demo_step());
            scene.set_telegraphs(draws, self.telegraphs.settings.style);
            drop(span);
            let span = crate::frame_profile::span("  scene: effects begun");
            let effects = self.casts.take_effects();
            self.shake.apply(&effects, |e, seed| scene.event_delay_ms(e, seed, player));
            self.spell_fx.apply(effects, |e, seed| scene.event_delay_ms(e, seed, player));
            let missiles = self.casts.take_missiles();
            self.missiles.apply(missiles, |e, seed| scene.event_delay_ms(e, seed, player));
            drop(span);
            if !self.loading {
                let CameraPose { eye, up, .. } = self.camera();
                let span = crate::frame_profile::span("  scene: effects tick");
                let view = crate::scene::View { eye, up };
                let fx_stage = FxStage { stage: &stage, scene, view };
                let part = crate::frame_profile::span("    effects: spells");
                let (mut particles, mut meshes) = self.spell_fx.tick(dt, &fx_stage);
                drop(part);
                let part = crate::frame_profile::span("    effects: marks");
                if let Some(units) = units {
                    let others: Vec<(u32, Vec3)> = self.entities.positions().map(|(unit, at, _)| (unit, at)).collect();
                    let quiet = self.cutscene.director.quiets_units();
                    let (player, seen) = ((self.position, self.yaw), (self.camera(), aspect));
                    let (sparks, marks) = self.marks.tick(dt, units, &others, &MarkedUnits(&fx_stage, &self.spell_fx), player, seen, quiet);
                    particles.extend(sparks);
                    meshes.extend(marks);
                }
                drop(part);
                let part = crate::frame_profile::span("    effects: missiles");
                let (flying, flying_meshes) = self.missiles.tick(dt, &fx_stage);
                drop(part);
                particles.extend(flying);
                meshes.extend(flying_meshes);
                if let Some((fx, height)) = self.fx.as_mut() {
                    let at = self.position + Vec3::Y * *height;
                    fx.tick(dt, glam::Mat4::from_rotation_translation(glam::Quat::from_rotation_y(self.yaw), at), view);
                    particles.extend(fx.draws());
                    meshes.extend(fx.mesh_draw());
                }
                drop(span);
                let span = crate::frame_profile::span("  scene: weather");
                let (skies, over) = self.skies.in_effect();
                let tables = self.swimming.tables.clone();
                let motes = self.eye_in().zip(tables.as_ref()).and_then(|(w, tables)| tables.motes_of(w.water_type));
                let (falling, sky_meshes) = self.weather.tick(dt, view, &skies, over, motes);
                particles.extend(falling);
                meshes.extend(sky_meshes);
                drop(span);
                let _span = crate::frame_profile::span("  scene: hand over, wind");
                scene.set_particles(particles);
                scene.set_effect_meshes(meshes);
                scene.set_unit_glows(self.spell_fx.take_glows(), player);
                scene.set_screen_effects(self.screen_fx.tick(dt, units));
                let size = 2.0 * scene.clutter_settings().distance;
                let movers = self.entities.positions().map(|(unit, at, _)| (unit, at));
                let movers = movers.chain([(player.unwrap_or(0), self.position)]);
                let skies = self.skies.weighed();
                scene.set_wind(self.winds.tick(dt, self.position, size, &skies, time, movers));
            }
        }
        self.hear_units(units);
        if self.loading {
            let (tiles, _) = self.streamer.queued();
            // The tiles are read, and the scene has made their terrain.
            let ground = self.spawn_tiles.iter().all(|t| self.areas.contains_key(t)) && !self.terrain_making;
            let props =
                self.models.is_empty() && self.models_making == 0 && self.streamer.models_outstanding() == 0 && self.creature.is_none();
            let timed_out = self.loading_since.elapsed() > LOADING_TIMEOUT;
            // The first sky is shown before the loading screen goes.
            let sky = !self.skies.reading();
            let clutter = self.clutter.as_ref().is_none_or(|c| c.settled());
            // A cinematic that is waited for starts under the loading screen, which goes once it has (`0x1405cc773`).
            self.world_ready |= self.server_ready && ground && sky && (props && clutter || timed_out);
            if self.world_ready && !self.cutscene.director.is_waiting() {
                self.loading = false;
                let stats = gfx.scene_mut().map(|s| s.world_stats()).unwrap_or_default();
                log::info!(
                    "world {} loaded in {:.1?}: {} tiles, {} props ({} colliding), {} buildings, {} models{}",
                    self.def.id,
                    self.loading_since.elapsed(),
                    stats.tiles,
                    stats.props,
                    self.collision.colliding_props(),
                    stats.buildings,
                    stats.models,
                    if props { String::new() } else { format!(" ({tiles} tiles still queued; gave up waiting for props)") },
                );
                gfx.log_memory("with the world loaded");
            }
        }
    }

    /// This frame's sound of the units, for [`crate::sound::Sound::play_units`].
    pub fn take_unit_audio(&mut self) -> Option<UnitAudio> {
        self.audio.take()
    }

    /// Follow the units for their sounds: where they are, how they look, their health.
    fn hear_units(&mut self, units: Option<&openstar_lua::Units>) {
        use openstar_lua::openstar_rules::unit_sound::UnitLook;
        use openstar_lua::openstar_rules::CombatUnit;
        let player = self.unit.or(self.offline.then_some(OFFLINE_PLAYER));
        let health = |unit: u32| {
            let state = units.and_then(|u| u.get(unit));
            let most = state.as_ref().map_or(0, |s| s.max_health());
            if most == 0 { -1.0 } else { (state.map_or(0, |s| s.health()) as f32 / most as f32).clamp(0.0, 1.0) }
        };
        if let Some(u) = units {
            u.set_unit_positions(self.entities.positions().map(|(unit, at, _)| (unit, at.to_array())));
            u.set_unit_yaws(self.entities.yaws());
            // The player's figure is a race's, at its own size.
            let own = player.map(|p| (p, crate::telegraph::HIT_RADIUS));
            u.set_hit_radii(self.entities.hit_radii().filter(|r| Some(r.0) != player).chain(own));
        }
        let others = self.entities.positions().map(|(unit, at, _)| (unit, at));
        let here: Vec<UnitHere> = player
            .map(|unit| (unit, self.position))
            .into_iter()
            .chain(others)
            .map(|(unit, at)| {
                let own = Some(unit) == player;
                let (wet, middle, climb) = if own {
                    (self.state & STATE_IN_WATER != 0, self.swimming.extent.middle, self.body.fall_speed)
                } else {
                    let (middle, climb) = self.entities.afloat(unit);
                    (self.entities.state(unit) & STATE_IN_WATER != 0, middle, climb)
                };
                let wet = wet && self.water_at(at + Vec3::Y * middle).is_some_and(|y| y > at.y + middle * 0.5);
                UnitHere { unit, at: at.to_array(), health: health(unit), wet, climb }
            })
            .collect();
        let creatures: HashMap<u32, u32> = self.entities.positions().map(|(unit, _, creature)| (unit, creature)).collect();
        let entities = &self.entities;
        let look = |unit: u32| {
            let [weapon, chest] = entities.worn(unit, [crate::costume::WEAPON_PRIMARY, crate::costume::ARMOR_CHEST]);
            let state = units.and_then(|u| u.get(unit));
            // **PROVISIONAL**: an offline world's player, with no unit, is taken for a human male.
            let (race, sex) = state.map_or((1, 0), |s| (s.race, s.sex));
            UnitLook { creature: creatures.get(&unit).copied().unwrap_or(0), race, sex, weapon, chest }
        };
        let camera = self.camera();
        let listener = openstar_audio::Listener {
            camera: camera.eye.to_array(),
            front: camera.forward.to_array(),
            top: camera.up.to_array(),
            // Under a scripted camera it is all heard from there (`0x140613b13`).
            unit: player.filter(|_| self.cutscene.view.is_none()).map(|_| self.position.to_array()),
        };
        self.sounds.tick(&here, look);
        let places = here.iter().map(|h| (h.unit, h.at)).collect();
        let missiles = self.missiles.sound_places(camera.eye);
        let mut commands = self.sounds.take();
        commands.extend(self.missiles.take_sounds());
        self.audio = Some(UnitAudio { listener, places, missiles, commands });
    }

    /// The `MaterialType` a unit at `at` steps on, 0 for a surface of none, `None` for no surface (`0x140472820` to
    /// `0x140472a36`): a ray from half the unit's height above its feet to as far below them, over the terrain and the
    /// props' drawn triangles (flags `0x8009`), of whose hits the first counts that is not of [`NO_STEPS`].
    ///
    /// `half` is the unit's middle (`+0x570`) at its size (`+0x12c4`).
    ///
    /// **PROVISIONAL**: the other units are not asked.
    fn material_at(&self, at: Vec3, half: f32) -> Option<u32> {
        let from = at + Vec3::Y * half;
        let mut hits = self.collision.surfaces_under(from, half * 2.0);
        if let Some(land) = floor_under(&LandTriangles(&self.areas), from, half * 2.0) {
            let tile = area::tile_at(at.x, at.z)?;
            let layers = world::ground_at(self.areas.get(&tile)?, tile, at.x, at.z);
            hits.push((from.y - land, layers.map_or(0, |l| world::ground_material(l, &self.materials))));
        }
        hits.into_iter().filter(|&(_, m)| m != NO_STEPS).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, m)| m)
    }

    /// Take the tile `tile` out of the scene, the collision and the parsed files. The scene frees its meshes once no
    /// frame in flight draws them; the file is freed on another thread, as what the collision had of it is.
    fn remove_tile(&mut self, gfx: &mut GfxContext, tile: TileId) {
        if let Some(scene) = gfx.scene_mut() {
            scene.world_remove_tile(tile);
        }
        crate::scene::drop_elsewhere(self.areas.remove(&tile));
        self.collision.remove_tiles(&[tile]);
    }

    fn stream(&mut self, gfx: &mut GfxContext, units: Option<&Units>) {
        let interest = self.interest();
        // The tiles that went out of range leave one a frame, all at once under the loading screen: each is about a
        // millisecond here and more in the scene, and a row of them goes at a time.
        self.leaving.extend(self.streamer.update(interest.x, interest.z, self.view_distance));
        let mut tiles_changed = false;
        while let Some(tile) = self.leaving.pop_front() {
            let _s = crate::frame_profile::span("stream: remove tiles");
            self.remove_tile(gfx, tile);
            tiles_changed = true;
            if !self.loading {
                break;
            }
        }
        for t in self.streamer.update_far(interest.x, interest.z, self.far_fog_distance) {
            if let Some(scene) = gfx.scene_mut() {
                scene.world_remove_far(t);
            }
        }
        let used = gfx.memory_used();
        let height = gfx.height();
        let gone = {
            let _s = crate::frame_profile::span("stream: let go");
            gfx.scene_mut().map(|scene| scene.world_let_go(used, height)).unwrap_or_default()
        };
        let focus = [interest.x, interest.z];
        {
            let _s = crate::frame_profile::span("stream: forget");
            self.streamer.forget(&gone.keys, &gone.textures);
            self.entities.forget(&gone.keys);
            self.entities.forget(&gone.figures);
            if gone.wanted {
                self.streamer.want_props(self.areas.values().map(|a| &**a), self.near.ids(), focus);
            }
        }
        let polled = {
            let _s = crate::frame_profile::span("stream: poll");
            self.streamer.poll()
        };
        for loaded in polled {
            match loaded {
                Loaded::Tile(mut tile) => {
                    self.swimming.tables.get_or_insert_with(|| tile.water_tables.clone());
                    // A tile can arrive after it went out of range.
                    if !self.streamer.is_requested(tile.id) {
                        continue;
                    }
                    // It came back before it had left: it leaves now, to be taken in anew.
                    if let Some(at) = self.leaving.iter().position(|leaving| *leaving == tile.id) {
                        self.leaving.remove(at);
                        self.remove_tile(gfx, tile.id);
                    }
                    let _s = crate::frame_profile::span("stream: collision tile");
                    self.collision.add_tile_placed(tile.id, &tile.area, std::mem::take(&mut tile.placements));
                    self.areas.insert(tile.id, tile.area.clone());
                    tiles_changed = true;
                    self.tiles.push_back(*tile);
                }
                // Small enough to go in as it comes.
                Loaded::Far(tile) => {
                    if self.streamer.is_far_requested(tile.id) {
                        if let Some(scene) = gfx.scene_mut() {
                            scene.world_add_far(&tile);
                        }
                    }
                }
                Loaded::Building(building) => {
                    self.collision.add_building(&building.key, building.building.clone());
                    self.streamer.want_building(&building);
                    if let Some(scene) = gfx.scene_mut() {
                        scene.world_add_building(building);
                    }
                }
                Loaded::Model(mut m) => {
                    // A creature display's model is drawn on its unit, not placed as a prop.
                    if m.sector {
                        self.collision.add_sector(&m.path, m.solid.clone());
                    } else if !m.path.starts_with(entities::MODEL_KEY_PREFIX) {
                        let _s = crate::frame_profile::span("stream: collision model");
                        self.collision.take_model(&m.path, m.model.as_mut(), m.drawn.clone());
                    } else {
                        // What a unit of it that collides collides by (`CollisionWorld::set_units`).
                        self.collision.take_model(&m.path, m.model.as_mut(), None);
                    }
                    self.models.push_back(*m);
                }
            }
        }
        if tiles_changed {
            self.near.tiles_changed();
        }
        let came = {
            let _s = crate::frame_profile::span("stream: look near");
            self.near.look(&self.areas, focus, self.view_distance)
        };
        if let Some(came) = came {
            // What has come near is waited for where the figure stands (`tile_is_in`).
            self.collision.near_changed();
            let _s = crate::frame_profile::span("stream: props near");
            self.streamer.want_props(self.areas.values().map(|a| &**a), &came, focus);
            if let Some(scene) = gfx.scene_mut() {
                scene.world_set_near(self.near.ids().clone());
            }
        }
        // The tiles' terrain and props: all at once while loading, then one a frame. The models below share
        // the frame's upload budget with it.
        let start = Instant::now();
        while let Some(tile) = self.tiles.pop_front() {
            // Out of range again before it went in.
            if !self.streamer.is_requested(tile.id) {
                continue;
            }
            // The scene may have let go of a model since that nothing of it used yet.
            self.streamer.want_props([&*tile.area], self.near.ids(), focus);
            if let Some(scene) = gfx.scene_mut() {
                let _s = crate::frame_profile::span("stream: scene tile");
                scene.world_add_tile(tile);
            }
            if !self.loading {
                break;
            }
        }
        // The models the registered units wear, read once each.
        if self.entities.poll_tables() {
            log::info!("world: creature displays read; {} units registered so far", self.entities.len());
        }
        self.place_offline_creature(units);
        for job in self.entities.poll_models() {
            self.streamer.request_display_model(job.key, job.path, job.mesh_keys, job.textures);
        }
        // The humanoid units' figures, assembled once per appearance, and the creature units' held items.
        self.figures.extend(self.entities.poll_costumes());
        match gfx.scene_mut() {
            Some(scene) => self.hand_on_models(scene, start),
            None => {
                self.models_uploaded += self.models.len();
                self.models.clear();
                self.figures.clear();
            }
        }
        // The skies where the player stands, which is where the camera looks, or where a scripted one is.
        let skies = area::tile_at(interest.x, interest.z).and_then(|t| {
            Some(world::skies_at(self.areas.get(&t)?, t, interest.x, interest.z))
        });
        let eye = self.camera().eye;
        if let (Some(scene), Some(clutter)) = (gfx.scene_mut(), &mut self.clutter) {
            let _s = crate::frame_profile::span("stream: clutter");
            clutter.tick(eye, &self.areas, scene);
        }
        if let Some(scene) = gfx.scene_mut() {
            self.skies.cinematic = self.cutscene.sky();
            self.skies.tick(self.frame_dt, scene, skies.unwrap_or_default(), units);
            // Up from the soles, which can be a hair under the floor.
            self.room_zone = scene.world_room_zone(self.position + Vec3::Y * 0.5);
        }
    }

    /// Hand the models and the figures that came to the scene, where they are made into meshes off this thread
    /// (`scene/builder.rs`), and take what has been made since: the frame's share of it, until its budget for
    /// streaming, begun at `start`, is spent.
    fn hand_on_models(&mut self, scene: &mut Scene, start: Instant) {
        for m in std::mem::take(&mut self.models) {
            match scene.world_add_model(m) {
                // The scene has it: what it holds need not be decoded for later models.
                Some(m) => self.model_taken(scene, &m),
                None => self.models_making += 1,
            }
        }
        // Held items wait for their creature's model, which places them.
        let mut waiting = VecDeque::new();
        for (key, assembled) in std::mem::take(&mut self.figures) {
            match assembled {
                entities::Assembled::Figure(costume, textures, animator) => {
                    scene.world_add_character(key, costume, textures, animator);
                }
                entities::Assembled::Held { model, pieces, textures } if scene.world_can_hold(&model) => {
                    scene.world_add_held(key, model, pieces, textures);
                }
                held => waiting.push_back((key, held)),
            }
        }
        self.figures = waiting;
        let budget = if self.loading { LOADING_UPLOAD_BUDGET } else { upload_budget(self.frame_dt) };
        let made = {
            let _s = crate::frame_profile::span("stream: take made");
            scene.world_take_made(budget.saturating_sub(start.elapsed()))
        };
        for m in &made {
            self.models_making -= 1;
            self.model_taken(scene, m);
        }
        self.terrain_making = scene.world_making_tiles();
    }

    /// The scene has taken the streamed model `m`: its textures that the scene holds need not be decoded again.
    fn model_taken(&mut self, scene: &Scene, m: &world::LoadedModel) {
        let held = m.textures.keys().filter(|k| scene.world_has_texture(k)).cloned();
        self.streamer.mark_uploaded(held.collect::<Vec<_>>());
        log::debug!("world: took {}", m.path);
        self.models_uploaded += 1;
    }

    /// Give the units that stand for props of the map those props, with a model to play their sequences on, and open and
    /// shut the doors among them.
    fn bind_props(&mut self) {
        let collision = &self.collision;
        let mut wanted: HashMap<Arc<str>, (&str, u32)> = HashMap::new();
        let wanted_of = std::cell::RefCell::new(&mut wanted);
        self.entities.bind_props(|guid| {
            let prop = collision.find(guid)?;
            let path = prop.path.split_once('|').map_or(prop.path, |(path, _)| path);
            let key: Arc<str> = entities::prop_model_key(path, prop.flags & world::ALL_DEFAULT_PARTS != 0).into();
            wanted_of.borrow_mut().entry(key.clone()).or_insert((path, prop.flags));
            Some(entities::BoundProp { key, world: prop.world })
        });
        for (key, (path, flags)) in wanted {
            self.streamer.request_bound_model(&key, path, flags);
        }
        self.collision.set_bound(self.entities.bound());
    }

    /// Give the player `OPENSTAR_WORLD_HEALTH`'s part of their health once the world is in, 0 being dead (which needs
    /// `OPENSTAR_WORLD_UNIT`).
    fn set_offline_health(&mut self, units: Option<&Units>) {
        use openstar_lua::openstar_rules::unit::prop;
        let Some(units) = units.filter(|_| !self.loading) else { return };
        let Some(percent) = self.offline_health.take() else { return };
        units.update(OFFLINE_PLAYER, |u| {
            u.props.set(prop::BASE_HEALTH, 100.0);
            (u.health, u.dead) = (percent.min(100), percent == 0);
        });
    }

    /// Stand `OPENSTAR_WORLD_CREATURE`'s creature before the player, once the displays and the ground there are read,
    /// and tell the addons of it, with the faction of its row.
    fn place_offline_creature(&mut self, units: Option<&Units>) {
        let Some((creature, distance)) = self.creature else { return };
        // yaw 0 faces −z.
        let at = self.position - distance * Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos());
        let Some(ground) = self.height_at(at.x, at.z).filter(|_| self.entities.has_tables()) else { return };
        self.creature = None;
        let facing = self.yaw + std::f32::consts::PI;
        let Some(mut m) = self.entities.place_creature(OFFLINE_CREATURE, creature, at.with_y(ground), facing) else {
            log::warn!("OPENSTAR_WORLD_CREATURE: creature {creature} has no display");
            return;
        };
        if let Some(units) = units {
            m.field_d4 = units.creature_faction(creature) as u16;
            // Alive.
            let health = RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0: 100 });
            m.entries_88.push(RegisterUnitEntries88 { stat: 0, body: health });
            units.apply(&AnyMessage::RegisterWorldUnit(m));
        }
        if let Some(visual_effect_id) = std::env::var("OPENSTAR_WORLD_EFFECT").ok().and_then(|v| v.parse().ok()) {
            let effect = VisualEffectInstance { instance_id: 1, unit_id: OFFLINE_CREATURE, visual_effect_id, ..Default::default() };
            self.unit_effects.on_message(&AnyMessage::UnitVisualEffect(UnitVisualEffect { effect }));
        }
    }

    /// Drop `OPENSTAR_WORLD_LOOT`'s loot, once the world is in, at `OPENSTAR_WORLD_CREATURE`'s creature or, without one,
    /// the player (which needs `OPENSTAR_WORLD_UNIT`).
    fn drop_offline_loot(&mut self, units: Option<&Units>) {
        let Some(units) = units.filter(|_| !self.loading && !self.offline_loot.is_empty()) else { return };
        let owner_unit_id = if units.get(OFFLINE_CREATURE).is_some() { OFFLINE_CREATURE } else { OFFLINE_PLAYER };
        let items = std::mem::take(&mut self.offline_loot);
        units.apply(&AnyMessage::LootList(LootList { owner_unit_id, items, ..Default::default() }));
        units.burst_loot(owner_unit_id);
    }

    /// Walk with the movement actions that are down, relative to the camera,
    /// on the terrain, and say how the figure moves. TurnLeft / TurnRight and
    /// the mouse while MouseTurn is down turn the figure with the camera
    /// behind it; held together, the keys strafe. Moving, it faces where the
    /// camera does, but for free look: it runs forward (and diagonally forward), walks backwards, and
    /// strafes sideways, or turns and runs when its model has no strafe
    /// sequences; its body turns toward a diagonal move while the facing stays ([`ground_motion`]). Its speed ramps to the move on the ground and is carried
    /// through the air.
    /// Autorun moves forward as MoveForward does, and the jump flag jumps
    /// from the ground and once more in the air (`FUN_1403a25c0`).
    /// MouseTurn and MouseLook held together move forward (`FUN_1404daac0`).
    /// **PROVISIONAL**: the held-key timers of §6.6 are not modelled.
    ///
    /// `cc` is the crowd control on the figure: it stops the move, the jump and the turn, while the keys and autorun
    /// stay as they are and take over again when it ends. **PROVISIONAL**: that the camera still turns meanwhile.
    fn walk(&mut self, dt: f32, input: &KeyBindings, cc: CcHold, units: Option<&openstar_lua::Units>) -> Motion {
        // PROVISIONAL: the dead do not move; the client hands control to a ghost instead.
        let dead = self.entities.player_death().is_some();
        let (ours, mut drive) = (self.has_control(), self.drive_by.over(self.ground_flags()));
        let swims = self.swimming.on;
        self.fall.begin(drive.limits(self.gear, swims, self.dash.full_speed(units)));
        if !swims {
            drive.wading = self.wading(&drive);
        }
        if dead {
            (self.autorun, self.jump) = (false, false);
            self.dash.stop();
        }
        let down = |id: u32| input.is_action_down(id) || self.held_actions.contains(&id);
        let held = |id: u32| (!dead && down(id)) as i32;
        let looks = |one: u32, other: u32| f32::from(down(one)) - f32::from(down(other));
        let (mouse_turn, mouse_look) = (held(ACTION_MOUSE_TURN), held(ACTION_MOUSE_LOOK));
        // Not both buttons where the mouse turns by itself (`FUN_1404daac0`).
        let both = mouse_turn & mouse_look & !self.auto_looks as i32;
        // A controller's stick, when no key asks for a move; like the move keys it stops autorun.
        let go = if dead { Vec2::ZERO } else { self.pad.go };
        self.autorun &= go == Vec2::ZERO;
        let forward = held(ACTION_MOVE_FORWARD) | self.autorun as i32 | both;
        let ahead = forward - held(ACTION_MOVE_BACKWARD);
        let (left, right) = (held(ACTION_TURN_LEFT), held(ACTION_TURN_RIGHT));
        // The turn keys strafe while the mouse does the turning.
        let strafe = self.turn_keys_strafe(units, mouse_turn != 0) as i32;
        let side = (held(ACTION_STRAFE_RIGHT) | (right & strafe)) - (held(ACTION_STRAFE_LEFT) | (left & strafe));
        let by_stick = ahead == 0 && side == 0 && go != Vec2::ZERO;
        let (ahead, side) = if by_stick { pad::eight_ways(go) } else { (ahead, side) };
        // Up in the water with the jump key, down with the other.
        let rise = if swims { (self.swimming.rise as i32 & held(ACTION_JUMP)) - held(ACTION_MOVE_DOWN) } else { 0 };
        let steered = ahead != 0 || side != 0 || left != right || rise > 0;
        let toward = units.and_then(|u| {
            u.set_walk_settings(self.settings.walk);
            let held = dead || cc.no_move && cc.no_turn;
            // Not our mover's brief drops off a step.
            let airborne = !swims && !self.body.grounded && (self.jumping || self.air_time > 0.1);
            u.walk_step(WalkInput { steered, held, airborne })
        });
        // The walk to a unit out of reach goes forward, like the key (`world + 0x70b8`).
        let ahead = if toward.is_some() { 1 } else { ahead };
        self.move_keys = ahead != 0 || side != 0;
        // A dash moves the figure its own way, whatever the keys, the mouse and even the knockdown it breaks say.
        let dash = self.dash.frame(dt, cc.no_move);
        let (ahead, side) = dash.map_or_else(|| cc.direction(ahead, side), |f| (f.ahead, f.side));
        let rise = if cc.no_move { 0 } else { rise };
        let moving = ahead != 0 || side != 0 || rise != 0;
        // Jump going down is refused while the figure may not move (`FUN_1404d9f20`).
        self.jump &= !cc.no_move;
        // A controller's other stick turns the figure as it moves or fights, and looks around it else. It moves the
        // ground circle instead while one is armed.
        let stick = if self.pad_aim.is_some() { Vec2::ZERO } else { self.pad.turn };
        let fights = units.is_some_and(|u| self.in_combat(u));
        let stick_turns = stick != Vec2::ZERO && !dead && (moving || fights);
        let steer = Steer {
            turning: mouse_turn != 0 || self.auto_looks && !dead || stick_turns,
            // The dead only look around (PROVISIONAL).
            looking: mouse_look != 0 || (dead && self.dragging) || stick != Vec2::ZERO,
            stick,
            keys: if strafe != 0 { 0.0 } else { (left - right) as f32 },
            look_keys: Vec2::new(
                looks(ACTION_CAMERA_UP, ACTION_CAMERA_DOWN),
                looks(ACTION_CAMERA_LEFT, ACTION_CAMERA_RIGHT),
            ),
            moving,
        };
        let faced = self.yaw;
        let turned = self.camera.steer(dt, steer, &self.settings.camera) && dash.is_none();
        if let Some(yaw) = toward.filter(|_| dash.is_none()) {
            self.camera.face(yaw);
        }
        if cc.faces_camera(moving && (dash.is_none() || !cc.no_turn), turned) {
            self.yaw = self.camera.facing();
        }
        if self.stance.shuffles.is_some() {
            self.yaw += self.turn_once.take().unwrap_or(0.0);
        }
        let (sy, cy) = self.camera.facing().sin_cos();
        let forward = Vec3::new(-sy, 0.0, -cy);
        let right = Vec3::new(cy, 0.0, -sy);
        // The stick's own way, where nothing else has the figure go: the legs have the nearest of the eight.
        let free = by_stick && toward.is_none() && dash.is_none() && (ahead, side) != (0, 0);
        let way = if free { go } else { Vec2::new(side as f32, ahead as f32) };
        let dir = (forward * way.y + right * way.x).normalize_or_zero();
        // Backwards when the motion leans more than half against the camera's facing (`local_450`).
        let backward = dir.dot(-forward) > 0.5;
        let walking = self.settings.move_speed == MOVE_SPEED_WALK || free && self.pad.walk;
        let speed = if swims { drive.water_speed(backward, walking) } else { drive.land_speed(backward, walking) };
        let speed = dash.map_or(speed, |f| f.speed);
        // The jump flag leaves the ground at the speed that reaches the jump height once half the jump's air time
        // has passed since the last jump. In the air after a jump, within 1.35 air times of it, it jumps again,
        // once (`FUN_1403a25c0`, spec/rules/key-bindings.md §6.7). Otherwise it is dropped, not kept for later.
        let (launch, airtime) = jump_launch(drive.jump_height, drive.gravity);
        if self.forced.is_under_way() {
            return self.carried(dt);
        }
        if swims {
            if let Some(units) = units {
                units.set_on_road(false);
            }
            return self.swim_on(dt, (ahead, side, rise), speed, (launch, airtime), &drive, cc, (faced, dead, ours));
        }
        let speed = speed * self.road(units);
        let mut jumped = std::mem::take(&mut self.forced.thrown);
        // What it jumps from need not hold it: a slide refuses it only once that has gone on for half a second (state
        // 0x20), or while it carries the figure up. Just off the ground the jump waits for it: the controller adds the
        // impulse to a velocity only where it points away from something it touches (`FUN_1407ba940`, `+0x80`), and the
        // flag stays until that is spent, or the fall has gone on for as long.
        let slides = self.body.sliding && !self.jumping && self.falling.is_none_or(|t| t < FALLS_LONG_AFTER);
        let footing = self.body.grounded || slides && self.slide.is_none_or(|v| v.y <= 0.0);
        if std::mem::take(&mut self.jump) && drive.jumps {
            let since = self.jumped_at.elapsed().as_secs_f32();
            if footing {
                if since >= airtime * 0.5 {
                    // On top of the way the ground takes it: higher off a ramp, lower down a slope.
                    let rise = if self.body.grounded { self.rise() } else { 0.0 };
                    (self.body.grounded, self.body.sliding, self.body.slope) = (false, false, Vec3::ZERO);
                    (self.body.loose, self.body.air) = (false, 0.0);
                    self.body.fall_speed = rise + launch;
                    self.jumping = true;
                    self.double_jumped = false;
                    self.jumped_at = Instant::now();
                    jumped = true;
                }
            } else if self.jumping && drive.double_jumps && !self.double_jumped && since < airtime * 1.35 {
                self.body.fall_speed = double_jump_speed(self.body.fall_speed, launch);
                self.double_jumped = true;
                self.replay_jump_start = true;
                self.jumped_at = Instant::now();
            } else if !self.jumping && !self.body.sliding && self.falling.is_none_or(|t| t < FALLS_LONG_AFTER) {
                self.jump = true;
            }
        }
        // On the ground the velocity reaches the move within about a tenth of a second (`ground_velocity`). In the
        // air it is kept and the move only steers it, ramping up (`air_velocity`); the drag slows the fall and the
        // rise as well.
        let was_grounded = self.body.grounded;
        // Held in place it asks for no move, a knockdown break neither (`0x1403a5649`).
        let target = if cc.no_move { Vec3::ZERO } else { dir * speed };
        // A dash starts at its full speed (`0x1403a4b2a`), and an evade dash keeps to its move while it runs
        // (`Frame::takes`): the move laid along the ground, as the ground rule would steer it.
        if dash.is_some_and(|f| f.takes) {
            self.velocity = if self.body.grounded { laid_along(target, self.body.ground) } else { target };
        }
        let sliding = self.body.sliding;
        self.mover.pull = drive.weight() + PUSH * self.velocity.length();
        if sliding {
            // The slide has its own velocity; it starts from what the figure had, laid along the ground.
        } else if was_grounded {
            (self.mover.gravity, self.mover.grip) = (drive.weight(), drive.grip);
            let world = WorldTriangles { areas: &self.areas, props: &self.collision };
            let went = self.velocity + Vec3::Y * along_ground(self.velocity, self.body.ground);
            let way = self.mover.step_way(&self.body, target, went, dt, &world);
            self.velocity = slope_velocity(self.velocity, target, self.body.ground, way, dt, &drive);
        } else {
            let all = self.velocity + Vec3::Y * self.body.fall_speed;
            let drag = air_drag(all, drive.slow_fall) * drive.wading.drag / AIR_DRAG;
            // Off a ledge it is pushed down for a while, as on the ground; not after a jump.
            let push = if self.jumping || self.air_time >= PUSH_TIME { 0.0 } else { PUSH * self.velocity.length() };
            self.velocity = air_velocity(self.velocity, target, drag, dt) + Vec3::from_array(drive.wading.current) * drag * dt;
            let push = push + drag * self.body.fall_speed;
            self.body.fall_speed -= push * dt;
            self.mover.pull = drive.weight() + push;
        }
        // Held in place it stops dead, a jump ends and only the fall goes on (`FUN_1403a25c0`, `0x1403a5650` on).
        if cc.no_move {
            self.velocity = Vec3::ZERO;
            self.slide = self.slide.map(|v| Vec3::Y * v.y);
            (self.jumping, self.double_jumped) = (false, false);
        }
        // Held while what is under the figure is not there yet (`tile_is_in`), or it would fall through it, and while the
        // server lets it move nothing.
        if ours && tile_is_in(&self.areas, &mut self.collision, self.near.ids(), self.body.position) {
            let before = self.body;
            (self.mover.gravity, self.mover.grip) = (drive.weight(), drive.grip);
            // Water holds a board up whose middle is above it, here or where this step leads: as with any face, only what
            // is behind it goes through (`FUN_1407b6f20`). What has its feet in it is lifted out.
            let ahead = before.position + self.velocity * dt;
            let reach = self.mover.radius.y;
            let water = [before.position, ahead].into_iter().filter(|_| drive.skims_water).filter_map(|p| self.water_at(p));
            let level = water.reduce(f32::max).filter(|&y| before.position.y >= y - reach);
            let world = WorldTriangles { areas: &self.areas, props: &self.collision };
            let triangles = ride::OverWater { world, level };
            // A field that drags it along has no part in its own velocity.
            let drag = self.dragged(units, dt);
            if drag != Vec3::ZERO && !sliding {
                self.mover.advance(&mut self.body, drag * dt, 0.0, &triangles);
            }
            let walks_from = self.body.position;
            let went = self.velocity;
            if sliding {
                // It starts with the velocity the figure had along the ground it came off, less what points into
                // the face; from a fall, with the fall's.
                let (n, g) = (self.body.slope, self.body.ground);
                let rise = if g.y > 1e-3 { -(g.x * self.velocity.x + g.z * self.velocity.z) / g.y } else { 0.0 };
                let had = self.velocity + Vec3::Y * (rise + self.body.met.unwrap_or(self.body.fall_speed));
                if self.slide.is_none() {
                    self.fall.hit(-had.dot(n));
                }
                let mut slide = self.slide.unwrap_or(had - n * had.dot(n));
                let pull = drive.weight() + PUSH * slide.x.hypot(slide.z);
                self.fall.slide(slide, target, pull * n.y * drive.grip, dt);
                let lost = self.mover.slide(&mut self.body, &mut slide, target, dt, &triangles);
                self.fall.hit(lost);
                // Where the slide ends the figure walks or falls on with the speed it had.
                self.velocity = Vec3::new(slide.x, 0.0, slide.z);
                self.slide = self.body.sliding.then_some(slide);
            } else {
                self.slide = None;
                let rise = if was_grounded && self.body.grounded { self.rise() } else { self.body.fall_speed };
                self.mover.advance(&mut self.body, self.velocity * dt, dt, &triangles);
                let rise = self.body.met.unwrap_or(rise);
                // Ground it comes down on, or that turns up, takes what of the velocity points into it and leaves
                // the rest (`FUN_1407b89b0`): a slope that falls away under a landing speeds it up.
                if self.body.grounded {
                    let (n, had) = (self.body.ground, self.velocity + Vec3::Y * rise);
                    let left = had - n * had.dot(n).min(0.0);
                    self.velocity = Vec3::new(left.x, 0.0, left.z);
                    self.fall.hit(-had.dot(n));
                    self.fall.stand(dt);
                }
            }
            // The client asks at the place the step led to, and drops the step without an answer.
            let dropped = !tile_is_in(&self.areas, &mut self.collision, self.near.ids(), self.body.position);
            if dropped {
                self.body = before;
            }
            log::trace!(target: "move", "walk at {:.2?} v {:.2?} ground {:.2?} grounded {} sliding {}", self.body.position, self.velocity, self.body.ground, self.body.grounded, self.body.sliding);
            if sliding != self.body.sliding || sliding {
                log::debug!(
                    target: "move",
                    "slide {} -> {} at {:.2?} slope {:.2?} speed {:.2} velocity {:.2?} grounded {}",
                    sliding,
                    self.body.sliding,
                    self.body.position,
                    self.body.slope,
                    self.slide.map_or(0.0, |v| v.length()),
                    self.velocity,
                    self.body.grounded
                );
            }
            self.position = self.body.position;
            // A wall the figure meets takes the speed it stops.
            if dt > 0.0 && !sliding && !self.body.sliding {
                let moved = (self.body.position - walks_from) / dt;
                self.velocity = if dropped { Vec3::ZERO } else { self.body.stopped(self.velocity, moved) };
                if !dropped && self.body.walled {
                    let stopped = |w: f32, m: f32| w - m.clamp(w.min(0.0), w.max(0.0));
                    self.fall.hit(stopped(went.x, moved.x).hypot(stopped(went.z, moved.z)));
                }
            }
        }
        // Ground under it ends a jump, also ground it slides on (controller `+0xc0`), once it does not rise any more.
        let landed = self.body.grounded && !was_grounded || self.slide.is_some_and(|v| v.y <= 0.0);
        if landed {
            self.jumping = false;
            self.double_jumped = false;
        }
        self.air_time = if self.body.grounded { 0.0 } else { self.air_time + dt };
        self.choose_platform(airtime);
        if ours {
            self.go_in_or_out(&drive, airtime, moving);
        }
        // Unsure of its footing (controller `+0xb4`): at once after a jump, soon off the ground, and sliding.
        let unsure = self.body.sliding || !self.body.grounded && (self.jumping || self.air_time >= FALLS_AFTER);
        self.falling = unsure.then(|| self.falling.map_or(0.0, |t| t + dt));
        self.move_target = target;
        self.move_input = moving;
        // The body turns toward the move, eased, while the facing stays, and standing it stays while the facing turns
        // (`FUN_1405b5070`, unit `+0x12c8`).
        let (ahead, side) = cc.direction(ahead, side);
        let moving = ahead != 0 || side != 0;
        let strafes = self.stance.ready && self.can_strafe != Some(false) && dash.is_none();
        let gears = locomotion::gear_speeds(drive.walk, drive.run);
        let (turn, motion) = ground_motion(ahead, side, target.length(), &gears, strafes);
        self.gear = gear_of(motion);
        let air = (!self.body.grounded && !cc.no_move).then_some(if self.body.sliding { 0.0 } else { self.air_time });
        let motion = in_air(self.motion, jumped, air, motion);
        let motion = locomotion::dash_start(self.dash.state).map_or(motion, Motion::Dash);
        let held = if moving {
            self.body_turn.moves(&self.stance);
            false
        } else {
            self.body_turn.stand(self.yaw - faced, dt, motion == Motion::Idle && !dead, true, &self.stance)
        };
        if !held {
            self.body_turn.offset = ease_angle(self.body_turn.offset, turn, dt, BODY_TURN_RATE);
        }
        self.going = locomotion::going(target.to_array(), self.yaw + self.body_turn.offset, motion);
        let twists = moving && strafes && self.stance.strafe_poses;
        let diagonal = if twists { locomotion::diagonal_twist(side as f32, ahead as f32) } else { 0.0 };
        self.turn_pose = TurnPose::of(&self.body_turn, diagonal, if moving { 0x2 } else { 0 }, true);
        self.settle_figure(dt);
        self.state = self.movement_flags();
        // On a vehicle the figure itself only rides.
        if self.steering.is_some() { Motion::Idle } else { motion }
    }

    /// The rest of [`walk`](Self::walk) for one that swims: `(ahead, side, rise)` the way at `speed`, `(launch, airtime)` the
    /// jump, and whether the figure is dead and the server lets it move, with where it faced before.
    #[allow(clippy::too_many_arguments)]
    fn swim_on(
        &mut self, dt: f32, (ahead, side, rise): (i32, i32, i32), speed: f32, (launch, airtime): (f32, f32), drive: &Drive,
        cc: CcHold, (faced, dead, ours): (f32, bool, bool),
    ) -> Motion {
        let moving = ahead != 0 || side != 0 || rise != 0;
        // The jump waits half its time in the air for the next here too.
        self.jump &= self.jumped_at.elapsed().as_secs_f32() >= airtime * 0.5;
        let wanted = self.swim_way(ahead, side, rise) * speed;
        (self.move_target, self.move_input) = (wanted, moving);
        if cc.no_move {
            self.velocity = Vec3::ZERO;
        }
        if ours && tile_is_in(&self.areas, &mut self.collision, self.near.ids(), self.body.position) {
            let before = self.body;
            self.swim(wanted, drive, launch, dt);
            if !tile_is_in(&self.areas, &mut self.collision, self.near.ids(), self.body.position) {
                self.body = before;
            }
            self.position = self.body.position;
            self.choose_platform(airtime);
            self.go_in_or_out(drive, airtime, moving);
        }
        let motion = self.lie_in_water(moving, drive, self.yaw - faced, dead, dt);
        self.settle_figure(dt);
        self.state = self.movement_flags();
        match (self.steering, self.jumping) {
            (Some(_), _) => Motion::Idle,
            (None, true) => Motion::Jump,
            _ => motion,
        }
    }

    /// How much faster the figure goes for the road it is on ([`locomotion::road_factor`]), 1 off one and in combat. The
    /// player's buff for it follows.
    ///
    fn road(&self, units: Option<&openstar_lua::Units>) -> f32 {
        let Some(units) = units else { return 1.0 };
        let fights = self.steering.or(self.unit).and_then(|id| units.get(id).map(|u| u.in_combat)).unwrap_or(false);
        let on = self.ground_flags() & area::GROUND_ROAD != 0 && !fights;
        units.set_on_road(on);
        if on { locomotion::road_factor(units.formulas(), self.steering.is_some()) } else { 1.0 }
    }

    /// The flags of the ground under the figure (unit `+0x1778`): a road, low gravity, or ground to be slid off.
    ///
    /// **PROVISIONAL**: the client asks the scene for the ground under the unit, what is nearest of the terrain and the
    /// props; what it has for a prop was not read. A figure that stands on one, a bridge say, is taken to have none.
    fn ground_flags(&self) -> u8 {
        /// How far over the terrain the figure still stands on it, m.
        const NEAR: f32 = 0.5;
        let Vec3 { x, y, z } = self.body.position;
        let Some((id, tile)) = area::tile_at(x, z).and_then(|id| Some((id, self.areas.get(&id)?))) else { return 0 };
        let (x, z) = (x - area::tile_origin(id.0), z - area::tile_origin(id.1));
        let on = !self.body.grounded || tile.height_at(x, z).is_some_and(|ground| y - ground < NEAR);
        if on { tile.ground_flags(x, z) } else { 0 }
    }

    /// The units that swim keep off the bottom ([`Entities::set_floors`]).
    fn float_units(&mut self) {
        let world = WorldTriangles { areas: &self.areas, props: &self.collision };
        self.entities.set_floors(|at| floor_under(&world, at + Vec3::Y, 3.0));
    }

    /// How fast it rises while it is on the ground.
    fn rise(&self) -> f32 {
        along_ground(self.velocity, self.body.ground) + self.body.lift
    }

    /// The state flags of what the player moves as it is now ([`movement_state`]).
    fn movement_flags(&self) -> u32 {
        if self.swimming.on {
            return self.swim_state() | self.dash.state | self.wet();
        }
        let velocity = Vec3::new(self.velocity.x, self.body.fall_speed, self.velocity.z);
        let air = (!self.body.grounded).then_some(self.air_time);
        let state = movement_state(self.move_input, velocity, self.move_target, air, self.falling,
            self.jumping, self.double_jumped);
        state | self.dash.state | self.wet()
    }

    /// Tell the server where the player is ([`send_place`](Self::send_place)) and then what they fell on (0x00FB), as the client
    /// does at the end of a frame's move (`0x1403a62dc`). A ghost falls on nothing.
    fn send_movement(&mut self, net: Option<&NetHandle>, units: Option<&openstar_lua::Units>) {
        let Some(net) = net.filter(|_| !self.offline && self.has_control()) else { return };
        self.send_place(net);
        let ghost = self.control.zip(units).and_then(|(id, units)| units.get(id)).is_some_and(|u| u.kind == GHOST);
        if let Some(report) = self.fall.report().filter(|_| !ghost) {
            log::debug!(target: "move", "fell: {:.4} at {:.2?}", report.value, self.position);
            net.send(&report);
        }
    }

    /// Send our position and facing at the server's interval when they
    /// changed (0x0637 ClientUnitCommands, as `headless.rs` does).
    fn send_place(&mut self, net: &NetHandle) {
        // A spell's move is told whole as it begins, and nothing else until it is over.
        let told = self.forced.take_told();
        if !told.is_empty() || self.forced.is_under_way() {
            for commands in told {
                net.send(&ClientUnitCommands { time: self.started.elapsed().as_millis() as u32, commands });
                self.snap_next = false;
                self.last_send = Instant::now();
            }
            return;
        }
        // A frame of an evade dash goes out at once, and so does one that ends a fall.
        let at_once = self.dash.told || self.fall.is_due();
        if !at_once && self.last_send.elapsed() < self.interval {
            return;
        }
        // On the ground the real client's velocity follows the slope (its 0x0637 of a ride: 13 to 17 down at 25 along).
        let up = if self.body.grounded { self.rise() } else { self.body.fall_speed };
        let velocity = Vec3::new(self.velocity.x, up, self.velocity.z);
        // On a platform all of it is in the platform's space (`FUN_1403a25c0`).
        let platform = self.told_in();
        let inverse = platform.map_or(Mat4::IDENTITY, |(_, f)| f.to_world.inverse());
        let unit = platform.map_or(0, |p| p.0);
        let movement = Movement {
            time: 0,
            platform: unit,
            stepped: self.sent.map_or(0, |s| s.platform) != unit,
            position: inverse.transform_point3(self.position).to_array(),
            velocity: inverse.transform_vector3(velocity).to_array(),
            moving_to: inverse.transform_vector3(self.move_target).to_array(),
            yaw: self.yaw - platform.map_or(0.0, |(_, f)| f.yaw),
            state: self.state,
            mode: self.swimming.mode(),
            blend: !self.snap_next,
        };
        if self.sent == Some(movement) {
            return;
        }
        let now = self.started.elapsed().as_millis() as u32;
        let ahead = 2 * self.interval.as_millis() as u32;
        let commands = movement_batch(&Movement { time: now.wrapping_add(ahead), ..movement });
        net.send(&ClientUnitCommands { time: now, commands });
        self.sent = Some(Movement { blend: true, stepped: false, ..movement });
        self.snap_next = false;
        self.last_send = Instant::now();
    }

    /// 0x063A: the zone the player is in, as the movement timer finds it changed.
    fn send_zone(&mut self, net: Option<&NetHandle>, units: Option<&openstar_lua::Units>) {
        let (Some(net), Some(units)) = (net, units) else { return };
        if let Some(m) = self.zone_due.take() {
            net.send(&m);
        }
        if self.offline || self.loading || !self.has_control() || self.zone_checked.elapsed() < self.interval {
            return;
        }
        self.zone_checked = Instant::now();
        if let Some(m) = self.zone_report.step(units.zone_state().current) {
            net.send(&m);
        }
    }

    /// The loading screen as a UI draw list: the world's picture covering the
    /// window and a progress bar (our own; the client's progress texture is
    /// `UI_CRB_LoadingProgress.tex`, not laid out yet).
    pub fn loading_draw_list(&self, width: f32, height: f32) -> DrawList {
        let mut list = DrawList::default();
        let screen = Rect::new(0.0, 0.0, width, height);
        list.fill(screen, [0.0, 0.0, 0.0, 1.0], &screen);
        if let Some((path, tw, th)) = &self.loading_screen {
            // Cover the window, keeping the picture's aspect.
            let scale = (width / tw).max(height / th);
            let (w, h) = (tw * scale, th * scale);
            let dst = Rect::new((width - w) * 0.5, (height - h) * 0.5, (width + w) * 0.5, (height + h) * 0.5);
            list.push_clipped(
                Quad {
                    dst,
                    src: Rect::new(0.0, 0.0, *tw, *th),
                    tile: None,
                    tex: TexRef::Texture(path.clone()),
                    color: [1.0; 4],
                },
                &screen,
            );
        }
        // Tiles, then the models they place as those become known.
        let tiles = self.spawn_tiles.iter().filter(|t| self.areas.contains_key(t)).count();
        let done = tiles + self.models_uploaded;
        let waiting = self.models.len() + self.models_making + self.streamer.models_outstanding();
        let total = self.spawn_tiles.len() + self.models_uploaded + waiting;
        let progress = if total == 0 { 1.0 } else { done as f32 / total as f32 };
        let bar = Rect::new(width * 0.2, height - 40.0, width * 0.8, height - 32.0);
        list.fill(bar, [0.0, 0.0, 0.0, 0.6], &screen);
        let filled = Rect::new(bar.left, bar.top, bar.left + bar.width() * progress, bar.bottom);
        list.fill(filled, [0.85, 0.75, 0.3, 1.0], &screen);
        list
    }
}

/// How far anything solid stays from the camera at this vertical field of view: the distance to the near plane's
/// corners, as the client sizes its box. **PROVISIONAL**: for a 16:9 window.
fn camera_radius(fov_y_deg: f32) -> f32 {
    let half = (fov_y_deg.to_radians() * 0.5).tan();
    crate::scene::WORLD_NEAR * Vec3::new(half * 16.0 / 9.0, half, 1.0).length()
}

/// How fast `velocity` over ground of normal `ground` (zero: not known, level) goes up.
fn along_ground(velocity: Vec3, ground: Vec3) -> f32 {
    if ground.y > 0.1 { -(ground.x * velocity.x + ground.z * velocity.z) / ground.y } else { 0.0 }
}

/// `SetState`'s flags for the local player (`FUN_1403a25c0`): 0x1 standing still with no move held, 0x2 moving
/// with a move held; on the ground 0x100, in the air 0x4 (0x8 more once it has been half a second); 0x40 after a
/// jump and 0x800 after a double jump; 0x10 while it falls or slides, for `falling` seconds, and 0x20 more once that is
/// half a second. `air`: how long it has been off the ground, if it is. A swimmer's are [`WorldSession::swim_state`]'s.
/// **PROVISIONAL**: hovering (0x400) is not modelled; the test that gates 0x1 and 0x2 is taken to be the move input.
fn movement_state(
    input: bool, velocity: Vec3, target: Vec3, air: Option<f32>, falling: Option<f32>, jumping: bool, double_jumped: bool,
) -> u32 {
    // `DAT_140c44798`.
    const STILL: f32 = 1e-10;
    let mut state = 0;
    if velocity.length_squared() < STILL && !input {
        state |= 0x1;
    }
    if target.length_squared() > STILL && input {
        state |= 0x2;
    }
    state |= match air {
        None => 0x100,
        Some(t) if t >= 0.5 => 0xc,
        Some(_) => 0x4,
    };
    state |= match falling {
        None => 0,
        Some(t) if t >= FALLS_LONG_AFTER => 0x30,
        Some(_) => 0x10,
    };
    if jumping {
        state |= 0x40;
    }
    if double_jumped {
        state |= 0x800;
    }
    state
}

/// What the figure's legs do: `ground`, or what it does off the ground, where it has been for `air` seconds. After a jump
/// that is the jump until it lands (state 0x40); any other fall keeps the ground motion until it has lasted half a second
/// (state 0x8), and is the jump's loop from there on (`FUN_14046cdc0`, state 0x29). A landing plays out of both alone.
///
/// **PROVISIONAL**: a slide on steep ground, which our mover has off the ground too, does not become a fall.
fn in_air(was: Motion, jumped: bool, air: Option<f32>, ground: Motion) -> Motion {
    match air {
        Some(_) if jumped || was == Motion::Jump => Motion::Jump,
        Some(t) if t >= FALLS_LONG_AFTER => Motion::Fall,
        _ => ground,
    }
}

/// The gear of a unit whose legs do `motion` on the ground or in the water.
fn gear_of(motion: Motion) -> u8 {
    if let Motion::Move { gear, .. } = motion { gear } else { GEAR_IDLE }
}

/// How far the body turns from the facing (radians, positive to the left) and what the legs do on the ground, for a
/// move of `ahead` (1 forward, −1 back) and `side` (1 right, −1 left) in the facing's frame (`FUN_1405b5070`,
/// `spec/rules/locomotion.md` §5.2). `strafes` is a figure ready to fight whose model has the strafe sequences: its
/// sideways move strafes with the body as it faces. Any other turns the body a quarter and runs. A forward diagonal
/// runs with the body turned 45° toward it, and a backward one walks backwards turned 45° the other way. The gear
/// is the one of `speed` (m/s) among the unit's own `gears` ([`locomotion::gear`]), whatever makes it that fast. It is read in
/// the body's frame, so only a move behind it is a backward one.
fn ground_motion(ahead: i32, side: i32, speed: f32, gears: &[f32; 6], strafes: bool) -> (f32, Motion) {
    if ahead == 0 && side == 0 {
        return (0.0, Motion::Idle);
    }
    let (turn, strafe) = locomotion::body_turn(side as f32, ahead as f32, strafes);
    let backs = strafe.is_none() && ahead < 0;
    let motion = match locomotion::gear(gears, 0.0, if backs { -speed } else { speed }) {
        GEAR_IDLE => Motion::Idle,
        gear => Motion::Move { gear, strafe },
    };
    (turn, motion)
}

/// A jump's upward speed and time in the air, for a jump `height` under `gravity` (`FUN_1403a25c0`,
/// `0x1403a4600..0x1403a4690`). The client normalises its gravity to 32 (`* 0.03125`) and divides the height by the
/// square root of that, so at the default gravity of 32 (`DAT_140c44ad0`, `spec/rules/forced-movement.md`) the jump
/// peaks at `height`: the air time is `sqrt(8 h / g)` and the launch `4 h / time`, `sqrt(2 g h)`. The wait from
/// the last jump (world `+0x70a0`, set when the jump is spent) before the next is half the air time (`* 500` ms).
fn jump_launch(height: f32, gravity: f32) -> (f32, f32) {
    let h = openstar_lua::openstar_rules::fall::jump_rise(height, gravity);
    let airtime = (8.0 * h / gravity).sqrt();
    (4.0 * h / airtime, airtime)
}

/// One step of the horizontal velocity `v` on the ground toward the move `target` (`FUN_1407ba940`, grounded,
/// `spec/rules/key-bindings.md` §6.7). The controller asks for `(target - v) * 10` (`DAT_140c54a08`), but the
/// ground only gives so much grip: what that asks beyond the drag's own pull (`-0.25 v`) is cut to the friction
/// times the acceleration into the ground, `tan 50° * 32` = 38 m/s² on the level, and what [`PUSH`] adds. So a small
/// change closes 63% of its gap in a tenth of a second, while a start, a stop or a swap of strafes takes 38 m/s² and
/// more: 12 m/s takes a quarter of a second to reach or to lose, and swapping sides at that speed slides for
/// about half a second.
#[cfg(test)]
fn ground_velocity(v: Vec3, target: Vec3, dt: f32) -> Vec3 {
    slope_velocity(v, target, Vec3::Y, None, dt, &Drive::ON_FOOT)
}

/// The horizontal part of the move `target` laid along ground with the normal `n` at its full speed, as a dash goes.
fn laid_along(target: Vec3, n: Vec3) -> Vec3 {
    let n = if n.y > 1e-3 { n.normalize() } else { Vec3::Y };
    let h = Vec3::new(target.x, 0.0, target.z);
    let along = Vec3::new(h.x, -(n.x * h.x + n.z * h.z) / n.y, h.z).normalize_or_zero() * target.length();
    Vec3::new(along.x, 0.0, along.z)
}

/// [`ground_velocity`] on ground with the normal `n`, by the controller's ground rule ([`GroundRule`]), `way` being the step
/// it could take. Uphill the figure goes at its speed times the cosine of its climb, along the ground, and gains it the more
/// slowly the steeper the ground (not at all at 50°); downhill it keeps its speed across the map. `v` and the result are the
/// horizontal part of the velocity along the ground.
pub fn slope_velocity(v: Vec3, target: Vec3, n: Vec3, way: Option<Vec3>, dt: f32, drive: &Drive) -> Vec3 {
    let n = if n.y > 1e-3 { n.normalize() } else { Vec3::Y };
    let level = |h: Vec3| Vec3::new(h.x, 0.0, h.z);
    let v = Vec3::new(v.x, -(n.x * v.x + n.z * v.z) / n.y, v.z);
    // In water that and the current draw it.
    let (drag, current) = (drive.wading.drag, Vec3::from_array(drive.wading.current));
    level(GroundRule::new(n, drive.grip, false, way).go(v, level(target), drive.weight(), drag, current, dt))
}

/// One step of the horizontal velocity `v` in the air toward the move `target` (`FUN_1407ba940`, airborne):
/// along each world axis the drag pulls it toward rest and the move adds twice its own speed per second, less as
/// `v` nears it (`2 m clamp(1 - v/m, 0, 1)`), so a jump keeps its run-up and a move from a standing jump ramps up
/// over about half a second.
pub fn air_velocity(v: Vec3, target: Vec3, drag: f32, dt: f32) -> Vec3 {
    let axis = |v: f32, m: f32| {
        let steer = if m.abs() > 1e-5 { 2.0 * m * (1.0 - v / m).clamp(0.0, 1.0) } else { 0.0 };
        v + (steer - drag * v) * dt
    };
    Vec3::new(axis(v.x, target.x), v.y, axis(v.z, target.z))
}

/// The drag in the air on a unit going at `v`: [`AIR_DRAG`], and the more straight down it falls the nearer to that over
/// its slow fall multiplier (controller `+0x118` and `+0x11c`, `FUN_1407ba940`).
fn air_drag(v: Vec3, slow_fall: f32) -> f32 {
    let down = -v.normalize_or_zero().y;
    AIR_DRAG + (AIR_DRAG / slow_fall - AIR_DRAG) * down.clamp(0.0, 1.0)
}

/// The upward speed after a double jump from `vy` (`FUN_1403a25c0`): a quarter of the speed still rising plus the
/// launch, or the launch alone when falling, and never less than `vy`. **PROVISIONAL**: the added speed is the
/// controller's `+0x74`, taken as the ground jump's launch; the other form for a controller whose `+0xa4` is set
/// (`max(vy, min(vy, vy / 4) + launch)`) is not modelled.
fn double_jump_speed(vy: f32, launch: f32) -> f32 {
    vy.max((0.25 * vy).max(0.0) + launch)
}

/// `player.moveSpeed`'s middle value, with which the sprint key also works out of combat.
const MOVE_SPEED_SPRINT_KEY: u32 = 1;

/// The sprint key for one frame (`FUN_140398360`): the 0x017E to send, if any. A sprint starts when wanted, in
/// combat or with `player.moveSpeed` 1 (`FUN_1403980a0`), and stops when no longer wanted (`FUN_1403981c0`).
/// **PROVISIONAL**: the client first looks up and checks the sprint spell (`GameFormula` 415 in combat, 1227
/// out of it) and starts it locally, and on stopping cancels its cast if the unit has one instead of sending 0;
/// here the server is told and decides. Arena states 3 and 8 (`world + 0x7258`) count as combat there, not here.
fn sprint_step(sprinting: bool, wanted: bool, in_combat: bool, move_speed: u32) -> Option<bool> {
    match (sprinting, wanted) {
        (false, true) if in_combat || move_speed == MOVE_SPEED_SPRINT_KEY => Some(true),
        (true, false) => Some(false),
        _ => None,
    }
}

/// Whether the server has been told `player.moveSpeed` (0x063B) since the last 0x00F1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MoveSpeedSent {
    /// No 0x00F1 yet: not in a world.
    NotYet,
    Due,
    Sent(u32),
}

/// 0x063B ClientOptionValue for `player.moveSpeed` at `value` (`spec/protocol/0x063B-ClientOptionValue.md`).
pub fn move_speed_option(value: u32) -> openstar_protocol::wire::ClientOptionValue {
    openstar_protocol::wire::ClientOptionValue { option_value: value }
}

/// `player.moveSpeed` as the console variables have it (2 by default).
pub fn move_speed_cvar(cvars: &openstar_lua::ConsoleVariables) -> u32 {
    match cvars.borrow().value("player.moveSpeed") {
        Some(openstar_lua::CVar::Number(n)) => *n as u32,
        _ => MOVE_SPEED_RUN,
    }
}

/// ToggleWalk (input action 39): game command 6 (`DAT_140c89db0`, activate `FUN_14077ef10`) steps
/// `player.moveSpeed` to `(value + 1) % 3`: run → walk → sprint → run. The client skips it while the player's
/// vehicle (`player + 0xc0`) is one it drives (**PROVISIONAL**: not modelled).
pub fn toggle_walk(cvars: &openstar_lua::ConsoleVariables) {
    use openstar_lua::CVar;
    let mut cvars = cvars.borrow_mut();
    let now = match cvars.value("player.moveSpeed") {
        Some(CVar::Number(n)) => *n as u32,
        _ => MOVE_SPEED_RUN,
    };
    cvars.set("player.moveSpeed", CVar::Number(f64::from((now + 1) % 3)));
}

/// The loading screen texture as a UI path with its size, or `None` when it
/// cannot be read.
fn loading_screen(fs: &FileSystem, path: &str) -> Option<(Arc<str>, f32, f32)> {
    let ui_path = path.replace('\\', "/");
    let bytes = ["ClientDataEN", "ClientData"].iter().find_map(|a| fs.read(&format!("{a}://{ui_path}")).ok());
    let Some((w, h)) = bytes.as_deref().and_then(openstar_vfs::tex::dimensions) else {
        log::warn!("world: loading screen {path} unavailable");
        return None;
    };
    Some((Arc::from(ui_path.as_str()), w as f32, h as f32))
}

/// The scene behind the windows that follow units ([`WorldSession::world_view`]).
pub struct SceneView<'a> {
    scene: &'a Scene,
    /// The player's unit, which the scene draws as its shown character.
    player: Option<u32>,
    view_proj: glam::Mat4,
    size: (f32, f32),
}

impl WorldView for SceneView<'_> {
    fn attachment(&self, unit: u32, id: u32) -> Option<[f32; 3]> {
        let point = self.scene.unit_attachment(unit, self.player, u16::try_from(id).ok()?, (0, 0))?;
        Some(point.w_axis.truncate().to_array())
    }

    fn project(&self, at: [f32; 3]) -> ScreenPoint {
        screen_point(self.view_proj, self.size, at)
    }

    fn camera(&self) -> Option<ScreenCamera> {
        Some(ScreenCamera { view_proj: self.view_proj.to_cols_array_2d(), size: self.size })
    }
}

/// Where a place of the world is on a screen of `size` pixels ([`ScreenCamera::project`]).
pub(crate) fn screen_point(view_proj: glam::Mat4, size: (f32, f32), at: [f32; 3]) -> ScreenPoint {
    ScreenCamera { view_proj: view_proj.to_cols_array_2d(), size }.project(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_meets_the_ground_under_it_or_the_sky() {
        use crate::collision::{Triangle, TriangleSource};
        /// Flat ground at y 0, 100 m each way.
        struct Ground;
        impl TriangleSource for Ground {
            fn triangles_in_box(&self, min: Vec3, max: Vec3, out: &mut Vec<Triangle>) {
                let at = |x: f32, z: f32| Vec3::new(x * 100.0, 0.0, z * 100.0);
                if min.y <= 0.0 && max.y >= 0.0 {
                    out.extend([[at(-1.0, -1.0), at(-1.0, 1.0), at(1.0, 1.0)], [at(-1.0, -1.0), at(1.0, 1.0), at(1.0, -1.0)]]);
                }
            }
        }
        // 10 m up, looking down and to the north at 45 degrees.
        let forward = Vec3::new(0.0, -1.0, -1.0).normalize();
        let up = Vec3::new(0.0, 1.0, -1.0).normalize();
        let camera = CameraPose { eye: Vec3::Y * 10.0, forward, up, fov_y: std::f32::consts::FRAC_PI_2 };
        let click = |x: f32, y: f32| ray_meets(&Ground, screen_ray(&camera, (x, y), (1920.0, 1080.0))).map(Vec3::from_array);
        let near = |at: Option<Vec3>, want: Vec3| at.is_some_and(|at| (at - want).length() < 0.1);
        assert!(near(click(960.0, 540.0), Vec3::new(0.0, 0.0, -10.0)), "{:?}", click(960.0, 540.0));
        // The bottom of a view 90 degrees high is straight down; to the right is east.
        assert!(near(click(960.0, 1080.0), Vec3::ZERO), "{:?}", click(960.0, 1080.0));
        assert!(click(1400.0, 540.0).is_some_and(|at| at.x > 5.0 && at.y.abs() < 0.1));
        // The top is the horizon, and what is above it the sky.
        assert_eq!(click(960.0, -200.0), None);
    }

    #[test]
    fn a_frames_uploads_take_a_quarter_of_it_within_their_bounds() {
        let ms = |dt: f32| upload_budget(dt).as_secs_f32() * 1000.0;
        assert_eq!((ms(0.005), ms(1.0 / 60.0).round(), ms(0.1)), (2.0, 4.0, 6.0));
        assert_eq!(ms(f32::NAN), 2.0);
    }

    #[test]
    fn a_figure_lands_out_of_a_jump_and_a_long_fall() {
        use openstar_lua::openstar_rules::locomotion::{one_shot, SEQ_JUMP_LAND};
        // Its motions by how long it has been off the ground, a frame each, and what it lands with.
        let lands = |mut was: Motion, jumped: bool, air: &[f32]| {
            for &t in air {
                was = in_air(was, jumped, Some(t), Motion::Idle);
            }
            one_shot(was, in_air(was, false, None, Motion::Idle), false).map(|o| o.0)
        };
        // Thrown or jumping; blinking in the middle of a jump, which it stays in; off a ledge for long, and for a moment.
        assert_eq!(lands(Motion::Idle, true, &[0.0]), Some(SEQ_JUMP_LAND));
        assert_eq!(lands(Motion::Jump, false, &[0.1, 0.0, 0.1]), Some(SEQ_JUMP_LAND));
        assert_eq!(lands(Motion::Idle, false, &[0.1, 0.3, 0.5, 0.6]), Some(SEQ_JUMP_LAND));
        assert_eq!(lands(Motion::Idle, false, &[0.1, 0.3]), None);
    }

    #[test]
    fn a_figure_moves_where_its_tile_is_in_with_or_without_terrain() {
        let at = Vec3::new(-4329.78, -446.27, -4104.64);
        let tile = area::tile_at(at.x, at.z).unwrap();
        let hall = Area { props: vec![crate::collision::test_prop(1, "hall.m3", 0)], ..Default::default() };
        let (mut areas, mut collision, near) = (HashMap::new(), CollisionWorld::default(), HashSet::from([1]));
        // The tile is still loading.
        assert!(!tile_is_in(&areas, &mut collision, &near, at));
        // A tile with props alone: once its hall is read.
        collision.add_tile(tile, &hall);
        areas.insert(tile, Arc::new(hall));
        assert!(!tile_is_in(&areas, &mut collision, &near, at));
        collision.add_model("hall.m3", None, None);
        assert!(tile_is_in(&areas, &mut collision, &near, at));
        assert!(terrain_height(&areas, at.x, at.z).is_none());
        // A tile the map has no file for, and a place outside the world.
        areas.insert(tile, Arc::default());
        assert!(!tile_is_in(&areas, &mut collision, &near, at));
        assert!(!tile_is_in(&areas, &mut collision, &near, Vec3::splat(1.0e6)));
    }

    #[test]
    fn a_weapon_without_its_own_sheathing_takes_anothers() {
        // Class 4 is the two-handed gun and 10 the heavy one, which falls back to it; class 1's falls back to a stand.
        let by_weapon = |id: u16, class: u32| match (id, class) {
            (6708, 1) => 680,
            (6708, 4) => 773,
            (6708, 10) => 7192,
            (6709, 10) => 7332,
            _ => id,
        };
        let s = sheath_sequences(by_weapon, &HashMap::from([(680, 681), (7192, 773), (773, 707), (6709, 150)]));
        assert_eq!(s.len(), 11);
        assert_eq!([s[1][0], s[4][0], s[10][0]], [[680, 0], [773, 0], [7192, 773]]);
        assert_eq!([s[10][1], s[10][2]], [[7332, 0], [6710, 0]]);
    }

    #[test]
    fn a_weapon_follows_its_units_state() {
        let units = Units::new(openstar_lua::openstar_rules::Formulas::from_rows([]));
        units.insert(7, openstar_lua::UnitState { in_combat: true, sheathed_told: 2, posture: 1, ..Default::default() });
        let table = vec![Default::default(), [[680, 0]; 3]];
        let w = weapon_use(Some(&units), 7, 1, &table, None);
        assert_eq!((w.class, w.sequences, w.sheathed), (1, [[680, 0]; 3], None));
        assert_eq!((w.in_combat, w.told, w.posture), (true, 2, 1));
        // A class past the table, before it is read; a world with no server.
        let w = weapon_use(None, 7, 2, &[], Some(false));
        assert_eq!((w.sequences, w.sheathed, w.in_combat), ([[0; 2]; 3], Some(true), false));
        assert!(weapon_use(Some(&units), 7, 1, &table, Some(true)).in_combat);
    }

    #[test]
    fn world_places_land_on_the_screen() {
        // Looking down -z from the origin, 90 degrees high, on a square screen.
        let proj = glam::Mat4::perspective_rh(std::f32::consts::FRAC_PI_2, 1.0, 0.1, 1000.0);
        let at = |x, y, z| screen_point(proj, (800.0, 800.0), [x, y, z]);
        let near = |p: ScreenPoint, x: f32, y: f32| (p.x - x).abs() < 0.01 && (p.y - y).abs() < 0.01;
        let ahead = at(0.0, 0.0, -10.0);
        assert!(near(ahead, 400.0, 400.0) && ahead.on_screen);
        // Up and to the right of it: the screen's y goes down.
        let corner = at(5.0, 5.0, -10.0);
        assert!(near(corner, 600.0, 200.0) && corner.on_screen);
        // Farther is deeper.
        assert!(at(0.0, 0.0, -20.0).depth > ahead.depth);
        // Past the edge, and behind the camera.
        assert!(!at(11.0, 0.0, -10.0).on_screen);
        let behind = at(0.0, 0.0, 10.0);
        assert!(!behind.on_screen && behind.depth < 0.0 && behind.x.is_finite());
    }

    #[test]
    fn a_ready_unit_falls_back_to_the_plain_sequences() {
        use locomotion::{SEQ_JUMP_LAND, SEQ_RUN, SEQ_RUN_START};
        let casts = CastAnimations::without_tables();
        let fallbacks = HashMap::from([(7669, 152), (153, 152)]);
        let stance = |ready, stealthed| Legs { ready, stealthed, weapon: 9, mode: 0, casts: &casts, fallbacks: &fallbacks };
        let legs = |ready| stance(ready, false);
        assert_eq!(legs(false).chain(SEQ_STAND), [150]);
        assert_eq!(legs(true).chain(SEQ_STAND), [151, 150]);
        assert_eq!(legs(true).chain(SEQ_RUN), [7669, 152, 152]);
        // No start into a run from the ready stance, and a combat landing.
        assert!(legs(true).one_shot(SEQ_RUN_START).is_empty());
        assert_eq!(legs(false).one_shot(SEQ_RUN_START), [1589]);
        assert_eq!(legs(true).one_shot(SEQ_JUMP_LAND), [160, 159]);
        // In stealth, for a body with none of its sequences too.
        let hidden = |ready| stance(ready, true);
        assert_eq!((hidden(false).chain(SEQ_STAND), hidden(true).chain(SEQ_STAND)), (vec![5642, 150], vec![151, 150]));
        assert_eq!((hidden(false).chain(SEQ_RUN), hidden(true).chain(SEQ_RUN)), (vec![5643, 152], vec![5643, 152]));
        assert!(hidden(false).one_shot(SEQ_RUN_START).is_empty() && !hidden(false).plain());
    }

    #[test]
    fn the_body_turns_toward_a_diagonal_and_strafes_sideways() {
        use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
        let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
        let gears = locomotion::gear_speeds(3.0, 8.0);
        let go = |gear| Motion::Move { gear, strafe: None };
        let strafe = |right| Motion::Move { gear: 4, strafe: Some(right) };
        let check = |ahead, side, strafes, turn: f32, motion| {
            let (t, m) = ground_motion(ahead, side, 8.0, &gears, strafes);
            assert!(near(t, turn) && m == motion, "{ahead} {side}: {t} {m:?}");
        };
        check(0, 0, true, 0.0, Motion::Idle);
        check(1, 0, true, 0.0, go(4));
        check(-1, 0, true, 0.0, go(0));
        // Ready to fight, sideways strafes with the body as it faces; sheathed, the body turns a quarter and runs.
        check(0, -1, true, 0.0, strafe(false));
        check(0, 1, true, 0.0, strafe(true));
        check(0, -1, false, FRAC_PI_2, go(4));
        check(0, 1, false, -FRAC_PI_2, go(4));
        // A forward diagonal runs turned 45° toward it (left is positive); a backward one backs turned the other way.
        check(1, -1, true, FRAC_PI_4, go(4));
        check(1, 1, true, -FRAC_PI_4, go(4));
        check(-1, -1, true, -FRAC_PI_4, go(0));
        check(-1, 1, true, FRAC_PI_4, go(0));
    }

    #[test]
    fn the_figure_sprints_and_walks_by_its_speed() {
        let plays = |speed, run| ground_motion(1, 0, speed, &locomotion::gear_speeds(3.0, run), false).1.sequences()[0];
        // The walk, a run snared to under 5.5 m/s, a run, one on a road, the server's sprint and that on a road.
        assert_eq!([3.0, 5.4, 8.0, 8.96, 12.0, 13.44].map(|v| plays(v, 8.0)), [153, 153, 152, 152, 282, 282]);
        // In stealth the run is slower, and so is what counts as a sprint.
        assert_eq!([7.2, 10.8].map(|v| plays(v, 7.2)), [152, 282]);
    }

    #[test]
    fn the_body_turn_eases_in_and_back_out() {
        // `exp(−dt · ln 2 · 32)`: half the way in a 32nd of a second, and as fast back to the facing on stopping.
        let target = ground_motion(0, -1, 8.0, &locomotion::gear_speeds(3.0, 8.0), false).0;
        assert!((target - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
        let mut turn = 0.0;
        for _ in 0..4 {
            turn = ease_angle(turn, target, 1.0 / 128.0, BODY_TURN_RATE);
        }
        assert!((turn - target * 0.5).abs() < 1e-3, "{turn}");
        // A tenth of a second more and it is all but there, short of it.
        for _ in 0..6 {
            turn = ease_angle(turn, target, 1.0 / 60.0, BODY_TURN_RATE);
        }
        assert!(turn > target * 0.94 && turn < target, "{turn}");
        let from = turn;
        for _ in 0..4 {
            turn = ease_angle(turn, 0.0, 1.0 / 128.0, BODY_TURN_RATE);
        }
        assert!((turn - from * 0.5).abs() < 1e-3, "{turn}");
    }

    #[test]
    fn speeds_follow_the_gear() {
        // Players' (W, R) = (3, 8): walk 3 every way, run 8, run backwards max(8 / 2, 3).
        let speed = |backward, walking| Drive::ON_FOOT.land_speed(backward, walking);
        assert_eq!(speed(false, false), 8.0);
        assert_eq!(speed(true, false), 4.0);
        assert_eq!(speed(false, true), 3.0);
        assert_eq!(speed(true, true), 3.0);
    }

    #[test]
    fn jump_reaches_its_height() {
        let (v, t) = jump_launch(2.5, 32.0);
        assert!((v - (2.0f32 * 32.0 * 2.5).sqrt()).abs() < 1e-4);
        assert!((t - (20.0f32 / 32.0).sqrt()).abs() < 1e-4);
        // The peak, v² / 2g, is the height at the default gravity.
        assert!((v * v / 64.0 - 2.5).abs() < 1e-4);
        // The tutorial's Primal Power (spell 86889) sets `JumpHeight` to 10 m.
        let (v, _) = jump_launch(10.0, 32.0);
        assert!((v * v / 64.0 - 10.0).abs() < 1e-3);
        assert!(jump_launch(0.0, 32.0).0.is_finite());
        // Half the gravity: the height is scaled by sqrt(2).
        let (v, _) = jump_launch(2.5, 16.0);
        assert!((v * v / 32.0 - 2.5 * 2f32.sqrt()).abs() < 1e-3);
    }

    #[test]
    fn double_jump_adds_to_a_rise_and_restarts_a_fall() {
        let (v, _) = jump_launch(2.5, 32.0);
        assert!((double_jump_speed(0.5 * v, v) - 1.125 * v).abs() < 1e-5);
        assert_eq!(double_jump_speed(-3.0 * v, v), v);
        assert_eq!(double_jump_speed(0.0, v), v);
    }

    #[test]
    fn air_velocity_ramps_toward_the_move_and_keeps_momentum() {
        let target = Vec3::new(8.0, 0.0, 0.0);
        let mut v = Vec3::ZERO;
        for _ in 0..30 {
            v = air_velocity(v, target, AIR_DRAG, 1.0 / 60.0);
        }
        // Half a second in: on its way, short of the move's speed.
        assert!(v.x > 4.0 && v.x < 8.0, "{v}");
        // No move: the run-up is kept, only the drag slows it.
        let kept = air_velocity(Vec3::new(8.0, 0.0, 0.0), Vec3::ZERO, AIR_DRAG, 0.1);
        assert!((kept.x - 7.8).abs() < 1e-4);
        // Steering against the motion brakes it at twice the move's speed.
        let back = air_velocity(Vec3::new(8.0, 0.0, 0.0), Vec3::new(-8.0, 0.0, 0.0), AIR_DRAG, 0.1);
        assert!((back.x - (8.0 - 1.6 - 0.2)).abs() < 1e-4);
    }

    #[test]
    fn ground_velocity_reaches_the_move_quickly() {
        let target = Vec3::new(0.0, 0.0, -8.0);
        let mut v = Vec3::ZERO;
        for _ in 0..6 {
            v = ground_velocity(v, target, 1.0 / 60.0);
        }
        // A tenth of a second in the grip still limits it: 38 m/s² and a little more as it gains speed gives 4.1 m/s,
        // not the 63% of a free ease.
        assert!((v.z + 4.1).abs() < 0.15, "{v}");
        // Three tenths in it is nearly there, easing in over the last of the gap.
        for _ in 0..12 {
            v = ground_velocity(v, target, 1.0 / 60.0);
        }
        assert!(v.z < -8.0 * 0.90 && v.z > -8.0, "{v}");
        // A stop loses speed faster, the faster it was.
        let mut v = target;
        for _ in 0..6 {
            v = ground_velocity(v, Vec3::ZERO, 1.0 / 60.0);
        }
        assert!((v.z + 8.0 - 4.8).abs() < 0.25, "{v}");
        // A small correction is not limited: 63% of the gap in a tenth of a second.
        let mut v = Vec3::new(0.0, 0.0, -7.0);
        for _ in 0..6 {
            v = ground_velocity(v, target, 1.0 / 60.0);
        }
        assert!(v.z < -7.6 && v.z > -7.7, "{v}");
    }

    #[test]
    fn the_sent_velocity_follows_the_slope() {
        let run = Vec3::new(0.0, 0.0, 10.0);
        assert!((along_ground(run, Vec3::new(0.0, 1.0, 1.0).normalize()) + 10.0).abs() < 1e-4);
        assert_eq!(along_ground(run, Vec3::ZERO), 0.0);
    }

    /// The hoverboard of the opening, from the real client's 0x0637: speeds in `SetVelocity` and the seconds between.
    #[test]
    fn a_board_takes_off_and_falls_as_the_real_clients_does() {
        let board = Drive { run: 12.8, speed: 1.5, gravity: 25.6, grip: 1.25, ..Drive::ON_FOOT };
        // Second ride: from rest toward 20.48 m/s the grip grows from 40 m/s² with the speed.
        let grip = |speed: f32| {
            let (v, dt) = (Vec3::Z * speed, 1e-3);
            (slope_velocity(v, Vec3::Z * (speed + 30.0), Vec3::Y, None, dt, &board) - v).length() / dt + AIR_DRAG * speed
        };
        for (speed, seen) in [(1.0, 39.8), (7.6, 54.4), (12.3, 62.5), (19.5, 80.0), (28.3, 100.0)] {
            assert!((grip(speed) / seen - 1.0).abs() < 0.08, "{speed}: {} not {seen}", grip(speed));
        }
        // A step down off the edge at 15 m/s: 5.3 m/s up in the frame it leaves the ground, 0.4 down 135 ms on, 6 down
        // after another 136.
        let (mut v, mut fall, mut seen) = (Vec3::new(2.84, 0.0, 14.43), 5.3, Vec::new());
        for i in 18..=404 {
            fall -= (board.gravity + PUSH * v.length() + air_drag(v + Vec3::Y * fall, 1.0) * fall) * 1e-3;
            v = air_velocity(v, Vec3::new(10.3, 0.0, 16.2), AIR_DRAG, 1e-3);
            if [135, 271, 404].contains(&i) {
                seen.push(fall);
            }
        }
        for (ours, real) in seen.into_iter().zip([-0.4, -6.0, -11.46]) {
            assert!((ours - real).abs() < 0.8, "{ours} not {real}");
        }
    }

    #[test]
    fn a_slow_fall_drags_only_downward() {
        assert!((air_drag(Vec3::NEG_Y * 5.0, 0.05) - 5.0).abs() < 1e-4);
        assert_eq!([Vec3::Y, Vec3::X, Vec3::ZERO].map(|v| air_drag(v, 0.05)), [AIR_DRAG; 3]);
    }

    #[test]
    fn a_slope_gives_less_grip_uphill_and_none_at_fifty_degrees() {
        let up = |degrees: f32, seconds: f32| {
            // Ground rising along +x at `degrees`: its normal leans back toward -x.
            let (s, c) = degrees.to_radians().sin_cos();
            let (n, mut v) = (Vec3::new(-s, c, 0.0), Vec3::ZERO);
            for _ in 0..(seconds * 60.0) as u32 {
                v = slope_velocity(v, Vec3::new(12.0, 0.0, 0.0), n, None, 1.0 / 60.0, &Drive::ON_FOOT);
            }
            v.x
        };
        // Level: the full run. 30 degrees: it gets to the run times cos 30 along the ground, 12 cos² 30 across the map, more
        // slowly. 45 degrees: 4 m/s² of grip left over the pull. 50 degrees: none.
        assert!(up(0.0, 1.0) > 11.8);
        assert!((up(30.0, 2.0) - 12.0 * 0.75).abs() < 0.3, "{}", up(30.0, 2.0));
        assert!(up(30.0, 0.25) < up(0.0, 0.25) * 0.6);
        let slow = up(45.0, 1.0);
        assert!(slow > 2.0 && slow < 3.6, "{slow}");
        assert!(up(50.0, 1.0).abs() < 0.2, "{}", up(50.0, 1.0));
    }

    #[test]
    fn swapping_strafes_at_a_sprint_slides() {
        // Strafing left at 12 m/s, then right: the figure is still going left a fifth of a second later, and
        // the result does not depend on the frame rate.
        let (left, right) = (Vec3::new(-12.0, 0.0, 0.0), Vec3::new(12.0, 0.0, 0.0));
        let run = |fps: f32, seconds: f32| {
            let mut v = left;
            for _ in 0..(seconds * fps).round() as u32 {
                v = ground_velocity(v, right, 1.0 / fps);
            }
            v.x
        };
        assert!(run(60.0, 0.2) < -1.5, "{}", run(60.0, 0.2));
        assert!(run(60.0, 0.6) > 9.0 && run(60.0, 0.6) < 12.0, "{}", run(60.0, 0.6));
        assert!(run(60.0, 1.0) > 11.8);
        assert!((run(60.0, 0.5) - run(144.0, 0.5)).abs() < 0.2);
    }

    #[test]
    fn the_state_flags_follow_the_movement() {
        let run = Vec3::new(7.0, 0.0, 0.0);
        assert_eq!(movement_state(false, Vec3::ZERO, Vec3::ZERO, None, None, false, false), 0x101);
        assert_eq!(movement_state(true, run, run, None, None, false, false), 0x102);
        // Still sliding to a stop with no key held: neither standing nor moving.
        assert_eq!(movement_state(false, run * 0.1, Vec3::ZERO, None, None, false, false), 0x100);
        // The real client's: 0x56 as it jumps, 0x7e half a second on, 0x87e after a double jump; off a ledge 0x6, 0x16
        // a tenth of a second later, 0x1e and 0x3e.
        let state = |air, falling, jumping, twice| movement_state(true, run, run, Some(air), falling, jumping, twice);
        assert_eq!([state(0.0, Some(0.0), true, false), state(0.5, Some(0.5), true, false)], [0x56, 0x7e]);
        assert_eq!(state(0.5, Some(0.5), true, true), 0x87e);
        let ledge = [(0.05, None), (0.1, Some(0.0)), (0.5, Some(0.4)), (0.6, Some(0.5))];
        assert_eq!(ledge.map(|(air, falling)| state(air, falling, false, false)), [0x6, 0x16, 0x1e, 0x3e]);
    }

    #[test]
    fn the_sprint_key_starts_in_combat_and_stops_when_let_go() {
        // Out of combat at the default setting the key does nothing: the server already has the player sprint.
        assert_eq!(sprint_step(false, true, false, MOVE_SPEED_RUN), None);
        assert_eq!(sprint_step(false, true, true, MOVE_SPEED_RUN), Some(true));
        assert_eq!(sprint_step(false, true, false, MOVE_SPEED_SPRINT_KEY), Some(true));
        assert_eq!(sprint_step(true, true, true, MOVE_SPEED_RUN), None);
        // Let go, or standing still: it stops, in combat or not.
        assert_eq!(sprint_step(true, false, true, MOVE_SPEED_RUN), Some(false));
        assert_eq!(sprint_step(true, false, false, MOVE_SPEED_RUN), Some(false));
        assert_eq!(sprint_step(false, false, true, MOVE_SPEED_RUN), None);
    }

    #[test]
    fn walk_toggle_cycles_move_speed() {
        use openstar_lua::CVar;
        let cvars = openstar_lua::new_console_variables();
        let value = || match cvars.borrow().value("player.moveSpeed") {
            Some(CVar::Number(n)) => *n as u32,
            _ => 99,
        };
        assert_eq!(value(), 2);
        let mut seen = Vec::new();
        for _ in 0..3 {
            toggle_walk(&cvars);
            seen.push(value());
        }
        assert_eq!(seen, [0, 1, 2]);
    }

    #[test]
    fn follows_fallbacks() {
        // ModelSequence.tbl: 153 Default_Walk falls back to 152 Default_Run.
        let fallbacks = HashMap::from([(153, 152), (119, 153), (5, 6), (6, 5)]);
        assert_eq!(sequence_chain(&fallbacks, 119), vec![119, 153, 152]);
        assert_eq!(sequence_chain(&fallbacks, 150), vec![150]);
        assert_eq!(sequence_chain(&fallbacks, 5), vec![5, 6]);
    }
}

/// What a frame may spend uploading models, after one that took `frame_dt` seconds: a quarter of that, so that a
/// frame of 5 ms is not made one of 11 by it while a frame held to 60 a second still takes in as much as before.
fn upload_budget(frame_dt: f32) -> Duration {
    Duration::from_secs_f32((frame_dt * 0.25).max(0.0)).clamp(UPLOAD_BUDGET_LEAST, UPLOAD_BUDGET)
}

/// A figure's stand-in for picking: the box a metre wide and two high round its feet, `t` along `o + d·t` in 0..=1.
fn figure_hit(o: Vec3, d: Vec3) -> Option<f32> {
    let (min, max) = (Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5));
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for k in 0..3 {
        if d[k].abs() < 1e-9 {
            if o[k] < min[k] || o[k] > max[k] {
                return None;
            }
            continue;
        }
        let (a, b) = ((min[k] - o[k]) / d[k], (max[k] - o[k]) / d[k]);
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
        if t0 > t1 {
            return None;
        }
    }
    Some(t0)
}
