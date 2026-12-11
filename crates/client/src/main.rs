//! Openstar client — entry point.
//!
//! Brings up a Vulkan-rendered window showing the login screen and drives the
//! network handshake against the configured server (default `192.168.1.11`).
//!
//! MVP milestone: the window shows the login form, "Connect" performs the TCP +
//! protocol handshake, and the status line reaches **Connected** on success.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod config;
mod costume;
mod dye;
mod loader;
mod lua_host;
mod renderer;
mod scene;

use config::DataConfig;
use openstar_net::{Character, NetEvent, NetHandle, ServerConfig, Status};
use openstar_vfs::FileSystem;
use renderer::GfxContext;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

const CONFIG_PATH: &str = "config/client.toml";

struct LoginState {
    username: String,
    password: String,
    host: String,
    port: String,
    status: Status,
    log: Vec<String>,
    characters: Vec<Character>,
    selected: Option<u64>,
}

impl LoginState {
    fn new(cfg: &ServerConfig) -> Self {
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
            username: String::new(),
            password: String::new(),
            host: cfg.host.clone(),
            port: cfg.port.to_string(),
            status,
            log: vec!["Openstar client ready.".into()],
            characters,
            selected,
        }
    }

    fn push_log(&mut self, line: impl Into<String>) {
        self.log.push(line.into());
        if self.log.len() > 200 {
            let drop = self.log.len() - 200;
            self.log.drain(0..drop);
        }
    }

    fn status_text(&self) -> (egui::Color32, String) {
        match &self.status {
            Status::Idle => (egui::Color32::GRAY, "Not connected".into()),
            Status::Connecting => (egui::Color32::YELLOW, "Connecting…".into()),
            Status::Handshaking => (egui::Color32::YELLOW, "Handshaking…".into()),
            Status::Connected => (egui::Color32::LIGHT_GREEN, "Connected — handshake OK".into()),
            Status::Authenticating => (egui::Color32::YELLOW, "Authenticating…".into()),
            Status::ConnectingWorld => (egui::Color32::YELLOW, "Connecting to world server…".into()),
            Status::CharacterList => (egui::Color32::LIGHT_GREEN, "Choose a character".into()),
            Status::EnteringWorld => (egui::Color32::YELLOW, "Entering world…".into()),
            Status::InWorld => (egui::Color32::GREEN, "In world".into()),
            Status::Authenticated => (egui::Color32::GREEN, "Logged in".into()),
            Status::Failed(e) => (egui::Color32::LIGHT_RED, format!("Failed: {e}")),
        }
    }
}

/// A sample roster for iterating the character-select screen offline (dev only).
fn sample_characters() -> Vec<Character> {
    let make = |id, name: &str, sex, race, class, level, locked, rename| Character {
        id,
        name: name.to_string(),
        sex,
        race,
        class,
        faction: 166,
        level,
        appearance: Vec::new(),
        gear: Vec::new(),
        world_id: 870,
        world_zone_id: 0,
        realm_id: 1,
        position: [0.0; 3],
        yaw: 0.0,
        pitch: 0.0,
        path: 0,
        is_locked: locked,
        requires_rename: rename,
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

/// WildStar race ids → names (0/unknown shown numerically by the caller).
fn race_name(id: u8) -> &'static str {
    match id {
        1 => "Human",
        3 => "Granok",
        4 => "Aurin",
        5 => "Draken",
        12 => "Mechari",
        13 => "Chua",
        16 => "Mordesh",
        _ => "Race?",
    }
}

/// WildStar class ids → names.
fn class_name(id: u8) -> &'static str {
    match id {
        1 => "Warrior",
        2 => "Engineer",
        3 => "Esper",
        4 => "Medic",
        5 => "Stalker",
        7 => "Spellslinger",
        _ => "Class?",
    }
}

fn sex_name(id: u8) -> &'static str {
    match id {
        0 => "Male",
        1 => "Female",
        _ => "?",
    }
}

enum UiAction {
    Connect,
    Login,
    Disconnect,
    SelectCharacter(u64),
    EnterWorld(u64),
    /// Spin the staged character by this many radians (stage click-and-drag).
    RotateCharacter(f32),
}

/// Real WildStar login art, decoded from the mounted archives into egui textures.
#[derive(Default)]
struct LoginAssets {
    /// The holographic login window panel (an atlas page that is essentially the
    /// whole `UI_Login_Frame` sprite).
    frame: Option<egui::TextureHandle>,
    logo: Option<egui::TextureHandle>,
}

impl LoginAssets {
    const FRAME: &'static str = "ClientData://UI/Assets/TexPieces/UI_CRB_Login_0_0.tex";
    const LOGO: &'static str = "ClientData://UI/Assets/Textures/UI_Login_Logo.tex";

    fn load(ctx: &egui::Context, fs: &FileSystem, login: &mut LoginState) -> Self {
        let mut assets = LoginAssets::default();
        let mut loaded = 0;
        for (slot, qualified, name) in [
            (&mut assets.frame, Self::FRAME, "login_frame"),
            (&mut assets.logo, Self::LOGO, "login_logo"),
        ] {
            match load_texture(ctx, fs, qualified, name) {
                Ok(handle) => {
                    *slot = Some(handle);
                    loaded += 1;
                }
                Err(e) => login.push_log(format!("texture {name} unavailable: {e}")),
            }
        }
        if loaded > 0 {
            login.push_log(format!("loaded {loaded} login texture(s) from client data"));
        }
        assets
    }
}

/// The login scene's hero model: the Nexus planet (`SetMap(1559)` login scene).
const LOGIN_MODEL: &str = "ClientData://Art/Prop/Natural/Planet/PRP_Planet_Nexus_000.m3";

/// Read and parse the login planet model from the mounted data.
fn load_login_model(fs: &FileSystem) -> anyhow::Result<openstar_vfs::m3::Model> {
    let bytes = fs.read(LOGIN_MODEL)?;
    Ok(openstar_vfs::m3::Model::parse(&bytes)?)
}

/// Read a `.tex` from the VFS, decode it, and upload it to egui.
fn load_texture(
    ctx: &egui::Context,
    fs: &FileSystem,
    qualified: &str,
    name: &str,
) -> anyhow::Result<egui::TextureHandle> {
    let bytes = fs.read(qualified)?;
    let tex = openstar_vfs::tex::decode(&bytes)?;
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [tex.width as usize, tex.height as usize],
        &tex.rgba,
    );
    Ok(ctx.load_texture(name, image, egui::TextureOptions::LINEAR))
}

struct App {
    cfg: ServerConfig,
    window: Option<Arc<Window>>,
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
    /// Decoded login art; populated once, on the first frame.
    assets: LoginAssets,
    assets_loaded: bool,
    /// The character id currently shown on the 3D stage, to avoid rebuilding the
    /// model every frame. `None` = nothing shown (login backdrop).
    displayed_character: Option<u64>,
    /// The UI addons' Lua runtime and its profiler overlay (F9). `None` if Lua
    /// failed to start; the client runs without it.
    lua: Option<lua_host::LuaHost>,
}

/// Radians of character spin per point of horizontal drag on the stage.
const ROTATE_SENSITIVITY: f32 = 0.01;

impl App {
    fn new(cfg: ServerConfig, data: &DataConfig) -> Self {
        let mut login = LoginState::new(&cfg);
        let vfs = mount_data(data, &mut login).map(Arc::new);
        let costumes = vfs.clone().map(loader::CostumeLoader::new);
        let lua = lua_host::LuaHost::new(vfs.as_deref(), |line| login.push_log(line));
        App {
            cfg,
            window: None,
            gfx: None,
            egui_ctx: egui::Context::default(),
            egui_state: None,
            login,
            net: None,
            vfs,
            costumes,
            assets: LoginAssets::default(),
            assets_loaded: false,
            displayed_character: None,
            lua,
        }
    }

    /// Keep the 3D stage in step with the selected character. Called each frame
    /// and never blocks on asset loading: costumes are assembled by the
    /// background [`loader::CostumeLoader`] (the selected one first, then the rest
    /// of the roster as a prefetch), and only the GPU upload happens here, once
    /// the selected costume is ready. Until then the previous figure stays up.
    fn sync_character(&mut self) {
        let (Some(gfx), Some(loader)) = (self.gfx.as_mut(), self.costumes.as_mut()) else {
            return;
        };
        loader.poll();

        let in_select = self.login.status == Status::CharacterList;
        // Free costumes of characters that left the roster (all of them once we
        // leave character select), then queue the roster for prefetch.
        loader.retain_roster(if in_select { &self.login.characters } else { &[] });
        let want = in_select.then_some(self.login.selected).flatten();
        let selected = want.and_then(|id| self.login.characters.iter().find(|c| c.id == id));
        if let Some(ch) = selected {
            loader.request(ch, true);
        }
        if in_select {
            for ch in &self.login.characters {
                loader.request(ch, false);
            }
        }

        // Headless captures wait for the selected figure to reach the stage.
        gfx.hold_capture(want != self.displayed_character);
        if want == self.displayed_character {
            return;
        }
        let Some(ch) = selected else {
            self.displayed_character = None;
            gfx.clear_character();
            return;
        };
        match loader.get(ch) {
            loader::Lookup::Loading => {} // keep showing the old figure for now
            loader::Lookup::Ready(costume) => {
                self.displayed_character = want;
                gfx.hold_capture(false);
                let t = std::time::Instant::now();
                let result = gfx.set_character(costume, self.vfs.as_deref());
                log::debug!("character {} uploaded in {:?}", ch.id, t.elapsed());
                if let Err(e) = result {
                    self.login.push_log(format!("character model unavailable: {e}"));
                    gfx.clear_character();
                }
            }
            loader::Lookup::Failed => {
                self.displayed_character = want;
                gfx.hold_capture(false);
                self.login
                    .push_log(format!("no body model for race {} sex {}", ch.race, ch.sex));
                gfx.clear_character();
            }
        }
    }

    fn draw_frame(&mut self, event_loop: &ActiveEventLoop) {
        // Keep the 3D stage's character in step with the selection.
        self.sync_character();

        let (Some(window), Some(gfx), Some(egui_state)) =
            (self.window.as_ref(), self.gfx.as_mut(), self.egui_state.as_mut())
        else {
            return;
        };

        // Decode login art once, now that egui and the VFS are both ready.
        if !self.assets_loaded {
            self.assets_loaded = true;
            if let Some(fs) = &self.vfs {
                self.assets = LoginAssets::load(&self.egui_ctx, fs, &mut self.login);
            }
        }

        let raw_input = egui_state.take_egui_input(window);
        let login = &mut self.login;
        let assets = &self.assets;
        let net_active = self.net.is_some();
        let mut action: Option<UiAction> = None;
        let scene_only = std::env::var("OPENSTAR_SCENE_ONLY").is_ok();
        let lua = &mut self.lua;
        let full_output = self.egui_ctx.run(raw_input, |ctx| {
            if !scene_only {
                action = draw_login(ctx, login, net_active, assets);
                if let Some(lua) = lua.as_mut() {
                    lua.ui(ctx);
                }
            }
        });
        egui_state.handle_platform_output(window, full_output.platform_output);
        let ppp = full_output.pixels_per_point;
        let primitives = self.egui_ctx.tessellate(full_output.shapes, ppp);

        if let Err(e) = gfx.render(window, ppp, &primitives, &full_output.textures_delta) {
            log::error!("render error: {e}");
            event_loop.exit();
            return;
        }
        if let Some(lua) = self.lua.as_mut() {
            lua.end_frame();
        }

        // Headless capture mode (OPENSTAR_CAPTURE): quit once the frame is saved.
        if gfx.capture_finished() {
            event_loop.exit();
            return;
        }

        match action {
            Some(UiAction::Connect) => {
                let port = self.login.port.parse::<u16>().unwrap_or(self.cfg.port);
                let this_cfg = ServerConfig {
                    host: self.login.host.clone(),
                    port,
                    ..self.cfg.clone()
                };
                self.login.push_log(format!("connecting to {}:{}", this_cfg.host, port));
                self.net = Some(openstar_net::connect(this_cfg));
            }
            Some(UiAction::Login) => {
                if let Some(h) = &self.net {
                    h.submit_credentials(self.login.username.clone(), self.login.password.clone());
                }
            }
            Some(UiAction::Disconnect) => {
                self.net = None; // Drop disconnects + joins the thread.
                self.login.status = Status::Idle;
                self.login.characters.clear();
                self.login.selected = None;
            }
            Some(UiAction::EnterWorld(id)) => {
                if let Some(h) = &self.net {
                    h.select_character(id);
                }
            }
            // Selection is resolved inside the character-select screen; it never
            // reaches here, but keep the match exhaustive.
            Some(UiAction::SelectCharacter(id)) => self.login.selected = Some(id),
            Some(UiAction::RotateCharacter(delta)) => gfx.rotate_character(delta),
            None => {}
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Openstar — WildStar (Vulkan)")
            .with_inner_size(winit::dpi::LogicalSize::new(960.0, 600.0));
        let window = Arc::new(event_loop.create_window(attrs).expect("create window"));

        let mut gfx = match GfxContext::new(&window) {
            Ok(g) => g,
            Err(e) => {
                log::error!("Vulkan init failed: {e:#}");
                event_loop.exit();
                return;
            }
        };

        // Build the 3D login scene (the Nexus planet) from mounted data.
        if let Some(fs) = &self.vfs {
            match load_login_model(fs) {
                Ok(model) => {
                    if let Err(e) = gfx.set_scene(&model, Some(&**fs)) {
                        self.login.push_log(format!("3D scene unavailable: {e}"));
                    } else {
                        self.login.push_log(format!(
                            "login scene: {} verts, {} tris",
                            model.vertices.len(),
                            model.triangle_count()
                        ));
                    }
                }
                Err(e) => self.login.push_log(format!("login model unavailable: {e}")),
            }
        }

        let egui_state = egui_winit::State::new(
            self.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            None,
            None,
            None,
        );

        self.window = Some(window);
        self.gfx = Some(gfx);
        self.egui_state = Some(egui_state);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _id: WindowId,
        event: WindowEvent,
    ) {
        // Drain network events into the UI state.
        if let Some(handle) = &self.net {
            while let Ok(ev) = handle.events.try_recv() {
                match ev {
                    NetEvent::Status(s) => self.login.status = s,
                    NetEvent::Log(l) => self.login.push_log(l),
                    NetEvent::Characters(chars) => {
                        self.login.selected = chars.first().map(|c| c.id);
                        self.login.characters = chars;
                    }
                }
            }
        }

        if let (Some(window), Some(egui_state)) = (self.window.as_ref(), self.egui_state.as_mut()) {
            let resp = egui_state.on_window_event(window, &event);
            if resp.repaint {
                window.request_redraw();
            }
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.draw_frame(event_loop),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

/// Mount the configured game-data folder, logging the outcome into the UI.
fn mount_data(data: &DataConfig, login: &mut LoginState) -> Option<FileSystem> {
    let dir = data.resolve_data_dir();
    match FileSystem::mount(&dir) {
        Ok(fs) => {
            for w in fs.warnings() {
                login.push_log(format!("data: {w}"));
            }
            if fs.archives().is_empty() {
                login.push_log(format!(
                    "no client data under {} — drop the WildStar 'Patch' folder next to the exe",
                    dir.display()
                ));
                return None;
            }
            let summary: Vec<String> = fs
                .archives()
                .iter()
                .map(|a| format!("{} ({} files)", a.name(), a.file_count()))
                .collect();
            login.push_log(format!("mounted {}: {}", dir.display(), summary.join(", ")));
            Some(fs)
        }
        Err(e) => {
            login.push_log(format!("data mount failed ({}): {e}", dir.display()));
            None
        }
    }
}

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let cfg = ServerConfig::load_or_default(CONFIG_PATH);
    let data_cfg = DataConfig::load(CONFIG_PATH);

    // Dev tool: `--dump-costume <race> <sex>` assembles a character's costume
    // from the mounted data and prints it (no window). Verifies the costume chain
    // against real data headlessly.
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--dump-costume") {
        let race: u8 = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(1);
        let sex: u8 = args.get(i + 2).and_then(|s| s.parse().ok()).unwrap_or(0);
        return dump_costume(&data_cfg, race, sex);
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

    log::info!("server target {}:{}", cfg.host, cfg.port);

    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new(cfg, &data_cfg);
    event_loop.run_app(&mut app)?;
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
    let costume = costume::assemble(&fs, &ch)
        .ok_or_else(|| anyhow::anyhow!("could not assemble costume for race {race} sex {sex}"))?;
    let skin = costume
        .skin
        .ok_or_else(|| anyhow::anyhow!("no skin atlas was built (fell back to embedded textures)"))?;
    std::fs::create_dir_all(out_dir)?;
    for (kind, buf) in [("color", &skin.color), ("normal", &skin.normal)] {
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

    println!("connecting to {}:{} as {email}", cfg.host, cfg.port);
    let handle = openstar_net::connect(cfg.clone());
    handle.submit_credentials(email.to_string(), password.to_string());

    // Pump events until characters arrive, the session fails, or we time out.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let characters = loop {
        if std::time::Instant::now() >= deadline {
            anyhow::bail!("timed out waiting for character list");
        }
        match handle.events.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok(NetEvent::Characters(chars)) => break chars,
            Ok(NetEvent::Log(m)) => println!("  [net] {m}"),
            Ok(NetEvent::Status(Status::Failed(e))) => anyhow::bail!("login failed: {e}"),
            Ok(NetEvent::Status(s)) => println!("  [net] status {s:?}"),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                anyhow::bail!("net thread ended before returning characters")
            }
        }
    };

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
        print_costume(&fs, ch);
    }
    Ok(())
}

/// Assemble `ch`'s costume from `fs` and print the body + pieces + per-submesh
/// region texture resolution (shared by `--dump-costume` and `--dump-account`).
fn print_costume(fs: &FileSystem, ch: &Character) {
    match costume::assemble(fs, ch) {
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

fn draw_login(
    ctx: &egui::Context,
    login: &mut LoginState,
    connected: bool,
    assets: &LoginAssets,
) -> Option<UiAction> {
    let mut action = None;

    // A compact, semi-transparent dev log docked at the bottom, so the 3D scene
    // still shows behind it rather than a solid black bar.
    let log_frame = egui::Frame::none()
        .fill(egui::Color32::from_black_alpha(150))
        .inner_margin(6.0);
    egui::TopBottomPanel::bottom("log_panel")
        .frame(log_frame)
        .resizable(true)
        .default_height(78.0)
        .show(ctx, |ui| {
            ui.label(egui::RichText::new("Log").strong());
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                for line in &login.log {
                    ui.monospace(line);
                }
            });
        });

    // Once the world server has returned characters, show the selection screen.
    // It composes over the live 3D backdrop (the login/character-select map), so
    // the panels are translucent Areas rather than an opaque CentralPanel.
    if !login.characters.is_empty() {
        return draw_character_select(ctx, login, assets);
    }

    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));

    // The 3D login scene (planet + space) renders underneath as the backdrop;
    // the panel is transparent so it shows through. Just the WildStar logo here.
    egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
        let full = ui.max_rect();

        if let Some(logo) = &assets.logo {
            let target_w = (full.width() * 0.5).min(440.0);
            let size = logo.size_vec2() * (target_w / logo.size_vec2().x);
            let dst = egui::Rect::from_min_size(
                egui::pos2(full.center().x - size.x / 2.0, full.top() + full.height() * 0.10),
                size,
            );
            ui.painter().image(logo.id(), dst, uv, egui::Color32::WHITE);
        }
    });

    // The login window: the real holographic frame panel with the form laid over
    // it, floating centred.
    egui::Area::new(egui::Id::new("login_form"))
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 40.0))
        .show(ctx, |ui| {
            // Panel sized to the frame art's aspect ratio (476x356).
            let panel = egui::vec2(460.0, 344.0);
            let (rect, _) = ui.allocate_exact_size(panel, egui::Sense::hover());

            if let Some(frame) = &assets.frame {
                ui.painter().image(frame.id(), rect, uv, egui::Color32::WHITE);
            } else {
                ui.painter().rect_filled(
                    rect,
                    8.0,
                    egui::Color32::from_rgba_unmultiplied(8, 12, 24, 230),
                );
            }

            // Lay the form inside the frame art's interior panel. The holographic
            // frame has a thick glowing border, so the working area is inset well
            // in from the allocated rect (asymmetrically); these insets match the
            // art (476x356) so fields sit cleanly within the panel.
            let inner = egui::Rect::from_min_max(
                rect.left_top() + egui::vec2(84.0, 80.0),
                rect.right_bottom() - egui::vec2(90.0, 66.0),
            );
            let builder = egui::UiBuilder::new()
                .max_rect(inner)
                .layout(egui::Layout::top_down(egui::Align::Center));
            ui.allocate_new_ui(builder, |ui| {
                action = draw_login_form(ui, login, connected);
            });
        });

    action
}

/// The credential fields + buttons, drawn inside the login frame panel.
fn draw_login_form(ui: &mut egui::Ui, login: &mut LoginState, connected: bool) -> Option<UiAction> {
    let mut action = None;

    let field_w = 168.0;
    egui::Grid::new("server_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
        ui.label("Server");
        ui.add_enabled(!connected, egui::TextEdit::singleline(&mut login.host).desired_width(field_w));
        ui.end_row();

        ui.label("Port");
        ui.add_enabled(!connected, egui::TextEdit::singleline(&mut login.port).desired_width(field_w));
        ui.end_row();

        ui.label("Username");
        ui.add(egui::TextEdit::singleline(&mut login.username).desired_width(field_w));
        ui.end_row();

        ui.label("Password");
        ui.add(egui::TextEdit::singleline(&mut login.password).password(true).desired_width(field_w));
        ui.end_row();
    });

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if !connected {
            if ui.button("Connect").clicked() {
                action = Some(UiAction::Connect);
            }
        } else {
            let can_login = matches!(login.status, Status::Connected);
            if ui.add_enabled(can_login, egui::Button::new("Log In")).clicked() {
                action = Some(UiAction::Login);
            }
            if ui.button("Disconnect").clicked() {
                action = Some(UiAction::Disconnect);
            }
        }
    });

    ui.add_space(8.0);
    let (color, text) = login.status_text();
    ui.horizontal(|ui| {
        ui.label("Status:");
        ui.colored_label(color, text);
    });

    action
}

/// Accent colour of the WildStar holo UI (cyan), used for headings/selection.
const ACCENT: egui::Color32 = egui::Color32::from_rgb(130, 224, 255);

/// A translucent dark panel matching the holographic UI, for composing over the
/// 3D backdrop.
fn holo_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(egui::Color32::from_rgba_unmultiplied(6, 14, 24, 220))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(40, 90, 120)))
        .rounding(6.0)
        .inner_margin(egui::Margin::same(14.0))
}

/// The character-selection screen, composed over the live 3D backdrop (the same
/// map WildStar uses for login and character select). The character list floats
/// on the left; the right of the stage is where the selected character's 3D
/// model will stand once skinned-mesh rendering lands.
fn draw_character_select(
    ctx: &egui::Context,
    login: &mut LoginState,
    assets: &LoginAssets,
) -> Option<UiAction> {
    let mut action = None;
    let entering = matches!(login.status, Status::EnteringWorld);

    // Transparent central panel so the 3D scene shows through; a small logo keeps
    // continuity with the login screen.
    egui::CentralPanel::default()
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            // Click-and-drag anywhere on the open stage to spin the character
            // about its vertical axis (the live client's paper-doll turntable).
            // This is the background layer, so the roster/action Areas drawn on
            // top take their own drags first.
            let drag = ui.interact(
                ui.max_rect(),
                egui::Id::new("stage_turntable"),
                egui::Sense::drag(),
            );
            let dx = drag.drag_delta().x;
            if dx != 0.0 {
                action = Some(UiAction::RotateCharacter(dx * ROTATE_SENSITIVITY));
            }
            if drag.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
            if let Some(logo) = &assets.logo {
                let full = ui.max_rect();
                let target_w = (full.width() * 0.32).min(320.0);
                let size = logo.size_vec2() * (target_w / logo.size_vec2().x);
                let dst = egui::Rect::from_min_size(
                    egui::pos2(full.center().x - size.x / 2.0, full.top() + 24.0),
                    size,
                );
                ui.painter().image(
                    logo.id(),
                    dst,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            }
        });

    // --- Left: the character roster ------------------------------------------
    egui::Area::new(egui::Id::new("char_roster"))
        .anchor(egui::Align2::LEFT_CENTER, egui::vec2(28.0, 0.0))
        .show(ctx, |ui| {
            holo_frame().show(ui, |ui| {
                ui.set_width(268.0);
                ui.label(
                    egui::RichText::new("CHARACTERS")
                        .color(ACCENT)
                        .strong()
                        .size(18.0),
                );
                ui.label(
                    egui::RichText::new(format!("{} on this realm", login.characters.len()))
                        .weak()
                        .italics(),
                );
                ui.add_space(8.0);

                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for c in &login.characters {
                        if let Some(a) = character_card(ui, login.selected == Some(c.id), c, entering)
                        {
                            action = Some(a);
                        }
                        ui.add_space(6.0);
                    }
                });

                ui.add_space(6.0);
                // Create New Character — not wired to the server yet.
                ui.add_enabled(false, egui::Button::new("＋  Create New Character"))
                    .on_disabled_hover_text("Character creation is coming soon");
            });
        });

    // Clicking a card selects it (we resolve the selection after the closure so
    // the borrow of `login` inside the list stays immutable).
    if let Some(UiAction::SelectCharacter(id)) = action {
        login.selected = Some(id);
        action = None;
    }

    // --- Bottom: actions + status --------------------------------------------
    egui::Area::new(egui::Id::new("char_actions"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -70.0))
        .show(ctx, |ui| {
            holo_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let can_enter = login.selected.is_some() && !entering;
                    if ui
                        .add_enabled(can_enter, egui::Button::new("  Enter World  "))
                        .clicked()
                    {
                        if let Some(id) = login.selected {
                            action = Some(UiAction::EnterWorld(id));
                        }
                    }
                    ui.add_enabled(false, egui::Button::new("Delete"))
                        .on_disabled_hover_text("Character deletion is coming soon");
                    if ui.button("Back").clicked() {
                        action = Some(UiAction::Disconnect);
                    }
                    ui.separator();
                    let (color, text) = login.status_text();
                    ui.colored_label(color, text);
                });
            });
        });

    action
}

/// Draw one character as a selectable card. Returns a [`UiAction`] when the row
/// is clicked (select) or double-clicked (enter world).
fn character_card(
    ui: &mut egui::Ui,
    selected: bool,
    c: &Character,
    entering: bool,
) -> Option<UiAction> {
    let mut action = None;
    let fill = if selected {
        egui::Color32::from_rgba_unmultiplied(20, 70, 96, 200)
    } else {
        egui::Color32::from_rgba_unmultiplied(12, 26, 40, 160)
    };
    let stroke = if selected {
        egui::Stroke::new(1.5_f32, ACCENT)
    } else {
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(40, 70, 90))
    };
    let resp = egui::Frame::none()
        .fill(fill)
        .stroke(stroke)
        .rounding(4.0)
        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(&c.name).strong().size(16.0));
            ui.label(
                egui::RichText::new(format!(
                    "Level {} {} {} · {}",
                    c.level,
                    sex_name(c.sex),
                    race_name(c.race),
                    class_name(c.class),
                ))
                .weak()
                .size(12.0),
            );
            if c.requires_rename {
                ui.label(egui::RichText::new("Rename required").color(egui::Color32::YELLOW).size(11.0));
            } else if c.is_locked {
                ui.label(egui::RichText::new("Locked").color(egui::Color32::LIGHT_RED).size(11.0));
            }
        })
        .response
        .interact(egui::Sense::click());

    if resp.clicked() {
        action = Some(UiAction::SelectCharacter(c.id));
    }
    if resp.double_clicked() && !entering {
        action = Some(UiAction::EnterWorld(c.id));
    }
    action
}
