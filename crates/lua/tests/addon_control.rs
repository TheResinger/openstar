//! `Apollo.SuspendAddon` (FUN_14013ba70), `Apollo.DisableAddon` (FUN_14013bbb0), `Apollo.GetMetaKeysDown`
//! (FUN_14011de30) and `Apollo.DPF` (FUN_14011e190).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_ui::{UiEvent, UiFiles, UiResources, WindowTree};
use openstar_lua::{AddonStatus, KeyMods, LuaRuntime, PreGameLib, ProfilerConfig};

struct Files;

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        path.eq_ignore_ascii_case("UI/Bag/Bag.xml").then(|| FORMS.as_bytes().to_vec())
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

const FORMS: &str = r#"<Forms><Form Class="Window" Name="Main">
    <Event Name="WindowMove" Function="OnMissing"/><Event Name="WindowSizeChanged" Function="OnBad"/>
</Form></Forms>"#;
const TOC: &str = r#"<Addon Name="Bag" Version="1"><Script Name="bag.lua"/></Addon>"#;
const SCRIPT: &str = r#"
Bag = {}
function Bag:OnLoad()
    Apollo.RegisterEventHandler("Ping", "OnPing", self)
    Apollo.RegisterEventHandler("Boom", "OnBoom", self)
    local xml = XmlDoc.CreateFromFile("UI/Bag/Bag.xml")
    self.wnd = Apollo.LoadForm(xml, "Main", nil, self)
    self.other = Apollo.LoadForm(xml, "Main", nil, {})
end
function Bag:OnPing() Pings = (Pings or 0) + 1 end
function Bag:OnBoom() error("boom") end
Bag.OnBad = 5
Apollo.RegisterAddon(Bag)
"#;

fn runtime() -> (LuaRuntime, Rc<RefCell<WindowTree>>, usize) {
    let files: HashMap<&str, &str> = HashMap::from([("UI/Bag/toc.xml", TOC), ("UI/Bag/bag.lua", SCRIPT)]);
    let mut rt = LuaRuntime::with_profiler(ProfilerConfig::default()).unwrap();
    rt.register(PreGameLib::default()).unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["DefaultStratum"])));
    rt.attach_ui(Rc::clone(&tree), Rc::new(RefCell::new(UiResources::empty())), Rc::new(Files));
    let source = |p: &str| files.get(p).map(|s| s.as_bytes().to_vec());
    let id = rt.add_addon(&source, "UI\\Bag").unwrap();
    rt.load_addons();
    assert_eq!(rt.addons()[id].status, AddonStatus::Running);
    (rt, tree, id)
}

fn run(rt: &LuaRuntime, code: &str) {
    rt.lua().load(code).exec().unwrap();
}

fn pings(rt: &LuaRuntime) -> i64 {
    rt.lua().globals().get::<Option<i64>>("Pings").unwrap().unwrap_or(0)
}

#[test]
fn suspend_stops_handlers_and_destroys_the_addons_windows() {
    let (rt, tree, id) = runtime();
    rt.fire_event("Ping", ()).unwrap();
    assert_eq!(pings(&rt), 1);
    assert_eq!(tree.borrow().roots().len(), 2);
    // An addon without errors is left alone (FUN_14013ba70 checks its error list).
    run(&rt, r#"Apollo.SuspendAddon("Bag")"#);
    assert_eq!(rt.addons()[id].status, AddonStatus::Running);
    rt.fire_event("Boom", ()).unwrap();
    // Unknown names, wrong case and non-strings do nothing.
    run(&rt, r#"Apollo.SuspendAddon("bag"); Apollo.SuspendAddon("Nope"); Apollo.SuspendAddon({})"#);
    assert_eq!(rt.addons()[id].status, AddonStatus::Running);
    run(&rt, r#"Apollo.SuspendAddon("Bag")"#);
    assert_eq!(rt.addons()[id].status, AddonStatus::Suspended);
    rt.fire_event("Ping", ()).unwrap();
    assert_eq!(pings(&rt), 1);
    // Only the window whose handler is the addon's table goes.
    assert_eq!(tree.borrow().roots().len(), 1);
}

#[test]
fn disable_turns_load_on_start_off_and_destroys_the_windows() {
    let (rt, tree, id) = runtime();
    assert_eq!(rt.addons()[id].load_on_start, 2);
    run(&rt, r#"Apollo.DisableAddon("Bag")"#);
    assert_eq!(rt.addons()[id].load_on_start, 2, "no errors: unchanged");
    rt.fire_event("Boom", ()).unwrap();
    run(&rt, r#"Apollo.DisableAddon("Bag")"#);
    let a = &rt.addons()[id];
    assert_eq!(a.load_on_start, 0);
    assert_eq!(a.status, AddonStatus::Running);
    assert_eq!(tree.borrow().roots().len(), 1);
}

#[test]
fn errors_fire_lua_error_and_suspend_after_ten() {
    let (rt, tree, id) = runtime();
    run(
        &rt,
        r#"Seen = {}
           Catcher = {}
           function Catcher:OnLuaError(tAddon, strError, bCanIgnore)
               Seen[#Seen + 1] = { tAddon.strName, tAddon.eStatus, #tAddon.arErrors, bCanIgnore, strError }
               error("not reported again")
           end
           Apollo.RegisterEventHandler("LuaError", "OnLuaError", Catcher)"#,
    );
    rt.fire_event("Boom", ()).unwrap();
    let first: (String, i64, i64, bool, String) =
        rt.lua().load("local s = Seen[1] return s[1], s[2], s[3], s[4], s[5]").eval().unwrap();
    assert_eq!((first.0.as_str(), first.1, first.2, first.3), ("Bag", 6, 1, true));
    assert!(first.4.contains("boom"), "{}", first.4);
    assert_eq!(rt.addons()[id].status_code(), 6);
    for _ in 0..10 {
        rt.fire_event("Boom", ()).unwrap();
    }
    // The 11th error suspends it: its windows go and the event says it cannot be ignored.
    let a = &rt.addons()[id];
    assert_eq!(a.status, AddonStatus::Suspended);
    assert_eq!(a.status_code(), 5);
    assert_eq!(tree.borrow().roots().len(), 1);
    let last: (i64, bool) = rt.lua().load("local s = Seen[#Seen] return #Seen, s[4]").eval().unwrap();
    assert_eq!(last, (11, false));
}

#[test]
fn meta_keys_and_dpf() {
    let (rt, _, _) = runtime();
    let meta = |rt: &LuaRuntime| rt.lua().load("return Apollo.GetMetaKeysDown()").eval::<u32>().unwrap();
    assert_eq!(meta(&rt), 0);
    rt.set_key_mods(KeyMods { shift: true, control: false, alt: true });
    assert_eq!(meta(&rt), 5);
    rt.set_key_mods(KeyMods { shift: false, control: true, alt: false });
    assert_eq!(meta(&rt), 2);
    let none: Option<i64> = rt.lua().load(r#"return Apollo.DPF("a", 1, nil, {})"#).eval().unwrap();
    assert_eq!(none, None);
}

#[test]
fn a_form_event_naming_a_function_the_addon_lacks_is_not_an_error() {
    let (rt, tree, id) = runtime();
    let main = tree.borrow().roots()[0];
    let queue = |name: &str| {
        tree.borrow_mut().queue(UiEvent { name: name.into(), target: main, args: Vec::new() });
        rt.dispatch_ui_events();
    };
    // FUN_1400f3040: no field of that name is "not handled" (ChatLog's `OnWindowMove`).
    queue("WindowMove");
    assert_eq!(rt.addons()[id].errors.len(), 0);
    // A field that is not a function is still called, which fails.
    queue("WindowSizeChanged");
    assert_eq!(rt.addons()[id].errors.len(), 1);
}
