//! `Apollo.LinkAddon` / `Apollo.UnlinkAddon` (FUN_14013b810 / FUN_14013b940): a linked table belongs to the owner
//! table's addon, which `Apollo.AddAddonErrorText` (FUN_14013c9c0, the client's table -> addon lookup) shows.

use std::collections::HashMap;

use openstar_lua::{LuaRuntime, PreGameLib, ProfilerConfig};

const TOC: &str = r#"<Addon Name="Mail" Version="1"><Script Name="mail.lua"/></Addon>"#;
const SCRIPT: &str = r#"
Mail = {}
function Mail:OnLoad() Loads = (Loads or 0) + 1 end
Apollo.RegisterAddon(Mail)
Compose = {}
function Compose:OnLoad() ComposeLoaded = true end
"#;

/// A runtime with the addon `Mail` loaded (from outside its scripts, so nothing is the current addon).
fn runtime() -> (LuaRuntime, usize) {
    let files: HashMap<&str, &str> = HashMap::from([("UI/Mail/toc.xml", TOC), ("UI/Mail/mail.lua", SCRIPT)]);
    let mut rt = LuaRuntime::with_profiler(ProfilerConfig::default()).unwrap();
    rt.register(PreGameLib::default()).unwrap();
    let source = |p: &str| files.get(p).map(|s| s.as_bytes().to_vec());
    let id = rt.add_addon(&source, "UI\\Mail").unwrap();
    rt.load_addons();
    (rt, id)
}

fn run(rt: &LuaRuntime, code: &str) {
    rt.lua().load(code).exec().unwrap();
}

/// The errors `AddAddonErrorText(Compose, ...)` attributed to `Mail`.
fn owned_errors(rt: &LuaRuntime, id: usize) -> usize {
    let before = rt.addons()[id].errors.len();
    run(rt, r#"Apollo.AddAddonErrorText(Compose, "probe")"#);
    rt.addons()[id].errors.len() - before
}

#[test]
fn linked_table_belongs_to_the_owner_addon() {
    let (rt, id) = runtime();
    assert_eq!(owned_errors(&rt, id), 0);
    run(&rt, "Apollo.LinkAddon(Mail, Compose)");
    let a = &rt.addons()[id];
    assert_eq!(a.links.len(), 1);
    assert_eq!(a.links[0].name, "Mail_1");
    assert_eq!(a.registrations.len(), 1);
    assert_eq!(owned_errors(&rt, id), 1);
    // A linked table gets no callbacks.
    rt.load_addons();
    assert!(rt.lua().globals().get::<Option<bool>>("ComposeLoaded").unwrap().is_none());
    // A table linked through a linked table also belongs to the addon.
    run(&rt, "Other = {}; Apollo.LinkAddon(Compose, Other)");
    assert_eq!(rt.addons()[id].links[1].name, "Mail_2");
}

#[test]
fn unlink_removes_the_link() {
    let (rt, id) = runtime();
    run(&rt, "Apollo.LinkAddon(Mail, Compose); Apollo.UnlinkAddon(Mail, Compose)");
    assert!(rt.addons()[id].links.is_empty());
    assert_eq!(owned_errors(&rt, id), 0);
}

#[test]
fn unlink_never_removes_the_registration() {
    let (rt, id) = runtime();
    run(&rt, "Apollo.UnlinkAddon(Mail, Mail)");
    assert_eq!(rt.addons()[id].registrations.len(), 1);
    let before = rt.addons()[id].errors.len();
    run(&rt, r#"Apollo.AddAddonErrorText(Mail, "probe")"#);
    assert_eq!(rt.addons()[id].errors.len(), before + 1);
}

#[test]
fn non_table_arguments_do_nothing() {
    let (rt, id) = runtime();
    run(
        &rt,
        r#"Apollo.LinkAddon("Mail", Compose); Apollo.LinkAddon(Mail, "Compose"); Apollo.LinkAddon(Mail)
           Apollo.LinkAddon({}, Compose); Apollo.UnlinkAddon(nil, Compose); Apollo.UnlinkAddon(Mail, 3)
           Apollo.UnlinkAddon({}, Compose)"#,
    );
    assert!(rt.addons()[id].links.is_empty());
    assert_eq!(owned_errors(&rt, id), 0);
    run(&rt, "Apollo.LinkAddon(Mail, Compose); Apollo.UnlinkAddon(Mail, 'Compose')");
    assert_eq!(rt.addons()[id].links.len(), 1);
}

#[test]
fn double_link_needs_two_unlinks() {
    let (rt, id) = runtime();
    run(&rt, "Apollo.LinkAddon(Mail, Compose); Apollo.LinkAddon(Mail, Compose)");
    let names: Vec<String> = rt.addons()[id].links.iter().map(|l| l.name.clone()).collect();
    assert_eq!(names, ["Mail_1", "Mail_2"]);
    run(&rt, "Apollo.UnlinkAddon(Mail, Compose)");
    assert_eq!(rt.addons()[id].links.len(), 1);
    assert_eq!(owned_errors(&rt, id), 1);
    run(&rt, "Apollo.UnlinkAddon(Mail, Compose)");
    assert!(rt.addons()[id].links.is_empty());
    assert_eq!(owned_errors(&rt, id), 0);
}
