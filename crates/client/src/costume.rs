//! Character costume assembly: turn a character's stored appearance into the
//! base body plus the per-slot pieces (face/eyes/ears/hair/tail) that make up
//! the visible figure, and composite the character's **skin atlas**. See
//! `docs/CHARACTERS.md` for the data chain.
//!
//! The server character summary's `appearance` list already carries the resolved
//! `itemDisplayId` per body slot, so to DISPLAY a character we only need
//! `ItemDisplay.tbl` (not the full customization lookup chain, which is for the
//! create screen: [`customized`]). When that list has no skin, the character gets
//! the looks a new one of its race and sex begins with.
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
//!
//! Gear works the same way on a second atlas: the armour regions
//! (`ComponentRegion.componentMap` 1, `Armor_Chest`, `Armor_Boots`, …) are laid
//! out by their own component layout, and each armour display's `armorColorMap`
//! / `armorNormalMap` ship as `<stem>.<Region>.tex` crops. Armour models address
//! that atlas through substitution slots 5 (colour) and 6 (normal). Their models
//! are named without the wearer: `AMR_..._Chest.M3` is stored per race and sex as
//! `AMR_..._Chest_Mordesh_M.m3`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

use openstar_net::Character;
use openstar_vfs::m3::{Bone, Model};
use openstar_vfs::tbl::Tbl;
use openstar_vfs::tex;
use openstar_vfs::FileSystem;

use crate::dye::{self, SkinDyes};

pub mod customized;

/// One visual to assemble: the item slot, its `ItemDisplay` id, the colour set
/// that dyes it (0: the display's own `itemColorSetId`) and the packed dye
/// (`ItemVisual.dye_data` / `Visual16`; only honoured when its high bit is set).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Visual {
    pub slot: u16,
    pub display: u32,
    pub color_set: u32,
    pub dye: u32,
}

impl Visual {
    fn new(slot: u16, display: u32) -> Visual {
        Visual { slot, display, color_set: 0, dye: 0 }
    }
}

/// What a humanoid unit looks like: its race and sex (the `Race.tbl` rig) and
/// the visuals layered on it, one per item slot.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Appearance {
    pub race: u8,
    pub sex: u8,
    pub visuals: Vec<Visual>,
    pub bones: FaceBones,
}

/// How a figure's face differs from its model, as `f32` bits so that a look can be a key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FaceBones {
    /// The create screen's sliders: `CustomizationParameter.tbl` id and value.
    Sliders(Vec<(u32, u32)>),
    /// The changes to the bones that a character's `bones` are on the wire.
    Wire(Vec<u32>),
}

impl Default for FaceBones {
    fn default() -> Self {
        FaceBones::Sliders(Vec::new())
    }
}

impl Appearance {
    /// Of `visuals`, one to a slot: the body's own first, as [`slot::ALL`] has them, then the gear by slot.
    pub fn dressed(race: u8, sex: u8, visuals: impl IntoIterator<Item = Visual>) -> Appearance {
        let mut visuals: Vec<Visual> = visuals.into_iter().collect();
        let place = |v: &Visual| (slot::ALL.iter().position(|&s| s == v.slot).unwrap_or(slot::ALL.len()), v.slot);
        visuals.sort_by_key(place);
        Appearance { race, sex, visuals, bones: FaceBones::default() }
    }

    /// A roster character's: the body visuals it came with and its gear (`CharacterSummary.gear`), which replaces a
    /// body visual in the same slot as the wire visuals do for world units (`FUN_1404674c0`), and its face's bones.
    pub fn of(ch: &Character) -> Appearance {
        let body = ch.appearance.iter().filter(|v| slot::ALL.contains(&v.slot) && !ch.gear.iter().any(|g| g.slot == v.slot));
        let body = body.map(|v| Visual { slot: v.slot, display: v.display_id, color_set: 0, dye: v.dye_data });
        let gear = ch.gear.iter().map(|g| Visual {
            slot: g.slot, display: g.display_id, color_set: g.colour_set_id, dye: g.dye_data,
        });
        let visuals = body.chain(gear).filter(|v| v.display != 0);
        Appearance { bones: FaceBones::wire(&ch.bones), ..Appearance::dressed(ch.race, ch.sex, visuals) }
    }
}

/// The armour item slots whose gear hides the race's default underwear
/// (`ItemSlot.tbl`: 1 `ArmorChest`, 2 `ArmorLegs`).
pub const ARMOR_CHEST: u16 = 1;
const ARMOR_LEGS: u16 = 2;
/// `ItemSlot.tbl` 3 `ArmorHead`.
const ARMOR_HEAD: u16 = 3;
/// `ItemSlot.tbl` 20 `WeaponPrimary`.
pub const WEAPON_PRIMARY: u16 = 20;
/// The `ItemSlot`s of a mount's parts, `Mount` to `MountRight`: a hoverboard and what is put on it.
const MOUNT_SLOTS: std::ops::RangeInclusive<u16> = 65..=69;

/// Body customization slots (`ItemSlot.tbl` EnumName `Body*`).
mod slot {
    pub const BODY_SKIN: u16 = 24;
    pub const BODY_FACE: u16 = 25;
    pub const BODY_EYE: u16 = 26;
    pub const BODY_EAR: u16 = 27;
    pub const BODY_HAIR: u16 = 28;
    pub const BODY_TAIL: u16 = 30;
    pub const BODY_FACIAL_HAIR: u16 = 39;
    /// The body type: no model or map, only the pose its display names ([`super::Costume::body_pose`]).
    pub const BODY_TYPE: u16 = 70;
    /// Pseudo-slots (not `ItemSlot` ids) for the default underwear the client
    /// shows when no legs/chest gear is equipped (see [`super::underwear_visuals`]).
    pub const UNDERWEAR_LEGS: u16 = 0xFF00;
    pub const UNDERWEAR_CHEST: u16 = 0xFF01;
    /// Slots we assemble, in draw order (skin first as it seeds the atlas).
    pub const ALL: [u16; 8] =
        [BODY_SKIN, BODY_FACE, BODY_EYE, BODY_EAR, BODY_HAIR, BODY_TAIL, BODY_FACIAL_HAIR, BODY_TYPE];
}

/// A costume piece. Without a `hold` it is a skinned model that rides the
/// body skeleton, textured from the character-wide [`SkinAtlas`] (its own
/// embedded textures are dev placeholders). With one it is a rigid object
/// model (a weapon) held at a point of the body and drawn with its own
/// textures.
pub struct Piece {
    pub slot: u16,
    /// Which of the slot's item models it is (the costume's item `+0x30` / `+0x38`): 0 the right hand's, 1 the
    /// left's (`FUN_1401e04a0`, `FUN_1401e6bf0`).
    pub side: u8,
    pub model: Model,
    pub hold: Option<HoldPoints>,
    /// An object model's path and the geoset keys turned on in it, for what is thrown as that item
    /// ([`crate::spell_missile`]).
    pub object: Option<(Arc<str>, Arc<[u16]>)>,
}

/// The `ModelAttachment.tbl` points of the body an item model hangs from, sheathed and drawn (the costume's `+0xc50`
/// to `+0xc5c` for a weapon); the same for one that is neither.
///
/// **PROVISIONAL**: 0 is taken as not shown. The client takes the model off its point and attaches it to the new one
/// only when that is not 0 (`FUN_1401e7a30`), and where a model attached to nothing is drawn was not traced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoldPoints {
    pub sheathed: u16,
    pub drawn: u16,
}

impl HoldPoints {
    /// The same point whether the weapon is drawn or not.
    fn always(point: u16) -> HoldPoints {
        HoldPoints { sheathed: point, drawn: point }
    }

    /// Always the one it uses `sheathed` or not.
    pub fn fixed(self, sheathed: bool) -> HoldPoints {
        HoldPoints::always(self.at(sheathed))
    }

    /// The point used, 0 for not shown.
    pub fn at(self, sheathed: bool) -> u16 {
        if sheathed { self.sheathed } else { self.drawn }
    }
}

/// The composited character skin, in the layout `ComponentRegionRect` defines for
/// the race. Bound to the body and every piece: `color` into substitution slot 1,
/// `normal` into slot 2. Both are tightly-packed RGBA8, `width * height * 4` bytes.
pub struct SkinAtlas {
    pub width: u32,
    pub height: u32,
    /// Its [`ATLAS_LEVELS`] mips.
    pub color: Vec<Vec<u8>>,
    /// The composited normal and mask atlas (substitution slot 2), which the figures
    /// that are shaded through their materials' layers read: the PreGame stage's. The
    /// legacy path of the others lights from vertex normals.
    pub normal: Vec<Vec<u8>>,
}

/// How large the client's atlases are at most, and the mips they have, down to 16 texels a side (`FUN_1401e65c0`).
pub const ATLAS_SIDE: u32 = 1024;
pub const ATLAS_LEVELS: usize = 7;

impl SkinAtlas {
    /// The client composes each mip from the pieces' own of that size (`FUN_1401e5bc0`). **PROVISIONAL**: here they are
    /// halvings of the composed picture.
    fn new(width: u32, height: u32, color: Vec<u8>, normal: Vec<u8>) -> SkinAtlas {
        let levels = |whole: Vec<u8>| {
            let mut levels = vec![whole];
            for level in 1..ATLAS_LEVELS {
                levels.push(halved(&levels[level - 1], (width >> (level - 1)) as usize));
            }
            levels
        };
        SkinAtlas { width, height, color: levels(color), normal: levels(normal) }
    }
}

/// An RGBA8 picture `width` texels wide, both sides even, at half the size: each texel the mean of four.
fn halved(rgba: &[u8], width: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgba.len() / 4);
    for rows in rgba.chunks_exact(width * 8) {
        let (upper, lower) = rows.split_at(width * 4);
        for (a, b) in upper.as_chunks::<8>().0.iter().zip(lower.as_chunks::<8>().0) {
            let mean = |c: usize| (u16::from(a[c]) + u16::from(a[c + 4]) + u16::from(b[c]) + u16::from(b[c + 4]) + 2) >> 2;
            out.extend([mean(0) as u8, mean(1) as u8, mean(2) as u8, mean(3) as u8]);
        }
    }
    out
}

/// The fully-assembled visible character: the base body, the composited skin
/// atlas bound to everything, and the attachment pieces.
pub struct Costume {
    pub body: Model,
    /// The character skin atlas, or `None` when it can't be built (then the body
    /// and pieces keep their embedded textures — a bare-skin fallback).
    pub skin: Option<SkinAtlas>,
    /// The armour atlas the gear pieces sample (substitution slot 5), `None`
    /// without gear.
    pub armor: Option<SkinAtlas>,
    /// The atlas of the hoverboard under it, which the board's models sample (substitution slot 11), `None` without one.
    pub board: Option<SkinAtlas>,
    pub pieces: Vec<Piece>,
    /// The body type: a `ModelPose.tbl` id the body holds over all it plays, and its weight (`ItemDisplay.modelPoseId`
    /// and `modelPoseBlend` of the display in slot 70, on the model's pose channel 0, `FUN_1401e4220`).
    pub body_pose: Option<(u16, f32)>,
}

impl Costume {
    /// How often the skin's and the armour's atlas repeat over a metre of the figure, the least of the body's and the pieces'
    /// textures in their slots (`FUN_1401e1880`, the slots at `0x140c2d3f8`); `None` where none is.
    pub fn atlas_densities(&self) -> [Option<f32>; 2] {
        [1, 5].map(|slot| {
            let models = std::iter::once(&self.body).chain(self.pieces.iter().map(|p| &p.model));
            let named = models.flat_map(|m| &m.textures).filter(|t| t.slot == Some(slot));
            named.map(|t| t.density).min_by(f32::total_cmp)
        })
    }
}

/// Assemble a figure's visible costume from the mounted game data: its race's body with every visual of
/// `appearance` (body visuals and gear) layered on it, or `None` if the base body can't be resolved. Missing pieces
/// are logged and skipped: the body still shows.
pub fn assemble_appearance(fs: &FileSystem, appearance: &Appearance) -> Option<Costume> {
    let mut visuals = appearance.visuals.clone();
    // A unit that carries no body visuals of its own shows the race's defaults
    // (**PROVISIONAL**: what the client shows for an unset body slot is not traced).
    if !visuals.iter().any(|v| v.slot == slot::BODY_SKIN) {
        let have: Vec<u16> = visuals.iter().map(|v| v.slot).collect();
        let default = default_visuals(fs, appearance.race, appearance.sex);
        visuals.extend(default.into_iter().filter(|v| !have.contains(&v.slot)));
    }
    assemble_visuals(fs, appearance.race, appearance.sex, visuals, &appearance.bones)
}

fn assemble_visuals(
    fs: &FileSystem, race: u8, sex: u8, mut visuals: Vec<Visual>, bones: &FaceBones,
) -> Option<Costume> {
    let body_path = resolve_body_path(fs, race, sex)?;
    let mut body = load_model(fs, &body_path)?;
    body.bones = shared_bones(&body_path, body.bones);

    let item_display = read_tbl(fs, "ClientData://DB/ItemDisplay.tbl");
    let Some(itd) = &item_display else {
        log::warn!("ItemDisplay.tbl unavailable; showing bare body");
        return Some(Costume { body, skin: None, armor: None, board: None, pieces: Vec::new(), body_pose: None });
    };

    // The race's underwear shows where no chest or legs gear covers the body.
    // **PROVISIONAL**: the client's rule for dropping it is not traced.
    let wears = |slot_id: u16| {
        visuals.iter().any(|v| v.slot == slot_id && ItemDisplayRow::lookup(itd, v.display).is_some_and(|r| r.is_gear()))
    };
    let (chest, legs) = (wears(ARMOR_CHEST), wears(ARMOR_LEGS));
    let helmet = wears(ARMOR_HEAD);
    visuals.extend(underwear_visuals(fs, race, sex).into_iter().filter(|v| match v.slot {
        slot::UNDERWEAR_CHEST => !chest,
        _ => !legs,
    }));
    let skin = build_skin_atlas(fs, race, sex, &body, itd, &visuals);
    let armor = build_armor_atlas(fs, sex, itd, &visuals);
    let board = build_board_atlas(fs, itd, &visuals);
    // Gear models carry no wearer in their name; the body's `_{Race}_{M|F}` is added.
    let wearer = race_sex_token(&body_path);

    // Load the attachment models (face/ears/hair/tail and gear). BodySkin and
    // BodyEye have no model of their own — they contribute only to the atlas
    // (BodyEye paints the eye region that the face model's eye submesh samples).
    let mut pieces = Vec::new();
    for v in &visuals {
        let slot_id = v.slot;
        if slot_id == slot::BODY_SKIN || slot_id == slot::BODY_EYE {
            continue;
        }
        let Some(d) = ItemDisplayRow::lookup(itd, v.display) else { continue };
        let Some(stem) = d.skinned_model.as_deref() else { continue };
        let Some(path) = rewrite_skinned_path(stem)
            .or_else(|| wearer.as_deref().and_then(|w| rewrite_gear_path(fs, stem, w)))
        else {
            log::warn!("costume slot {slot_id}: can't resolve skinned model path {stem:?}");
            continue;
        };
        match load_model(fs, &path) {
            Some(mut model) => {
                log::info!("costume slot {slot_id}: model {path}");
                if slot_id == slot::BODY_FACE {
                    bones.shape(fs, race, sex, &mut model);
                }
                pieces.push(Piece { slot: slot_id, side: 0, model, hold: None, object: None });
            }
            None => log::warn!("costume slot {slot_id}: model {path} unavailable"),
        }
    }

    // Geoset gating: a model can carry several mutually-exclusive variants of a
    // part as gated submeshes (a Human face holds ten beards/moustaches, keys
    // 52..60/113). A visual's `modelMeshId00..03` name the keys it switches on —
    // e.g. the BodyFacialHair visual activates exactly one beard on the face model.
    // Keys are pooled across all visuals because a visual usually gates geometry
    // on ANOTHER piece's model.
    let mut active: Vec<u16> = visuals
        .iter()
        .filter_map(|v| ItemDisplayRow::lookup(itd, v.display))
        .flat_map(|row| row.mesh_ids)
        .filter(|&k| k != 0)
        .collect();
    // `Hat_Hair*` geosets (ModelMesh 124..) are the parts of a hairstyle that
    // headgear removes; with no helmet equipped they show.
    if !helmet {
        active.extend(model_mesh_keys(fs, "Hat_Hair"));
    }
    apply_geoset_gating(&mut body, &active, "body");
    drop_placeholder_submeshes(&mut body, "body");
    for p in &mut pieces {
        apply_geoset_gating(&mut p.model, &active, &format!("slot {}", p.slot));
        drop_placeholder_submeshes(&mut p.model, &format!("slot {}", p.slot));
    }
    // The weapon's object models gate their own geosets, so they join after; so do those of the hoverboard a rider has under
    // its feet, which the server dresses it in (0x0905) and not the mount.
    for v in visuals.iter().filter(|v| v.slot == WEAPON_PRIMARY || MOUNT_SLOTS.contains(&v.slot)) {
        pieces.extend(object_pieces(fs, itd, v.slot, v.display));
    }

    let body_pose = visuals.iter().find(|v| v.slot == slot::BODY_TYPE).and_then(|v| body_pose(itd, v.display));
    Some(Costume { body, skin, armor, board, pieces, body_pose })
}

/// The pose of a body type's display, `None` for one with no weight (`FUN_1401e4220`).
fn body_pose(itd: &Tbl, display: u32) -> Option<(u16, f32)> {
    let rec = itd.record_for_id(display)?;
    let weight = f32::from_bits(itd.get_uint(rec, itd.field_index("modelPoseBlend")?));
    let id = itd.get_uint(rec, itd.field_index("modelPoseId")?);
    (weight != 0.0 && id != 0).then_some((id as u16, weight))
}

/// The item models a creature model holds: the object models of `visuals` (a creature's costume, `FUN_1401e6bf0`,
/// loads `objectModel` for an item in any slot). A display that names no race builds no skin of its own (costume
/// `+0xb34` stays clear in `FUN_1401df8f0`), so its items' skinned models and atlas maps are not loaded: only their
/// object models show. Nor does such a costume sheathe: `FUN_1401e09e0` sets the sheathed bits (`+0xc44`) only with
/// `+0xb34`, so its weapon stays at the drawn point.
pub fn held_pieces(fs: &FileSystem, visuals: &[Visual]) -> Vec<Piece> {
    let Some(itd) = read_tbl(fs, "ClientData://DB/ItemDisplay.tbl") else { return Vec::new() };
    let mut pieces: Vec<Piece> = visuals.iter().flat_map(|v| object_pieces(fs, &itd, v.slot, v.display)).collect();
    for hold in pieces.iter_mut().filter_map(|p| p.hold.as_mut()) {
        *hold = hold.fixed(false);
    }
    pieces
}

// --- weapons -----------------------------------------------------------------

/// Make a creature display's model of its rig's: its textures in their substitution slots, its geosets switched on.
pub(crate) fn dress_creature(model: &mut Model, mesh_keys: &[u16], textures: &[(u16, String)], label: &str) {
    for (slot, texture) in textures {
        substitute_texture(model, *slot, texture);
    }
    apply_geoset_gating(model, mesh_keys, label);
}

/// Puts `texture` in place of the model's textures in substitution slot `slot`.
fn substitute_texture(model: &mut Model, slot: u16, texture: &str) {
    for t in model.textures.iter_mut().filter(|t| t.slot == Some(slot)) {
        t.path = texture.to_string();
    }
}

/// An item's object models in `slot`, as the costume loads them
/// (`FUN_1401e6bf0`): `objectModel` for the right hand and, when `objectModelL`
/// is set, the same `objectModel` again for the left (the client loads the
/// right path into both instances). `objectTexture0/1` replace the model
/// textures in the substitution slots `modelTextureIdObject00/01` name, and
/// the geoset keys `0x3d` and `modelMeshId00..03` (those below `0xca`) are
/// switched on. The client then plays sequence 150 on each instance; here
/// they stay at their bind pose (**PROVISIONAL**: nothing of the weapons'
/// animation is drawn yet). The `skinnedModel` weapons (per-race claws) are
/// loaded as ordinary pieces above.
fn object_pieces(fs: &FileSystem, itd: &Tbl, slot: u16, display: u32) -> Vec<Piece> {
    let Some(rec) = itd.record_for_id(display) else { return Vec::new() };
    let get = |name: &str| -> Option<String> {
        let v = itd.get_string(rec, itd.field_index(name)?);
        (!v.is_empty()).then_some(v)
    };
    let uint = |name: &str| itd.field_index(name).map(|f| itd.get_uint(rec, f)).unwrap_or(0);
    let Some(object) = get("objectModel") else { return Vec::new() };
    let path = format!("ClientData://{}", object.replace('\\', "/"));
    let Some(mut model) = load_model(fs, &path) else { return Vec::new() };
    for (texture, slot) in [("objectTexture0", "modelTextureIdObject00"), ("objectTexture1", "modelTextureIdObject01")] {
        let Some(texture) = get(texture) else { continue };
        substitute_texture(&mut model, uint(slot) as u16, &texture);
    }
    let mut keys = vec![0x3d];
    keys.extend((0..4).map(|i| uint(&format!("modelMeshId0{i}"))).filter(|&k| k != 0 && k < 0xca).map(|k| k as u16));
    apply_geoset_gating(&mut model, &keys, "weapon");

    let [right, left] = hold_points(slot, uint("item2TypeId"));
    if [right, left] == [HoldPoints::always(0); 2] {
        return Vec::new();
    }
    log::info!("costume slot {slot}: object model {path} at attachments {right:?} / {left:?}");
    let of: Option<(Arc<str>, Arc<[u16]>)> = Some((object.into(), keys.into()));
    let mut pieces = Vec::new();
    if get("objectModelL").is_some() {
        pieces.push(Piece { slot, side: 1, model: model.clone(), hold: Some(left), object: of.clone() });
    }
    pieces.push(Piece { slot, side: 0, model, hold: Some(right), object: of });
    pieces
}

/// The weapon class of an `Item2Type` id (`FUN_1401e0b40`), the column index
/// of `ModelSequenceByWeapon.tbl` past `modelSequenceId`: 1 one-handed, 2
/// two-handed (Greatsword), 3 two-handed L, 4 two-handed gun (Plasma Rifle),
/// 5 Pistols, 6 Claws, 7 Shock Paddles (Resonators), 9 Psyblade, 10 Heavy Gun;
/// 0 for none.
pub fn weapon_class(item2_type: u32) -> u32 {
    match item2_type {
        0x2c | 0x32 | 0x34 | 0x4e => 3,
        0x2d => 5,
        0x2e => 9,
        0x2f | 0x3b => 1,
        0x30 | 0x15c => 6,
        0x31 | 0x3c => 4,
        0x33 | 0x3a => 2,
        0x4f => 7,
        0xcc => 10,
        _ => 0,
    }
}

/// The `ModelAttachment.tbl` point an item of `item2_type` hangs from in one of a mount's `ItemSlot`s, `Mount` (65)
/// to `MountRight` (69), as `FUN_1401e6820` has it: a hoverboard's parts on its `BOARD`, a mount's on the point of
/// their side and a scanbot's on `FX_MISC01`. `None` for the other slots. The client gives an item no point in a
/// mount's slot that is not of its own type; here too it is `None` then.
fn mount_attachment(slot: u16, item2_type: u32) -> Option<u16> {
    match (slot, item2_type) {
        (65, 0x16f) | (66, 0x170) | (67, 0x171) | (68, 0x172) | (69, 0x173) => Some(89), // BOARD
        (66, 0x174) => Some(188),                                                        // MOUNT_FRONT
        (66, 0x178) => Some(21),                                                         // FX_MISC01
        (67, 0x175) => Some(189),                                                        // MOUNT_BACK
        (68, 0x176) => Some(190),                                                        // MOUNT_LF
        (69, 0x177) => Some(191),                                                        // MOUNT_RT
        _ => None,
    }
}

/// The points the right and the left model of an item of `item2_type` hang from in `ItemSlot` `slot`
/// (`FUN_1401e6820`). An item of no slot listed there has none.
fn hold_points(slot: u16, item2_type: u32) -> [HoldPoints; 2] {
    match slot {
        WEAPON_PRIMARY => weapon_points(item2_type),
        ARMOR_HEAD => [HoldPoints::always(15); 2], // HEAD
        _ => [HoldPoints::always(mount_attachment(slot, item2_type).unwrap_or(0)); 2],
    }
}

/// The points the right and the left model of a weapon of `item2_type` hang from (`FUN_1401e23c0`, jump tables
/// `0x1401e26cc` and `0x1401e278c`). A left model sheathed in the same place as the right one gets none.
fn weapon_points(item2_type: u32) -> [HoldPoints; 2] {
    let sheathed = match item2_type {
        0x2e => (4, 4),                                          // BACK
        0x2c | 0x2f | 0x33 | 0x34 | 0x3a | 0x3b => (36, 36),     // BACK_SWORD
        0x32 | 0x4e => (41, 41),                                 // BACK_STAFF
        0x31 | 0x3c | 0xcc => (37, 37),                          // BACK_RIFLE
        0x2d => (35, 34),                                        // SHEATH_PISTOL_RT / LF
        0x4f => (165, 164),                                      // SHEATH_SHOCKPADDLE_RT / LF
        _ => (0, 0),
    };
    let drawn = if item2_type == 0x15c { (204, 203) } else { (3, 2) }; // CLAW_RT / LF, HAND_RT / LF
    let left = if sheath_group(sheathed.0) & sheath_group(sheathed.1) != 0 { 0 } else { sheathed.1 };
    [HoldPoints { sheathed: sheathed.0, drawn: drawn.0 }, HoldPoints { sheathed: left, drawn: drawn.1 }]
}

/// Where on the body a sheathing point is, a bit for each place: the back 4, the left side 1, the right side 2; 0 for
/// any other point.
fn sheath_group(point: u16) -> u32 {
    match point {
        4 | 36 | 37 | 38 | 41 => 4,
        5 | 32 | 34 | 164 => 1,
        6 | 33 | 35 | 165 => 2,
        _ => 0,
    }
}

/// Drop submeshes whose vertices all share one UV. Such a submesh can't show
/// anything from the skin atlas: the Mordesh and Mechari bodies carry a bald
/// stand-in head like this (anatomy 15, `BLANK_Grey`, every UV at 0,0) that sits
/// over the attached face piece. With repeat wrapping, a bilinear sample at (0,0)
/// averages the atlas's four corner texels, one of which is in the eye rect, so
/// the shell tinted the whole face with the eye colour.
fn drop_placeholder_submeshes(model: &mut Model, what: &str) {
    let verts = &model.vertices;
    let before = model.submeshes.len();
    model.submeshes.retain(|s| {
        let start = s.start_vertex as usize;
        let Some(vs) = verts.get(start..start + s.vertex_count as usize) else { return true };
        let Some(first) = vs.first() else { return true };
        !vs.iter().all(|v| v.uv0 == first.uv0)
    });
    let dropped = before - model.submeshes.len();
    if dropped > 0 {
        log::info!("costume {what}: dropped {dropped} placeholder submesh(es) with degenerate UVs");
    }
}

/// The `ModelMesh.tbl` ids whose EnumName starts with `prefix` (e.g. `Hat_Hair`).
fn model_mesh_keys(fs: &FileSystem, prefix: &str) -> Vec<u16> {
    let Some(t) = read_tbl(fs, "ClientData://DB/ModelMesh.tbl") else { return Vec::new() };
    let (Some(f_id), Some(f_name)) = (t.field_index("ID"), t.field_index("EnumName")) else {
        return Vec::new();
    };
    (0..t.record_count())
        .filter(|&r| t.get_string(r, f_name).starts_with(prefix))
        .map(|r| t.get_uint(r, f_id) as u16)
        .collect()
}

/// Drop the submeshes of `model` that its geoset table hides for the `active`
/// keys (and any flagged hidden in the main pass). A submesh is drawn when it is
/// ungated (geoset id outside the table), when its key is active, or when it is
/// flagged on-by-default and none of the model's own keys is active (so a variant
/// set with a default shows that default until something picks another).
pub(crate) fn apply_geoset_gating(model: &mut Model, active: &[u16], what: &str) {
    let own_keys_active = model
        .submeshes
        .iter()
        .filter_map(|s| model.geoset_key(s.geoset_id))
        .any(|k| k != 0 && active.contains(&k));
    let before = model.submeshes.len();
    let lut = model.geoset_lut.clone();
    let key_of = |id: u16| lut.get(id as usize).map(|v| (v & 0xFFFF) as u16);
    let default_on = |id: u16| lut.get(id as usize).is_some_and(|v| (v >> 16) & 1 != 0);
    model.submeshes.retain(|s| {
        if s.hidden_in_main_pass() {
            return false;
        }
        match key_of(s.geoset_id) {
            None => true,
            Some(k) if k != 0 && active.contains(&k) => true,
            Some(_) => default_on(s.geoset_id) && !own_keys_active,
        }
    });
    let hidden = before - model.submeshes.len();
    if hidden > 0 {
        log::info!("costume {what}: geoset gating hid {hidden} of {before} submeshes (active keys {active:?})");
    }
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

/// A normal map's texel that bends nothing (x in alpha, y in green), as in `Art\Dev\BLANK_Normal.tex`: what the normal
/// atlases have where nothing is laid. **PROVISIONAL**: what the client clears them with was not read.
const FLAT_NORMAL: [u8; 4] = [0, 128, 255, 128];

/// Build the character's colour + normal skin atlas by compositing each body
/// visual's region crops over the body's own default skin atlas. `None` if the
/// region layout can't be resolved (callers fall back to embedded textures).
fn build_skin_atlas(
    fs: &FileSystem,
    race: u8,
    sex: u8,
    body: &Model,
    itd: &Tbl,
    visuals: &[Visual],
) -> Option<SkinAtlas> {
    let layout = component_layout_id(fs, race, sex)?;
    let rects = region_rects(fs, SKIN_MAP, Some(layout))?;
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
    let mut normal = base_layer(fs, base_normal.as_deref(), width, height, FLAT_NORMAL);

    // Composite each body visual's region crops on top — but ONLY into the regions
    // that visual's ItemDisplay actually owns, per its `componentRegionFlags`
    // bitmask (region id `r` is owned iff bit `r` is set). This is essential:
    // a skin colour map ships a `.<Region>.tex` split for EVERY region (hair maps
    // carry an opaque-black `Skin_Body`/`Skin_Arm` split, eye maps carry a black
    // `Skin_Arm`, …), so without the gate a hair piece paints the whole body black.
    //
    // Layers stack in `componentPriority` order (BodySkin first as the base, then
    // e.g. face 10 → eye 15 → hair 20 → jewelry 30), so a later layer that shares a
    // region lands on top of the earlier ones.
    //
    // **Coverage comes from the mask map, not the colour alpha.** A colour map's
    // alpha is a constant per texture (0, 184 or 255 — a material channel, not
    // coverage), so alpha-over either paints nothing or the whole region. A visual
    // that ships a `skinMaskMap` (hair: hairline, brows, sideburns) blends its colour
    // through that greyscale mask's red channel; a visual without one owns its
    // regions outright and replaces them (the face replaces Skin_Head, the eye
    // Skin_Eye, …).
    let mut ordered: Vec<(Visual, ItemDisplayRow)> = visuals
        .iter()
        .filter_map(|&v| ItemDisplayRow::lookup(itd, v.display).map(|row| (v, row)))
        .collect();
    ordered.sort_by_key(|(v, row)| {
        (
            v.slot != slot::BODY_SKIN,
            row.priority,
            slot::ALL.iter().position(|&a| a == v.slot).unwrap_or(usize::MAX),
        )
    });
    // Dev probe: OPENSTAR_ATLAS_SKIP=<slot>,<slot> leaves those layers out.
    let skip: Vec<u16> = std::env::var("OPENSTAR_ATLAS_SKIP")
        .map(|s| s.split(',').filter_map(|t| t.trim().parse().ok()).collect())
        .unwrap_or_default();
    // Dev probe: OPENSTAR_DYE_SET=<slot>:<itemColorSetId>,... dyes those layers
    // with another colour set (e.g. `28:40` = purple hair) to compare against
    // reference shots without a matching live character.
    let dye_override: HashMap<u16, u32> = std::env::var("OPENSTAR_DYE_SET")
        .map(|s| {
            s.split(',')
                .filter_map(|t| {
                    let (a, b) = t.split_once(':')?;
                    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
                })
                .collect()
        })
        .unwrap_or_default();
    let dyes = SkinDyes::load(fs);
    for (visual, row) in &ordered {
        let (slot_id, display_id) = (visual.slot, visual.display);
        if skip.contains(&slot_id) {
            continue;
        }
        // The packed dye for this layer: the server's when it carries one, else
        // the display's colour set (or a dev override).
        let dye = match (&dyes, row.skin_dye_map.is_some()) {
            (Some(dyes), true) => match dye_override.get(&slot_id) {
                Some(&set) => dyes.pack_colour_set(set),
                None => layer_dye(dyes, visual, row),
            },
            _ => 0,
        };
        if dye != 0 {
            log::debug!("visual slot {slot_id} display {display_id}: dye {dye:#010X}");
        }
        if log::log_enabled!(log::Level::Debug) {
            if let Some(rec) = itd.record_for_id(display_id) {
                let mut s = String::new();
                for (f, desc) in itd.fields().iter().enumerate() {
                    let v = itd.display(rec, f);
                    if !v.is_empty() && v != "0" {
                        s.push_str(&format!(" {}={v}", desc.name));
                    }
                }
                log::debug!("visual slot {slot_id} display {display_id}:{s}");
            }
        }
        let is_body_skin = slot_id == slot::BODY_SKIN;
        for (region, &(region_id, rect)) in &rects {
            // Skip regions this display does not own.
            if row.region_flags & (1 << region_id) == 0 {
                continue;
            }
            // The core torso/limb skin (Skin_Body, Skin_Arm) belongs to BodySkin.
            // Unmasked overlays (face/eye/ear/tail) still ship a `.Skin_Body.tex`
            // split on disk (opaque-black filler) and some even claim the region, so
            // they must not paint it. Masked layers are different: the mask decides
            // coverage, so their filler can't land, and some genuinely draw on the
            // body: underwear on the torso, Aurin ear jewelry in a corner of the
            // Skin_Body rect (the ear's jewelry geometry samples it there).
            if !is_body_skin && row.skin_mask_map.is_none() && (region == "Skin_Body" || region == "Skin_Arm") {
                continue;
            }
            let ctx = CropCtx { fs, aw: width, ah: height, rect: &rect, region, slot_id, sex_letter: None };
            let mode = match row.skin_mask_map.as_deref() {
                None => Coverage::Replace,
                Some(stem) => match ctx.load(stem, "mask") {
                    Some(mask) => Coverage::Masked(mask),
                    // A masked visual with no mask split for this region paints nothing
                    // there (its colour split is filler, e.g. a black Skin_FacialHair).
                    None => continue,
                },
            };
            // The dye crop, when this layer is dyed (and its dye map has a split here).
            let dye_crop = match (&dyes, row.skin_dye_map.as_deref()) {
                (Some(_), Some(stem)) if dye != 0 => ctx.load(stem, "dye"),
                _ => None,
            };
            let color_crop = match row.skin_color_map.as_deref() {
                Some(stem) => ctx.load(stem, "color"),
                None => None,
            }
            // A dyed layer with no colour map (Chua hair, some Mordesh hair) dyes
            // the client's default colour texture: opaque black.
            .or_else(|| dye_crop.as_ref().map(Crop::black_like));
            if let Some(mut crop) = color_crop {
                if let (Some(dyes), Some(d)) = (&dyes, &dye_crop) {
                    if d.same_rect(&crop) {
                        dyes.apply(&mut crop.rgba, &d.rgba, crop.w, crop.h, d.l8, dye);
                    } else {
                        log::warn!(
                            "skin atlas: slot {slot_id} dye {region} is {}x{}, colour {}x{}; undyed",
                            d.w, d.h, crop.w, crop.h
                        );
                    }
                }
                // BodySkin's colour map is sometimes authored with a zero alpha
                // channel; the base layer must land opaque.
                if is_body_skin {
                    crop.rgba.chunks_exact_mut(4).for_each(|px| px[3] = 255);
                }
                composite(&mut color, width, &crop, &mode);
            }
            if let Some(stem) = row.skin_normal_map.as_deref() {
                if let Some(crop) = ctx.load(stem, "normal") {
                    composite(&mut normal, width, &crop, &mode);
                }
            }
        }
    }

    log::info!("skin atlas: {width}x{height}, layout {layout}, {} regions", rects.len());
    Some(SkinAtlas::new(width, height, color, normal))
}

/// The packed dye for a layer: the visual's own dye when it carries one, with
/// any channel left zero taken from its colour set (`FUN_1403dbb70`, see
/// `spec/rules/creature-presentation.md` §2), else its colour set, else the
/// display's own `itemColorSetId`.
fn layer_dye(dyes: &SkinDyes, visual: &Visual, row: &ItemDisplayRow) -> u32 {
    if visual.dye & dye::HAS_DYE != 0 {
        let mut packed = visual.dye;
        if visual.color_set != 0 {
            let default = dyes.pack_colour_set(visual.color_set);
            for shift in [0, 10, 20] {
                if packed >> shift & 0x3FF == 0 {
                    packed |= default & 0x3FF << shift;
                }
            }
        }
        return packed;
    }
    let set = if visual.color_set != 0 { visual.color_set } else { row.color_set_id };
    dyes.pack_colour_set(set)
}

/// Build the armour atlas from the gear visuals' `armorColorMap` /
/// `armorNormalMap` region crops, in `componentPriority` order, over a flat
/// fill. `None` when no visual carries armour maps or the armour regions can't
/// be laid out. **PROVISIONAL**: the armour regions are taken from the one
/// component layout that holds them (layout 10); how the client picks it is
/// not traced. The `_{M|F}` token added to stems that lack it is read from the
/// file names on disk.
fn build_armor_atlas(fs: &FileSystem, sex: u8, itd: &Tbl, visuals: &[Visual]) -> Option<SkinAtlas> {
    let sex_letter = if sex == 1 { "F" } else { "M" };
    build_gear_atlas(fs, itd, visuals.iter().copied(), ARMOR_MAP, Some(sex_letter), |row| {
        [row.armor_color_map.as_deref(), row.armor_normal_map.as_deref(), row.armor_mask_map.as_deref(), row.armor_dye_map.as_deref()]
    })
}

/// The hoverboard's atlas, from the `skinColorMap` / `skinNormalMap` crops of the visuals in the mount's slots: its base in
/// slot 65 and the parts put on it. `None` without a board.
fn build_board_atlas(fs: &FileSystem, itd: &Tbl, visuals: &[Visual]) -> Option<SkinAtlas> {
    let parts = visuals.iter().copied().filter(|v| MOUNT_SLOTS.contains(&v.slot));
    build_gear_atlas(fs, itd, parts, BOARD_MAP, None, |row| {
        [row.skin_color_map.as_deref(), row.skin_normal_map.as_deref(), row.skin_mask_map.as_deref(), row.skin_dye_map.as_deref()]
    })
}

/// An atlas of the regions of component map `map`, from the crops of `visuals` in priority order. `maps`: a display's
/// colour, normal, mask and dye map stems for it.
fn build_gear_atlas(
    fs: &FileSystem, itd: &Tbl, visuals: impl Iterator<Item = Visual>, map: u32, sex_letter: Option<&str>,
    maps: impl Fn(&ItemDisplayRow) -> [Option<&str>; 4],
) -> Option<SkinAtlas> {
    let mut ordered: Vec<(Visual, ItemDisplayRow)> = visuals
        .filter_map(|v| ItemDisplayRow::lookup(itd, v.display).map(|row| (v, row)))
        .filter(|(_, row)| maps(row)[0].is_some())
        .collect();
    if ordered.is_empty() {
        return None;
    }
    ordered.sort_by_key(|(v, row)| (row.priority, v.slot));
    let rects = region_rects(fs, map, None)?;
    let width = rects.values().map(|(_, r)| r.lim_x).max().unwrap_or(0);
    let height = rects.values().map(|(_, r)| r.lim_y).max().unwrap_or(0);
    if width == 0 || height == 0 {
        return None;
    }
    let fill = |px: [u8; 4]| px.iter().copied().cycle().take((width * height * 4) as usize).collect::<Vec<u8>>();
    let (mut color, mut normal) = (fill([128, 128, 128, 255]), fill(FLAT_NORMAL));
    let dyes = SkinDyes::load(fs);
    for (visual, row) in &ordered {
        let [color_map, normal_map, mask_map, dye_map] = maps(row);
        let dye = match (&dyes, dye_map.is_some()) {
            (Some(dyes), true) => layer_dye(dyes, visual, row),
            _ => 0,
        };
        for (region, &(region_id, rect)) in &rects {
            if row.region_flags & (1 << region_id) == 0 {
                continue;
            }
            let ctx = CropCtx {
                fs, aw: width, ah: height, rect: &rect, region, slot_id: visual.slot, sex_letter,
            };
            let mode = match mask_map {
                None => Coverage::Replace,
                Some(stem) => match ctx.load(stem, "mask") {
                    Some(mask) => Coverage::Masked(mask),
                    None => continue,
                },
            };
            let Some(mut crop) = color_map.and_then(|stem| ctx.load(stem, "color")) else {
                continue;
            };
            if let (Some(dyes), Some(stem)) = (&dyes, dye_map) {
                if dye != 0 {
                    if let Some(d) = ctx.load(stem, "dye").filter(|d| d.same_rect(&crop)) {
                        dyes.apply_armor(&mut crop.rgba, &d.rgba, crop.w, crop.h, d.l8, dye);
                    }
                }
            }
            composite(&mut color, width, &crop, &mode);
            if let Some(n) = normal_map.and_then(|stem| ctx.load(stem, "normal")) {
                composite(&mut normal, width, &n, &mode);
            }
        }
    }
    let kind = if map == BOARD_MAP { "hoverboard" } else { "armour" };
    log::info!("{kind} atlas: {width}x{height}, {} layers", ordered.len());
    Some(SkinAtlas::new(width, height, color, normal))
}

/// A decoded region crop and where it lands in the atlas.
struct Crop {
    rgba: Vec<u8>,
    w: u32,
    h: u32,
    x0: u32,
    y0: u32,
    /// Stored as single-channel L8 (matters for dye maps; see [`crate::dye`]).
    l8: bool,
}

impl Crop {
    /// An opaque-black crop covering the same atlas rectangle as `other`.
    fn black_like(other: &Crop) -> Crop {
        let rgba = [0, 0, 0, 255].repeat((other.w * other.h) as usize);
        Crop { rgba, l8: false, ..*other }
    }

    fn same_rect(&self, other: &Crop) -> bool {
        (self.w, self.h, self.x0, self.y0) == (other.w, other.h, other.x0, other.y0)
    }
}

/// How a layer's crop combines with what is already in the atlas.
enum Coverage {
    /// The layer owns the region: copy its texels over (RGBA).
    Replace,
    /// Blend through a greyscale mask crop (coverage = mask red channel).
    Masked(Crop),
}

/// Everything needed to resolve one region's crop from a map stem.
struct CropCtx<'a> {
    fs: &'a FileSystem,
    aw: u32,
    ah: u32,
    rect: &'a Rect,
    region: &'a str,
    slot_id: u16,
    /// For armour maps, the wearer's sex letter, added to a stem that has no
    /// split of its own (`AMR_X_color` → `AMR_X_M_color.Armor_Chest.tex`).
    sex_letter: Option<&'a str>,
}

impl CropCtx<'_> {
    /// Resolve `<stem>.<region>.tex` and decode it, accepting either a per-region
    /// crop (rect-sized, placed at the rect) or a full-atlas map (placed at 0,0).
    /// `None` when the stem has no split for the region or it doesn't fit.
    fn load(&self, stem: &str, kind: &str) -> Option<Crop> {
        let (region, rect, slot_id) = (self.region, self.rect, self.slot_id);
        let path = match self.sex_letter {
            None => resolve_region_split(self.fs, stem, region)?,
            Some(sex) => resolve_armor_split(self.fs, stem, region, sex)?,
        };
        let mut l8 = false;
        let tex = match self.fs.read(&path).map(|b| {
            l8 = tex::is_luminance8(&b);
            tex::decode(&b)
        }) {
            Ok(Ok(t)) => t,
            Ok(Err(e)) => {
                log::warn!("skin atlas: decode {path} failed: {e}");
                return None;
            }
            Err(e) => {
                log::warn!("skin atlas: read {path} failed: {e}");
                return None;
            }
        };
        if log::log_enabled!(log::Level::Debug) {
            let n = (tex.rgba.len() / 4).max(1) as u64;
            let (mut a_sum, mut a_min, mut a_max, mut rgb) = (0u64, 255u8, 0u8, [0u64; 3]);
            for px in tex.rgba.chunks_exact(4) {
                a_sum += px[3] as u64;
                a_min = a_min.min(px[3]);
                a_max = a_max.max(px[3]);
                for c in 0..3 {
                    rgb[c] += px[c] as u64;
                }
            }
            log::debug!(
                "atlas: slot {slot_id} {kind} {region} <- {path} {}x{} avg rgb [{} {} {}] alpha avg {} min {a_min} max {a_max}",
                tex.width, tex.height, rgb[0] / n, rgb[1] / n, rgb[2] / n, a_sum / n,
            );
        }
        let (x0, y0) = if tex.width == rect.width() && tex.height == rect.height() {
            (rect.min_x, rect.min_y)
        } else if tex.width == self.aw && tex.height == self.ah {
            (0, 0)
        } else {
            log::warn!(
                "skin atlas: slot {slot_id} {kind} {region} is {}x{}, expected {}x{} (rect) or {}x{} (atlas); skipped",
                tex.width, tex.height, rect.width(), rect.height(), self.aw, self.ah
            );
            return None;
        };
        Some(Crop { rgba: tex.rgba, w: tex.width, h: tex.height, x0, y0, l8 })
    }
}

/// Composite `crop` into the atlas `dst` (RGBA, row pitch `dw`) under `mode`.
fn composite(dst: &mut [u8], dw: u32, crop: &Crop, mode: &Coverage) {
    match mode {
        Coverage::Replace => blit(dst, dw, &crop.rgba, crop.w, crop.h, crop.x0, crop.y0, None),
        Coverage::Masked(mask) => {
            if (mask.w, mask.h, mask.x0, mask.y0) != (crop.w, crop.h, crop.x0, crop.y0) {
                log::warn!(
                    "skin atlas: mask {}x{} doesn't match its colour crop {}x{}; skipped",
                    mask.w, mask.h, crop.w, crop.h
                );
                return;
            }
            blit(dst, dw, &crop.rgba, crop.w, crop.h, crop.x0, crop.y0, Some(&mask.rgba));
        }
    }
}

/// Write `src` (RGBA, `sw * sh`) into `dst` (RGBA, row pitch `dw`) at `(x0, y0)`.
/// With no `mask` every texel (alpha included) is copied over; with a mask (RGBA,
/// same size) each texel is blended by the mask's red channel as coverage.
#[allow(clippy::too_many_arguments)]
fn blit(dst: &mut [u8], dw: u32, src: &[u8], sw: u32, sh: u32, x0: u32, y0: u32, mask: Option<&[u8]>) {
    for y in 0..sh {
        for x in 0..sw {
            let si = ((y * sw + x) * 4) as usize;
            let Some(sp) = src.get(si..si + 4) else { continue };
            let di = (((y0 + y) * dw + (x0 + x)) * 4) as usize;
            let Some(dp) = dst.get_mut(di..di + 4) else { continue };
            let cov = match mask {
                None => 255,
                Some(m) => m.get(si).copied().unwrap_or(0) as u32,
            };
            if cov == 255 {
                dp.copy_from_slice(sp);
            } else if cov != 0 {
                for c in 0..4 {
                    dp[c] = ((sp[c] as u32 * cov + dp[c] as u32 * (255 - cov)) / 255) as u8;
                }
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
            blit(&mut base, width, &t.rgba, t.width.min(width), t.height.min(height), 0, 0, None);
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

/// `ComponentRegion.componentMap` of the skin regions.
const SKIN_MAP: u32 = 0;
/// `ComponentRegion.componentMap` of the armour regions.
const ARMOR_MAP: u32 = 1;
/// `ComponentRegion.componentMap` of a hoverboard's regions.
const BOARD_MAP: u32 = 3;

/// The regions of one component map in a component layout: `ComponentRegion`
/// EnumName → `(regionId, Rect)` from `ComponentRegionRect`. The id is kept so a
/// visual's `componentRegionFlags` can gate which regions it owns. Only regions
/// whose `componentMap` is `map` are included (skin 0, armour 1, hoverboard 3; the
/// guild's share the tables but are textured elsewhere). With no
/// `layout`, the first layout that holds regions of `map` is used.
fn region_rects(fs: &FileSystem, map: u32, layout: Option<u32>) -> Option<HashMap<String, (u32, Rect)>> {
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
        let is_skin = region.get_uint(i, r_map) == map;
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
    let layout = match layout {
        Some(l) => l,
        None => (0..rect.record_count())
            .filter(|&i| region_name.get(&rect.get_uint(i, f_region)).is_some_and(|(_, ours)| *ours))
            .map(|i| rect.get_uint(i, f_layout))
            .min()?,
    };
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
    // The token goes before the map-kind suffix (`CHR_Eyes_Mask` →
    // `CHR_Eyes_Mordesh_M_Mask`); masks matter most, as every masked layer (eyes,
    // hairlines, brows) paints nothing when its mask doesn't resolve.
    for suffix in ["_color", "_normal", "_mask", "_dye"] {
        if let Some(pos) = lower.rfind(suffix) {
            let candidate = format!("{}{token}{}.{region}.tex", &base[..pos], &base[pos..]);
            if fs.find(&candidate).is_some() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Resolve an armour map stem to its `<stem>.<region>.tex` crop. A stem without
/// a crop of its own gets the wearer's sex letter before its map-kind suffix
/// (`AMR_Exile_BlackHood_color` → `AMR_Exile_BlackHood_M_color.Armor_Chest.tex`).
fn resolve_armor_split(fs: &FileSystem, stem: &str, region: &str, sex: &str) -> Option<String> {
    let qualified = qualify(stem);
    let base = &qualified[..qualified.rfind('.')?];
    let direct = format!("{base}.{region}.tex");
    if fs.find(&direct).is_some() {
        return Some(direct);
    }
    let lower = base.to_ascii_lowercase();
    for suffix in ["_color", "_normal", "_mask", "_dye"] {
        if let Some(pos) = lower.rfind(suffix) {
            let candidate = format!("{}_{sex}{}.{region}.tex", &base[..pos], &base[pos..]);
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

/// The looks a new character of a race and sex begins with ([`Figure::new`]), in the race's own faction: a fallback
/// for a figure the server gave no body.
///
/// [`Figure::new`]: openstar_lua::openstar_rules::customization::Figure::new
fn default_visuals(fs: &FileSystem, race: u8, sex: u8) -> Vec<Visual> {
    let Some(tables) = customized::customizations(fs) else { return Vec::new() };
    let race = u32::from(race);
    let figure =
        openstar_lua::openstar_rules::customization::Figure::new(&tables, race, u32::from(sex), tables.faction_of(race));
    customized::visuals(&tables, &figure)
}

/// The `ItemDisplay` fields a body piece needs: its skinned model and its skin
/// colour (slot 1) / normal (slot 2) maps.
struct ItemDisplayRow {
    skinned_model: Option<String>,
    skin_color_map: Option<String>,
    skin_normal_map: Option<String>,
    /// Greyscale coverage mask for the colour/normal maps (hair hairlines/brows);
    /// `None` means the visual owns its regions outright.
    skin_mask_map: Option<String>,
    /// Dye map (red = ramp position, see [`crate::dye`]); `None` = not dyeable.
    skin_dye_map: Option<String>,
    /// `itemColorSetId`: the colour set dyeing this display when the server
    /// supplies no dye of its own (0 = none).
    color_set_id: u32,
    /// `modelMeshId00..03`: geoset keys this visual switches on (0 = unused).
    mesh_ids: [u16; 4],
    /// The armour maps (`armorColorMap` etc.), composited into the armour atlas.
    armor_color_map: Option<String>,
    armor_normal_map: Option<String>,
    armor_mask_map: Option<String>,
    armor_dye_map: Option<String>,
    /// `componentPriority`: layer order within the atlas (lower composites first).
    priority: u32,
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
            skin_mask_map: get("skinMaskMap"),
            skin_dye_map: get("skinDyeMap"),
            armor_color_map: get("armorColorMap"),
            armor_normal_map: get("armorNormalMap"),
            armor_mask_map: get("armorMaskMap"),
            armor_dye_map: get("armorDyeMap"),
            color_set_id: itd.field_index("itemColorSetId").map(|f| itd.get_uint(rec, f)).unwrap_or(0),
            mesh_ids: std::array::from_fn(|i| {
                itd.field_index(&format!("modelMeshId0{i}"))
                    .map(|f| itd.get_uint(rec, f) as u16)
                    .unwrap_or(0)
            }),
            priority: itd
                .field_index("componentPriority")
                .map(|f| itd.get_uint(rec, f))
                .unwrap_or(0),
            region_flags,
        })
    }

    /// Whether this display is gear that covers the body: it carries a model or
    /// armour maps.
    fn is_gear(&self) -> bool {
        self.skinned_model.is_some() || self.armor_color_map.is_some()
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

/// The race's default underwear, as (pseudo-slot, displayId) visuals: `Race.tbl`'s
/// `itemDisplayIdUnderwearLegs{Male,Female}`, plus `itemDisplayIdUnderwearChestFemale`
/// for females. They are masked skin-atlas layers (no model) over Skin_Body/Arm,
/// which the real client shows wherever no legs/chest armour covers the body.
fn underwear_visuals(fs: &FileSystem, race_id: u8, sex: u8) -> Vec<Visual> {
    let Some(race) = read_tbl(fs, "ClientData://DB/Race.tbl") else { return Vec::new() };
    let Some(record) = race.record_for_id(race_id as u32) else { return Vec::new() };
    let female = sex == 1;
    let fields: &[(u16, &str)] = if female {
        &[
            (slot::UNDERWEAR_LEGS, "itemDisplayIdUnderwearLegsFemale"),
            (slot::UNDERWEAR_CHEST, "itemDisplayIdUnderwearChestFemale"),
        ]
    } else {
        &[(slot::UNDERWEAR_LEGS, "itemDisplayIdUnderwearLegsMale")]
    };
    fields
        .iter()
        .filter_map(|&(slot_id, name)| {
            let id = race.get_uint(record, race.field_index(name)?);
            (id != 0).then_some(Visual::new(slot_id, id))
        })
        .collect()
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

/// Resolve a gear `skinnedModel` stem (`Art\Item\Armor\...\AMR_X_Chest.M3`)
/// to the wearer's file: the stem with the body's `_{Race}_{M|F}` token before
/// the extension, or the stem itself when that file is missing.
fn rewrite_gear_path(fs: &FileSystem, stem: &str, wearer: &str) -> Option<String> {
    let norm = qualify(stem);
    let base = &norm[..norm.rfind('.')?];
    [format!("{base}{wearer}.m3"), format!("{base}.m3")].into_iter().find(|p| fs.find(p).is_some())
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

/// The bones of the body at `path`, the same for every figure that has it while any does. A body's bones carry every
/// keyframe of its hundreds of sequences: a copy for each figure took 17 ms to free, and a town left behind has sixty.
fn shared_bones(path: &str, bones: Arc<Vec<Bone>>) -> Arc<Vec<Bone>> {
    static OF: Mutex<Option<HashMap<String, Weak<Vec<Bone>>>>> = Mutex::new(None);
    let mut of = OF.lock().unwrap();
    let of = of.get_or_insert_with(HashMap::new);
    if let Some(shared) = of.get(path).and_then(Weak::upgrade) {
        return shared;
    }
    of.retain(|_, bones| bones.strong_count() > 0);
    of.insert(path.to_string(), Arc::downgrade(&bones));
    bones
}

pub fn load_model(fs: &FileSystem, path: &str) -> Option<Model> {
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
    fn an_atlas_has_its_mips() {
        // 128 x 64 of grey rising along x by 2 a texel.
        let picture: Vec<u8> = (0..128 * 64).flat_map(|i| [(i % 128 * 2) as u8; 4]).collect();
        let atlas = SkinAtlas::new(128, 64, picture.clone(), picture);
        let sizes: Vec<usize> = atlas.color.iter().map(|level| level.len() / 4).collect();
        assert_eq!(sizes, [128 * 64, 64 * 32, 32 * 16, 16 * 8, 8 * 4, 4 * 2, 2]);
        // Each texel the mean of four: 0 and 2, then 1 and 5.
        assert_eq!((atlas.color[1][0], atlas.color[2][0], atlas.normal[1][4]), (1, 3, 5));
    }

    #[test]
    fn a_weapon_hangs_from_its_types_points() {
        let points = |kind| weapon_points(kind).map(|p| (p.sheathed, p.drawn));
        // A sword, a staff, a rifle, a heavy gun and a Psyblade: on the back, the left model (if any) not shown there.
        assert_eq!(points(0x33), [(36, 3), (0, 2)]);
        assert_eq!(points(0x4e), [(41, 3), (0, 2)]);
        assert_eq!(points(0x31), [(37, 3), (0, 2)]);
        assert_eq!(points(0xcc), [(37, 3), (0, 2)]);
        assert_eq!(points(0x2e), [(4, 3), (0, 2)]);
        // Pistols and resonators: one on each side.
        assert_eq!(points(0x2d), [(35, 3), (34, 2)]);
        assert_eq!(points(0x4f), [(165, 3), (164, 2)]);
        // Claws show only drawn, the ones of type 0x15c at the claws' own points.
        assert_eq!(points(0x15c), [(0, 204), (0, 203)]);
        assert_eq!(points(0x30), [(0, 3), (0, 2)]);
        // One-handed ones share the greatsword's point, two-handed L ones have either's.
        assert_eq!([0x2f, 0x3b, 0x2c, 0x34, 0x32].map(|k| points(k)[0].0), [36, 36, 36, 36, 41]);
    }

    #[test]
    fn an_item_hangs_from_its_slots_point() {
        let at = |slot, kind| hold_points(slot, kind).map(|p| [p.at(true), p.at(false)]);
        assert_eq!(at(20, 0x2d), [[35, 3], [34, 2]]);
        assert_eq!(at(3, 1), [[15, 15]; 2]);
        assert_eq!(at(66, 0x174), [[188, 188]; 2]);
        // A mount's part of another slot, and a weapon in a slot of no weapon's.
        assert_eq!([at(65, 0x174), at(43, 0x33)], [[[0, 0]; 2]; 2]);
    }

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
    fn blit_replaces_without_mask_and_blends_through_mask() {
        // No mask: the source texel (alpha included) replaces the destination,
        // regardless of the source alpha — colour-map alpha is not coverage.
        let mut dst = vec![0u8; 2 * 4];
        let src = [10, 20, 30, 184, 100, 100, 100, 0];
        blit(&mut dst, 2, &src, 2, 1, 0, 0, None);
        assert_eq!(&dst, &[10, 20, 30, 184, 100, 100, 100, 0]);
        // Mask: full coverage replaces, ~50% blends, zero leaves the dest alone.
        let mut dst = vec![200u8; 3 * 4];
        let src = [0u8; 3 * 4];
        let mask = [255, 255, 255, 255, 128, 128, 128, 255, 0, 0, 0, 255];
        blit(&mut dst, 3, &src, 3, 1, 0, 0, Some(&mask));
        assert_eq!(&dst[0..4], &[0, 0, 0, 0]);
        assert_eq!(dst[4], 99); // 200 * 127/255
        assert_eq!(&dst[8..12], &[200; 4]);
    }

    #[test]
    fn blit_crops_into_a_subrect_without_touching_neighbours() {
        // 2×2 atlas; write a 1×1 opaque pixel at (1,1) only.
        let mut dst = vec![0u8; 2 * 2 * 4];
        let src = [9, 9, 9, 255];
        blit(&mut dst, 2, &src, 1, 1, 1, 1, None);
        assert_eq!(&dst[0..12], &[0; 12]); // first three pixels untouched
        assert_eq!(&dst[12..16], &[9, 9, 9, 255]); // (1,1) written
    }

    /// Which movement sequences each playable race's body carries (M3
    /// `sequence_id` = `ModelSequence.tbl` ID: 150 idle, 152 `Default_Run`,
    /// 153 `Default_Walk`, 154 `Default_WalkBackwards`). Needs game data:
    /// `OPENSTAR_DATA_PATH=<Patch> cargo test -p openstar-client -- --ignored body_sequences --nocapture`.
    #[test]
    #[ignore]
    fn body_sequences() {
        let fs = FileSystem::mount(std::env::var("OPENSTAR_DATA_PATH").expect("OPENSTAR_DATA_PATH")).unwrap();
        for race in [1u8, 3, 4, 5, 12, 13, 16] {
            for sex in [0u8, 1] {
                let Some(path) = resolve_body_path(&fs, race, sex) else { continue };
                let Some(model) = load_model(&fs, &path) else { continue };
                let has = |id: u16| model.animations.iter().find(|a| a.sequence_id == id);
                let found: Vec<String> = [150u16, 152, 153, 154, 155, 156, 157]
                    .into_iter()
                    .map(|id| match has(id) {
                        Some(a) => format!("{id}: {} ms{}", a.duration_ms(), if a.loops() { " loop" } else { "" }),
                        None => format!("{id}: -"),
                    })
                    .collect();
                println!("race {race} sex {sex} {path}: {} sequences; {}", model.animations.len(), found.join(", "));
                assert!(has(150).is_some() && has(152).is_some(), "{path}");
            }
        }
    }
}
