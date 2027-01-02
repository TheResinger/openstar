//! The user's WildStar folder, shared with the real client so a player can switch between the two and keep their addons
//! and settings: `%APPDATA%\NCSOFT\WildStar` on Windows (the client's `"%s\\%s\\%s\\%s"` of the roaming app-data
//! folder, `NCSOFT`, the product name and a file, `FUN_1404240b0` / `FUN_140539640`), and `~/.local/share/WildStar`
//! elsewhere (`$XDG_DATA_HOME/WildStar` when that is set), which holds the same layout. `OPENSTAR_USER_DIR` overrides
//! both. Nothing needs to be there beforehand: every write makes the folders it lacks ([`write_file`]), and `User.ini` and
//! `Machine.ini` are made at startup ([`SettingsFiles::open`]). A test, and a tool that plays a session of its own ([`only_a_given_folder`]), has the folder of that variable
//! or none: it neither reads nor writes the files of whoever runs it.
//!
//! What lives there and what Openstar does with it:
//! - `Addons/<folder>`: downloaded addons. They load in game with the stock ones, through the data path
//!   [`USER_ADDONS`]`/<folder>` that [`read_user_addon_file`] maps onto the folder. One is in the program
//!   ([`crate::builtin_addon`]) and seems to be there too.
//! - `Addons.xml`: which addons load (`LoadOnStart` and the load conditions, FUN_1401380c0 reads it). Written back
//!   as the in-game UI closes or reloads (`FUN_140539640`, [`save_addons_xml`]), with what the Options screen set.
//! - `Addons.disabled.<date>`: the Options screen's `ResetToDefaultAddons` renames `Addons` to this
//!   ([`disable_user_addons`]).
//! - `AddonSaveData`: what addons keep between sessions (`OnSave` / `OnRestore`), laid out as
//!   [`openstar_lua::saved_data`] describes.
//! - The settings files `User.ini`, `Account.<account>.ini`, `Realm.<account>.<realm>.ini` and
//!   `Character.<account>.<realm>.<name>.<id>.ini`: the console variables of each settings layer
//!   ([`openstar_lua::cvars`]), loaded and saved as the session's account, realm and character change
//!   ([`SettingsFiles`]). `Machine.ini` is kept here too, though the client keeps it under another base folder.
//! - `Tutorials.xml`: which tutorials were viewed, and the ones each character still has pending
//!   ([`openstar_lua::tutorial`]). Read before the in-game addons load ([`load_tutorials`]) and written as it changes.
//! - `LocalMacros.xml`: the macros ([`openstar_lua::macros`]), read and written with the tutorials ([`load_macros`]).
//! - `LevelUpUnlocks.xml`: the same of the level-up unlocks ([`openstar_lua::level_up`]), read and written with the
//!   tutorials ([`load_level_up_unlocks`]).
//! - `Tools.ini` is left alone for now.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use openstar_lua::cvars::Layer;
use openstar_lua::saved_data::{self, SaveIdentity, SaveLevel};
use openstar_lua::{GameInfo, LuaRuntime};

use crate::builtin_addon;

/// The data path user addons are read under, as `<USER_ADDONS>/<folder>/...`: it names no archive folder.
pub(crate) use openstar_lua::openstar_ui::resources::USER_ADDONS;

/// Whether only a folder that `OPENSTAR_USER_DIR` names is used, as in every test.
static ONLY_GIVEN: AtomicBool = AtomicBool::new(cfg!(test));

/// Leaves the user's own folder alone for this run. To be called before anything asks for [`user_dir`].
pub(crate) fn only_a_given_folder() {
    ONLY_GIVEN.store(true, Ordering::Relaxed);
}

/// The user's WildStar folder, once per run, which everything here reads and writes under. `None` when the environment
/// names none (no `APPDATA` / `HOME`), or no other than the user's own where that is to be left alone.
pub(crate) fn user_dir() -> Option<&'static Path> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let given = std::env::var_os("OPENSTAR_USER_DIR").filter(|d| !d.is_empty()).map(PathBuf::from);
        let own = given.is_none();
        let mut dir = choose_user_dir(given, own_user_dir(), ONLY_GIVEN.load(Ordering::Relaxed));
        if own && !cfg!(windows) {
            dir = dir.map(adopt_old_folder);
        }
        match &dir {
            Some(d) => log::info!("user folder: {}", d.display()),
            None => log::warn!("no user folder (set OPENSTAR_USER_DIR): user addons and saved data are off"),
        }
        dir
    })
    .as_deref()
}

/// The folder `given`, else the user's `own`; with `only_given` never the own one or one in it, not even when that is given.
fn choose_user_dir(given: Option<PathBuf>, own: Option<PathBuf>, only_given: bool) -> Option<PathBuf> {
    if !only_given {
        return given.or(own);
    }
    let real = |p: &PathBuf| std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
    let own = own.as_ref().map(real);
    given.filter(|g| !own.is_some_and(|own| real(g).starts_with(own)))
}

/// The client's product name (`DAT_140c63788 + 0x1320`), which names the user's folder. The case matters outside Windows.
const PRODUCT: &str = "WildStar";

/// What Openstar called the folder outside Windows before it had the client's own spelling.
const OLD_PRODUCT: &str = "Wildstar";

/// `dir`, or the folder beside it under [`OLD_PRODUCT`] when only that is there: it is renamed to `dir`, so that nobody
/// loses their addons and settings to the new spelling, and used as it is where that fails or nothing is to be written.
fn adopt_old_folder(dir: PathBuf) -> PathBuf {
    let old = dir.with_file_name(OLD_PRODUCT);
    if dir.exists() || !old.is_dir() || saving_off() {
        return if !dir.exists() && old.is_dir() { old } else { dir };
    }
    match std::fs::rename(&old, &dir) {
        Ok(()) => {
            log::info!("user folder {} renamed to {}", old.display(), dir.display());
            dir
        }
        Err(e) => {
            log::warn!("renaming {} to {}: {e}", old.display(), dir.display());
            old
        }
    }
}

/// Writes a file of the user folder, making the folders it lacks first, as the client does for every file it creates
/// (`FUN_1401b5b50` calls `FUN_1401b76d0`, a `SHCreateDirectory` of the file's folder).
fn write_file(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, text)
}

/// The folder the real client uses too.
fn own_user_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        let appdata = std::env::var_os("APPDATA").filter(|d| !d.is_empty())?;
        return Some(PathBuf::from(appdata).join("NCSOFT").join(PRODUCT));
    }
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").filter(|d| !d.is_empty()).map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(data_home.join(PRODUCT))
}

/// Where the log and crash files go (`crash.rs`): a folder of Openstar's own, not the one shared with the real client.
/// `OPENSTAR_LOG_DIR` names another. `None` when the environment names none.
pub(crate) fn log_dir() -> Option<PathBuf> {
    let named = |name: &str| std::env::var_os(name).filter(|d| !d.is_empty()).map(PathBuf::from);
    if let Some(dir) = named("OPENSTAR_LOG_DIR") {
        return Some(dir);
    }
    if cfg!(windows) {
        return Some(named("LOCALAPPDATA")?.join("Openstar").join("logs"));
    }
    let state = named("XDG_STATE_HOME").or_else(|| Some(named("HOME")?.join(".local/state")))?;
    Some(state.join("openstar").join("logs"))
}

/// `path` relative to [`USER_ADDONS`], if it is a user addon's data path.
pub(crate) fn user_addon_path(path: &str) -> Option<&str> {
    path.strip_prefix(USER_ADDONS)?.strip_prefix('/')
}

/// Reads a user addon file by its path under `Addons` (`ForgeUI/toc.xml`). Addons name their files in whatever case
/// they like, as Windows does not care; elsewhere each part is matched without case when it is not there as named.
pub(crate) fn read_user_addon_file(rel: &str) -> Option<Vec<u8>> {
    read_addon_file_in(addons_dir().as_deref(), rel)
}

fn addons_dir() -> Option<PathBuf> {
    user_dir().map(|d| d.join("Addons"))
}

/// Whether `rel` is of the addon in the program, and `dir` has no addon of that name to take its place.
fn is_built_in(dir: Option<&Path>, rel: &str) -> bool {
    let theirs = || resolve_ignoring_case(dir?, builtin_addon::FOLDER);
    builtin_addon::has(rel) && !theirs().is_some_and(|folder| has_toc(&folder))
}

fn has_toc(folder: &Path) -> bool {
    resolve_ignoring_case(folder, "toc.xml").is_some_and(|p| p.is_file())
}

fn read_addon_file_in(dir: Option<&Path>, rel: &str) -> Option<Vec<u8>> {
    if is_built_in(dir, rel) {
        return builtin_addon::file(rel).map(<[u8]>::to_vec);
    }
    std::fs::read(resolve_ignoring_case(dir?, rel)?).ok()
}

/// The names of the files in the folder `rel` of the user's `Addons` folder, sorted.
pub(crate) fn list_user_addon_folder(rel: &str) -> Vec<String> {
    let dir = addons_dir();
    if is_built_in(dir.as_deref(), rel) {
        return builtin_addon::list(rel);
    }
    let Some(dir) = dir.and_then(|d| resolve_ignoring_case(&d, rel)) else { return Vec::new() };
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn resolve_ignoring_case(base: &Path, rel: &str) -> Option<PathBuf> {
    let mut path = base.to_path_buf();
    for part in rel.split(['/', '\\']).filter(|p| !p.is_empty() && *p != ".") {
        let exact = path.join(part);
        if exact.exists() {
            path = exact;
            continue;
        }
        let found = std::fs::read_dir(&path)
            .ok()?
            .filter_map(Result::ok)
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(part))?;
        path = found.path();
    }
    Some(path)
}

/// The user's addon folders that hold a `toc.xml`, as data paths (`User/Addons/ForgeUI`), sorted by name. The
/// client lists the user's `Addons` folder one level deep (FUN_1401396e0). The addon in the program is among them.
pub(crate) fn user_addon_folders() -> Vec<String> {
    addon_folders_in(addons_dir().as_deref())
}

fn addon_folders_in(dir: Option<&Path>) -> Vec<String> {
    let mut out: Vec<String> = dir
        .and_then(|d| std::fs::read_dir(d).ok())
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir() && has_toc(&e.path()))
        .map(|e| format!("{USER_ADDONS}/{}", e.file_name().to_string_lossy()))
        .collect();
    let built_in = format!("{USER_ADDONS}/{}", builtin_addon::FOLDER);
    if !out.iter().any(|f| f.eq_ignore_ascii_case(&built_in)) {
        out.push(built_in);
    }
    out.sort_by_key(|f| f.to_lowercase());
    out
}

/// The user's `Addons.xml` ([`openstar_lua::AddonsXml`]), or no settings when there is none, it does not parse or
/// it is older than the current API version (FUN_1401380c0 skips such a file).
pub(crate) fn load_addons_xml() -> openstar_lua::AddonsXml {
    let Some(path) = user_dir().map(|d| d.join(ADDONS_XML)) else { return Default::default() };
    let Ok(text) = std::fs::read_to_string(&path) else { return Default::default() };
    match openstar_lua::AddonsXml::parse(&text) {
        Ok(xml) if xml.is_current(openstar_lua::addon::INGAME_API_VERSION) => xml,
        Ok(xml) => {
            log::info!("{}: APIVersion {} is out of date, not read", path.display(), xml.api_version);
            Default::default()
        }
        Err(e) => {
            log::warn!("{}: {e}", path.display());
            Default::default()
        }
    }
}

/// The addon settings file in the user folder.
const ADDONS_XML: &str = "Addons.xml";

/// The tutorials' file in the user folder (`"Tutorials.xml"`, `FUN_140438f60`).
const TUTORIALS_XML: &str = "Tutorials.xml";

/// Hands the units the tutorials the user has seen, once a session.
pub(crate) fn load_tutorials(units: &openstar_lua::Units) {
    if units.tutorials_loaded() {
        return;
    }
    let text = user_dir().and_then(|d| std::fs::read_to_string(d.join(TUTORIALS_XML)).ok()).unwrap_or_default();
    units.load_tutorials_xml(&text);
}

/// Writes them when they changed. `OPENSTAR_NO_ADDON_SAVE=1` leaves the file as it is.
pub(crate) fn save_tutorials(units: &openstar_lua::Units) {
    if !units.take_tutorials_changed() || saving_off() {
        return;
    }
    let Some(path) = user_dir().map(|d| d.join(TUTORIALS_XML)) else { return };
    if let Err(e) = write_file(&path, &units.tutorials_xml()) {
        log::warn!("writing {}: {e}", path.display());
    }
}

/// The level-up unlocks' file in the user folder (`"LevelUpUnlocks.xml"`, `FUN_1404b2680`).
const LEVEL_UP_UNLOCKS_XML: &str = "LevelUpUnlocks.xml";

/// Hands the units the level-up unlocks the user has seen, once a session.
pub(crate) fn load_level_up_unlocks(units: &openstar_lua::Units) {
    if units.level_up_loaded() {
        return;
    }
    let text = user_dir().and_then(|d| std::fs::read_to_string(d.join(LEVEL_UP_UNLOCKS_XML)).ok()).unwrap_or_default();
    units.load_level_up_xml(&text);
}

/// Writes them when they changed. `OPENSTAR_NO_ADDON_SAVE=1` leaves the file as it is.
pub(crate) fn save_level_up_unlocks(units: &openstar_lua::Units) {
    if !units.take_level_up_changed() || saving_off() {
        return;
    }
    let Some(path) = user_dir().map(|d| d.join(LEVEL_UP_UNLOCKS_XML)) else { return };
    if let Err(e) = write_file(&path, &units.level_up_xml()) {
        log::warn!("writing {}: {e}", path.display());
    }
}

/// The macros' file in the user folder (`FUN_1407786a0`).
const LOCAL_MACROS_XML: &str = "LocalMacros.xml";

/// Hands the units the user's macros, once a session.
pub(crate) fn load_macros(units: &openstar_lua::Units) {
    if let Some(path) = user_dir().map(|d| d.join(LOCAL_MACROS_XML)) {
        units.set_macro_file(std::fs::read_to_string(path).ok().as_deref());
    }
}

/// Writes them when `SaveMacros` asked for it. `OPENSTAR_NO_ADDON_SAVE=1` leaves the file as it is.
pub(crate) fn save_macros(units: &openstar_lua::Units) {
    let Some(xml) = units.take_macros_to_save().filter(|_| !saving_off()) else { return };
    let Some(path) = user_dir().map(|d| d.join(LOCAL_MACROS_XML)) else { return };
    if let Err(e) = write_file(&path, &xml) {
        log::warn!("writing {}: {e}", path.display());
    }
}

/// Writes the in-game addon manager's settings to the user's `Addons.xml` (FUN_140138940), as the client does when
/// the in-game UI closes (FUN_140539640) and before the Options screen's `ReloadUI` (FUN_1400446d0). The path is
/// the client's `%APPDATA%\NCSOFT\<product>\Addons.xml`, the user folder here. `OPENSTAR_NO_ADDON_SAVE=1` leaves
/// it as it is, as it does the addons' data.
pub(crate) fn save_addons_xml(runtime: &LuaRuntime) {
    if saving_off() {
        return;
    }
    let Some(path) = user_dir().map(|d| d.join(ADDONS_XML)) else { return };
    let xml = runtime.addons_xml(openstar_lua::addon::INGAME_API_VERSION, &load_addons_xml());
    if let Err(e) = write_file(&path, &xml.to_xml()) {
        log::warn!("writing {}: {e}", path.display());
    } else {
        log::info!("wrote {} ({} addon(s))", path.display(), xml.entries.len());
    }
}

/// The Options screen's `ResetToDefaultAddons` (FUN_1400440c0): renames the user `Addons` folder, when there is
/// one, to `Addons.disabled.%4d_%02d_%2d` from the local date (the day space-padded, as the client's format has it),
/// or with `_%04d` and a counter from 1 when that name is taken, up to 10000 (`MoveFileExW` with
/// `MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH`, which does not replace a folder). Returns whether it
/// renamed it. `OPENSTAR_NO_ADDON_SAVE=1` leaves the folder as it is.
pub(crate) fn disable_user_addons() -> bool {
    use openstar_lua::wall_clock::WallClock;
    if saving_off() {
        log::info!("OPENSTAR_NO_ADDON_SAVE=1: user addons not renamed");
        return false;
    }
    let Some(dir) = user_dir() else { return false };
    let from = dir.join("Addons");
    if !from.is_dir() {
        return false;
    }
    let t = crate::wall_clock::SystemClock.local_now();
    let base = format!("Addons.disabled.{:4}_{:02}_{:2}", t.year, t.month, t.day);
    let mut to = dir.join(&base);
    let mut n = 1;
    while to.exists() {
        if n >= 10000 {
            return false;
        }
        to = dir.join(format!("{base}_{n:04}"));
        n += 1;
    }
    match std::fs::rename(&from, &to) {
        Ok(()) => {
            log::info!("user addons moved to {}", to.display());
            true
        }
        Err(e) => {
            log::warn!("renaming {}: {e}", from.display());
            false
        }
    }
}

/// The addon save files under `AddonSaveData` for one session's names.
pub(crate) struct SaveStore {
    root: PathBuf,
    identity: SaveIdentity,
}

impl SaveStore {
    /// The store for the session `info` describes; `None` without a user folder.
    pub fn new(info: &GameInfo) -> Option<SaveStore> {
        let root = user_dir()?.join("AddonSaveData");
        Some(SaveStore { root, identity: info.save_identity() })
    }

    /// The levels that have a path for this session.
    pub fn levels(&self) -> Vec<SaveLevel> {
        SaveLevel::ALL.into_iter().filter(|&l| self.identity.folders(l).is_some()).collect()
    }

    fn path(&self, folders: Option<Vec<String>>, stem: &str, level: SaveLevel) -> Option<PathBuf> {
        let mut path = self.root.clone();
        path.extend(folders?);
        Some(path.join(saved_data::file_name(stem, level)))
    }

    /// The saved XML of `stem` at `level`: its file, else the one in the client's earlier layout (FUN_140185b10).
    pub fn read(&self, stem: &str, level: SaveLevel) -> Option<String> {
        [self.identity.folders(level), self.identity.legacy_folders(level)]
            .into_iter()
            .filter_map(|folders| self.path(folders, stem, level))
            .find_map(|p| std::fs::read_to_string(p).ok())
    }

    /// Writes one addon's file, making its folders.
    pub fn write(&self, file: &openstar_lua::SavedFile) -> std::io::Result<()> {
        let Some(path) = self.path(self.identity.folders(file.level), &file.stem, file.level) else {
            return Ok(());
        };
        write_file(&path, &file.xml)
    }
}

/// Hands the addons their saved data, as the client does once their `OnLoad`s have run.
pub(crate) fn restore(runtime: &LuaRuntime, info: &GameInfo) {
    let Some(store) = SaveStore::new(info) else { return };
    runtime.restore_addon_data(&|stem, level| store.read(stem, level));
}

/// Asks the addons for their data and writes it, as the client does when the in-game UI closes (`FUN_140539640`).
///
/// Unlike the client, an addon that recorded an error this session does not write: while natives are missing an
/// addon can fail part-way and hand back defaults, which would replace the settings the real client saved.
///
/// `OPENSTAR_NO_ADDON_SAVE=1` turns saving off, to keep the real client's files as they are: an addon can also drop
/// settings without an error, such as the Interface addon forgetting the position of a window whose addon did not
/// register it this session.
pub(crate) fn save(runtime: &LuaRuntime, info: &GameInfo) {
    if saving_off() {
        log::info!("OPENSTAR_NO_ADDON_SAVE=1: addon data not saved");
        return;
    }
    let Some(store) = SaveStore::new(info) else { return };
    let errored: std::collections::HashSet<String> =
        runtime.addons().into_iter().filter(|a| !a.errors.is_empty()).map(|a| a.name).collect();
    let files = runtime.save_addon_data(&store.levels());
    let mut written = 0;
    for file in &files {
        if errored.contains(&file.addon) {
            log::debug!("not saving {}: the addon had errors", saved_data::file_name(&file.stem, file.level));
            continue;
        }
        match store.write(file) {
            Ok(()) => written += 1,
            Err(e) => log::warn!("saving {}: {e}", saved_data::file_name(&file.stem, file.level)),
        }
    }
    log::info!("saved {written} addon data file(s)");
}

/// Whether `OPENSTAR_NO_ADDON_SAVE=1` keeps the real client's files as they are.
pub(crate) fn saving_off() -> bool {
    std::env::var_os("OPENSTAR_NO_ADDON_SAVE").is_some_and(|v| v == "1")
}

/// The console variables' settings files, opened and closed as the session's account, realm and character come
/// and go, as the client does when it changes them (`FUN_1400114e0`, `FUN_140011800`, `FUN_140016e90`): the
/// innermost file that no longer applies is saved and its layer dropped, then each new one has its layer raised
/// and its file read. `Machine.ini` and `User.ini` are read when this is made (`FUN_140017000`) and saved by
/// [`close`](Self::close) (`FUN_140017130`).
///
/// The client calls `FUN_140017130` only as it shuts down (its one caller, `FUN_140012c10`), here as the window or the
/// headless session closes. The Character file is read on the 0x00AD that
/// enters the world, before the world and its UI are made (`FUN_140034330`: `FUN_140016e90` closes the last
/// character's, `FUN_140016c70` raises the layer and reads the new one's, then `FUN_1403e1400` makes the world).
/// `OPENSTAR_NO_ADDON_SAVE=1` reads the files but never writes them.
pub(crate) struct SettingsFiles {
    dir: Option<PathBuf>,
    /// The session the open layers were read for: the account, realm and character files open.
    open: SaveIdentity,
}

impl SettingsFiles {
    /// Reads `Machine.ini` and `User.ini` from the user folder into `cvars`, making them first if they are not there. A
    /// unit test has no folder: it would read the settings of whoever runs it, and write what it sets into them.
    pub fn open(cvars: &openstar_lua::ConsoleVariables) -> SettingsFiles {
        let dir = if cfg!(test) { None } else { user_dir().map(Path::to_path_buf) };
        let files = SettingsFiles { dir, open: SaveIdentity::default() };
        files.create_missing();
        files.load(cvars, Layer::Machine, &SaveIdentity::default());
        files.load(cvars, Layer::User, &SaveIdentity::default());
        files
    }

    /// Settings files in `dir`, for tests.
    #[cfg(test)]
    pub(crate) fn in_dir(dir: &Path) -> SettingsFiles {
        SettingsFiles { dir: Some(dir.to_path_buf()), open: SaveIdentity::default() }
    }

    /// Makes the user folder and an empty `Machine.ini` and `User.ini` where they are missing: every setting is at its
    /// default, and a file names only those that were set. The client makes them as it exits; made at startup, a player
    /// finds the folder during the first run, and still does when that run does not end in order.
    fn create_missing(&self) {
        if saving_off() {
            return;
        }
        for layer in [Layer::Machine, Layer::User] {
            let Some(path) = self.path(layer, &SaveIdentity::default()).filter(|p| !p.exists()) else { continue };
            match write_file(&path, "") {
                Ok(()) => log::info!("made {}", path.display()),
                Err(e) => log::warn!("making {}: {e}", path.display()),
            }
        }
    }

    fn path(&self, layer: Layer, id: &SaveIdentity) -> Option<PathBuf> {
        Some(self.dir.as_ref()?.join(openstar_lua::cvars::settings_file_name(layer, id)?))
    }

    fn load(&self, cvars: &openstar_lua::ConsoleVariables, layer: Layer, id: &SaveIdentity) {
        let Some(path) = self.path(layer, id) else { return };
        let Ok(bytes) = std::fs::read(&path) else { return };
        let n = cvars.borrow_mut().load_ini(layer, &String::from_utf8_lossy(&bytes));
        log::info!("settings: {n} from {}", path.display());
    }

    /// Writes a layer's file, also when no variable is set at it: the client then leaves an empty one
    /// (`FUN_14019cc10`).
    fn save(&self, cvars: &openstar_lua::ConsoleVariables, layer: Layer, id: &SaveIdentity) {
        if saving_off() {
            return;
        }
        let Some(path) = self.path(layer, id) else { return };
        let existing = std::fs::read(&path).ok().map(|b| String::from_utf8_lossy(&b).into_owned());
        let text = cvars.borrow().save_ini(layer, existing.as_deref());
        if existing.as_deref() == Some(text.as_str()) {
            return;
        }
        if let Err(e) = write_file(&path, &text) {
            log::warn!("writing {}: {e}", path.display());
        }
    }

    /// Bring the open layers in step with the session `id` names: an account, a realm within it and a character
    /// within that, each needing the one before.
    pub fn follow(&mut self, cvars: &openstar_lua::ConsoleVariables, id: &SaveIdentity) {
        let account = id.account.as_ref().map(|(a, _)| a.clone()).filter(|a| !a.is_empty());
        let realm = account.as_ref().and(id.realm.clone()).filter(|r| !r.is_empty());
        let character = realm.as_ref().and(id.character.clone()).filter(|(n, c)| !n.is_empty() && *c != 0);
        let old_account = self.open.account.as_ref().map(|(a, _)| a.clone());
        let account_same = old_account == account;
        let realm_same = account_same && self.open.realm == realm;
        let character_same = realm_same && self.open.character == character;
        let open = self.open.clone();
        if !character_same && open.character.is_some() {
            self.save(cvars, Layer::Character, &open);
            cvars.borrow_mut().set_layer(Layer::Realm);
        }
        if !realm_same && open.realm.is_some() {
            self.save(cvars, Layer::Realm, &open);
            cvars.borrow_mut().set_layer(Layer::Account);
        }
        if !account_same && open.account.is_some() {
            self.save(cvars, Layer::Account, &open);
            cvars.borrow_mut().set_layer(Layer::User);
        }
        let next = SaveIdentity {
            account: account.map(|a| (a, id.account.as_ref().map_or(0, |(_, t)| *t))),
            realm,
            character,
        };
        if !account_same && next.account.is_some() {
            cvars.borrow_mut().set_layer(Layer::Account);
            self.load(cvars, Layer::Account, &next);
        }
        if !realm_same && next.realm.is_some() {
            cvars.borrow_mut().set_layer(Layer::Realm);
            self.load(cvars, Layer::Realm, &next);
        }
        if !character_same && next.character.is_some() {
            cvars.borrow_mut().set_layer(Layer::Character);
            self.load(cvars, Layer::Character, &next);
        }
        self.open = next;
    }

    /// Save every open layer, closing them, then `User.ini` and `Machine.ini`.
    pub fn close(&mut self, cvars: &openstar_lua::ConsoleVariables) {
        self.follow(cvars, &SaveIdentity::default());
        self.save(cvars, Layer::User, &SaveIdentity::default());
        self.save(cvars, Layer::Machine, &SaveIdentity::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gated test plays whole sessions, which save what the player has seen, the addons' list and data: never into the
    /// folder of whoever runs it.
    #[test]
    fn a_test_has_no_user_folder_but_one_it_is_given() {
        let path = |p: &str| Some(PathBuf::from(p));
        assert_eq!(choose_user_dir(None, path("own"), true), None);
        assert_eq!(choose_user_dir(path("given"), path("own"), true), path("given"));
        assert_eq!(choose_user_dir(path("own"), path("own"), true), None, "the user's own, named on purpose");
        assert_eq!(choose_user_dir(path("own/Addons"), path("own"), true), None);
        // Another way to write the same folder.
        let dir = std::env::temp_dir();
        assert_eq!(choose_user_dir(Some(dir.join(".")), Some(dir.clone()), true), None);
        // The client itself falls back on it.
        assert_eq!(choose_user_dir(None, path("own"), false), path("own"));
        assert_eq!(choose_user_dir(path("given"), path("own"), false), path("given"));

        // And so it is in this very run.
        assert!(ONLY_GIVEN.load(Ordering::Relaxed));
        let given = std::env::var_os("OPENSTAR_USER_DIR").is_some_and(|d| !d.is_empty());
        assert!(user_dir().is_none() || given);
        assert_ne!(user_dir().map(Path::to_path_buf), own_user_dir().or(path("")));
    }

    /// Everything here that writes finds its folder through [`user_dir`] or is handed one, so that the test above holds
    /// for all of it, and nothing else in the client names the user's folder.
    #[test]
    fn nothing_else_finds_the_users_folder() {
        fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
                match entry.extension() {
                    _ if entry.is_dir() => sources(&entry, out),
                    Some(e) if e == "rs" => out.push(entry),
                    _ => {}
                }
            }
        }
        let mut files = Vec::new();
        for krate in ["client", "lua", "audio", "ui", "net", "vfs"] {
            sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(krate).join("src"), &mut files);
        }
        assert!(files.len() > 100);
        let named = ["APPDATA", "LOCALAPPDATA", "USERPROFILE", "XDG_DATA_HOME", "HOME", "OPENSTAR_USER_DIR"];
        let named = named.map(|n| format!("\"{n}\""));
        for file in files.iter().filter(|f| !f.ends_with("client/src/user_data.rs") && !f.ends_with("group_addons.rs")) {
            let text = std::fs::read_to_string(file).unwrap();
            assert!(!named.iter().any(|n| text.contains(n.as_str())), "{} looks for the user's folder", file.display());
        }
    }

    #[test]
    fn user_addon_paths() {
        assert_eq!(user_addon_path("User/Addons/ForgeUI/toc.xml"), Some("ForgeUI/toc.xml"));
        assert_eq!(user_addon_path("UI/Util/toc.xml"), None);
    }

    #[test]
    fn the_addon_in_the_program_gives_way_to_the_users() {
        let (folder, toc) = ("User/Addons/ControllerConfig", "ControllerConfig/toc.xml");
        assert_eq!(addon_folders_in(None), [folder]);
        let text = String::from_utf8(read_addon_file_in(None, toc).unwrap()).unwrap();
        // Every file the addon names is in the program.
        let doc = text.split('"').filter(|t| t.ends_with(".lua") || (t.ends_with(".xml") && *t != "toc.xml"));
        let files: Vec<_> = doc.collect();
        assert_eq!(files, ["ControllerConfig.lua", "ControllerConfig.xml"]);
        for file in files {
            assert!(read_addon_file_in(None, &format!("controllerconfig/{file}")).is_some(), "{file}");
        }
        assert!(text.contains(&format!("APIVersion=\"{}\"", openstar_lua::addon::INGAME_API_VERSION)));

        let dir = std::env::temp_dir().join(format!("openstar-builtin-addon-{}", std::process::id()));
        // Spelled as they like, also where the system tells the cases apart.
        std::fs::create_dir_all(dir.join("controllerconfig")).unwrap();
        std::fs::create_dir_all(dir.join("Another")).unwrap();
        std::fs::write(dir.join("Another/toc.xml"), "another").unwrap();
        // A folder of that name with no addon in it does not count.
        assert_eq!(addon_folders_in(Some(&dir)), ["User/Addons/Another", folder]);
        assert_eq!(read_addon_file_in(Some(&dir), toc).unwrap(), text.as_bytes());
        assert_eq!(read_addon_file_in(Some(&dir), "Another/toc.xml").unwrap(), b"another");
        std::fs::write(dir.join("controllerconfig/toc.xml"), "theirs").unwrap();
        assert_eq!(addon_folders_in(Some(&dir)), ["User/Addons/Another", "User/Addons/controllerconfig"], "once");
        assert_eq!(read_addon_file_in(Some(&dir), toc).unwrap(), b"theirs");
        assert!(read_addon_file_in(Some(&dir), "ControllerConfig/ControllerConfig.lua").is_none(), "never of both");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn save_store_writes_and_reads_back() {
        let dir = std::env::temp_dir().join(format!("openstar-savestore-{}", std::process::id()));
        let info = GameInfo::default();
        *info.account_name.borrow_mut() = "1@test.com".into();
        info.realm_token.set(1);
        *info.realm_name.borrow_mut() = Some("OpenStar".into());
        *info.character_name.borrow_mut() = "Aurin Female".into();
        info.character_id.set(5);
        let store = SaveStore { root: dir.clone(), identity: info.save_identity() };
        assert_eq!(store.levels(), SaveLevel::ALL);
        let file = openstar_lua::SavedFile { addon: "Foo".into(), stem: "Foo_0".into(), level: SaveLevel::Character, xml: "<Document/>".into() };
        store.write(&file).unwrap();
        assert!(dir.join("1dbbbbbbb/OpenStar/Aurin Female_bbbbbbbbbbbbabbb/Foo_0_Char.xml").is_file());
        assert_eq!(store.read("Foo_0", SaveLevel::Character).as_deref(), Some("<Document/>"));

        // A file only in the earlier layout (character folder without its id) is still found.
        let legacy = dir.join("1dbbbbbbb/OpenStar/Aurin Female");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("Bar_0_Char.xml"), "<Document/>").unwrap();
        assert!(store.read("Bar_0", SaveLevel::Character).is_some());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn settings_files_follow_the_session() {
        use openstar_lua::CVar;
        let dir = std::env::temp_dir().join(format!("openstar-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let account = "login.realm=OpenStar\r\nspell.telegraphColorSet=2\r\n";
        std::fs::write(dir.join("Account.1@test.com.ini"), account).unwrap();
        std::fs::write(dir.join("Character.1@test.com.OpenStar.Aurin Female.bbbbbbbbbbbbabbb.ini"), "hud.xpBarDisplay=3\r\n")
            .unwrap();
        let cvars = openstar_lua::new_console_variables();
        let mut files = SettingsFiles::in_dir(&dir);
        let mut id = SaveIdentity { account: Some(("1@test.com".into(), 1)), ..Default::default() };
        files.follow(&cvars, &id);
        assert_eq!(cvars.borrow().get("spell.telegraphColorSet"), Some(&CVar::Number(2.0)));
        id.realm = Some("OpenStar".into());
        id.character = Some(("Aurin Female".into(), 5));
        files.follow(&cvars, &id);
        assert_eq!(cvars.borrow().layer(), Layer::Character);
        assert_eq!(cvars.borrow().get("hud.xpBarDisplay"), Some(&CVar::Number(3.0)));
        cvars.borrow_mut().set("hud.xpBarDisplay", CVar::Number(1.0));
        // Leaving the character saves its file and forgets its layer.
        id.character = None;
        files.follow(&cvars, &id);
        assert_eq!(cvars.borrow().get("hud.xpBarDisplay"), Some(&CVar::Number(0.0)));
        if !saving_off() {
            let text = std::fs::read_to_string(dir.join("Character.1@test.com.OpenStar.Aurin Female.bbbbbbbbbbbbabbb.ini"));
            assert_eq!(text.unwrap(), "hud.xpBarDisplay=1\r\n");
            files.close(&cvars);
            // login.realm is not a variable Openstar keeps: its line stays.
            let text = std::fs::read_to_string(dir.join("Account.1@test.com.ini")).unwrap();
            assert_eq!(text, "login.realm=OpenStar\r\nspell.telegraphColorSet=2\r\n");
            // Nothing was set at these, and the client leaves them empty.
            assert_eq!(std::fs::read(dir.join("User.ini")).unwrap(), b"");
            assert_eq!(std::fs::read(dir.join("Machine.ini")).unwrap(), b"");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A first run on a machine that never had the game: no folder above the user's either.
    #[test]
    fn a_first_run_makes_the_folder_and_its_files() {
        if saving_off() {
            return;
        }
        let root = std::env::temp_dir().join(format!("openstar-first-run-{}", std::process::id()));
        let dir = root.join("NCSOFT").join(PRODUCT);
        SettingsFiles::in_dir(&dir).create_missing();
        assert_eq!(std::fs::read(dir.join("User.ini")).unwrap(), b"");
        assert_eq!(std::fs::read(dir.join("Machine.ini")).unwrap(), b"");
        // What is there is left as it is.
        std::fs::write(dir.join("User.ini"), "camera.fovY=70\r\n").unwrap();
        SettingsFiles::in_dir(&dir).create_missing();
        assert_eq!(std::fs::read(dir.join("User.ini")).unwrap(), b"camera.fovY=70\r\n");
        std::fs::remove_dir_all(&root).unwrap();

        // The folder can also go while the game runs.
        write_file(&dir.join(ADDONS_XML), "<Addons/>").unwrap();
        assert!(dir.join(ADDONS_XML).is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// The folder of an earlier Openstar outside Windows keeps its addons and settings under the client's spelling.
    #[test]
    fn the_folder_s_old_spelling_is_taken_over() {
        if saving_off() {
            return;
        }
        let root = std::env::temp_dir().join(format!("openstar-old-folder-{}", std::process::id()));
        let (dir, old) = (root.join(PRODUCT), root.join(OLD_PRODUCT));
        assert_eq!(adopt_old_folder(dir.clone()), dir, "neither is there");
        assert!(!dir.exists());
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("User.ini"), "old").unwrap();
        // Where case does not matter the two are one folder, and it stays.
        let one_folder = dir.exists();
        assert_eq!(adopt_old_folder(dir.clone()), dir);
        assert_eq!(std::fs::read(dir.join("User.ini")).unwrap(), b"old");
        if !one_folder {
            assert!(!old.exists());
            // With both there, the right one is used and the other left alone.
            std::fs::create_dir_all(&old).unwrap();
            assert_eq!(adopt_old_folder(dir.clone()), dir);
            assert!(old.is_dir());
        }
        std::fs::remove_dir_all(&root).unwrap();
    }
}
