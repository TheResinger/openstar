use mlua::{Lua, Table};

/// A native library exposed to addons, e.g. `Apollo` or `CharacterScreenLib`.
///
/// The client registers libraries in two ways (`docs/LUA_API.md` section 2):
/// - eagerly with `luaL_register` (FUN_140057020), which sets the global and
///   `package.loaded.Name`;
/// - lazily via `package.preload[Name]` (FUN_1400f2440, 92 names), built on
///   the first `require "Name"`. Addons begin with `require "X"` lines for
///   this reason.
///
/// Check the catalogue (`docs/lua_api_catalogue.md`) for which one a library
/// uses and return it from [`preload`](Self::preload).
pub trait ApiModule {
    /// The name addons `require`, and the global the table is stored under.
    fn name(&self) -> &'static str;

    /// `true` if the client registers this library through `package.preload`.
    fn preload(&self) -> bool {
        false
    }

    /// Build the library table (functions, constants, nested enum tables).
    fn build(&self, lua: &Lua) -> mlua::Result<Table>;

    /// Called once when the module is registered, before any `build`: for state other natives read whether or not
    /// this library has been required yet (e.g. `GameLib`'s [`GameInfo`](crate::GameInfo)).
    fn attach(&self, _lua: &Lua) -> mlua::Result<()> {
        Ok(())
    }
}
