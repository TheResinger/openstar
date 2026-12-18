//! Window templates (`<WindowTemplate>` in
//! `UI/Assets/Docs/General/WindowTemplates.xml` and `UI/ClientWindowTemplates.xml`,
//! both loaded at UI start-up per the path strings near 0x1409ed58c).
//!
//! A form's `Template="Holo_InputBox"` picks one. What is used here:
//! - `SingleBorderFrame`: a sprite drawn over the whole window when the window
//!   has `Border="1"`.
//! - `UseMargins` + `Left/Top/Right/BottomMargin`: the client rect inset.
//!
//! - `HScroll`'s `Thumb`, `DecButton` and `IncButton`: a SliderBar's skins.
//! - `BlankButton`, `CheckButton`, `RadioButton`: a button's skin when its
//!   `Base` is empty.
//!
//! **PROVISIONAL**: the legacy piecewise borders (`BorderTop`, `BorderLeft`,
//! ...), `ClientFrame`, adornments and scroll-bar skins are not drawn.

use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WindowTemplate {
    pub name: String,
    pub single_border_frame: Option<String>,
    /// Left, top, right, bottom.
    pub margins: Option<[f32; 4]>,
    /// `<VScroll><Thumb Auto=...>`: the scroll thumb button skin.
    pub vscroll_thumb: Option<String>,
    /// `<HScroll>`'s `Thumb`, `DecButton` and `IncButton` skins, which a
    /// SliderBar starts with (FUN_140174660 copies the template's +0x238,
    /// +0x1a8 and +0x1f0 buttons, inside the HScroll block the parser at
    /// 0x14010c449 fills at +0x198; **PROVISIONAL** which of the three is which).
    pub hscroll_thumb: Option<String>,
    pub hscroll_dec: Option<String>,
    pub hscroll_inc: Option<String>,
    /// `<BlankButton>`, `<CheckButton>`, `<RadioButton>` (template + 0x288,
    /// + 0x318, + 0x2d0): the skins of a button whose `Base` is empty.
    pub blank_button: Option<String>,
    pub check_button: Option<String>,
    pub radio_button: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Templates {
    map: HashMap<String, WindowTemplate>,
}

impl Templates {
    /// Add a templates file; later files replace same-named templates.
    pub fn load_xml(&mut self, xml: &str) -> Result<usize, roxmltree::Error> {
        let doc = roxmltree::Document::parse(xml.trim_start_matches('\u{feff}'))?;
        let mut n = 0;
        for node in doc.descendants().filter(|n| n.has_tag_name("WindowTemplate")) {
            let Some(name) = node.attribute("Name") else {
                continue;
            };
            let num = |a: &str| {
                node.attribute(a)
                    .and_then(|v| v.trim().parse::<f32>().ok())
                    .unwrap_or(0.0)
            };
            let margins = (node.attribute("UseMargins") == Some("1")).then(|| {
                [
                    num("LeftMargin"),
                    num("TopMargin"),
                    num("RightMargin"),
                    num("BottomMargin"),
                ]
            });
            let auto = |tag: &str| {
                node.children()
                    .find(|c| c.has_tag_name(tag))
                    .and_then(|t| t.attribute("Auto"))
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            };
            let skin = |bar: &str, button: &str| {
                node.children()
                    .find(|c| c.has_tag_name(bar))
                    .and_then(|v| v.children().find(|c| c.has_tag_name(button)))
                    .and_then(|t| t.attribute("Auto"))
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            };
            self.map.insert(
                name.to_ascii_lowercase(),
                WindowTemplate {
                    name: name.to_owned(),
                    single_border_frame: node
                        .attribute("SingleBorderFrame")
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned),
                    margins,
                    vscroll_thumb: skin("VScroll", "Thumb"),
                    hscroll_thumb: skin("HScroll", "Thumb"),
                    hscroll_dec: skin("HScroll", "DecButton"),
                    hscroll_inc: skin("HScroll", "IncButton"),
                    blank_button: auto("BlankButton"),
                    check_button: auto("CheckButton"),
                    radio_button: auto("RadioButton"),
                },
            );
            n += 1;
        }
        Ok(n)
    }

    pub fn get(&self, name: &str) -> Option<&WindowTemplate> {
        self.map.get(&name.trim().to_ascii_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_holo_input_box() {
        let mut t = Templates::default();
        t.load_xml(r#"<WindowTemplates>
    <WindowSoundTemplate Name="Custom" ButtonDown=""/>
    <WindowTemplate Name="Holo_InputBox" SingleBorderFrame="BK3:UI_BK3_Holo_Snippet" UseMargins="1" TopMargin="9" LeftMargin="10" RightMargin="10" BottomMargin="8">
        <VScroll Internal="BK3:UI_BK3_Holo_InsetSimple">
            <Thumb Auto="CRB_Basekit:kitBtn_ScrollHolo_VertBarSmall"/>
        </VScroll>
        <HScroll>
            <Thumb Auto="CRB_CharacterCreateSprites:btnCharC_ScrollkitScroller"/>
            <IncButton Auto="BK3:btnHolo_Options_DragRight"/>
            <DecButton Auto="BK3:btnHolo_Options_DragLeft"/>
        </HScroll>
        <BlankButton Auto="Basekit3:btnHolo_Blue_Small"/>
        <CheckButton Auto="Basekit3:btnHolo_Check"/>
        <RadioButton Auto="Basekit3:btnHolo_Radio_Big"/>
    </WindowTemplate>
    <WindowTemplate Name="Default" BorderTop="DefaultBorderTop" ClientFrame="SunkenBorder"/>
</WindowTemplates>"#).unwrap();
        let h = t.get("holo_inputbox").unwrap();
        assert_eq!(h.single_border_frame.as_deref(), Some("BK3:UI_BK3_Holo_Snippet"));
        assert_eq!(h.margins, Some([10.0, 9.0, 10.0, 8.0]));
        assert_eq!(h.vscroll_thumb.as_deref(), Some("CRB_Basekit:kitBtn_ScrollHolo_VertBarSmall"));
        assert_eq!(h.hscroll_thumb.as_deref(), Some("CRB_CharacterCreateSprites:btnCharC_ScrollkitScroller"));
        assert_eq!(h.hscroll_dec.as_deref(), Some("BK3:btnHolo_Options_DragLeft"));
        assert_eq!(h.hscroll_inc.as_deref(), Some("BK3:btnHolo_Options_DragRight"));
        assert_eq!(h.check_button.as_deref(), Some("Basekit3:btnHolo_Check"));
        assert_eq!(h.radio_button.as_deref(), Some("Basekit3:btnHolo_Radio_Big"));
        assert_eq!(h.blank_button.as_deref(), Some("Basekit3:btnHolo_Blue_Small"));
        let d = t.get("Default").unwrap();
        assert_eq!((d.single_border_frame.as_ref(), d.margins), (None, None));
    }
}
