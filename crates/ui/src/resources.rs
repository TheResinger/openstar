//! The shared UI data a window tree draws with: colours, sprite sheets,
//! window templates, fonts and localised strings, loaded from the game data
//! the way the client's UI start-up does (path strings near 0x1409ed33e and
//! 0x140a16316 in `WildStar64.exe`).

use std::collections::HashMap;

use crate::color::ColorTable;
use crate::font::{FontTable, Fonts};
use crate::sprite::SpriteLibrary;
use crate::template::Templates;

/// Read access to the UI files (`ClientData`-relative, `/`-separated paths).
pub trait UiFiles {
    fn read(&self, path: &str) -> Option<Vec<u8>>;
    /// The files directly in `dir` (full paths), for the sprite-sheet globs.
    fn list(&self, dir: &str) -> Vec<String>;
}

pub const COLORS_FILE: &str = "UI/Assets/Docs/General/ApolloColors.xml";
pub const FONTS_FILE: &str = "UI/Assets/Docs/General/ApolloFonts.xml";
pub const TEMPLATE_FILES: &[&str] = &[
    "UI/Assets/Docs/General/WindowTemplates.xml",
    "UI/ClientWindowTemplates.xml",
];
/// Sprite sheets: these folders' `*.xml`, plus `UI/ClientSprites.xml`.
pub const SPRITE_DIRS: &[&str] = &["UI/SpriteDocs", "UI/Assets/Docs/Sprites"];
pub const CLIENT_SPRITES: &str = "UI/ClientSprites.xml";
pub const FONT_DIR: &str = "UI/Fonts";

pub struct UiResources {
    pub colors: ColorTable,
    pub sprites: SpriteLibrary,
    pub templates: Templates,
    pub fonts: Fonts,
    /// `LocalizedEnum` key → text (`TextId="CRB_Login"`, `Apollo.GetString`).
    pub strings: HashMap<String, String>,
}

fn text(bytes: &[u8]) -> String {
    // The UI XML is UTF-8 (some files with a BOM).
    String::from_utf8_lossy(bytes).into_owned()
}

impl UiResources {
    /// Resources with nothing loaded (tests, and running without game data).
    pub fn empty() -> Self {
        Self {
            colors: ColorTable::new(),
            sprites: SpriteLibrary::new(),
            templates: Templates::default(),
            fonts: Fonts::new(FontTable::default(), |_| None),
            strings: HashMap::new(),
        }
    }

    /// Load everything from `files`. Missing or malformed files are logged
    /// and skipped. `font_reader` reads `UI/Fonts/<file>` on demand.
    pub fn load(files: &dyn UiFiles, font_reader: impl Fn(&str) -> Option<Vec<u8>> + 'static) -> Self {
        let mut colors = ColorTable::new();
        match files.read(COLORS_FILE).map(|b| colors.load_xml(&text(&b))) {
            Some(Ok(n)) => log::debug!(target: "ui", "{n} named colours"),
            Some(Err(e)) => log::warn!(target: "ui", "{COLORS_FILE}: {e}"),
            None => log::warn!(target: "ui", "{COLORS_FILE} missing"),
        }

        let mut font_table = FontTable::default();
        match files.read(FONTS_FILE).map(|b| font_table.load_xml(&text(&b))) {
            Some(Ok(n)) => log::debug!(target: "ui", "{n} fonts"),
            Some(Err(e)) => log::warn!(target: "ui", "{FONTS_FILE}: {e}"),
            None => log::warn!(target: "ui", "{FONTS_FILE} missing"),
        }

        let mut templates = Templates::default();
        for path in TEMPLATE_FILES {
            if let Some(Err(e)) = files.read(path).map(|b| templates.load_xml(&text(&b))) {
                log::warn!(target: "ui", "{path}: {e}");
            }
        }

        let mut sprites = SpriteLibrary::new();
        let mut sheet_files: Vec<String> = SPRITE_DIRS
            .iter()
            .flat_map(|d| files.list(d))
            .filter(|p| p.to_ascii_lowercase().ends_with(".xml"))
            .collect();
        sheet_files.push(CLIENT_SPRITES.to_owned());
        for path in &sheet_files {
            load_sheet_file(&mut sprites, files, path, &colors);
        }
        log::info!(
            target: "ui",
            "UI resources: {} sprite(s) in {} sheet(s)",
            sprites.sprite_count(),
            sprites.sheet_count()
        );

        Self {
            colors,
            sprites,
            templates,
            fonts: Fonts::new(font_table, font_reader),
            strings: HashMap::new(),
        }
    }

    /// Load an addon's `<SpriteXMLFile>` (or any sheet) by path.
    pub fn load_sprite_sheet(&mut self, files: &dyn UiFiles, path: &str) {
        load_sheet_file(&mut self.sprites, files, path, &self.colors);
    }

    /// The text for a `TextId` / `Apollo.GetString` key.
    pub fn string(&self, key: &str) -> Option<&str> {
        self.strings.get(key).map(String::as_str)
    }
}

fn load_sheet_file(sprites: &mut SpriteLibrary, files: &dyn UiFiles, path: &str, colors: &ColorTable) {
    let sheet = path
        .rsplit('/')
        .next()
        .unwrap_or(path)
        .trim_end_matches(".xml")
        .trim_end_matches(".XML");
    match files.read(path).map(|b| sprites.load_sheet(sheet, &text(&b), colors)) {
        Some(Ok(loaded)) => {
            for folder in &loaded.folders {
                let listed = files.list(&folder.path);
                let n = sprites.add_folder(sheet, folder, listed.iter().map(String::as_str));
                if n == 0 {
                    log::debug!(target: "ui", "sprite folder {} ({}) has no textures", folder.name, folder.path);
                }
            }
        }
        Some(Err(e)) => log::warn!(target: "ui", "sprite sheet {path}: {e}"),
        None => log::warn!(target: "ui", "sprite sheet {path} missing"),
    }
}
