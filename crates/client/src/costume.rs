//! Character costume assembly: turn a character's stored appearance into the
//! base body plus the per-slot pieces (face/eyes/ears/hair/tail) that make up
//! the visible figure. See `CHARACTER_CUSTOMIZATION.md` for the data chain.
//!
//! The server character summary's `appearance` list already carries the resolved
//! `itemDisplayId` per body slot, so to DISPLAY a character we only need
//! `ItemDisplay.tbl` (not the full customization lookup chain, which is for the
//! create screen). When that list is empty (e.g. the offline dev roster), we
//! synthesize a sensible default per slot from `CharacterCustomization.tbl`.

use openstar_net::Character;
use openstar_vfs::m3::Model;
use openstar_vfs::tbl::Tbl;
use openstar_vfs::FileSystem;

/// Body customization slots (`ItemSlot.tbl` EnumName `Body*`).
mod slot {
    pub const BODY_SKIN: u16 = 24;
    pub const BODY_FACE: u16 = 25;
    pub const BODY_EYE: u16 = 26;
    pub const BODY_EAR: u16 = 27;
    pub const BODY_HAIR: u16 = 28;
    pub const BODY_TAIL: u16 = 30;
    /// Slots we assemble, in draw order (skin first as it textures the body).
    pub const ALL: [u16; 6] = [BODY_SKIN, BODY_FACE, BODY_EYE, BODY_EAR, BODY_HAIR, BODY_TAIL];
}

/// A costume piece: a skinned model that rides the body skeleton, plus the
/// texture `ItemDisplay` says to paint it with (its own material texture is a
/// dev placeholder).
pub struct Piece {
    pub slot: u16,
    pub model: Model,
    /// VFS-qualified diffuse texture that overrides the model's placeholder.
    pub texture: Option<String>,
}

/// The fully-assembled visible character: the base body, an optional skin
/// texture override for it, and the attachment pieces.
pub struct Costume {
    pub body: Model,
    pub body_texture: Option<String>,
    pub pieces: Vec<Piece>,
}

/// Assemble `ch`'s visible costume from the mounted game data, or `None` if the
/// base body can't be resolved. Missing pieces are logged and skipped — the body
/// still shows.
pub fn assemble(fs: &FileSystem, ch: &Character) -> Option<Costume> {
    let body_path = resolve_body_path(fs, ch.race, ch.sex)?;
    let body = load_model(fs, &body_path)?;

    let item_display = read_tbl(fs, "ClientData://DB/ItemDisplay.tbl");
    let Some(itd) = &item_display else {
        log::warn!("ItemDisplay.tbl unavailable; showing bare body");
        return Some(Costume { body, body_texture: None, pieces: Vec::new() });
    };

    let visuals = body_visuals(fs, ch);
    let tex_index = TexIndex::build(fs);
    let mut pieces = Vec::new();
    for (slot_id, display_id) in visuals {
        // The base body already renders with its own (working) skin texture, so we
        // only assemble the attachment slots; the BodySkin texture swap needs the
        // multi-region split and is deferred.
        if slot_id == slot::BODY_SKIN {
            continue;
        }
        let Some(d) = ItemDisplayRow::lookup(itd, display_id) else {
            continue;
        };
        let Some(stem) = d.skinned_model.as_deref() else {
            continue;
        };
        let Some(path) = rewrite_skinned_path(stem) else {
            log::warn!("costume slot {slot_id}: can't resolve skinned model path {stem:?}");
            continue;
        };
        match load_model(fs, &path) {
            Some(model) => {
                log::info!("costume slot {slot_id}: model {path}");
                let texture = d
                    .skin_color_map
                    .as_deref()
                    .and_then(|m| tex_index.resolve(m, slot_id));
                pieces.push(Piece { slot: slot_id, model, texture })
            }
            None => log::warn!("costume slot {slot_id}: model {path} unavailable"),
        }
    }

    Some(Costume { body, body_texture: None, pieces })
}

/// The (slot, displayId) pairs to assemble: the character's own appearance body
/// visuals if present, otherwise a default per slot from `CharacterCustomization`.
fn body_visuals(fs: &FileSystem, ch: &Character) -> Vec<(u16, u32)> {
    let from_appearance: Vec<(u16, u32)> = ch
        .appearance
        .iter()
        .filter(|v| slot::ALL.contains(&v.slot))
        .map(|v| (v.slot, v.display_id))
        .collect();
    if !from_appearance.is_empty() {
        return from_appearance;
    }
    log::info!("character has no appearance visuals; using CharacterCustomization defaults");
    default_visuals(fs, ch.race, ch.sex)
}

/// A default display id per body slot for a race/sex, taken from the first
/// matching `CharacterCustomization` row. Used for the offline dev roster and as
/// a fallback for slots the server omitted.
fn default_visuals(fs: &FileSystem, race: u8, sex: u8) -> Vec<(u16, u32)> {
    let Some(cc) = read_tbl(fs, "ClientData://DB/CharacterCustomization.tbl") else {
        return Vec::new();
    };
    let (Some(f_race), Some(f_gender), Some(f_slot), Some(f_display)) = (
        cc.field_index("raceId"),
        cc.field_index("gender"),
        cc.field_index("itemSlotId"),
        cc.field_index("itemDisplayId"),
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for &want_slot in &slot::ALL {
        for r in 0..cc.record_count() {
            if cc.get_uint(r, f_race) == race as u32
                && cc.get_uint(r, f_gender) == sex as u32
                && cc.get_uint(r, f_slot) == want_slot as u32
            {
                let display = cc.get_uint(r, f_display);
                if display != 0 {
                    out.push((want_slot, display));
                    break;
                }
            }
        }
    }
    out
}

/// The `ItemDisplay` fields a body piece needs.
struct ItemDisplayRow {
    skinned_model: Option<String>,
    skin_color_map: Option<String>,
}

impl ItemDisplayRow {
    fn lookup(itd: &Tbl, display_id: u32) -> Option<ItemDisplayRow> {
        let rec = itd.record_for_id(display_id)?;
        let get = |name: &str| -> Option<String> {
            let v = itd.get_string(rec, itd.field_index(name)?);
            (!v.is_empty()).then_some(v)
        };
        // Prefer the full-detail skinned model; fall back to the `L` variant.
        let skinned_model = get("skinnedModel").or_else(|| get("skinnedModelL"));
        let skin_color_map = get("skinColorMap");
        Some(ItemDisplayRow { skinned_model, skin_color_map })
    }
}

/// An index of the mounted `.tex` files under `Art/Character`, used to expand a
/// texture STEM into the real file. `ItemDisplay.skinColorMap` stores a stem like
/// `…\CHR_Human_M_Face_01_Color.tex`, but the real textures are split per body
/// region with a `.<Region>.tex` suffix (`…CHR_Human_M_Face_01_Color.Skin_Head.tex`,
/// `.Skin_Body.tex`, `.Skin_Eye.tex`, …). We pick the region that matches the slot.
struct TexIndex {
    /// (qualified path, lowercased path, size) for each character `.tex`.
    files: Vec<(String, String, u64)>,
}

impl TexIndex {
    fn build(fs: &FileSystem) -> TexIndex {
        let mut files = Vec::new();
        for archive in fs.archives() {
            for (path, file) in archive.walk() {
                let plower = path.to_ascii_lowercase();
                if plower.ends_with(".tex") && plower.contains("character/") {
                    let qualified = format!("{}://{}", archive.name(), path);
                    let lower = qualified.to_ascii_lowercase();
                    files.push((qualified, lower, file.uncompressed_size as u64));
                }
            }
        }
        TexIndex { files }
    }

    /// Expand `stem` to the best region texture for `slot`, or `None` if nothing
    /// matches. The real file lives in the stem's own directory and its name
    /// contains the stem's base (minus the `_Color` suffix) — but may also carry a
    /// `_{race}_{sex}` token the stem omits, so we match loosely by directory +
    /// name substring rather than an exact prefix. Among the matches we prefer the
    /// region whose name fits the slot (Face→Head, Eye→Eye, …), else the largest.
    fn resolve(&self, stem: &str, slot: u16) -> Option<String> {
        let qualified = qualify(stem).to_ascii_lowercase();
        let base = &qualified[..qualified.rfind('.').unwrap_or(qualified.len())];
        let name_start = base.rfind('/').map(|i| i + 1).unwrap_or(0);
        let dir = &base[..name_start];
        let name = &base[name_start..];
        let name_key = name.strip_suffix("_color").unwrap_or(name);
        let keyword = match slot {
            slot::BODY_FACE => "head",
            slot::BODY_EYE => "eye",
            slot::BODY_EAR => "ear",
            slot::BODY_HAIR => "hair",
            slot::BODY_TAIL => "tail",
            _ => "",
        };
        let mut best: Option<(&str, u64, bool)> = None; // (path, size, matches_keyword)
        for (path, lower, size) in &self.files {
            if !lower.starts_with(dir) {
                continue;
            }
            let fname = &lower[dir.len()..];
            if !fname.contains(name_key) {
                continue;
            }
            // We want the colour/albedo map, not the normal/mask/dye companions.
            if fname.contains("_normal") || fname.contains("_mask") || fname.contains("_dye") {
                continue;
            }
            let matches = !keyword.is_empty() && fname.contains(keyword);
            let better = match best {
                None => true,
                // Keyword matches win; otherwise the larger file wins.
                Some((_, bsize, bmatch)) => (matches, *size) > (bmatch, bsize),
            };
            if better {
                best = Some((path.as_str(), *size, matches));
            }
        }
        best.map(|(p, _, _)| p.to_string())
    }
}

/// Resolve a character's base body model path from `Race.tbl` (race id → record;
/// male/female asset path by sex, 0 = male, 1 = female).
pub fn resolve_body_path(fs: &FileSystem, race_id: u8, sex: u8) -> Option<String> {
    let race = read_tbl(fs, "ClientData://DB/Race.tbl")?;
    let record = race.record_for_id(race_id as u32)?;
    let field = race.field_index(if sex == 1 { "femaleAssetPath" } else { "maleAssetPath" })?;
    let raw = race.get_string(record, field);
    (!raw.is_empty()).then(|| qualify(&raw))
}

/// Rewrite an `ItemDisplay.skinnedModel` stem into the real on-disk VFS path. The
/// table stores e.g. `Art\Character\Human\Male\Heads\Face_01.M3`, but the file is
/// `Face_01_Human_M.m3` — the stem gets a `_{Race}_{SexLetter}` token inserted
/// before the extension, with Race/Sex read from the path's own folders
/// (`Character/<Race>/<Male|Female>/...`).
fn rewrite_skinned_path(stem: &str) -> Option<String> {
    let norm = stem.replace('\\', "/");
    let lower = norm.to_ascii_lowercase();
    let after = lower.find("character/").map(|i| i + "character/".len())?;
    let mut segs = norm[after..].split('/');
    let race = segs.next()?;
    let sex_word = segs.next()?;
    let sex_letter = match sex_word.to_ascii_lowercase().as_str() {
        "male" => "M",
        "female" => "F",
        _ => return None,
    };
    let dot = norm.rfind('.')?;
    let (base, _ext) = norm.split_at(dot);
    Some(qualify(&format!("{base}_{race}_{sex_letter}.m3")))
}

/// Turn an archive-relative asset path (backslashes, no prefix) into a
/// VFS-qualified path (`ClientData://...`, forward slashes).
fn qualify(path: &str) -> String {
    let norm = path.replace('\\', "/");
    if norm.contains("://") {
        norm
    } else {
        format!("ClientData://{norm}")
    }
}

fn read_tbl(fs: &FileSystem, path: &str) -> Option<Tbl> {
    let bytes = fs.read(path).ok()?;
    Tbl::parse(&bytes).ok()
}

fn load_model(fs: &FileSystem, path: &str) -> Option<Model> {
    match fs.read(path).map(|b| Model::parse(&b)) {
        Ok(Ok(model)) => Some(model),
        Ok(Err(e)) => {
            log::warn!("model {path} parse failed: {e}");
            None
        }
        Err(e) => {
            log::warn!("model {path} unavailable: {e}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_head_path_with_race_sex_token() {
        assert_eq!(
            rewrite_skinned_path("Art\\Character\\Human\\Male\\Heads\\Face_01.M3").as_deref(),
            Some("ClientData://Art/Character/Human/Male/Heads/Face_01_Human_M.m3")
        );
        assert_eq!(
            rewrite_skinned_path("Art\\Character\\Aurin\\Female\\Heads\\Hair_03.M3").as_deref(),
            Some("ClientData://Art/Character/Aurin/Female/Heads/Hair_03_Aurin_F.m3")
        );
    }

    #[test]
    fn rejects_paths_without_sex_folder() {
        assert_eq!(rewrite_skinned_path("Art\\Misc\\Thing.M3"), None);
    }

    #[test]
    fn qualify_is_idempotent_and_normalizes_slashes() {
        assert_eq!(qualify("Art\\Foo\\Bar.tex"), "ClientData://Art/Foo/Bar.tex");
        assert_eq!(qualify("ClientData://Art/Foo.tex"), "ClientData://Art/Foo.tex");
    }

    #[test]
    fn tex_index_resolves_stem_to_region_color_map() {
        // The stem's bogus extension and the `_{race}_{sex}` token the stem may
        // omit are both handled; normal/mask maps are rejected; slot picks region.
        let idx = TexIndex {
            files: vec![
                mk("ClientData://Art/Character/Human/Male/Textures/CHR_Human_M_Face_01_Color.Skin_Head.tex", 37584),
                mk("ClientData://Art/Character/Human/Male/Textures/CHR_Human_M_Face_01_Normal.Skin_Head.tex", 90000),
                mk("ClientData://Art/Character/Aurin/Female/Textures/chr_face_default_01_aurin_f_color.Skin_Head.tex", 29872),
            ],
        };
        assert_eq!(
            idx.resolve("Art\\Character\\Human\\Male\\Textures\\CHR_Human_M_Face_01_Color.tex", slot::BODY_FACE)
                .as_deref(),
            Some("ClientData://Art/Character/Human/Male/Textures/CHR_Human_M_Face_01_Color.Skin_Head.tex"),
        );
        // Token-less stem still finds the `_aurin_f_` file in the same directory.
        assert_eq!(
            idx.resolve("Art\\Character\\Aurin\\Female\\Textures\\chr_face_default_01_Color.tex", slot::BODY_FACE)
                .as_deref(),
            Some("ClientData://Art/Character/Aurin/Female/Textures/chr_face_default_01_aurin_f_color.Skin_Head.tex"),
        );
    }

    fn mk(path: &str, size: u64) -> (String, String, u64) {
        (path.to_string(), path.to_ascii_lowercase(), size)
    }
}
