//! Lua scripting host for the WildStar UI addons.
//!
//! The real client embeds Lua and exposes a native API (`Apollo`, `Window`,
//! `GameLib`, `CharacterScreenLib`, ...) that the shipped UI addons call. This
//! crate hosts that interpreter: it owns the Lua state, installs the native
//! libraries ([`ApiModule`]) and runs addon source.
//!
//! The Lua variant is **PROVISIONAL**: Lua 5.1 (mlua `lua51`, vendored) until
//! the RE of `WildStar64.exe` confirms it. See `LUA_API.md`.
//!
//! Like `protocol` and `vfs`, this crate has no networking or GPU dependencies:
//! modules that need game state receive it from the client.

mod error;
mod module;
pub mod profiler;
mod runtime;

pub use error::{Error, Result};
pub use module::ApiModule;
pub use profiler::{AddonStats, FrameSample, Profiler, ProfilerConfig};
pub use runtime::LuaRuntime;

/// Re-exported so API modules can be written without a direct `mlua` dependency.
pub use mlua;
