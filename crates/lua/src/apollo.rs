//! The `Apollo` library and `ApolloTimer` class (base environment, registered
//! in every UI environment by FUN_140119860; `Apollo` table @0x140b57250 has
//! 70 functions, see `docs/lua_api_catalogue.md`).
//!
//! Implemented so far: the addon, event, timer, console-variable, string and
//! key-state functions the Util and PreGame addons call, plus the window
//! functions (`LoadForm`, `GetMouse`, `GetScreenSize`, ...) in
//! [`crate::window`], which need a window tree attached
//! ([`LuaRuntime::attach_ui`](crate::LuaRuntime::attach_ui)), `ParseInput` (`FUN_14011b630`: the slash-command
//! routine of [`crate::chat`], returning its answer) and `SetNavTextAnchor` ([`NavTextAnchor`]).
//! Behaviour not confirmed by decompilation is marked **PROVISIONAL**.

use std::cell::RefCell;
use std::rc::Rc;

use mlua::{AnyUserData, Lua, MetaMethod, Table, UserData, UserDataMethods, Value, Variadic};

use crate::host::{host, CVar, Handler, Host, NamedTimer, ObjectTimer, Registration};
use crate::ApiModule;

/// `Apollo` (eager: `luaL_register` from FUN_140119250).
pub struct Apollo;

impl ApiModule for Apollo {
    fn name(&self) -> &'static str {
        "Apollo"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;

        // --- addons (FUN_14013b140 and neighbours) ---
        t.set(
            "RegisterAddon",
            lua.create_function(
                |lua,
                 (table, has_configure, configure_text, deps): (
                    Table,
                    Option<bool>,
                    Option<String>,
                    Option<Vec<String>>,
                )| {
                    let h = host(lua);
                    let Some(id) = h.current_addon() else {
                        return Err(mlua::Error::runtime(
                            "Apollo.RegisterAddon called outside of an addon's scripts",
                        ));
                    };
                    h.addons.borrow_mut()[id].registrations.push(Registration {
                        table,
                        has_configure: has_configure.unwrap_or(false),
                        configure_text: configure_text.unwrap_or_default(),
                        dependencies: deps.unwrap_or_default(),
                        loaded: false,
                        async_pending: false,
                    });
                    Ok(())
                },
            )?,
        )?;
        t.set(
            "AddAddonErrorText",
            lua.create_function(|lua, (table, text): (Table, String)| {
                let h = host(lua);
                let id = h.addon_of_table(&table).or_else(|| h.current_addon());
                h.push_error(id, text);
                Ok(())
            })?,
        )?;
        // FUN_14013b810 / FUN_14013b940: tie a table to the addon that owns another (Mail's compose and read windows,
        // SuggestedMenu), so lookups of the addon by table (`AddAddonErrorText`) find it. Non-table arguments do
        // nothing; neither returns a value.
        t.set(
            "LinkAddon",
            lua.create_function(|lua, (owner, linked): (Value, Value)| {
                if let (Value::Table(owner), Value::Table(linked)) = (owner, linked) {
                    host(lua).link_addon(&owner, linked);
                }
                Ok(())
            })?,
        )?;
        t.set(
            "UnlinkAddon",
            lua.create_function(|lua, (owner, linked): (Value, Value)| {
                if let (Value::Table(owner), Value::Table(linked)) = (owner, linked) {
                    host(lua).unlink_addon(&owner, &linked);
                }
                Ok(())
            })?,
        )?;
        t.set(
            "GetAddonInfo",
            lua.create_function(|lua, name: String| addon_info(lua, &name))?,
        )?;
        // FUN_14011a720 -> FUN_1400eadb0: the first table the named addon passed to `RegisterAddon`, found by an exact
        // (case-sensitive) match of its toc.xml name (FUN_14013a630); nil for an empty or non-string name, an unknown
        // addon or one that registered nothing. PROVISIONAL: the record's `+8` test is taken to mean its scripts ran,
        // which is when our record has registrations.
        t.set(
            "GetAddon",
            lua.create_function(|lua, name: Value| {
                let Value::String(name) = name else {
                    return Ok(Value::Nil);
                };
                let name = name.to_str()?;
                let h = host(lua);
                let addons = h.addons.borrow();
                Ok(addons
                    .iter()
                    .find(|a| a.name == *name)
                    .and_then(|a| a.registrations.first())
                    .map_or(Value::Nil, |r| Value::Table(r.table.clone())))
            })?,
        )?;

        // FUN_14013ba70: the named addon (exact name, FUN_14013a630), when it has recorded an error (its error list,
        // `+0x200..+0x208`, is not empty), is suspended (`+0x218` = 5: its handlers stop) and its top-level windows
        // destroyed (FUN_1400ed370). ErrorDialog calls it from its Lua error popup.
        t.set(
            "SuspendAddon",
            lua.create_function(|lua, name: Value| {
                addon_control(lua, &name, |a| a.status = crate::host::AddonStatus::Suspended);
                Ok(())
            })?,
        )?;
        // FUN_14013bbb0: likewise, but instead of suspending it clears the addon's load conditions (`+0x118`) and sets
        // its `LoadOnStart` (`+0x10c`) to No, so it stays off next time; ErrorDialog suspends first. Its status is
        // unchanged.
        t.set(
            "DisableAddon",
            lua.create_function(|lua, name: Value| {
                addon_control(lua, &name, |a| {
                    a.conditions.clear();
                    a.load_on_start = crate::addon::load_type::NO;
                });
                Ok(())
            })?,
        )?;

        // --- events (FUN_140119b60 / FUN_140119ce0) ---
        let register = lua.create_function(
            |lua, (event, function, target): (String, String, Option<Table>)| {
                let h = host(lua);
                let addon = h.current_addon();
                h.register_handler(
                    &event,
                    Handler {
                        function,
                        target,
                        addon,
                    },
                );
                Ok(())
            },
        )?;
        t.set("RegisterEventHandler", &register)?;
        // Timers use the same multimap: a named timer fires the event of its name.
        t.set("RegisterTimerHandler", register)?;
        // FUN_14011abd0: a slash command is a handler of the event `SlashCmd_<command>`, registered through the same
        // FUN_1400eb7d0; nothing is registered unless both the command and the function name are non-empty.
        t.set(
            "RegisterSlashCommand",
            lua.create_function(|lua, (command, function, target): (String, String, Option<Table>)| {
                if command.is_empty() || function.is_empty() {
                    return Ok(());
                }
                let h = host(lua);
                let addon = h.current_addon();
                h.register_handler(&format!("SlashCmd_{command}"), Handler { function, target, addon });
                Ok(())
            })?,
        )?;
        t.set(
            "RemoveEventHandler",
            lua.create_function(|lua, (event, target): (String, Option<Table>)| {
                host(lua).remove_handlers(&event, target.as_ref());
                Ok(())
            })?,
        )?;

        // --- named timers (FUN_14011b2f0 / 14011b4f0 / 14011b450) ---
        // Created timers start at once: the shipped UI calls StopTimer right
        // after CreateTimer when it wants one idle.
        t.set(
            "CreateTimer",
            lua.create_function(|lua, (name, period, repeat): (String, f64, Option<bool>)| {
                host(lua).named_timers.borrow_mut().insert(
                    name,
                    NamedTimer {
                        period,
                        repeat: repeat.unwrap_or(false),
                        running: true,
                        elapsed: 0.0,
                    },
                );
                Ok(())
            })?,
        )?;
        t.set(
            "StartTimer",
            lua.create_function(|lua, name: String| {
                // PROVISIONAL: (re)starting counts the period from now.
                if let Some(t) = host(lua).named_timers.borrow_mut().get_mut(&name) {
                    t.running = true;
                    t.elapsed = 0.0;
                }
                Ok(())
            })?,
        )?;
        t.set(
            "StopTimer",
            lua.create_function(|lua, name: String| {
                if let Some(t) = host(lua).named_timers.borrow_mut().get_mut(&name) {
                    t.running = false;
                }
                Ok(())
            })?,
        )?;

        // FUN_14011f020 -> FUN_14014e400: `SetGlobalAnchor(name, x, y, bUpdate)` adds the named anchor, or moves an
        // existing one when the flag is true (a non-boolean is true). An empty name does nothing. Native code reads
        // the anchors (e.g. CastBar's "CenterTextBottom"); `LuaRuntime::global_anchor` exposes them to the host.
        t.set(
            "SetGlobalAnchor",
            lua.create_function(|lua, (name, x, y, update): (Option<String>, Option<f64>, Option<f64>, Value)| {
                let name = name.unwrap_or_default();
                if name.is_empty() {
                    return Ok(());
                }
                let anchor = (x.unwrap_or(0.0) as f32, y.unwrap_or(0.0) as i64 as i32);
                let update = timer_flag(&update);
                let h = host(lua);
                let mut anchors = h.global_anchors.borrow_mut();
                match anchors.get_mut(&name) {
                    Some(a) if update => *a = anchor,
                    Some(_) => {}
                    None => {
                        anchors.insert(name, anchor);
                    }
                }
                Ok(())
            })?,
        )?;

        // FUN_14011f4f0: `FormatNumber(value, nDigits, bGroup)`. A number (or a string Lua reads as one) is
        // printed with `%.*lf` and passed through `GetNumberFormatW` (`FUN_14034c610` / `FUN_14034c240`) with
        // `nDigits` decimals (0 when absent) and, only when `bGroup` is truthy, the locale's digit grouping;
        // anything else gives "".
        t.set(
            "FormatNumber",
            lua.create_function(|lua, (value, digits, group): (Value, Option<Value>, Value)| {
                let n = match &value {
                    Value::Integer(i) => Some(*i as f64),
                    Value::Number(n) => Some(*n),
                    Value::String(_) => lua.coerce_number(value.clone())?,
                    _ => None,
                };
                let digits = match digits {
                    Some(Value::Integer(i)) => i as u8,
                    Some(Value::Number(n)) => n as i64 as u8,
                    Some(v @ Value::String(_)) => lua.coerce_number(v)?.map_or(0, |n| n as i64 as u8),
                    _ => 0,
                };
                let group = !matches!(group, Value::Nil | Value::Boolean(false));
                Ok(n.map_or_else(String::new, |n| format_number(n, digits, group)))
            })?,
        )?;

        // --- console variables (FUN_14011eb60 / FUN_14011e290 / FUN_14011ee70, `crate::cvars`) ---
        // An unknown name answers nothing and changes nothing.
        t.set(
            "GetConsoleVariable",
            lua.create_function(|lua, name: String| {
                let value = host(lua).cvars.borrow().get(&name).cloned();
                let v = match value {
                    Some(CVar::Bool(b)) => Value::Boolean(b),
                    Some(CVar::Number(n)) => Value::Number(n),
                    Some(CVar::String(s)) => Value::String(lua.create_string(&s)?),
                    // A `Vector3` (`FUN_140058900`).
                    Some(CVar::Vector([x, y, z])) => {
                        let new: mlua::Function = lua.globals().get::<Table>("Vector3")?.get("New")?;
                        new.call::<Value>((x, y, z))?
                    }
                    None => return Ok(mlua::MultiValue::new()),
                };
                Ok(mlua::MultiValue::from_vec(vec![v]))
            })?,
        )?;
        t.set(
            "SetConsoleVariable",
            lua.create_function(|lua, (name, value): (String, Value)| {
                let v = match value {
                    Value::Boolean(b) => CVar::Bool(b),
                    Value::Integer(i) => CVar::Number(i as f64),
                    Value::Number(n) => CVar::Number(n),
                    Value::String(s) => CVar::String(s.to_str()?.to_owned()),
                    // A table's `x`, `y`, `z` for a vector variable.
                    Value::Table(t) => {
                        let c = |k: &str| t.get::<Option<f64>>(k).ok().flatten().unwrap_or(0.0);
                        CVar::Vector([c("x"), c("y"), c("z")])
                    }
                    // PROVISIONAL: the client hands anything else to the type's string parser (see `crate::cvars`).
                    _ => return Ok(()),
                };
                host(lua).cvars.borrow_mut().set(&name, v);
                sync_units(lua);
                Ok(())
            })?,
        )?;
        t.set(
            "ResetConsoleVariable",
            lua.create_function(|lua, name: String| {
                host(lua).cvars.borrow_mut().reset(&name);
                sync_units(lua);
                Ok(())
            })?,
        )?;

        // --- strings (FUN_14011fab0 / 14011f7a0 / 14011f960) ---
        t.set(
            "GetString",
            lua.create_function(|lua, key: String| Ok(get_string(&host(lua), key)))?,
        )?;
        t.set(
            "StringToLower",
            lua.create_function(|_, s: String| Ok(s.to_lowercase()))?,
        )?;
        t.set(
            "StringLength",
            // PROVISIONAL: counted in UTF-16 units, as the engine's strings are wide.
            lua.create_function(|_, s: String| Ok(s.encode_utf16().count()))?,
        )?;

        // --- input and misc ---
        t.set(
            "IsShiftKeyDown",
            lua.create_function(|lua, ()| Ok(host(lua).keys.get().shift))?,
        )?;
        t.set(
            "IsControlKeyDown",
            lua.create_function(|lua, ()| Ok(host(lua).keys.get().control))?,
        )?;
        t.set(
            "IsAltKeyDown",
            lua.create_function(|lua, ()| Ok(host(lua).keys.get().alt))?,
        )?;
        // FUN_14011de30: the UI's `+0xb3c`, which each window message rebuilds from GetAsyncKeyState
        // (FUN_1400e67a0): `CodeEnumInputModifier` Shift 1 | Control 2 | Alt 4.
        t.set(
            "GetMetaKeysDown",
            lua.create_function(|lua, ()| {
                let k = host(lua).keys.get();
                Ok(u32::from(k.shift) | u32::from(k.control) << 1 | u32::from(k.alt) << 2)
            })?,
        )?;
        // FUN_14011e190: when the log level (`DAT_140c675dc`) is above 1, every argument as a string, joined with
        // nothing between, goes to the log (FUN_140059390). Returns nothing. PROVISIONAL: logged at debug level, and
        // an argument with no string form is written as Lua's `tostring` of it.
        t.set(
            "DPF",
            lua.create_function(|lua, args: Variadic<Value>| {
                if log::log_enabled!(target: "lua", log::Level::Debug) {
                    let tostring: mlua::Function = lua.globals().get("tostring")?;
                    let mut out = String::new();
                    for a in args.iter() {
                        out.push_str(&tostring.call::<String>(a.clone())?);
                    }
                    log::debug!(target: "lua", "DPF: {out}");
                }
                Ok(())
            })?,
        )?;
        t.set(
            "GetTickCount",
            lua.create_function(|lua, ()| Ok(host(lua).start.elapsed().as_millis() as f64))?,
        )?;
        t.set(
            "RegisterWindowSubclass",
            // FUN_140119de0: false unless the registrar is a table; the
            // handler list is read as `{strEvent, strFunction}` rows.
            // PROVISIONAL: a second registration of a name keeps the first
            // and returns false (FUN_1401519b0 not read in full).
            lua.create_function(
                |lua, (name, registrar, handlers): (String, Value, Option<Table>)| {
                    let Value::Table(registrar) = registrar else { return Ok(false) };
                    let h = host(lua);
                    if name.is_empty() || h.window_subclasses.borrow().contains_key(&name) {
                        return Ok(false);
                    }
                    let mut pairs = Vec::new();
                    if let Some(handlers) = handlers {
                        for row in handlers.sequence_values::<Value>() {
                            let Value::Table(row) = row? else { continue };
                            let event: Option<String> = row.get("strEvent").ok().flatten();
                            let function: Option<String> = row.get("strFunction").ok().flatten();
                            if let (Some(e), Some(f)) = (event, function) {
                                pairs.push((e, f));
                            }
                        }
                    }
                    let addon = h.current_addon();
                    h.window_subclasses.borrow_mut().insert(
                        name,
                        crate::host::WindowSubclass { registrar, addon, handlers: pairs },
                    );
                    Ok(true)
                },
            )?,
        )?;
        t.set(
            "IsWindowSubclassRegistered",
            lua.create_function(|lua, name: String| {
                Ok(host(lua).window_subclasses.borrow().contains_key(&name))
            })?,
        )?;
        t.set("NoOp", lua.create_function(|_, _: Variadic<Value>| Ok(()))?)?;
        // FUN_14011b630: argument 1 as a string when present (`FUN_140056bb0`), run as a slash command
        // (`FUN_14011b780`, `crate::chat::run_command`); returns its answer, always one string.
        t.set(
            "ParseInput",
            lua.create_function(|lua, text: Value| Ok(crate::chat::run_command(lua, &string_arg(lua, text))))?,
        )?;
        // FUN_14011be80: stores the environment's nav text anchor ([`NavTextAnchor`]); returns nothing.
        t.set(
            "SetNavTextAnchor",
            lua.create_function(|lua, (x, x_flag, y, y_flag): (Value, Value, Value, Value)| {
                let anchor = NavTextAnchor::new(int_arg(&x), truthy(&x_flag), int_arg(&y), truthy(&y_flag));
                host(lua).nav_text_anchor.set(Some(anchor));
                Ok(())
            })?,
        )?;

        // --- windows ---
        crate::window::install_apollo(lua, &t)?;

        // --- enums (FUN_140119250) ---
        set_enum(
            lua,
            &t,
            "AddonLoadStatus",
            &[("LoadingError", -1), ("Loading", 0), ("Loaded", 1)],
        )?;
        set_enum(
            lua,
            &t,
            "DragDropCancelReason",
            &[
                ("EscapeKey", 0),
                ("DroppedOnNothing", 1),
                ("ClickedOnNothing", 2),
                ("ClickedOnWorld", 3),
                ("WindowMove", 4),
            ],
        )?;
        set_enum(
            lua,
            &t,
            "DragDropQueryResult",
            &[("PassOn", 0), ("Ignore", 1), ("Accept", 2), ("Invalid", 3)],
        )?;
        Ok(t)
    }
}

/// `SuspendAddon` / `DisableAddon`: the addon named by a string (or a number, as `lua_tolstring` converts it; other
/// values name none), if it has recorded an error, gets `change`, then its windows are destroyed.
fn addon_control(lua: &Lua, name: &Value, change: impl FnOnce(&mut crate::host::AddonRecord)) {
    let name = match name {
        Value::String(s) => s.to_string_lossy(),
        Value::Integer(i) => i.to_string(),
        Value::Number(n) => n.to_string(),
        _ => return,
    };
    let h = host(lua);
    let tables: Vec<Table> = {
        let mut addons = h.addons.borrow_mut();
        let Some(a) = addons.iter_mut().find(|a| a.name == name && !a.errors.is_empty()) else { return };
        change(a);
        a.registrations.iter().map(|r| r.table.clone()).chain(a.links.iter().map(|l| l.table.clone())).collect()
    };
    crate::window::destroy_windows_of(lua, &tables);
}

/// `Apollo.GetAddonInfo` (FUN_14013c8b0): the named addon's info table ([`addon_info_table`]), or nil.
fn addon_info(lua: &Lua, name: &str) -> mlua::Result<Value> {
    let h = host(lua);
    let addons = h.addons.borrow();
    match addons.iter().find(|a| a.name == name) {
        Some(a) => Ok(Value::Table(addon_info_table(lua, &h, a)?)),
        None => Ok(Value::Nil),
    }
}

/// An addon's info table, as FUN_14013bd30 builds it for `Apollo.GetAddonInfo` and the Options screen's
/// `GetAddons` / `GetAddonInfo` (which add `arLoadConditions`). `h` is the host whose records and profile it reads,
/// which for the Options screen is the in-game one.
///
/// - `strName`, `strFolder`, `strAuthor`; `bCarbine` (`+0x108`); `strConfigureButtonText`.
/// - `bLoadOnStart`: the addon's own rule (FUN_140136b00) judged with API version 0, so without the version check:
///   not for `LoadOnStart` No, nor for Default with `NoDefaultLoad`.
/// - `nMemoryUsage`, `nTotalCalls`; `fTotalTime` and `fLongestCall` in seconds; `fCallTimePerSecond`,
///   `fCallTimePerFrame`.
/// - `bRunning`: a number, 1 for a status above Suspended (5), else 0.
/// - `eStatus` (`+0x218`, [`crate::host::AddonRecord::status_code`]); `bIgnoreVersion` (`+0x110`).
/// - `nAPIVersion`: 16 for a Carbine addon, else its toc.xml's (`+0xf8`).
/// - `bHasConfigure`: its first registration passed a configure function and its status is at least 6.
/// - `arErrors`; `strLastModified` (`%d/%d/%d %d:%02d`, month first) and `strLastModifiedSort`; `fLastModified`;
///   `arReplacedAddons`.
///
/// **PROVISIONAL**: the client times stamp its folder (`+0x100`); no file time is kept, so `fLastModified` is 0 and
/// both texts are empty. `fCallTimePerSecond` (FUN_140136e20) is the total time over the session's seconds.
/// `strAuthor` is the client's `"Carbine"` (a wide string among this function's) for a Carbine addon, else its
/// toc.xml's `Author`.
pub(crate) fn addon_info_table(lua: &Lua, h: &Host, a: &crate::host::AddonRecord) -> mlua::Result<Table> {
    use crate::addon::{default_load, LoadContext, LoadFacts};
    let p = h.profiler.borrow();
    let stats = p.addon(&a.name).cloned().unwrap_or_default();
    let status = a.status_code();
    let facts = LoadFacts {
        toc: &a.toc,
        carbine: a.carbine,
        load_on_start: a.load_on_start,
        ignore_version: a.ignore_version,
        conditions: &a.conditions,
    };
    let first = a.registrations.first();
    let t = lua.create_table()?;
    t.set("strName", a.name.as_str())?;
    t.set("strFolder", a.folder.rsplit('/').next().unwrap_or(&a.folder))?;
    t.set("strAuthor", if a.carbine { "Carbine" } else { a.author.as_str() })?;
    t.set("bCarbine", a.carbine)?;
    t.set("strConfigureButtonText", first.map_or("", |r| r.configure_text.as_str()))?;
    t.set("bLoadOnStart", default_load(&facts, &LoadContext::default()))?;
    t.set("nMemoryUsage", stats.memory_bytes)?;
    t.set("nTotalCalls", stats.total_calls)?;
    t.set("fTotalTime", stats.total_time.as_secs_f64())?;
    t.set("fLongestCall", stats.longest_call.as_secs_f64())?;
    let elapsed = h.start.elapsed().as_secs_f64();
    t.set("fCallTimePerSecond", if elapsed > 0.0 { stats.total_time.as_secs_f64() / elapsed } else { 0.0 })?;
    t.set("fCallTimePerFrame", stats.call_time_per_frame.as_secs_f64())?;
    t.set("bRunning", i32::from(status > crate::host::addon_status::SUSPENDED))?;
    t.set("eStatus", status)?;
    t.set("fLastModified", 0)?;
    t.set("bIgnoreVersion", a.ignore_version)?;
    t.set("nAPIVersion", if a.carbine { crate::addon::INGAME_API_VERSION } else { a.api_version.unwrap_or(0) })?;
    let configure = first.is_some_and(|r| r.has_configure) && status >= crate::host::addon_status::RUNNING_WITH_ERROR;
    t.set("bHasConfigure", configure)?;
    t.set("arErrors", a.errors.clone())?;
    t.set("strLastModified", "")?;
    t.set("strLastModifiedSort", "")?;
    t.set("arReplacedAddons", a.replaces.clone())?;
    Ok(t)
}

/// The anchor `Apollo.SetNavTextAnchor(nX, bX, nY, bY)` (`FUN_14011be80`) stores on the calling environment's UI
/// context (`+0xb80..+0xbd0`, the context whose Lua state is the caller's; one per [`crate::LuaRuntime`] here): the
/// points all 0.0 (`DAT_140a1eb08`), the offsets `{ left = nX, top = nY, right = nX, bottom = nY }`, and the flags
/// [`NavTextAnchor::X_FLAG`] for a truthy `bX` and [`NavTextAnchor::Y_FLAG`] for a truthy `bY`.
///
/// `NavText` tooltips are placed at it (`FUN_1400e7df0`, `openstar_ui::tooltip`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct NavTextAnchor {
    /// Left, top, right, bottom points.
    pub points: [f32; 4],
    /// Left, top, right, bottom offsets.
    pub offsets: [i32; 4],
    pub flags: u32,
}

impl NavTextAnchor {
    /// Set for a truthy argument 2.
    pub const X_FLAG: u32 = 0x100;
    /// Set for a truthy argument 4.
    pub const Y_FLAG: u32 = 0x200;

    pub fn new(x: i32, x_flag: bool, y: i32, y_flag: bool) -> NavTextAnchor {
        let flags = if x_flag { Self::X_FLAG } else { 0 } | if y_flag { Self::Y_FLAG } else { 0 };
        NavTextAnchor { points: [0.0; 4], offsets: [x, y, x, y], flags }
    }
}

/// A number argument as `FUN_14005ac80` reads it: a number, or a string that converts to one, as an int; anything
/// else is 0.
fn int_arg(v: &Value) -> i32 {
    match v {
        Value::Integer(i) => *i as i32,
        Value::Number(n) => *n as i64 as i32,
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i64 as i32),
        _ => 0,
    }
}

/// Lua truthiness: false only for nil (or none) and false.
fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

/// A string argument as `FUN_140056bb0` reads it: a string, or a number as Lua formats it; "" for anything else or
/// a missing argument.
fn string_arg(lua: &Lua, v: Value) -> String {
    match v {
        Value::String(s) => s.to_string_lossy(),
        Value::Integer(_) | Value::Number(_) => {
            lua.coerce_string(v).ok().flatten().map(|s| s.to_string_lossy()).unwrap_or_default()
        }
        _ => String::new(),
    }
}

/// Create `parent[name] = { key = value, ... }`.
pub(crate) fn set_enum(
    lua: &Lua,
    parent: &Table,
    name: &str,
    values: &[(&str, i64)],
) -> mlua::Result<()> {
    let t = lua.create_table_with_capacity(0, values.len())?;
    for &(k, v) in values {
        t.set(k, v)?;
    }
    parent.set(name, t)
}

/// A boolean argument the client defaults to true: its value if it is a boolean, otherwise true (`FUN_1401335b0`,
/// `FUN_140133810`, `FUN_14011f020`).
fn timer_flag(v: &Value) -> bool {
    match v {
        Value::Boolean(b) => *b,
        _ => true,
    }
}

/// A period in seconds as the timer keeps it: whole milliseconds of the `float` value.
fn timer_period(seconds: f64) -> f64 {
    ((seconds as f32 * 1000.0) as i64 as u32) as f64 / 1000.0
}

/// An `ApolloTimer` userdata. Dropping the last Lua reference stops the timer,
/// like the class's `__gc` (0x140133540).
#[derive(Clone)]
pub struct ApolloTimerHandle(pub Rc<RefCell<ObjectTimer>>);

impl UserData for ApolloTimerHandle {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        // FUN_1401337b0 -> FUN_140133080: schedules the timer from a full period, unless it is already running.
        methods.add_method("Start", |_, this, ()| {
            let mut t = this.0.borrow_mut();
            if !t.running {
                t.running = true;
                t.elapsed = 0.0;
            }
            Ok(())
        });
        // FUN_1401337e0.
        methods.add_method("Stop", |_, this, ()| {
            this.0.borrow_mut().running = false;
            Ok(())
        });
        // FUN_140133810: `Set(period, repeat, catch_up)`. A missing period is 0; a flag that is not a boolean is
        // true. The callback stays; the timer stops and starts again from a full period. PROVISIONAL: the client
        // ignores a call from another addon's Lua state than the timer's, which one shared state cannot tell apart.
        methods.add_method("Set", |_, this, (period, repeat, catch_up): (Option<f64>, Value, Value)| {
            let mut t = this.0.borrow_mut();
            t.period = timer_period(period.unwrap_or(0.0));
            t.repeat = timer_flag(&repeat);
            t.catch_up = timer_flag(&catch_up);
            t.running = true;
            t.elapsed = 0.0;
            Ok(())
        });
        methods.add_meta_method(MetaMethod::Eq, |_, this, other: AnyUserData| {
            Ok(other
                .borrow::<ApolloTimerHandle>()
                .is_ok_and(|o| Rc::ptr_eq(&this.0, &o.0)))
        });
    }
}

/// `ApolloTimer` (eager, registered from 0x140133b36): `Create` and `is`.
pub struct ApolloTimerLib;

impl ApiModule for ApolloTimerLib {
    fn name(&self) -> &'static str {
        "ApolloTimer"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        t.set(
            "Create",
            lua.create_function(
                // FUN_1401335b0: a repeat flag that is not a boolean is true.
                |lua, (period, repeat, function, target): (f64, Value, String, Option<Table>)| {
                    let h = host(lua);
                    // Starts at once (FUN_140132d40): Promise:Delay stops a fresh timer to keep it idle.
                    let timer = Rc::new(RefCell::new(ObjectTimer {
                        period: timer_period(period),
                        repeat: timer_flag(&repeat),
                        catch_up: true,
                        running: true,
                        elapsed: 0.0,
                        function,
                        target,
                        addon: h.current_addon(),
                    }));
                    h.object_timers.borrow_mut().push(Rc::downgrade(&timer));
                    lua.create_userdata(ApolloTimerHandle(timer))
                },
            )?,
        )?;
        t.set(
            "is",
            lua.create_function(|_, v: Value| {
                Ok(matches!(v, Value::UserData(ud) if ud.is::<ApolloTimerHandle>()))
            })?,
        )?;
        Ok(t)
    }
}

/// `FormatNumber`'s text: `%.*lf` with `digits` decimals, then `GetNumberFormatW` in the client's locale with
/// that many decimals and grouping only when `group` is set. **PROVISIONAL**: the client asks Windows for its
/// locale's separators (`DAT_140c7aac0 + 0xc`); these are en-US's: "." decimals, "," every three digits, a
/// leading zero and a leading "-". A value `%lf` cannot print as digits (infinity, NaN) gives "", as
/// `GetNumberFormatW` rejects it.
pub(crate) fn format_number(n: f64, digits: u8, group: bool) -> String {
    if !n.is_finite() {
        return String::new();
    }
    let text = format!("{:.*}", usize::from(digits), n);
    let (sign, body) = match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text.as_str()),
    };
    let (int, frac) = match body.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (body, None),
    };
    let mut out = String::from(sign);
    if group {
        for (i, c) in int.chars().enumerate() {
            if i > 0 && (int.len() - i) % 3 == 0 {
                out.push(',');
            }
            out.push(c);
        }
    } else {
        out.push_str(int);
    }
    if let Some(f) = frac {
        out.push('.');
        out.push_str(f);
    }
    out
}

/// Copies the console variables the attached units read ([`crate::Units::sync_console_variables`]) after a script
/// changed one.
/// `FUN_14011fab0` -> `FUN_1400e2630`: the text of a `LocalizedEnum` name; else, for a key that is a number (as a Lua
/// number is, turned into a string first), the text with that id, empty without one; else `#key#`. An empty key gives
/// an empty text.
///
/// Where no texts are loaded (the tests, no game data) an unknown key is returned as it is.
fn get_string(h: &Host, key: String) -> String {
    if let Some(s) = h.strings.borrow().get(&key) {
        return s.clone();
    }
    let texts = h.texts.borrow();
    let Some(text) = texts.as_ref().filter(|_| !key.is_empty()) else { return key };
    match leading_int(&key) {
        0 => format!("#{key}#"),
        id => u32::try_from(id).ok().and_then(|id| text(id)).unwrap_or_default(),
    }
}

/// C's `_wtoi` (`FUN_1407df510`): the whole number `s` begins with, 0 for none.
fn leading_int(s: &str) -> i32 {
    let s = s.trim_start();
    let digits = s.strip_prefix(['-', '+']).unwrap_or(s);
    let end = digits.find(|c: char| !c.is_ascii_digit()).unwrap_or(digits.len());
    s[..s.len() - digits.len() + end].parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_a_text_id_and_an_unknown_name_is_marked() {
        let rt = crate::LuaRuntime::new().unwrap();
        let h = host(rt.lua());
        h.strings.borrow_mut().insert("Cancel".into(), "Cancel it".into());
        let get = |code: &str| rt.lua().load(format!("return Apollo.GetString({code})")).eval::<String>().unwrap();
        // With no texts there is nothing to look a number up in.
        assert_eq!(get("1"), "1");
        h.texts.replace(Some(Rc::new(|id| (id == 1).then(|| "Cancel".to_string()))));
        assert_eq!(get("'Cancel'"), "Cancel it");
        assert_eq!((get("1"), get("'1'"), get("1.5")), ("Cancel".into(), "Cancel".into(), "Cancel".into()));
        assert_eq!((get("99"), get("-1"), get("''")), (String::new(), String::new(), String::new()));
        assert_eq!((get("'Mail_No'"), get("0")), ("#Mail_No#".into(), "#0#".into()));
    }
}

fn sync_units(lua: &Lua) {
    if let Some(units) = crate::unit::units(lua) {
        units.sync_console_variables(&host(lua).cvars.borrow());
    }
}
