//! The interface between Openstar and its native plugins (`docs/internals/plugins.md`).
//!
//! A plugin is a shared library that exports [`ENTRY`], a [`Start`]. Everything here has C's layout and calling
//! convention, as Rust's own may differ from one compiler to the next: a plugin can be built apart from the client, and in
//! another language.
//!
//! The client calls a plugin on its main thread only. A plugin must not let a panic or an exception out of its functions:
//! a Rust one that tries ends the program.

use std::ffi::c_void;

/// The interface's version. A plugin's manifest names the one it was built for, and another is not loaded: it goes up with
/// every change to what is here.
pub const API_VERSION: u32 = 1;

/// The name of the function a plugin exports.
pub const ENTRY: &str = "openstar_plugin_start";

/// Starts the plugin: it fills in what it wants called in `plugin`, whose fields are all empty, and returns 0. Anything else
/// says it could not start, and nothing of it is called again. `host` stays valid until the program ends.
pub type Start = unsafe extern "C" fn(host: *const Host, plugin: *mut Plugin) -> i32;

/// How much a line in the log matters.
pub const LOG_ERROR: u32 = 1;
pub const LOG_WARN: u32 = 2;
pub const LOG_INFO: u32 = 3;
pub const LOG_DEBUG: u32 = 4;

/// What the client does for a plugin.
#[repr(C)]
pub struct Host {
    /// [`API_VERSION`] of the client.
    pub api_version: u32,
    /// To be handed back to every function here.
    pub context: *const c_void,
    /// Writes a line to the client's log, under the plugin's name: `length` bytes of UTF-8 at `text`. From any thread.
    pub log: unsafe extern "C" fn(context: *const c_void, level: u32, text: *const u8, length: usize),
}

// Its functions may be called from any thread, and nothing changes it.
unsafe impl Send for Host {}
unsafe impl Sync for Host {}

impl Host {
    /// [`Host::log`] for a plugin in Rust.
    pub fn write(&self, level: u32, text: &str) {
        unsafe { (self.log)(self.context, level, text.as_ptr(), text.len()) }
    }
}

/// What a plugin has the client call. What it leaves empty is not.
#[repr(C)]
pub struct Plugin {
    /// To be handed back to every function here.
    pub data: *mut c_void,
    /// Before each frame of the window, with the seconds since the last one.
    pub frame: Option<unsafe extern "C" fn(data: *mut c_void, seconds: f32)>,
    /// Once, as the program ends. The library itself is never unloaded.
    pub stop: Option<unsafe extern "C" fn(data: *mut c_void)>,
}

impl Plugin {
    pub const EMPTY: Plugin = Plugin { data: std::ptr::null_mut(), frame: None, stop: None };
}
