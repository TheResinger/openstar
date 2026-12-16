//! The windowed client in the world: after `ServerChangeWorld` it streams
//! the world's tiles around the player ([`crate::world::Streamer`]), shows
//! the world's loading screen until the ground and its props are up and the
//! server has said `ServerPlayerEnteredWorld`, then lets the player walk with
//! the keyboard and look around with the mouse, telling the server where we
//! are as the headless client does (`headless.rs`).
//!
//! What is real and what is not:
//! - World.tbl, the tiles, the props and the cell's sky are the client's data.
//! - The movement messages are the headless client's, verified against the
//!   test server (WORLD_LOADING.md).
//! - The player is drawn as its costume, the one character select showed,
//!   playing the `ModelSequence.tbl` sequence for how it moves (stand, run,
//!   walk backwards, strafe; see [`Motion`]).
//! - It collides as the client's mover does ([`crate::collision`]): the
//!   terrain's triangles and the props' collision meshes, with a swept
//!   ellipsoid that slides, steps and falls. Its box, gravity and the
//!   walkable slope are **PROVISIONAL**.
//! - Controls and camera are our own (**PROVISIONAL**, not the client's):
//!   W/S/A/D or the arrows walk relative to the camera, a mouse drag turns the
//!   camera and the wheel zooms.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use glam::Vec3;
use openstar_lua::openstar_ui::draw::{DrawList, Quad, TexRef};
use openstar_lua::openstar_ui::geom::Rect;
use openstar_net::{NetEvent, NetHandle, Status};
use openstar_protocol::commands::{last_position, set_position, set_rotation};
use openstar_protocol::wire::ClientUnitCommands;
use openstar_vfs::area::{self, Area};

use crate::collision::{Body, CollisionWorld, Mover, WorldTriangles};
use crate::entities::{self, Entities};
use openstar_vfs::tbl::Tbl;
use openstar_vfs::FileSystem;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

use crate::backdrop::CameraPose;
use crate::renderer::GfxContext;
use crate::world::{self, Loaded, LoadedModel, Streamer, TileId, WorldDef};

/// Walking speed, the headless client's (one the test server accepts).
const WALK_SPEED: f32 = 7.0;
/// Movement send interval until `ServerInstanceSettings` gives one.
/// The player's collision box: half its width and its height.
/// **PROVISIONAL**: the box the client gives the mover for the player
/// (`FUN_1407b6330` reads it at +0x20 / +0x30) is not traced.
const PLAYER_HALF_WIDTH: f32 = 0.4;
const PLAYER_HEIGHT: f32 = 1.8;
const DEFAULT_INTERVAL: Duration = Duration::from_millis(125);
/// The camera's vertical field of view. **PROVISIONAL**: not traced.
const FOV_Y_DEG: f32 = 60.0;
/// The point the camera orbits, above the player's feet.
const EYE_HEIGHT: f32 = 1.8;
/// Time per frame spent uploading prop models once the world is shown; the
/// loading screen allows more.
const UPLOAD_BUDGET: Duration = Duration::from_millis(6);
const LOADING_UPLOAD_BUDGET: Duration = Duration::from_millis(60);
/// The loading screen gives up waiting for the props after this long.
const LOADING_TIMEOUT: Duration = Duration::from_secs(90);

/// `ModelSequence.tbl` ids of the player's movement sequences. Every playable
/// body carries 150, 152 and 154 as loops (`costume::tests::body_sequences`).
const SEQ_STAND: u16 = 150; // Default_Stand
const SEQ_RUN: u16 = 152; // Default_Run
const SEQ_WALK_BACKWARDS: u16 = 154; // Default_WalkBackwards
const SEQ_STRAFE_LEFT: u16 = 7544; // Default_StrafeLeft
const SEQ_STRAFE_RIGHT: u16 = 7545; // Default_StrafeRight
/// Played once when the figure starts running from standing, before the
/// run (movement state 0x25 in `FUN_14046cdc0`, sequence picked by
/// `FUN_14046ecc0`). Models without it fall back to the run itself.
const SEQ_RUN_START: u16 = 1589; // Default_Run_Start
/// `GameFormula.tbl` row whose `dataint0` is the blend (ms) back to
/// Default_Stand (`FUN_14046cdc0`, stand state 0x28; 250 in the data).
const FORMULA_STAND_BLEND: u32 = 270;

/// What the player's figure is doing, which picks its sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Motion {
    Stand,
    Run,
    Backward,
    StrafeLeft,
    StrafeRight,
}

impl Motion {
    fn sequence(self) -> u16 {
        match self {
            Motion::Stand => SEQ_STAND,
            Motion::Run => SEQ_RUN,
            Motion::Backward => SEQ_WALK_BACKWARDS,
            Motion::StrafeLeft => SEQ_STRAFE_LEFT,
            Motion::StrafeRight => SEQ_STRAFE_RIGHT,
        }
    }
}

/// `ModelSequence.tbl` `FallBackID` by ID: the sequence a model plays when it
/// lacks one (0 = none).
fn sequence_fallbacks(fs: &FileSystem) -> HashMap<u16, u16> {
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
fn sequence_chain(fallbacks: &HashMap<u16, u16>, id: u16) -> Vec<u16> {
    let mut chain = vec![id];
    while let Some(&next) = fallbacks.get(chain.last().unwrap()) {
        if chain.contains(&next) {
            break;
        }
        chain.push(next);
    }
    chain
}

/// A world being played.
pub struct WorldSession {
    pub def: WorldDef,
    fs: Arc<FileSystem>,
    streamer: Streamer,
    /// Loaded tiles, for heights and skies.
    areas: HashMap<TileId, Arc<Area>>,
    /// The props' collision meshes placed around the player.
    collision: CollisionWorld,
    /// The player's shape and its state between moves.
    mover: Mover,
    body: Body,
    /// Models read and waiting for their upload, and how many were uploaded.
    models: VecDeque<LoadedModel>,
    models_uploaded: usize,
    /// Humanoid units' assembled figures waiting for upload, by appearance key.
    figures: VecDeque<(String, crate::costume::Costume)>,
    /// The tiles that must arrive before the loading screen goes.
    spawn_tiles: Vec<TileId>,
    loading: bool,
    loading_since: Instant,
    /// `ServerPlayerEnteredWorld` arrived (or there is no server).
    server_ready: bool,
    /// The loading screen texture (UI path) and its size.
    loading_screen: Option<(Arc<str>, f32, f32)>,

    position: Vec3,
    yaw: f32,
    cam_yaw: f32,
    cam_pitch: f32,
    cam_distance: f32,
    keys: HashSet<KeyCode>,
    dragging: bool,
    cursor: Option<(f64, f64)>,

    unit: Option<u32>,
    control: bool,
    interval: Duration,
    started: Instant,
    last_send: Instant,
    /// What the server last heard from us.
    sent: Option<(Vec3, f32)>,
    last_tick: Instant,
    /// The figure's movement and the sequences it can fall back on.
    motion: Motion,
    fallbacks: HashMap<u16, u16>,
    /// `ModelSequenceTransition.tbl`, see [`sequence_transitions`].
    transitions: HashMap<(u16, u16), u16>,
    /// The blend (ms) back to standing, from `GameFormula.tbl`.
    stand_blend_ms: Option<f32>,
    /// Whether the figure has strafe sequences (learned on the first
    /// strafe); without them it turns and runs sideways.
    can_strafe: Option<bool>,
    /// The other units the server registers, drawn with their creature models.
    entities: Entities,
}

impl WorldSession {
    /// Start loading `def` with the player at `position` facing `yaw`.
    /// `offline`: no server to wait for (`OPENSTAR_WORLD`).
    pub fn new(fs: Arc<FileSystem>, def: WorldDef, position: [f32; 3], yaw: f32, offline: bool) -> WorldSession {
        let position = Vec3::from_array(position);
        let streamer = Streamer::new(fs.clone(), def.asset_path.clone());
        let loading_screen = loading_screen(&fs, def.loading_screen());
        let fs_for_tables = fs.clone();
        let now = Instant::now();
        // `OPENSTAR_WORLD_CAMERA=<distance> <pitch radians> [<yaw radians>]`
        // sets the starting camera orbit, for captures (the yaw turns the
        // camera from behind the player).
        let orbit: Vec<f32> = std::env::var("OPENSTAR_WORLD_CAMERA")
            .unwrap_or_default()
            .split([' ', ','])
            .filter_map(|s| s.parse().ok())
            .collect();
        WorldSession {
            spawn_tiles: world::tiles_within(position.x, position.z, world::LOAD_RADIUS),
            def,
            fs,
            streamer,
            areas: HashMap::new(),
            collision: CollisionWorld::default(),
            mover: Mover::new(PLAYER_HALF_WIDTH, PLAYER_HEIGHT),
            body: Body { position, fall_speed: 0.0, grounded: true },
            models: VecDeque::new(),
            models_uploaded: 0,
            figures: VecDeque::new(),
            loading: true,
            loading_since: now,
            server_ready: offline,
            loading_screen,
            position,
            yaw,
            cam_yaw: yaw + orbit.get(2).copied().unwrap_or(0.0),
            cam_pitch: orbit.get(1).copied().unwrap_or(0.3),
            cam_distance: orbit.first().copied().unwrap_or(8.0),
            // `OPENSTAR_WORLD_HOLD=<keys>` (some of w, a, s, d) holds those keys
            // from the start, to capture the figure moving.
            keys: std::env::var("OPENSTAR_WORLD_HOLD")
                .unwrap_or_default()
                .chars()
                .filter_map(|c| match c.to_ascii_lowercase() {
                    'w' => Some(KeyCode::KeyW),
                    'a' => Some(KeyCode::KeyA),
                    's' => Some(KeyCode::KeyS),
                    'd' => Some(KeyCode::KeyD),
                    _ => None,
                })
                .collect(),
            dragging: false,
            cursor: None,
            unit: None,
            control: false,
            interval: DEFAULT_INTERVAL,
            started: now,
            last_send: now,
            sent: Some((position, yaw)),
            last_tick: now,
            motion: Motion::Stand,
            fallbacks: sequence_fallbacks(&fs_for_tables),
            transitions: sequence_transitions(&fs_for_tables),
            stand_blend_ms: stand_blend_ms(&fs_for_tables),
            can_strafe: None,
            entities: Entities::new(fs_for_tables),
        }
    }

    pub fn is_loading(&self) -> bool {
        self.loading
    }

    /// Where the player stands.
    pub fn position(&self) -> [f32; 3] {
        self.position.to_array()
    }

    /// This frame's camera: behind the player, orbiting the eye point.
    pub fn camera(&self) -> CameraPose {
        let target = self.position + Vec3::Y * EYE_HEIGHT;
        let (sy, cy) = self.cam_yaw.sin_cos();
        let (sp, cp) = self.cam_pitch.sin_cos();
        // Yaw 0 faces −z (`headless::forward`); positive pitch looks down.
        let forward = Vec3::new(-sy * cp, -sp, -cy * cp);
        let mut eye = target - forward * self.cam_distance;
        if let Some(ground) = self.height_at(eye.x, eye.z) {
            eye.y = eye.y.max(ground + 0.5);
        }
        CameraPose {
            eye,
            forward: (target - eye).normalize_or(forward),
            up: Vec3::Y,
            fov_y: FOV_Y_DEG.to_radians(),
        }
    }

    /// Terrain height under world `(x, z)` from the loaded tiles.
    pub fn height_at(&self, x: f32, z: f32) -> Option<f32> {
        let tile = area::tile_at(x, z)?;
        self.areas
            .get(&tile)?
            .height_at(x - area::tile_origin(tile.0), z - area::tile_origin(tile.1))
    }

    /// Take the in-world part of a network event.
    pub fn on_net_event(&mut self, ev: &NetEvent) {
        self.entities.on_net_event(ev);
        match ev {
            NetEvent::Status(Status::InWorld) => self.server_ready = true,
            NetEvent::PlayerUnit(u) => self.unit = Some(*u),
            NetEvent::InstanceSettings(s) if s.movement_send_interval_ms > 0 => {
                self.interval = Duration::from_millis(s.movement_send_interval_ms.into());
            }
            NetEvent::MovementControl(m) => {
                self.control = m.unit_id != 0 && Some(m.unit_id) == self.unit;
                log::info!("world: movement control {}", if self.control { "ours" } else { "not ours" });
            }
            NetEvent::EntityCommand(c) if Some(c.unit_id) == self.unit => {
                // The server moving our own unit: a correction or a forced move.
                if let Some(p) = last_position(&c.commands) {
                    log::info!("world: the server moved us to {p:?}");
                    self.position = Vec3::from_array(p);
                    self.body = Body { position: self.position, fall_speed: 0.0, grounded: true };
                    self.sent = Some((self.position, self.yaw));
                }
            }
            _ => {}
        }
    }

    /// Keyboard and mouse. Returns whether the event was used.
    pub fn window_event(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else { return false };
                match event.state {
                    ElementState::Pressed => self.keys.insert(code),
                    ElementState::Released => self.keys.remove(&code),
                };
                true
            }
            WindowEvent::MouseInput { button: MouseButton::Left | MouseButton::Right, state, .. } => {
                self.dragging = *state == ElementState::Pressed;
                true
            }
            WindowEvent::CursorMoved { position, .. } => {
                let now = (position.x, position.y);
                if let (true, Some(last)) = (self.dragging, self.cursor) {
                    self.cam_yaw -= (now.0 - last.0) as f32 * 0.005;
                    self.cam_pitch = (self.cam_pitch + (now.1 - last.1) as f32 * 0.005).clamp(-1.2, 1.4);
                }
                self.cursor = Some(now);
                true
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
                self.cam_distance = (self.cam_distance * 0.9f32.powf(lines)).clamp(2.0, 80.0);
                true
            }
            _ => false,
        }
    }

    /// One frame: stream tiles around the player, upload what arrived, walk,
    /// tell the server, and hand the camera to the scene.
    pub fn tick(&mut self, gfx: &mut GfxContext, net: Option<&NetHandle>) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32().min(0.25);
        self.last_tick = now;
        let was = self.motion;
        self.motion = if self.loading { Motion::Stand } else { self.walk(dt) };
        self.stream(gfx);
        self.send_movement(net);
        if let Some(scene) = gfx.scene_mut() {
            scene.set_world_camera(self.camera());
            scene.set_world_player(self.position, self.yaw);
            // `OPENSTAR_HIDE_UNITS=1` leaves the other units out, to compare captures.
            if std::env::var_os("OPENSTAR_HIDE_UNITS").is_none() {
                scene.set_world_units(self.entities.placements());
            }
            if self.can_strafe.is_none() {
                self.can_strafe = scene.character_has_sequence(SEQ_STRAFE_LEFT);
                if self.can_strafe == Some(false) {
                    log::info!("world: the player's figure has no strafe sequences; it turns and runs sideways");
                }
            }
            let chain = sequence_chain(&self.fallbacks, self.motion.sequence());
            // Starting to run from standing plays Default_Run_Start first; the
            // stop back to standing blends over GameFormula's time. The
            // client's walk and sprint starts (7851, 5614) and its
            // Default_Stand_Stop (556, on a condition not traced) are not
            // used: we have no walk or sprint and do not know when it stops.
            let lead_in = (self.motion == Motion::Run && was == Motion::Stand).then_some(SEQ_RUN_START);
            let blend = (self.motion == Motion::Stand).then_some(self.stand_blend_ms).flatten();
            scene.play_character_sequence(&chain, &self.transitions, lead_in, blend);
        }
        if self.loading {
            let (tiles, _) = self.streamer.queued();
            let ground = self.spawn_tiles.iter().all(|t| self.areas.contains_key(t));
            let props = self.models.is_empty() && self.streamer.models_outstanding() == 0;
            let timed_out = self.loading_since.elapsed() > LOADING_TIMEOUT;
            if self.server_ready && ground && (props || timed_out) {
                self.loading = false;
                let stats = gfx.scene_mut().map(|s| s.world_stats()).unwrap_or_default();
                log::info!(
                    "world {} loaded in {:.1?}: {} tiles, {} props ({} colliding), {} models{}",
                    self.def.id,
                    self.loading_since.elapsed(),
                    stats.tiles,
                    stats.props,
                    self.collision.colliding_props(),
                    stats.models,
                    if props { String::new() } else { format!(" ({tiles} tiles still queued; gave up waiting for props)") },
                );
            }
        }
    }

    fn stream(&mut self, gfx: &mut GfxContext) {
        let far = self.streamer.update(self.position.x, self.position.z);
        if !far.is_empty() {
            if let Some(scene) = gfx.scene_idle() {
                for t in &far {
                    scene.world_remove_tile(*t);
                }
            }
            for t in &far {
                self.areas.remove(t);
                self.collision.remove_tile(*t);
            }
        }
        for loaded in self.streamer.poll() {
            match loaded {
                Loaded::Tile(tile) => {
                    // A tile can arrive after it went out of range.
                    if !self.streamer.is_requested(tile.id) {
                        continue;
                    }
                    if let Some(scene) = gfx.scene_mut() {
                        scene.world_add_tile(&tile);
                    }
                    self.collision.add_tile(tile.id, &tile.area);
                    self.areas.insert(tile.id, tile.area);
                }
                Loaded::Model(m) => {
                    // A creature display's model is drawn on its unit, not placed as a prop.
                    if !m.path.starts_with(entities::MODEL_KEY_PREFIX) {
                        self.collision.add_model(&m.path, m.model.as_ref());
                    }
                    self.models.push_back(*m);
                }
            }
        }
        // The models the registered units wear, read once each.
        if self.entities.poll_tables() {
            log::info!("world: creature displays read; {} units registered so far", self.entities.len());
        }
        for (key, path, mesh_keys) in self.entities.models() {
            self.streamer.request_display_model(key, path, mesh_keys);
        }
        // The humanoid units' figures, assembled once per appearance.
        self.figures.extend(self.entities.poll_costumes());
        let budget = if self.loading { LOADING_UPLOAD_BUDGET } else { UPLOAD_BUDGET };
        let start = Instant::now();
        while start.elapsed() < budget {
            let Some(m) = self.models.pop_front() else { break };
            let t = Instant::now();
            if let Some(scene) = gfx.scene_mut() {
                scene.world_add_model(&m);
            }
            log::debug!("world: uploaded {} in {:.1?}", m.path, t.elapsed());
            self.models_uploaded += 1;
        }
        while start.elapsed() < budget {
            let Some((key, costume)) = self.figures.pop_front() else { break };
            let t = Instant::now();
            if let Some(scene) = gfx.scene_mut() {
                scene.world_add_character(key.clone(), &costume, &self.fs);
            }
            log::debug!("world: uploaded figure {key} in {:.1?}", t.elapsed());
        }
        // The sky of the cell the player stands in.
        let sky = area::tile_at(self.position.x, self.position.z).and_then(|t| {
            world::sky_at(self.areas.get(&t)?, t, self.position.x, self.position.z)
        });
        if let Some(sky) = sky {
            let fs = self.fs.clone();
            if let Some(scene) = gfx.scene_idle_if(|s| s.world_sky() != Some(sky)) {
                scene.world_set_sky(sky, &fs);
            }
        }
    }

    /// Walk with the held keys, relative to the camera, on the terrain, and
    /// say how the figure moves. Forward (and diagonally forward) it faces
    /// and runs where it goes; backward it keeps facing away from the camera
    /// and walks backwards; sideways it faces away from the camera and
    /// strafes, or turns and runs when its model has no strafe sequences.
    /// **PROVISIONAL**: our controls, not the client's (its keyboard turning,
    /// strafing on a held mouse button and backpedal speed are not traced),
    /// and one speed for every direction.
    fn walk(&mut self, dt: f32) -> Motion {
        let held = |codes: &[KeyCode]| codes.iter().any(|c| self.keys.contains(c));
        let ahead = held(&[KeyCode::KeyW, KeyCode::ArrowUp]) as i32 - held(&[KeyCode::KeyS, KeyCode::ArrowDown]) as i32;
        let side = held(&[KeyCode::KeyD, KeyCode::ArrowRight]) as i32 - held(&[KeyCode::KeyA, KeyCode::ArrowLeft]) as i32;
        let (sy, cy) = self.cam_yaw.sin_cos();
        let forward = Vec3::new(-sy, 0.0, -cy);
        let right = Vec3::new(cy, 0.0, -sy);
        let dir = (forward * ahead as f32 + right * side as f32).normalize_or_zero();
        // Hold still while the ground under us is not loaded, or we would
        // fall through it.
        if self.height_at(self.body.position.x, self.body.position.z).is_some() {
            let triangles = WorldTriangles { areas: &self.areas, props: &self.collision };
            self.mover.advance(&mut self.body, dir * WALK_SPEED * dt, dt, &triangles);
            self.position = self.body.position;
        }
        if ahead == 0 && side == 0 {
            return Motion::Stand;
        }
        // yaw = atan2(−dx, −dz) faces along (dx, dz) (`headless::yaw_towards`).
        let facing = |d: Vec3| (-d.x).atan2(-d.z);
        let strafe = if side < 0 { Motion::StrafeLeft } else { Motion::StrafeRight };
        match ahead {
            1 => {
                self.yaw = facing(dir);
                Motion::Run
            }
            -1 => {
                // Backwards: face against the motion.
                self.yaw = facing(-dir);
                Motion::Backward
            }
            _ if self.can_strafe != Some(false) => {
                self.yaw = self.cam_yaw;
                strafe
            }
            _ => {
                self.yaw = facing(dir);
                Motion::Run
            }
        }
    }

    /// Send our position and facing at the server's interval when they
    /// changed (`ClientEntityCommand`, as `headless.rs` does).
    fn send_movement(&mut self, net: Option<&NetHandle>) {
        let Some(net) = net else { return };
        if !self.control || self.last_send.elapsed() < self.interval {
            return;
        }
        let mut commands = Vec::new();
        let (sent_pos, sent_yaw) = self.sent.unwrap_or((Vec3::NAN, f32::NAN));
        if sent_pos != self.position {
            commands.push(set_position(self.position.to_array(), false));
        }
        if sent_yaw != self.yaw {
            commands.push(set_rotation([self.yaw, 0.0, 0.0], false));
        }
        if commands.is_empty() {
            return;
        }
        let time = self.started.elapsed().as_millis() as u32;
        net.send(&ClientUnitCommands { time, commands });
        self.sent = Some((self.position, self.yaw));
        self.last_send = Instant::now();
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
                    tex: TexRef::Texture(path.clone()),
                    color: [1.0; 4],
                },
                &screen,
            );
        }
        // Tiles, then the models they place as those become known.
        let tiles = self.spawn_tiles.iter().filter(|t| self.areas.contains_key(t)).count();
        let done = tiles + self.models_uploaded;
        let total = self.spawn_tiles.len() + self.models_uploaded + self.models.len() + self.streamer.models_outstanding();
        let progress = if total == 0 { 1.0 } else { done as f32 / total as f32 };
        let bar = Rect::new(width * 0.2, height - 40.0, width * 0.8, height - 32.0);
        list.fill(bar, [0.0, 0.0, 0.0, 0.6], &screen);
        let filled = Rect::new(bar.left, bar.top, bar.left + bar.width() * progress, bar.bottom);
        list.fill(filled, [0.85, 0.75, 0.3, 1.0], &screen);
        list
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_fallbacks() {
        // ModelSequence.tbl: 153 Default_Walk falls back to 152 Default_Run.
        let fallbacks = HashMap::from([(153, 152), (119, 153), (5, 6), (6, 5)]);
        assert_eq!(sequence_chain(&fallbacks, 119), vec![119, 153, 152]);
        assert_eq!(sequence_chain(&fallbacks, 150), vec![150]);
        assert_eq!(sequence_chain(&fallbacks, 5), vec![5, 6]);
    }
}
