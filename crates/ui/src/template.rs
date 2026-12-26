//! Window templates (`<WindowTemplate>` in
//! `UI/Assets/Docs/General/WindowTemplates.xml` and `UI/ClientWindowTemplates.xml`,
//! both loaded at UI start-up per the path strings near 0x1409ed58c).
//!
//! A form's `Template="Holo_InputBox"` picks one. What is used here:
//! - `SingleBorderFrame`, or without one the eight `Border*` pieces: drawn
//!   around the window when it has `Border="1"` (FUN_1400cf460).
//! - `ClientFrame`: the client rect's background, drawn with `Border` and
//!   `UseTemplateBG`.
//! - `UseMargins` + `Left/Top/Right/BottomMargin`: the client rect inset of a
//!   `Border` window; without `UseMargins` the border's own thickness
//!   ([`crate::resources::UiResources::template_margins`]).
//! - `Adornment`s: sprites anchored to the window, drawn when the window has
//!   the flags the adornment names.
//! - `VScroll` and `HScroll`: the scroll bars' skins ([`crate::scroll`]); a
//!   SliderBar starts with `HScroll`'s.
//! - `WindowSoundTemplate`: the sounds of a window that names none of its own ([`SoundTemplate`]).
//! - `BlankButton`, `CheckButton`, `RadioButton`: a button's skin when its
//!   `Base` is empty.
//!
//! Templates are also read from the sprite folders' sheets: the client feeds
//! every file there to both loaders (FUN_1400e4e80), and
//! `UI/SpriteDocs/CRB_WindowTemplates.xml` holds the `CRB_*` templates.
//!
//! **PROVISIONAL**: the scroll bars' `ButtonSoundTemplate`s are not read.

use std::collections::HashMap;
use std::sync::Arc;

/// The border piece attributes, in the client's order (0x140a33250): clockwise from the top left.
pub const BORDER_PIECES: [&str; 8] = [
    "BorderTopLeft",
    "BorderTop",
    "BorderTopRight",
    "BorderRight",
    "BorderBottomRight",
    "BorderBottom",
    "BorderBottomLeft",
    "BorderLeft",
];

/// The window flag attributes, by flag bit (0x140c3c8b0). An adornment names the ones it needs the same way.
#[rustfmt::skip]
pub const WINDOW_FLAGS: [&str; 37] = [
    "NotRelative", "VScroll", "HScroll", "Border", "Picture", "Moveable", "Sizable", "CloseOnExternalClick",
    "RelativeToClient", "AutoFade", "AutoFadeNC", "AutoFadeBG", "UseParentOpacity", "AutoHideScroll", "IgnoreMouse",
    "TabStop", "NoClip", "Escapable", "NeverBringToFront", "AutoScaleTextOff", "Overlapped", "TestAlpha",
    "RequireMetaKeyToMove", "UseTemplateBG", "DoNotBlockTooltip", "UseRadialClipping", "BlockOutIfDisabled",
    "NewWindowDepth", "IgnoreTooltipDelay", "TransitionShowHide", "MaintainAspectRatio", "ScaleOnShowHide",
    "UseTransitionSprite", "VScrollLeftSide", "InterruptControl", "ShowDisabledTooltips", "DefaultDisabled",
];

/// An `<Adornment>` (FUN_14010ba60): a sprite anchored to the window's rect.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Adornment {
    pub sprite: String,
    /// Left, top, right, bottom.
    pub points: [f32; 4],
    pub offsets: [f32; 4],
    /// The [`WINDOW_FLAGS`] the window must have for it to be drawn (`+0x08`). **PROVISIONAL**: the flags it must
    /// not have (`+0x10`, FUN_1400f6670) are not read.
    pub flags: Vec<&'static str>,
    /// `ResizeHandle` (`+0x88`, `0x14010bc65`): the sizing handle (0..8) this adornment's rect stands for
    /// ([`crate::window_move`]); `None` for a value outside 0..=7 or none.
    pub resize_handle: Option<usize>,
}

/// A scroll bar's sprites, by the template's elements (FUN_14010b980).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScrollSkin {
    /// `Internal` (`+0xe8` of the block): the track.
    pub track: Option<String>,
    /// `DecButton` (`+0x10`), `IncButton` (`+0x58`) and `Thumb` (`+0xa0`). **PROVISIONAL**: only `Auto` is read, the
    /// one attribute the stock templates use; `FUN_14010b160` also takes a sprite per state.
    pub dec: Option<String>,
    pub inc: Option<String>,
    pub thumb: Option<String>,
}

/// A `<WindowSoundTemplate>` (`FUN_14010b6d0`): the sounds a window makes, by their names in the `Sound` library, empty
/// for none. What makes them: `Window:Invoke` (`FUN_1400ca060`) and `Close` (`FUN_1400ca0f0`), a push button's press
/// (`FUN_1400c3d70`), and the release of a button with the mouse still on it (`FUN_1400c3e20`).
/// **PROVISIONAL**: `ButtonUpCancel`, `MouseEnter` and `MouseLeave` are not read; no stock template has any.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoundTemplate {
    pub button_down: String,
    pub button_click: String,
    pub button_check: String,
    pub button_uncheck: String,
    pub invoke: String,
    pub close: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WindowTemplate {
    pub name: String,
    /// `WindowSoundTemplate`: the name of the [`SoundTemplate`] of windows with this template.
    pub sounds: Option<String>,
    pub single_border_frame: Option<String>,
    /// The sprites named by [`BORDER_PIECES`], used without a `single_border_frame`.
    pub border_pieces: [Option<String>; 8],
    pub client_frame: Option<String>,
    pub adornments: Vec<Adornment>,
    /// Left, top, right, bottom.
    pub margins: Option<[f32; 4]>,
    /// `<VScroll>` (`+0xa8`) and `<HScroll>` (`+0x198`). A SliderBar starts with
    /// `HScroll`'s buttons (FUN_140174660 copies `+0x238`, `+0x1a8` and `+0x1f0`).
    pub vscroll: ScrollSkin,
    pub hscroll: ScrollSkin,
    /// `<BlankButton>`, `<CheckButton>`, `<RadioButton>` (template + 0x288,
    /// + 0x318, + 0x2d0): the skins of a button whose `Base` is empty.
    pub blank_button: Option<String>,
    pub check_button: Option<String>,
    pub radio_button: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Templates {
    map: HashMap<String, WindowTemplate>,
    sounds: HashMap<String, Arc<SoundTemplate>>,
}

impl Templates {
    /// Add a templates file; later files replace same-named templates.
    pub fn load_xml(&mut self, xml: &str) -> Result<usize, roxmltree::Error> {
        let doc = roxmltree::Document::parse(xml.trim_start_matches('\u{feff}'))?;
        for node in doc.descendants().filter(|n| n.has_tag_name("WindowSoundTemplate")) {
            let Some(name) = node.attribute("Name") else { continue };
            let sound = |a: &str| node.attribute(a).unwrap_or("").to_owned();
            let sounds = SoundTemplate {
                button_down: sound("ButtonDown"),
                button_click: sound("ButtonClick"),
                button_check: sound("ButtonCheck"),
                button_uncheck: sound("ButtonUncheck"),
                invoke: sound("WindowInvoke"),
                close: sound("WindowClose"),
            };
            self.sounds.insert(name.to_ascii_lowercase(), Arc::new(sounds));
        }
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
            let skin = |bar: &str| {
                let Some(bar) = node.children().find(|c| c.has_tag_name(bar)) else { return ScrollSkin::default() };
                let name = |v: Option<&str>| v.filter(|s| !s.is_empty()).map(str::to_owned);
                let button =
                    |tag: &str| name(bar.children().find(|c| c.has_tag_name(tag)).and_then(|t| t.attribute("Auto")));
                ScrollSkin {
                    track: name(bar.attribute("Internal")),
                    dec: button("DecButton"),
                    inc: button("IncButton"),
                    thumb: button("Thumb"),
                }
            };
            let sprite = |a: &str| node.attribute(a).filter(|s| !s.is_empty()).map(str::to_owned);
            self.map.insert(
                name.to_ascii_lowercase(),
                WindowTemplate {
                    name: name.to_owned(),
                    sounds: node.attribute("WindowSoundTemplate").map(str::to_owned),
                    single_border_frame: sprite("SingleBorderFrame"),
                    border_pieces: BORDER_PIECES.map(sprite),
                    client_frame: sprite("ClientFrame"),
                    adornments: node
                        .children()
                        .filter(|c| c.has_tag_name("Adornment"))
                        .map(|a| parse_adornment(&a))
                        .collect(),
                    margins,
                    vscroll: skin("VScroll"),
                    hscroll: skin("HScroll"),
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

    /// The sounds of a window that names `own`, or without that attribute of its window template (`0x1400f72ae`,
    /// `FUN_14010dc00`); an unknown name has none.
    pub fn sounds(&self, own: Option<&str>, template: &str) -> Option<Arc<SoundTemplate>> {
        let name = own.or_else(|| self.get(template)?.sounds.as_deref())?;
        self.sounds.get(&name.to_ascii_lowercase()).cloned()
    }
}

fn parse_adornment(node: &roxmltree::Node) -> Adornment {
    let num = |a: String| node.attribute(a.as_str()).and_then(|v| v.trim().parse().ok()).unwrap_or(0.0);
    Adornment {
        sprite: node.attribute("Sprite").unwrap_or("").to_owned(),
        points: ["L", "T", "R", "B"].map(|e| num(format!("{e}AnchorPoint"))),
        offsets: ["L", "T", "R", "B"].map(|e| num(format!("{e}AnchorOffset"))),
        flags: WINDOW_FLAGS.into_iter().filter(|f| node.attribute(*f).is_some_and(|v| v.trim() == "1")).collect(),
        resize_handle: node.attribute("ResizeHandle").and_then(|v| v.trim().parse::<usize>().ok()).filter(|&i| i <= 7),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_adornment_can_stand_for_a_sizing_handle() {
        let mut t = Templates::default();
        t.load_xml(r#"<WindowTemplates><WindowTemplate Name="C">
            <Adornment LAnchorPoint="1" LAnchorOffset="-15" TAnchorPoint="1" TAnchorOffset="-15" RAnchorPoint="1" BAnchorPoint="1" ResizeHandle="5"/>
            <Adornment ResizeHandle="8"/><Adornment ResizeHandle="-1"/><Adornment/>
        </WindowTemplate></WindowTemplates>"#).unwrap();
        let h: Vec<_> = t.get("C").unwrap().adornments.iter().map(|a| a.resize_handle).collect();
        assert_eq!(h, [Some(5), None, None, None]);
    }

    #[test]
    fn a_window_sounds_as_it_says_or_as_its_template_does() {
        let mut t = Templates::default();
        t.load_xml(r#"<WindowTemplates>
            <WindowSoundTemplate Name="MetalWindow" WindowInvoke="Open" WindowClose="Close"/>
            <WindowSoundTemplate Name="Press" ButtonDown="Down"/>
            <WindowTemplate Name="Metal" WindowSoundTemplate="metalwindow"/><WindowTemplate Name="Plain"/>
        </WindowTemplates>"#).unwrap();
        let of = |own, template| t.sounds(own, template).map(|s| (s.invoke.clone(), s.button_down.clone()));
        assert_eq!(of(None, "metal"), Some(("Open".into(), "".into())));
        assert_eq!(of(Some("press"), "Metal"), Some(("".into(), "Down".into())));
        assert_eq!((of(Some(""), "Metal"), of(None, "Plain"), of(None, "Other")), (None, None, None));
    }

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
        assert_eq!(h.vscroll.thumb.as_deref(), Some("CRB_Basekit:kitBtn_ScrollHolo_VertBarSmall"));
        assert_eq!(h.vscroll.track.as_deref(), Some("BK3:UI_BK3_Holo_InsetSimple"));
        assert_eq!((h.vscroll.dec.as_ref(), h.hscroll.track.as_ref()), (None, None));
        assert_eq!(h.hscroll.thumb.as_deref(), Some("CRB_CharacterCreateSprites:btnCharC_ScrollkitScroller"));
        assert_eq!(h.hscroll.dec.as_deref(), Some("BK3:btnHolo_Options_DragLeft"));
        assert_eq!(h.hscroll.inc.as_deref(), Some("BK3:btnHolo_Options_DragRight"));
        assert_eq!(h.check_button.as_deref(), Some("Basekit3:btnHolo_Check"));
        assert_eq!(h.radio_button.as_deref(), Some("Basekit3:btnHolo_Radio_Big"));
        assert_eq!(h.blank_button.as_deref(), Some("Basekit3:btnHolo_Blue_Small"));
        let d = t.get("Default").unwrap();
        assert_eq!((d.single_border_frame.as_ref(), d.margins), (None, None));
    }
}
