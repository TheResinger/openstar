//! Addon discovery input (`toc.xml`) and the load sequence.
//!
//! toc.xml is parsed by FUN_140135ad0 (`docs/LUA_API.md` section 3): root `<Addon>`
//! with `Name`, `APIVersion`, `Author` (default `[Unknown]`), `Version` and the
//! screen flags; children `<Script Name>` (run in file order), `<Form>` /
//! `<FormXMLFile>`, `<SpriteXMLFile>` and `<ReplaceAddon>`.

use crate::{Error, Result};

/// Where addon files come from (the game data in the client, a map in tests).
/// Paths are `/`-separated and relative to the data root, e.g. `UI/Util/toc.xml`.
pub trait AddonSource {
    fn read(&self, path: &str) -> Option<Vec<u8>>;
}

impl<F: Fn(&str) -> Option<Vec<u8>>> AddonSource for F {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self(path)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Toc {
    pub name: String,
    pub author: String,
    pub version: Option<String>,
    pub api_version: Option<i64>,
    /// `FrontEndScreen="1"`: a PreGame addon.
    pub front_end_screen: bool,
    /// `ExternalTool="1"` (FUN_140135ad0). **PROVISIONAL**: presumably an addon
    /// for an external tool, not loaded in game.
    pub external_tool: bool,
    /// `OptionsScreen="1"` (FUN_140135ad0). **PROVISIONAL**: presumably the
    /// options screen's own addons.
    pub options_screen: bool,
    /// `NoDefaultLoad="1"`: an addon left at the default `LoadOnStart="2"` in `Addons.xml` is not loaded
    /// (FUN_140136b00 compares the root attribute with `"1"`).
    pub no_default_load: bool,
    pub scripts: Vec<String>,
    pub forms: Vec<String>,
    pub sprites: Vec<String>,
    pub replaces: Vec<String>,
}

pub fn parse_toc(bytes: &[u8]) -> Result<Toc> {
    let text = String::from_utf8_lossy(bytes);
    let text = text.trim_start_matches('\u{feff}');
    let doc = roxmltree::Document::parse(text).map_err(|e| Error::Toc(e.to_string()))?;
    let root = doc.root_element();
    if !root.has_tag_name("Addon") {
        return Err(Error::Toc(format!(
            "root element is <{}>, expected <Addon>",
            root.tag_name().name()
        )));
    }
    let attr = |n: &str| root.attribute(n).map(str::to_owned);
    let mut toc = Toc {
        name: attr("Name").ok_or_else(|| Error::Toc("<Addon> has no Name".into()))?,
        author: attr("Author").unwrap_or_else(|| "[Unknown]".into()),
        version: attr("Version"),
        api_version: attr("APIVersion").and_then(|v| v.trim().parse().ok()),
        front_end_screen: attr("FrontEndScreen").is_some_and(|v| v.trim() == "1"),
        external_tool: attr("ExternalTool").is_some_and(|v| v.trim() == "1"),
        options_screen: attr("OptionsScreen").is_some_and(|v| v.trim() == "1"),
        no_default_load: attr("NoDefaultLoad").is_some_and(|v| v == "1"),
        ..Toc::default()
    };
    for child in root.children().filter(roxmltree::Node::is_element) {
        let Some(name) = child.attribute("Name").map(normalize) else {
            continue;
        };
        match child.tag_name().name() {
            "Script" => toc.scripts.push(name),
            "Form" | "FormXMLFile" => toc.forms.push(name),
            "SpriteXMLFile" => toc.sprites.push(name),
            "ReplaceAddon" => toc.replaces.push(name),
            _ => {}
        }
    }
    Ok(toc)
}

/// Addon file names use `\` in places; the data paths use `/`.
pub fn normalize(path: &str) -> String {
    path.trim().replace('\\', "/")
}

// --- which addons load ---

/// The in-game environment's addon API version: FUN_1404218a0 stores 16 at the UI manager's `+0xa08` (the
/// instruction at 0x1404222dc). A user addon whose toc.xml `APIVersion` differs is out of date (see [`default_load`]).
pub const INGAME_API_VERSION: i64 = 16;

/// The console variable `GetGlobalAddonIgnoreVersion` / `SetGlobalAddonIgnoreVersion` (FUN_140044060,
/// FUN_140043fd0) read and write (`DAT_140c3da60`, slots `DAT_140c3da80`, default 0): out-of-date addons load while
/// the current API version is at most its value. Setting it on stores the current version, off stores 0.
pub const IGNORE_API_VERSION_CVAR: &str = "ui.ignoreAPIVersionMismatchThreshold";

/// `OptionsScreen.CodeEnumLoadType` (FUN_140042520): an addon's `LoadOnStart` and each load condition's value.
pub mod load_type {
    pub const NO: i32 = 0;
    pub const YES: i32 = 1;
    pub const DEFAULT: i32 = 2;
}

/// One `<Addon>` of `Addons.xml`, as FUN_1401380c0 reads it and hands it to FUN_1401395d0.
#[derive(Debug, Clone, PartialEq)]
pub struct AddonsXmlEntry {
    /// `Folder`: the addon's folder name (not a path).
    pub folder: String,
    /// `SubLoc`.
    pub sub_loc: String,
    /// `Carbine="1"`.
    pub carbine: bool,
    /// `LoadOnStart`, a [`load_type`], 2 when absent.
    pub load_on_start: i32,
    /// `IgnoreVersionForceLoad="1"`: load even when out of date.
    pub ignore_version: bool,
    /// `<LoadCondition Condition=".." LoadOnStart=".."/>` children: the condition key ([`condition_key`]) and its
    /// [`load_type`] (2 when absent). Conditions with an empty key are skipped, as FUN_1401380c0 does.
    pub conditions: Vec<(String, i32)>,
}

/// The user's `Addons.xml`: the root `<Addons APIVersion="..">`'s entries in file order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AddonsXml {
    pub api_version: i64,
    pub entries: Vec<AddonsXmlEntry>,
}

impl AddonsXml {
    /// Parse `Addons.xml` (FUN_1401380c0). Numbers are read as `swscanf("%d")` reads them: a value that is not a
    /// number keeps the default. The client skips a file whose `APIVersion` is below the addon manager's `+0x48`,
    /// the current API version ([`INGAME_API_VERSION`] in game: the manager sits at `+0x9c0` of the object whose
    /// `+0xa08` FUN_1404218a0 sets); [`is_current`](Self::is_current) is that check, left to the caller.
    pub fn parse(text: &str) -> Result<AddonsXml> {
        let doc = roxmltree::Document::parse(text.trim_start_matches('\u{feff}'))
            .map_err(|e| Error::Toc(format!("Addons.xml: {e}")))?;
        let root = doc.root_element();
        let int = |n: roxmltree::Node, a: &str, default: i32| {
            n.attribute(a).and_then(|v| v.trim().parse().ok()).unwrap_or(default)
        };
        let mut out = AddonsXml { api_version: int(root, "APIVersion", 0) as i64, entries: Vec::new() };
        for node in root.children().filter(|n| n.has_tag_name("Addon")) {
            let conditions = node
                .children()
                .filter(|c| c.has_tag_name("LoadCondition"))
                .filter_map(|c| {
                    let key = c.attribute("Condition").filter(|k| !k.is_empty())?;
                    Some((key.to_owned(), int(c, "LoadOnStart", load_type::DEFAULT)))
                })
                .collect();
            out.entries.push(AddonsXmlEntry {
                folder: node.attribute("Folder").unwrap_or_default().to_owned(),
                sub_loc: node.attribute("SubLoc").unwrap_or_default().to_owned(),
                carbine: int(node, "Carbine", 0) != 0,
                load_on_start: int(node, "LoadOnStart", load_type::DEFAULT),
                ignore_version: int(node, "IgnoreVersionForceLoad", 0) != 0,
                conditions,
            });
        }
        Ok(out)
    }

    /// Whether the addon manager of API version `api_version` reads this file (FUN_1401380c0).
    pub fn is_current(&self, api_version: i64) -> bool {
        self.api_version >= api_version
    }

    /// The file FUN_140138940 writes: no XML declaration, the root's `APIVersion`, one self-closing `<Addon>` per
    /// entry indented by four spaces with its attributes in this order (numbers as `%d`, flags as 0 / 1), and its
    /// `<LoadCondition Condition LoadOnStart>` children inside it; `\n` line ends. Checked against a file the
    /// real client wrote.
    pub fn to_xml(&self) -> String {
        use std::fmt::Write;
        let mut out = format!("<Addons APIVersion=\"{}\">\n", self.api_version);
        for e in &self.entries {
            let _ = write!(
                out,
                "    <Addon Folder=\"{}\" SubLoc=\"{}\" Carbine=\"{}\" LoadOnStart=\"{}\" IgnoreVersionForceLoad=\"{}\"",
                xml_attr(&e.folder),
                xml_attr(&e.sub_loc),
                u8::from(e.carbine),
                e.load_on_start,
                u8::from(e.ignore_version),
            );
            if e.conditions.is_empty() {
                out.push_str("/>\n");
                continue;
            }
            out.push_str(">\n");
            for (key, load) in &e.conditions {
                let _ = writeln!(out, "        <LoadCondition Condition=\"{}\" LoadOnStart=\"{load}\"/>", xml_attr(key));
            }
            out.push_str("    </Addon>\n");
        }
        out.push_str("</Addons>\n");
        out
    }

    /// The entry for the addon in `folder` (a data path such as `UI/Abilities`, or its last component), matched by
    /// folder name. **PROVISIONAL**: matched ignoring case, as Windows folder names are.
    pub fn entry(&self, folder: &str) -> Option<&AddonsXmlEntry> {
        let name = folder.trim_end_matches('/').rsplit('/').next().unwrap_or(folder);
        self.entries.iter().find(|e| e.folder.eq_ignore_ascii_case(name))
    }
}

/// `text` escaped for a double-quoted XML attribute.
fn xml_attr(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

/// `OptionsScreen.CodeEnumLoadLevel` (FUN_140042520): the levels a load condition can be set at. `Machine` is the
/// entry's own `LoadOnStart`; the others are [`AddonsXmlEntry::conditions`].
pub mod load_level {
    pub const MACHINE: i32 = 1;
    pub const ACCOUNT: i32 = 2;
    pub const REALM: i32 = 3;
    pub const CHARACTER: i32 = 4;
}

/// Who is playing, which the load conditions are keyed on (`DAT_140c635f0 + 0x1670` the account,
/// `+ 0x1678` the realm, the world's `+ 0x88` the character).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LoadContext {
    pub account: String,
    pub realm: String,
    pub character: String,
    /// [`INGAME_API_VERSION`] in game.
    pub api_version: i64,
    /// [`IGNORE_API_VERSION_CVAR`].
    pub ignore_version_threshold: i64,
}

/// The key of a load condition at `level` (FUN_1404326c0): the account name, then `::` and the realm name from
/// [`load_level::REALM`], then `::` and the character name at [`load_level::CHARACTER`]. Empty below
/// [`load_level::ACCOUNT`].
pub fn condition_key(ctx: &LoadContext, level: i32) -> String {
    let mut key = String::new();
    if level > 1 {
        key.push_str(&ctx.account);
    }
    if level > 2 {
        key.push_str("::");
        key.push_str(&ctx.realm);
    }
    if level > 3 {
        key.push_str("::");
        key.push_str(&ctx.character);
    }
    key
}

/// What the addon manager knows of one addon when it decides whether it loads.
#[derive(Debug, Clone, Copy)]
pub struct LoadFacts<'a> {
    pub toc: &'a Toc,
    /// The record's `+0x108`: a stock (Carbine) addon.
    pub carbine: bool,
    /// `+0x10c`, a [`load_type`].
    pub load_on_start: i32,
    /// `+0x110`.
    pub ignore_version: bool,
    /// `+0x118`.
    pub conditions: &'a [(String, i32)],
}

/// The addon's load condition for this account, realm and character (FUN_140421470): a PreGame, options-screen or
/// external-tool addon never loads here (0); otherwise the most specific condition set to something other than
/// Default, from Character down to Account, else Default (2).
pub fn load_condition(f: &LoadFacts, ctx: &LoadContext) -> i32 {
    if f.toc.options_screen || f.toc.front_end_screen || f.toc.external_tool {
        return load_type::NO;
    }
    for level in (load_level::ACCOUNT..=load_level::CHARACTER).rev() {
        let key = condition_key(ctx, level);
        if let Some(&(_, value)) = f.conditions.iter().find(|(k, _)| *k == key) {
            if value != load_type::DEFAULT {
                return value;
            }
        }
    }
    load_type::DEFAULT
}

/// Whether the addon loads by its own settings (FUN_140136b00): not when `LoadOnStart` is No; not when it is a
/// user addon whose `APIVersion` differs from the environment's, unless it ignores the version or the
/// [`IGNORE_API_VERSION_CVAR`] threshold reaches the current version; when `LoadOnStart` is Yes; otherwise unless
/// its toc.xml says `NoDefaultLoad="1"`.
pub fn default_load(f: &LoadFacts, ctx: &LoadContext) -> bool {
    if f.load_on_start == load_type::NO {
        return false;
    }
    let out_of_date = !f.carbine
        && ctx.api_version > 0
        && f.toc.api_version.unwrap_or(0) != ctx.api_version
        && !f.ignore_version;
    if out_of_date && ctx.ignore_version_threshold < ctx.api_version {
        return false;
    }
    f.load_on_start == load_type::YES || !f.toc.no_default_load
}

/// Whether the addon loads (FUN_140139ae0's first pass): its [`load_condition`] when that is Yes or No, else its
/// [`default_load`].
pub fn will_load(f: &LoadFacts, ctx: &LoadContext) -> bool {
    match load_condition(f, ctx) {
        load_type::YES => true,
        load_type::NO => false,
        _ => default_load(f, ctx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_util_and_login_tocs() {
        // UI/Util/toc.xml and UI/PreGame/Login/toc.xml from the client data.
        let util = parse_toc(
            br#"<Addon Name="Util" Version="1">
  <Script Name="Util.lua"/>
  <Script Name="ItemWindowSubclass.lua"/>
  <Script Name="Promise.lua"/>
</Addon>"#,
        )
        .unwrap();
        assert_eq!(util.name, "Util");
        assert_eq!(util.author, "[Unknown]");
        assert_eq!(
            util.scripts,
            ["Util.lua", "ItemWindowSubclass.lua", "Promise.lua"]
        );

        let login = parse_toc(
            "\u{feff}<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Addon Name=\"Login\" Version=\"1\" FrontEndScreen=\"1\" APIVersion=\"8\">\n<Script Name=\"Login.lua\" />\n<Form Name=\"Sub\\Login.xml\" />\n</Addon>"
                .as_bytes(),
        )
        .unwrap();
        assert!(login.front_end_screen);
        assert_eq!(login.api_version, Some(8));
        assert_eq!(login.forms, ["Sub/Login.xml"]);
    }

    fn ctx() -> LoadContext {
        LoadContext {
            account: "a@b.c".into(),
            realm: "Realm".into(),
            character: "Hero".into(),
            api_version: INGAME_API_VERSION,
            ignore_version_threshold: 0,
        }
    }

    #[test]
    fn addons_xml_entries_and_conditions() {
        let xml = AddonsXml::parse(
            r#"<Addons APIVersion="16">
    <Addon Folder="Abilities" SubLoc="" Carbine="1" LoadOnStart="2" IgnoreVersionForceLoad="0"/>
    <Addon Folder="ForgeUI" SubLoc="x" Carbine="0" LoadOnStart="0" IgnoreVersionForceLoad="1">
        <LoadCondition Condition="a@b.c::Realm" LoadOnStart="1"/>
        <LoadCondition Condition="" LoadOnStart="1"/>
        <LoadCondition Condition="a@b.c"/>
    </Addon>
</Addons>"#,
        )
        .unwrap();
        assert_eq!(xml.api_version, 16);
        let forge = xml.entry("User/Addons/forgeui").unwrap();
        assert_eq!(forge.sub_loc, "x");
        assert!(!forge.carbine && forge.ignore_version);
        assert_eq!(forge.load_on_start, load_type::NO);
        assert_eq!(forge.conditions, [("a@b.c::Realm".to_string(), 1), ("a@b.c".to_string(), 2)]);
        assert!(xml.entry("UI/Abilities").unwrap().carbine);
        assert!(xml.entry("Nope").is_none());
    }

    #[test]
    fn addons_xml_writes_the_clients_layout() {
        let entry = |folder: &str, carbine, load_on_start, conditions: Vec<(String, i32)>| AddonsXmlEntry {
            folder: folder.into(),
            sub_loc: String::new(),
            carbine,
            load_on_start,
            ignore_version: !carbine,
            conditions,
        };
        let xml = AddonsXml {
            api_version: 16,
            entries: vec![
                entry("Abilities", true, 2, Vec::new()),
                entry("A&\"B", false, 0, vec![("a@b.c::Realm".into(), 1)]),
            ],
        };
        let text = xml.to_xml();
        assert_eq!(
            text,
            "<Addons APIVersion=\"16\">\n\
             \x20   <Addon Folder=\"Abilities\" SubLoc=\"\" Carbine=\"1\" LoadOnStart=\"2\" IgnoreVersionForceLoad=\"0\"/>\n\
             \x20   <Addon Folder=\"A&amp;&quot;B\" SubLoc=\"\" Carbine=\"0\" LoadOnStart=\"0\" IgnoreVersionForceLoad=\"1\">\n\
             \x20       <LoadCondition Condition=\"a@b.c::Realm\" LoadOnStart=\"1\"/>\n\
             \x20   </Addon>\n\
             </Addons>\n"
        );
        assert_eq!(AddonsXml::parse(&text).unwrap(), xml);
        assert!(xml.is_current(16) && !xml.is_current(17));
    }

    #[test]
    fn condition_keys_by_level() {
        let c = ctx();
        assert_eq!(condition_key(&c, load_level::MACHINE), "");
        assert_eq!(condition_key(&c, load_level::ACCOUNT), "a@b.c");
        assert_eq!(condition_key(&c, load_level::REALM), "a@b.c::Realm");
        assert_eq!(condition_key(&c, load_level::CHARACTER), "a@b.c::Realm::Hero");
    }

    #[test]
    fn load_decision() {
        let c = ctx();
        let current = Toc { api_version: Some(INGAME_API_VERSION), ..Toc::default() };
        let old = Toc { api_version: Some(9), ..Toc::default() };
        let facts = |toc, carbine, lo, conditions| LoadFacts {
            toc,
            carbine,
            load_on_start: lo,
            ignore_version: false,
            conditions,
        };
        // Defaults: a current user addon loads, an out-of-date one does not, a stock one always does.
        assert!(will_load(&facts(&current, false, 2, &[]), &c));
        assert!(!will_load(&facts(&old, false, 2, &[]), &c));
        assert!(will_load(&facts(&old, true, 2, &[]), &c));
        assert!(will_load(&LoadFacts { ignore_version: true, ..facts(&old, false, 2, &[]) }, &c));
        assert!(will_load(&facts(&old, false, 2, &[]), &LoadContext { ignore_version_threshold: 16, ..ctx() }));
        // Yes still checks the version; No wins.
        assert!(!will_load(&facts(&old, false, 1, &[]), &c));
        assert!(!will_load(&facts(&current, true, 0, &[]), &c));
        // NoDefaultLoad only applies to Default.
        let ndl = Toc { no_default_load: true, ..current.clone() };
        assert!(!will_load(&facts(&ndl, true, 2, &[]), &c));
        assert!(will_load(&facts(&ndl, true, 1, &[]), &c));
        // The most specific condition other than Default decides, before LoadOnStart.
        let conds = [("a@b.c".to_string(), 0), ("a@b.c::Realm::Hero".to_string(), 2), ("a@b.c::Realm".to_string(), 1)];
        assert!(will_load(&facts(&current, true, 0, &conds), &c));
        let other = LoadContext { realm: "Other".into(), ..ctx() };
        assert!(!will_load(&facts(&current, true, 1, &conds), &other));
        // Screens that are not the game's never load in game.
        let opts = Toc { options_screen: true, ..current.clone() };
        assert!(!will_load(&facts(&opts, true, 1, &[]), &c));
    }

    #[test]
    fn rejects_non_addon_root() {
        assert!(parse_toc(b"<Foo Name='x'/>").is_err());
        assert!(parse_toc(b"<Addon/>").is_err());
    }
}
