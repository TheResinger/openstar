//! Openstar client — entry point.
//!
//! Brings up a Vulkan window with the 3D login/character scene and the
//! WildStar UI on top of it: the shipped PreGame addons (Login, Character,
//! CharacterSelection) run in Lua and build a retained window tree
//! (openstar-ui) drawn by our renderer. egui is kept only for debug overlays
//! (F8 log, F9 Lua profiler). After 0x00AD WorldEntryPrepare it loads and
//! draws the world instead (`play.rs`).

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod backdrop;
mod builtin_addon;
mod camera_shake;
mod cast_anim;
mod charscreen;
mod cinematic;
mod clouds;
mod clutter;
mod collision;
mod config;
mod controller;
mod costume;
mod crash;
mod cursor;
#[cfg(test)]
mod customization_addon;
mod customize_dump;
mod drive;
mod dye;
mod entities;
mod env_map;
mod error_screen;
mod forced_move;
mod frame_profile;
mod gpu_memory;
mod graphics;
mod graphics_preset;
mod grey_under;
#[cfg(test)]
mod group_addons;
mod headless;
mod headless_emotes;
mod highlight;
mod horizon;
mod icon;
mod ingame_ui;
mod loader;
mod loot;
mod lights;
mod light_grid;
mod lua_host;
#[cfg(target_os = "macos")]
mod macos;
mod movies;
mod nav_ground;
mod nav_walk;
mod nav_worker;
mod natives_todo;
mod events_todo;
mod near;
mod options_ui;
mod outline;
mod pad_glyphs;
mod store_ui;
mod structure;
mod particles;
mod play;
mod post;
mod preview;
mod renderer;
mod ribbons;
mod rooms;
mod roster;
mod scene;
mod screen_fx;
mod server_picker; // TEMP(server-picker)
mod shadow;
mod sound;
mod stage;
mod stealth;
mod spell_fx;
mod spell_missile;
mod ui_bench;
mod ui_movie;
mod ui_render;
mod ui_zone_map;
mod unit_sound;
mod unit_track;
mod unit_effects;
mod unit_marks;
mod unit_tables;
mod units;
mod user_data;
mod video;
mod weather;
mod wind;
mod workers;
mod wall_clock;
mod water;
mod world;
mod world_camera;
mod world_input;
mod world_sky;
mod server_reports;
mod zone_sound;
mod scancode;
mod telegraph;
mod texture_report;
mod textures;

use config::DataConfig;
use lua_host::{LuaHost, PreGameAction, Screen};
use openstar_lua::openstar_rules::cinematic::Overlay;
use openstar_lua::openstar_rules::movies as movie_rules;
use openstar_lua::openstar_ui::{DrawList, Rect};
use openstar_lua::stage::Body;
use openstar_lua::floater::FloaterStage;
use openstar_net::{ChangeWorld, Character, NetEvent, NetHandle, ServerConfig, Status};
use openstar_vfs::{area, tbl::Tbl, FileSystem};
use renderer::GfxContext;
use std::rc::Rc;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

const CONFIG_PATH: &str = "config/client.toml";

struct LoginState {
    status: Status,
    log: Vec<String>,
    characters: Vec<Character>,
    selected: Option<u64>,
    /// What the last 0x00AD WorldEntryPrepare said. `start_world` has loaded
    /// it by then (docs/WORLD_LOADING.md); nothing reads it here.
    world: Option<ChangeWorld>,
}

impl LoginState {
    fn new() -> Self {
        // Dev hook: OPENSTAR_FAKE_CHARACTERS=1 seeds a sample roster so the
        // character-select screen can be iterated/captured without a live server.
        let (characters, status, selected) = if let Ok(v) = std::env::var("OPENSTAR_FAKE_CHARACTERS") {
            // `OPENSTAR_FAKE_CHARACTERS=<race>:<sex>` seeds a single selected
            // character of that race/sex (for capturing one combo on the stage);
            // any other value seeds the default sample roster.
            let chars = match v.split_once(':') {
                Some((r, s)) if r.parse::<u8>().is_ok() && s.parse::<u8>().is_ok() => {
                    let (race, sex) = (r.parse().unwrap(), s.parse().unwrap());
                    vec![Character {
                        race,
                        sex,
                        ..sample_characters().into_iter().next().unwrap()
                    }]
                }
                _ => sample_characters(),
            };
            let first = chars.first().map(|c| c.id);
            (chars, Status::CharacterList, first)
        } else {
            (Vec::new(), Status::Idle, None)
        };
        LoginState {
            status,
            log: vec!["Openstar client ready.".into()],
            world: None,
            characters,
            selected,
        }
    }

    fn push_log(&mut self, line: impl Into<String>) {
        let line = line.into();
        log::info!(target: "client", "{line}");
        self.log.push(line);
        if self.log.len() > 200 {
            let drop = self.log.len() - 200;
            self.log.drain(0..drop);
        }
    }
}

/// A sample roster for iterating the character-select screen offline (dev only).
/// `OPENSTAR_FAKE_GEAR=<slot>:<ItemDisplay id>,...` dresses each of them in that gear (`20:8133`: a two-handed sword).
fn sample_characters() -> Vec<Character> {
    let gear: Vec<openstar_protocol::pregame::ItemVisual> = std::env::var("OPENSTAR_FAKE_GEAR")
        .unwrap_or_default()
        .split(',')
        .filter_map(|v| {
            let (slot, display) = v.trim().split_once(':')?;
            let (slot, display_id) = (slot.parse().ok()?, display.parse().ok()?);
            Some(openstar_protocol::pregame::ItemVisual { slot, display_id, colour_set_id: 0, dye_data: 0 })
        })
        .collect();
    let make = |id, name: &str, sex, race, class, level, locked, rename| Character {
        id,
        name: name.to_string(),
        sex,
        race,
        class,
        faction: 166,
        level,
        appearance: Vec::new(),
        gear: gear.clone(),
        world_id: 870,
        world_zone_id: 0,
        realm_id: 1,
        position: [0.0; 3],
        yaw: 0.0,
        pitch: 0.0,
        path: 0,
        is_locked: locked,
        requires_rename: rename,
        gear_mask: 0x7f,
        customization: Vec::new(),
        bones: Vec::new(),
        last_logged_out_days: 0.0,
    };
    vec![
        make(1, "Kyrelle", 1, 4, 3, 50, false, false),
        make(2, "Draznul", 0, 5, 1, 27, false, false),
        make(3, "Sprocket", 0, 13, 2, 14, false, true),
        make(4, "Veyra", 1, 16, 5, 8, true, false),
    ]
}

/// What the session said before the world, kept to give the next world's game state after a return to the character
/// screen: the client keeps these outside the world.
#[derive(Default)]
struct SessionData {
    realm: Option<NetEvent>,
    realm_id: Option<u16>,
    /// The server's clock and ours when it told us.
    server_time: Option<(u64, u64)>,
    /// The account's messages (0x0966 to 0x0991, `FUN_140014f10`).
    account: Vec<openstar_protocol::wire::AnyMessage>,
    identity: openstar_lua::SaveIdentity,
}

/// Where a key on the error screen goes (`FUN_140033c40`, `FUN_140033d60`).
enum AfterError {
    /// The login screen, with the account the error was for.
    Login(Option<String>),
    /// The character screen, on the connection that is still there.
    Characters,
}

/// What follows a movie on the whole screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AfterMovie {
    /// The next of the start's movies ([`movie_rules::START_UP`]), then the login screen.
    StartUp(usize),
    /// Entering the world as the character just created.
    EnterWorld(u64),
    /// What was there before it (`OPENSTAR_MOVIE`).
    Nothing,
}

/// The PreGame screens that wait for the player tell the server they are there this often (0x0241, `FUN_140047e50`:
/// `GameFormula` row 0x20D, which the shipped table lacks, else 60 s), as long as there was input since.
const KEEP_ALIVE: std::time::Duration = std::time::Duration::from_secs(60);

struct App {
    cfg: ServerConfig,
    /// The native plugins that run, and when they last had a frame.
    plugins: openstar_plugins::Plugins,
    plugins_at: std::time::Instant,
    /// What went wrong, when that is why the event loop was told to end.
    failed: Option<anyhow::Error>,
    window: Option<Arc<Window>>,
    /// The Video page's settings applied to the window, the swapchain and the frame loop.
    video: Option<video::Video>,
    gfx: Option<GfxContext>,
    egui_ctx: egui::Context,
    egui_state: Option<egui_winit::State>,
    login: LoginState,
    net: Option<NetHandle>,
    /// Mounted WildStar client data, if a data folder was found. Shared with the
    /// background costume loader.
    vfs: Option<Arc<FileSystem>>,
    /// Assembles character costumes off the render thread (and caches them).
    /// `None` without mounted data.
    costumes: Option<loader::CostumeLoader>,
    /// The look of the player's figure in the world, to avoid rebuilding the model every frame. `None` = none yet.
    displayed_character: Option<costume::Appearance>,
    /// The PreGame UI: the screens' Lua addons and their window tree.
    lua: LuaHost,
    /// The models of the in-game UI's costume windows.
    previews: Option<preview::Previews>,
    /// The movies of every UI's windows.
    movies: movies::Movies,
    /// The movie on the whole screen, over everything else and with all the input.
    cinematic: Option<(cinematic::Cinematic, AfterMovie)>,
    /// `OPENSTAR_DRIVE`.
    drive: Option<drive::Drive>,
    /// The world is asked for after a story intro: the character screen, which it hid for good, is not drawn again
    /// (`FUN_140021fb0` sets its state to 4, `+0x28`).
    after_intro: bool,
    /// `GameFormula` 1125's `datafloat0`, which every movie's volume is multiplied by.
    movie_loudness: Option<f32>,
    /// The sound system, unless it is turned off.
    sound: Option<sound::Sound>,
    /// The world we are in, once the server sent 0x00AD WorldEntryPrepare. While
    /// set it is drawn and takes the input instead of the PreGame screens.
    world: Option<play::WorldSession>,
    /// The session's units and `GameLib` state the in-game UI reads, from the
    /// login on (or an offline world's start).
    game: Option<ingame_ui::GameState>,
    /// The character screen's state, from the login on (or a sample roster's start).
    characters: Option<Rc<charscreen::CharScreen>>,
    /// The next session's game tables, loading on their own thread from startup (and again once a session ends).
    tables_load: ingame_ui::GameTablesLoad,
    /// The window's keys and buttons as the input manager sees them.
    world_input: world_input::WorldInput,
    controller: controller::Controller,
    pad_cursor: controller::Cursor,
    crosshair: controller::Crosshair,
    /// Where the system last had its own cursor while the controller's was another ([`DRAWS_CURSOR`]).
    mouse_at: Option<winit::dpi::PhysicalPosition<f64>>,
    /// The finger on a touch screen that is the mouse.
    finger: Option<u64>,
    /// When the controller was last asked.
    pad_at: std::time::Instant,
    /// The actions the controller's buttons hold, by the button and the action's name.
    pad_held: Vec<(controller::Button, String, openstar_lua::input_dispatch::ActionEvent)>,
    /// The cursor is hidden while a mouse look holds it.
    cursor_hidden: bool,
    /// The cursor is kept inside the window while a mouse look holds it.
    cursor_confined: bool,
    /// Where the cursor was when a mouse look took it, to put it back there when the look lets go.
    cursor_home: Option<(f64, f64)>,
    /// The game's cursors, one of which the window has.
    cursors: cursor::Cursors,
    /// `OPENSTAR_AUTO_LOGIN=<character index or name>`: log in with
    /// `OPENSTAR_EMAIL` / `OPENSTAR_PASSWORD` at startup and enter the world
    /// with that character, for captures of the live in-game UI.
    auto_login: Option<(String, String)>,
    auto_enter: Option<String>,
    /// The character asked to enter the world with, until the server's `ChangeWorld`: the select screen may still
    /// select another one meanwhile.
    entering: Option<u64>,
    /// The egui dev log (F8).
    log_open: bool,
    session: SessionData,
    after_error: AfterError,
    /// Whether the STS server can be reached: the servers asked about, the answers to come and the last one.
    sts_watch: Option<(String, std::sync::mpsc::Receiver<bool>, bool)>,
    /// The last input, and the last 0x0241.
    input_at: std::time::Instant,
    kept_alive_at: std::time::Instant,
    /// TEMP(server-picker): the login screen's server panel.
    server_picker: server_picker::ServerPicker,
    // TEMP(fps-title): FPS in the title bar; delete later.
    // Start of the current one-second window and frames drawn in it.
    fps_window: (std::time::Instant, u32),
}

impl App {
    fn new(cfg: ServerConfig, fs: FileSystem) -> Self {
        let mut login = LoginState::new();
        // The fake characters look as new ones do, or as `OPENSTAR_FAKE_LOOK` says (docs/agents/debugging.md).
        let look = std::env::var("OPENSTAR_FAKE_LOOK").unwrap_or_default();
        for ch in &mut login.characters {
            if let Err(e) = customize_dump::dress_fake(&fs, ch, &look) {
                log::warn!("OPENSTAR_FAKE_LOOK on race {} sex {}: {e}", ch.race, ch.sex);
            }
        }
        let vfs = Some(Arc::new(fs));
        // First: the game tables take a few seconds, read while the PreGame screens start and the player logs in.
        let tables_load = ingame_ui::GameTablesLoad::new(vfs.clone());
        let costumes = vfs.clone().map(loader::CostumeLoader::new);
        let mut lua = LuaHost::new(vfs.clone(), |line| login.push_log(line));
        let mut characters = None;
        if let Some(list) = fake_realms() {
            lua.enter_realm_select(|line| login.push_log(line));
            lua.set_realm_list(&list);
        } else if plays_start_up(&lua) {
            // The login screen comes after them.
        } else if login.characters.is_empty() {
            lua.enter_login(None, &server_line(&cfg), |line| login.push_log(line));
        } else {
            let account = Rc::new(units::account_only(vfs.as_deref()));
            let screen = Rc::new(charscreen::CharScreen::new(lua.creation_data(), account));
            screen.set_roster(login.characters.clone());
            lua.enter_character_select(&screen, |line| login.push_log(line));
            characters = Some(screen);
        }
        let sound = vfs.as_ref().and_then(|fs| sound::Sound::start(fs, lua.cvars()));
        let previews = vfs.clone().and_then(|fs| match preview::Previews::new(fs) {
            Ok(p) => Some(p),
            Err(e) => {
                log::warn!(target: "ui", "no costume windows: {e}");
                None
            }
        });
        let server_picker = server_picker::ServerPicker::new(&cfg); // TEMP(server-picker)
        let movie_loudness = vfs.as_deref().and_then(movie_loudness);
        let mut app = App {
            cfg,
            plugins: Default::default(),
            plugins_at: std::time::Instant::now(),
            failed: None,
            window: None,
            video: None,
            gfx: None,
            egui_ctx: egui::Context::default(),
            egui_state: None,
            login,
            net: None,
            vfs,
            costumes,
            displayed_character: None,
            lua,
            previews,
            movies: movies::Movies::default(),
            cinematic: None,
            drive: drive::Drive::from_env(),
            after_intro: false,
            movie_loudness,
            sound,
            world: None,
            game: None,
            characters,
            tables_load,
            world_input: world_input::WorldInput::new(),
            controller: controller::Controller::new(),
            pad_cursor: controller::Cursor::default(),
            crosshair: controller::Crosshair::default(),
            mouse_at: None,
            finger: None,
            pad_at: std::time::Instant::now(),
            pad_held: Vec::new(),
            cursor_hidden: false,
            cursor_confined: false,
            cursor_home: None,
            cursors: cursor::Cursors::default(),
            auto_login: None,
            auto_enter: None,
            entering: None,
            log_open: std::env::var("OPENSTAR_LOG_OVERLAY").is_ok(),
            session: SessionData::default(),
            after_error: AfterError::Login(None),
            sts_watch: None,
            input_at: std::time::Instant::now(),
            kept_alive_at: std::time::Instant::now(),
            server_picker,
            fps_window: (std::time::Instant::now(), 0), // TEMP(fps-title)
        };
        if let Ok(character) = std::env::var("OPENSTAR_AUTO_LOGIN") {
            match (std::env::var("OPENSTAR_EMAIL"), std::env::var("OPENSTAR_PASSWORD")) {
                (Ok(email), Ok(password)) => {
                    app.auto_login = Some((email, password));
                    app.auto_enter = Some(character);
                }
                _ => log::warn!("OPENSTAR_AUTO_LOGIN needs OPENSTAR_EMAIL and OPENSTAR_PASSWORD"),
            }
        }
        // `OPENSTAR_FAKE_LOGIN=<state>` puts the login screen in a state only a server brings about, to capture it.
        match std::env::var("OPENSTAR_FAKE_LOGIN").as_deref() {
            Ok("otp") => app.lua.one_time_password(),
            Ok("ip") => app.lua.ip_verification(),
            Ok(state) => match state.strip_prefix("error:").and_then(|id| id.parse().ok()) {
                Some(id) => {
                    let text = app.lua.format_text(id, &openstar_net::FailureArg::First("1".into()));
                    app.show_error(&text, AfterError::Login(None));
                }
                None => log::warn!("OPENSTAR_FAKE_LOGIN={state}: expected otp, ip or error:<text id>"),
            },
            Err(_) => {}
        }
        // `OPENSTAR_WORLD=<world> <x> <y> <z> [<yaw>]` (spaces or commas)
        // enters that world with no server, to look at it or capture it.
        if let Ok(spec) = std::env::var("OPENSTAR_WORLD") {
            let v: Vec<f32> = spec
                .split([' ', ','])
                .filter(|s| !s.is_empty())
                .filter_map(|s| s.parse().ok())
                .collect();
            match v[..] {
                [id, x, y, z, ref rest @ ..] => {
                    let yaw = rest.first().copied().unwrap_or(0.0);
                    app.start_world(id as u32, [x, y, z], yaw, true);
                    // No server: the in-game UI starts with the world, with no player unit.
                    let game = ingame_ui::GameState::new(app.vfs.as_ref(), app.tables_load.take());
                    game.info.world_id.set(id as u32);
                    game.units.set_current_world(id as u32);
                    game.info.loaded.set(true);
                    // `OPENSTAR_WORLD_UNIT=1`: the player's figure is a unit after all, an Exile, for a script to use.
                    if std::env::var_os("OPENSTAR_WORLD_UNIT").is_some() {
                        // `Faction2` 167. A player (kind 20) with a name and a level, as the stock addons take for granted:
                        // `Unit:GetBasicStats` is nil for the kinds that have no stats, which XPBar does not expect.
                        let exile = openstar_lua::UnitState {
                            kind: 20,
                            name: "Offline Player".into(),
                            level: 1,
                            scaled_level: 1,
                            faction: 167,
                            initial_faction: 167,
                            ..Default::default()
                        };
                        game.units.insert(play::OFFLINE_PLAYER, exile);
                        game.units.set_player(Some(play::OFFLINE_PLAYER));
                    }
                    if let Some(ch) = app.login.selected.and_then(|id| app.login.characters.iter().find(|c| c.id == id)) {
                        let gear = ch.gear.iter().map(|v| costume::Visual {
                            slot: v.slot, display: v.display_id, color_set: v.colour_set_id, dye: v.dye_data,
                        });
                        if let Some(world) = &mut app.world {
                            world.stand_in(gear);
                        }
                        *game.info.character_name.borrow_mut() = ch.name.clone();
                    }
                    // A world always gives its player a path manager (0x06BC) before the addons run: without one
                    // `PlayerPathLib.GetPlayerPathType` is nil and PathTracker, which sets its windows up from it,
                    // fails in its resize timer. A Soldier with no experience stands in.
                    let paths = openstar_protocol::wire::PathInitialization {
                        active_path: 0,
                        path_xp: [0; 4],
                        unlocked_paths: 1,
                        last_change_days: 0.0,
                    };
                    game.units.apply(&openstar_protocol::wire::AnyMessage::PathInitialization(paths));
                    app.game = Some(game);
                    app.start_ingame_ui();
                }
                _ => log::warn!("OPENSTAR_WORLD={spec}: expected <world> <x> <y> <z> [<yaw>]"),
            }
        }
        // `OPENSTAR_MOVIE=<BinkMovie.tbl id or path>` plays that movie over whatever there is.
        if let Ok(movie) = std::env::var("OPENSTAR_MOVIE") {
            if !app.play_movie(&movie, AfterMovie::Nothing) {
                log::warn!("OPENSTAR_MOVIE={movie}: not in BinkMovie.tbl");
            }
        } else if app.lua.screen() == Screen::None {
            app.start_up(0);
        }
        app
    }

    /// The start's movies from the `n`th on, then the login screen, for good (`FUN_140052d10`).
    fn start_up(&mut self, n: usize) {
        let mut movies = movie_rules::START_UP.iter().enumerate().skip(n);
        if movies.any(|(n, id)| self.play_movie(&id.to_string(), AfterMovie::StartUp(n + 1))) {
            return;
        }
        self.lua.cvars().borrow_mut().set(movie_rules::INTRO_PLAYED, openstar_lua::CVar::Bool(true));
        self.show_login(None);
    }

    /// Play a movie of `BinkMovie.tbl` by its ID, or one by its path, on the whole screen; whether there is one.
    fn play_movie(&mut self, movie: &str, after: AfterMovie) -> bool {
        let Some((fs, row)) = self.vfs.as_ref().and_then(|fs| Some((fs, cinematic::row(fs, movie)?))) else { return false };
        let subtitles = matches!(self.lua.cvars().borrow().value(movie_rules::SUBTITLES), Some(openstar_lua::CVar::Bool(true)));
        let streams = self.sound.as_ref().map(sound::Sound::streams);
        let volume = self.movie_volume("sound.volumeMovie");
        let movie = cinematic::Cinematic::start(fs, &row, subtitles, streams, volume);
        if let Some(sound) = &self.sound {
            sound.set_movie(true);
        }
        self.cinematic = Some((movie, after));
        true
    }

    /// How loud a movie is that follows the volume setting `own`.
    fn movie_volume(&self, own: &str) -> f32 {
        let cvars = self.lua.cvars().borrow();
        let setting = |name: &str| match cvars.value(name) {
            Some(openstar_lua::CVar::Number(v)) => *v as f32,
            _ => 1.0,
        };
        movie_rules::volume(setting("sound.volumeMaster"), setting(own), self.movie_loudness)
    }

    /// The movie on the whole screen is over: go on with what comes after it.
    fn movie_over(&mut self, event_loop: &ActiveEventLoop) {
        let Some((_, after)) = self.cinematic.take() else { return };
        match after {
            AfterMovie::StartUp(next) => self.start_up(next),
            AfterMovie::EnterWorld(character) => {
                self.handle_action(PreGameAction::EnterWorld(character), event_loop);
                self.after_intro = true;
            }
            AfterMovie::Nothing => {}
        }
        if let (None, Some(sound)) = (&self.cinematic, &self.sound) {
            sound.set_movie(false);
        }
    }

    /// Start loading world `world_id` with the player at `position`, leaving
    /// any world we were in. `offline`: there is no server to wait for.
    fn start_world(&mut self, world_id: u32, position: [f32; 3], yaw: f32, offline: bool) {
        let Some(fs) = self.vfs.clone() else {
            self.login.push_log(format!("world {world_id}: no game data mounted"));
            return;
        };
        let Some(def) = world::WorldDef::load(&fs, world_id) else {
            self.login.push_log(format!("world {world_id}: not in World.tbl"));
            return;
        };
        let [x0, z0, x1, z1] = def.chunk_bounds;
        self.login.push_log(format!(
            "loading world {world_id} ({}) at {position:?}, chunkBounds x {x0}..{x1} z {z0}..{z1}, loading screen {} / {}",
            def.asset_path,
            def.loading_screen(),
            def.screen_model_path.as_deref().unwrap_or("-"),
        ));
        let graphics = graphics::GraphicsSettings::read(self.lua.cvars());
        let mut session = play::WorldSession::new(fs, def, position, yaw, offline, graphics.view_distance);
        session.far_fog_distance = graphics.far_fog_distance;
        session.set_particle_scale(graphics.particle_scale);
        session.settings = play::PlaySettings::read(self.lua.cvars());
        session.telegraphs.settings = telegraph::TelegraphSettings::read(self.lua.cvars());
        // The session before this one goes with the sounds' ends it had not handed over yet.
        if let Some(sound) = self.sound.as_mut() {
            sound.leave_world();
        }
        self.world = Some(session);
        self.enter_scene_world();
    }

    /// Show the session's world in the 3D scene (once both exist).
    fn enter_scene_world(&mut self) {
        let (Some(session), Some(fs)) = (&self.world, &self.vfs) else { return };
        let camera = session.camera();
        let def = session.def.clone();
        if let Some(gfx) = self.gfx.as_mut() {
            if let Some(scene) = gfx.scene_idle() {
                scene.leave_world();
            }
            gfx.log_memory("before the world");
        }
        if let Some(scene) = self.gfx.as_mut().and_then(GfxContext::scene_idle) {
            if let Err(e) = scene.enter_world(def, camera, fs) {
                self.login.push_log(format!("world unavailable: {e:#}"));
            }
        }
    }

    /// Load the in-game addons over the session's game state.
    fn start_ingame_ui(&mut self) {
        let Some(game) = &self.game else { return };
        let (units, info, items) = (Rc::clone(&game.units), Rc::clone(&game.info), Rc::clone(&game.items));
        let login = &mut self.login;
        self.lua.enter_world(units, info, items, |line| login.push_log(line));
    }

    /// Leave the world for the PreGame screens.
    fn leave_world(&mut self) {
        self.game = None;
        self.tables_load.prepare();
        if self.world.take().is_some() {
            if let Some(sound) = self.sound.as_mut() {
                sound.leave_world();
            }
            if let Some(scene) = self.gfx.as_mut().and_then(GfxContext::scene_idle) {
                scene.leave_world();
                scene.clear_character();
            }
            self.displayed_character = None;
        }
    }

    /// Show `text` on the error screen, over the screen there is: that one goes on below until a key leaves both
    /// ([`PreGameAction::LeaveError`]).
    fn show_error(&mut self, text: &str, after: AfterError) {
        self.after_error = after;
        self.lua.show_error(text);
        // The world hears no more of the keys and buttons held, as when the window loses the focus.
        if let (Some(session), Some(game)) = (self.world.as_mut(), &self.game) {
            let lost = WindowEvent::Focused(false);
            session.window_event(&lost);
            let input = game.units.key_bindings();
            input.set_mouse_look(false);
            self.world_input.route(&lost, true, input);
        }
    }

    /// The login screen. `account`: back from its error screen, the account it was for.
    fn show_login(&mut self, account: Option<&str>) {
        self.net = None; // Drop disconnects.
        self.game = None;
        self.characters = None;
        self.session = SessionData::default();
        self.tables_load.prepare();
        self.login.status = Status::Idle;
        self.login.characters.clear();
        self.login.selected = None;
        self.entering = None;
        let line = self.server_line();
        let login = &mut self.login;
        self.lua.enter_login(account, &line, |line| login.push_log(line));
    }

    /// Ask for the characters again on the realm's connection, for the character screen that comes with them
    /// (`FUN_140020bc0`). `from_realm_list`: naming the realm that is joined already (`FUN_140047730`).
    fn return_to_characters(&mut self, from_realm_list: bool) {
        let Some(net) = &self.net else {
            self.show_login(None);
            return;
        };
        net.send(&openstar_protocol::wire::CharacterListRequest {});
        if from_realm_list {
            net.send(&openstar_protocol::wire::SelectRealm { realm_id: self.session.realm_id.unwrap_or(0).into() });
        }
        self.login.status = Status::ConnectingWorld;
        self.forget_characters();
    }

    /// The characters are asked for again: the ones there were are no more.
    fn forget_characters(&mut self) {
        self.login.characters.clear();
        self.login.selected = None;
        if let Some(screen) = &self.characters {
            screen.restart();
        }
    }

    /// The character screen before its list has come.
    fn wait_for_characters(&mut self) {
        let Some(screen) = self.characters.clone() else { return };
        let login = &mut self.login;
        self.lua.enter_character_wait(&screen, |line| login.push_log(line));
    }

    /// The login screen's `AuthString`: that the STS server cannot be reached, while it cannot, and the servers.
    fn server_line(&mut self) -> String {
        let line = server_line(&self.cfg);
        if self.sts_watch.as_ref().is_none_or(|(of, ..)| *of != line) {
            self.sts_watch = Some((line.clone(), openstar_net::watch_sts(self.cfg.clone()), false));
        }
        let up = self.sts_watch.as_mut().is_some_and(|(_, answers, up)| {
            if let Some(answer) = answers.try_iter().last() {
                *up = answer;
            }
            *up
        });
        if up {
            return line;
        }
        // `LocalizedText` 0x60FFC: "Cannot connect to NCSoft login services".
        format!("{} -- {line}", self.lua.text(0x60ffc))
    }

    /// 0x0241 on the screens that send it.
    fn keep_alive(&mut self) {
        let Some(net) = self.net.as_ref().filter(|_| matches!(self.lua.screen(), Screen::RealmSelect | Screen::Character))
        else {
            return;
        };
        if self.kept_alive_at.elapsed() > KEEP_ALIVE && self.input_at.elapsed() < KEEP_ALIVE {
            net.send(&openstar_protocol::wire::PregameKeepAlive {});
            self.kept_alive_at = std::time::Instant::now();
        }
    }

    /// The game state of the world about to be entered, if the last one's went with it.
    fn ensure_game(&mut self) {
        if self.game.is_some() {
            return;
        }
        let mut game = ingame_ui::GameState::new(self.vfs.as_ref(), self.tables_load.take());
        if let Some(realm) = &self.session.realm {
            game.on_net_event(realm);
        }
        if let Some(id) = self.session.realm_id {
            game.on_net_event(&NetEvent::RealmId(id));
        }
        for m in &self.session.account {
            game.on_net_event(&NetEvent::Message(Box::new(m.clone())));
        }
        if let Some((server, client)) = self.session.server_time {
            game.info.set_server_filetime(server, client);
        }
        game.on_net_event(&NetEvent::Characters(self.login.characters.clone()));
        self.game = Some(game);
    }

    /// Keep what the next world's game state needs of this session.
    fn keep_session_data(&mut self, ev: &NetEvent) {
        match ev {
            NetEvent::Realm { account, name, token, .. } => {
                self.session.identity.account = Some((account.clone(), *token));
                self.session.identity.realm = None;
                self.lua.joined_realm(&self.session.identity, name);
                self.session.identity.realm = Some(name.clone());
                self.session.realm = Some(ev.clone());
            }
            NetEvent::RealmId(id) => self.session.realm_id = Some(*id),
            NetEvent::ServerTime(t) => self.session.server_time = Some(wall_clock::server_time_sample(*t)),
            NetEvent::Message(m) if (0x0966..=0x0991).contains(&m.opcode()) => self.session.account.push((**m).clone()),
            _ => {}
        }
    }

    /// A message the PreGame screens act on, the character screen's own apart ([`App::on_character_message`]).
    fn on_pregame_message(&mut self, m: &openstar_protocol::wire::AnyMessage) {
        use openstar_protocol::wire::AnyMessage;
        let screen = self.lua.screen();
        match m {
            AnyMessage::RealmMessages(m) => {
                self.lua.set_realm_messages(openstar_lua::realm_select::messages_text(&m.messages));
            }
            AnyMessage::RealmList(list) => self.lua.set_realm_list(list),
            AnyMessage::RealmBroadcast(b) if screen == Screen::RealmSelect => {
                self.lua.fire("RealmBroadcast", (b.text.to_string_lossy(), b.tier));
            }
            // The character screen's: the realm is full, and the characters come once it is our turn.
            // **PROVISIONAL**: the client shows that screen as soon as the realm's hello is in (`FUN_140038120`); ours
            // comes with the characters, or with this.
            AnyMessage::QueueStatus(_) if screen == Screen::Login => self.wait_for_characters(),
            AnyMessage::LeaveWorld(m) if self.world.is_some() => {
                match openstar_net::Failure::left_world(m.to_character_select, m.reason.into()) {
                    None => {
                        self.leave_world();
                        self.login.status = Status::ConnectingWorld;
                        self.forget_characters();
                        self.wait_for_characters();
                        // Last, as the client does (`FUN_140020bc0`: its addons first): the server takes a moment to
                        // write down when the character left, by which the screen selects it.
                        if let Some(net) = &self.net {
                            net.send(&openstar_protocol::wire::CharacterListRequest {});
                        }
                    }
                    Some(f) => {
                        let text = self.lua.format_text(f.text_id, &f.arg);
                        self.show_error(&text, AfterError::Characters);
                    }
                }
            }
            _ => {}
        }
    }

    /// Bring the 3D stage behind the PreGame screens in step with what their scripts asked for. Called each frame
    /// after them and never blocks on asset loading: costumes are assembled by the background
    /// [`loader::CostumeLoader`] (what the stage's actors wear first, then the rest of the roster as a prefetch), and
    /// only the GPU upload happens here. Until then the previous figure stays up.
    fn show_stage(
        gfx: &mut GfxContext, costumes: &mut loader::CostumeLoader, lua: &LuaHost, characters: &[Character],
        game: Option<&ingame_ui::GameState>, size: (f32, f32),
    ) {
        let Some((stage, models)) = lua.stage() else { return };
        if let Some(game) = game {
            models.set_items(Rc::clone(&game.items));
        }
        costumes.poll();
        let roster: Vec<costume::Appearance> = match lua.screen() {
            Screen::Character => characters.iter().map(|c| stage::appearance(&models.character(c))).collect(),
            _ => Vec::new(),
        };
        let worn: Vec<costume::Appearance> =
            stage.actors().values().filter(|a| a.body == Body::Figure).map(|a| stage::appearance(&a.figure)).collect();
        costumes.retain(|a| roster.contains(a) || worn.contains(a));
        let Some(scene) = gfx.scene_mut() else { return };
        let complete = scene.show_stage(stage, models, costumes, size, lua.stage_cursor());
        for look in &roster {
            costumes.request(look, false);
        }
        // Headless captures wait for every actor to reach the stage.
        gfx.hold_capture(!complete);
    }

    /// Keep the world's player figure in step with how the server dresses it (gear, a hoverboard under its feet), and
    /// until it has said so with the character selected on character select: its costume comes from
    /// the same background loader. Returns whether the first is still loading; later the last one stays up meanwhile.
    fn sync_world_character(&mut self) -> bool {
        let (Some(gfx), Some(loader)) = (self.gfx.as_mut(), self.costumes.as_mut()) else {
            return false;
        };
        loader.poll();
        let Some(ch) = self.login.selected.and_then(|id| self.login.characters.iter().find(|c| c.id == id)).cloned()
        else {
            return false;
        };
        let worn = self.world.as_ref().filter(|w| !w.is_offline()).and_then(|w| w.entities().player_appearance());
        let look = worn.cloned().unwrap_or_else(|| costume::Appearance::of(&ch));
        if self.displayed_character.as_ref() == Some(&look) {
            return false;
        }
        // Only this costume and the one shown stay cached while in the world.
        let shown = self.displayed_character.as_ref();
        loader.retain(|a| *a == look || Some(a) == shown);
        loader.request(&look, true);
        match loader.get(&look) {
            loader::Lookup::Loading => return shown.is_none(),
            loader::Lookup::Ready(costume) => {
                if let Err(e) = gfx.set_character(costume, self.vfs.as_deref()) {
                    self.login.push_log(format!("player model unavailable: {e}"));
                }
            }
            loader::Lookup::Failed => {
                self.login.push_log(format!("no body model for race {} sex {}", ch.race, ch.sex));
            }
        }
        self.displayed_character = Some(look);
        false
    }

    /// The controller's frame: the sticks to the world, the buttons through their input actions, and in cursor mode both as
    /// the mouse's (`docs/CONTROLLER.md`).
    fn controller_frame(&mut self) {
        let dt = self.pad_at.elapsed().as_secs_f32().min(0.1);
        self.pad_at = std::time::Instant::now();
        let focused = self.controller.scripted() || self.window.as_ref().is_some_and(|w| w.has_focus());
        let plays = self.world.as_ref().is_some_and(|s| !s.is_loading()) && self.game.is_some();
        let movie = self.cinematic.is_some();
        self.pad_cursor.follow(plays && self.lua.interrupts());
        // The screens outside the world, and those that cover it, have nothing but the cursor.
        let cursor = !movie && (self.world.is_none() || self.lua.covers_world() || self.pad_cursor.on);
        let breakout = self.game.as_ref().is_some_and(|g| g.units.stun_breakout_asked());
        let frame = self.controller.poll(focused && (plays || movie || self.world.is_none()), plays, cursor, breakout);
        if frame.touched {
            self.input_at = std::time::Instant::now();
        }
        if let Some(session) = self.world.as_mut() {
            session.set_pad(if cursor || movie || session.is_locked() { Default::default() } else { frame.sticks });
        }
        if !plays {
            self.pad_held.clear();
        }
        if let Some(game) = &self.game {
            for request in game.units.take_controller_requests() {
                self.controller.asked(request);
            }
            if let Some(buttons) = self.controller.take_captured() {
                game.units.controller_captured(buttons);
            }
            game.units.set_controller_state(&self.controller.state());
            game.units.set_pad_labels(self.controller.labels());
        }
        // A mouse look holds the cursor in its place.
        let held = self.world.as_ref().is_some_and(|s| s.mouse_captured() || s.is_locked());
        if cursor && self.controller.active() && !held {
            self.move_cursor(frame.cursor, frame.wheel, dt);
        }
        for press in frame.presses {
            self.pad_press(press, cursor);
        }
        if cursor && !held {
            self.step_cursor(frame.cursor != glam::Vec2::ZERO, dt);
        }
    }

    /// A window event to what is to have it: the system's, or one made for a controller in cursor mode.
    fn input_event(&mut self, event: &WindowEvent) {
        // The world or the WildStar UI takes input first; egui only hosts
        // debug overlays.
        // A key the PreGame UI used is not egui's as well: Tab in the account box would also move egui's focus into
        // the server panel's first field, which then takes every key typed after it.
        let mut pregame_took_key = false;
        match &mut self.world {
            // A movie on the whole screen has everything but what the keys' state is kept from.
            _ if self.cinematic.is_some() => {
                if let Some((movie, _)) = &mut self.cinematic {
                    movie.window_event(event);
                }
                if matches!(event, WindowEvent::ModifiersChanged(_)) {
                    self.lua.window_event(event);
                }
                pregame_took_key = matches!(event, WindowEvent::KeyboardInput { .. });
            }
            // The error screen has everything; what lies below it goes on without.
            _ if self.lua.shows_error() => {
                self.lua.window_event(event);
                pregame_took_key = matches!(event, WindowEvent::KeyboardInput { .. });
            }
            Some(session) if !session.is_loading() => {
                // The in-game UI first; the world gets what no window took, and
                // always the cursor and button releases so a camera drag ends
                // (key releases are never the UI's, so held keys let go too).
                // While a mouse look holds the cursor, its movement is not the UI's.
                // Nor is anything while a cinematic has the picture. **PROVISIONAL**: the client only draws the windows no
                // more; whether they still take the mouse was not read.
                // **PROVISIONAL**: nor are its presses and its wheel in automatic mouse mode, where no window was aimed at.
                let pressed = matches!(
                    event,
                    WindowEvent::MouseInput { state: winit::event::ElementState::Pressed, .. } | WindowEvent::MouseWheel { .. }
                );
                let held = session.mouse_captured() && matches!(event, WindowEvent::CursorMoved { .. })
                    || session.auto_looking() && pressed
                    || session.is_locked() && !matches!(event, WindowEvent::ModifiersChanged(_));
                // A debug overlay under the mouse has its presses and its wheel, and the keys typed into it: without
                // this a click in the profiler also began a camera drag behind it. Not while a mouse look holds the
                // cursor, which is then not over anything.
                let overlay = !session.mouse_captured() && egui_wants_event(&self.egui_ctx, event);
                let ui_took =
                    overlay || !held && self.lua.screen() == Screen::InGame && self.lua.window_event(event);
                let always = matches!(
                    event,
                    WindowEvent::CursorMoved { .. }
                        | WindowEvent::MouseInput { state: winit::event::ElementState::Released, .. }
                );
                if !ui_took || always {
                    session.window_event(event);
                }
                // Keys and buttons through the bindings to the game's input actions.
                if let Some(game) = &self.game {
                    let input = game.units.key_bindings();
                    if matches!(event, WindowEvent::Focused(false)) {
                        input.set_mouse_look(false);
                    }
                    for ev in self.world_input.route(event, ui_took, input) {
                        world_action(ev, session, game, &mut self.lua, self.world_input.now_ms());
                    }
                }
                // A confined cursor is kept in its place by the window.
                let strayed = session.cursor_strayed().filter(|_| !self.cursor_confined);
                if let (Some(at), Some(window)) = (strayed, self.window.as_ref()) {
                    if window.set_cursor_position(winit::dpi::PhysicalPosition::new(at.0, at.1)).is_ok() {
                        session.cursor_put_back(at);
                        self.world_input.cursor_put_back(at);
                    }
                }
            }
            Some(_) => {}
            None => {
                // TEMP(server-picker): what an egui overlay is using does not reach the PreGame UI.
                if !egui_wants_event(&self.egui_ctx, event) {
                    let took = self.lua.window_event(event);
                    pregame_took_key = took && matches!(event, WindowEvent::KeyboardInput { .. });
                }
            }
        }
        if let (Some(window), Some(egui_state), false) = (self.window.as_ref(), self.egui_state.as_mut(), pregame_took_key) {
            let resp = egui_state.on_window_event(window, event);
            if resp.repaint {
                window.request_redraw();
            }
        }
    }

    /// Cursor mode's sticks: `way` the cursor's (the window's height a second), `wheel` in notches a second.
    fn move_cursor(&mut self, way: glam::Vec2, wheel: f32, dt: f32) {
        let Some(window) = &self.window else { return };
        let size = window.inner_size();
        let slow = if self.lua.over_control() { self.controller.settings.cursor_slow } else { 1.0 };
        let now = self.lua.mouse().map(|(x, y)| (x as f64, y as f64));
        let step = way * size.height as f32 * slow * dt;
        if let Some(to) = self.pad_cursor.go(now, step, (size.width as f64, size.height as f64)) {
            self.put_cursor(to);
        }
        let notches = self.pad_cursor.turn(wheel * dt);
        for _ in 0..notches.abs() {
            self.input_event(&WindowEvent::MouseWheel {
                device_id: winit::event::DeviceId::dummy(),
                delta: winit::event::MouseScrollDelta::LineDelta(0.0, notches.signum() as f32),
                phase: winit::event::TouchPhase::Moved,
            });
        }
    }

    /// The cursor is at `to` now, in the window's pixels.
    fn put_cursor(&mut self, to: (f64, f64)) {
        let Some(window) = &self.window else { return };
        let position = winit::dpi::PhysicalPosition::new(to.0, to.1);
        // The system's cursor goes along, but not out of another program's hands. Its own report comes a frame late,
        // so the move is told here as well.
        if !DRAWS_CURSOR && window.has_focus() && !self.controller.scripted() {
            if let Err(e) = window.set_cursor_position(position) {
                log::debug!(target: "input", "cursor: {e}");
            }
        }
        self.input_event(&WindowEvent::CursorMoved { device_id: winit::event::DeviceId::dummy(), position });
    }

    /// Cursor mode's D-pad: to the next control the way it is held. `moved`: the stick moves the cursor.
    fn step_cursor(&mut self, moved: bool, dt: f32) {
        self.lua.follow_panes(moved);
        let Some(way) = self.pad_cursor.step(dt) else { return };
        let Some(size) = self.window.as_ref().map(|w| w.inner_size()) else { return };
        let (width, height) = (size.width as f32, size.height as f32);
        let Some((x, y)) = self.lua.step(way, self.lua.mouse().unwrap_or((width / 2.0, height / 2.0))) else { return };
        let within = |v: f32, size: f32| f64::from(v.round().clamp(0.0, (size - 1.0).max(0.0)));
        let to = (within(x, width), within(y, height));
        self.pad_cursor.put(to);
        self.put_cursor(to);
        log::debug!(target: "input", "cursor: {way:?} to {to:?} on {}", self.lua.under_mouse());
    }

    /// The system's cursor did something while the controller's is the one in use, which is another ([`DRAWS_CURSOR`]).
    /// It takes over once it moves, and only from where it then is.
    fn system_cursor(&mut self, event: &WindowEvent) {
        let WindowEvent::CursorMoved { position, .. } = event else { return };
        // Told here as well as by `DeviceEvent::MouseMotion`, which not every system sends.
        if let Some(was) = self.mouse_at.replace(*position) {
            self.controller.others_used(Some((position.x - was.x, position.y - was.y)));
        }
        if !self.controller.active() && !self.controller.scripted() {
            self.input_event(event);
        }
    }

    /// A button of the controller going down or up, in cursor mode or not.
    fn pad_press(&mut self, press: controller::Press, cursor: bool) {
        log::debug!(target: "input", "{:?} {}: {}", press.button, if press.down { "down" } else { "up" }, press.action);
        if let Some(way) = controller::cursor_step(&press.action) {
            return self.pad_cursor.hold(way, press.down);
        }
        let main_menu = press.action.eq_ignore_ascii_case(controller::MAIN_MENU);
        let escape = main_menu || press.action.eq_ignore_ascii_case("Escape");
        let button = match press.action.as_str() {
            controller::CURSOR_LEFT => Some(winit::event::MouseButton::Left),
            controller::CURSOR_RIGHT => Some(winit::event::MouseButton::Right),
            _ => None,
        };
        if let Some(button) = button {
            // The error screen goes by any key, which A is here.
            if press.down && self.lua.shows_error() {
                self.lua.pad_escape();
                return;
            }
            if press.down {
                log::debug!(target: "input", "cursor: {button:?} at {:?} on {}", self.lua.mouse(), self.lua.under_mouse());
            }
            let state = if press.down { winit::event::ElementState::Pressed } else { winit::event::ElementState::Released };
            let device_id = winit::event::DeviceId::dummy();
            return self.input_event(&WindowEvent::MouseInput { device_id, state, button });
        }
        if let Some((movie, _)) = &mut self.cinematic {
            if press.down && (escape || press.button == controller::Button::B) {
                movie.escape();
            }
            if press.down {
                return;
            }
        }
        if press.down && escape && self.lua.pad_escape() {
            return;
        }
        let covered = self.lua.covers_world();
        let (Some(session), Some(game)) = (self.world.as_mut().filter(|s| !s.is_loading()), &self.game) else { return };
        if press.action.eq_ignore_ascii_case(controller::CURSOR_MODE) {
            if press.down && !covered {
                self.pad_cursor.on = !self.pad_cursor.on;
                log::debug!(target: "input", "cursor mode {}", if self.pad_cursor.on { "on" } else { "off" });
            }
            return;
        }
        let now = self.world_input.now_ms();
        let input = game.units.key_bindings();
        if !press.down {
            let held = self.pad_held.iter().position(|(b, action, _)| *b == press.button && *action == press.action);
            if let Some(ev) = held.and_then(|i| input.release_action(self.pad_held.remove(i).2)) {
                pad_action(ev, session, game, &mut self.lua, &self.controller.settings, now);
            }
            return;
        }
        if covered {
            return;
        }
        // With a ground circle armed A casts there and B gives it up, whatever they are bound to. In cursor mode the circle
        // is the cursor's, and so is the click.
        let armed = !cursor && game.units.ground_reticle().is_some();
        if armed && press.button == controller::Button::A {
            game.units.reticle_clicked();
            return;
        }
        if main_menu {
            // Escape's press, and no release: that would close the menu again.
            let Some(ev) = input.press_action("Escape") else { return };
            input.release_action(ev);
            if !session.escape_cinematic(true) && !session.is_locked() {
                self.lua.main_menu();
            }
            return;
        }
        let action = if armed && press.button == controller::Button::B { "Escape" } else { &press.action };
        if let Some(ev) = input.press_action(action) {
            pad_action(ev, session, game, &mut self.lua, &self.controller.settings, now);
            self.pad_held.push((press.button, press.action, ev));
        }
    }

    fn draw_frame(&mut self, event_loop: &ActiveEventLoop) {
        frame_profile::frame_start();
        // The whole of the frame's own work: what a slow frame took beyond it went by outside it, in the window's
        // messages or the system.
        let _all = frame_profile::span("frame's work");
        {
            let _t = frame_profile::span("plugins");
            let now = std::time::Instant::now();
            self.plugins.frame((now - std::mem::replace(&mut self.plugins_at, now)).as_secs_f32());
        }
        self.controller_frame();
        if let (Some(session), Some(gfx)) = (self.world.as_mut(), self.gfx.as_mut()) {
            // `OPENSTAR_WORLD_HOLD`'s keys, pressed once the world is in, routed as a real key would be.
            if let (Some(game), false) = (&self.game, session.is_loading()) {
                let input = game.units.key_bindings();
                for code in session.take_held_keys() {
                    let events = input.press(openstar_lua::keybinding::DEVICE_KEYBOARD, code, 0, 0, 0);
                    for ev in events {
                        world_action(ev, session, game, &mut self.lua, self.world_input.now_ms());
                    }
                }
            }
            let _t = frame_profile::span("world tick");
            if let Some(window) = self.window.as_ref() {
                let size = window.inner_size();
                session.set_screen_size((size.width, size.height));
            }
            for request in self.game.as_ref().map(|g| g.units.drain_cinematic_requests()).unwrap_or_default() {
                use openstar_lua::cinematic::CinematicRequest;
                match request {
                    CinematicRequest::Play => session.accept_cinematic(),
                    CinematicRequest::Bars(on) => session.set_bars(on),
                    CinematicRequest::WhiteOut(on) => session.white_out(on),
                }
            }
            if let Some(drive) = &mut self.drive {
                drive.tick(session, &self.lua, self.net.as_ref(), self.game.as_ref().map(|g| &*g.units));
            }
            session.set_covered(self.lua.interrupts() || self.pad_cursor.on && self.controller.active(), self.lua.covers_world());
            session.tick(gfx, self.net.as_ref(), self.game.as_ref().map(|g| &*g.units));
            if let Some(game) = &mut self.game {
                // The streamed tile's zone, so crossing into a tile reads nothing on this thread.
                game.units.set_player_yaw(session.yaw());
                game.units.set_map_scene(openstar_lua::mini_map::MapScene {
                    stem: Some(Arc::clone(&session.map_stem)),
                    camera_yaw: session.camera().yaw(),
                    tint: gfx.scene_mut().map_or([1.0; 3], |s| s.world_map_tint()),
                });
                game.tick(session.position(), session.player_zone());
                if let Some(at) = self.lua.held_mouse() {
                    session.hold_cursor(at);
                }
                // The unit under the cursor and the context the bindings are looked up with this frame.
                if let Some(window) = self.window.as_ref() {
                    let _t = frame_profile::span("  tick: under the cursor");
                    let size = window.inner_size();
                    let scene = gfx.scene_mut();
                    let scene = scene.as_deref();
                    let bounds = |key: &str| scene.and_then(|s| s.world_unit_shape(key));
                    let (over, key) = session.unit_under_cursor(
                        (size.width, size.height),
                        &bounds,
                        &|u| game.units.pickable(u),
                    );
                    // `0x1403e9e80`: nothing is while the bars are there.
                    // Nor while a controller plays, whose cursor is hidden.
                    let over = if session.overlay().interface < 1.0 || self.controller.active() && !self.pad_cursor.on { 0 } else { over };
                    if over != game.units.mouse_over() {
                        log::debug!(target: "targeting", "under the mouse: {over} ({key})");
                    }
                    game.units.set_mouse_over(over);
                    // The unit under a controller's crosshair, where an addon shows one.
                    let pad = &self.controller.settings;
                    let plays = self.controller.active() && !self.pad_cursor.on && !self.lua.covers_world();
                    let wanted = plays && session.overlay().interface >= 1.0 && pad.crosshair_target != controller::CrosshairTarget::Off;
                    let now = std::time::Instant::now();
                    let over = game.units.crosshair().filter(|_| wanted).map_or(0, |at| {
                        let keep = |u| game.units.pickable(u) && game.units.tab_candidate(u, openstar_lua::targeting::ANYONE);
                        let was = game.units.crosshair_over();
                        let over = session.unit_at_crosshair(at, (size.width, size.height), pad.cone.range, was, &bounds, &keep);
                        self.crosshair.stays_on(over, now)
                    });
                    if over != game.units.crosshair_over() {
                        log::debug!(target: "targeting", "under the crosshair: {over}");
                    }
                    game.units.set_crosshair_over(over);
                    let rests = self.crosshair.rests_on(over, now);
                    if let Some(id) = rests.filter(|_| pad.crosshair_target == controller::CrosshairTarget::Auto) {
                        // In a fight the friends who run through the view do not take the enemy's place.
                        let fights = game.units.player().and_then(|p| game.units.get(p).map(|u| u.in_combat)).unwrap_or(false);
                        let enemies = openstar_lua::targeting::TabFilter { friendly: false, ..openstar_lua::targeting::ANYONE };
                        let meant = !fights || game.units.tab_candidate(id, enemies);
                        if meant && id != game.units.player_target() && game.units.ground_reticle().is_none() {
                            game.units.target_unit(id);
                        }
                    }
                    if let Some(scene) = gfx.scene_mut() {
                        session.mark_unit(&game.units, self.lua.mouse_over_window(), scene);
                    }
                }
                let motion = session.player_motion();
                game.units.set_player_motion(motion);
                self.world_input.context = game.units.input_context(motion, session.auto_looking());
            }
            // Headless captures wait for the loading screen to go.
            let loading = session.is_loading() || session.awaits_first_cast();
            let waiting = self.sync_world_character();
            if let Some(gfx) = self.gfx.as_mut() {
                gfx.hold_capture(loading || waiting);
            }
        }

        let ui_movie_volume = self.movie_volume("sound.volumeUI");
        let (Some(window), Some(gfx), Some(egui_state)) =
            (self.window.as_ref(), self.gfx.as_mut(), self.egui_state.as_mut())
        else {
            return;
        };

        let hide_cursor = match &self.cinematic {
            Some((movie, _)) => !movie.shows_cursor(),
            // `FUN_1403ebfa0`: nor over a cinematic's picture.
            None => self.world.as_ref().is_some_and(|s| {
                let pad = self.controller.active() && !self.pad_cursor.on && !s.is_loading() && !self.lua.covers_world() && !self.lua.shows_error();
                s.mouse_captured() || s.is_locked() || pad
            }),
        };
        let window_calls = frame_profile::span("window: cursor, title");
        let draw_cursor = DRAWS_CURSOR && self.controller.active() && !hide_cursor;
        let hide_cursor = hide_cursor || draw_cursor;
        if hide_cursor != self.cursor_hidden {
            window.set_cursor_visible(!hide_cursor);
            self.cursor_hidden = hide_cursor;
        }
        // A mouse look captures the mouse (`FUN_1404d7830`): the held cursor must not leave the window, where its
        // movement would no longer be heard. winit keeps a hidden, confined cursor at the middle of the window, so the
        // place it was taken from is kept here and the cursor put back there when the look lets go.
        let held_at = self.world.as_ref().filter(|s| s.mouse_captured()).map(|s| s.cursor_held_at());
        let confine = held_at.is_some();
        if let Some(Some(at)) = held_at {
            self.cursor_home.get_or_insert(at);
        }
        if confine != self.cursor_confined {
            let mode = if confine { winit::window::CursorGrabMode::Confined } else { winit::window::CursorGrabMode::None };
            match window.set_cursor_grab(mode) {
                Ok(()) => self.cursor_confined = confine,
                Err(e) => log::debug!("cursor grab {mode:?}: {e}"),
            }
        }
        if !confine {
            // Not in a window that lost the focus: the cursor is another program's by then.
            if let Some(at) = self.cursor_home.take().filter(|_| window.has_focus()) {
                if window.set_cursor_position(winit::dpi::PhysicalPosition::new(at.0, at.1)).is_ok() {
                    if let Some(session) = self.world.as_mut() {
                        session.cursor_put_back(at);
                    }
                    self.world_input.cursor_put_back(at);
                }
            }
        }

        // TEMP(fps-title): FPS in the title bar, refreshed once a second; delete later.
        {
            let (start, frames) = &mut self.fps_window;
            *frames += 1;
            let elapsed = start.elapsed().as_secs_f64();
            if elapsed >= 1.0 {
                let fps = *frames as f64 / elapsed;
                window.set_title(&format!("Openstar — WildStar (Vulkan) — {fps:.0} FPS"));
                *start = std::time::Instant::now();
                *frames = 0;
            }
        }

        drop(window_calls);
        // The WildStar UI: Lua timers and window events, layout, draw list.
        let scene_only = std::env::var("OPENSTAR_SCENE_ONLY").is_ok();
        let size = window.inner_size();
        // The frame begins here: the scene's animation is brought up to now, and its pass is then recorded on a
        // thread of its own while the scripts run on this one. Both read the scene and neither changes it; what the
        // scripts' frame would change of the renderer waits until the pass is recorded.
        let mut frame_start = match gfx.begin_frame(window) {
            Ok(start) => start,
            Err(e) => {
                self.failed = Some(e.context("render error"));
                event_loop.exit();
                return;
            }
        };
        let (mut new_vsync, mut new_graphics) = (None, None);
        std::thread::scope(|threads| {
            let split = frame_start.as_mut().and_then(|start| gfx.scene_pass(start));
            let scene = split.as_ref().map(|&(_, scene)| scene);
            // `OPENSTAR_ONE_THREAD=1` records it on this thread before the scripts run, to compare.
            let apart = !renderer::one_thread();
            let record = move |(pass, scene): (renderer::ScenePass, &scene::Scene)| {
                let began = std::time::Instant::now();
                (pass.record(scene), began.elapsed())
            };
            let (recording, recorded) = match split {
                Some(split) if apart => (Some(threads.spawn(move || record(split))), None),
                Some(split) => (None, Some(record(split))),
                None => (None, None),
            };
            {
                let _t = frame_profile::span("lua frame");
                // In game: the Apollo events the server's messages raised, before the timers and window events.
                {
                    let _t = frame_profile::span("  lua: unit events");
                    self.lua.fire_unit_events();
                    self.lua.fire_floaters_ended();
                }
                let session = match &self.game {
                    Some(g) if self.lua.screen() == Screen::InGame => g.info.save_identity(),
                    _ => self.session.identity.clone(),
                };
                let changed = self.lua.follow_settings(&session);
                if let Some(sound) = self.sound.as_mut() {
                    if changed.iter().any(|c| sound::Sound::affected_by(c)) {
                        sound.read_settings(self.lua.cvars());
                    }
                    // Nothing plays before the first screen.
                    if self.lua.screen() != Screen::None || self.world.is_some() {
                        sound.set_place(if self.lua.shows_error() {
                            sound::Place::PreGame(sound::ERROR_CONTEXT)
                        } else {
                            sound::Place::of(self.world.as_ref(), self.game.as_ref(), self.lua.music())
                        });
                    }
                    if let Some(session) = &mut self.world {
                        if let Some(audio) = session.take_unit_audio() {
                            sound.play_units(audio);
                        }
                        sound.play_cinematic(session.take_cinematic_sound());
                    }
                }
                // The camera and turning settings (`play::PlaySettings`).
                if changed.iter().any(|c| play::PlaySettings::affected_by(c)) {
                    if let Some(session) = self.world.as_mut() {
                        session.settings = play::PlaySettings::read(self.lua.cvars());
                    }
                }
                // The telegraphs' colours and who shows them (`telegraph::TelegraphSettings`).
                if changed.iter().any(|c| telegraph::TelegraphSettings::affected_by(c)) {
                    if let Some(session) = self.world.as_mut() {
                        session.telegraphs.settings = telegraph::TelegraphSettings::read(self.lua.cvars());
                    }
                }
                if let Some(video) = self.video.as_mut() {
                    if video.on_changed(&changed, self.lua.cvars(), window) {
                        new_vsync = Some(video.settings.vsync);
                    }
                }
                // The graphics quality settings (`graphics.rs`).
                if changed.iter().any(|c| graphics::GraphicsSettings::affected_by(c)) {
                    let settings = graphics::GraphicsSettings::read(self.lua.cvars());
                    if let Some(session) = self.world.as_mut() {
                        session.view_distance = settings.view_distance;
                        session.far_fog_distance = settings.far_fog_distance;
                        session.set_particle_scale(settings.particle_scale);
                    }
                    new_graphics = Some(settings);
                }
                let screen = (size.width as f32, size.height as f32);
                let view = match (&self.world, scene) {
                    (Some(session), Some(scene)) => session.world_view(scene, (size.width, size.height)),
                    _ => None,
                };
                let view = view.as_ref().map(|v| v as &dyn openstar_lua::WorldView);
                let stage = self.world.as_ref().zip(scene).and_then(|(w, scene)| w.floater_view(scene, screen));
                if let Some(game) = &self.game {
                    // The frame's mouse clicks on the action bar act at this time.
                    game.units.set_action_bar_time(self.world_input.now_ms());
                    // The attachment points the addons asked for, before they ask again.
                    if let Some(stage) = &stage {
                        game.units.place_points(|unit, id| stage.point(unit, id));
                    }
                }
                self.lua.frame(screen.0, screen.1, view, stage.as_ref().map(|s| s as &dyn FloaterStage));
                for request in self.lua.take_sounds() {
                    if let Some(sound) = &mut self.sound {
                        sound.play_request(request);
                    }
                }
                if let Some(game) = &self.game {
                    game.units.set_voices(self.sound.is_some());
                    if self.sound.as_mut().is_some_and(|s| s.take_spam_over()) {
                        game.units.spam_voice_ended();
                    }
                    if self.sound.as_mut().is_some_and(|s| s.take_datacube_over()) {
                        game.units.datacube_sound_ended();
                    }
                    if self.sound.as_mut().is_some_and(|s| s.take_tutorial_over()) {
                        game.units.tutorial_voice_ended();
                    }
                }
                if let Some(game) = &self.game {
                    // The action bar's debounce timers (`openstar_lua::action_bar`).
                    let bar = openstar_lua::action_bar::ActionBarSettings::read(self.lua.cvars());
                    game.units.action_bar_tick(bar, self.world_input.now_ms());
                    if game.units.quits() {
                        event_loop.exit();
                    }
                    for r in game.units.drain_requests() {
                        if let (openstar_lua::ClientRequest::Emote(m), Some(session)) = (&r, self.world.as_mut()) {
                            session.own_emote(m);
                        }
                        match &self.net {
                            Some(net) => ingame_ui::send_request(net, r),
                            None => log::debug!(target: "client", "in-game request with no server: {r:?}"),
                        }
                    }
                    if let Some(text) = game.units.take_clipboard() {
                        let set = arboard::Clipboard::new().and_then(|mut to| to.set_text(text));
                        set.unwrap_or_else(|e| log::warn!(target: "client", "clipboard: {e}"));
                    }
                }
            }
            let recorded = recorded.or_else(|| {
                let _t = frame_profile::span("  scene pass: wait");
                recording.map(|r| r.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
            });
            if let (Some((timer, took)), Some(start)) = (recorded, frame_start.as_mut()) {
                frame_profile::record("  scene pass", took);
                start.gpu_timer_back(timer);
            }
        });

        if let (None, Some(costumes)) = (&self.world, &mut self.costumes) {
            let _t = frame_profile::span("stage");
            let size = (size.width as f32, size.height as f32);
            Self::show_stage(gfx, costumes, &self.lua, &self.login.characters, self.game.as_ref(), size);
        }
        if let (Some(previews), Some(scene)) = (&mut self.previews, gfx.scene_mut()) {
            let _t = frame_profile::span("costume windows");
            let draws = self.lua.with_draw_data(|list, _| list.previews.clone());
            for (id, generation) in previews.sync(&draws, self.world.as_ref().map(|w| w.entities()), scene) {
                self.lua.model_loaded(id, generation);
            }
        }
        // The movies: the one on the whole screen, over windows that are not drawn then, and the windows' own.
        let mut movie_over = false;
        let mut movie_views = Vec::new();
        let mut movie_list = None;
        {
            let _t = frame_profile::span("movies");
            let windows = self.lua.movies();
            let drawn = match self.cinematic {
                None => self.lua.with_draw_data(|list, _| list.movies.clone()),
                Some(_) => Vec::new(),
            };
            if let Some(fs) = &self.vfs {
                let streams = self.sound.as_ref().map(sound::Sound::streams);
                for (id, generation, status) in self.movies.sync(fs, &windows, &drawn, streams.as_ref(), ui_movie_volume) {
                    self.lua.movie_ended(id, generation, status == movies::Status::Finished);
                }
            }
            if let Some((movie, _)) = &mut self.cinematic {
                movie_over = movie.tick(|id| self.lua.text(id));
                movie_views.extend(movie.view());
                // In the window's own pixels, so its text is too.
                let mut res = self.lua.resources().borrow_mut();
                res.fonts.set_scale(1.0);
                movie_list = Some(movie.draw((size.width as f32, size.height as f32), &mut res));
                res.fonts.set_scale(self.lua.display().scale);
            } else if self.after_intro && self.entering.is_some() && self.world.is_none() && self.lua.screen() == Screen::Character {
                let mut black = DrawList::default();
                let screen = Rect::new(0.0, 0.0, size.width as f32, size.height as f32);
                black.fill(screen, [0.0, 0.0, 0.0, 1.0], &screen);
                movie_list = Some(black);
            } else {
                movie_views.extend(self.movies.views(&windows));
            }
        }
        let previews = self.previews.as_ref().map_or(0, preview::Previews::pending);
        let movies = self.movies.pending() || self.cinematic.as_ref().is_some_and(|(m, _)| m.pending());
        gfx.hold_capture_ui(!scene_only && (gfx.ui_pending() + previews > 0 || movies));

        // egui: debug overlays only.
        let egui_span = frame_profile::span("egui");
        let raw_input = egui_state.take_egui_input(window);
        let login = &self.login;
        let lua = &mut self.lua;
        let log_open = &mut self.log_open;
        // TEMP(server-picker): on the login screen only, out of the world.
        let on_login = self.world.is_none() && lua.screen() == Screen::Login && !lua.shows_error() && self.cinematic.is_none();
        let (server_picker, cfg) = (&mut self.server_picker, &mut self.cfg);
        let full_output = self.egui_ctx.run(raw_input, |ctx| {
            if ctx.input(|i| i.key_pressed(egui::Key::F8)) {
                *log_open = !*log_open;
            }
            if !scene_only {
                if *log_open {
                    draw_log(ctx, login);
                }
                lua.ui(ctx);
                if on_login {
                    server_picker.ui(ctx, cfg, CONFIG_PATH);
                }
            }
        });
        let overlay_cursor = full_output.platform_output.cursor_icon;
        egui_state.handle_platform_output(window, full_output.platform_output);
        // A movie's cursor is `UI\Cursors\Point.tex` (`spec/rules/movies.md`).
        let cursor = match &self.cinematic {
            Some(_) => openstar_lua::openstar_ui::cursor::DEFAULT.to_owned(),
            None => self.lua.cursor(),
        };
        if let Some(fs) = &self.vfs {
            let res = self.lua.resources().borrow();
            self.cursors.show(event_loop, window, fs, &res.cursors, &cursor, overlay_cursor);
        }
        let ppp = full_output.pixels_per_point;
        let primitives = self.egui_ctx.tessellate(full_output.shapes, ppp);
        drop(egui_span);

        // In the world the PreGame screens are gone: the loading screen, then
        // the in-game addons' windows.
        let loading = self
            .world
            .as_ref()
            .filter(|w| w.is_loading())
            .map(|w| w.loading_draw_list(size.width as f32, size.height as f32));
        let in_world = self.world.is_some();
        // ToggleInterface / `GameLib.ShowUI` hide the in-game UI's draw (`openstar_lua::interface`).
        let ingame_ui = self.lua.screen() == Screen::InGame
            && !self.game.as_ref().is_some_and(|g| g.units.interface_hidden());
        // What a cinematic puts over the picture, and what it leaves of the interface under it.
        let overlay = self.world.as_ref().filter(|w| !w.is_loading()).map(|w| w.overlay());
        let overlay = overlay.filter(|o| *o != Overlay { interface: 1.0, ..Overlay::default() }).map(|mut o| {
            let subtitles = matches!(self.lua.cvars().borrow().value(movie_rules::SUBTITLES), Some(openstar_lua::CVar::Bool(true)));
            o.text = o.text.filter(|&(_, forced)| forced || subtitles);
            let text = |id| {
                let text = self.lua.text(id);
                self.game.as_ref().map_or(text.clone(), |g| g.units.cinematic_text(&text))
            };
            let shows = o.interface > 0.0 && ingame_ui && !scene_only;
            let interface = if shows { self.lua.with_draw_data(|list, _| list.clone()) } else { DrawList::default() };
            play::cutscene::draw(interface, &o, &self.lua.display(), text, &mut self.lua.resources().borrow_mut())
        });
        let render_span = frame_profile::span("render");
        let mut with_cursor = DrawList::default();
        // What is drawn instead of the UI's own list.
        let other = movie_list.or(loading).or(overlay);
        let no_ui = scene_only || (in_world && !ingame_ui);
        let other = if self.lua.shows_error() && !scene_only {
            let own = (other.is_none() && !no_ui).then(|| self.lua.with_draw_data(|list, _| list.clone()));
            self.lua.with_error(other.as_ref().or(own.as_ref()), (size.width as f32, size.height as f32))
        } else {
            other
        };
        let result = self.lua.with_draw_data(|list, atlas| {
            let ui = match &other {
                Some(over) => Some((over, atlas)),
                None if no_ui => None,
                None => Some((list, atlas)),
            };
            // The system draws the window's cursor, which no capture has: draw it where `OPENSTAR_MOUSE` holds it.
            let held = self.lua.held_mouse().filter(|_| gfx.captures() && !self.cursor_hidden);
            let held = held.or(self.lua.mouse().filter(|_| draw_cursor));
            let ui = match (ui, held) {
                (Some((list, atlas)), Some(at)) => {
                    with_cursor = list.clone();
                    self.cursors.draw(&mut with_cursor, at, (size.width as f32, size.height as f32));
                    Some((&with_cursor, atlas))
                }
                (ui, _) => ui,
            };
            match frame_start.take() {
                Some(start) => gfx.finish_frame(start, window, ppp, &primitives, &full_output.textures_delta, ui, &movie_views),
                // The swapchain was made anew: no frame this time.
                None => Ok(()),
            }
        });
        drop(render_span);
        if let Err(e) = result {
            self.failed = Some(e.context("render error"));
            event_loop.exit();
            return;
        }
        // What the scripts' frame changed of the renderer, only now that the frame is handed over: its commands were
        // recorded with what these replace (the shadow map, the scene's target, the samplers).
        if let Some(on) = new_vsync {
            gfx.set_vsync(on);
        }
        if let Some(settings) = new_graphics {
            if let Err(e) = gfx.set_graphics(settings) {
                log::warn!(target: "cvars", "graphics settings: {e:#}");
            }
        }
        {
            // The scripts' share of garbage collecting.
            let _t = frame_profile::span("lua: garbage");
            self.lua.end_frame();
        }
        if gfx.memory_past_stop() {
            gfx.log_memory("past OPENSTAR_GPU_MEMORY_STOP_MIB, ending");
            event_loop.exit();
            return;
        }

        // Headless capture mode (OPENSTAR_CAPTURE): quit once the frame is saved.
        if gfx.capture_finished() {
            event_loop.exit();
            return;
        }

        if movie_over {
            self.movie_over(event_loop);
        }
        if let Some((account, password)) = self.auto_login.take() {
            self.lua.sign_in(account, password);
        }
        for action in self.lua.take_actions() {
            self.handle_action(action, event_loop);
        }
        if self.lua.screen() == Screen::Login {
            let line = self.server_line();
            self.lua.set_servers(&line);
        }
        self.keep_alive();
    }

    fn handle_action(&mut self, action: PreGameAction, event_loop: &ActiveEventLoop) {
        match action {
            PreGameAction::Login { account, password } => {
                // A new attempt replaces any previous connection.
                self.net = None;
                self.session = SessionData::default();
                let game = ingame_ui::GameState::new(self.vfs.as_ref(), self.tables_load.take());
                let data = self.lua.creation_data();
                self.characters = Some(Rc::new(charscreen::CharScreen::new(data, Rc::clone(&game.units))));
                self.game = Some(game);
                let handle = openstar_net::connect(self.cfg.clone());
                handle.submit_credentials(account, password);
                self.net = Some(handle);
            }
            PreGameAction::SubmitCode { code, remember } => {
                if let Some(net) = &self.net {
                    net.submit_code(code, remember);
                }
            }
            PreGameAction::CancelLogin => {
                self.net = None;
                self.game = None;
                self.characters = None;
                self.tables_load.prepare();
                self.login.status = Status::Idle;
            }
            PreGameAction::LeaveError => {
                // Two keys in a frame leave it once.
                if !self.lua.close_error() {
                    return;
                }
                self.leave_world();
                match std::mem::replace(&mut self.after_error, AfterError::Login(None)) {
                    AfterError::Login(account) => self.show_login(account.as_deref()),
                    AfterError::Characters => {
                        self.return_to_characters(false);
                        if self.net.is_some() {
                            self.wait_for_characters();
                        }
                    }
                }
            }
            PreGameAction::Exit => event_loop.exit(),
            PreGameAction::ExitToLogin => self.show_login(None),
            PreGameAction::ExitToRealmSelect => {
                let Some(net) = &self.net else { return };
                net.send(&openstar_protocol::wire::RealmListRefreshRequest {});
                self.login.status = Status::ConnectingWorld;
                let login = &mut self.login;
                self.lua.enter_realm_select(|line| login.push_log(line));
                // `LocalizedText` 0x7E218: "Retrieving realm list".
                self.lua.network_status(Some(self.lua.text(0x7e218)));
            }
            PreGameAction::RealmSelect(request) => match request {
                openstar_lua::RealmSelectRequest::ExitToLogin => self.show_login(None),
                openstar_lua::RealmSelectRequest::ExitToCharacter => self.return_to_characters(true),
                openstar_lua::RealmSelectRequest::Select { id, .. } if self.session.realm_id.map(u32::from) == Some(id) => {
                    self.return_to_characters(true)
                }
                openstar_lua::RealmSelectRequest::Select { id, name } => {
                    let Some(net) = &self.net else { return };
                    net.send(&openstar_protocol::wire::SelectRealm { realm_id: id });
                    self.forget_characters();
                    self.on_progress(&openstar_net::Progress::ConnectingToRealm(name));
                }
            },
            // In the world the selected character is the player: a selection the screen made before it closed is late.
            PreGameAction::SelectCharacter(id) => {
                if self.world.is_none() {
                    self.login.selected = Some(id);
                }
            }
            PreGameAction::EnterWorld(id) => {
                self.after_intro = false;
                self.ensure_game();
                if let Some(h) = &self.net {
                    h.select_character(id);
                    self.entering = Some(id);
                }
                // A character just created is not on the list yet.
                if self.login.characters.iter().all(|c| c.id != id) {
                    let created = self.characters.as_ref().and_then(|s| s.created()).filter(|(c, _)| c.id == id);
                    let models = self.lua.stage().map(|(_, models)| models);
                    let dressed = |(c, row)| if let Some(m) = models { m.created(c, row) } else { c };
                    self.login.characters.extend(created.map(dressed));
                }
            }
            PreGameAction::PlayIntro { movie, character } => {
                if !self.play_movie(&movie.to_string(), AfterMovie::EnterWorld(character)) {
                    self.handle_action(PreGameAction::EnterWorld(character), event_loop);
                }
            }
            PreGameAction::CreateCharacter(m) => self.send(&m),
            PreGameAction::DeleteCharacter(m) => self.send(&m),
            PreGameAction::RenameCharacter(m) => self.send(&m),
        }
    }

    /// Send one of the character screen's requests.
    fn send<M: openstar_protocol::wire::Message + std::fmt::Debug>(&self, m: &M) {
        match &self.net {
            Some(net) => net.send(m),
            None => log::warn!("not connected: {} not sent", M::NAME),
        }
    }

    /// Take a message's part of the character screen: its state, then the roster the 3D stage shows, then the events
    /// its addons get. In the world the client's screen is gone, and the messages it shares with the world are not
    /// for it.
    fn on_character_message(&mut self, m: &openstar_protocol::wire::AnyMessage) {
        let Some(screen) = self.characters.as_ref().filter(|_| self.world.is_none()) else { return };
        let events = screen.apply(m);
        if events.iter().any(|e| matches!(e, charscreen::Event::SelectFail(_))) {
            self.entering = None;
        }
        if events.iter().any(|e| matches!(e, charscreen::Event::Delete(..) | charscreen::Event::Rename(..))) {
            self.login.characters = screen.roster();
        }
        self.lua.fire_character_events(&events);
    }

    /// The session's step, on the screens that show it.
    fn on_progress(&mut self, progress: &openstar_net::Progress) {
        if matches!(self.lua.screen(), Screen::Login | Screen::RealmSelect) {
            let (id, arg) = progress.text();
            self.lua.network_status(Some(self.lua.format_text(id, &arg)));
        }
    }

    /// The session ended by itself: the login screen says so to its addon first, then the error screen shows it
    /// (`FUN_1400384b0`, `FUN_1400481b0`).
    fn on_failure(&mut self, failure: &openstar_net::Failure) {
        let text = self.lua.format_text(failure.text_id, &failure.arg);
        self.net = None;
        if let (Some(_), Some(sound)) = (self.cinematic.take(), &self.sound) {
            sound.set_movie(false);
        }
        if self.lua.screen() == Screen::Login {
            let (shown, account) = self.lua.login_failed(&text);
            self.game = None;
            if !shown {
                self.show_error(&text, AfterError::Login(Some(account)));
            }
            return;
        }
        self.show_error(&text, AfterError::Login(None));
    }

    /// Apply a network event to the client state and the UI.
    fn on_net_event(&mut self, ev: NetEvent) {
        // With the frame profile on, a message that takes over a millisecond is named with where the time went.
        let probe = frame_profile::logging().then(std::time::Instant::now);
        self.keep_session_data(&ev);
        // The world below the error screen is left already as far as the server goes: only the session's end counts.
        if self.lua.shows_error() && self.world.is_some() && !matches!(ev, NetEvent::Failed(_) | NetEvent::Log(_)) {
            return;
        }
        if let Some(session) = &mut self.world {
            session.on_net_event(&ev);
        }
        let in_world = probe.map(|p| p.elapsed());
        // The character screen's account is the last world's until the next one's game state takes its place.
        if let (Some(screen), NetEvent::Message(m), None) = (&self.characters, &ev, &self.world) {
            let units = screen.units();
            if !self.game.as_ref().is_some_and(|g| Rc::ptr_eq(&g.units, &units)) {
                units.apply_pregame(m);
            }
        }
        if let Some(game) = &mut self.game {
            game.on_net_event(&ev);
            // The animations follow the casts the units now have.
            if let (Some(session), NetEvent::Message(m)) = (&mut self.world, &ev) {
                let scene = self.gfx.as_ref().and_then(|gfx| gfx.scene());
                session.on_spell_message(m, &game.units, scene);
            }
        }
        if let (Some(p), Some(in_world), NetEvent::Message(m)) = (probe, in_world, &ev) {
            let took = p.elapsed();
            if took.as_micros() >= 1000 {
                log::info!(target: "perf", "slow message {} (0x{:04X}): {:.1?}, {:.1?} of it in the world session", m.name(), m.opcode(), took, in_world);
            }
        }
        match ev {
            NetEvent::Status(s) => {
                self.login.push_log(format!("status: {s:?}"));
                // A login tried again takes a new store: have one ready.
                if matches!(s, Status::Failed(_)) {
                    self.tables_load.prepare();
                }
                // The character screen stays as it is when a character is refused (0x0162).
                if matches!(s, Status::Failed(_)) {
                    self.entering = None;
                    if self.lua.screen() == Screen::Character {
                        return;
                    }
                }
                self.login.status = s;
            }
            NetEvent::Log(l) => self.login.push_log(l),
            // The world session's.
            NetEvent::Arrived(_) => {}
            NetEvent::Progress(p) => self.on_progress(&p),
            NetEvent::Failed(f) => self.on_failure(&f),
            NetEvent::OneTimePassword => self.lua.one_time_password(),
            NetEvent::IpVerification => self.lua.ip_verification(),
            // Taken by the game state above.
            NetEvent::ServerTime(_) | NetEvent::RealmId(_) | NetEvent::Latency(_) => {}
            NetEvent::Realm { name, info, .. } => {
                if let Some(screen) = &self.characters {
                    screen.set_realm(name, info);
                }
            }
            // The list's message came right before ([`App::on_character_message`]): the state has it already, unless the
            // message did not decode whole. On the character screen the addons were told, too.
            NetEvent::Characters(chars) => {
                let Some(screen) = self.characters.clone() else { return };
                let known = screen.roster() == chars;
                if !known {
                    screen.set_roster(chars.clone());
                }
                let selected = self.login.selected.filter(|id| chars.iter().any(|c| c.id == *id));
                self.login.selected = selected.or(chars.first().map(|c| c.id));
                self.login.characters = chars;
                let roster = self.login.characters.clone();
                if self.lua.screen() != Screen::Character {
                    self.entering = None;
                    let login = &mut self.login;
                    self.lua.enter_character_select(&screen, |line| login.push_log(line));
                } else if !known {
                    self.lua.fire_character_events(&[charscreen::Event::CharacterList]);
                }
                if let Some(sel) = self.auto_enter.take() {
                    let ch = match sel.parse::<usize>() {
                        Ok(i) => roster.get(i),
                        Err(_) => roster.iter().find(|c| c.name.eq_ignore_ascii_case(&sel)),
                    };
                    if ch.is_some() {
                        self.ensure_game();
                    }
                    match (ch, &self.net) {
                        (Some(ch), Some(net)) => {
                            net.select_character(ch.id);
                            self.entering = Some(ch.id);
                        }
                        _ => log::warn!("OPENSTAR_AUTO_LOGIN: no character {sel:?}"),
                    }
                }
            }
            NetEvent::ChangeWorld(cw) => {
                log::info!(
                    "ChangeWorld: world {} at {:?} yaw {} pitch {}",
                    cw.world_id, cw.position, cw.yaw, cw.pitch
                );
                if let Some(id) = self.entering.take() {
                    self.login.selected = Some(id);
                }
                if let (Some(game), Some(ch)) = (
                    &self.game,
                    self.login.selected.and_then(|id| self.login.characters.iter().find(|c| c.id == id)),
                ) {
                    *game.info.character_name.borrow_mut() = ch.name.clone();
                    game.info.character_id.set(ch.id);
                    game.units.set_own_character(game.info.realm_id.get(), ch.id);
                    *game.info.character_names.borrow_mut() = self.login.characters.iter().map(|c| c.name.clone()).collect();
                }
                self.start_world(cw.world_id, cw.position, cw.yaw, false);
                self.login.world = Some(cw);
                // The client builds the in-game UI as the first 0x00AD creates the world (`FUN_1403e68f0` ->
                // `FUN_140538fd0`), before the player's unit is known. A later 0x00AD keeps the UI.
                // The documents' ready callbacks are left to the next frame's pump, by which time the messages that
                // came with the 0x00AD have made the player's unit, as in the client (`spec/rules/ui-lifecycle.md` §1.1).
                if let (Some(screen), Some(game)) = (&self.characters, &self.game) {
                    screen.set_units(Rc::clone(&game.units));
                }
                if self.lua.screen() != Screen::InGame {
                    self.start_ingame_ui();
                }
            }
            // In-world traffic: taken by the world session above.
            // Each 0x00F1 is answered with 0x00D5, before the session's 0x063B.
            NetEvent::InstanceSettings(_) => {
                if let Some(net) = &self.net {
                    net.send(&server_reports::option_flags(self.lua.cvars()));
                }
            }
            NetEvent::PlayerUnit(_)
            | NetEvent::MovementControl(_)
            | NetEvent::EntityCommand(_) => {}
            // The rest is taken by the game state above.
            NetEvent::Message(m) => {
                self.on_pregame_message(&m);
                self.on_character_message(&m);
            }
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        // The window mode the Video settings ask for (`video.rs`); `OPENSTAR_WINDOW_SIZE` and `OPENSTAR_CAPTURE`
        // keep a window instead.
        let video = video::Video::new(self.lua.cvars());
        let monitor = event_loop.primary_monitor().or_else(|| event_loop.available_monitors().next());
        let fullscreen =
            if video.fixed() { None } else { video::initial_fullscreen(&video.settings, monitor.as_ref()) };
        // `OPENSTAR_WINDOW_SIZE=<w>x<h>` (physical pixels) overrides the default
        // 1280×800, e.g. to match a reference screenshot's aspect in captures.
        let size: winit::dpi::Size = std::env::var("OPENSTAR_WINDOW_SIZE")
            .ok()
            .and_then(|s| {
                let (w, h) = s.split_once('x')?;
                Some(winit::dpi::PhysicalSize::new(w.trim().parse::<u32>().ok()?, h.trim().parse::<u32>().ok()?))
            })
            .or_else(|| monitor.as_ref().filter(|_| video::in_gamescope()).map(|m| m.size()))
            .map(Into::into)
            .unwrap_or_else(|| winit::dpi::LogicalSize::new(1280.0, 800.0).into());
        let screen = monitor.as_ref().map(|m| m.size());
        log::info!("window: {:?}, screen {screen:?}, gamescope {}", video.settings.mode, video::in_gamescope());
        let attrs = Window::default_attributes()
            .with_title("Openstar — WildStar (Vulkan)")
            .with_inner_size(size)
            .with_fullscreen(fullscreen);
        let attrs = icon::on_window(attrs, monitor.as_ref().map_or(1.0, |m| m.scale_factor()));
        let window = Arc::new(event_loop.create_window(attrs).expect("create window"));
        video.restore_window(&window);
        self.lua.set_display_modes(video::display_modes(window.current_monitor().or(monitor).as_ref()));

        // The graphics settings need the card's memory, for the preset of a first start.
        let cvars = self.lua.cvars();
        let graphics = |video_memory| {
            if let Some(machine) = graphics_preset::Machine::here(video_memory) {
                graphics_preset::apply(cvars, graphics_preset::level(&machine));
            }
            graphics::GraphicsSettings::read(cvars)
        };
        let mut gfx = match GfxContext::new(&window, video.settings.vsync, graphics) {
            Ok(g) => g,
            Err(e) => {
                self.failed = Some(e.context("Vulkan init failed"));
                event_loop.exit();
                return;
            }
        };
        if let Err(e) = gfx.init_ui(self.vfs.clone()) {
            self.login.push_log(format!("UI renderer unavailable: {e:#}"));
        }

        // Build the 3D PreGame scene (both backdrops) from mounted data.
        if let Some(fs) = &self.vfs {
            if let Err(e) = gfx.set_scene(fs) {
                self.login.push_log(format!("3D scene unavailable: {e}"));
            }
        }
        self.gfx = Some(gfx);
        // A world started before the window (`OPENSTAR_WORLD`).
        self.enter_scene_world();
        let gfx = self.gfx.take().expect("just set");

        let egui_state = egui_winit::State::new(
            self.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            None,
            None,
            None,
        );

        self.window = Some(window);
        self.video = Some(video);
        self.gfx = Some(gfx);
        self.egui_state = Some(egui_state);
        if std::env::var("OPENSTAR_CRASH").is_ok() {
            panic!("OPENSTAR_CRASH is set");
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        if let winit::event::DeviceEvent::MouseMotion { delta } = event {
            self.controller.others_used(Some(delta));
        }
        // The mouse's own movement, for the camera while a mouse look holds the cursor.
        if let (winit::event::DeviceEvent::MouseMotion { delta }, Some(session)) = (event, self.world.as_mut()) {
            session.mouse_motion(delta.0 as f32, delta.1 as f32);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _id: WindowId,
        event: WindowEvent,
    ) {
        // Drain network events into the client state and the UI.
        loop {
            let events: Vec<NetEvent> =
                self.net.as_ref().map(|h| h.events.try_iter().collect()).unwrap_or_default();
            if events.is_empty() {
                break;
            }
            let in_game = self.lua.screen() == Screen::InGame;
            let _t = frame_profile::span("net events");
            for ev in events {
                self.on_net_event(ev);
            }
            // What came while the in-game UI was built belongs to the same frame: the player's own messages are among
            // it, which the addons' documents count on (`spec/rules/ui-lifecycle.md` §1.1).
            if in_game || self.lua.screen() != Screen::InGame {
                break;
            }
        }
        // What the client counts as the player being there (`FUN_140047fc0`).
        if matches!(event, WindowEvent::KeyboardInput { .. } | WindowEvent::MouseInput { .. } | WindowEvent::CursorMoved { .. }) {
            self.input_at = std::time::Instant::now();
        }
        if matches!(event, WindowEvent::KeyboardInput { .. } | WindowEvent::MouseInput { .. } | WindowEvent::MouseWheel { .. }) {
            self.controller.others_used(None);
        }
        let input_span = (!matches!(event, WindowEvent::RedrawRequested)).then(|| frame_profile::span("input events"));

        if let WindowEvent::Touch(touch) = &event {
            self.controller.others_used(None);
            self.input_at = std::time::Instant::now();
            for event in touch_as_mouse(&mut self.finger, touch) {
                self.input_event(&event);
            }
            return;
        }

        // A script's cursor is not the system's.
        let mouse = matches!(event, WindowEvent::CursorMoved { .. } | WindowEvent::CursorLeft { .. } | WindowEvent::CursorEntered { .. });
        if DRAWS_CURSOR && mouse && self.controller.active() {
            self.system_cursor(&event);
        } else if !(mouse && self.controller.scripted()) {
            self.input_event(&event);
        }

        drop(input_span);
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                // `video.framerateMax`.
                if let Some(video) = self.video.as_mut() {
                    let _t = frame_profile::span("frame cap wait");
                    video.limit_frame();
                }
                self.draw_frame(event_loop)
            }
            WindowEvent::CursorEntered { .. } | WindowEvent::CursorLeft { .. } => self.cursors.forget(),
            WindowEvent::Focused(focused) => {
                // The system lets a confined cursor go with the focus: confine it anew when the focus is back.
                self.cursor_confined = false;
                if let Some(sound) = self.sound.as_mut() {
                    sound.set_focused(focused);
                }
            }
            WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
                // The confinement is to the window's old place.
                self.cursor_confined = false;
                if let (Some(video), Some(window)) = (self.video.as_ref(), self.window.as_ref()) {
                    video.record_window(window, self.lua.cvars());
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

/// Whether the controller's cursor is one of our own, drawn into the frame, and the system's is left where it is. On Linux a
/// window may not move the system's (Wayland), and what an X11 window's move of it does is up to the compositor.
const DRAWS_CURSOR: bool = cfg!(target_os = "linux");

/// The mouse events a touch stands for: the first finger down is the cursor and the left button, any other is nothing.
///
/// **DELIBERATE DEVIATION** (`docs/CONTROLLER.md`): for the Steam Deck's screen. The client knows no touch.
fn touch_as_mouse(finger: &mut Option<u64>, touch: &winit::event::Touch) -> Vec<WindowEvent> {
    use winit::event::{DeviceId, ElementState, MouseButton, TouchPhase};
    if *finger.get_or_insert(touch.id) != touch.id {
        return Vec::new();
    }
    let device_id = DeviceId::dummy();
    let mut events = vec![WindowEvent::CursorMoved { device_id, position: touch.location }];
    let state = match touch.phase {
        TouchPhase::Started => ElementState::Pressed,
        TouchPhase::Moved => return events,
        TouchPhase::Ended | TouchPhase::Cancelled => {
            *finger = None;
            ElementState::Released
        }
    };
    events.push(WindowEvent::MouseInput { device_id, state, button: MouseButton::Left });
    events
}

/// The two servers of the login screen's `AuthString` (`"%s -- %s"`, `FUN_140036cf0`): the platform's and the login
/// server.
fn server_line(cfg: &ServerConfig) -> String {
    format!("{0}:{1} -- {0}:{2}", cfg.host, cfg.sts_port, cfg.port)
}

/// Whether this start plays the logos and the trailer (`FUN_1400531c0`): the first one, until they have run out or been
/// skipped. **PROVISIONAL**: the start of the client's Chinese version (`DAT_140c635f0 + 0x1708` = 1), with pictures and
/// the trailer, is not built. `OPENSTAR_START_MOVIES=1` or `0` decides for itself; without it a start that a switch
/// drives, or takes somewhere, has none.
fn plays_start_up(lua: &LuaHost) -> bool {
    if let Ok(v) = std::env::var("OPENSTAR_START_MOVIES") {
        return v.trim() == "1";
    }
    let driven = [
        "OPENSTAR_CAPTURE", "OPENSTAR_WORLD", "OPENSTAR_AUTO_LOGIN", "OPENSTAR_FAKE_CHARACTERS", "OPENSTAR_FAKE_LOGIN",
        "OPENSTAR_LUA_SCRIPT", "OPENSTAR_DRIVEN", "OPENSTAR_MOVIE",
    ];
    let played = matches!(lua.cvars().borrow().value(movie_rules::INTRO_PLAYED), Some(openstar_lua::CVar::Bool(true)));
    !played && driven.iter().all(|v| std::env::var_os(v).is_none())
}

/// `GameFormula` 1125's `datafloat0` (`FUN_14001c8c0`).
fn movie_loudness(fs: &FileSystem) -> Option<f32> {
    let table = openstar_vfs::tbl::Tbl::parse(&fs.read("ClientData://DB/GameFormula.tbl").ok()?).ok()?;
    Some(table.get_single(table.record_for_id(movie_rules::LOUDNESS_FORMULA)?, table.field_index("datafloat0")?))
}

/// `OPENSTAR_FAKE_REALMS=1`: a realm list to look at the realm-select screen with, without a server.
fn fake_realms() -> Option<openstar_protocol::wire::RealmList> {
    use openstar_protocol::wire::{RealmEntry, RealmList, RealmMessageGroup, RealmNote};
    std::env::var_os("OPENSTAR_FAKE_REALMS")?;
    let realm = |realm_id, name: &str, pvp, status, population, characters, last: &str| RealmEntry {
        realm_id,
        name: name.into(),
        unknown_18: pvp,
        unknown_1c: status,
        unknown_20: population,
        note: RealmNote { unknown_4: characters, text: last.into(), ..Default::default() },
        ..Default::default()
    };
    Some(RealmList {
        realms: vec![
            realm(1, "Entity", 0, 4, 1, 3, "Kyrelle"),
            realm(2, "Warhound", 1, 4, 3, 1, "Draznul"),
            realm(3, "Jabbit", 0, 3, 0, 0, ""),
            realm(4, "Luminai", 0, 2, 2, 0, ""),
            realm(5, "Caretaker", 0, 1, 0, 0, ""),
        ],
        messages: vec![RealmMessageGroup { unknown_0: 0, messages: vec!["Welcome to Nexus".into()] }],
        ..Default::default()
    })
}

/// Mount the configured game-data folder. Fails, naming the folder and
/// where that choice came from, when it cannot be mounted or holds no
/// archives.
fn mount_data(data: &DataConfig) -> anyhow::Result<FileSystem> {
    let (dir, source) = data.resolve_data_dir_with_source();
    let help = "set data_path in config/client.toml (or OPENSTAR_DATA_PATH) to the \
                WildStar 'Patch' folder, the one holding ClientData.index";
    let fs = FileSystem::mount(&dir).map_err(|e| {
        anyhow::anyhow!("cannot mount game data from {} ({source}): {e}\n{help}", dir.display())
    })?;
    for w in fs.warnings() {
        log::warn!("data: {w}");
    }
    if fs.archives().is_empty() {
        anyhow::bail!("no game data archives in {} ({source})\n{help}", dir.display());
    }
    let summary: Vec<String> = fs
        .archives()
        .iter()
        .map(|a| format!("{} ({} files)", a.name(), a.file_count()))
        .collect();
    log::info!("mounted {}: {}", dir.display(), summary.join(", "));
    Ok(fs)
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let window = config::opens_window(args.iter().map(String::as_str));
    crash::start(window || args.iter().any(|a| a == "--headless"));
    // A panic is caught for the player to be told once the window is gone.
    let result = std::panic::catch_unwind(run);
    crash::end(result, window)
}

fn run() -> anyhow::Result<()> {
    let cfg = ServerConfig::load_or_default(CONFIG_PATH);
    let data_cfg = DataConfig::load(CONFIG_PATH)?;

    // Dev tool: `--dump-costume <race> <sex>` assembles a character's costume
    // from the mounted data and prints it (no window). Verifies the costume chain
    // against real data headlessly.
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--dump-costume") {
        let race: u8 = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(1);
        let sex: u8 = args.get(i + 2).and_then(|s| s.parse().ok()).unwrap_or(0);
        return dump_costume(&data_cfg, race, sex);
    }
    // Dev tool: `--dump-customization [<race> <sex> [<faction>] [<look>]]` prints
    // what the create screen offers a race and sex, and what a look sends.
    if let Some(i) = args.iter().position(|a| a == "--dump-customization") {
        return customize_dump::dump(&FileSystem::mount(data_cfg.resolve_data_dir())?, &args[i + 1..]);
    }
    // Dev tool: `--dump-atlas <race> <sex> <out_dir>` assembles the costume and
    // writes the composited skin atlas (colour + normal) as raw RGBA8 files, for
    // off-line inspection of what the character is actually textured with.
    if let Some(i) = args.iter().position(|a| a == "--dump-atlas") {
        let race: u8 = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(1);
        let sex: u8 = args.get(i + 2).and_then(|s| s.parse().ok()).unwrap_or(0);
        let out = args.get(i + 3).cloned().unwrap_or_else(|| ".".into());
        return dump_atlas(&data_cfg, race, sex, &out);
    }
    // Dev tool: `--dump-account <email> <password>` logs in against the live server
    // via the real net stack, then dumps each returned character's costume (no
    // window). Exercises the REAL appearance-data path, unlike `--dump-costume`
    // which uses the offline `CharacterCustomization` defaults.
    if let Some(i) = args.iter().position(|a| a == "--dump-account") {
        let email = args.get(i + 1).cloned().unwrap_or_default();
        let password = args.get(i + 2).cloned().unwrap_or_default();
        return dump_account(&cfg, &data_cfg, &email, &password);
    }
    // Dev tool: `--dump-change-world <email> <password> [<character index>]`
    // logs in, enters the world with that character (default the first) and
    // prints the decoded 0x00AD WorldEntryPrepare with its World.tbl row (no window).
    // This really enters the world on the server.
    if let Some(i) = args.iter().position(|a| a == "--dump-change-world") {
        let email = args.get(i + 1).cloned().unwrap_or_default();
        let password = args.get(i + 2).cloned().unwrap_or_default();
        let index = args.get(i + 3).and_then(|s| s.parse().ok()).unwrap_or(0);
        return dump_change_world(&cfg, &data_cfg, &email, &password, index);
    }
    // `--headless [<email> <password>] [options]`: log in, enter the world,
    // load the in-game UI and take movement commands from stdin or a script,
    // with no window (see `headless.rs`). This really enters the world.
    if let Some(i) = args.iter().position(|a| a == "--headless") {
        let opts = headless::Options::parse(&args[i + 1..])?;
        return headless::run(&cfg, &data_cfg, opts);
    }
    // Dev tool: `--dump-spawn <world id> <x> <y> <z>` prints the spawn report
    // of `--dump-change-world` for a given position, offline.
    if let Some(i) = args.iter().position(|a| a == "--dump-spawn") {
        let num = |k: usize| args.get(i + k).and_then(|s| s.parse::<f32>().ok());
        let (Some(world), Some(x), Some(y), Some(z)) = (num(1), num(2), num(3), num(4)) else {
            anyhow::bail!("usage: --dump-spawn <world id> <x> <y> <z>");
        };
        let fs = FileSystem::mount(data_cfg.resolve_data_dir())?;
        print_spawn(&fs, world as u32, [x, y, z]);
        return Ok(());
    }
    // Dev tool: `--nav-walk <world id> <x> <y> <z> ...` plans walks over the walkable grid and tries them with the
    // client's mover, offline (`nav_walk.rs`).
    if let Some(i) = args.iter().position(|a| a == "--nav-walk") {
        return nav_walk::run(Arc::new(FileSystem::mount(data_cfg.resolve_data_dir())?), &args[i + 1..]);
    }
    // Dev tool: `--texture-memory <world id> <x> <z> [<distance>]` sizes up the textures of a place (`texture_report.rs`),
    // offline.
    if let Some(i) = args.iter().position(|a| a == "--texture-memory") {
        return texture_report::run(Arc::new(FileSystem::mount(data_cfg.resolve_data_dir())?), &args[i + 1..]);
    }
    // Dev tool: `--ui-bench <units> [<frames>] [<Creature2 id>,...]` times the in-game UI with that many units in view
    // (`ui_bench.rs`), offline and with no window.
    if let Some(i) = args.iter().position(|a| a == "--ui-bench") {
        return ui_bench::run(Arc::new(FileSystem::mount(data_cfg.resolve_data_dir())?), &args[i + 1..]);
    }
    // Dev tool: `--dump-movie [<BinkMovie.tbl id or path>]` prints what a movie's header says (`movies.rs`), offline.
    if let Some(i) = args.iter().position(|a| a == "--dump-movie") {
        return movies::dump(&FileSystem::mount(data_cfg.resolve_data_dir())?, args.get(i + 1).map(String::as_str));
    }
    // Dev tool: `--dump-backdrop` prints the skies and props of the PreGame map's places (no window).
    if args.iter().any(|a| a == "--dump-backdrop") {
        return dump_backdrop(&data_cfg);
    }
    // Dev tool: `--dump-particles <m3 path> [<seconds>]` runs a model's particle emitters at the origin and prints
    // their live counts and boxes (`particles.rs`), offline.
    if let Some(i) = args.iter().position(|a| a == "--dump-particles") {
        let Some(path) = args.get(i + 1) else { anyhow::bail!("usage: --dump-particles <m3 path> [<seconds>]") };
        let seconds = args.get(i + 2).and_then(|s| s.parse().ok()).unwrap_or(2.0);
        let fs = FileSystem::mount(data_cfg.resolve_data_dir())?;
        return particles::dump(&fs, path, seconds);
    }
    // Dev tool: `--gen-natives-todo <out.md>` writes the library natives roadmap (`natives_todo.rs`), offline.
    if let Some(i) = args.iter().position(|a| a == "--gen-natives-todo") {
        let out = args.get(i + 1).map_or("docs/LUA_NATIVES_TODO.md", String::as_str);
        let fs = std::sync::Arc::new(FileSystem::mount(data_cfg.resolve_data_dir())?);
        return natives_todo::generate(fs, std::path::Path::new(out));
    }

    // Dev tool: `--gen-events-todo <out.md>` writes the list of the events the addons wait for (`events_todo.rs`),
    // offline.
    if let Some(i) = args.iter().position(|a| a == "--gen-events-todo") {
        let out = args.get(i + 1).map_or("docs/LUA_EVENTS_TODO.md", String::as_str);
        let fs = FileSystem::mount(data_cfg.resolve_data_dir())?;
        return events_todo::generate(&fs, std::path::Path::new(out));
    }

    // The windowed client has its own launch arguments. In particular,
    // --headless already parses its own --host and sign-in options above.
    let cfg = config::server_for_launch(
        cfg, args.iter().skip(1).map(String::as_str), std::env::var_os("OPENSTAR_AUTO_LOGIN").is_some(),
    )?;
    log::info!("server target {}:{}", cfg.host, cfg.port);

    // The screens are the game's own UI addons, read from the archives:
    // without them there is nothing to show, so stop here with the path.
    let fs = mount_data(&data_cfg)?;

    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new(cfg, fs);
    if let Some(dir) = config::plugins_dir() {
        app.plugins = openstar_plugins::Plugins::load(&dir, &data_cfg.plugins);
    }
    event_loop.run_app(&mut app)?;
    app.failed.take().map_or(Ok(()), Err)
}

/// Print what the PreGame map has at the scripts' places (dev tool; see `--dump-backdrop`).
fn dump_backdrop(data_cfg: &DataConfig) -> anyhow::Result<()> {
    use backdrop::Backdrop;
    let fs = FileSystem::mount(data_cfg.resolve_data_dir())?;
    for b in Backdrop::ALL {
        println!("{b:?}: sky {} = {:?}", b.sky_id(), backdrop::sky_path(&fs, b.sky_id()));
    }
    for p in backdrop::load_props(&fs) {
        let pos = glam::Vec3::from_array(p.position);
        let near: Vec<_> = Backdrop::ALL
            .into_iter()
            .filter(|b| (pos - b.anchor()).length() < backdrop::CAMERA_FAR * 2.0)
            .collect();
        if !near.is_empty() && !p.path.is_empty() {
            println!("prop {:?} {:.2?} s={:.3} {}", near, p.position, p.scale, p.path);
        }
    }
    Ok(())
}

/// Assemble and print a character's costume (dev tool; see `--dump-costume`).
fn dump_costume(data_cfg: &DataConfig, race: u8, sex: u8) -> anyhow::Result<()> {
    let dir = data_cfg.resolve_data_dir();
    let fs = FileSystem::mount(&dir)?;
    let ch = Character {
        id: 0,
        name: "probe".into(),
        sex,
        race,
        ..sample_characters().into_iter().next().unwrap()
    };
    print_costume(&fs, &ch);
    Ok(())
}

/// Assemble a character and write its composited skin atlas (colour + normal) as
/// raw RGBA8 (`width x height x 4`) files, named `<race>_<sex>.color.<w>x<h>.rgba`
/// (dev tool; see `--dump-atlas`). View by converting the raw buffer to a PNG.
fn dump_atlas(data_cfg: &DataConfig, race: u8, sex: u8, out_dir: &str) -> anyhow::Result<()> {
    let dir = data_cfg.resolve_data_dir();
    let fs = FileSystem::mount(&dir)?;
    let ch = Character {
        id: 0,
        name: "probe".into(),
        sex,
        race,
        ..sample_characters().into_iter().next().unwrap()
    };
    let costume = costume::assemble_appearance(&fs, &costume::Appearance::of(&ch))
        .ok_or_else(|| anyhow::anyhow!("could not assemble costume for race {race} sex {sex}"))?;
    let skin = costume
        .skin
        .ok_or_else(|| anyhow::anyhow!("no skin atlas was built (fell back to embedded textures)"))?;
    std::fs::create_dir_all(out_dir)?;
    for (kind, buf) in [("color", &skin.color[0]), ("normal", &skin.normal[0])] {
        let path = format!(
            "{out_dir}/r{race}_s{sex}.{kind}.{}x{}.rgba",
            skin.width, skin.height
        );
        std::fs::write(&path, buf)?;
        println!("wrote {path} ({} bytes)", buf.len());
    }
    Ok(())
}

/// Log in against the live server with `email`/`password`, then dump each returned
/// character's costume (dev tool; see `--dump-account`). Exercises the real
/// appearance-data path rather than the offline customization defaults.
fn dump_account(
    cfg: &ServerConfig,
    data_cfg: &DataConfig,
    email: &str,
    password: &str,
) -> anyhow::Result<()> {
    let dir = data_cfg.resolve_data_dir();
    let fs = FileSystem::mount(&dir)?;

    let (_handle, characters) = login_for_characters(cfg, email, password)?;

    println!("\n=== {} character(s) ===", characters.len());
    for ch in &characters {
        println!(
            "\n# {} (id {}, race {}, sex {}, level {})",
            ch.name, ch.id, ch.race, ch.sex, ch.level
        );
        let mut vis: Vec<_> = ch
            .appearance
            .iter()
            .map(|v| (v.slot, v.display_id))
            .collect();
        vis.sort();
        println!("  appearance slots: {vis:?}");
        let gear: Vec<_> = ch.gear.iter().map(|v| (v.slot, v.display_id, v.colour_set_id, v.dye_data)).collect();
        println!("  gear (slot, display, colour set, dye): {gear:?}");
        customize_dump::check_roster(&fs, ch);
        print_costume(&fs, ch);
    }
    Ok(())
}

/// Log in through the real net stack and wait for the character list (dev
/// tools). The handle is returned so the session stays open.
fn login_for_characters(
    cfg: &ServerConfig,
    email: &str,
    password: &str,
) -> anyhow::Result<(NetHandle, Vec<Character>)> {
    login_keeping_messages(cfg, email, password).map(|login| (login.handle, login.characters))
}

/// What [`login_keeping_messages`] returns.
pub(crate) struct Login {
    pub handle: NetHandle,
    pub characters: Vec<Character>,
    /// The messages that arrived before the character list (the account's state the client keeps for the whole
    /// session, such as 0x097F AccountTier).
    pub messages: Vec<openstar_protocol::wire::AnyMessage>,
    /// 0x0117 CharacterList's server `FILETIME` and the client's when it arrived, if it did.
    pub server_time: Option<(u64, u64)>,
    /// 0x03DB's realm name and `realm_token`, if it arrived.
    pub realm: Option<(String, u32)>,
    /// The realm's id, from the login or the character list.
    pub realm_id: Option<u16>,
}

/// [`login_for_characters`], also returning the messages that arrived before the character list and the server
/// time the character list carries.
fn login_keeping_messages(cfg: &ServerConfig, email: &str, password: &str) -> anyhow::Result<Login> {
    println!("connecting to {}:{} as {email}", cfg.host, cfg.port);
    let handle = openstar_net::connect(cfg.clone());
    handle.submit_credentials(email.to_string(), password.to_string());
    await_characters(handle)
}

/// Pump events until characters arrive, the session fails, or we time out.
fn await_characters(handle: NetHandle) -> anyhow::Result<Login> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let mut messages = Vec::new();
    let mut server_time = None;
    let mut realm = None;
    let mut realm_id = None;
    let characters = loop {
        if std::time::Instant::now() >= deadline {
            anyhow::bail!("timed out waiting for character list");
        }
        match handle.events.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok(NetEvent::Characters(chars)) => break chars,
            Ok(NetEvent::Message(m)) => messages.push(*m),
            Ok(NetEvent::ServerTime(t)) => server_time = Some(wall_clock::server_time_sample(t)),
            Ok(NetEvent::Realm { name, token, .. }) => realm = Some((name, token)),
            Ok(NetEvent::RealmId(id)) => realm_id = Some(id),
            Ok(NetEvent::Log(m)) => println!("  [net] {m}"),
            Ok(NetEvent::Status(Status::Failed(e))) => anyhow::bail!("login failed: {e}"),
            Ok(NetEvent::OneTimePassword | NetEvent::IpVerification) => {
                anyhow::bail!("the account asks for a verification code, which only the login screen can take")
            }
            Ok(NetEvent::Status(s)) => println!("  [net] status {s:?}"),
            Ok(_) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                anyhow::bail!("net thread ended before returning characters")
            }
        }
    };
    Ok(Login { handle, characters, messages, server_time, realm, realm_id })
}

/// Enter the world with character `index` and print the decoded
/// 0x00AD WorldEntryPrepare next to the character list's saved location and the
/// world's `World.tbl` row (dev tool; see `--dump-change-world`).
fn dump_change_world(
    cfg: &ServerConfig,
    data_cfg: &DataConfig,
    email: &str,
    password: &str,
    index: usize,
) -> anyhow::Result<()> {
    let fs = FileSystem::mount(&data_cfg.resolve_data_dir())?;
    let (handle, characters) = login_for_characters(cfg, email, password)?;

    println!("\n=== {} character(s) ===", characters.len());
    for (i, ch) in characters.iter().enumerate() {
        println!(
            "  [{i}] {} (id {}): world {} zone {} at {:?} yaw {} pitch {}",
            ch.name, ch.id, ch.world_id, ch.world_zone_id, ch.position, ch.yaw, ch.pitch
        );
    }
    let ch = characters
        .get(index)
        .ok_or_else(|| anyhow::anyhow!("no character at index {index}"))?;
    println!("\nentering world with [{index}] {}", ch.name);
    handle.select_character(ch.id);

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let mut change: Option<ChangeWorld> = None;
    loop {
        if std::time::Instant::now() >= deadline {
            break;
        }
        match handle.events.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok(NetEvent::ChangeWorld(cw)) => change = Some(cw),
            Ok(NetEvent::Log(m)) => println!("  [net] {m}"),
            Ok(NetEvent::Status(Status::InWorld)) => {
                println!("  [net] status InWorld");
                break;
            }
            Ok(NetEvent::Status(Status::Failed(e))) => anyhow::bail!("entering world failed: {e}"),
            Ok(NetEvent::Status(s)) => println!("  [net] status {s:?}"),
            Ok(_) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    handle.disconnect();

    let cw = change.ok_or_else(|| anyhow::anyhow!("no 0x00AD WorldEntryPrepare received"))?;
    println!("\n=== 0x00AD WorldEntryPrepare ===");
    println!("  world_id  {}", cw.world_id);
    println!("  position  {:?}", cw.position);
    println!("  yaw/pitch {} / {}", cw.yaw, cw.pitch);
    println!(
        "  vs character list: world {} at {:?} yaw {} pitch {}",
        ch.world_id, ch.position, ch.yaw, ch.pitch
    );
    let field = |f: &str| {
        backdrop::table_string(&fs, "ClientData://DB/World.tbl", cw.world_id, f)
            .unwrap_or_else(|| "-".into())
    };
    println!("\n=== World.tbl row {} ===", cw.world_id);
    for f in ["assetPath", "screenPath", "screenModelPath"] {
        println!("  {f:16} {}", field(f));
    }

    print_spawn(&fs, cw.world_id, cw.position);
    Ok(())
}

/// Where a spawn position falls in its world: tile, terrain height under it,
/// and whether it lies inside the world's `chunkBounds` (`--dump-change-world`
/// and `--dump-spawn`).
fn print_spawn(fs: &FileSystem, world_id: u32, position: [f32; 3]) {
    // The spawn should stand on the terrain (or on a structure above it) and
    // inside the world's chunkBounds: (minX, minZ, maxX, maxZ) in 32-unit
    // chunks counted from the grid corner (docs/WORLD_LOADING.md).
    let [x, y, z] = position;
    println!("\n=== Spawn in world {world_id} at {position:?} ===");
    match area::tile_at(x, z) {
        Some((tx, tz)) => println!("  tile      {tz:02x}{tx:02x}"),
        None => println!("  tile      outside the map grid"),
    }
    if let Some(asset) = backdrop::world_asset_path(fs, world_id) {
        match area::terrain_height(fs, &asset, x, z) {
            Some(h) => println!("  terrain   {h:.2} (spawn y {y:.2}, {:+.2} above)", y - h),
            None => println!("  terrain   none under the spawn"),
        }
        println!("  zone      {} (WorldZone.tbl, terrain)", area::terrain_zone(fs, &asset, x, z));
    }
    let bounds = fs
        .read("ClientData://DB/World.tbl")
        .ok()
        .and_then(|b| Tbl::parse(&b).ok())
        .and_then(|t| {
            let rec = t.record_for_id(world_id)?;
            let get = |f: &str| t.field_index(f).map(|i| t.get_uint(rec, i));
            Some([get("chunkBounds00")?, get("chunkBounds01")?, get("chunkBounds02")?, get("chunkBounds03")?])
        });
    if let Some([x0, z0, x1, z1]) = bounds {
        let chunk = |c: f32| (c / area::CELL_SIZE).floor() as i64 + 1024;
        let (cx, cz) = (chunk(x), chunk(z));
        let inside = (x0 as i64..=x1 as i64).contains(&cx) && (z0 as i64..=z1 as i64).contains(&cz);
        println!("  chunk     ({cx}, {cz}); chunkBounds x {x0}..{x1} z {z0}..{z1}: {}",
            if inside { "inside" } else { "OUTSIDE" });
    }
}

/// Assemble `ch`'s costume from `fs` and print the body + pieces + per-submesh
/// region texture resolution (shared by `--dump-costume` and `--dump-account`).
fn print_costume(fs: &FileSystem, ch: &Character) {
    match costume::assemble_appearance(fs, &costume::Appearance::of(ch)) {
        Some(c) => {
            match &c.skin {
                Some(s) => println!(
                    "body: {} verts, {} bones, {} submeshes; skin atlas {}x{} (color+normal)",
                    c.body.vertices.len(),
                    c.body.bones.len(),
                    c.body.submeshes.len(),
                    s.width,
                    s.height,
                ),
                None => println!(
                    "body: {} verts, {} bones, {} submeshes; no skin atlas (embedded textures)",
                    c.body.vertices.len(),
                    c.body.bones.len(),
                    c.body.submeshes.len(),
                ),
            }
            println!("the skin's and the armour's atlas repeat {:?} times a metre", c.atlas_densities());
            println!("pieces: {}", c.pieces.len());
            for p in &c.pieces {
                let nbones = p.model.bones.len();
                let max_idx = p
                    .model
                    .vertices
                    .iter()
                    .flat_map(|v| v.bone_indices)
                    .max()
                    .unwrap_or(0);
                let oob = p
                    .model
                    .vertices
                    .iter()
                    .filter(|v| v.bone_indices.iter().any(|&b| b as usize >= nbones))
                    .count();
                let zero_w = p
                    .model
                    .vertices
                    .iter()
                    .filter(|v| v.bone_weights.iter().sum::<f32>() < 0.001)
                    .count();
                let (ymin, ymax) = p
                    .model
                    .vertices
                    .iter()
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
                        (lo.min(v.position[1]), hi.max(v.position[1]))
                    });
                println!(
                    "  slot {}: {} verts, {nbones} bones, max bone_idx {max_idx}, {oob} oob, {zero_w} zero-weight, raw y {ymin:.2}..{ymax:.2}",
                    p.slot,
                    p.model.vertices.len(),
                );
            }
            println!("--- posed bounds (idle t=500ms) ---");
            scene::debug_costume_bounds(&c, 500.0);
        }
        None => println!("no costume (base body did not resolve)"),
    }
}

/// Whether an egui overlay takes this event from the game's UI and the world: keys while one of its
/// text fields has focus, and presses and the wheel over one of its windows. Cursor moves and button releases
/// always reach the UI, so its hover and drags end.
fn egui_wants_event(ctx: &egui::Context, event: &WindowEvent) -> bool {
    match event {
        WindowEvent::KeyboardInput { .. } | WindowEvent::Ime(_) => ctx.wants_keyboard_input(),
        WindowEvent::MouseInput { state: winit::event::ElementState::Pressed, .. } | WindowEvent::MouseWheel { .. } => {
            ctx.is_pointer_over_area()
        }
        _ => false,
    }
}

/// The dev log (F8), docked at the bottom over the scene.
fn draw_log(ctx: &egui::Context, login: &LoginState) {
    let frame = egui::Frame::none()
        .fill(egui::Color32::from_black_alpha(170))
        .inner_margin(6.0);
    egui::TopBottomPanel::bottom("log_panel")
        .frame(frame)
        .resizable(true)
        .default_height(120.0)
        .show(ctx, |ui| {
            ui.label(egui::RichText::new(format!("Log — {:?}", login.status)).strong());
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                for line in &login.log {
                    ui.monospace(line);
                }
            });
        });
}

/// The world's input listener for a targeting action (`FUN_1404d7a10`, `openstar_lua::targeting`).
/// One input action the bindings dispatched in the world: the session's own (moving, the camera), targeting, the
/// action bar slots, the interface toggles and the Apollo event the world's listener fires for it.
fn world_action(
    ev: openstar_lua::input_dispatch::ActionEvent,
    session: &mut play::WorldSession,
    game: &ingame_ui::GameState,
    lua: &mut LuaHost,
    now_ms: u64,
) {
    // A cinematic hears Escape first, and leaves the rest nothing (`FUN_1404d7a10`, `FUN_1404d8a90`).
    if ev.action == openstar_lua::input_dispatch::ACTION_ESCAPE && session.escape_cinematic(ev.down) || session.is_locked() {
        return;
    }
    let input = game.units.key_bindings();
    session.input_action(&ev, input);
    let queue_max_ms = openstar_lua::action_bar::ActionBarSettings::read(lua.cvars()).queue_max_ms;
    session.dash_action(&ev, &game.units, queue_max_ms);
    input.set_mouse_look(session.mouse_captured());
    if let Some(action) = openstar_lua::targeting::target_action(ev.action, ev.down) {
        let targeting = openstar_lua::targeting::TargetingSettings::read(lua.cvars());
        target_action(&game.units, session, input, targeting, action, ev.down);
    }
    // Actions 49..=96: the action bar slots.
    if let Some(slot) = openstar_lua::action_bar::slot_of_action(ev.action) {
        let bar = openstar_lua::action_bar::ActionBarSettings::read(lua.cvars());
        game.units.action_bar_key(slot, ev.down, bar, now_ms);
    }
    if openstar_lua::action_bar::is_bar_action(ev.action) {
        let bar = openstar_lua::action_bar::ActionBarSettings::read(lua.cvars());
        game.units.shortcut_bar_key(ev.action, ev.down, bar, now_ms);
    }
    match ev.action {
        openstar_lua::action_bar::INNATE_ACTION => {
            let bar = openstar_lua::action_bar::ActionBarSettings::read(lua.cvars());
            game.units.innate_key(ev.down, bar, now_ms);
        }
        play::ACTION_DISMOUNT => game.units.dismount_key(ev.held_down()),
        openstar_lua::action_bar::MOUNT_ACTION => {
            let bar = openstar_lua::action_bar::ActionBarSettings::read(lua.cvars());
            game.units.mount_key(ev.held_down(), bar, now_ms);
        }
        openstar_lua::action_bar::GADGET_ACTION | openstar_lua::action_bar::POTION_ACTION => {
            let bar = openstar_lua::action_bar::ActionBarSettings::read(lua.cvars());
            game.units.item_key(ev.action, ev.held_down(), bar, now_ms);
        }
        openstar_lua::communicator::ACTION_COMMUNICATOR => game.units.call_contact(None),
        openstar_lua::interface::ACTION_TOGGLE_INTERFACE => game.units.toggle_interface(),
        // `FUN_1404d7a10` case 0x30: as the key comes up, or at once for a binding that has no release.
        openstar_lua::action_bar::OBJECTIVE_ACTION if !ev.held_down() && ev.down == ev.is_click() => {
            game.units.objective_key();
        }
        openstar_lua::loot::ACTION_VACUUM_LOOT if ev.down => {
            game.units.vacuum_loot();
        }
        200..=203 => game.units.stun_breakout_key(ev.action, ev.down),
        play::ACTION_TOGGLE_WALK => play::toggle_walk(lua.cvars()),
        play::ACTION_TOGGLE_WEAPONS => session.toggle_weapon(&game.units),
        openstar_lua::input_dispatch::ACTION_ESCAPE => lua.escape(ev.down),
        _ => {}
    }
    if let Some(name) = openstar_lua::input_dispatch::apollo_event(ev.action, ev.down) {
        lua.fire(name, ());
    }
}

/// An input action a controller's button began or ended: as [`world_action`] has it, but for what differs with a
/// controller (`docs/CONTROLLER.md`). Its targets are picked in a cone the way the camera looks, an attack with no target
/// takes one first, and letting go of a button held longer than a tap leaves the ground circle armed.
fn pad_action(
    ev: openstar_lua::input_dispatch::ActionEvent,
    session: &mut play::WorldSession,
    game: &ingame_ui::GameState,
    lua: &mut LuaHost,
    settings: &controller::Settings,
    now_ms: u64,
) {
    use openstar_lua::targeting::{Cone, TabFilter, TargetAction};
    let units = &game.units;
    if session.is_locked() {
        return world_action(ev, session, game, lua, now_ms);
    }
    let in_sight = |filter| {
        let list = session.cone_units(&|id| units.tab_candidate(id, filter));
        for u in &list {
            log::debug!(target: "targeting", "in sight: {} at {:.0} degrees, {:.1} m", u.id, u.angle.to_degrees(), u.distance);
        }
        list
    };
    let slot = openstar_lua::action_bar::slot_of_action(ev.action);
    match openstar_lua::targeting::target_action(ev.action, ev.down) {
        Some(TargetAction::Tab { filter, forward }) => {
            if let Some(id) = settings.cone.next(&in_sight(filter), units.player_target(), forward) {
                units.target_unit(id);
            }
            return;
        }
        Some(TargetAction::Nearest(filter)) => {
            // The one under the crosshair, whoever it is, for the button that is to give an enemy.
            let over = units.crosshair_over();
            if over != 0 && (filter.hostile || units.tab_candidate(over, filter)) {
                units.target_unit(over);
                return;
            }
            let list = in_sight(filter);
            let nearest = || {
                let near = list.iter().filter(|u| u.distance <= settings.cone.range);
                near.min_by(|a, b| a.distance.total_cmp(&b.distance)).map(|u| u.id)
            };
            if let Some(id) = settings.cone.best(&list).or_else(nearest) {
                units.target_unit(id);
            }
            return;
        }
        _ => {}
    }
    if let Some(reach) = slot.filter(|_| ev.down && settings.auto_target).and_then(|s| units.slot_wants_enemy(s)) {
        // Not the neutral ones: a press is not to start a fight with them.
        let hostile = TabFilter { hostile: true, neutral: false, friendly: false };
        let range = if reach > 0.0 { reach.min(settings.cone.range) } else { settings.cone.range };
        let list = in_sight(hostile);
        let under_crosshair = list.iter().find(|u| u.id == units.crosshair_over() && u.distance <= range).map(|u| u.id);
        if let Some(id) = under_crosshair.or_else(|| (Cone { range, ..settings.cone }).best(&list)) {
            units.target_unit(id);
        }
    }
    let armed = units.ground_reticle().filter(|_| !ev.down);
    world_action(ev, session, game, lua, now_ms);
    // With hold-to-continue a release never casts, so a circle that went with it was given up.
    let holds = || openstar_lua::action_bar::ActionBarSettings::read(lua.cvars()).hold_to_continue;
    if let Some(reticle) = armed.filter(|_| units.ground_reticle().is_none() && slot.is_some() && holds()) {
        units.keep_reticle(reticle);
    }
}

fn target_action(
    units: &openstar_lua::Units,
    session: &play::WorldSession,
    input: &openstar_lua::keybinding::KeyBindings,
    settings: openstar_lua::targeting::TargetingSettings,
    action: openstar_lua::targeting::TargetAction,
    down: bool,
) {
    use openstar_lua::targeting::{pick_tab_target, ClickOutcome, TargetAction};
    let outcome = match action {
        // The ground reticle's, before anything is targeted.
        TargetAction::Select if units.reticle_clicked() => ClickOutcome::Done,
        TargetAction::Select => {
            units.select(settings.sticky_targeting, settings.mouse_turning(input), session.auto_looking());
            if units.clicks_world() {
                units.world_clicked(session.world_under_cursor());
            }
            ClickOutcome::Done
        }
        TargetAction::MouseInteract => units.mouse_interact(),
        TargetAction::HostileInteract => units.hostile_interact(settings.mouse_looking(input)),
        TargetAction::Interact => ClickOutcome::Interact,
        TargetAction::TargetSelf => {
            units.target_self();
            ClickOutcome::Done
        }
        TargetAction::Party(n) => {
            units.target_party(n);
            ClickOutcome::Done
        }
        TargetAction::Tab { filter, forward } => {
            let (list, player) = session.tab_units(&|id| units.tab_candidate(id, filter));
            if let Some(id) = pick_tab_target(&list, player, units.player_target(), false, forward) {
                units.target_unit(id);
            }
            ClickOutcome::Done
        }
        TargetAction::Nearest(filter) => {
            let (list, player) = session.tab_units(&|id| units.tab_candidate(id, filter));
            if let Some(id) = pick_tab_target(&list, player, units.player_target(), true, true) {
                units.target_unit(id);
            }
            ClickOutcome::Done
        }
        TargetAction::Assist => {
            units.assist();
            ClickOutcome::Done
        }
    };
    match outcome {
        ClickOutcome::Done => {}
        ClickOutcome::GameCommand(command) => units.run_game_command(command),
        // The key goes down and up; a click interacts as a press.
        // Not heard during a dash (`FUN_1404d9450`).
        ClickOutcome::Interact if session.dashing() => {}
        ClickOutcome::Interact => units.interact(down || action != TargetAction::Interact),
    }
}

#[cfg(test)]
mod touch_tests {
    use super::*;
    use winit::event::{DeviceId, ElementState, Touch, TouchPhase};

    #[test]
    fn the_first_finger_is_the_left_button() {
        let mut finger = None;
        let mut touch = |id, phase, x| {
            let location = winit::dpi::PhysicalPosition::new(x, 5.0);
            let events = touch_as_mouse(&mut finger, &Touch { device_id: DeviceId::dummy(), phase, location, force: None, id });
            let told = events.iter().map(|e| match e {
                WindowEvent::CursorMoved { position, .. } => format!("to {}", position.x),
                WindowEvent::MouseInput { state: ElementState::Pressed, .. } => "down".into(),
                _ => "up".into(),
            });
            told.collect::<Vec<_>>().join(" ")
        };
        assert_eq!(touch(7, TouchPhase::Started, 1.0), "to 1 down");
        assert_eq!(touch(8, TouchPhase::Started, 9.0), "");
        assert_eq!(touch(7, TouchPhase::Moved, 2.0), "to 2");
        assert_eq!(touch(8, TouchPhase::Ended, 9.0), "");
        assert_eq!(touch(7, TouchPhase::Ended, 3.0), "to 3 up");
        assert_eq!(touch(8, TouchPhase::Started, 4.0), "to 4 down");
    }
}
