//! The PreGame UI: the Lua addon environment of the current screen, the
//! retained window tree its addons build (openstar-ui, drawn by
//! [`crate::ui_render`]), input routing, and the Lua profiler overlay (F9).
//!
//! Each screen gets a fresh Lua state and window tree, as the client's PreGame
//! screens each set up their own strata and addons (FUN_140040310):
//! - **Login**: strata `Top`, `Login`; addons `UI/Util`, `UI/PreGame/Login`,
//!   `UI/PreGame/Credits`, plus the client's own `LoginWindow` form (`UI/ClientLoginForms.xml`),
//!   whose handlers are native ([`openstar_lua::login`]).
//! - **Realm select**: strata `Realm`, `DefaultStratum`; addons `UI/Util`,
//!   `UI/PreGame/RealmSelect` over [`openstar_lua::RealmSelect`].
//! - **Error**: strata `ErrorScreen`, `DefaultStratum`; no addon, only the
//!   client's form `UI/PreGame/ErrorScreen/ErrorScreen.xml` (`FUN_140033780`).
//! - **Character select**: strata `Top`, `AccountServices`, `Navigation`,
//!   `DefaultStratum`, `TempBlocker`; addons `UI/Util`, `UI/PreGame/Character`,
//!   `UI/PreGame/CharacterSelection`, `UI/PreGame/Credits` (see [`crate::charscreen`]).
//! - **In game**: the in-game addons and libraries of [`crate::ingame_ui`],
//!   over the session's [`Units`] and [`GameInfo`], started once the server
//!   has put the player in the world.
//!
//! Beside them, the Options screen ([`crate::options_ui`]) has its own
//! environment and window tree for the whole run, drawn over the screen's and
//! taking the input while it is open. Every environment shares one set of
//! console variables.
//!
//! Shared UI data (sprites, fonts, colours, templates, strings) loads once.
//!
//! Debug switches:
//! - `OPENSTAR_LUA_OVERLAY=1`: show the profiler overlay from startup.
//! - `OPENSTAR_PROFILE_OVERLAY=1`: show it from startup on its Client tab ([`crate::frame_profile::draw`]).
//! - `OPENSTAR_LUA_SCRIPT=<file.lua>`: run a Lua file when a screen starts
//!   (attributed to the addon name `DebugScript`).
//! - Profiler thresholds: see `ProfilerConfig::from_env` in `openstar-lua`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use openstar_lua::mlua;
use openstar_lua::openstar_ui::alpha::{sprite_alpha, AlphaTest};
use openstar_lua::openstar_ui::font::GlyphAtlas;
use openstar_lua::openstar_ui::{
    cursor, DisplaySize, DrawList, Key, MouseButton, MovieData, PreviewId, UiFiles, UiResources, WindowId, WindowTree,
};
use openstar_lua::combat_floater::Floaters;
use openstar_lua::stage::{actor_arg, Stage, StageHost};
use openstar_lua::floater::{FloaterLayer, FloaterStage};
use openstar_lua::{
    ActorLooks, AddonStatus, CVar, ConsoleVariables, FrameSample, GameInfo, KeyMods, LoginForm, LoginRequest, LoginState, LuaRuntime, Placing,
    PreGameLib, PreGameRequest, RealmSelect, RealmSelectRequest, RealmSelectScreenLib, SoundLib, SoundRequest, Units,
    WorldView,
};
use openstar_net::FailureArg;
use openstar_protocol::wire::{CharacterCreate, CharacterDelete, CharacterRename};
use openstar_vfs::FileSystem;
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::keyboard::{Key as WKey, NamedKey, PhysicalKey};

use crate::charscreen::{CharScreen, CreationData, Event};
use crate::error_screen::ErrorScreen;
use crate::stage::StageModels;

/// How soon a second press makes a double click. **PROVISIONAL**: Windows' default; the client has the user's setting
/// (`GetDoubleClickTime`).
const DOUBLE_CLICK: Duration = Duration::from_millis(500);

/// Addon name the startup debug script is attributed to.
const DEBUG_SCRIPT_ADDON: &str = "DebugScript";

/// Addons loaded into PreGame before any screen (FUN_140040310).
const PREGAME_BASE_ADDONS: &[&str] = &["UI/Util"];

const LOGIN_STRATA: &[&str] = &["Top", "Login"];
const LOGIN_ADDONS: &[&str] = &["UI/PreGame/Login", "UI/PreGame/Credits"];

/// `FUN_140045760`.
const REALM_STRATA: &[&str] = &["Realm", "DefaultStratum"];
const REALM_ADDONS: &[&str] = &["UI/PreGame/RealmSelect"];

const CHARACTER_STRATA: &[&str] = &[
    "Top",
    "AccountServices",
    "Navigation",
    "DefaultStratum",
    "TempBlocker",
];
const CHARACTER_ADDONS: &[&str] = &["UI/PreGame/Character", "UI/PreGame/CharacterSelection", "UI/PreGame/Credits"];

/// What the PreGame UI asks the client to do.
#[derive(Debug, Clone, PartialEq)]
pub enum PreGameAction {
    /// The login form was submitted.
    Login { account: String, password: String },
    /// The one-time password, or the code mailed for a new address.
    SubmitCode { code: String, remember: bool },
    /// The login under way was given up.
    CancelLogin,
    /// Any key on the error screen.
    LeaveError,
    /// Character select's realm button (`CharacterScreenLib.ExitToRealmSelect`).
    ExitToRealmSelect,
    /// The realm-select screen's.
    RealmSelect(RealmSelectRequest),
    /// Quit the game (the login screen's exit button).
    Exit,
    /// Back to the login screen (character select's logout).
    ExitToLogin,
    /// A character was selected on the roster.
    SelectCharacter(u64),
    /// Enter the world as this character.
    EnterWorld(u64),
    /// Play the story intro (a `BinkMovie.tbl` ID), then enter the world as the character just created.
    PlayIntro { movie: u32, character: u64 },
    /// The character list's other requests, to send; the screen holds them as under way until the answer.
    CreateCharacter(CharacterCreate),
    DeleteCharacter(CharacterDelete),
    RenameCharacter(CharacterRename),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    None,
    Login,
    RealmSelect,
    Character,
    InGame,
}

/// The UI files in the mounted archives. The localised archive is tried
/// first. **PROVISIONAL**: whether the client lets `ClientDataEN` override
/// UI files.
pub struct VfsFiles(pub Arc<FileSystem>);

impl UiFiles for VfsFiles {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        read_ui_file(&self.0, path)
    }

    fn list(&self, dir: &str) -> Vec<String> {
        if let Some(rel) = crate::user_data::user_addon_path(dir) {
            let names = crate::user_data::list_user_addon_folder(rel);
            return names.into_iter().map(|name| format!("{}/{name}", dir.trim_end_matches('/'))).collect();
        }
        let Some(archive) = self.0.archive("ClientData") else {
            return Vec::new();
        };
        let mut block = archive.root_block();
        for part in dir.split('/').filter(|p| !p.is_empty()) {
            let (dirs, _) = archive.read_dir(block);
            match dirs.into_iter().find(|d| d.name.eq_ignore_ascii_case(part)) {
                Some(d) => block = d.block,
                None => return Vec::new(),
            }
        }
        let (_, files) = archive.read_dir(block);
        files
            .into_iter()
            .map(|f| format!("{}/{}", dir.trim_end_matches('/'), f.name))
            .collect()
    }
}

/// A UI file by its data path: from the archives, or from the user's `Addons` folder for a user addon's path
/// ([`crate::user_data::USER_ADDONS`]).
pub(crate) fn read_ui_file(fs: &FileSystem, path: &str) -> Option<Vec<u8>> {
    if let Some(picture) = crate::pad_glyphs::file(path) {
        return Some(picture.to_vec());
    }
    if let Some(rel) = crate::user_data::user_addon_path(path) {
        return crate::user_data::read_user_addon_file(rel);
    }
    ["ClientDataEN", "ClientData"]
        .iter()
        .find_map(|archive| fs.read(&format!("{archive}://{path}")).ok())
}

/// `TextId` / `Apollo.GetString` keys: `DB/LocalizedEnum.tbl` maps each
/// `enumName` to a `localizedTextId` in `ClientDataEN://en-US.bin`, which is kept too.
fn load_strings(fs: &FileSystem) -> anyhow::Result<(HashMap<String, String>, openstar_vfs::ltex::LanguageFile)> {
    let tbl = openstar_vfs::tbl::Tbl::parse(&fs.read("ClientData://DB/LocalizedEnum.tbl")?)?;
    let text = openstar_vfs::ltex::LanguageFile::parse(&fs.read("ClientDataEN://en-US.bin")?)?;
    let (Some(name), Some(id)) = (tbl.field_index("enumName"), tbl.field_index("localizedTextId"))
    else {
        anyhow::bail!("LocalizedEnum.tbl: missing enumName/localizedTextId");
    };
    let mut out = HashMap::with_capacity(tbl.record_count());
    for r in 0..tbl.record_count() {
        if let Some(s) = text.get(tbl.get_uint(r, id)) {
            out.insert(tbl.get_string(r, name), s);
        }
    }
    Ok((out, text))
}

/// The shared UI data (sprites, fonts, colours, templates, strings), loaded
/// once and shared by every Lua state (PreGame screens and the headless
/// client's in-game UI).
pub(crate) fn load_ui_resources(fs: &Arc<FileSystem>, log_line: &mut dyn FnMut(String)) -> UiResources {
    let t = Instant::now();
    let files = VfsFiles(Arc::clone(fs));
    let font_fs = Arc::clone(fs);
    let mut res = UiResources::load(&files, move |file| {
        if file == openstar_lua::openstar_ui::font::COURIER_FILE {
            let windows = std::env::var_os("WINDIR")?;
            return std::fs::read(std::path::Path::new(&windows).join("Fonts").join(file)).ok();
        }
        read_ui_file(&font_fs, &format!("UI/Fonts/{file}"))
    });
    crate::pad_glyphs::load(&mut res);
    match load_strings(fs) {
        Ok((strings, texts)) => {
            res.strings = strings;
            res.texts = Some(Rc::new(move |id| texts.get(id)));
        }
        Err(e) => log_line(format!("UI strings unavailable: {e}")),
    }
    log_line(format!(
        "UI data: {} sprites, {} strings ({:.1}s)",
        res.sprites.sprite_count(),
        res.strings.len(),
        t.elapsed().as_secs_f32()
    ));
    res
}

pub struct LuaHost {
    fs: Option<Arc<FileSystem>>,
    files: Option<Rc<VfsFiles>>,
    runtime: Option<LuaRuntime>,
    pub tree: Rc<RefCell<WindowTree>>,
    pub res: Rc<RefCell<UiResources>>,
    /// `LocalizedText.tbl`, for the client's own texts: `res`'s, which is borrowed while the UI is drawn.
    texts: Option<openstar_lua::openstar_ui::resources::TextById>,
    draw: DrawList,
    /// The size the UI is laid out at, as of the last frame.
    display: DisplaySize,
    actions: Rc<RefCell<Vec<PreGameAction>>>,
    requests: Rc<RefCell<Vec<PreGameRequest>>>,
    screen: Screen,
    /// The error screen, over `screen`.
    error: Option<ErrorScreen>,
    /// The character screen's state, while it is shown.
    characters: Option<Rc<CharScreen>>,
    /// What the character screen reads of the game data, loaded once.
    creation: Option<Rc<CreationData>>,
    /// The 3D stage behind the PreGame screens, which each of them sets anew, and its models.
    stage: Rc<Stage>,
    models: Option<Rc<StageModels>>,
    /// Where the mouse is in the window, in pixels, and when and where its left button last went down on the stage.
    mouse: Option<(f32, f32)>,
    /// The tree the mouse went to last frame, by [`WindowTree::id`].
    mouse_tree: Option<u32>,
    pressed: Option<(Instant, (f32, f32))>,
    /// `OPENSTAR_DRIVEN=1`: the window is driven by messages posted to it, so the real mouse leaving it is nothing.
    driven: bool,
    /// `LoginWindow:CapsLockIndicator`, which the client shows while Caps
    /// Lock is on.
    caps_indicator: Option<WindowId>,
    keys: KeyMods,
    overlay_open: bool,
    /// The overlay shows the whole client's frame profile, not the scripts'.
    overlay_client: bool,
    last_frame: FrameSample,
    last_update: Instant,
    /// `OPENSTAR_MOUSE=<x>,<y>`, in pixels: the UI's mouse stays there, whatever the real one does, to capture what
    /// shows under it. Moved there again every second, as windows come and go; then when it was last.
    held_mouse: Option<((f32, f32), Option<Instant>)>,
    version: String,
    /// In game and on the PreGame screens whose addons use it: `Sound`, for its play requests.
    sound: Option<SoundLib>,
    /// In game: the text floaters the addons asked `CombatFloater` for, and the ones shown.
    floater_queue: Option<Rc<Floaters>>,
    floaters: FloaterLayer,
    /// In game: the session the addons save their data for when the in-game UI closes.
    ingame_info: Option<Rc<GameInfo>>,
    /// In game: the unit store the in-game UI was built over, for `RequestReloadUI` to build it again.
    ingame_units: Option<Rc<Units>>,
    /// The session's Item data, kept for a reload of the UI.
    ingame_items: Option<Rc<openstar_lua::ItemData>>,
    /// The console variables, which the client keeps outside every UI environment.
    cvars: ConsoleVariables,
    /// The Options screen, built once like the client's (FUN_140042520); `None` without game data.
    options: Option<crate::options_ui::OptionsUi>,
    /// In game: the store's environment, built and reloaded with the in-game UI.
    store: Option<crate::store_ui::StoreUi>,
    /// The console variables' settings files in the user folder.
    settings: crate::user_data::SettingsFiles,
    /// The login screen's form.
    login: Option<Rc<LoginForm>>,
    /// The realm-select screen's state.
    realms: Option<Rc<RealmSelect>>,
    /// `PreGameLib.GetLastRealmMessages` (`DAT_140c635f0 + 0x1738`).
    realm_messages: Rc<RefCell<Vec<String>>>,
    /// `PreGameLib.SetMusic`'s `SoundContext` row (`DAT_140c1bd5c`), which stays as the screens change.
    music: Option<u32>,
}

/// Quitting from the world closes the in-game UI too, so its addons save.
impl Drop for LuaHost {
    fn drop(&mut self) {
        self.save_ingame_data();
        self.settings.close(&self.cvars);
    }
}

impl LuaHost {
    /// Load the shared UI data from `fs`. Nothing runs until a screen is
    /// entered. Failures are logged (and pushed to `log_line`).
    pub fn new(fs: Option<Arc<FileSystem>>, mut log_line: impl FnMut(String)) -> Self {
        let res = match &fs {
            Some(fs) => load_ui_resources(fs, &mut log_line),
            None => UiResources::empty(),
        };
        let texts = res.texts.clone();
        let res = Rc::new(RefCell::new(res));
        let cvars = openstar_lua::new_console_variables();
        let settings = crate::user_data::SettingsFiles::open(&cvars);
        cvars.borrow_mut().take_changed();
        let options = fs.as_ref().and_then(|fs| {
            // The display modes follow once the window knows its monitor (`set_display_modes`).
            crate::options_ui::OptionsUi::new(fs, Rc::clone(&res), Rc::clone(&cvars), Vec::new(), &mut log_line)
        });
        let models = fs.as_ref().map(|fs| Rc::new(StageModels::new(Arc::clone(fs))));
        let stage = Rc::new(match &models {
            Some(models) => Stage::new(Rc::clone(models) as Rc<dyn StageHost>),
            None => Stage::default(),
        });
        // `OPENSTAR_SCENE_TIME=<seconds>` has the stage's loops begin that far in, for reproducible captures.
        if let Some(secs) = std::env::var("OPENSTAR_SCENE_TIME").ok().and_then(|s| s.parse::<f64>().ok()) {
            stage.set_lead(secs.max(0.0) * 1000.0);
        }
        Self {
            stage,
            models,
            mouse: None,
            mouse_tree: None,
            pressed: None,
            driven: std::env::var_os("OPENSTAR_DRIVEN").is_some(),
            files: fs.as_ref().map(|fs| Rc::new(VfsFiles(Arc::clone(fs)))),
            fs,
            runtime: None,
            tree: Rc::new(RefCell::new(WindowTree::default())),
            res,
            texts,
            draw: DrawList::default(),
            display: DisplaySize::unscaled(1280.0, 720.0),
            actions: Rc::default(),
            requests: Rc::default(),
            screen: Screen::None,
            error: None,
            characters: None,
            creation: None,
            keys: KeyMods::default(),
            caps_indicator: None,
            overlay_open: std::env::var("OPENSTAR_LUA_OVERLAY").is_ok() || std::env::var("OPENSTAR_PROFILE_OVERLAY").is_ok(),
            overlay_client: std::env::var("OPENSTAR_PROFILE_OVERLAY").is_ok(),
            last_frame: FrameSample::default(),
            last_update: Instant::now(),
            held_mouse: std::env::var("OPENSTAR_MOUSE").ok().and_then(|s| {
                let (x, y) = s.split_once(',')?;
                Some(((x.trim().parse().ok()?, y.trim().parse().ok()?), None))
            }),
            version: format!("Openstar {}", env!("CARGO_PKG_VERSION")),
            sound: None,
            floater_queue: None,
            floaters: FloaterLayer::default(),
            ingame_info: None,
            ingame_units: None,
            ingame_items: None,
            cvars,
            options,
            store: None,
            settings,
            login: None,
            realms: None,
            realm_messages: Rc::default(),
            music: None,
        }
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    /// The size the UI is laid out at, and its scale to the window.
    pub fn display(&self) -> DisplaySize {
        self.display
    }

    /// The PreGame screens' 3D stage and its models; `None` without game data.
    pub fn stage(&self) -> Option<(&Rc<Stage>, &Rc<StageModels>)> {
        Some((&self.stage, self.models.as_ref()?))
    }

    /// Where the mouse is on the stage, `None` while the Options or the error screen is over it.
    pub fn stage_cursor(&self) -> Option<(f32, f32)> {
        let covered = self.error.is_some() || self.options.as_ref().is_some_and(|o| o.visible());
        self.held_mouse.map(|(at, _)| at).or(self.mouse).filter(|_| !covered)
    }

    /// Where `OPENSTAR_MOUSE` holds the mouse, if it does.
    pub fn held_mouse(&self) -> Option<(f32, f32)> {
        self.held_mouse.map(|(at, _)| at)
    }

    /// The name of the cursor to show (`openstar_ui::cursor`): what the screen on top asks for, else in the world the one
    /// for the unit under the mouse, or the game's own over none.
    pub fn cursor(&self) -> String {
        if self.error.is_some() {
            return cursor::DEFAULT.to_owned();
        }
        let options = self.options.as_ref().filter(|o| o.visible()).map(|o| &o.tree);
        let store = self.store.as_ref().filter(|s| s.visible()).map(|s| &s.tree);
        let on_top = options.or(store);
        let asked = on_top.unwrap_or(&self.tree).borrow().cursor(&self.res.borrow());
        let in_world = self.screen == Screen::InGame && on_top.is_none();
        asked.unwrap_or_else(|| match &self.ingame_units {
            Some(units) if in_world => units.mouse_over_cursor().unwrap_or_else(|| cursor::DEFAULT_GAME.to_owned()),
            _ => cursor::DEFAULT.to_owned(),
        })
    }

    /// The left mouse button on a PreGame screen, where no window took it: a click as it comes up, and a double one
    /// as it goes down again soon after in the same place (`FUN_14004d2b0`).
    fn click_stage(&mut self, state: ElementState) {
        let Some(at) = self.mouse.or(self.held_mouse.map(|(at, _)| at)) else { return };
        if state == ElementState::Released {
            return self.stage.click(false);
        }
        let again = |(when, was): (Instant, (f32, f32))| {
            when.elapsed() < DOUBLE_CLICK && (at.0 - was.0).abs() <= 2.0 && (at.1 - was.1).abs() <= 2.0
        };
        if self.pressed.take().is_some_and(again) {
            self.stage.click(true);
        } else {
            self.pressed = Some((Instant::now(), at));
        }
    }

    /// Start a screen: a new Lua state and window tree, the screen's addons,
    /// then `OnLoad`. `setup` registers screen libraries before the addons
    /// run.
    fn start_screen(
        &mut self,
        screen: Screen,
        strata: &[&str],
        addons: ScreenAddons<'_>,
        setup: impl FnOnce(&mut LuaRuntime, &Self) -> mlua::Result<()>,
        log_line: &mut dyn FnMut(String),
    ) {
        // Drop the previous screen's state before building the next one, the in-game addons saving theirs first.
        self.save_ingame_data();
        self.store = None;
        self.runtime = None;
        if screen == Screen::InGame {
            // The PreGame UI goes with its stage.
            self.stage.clear();
        }
        *self.tree.borrow_mut() = WindowTree::new(strata);
        if let Some(fs) = &self.fs {
            self.tree.borrow_mut().set_alpha_test(alpha_test(Arc::clone(fs), Rc::clone(&self.res)));
        }
        self.screen = screen;
        self.characters = None;
        self.caps_indicator = None;
        self.login = None;
        self.realms = None;
        self.sound = None;
        self.floater_queue = None;
        self.floaters.clear();

        let mut runtime = match LuaRuntime::with_console_variables(Rc::clone(&self.cvars)) {
            Ok(rt) => rt,
            Err(e) => {
                log_line(format!("Lua runtime unavailable: {e}"));
                return;
            }
        };
        if let Some(files) = &self.files {
            runtime.attach_ui(
                Rc::clone(&self.tree),
                Rc::clone(&self.res),
                Rc::clone(files) as Rc<dyn UiFiles>,
            );
        }
        if let Err(e) = setup(&mut runtime, self) {
            log_line(format!("screen setup failed: {e}"));
        }
        if let Some(fs) = &self.fs {
            match addons {
                ScreenAddons::Folders(folders) => {
                    let source = |path: &str| read_ui_file(fs, path);
                    for folder in folders {
                        if let Err(e) = runtime.add_addon(&source, folder) {
                            log_line(format!("addon {folder}: {e}"));
                        }
                    }
                }
                ScreenAddons::InGame(info) => {
                    crate::ingame_ui::add_ingame_addons(&runtime, fs, info);
                }
            }
            runtime.load_addons();
            let (mut clean, mut off) = (0, 0);
            for a in runtime.addons() {
                let state = match a.status {
                    AddonStatus::Running if a.errors.is_empty() => {
                        clean += 1;
                        continue;
                    }
                    AddonStatus::NotLoaded if a.errors.is_empty() => {
                        off += 1;
                        continue;
                    }
                    other => format!("{other:?}: {}", a.errors.join("; ")),
                };
                log_line(format!("addon {}: {state}", a.name));
            }
            log_line(format!(
                "{screen:?} screen: {clean} of {} addon(s) loaded cleanly, {off} not loaded",
                runtime.addons().len()
            ));
        }
        // The Options screen acts on the world's addon manager while there is one.
        if let Some(options) = &self.options {
            options.attach_world((screen == Screen::InGame).then_some(&runtime));
        }
        if let Ok(path) = std::env::var("OPENSTAR_LUA_SCRIPT") {
            match std::fs::read(&path) {
                Ok(src) => match runtime.exec(DEBUG_SCRIPT_ADDON, &path, &src) {
                    Ok(()) => log_line(format!("ran Lua script {path}")),
                    Err(e) => log_line(format!("Lua script {path} failed: {e}")),
                },
                Err(e) => log_line(format!("cannot read Lua script {path}: {e}")),
            }
        }
        log::info!(
            "{screen:?} screen: Lua heap {} KiB, {} window(s)",
            runtime.memory_bytes() / 1024,
            self.tree.borrow().len()
        );
        self.runtime = Some(runtime);
    }

    /// What a Lua chunk gives in the screen's state, printed, for `OPENSTAR_DRIVE`.
    pub fn debug_eval(&self, code: &str) -> String {
        let Some(runtime) = &self.runtime else { return "no screen".into() };
        match runtime.eval("drive", code) {
            Ok(values) => values.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(", "),
            Err(e) => format!("error: {e}"),
        }
    }

    /// The errors of every addon so far.
    #[cfg(test)]
    pub(crate) fn addon_errors(&self) -> Vec<String> {
        self.runtime.iter().flat_map(|r| r.addons()).flat_map(|a| a.errors).collect()
    }

    /// `PreGameLib`, which every PreGame screen has.
    fn register_pregame(&self, runtime: &mut LuaRuntime) -> mlua::Result<()> {
        runtime.register(PreGameLib {
            version: self.version.clone(),
            realm_messages: Rc::clone(&self.realm_messages),
            names: self.creation.as_ref().map(|c| c.names()).unwrap_or_default(),
            requests: Rc::clone(&self.requests),
            stage: Rc::clone(&self.stage),
        })
        .map_err(mlua::Error::external)
    }

    /// The login screen. `account`: back from its error screen, the account last signed in with. `servers`: the line
    /// that names the servers.
    pub fn enter_login(&mut self, account: Option<&str>, servers: &str, mut log_line: impl FnMut(String)) {
        let addons = pregame_addons(LOGIN_ADDONS);
        self.start_screen(Screen::Login, LOGIN_STRATA, ScreenAddons::Folders(&addons), |rt, host| host.register_pregame(rt), &mut log_line);
        self.pump_requests();
        let Some(rt) = &self.runtime else { return };
        let form = LoginForm::new();
        match form.load(rt, account, servers) {
            Ok(true) => {
                let tree = self.tree.borrow();
                self.caps_indicator = (tree.all_windows().into_iter())
                    .find(|id| tree.get(*id).is_some_and(|w| w.name == "CapsLockIndicator"));
            }
            Ok(false) => log_line("UI/ClientLoginForms.xml: no LoginWindow form".into()),
            Err(e) => log_line(format!("login form: {e}")),
        }
        self.login = Some(form);
    }

    /// The realm-select screen, its list still to come ([`Self::set_realm_list`]).
    pub fn enter_realm_select(&mut self, mut log_line: impl FnMut(String)) {
        let addons = pregame_addons(REALM_ADDONS);
        let (sound, realms) = (SoundLib::default(), Rc::new(RealmSelect::default()));
        let (library, state) = (sound.clone(), Rc::clone(&realms));
        self.start_screen(
            Screen::RealmSelect,
            REALM_STRATA,
            ScreenAddons::Folders(&addons),
            move |rt, host| {
                host.register_pregame(rt)?;
                rt.attach_lib_rows(Rc::new(crate::units::lib_rows(host.fs.as_deref())));
                rt.register(library).map_err(mlua::Error::external)?;
                rt.register(RealmSelectScreenLib(state)).map_err(mlua::Error::external)
            },
            &mut log_line,
        );
        self.sound = Some(sound);
        self.realms = Some(realms);
        self.pump_requests();
    }

    /// 0x0761 on the realm-select screen (`FUN_140045e30`): the list, `RealmListChanged`, then no network status.
    pub fn set_realm_list(&self, list: &openstar_protocol::wire::RealmList) {
        let Some(realms) = &self.realms else { return };
        realms.set_list(list, |id| self.text(id));
        self.fire("RealmListChanged", ());
        self.network_status(None);
    }

    /// 0x0763.
    pub fn set_realm_messages(&self, messages: Vec<String>) {
        self.realm_messages.replace(messages);
    }

    /// The error screen ([`crate::error_screen`]) over the one there is, which goes on below it.
    pub fn show_error(&mut self, text: &str) {
        let files = self.files.clone().map(|files| files as Rc<dyn UiFiles>);
        self.error = Some(ErrorScreen::new(files, &self.res, &self.cvars, text));
    }

    /// Whether the error screen is up.
    pub fn shows_error(&self) -> bool {
        self.error.is_some()
    }

    /// Take the error screen down. Returns whether there was one.
    pub fn close_error(&mut self) -> bool {
        self.error.take().is_some()
    }

    /// Draw the error screen over `below`, the frame's other windows, if there are any and it is up.
    pub fn with_error(&self, below: Option<&DrawList>, (width, height): (f32, f32)) -> Option<DrawList> {
        let error = self.error.as_ref()?;
        let mut list = below.cloned().unwrap_or_else(|| {
            let mut list = DrawList::default();
            list.set_scale(self.display.scale);
            list
        });
        // A list in the window's pixels, as the loading screen's, goes on in them.
        let scaled = list.scale() == self.display.scale;
        let display = if scaled { self.display } else { DisplaySize::unscaled(width, height) };
        let mut res = self.res.borrow_mut();
        res.fonts.set_scale(display.scale);
        error.draw(&mut list, display, &mut res);
        res.fonts.set_scale(self.display.scale);
        Some(list)
    }

    /// The character screen's game data, read on the first call.
    pub fn creation_data(&mut self) -> Rc<CreationData> {
        let fs = self.fs.as_deref();
        Rc::clone(self.creation.get_or_insert_with(|| {
            let start = Instant::now();
            let data = Rc::new(CreationData::load(fs));
            log::debug!(target: "tables", "character screen data read in {:.1?}", start.elapsed());
            data
        }))
    }

    /// A `LocalizedText.tbl` row, empty without one (`FUN_14034bdd0`).
    pub fn text(&self, id: u32) -> String {
        self.texts.as_ref().filter(|_| id != 0).and_then(|text| text(id)).unwrap_or_default()
    }

    /// [`Self::text`] with what fills it in.
    pub fn format_text(&self, id: u32, arg: &FailureArg) -> String {
        let text = self.text(id);
        match arg {
            FailureArg::None => openstar_lua::weasel::format_texts(&text, &[]),
            FailureArg::First(a) => openstar_lua::weasel::format_texts(&text, std::slice::from_ref(a)),
            FailureArg::Named(name, a) => openstar_lua::weasel::format_named(&text, &[(name, a.clone())]),
        }
    }

    /// `NetworkStatus` (`FUN_14003e470`): the status, or no argument to take it down.
    pub fn network_status(&self, status: Option<String>) {
        match status {
            Some(s) => self.fire("NetworkStatus", s),
            None => self.fire("NetworkStatus", ()),
        }
    }

    /// Run something of the login form's, on its screen.
    fn login_form<R>(&self, f: impl FnOnce(&LoginForm, &mlua::Lua) -> mlua::Result<R>) -> Option<R> {
        let (form, rt) = (self.login.as_ref()?, self.runtime.as_ref()?);
        f(form, rt.lua()).map_err(|e| log::warn!(target: "ui", "login form: {e}")).ok()
    }

    /// The account wants its one-time password.
    pub fn one_time_password(&self) {
        self.login_form(LoginForm::one_time_password);
        self.network_status(None);
    }

    /// The account wants the code mailed for this address.
    pub fn ip_verification(&self) {
        self.login_form(LoginForm::ip_verification);
        self.network_status(None);
    }

    /// Fill in the form and sign in, as `OPENSTAR_AUTO_LOGIN` does.
    pub fn sign_in(&self, account: String, password: String) {
        self.login_form(|form, _| {
            form.sign_in(account, password);
            Ok(())
        });
    }

    /// The login failed. Returns whether the screen's addon showed it, and the account it was for.
    pub fn login_failed(&self, error: &str) -> (bool, String) {
        let taken = self.login_form(|form, lua| form.failed(lua, error)).unwrap_or(false);
        (taken, self.login.as_ref().map(|f| f.account()).unwrap_or_default())
    }

    /// The line that names the servers (`FUN_140036cf0` writes it every frame).
    pub fn set_servers(&self, line: &str) {
        let mut tree = self.tree.borrow_mut();
        let id = tree.all_windows().into_iter().find(|id| tree.get(*id).is_some_and(|w| w.name == "AuthString"));
        if let Some(w) = id.filter(|id| tree.get(*id).is_some_and(|w| w.text != line)).and_then(|id| tree.get_mut(id)) {
            w.text = line.to_owned();
        }
    }

    /// The `SoundContext` row of the PreGame screens' music and ambience, if `SetMusic` named one.
    pub fn music(&self) -> Option<u32> {
        self.music
    }

    /// The session joined this realm: its account's settings are open and `login.realm` names the realm
    /// (`FUN_1400114e0`, `FUN_140011800`).
    pub fn joined_realm(&mut self, account: &openstar_lua::SaveIdentity, realm: &str) {
        self.settings.follow(&self.cvars, account);
        self.cvars.borrow_mut().set(openstar_lua::cvars::LOGIN_ACCOUNT, CVar::String(
            account.account.as_ref().map(|(a, _)| a.clone()).unwrap_or_default(),
        ));
        self.cvars.borrow_mut().set(openstar_lua::cvars::LOGIN_REALM, CVar::String(realm.to_owned()));
    }

    /// The character screen before the server's character list, for the realm's queue.
    pub fn enter_character_wait(&mut self, characters: &Rc<CharScreen>, log_line: impl FnMut(String)) {
        self.build_character_screen(characters, log_line);
    }

    /// The character screen over `characters`, whose list the addons are told of (`CharacterList`).
    pub fn enter_character_select(&mut self, characters: &Rc<CharScreen>, log_line: impl FnMut(String)) {
        self.build_character_screen(characters, log_line);
        self.fire_character_events(&[Event::CharacterList]);
        // `OPENSTAR_CHAR_ZOOM=<0..1>` moves Character.lua's camera slider (1 = the face close-up it zooms to), for
        // render-accuracy captures.
        let zoom = std::env::var("OPENSTAR_CHAR_ZOOM").ok().and_then(|s| s.parse::<f32>().ok());
        if let (Some(rt), Some(zoom)) = (&self.runtime, zoom) {
            let script = format!(
                "g_cameraSlider = {}\ng_arActors.mainScene:Animate(0, g_cameraAnimation, 0, true, false, 0, g_cameraSlider)",
                zoom.clamp(0.0, 1.0),
            );
            if let Err(e) = rt.exec("Openstar", "zoom", script.as_bytes()) {
                log::warn!("OPENSTAR_CHAR_ZOOM: {e}");
            }
        }
    }

    fn build_character_screen(&mut self, characters: &Rc<CharScreen>, mut log_line: impl FnMut(String)) {
        // `GetRandomName` reads its data.
        self.creation_data();
        characters.enter();
        let (state, stage) = (Rc::clone(characters), Rc::clone(&self.stage));
        if let Some(models) = &self.models {
            models.set_account(characters.units());
        }
        let addons = pregame_addons(CHARACTER_ADDONS);
        let sound = SoundLib::default();
        let library = sound.clone();
        self.start_screen(
            Screen::Character,
            CHARACTER_STRATA,
            ScreenAddons::Folders(&addons),
            move |rt, host| {
                host.register_pregame(rt)?;
                // The rows `Sound`'s constants are named after.
                rt.attach_lib_rows(Rc::new(crate::units::lib_rows(host.fs.as_deref())));
                rt.attach_currencies(Rc::new(crate::units::currencies(host.fs.as_deref())));
                if let Some(models) = &host.models {
                    let (stage, models) = (Rc::clone(&stage), Rc::clone(models));
                    rt.lua().set_app_data(ActorLooks(Rc::new(move |_, actor| {
                        Some(models.creation_look(&stage.figure(actor_arg(actor)?)?))
                    })));
                }
                crate::charscreen::install(rt, state, stage, host.models.clone(), library)
            },
            &mut log_line,
        );
        self.sound = Some(sound);
        self.characters = Some(Rc::clone(characters));
        self.pump_requests();
    }

    /// Tell the character screen's addons what its messages changed ([`CharScreen::apply`]); nothing on another
    /// screen.
    pub fn fire_character_events(&self, events: &[Event]) {
        let (Some(rt), Some(characters)) = (&self.runtime, &self.characters) else { return };
        for event in events {
            if let Err(e) = characters.fire(rt.lua(), event) {
                log::warn!(target: "lua", "{event:?}: {e}");
            }
        }
    }

    /// The in-game UI: the in-game addons over the session's `units` and
    /// `info` (FUN_140538fd0 loads them on entering the world).
    pub fn enter_world(
        &mut self,
        units: Rc<Units>,
        info: Rc<GameInfo>,
        items: Rc<openstar_lua::ItemData>,
        mut log_line: impl FnMut(String),
    ) {
        // The character's settings are open before the world and its UI are made (`FUN_140034330`, on the first
        // 0x00AD): the addons' ready callbacks and the login's events see that character's console variables
        // (`hud.xpBarDisplay`), and what they set is kept for it. What the variables drive follows with the frame's
        // `follow_settings`.
        self.settings.follow(&self.cvars, &info.save_identity());
        self.start_world(units, info, items, &mut log_line);
    }

    /// `RequestReloadUI` (FUN_14053b4a0) and the Options screen's `ReloadUI`: close the in-game UI (its addons
    /// save their data and `Addons.xml` is written) and build it again. The console variables are the session's
    /// and stay as they are.
    fn reload_ingame_ui(&mut self) {
        let (Some(units), Some(info), Some(items)) =
            (self.ingame_units.clone(), self.ingame_info.clone(), self.ingame_items.clone())
        else {
            return;
        };
        log::info!(target: "lua", "reloading the UI");
        let known = Rc::clone(&units);
        self.start_world(units, info, items, &mut |line| log::info!(target: "lua", "{line}"));
        // The new addons know none of the units (`0x14053957f`, `spec/rules/ui-lifecycle.md` §1.1).
        known.announce_units();
    }

    fn start_world(
        &mut self,
        units: Rc<Units>,
        info: Rc<GameInfo>,
        items: Rc<openstar_lua::ItemData>,
        log_line: &mut dyn FnMut(String),
    ) {
        let Some(fs) = self.fs.clone() else {
            log_line("in-game UI: no game data mounted".to_owned());
            return;
        };
        let (store_fs, store_units, store_info, store_items) =
            (Arc::clone(&fs), Rc::clone(&units), Rc::clone(&info), Rc::clone(&items));
        let libs = Rc::new(RefCell::new(None));
        let slot = Rc::clone(&libs);
        let session = Rc::clone(&info);
        let unit_store = Rc::clone(&units);
        let item_data = Rc::clone(&items);
        crate::user_data::load_tutorials(&units);
        crate::user_data::load_level_up_unlocks(&units);
        crate::user_data::load_macros(&units);
        self.start_screen(
            Screen::InGame,
            crate::ingame_ui::INGAME_STRATA,
            ScreenAddons::InGame(&session),
            move |rt, host| {
                if let Some(models) = &host.models {
                    models.set_account(Rc::clone(&units));
                    rt.attach_customization(Rc::clone(models) as Rc<dyn StageHost>);
                }
                *slot.borrow_mut() = Some(crate::ingame_ui::register_ingame_libs(rt, &fs, units, info, items));
                Ok(())
            },
            log_line,
        );
        if let Some(libs) = libs.take() {
            self.sound = Some(libs.sound);
            self.floater_queue = Some(libs.floaters);
        }
        // FUN_140139ae0 hands the addons their saved data right after their `OnLoad`s.
        if let Some(rt) = &self.runtime {
            crate::user_data::restore(rt, &session);
        }
        self.store = crate::store_ui::StoreUi::new(
            &store_fs,
            Rc::clone(&self.res),
            Rc::clone(&self.cvars),
            store_units,
            store_info,
            store_items,
            log_line,
        );
        self.ingame_info = Some(session);
        self.ingame_units = Some(unit_store);
        self.ingame_items = Some(item_data);
    }

    /// The in-game addons' `OnSave`, written to the user's `AddonSaveData`, and the addon settings to its
    /// `Addons.xml` (FUN_140539640, as the in-game UI closes). Nothing outside the world.
    fn save_ingame_data(&mut self) {
        self.ingame_units = None;
        self.ingame_items = None;
        let Some(info) = self.ingame_info.take() else { return };
        if let (Some(rt), Screen::InGame) = (&self.runtime, self.screen) {
            crate::user_data::save(rt, &info);
            crate::user_data::save_addons_xml(rt);
        }
    }

    /// In game: fire the Apollo events the session's messages raised
    /// (`Units::apply` queues them).
    pub fn fire_unit_events(&self) {
        let Some(rt) = &self.runtime else { return };
        if self.screen != Screen::InGame {
            return;
        }
        rt.fire_unit_events();
        if let Some(units) = &self.ingame_units {
            crate::user_data::save_tutorials(units);
            crate::user_data::save_level_up_unlocks(units);
            crate::user_data::save_macros(units);
        }
    }

    /// Tell the addons of the text floaters that ended since the last call (`MessageFinished`, with what
    /// `ShowTextFloater` returned): the stock MessageManager shows the next message of a field only then.
    pub fn fire_floaters_ended(&mut self) {
        let ended = self.floaters.take_ended();
        let Some(rt) = self.runtime.as_ref().filter(|_| self.screen == Screen::InGame) else { return };
        for handle in ended {
            let floater = mlua::Value::LightUserData(mlua::LightUserData(handle as usize as *mut std::ffi::c_void));
            if let Err(e) = rt.fire_event("MessageFinished", floater) {
                log::warn!(target: "lua", "MessageFinished: {e}");
            }
        }
    }

    /// What the addons asked `Sound` to play since the last call, the windows' sounds and the game's own UI sounds.
    pub fn take_sounds(&self) -> Vec<SoundRequest> {
        let mut out = self.sound.as_ref().map(SoundLib::drain).unwrap_or_default();
        out.extend(self.trees().flat_map(|t| t.borrow_mut().take_sounds()).map(SoundRequest::Named));
        out.extend(self.ingame_units.iter().flat_map(|u| u.drain_context_sounds()));
        out
    }

    /// Fire an event to the current screen's addons.
    pub fn fire(&self, event: &str, args: impl mlua::IntoLuaMulti) {
        if let Some(rt) = &self.runtime {
            if let Err(e) = rt.fire_event(event, args) {
                log::warn!(target: "lua", "{event}: {e}");
            }
        }
    }

    pub fn take_actions(&mut self) -> Vec<PreGameAction> {
        self.pump_requests();
        let mut actions = std::mem::take(&mut *self.actions.borrow_mut());
        if let Some(characters) = &self.characters {
            actions.extend(characters.take_actions());
        }
        actions
    }

    /// Carry out what the screen's natives asked for: the music and the Options screen here, the rest as actions.
    fn pump_requests(&mut self) {
        let mut options = false;
        for r in self.requests.take() {
            match r {
                PreGameRequest::SetMusic(m) => self.music = u32::try_from(m).ok(),
                PreGameRequest::InvokeOptions => options = true,
            }
        }
        let mut actions = self.actions.borrow_mut();
        for r in self.login.as_ref().map(|f| f.take_requests()).unwrap_or_default() {
            actions.push(match r {
                LoginRequest::SignIn { account, password } => PreGameAction::Login { account, password },
                LoginRequest::Code { code, remember } => PreGameAction::SubmitCode { code, remember },
                LoginRequest::Cancel => PreGameAction::CancelLogin,
                LoginRequest::Quit => PreGameAction::Exit,
                LoginRequest::InvokeOptions => {
                    options = true;
                    continue;
                }
                // The stock form has no button for it.
                LoginRequest::OpenWebsite => continue,
            });
        }
        let realms = self.realms.as_ref().map(|r| r.take_requests()).unwrap_or_default();
        actions.extend(realms.into_iter().map(PreGameAction::RealmSelect));
        drop(actions);
        if let Some(screen) = self.options.as_ref().filter(|_| options) {
            screen.open();
        }
    }

    /// Feed a window event to the UI. Returns true if a window took it.
    ///
    /// While the Options screen is open it takes every event, its windows first, and Escape and Enter also go to
    /// its addon as `SystemKeyDown` (27, 13), which closes it on Escape. **PROVISIONAL**: how the client keeps the
    /// game's input from the screen while it is linked is not traced; it is modal here.
    pub fn window_event(&mut self, event: &WindowEvent) -> bool {
        if let WindowEvent::ModifiersChanged(m) = event {
            let s = m.state();
            self.keys = KeyMods {
                shift: s.shift_key(),
                control: s.control_key(),
                alt: s.alt_key(),
            };
            return false;
        }
        match event {
            WindowEvent::CursorMoved { position, .. } => self.mouse = Some((position.x as f32, position.y as f32)),
            WindowEvent::CursorLeft { .. } if !self.driven => self.mouse = None,
            _ => {}
        }
        if let Some(options) = self.options.as_ref().filter(|o| o.visible()) {
            if let WindowEvent::KeyboardInput { event: key, .. } = event {
                if key.state == ElementState::Pressed {
                    match key.logical_key {
                        WKey::Named(NamedKey::Escape) => options.system_key_down(27),
                        WKey::Named(NamedKey::Enter) => options.system_key_down(13),
                        _ => {}
                    }
                }
            }
            tree_event(&mut options.tree.borrow_mut(), &self.display, self.keys, event, &|_| String::new());
            return true;
        }
        // The open store takes every event too: the client switches the input to its own mode (0xcd).
        if let Some(store) = self.store.as_ref().filter(|s| s.visible()) {
            if is_escape_press(event) {
                store.system_key_down(27);
            }
            tree_event(&mut store.tree.borrow_mut(), &self.display, self.keys, event, &|_| String::new());
            return true;
        }
        if self.error.is_some() {
            // Any character typed (`FUN_140033be0`: WM_CHAR, so not a click nor an arrow).
            if matches!(event, WindowEvent::KeyboardInput { event: k, .. } if k.state == ElementState::Pressed && k.text.is_some()) {
                self.actions.borrow_mut().push(PreGameAction::LeaveError);
            }
            return true;
        }
        // Escape is the screen's before it is its windows'.
        if is_escape_press(event) && self.screen_escape() {
            return true;
        }
        // In the world Escape is the game's (`InputAction.tbl` 7, [`LuaHost::escape`]) unless an edit box has the
        // focus.
        if self.screen == Screen::InGame && is_escape_press(event) && !self.tree.borrow().edit_focused() {
            return false;
        }
        // `WindowKeyDown`'s `strKeyName`: the key named as `GetInputKeyNameText` names it (PROVISIONAL).
        let units = self.ingame_units.clone();
        let key_name = move |code: u32| {
            let key = openstar_lua::keybinding::Key { device: openstar_lua::keybinding::DEVICE_KEYBOARD, code, modifiers: 0 };
            units.as_ref().map(|u| u.key_bindings().key_long_text(key)).unwrap_or_default()
        };
        if self.held_mouse.is_some() && matches!(event, WindowEvent::CursorMoved { .. }) {
            return true;
        }
        let took = tree_event(&mut self.tree.borrow_mut(), &self.display, self.keys, event, &key_name);
        if let (false, WindowEvent::MouseInput { state, button: winit::event::MouseButton::Left, .. }) = (took, event) {
            if matches!(self.screen, Screen::Login | Screen::RealmSelect | Screen::Character) {
                self.click_stage(*state);
            }
        }
        took
    }

    /// The world's Escape action going down or up (`FUN_1404d8a90`, [`openstar_lua::escape`]): closes the in-game
    /// windows, cancels the player's cast or clears the target, else opens the Options screen.
    pub fn escape(&mut self, down: bool) {
        if self.escape_opens(down) {
            self.open_options();
        }
    }

    /// Escape for a controller's Menu button: with nothing to cancel it opens the main menu, or the Options screen when
    /// that does not come up: no addon has one, or its addon failed, whose half-made window then goes.
    ///
    /// **DELIBERATE DEVIATION**: the client has neither controllers nor that menu (`docs/CONTROLLER.md`).
    pub fn main_menu(&mut self) {
        if !self.escape_opens(true) {
            return;
        }
        // A handler that raised an error gives no result, and one of a suspended addon is not called.
        let results = self.runtime.as_ref().and_then(|rt| rt.fire_event("InvokeOptionsDialog", ()).ok());
        let ran = results.is_some_and(|r| !r.is_empty());
        if !ran || !self.tree.borrow().shows_escapable() {
            log::warn!(target: "ui", "no main menu came up, so the system menu opens");
            self.tree.borrow_mut().close_escapable();
            self.open_options();
        }
    }

    /// Takes Escape's first step that applies. Whether that is to open the Options screen, which is left to the caller.
    fn escape_opens(&mut self, down: bool) -> bool {
        let Some(units) = self.ingame_units.clone().filter(|_| self.screen == Screen::InGame) else { return false };
        let step = openstar_lua::escape::escape(&units, &mut self.tree.borrow_mut(), down);
        log::debug!(target: "ui", "Escape: {step:?}");
        step == openstar_lua::escape::Escape::OpenOptions
    }

    fn open_options(&self) {
        if let Some(options) = &self.options {
            options.open();
        }
    }

    /// Escape from a controller, which no window event brings: to what has it before the world does ([`Self::window_event`]).
    /// Whether anything did.
    pub fn pad_escape(&mut self) -> bool {
        if let Some(options) = self.options.as_ref().filter(|o| o.visible()) {
            options.system_key_down(27);
        } else if let Some(store) = self.store.as_ref().filter(|s| s.visible()) {
            store.system_key_down(27);
        } else if self.error.is_some() {
            self.actions.borrow_mut().push(PreGameAction::LeaveError);
        } else if self.screen == Screen::Login && self.login_form(|form, _| Ok(form.state())) == Some(LoginState::Idle) {
            // With nothing to cancel Escape closes the game here, which is too much for B. There is a button for it.
        } else if !self.screen_escape() {
            let mut tree = self.tree.borrow_mut();
            return (self.screen != Screen::InGame || tree.edit_focused()) && tree.key_down(Key::Escape);
        }
        true
    }

    /// Escape as a PreGame screen takes it (`FUN_140037000`, `FUN_140045990`, `FUN_140020e30`). Whether there is one.
    fn screen_escape(&mut self) -> bool {
        match self.screen {
            Screen::Login => {
                self.login_form(LoginForm::escape);
            }
            Screen::RealmSelect => self.fire("RealmBack", ()),
            Screen::Character => self.fire("CharacterBack", ()),
            _ => return false,
        }
        true
    }

    /// Where the mouse is in the window (pixels), `None` outside it.
    pub fn mouse(&self) -> Option<(f32, f32)> {
        self.mouse
    }

    /// The windows that have the mouse: the Options screen's or the store's while one is open.
    fn mouse_tree(&self) -> &Rc<RefCell<WindowTree>> {
        let options = self.options.as_ref().filter(|o| o.visible()).map(|o| &o.tree);
        options.or_else(|| self.store.as_ref().filter(|s| s.visible()).map(|s| &s.tree)).unwrap_or(&self.tree)
    }

    /// Whether the mouse is over something to click or type in ([`WindowTree::over_control`]).
    pub fn over_control(&self) -> bool {
        self.mouse_tree().borrow().over_control()
    }

    /// Where a step of the D-pad from `at` takes the mouse, in the window's pixels ([`WindowTree::step`]).
    pub fn step(&self, way: openstar_lua::openstar_ui::step::Way, at: (f32, f32)) -> Option<(f32, f32)> {
        if self.error.is_some() {
            return None;
        }
        let (x, y) = self.mouse_tree().borrow_mut().step(way, self.display.to_ui(at))?;
        Some((x * self.display.scale, y * self.display.scale))
    }

    /// Look which windows are up for the D-pad; `moved` when the cursor went by the stick ([`WindowTree::follow_panes`]).
    pub fn follow_panes(&self, moved: bool) {
        self.mouse_tree().borrow_mut().follow_panes(moved);
    }

    /// The name of the window under the mouse, for the log.
    pub fn under_mouse(&self) -> String {
        let tree = self.mouse_tree().borrow();
        tree.hover().and_then(|h| tree.get(h)).map_or("no window".into(), |w| w.name.clone())
    }

    /// Keep the settings layers in step with the session `id` names (its account, realm and character), and return
    /// (and log) the console variables that changed since the last frame, for the systems they drive: where the
    /// client calls their change callbacks (`docs/OPTIONS_SETTINGS.md`).
    pub fn follow_settings(&mut self, id: &openstar_lua::SaveIdentity) -> Vec<String> {
        self.settings.follow(&self.cvars, id);
        let changed = self.cvars.borrow_mut().take_changed();
        if !changed.is_empty() {
            let cvars = self.cvars.borrow();
            for name in &changed {
                log::debug!(target: "cvars", "{name} = {:?}", cvars.value(name));
            }
            // The ones the game state reads (the combat log's filter and the like), also when the Options screen or a
            // settings file changed them rather than one of the game's addons.
            if let Some(units) = &self.ingame_units {
                units.sync_console_variables(&cvars);
            }
        }
        changed
    }

    /// Whether the mouse is over a window: one of the in-game UI's, or anything while another screen covers the world.
    pub fn mouse_over_window(&self) -> bool {
        self.tree.borrow().hover().is_some() || self.covers_world()
    }

    /// Whether the Options screen, the store or the error screen covers the world.
    pub fn covers_world(&self) -> bool {
        self.error.is_some() || self.options.as_ref().is_some_and(|o| o.visible()) || self.store.as_ref().is_some_and(|s| s.visible())
    }

    /// Whether a window of the in-game UI wants the mouse ([`WindowTree::interrupts`]).
    pub fn interrupts(&self) -> bool {
        self.tree.borrow().interrupts()
    }

    /// The console variables.
    pub fn cvars(&self) -> &ConsoleVariables {
        &self.cvars
    }

    /// `EnumerateDisplayModes`' list, once the window knows its monitor.
    pub fn set_display_modes(&self, modes: Vec<openstar_lua::options::DisplayMode>) {
        if let Some(options) = &self.options {
            options.link.set_display_modes(modes);
        }
    }

    /// Run the frame's UI work: Lua timers, window animations, event
    /// dispatch, layout, and the draw list for a window of `width`×`height` pixels.
    /// `world`: in the world, once it is loaded, what the windows that follow units are placed by. `stage` is the
    /// world the floaters are in; without it (the world still loading) they wait.
    pub fn frame(
        &mut self,
        width: f32,
        height: f32,
        world: Option<&dyn WorldView>,
        stage: Option<&dyn FloaterStage>,
    ) {
        // FUN_14053a990 checks `RequestReloadUI`'s flag first: it reloads the UI and skips the frame's other UI
        // work (the draw list keeps the last frame's quads for this one frame).
        if self.screen == Screen::InGame && self.runtime.as_ref().is_some_and(|rt| rt.take_reload_request()) {
            self.reload_ingame_ui();
            self.last_update = Instant::now();
            return;
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last_update).as_secs_f64();
        self.last_update = now;
        // A minimised window has no size: the UI keeps the one it had. The scale is worked out anew each frame, as the
        // client's is, so a change of `ui.scale` shows at once.
        let had = self.display;
        if width > 0.0 && height > 0.0 {
            self.display = DisplaySize::of((width, height), ui_scale(&self.cvars));
        }
        let display = self.display;
        let rescaled = display.scale != had.scale;
        self.draw.set_scale(display.scale);
        self.res.borrow_mut().fonts.set_scale(display.scale);
        {
            let mut tree = self.tree.borrow_mut();
            let old = tree.display();
            tree.set_display(display);
            {
                let _t = crate::frame_profile::span("  lua: tree advance");
                tree.advance(dt);
            }
            if let Some((at, last)) = self.held_mouse.as_mut() {
                if rescaled || last.is_none_or(|t| now.duration_since(t).as_secs_f64() >= 1.0) {
                    let (x, y) = display.to_ui(*at);
                    tree.mouse_move(x, y);
                    *last = Some(now);
                }
            }
            if let Some(w) = self.caps_indicator.and_then(|id| tree.get_mut(id)) {
                w.shown = caps_lock_on();
            }
            drop(tree);
            if old != display && self.screen != Screen::None {
                if let Some(rt) = &self.runtime {
                    fire_resized(rt, &old, &display);
                }
            }
        }
        if let Some(rt) = &self.runtime {
            rt.set_key_mods(self.keys);
            if let Some(world) = world {
                {
                    let _t = crate::frame_profile::span("  lua: place windows");
                    rt.place_world_windows(world, Placing::All);
                }
            }
            // The manager's frame, which comes before the UI's (`FUN_14003dfb0`, `0x14003e0e4`).
            rt.fire_stage_events();
            {
                let _t = crate::frame_profile::span("  lua: update");
                rt.update(dt);
            }
            {
                let _t = crate::frame_profile::span("  lua: ui events");
                rt.dispatch_ui_events();
            }
            // The ones the handlers and timers above bound, before their first frame is drawn.
            if let Some(world) = world {
                {
                    let _t = crate::frame_profile::span("  lua: place windows");
                    rt.place_world_windows(world, Placing::New);
                }
            }
            rt.place_actor_windows();
        }
        // The store, whose requests the in-game UI's calls above queued.
        if let Some(store) = &self.store {
            {
                let mut tree = store.tree.borrow_mut();
                tree.set_display(display);
                tree.advance(dt);
                if let Some((at, Some(last))) = self.held_mouse {
                    if last == now {
                        let (x, y) = display.to_ui(at);
                        tree.mouse_move(x, y);
                    }
                }
            }
            store.runtime.set_key_mods(self.keys);
            store.update(dt, self.options.as_ref().is_some_and(|o| o.visible()));
        }
        // The Options screen: opened by `InvokeOptionsScreen`, its timers and window events, then what it asked.
        let outcome = self.options.as_ref().map(|options| {
            {
                let mut tree = options.tree.borrow_mut();
                tree.set_display(display);
                tree.advance(dt);
            }
            options.runtime.set_key_mods(self.keys);
            options.update(dt);
            options.handle_requests(self.runtime.as_ref().filter(|_| self.screen == Screen::InGame))
        });
        if let Some(outcome) = outcome {
            if outcome.quit {
                self.actions.borrow_mut().push(PreGameAction::Exit);
            }
            // `ReloadUI` (FUN_1400446d0) writes `Addons.xml` and reloads, as `RequestReloadUI` does.
            if outcome.reload && self.screen == Screen::InGame {
                self.reload_ingame_ui();
                return;
            }
        }
        let mut res = self.res.borrow_mut();
        let mut tree = self.tree.borrow_mut();
        {
            let _t = crate::frame_profile::span("  lua: layout");
            tree.layout(&res);
        }
        self.draw.clear();
        let _draw_span = crate::frame_profile::span("  lua: draw list");
        let screen = (display.width, display.height);
        let floating = match (&self.floater_queue, stage) {
            (Some(queue), Some(stage)) => {
                self.floaters.tick(queue, dt);
                // Nothing plays the particle effects yet.
                queue.drain_particles();
                self.floaters.place(stage, &display, &mut |text, font| res.fonts.measure(text, font));
                true
            }
            _ => false,
        };
        if floating {
            self.floaters.draw(false, &mut res, screen, &mut self.draw);
        }
        {
            let _t = crate::frame_profile::span("    draw: windows");
            tree.draw(&mut res, &mut self.draw);
        }
        if floating {
            self.floaters.draw(true, &mut res, screen, &mut self.draw);
        }
        // The store over the game while it is open. PROVISIONAL: the client blurs the game behind it.
        if let Some(store) = self.store.as_ref().filter(|s| s.visible()) {
            store.tree.borrow_mut().draw(&mut res, &mut self.draw);
        }
        // The Options screen over the rest while it is open.
        if let Some(options) = self.options.as_ref().filter(|o| o.visible()) {
            options.tree.borrow_mut().draw(&mut res, &mut self.draw);
        }
        drop(tree);
        // The mouse's window is found with the sprites to hand: a `TestAlpha` button asks them where it is solid
        // ([`alpha_test`]), and with them still taken it counted as solid all over, so that of buttons that overlap,
        // as the class hexagons of the character creation do, the topmost had the mouse wherever it was.
        drop(res);
        if self.error.is_some() {
            return;
        }
        // A screen that opens or closes under a mouse that lies still: the one that has it now is told where it is, or a
        // click would go to what was under it when that one had it last (Switch Character for Exit Game). So is the one that
        // is there when the UI's scale changes.
        let options = self.options.as_ref().filter(|o| o.visible()).map(|o| &o.tree);
        let store = self.store.as_ref().filter(|s| s.visible()).map(|s| &s.tree);
        let under = options.or(store).unwrap_or(&self.tree);
        let id = under.borrow().id();
        let another = self.mouse_tree.replace(id).is_some_and(|had| had != id);
        if (another || rescaled) && self.held_mouse.is_none() {
            if let Some((x, y)) = self.mouse.map(|at| display.to_ui(at)) {
                under.borrow_mut().mouse_move(x, y);
            }
        } else if self.mouse.is_some() {
            under.borrow_mut().refresh_hover();
        }
    }

    /// Every UI's window tree.
    fn trees(&self) -> impl Iterator<Item = &Rc<RefCell<WindowTree>>> {
        let store = self.store.as_ref().map(|s| &s.tree);
        let options = self.options.as_ref().map(|o| &o.tree);
        [Some(&self.tree), store, options].into_iter().flatten()
    }

    /// The movie windows of every UI, shown or not.
    pub fn movies(&self) -> Vec<(PreviewId, MovieData)> {
        let mut movies = Vec::new();
        for tree in self.trees() {
            let tree = tree.borrow();
            movies.extend(tree.movies().map(|(window, m)| (PreviewId { tree: tree.id(), window }, m.clone())));
        }
        movies
    }

    /// The movie window `id` started as `generation` is over, or could not be played.
    pub fn movie_ended(&self, id: PreviewId, generation: u32, played: bool) {
        for tree in self.trees().filter(|t| t.borrow().id() == id.tree) {
            let mut tree = tree.borrow_mut();
            if played {
                tree.movie_finished(id.window, generation);
            } else {
                tree.movie_failed(id.window, generation);
            }
        }
    }

    /// The UI's shared fonts and sprites, for what the client draws itself.
    pub fn resources(&self) -> &Rc<RefCell<UiResources>> {
        &self.res
    }

    /// A costume window's model came up: `ModelLoaded` fires in whichever UI the window is of.
    pub fn model_loaded(&self, id: PreviewId, generation: u32) {
        for tree in self.trees() {
            if tree.borrow().id() == id.tree {
                tree.borrow_mut().model_loaded(id.window, generation);
            }
        }
    }

    /// The draw list and glyph atlas for the renderer (borrowed for the
    /// frame's `render` call).
    pub fn with_draw_data<R>(&self, f: impl FnOnce(&DrawList, &mut GlyphAtlas) -> R) -> R {
        let mut res = self.res.borrow_mut();
        f(&self.draw, &mut res.fonts.atlas)
    }

    /// Close the profiler frame. Call once per rendered frame.
    pub fn end_frame(&mut self) {
        if let Some(rt) = &self.runtime {
            self.last_frame = rt.end_frame();
        }
        if let Some(options) = &self.options {
            options.runtime.end_frame();
        }
        if let Some(store) = &self.store {
            store.runtime.end_frame();
        }
    }

    /// Handle the overlay toggle and draw the profiler overlay if it is open.
    pub fn ui(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::F9)) {
            self.overlay_open = !self.overlay_open;
        }
        // The client's phases are timed only while their tab shows.
        crate::frame_profile::set_live(self.overlay_open && self.overlay_client);
        if !self.overlay_open {
            return;
        }
        let mut open = true;
        egui::Window::new("Profiler")
            .open(&mut open)
            .default_pos([12.0, 12.0])
            .default_width(520.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.overlay_client, false, "Lua");
                    ui.selectable_value(&mut self.overlay_client, true, "Client");
                });
                ui.separator();
                if self.overlay_client {
                    crate::frame_profile::draw(ui);
                } else {
                    self.overlay_contents(ui);
                }
            });
        self.overlay_open &= open;
    }

    fn overlay_contents(&mut self, ui: &mut egui::Ui) {
        let Some(runtime) = &self.runtime else {
            ui.weak("no screen loaded");
            return;
        };
        let p = runtime.profiler();
        let budget = p.config().frame_budget;
        let (avg, worst) = p.frame_time_summary();
        let frame = self.last_frame;

        ui.label(format!(
            "frame {}: {:.3} ms, {} call(s)   avg {:.3} ms   worst {:.3} ms   budget {:.1} ms",
            frame.index,
            ms(frame.lua_time),
            frame.calls,
            ms(avg),
            ms(worst),
            ms(budget),
        ));
        ui.label(format!(
            "{:?} screen   heap {:.1} KiB   {} window(s)",
            self.screen,
            runtime.memory_bytes() as f64 / 1024.0,
            self.tree.borrow().len()
        ));

        let samples: Vec<Duration> = p.history().map(|f| f.lua_time).collect();
        frame_graph(ui, &samples, budget);

        ui.separator();
        let mut rows: Vec<_> = p.addons().collect();
        if rows.is_empty() {
            ui.weak("no addons loaded");
        }
        rows.sort_by_key(|(_, s)| std::cmp::Reverse(s.total_time));
        egui::ScrollArea::vertical()
            .max_height(260.0)
            .show(ui, |ui| {
                egui::Grid::new("lua_addons").striped(true).show(ui, |ui| {
                    for h in [
                        "addon", "calls", "total s", "max ms", "ms/frame", "mem KiB", "errs",
                    ] {
                        ui.strong(h);
                    }
                    ui.end_row();
                    for (name, s) in rows {
                        ui.label(name);
                        ui.monospace(s.total_calls.to_string());
                        ui.monospace(format!("{:.3}", s.total_time.as_secs_f64()));
                        ui.monospace(format!("{:.3}", ms(s.longest_call)));
                        let per_frame = ui.monospace(format!("{:.3}", ms(s.call_time_per_frame)));
                        if s.call_time_per_frame > budget {
                            per_frame.highlight();
                        }
                        ui.monospace(format!("{:.1}", s.memory_bytes as f64 / 1024.0));
                        ui.monospace(s.errors.to_string());
                        ui.end_row();
                    }
                });
            });

        drop(p);
        if ui.button("Reset counters").clicked() {
            runtime.profiler_mut().reset_counters();
        }
    }
}

/// Feed a window event to `tree`, with `keys` the modifiers held. The event's pixels become the UI's units by `display`.
/// Returns true if a window took it.
fn tree_event(
    tree: &mut WindowTree, display: &DisplaySize, keys: KeyMods, event: &WindowEvent, key_name: &dyn Fn(u32) -> String,
) -> bool {
    let modifiers = u32::from(keys.shift) | u32::from(keys.control) << 1 | u32::from(keys.alt) << 2;
    // The manager reads the modifiers on each mouse message (FUN_1400e6960).
    tree.set_meta_keys(modifiers);
    match event {
        WindowEvent::CursorMoved { position, .. } => {
            let (x, y) = display.to_ui((position.x as f32, position.y as f32));
            tree.mouse_move(x, y);
            tree.hover().is_some()
        }
        WindowEvent::MouseInput { state, button, .. } => {
            let b = match button {
                winit::event::MouseButton::Left => MouseButton::Left,
                winit::event::MouseButton::Right => MouseButton::Right,
                winit::event::MouseButton::Middle => MouseButton::Middle,
                winit::event::MouseButton::Back => MouseButton::Button4,
                winit::event::MouseButton::Forward => MouseButton::Button5,
                _ => return false,
            };
            tree.mouse_button(b, *state == ElementState::Pressed)
        }
        WindowEvent::MouseWheel { delta, .. } => {
            let notches = match delta {
                MouseScrollDelta::LineDelta(_, y) => *y,
                MouseScrollDelta::PixelDelta(p) => p.y as f32 / 30.0,
            };
            tree.mouse_wheel(notches, modifiers)
        }
        WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
            let key = match &event.logical_key {
                WKey::Named(NamedKey::Enter) => Some(Key::Enter),
                WKey::Named(NamedKey::Tab) => Some(Key::Tab),
                WKey::Named(NamedKey::Escape) => Some(Key::Escape),
                WKey::Named(NamedKey::Backspace) => Some(Key::Backspace),
                WKey::Named(NamedKey::Delete) => Some(Key::Delete),
                WKey::Named(NamedKey::ArrowLeft) => Some(Key::Left),
                WKey::Named(NamedKey::ArrowRight) => Some(Key::Right),
                WKey::Named(NamedKey::ArrowUp) => Some(Key::Up),
                WKey::Named(NamedKey::ArrowDown) => Some(Key::Down),
                WKey::Named(NamedKey::Home) => Some(Key::Home),
                WKey::Named(NamedKey::End) => Some(Key::End),
                _ => None,
            };
            let edit = tree.edit_focused();
            if edit && keys.control && !keys.alt {
                if let Some(used) = edit_shortcut(tree, &event.logical_key) {
                    return used;
                }
            }
            let mut used = key.is_some_and(|k| tree.key_down(k));
            // Any other window with the focus gets the key as `WindowKeyDown` (the Keybind addon's bind buttons).
            let code = match event.physical_key {
                PhysicalKey::Code(c) if !edit => crate::scancode::scan_code(c),
                _ => None,
            };
            if let Some(code) = code {
                used |= tree.window_key_down(&key_name(code), code, modifiers);
                // The character an Enter or `/` types, with nothing focused, goes to the `DefaultTarget` edit box
                // (the chat's input), which takes the focus and the `/`.
                if event.text.is_some() && tree.default_target_key(code) {
                    return true;
                }
            }
            if let Some(text) = &event.text {
                let printable: String = text.chars().filter(|c| !c.is_control()).collect();
                if !printable.is_empty() && !keys.control && !keys.alt {
                    used |= tree.text_input(&printable);
                }
            }
            used
        }
        _ => false,
    }
}

/// Ctrl with A, C, X or V in an edit box. **PROVISIONAL**: the usual keys; how the client's edit box takes them was not
/// read.
fn edit_shortcut(tree: &mut WindowTree, key: &WKey) -> Option<bool> {
    let WKey::Character(c) = key else { return None };
    let clipboard = || arboard::Clipboard::new().map_err(|e| log::warn!(target: "ui", "clipboard: {e}")).ok();
    match c.to_ascii_lowercase().as_str() {
        "a" => Some(tree.select_all()),
        cut @ ("c" | "x") => {
            if let Some((text, mut to)) = tree.selected_text().zip(clipboard()) {
                match to.set_text(text) {
                    Ok(()) if cut == "x" => drop(tree.key_down(Key::Delete)),
                    Ok(()) => {}
                    Err(e) => log::warn!(target: "ui", "clipboard: {e}"),
                }
            }
            Some(true)
        }
        "v" => Some(clipboard().and_then(|mut c| c.get_text().ok()).is_some_and(|text| tree.text_input(&text))),
        _ => None,
    }
}

/// Tells how opaque a sprite is at a place, for the buttons that go by it ([`openstar_lua::openstar_ui::alpha`]). Each
/// texture is read once, when a button with it is first tried.
fn alpha_test(fs: Arc<FileSystem>, res: Rc<RefCell<UiResources>>) -> AlphaTest {
    /// Width and alphas; `None` for a texture that cannot be read, or not of the formats the client reads
    /// (`FUN_1400ffa10`: those with an alpha of its own per texel).
    type Alphas = Option<(u32, Vec<u8>)>;
    let known: RefCell<HashMap<String, Alphas>> = RefCell::default();
    Rc::new(move |name, state, rect, at| {
        let texel = |path: &str, x: u32, y: u32| {
            let mut known = known.borrow_mut();
            let alphas = known.entry(path.to_owned()).or_insert_with(|| {
                let texture = crate::textures::picture(path, &read_ui_file(&fs, path)?).ok()?;
                Some((texture.width, texture.rgba.iter().skip(3).step_by(4).copied().collect()))
            });
            let Some((width, alphas)) = alphas else { return 1.0 };
            let i = (y as usize) * (*width as usize) + x as usize;
            if x < *width { alphas.get(i).map_or(0.0, |&a| f32::from(a) / 255.0) } else { 0.0 }
        };
        // The resources are only taken while the UI is laid out and drawn, when no mouse is looked for.
        let Ok(res) = res.try_borrow() else { return 1.0 };
        sprite_alpha(&res.sprites, name, state, rect, at, &texel)
    })
}

/// Escape going down.
fn is_escape_press(event: &WindowEvent) -> bool {
    matches!(event, WindowEvent::KeyboardInput { event: k, .. }
        if k.state == ElementState::Pressed && k.logical_key == WKey::Named(NamedKey::Escape))
}

/// The PreGame base addons followed by a screen's own.
fn pregame_addons(screen: &[&str]) -> Vec<String> {
    PREGAME_BASE_ADDONS.iter().chain(screen).map(|s| s.to_string()).collect()
}

/// Bar graph of Lua time per frame, scaled to twice the budget, with the
/// budget drawn as a line and frames over it in red.
fn frame_graph(ui: &mut egui::Ui, samples: &[Duration], budget: Duration) {
    let height = 48.0;
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 2.0, ui.visuals().extreme_bg_color);

    let scale = (budget.as_secs_f64() * 2.0).max(1e-6);
    let y_of = |d: Duration| rect.bottom() - (d.as_secs_f64() / scale).min(1.0) as f32 * height;
    if !samples.is_empty() {
        let w = rect.width() / samples.len() as f32;
        for (i, &d) in samples.iter().enumerate() {
            let x = rect.left() + i as f32 * w;
            let colour = if d > budget {
                egui::Color32::from_rgb(220, 70, 60)
            } else {
                egui::Color32::from_rgb(90, 170, 220)
            };
            let bar = egui::Rect::from_min_max(
                egui::pos2(x, y_of(d)),
                egui::pos2(x + w.max(1.0), rect.bottom()),
            );
            painter.rect_filled(bar, egui::Rounding::ZERO, colour);
        }
    }
    let y = y_of(budget);
    painter.line_segment(
        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(240, 200, 80)),
    );
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// Whether Caps Lock is on (winit does not report lock-key state).
#[cfg(windows)]
fn caps_lock_on() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CAPITAL};
    // SAFETY: GetKeyState only reads the calling thread's keyboard state.
    unsafe { GetKeyState(VK_CAPITAL as i32) & 1 != 0 }
}

#[cfg(not(windows))]
fn caps_lock_on() -> bool {
    false
}


/// The addons a screen loads.
enum ScreenAddons<'a> {
    /// These folders, each loaded whatever its settings (the PreGame screens).
    Folders(&'a [String]),
    /// The in-game set, as the addon manager picks it for this session ([`crate::ingame_ui::add_ingame_addons`]).
    InGame(&'a GameInfo),
}

/// The console variable `ui.scale`, within its limits.
fn ui_scale(cvars: &ConsoleVariables) -> f32 {
    match cvars.borrow().value("ui.scale") {
        Some(CVar::Number(n)) => (*n as f32).clamp(0.75, 1.5),
        _ => 1.0,
    }
}

/// The UI has another size, by the window's or by `ui.scale`: `ApplicationWindowSizeChanged(tSize)`, and when it is by the
/// window's `ResolutionChanged(nWidth, nHeight)` (`0x140539568`, `0x14053ac4a`). **PROVISIONAL**: which of the two comes
/// first, and that the second has the window's pixels and does not come for the scale alone.
fn fire_resized(rt: &LuaRuntime, old: &DisplaySize, new: &DisplaySize) {
    let raw = (new.raw_width, new.raw_height);
    let fired = rt.fire_display_changed(old, new).and_then(|_| {
        if raw != (old.raw_width, old.raw_height) {
            rt.fire_event("ResolutionChanged", (raw.0 as i32, raw.1 as i32))?;
        }
        Ok(())
    });
    if let Err(e) = fired {
        log::warn!(target: "lua", "window size events: {e}");
    }
}

#[cfg(test)]
mod chat_addons;
#[cfg(test)]
mod confirm_addons;
#[cfg(test)]
mod market_addons;
#[cfg(test)]
mod progress_addons;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resize_says_the_new_size() {
        let rt = LuaRuntime::new().unwrap();
        rt.eval(
            "t",
            "Log = {} Obj = {} function Obj:OnApp(t) Log[#Log + 1] = string.format('app %gx%g to %gx%g of %gx%g by %g', \
                 t.nOldWidth, t.nOldHeight, t.nWidth, t.nHeight, t.nRawWidth, t.nRawHeight, t.fScale) end \
             function Obj:OnResolution(w, h) Log[#Log + 1] = w .. 'x' .. h end \
             Apollo.RegisterEventHandler('ApplicationWindowSizeChanged', 'OnApp', Obj) \
             Apollo.RegisterEventHandler('ResolutionChanged', 'OnResolution', Obj)",
        )
        .unwrap();
        let sizes = [DisplaySize::unscaled(1280.0, 720.0), DisplaySize::of((1920.0, 1080.0), 1.0), DisplaySize::of((1920.0, 1080.0), 0.75)];
        fire_resized(&rt, &sizes[0], &sizes[1]);
        // A change of the scale alone is none of the window's.
        fire_resized(&rt, &sizes[1], &sizes[2]);
        let log = format!("{:?}", rt.eval("t", "return table.concat(Log, ' | ')").unwrap());
        let want = "app 1280x720 to 1920x1080 of 1920x1080 by 1 | 1920x1080 | app 1920x1080 to 2560x1440 of 1920x1080 by 0.75";
        assert!(log.contains(want) && !log.contains("0.75 |"), "{log}");
    }

    /// `ui.scale` lays the UI out anew from the next frame on, and the mouse is looked for in its units.
    #[test]
    fn the_ui_scale_takes_effect_at_once() {
        let mut host = LuaHost::new(None, |_| {});
        host.mouse = Some((960.0, 540.0));
        host.frame(1920.0, 1080.0, None, None);
        assert_eq!((host.display(), host.draw.scale()), (DisplaySize::unscaled(1920.0, 1080.0), 1.0));
        host.cvars.borrow_mut().set("ui.scale", CVar::Number(0.75));
        host.frame(1920.0, 1080.0, None, None);
        let tree = host.tree.borrow();
        assert_eq!((tree.screen().width(), tree.screen().height(), host.draw.scale()), (2560.0, 1440.0, 0.75));
        assert_eq!(tree.mouse(), (1280.0, 720.0));
        drop(tree);
        // Minimised.
        host.frame(0.0, 0.0, None, None);
        assert_eq!(host.display().width, 2560.0);
    }

    /// The in-game UI is built with the character's settings read, not a frame after it.
    #[test]
    fn a_character_s_settings_are_open_as_its_ui_is_built() {
        let dir = std::env::temp_dir().join(format!("openstar-enter-world-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Character.1@test.com.OpenStar.Aurin Female.bbbbbbbbbbbbabbb.ini"), "hud.xpBarDisplay=1\r\n")
            .unwrap();
        let mut host = LuaHost::new(None, |_| {});
        // Not the user's own folder.
        host.settings = crate::user_data::SettingsFiles::in_dir(&dir);
        let info = Rc::new(GameInfo::default());
        *info.account_name.borrow_mut() = "1@test.com".into();
        info.realm_token.set(1);
        *info.realm_name.borrow_mut() = Some("OpenStar".into());
        *info.character_name.borrow_mut() = "Aurin Female".into();
        info.character_id.set(5);
        let cvars = Rc::clone(&host.cvars);
        let mut at_build = None;
        // Without game data the UI's build stops at once and says so.
        host.enter_world(Rc::new(crate::units::account_only(None)), info, Rc::default(), |_| {
            at_build = Some((cvars.borrow().layer(), cvars.borrow().get("hud.xpBarDisplay").cloned()));
        });
        assert_eq!(at_build, Some((openstar_lua::cvars::Layer::Character, Some(CVar::Number(1.0)))));
        drop(host);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The stock character screen's own handlers create, rename and delete, against the answers a server gives. Needs
    /// game data: `OPENSTAR_DATA_PATH=<Patch> cargo test -p openstar-client -- --ignored stock_character_screen`.
    /// The class hexagons of the stock character creation overlap (each button is 340 x 340, 81 apart) and share the
    /// mouse by their shapes. Needs game data: `OPENSTAR_DATA_PATH=<Patch> cargo test -p openstar-client -- --ignored
    /// stock_class_hexagons`.
    #[test]
    #[ignore]
    fn stock_class_hexagons_share_the_mouse_by_their_shapes() {
        use openstar_protocol::wire::{AnyMessage, CharacterList};
        let fs = Arc::new(FileSystem::mount(std::env::var("OPENSTAR_DATA_PATH").expect("OPENSTAR_DATA_PATH")).unwrap());
        let mut host = LuaHost::new(Some(Arc::clone(&fs)), |line| println!("{line}"));
        let account = Rc::new(crate::units::account_only(Some(&fs)));
        let screen = Rc::new(CharScreen::new(host.creation_data(), account));
        screen.apply(&AnyMessage::CharacterList(CharacterList::default()));
        host.enter_character_select(&screen, |line| println!("{line}"));
        host.frame(1920.0, 1080.0, None, None);
        let rt = host.runtime.as_ref().unwrap();
        rt.lua()
            .load("local c = Apollo.GetAddon('Character') Apollo.GetAddon('CharacterSelection'):OnCreateBtn()
                local e = c.wndCreateFrame:FindChild('ExperienceContent') if e then e:Show(false) end
                c.wndClassContent:Show(true)")
            .exec()
            .unwrap();
        host.frame(1920.0, 1080.0, None, None);
        // Each class's button and the middle of its icon.
        let classes: Vec<(String, f32, f32)> = {
            let tree = host.tree.borrow();
            let name = |id| tree.get(id).map(|w| w.name.clone()).unwrap_or_default();
            let class = |id| {
                let w = tree.get(id)?;
                let parent = w.parent().map(name)?;
                (w.name == "Btn" && parent.ends_with("Container") && w.test_alpha && tree.is_visible(id)).then_some(())?;
                let icon = w.children().iter().copied().find(|c| name(*c) == "Icon").and_then(|c| tree.get(c))?.rect;
                Some((parent, (icon.left + icon.right) / 2.0, (icon.top + icon.bottom) / 2.0))
            };
            tree.all_windows().into_iter().filter_map(class).collect()
        };
        assert_eq!(classes.len(), 6, "{classes:?}");
        // As the window tells it: the mouse comes to rest on an icon, and the frames after it ask again what has it.
        for (class, x, y) in &classes {
            host.mouse = Some((*x, *y));
            host.tree.borrow_mut().mouse_move(*x, *y);
            host.frame(1920.0, 1080.0, None, None);
            host.frame(1920.0, 1080.0, None, None);
            let tree = host.tree.borrow();
            let over = tree.hover().and_then(|h| tree.get(h)).and_then(|w| w.parent()).and_then(|p| tree.get(p));
            assert_eq!(over.map(|w| w.name.as_str()), Some(class.as_str()));
        }
    }

    #[test]
    #[ignore]
    fn stock_character_screen_runs_its_actions() {
        use openstar_protocol::wire::{
            AnyMessage, CharacterCreateResult, CharacterDeleteResult, CharacterEntry, CharacterList,
            CharacterRenameResult,
        };
        let fs = FileSystem::mount(std::env::var("OPENSTAR_DATA_PATH").expect("OPENSTAR_DATA_PATH")).unwrap();
        let fs = Arc::new(fs);
        let mut host = LuaHost::new(Some(Arc::clone(&fs)), |line| println!("{line}"));
        let account = Rc::new(crate::units::account_only(Some(&fs)));
        let screen = Rc::new(CharScreen::new(host.creation_data(), account));
        let entry = |id: u64, name: &str, rename| CharacterEntry {
            character_id: id,
            name: name.into(),
            unknown_14: 4,
            unknown_18: 3,
            unknown_1c: 167,
            unknown_20: 5,
            unknown_68: rename,
            ..Default::default()
        };
        let characters = vec![entry(10, "Ztest One", false), entry(11, "Ztest Two", true)];
        screen.apply(&AnyMessage::CharacterList(CharacterList { characters, ..Default::default() }));
        host.enter_character_select(&screen, |line| println!("{line}"));
        host.frame(1920.0, 1080.0, None, None);
        host.take_actions();
        let answer = |host: &LuaHost, m: AnyMessage| host.fire_character_events(&screen.apply(&m));
        let run = |host: &LuaHost, code: &str| {
            let rt = host.runtime.as_ref().unwrap();
            rt.lua().load(code).eval::<mlua::Value>().unwrap_or_else(|e| panic!("{code}: {e}"))
        };
        let errors = |host: &LuaHost| -> Vec<String> {
            host.runtime.as_ref().unwrap().addons().into_iter().flat_map(|a| a.errors).collect()
        };
        assert_eq!(errors(&host), Vec::<String>::new());

        // The character that must be renamed: Enter opens the rename form, its confirm button sends.
        run(&host, "Character = Apollo.GetAddon('Character') Select = Apollo.GetAddon('CharacterSelection')
            Select:OnCharacterSelectCheck(Select.arItems[2]:FindChild('CharacterOptionFrameBtn'),
                Select.arItems[2]:FindChild('CharacterOptionFrameBtn'))
            Select:OnSelectCharacter(2)
            assert(Select.wndRename:IsShown())
            Select.wndRename:FindChild('RenameCharacterFirstNameEntry'):SetText('Ztest')
            Select.wndRename:FindChild('RenameCharacterLastNameEntry'):SetText('Three')
            Select:OnRenameNameChanged()
            Select:OnRenameConfirm()");
        let sent = CharacterRename { character_id: 11, new_name: "Ztest Three".into() };
        assert_eq!(host.take_actions().pop(), Some(PreGameAction::RenameCharacter(sent)));
        let renamed = CharacterRenameResult { result: 18, character_id: 11, new_name: "Ztest Three".into() };
        answer(&host, AnyMessage::CharacterRenameResult(renamed));
        run(&host, "assert(g_arCharacters[2].strName == 'Ztest Three' and not g_arCharacters[2].bRequiresRename)");

        // Deleting the first one, by the delete form.
        run(&host, "local btn = Select.arItems[1]:FindChild('CharacterOptionFrameBtn')
            Select:OnCharacterSelectCheck(btn, btn)
            Select:OnDeleteBtn()
            Select.wndDelete:FindChild('Delete_CharacterNameEntry'):SetText('ztest one')
            Select:OnDeleteNameChanged()
            assert(Select.wndDelete:FindChild('Delete_ConfirmDeleteBtn'):IsEnabled())
            Select:OnDeleteConfirm()");
        let sent = CharacterDelete { character_id: 10 };
        assert_eq!(host.take_actions().pop(), Some(PreGameAction::DeleteCharacter(sent)));
        answer(&host, AnyMessage::CharacterDeleteResult(CharacterDeleteResult { result: 0, value: 0 }));
        run(&host, "assert(#g_arCharacters == 1 and g_arCharacters[1].strName == 'Ztest Three')");

        // Creating: the create screen's choices, then its Enter button; refused once, then accepted.
        run(&host, "Select:OnCreateBtn()
            Character.eTutorialLevel = PreGameLib.CodeEnumCharacterCreationStart.PreTutorial
            Character.eFaction, Character.eRace, Character.eGender = 167, 4, 1
            Character.eClass, Character.ePath = 3, 2
            Character:SetCharacterCreateIndex(Character:GetCharacterCreateId(167, 4, 3, 1))
            Character.wndFirstNameEntry:SetText('Ztest') Character.wndLastNameEntry:SetText('Four')
            Character:OnNameChanged(Character.wndLastNameEntry, Character.wndLastNameEntry, 'Four')
            g_eState = LuaEnumState.Create
            local btn = g_controls:FindChild('EnterBtn')
            Character:OnEnterBtn(btn, btn)");
        let created = host.take_actions().into_iter().find_map(|a| match a {
            PreGameAction::CreateCharacter(m) => Some(m),
            _ => None,
        });
        let created = created.expect("a create request");
        assert_eq!((created.creation_id, created.path), (510, 2));
        assert_eq!(created.name.to_string_lossy(), "Ztest Four");
        assert_eq!(created.custom_labels, [1, 2, 3, 4, 7, 10, 16, 25]);
        let full = CharacterCreateResult { character_id: 0, unknown_8: 0, result: 9 };
        answer(&host, AnyMessage::CharacterCreateResult(full));
        run(&host, "assert(Character.wndCreateFailed:IsShown())
            assert(Character.wndCreateFailed:FindChild('CreateError_Body'):GetText() ==
                Apollo.GetString('Pregame_AccountFull'))
            CharacterScreenLib.CreateCharacter(Character.strName, 510, g_arActors.primary, 2)");
        host.take_actions();
        let ok = CharacterCreateResult { character_id: 12, unknown_8: 0, result: 3 };
        answer(&host, AnyMessage::CharacterCreateResult(ok));
        // A new Exile who does not start on Nexus sees the faction's story intro first (`spec/rules/movies.md` section 5).
        assert_eq!(host.take_actions().pop(), Some(PreGameAction::PlayIntro { movie: 4, character: 12 }));
        assert_eq!(errors(&host), Vec::<String>::new());
    }

    /// The stock housing addons on the player's own skyplot, with the plots and decor a server would list: each window
    /// opens on its command and its own handlers send. Needs game data:
    /// `OPENSTAR_DATA_PATH=<Patch> cargo test -p openstar-client -- --ignored stock_housing_addons`.
    #[test]
    #[ignore]
    fn stock_housing_addons_run_on_a_skyplot() {
        use openstar_lua::unit::ClientRequest;
        use openstar_protocol::wire::{
            AnyMessage, DecorEntry, HousingDecorRecords, HousingIdentifiers, HousingIdentity, HousingPlotRecord,
            HousingPlotRecords, HousingPlugCatalog, HousingPlugCatalogEntry, HousingResidenceRecord,
            HousingResidenceRecords, PathInitialization,
        };
        const ZONE: u32 = 1136;
        const AT: [f32; 3] = [1573.51, -707.93, 1322.66];
        // The rooms are 200 m below. They have a zone of their own (412), which the hosts, going by the ground, do not give.
        const INSIDE: [f32; 3] = [1573.51, -907.93, 1322.66];
        let fs = FileSystem::mount(std::env::var("OPENSTAR_DATA_PATH").expect("OPENSTAR_DATA_PATH")).unwrap();
        let fs = Arc::new(fs);
        let tables = crate::ingame_ui::GameTablesLoad::new(Some(Arc::clone(&fs))).take();
        let game = crate::ingame_ui::GameState::new(Some(&fs), tables);
        let units = Rc::clone(&game.units);
        game.info.world_id.set(1229);
        units.set_current_world(1229);
        game.info.loaded.set(true);
        units.insert(1, openstar_lua::UnitState {
            kind: 20,
            name: "Ztest One".into(),
            level: 50,
            scaled_level: 50,
            faction: 167,
            initial_faction: 167,
            character: Some((1, 5)),
            ..Default::default()
        });
        units.set_player(Some(1));
        let path = PathInitialization { active_path: 0, path_xp: [0; 4], unlocked_paths: 1, last_change_days: 0.0 };
        units.apply(&AnyMessage::PathInitialization(path));
        let mut host = LuaHost::new(Some(Arc::clone(&fs)), |line| println!("{line}"));
        // Not the user's own folder.
        let dir = std::env::temp_dir().join(format!("openstar-housing-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        host.settings = crate::user_data::SettingsFiles::in_dir(&dir);
        host.enter_world(Rc::clone(&units), Rc::clone(&game.info), Rc::clone(&game.items), |line| println!("{line}"));

        let game = RefCell::new(game);
        let place = std::cell::Cell::new((AT, ZONE));
        let frames = |host: &mut LuaHost| {
            for _ in 0..20 {
                let (at, zone) = place.get();
                game.borrow_mut().tick(at, Some(zone));
                host.fire_unit_events();
                host.frame(1920.0, 1080.0, None, None);
                host.end_frame();
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
        };
        let run = |host: &LuaHost, code: &str| {
            let rt = host.runtime.as_ref().unwrap();
            rt.lua().load(code).eval::<mlua::Value>().unwrap_or_else(|e| panic!("{code}: {e}"))
        };
        let errors = |host: &LuaHost| -> Vec<String> {
            let addons = host.runtime.as_ref().unwrap().addons().into_iter();
            addons.filter(|a| a.name.contains("Housing") || a.name.contains("Preview")).flat_map(|a| a.errors).collect()
        };
        frames(&mut host);
        assert_eq!(errors(&host), Vec::<String>::new());

        // The house (a cozy one) with a roof, an entryway, a door, a wallpaper, a sky, music and a ground; a garden, a
        // mine and empty plots; a lamp in the crate and two decor outside.
        let residence = || HousingIdentity { realm_id: 1, id: 77 };
        let tables = units.housing_tables();
        let paper = |flag: u32| tables.wallpapers.iter().find(|w| w.flags & flag != 0 && w.id != 5).unwrap().id;
        let free = |i: usize| tables.decor.iter().filter(|d| d.hook_type == 12 && d.flags == 0 && !d.name.is_empty()).nth(i).unwrap().id;
        units.apply(&AnyMessage::HousingIdentifiers(HousingIdentifiers { owned_residence_id: 77, ..Default::default() }));
        let home = HousingResidenceRecord {
            residence: residence(),
            owner_character_id: 5,
            residence_type: 1,
            name: "Ztest Home".into(),
            property_info_id: 35,
            residence_info_id: 14,
            exterior_wallpaper: 29,
            roof: 197,
            entryway: 190,
            door: 189,
            sky: paper(0x40),
            music: paper(0x100),
            ground: paper(0x200),
            ..Default::default()
        };
        units.apply(&AnyMessage::HousingResidenceRecords(HousingResidenceRecords { records: vec![home] }));
        let plot = |(plot_info_id, plug_item_id): (u32, u32)| HousingPlotRecord {
            plot_info_id,
            plug_item_id,
            state: if plug_item_id == 0 { 0 } else { 4 },
            upkeep_days: 12.5,
            ..Default::default()
        };
        let plots = [(165, 83), (166, 0), (167, 8), (168, 25), (169, 0), (170, 0), (554, 0)].map(plot).to_vec();
        units.apply(&AnyMessage::HousingPlotRecords(HousingPlotRecords { residence: residence(), plots }));
        let decor = |id, wire: u32, info, x: f32| DecorEntry {
            residence: residence(),
            decor_id: id,
            decor_type: wire,
            info_id: info,
            scale: 1.0,
            position: [x, 1.0, 2.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
            ..Default::default()
        };
        let entries = vec![decor(1, 0, free(0), 0.0), decor(2, 0, free(0), 0.0), decor(3, 4, free(1), 3.0), decor(4, 4, free(2), 4.0)];
        units.apply(&AnyMessage::HousingDecorRecords(HousingDecorRecords { pending: 0, entries }));
        frames(&mut host);
        assert_eq!(errors(&host), Vec::<String>::new());
        run(&host, "assert(HousingLib.GetResidence():GetPropertyName() == 'Ztest Home')
            assert(HousingLib.GetPlotCount == nil and HousingLib.GetResidence():GetPlotCount() == 7)");

        // Each window on its command, twice: it closes again.
        let press = |host: &mut LuaHost, id| {
            units.housing_command(id);
            frames(host);
        };
        let windows = [
            (30, "HousingLandscapeWindow"),
            (31, "HousingRemodelWindow"),
            (32, "HousingDecorateWindow"),
            (33, "HousingDecorateWindow"),
            (34, "HousingListWindow"),
        ];
        for (id, window) in windows {
            press(&mut host, id);
            assert_eq!(errors(&host), Vec::<String>::new(), "command {id}");
            run(&host, &format!("local w = Apollo.FindWindowByName('{window}') assert(w and w:IsShown(), '{window} is shown')"));
            if id == 30 {
                // The plugs a server offers, the ones the residence can take listed.
                let entries = [80, 83, 8, 25, 4].map(|plug_item_id| HousingPlugCatalogEntry { plug_item_id, ..Default::default() });
                let catalog = HousingPlugCatalog { entries: entries.to_vec(), selector: 0 };
                units.apply(&AnyMessage::HousingPlugCatalog(catalog));
                frames(&mut host);
                assert_eq!(errors(&host), Vec::<String>::new());
            }
            press(&mut host, id);
            assert_eq!(errors(&host), Vec::<String>::new(), "command {id} again");
        }
        let sent = units.drain_requests();
        assert!(sent.iter().any(|r| matches!(r, ClientRequest::RequestPlugCatalog(_))), "{sent:?}");
        assert!(sent.iter().any(|r| matches!(r, ClientRequest::SetResidenceEditMode(m) if m.enabled)), "{sent:?}");

        // The list's rows, and one decor picked, moved by the addon's own boxes and placed.
        press(&mut host, 34);
        run(&host, "local list = Apollo.FindWindowByName('HousingListWindow'):FindChild('StructureList')
            assert(list:GetRowCount() == 2)");
        let handle = units.residences().list[0].decor[0].handle;
        units.decor_clicked(handle);
        frames(&mut host);
        run(&host, "local d = HousingLib.GetResidence():GetSelectedDecor() assert(d:GetId() == 3) d:Translate(1, 0, 0)");
        frames(&mut host);
        run(&host, "assert(Apollo.FindWindowByName('FreePlaceWindow'):FindChild('PosXTextBox'):GetText() == '4.00')
            HousingLib.GetResidence():GetSelectedDecor():Place()");
        assert_eq!(errors(&host), Vec::<String>::new());
        let sent = units.drain_requests();
        let placed = sent.iter().find_map(|r| match r {
            ClientRequest::UpdateHousingDecor(m) => Some((m.mode, m.entries[0].decor_id, m.entries[0].position)),
            _ => None,
        });
        assert_eq!(placed, Some((1, 3, [4.0, 1.0, 2.0])), "{sent:?}");

        // In the house: the interior's remodel and vendor windows.
        run(&host, "g_tPanel = {} function g_tPanel:OnOpen(...) self.last = {...} end
            Apollo.RegisterEventHandler('HousingPanelControlOpen', 'OnOpen', g_tPanel)");
        place.set((INSIDE, ZONE));
        frames(&mut host);
        run(&host, "local p = g_tPanel.last assert(p and p[1] == 35 and p[2] == 1136 and p[3] == true)");
        for (id, window) in [(31, "HousingRemodelWindow"), (33, "HousingDecorateWindow")] {
            press(&mut host, id);
            assert_eq!(errors(&host), Vec::<String>::new(), "command {id} inside");
            run(&host, &format!("local w = Apollo.FindWindowByName('{window}') assert(w and w:IsShown(), '{window} is shown')"));
            press(&mut host, id);
        }
        run(&host, "assert(#HousingLib.GetRemodelWallpaperInteriorList(1) > 0)
            assert(HousingLib.GetResidence():GetNumPlacedDecorInterior() == 0)
            assert(HousingLib.GetResidence():GetNumPlacedDecorExterior() == 2)");
        assert_eq!(errors(&host), Vec::<String>::new());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
