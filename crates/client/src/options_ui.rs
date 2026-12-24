//! The Options screen ([`openstar_lua::options`]): its environment, built once per run like the client's
//! (FUN_140042520 from the startup routine), shared by the window client ([`crate::lua_host`]) and headless mode.
//! It acts on the in-game UI of the moment, which [`OptionsUi::attach_world`] names, and is opened by the in-game
//! `InvokeOptionsScreen` (the stock `InterfaceMenuList` calls it).
//!
//! Debug switch: `OPENSTAR_OPTIONS_SCRIPT=<file.lua>` runs a Lua file in the screen's environment each time it
//! opens (attributed to `DebugScript`), e.g. to pick a page for a capture.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use openstar_lua::game_exit;
use openstar_lua::options::{self, DisplayMode, OptionsLink, OptionsRequest};
use openstar_lua::store_ui::StoreRequest;
use openstar_lua::{ConsoleVariables, LuaRuntime};
use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
use openstar_vfs::FileSystem;

use crate::lua_host::{read_ui_file, VfsFiles};

pub(crate) struct OptionsUi {
    pub runtime: LuaRuntime,
    pub tree: Rc<RefCell<WindowTree>>,
    pub link: Rc<OptionsLink>,
}

/// What the host does after the screen's requests ([`OptionsUi::handle_requests`]).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OptionsOutcome {
    /// Write `Addons.xml` and reload the in-game UI (`ReloadUI`, FUN_1400446d0).
    pub reload: bool,
    /// Leave the game: `RequestCamp` / `ExitGame` with no world (`PostQuitMessage(0)`).
    pub quit: bool,
}

impl OptionsUi {
    /// The Options environment over `res`, its console variables `cvars` (the session's store), listing `modes` in
    /// `EnumerateDisplayModes`. `None` when no Lua state can be made.
    pub fn new(
        fs: &Arc<FileSystem>,
        res: Rc<RefCell<UiResources>>,
        cvars: ConsoleVariables,
        modes: Vec<DisplayMode>,
        log_line: &mut dyn FnMut(String),
    ) -> Option<OptionsUi> {
        let mut runtime = match LuaRuntime::with_console_variables(cvars) {
            Ok(rt) => rt,
            Err(e) => {
                log_line(format!("Options screen: no Lua runtime: {e}"));
                return None;
            }
        };
        let tree = Rc::new(RefCell::new(WindowTree::new(options::OPTIONS_STRATA)));
        let files: Rc<dyn UiFiles> = Rc::new(VfsFiles(Arc::clone(fs)));
        runtime.attach_ui(Rc::clone(&tree), res, files);
        let link = OptionsLink::new();
        link.set_display_modes(modes);
        link.set_reset_user_addons(crate::user_data::disable_user_addons);
        if let Err(e) = options::install(&mut runtime, Rc::clone(&link)) {
            log_line(format!("Options screen: {e}"));
        }
        let source = |path: &str| read_ui_file(fs, path);
        if let Err(e) = runtime.add_addon(&source, options::OPTIONS_ADDON) {
            log_line(format!("Options screen: {}: {e}", options::OPTIONS_ADDON));
        }
        runtime.load_addons();
        for a in runtime.addons() {
            if !a.errors.is_empty() {
                log_line(format!("Options screen: addon {}: {:?}: {}", a.name, a.status, a.errors.join("; ")));
            }
        }
        Some(OptionsUi { runtime, tree, link })
    }

    /// The in-game UI the screen now acts on (its addon manager, and its `InvokeOptionsScreen`), or none outside
    /// the world. The screen closes when the world goes.
    pub fn attach_world(&self, ingame: Option<&LuaRuntime>) {
        match ingame {
            Some(rt) => {
                self.link.set_world(Some(rt.addon_manager()));
                if let Err(e) = options::install_invoke(rt.lua(), Rc::clone(&self.link)) {
                    log::warn!(target: "lua", "InvokeOptionsScreen: {e}");
                }
            }
            None => {
                self.link.set_world(None);
                self.close();
            }
        }
    }

    pub fn visible(&self) -> bool {
        self.link.visible()
    }

    /// Open the screen as `InvokeOptionsScreen` does (FUN_140016560): link it and fire `OpenOptions`.
    pub fn open(&self) {
        options::open(&self.runtime, "OpenOptions");
        if let Ok(path) = std::env::var("OPENSTAR_OPTIONS_SCRIPT") {
            match std::fs::read(&path) {
                Ok(src) => {
                    if let Err(e) = self.runtime.exec("DebugScript", &path, &src) {
                        log::warn!(target: "lua", "Options script {path}: {e}");
                    }
                }
                Err(e) => log::warn!(target: "lua", "cannot read Options script {path}: {e}"),
            }
        }
    }

    /// Close the screen (FUN_140016480).
    pub fn close(&self) {
        let _ = self.runtime.eval("options", "CloseOptions()");
    }

    /// `SystemKeyDown(iKey)` to the screen's addon (Escape is 27).
    pub fn system_key_down(&self, key: u32) {
        if let Err(e) = self.runtime.fire_event("SystemKeyDown", key) {
            log::warn!(target: "lua", "SystemKeyDown: {e}");
        }
    }

    /// The frame's work: open the screen if the in-game UI asked, run its timers and window events.
    pub fn update(&self, dt: f64) {
        if self.link.take_open() {
            self.open();
        }
        self.runtime.update(dt);
        self.runtime.dispatch_ui_events();
    }

    /// Carry out the screen's requests on the in-game UI `ingame`; the reload and quit are left to the host.
    pub fn handle_requests(&self, ingame: Option<&LuaRuntime>) -> OptionsOutcome {
        let mut out = OptionsOutcome::default();
        for r in self.link.take_requests() {
            match r {
                OptionsRequest::ReloadUi => out.reload = true,
                OptionsRequest::Quit => out.quit = true,
                OptionsRequest::ShowStuckUi => {
                    if let Some(rt) = ingame {
                        if let Err(e) = rt.fire_event("ToggleStuckWindow", ()) {
                            log::warn!(target: "lua", "ToggleStuckWindow: {e}");
                        }
                    }
                }
                OptionsRequest::Configure(name) => {
                    if !ingame.is_some_and(|rt| rt.configure_addon(&name)) {
                        log::info!(target: "lua", "CallConfigure({name}): the addon has no OnConfigure");
                    }
                }
                OptionsRequest::OpenStore => {
                    if let Some(units) = ingame.and_then(LuaRuntime::units) {
                        units.request_store(StoreRequest::Open);
                    }
                }
                OptionsRequest::Camp | OptionsRequest::ExitGame => {
                    if let Some(units) = ingame.and_then(LuaRuntime::units) {
                        let quit = r == OptionsRequest::ExitGame;
                        units.request_exit(if quit { game_exit::QUIT } else { game_exit::CAMP });
                    }
                }
                // The Fortunes screen is not built.
                other => log::info!(target: "lua", "Options screen: {other:?} is not built"),
            }
        }
        out
    }
}
