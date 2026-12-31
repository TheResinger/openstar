//! Form documents: the `<Forms>` XML files addons load with `XmlDoc` /
//! `Apollo.LoadForm` (e.g. `UI/PreGame/Login/Login.xml`) and the client's own
//! `UI/ClientLoginForms.xml`.
//!
//! ```xml
//! <Forms>
//!   <Form Class="Window" Name="LoginForm" LAnchorPoint="0.25" LAnchorOffset="-238" ...>
//!     <Control Class="Button" Name="Login" Base="BK3:btnHolo_Blue_Med" ...>
//!       <Event Name="ButtonSignal" Function="OnLoginReturn"/>
//!     </Control>
//!     <Pixie LAnchorPoint="0" ... Sprite="BK3:UI_BK3_Holo_InsetSimple"/>
//!   </Form>
//! </Forms>
//! ```
//!
//! `<Form>` is a top-level form, `<Control>` a child window, `<Event>` binds a
//! window event to a handler function name, `<Pixie>` is a decoration drawn by
//! its window, and `<Column>` describes a grid column. Elements renamed
//! `<zzControl>` (disabled by the designers) are ignored.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::Arc;

/// An element's attributes by name.
pub type Attrs = HashMap<String, String, BuildHasherDefault<AttrHasher>>;

/// FNV-1a. A window looks some sixty attributes up in its form's as it is made, and the addons make windows by the hundred
/// when units come into view: the default hasher took a fifth of the time that takes.
#[derive(Debug, Clone, Copy)]
pub struct AttrHasher(u64);

impl Default for AttrHasher {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Hasher for AttrHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FormNode {
    /// `Class` attribute as written (`Window`, `Button`, `Grid`, ...).
    pub class: String,
    pub name: String,
    /// Every attribute, by name as written; the windows made of the node share them.
    pub attrs: Arc<Attrs>,
    /// `(event, function)` pairs in document order.
    pub events: Vec<(String, String)>,
    pub pixies: Vec<Attrs>,
    pub columns: Vec<Attrs>,
    pub children: Vec<FormNode>,
}

impl FormNode {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name).map(String::as_str)
    }

    /// The first descendant (depth-first, self included) named `name`.
    pub fn find(&self, name: &str) -> Option<&FormNode> {
        if self.name == name {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(name))
    }
}

/// A parsed `<Forms>` document.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FormDoc {
    pub forms: Vec<Arc<FormNode>>,
    /// The sprite sheets the document brings along, `<SpriteFile Name>`.
    pub sprite_files: Vec<String>,
    /// Its window templates, `<TemplateFile Name>`.
    pub template_files: Vec<String>,
}

impl FormDoc {
    pub fn parse(xml: &str) -> Result<FormDoc, roxmltree::Error> {
        let xml = loose_comments(xml.trim_start_matches('\u{feff}'));
        let doc = roxmltree::Document::parse(&xml)?;
        let forms = doc
            .root_element()
            .children()
            .filter(|n| n.has_tag_name("Form"))
            .map(|n| Arc::new(parse_node(&n)))
            .collect();
        let files = |tag: &str| {
            let named = doc.root_element().children().filter(|n| n.has_tag_name(tag));
            named.filter_map(|n| n.attribute("Name")).map(str::to_owned).collect()
        };
        Ok(FormDoc { forms, sprite_files: files("SpriteFile"), template_files: files("TemplateFile") })
    }

    /// The top-level form named `name` (case-sensitive, as `LoadForm` is
    /// assumed to be; **PROVISIONAL**).
    pub fn form(&self, name: &str) -> Option<Arc<FormNode>> {
        self.forms.iter().find(|f| f.name == name).cloned()
    }
}

/// `xml` with the dashes inside its comments blanked, so a comment that holds `--` (or ends in `--->`) parses.
/// Strict XML forbids both, but the client loads stock forms with them (`ProtectedAddons/Options/OptionsForms.xml`:
/// `<!---------- Render Quality Window ---------->`), so its parser ends a comment at the first `-->` only.
/// Blanking keeps every byte offset, so error positions still point into the file.
fn loose_comments(xml: &str) -> std::borrow::Cow<'_, str> {
    if !xml.contains("<!--") {
        return xml.into();
    }
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(start) = rest.find("<!--") {
        let body_start = start + 4;
        let Some(len) = rest[body_start..].find("-->") else { break };
        out.push_str(&rest[..body_start]);
        out.extend(rest[body_start..body_start + len].chars().map(|c| if c == '-' { ' ' } else { c }));
        out.push_str("-->");
        rest = &rest[body_start + len + 3..];
    }
    out.push_str(rest);
    out.into()
}

fn attrs_of(n: &roxmltree::Node) -> Attrs {
    n.attributes()
        .map(|a| (a.name().to_owned(), a.value().to_owned()))
        .collect()
}

fn parse_node(n: &roxmltree::Node) -> FormNode {
    let attrs = attrs_of(n);
    let mut node = FormNode {
        class: attrs.get("Class").cloned().unwrap_or_else(|| "Window".into()),
        name: attrs.get("Name").cloned().unwrap_or_default(),
        attrs: Arc::new(attrs),
        ..FormNode::default()
    };
    for c in n.children().filter(roxmltree::Node::is_element) {
        match c.tag_name().name() {
            "Control" => node.children.push(parse_node(&c)),
            "Event" => {
                if let (Some(e), Some(f)) = (c.attribute("Name"), c.attribute("Function")) {
                    node.events.push((e.to_owned(), f.to_owned()));
                }
            }
            "Pixie" => node.pixies.push(attrs_of(&c)),
            "Column" => node.columns.push(attrs_of(&c)),
            _ => {}
        }
    }
    node
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comments_with_double_dashes_parse() {
        // As in ProtectedAddons/Options/OptionsForms.xml.
        let doc = FormDoc::parse(
            "<Forms>\n<!---------- Render Quality Window ---------->\n<!---------- Material LOD ----\n<Control Name=\"Gone\"/>\n-->\n<Form Name=\"A\" Class=\"Window\"/>\n</Forms>",
        )
        .unwrap();
        assert_eq!(doc.forms.len(), 1);
        assert_eq!(doc.forms[0].name, "A");
    }

    #[test]
    fn parses_nested_forms() {
        // Abridged from UI/PreGame/Login/Login.xml.
        let doc = FormDoc::parse(r#"<?xml version="1.0" ?>
<Forms>
    <!-- forms go here -->
    <Form Class="Window" LAnchorPoint="0" LAnchorOffset="10" Name="RealmMessagesContainer" Sprite="BK3:UI_BK3_Holo_InsetSimple">
        <Control Class="Window" Name="RealmMessagesFrame" VScroll="1">
            <Control Class="MLWindow" Name="RealmMessage" DT_WORDBREAK="1"/>
        </Control>
        <zzControl Class="Window" Name="Disabled"/>
        <Pixie LAnchorPoint="0" Sprite="BK3:UI_BK3_Holo_InsetSimple" BGColor="white"/>
        <Event Name="ButtonSignal" Function="OnX"/>
    </Form>
    <Form Class="Button" Name="Second"/>
</Forms>"#).unwrap();
        assert_eq!(doc.forms.len(), 2);
        let f = doc.form("RealmMessagesContainer").unwrap();
        assert_eq!(f.children.len(), 1);
        assert_eq!(f.events, [("ButtonSignal".to_owned(), "OnX".to_owned())]);
        assert_eq!(f.pixies.len(), 1);
        assert_eq!(f.find("RealmMessage").unwrap().class, "MLWindow");
        assert_eq!(f.attr("LAnchorOffset"), Some("10"));
        assert!(doc.form("Missing").is_none());
    }
}
