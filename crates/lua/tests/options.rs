//! The Options screen's natives (`openstar_lua::options`) acting on an in-game addon manager, with addons from an
//! in-memory source (no game data needed).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::options::{self, DisplayMode, OptionsLink, OptionsRequest};
use openstar_lua::{AddonEntry, AddonsXml, LoadContext, LuaRuntime, ProfilerConfig};

struct Files(HashMap<String, String>);

impl Files {
    fn source(&self) -> impl Fn(&str) -> Option<Vec<u8>> + '_ {
        |p| self.0.get(p).map(|s| s.as_bytes().to_vec())
    }
}

const ADDON: &str = r#"local T = {}
function T:OnLoad() end
function T:OnConfigure() Configured = (Configured or 0) + 1 end
Apollo.RegisterAddon(T, true, "Configure")"#;

/// An in-game runtime with the stock addons `Bag` and `Map` (Map not loading by default), the user addon `NewBag`
/// (replacing Bag) and the options-screen addon `Opts`, for account `a`, realm `R`, character `C`.
fn ingame() -> LuaRuntime {
    let files = Files(
        [
            ("UI/Bag/toc.xml", r#"<Addon Name="Bag" Version="1"><Script Name="s.lua"/></Addon>"#),
            ("UI/Bag/s.lua", ADDON),
            ("UI/Map/toc.xml", r#"<Addon Name="Map" Version="1" NoDefaultLoad="1"><Script Name="s.lua"/></Addon>"#),
            ("UI/Map/s.lua", ADDON),
            ("UI/Opts/toc.xml", r#"<Addon Name="Opts" Version="1" OptionsScreen="1"></Addon>"#),
            (
                "User/Addons/NewBag/toc.xml",
                r#"<Addon Name="NewBag" APIVersion="16" Version="1"><Script Name="s.lua"/><ReplaceAddon Name="Bag"/></Addon>"#,
            ),
            ("User/Addons/NewBag/s.lua", ADDON),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect(),
    );
    let rt = LuaRuntime::with_profiler(ProfilerConfig::default()).unwrap();
    let ctx = LoadContext {
        account: "a".into(),
        realm: "R".into(),
        character: "C".into(),
        api_version: 16,
        ignore_version_threshold: 0,
    };
    let entry = |folder: &str, carbine| AddonEntry { folder: folder.into(), carbine };
    rt.add_addons(
        &files.source(),
        &[entry("UI/Bag", true), entry("UI/Map", true), entry("UI/Opts", true), entry("User/Addons/NewBag", false)],
        &AddonsXml::default(),
        &ctx,
    );
    rt.load_addons();
    rt
}

/// The Options environment over the same console variables as `game`, linked to it.
fn options_env(game: &LuaRuntime) -> (LuaRuntime, Rc<OptionsLink>) {
    let mut rt = LuaRuntime::with_console_variables(game.console_variables_store()).unwrap();
    let link = OptionsLink::new();
    link.set_display_modes(vec![
        DisplayMode { width: 1280, height: 720, refresh: 60, current: false },
        DisplayMode { width: 1920, height: 1080, refresh: 144, current: true },
    ]);
    options::install(&mut rt, Rc::clone(&link)).unwrap();
    link.set_world(Some(game.addon_manager()));
    (rt, link)
}

fn eval<T: mlua::FromLuaMulti>(rt: &LuaRuntime, code: &str) -> T {
    rt.lua().load(code).eval().unwrap()
}

#[test]
fn get_addons_lists_the_in_game_addons_with_their_load_conditions() {
    let game = ingame();
    let (rt, _) = options_env(&game);
    let names: String = eval(&rt, "local t = {} for _, a in ipairs(GetAddons()) do t[#t + 1] = a.strName end return table.concat(t, ',')");
    // The options-screen addon is left out.
    assert_eq!(names, "Bag,Map,NewBag");
    let info: (i64, i64, i64, i64, bool, i64) = eval(
        &rt,
        "local a = GetAddonInfo('Map') local c = a.arLoadConditions return c[1], c[2], c[3], c[4], a.bLoadOnStart, a.bRunning",
    );
    // Machine: Map does not load by its own rule (NoDefaultLoad); no conditions set at the other levels.
    assert_eq!(info, (0, 2, 2, 2, false, 0));
    let new_bag: (String, i64, i64, bool) =
        eval(&rt, "local a = GetAddonInfo('NewBag') return a.strAuthor, a.nAPIVersion, a.bRunning, a.bCarbine");
    assert_eq!(new_bag, ("[Unknown]".to_owned(), 16, 1, false));
    assert_eq!(eval::<String>(&rt, "return GetAddonInfo('Bag').strAuthor"), "Carbine");
    assert!(eval::<bool>(&rt, "return GetAddonInfo('Nope') == nil"));
}

#[test]
fn will_addon_load_follows_conditions_and_replacements() {
    let game = ingame();
    let (rt, _) = options_env(&game);
    let will = |name: &str| eval::<bool>(&rt, &format!("return WillAddonLoad('{name}')"));
    // NewBag replaces Bag; Map does not load by default.
    assert!(!will("Bag"));
    assert!(!will("Map"));
    assert!(will("NewBag"));
    // The character-level condition decides over the rest.
    rt.eval("t", "SetAddonLoadCondition('NewBag', OptionsScreen.CodeEnumLoadLevel.Character, 0)").unwrap();
    assert!(!will("NewBag"));
    assert!(will("Bag"));
    assert_eq!(eval::<i64>(&rt, "return GetAddonInfo('NewBag').arLoadConditions[4]"), 0);
    // Machine is the addon's own LoadOnStart.
    rt.eval("t", "SetAddonLoadOnStart('Map', true)").unwrap();
    assert!(will("Map"));
    assert_eq!(game.addons().iter().find(|a| a.name == "Map").unwrap().load_on_start, 1);
    // The conditions are written under the level's key.
    let xml = game.addons_xml(16, &AddonsXml::default());
    let new_bag = xml.entries.iter().find(|e| e.folder == "NewBag").unwrap();
    assert_eq!(new_bag.conditions, [("a::R::C".to_owned(), 0)]);
}

#[test]
fn global_ignore_version_sets_the_threshold_cvar() {
    let game = ingame();
    let (rt, _) = options_env(&game);
    assert!(!eval::<bool>(&rt, "return GetGlobalAddonIgnoreVersion()"));
    rt.eval("t", "SetGlobalAddonIgnoreVersion(true)").unwrap();
    assert!(eval::<bool>(&rt, "return GetGlobalAddonIgnoreVersion()"));
    // The store is the game's too.
    assert_eq!(eval::<f64>(&game, "return Apollo.GetConsoleVariable('ui.ignoreAPIVersionMismatchThreshold')"), 16.0);
    rt.eval("t", "SetGlobalAddonIgnoreVersion(false)").unwrap();
    assert!(!eval::<bool>(&rt, "return GetGlobalAddonIgnoreVersion()"));
}

#[test]
fn requests_and_screen_state() {
    let game = ingame();
    let (rt, link) = options_env(&game);
    let who: (String, String, String) =
        eval(&rt, "local t = GetAccountRealmCharacter() return t.strAccount, t.strRealm, t.strCharacter");
    assert_eq!(who, ("a".to_owned(), "R".to_owned(), "C".to_owned()));
    assert!(eval::<bool>(&rt, "return IsInGame() and Is64BitClient() and not IsInCombat() and not DoAddonsHaveErrors()"));

    rt.eval("t", "Apollo.RegisterEventHandler('OpenOptions', 'OnOpen', nil) function OnOpen() Opened = true end").unwrap();
    options::open(&rt, "OpenOptions");
    assert!(link.visible() && eval::<bool>(&rt, "return IsScreenVisible()"));
    rt.eval("t", "CallConfigure('Bag') ReloadUI() ShowStuckUI() RequestCamp()").unwrap();
    assert!(!link.visible());
    assert_eq!(
        link.take_requests(),
        [OptionsRequest::Configure("Bag".into()), OptionsRequest::ReloadUi, OptionsRequest::ShowStuckUi, OptionsRequest::Camp]
    );
    assert!(!game.configure_addon("Bag"), "Bag is replaced, so never registered");
    assert!(game.configure_addon("NewBag"));
    assert_eq!(eval::<i64>(&game, "return Configured"), 1);

    let modes: (i64, String, bool, f64) = eval(
        &rt,
        "local m = EnumerateDisplayModes() return #m, m[2].strDisplay, m[2].bCurrent, m[2].vec.z",
    );
    assert_eq!(modes, (2, "1920x1080@144".to_owned(), true, 144.0));

    // Outside the world, camping quits.
    link.set_world(None);
    rt.eval("t", "RequestCamp()").unwrap();
    assert_eq!(link.take_requests(), [OptionsRequest::Quit]);
    assert!(!eval::<bool>(&rt, "return IsInGame()"));
}

#[test]
fn reset_to_default_addons_turns_user_addons_off_and_reloads() {
    let game = ingame();
    let (rt, link) = options_env(&game);
    link.set_reset_user_addons(|| true);
    assert!(eval::<bool>(&rt, "return ResetToDefaultAddons()"));
    assert_eq!(link.take_requests(), [OptionsRequest::ReloadUi]);
    let xml = game.addons_xml(16, &AddonsXml::default());
    let cond = |f: &str| xml.entries.iter().find(|e| e.folder == f).unwrap().conditions.clone();
    assert_eq!(cond("NewBag"), [("a::R::C".to_owned(), 0)]);
    // Default conditions are not written.
    assert!(cond("Bag").is_empty());
    assert!(eval::<bool>(&rt, "return WillAddonLoad('Bag')"));
}

#[test]
fn invoke_options_screen_queues_an_open() {
    let game = ingame();
    let (_rt, link) = options_env(&game);
    options::install_invoke(game.lua(), Rc::clone(&link)).unwrap();
    game.eval("t", "InvokeOptionsScreen()").unwrap();
    assert!(link.take_open());
    assert!(!link.take_open());
}
