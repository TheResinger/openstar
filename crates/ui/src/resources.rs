//! The shared UI data a window tree draws with: colours, sprite sheets,
//! window templates, fonts and localised strings, loaded from the game data
//! the way the client's UI start-up does (path strings near 0x1409ed33e and
//! 0x140a16316 in `WildStar64.exe`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::color::ColorTable;
use crate::cursor::CursorTable;
use crate::font::{FontTable, Fonts};
use crate::sprite::{texture_path, SpriteLibrary};
use crate::template::{Templates, WindowTemplate};

/// The data path of the user's `Addons` folder, under which [`UiFiles`] has the user addons' files.
pub const USER_ADDONS: &str = "User/Addons";

/// Read access to the UI files (`ClientData`-relative, `/`-separated paths).
pub trait UiFiles {
    fn read(&self, path: &str) -> Option<Vec<u8>>;
    /// The files directly in `dir` (full paths), for the sprite-sheet globs.
    fn list(&self, dir: &str) -> Vec<String>;
}

pub const COLORS_FILE: &str = "UI/Assets/Docs/General/ApolloColors.xml";
pub const FONTS_FILE: &str = "UI/Assets/Docs/General/ApolloFonts.xml";
pub const CURSORS_FILE: &str = "UI/Assets/Docs/General/ApolloCursors.xml";
pub const TEMPLATE_FILES: &[&str; 2] = &[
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
    pub cursors: CursorTable,
    /// `LocalizedEnum` key → text (`TextId="CRB_Login"`, `Apollo.GetString`).
    pub strings: HashMap<String, String>,
    /// `LocalizedText` by id (`FUN_14034bdd0`).
    pub texts: Option<TextById>,
}

/// A look-up of the localised texts by their `LocalizedText` id.
pub type TextById = Rc<dyn Fn(u32) -> Option<String>>;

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
            cursors: CursorTable::default(),
            strings: HashMap::new(),
            texts: None,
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

        let mut cursors = CursorTable::default();
        match files.read(CURSORS_FILE).map(|b| cursors.load_xml(&text(&b))) {
            Some(Ok(n)) => log::debug!(target: "ui", "{n} cursors"),
            Some(Err(e)) => log::warn!(target: "ui", "{CURSORS_FILE}: {e}"),
            None => log::warn!(target: "ui", "{CURSORS_FILE} missing"),
        }

        let mut sprites = SpriteLibrary::new();
        let mut sheet_files: Vec<String> = SPRITE_DIRS
            .iter()
            .flat_map(|d| files.list(d))
            .filter(|p| p.to_ascii_lowercase().ends_with(".xml"))
            .collect();
        // The client's order: WindowTemplates.xml (FUN_14002a425), the sprite folders, each file read as a sheet
        // and as templates (FUN_1400e4e80), then ClientWindowTemplates.xml (0x1400e5406).
        let mut templates = Templates::default();
        let [first, last] = TEMPLATE_FILES;
        for path in std::iter::once(*first).chain(sheet_files.iter().map(String::as_str)).chain([*last]) {
            let Some(xml) = files.read(path).map(|b| text(&b)).filter(|x| x.contains("<WindowTemplate")) else { continue };
            if let Err(e) = templates.load_xml(&xml) {
                log::warn!(target: "ui", "{path}: {e}");
            }
        }
        sheet_files.push(CLIENT_SPRITES.to_owned());
        for path in &sheet_files {
            load_sheet_file(&mut sprites, files, path, None, None, &colors);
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
            cursors,
            strings: HashMap::new(),
            texts: None,
        }
    }

    /// Read the sprite sheet `named` by the addon in `folder` into the sheet `sheet` (`FUN_140109290`), one of the file's
    /// name with `None`.
    pub fn load_sprite_sheet(&mut self, files: &dyn UiFiles, named: &str, folder: Option<&str>, sheet: Option<&str>) {
        let path = named.trim().replace('\\', "/");
        let path = addon_file(files, folder, &path, &path).unwrap_or(path);
        load_sheet_file(&mut self.sprites, files, &path, folder, sheet, &self.colors);
    }

    /// Read the window templates in the file `named` by the addon in `folder` (`FUN_14010dd80`).
    pub fn load_templates(&mut self, files: &dyn UiFiles, named: &str, folder: Option<&str>) {
        let path = named.trim().replace('\\', "/");
        let path = addon_file(files, folder, &path, &path).unwrap_or(path);
        match files.read(&path).map(|b| self.templates.load_xml(&text(&b))) {
            Some(Ok(_)) => {}
            Some(Err(e)) => log::warn!(target: "ui", "window templates {path}: {e}"),
            None => log::warn!(target: "ui", "window templates {path} missing"),
        }
    }

    /// How far a `Border` window's client rect is inset by its template (left, top, right, bottom; FUN_1400cb960):
    /// the template's margins with `UseMargins`, else its border's thickness.
    pub fn template_margins(&self, name: &str) -> [f32; 4] {
        match self.templates.get(name) {
            Some(t) => t.margins.unwrap_or_else(|| self.border_size(t)),
            None => [0.0; 4],
        }
    }

    /// The thickness of `t`'s border on each side (left, top, right, bottom; FUN_14010cf80, FUN_14010d1c0,
    /// FUN_14010d0a0, FUN_14010d2f0): the single frame's outer segments, else the largest piece on that side.
    pub fn border_size(&self, t: &WindowTemplate) -> [f32; 4] {
        if let Some(frame) = &t.single_border_frame {
            return match self.sprites.first_frame(frame) {
                Some(f) => [f.x[1] - f.x[0], f.y[1] - f.y[0], f.x[5] - f.x[4], f.y[5] - f.y[4]],
                None => [0.0; 4],
            };
        }
        let size = |i: usize| t.border_pieces[i].as_deref().and_then(|s| self.sprites.cell_size(s)).unwrap_or((0.0, 0.0));
        let width = |p: [usize; 3]| p.into_iter().map(|i| size(i).0).fold(0.0, f32::max);
        let height = |p: [usize; 3]| p.into_iter().map(|i| size(i).1).fold(0.0, f32::max);
        [width([0, 6, 7]), height([0, 1, 2]), width([2, 3, 4]), height([4, 5, 6])]
    }

    /// The text for a `TextId` / `Apollo.GetString` key.
    pub fn string(&self, key: &str) -> Option<&str> {
        self.strings.get(key).map(String::as_str)
    }
}

/// The file of a sheet's texture `named` (`spec/rules/textures.md` §9): the archives' for `UI\` and `Map\`, else one under
/// the user's `Addons`, or in the `folder` of the addon that loads the sheet. The file is taken as named where there is
/// one, else with the extension `.tex` (`FUN_1400fe590`).
fn texture_file(files: &dyn UiFiles, folder: Option<&str>, named: &str) -> String {
    let path = named.trim().replace('\\', "/");
    let tex = texture_path(&path);
    // The archives have no `.tga` in either folder [data], so there is nothing to look for.
    addon_file(files, folder, &path, &tex).unwrap_or(tex)
}

/// Whether `path` is the archives', whatever addon names it (`FUN_1400fe2e0`), or has its place under [`USER_ADDONS`]
/// already.
fn has_its_place(path: &str) -> bool {
    ["ui/", "map/", "User/Addons/"].iter().any(|dir| path.get(..dir.len()).is_some_and(|p| p.eq_ignore_ascii_case(dir)))
}

/// The file `path` or `else_path` under the user's `Addons` or else in the addon's `folder`.
fn addon_file(files: &dyn UiFiles, folder: Option<&str>, path: &str, else_path: &str) -> Option<String> {
    if has_its_place(path) {
        return None;
    }
    [Some(USER_ADDONS), folder]
        .into_iter()
        .flatten()
        .flat_map(|dir| [format!("{dir}/{path}"), format!("{dir}/{else_path}")])
        .find(|file| files.read(file).is_some())
}

/// Read the file `path` into the sheet `named`, or into one of the file's name.
fn load_sheet_file(
    sprites: &mut SpriteLibrary,
    files: &dyn UiFiles,
    path: &str,
    folder: Option<&str>,
    named: Option<&str>,
    colors: &ColorTable,
) {
    // A sheet names the same few textures over and over.
    let known: RefCell<HashMap<String, String>> = RefCell::default();
    let texture = |named: &str| {
        let mut known = known.borrow_mut();
        known.entry(named.to_owned()).or_insert_with(|| texture_file(files, folder, named)).clone()
    };
    let file = path.rsplit('/').next().unwrap_or(path);
    let sheet = named.unwrap_or_else(|| file.rsplit_once('.').map_or(file, |(stem, _)| stem));
    match files.read(path).map(|b| sprites.load_sheet_with(sheet, &text(&b), colors, &texture)) {
        Some(Ok(loaded)) => {
            for mut folder in loaded.folders {
                let n = if has_its_place(&folder.path) {
                    sprites.add_folder(sheet, &folder, &files.list(&folder.path), &["tex"])
                } else {
                    // The client lists `.bmp` and `.tga` files only for a `Path` that spells out where the user's
                    // `Addons` folder is (`FUN_1401073a0`), which an addon cannot know. We take them with any, on
                    // purpose, so that a `Path` like a texture's works.
                    folder.path = format!("{USER_ADDONS}/{}", folder.path);
                    sprites.add_folder(sheet, &folder, &files.list(&folder.path), &["tex", "bmp", "tga"])
                };
                if n == 0 {
                    log::debug!(target: "ui", "sprite folder {} ({}) has no textures", folder.name, folder.path);
                }
            }
        }
        Some(Err(e)) => log::warn!(target: "ui", "sprite sheet {path}: {e}"),
        None => log::warn!(target: "ui", "sprite sheet {path} missing"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHEET: &str = r#"<Sprites><Folder Name="Icon_" Path="Plates\Icons"/>
        <Sprite Name="Bar"><Frame Texture="Bar.png" x5="4" y5="4"/></Sprite></Sprites>"#;

    struct Files(&'static [&'static str]);

    impl UiFiles for Files {
        fn read(&self, path: &str) -> Option<Vec<u8>> {
            self.0.contains(&path).then(|| match path.ends_with(".xml") {
                true => SHEET.into(),
                false => Vec::new(),
            })
        }

        fn list(&self, dir: &str) -> Vec<String> {
            let within = |f: &&&str| f.rsplit_once('/').is_some_and(|(d, _)| d == dir);
            self.0.iter().filter(within).map(|f| f.to_string()).collect()
        }
    }

    #[test]
    fn an_addon_s_textures_are_looked_for_in_the_addons_folder() {
        let files = Files(&[
            "User/Addons/Plates/Both.tga",
            "User/Addons/Plates/Both.tex",
            "User/Addons/Plates/Made.tex",
            "User/Addons/UI/Mine.tga",
        ]);
        let of = |named: &str| texture_file(&files, Some("User/Addons/Plates"), named);
        assert_eq!(of("Plates\\Both.tga"), "User/Addons/Plates/Both.tga");
        assert_eq!(of("Plates\\Made.tga"), "User/Addons/Plates/Made.tex");
        // In the addon's own folder, which it need not name.
        assert_eq!(of("Both.tga"), "User/Addons/Plates/Both.tga");
        assert_eq!(texture_file(&files, None, "Both.tga"), "Both.tex");
        // The game's own art stays in the archives.
        assert_eq!(of("UI\\Mine.tga"), "UI/Mine.tex");
        assert_eq!(of("Art\\Gone.tga"), "Art/Gone.tex");
    }

    #[test]
    fn an_addon_s_sheet_is_read_with_its_folders() {
        let files = Files(&[
            "User/Addons/Plates/Sheet.xml",
            "User/Addons/Plates/Bar.png",
            "User/Addons/Plates/Icons/One.tga",
            "User/Addons/Plates/Icons/Two.tex",
            "User/Addons/Plates/Icons/Three.png",
        ]);
        let folder = Some("User/Addons/Plates");
        // By its name in the addon's folder, and by its path under `Addons`.
        for (named, sheet) in [("Sheet.xml", Some("Mine")), ("Plates\\Sheet.xml", None)] {
            let mut res = UiResources::empty();
            res.load_sprite_sheet(&files, named, folder, sheet);
            let texture = |name: &str| res.sprites.first_frame(name).map(|f| f.texture.to_string());
            assert_eq!(texture("Bar").as_deref(), Some("User/Addons/Plates/Bar.png"));
            assert_eq!(texture("Icon_One").as_deref(), Some("User/Addons/Plates/Icons/One.tga"));
            assert_eq!(texture("Icon_Two").as_deref(), Some("User/Addons/Plates/Icons/Two.tex"));
            assert_eq!(texture("Icon_Three"), None, "no kind the client lists");
            assert!(res.sprites.has_sheet(sheet.unwrap_or("Sheet")));
        }
    }
}
