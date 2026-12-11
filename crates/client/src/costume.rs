//! Character costume assembly: turn a character's stored appearance into the
//! base body plus the per-slot pieces (face/eyes/ears/hair/tail) that make up
//! the visible figure, and composite the character's **skin atlas**. See
//! `CHARACTER_CUSTOMIZATION.md` for the data chain.
//!
//! The server character summary's `appearance` list already carries the resolved
//! `itemDisplayId` per body slot, so to DISPLAY a character we only need
//! `ItemDisplay.tbl` (not the full customization lookup chain, which is for the
//! create screen). When that list is empty (e.g. the offline dev roster), we
//! synthesize a sensible default per slot from `CharacterCustomization.tbl`.
//!
//! ## How WildStar actually textures skin (the component system)
//!
//! A character's skin is **one texture atlas**, not a per-submesh patchwork. The
//! atlas layout is data: `ComponentRegionRect` gives, for a race's
//! `componentLayoutId` (from `Race.tbl`) and each `ComponentRegion` (`Skin_Head`,
//! `Skin_Eye`, `Skin_Body`, …), the pixel rectangle that region occupies in the
//! atlas. Each source skin map ships pre-cropped to exactly that rectangle as a
//! `<stem>.<RegionEnumName>.tex` sibling (verified: `Skin_Head` = 704×384 = the
//! `(320,640)-(1024,1024)` rect of layout 2, `Skin_Eye` = 192×128, …). The client
//! composites those crops into the atlas, then binds the finished atlas to the
//! body AND every costume piece — each model's own UVs address the whole atlas
//! (a head model's submeshes sample the eye-rect, head-rect, body-rect, … of the
//! one atlas). Colour goes to the model's substitution slot 1, the normal map to
//! slot 2.
//!
//! So assembly is: pick the body + the attachment models, and build the colour
//! (slot 1) and normal (slot 2) atlases by compositing each body visual's region
//! crops over the body's own default skin atlas. No per-submesh region guessing
//! and no texture-name heuristics — the region rectangles are authoritative.

use std::collections::HashMap;

use openstar_net::Character;
use openstar_vfs::m3::Model;
use openstar_vfs::tbl::Tbl;
use openstar_vfs::tex;
use openstar_vfs::FileSystem;

/// Body customization slots (`ItemSlot.tbl` EnumName `Body*`).
mod slot {
    pub const BODY_SKIN: u16 = 24;
    pub const BODY_FACE: u16 = 25;
    pub const BODY_EYE: u16 = 26;
    pub const BODY_EAR: u16 = 27;
    pub const BODY_HAIR: u16 = 28;
    pub const BODY_TAIL: u16 = 30;
    /// Slots we assemble, in draw order (skin first as it seeds the atlas).
    pub const ALL: [u16; 6] = [BODY_SKIN, BODY_FACE, BODY_EYE, BODY_EAR, BODY_HAIR, BODY_TAIL];
}

/// A costume piece: a skinned model that rides the body skeleton. It is textured
/// from the character-wide [`SkinAtlas`] (its own embedded textures are dev
/// placeholders), so it carries no texture of its own.
pub struct Piece {
    pub slot: u16,
    pub model: Model,
}

/// The composited character skin, in the layout `ComponentRegionRect` defines for
/// the race. Bound to the body and every piece: `color` into substitution slot 1,
/// `normal` into slot 2. Both are tightly-packed RGBA8, `width * height * 4` bytes.
pub struct SkinAtlas {
    pub width: u32,
    pub height: u32,
    pub color: Vec<u8>,
    /// The composited normal atlas (substitution slot 2). Built here so the whole
    /// component system is in place, but not yet uploaded: the scene shader is a
    /// single-texture Lambert that lights from vertex normals and samples no normal
    /// map. Wire this into a second binding when the shader gains normal mapping.
    #[allow(dead_code)]
    pub normal: Vec<u8>,
}

/// The fully-assembled visible character: the base body, the composited skin
/// atlas bound to everything, and the attachment pieces.
pub struct Costume {
    pub body: Model,
    /// The character skin atlas, or `None` when it can't be built (then the body
    /// and pieces keep their embedded textures — a bare-skin fallback).
    pub skin: Option<SkinAtlas>,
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
        return Some(Costume { body, skin: None, pieces: Vec::new() });
    };

    let visuals = body_visuals(fs, ch);
    let skin = build_skin_atlas(fs, ch, &body, itd, &visuals);

    // Load the attachment models (face/ears/hair/tail). BodySkin and BodyEye have
    // no model of their own — they contribute only to the atlas (BodyEye paints
    // the eye region that the face model's eye submesh samples).
    let mut pieces = Vec::new();
    for &(slot_id, display_id) in &visuals {
        if slot_id == slot::BODY_SKIN || slot_id == slot::BODY_EYE {
            continue;
        }
        let Some(d) = ItemDisplayRow::lookup(itd, display_id) else { continue };
        let Some(stem) = d.skinned_model.as_deref() else { continue };
        let Some(path) = rewrite_skinned_path(stem) else {
            log::warn!("costume slot {slot_id}: can't resolve skinned model path {stem:?}");
            continue;
        };
        match load_model(fs, &path) {
            Some(model) => {
                log::info!("costume slot {slot_id}: model {path}");
                pieces.push(Piece { slot: slot_id, model });
            }
            None => log::warn!("costume slot {slot_id}: model {path} unavailable"),
        }
    }

    Some(Costume { body, skin, pieces })
}

// --- skin atlas compositing --------------------------------------------------

/// A pixel rectangle in the atlas, `[min, lim)` on each axis.
#[derive(Clone, Copy)]
struct Rect {
    min_x: u32,
    min_y: u32,
    lim_x: u32,
    lim_y: u32,
}

impl Rect {
    fn width(&self) -> u32 {
        self.lim_x.saturating_sub(self.min_x)
    }
    fn height(&self) -> u32 {
        self.lim_y.saturating_sub(self.min_y)
    }
}

/// Build the character's colour + normal skin atlas by compositing each body
/// visual's region crops over the body's own default skin atlas. `None` if the
/// region layout can't be resolved (callers fall back to embedded textures).
fn build_skin_atlas(
    fs: &FileSystem,
    ch: &Character,
    body: &Model,
    itd: &Tbl,
    visuals: &[(u16, u32)],
) -> Option<SkinAtlas> {
    let layout = component_layout_id(fs, ch.race, ch.sex)?;
    let rects = skin_region_rects(fs, layout)?;
    if rects.is_empty() {
        log::warn!("skin atlas: no skin regions for component layout {layout}");
        return None;
    }
    // The atlas spans the furthest extent any region reaches.
    let width = rects.values().map(|(_, r)| r.lim_x).max().unwrap_or(0);
    let height = rects.values().map(|(_, r)| r.lim_y).max().unwrap_or(0);
    if width == 0 || height == 0 {
        return None;
    }

    // Seed both atlases from the body's own embedded skin maps (a full-atlas
    // default for the race); fall back to a flat fill if they don't decode.
    let (base_color, base_normal) = body_embedded_maps(body);
    let mut color = base_layer(fs, base_color.as_deref(), width, height, [180, 150, 130, 255]);
    let mut normal = base_layer(fs, base_normal.as_deref(), width, height, [128, 128, 255, 255]);

    // Composite each body visual's region crops on top — but ONLY into the regions
    // that visual's ItemDisplay actually owns, per its `componentRegionFlags`
    // bitmask (region id `r` is owned iff bit `r` is set). This is essential:
    // a skin colour map ships a `.<Region>.tex` split for EVERY region (hair maps
    // carry an opaque-black `Skin_Body`/`Skin_Arm` split, eye maps carry a black
    // `Skin_Arm`, …), so without the gate a hair piece paints the whole body black.
    // The flags say a hair piece owns only Skin_Hair/Head/FacialHair, an eye only
    // Skin_Eye, the body skin only Skin_Body/Arm — so each crop lands where it should.
    //
    // Composite in a fixed slot order (skin first, then face/eye/ear, hair/tail
    // last) so an overlay that shares a region — e.g. a hairline's translucent
    // `Skin_Head` crop — always blends over the face rather than under it,
    // regardless of the order the server listed the visuals in.
    let mut ordered: Vec<(u16, u32)> = visuals.to_vec();
    ordered.sort_by_key(|(s, _)| slot::ALL.iter().position(|a| a == s).unwrap_or(usize::MAX));
    for &(slot_id, display_id) in &ordered {
        let Some(row) = ItemDisplayRow::lookup(itd, display_id) else { continue };
        // BodySkin is the base skin layer: its colour map defines the skin itself,
        // and some races author it with a zero alpha channel (alpha is unused for
        // the bottom layer). Composite it opaquely so the skin tone lands; overlays
        // (face/eye/hair) keep alpha blending so they layer over the skin.
        let is_body_skin = slot_id == slot::BODY_SKIN;
        let opaque = is_body_skin;
        for (region, &(region_id, rect)) in &rects {
            // Skip regions this display does not own.
            if row.region_flags & (1 << region_id) == 0 {
                continue;
            }
            // The core torso/limb skin (Skin_Body, Skin_Arm) is owned exclusively by
            // BodySkin. Overlays (hair/eye/face/ear/tail) are separate meshes textured
            // from their own regions; they still ship a `.Skin_Body.tex` split on disk
            // (opaque-black filler), and some races' flags even claim it (Aurin hair),
            // so without this guard that black filler would paint over the body.
            if !is_body_skin && (region == "Skin_Body" || region == "Skin_Arm") {
                continue;
            }
            if let Some(stem) = row.skin_color_map.as_deref() {
                overlay_region(fs, &mut color, width, height, stem, region, &rect, slot_id, "color", opaque);
            }
            if let Some(stem) = row.skin_normal_map.as_deref() {
                overlay_region(fs, &mut normal, width, height, stem, region, &rect, slot_id, "normal", false);
            }
        }
    }

    log::info!("skin atlas: {width}x{height}, layout {layout}, {} regions", rects.len());
    Some(SkinAtlas { width, height, color, normal })
}

/// Resolve one `<stem>.<region>.tex` crop and composite it into `rect`, if it
/// exists and its size matches the rect (a per-region crop) or the whole atlas (a
/// full-atlas map). Silently does nothing when the stem has no split for `region`.
#[allow(clippy::too_many_arguments)]
fn overlay_region(
    fs: &FileSystem,
    atlas: &mut [u8],
    aw: u32,
    ah: u32,
    stem: &str,
    region: &str,
    rect: &Rect,
    slot_id: u16,
    kind: &str,
    // Force the crop fully opaque (ignore its source alpha). Used for the base
    // skin layer, whose colour map some races author with a zero alpha channel.
    opaque: bool,
) {
    let Some(path) = resolve_region_split(fs, stem, region) else { return };
    let mut tex = match fs.read(&path).map(|b| tex::decode(&b)) {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => {
            log::warn!("skin atlas: decode {path} failed: {e}");
            return;
        }
        Err(e) => {
            log::warn!("skin atlas: read {path} failed: {e}");
            return;
        }
    };
    if opaque {
        for px in tex.rgba.chunks_exact_mut(4) {
            px[3] = 255;
        }
    }
    if tex.width == rect.width() && tex.height == rect.height() {
        blit(atlas, aw, &tex.rgba, tex.width, tex.height, rect.min_x, rect.min_y);
    } else if tex.width == aw && tex.height == ah {
        blit(atlas, aw, &tex.rgba, tex.width, tex.height, 0, 0);
    } else {
        log::warn!(
            "skin atlas: slot {slot_id} {kind} {region} is {}x{}, expected {}x{} (rect) or {aw}x{ah} (atlas); skipped",
            tex.width, tex.height, rect.width(), rect.height()
        );
    }
}

/// Alpha-over `src` (RGBA, `sw * sh`) onto `dst` (RGBA, row pitch `dw`) at
/// `(x0, y0)`. Opaque source pixels replace; translucent ones blend (so an
/// overlay crop that owns a region overwrites it, while a detail layer blends).
fn blit(dst: &mut [u8], dw: u32, src: &[u8], sw: u32, sh: u32, x0: u32, y0: u32) {
    for y in 0..sh {
        for x in 0..sw {
            let si = ((y * sw + x) * 4) as usize;
            let Some(sp) = src.get(si..si + 4) else { continue };
            let a = sp[3] as u32;
            let di = (((y0 + y) * dw + (x0 + x)) * 4) as usize;
            let Some(dp) = dst.get_mut(di..di + 4) else { continue };
            if a == 255 {
                dp.copy_from_slice(sp);
            } else if a != 0 {
                for c in 0..3 {
                    dp[c] = ((sp[c] as u32 * a + dp[c] as u32 * (255 - a)) / 255) as u8;
                }
                dp[3] = dp[3].max(sp[3]);
            }
        }
    }
}

/// A full-atlas base layer: decode `path` into a `width * height` RGBA buffer, or
/// a flat `fill` when it's absent or the wrong size.
fn base_layer(fs: &FileSystem, path: Option<&str>, width: u32, height: u32, fill: [u8; 4]) -> Vec<u8> {
    let flat = || fill.iter().copied().cycle().take((width * height * 4) as usize).collect::<Vec<u8>>();
    let Some(path) = path else { return flat() };
    match fs.read(path).map(|b| tex::decode(&b)) {
        Ok(Ok(t)) if t.width == width && t.height == height => t.rgba,
        Ok(Ok(t)) => {
            // Decodes, but not atlas-sized: start flat and blit it where it fits.
            let mut base = flat();
            blit(&mut base, width, &t.rgba, t.width.min(width), t.height.min(height), 0, 0);
            base
        }
        _ => flat(),
    }
}

/// The body model's embedded skin colour (substitution slot 1) and normal (slot
/// 2) texture paths — the race's default full-atlas maps, used to seed the atlas.
fn body_embedded_maps(body: &Model) -> (Option<String>, Option<String>) {
    for mat in &body.materials {
        let Some(layer) = mat.layers.first() else { continue };
        let color = layer
            .texture_a
            .and_then(|i| body.textures.get(i))
            .map(|t| qualify(&t.path));
        if color.is_none() {
            continue;
        }
        let normal = layer
            .texture_b
            .and_then(|i| body.textures.get(i))
            .map(|t| qualify(&t.path));
        return (color, normal);
    }
    (None, None)
}

/// The race/sex's `componentLayoutId` from `Race.tbl` (sex 0 = male, 1 = female).
fn component_layout_id(fs: &FileSystem, race_id: u8, sex: u8) -> Option<u32> {
    let race = read_tbl(fs, "ClientData://DB/Race.tbl")?;
    let record = race.record_for_id(race_id as u32)?;
    let field = race.field_index(if sex == 1 {
        "componentLayoutIdFemale"
    } else {
        "componentLayoutIdMale"
    })?;
    Some(race.get_uint(record, field))
}

/// The skin regions of a component layout: `ComponentRegion` EnumName →
/// `(regionId, Rect)` from `ComponentRegionRect` for this `componentLayoutId`.
/// The id is kept so a visual's `componentRegionFlags` can gate which regions it
/// owns. Only regions whose `componentMap` is 0 (the skin component) are included
/// — armor, guild and hoverboard regions share the tables but are textured elsewhere.
fn skin_region_rects(fs: &FileSystem, layout: u32) -> Option<HashMap<String, (u32, Rect)>> {
    let region = read_tbl(fs, "ClientData://DB/ComponentRegion.tbl")?;
    let rect = read_tbl(fs, "ClientData://DB/ComponentRegionRect.tbl")?;

    // regionId → (EnumName, is-skin) from ComponentRegion.
    let (r_id, r_name, r_map) = (
        region.field_index("ID")?,
        region.field_index("EnumName")?,
        region.field_index("componentMap")?,
    );
    let mut region_name: HashMap<u32, (String, bool)> = HashMap::new();
    for i in 0..region.record_count() {
        let id = region.get_uint(i, r_id);
        let name = region.get_string(i, r_name);
        let is_skin = region.get_uint(i, r_map) == 0;
        if !name.is_empty() {
            region_name.insert(id, (name, is_skin));
        }
    }

    let (f_region, f_layout, f_minx, f_miny, f_limx, f_limy) = (
        rect.field_index("regionId")?,
        rect.field_index("componentLayoutId")?,
        rect.field_index("rectMinX")?,
        rect.field_index("rectMinY")?,
        rect.field_index("rectLimX")?,
        rect.field_index("rectLimY")?,
    );
    let mut out = HashMap::new();
    for i in 0..rect.record_count() {
        if rect.get_uint(i, f_layout) != layout {
            continue;
        }
        let rid = rect.get_uint(i, f_region);
        let Some((name, is_skin)) = region_name.get(&rid) else { continue };
        if !is_skin {
            continue;
        }
        out.insert(
            name.clone(),
            (
                rid,
                Rect {
                    min_x: rect.get_uint(i, f_minx),
                    min_y: rect.get_uint(i, f_miny),
                    lim_x: rect.get_uint(i, f_limx),
                    lim_y: rect.get_uint(i, f_limy),
                },
            ),
        );
    }
    Some(out)
}

/// Resolve a skin map stem to its `<stem>.<region>.tex` region crop, or `None` if
/// the stem has no split for that region. The stored stem usually already carries
/// the `_{Race}_{Sex}` token (`CHR_Human_M_Face_01_Color.tex`); when it doesn't
/// (some races store a token-less stem), we insert the token read from the stem's
/// own `Character/<Race>/<Male|Female>/` folders before the `_Color`/`_Normal`
/// suffix. Both lookups are exact (the VFS is case-insensitive) — no fuzzy
/// name/size matching.
fn resolve_region_split(fs: &FileSystem, stem: &str, region: &str) -> Option<String> {
    let qualified = qualify(stem);
    let dot = qualified.rfind('.')?;
    let base = &qualified[..dot];
    let direct = format!("{base}.{region}.tex");
    if fs.find(&direct).is_some() {
        return Some(direct);
    }
    let token = race_sex_token(&qualified)?;
    let lower = base.to_ascii_lowercase();
    for suffix in ["_color", "_normal"] {
        if let Some(pos) = lower.rfind(suffix) {
            let candidate = format!("{}{token}{}.{region}.tex", &base[..pos], &base[pos..]);
            if fs.find(&candidate).is_some() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Build the `_{Race}_{M|F}` filename token from a `Character/<Race>/<Male|Female>`
/// path, matching the on-disk texture naming for stems that omit it.
fn race_sex_token(qualified: &str) -> Option<String> {
    let lower = qualified.to_ascii_lowercase();
    let after = lower.find("character/").map(|i| i + "character/".len())?;
    let mut segs = qualified[after..].split('/');
    let race = segs.next()?;
    let sex = match segs.next()?.to_ascii_lowercase().as_str() {
        "male" => "M",
        "female" => "F",
        _ => return None,
    };
    Some(format!("_{race}_{sex}"))
}

// --- visuals / defaults ------------------------------------------------------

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

/// The `ItemDisplay` fields a body piece needs: its skinned model and its skin
/// colour (slot 1) / normal (slot 2) maps.
struct ItemDisplayRow {
    skinned_model: Option<String>,
    skin_color_map: Option<String>,
    skin_normal_map: Option<String>,
    /// Which skin regions this display owns, as a bitmask over `ComponentRegion`
    /// ids (region `r` is owned iff bit `r` is set). Gates atlas compositing so a
    /// piece only paints the regions it provides (a hair → Skin_Hair/Head, not the
    /// opaque-black Skin_Body split it also ships on disk).
    region_flags: u32,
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
        let region_flags = itd
            .field_index("componentRegionFlags")
            .map(|f| itd.get_uint(rec, f))
            .unwrap_or(u32::MAX); // no flags field → own everything (old behaviour)
        Some(ItemDisplayRow {
            skinned_model,
            skin_color_map: get("skinColorMap"),
            skin_normal_map: get("skinNormalMap"),
            region_flags,
        })
    }
}

// --- paths / io --------------------------------------------------------------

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
///
/// Some races' stems already carry that token (e.g. Granok faces store
/// `Face_08_Granok_F.M3`, Aurin hair stores `Hair_04_aurin_F.M3`). Appending it
/// again would double it into a nonexistent file (`Face_08_Granok_F_Granok_F.m3`),
/// so when the base already ends with the token we leave it as-is. The match is
/// case-insensitive (the VFS lookup is too), covering stems like `aurin_F`.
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
    let token = format!("_{race}_{sex_letter}");
    if base.to_ascii_lowercase().ends_with(&token.to_ascii_lowercase()) {
        Some(qualify(&format!("{base}.m3")))
    } else {
        Some(qualify(&format!("{base}{token}.m3")))
    }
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
    fn does_not_double_an_existing_race_sex_token() {
        // Granok/Aurin stems already carry the `_{Race}_{Sex}` token; it must not
        // be appended a second time (which produced the missing-file warnings).
        assert_eq!(
            rewrite_skinned_path("Art\\Character\\Granok\\Male\\Heads\\Face_05_Granok_M.M3")
                .as_deref(),
            Some("ClientData://Art/Character/Granok/Male/Heads/Face_05_Granok_M.m3")
        );
        // Case-insensitive: the stem's lowercase `aurin_F` token still matches.
        assert_eq!(
            rewrite_skinned_path("Art\\Character\\Aurin\\Female\\Heads\\Hair_04_aurin_F.M3")
                .as_deref(),
            Some("ClientData://Art/Character/Aurin/Female/Heads/Hair_04_aurin_F.m3")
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
    fn race_sex_token_from_character_path() {
        assert_eq!(
            race_sex_token("ClientData://Art/Character/Aurin/Female/Textures/chr_face_Color.tex")
                .as_deref(),
            Some("_Aurin_F"),
        );
        assert_eq!(race_sex_token("ClientData://Art/Misc/Thing.tex"), None);
    }

    #[test]
    fn blit_replaces_opaque_and_blends_translucent() {
        // 2×1 destination, overwrite the left pixel opaque, blend the right 50%.
        let mut dst = vec![0u8; 2 * 1 * 4];
        let src = [10, 20, 30, 255, 100, 100, 100, 128];
        blit(&mut dst, 2, &src, 2, 1, 0, 0);
        assert_eq!(&dst[0..4], &[10, 20, 30, 255]); // opaque replace
        // 100 * 128/255 ≈ 50 over a 0 background.
        assert_eq!(dst[4], 50);
        assert_eq!(dst[7], 128);
    }

    #[test]
    fn blit_crops_into_a_subrect_without_touching_neighbours() {
        // 2×2 atlas; write a 1×1 opaque pixel at (1,1) only.
        let mut dst = vec![0u8; 2 * 2 * 4];
        let src = [9, 9, 9, 255];
        blit(&mut dst, 2, &src, 1, 1, 1, 1);
        assert_eq!(&dst[0..12], &[0; 12]); // first three pixels untouched
        assert_eq!(&dst[12..16], &[9, 9, 9, 255]); // (1,1) written
    }
}
