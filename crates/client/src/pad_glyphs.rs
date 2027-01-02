//! The names and pictures of a controller's buttons, by the kind of controller (`docs/CONTROLLER.md`).
//!
//! **DELIBERATE DEVIATION**: the game has neither. The pictures and fonts are Kenney's "Input Prompts" (CC0,
//! `assets/controller/LICENSE.txt`), the pictures made 32 pixels wide and their
//! letters, which were holes, filled in dark.

use openstar_lua::openstar_ui::UiResources;

use crate::controller::Button;

/// Whose buttons are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Xbox,
    PlayStation,
    SteamDeck,
}

/// The sheet the pictures are sprites of, and the folder they are files of.
const SHEET: &str = "OpenstarPad";
const SIZE: u32 = 32;

macro_rules! pictures {
    ($($family:literal: $($button:literal)+;)+) => {
        &[$($((
            concat!($family, "_", $button),
            include_bytes!(concat!("../assets/controller/", $family, "/", $button, ".png")),
        )),+),+]
    };
}

/// Each picture by its sprite's name.
const PICTURES: &[(&str, &[u8])] = pictures! {
    "xbox": "A" "B" "X" "Y" "LB" "RB" "LT" "RT" "L3" "R3" "View" "Menu" "Up" "Down" "Left" "Right";
    "playstation": "A" "B" "X" "Y" "LB" "RB" "LT" "RT" "L3" "R3" "View" "Menu" "Up" "Down" "Left" "Right";
    "steamdeck": "A" "B" "X" "Y" "LB" "RB" "LT" "RT" "L3" "R3" "View" "Menu" "Up" "Down" "Left" "Right";
};

/// The first of the characters that stand for the buttons, 16 to a family.
const FIRST_SYMBOL: u32 = 0xF500;

/// The buttons as the fonts' characters below go by them.
const ORDER: [Button; 16] = [
    Button::A,
    Button::B,
    Button::X,
    Button::Y,
    Button::LB,
    Button::RB,
    Button::LT,
    Button::RT,
    Button::L3,
    Button::R3,
    Button::View,
    Button::Menu,
    Button::Up,
    Button::Down,
    Button::Left,
    Button::Right,
];

/// Each family's font, and the button's character in it, in the order of [`ORDER`]. The directions are
/// the outlined ones, with the arm that is meant filled: the plain ones tell it by colour, which a font has none of.
const FONTS: [(&str, &[u8], [char; 16]); 3] = [
    (
        "OpenstarPad/xbox.ttf",
        include_bytes!("../assets/controller/xbox.ttf"),
        [
            '\u{e004}', '\u{e006}', '\u{e01e}', '\u{e020}', '\u{e043}', '\u{e049}', '\u{e047}', '\u{e04d}',
            '\u{e053}', '\u{e05b}', '\u{e01c}', '\u{e014}', '\u{e036}', '\u{e025}', '\u{e029}', '\u{e02c}',
        ],
    ),
    (
        "OpenstarPad/playstation.ttf",
        include_bytes!("../assets/controller/playstation.ttf"),
        [
            '\u{e04b}', '\u{e041}', '\u{e051}', '\u{e053}', '\u{e078}', '\u{e080}', '\u{e07c}', '\u{e084}',
            '\u{e04d}', '\u{e04f}', '\u{e01e}', '\u{e024}', '\u{e061}', '\u{e058}', '\u{e05c}', '\u{e05f}',
        ],
    ),
    (
        "OpenstarPad/steamdeck.ttf",
        include_bytes!("../assets/controller/steamdeck.ttf"),
        [
            '\u{e001}', '\u{e003}', '\u{e01d}', '\u{e01f}', '\u{e007}', '\u{e013}', '\u{e009}', '\u{e015}',
            '\u{e034}', '\u{e03c}', '\u{e01b}', '\u{e00f}', '\u{e02d}', '\u{e024}', '\u{e028}', '\u{e02b}',
        ],
    ),
];

/// The picture or font at the UI path `path`, if it is one of these.
pub fn file(path: &str) -> Option<&'static [u8]> {
    if let Some(font) = FONTS.iter().find(|f| path.strip_prefix("UI/Fonts/") == Some(f.0)) {
        return Some(font.1);
    }
    let name = path.strip_prefix(SHEET)?.strip_prefix('/')?.strip_suffix(".png")?;
    PICTURES.iter().find(|p| p.0 == name).map(|p| p.1)
}

/// Adds the pictures to the UI's sprites, and the characters to its fonts.
pub fn load(res: &mut UiResources) {
    let mut xml = String::from("<Sprites>");
    for (name, _) in PICTURES {
        let edges: String = ["x", "y"]
            .into_iter()
            .flat_map(|axis| (0..6).map(move |i| format!(" {axis}{i}=\"{}\"", if i < 2 { 0 } else { SIZE })))
            .collect();
        xml += &format!("<Sprite Name=\"{name}\"><Frame Texture=\"{SHEET}/{name}.png\"{edges} Stretchy=\"1\"/></Sprite>");
    }
    xml += "</Sprites>";
    if let Err(e) = res.sprites.load_sheet_with(SHEET, &xml, &res.colors, &str::to_owned) {
        log::warn!(target: "ui", "controller pictures: {e}");
    }
    for (family, (font, _, theirs)) in [Family::Xbox, Family::PlayStation, Family::SteamDeck].into_iter().zip(FONTS) {
        for (button, ch) in ORDER.into_iter().zip(theirs) {
            res.fonts.set_symbol(family.symbol(button), font, ch, family.sprite(crate::controller::button_name(button)));
        }
    }
}

impl Family {
    /// The family a setting names.
    pub fn parse(name: &str) -> Option<Family> {
        Some(match name.trim().to_ascii_lowercase().as_str() {
            "xbox" => Family::Xbox,
            "playstation" => Family::PlayStation,
            "steamdeck" => Family::SteamDeck,
            _ => return None,
        })
    }

    /// The family of a device by its USB ids, `on_deck` when the game runs on a Steam Deck.
    ///
    /// **PROVISIONAL**: from the makers' known ids (Sony 054C, Valve 28DE, the Deck's own controls 1205), not tried with the
    /// devices. Steam Input puts an Xbox controller in place of any device, which on a Deck is most likely its own.
    pub fn of(vendor: Option<u16>, product: Option<u16>, on_deck: bool) -> Family {
        match (vendor, product) {
            (Some(0x054C), _) => Family::PlayStation,
            (Some(0x28DE), Some(0x1205)) => Family::SteamDeck,
            _ if on_deck => Family::SteamDeck,
            _ => Family::Xbox,
        }
    }

    /// What a setting calls it, and its sprites.
    pub fn name(self) -> &'static str {
        match self {
            Family::Xbox => "xbox",
            Family::PlayStation => "playstation",
            Family::SteamDeck => "steamdeck",
        }
    }

    /// The sprite of `button`, whose Xbox name is `name`.
    pub fn sprite(self, name: &str) -> String {
        format!("{SHEET}:{}_{name}", self.name())
    }

    /// The character that stands for `button` in a text. It is one of Unicode's private ones, drawn from the family's font.
    pub fn symbol(self, button: Button) -> char {
        symbol(self as usize, button as usize)
    }
}

fn symbol(family: usize, button: usize) -> char {
    char::from_u32(FIRST_SYMBOL + (family * 16 + button) as u32).expect("a private character")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_has_a_picture_in_each_family() {
        let mut res = UiResources::empty();
        load(&mut res);
        for family in [Family::Xbox, Family::PlayStation, Family::SteamDeck] {
            for name in crate::controller::button_names() {
                let frame = res.sprites.first_frame(&family.sprite(name)).unwrap_or_else(|| panic!("{family:?} {name}"));
                let picture = crate::textures::picture(&frame.texture, file(&frame.texture).unwrap()).unwrap();
                assert_eq!((picture.width, picture.height), (SIZE, SIZE));
            }
        }
        for (font, bytes, _) in FONTS {
            assert_eq!(file(&format!("UI/Fonts/{font}")), Some(bytes));
        }
        assert!(file("UI/A.png").is_none());
    }

    #[test]
    fn every_button_has_a_character_that_draws() {
        let mut res = UiResources::empty();
        // The text's own font has to be there for any of it to draw: one of ours stands in for the game's.
        let loader = |name: &str| file(&format!("UI/Fonts/{name}")).or(Some(FONTS[0].1)).map(<[u8]>::to_vec);
        res.fonts = openstar_lua::openstar_ui::font::Fonts::new(Default::default(), loader);
        load(&mut res);
        let mut seen = std::collections::HashSet::new();
        for family in [Family::Xbox, Family::PlayStation, Family::SteamDeck] {
            for button in ORDER {
                let ch = family.symbol(button);
                assert!(seen.insert(ch));
                assert!(res.fonts.measure(&ch.to_string(), "").0 > 3.0, "{family:?} {button:?}");
            }
        }
    }

    #[test]
    fn a_device_is_of_its_makers_family() {
        assert_eq!(Family::of(Some(0x045E), Some(0x028E), false), Family::Xbox);
        assert_eq!(Family::of(Some(0x045E), Some(0x028E), true), Family::SteamDeck);
        assert_eq!(Family::of(Some(0x28DE), Some(0x1205), false), Family::SteamDeck);
        assert_eq!(Family::of(Some(0x054C), None, true), Family::PlayStation);
        assert_eq!(Family::of(None, None, false), Family::Xbox);
    }
}
