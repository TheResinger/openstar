//! The scripted cinematics in the world (`spec/rules/cinematics.md`): the server's messages (0x0210 to 0x0232) go to
//! [`openstar_rules::cinematic::Director`], which keeps their times, and what it has done is done here: the actors are
//! units ([`crate::entities`]), the effects are started by themselves ([`crate::cast_anim`]), and the camera is looked
//! through in place of the player's. [`draw`] puts the bars, the texts and the fades over the picture.
//!
//! `RUST_LOG=info,cinematics=debug` prints every message whole as it arrives, what is done of it and what is told to the
//! server; with `trace` also where the camera and the actors are each frame.
//!
//! **PROVISIONAL**, not built: the missiles (0x021B), the render passes of 0x0227 that `cinematic::pass` does not name, and the camera's keeping out of the
//! world (flag 2).
//!
//! [`openstar_rules::cinematic::Director`]: openstar_lua::openstar_rules::cinematic::Director

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;

use glam::{Mat3, Mat4, Quat, Vec3};
use openstar_lua::openstar_rules::cinematic::{
    self, Act, Actor, Camera, Change, Command, Director, Effect, Overlay, Pose, Track,
};
use openstar_lua::openstar_rules::spline::{Spline, Splines};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::font::TextStyle;
use openstar_lua::openstar_ui::render::draw_text;
use openstar_lua::openstar_ui::tree::TextFlags;
use openstar_lua::openstar_ui::{Color, DisplaySize, DrawList, Rect, UiResources};
use openstar_lua::Units;
use openstar_net::NetHandle;
use openstar_protocol::wire::{
    AnyMessage, CinematicCameraSplineReport, CinematicCameraUnitReport, CinematicCameraVectorReport, CinematicState,
    CinematicWhiteOutFinished,
};
use openstar_vfs::FileSystem;

use super::{WorldSession, WorldStage, OFFLINE_PLAYER};
use crate::backdrop::CameraPose;
use crate::scene::Scene;
use crate::units::{columns, table};

const VISUAL_EFFECT: &str = "ClientData://DB/VisualEffect.tbl";
const CINEMATIC_RACE: &str = "ClientData://DB/CinematicRace.tbl";
const LOCALIZED_TEXT: &str = "ClientData://DB/LocalizedText.tbl";
const GAME_FORMULA: &str = "ClientData://DB/GameFormula.tbl";

/// `VisualEffect.visualType` of one that plays a `SoundZoneKit` (`soundZoneKitId`) while it lasts.
const TYPE_MUSIC: u32 = 8;
/// `VisualEffect.visualType` of one that puts a sky (`WorldSky`, `data00`) over the world while it lasts.
const TYPE_SKY: u32 = 3;
/// How long the start waits for the actors' models, milliseconds. Ours: the client starts with what it has, as it loads
/// them from the moment they are made.
const ACTOR_WAIT: u64 = 15_000;
/// The field of view of a camera at an attachment point (`0x140b79eac`).
const POINT_FOV: f32 = 50.0 * std::f32::consts::PI / 180.0;
/// The middle of a unit the camera follows, above its feet at its own size (unit `+0x1230`). **PROVISIONAL**: the client
/// has its model's.
const UNIT_MIDDLE: f32 = 1.0;

/// What the cinematics read of the tables.
struct Tables {
    splines: Option<Arc<Splines>>,
    /// `VisualEffect` rows of [`TYPE_MUSIC`] and their kits.
    music: HashMap<u32, u32>,
    /// And those of [`TYPE_SKY`] and their skies.
    skies: HashMap<u32, u32>,
    /// `CinematicRace.tbl`'s models by cinematic, race and sex.
    rigs: HashMap<(u32, u32, u32), String>,
    /// `LocalizedText.soundEventId` where there is one.
    voices: HashMap<u32, u32>,
    relocation_ms: u32,
}

impl Tables {
    fn load(fs: &FileSystem) -> Tables {
        let started = std::time::Instant::now();
        let splines = crate::entities::read_splines(fs);
        let mut out = Tables {
            splines, music: HashMap::new(), skies: HashMap::new(), rigs: HashMap::new(), voices: HashMap::new(), relocation_ms: 0,
        };
        if let Some(t) = table(fs, VISUAL_EFFECT) {
            if let Some([id, kind, kit, sky]) = columns(&t, VISUAL_EFFECT, ["ID", "visualType", "soundZoneKitId", "data00"]) {
                let t = &t;
                let of = |wanted: u32| (0..t.row_count).filter(move |&r| t.u32(r, kind) == wanted);
                out.music = of(TYPE_MUSIC).map(|r| (t.u32(r, id), t.u32(r, kit))).collect();
                out.skies = of(TYPE_SKY).map(|r| (t.u32(r, id), t.f32(r, sky) as u32)).collect();
            }
        }
        if let Some(t) = table(fs, CINEMATIC_RACE) {
            let names = ["cinematicId", "raceId", "maleAssetPath", "femaleAssetPath"];
            if let Some([cinematic, race, male, female]) = columns(&t, CINEMATIC_RACE, names) {
                for (r, (sex, path)) in (0..t.row_count).flat_map(|r| [(r, (0, male)), (r, (1, female))]) {
                    out.rigs.insert((t.u32(r, cinematic), t.u32(r, race), sex), t.str(r, path));
                }
                out.rigs.retain(|_, path| !path.is_empty());
            }
        }
        if let Some(t) = table(fs, LOCALIZED_TEXT) {
            if let Some([id, sound]) = columns(&t, LOCALIZED_TEXT, ["ID", "soundEventId"]) {
                out.voices =
                    (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, sound))).filter(|&(_, sound)| sound != 0).collect();
            }
        }
        if let Some(formulas) = table(fs, GAME_FORMULA).and_then(|t| Formulas::from_tbl(&t).ok()) {
            out.relocation_ms = formulas.int(cinematic::RELOCATION_FORMULA, 0, 0);
        }
        log::debug!(target: "cinematics", "tables read in {:.1?}", started.elapsed());
        out
    }
}

/// What a cinematic sounds like, for [`crate::sound::Sound::play_cinematic`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicSound {
    /// Whether one is on, and whether a scripted camera is.
    pub on: bool,
    pub camera: bool,
    /// The `SoundZoneKit` of its music.
    pub kit: Option<u32>,
    /// The voices to be heard now by their `SoundEvent`, 0 to be silent.
    pub voices: Vec<u32>,
}

/// The cinematics of a world session.
pub(super) struct Cutscene {
    fs: Arc<FileSystem>,
    pub director: Director,
    tables: Option<Tables>,
    pending: Option<Receiver<Tables>>,
    splines: HashMap<u32, Option<Arc<Spline>>>,
    /// The actors to be there for the start, and those still to be made of them.
    awaited: Vec<Actor>,
    unmade: Vec<Actor>,
    waiting_since: Option<u64>,
    told_late: bool,
    /// What each effect was started as.
    effects: HashMap<u32, u32>,
    /// The music of the effects that have one, the newest last.
    music: Vec<(u32, u32)>,
    /// The skies of those that have one, too.
    skies: Vec<(u32, u32)>,
    voices: Vec<u32>,
    /// The size of the window, pixels.
    pub screen: (f32, f32),
    /// What the scripted camera sees this frame.
    pub view: Option<CameraPose>,
}

/// A message's command and its time, `None` for one that is not kept for a time.
fn command(m: &AnyMessage) -> Option<(u32, Command)> {
    let track = |subject: bool, track: Track| if subject { Command::Subject(track) } else { Command::Eye(track) };
    Some(match m {
        AnyMessage::CinematicLetterbox(m) => (m.delay_ms, Command::Letterbox { on: m.on, animate: m.animate }),
        AnyMessage::CinematicStoryPanelHide(m) => (m.delay_ms, Command::HideStoryPanel),
        AnyMessage::CinematicCamera(m) if m.flags & cinematic::camera::CREATE != 0 => {
            let exit = Change {
                kind: m.exit_type,
                out_ms: m.exit_duration_ms.into(),
                hold_ms: m.exit_pre_end_ms.into(),
                in_ms: m.exit_fade_ms.into(),
            };
            (m.delay_ms, Command::CreateCamera { flags: m.flags, exit })
        }
        AnyMessage::CinematicCamera(m) => (m.delay_ms, Command::ReleaseCamera),
        AnyMessage::CinematicCameraVector(m) => {
            let point = Track::Point { at: [m.x, m.y, m.z], velocity: [m.velocity_x, m.velocity_y, m.velocity_z] };
            (m.delay_ms, track(m.subject_track, point))
        }
        AnyMessage::CinematicCameraUnit(m) => (m.delay_ms, track(m.subject_track, Track::Unit(m.unit_id))),
        AnyMessage::CinematicCameraSpline(m) => {
            let path = Track::Spline {
                id: m.spline2_id, mode: m.spline_mode, scale: m.speed_scale, faces: m.use_spline_orientation,
            };
            (m.delay_ms, track(m.subject_track, path))
        }
        AnyMessage::CinematicCameraAttach(m) => {
            let at = Track::Model {
                unit: m.unit_id, attachment: m.attach_mode != 0, id: m.attachment_id, faces: m.use_orientation,
            };
            (m.delay_ms, Command::Eye(at))
        }
        AnyMessage::CinematicCameraTransition(m) => {
            let change = Change {
                kind: m.transition_type, out_ms: m.duration_ms.into(), hold_ms: m.pre_end_ms.into(), in_ms: m.fade_ms.into(),
            };
            (m.delay_ms, Command::Transition(change))
        }
        AnyMessage::CinematicFullScreenEffect(m) => (m.delay_ms, Command::ScreenEffect(m.full_screen_effect_id)),
        AnyMessage::CinematicFullScreenEffectEnd(m) => (m.delay_ms, Command::EndScreenEffect(m.full_screen_effect_id)),
        AnyMessage::CinematicVisualEffect(m) => {
            let effect = Effect {
                instance: m.instance_id,
                effect: m.visual_effect_id,
                unit: m.unit_id,
                at: [m.x, m.y, m.z],
                with_camera: m.remove_on_camera_end,
            };
            (m.delay_ms, Command::PlayEffect(effect))
        }
        AnyMessage::CinematicVisualEffectEnd(m) => (m.delay_ms, Command::EndEffect(m.instance_id)),
        AnyMessage::CinematicClientMissile(m) => {
            let missile = Command::Missile {
                instance: m.instance_id,
                from: m.source_unit_id,
                to: m.target_unit_id,
                missile: m.spell4_client_missile_id,
            };
            (m.delay_ms, missile)
        }
        AnyMessage::CinematicClientMissileEnd(m) => (m.delay_ms, Command::EndMissile(m.instance_id)),
        AnyMessage::CinematicActor(m) => {
            let actor = Actor {
                id: m.actor_unit_id,
                creature: m.creature2_id,
                flags: m.actor_flags,
                mode: m.actor_mode,
                at: [m.x, m.y, m.z],
                prop: (m.world_prop_guid, m.world_prop_id),
            };
            (m.delay_ms, Command::Actor(actor))
        }
        AnyMessage::CinematicActorDestroy(m) => (m.delay_ms, Command::RemoveActor(m.actor_unit_id)),
        AnyMessage::CinematicActorAngle(m) => (m.delay_ms, Command::Turn { unit: m.unit_id, yaw: m.yaw_rad }),
        AnyMessage::CinematicActorSpline(m) => {
            let follow = Command::Follow {
                unit: m.unit_id, spline: m.spline2_id, mode: m.spline_mode, speed: m.speed, faces: m.align_to_tangent,
            };
            (m.delay_ms, follow)
        }
        AnyMessage::CinematicActorMode(m) => (m.delay_ms, Command::Mode { unit: m.unit_id, mode: m.unit_mode }),
        AnyMessage::CinematicGameCameraAngles(m) => (m.delay_ms, Command::GameCamera { yaw: m.yaw_rad, pitch: m.pitch_rad }),
        AnyMessage::CinematicActorVisibility(m) => {
            (m.delay_ms, Command::Visibility { unit: m.unit_id, hide: m.hide, players_only: m.players_only })
        }
        AnyMessage::CinematicAudioListener(m) => (m.delay_ms, Command::Anchor([m.x, m.y, m.z])),
        AnyMessage::CinematicActorAttach(m) => {
            let attach = Command::Attach { unit: m.actor_unit_id, parent: m.parent_unit_id, attachment: m.attachment_id };
            (m.delay_ms, attach)
        }
        AnyMessage::CinematicActorDetach(m) => (m.delay_ms, Command::Detach { unit: m.actor_unit_id }),
        AnyMessage::CinematicAmbientEffects(m) => (m.delay_ms, Command::AmbientEffects(m.allow_ambient_effects)),
        AnyMessage::CinematicText(m) => (m.delay_ms, Command::Text { id: m.text_id, force: m.force }),
        AnyMessage::CinematicWorldInput(m) => (m.delay_ms, Command::AllowInput(m.allow_input)),
        AnyMessage::CinematicTimelineOffset(m) => (m.delay_ms, Command::Rebase),
        AnyMessage::CinematicScene(m) => (m.delay_ms, Command::RenderPasses(m.render_enable_mask)),
        _ => return None,
    })
}

/// Take a message to `director`; whether it was one of a cinematic's. `relocation_ms` is `GameFormula` 561's.
pub fn direct(director: &mut Director, m: &AnyMessage, relocation_ms: u32, now: u64) -> bool {
    match m {
        AnyMessage::CinematicBegin(m) => {
            director.begin(m.flags, m.skip_mode, m.duration_ms, m.cinematic_id.into(), now);
        }
        AnyMessage::CinematicHold(m) => {
            director.hold(m.fade_type, m.fade_out_ms.into(), m.hold_ms.into(), m.fade_in_ms.into());
        }
        AnyMessage::CinematicStart(_) => director.set_ready(),
        AnyMessage::CinematicExitRelease(_) => director.release(now),
        AnyMessage::CinematicEndNow(_) => director.relocate(relocation_ms, now),
        AnyMessage::CinematicImmediateAngles(m) => {
            director.relocated(m.apply_angles.then_some((m.yaw_rad, m.pitch_rad)), relocation_ms, now);
        }
        m => match command(m) {
            Some((at, command)) => director.queue(at, command, now),
            None => return false,
        },
    }
    true
}

/// Tell the server what `act` is about, if it is for the server; whether it was. `speed` gives a path's in metres a second.
pub fn tell(net: Option<&NetHandle>, act: &Act, speed: impl FnOnce(u32) -> f32) -> bool {
    macro_rules! send {
        ($m:expr) => {{
            let m = $m;
            log::debug!(target: "cinematics", "-> {m:?}");
            if let Some(net) = net {
                net.send(&m);
            }
        }};
    }
    match *act {
        Act::State { state, flag } => send!(CinematicState { state, flag }),
        Act::Covered => send!(CinematicWhiteOutFinished {}),
        Act::Report(Track::Point { at: [x, y, z], velocity: [velocity_x, velocity_y, velocity_z] }) => {
            send!(CinematicCameraVectorReport { x, y, z, velocity_x, velocity_y, velocity_z })
        }
        Act::Report(Track::Unit(unit_id)) => send!(CinematicCameraUnitReport { unit_id }),
        Act::Report(Track::Spline { id, mode, scale, .. }) => send!(CinematicCameraSplineReport {
            spline2_id: id,
            spline_mode: mode,
            effective_speed: speed(id) * scale,
        }),
        Act::Report(Track::Model { .. }) => {}
        _ => return false,
    }
    true
}

impl Cutscene {
    pub fn new(fs: Arc<FileSystem>) -> Cutscene {
        Cutscene {
            fs,
            director: Director::default(),
            tables: None,
            pending: None,
            splines: HashMap::new(),
            awaited: Vec::new(),
            unmade: Vec::new(),
            waiting_since: None,
            told_late: false,
            effects: HashMap::new(),
            music: Vec::new(),
            skies: Vec::new(),
            voices: Vec::new(),
            screen: (0.0, 0.0),
            view: None,
        }
    }

    /// Forget it all: another world.
    pub fn clear(&mut self) {
        let screen = self.screen;
        let (tables, pending) = (self.tables.take(), self.pending.take());
        *self = Cutscene { tables, pending, screen, ..Cutscene::new(self.fs.clone()) };
    }

    pub fn on_message(&mut self, m: &AnyMessage, now: u64) {
        let relocation_ms = self.tables.as_ref().map_or(1000, |t| t.relocation_ms);
        if direct(&mut self.director, m, relocation_ms, now) && self.tables.is_none() && self.pending.is_none() {
            // Read once the first one comes.
            let (tx, rx) = mpsc::channel();
            let fs = self.fs.clone();
            let read = move || drop(tx.send(Tables::load(&fs)));
            match std::thread::Builder::new().name("cinematics".into()).spawn(read) {
                Ok(_) => self.pending = Some(rx),
                Err(e) => log::warn!("cinematics: cannot read the tables: {e}"),
            }
        }
    }

    /// The sky over the world's own, `None` without one.
    pub fn sky(&self) -> Option<u32> {
        self.skies.last().map(|s| s.1)
    }

    fn poll(&mut self) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(tables) => (self.tables, self.pending) = (Some(tables), None),
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    fn spline(&mut self, id: u32) -> Option<Arc<Spline>> {
        let tables = self.tables.as_ref()?;
        let read = || {
            let spline = tables.splines.as_ref().and_then(|s| s.get(id));
            if spline.is_none() {
                log::warn!("cinematic: no path {id}");
            }
            spline.map(Arc::new)
        };
        self.splines.entry(id).or_insert_with(read).clone()
    }

    /// What it sounds like now, the voices once.
    pub fn take_sound(&mut self) -> CinematicSound {
        let (on, camera) = self.director.sounds();
        CinematicSound { on, camera, kit: self.music.last().map(|m| m.1), voices: std::mem::take(&mut self.voices) }
    }

    /// The scripted camera's view (`FUN_1405d49d0`, `FUN_1405d5190`), `None` with none. `game` is the game's own, and
    /// `unit`, `point` and `lens` give
    /// where a unit's middle, its attachment point and its model's camera are, the last with its field of view.
    fn look(
        &mut self,
        game: Pose,
        now: u64,
        unit: impl Fn(u32) -> Option<Vec3>,
        point: impl Fn(u32, u16) -> Option<Mat4>,
        lens: impl Fn(u32, u16) -> Option<(Mat4, Option<f32>)>,
    ) -> Option<Pose> {
        let camera = *self.director.camera()?;
        let to = if camera.returns() && !camera.shows { game } else { self.track_view(&camera, game, now, unit, point, lens) };
        let Some((from, ..)) = camera.blend else { return Some(to) };
        Some(between(&from, &to, camera.moved(now)))
    }

    fn track_view(
        &mut self,
        camera: &Camera,
        game: Pose,
        now: u64,
        unit: impl Fn(u32) -> Option<Vec3>,
        point: impl Fn(u32, u16) -> Option<Mat4>,
        lens: impl Fn(u32, u16) -> Option<(Mat4, Option<f32>)>,
    ) -> Pose {
        let seconds = now.saturating_sub(camera.since) as f32 * 0.001;
        let moved = |at: [f32; 3], velocity: [f32; 3]| Vec3::from_array(at) + Vec3::from_array(velocity) * seconds;
        let mut fov_y = game.fov_y;
        let mut along = |id: u32, mode: u32, scale: f32| Some(self.spline(id)?).map(|s| s.at(seconds * s.rate() * scale, mode));
        // The way it looks with no subject to look at, and its up.
        let mut own = None;
        let eye = match camera.eye {
            Track::Point { at, velocity } => Some(moved(at, velocity)),
            Track::Unit(id) => unit(id),
            Track::Spline { id, mode, scale, faces } => along(id, mode, scale).map(|s| {
                if s.fov_y > 0.0 {
                    fov_y = s.fov_y;
                }
                own = faces.then(|| {
                    let turn = Quat::from_array(s.facing);
                    (turn * Vec3::NEG_Z, turn * Vec3::Y)
                });
                Vec3::from_array(s.position)
            }),
            Track::Model { unit, attachment: true, id, faces } => point(unit, id as u16).map(|m| {
                fov_y = POINT_FOV;
                own = faces.then(|| (-m.z_axis.truncate().normalize_or_zero(), m.y_axis.truncate().normalize_or_zero()));
                m.w_axis.truncate()
            }),
            Track::Model { unit, id, .. } => lens(unit, id as u16).map(|(m, fov)| {
                fov_y = fov.unwrap_or(game.fov_y);
                let faces = matches!(camera.eye, Track::Model { faces: true, .. });
                own = faces.then(|| (-m.z_axis.truncate().normalize_or_zero(), m.y_axis.truncate().normalize_or_zero()));
                m.w_axis.truncate()
            }),
        };
        let subject = match camera.subject {
            Track::Point { at, velocity } => Some(moved(at, velocity)),
            Track::Unit(id) => unit(id),
            Track::Spline { id, mode, scale, .. } => along(id, mode, scale).map(|s| Vec3::from_array(s.position)),
            Track::Model { .. } => None,
        };
        // What is not there leaves it as it was.
        let eye = eye.unwrap_or(Vec3::from_array(camera.shown.eye));
        let (forward, up) = own.unwrap_or_else(|| {
            let ahead = subject.and_then(|s| (s - eye).try_normalize());
            (ahead.unwrap_or(Vec3::from_array(camera.shown.forward)), Vec3::Y)
        });
        Pose { eye: eye.to_array(), forward: forward.to_array(), up: up.to_array(), fov_y }
    }
}

/// The view `part` of the way from one to another: the turn is the shortest.
fn between(from: &Pose, to: &Pose, part: f32) -> Pose {
    let turn = |p: &Pose| {
        let back = -Vec3::from_array(p.forward);
        let right = Vec3::from_array(p.up).cross(back).try_normalize().unwrap_or(Vec3::X);
        Quat::from_mat3(&Mat3::from_cols(right, back.cross(right), back))
    };
    let turned = turn(from).slerp(turn(to), part);
    Pose {
        eye: Vec3::from_array(from.eye).lerp(Vec3::from_array(to.eye), part).to_array(),
        forward: (turned * Vec3::NEG_Z).to_array(),
        up: (turned * Vec3::Y).to_array(),
        fov_y: from.fov_y + (to.fov_y - from.fov_y) * part,
    }
}

impl From<CameraPose> for Pose {
    fn from(p: CameraPose) -> Pose {
        Pose { eye: p.eye.to_array(), forward: p.forward.to_array(), up: p.up.to_array(), fov_y: p.fov_y }
    }
}

impl WorldSession {
    /// The cinematics' clock, milliseconds.
    pub(super) fn cinematic_now(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    /// The size of the window the world is seen in, pixels.
    pub fn set_screen_size(&mut self, size: (u32, u32)) {
        self.cutscene.screen = (size.0 as f32, size.1 as f32);
    }

    /// Go on with the cinematic, if there is one. `world_ready`: the world around is loaded.
    pub(super) fn tick_cinematic(
        &mut self, world_ready: bool, scene: &mut Scene, net: Option<&NetHandle>, units: Option<&Units>,
    ) {
        let now = self.cinematic_now();
        self.cutscene.poll();
        self.make_actors();
        let cutscene = &mut self.cutscene;
        let ready = cutscene.tables.is_some()
            && cutscene.unmade.is_empty()
            && cutscene.awaited.iter().all(|a| scene.unit_there(a.id))
            && self.casts.has_tables();
        let waited = *cutscene.waiting_since.get_or_insert(now);
        if !(world_ready && cutscene.director.is_waiting()) {
            cutscene.waiting_since = None;
            cutscene.told_late = false;
        }
        let late = now.saturating_sub(waited) > ACTOR_WAIT;
        if late && !ready && cutscene.director.is_waiting() && !std::mem::replace(&mut cutscene.told_late, true) {
            let missing: Vec<u32> = cutscene.awaited.iter().map(|a| a.id).filter(|&id| !scene.unit_there(id)).collect();
            log::warn!("cinematic: it starts without some of its actors: {missing:x?}, {} not made", cutscene.unmade.len());
        }
        cutscene.director.set_game_view(self.camera.pose().into());
        cutscene.director.tick(world_ready, ready || late, now);
        self.do_acts(net, units);
        // The view, with the actors where they were last posed.
        let (entities, position, player) = (&self.entities, self.position, self.unit);
        let unit = |id: u32| {
            let at = if Some(id) == player { Some(position) } else { entities.place(id).map(|p| p.0) };
            at.map(|at| at + Vec3::Y * UNIT_MIDDLE * entities.size(id).unwrap_or(1.0))
        };
        let point = |unit, id| scene.unit_attachment(unit, player, id, (0, 0));
        let view = self.cutscene.look(self.camera.pose().into(), now, unit, point, |unit, id| scene.unit_camera(unit, id));
        if let Some(view) = view {
            self.cutscene.director.set_shown(view);
        }
        if let Some(v) = view.filter(|_| log::log_enabled!(target: "cinematics", log::Level::Trace)) {
            let actors: Vec<_> = self.cutscene.awaited.iter().filter_map(|a| Some((a.id, scene.unit_place(a.id)?))).collect();
            log::trace!(target: "cinematics", "seen from {:?} along {:?}, actors {actors:.1?}", v.eye, v.forward);
        }
        let widening = self.cutscene.director.widening(self.cutscene.screen, now);
        self.cutscene.view = view.map(|v| CameraPose {
            eye: Vec3::from_array(v.eye),
            forward: Vec3::from_array(v.forward),
            up: Vec3::from_array(v.up),
            fov_y: 2.0 * ((v.fov_y * 0.5).tan() * widening).atan(),
        });
    }

    /// Make the actors to come, so that their models are there in time.
    fn make_actors(&mut self) {
        let Some(tables) = &self.cutscene.tables else { return };
        let (cinematic, entities) = (self.cutscene.director.cinematic, &mut self.entities);
        let mut made = Vec::new();
        self.cutscene.unmade.retain(|a| {
            let done = entities.place_actor(a, cinematic, &tables.rigs);
            if done {
                made.push(*a);
            }
            !done
        });
        for actor in made.iter().filter(|a| a.mode != 3) {
            self.stand_actor(actor);
        }
    }

    /// Stand an actor that does not fly on the ground (`FUN_1405cb6b0`). **PROVISIONAL**: on the terrain alone, not on the
    /// props or, for one that swims or hovers, the water.
    fn stand_actor(&mut self, actor: &Actor) {
        if let Some(y) = self.height_at(actor.at[0], actor.at[2]) {
            self.entities.move_actor(actor.id, Vec3::new(actor.at[0], y, actor.at[2]));
        }
    }

    fn do_acts(&mut self, net: Option<&NetHandle>, units: Option<&Units>) {
        let player = self.unit.or(self.offline.then_some(OFFLINE_PLAYER));
        for act in self.cutscene.director.take_acts() {
            let cutscene = &mut self.cutscene;
            if tell(net, &act, |id| cutscene.spline(id).map_or(0.0, |s| s.speed())) {
                continue;
            }
            log::debug!(target: "cinematics", "{act:?}");
            match act {
                Act::Notify => {
                    if let Some(units) = units {
                        units.notify_cinematic();
                    }
                }
                Act::HideStoryPanel => {
                    if let Some(units) = units {
                        units.hide_story_panel();
                    }
                }
                Act::ScreenEffect { id, on } => self.screen_fx.set(id, on),
                Act::PlayEffect(e) => self.start_effect(&e, player, units),
                Act::EndEffect(instance) => {
                    cutscene.music.retain(|m| m.0 != instance);
                    cutscene.skies.retain(|s| s.0 != instance);
                    if let Some(key) = cutscene.effects.remove(&instance) {
                        self.casts.end_effect(key);
                    }
                }
                Act::Missile { missile, .. } => log::warn!("cinematic: missile {missile} is not built"),
                Act::EndMissile(_) => {}
                Act::Prepare(actor) => {
                    cutscene.awaited.push(actor);
                    cutscene.unmade.push(actor);
                }
                Act::Actor(actor) => self.entities.show_actor(actor.id, true),
                Act::RemoveActor(id) => {
                    cutscene.awaited.retain(|a| a.id != id);
                    cutscene.unmade.retain(|a| a.id != id);
                    self.entities.take_away(id);
                }
                Act::ShowActor { unit, show } => self.entities.show_actor(unit, show),
                Act::Turn { unit, yaw } => self.entities.turn_actor(unit, yaw),
                Act::Follow { unit, spline, mode, speed, faces } => {
                    if let Some(path) = cutscene.spline(spline) {
                        self.entities.send_actor(unit, path, mode, speed, faces);
                    }
                }
                Act::Mode { unit, mode } => self.entities.set_actor_mode(unit, mode),
                Act::GameCamera { yaw, pitch } => self.camera.look_along(yaw, pitch),
                Act::Attach { unit, parent, attachment } => {
                    let to = (parent != 0).then_some((parent, attachment as u16));
                    self.entities.attach_actor(unit, to);
                }
                Act::Detach { unit } => self.entities.attach_actor(unit, None),
                Act::Speak(text) => {
                    let voice = cutscene.tables.as_ref().and_then(|t| t.voices.get(&text)).copied();
                    cutscene.voices.push(voice.unwrap_or(0));
                }
                Act::StopSpeaking => cutscene.voices.push(0),
                Act::State { .. } | Act::Report(_) | Act::Covered => {}
            }
        }
    }

    /// `FUN_1405ce970`.
    fn start_effect(&mut self, e: &Effect, player: Option<u32>, units: Option<&Units>) {
        let cutscene = &mut self.cutscene;
        if let Some(&kit) = cutscene.tables.as_ref().and_then(|t| t.music.get(&e.effect)) {
            cutscene.music.push((e.instance, kit));
            return;
        }
        if let Some(&sky) = cutscene.tables.as_ref().and_then(|t| t.skies.get(&e.effect)) {
            cutscene.skies.push((e.instance, sky));
            return;
        }
        let key = if e.unit == 0 {
            self.casts.start_effect_at(Vec3::from_array(e.at), e.effect)
        } else {
            let stage = WorldStage {
                entities: &self.entities,
                player,
                place: (self.position, self.yaw),
                mode: self.swimming.mode(),
                state: self.dash.state,
                fallbacks: &self.fallbacks,
                areas: &self.areas,
                units,
                scene: None,
            };
            let passes = |id: u32| units.is_some_and(|u| u.check_prerequisite(e.unit, id) == Some(true));
            self.casts.start_effect_if(e.unit, e.effect, &stage, passes)
        };
        cutscene.effects.insert(e.instance, key);
    }

    /// Where the world is kept loaded around: the player, or what a scripted camera is there for.
    pub(super) fn interest(&self) -> Vec3 {
        let Some(camera) = self.cutscene.director.camera().filter(|c| c.shows) else { return self.position };
        let eye = self.cutscene.view.map_or(self.position, |v| v.eye);
        camera.anchor.map_or(eye, Vec3::from_array)
    }

    /// Whether the player's keys do nothing.
    pub fn is_locked(&self) -> bool {
        self.cutscene.director.is_locked(self.cinematic_now())
    }

    /// Escape, which a cinematic hears first; whether it was for it.
    pub fn escape_cinematic(&mut self, down: bool) -> bool {
        if !down {
            return self.is_locked();
        }
        let now = self.cinematic_now();
        self.cutscene.director.escape(now)
    }

    /// The player asked to see the cinematic they were asked about (`Cinematics_Play`).
    pub fn accept_cinematic(&mut self) {
        self.cutscene.director.accept();
    }

    /// `GameLib.UIStartCinematics` and `UIExitCinematics`, `WhiteOutFadeIn` and `WhiteOutFadeOut`.
    pub fn set_bars(&mut self, on: bool) {
        let now = self.cinematic_now();
        self.cutscene.director.set_bars(on, cinematic::SLIDE_MS, now);
    }

    pub fn white_out(&mut self, on: bool) {
        let now = self.cinematic_now();
        if on {
            self.cutscene.director.cover_with([1.0; 3], cinematic::FADE_MS, now);
        } else {
            self.cutscene.director.uncover(cinematic::FADE_MS, now);
        }
    }

    pub fn take_cinematic_sound(&mut self) -> CinematicSound {
        self.cutscene.take_sound()
    }

    /// What is over the picture this frame.
    pub fn overlay(&self) -> Overlay {
        self.cutscene.director.overlay(self.cutscene.screen, self.cinematic_now())
    }
}

/// The interface under what a cinematic puts over the picture (`FUN_1403e9aa0`, `FUN_1403ea100`): the cover, the bars, the
/// text at the bottom and what Escape does at the top right. `text` gives a `LocalizedText`. **PROVISIONAL**: that the texts
/// are scaled with the interface.
pub fn draw(
    interface: DrawList, o: &Overlay, display: &DisplaySize, text: impl Fn(u32) -> String, res: &mut UiResources,
) -> DrawList {
    let (width, height) = (display.width, display.height);
    let mut list = interface;
    list.set_scale(display.scale);
    for quad in &mut list.quads {
        quad.color[3] *= o.interface;
    }
    list.new_layer();
    let screen = Rect::new(0.0, 0.0, width, height);
    if let Some(color) = o.cover {
        list.fill(screen, color, &screen);
    }
    // Worked out in the window's pixels.
    let (top, side) = display.to_ui(o.bars);
    let black = [0.0, 0.0, 0.0, o.bars_alpha];
    for bar in [
        Rect::new(0.0, 0.0, width, top),
        Rect::new(0.0, height - top, width, height),
        Rect::new(0.0, 0.0, side, height),
        Rect::new(width - side, 0.0, width, height),
    ] {
        if bar.right > bar.left && bar.bottom > bar.top {
            list.fill(bar, black, &screen);
        }
    }
    let mut write = |text: &str, rect: Rect, flags: TextFlags| {
        let font = res.fonts.table.resolve(cinematic::FONT);
        let style = TextStyle { font, color: Color::WHITE };
        draw_text(res, &[(text, &style)], rect, flags, 1.0, &screen, &mut list);
    };
    if let Some((id, _)) = o.text {
        let flags = TextFlags { center: true, bottom: true, wordbreak: true, ..TextFlags::default() };
        write(&text(id), Rect::new(0.0, 0.0, width, height - 10.0), flags);
    }
    if o.skips {
        let flags = TextFlags { right: true, wordbreak: true, ..TextFlags::default() };
        write(&text(cinematic::SKIP_TEXT), Rect::new(10.0, 10.0, width - 10.0, height - 10.0), flags);
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_protocol::wire::{CinematicAudioListener, CinematicBegin, CinematicCamera, CinematicStart};

    #[test]
    fn the_servers_messages_are_a_timeline() {
        let mut d = Director::default();
        let begin = CinematicBegin { flags: 7, skip_mode: 2, duration_ms: 15333, cinematic_id: 35 };
        let camera = CinematicCamera {
            delay_ms: 0, flags: 1, exit_type: 2, exit_duration_ms: 1000, exit_pre_end_ms: 0, exit_fade_ms: 1500,
        };
        let anchor = CinematicAudioListener { delay_ms: 0, x: 1.0, y: 2.0, z: 3.0 };
        for m in [
            AnyMessage::CinematicBegin(begin),
            AnyMessage::CinematicCamera(camera),
            AnyMessage::CinematicAudioListener(anchor),
            AnyMessage::CinematicStart(CinematicStart {}),
        ] {
            assert!(direct(&mut d, &m, 1000, 0));
        }
        d.tick(true, true, 0);
        assert_eq!(d.camera().unwrap().anchor, Some([1.0, 2.0, 3.0]));
        // What clears the stage for it is the client's own.
        let told: Vec<Act> = d.take_acts().into_iter().filter(|a| tell(None, a, |_| 0.0)).collect();
        let [Act::State { state: 0, .. }, Act::State { state: 2, .. }, last] = &told[..] else { panic!("{told:?}") };
        let place = Track::Point { at: [1.0, 2.0, 3.0], velocity: [0.0; 3] };
        assert_eq!(*last, Act::Report(place));
    }

    #[test]
    fn a_view_turns_the_short_way_to_the_next() {
        let pose = |yaw: f32| Pose {
            eye: [yaw, 0.0, 0.0], forward: [-yaw.sin(), 0.0, -yaw.cos()], up: [0.0, 1.0, 0.0], fov_y: 1.0 + yaw,
        };
        let half = between(&pose(0.0), &pose(1.0), 0.5);
        for (a, b) in [(half.forward, pose(0.5).forward), (half.up, [0.0, 1.0, 0.0]), (half.eye, [0.5, 0.0, 0.0])] {
            assert!(Vec3::from_array(a).distance(Vec3::from_array(b)) < 1e-5);
        }
        assert!((half.fov_y - 1.5).abs() < 1e-6);
    }
}
