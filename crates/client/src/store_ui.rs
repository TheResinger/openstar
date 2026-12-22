//! The in-game store's environment ([`openstar_lua::store_ui`]), shared by the window client ([`crate::lua_host`])
//! and headless mode: a Lua state and window tree of its own over the session's units, built with the in-game UI and
//! again on its reloads (`FUN_140434a00`, `FUN_140434900`), with the protected `Storefront` and `AccountInventory`
//! addons. The window client draws it over the game while it is open.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
use openstar_lua::store_ui::{self, STORE_ADDONS, STORE_STRATA};
use openstar_lua::{ConsoleVariables, GameInfo, ItemData, LuaRuntime, SoundLib, Units};
use openstar_vfs::FileSystem;

use crate::lua_host::{read_ui_file, VfsFiles};

pub(crate) struct StoreUi {
    pub runtime: LuaRuntime,
    pub tree: Rc<RefCell<WindowTree>>,
    units: Rc<Units>,
    sound: SoundLib,
}

impl StoreUi {
    /// The store's environment over the session's `units`, `info` and `items`. `None` when no Lua state can be made.
    ///
    /// The catalog is asked for here, once in the world, so that it is there when the store first opens.
    /// **PROVISIONAL**: the client asks at the realm handshake (`FUN_14044db80`), before the world.
    pub fn new(
        fs: &Arc<FileSystem>,
        res: Rc<RefCell<UiResources>>,
        cvars: ConsoleVariables,
        units: Rc<Units>,
        info: Rc<GameInfo>,
        items: Rc<ItemData>,
        log_line: &mut dyn FnMut(String),
    ) -> Option<StoreUi> {
        let mut runtime = match LuaRuntime::with_console_variables(cvars) {
            Ok(rt) => rt,
            Err(e) => {
                log_line(format!("store: no Lua runtime: {e}"));
                return None;
            }
        };
        let tree = Rc::new(RefCell::new(WindowTree::new(STORE_STRATA)));
        let files: Rc<dyn UiFiles> = Rc::new(VfsFiles(Arc::clone(fs)));
        runtime.attach_ui(Rc::clone(&tree), res, files);
        store_ui::mark(&runtime);
        let sound = crate::ingame_ui::register_ingame_libs(&mut runtime, fs, Rc::clone(&units), info, items).sound;
        if let Err(e) = store_ui::install_globals(&runtime) {
            log_line(format!("store: {e}"));
        }
        let source = |path: &str| read_ui_file(fs, path);
        for folder in STORE_ADDONS {
            if let Err(e) = runtime.add_addon(&source, folder) {
                log_line(format!("store: {folder}: {e}"));
            }
        }
        runtime.load_addons();
        for a in runtime.addons() {
            if !a.errors.is_empty() {
                log_line(format!("store: addon {}: {:?}: {}", a.name, a.status, a.errors.join("; ")));
            }
        }
        units.set_store_built(true);
        if !units.store_ready() {
            units.request_store_catalog();
        }
        Some(StoreUi { runtime, tree, units, sound })
    }

    pub fn visible(&self) -> bool {
        self.units.store_is_open()
    }

    /// `SystemKeyDown(iKey)` to the store's addons (Escape is 27, which closes it).
    pub fn system_key_down(&self, key: u32) {
        if let Err(e) = self.runtime.fire_event("SystemKeyDown", key) {
            log::warn!(target: "lua", "SystemKeyDown: {e}");
        }
    }

    /// The frame's work: the events the server's messages raised, what the in-game UI asked, then its timers and
    /// window events. `covered`: another screen lies over the store.
    pub fn update(&self, dt: f64, covered: bool) {
        self.units.set_store_covered(covered);
        self.runtime.fire_store_events();
        for request in self.units.take_store_requests() {
            store_ui::carry_out(&self.runtime, request);
        }
        self.runtime.update(dt);
        self.runtime.dispatch_ui_events();
        for r in self.sound.drain() {
            log::debug!(target: "ui", "sound {r:?}");
        }
    }
}

impl Drop for StoreUi {
    fn drop(&mut self) {
        self.units.set_store_built(false);
    }
}
