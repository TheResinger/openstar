use mlua::{Lua, Table};

/// A native library exposed to addons, e.g. `Apollo` or `CharacterScreenLib`.
///
/// Addons pull these in with `require "Name"` (see
/// `UI/PreGame/CharacterSelection/CharacterSelect.lua`). The runtime builds the
/// table once, stores it as the global `Name`, and returns it from `require`.
/// Whether the real client also sets the global before `require` runs is
/// **PROVISIONAL**.
pub trait ApiModule {
    /// The name addons `require`, and the global the table is stored under.
    fn name(&self) -> &'static str;

    /// Build the library table (functions, constants, nested enum tables).
    fn build(&self, lua: &Lua) -> mlua::Result<Table>;
}
