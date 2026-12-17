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

    #[test]
    fn rejects_non_addon_root() {
        assert!(parse_toc(b"<Foo Name='x'/>").is_err());
        assert!(parse_toc(b"<Addon/>").is_err());
    }
}
