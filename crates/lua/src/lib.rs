//! Lua scripting host for the WildStar UI addons.
//!
//! The real client embeds Lua and exposes a native API (`Apollo`, `Window`,
//! `GameLib`, `CharacterScreenLib`, ...) that the shipped UI addons call. This
//! crate hosts that interpreter: it owns the Lua state, installs the native
//! libraries ([`ApiModule`]) and runs addon source.
//!
//! The client embeds stock Lua 5.1.4 (`LUA_API.md` section 1); mlua's `lua51`
//! feature (5.1.5, a bug-fix release) matches. The library set is reproduced in
//! [`stdlib`](crate::stdlib).
//!
//! Like `protocol` and `vfs`, this crate has no networking or GPU dependencies:
//! modules that need game state receive it from the client.

mod error;
mod module;
pub mod profiler;
mod runtime;
mod stdlib;

pub use error::{Error, Result};
pub use module::ApiModule;
pub use profiler::{AddonStats, FrameSample, Profiler, ProfilerConfig};
pub use runtime::LuaRuntime;

/// Re-exported so API modules can be written without a direct `mlua` dependency.
pub use mlua;
