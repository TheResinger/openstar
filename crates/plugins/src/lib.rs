//! Finds and loads native plugins: each a folder in the `plugins` folder, with a `plugin.toml` and a shared library that has
//! the interface of `openstar-plugin-api`. `docs/internals/plugins.md` describes them.
//!
//! A plugin is code that may do all the client may. So only those the player has named are loaded, and the manifest is
//! checked before the library is opened, as opening it already runs code of its.

use openstar_plugin_api::{Host, Plugin, Start, API_VERSION, ENTRY, LOG_DEBUG, LOG_ERROR, LOG_WARN};
use serde::Deserialize;
use std::ffi::c_void;
use std::path::{Path, PathBuf};

/// The file that describes a plugin, in its folder.
pub const MANIFEST: &str = "plugin.toml";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("\"{0}\" is not a plugin's name: letters, digits, - and _ only")]
    Name(String),
    #[error("cannot read {}: {source}", path.display())]
    Read { path: PathBuf, source: std::io::Error },
    #[error("cannot parse {}: {source}", path.display())]
    Parse { path: PathBuf, source: Box<toml::de::Error> },
    #[error("it is for plugin interface {0}, and this client has {API_VERSION}")]
    Version(u32),
    #[error("cannot load {}: {source}", path.display())]
    Load { path: PathBuf, source: libloading::Error },
    #[error("it could not start (code {0})")]
    Start(i32),
}

/// A plugin's `plugin.toml`. Keys it does not know are left alone.
#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    /// The [`API_VERSION`] it was built for.
    pub api: u32,
    /// The library's file name, without the `lib` and the ending the system gives it.
    pub library: String,
}

impl Manifest {
    fn read(folder: &Path) -> Result<Manifest, Error> {
        let path = folder.join(MANIFEST);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(source) => return Err(Error::Read { path, source }),
        };
        let manifest: Manifest = toml::from_str(&text).map_err(|e| Error::Parse { path, source: Box::new(e) })?;
        if manifest.api != API_VERSION {
            return Err(Error::Version(manifest.api));
        }
        check_name(&manifest.library)?;
        Ok(manifest)
    }
}

/// Names become parts of paths: nothing in one may lead out of the folder.
fn check_name(name: &str) -> Result<(), Error> {
    let fits = !name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_');
    fits.then_some(()).ok_or_else(|| Error::Name(name.to_owned()))
}

/// The plugins that run. They stop when this is dropped, the last one started first.
#[derive(Default)]
pub struct Plugins {
    running: Vec<Plugin>,
}

impl Plugins {
    /// Start the plugins `enabled` names, by their folders in `dir` and in that order. One that fails is logged and left
    /// out. With none named nothing is loaded.
    pub fn load(dir: &Path, enabled: &[String]) -> Plugins {
        let mut plugins = Plugins::default();
        for (i, id) in enabled.iter().enumerate() {
            if enabled[..i].contains(id) {
                continue;
            }
            match start(dir, id) {
                Ok((manifest, plugin)) => {
                    log::info!("plugin {id}: {} {} runs", manifest.name, manifest.version);
                    plugins.running.push(plugin);
                }
                Err(e) => log::error!("plugin {id} is not loaded: {e}"),
            }
        }
        for id in installed(dir).filter(|id| !enabled.contains(id)) {
            log::info!("plugin {id} is installed but not enabled");
        }
        plugins
    }

    /// Before each frame, `seconds` after the last one.
    pub fn frame(&mut self, seconds: f32) {
        for p in &self.running {
            if let Some(frame) = p.frame {
                unsafe { frame(p.data, seconds) }
            }
        }
    }

    pub fn len(&self) -> usize {
        self.running.len()
    }

    pub fn is_empty(&self) -> bool {
        self.running.is_empty()
    }
}

impl Drop for Plugins {
    fn drop(&mut self) {
        while let Some(p) = self.running.pop() {
            if let Some(stop) = p.stop {
                unsafe { stop(p.data) }
            }
        }
    }
}

/// The folders in `dir` that have a manifest.
fn installed(dir: &Path) -> impl Iterator<Item = String> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries.filter(|e| e.path().join(MANIFEST).is_file()).filter_map(|e| e.file_name().into_string().ok())
}

fn start(dir: &Path, id: &str) -> Result<(Manifest, Plugin), Error> {
    check_name(id)?;
    let folder = dir.join(id);
    let manifest = Manifest::read(&folder)?;
    let path = folder.join(libloading::library_filename(&manifest.library));
    // The system looks for a library without a full path in places of its own.
    let path = std::path::absolute(&path).map_err(|source| Error::Read { path, source })?;
    let failed = |source| Error::Load { path: path.clone(), source };
    let library = open(&path).map_err(failed)?;
    let entry = unsafe { library.get::<Start>(ENTRY.as_bytes()) }.map(|f| *f);
    // Never unloaded: threads, and what it has registered with the system, may outlive any moment it could be done at.
    std::mem::forget(library);
    let entry = entry.map_err(failed)?;

    let id: &'static String = Box::leak(Box::new(id.to_owned()));
    let context = std::ptr::from_ref(id).cast();
    let host: &'static Host = Box::leak(Box::new(Host { api_version: API_VERSION, context, log: log_line }));
    let mut plugin = Plugin::EMPTY;
    match unsafe { entry(host, &mut plugin) } {
        0 => Ok((manifest, plugin)),
        code => Err(Error::Start(code)),
    }
}

/// Open the library at `path`. The libraries it needs itself may be in its folder.
#[cfg(windows)]
fn open(path: &Path) -> Result<libloading::Library, libloading::Error> {
    use libloading::os::windows::{Library, LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR};
    let places = LOAD_LIBRARY_SEARCH_DEFAULT_DIRS | LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR;
    unsafe { Library::load_with_flags(path, places) }.map(Into::into)
}

/// Open the library at `path`. One it needs from its own folder takes a run path of `$ORIGIN`.
#[cfg(not(windows))]
fn open(path: &Path) -> Result<libloading::Library, libloading::Error> {
    unsafe { libloading::Library::new(path) }
}

/// [`Host::log`]: `context` is the plugin's name.
unsafe extern "C" fn log_line(context: *const c_void, level: u32, text: *const u8, length: usize) {
    if text.is_null() {
        return;
    }
    let id = &*context.cast::<String>();
    let text = String::from_utf8_lossy(std::slice::from_raw_parts(text, length));
    let level = match level {
        LOG_ERROR => log::Level::Error,
        LOG_WARN => log::Level::Warn,
        LOG_DEBUG => log::Level::Debug,
        _ => log::Level::Info,
    };
    log::log!(target: "plugin", level, "{id}: {text}");
}
