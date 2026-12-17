//! The user's WildStar folder, shared with the real client so a player can switch between the two and keep their
//! addons and settings: `%APPDATA%\NCSOFT\WildStar` on Windows (the client's `"%s\\%s\\%s\\%s"` of the roaming
//! app-data folder, `NCSOFT`, the product name and a file, `FUN_1404240b0` / `FUN_140539640`), and
//! `~/.local/share/Wildstar` elsewhere (`$XDG_DATA_HOME/Wildstar` when that is set), which holds the same layout.
//! `OPENSTAR_USER_DIR` overrides both.
//!
//! What lives there and what Openstar does with it:
//! - `Addons/<folder>`: downloaded addons. They load in game with the stock ones, through the data path
//!   [`USER_ADDONS`]`/<folder>` that [`read_user_addon_file`] maps onto the folder.
//! - `Addons.xml`: which addons load (`LoadOnStart` and the load conditions, FUN_1401380c0 reads it). Written back
//!   as the in-game UI closes or reloads (`FUN_140539640`, [`save_addons_xml`]), with what the Options screen set.
//! - `Addons.disabled.<date>`: the Options screen's `ResetToDefaultAddons` renames `Addons` to this
//!   ([`disable_user_addons`]).
//! - `AddonSaveData`: what addons keep between sessions (`OnSave` / `OnRestore`), laid out as
//!   [`openstar_lua::saved_data`] describes.
//! - The `.ini` files (`Account.*.ini`, `Character.*.ini`, ...) and `LevelUpUnlocks.xml` are left alone for now.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use openstar_lua::saved_data::{self, SaveIdentity, SaveLevel};
use openstar_lua::{GameInfo, LuaRuntime};

/// The data path user addons are read under, as `<USER_ADDONS>/<folder>/...`: it names no archive folder.
pub(crate) const USER_ADDONS: &str = "User/Addons";

/// The user's WildStar folder, once per run. `None` when the environment names none (no `APPDATA` / `HOME`).
pub(crate) fn user_dir() -> Option<&'static Path> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = resolve_user_dir();
        match &dir {
            Some(d) => log::info!("user folder: {}", d.display()),
            None => log::warn!("no user folder (set OPENSTAR_USER_DIR): user addons and saved data are off"),
        }
        dir
    })
    .as_deref()
}

fn resolve_user_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("OPENSTAR_USER_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    if cfg!(windows) {
        // The client's product name is `WildStar` (`DAT_140c63788 + 0x1320`).
        let appdata = std::env::var_os("APPDATA").filter(|d| !d.is_empty())?;
        return Some(PathBuf::from(appdata).join("NCSOFT").join("WildStar"));
    }
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").filter(|d| !d.is_empty()).map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(data_home.join("Wildstar"))
}

/// `path` relative to [`USER_ADDONS`], if it is a user addon's data path.
pub(crate) fn user_addon_path(path: &str) -> Option<&str> {
    path.strip_prefix(USER_ADDONS)?.strip_prefix('/')
}

/// Reads a user addon file by its path under `Addons` (`ForgeUI/toc.xml`). Addons name their files in whatever case
/// they like, as Windows does not care; elsewhere each part is matched without case when it is not there as named.
pub(crate) fn read_user_addon_file(rel: &str) -> Option<Vec<u8>> {
    let path = resolve_ignoring_case(&user_dir()?.join("Addons"), rel)?;
    std::fs::read(path).ok()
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
/// client lists the user's `Addons` folder one level deep (FUN_1401396e0).
pub(crate) fn user_addon_folders() -> Vec<String> {
    let Some(dir) = user_dir().map(|d| d.join("Addons")) else { return Vec::new() };
    let Ok(entries) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut out: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .filter(|e| resolve_ignoring_case(&e.path(), "toc.xml").is_some_and(|p| p.is_file()))
        .map(|e| format!("{USER_ADDONS}/{}", e.file_name().to_string_lossy()))
        .collect();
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

/// Writes the in-game addon manager's settings to the user's `Addons.xml` (FUN_140138940), as the client does when
/// the in-game UI closes (FUN_140539640) and before the Options screen's `ReloadUI` (FUN_1400446d0). The path is
/// the client's `%APPDATA%\NCSOFT\<product>\Addons.xml`, the user folder here. `OPENSTAR_NO_ADDON_SAVE=1` leaves
/// it as it is, as it does the addons' data.
pub(crate) fn save_addons_xml(runtime: &LuaRuntime) {
    if std::env::var_os("OPENSTAR_NO_ADDON_SAVE").is_some_and(|v| v == "1") {
        return;
    }
    let Some(path) = user_dir().map(|d| d.join(ADDONS_XML)) else { return };
    let xml = runtime.addons_xml(openstar_lua::addon::INGAME_API_VERSION, &load_addons_xml());
    if let Err(e) = std::fs::write(&path, xml.to_xml()) {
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
    if std::env::var_os("OPENSTAR_NO_ADDON_SAVE").is_some_and(|v| v == "1") {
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
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, &file.xml)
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
    if std::env::var_os("OPENSTAR_NO_ADDON_SAVE").is_some_and(|v| v == "1") {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_addon_paths() {
        assert_eq!(user_addon_path("User/Addons/ForgeUI/toc.xml"), Some("ForgeUI/toc.xml"));
        assert_eq!(user_addon_path("UI/Util/toc.xml"), None);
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
}
