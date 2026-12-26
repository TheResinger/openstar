//! Addon lifecycle, events and timers, driven through whole addons loaded
//! from an in-memory source (no game data needed).

use std::collections::HashMap;

use openstar_lua::{AddonStatus, LuaRuntime, PreGameLib, ProfilerConfig};

struct Files(HashMap<String, String>);

impl Files {
    fn new(files: &[(&str, &str)]) -> Self {
        Self(
            files
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        )
    }
    fn source(&self) -> impl Fn(&str) -> Option<Vec<u8>> + '_ {
        |p| self.0.get(p).map(|s| s.as_bytes().to_vec())
    }
}

fn toc(name: &str, scripts: &[&str]) -> String {
    let s: String = scripts
        .iter()
        .map(|s| format!("<Script Name=\"{s}\"/>"))
        .collect();
    format!("<Addon Name=\"{name}\" Version=\"1\">{s}</Addon>")
}

fn runtime() -> LuaRuntime {
    let mut rt = LuaRuntime::with_profiler(ProfilerConfig::default()).unwrap();
    rt.register(PreGameLib::default()).unwrap();
    rt
}

fn global<T: mlua::FromLua>(rt: &LuaRuntime, expr: &str) -> T {
    rt.lua().load(format!("return {expr}")).eval().unwrap()
}

/// The shape of a real addon: a table with `new`/`Init`, RegisterAddon in
/// Init, handlers registered in OnLoad.
const ADDON: &str = r#"
local Addon = {}
function Addon:new(o) o = o or {} setmetatable(o, self) self.__index = self return o end
function Addon:Init() Apollo.RegisterAddon(self, false, "", DEPS) end
function Addon:OnLoad()
    Log[#Log + 1] = NAME .. ":OnLoad"
    Apollo.RegisterEventHandler("Ping", "OnPing", self)
end
function Addon:OnPing(a, b) Log[#Log + 1] = NAME .. ":Ping:" .. tostring(a) .. ":" .. tostring(b) return true end
Addon:new():Init()
"#;

fn addon_src(name: &str, deps: &str) -> String {
    format!("local NAME, DEPS = {name:?}, {deps}\n{ADDON}")
}

#[test]
fn util_style_addon_loads_and_receives_events() {
    let files = Files::new(&[
        ("UI/A/toc.xml", &toc("A", &["a1.lua", "a2.lua"])),
        ("UI/A/a1.lua", "Log = {}\n"),
        ("UI/A/a2.lua", &addon_src("A", "nil")),
    ]);
    let rt = runtime();
    let id = rt.add_addon(&files.source(), "UI\\A").unwrap();
    assert_eq!(rt.addons()[id].status, AddonStatus::Registered);
    rt.load_addons();
    assert_eq!(rt.addons()[id].status, AddonStatus::Running);

    let results = rt.fire_event("Ping", (1, "x")).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(
        results[0].iter().next().and_then(|v| v.as_boolean()),
        Some(true)
    );
    assert_eq!(
        global::<String>(&rt, "table.concat(Log, ',')"),
        "A:OnLoad,A:Ping:1:x"
    );

    // Time spent in OnLoad and the handler is attributed to the addon.
    let p = rt.profiler();
    let stats = p.addon("A").unwrap();
    assert_eq!(stats.total_calls, 4, "2 scripts + OnLoad + Ping");
}

#[test]
fn dependencies_order_onload_and_report_missing() {
    let files = Files::new(&[
        ("UI/B/toc.xml", &toc("B", &["b.lua"])),
        (
            "UI/B/b.lua",
            &format!("Log = Log or {{}}\n{}", addon_src("B", "{'A'}")),
        ),
        ("UI/A/toc.xml", &toc("A", &["a.lua"])),
        (
            "UI/A/a.lua",
            &format!("Log = Log or {{}}\n{}", addon_src("A", "nil")),
        ),
        ("UI/C/toc.xml", &toc("C", &["c.lua"])),
        (
            "UI/C/c.lua",
            r#"local C = {}
               function C:OnLoad() Log[#Log + 1] = "C:OnLoad" end
               function C:OnDependencyError(dep) Log[#Log + 1] = "C:missing:" .. dep end
               Apollo.RegisterAddon(C, false, "", { "Nope" })"#,
        ),
    ]);
    let rt = runtime();
    let b = rt.add_addon(&files.source(), "UI/B").unwrap();
    rt.add_addon(&files.source(), "UI/A").unwrap();
    let c = rt.add_addon(&files.source(), "UI/C").unwrap();
    rt.load_addons();

    assert_eq!(
        global::<String>(&rt, "table.concat(Log, ',')"),
        "A:OnLoad,B:OnLoad,C:missing:Nope"
    );
    let addons = rt.addons();
    assert_eq!(addons[b].status, AddonStatus::Running);
    assert_eq!(addons[c].status, AddonStatus::DependencyError);
    assert!(
        addons[c].errors.iter().any(|e| e == "Error in Nope: Package not found"),
        "{:?}",
        addons[c].errors
    );
}

#[test]
fn on_dependency_error_returning_true_loads_the_addon() {
    // Nameplates names "Tooltips" but the addon is "ToolTips"; its
    // OnDependencyError returns true and it loads anyway (FUN_1401852b0).
    let files = Files::new(&[
        ("UI/T/toc.xml", &toc("ToolTips", &["t.lua"])),
        (
            "UI/T/t.lua",
            r#"Log = Log or {}
               local T = {}
               function T:OnLoad() Log[#Log + 1] = "T:OnLoad" end
               Apollo.RegisterAddon(T)"#,
        ),
        ("UI/N/toc.xml", &toc("N", &["n.lua"])),
        (
            "UI/N/n.lua",
            r#"Log = Log or {}
               local N = {}
               function N:OnLoad() Log[#Log + 1] = "N:OnLoad" end
               function N:OnDependencyError(dep, err)
                   Log[#Log + 1] = "N:" .. dep .. ":" .. err
                   return true
               end
               Apollo.RegisterAddon(N, false, "", { "Tooltips", "ToolTips" })"#,
        ),
    ]);
    let rt = runtime();
    rt.add_addon(&files.source(), "UI/T").unwrap();
    let n = rt.add_addon(&files.source(), "UI/N").unwrap();
    rt.load_addons();

    assert_eq!(
        global::<String>(&rt, "table.concat(Log, ',')"),
        "T:OnLoad,N:Tooltips:Package not found,N:OnLoad"
    );
    assert_eq!(rt.addons()[n].status, AddonStatus::Running);
}

#[test]
fn script_error_stops_addon_and_is_recorded() {
    let files = Files::new(&[
        ("UI/E/toc.xml", &toc("E", &["bad.lua", "never.lua"])),
        ("UI/E/bad.lua", "error('broken')"),
        ("UI/E/never.lua", "Ran = true"),
    ]);
    let rt = runtime();
    let id = rt.add_addon(&files.source(), "UI/E").unwrap();
    let rec = &rt.addons()[id];
    assert_eq!(rec.status, AddonStatus::ScriptError);
    assert!(rec.errors[0].contains("broken"), "{:?}", rec.errors);
    assert!(global::<bool>(&rt, "Ran == nil"));
    // Missing toc is a hard error.
    assert!(rt.add_addon(&files.source(), "UI/Missing").is_err());
}

#[test]
fn get_addon_returns_the_first_registered_table() {
    let files = Files::new(&[
        ("UI/A/toc.xml", &toc("A", &["a.lua"])),
        (
            "UI/A/a.lua",
            r#"First = { n = 1 } Second = { n = 2 }
               Apollo.RegisterAddon(First)
               Apollo.RegisterAddon(Second)"#,
        ),
        ("UI/B/toc.xml", &toc("B", &["b.lua"])),
        ("UI/B/b.lua", "Loaded = true"),
    ]);
    let rt = runtime();
    rt.add_addon(&files.source(), "UI/A").unwrap();
    rt.add_addon(&files.source(), "UI/B").unwrap();
    rt.load_addons();
    assert!(global::<bool>(&rt, "Apollo.GetAddon('A') == First"));
    // Case-sensitive, and nil for an addon that registered nothing or does not exist.
    assert!(global::<bool>(&rt, "Apollo.GetAddon('a') == nil"));
    assert!(global::<bool>(&rt, "Apollo.GetAddon('B') == nil"));
    assert!(global::<bool>(&rt, "Apollo.GetAddon('Nope') == nil and Apollo.GetAddon() == nil"));
}

#[test]
fn handler_errors_are_contained_and_listed_by_get_addon_info() {
    let files = Files::new(&[
        ("UI/A/toc.xml", &toc("A", &["a.lua"])),
        (
            "UI/A/a.lua",
            r#"local A = {}
               function A:OnLoad()
                   Apollo.RegisterEventHandler("Ping", "OnPing", self)
                   -- No such method and no such global: skipped without an error (FUN_1400f3040).
                   Apollo.RegisterEventHandler("Ping", "Missing", self)
                   -- A field that is not a function is still called, which fails.
                   Apollo.RegisterEventHandler("Ping", "NotAFunction", self)
               end
               A.NotAFunction = 5
               function A:OnPing() error("handler failed") end
               Apollo.RegisterAddon(A)
               Calls = 0
               function GlobalPing() Calls = Calls + 1 end
               Apollo.RegisterEventHandler("Ping", "GlobalPing")"#,
        ),
    ]);
    let rt = runtime();
    rt.add_addon(&files.source(), "UI/A").unwrap();
    rt.load_addons();
    rt.fire_event("Ping", ()).unwrap();

    assert_eq!(global::<i64>(&rt, "Calls"), 1, "global handler still ran");
    assert_eq!(global::<i64>(&rt, "#Apollo.GetAddonInfo('A').arErrors"), 2);
    assert!(global::<bool>(&rt, "Apollo.GetAddonInfo('A').bRunning"));
    assert!(global::<bool>(
        &rt,
        "Apollo.GetAddonInfo('A').nTotalCalls >= 3"
    ));
    assert!(global::<bool>(&rt, "Apollo.GetAddonInfo('Nope') == nil"));
}

#[test]
fn handlers_of_addons_not_running_are_skipped() {
    let files = Files::new(&[
        ("UI/A/toc.xml", &toc("A", &["a.lua"])),
        (
            "UI/A/a.lua",
            r#"Hits = 0
               local A = {}
               function A:OnPing() Hits = Hits + 1 end
               Apollo.RegisterAddon(A)
               Apollo.RegisterEventHandler("Ping", "OnPing", A)"#,
        ),
    ]);
    let rt = runtime();
    rt.add_addon(&files.source(), "UI/A").unwrap();
    rt.fire_event("Ping", ()).unwrap();
    assert_eq!(global::<i64>(&rt, "Hits"), 0, "before OnLoad");
    rt.load_addons();
    rt.fire_event("Ping", ()).unwrap();
    assert_eq!(global::<i64>(&rt, "Hits"), 1);

    rt.lua()
        .load(r#"Apollo.RemoveEventHandler("Ping", nil)"#)
        .exec()
        .unwrap();
    rt.fire_event("Ping", ()).unwrap();
    assert_eq!(
        global::<i64>(&rt, "Hits"),
        2,
        "removing global handlers keeps table ones"
    );
}

#[test]
fn generic_events_carry_lua_values_between_addons() {
    let files = Files::new(&[
        ("UI/A/toc.xml", &toc("A", &["a.lua"])),
        (
            "UI/A/a.lua",
            r#"local A = {}
               function A:OnLoad() Apollo.RegisterEventHandler("SelectCharacter", "OnSelect", self) end
               function A:OnSelect(t, n) Got = t.name .. n end
               Apollo.RegisterAddon(A)"#,
        ),
        ("UI/B/toc.xml", &toc("B", &["b.lua"])),
        (
            "UI/B/b.lua",
            r#"local B = {}
               function B:OnLoad() Apollo.RegisterEventHandler("Go", "OnGo", self) end
               function B:OnGo() PreGameLib.Event_FireGenericEvent("SelectCharacter", { name = "Ana" }, 3) end
               Apollo.RegisterAddon(B)"#,
        ),
    ]);
    let rt = runtime();
    rt.add_addon(&files.source(), "UI/A").unwrap();
    rt.add_addon(&files.source(), "UI/B").unwrap();
    rt.load_addons();
    rt.fire_event("Go", ()).unwrap();
    assert_eq!(global::<String>(&rt, "Got"), "Ana3");
    let p = rt.profiler();
    assert_eq!(
        p.addon("A").unwrap().total_calls,
        3,
        "script + OnLoad + OnSelect"
    );
    assert_eq!(p.depth(), 0);
}

#[test]
fn named_and_object_timers() {
    let files = Files::new(&[
        ("UI/T/toc.xml", &toc("T", &["t.lua"])),
        (
            "UI/T/t.lua",
            r#"Ticks, Once, Obj = 0, 0, 0
               local T = {}
               function T:OnLoad()
                   Apollo.RegisterTimerHandler("Tick", "OnTick", self)
                   Apollo.CreateTimer("Tick", 1.0, true)
                   Apollo.RegisterTimerHandler("Idle", "OnOnce", self)
                   Apollo.CreateTimer("Idle", 0.5, false)
                   Apollo.StopTimer("Idle")
                   self.timer = ApolloTimer.Create(2.0, false, "OnObj", self)
               end
               function T:OnTick() Ticks = Ticks + 1 end
               function T:OnOnce() Once = Once + 1 end
               function T:OnObj() Obj = Obj + 1 end
               Apollo.RegisterAddon(T)"#,
        ),
    ]);
    let rt = runtime();
    rt.add_addon(&files.source(), "UI/T").unwrap();
    rt.load_addons();
    for _ in 0..10 {
        rt.update(0.25); // 2.5 s
    }
    assert_eq!(global::<i64>(&rt, "Ticks"), 2);
    assert_eq!(
        global::<i64>(&rt, "Once"),
        0,
        "stopped right after creation"
    );
    assert_eq!(global::<i64>(&rt, "Obj"), 1, "one-shot fires once");

    rt.lua()
        .load(r#"Apollo.StartTimer("Idle")"#)
        .exec()
        .unwrap();
    rt.update(0.5);
    rt.update(0.5);
    assert_eq!(global::<i64>(&rt, "Once"), 1);
    assert!(global::<bool>(
        &rt,
        "ApolloTimer.is(TimerProbe or ApolloTimer.Create(1, false, 'x', {}))"
    ));
}

#[test]
fn util_promise_delay_pattern_works() {
    // Promise:Delay (UI/Util/Promise.lua) creates a timer, stops it, and
    // starts it later from a callback.
    let rt = runtime();
    rt.lua()
        .load(
            r#"Fired = false
               local owner = {}
               local timer = ApolloTimer.Create(1.0, false, "Cb", owner)
               timer:Stop()
               owner.Cb = function(self) Fired = true end
               Later = function() timer:Start() end"#,
        )
        .exec()
        .unwrap();
    rt.update(2.0);
    assert!(!global::<bool>(&rt, "Fired"));
    rt.lua().load("Later()").exec().unwrap();
    rt.update(1.0);
    assert!(global::<bool>(&rt, "Fired"));
}

#[test]
fn apollo_timer_set_and_catch_up() {
    // CastBar's `timer:Set(0.033, true, false)`: the third argument is the catch-up flag (FUN_140133810).
    let rt = runtime();
    rt.lua()
        .load(
            r#"N, M, S = 0, 0, 0
               local a = { Cb = function() N = N + 1 end }
               local b = { Cb = function() M = M + 1 end }
               local c = { Cb = function() S = S + 1 end }
               A = ApolloTimer.Create(1.0, true, "Cb", a)
               B = ApolloTimer.Create(1.0, true, "Cb", b)
               B:Set(1.0, true, false)
               -- A non-boolean flag is true; Set keeps the callback.
               C = ApolloTimer.Create(5.0, false, "Cb", c)
               C:Set(1.0, nil, "OnMaximumReached")"#,
        )
        .exec()
        .unwrap();
    // 3.5 periods in one frame: with catch-up 3 calls, without 1.
    rt.update(3.5);
    assert_eq!(global::<i64>(&rt, "N"), 3);
    assert_eq!(global::<i64>(&rt, "M"), 1);
    assert_eq!(global::<i64>(&rt, "S"), 3);
    // A keeps the half period, B starts afresh.
    rt.update(0.6);
    assert_eq!(global::<i64>(&rt, "N"), 4);
    assert_eq!(global::<i64>(&rt, "M"), 1);
    // Start on a running timer does not reset it (FUN_140133080).
    rt.lua().load("B:Start()").exec().unwrap();
    rt.update(0.5);
    assert_eq!(global::<i64>(&rt, "M"), 2);
}

#[test]
fn global_anchors() {
    let rt = runtime();
    rt.lua()
        .load(
            r#"Apollo.SetGlobalAnchor("CastingBarBottom", 0.0, -120.7, true)
               Apollo.SetGlobalAnchor("CastingBarBottom", 1.0, -90, false)
               Apollo.SetGlobalAnchor("CenterTextBottom", 0.5, -40)
               Apollo.SetGlobalAnchor("CenterTextBottom", 0.0, -60)
               Apollo.SetGlobalAnchor("", 0, 0, true)"#,
        )
        .exec()
        .unwrap();
    // A false flag leaves an existing anchor alone; a missing one counts as true.
    assert_eq!(rt.global_anchor("CastingBarBottom"), Some((0.0, -120)));
    assert_eq!(rt.global_anchor("CenterTextBottom"), Some((0.0, -60)));
    assert_eq!(rt.global_anchor(""), None);
}

/// `Apollo.SetNavTextAnchor` (`FUN_14011be80`): zero points, `{x, y, x, y}` offsets, flag 0x100 / 0x200 for the
/// truthy flags; numeric strings convert and anything else is 0.
#[test]
fn nav_text_anchor() {
    use openstar_lua::NavTextAnchor;
    let rt = runtime();
    assert_eq!(rt.nav_text_anchor(), None);
    rt.lua().load("Apollo.SetNavTextAnchor(12.7, true, -30, nil)").exec().unwrap();
    assert_eq!(
        rt.nav_text_anchor(),
        Some(NavTextAnchor { points: [0.0; 4], offsets: [12, -30, 12, -30], flags: 0x100 })
    );
    rt.lua().load("Apollo.SetNavTextAnchor('7', false, {}, 0)").exec().unwrap();
    assert_eq!(rt.nav_text_anchor(), Some(NavTextAnchor { points: [0.0; 4], offsets: [7, 0, 7, 0], flags: 0x200 }));
}

#[test]
fn strings_cvars_and_keys() {
    let rt = runtime();
    rt.set_strings([("CRB_Yes".to_string(), "Yes".to_string())]);
    rt.set_console_variable("ui.enableAddonProfiling", openstar_lua::CVar::Bool(true));
    rt.set_key_mods(openstar_lua::KeyMods {
        shift: true,
        ..Default::default()
    });
    assert_eq!(global::<String>(&rt, "Apollo.GetString('CRB_Yes')"), "Yes");
    assert!(global::<bool>(
        &rt,
        "Apollo.GetConsoleVariable('ui.enableAddonProfiling')"
    ));
    assert!(global::<bool>(
        &rt,
        "Apollo.IsShiftKeyDown() and not Apollo.IsAltKeyDown()"
    ));
    assert_eq!(global::<i64>(&rt, "Apollo.StringLength('héllo')"), 5);
    assert_eq!(
        global::<String>(&rt, "Apollo.StringToLower('ÉCLAIR')"),
        "éclair"
    );
    assert_eq!(global::<i64>(&rt, "PreGameLib.CodeEnumRace.Mordesh"), 16);
    assert!(global::<bool>(
        &rt,
        "require('Apollo') == Apollo and require('PreGameLib') == PreGameLib"
    ));
}

#[test]
fn apollo_color_forms() {
    let rt = runtime();
    assert!(global::<bool>(
        &rt,
        "ApolloColor.new('ItemQuality_Good'):IsLinked()"
    ));
    assert_eq!(
        global::<String>(&rt, "ApolloColor.new('ItemQuality_Good'):GetColorString()"),
        "ItemQuality_Good"
    );
    assert!(global::<bool>(
        &rt,
        "not ApolloColor.new('80FF0000'):IsLinked()"
    ));
    assert!(global::<bool>(
        &rt,
        "ApolloColor.new('FFFF0000'):ToTable().r == 1"
    ));
    assert_eq!(
        global::<String>(&rt, "ApolloColor.new(nil):GetColorString()"),
        "FF000000",
        "no colour is black, not an error"
    );
    assert_eq!(
        global::<String>(&rt, "ApolloColor.new(1, 0, 0, 1):GetColorString()"),
        "FFFF0000"
    );
    assert!(global::<bool>(
        &rt,
        "ApolloColor.new(1, 0, 0) == ApolloColor.new('FFFF0000')"
    ));
    assert!(global::<bool>(
        &rt,
        "ApolloColor.new({ r = 0, g = 1, b = 0 }):IsSameColorAs(ApolloColor.new('FF00FF00'))"
    ));
    assert!(global::<bool>(
        &rt,
        "ApolloColor.is(ApolloColor.new('x')) and not ApolloColor.is({})"
    ));
}

#[test]
fn window_class_globals_carry_their_enums() {
    let rt = runtime();
    assert!(global::<bool>(&rt, "ZoneMapWindow.CodeEnumDisplayMode.SuperPanning == 1"));
    assert!(global::<bool>(&rt, "ZoneMapWindow.CodeEnumDisplayMode.SolarSystem == 6"));
    assert!(global::<bool>(&rt, "MatrixWindow.CodeEnumPrimalMatrixRewardType.AbilityUnlock == 4"));
    assert!(global::<bool>(&rt, "MatrixWindow.CodeEnumPrimalMatrixNodeVisualType.Mixed == 4"));
    assert!(global::<bool>(&rt, "MatrixWindow.CodeEnumPrimalMatrixNodeState.Completed == 3"));
}

#[test]
fn no_frame_and_no_timer_while_a_world_loads() {
    let files = Files::new(&[
        ("UI/A/toc.xml", &toc("A", &["a.lua"])),
        (
            "UI/A/a.lua",
            r#"Frames, Ticks = 0, 0
               local A = {}
               function A:OnLoad()
                   Apollo.RegisterEventHandler("NextFrame", "OnNextFrame", self)
                   self.timer = ApolloTimer.Create(0.5, true, "OnTick", self)
               end
               function A:OnNextFrame() Frames = Frames + 1 end
               function A:OnTick() Ticks = Ticks + 1 end
               Apollo.RegisterAddon(A)"#,
        ),
    ]);
    let units = std::rc::Rc::new(openstar_lua::Units::new(openstar_lua::openstar_rules::Formulas::from_rows([])));
    let mut rt = runtime();
    rt.attach_units(std::rc::Rc::clone(&units));
    units.change_world(51);
    rt.add_addon(&files.source(), "UI/A").unwrap();
    rt.load_addons();
    let counts = || (global::<i64>(&rt, "Frames"), global::<i64>(&rt, "Ticks"));
    // The first world's loading: the addons get the one frame of no length that follows their load.
    rt.update(1.0);
    rt.update(1.0);
    assert_eq!(counts(), (1, 0));
    units.entered_world();
    rt.update(0.5);
    assert_eq!(counts(), (2, 1));
    // A teleport: nothing from 0x00AD to 0x0061, and the time in between is not made up for.
    units.change_world(870);
    rt.update(1.0);
    rt.update(1.0);
    assert_eq!(counts(), (2, 1));
    units.entered_world();
    rt.update(0.1);
    assert_eq!(counts(), (3, 1));
}

#[test]
fn update_fires_next_frame_and_every_fourth_frame_count() {
    let files = Files::new(&[
        ("UI/A/toc.xml", &toc("A", &["a.lua"])),
        (
            "UI/A/a.lua",
            r#"Frames, Counts = 0, {}
               local A = {}
               function A:OnLoad()
                   Apollo.RegisterEventHandler("NextFrame", "OnNextFrame", self)
                   Apollo.RegisterEventHandler("FrameCount", "OnFrameCount", self)
               end
               function A:OnNextFrame(...) Frames = Frames + 1 + select('#', ...) * 100 end
               function A:OnFrameCount(n) Counts[#Counts + 1] = n end
               Apollo.RegisterAddon(A)"#,
        ),
    ]);
    let rt = runtime();
    rt.add_addon(&files.source(), "UI/A").unwrap();
    rt.load_addons();
    for _ in 0..9 {
        rt.update(0.016);
    }
    assert_eq!(global::<i64>(&rt, "Frames"), 9, "once a frame, with no arguments");
    assert_eq!(global::<String>(&rt, "table.concat(Counts, ',')"), "4,8");
}

/// `OnSave(self, eLevel)` per registration and level, written as `<toc name>_<index>`; `OnRestore(self, eLevel,
/// tData)` gets it back after `OnLoad`.
#[test]
fn saved_data_round_trips_through_on_save_and_on_restore() {
    use openstar_lua::SaveLevel;
    const SAVER: &str = r#"
Log = Log or {}
local A = {}
function A:OnLoad() Log[#Log + 1] = "OnLoad" end
function A:OnSave(eLevel)
    if eLevel ~= GameLib.CodeEnumAddonSaveLevel.Character then return nil end
    return { nCount = 3, strName = "x", tPos = { 0.5, -2 }, bOn = true, fn = print }
end
function A:OnRestore(eLevel, tData)
    Log[#Log + 1] = "OnRestore:" .. eLevel .. ":" .. tData.nCount .. ":" .. tData.tPos[1] .. ":" .. tostring(tData.bOn)
end
Apollo.RegisterAddon(A)
-- A second registration in the same addon saves under index 1.
local B = {}
function B:OnSave(eLevel) return { n = eLevel } end
Apollo.RegisterAddon(B)
"#;
    let files = Files::new(&[("UI/S/toc.xml", &toc("Saver", &["s.lua"])), ("UI/S/s.lua", SAVER)]);
    let rt = runtime();
    rt.lua()
        .load("GameLib = { CodeEnumAddonSaveLevel = { General = 1, Account = 2, Realm = 3, Character = 4 } }")
        .exec()
        .unwrap();
    rt.add_addon(&files.source(), "UI/S").unwrap();
    rt.load_addons();

    let saved = rt.save_addon_data(&[SaveLevel::General, SaveLevel::Character]);
    let names: Vec<String> = saved.iter().map(|f| openstar_lua::saved_data::file_name(&f.stem, f.level)).collect();
    assert_eq!(names, ["Saver_0_Char.xml", "Saver_1_Gen.xml", "Saver_1_Char.xml"]);
    assert!(!saved[0].xml.contains("K=\"fn\""));

    let char_file = saved[0].xml.clone();
    rt.restore_addon_data(&|stem, level| (stem == "Saver_0" && level == SaveLevel::Character).then(|| char_file.clone()));
    let log: Vec<String> = global(&rt, "Log");
    assert_eq!(log, ["OnLoad", "OnRestore:4:3:0.5:true"]);
}

fn logger(name: &str, deps: &str) -> String {
    format!(
        r#"Log = Log or {{}}
           local T = {{}}
           function T:OnLoad() Log[#Log + 1] = "{name}" end
           Apollo.RegisterAddon(T, false, "", {deps})"#
    )
}

#[test]
fn onload_walks_names_and_loads_dependents_depth_first() {
    // Scripts run in folder order; OnLoad goes by name (FUN_140139ae0's node map), and an addon that loads
    // loads the dependents it was waiting for right away (FUN_140185040).
    let files = Files::new(&[
        ("UI/1/toc.xml", &toc("Zed", &["s.lua"])),
        ("UI/1/s.lua", &logger("Zed", "{ 'Base' }")),
        ("UI/2/toc.xml", &toc("Mid", &["s.lua"])),
        ("UI/2/s.lua", &logger("Mid", "nil")),
        ("UI/3/toc.xml", &toc("Base", &["s.lua"])),
        ("UI/3/s.lua", &logger("Base", "nil")),
        ("UI/4/toc.xml", &toc("Alpha", &["s.lua"])),
        ("UI/4/s.lua", "Log = Log or {} Apollo.RegisterEventHandler('ModuleLoaded', 'OnModuleLoaded', nil)\nfunction OnModuleLoaded() Log[#Log + 1] = 'ModuleLoaded' end\n"),
    ]);
    let rt = runtime();
    for f in ["UI/1", "UI/2", "UI/3", "UI/4"] {
        rt.add_addon(&files.source(), f).unwrap();
    }
    rt.load_addons();
    // ModuleLoaded fires before any OnLoad, while every addon is only Loaded, so none of their handlers run.
    assert_eq!(global::<String>(&rt, "table.concat(Log, ',')"), "Base,Zed,Mid");
}

#[test]
fn add_addons_applies_settings_and_replacements() {
    use openstar_lua::{AddonEntry, AddonsXml, LoadContext};
    let current = r#"<Addon Name="NewBag" APIVersion="16" Version="1"><Script Name="s.lua"/><ReplaceAddon Name="Bag"/></Addon>"#;
    let files = Files::new(&[
        ("UI/Bag/toc.xml", &toc("Bag", &["s.lua"])),
        ("UI/Bag/s.lua", &logger("Bag", "nil")),
        ("UI/Off/toc.xml", &toc("Off", &["s.lua"])),
        ("UI/Off/s.lua", &logger("Off", "nil")),
        ("User/Addons/NewBag/toc.xml", current),
        ("User/Addons/NewBag/s.lua", &logger("NewBag", "nil")),
        // No APIVersion: out of date for a user addon.
        ("User/Addons/Old/toc.xml", &toc("Old", &["s.lua"])),
        ("User/Addons/Old/s.lua", &logger("Old", "nil")),
    ]);
    let xml = AddonsXml::parse(
        r#"<Addons APIVersion="16"><Addon Folder="Off" Carbine="1" LoadOnStart="0"/></Addons>"#,
    )
    .unwrap();
    let ctx = LoadContext { api_version: 16, ..Default::default() };
    let entry = |folder: &str, carbine| AddonEntry { folder: folder.into(), carbine };
    let rt = runtime();
    let ids = rt.add_addons(
        &files.source(),
        &[entry("UI/Bag", true), entry("UI/Off", true), entry("User/Addons/NewBag", false), entry("User/Addons/Old", false)],
        &xml,
        &ctx,
    );
    rt.load_addons();
    assert_eq!(global::<String>(&rt, "table.concat(Log, ',')"), "NewBag");
    let addons = rt.addons();
    let status: Vec<_> = ids.iter().map(|&i| (addons[i].name.as_str(), addons[i].status, addons[i].carbine)).collect();
    assert_eq!(
        status,
        [
            ("Bag", AddonStatus::NotLoaded, true),
            ("Off", AddonStatus::NotLoaded, true),
            ("NewBag", AddonStatus::Running, false),
            ("Old", AddonStatus::NotLoaded, false),
        ]
    );
    assert_eq!(addons[ids[1]].load_on_start, 0);
    // GetAddonInfo carries the client's status codes.
    let codes: (i64, i64, bool) = rt
        .lua()
        .load("return Apollo.GetAddonInfo('Bag').eStatus, Apollo.GetAddonInfo('NewBag').eStatus, Apollo.GetAddonInfo('Bag').bCarbine")
        .eval()
        .unwrap();
    assert_eq!(codes, (2, 8, true));
}

#[test]
fn addons_xml_keeps_the_files_order_and_drops_default_conditions() {
    use openstar_lua::{AddonEntry, AddonsXml, LoadContext};
    let files = Files::new(&[
        ("UI/Bag/toc.xml", &toc("Bag", &[])),
        ("UI/Map/toc.xml", &toc("Map", &[])),
        ("User/Addons/Mine/toc.xml", &toc("Mine", &[])),
    ]);
    let old = AddonsXml::parse(
        r#"<Addons APIVersion="16">
    <Addon Folder="Gone" Carbine="0"/>
    <Addon Folder="Mine" SubLoc="s" Carbine="0" LoadOnStart="0">
        <LoadCondition Condition="z" LoadOnStart="1"/>
        <LoadCondition Condition="y" LoadOnStart="2"/>
        <LoadCondition Condition="x" LoadOnStart="0"/>
    </Addon>
</Addons>"#,
    )
    .unwrap();
    let entry = |folder: &str, carbine| AddonEntry { folder: folder.into(), carbine };
    let rt = runtime();
    rt.add_addons(
        &files.source(),
        &[entry("UI/Bag", true), entry("UI/Map", true), entry("User/Addons/Mine", false)],
        &old,
        &LoadContext { api_version: 16, ..Default::default() },
    );
    let xml = rt.addons_xml(16, &old);
    let names: Vec<_> = xml.entries.iter().map(|e| e.folder.as_str()).collect();
    // The file's own entries first (an addon no longer found is dropped), then the rest in record order.
    assert_eq!(names, ["Mine", "Bag", "Map"]);
    let mine = &xml.entries[0];
    assert_eq!((mine.sub_loc.as_str(), mine.carbine, mine.load_on_start), ("s", false, 0));
    assert_eq!(mine.conditions, [("x".to_string(), 0), ("z".to_string(), 1)]);
    assert!(xml.entries[1].carbine && xml.entries[1].load_on_start == 2);
}

#[test]
fn request_reload_ui_raises_the_hosts_flag_once() {
    let rt = runtime();
    openstar_lua::ingame::install_ingame_globals(rt.lua()).unwrap();
    assert!(!rt.take_reload_request());
    rt.eval("t", "RequestReloadUI()").unwrap();
    assert!(rt.take_reload_request());
    assert!(!rt.take_reload_request());
}
