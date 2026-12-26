//! What the PreGame stage ([`openstar_lua::stage`], `spec/rules/screen-model-stage.md`) needs of the client: the game
//! data its scripts name ([`StageModels`], its [`StageHost`]) and the models of its actors, read here and posed and
//! drawn by the scene (`scene/stage.rs`).
//!
//! An actor from a file is parsed when a script adds it, as the scripts look for its camera and points at once; its
//! textures are decoded on a thread. A figure is assembled by the [`crate::loader`], from its [`appearance`].

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;

use glam::{Mat4, Vec3, Vec4Swizzles};
use openstar_lua::openstar_rules::customization::{self, Availability, Customizations};
use openstar_lua::openstar_rules::spell_visual::SequenceRemap;
use openstar_lua::stage::{ActorId, Dress, Figure, Matrix, Play, StageHost};
use openstar_lua::{ActorLook, ItemData, ScreenPoint, Units};
use openstar_net::{Character, ItemVisual};
use openstar_vfs::ltex::LanguageFile;
use openstar_vfs::m3::{Animation, Model};
use openstar_vfs::FileSystem;

use crate::backdrop::{self, Rig};
use crate::costume::{self, customized, Appearance, FaceBones, Visual};
use crate::particles::FxModel;
use crate::units::{columns, table};
use crate::world::DecodedTextures;

const CREATION: &str = "ClientData://DB/CharacterCreation.tbl";
const ARMOR_SETS: &str = "ClientData://DB/CharacterCreationArmorSet.tbl";
const ITEM_DISPLAY: &str = "ClientData://DB/ItemDisplay.tbl";
const ITEM_TYPE: &str = "ClientData://DB/Item2Type.tbl";
const BY_WEAPON: &str = "ClientData://DB/ModelSequenceByWeapon.tbl";

/// **Where an actor is handed to the figure builder** ([`costume::assemble_appearance`]): its race and sex with what
/// it wears, its looks' displays among that, and its face's bones: a roster character's, else the sliders'.
pub fn appearance(figure: &Figure) -> Appearance {
    let visuals = figure.dress.iter().map(|(&slot, d)| Visual {
        slot: slot as u16, display: d.display, color_set: d.color_set, dye: d.dye,
    });
    let bones = match &figure.character_bones {
        Some(bones) => FaceBones::wire(bones),
        None => FaceBones::sliders(figure.custom.sliders()),
    };
    Appearance { bones, ..Appearance::dressed(figure.custom.race() as u8, figure.custom.sex() as u8, visuals) }
}

/// The sequences a model carries, and how one that is asked for is found among them.
pub struct Sequences {
    animations: Vec<Animation>,
    tables: Rc<SequenceTables>,
}

#[derive(Default)]
struct SequenceTables {
    remap: SequenceRemap,
    /// `ModelSequence.FallBackID` by id.
    fallbacks: HashMap<u16, u16>,
}

impl Sequences {
    /// What the model plays for `play`, holding a weapon of class `weapon`: of the variants of the sequence the one its
    /// seed picks, else a fallback's, else its stand's. **PROVISIONAL**: the client reads the fallback of every
    /// sequence from a table in the model file (`FUN_1402f6c40`), which the parser leaves out.
    pub fn pick(&self, play: &Play, weapon: u32) -> Option<&Animation> {
        let asked = play.sequence as u16;
        // FUN_140048880 -> FUN_1401db470: only the default sequence is another with a weapon.
        let asked = if play.default { self.tables.remap.resolve(asked, weapon) } else { asked };
        let mut chain = crate::play::sequence_chain(&self.tables.fallbacks, asked);
        chain.push(openstar_lua::stage::DEFAULT_SEQUENCE as u16);
        let of = |id: u16| {
            let variants = || self.animations.iter().filter(move |a| a.sequence_id == id);
            crate::scene::pick_variant(variants, play.seed)
        };
        chain.into_iter().find_map(of).or_else(|| self.animations.first())
    }
}

/// What the scene knows of an actor's model, for the scripts.
pub struct PosedActor {
    pub sequences: Rc<Sequences>,
    /// The class of the weapon it holds ([`costume::weapon_class`]).
    pub weapon: u32,
    pub world: Mat4,
    /// Its attachment points in model space.
    pub points: Vec<(u16, Mat4)>,
    /// Its model can be drawn (or has nothing to draw).
    pub drawable: bool,
}

/// The gear tables, read when a script first asks for them.
struct GearTables {
    /// The items of each `CharacterCreation` row.
    creations: HashMap<u32, Vec<u32>>,
    /// The displays of each `CharacterCreationArmorSet` row, by its gear set and class.
    sets: HashMap<(u32, u32), Vec<u32>>,
    /// `ItemDisplay.item2TypeId`, and `Item2Type.itemSlotId`.
    display_types: HashMap<u32, u32>,
    type_slots: HashMap<u32, u32>,
}

impl GearTables {
    fn load(fs: &FileSystem) -> GearTables {
        let ids = |path: &str, id: &str, value: &str| -> HashMap<u32, u32> {
            let Some(t) = table(fs, path) else { return HashMap::new() };
            let Some([id, value]) = columns(&t, path, [id, value]) else { return HashMap::new() };
            (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, value))).collect()
        };
        let creations = table(fs, CREATION).and_then(|t| {
            let names = [
                "itemId0", "itemId01", "itemId02", "itemId03", "itemId04", "itemId05", "itemId06", "itemId07",
                "itemId08", "itemId09", "itemId010", "itemId011", "itemId012", "itemId013", "itemId014", "itemId015",
            ];
            let [id] = columns(&t, CREATION, ["ID"])?;
            let items = columns(&t, CREATION, names)?;
            Some((0..t.row_count).map(|r| (t.u32(r, id), items.iter().map(|&c| t.u32(r, c)).collect())).collect())
        });
        let sets = table(fs, ARMOR_SETS).and_then(|t| {
            let names = [
                "itemDisplayId00", "itemDisplayId01", "itemDisplayId02", "itemDisplayId03", "itemDisplayId04",
                "itemDisplayId05", "itemDisplayId06", "itemDisplayId07", "itemDisplayId08", "itemDisplayId09",
                "itemDisplayId10", "itemDisplayId11",
            ];
            let [set, class] = columns(&t, ARMOR_SETS, ["creationGearSetEnum", "classId"])?;
            let displays = columns(&t, ARMOR_SETS, names)?;
            let row = |r| ((t.u32(r, set), t.u32(r, class)), displays.iter().map(|&c| t.u32(r, c)).collect());
            Some((0..t.row_count).map(row).collect())
        });
        GearTables {
            creations: creations.unwrap_or_default(),
            sets: sets.unwrap_or_default(),
            display_types: ids(ITEM_DISPLAY, "ID", "item2TypeId"),
            type_slots: ids(ITEM_TYPE, "ID", "itemSlotId"),
        }
    }
}

/// An actor file's model on its way to the GPU: gated as a creature's without mesh keys of its own is, with its
/// textures, and its particle effects.
pub struct FileModel {
    pub model: Model,
    pub textures: DecodedTextures,
    pub fx: Option<Arc<FxModel>>,
}

/// The path and model a decoding thread hands back.
type Decoded = (String, FileModel);

enum Decoding {
    Asked,
    Done(Option<Rc<FileModel>>),
}

/// The stage's models and data.
pub struct StageModels {
    fs: Arc<FileSystem>,
    files: RefCell<HashMap<String, Option<Rc<Rig>>>>,
    sequences: Rc<SequenceTables>,
    gear: RefCell<Option<Rc<GearTables>>>,
    /// The session's item records; read here when there is no session.
    items: RefCell<Option<Rc<ItemData>>>,
    /// The customization's tables and texts, read when the first figure is made.
    customizations: OnceCell<Rc<Customizations>>,
    texts: OnceCell<Option<LanguageFile>>,
    /// The account whose entitlements open races and classes, and what they open, worked out when a code is first read.
    account: RefCell<Option<Rc<Units>>>,
    availability: RefCell<Option<Rc<Availability>>>,
    pub(crate) posed: RefCell<HashMap<ActorId, PosedActor>>,
    /// The camera and the screen's size the stage was last seen with.
    seen: Cell<(Mat4, (f32, f32))>,
    decoding: RefCell<HashMap<String, Decoding>>,
    done: (Sender<Decoded>, Receiver<Decoded>),
}

impl StageModels {
    pub fn new(fs: Arc<FileSystem>) -> StageModels {
        let remap = table(&fs, BY_WEAPON).and_then(|t| {
            SequenceRemap::from_tbl(&t).map_err(|e| log::warn!("{BY_WEAPON}: {e}")).ok()
        });
        let sequences = SequenceTables {
            remap: remap.unwrap_or_default(),
            fallbacks: crate::play::sequence_fallbacks(&fs),
        };
        StageModels {
            fs,
            files: RefCell::default(),
            sequences: Rc::new(sequences),
            gear: RefCell::default(),
            items: RefCell::default(),
            customizations: OnceCell::new(),
            texts: OnceCell::new(),
            account: RefCell::default(),
            availability: RefCell::default(),
            posed: RefCell::default(),
            seen: Cell::new((Mat4::IDENTITY, (1.0, 1.0))),
            decoding: RefCell::default(),
            done: mpsc::channel(),
        }
    }

    pub fn fs(&self) -> &Arc<FileSystem> {
        &self.fs
    }

    /// The session's items, once there is one.
    pub fn set_items(&self, items: Rc<ItemData>) {
        *self.items.borrow_mut() = Some(items);
    }

    /// A character screen begins for this account. The client works the races and classes out as it makes each actor
    /// (`FUN_14002e8d0`); an entitlement that comes while the screen is up is taken with the next one here.
    pub fn set_account(&self, units: Rc<Units>) {
        self.account.replace(Some(units));
        self.availability.replace(None);
    }

    /// The figure of a character of the list as `ApplyCharacterToActor` (`FUN_140027380`) and
    /// `ApplyCharacterToCostumeWindow` (`FUN_1400275b0`) show it: its visuals, and in the slots 1 to 6 and 20 nothing
    /// where the entry's mask lacks the slot's bit, else the item of its costume there if there is one (the entry's
    /// first seven pairs, `Item2.tbl` id and dye, `+0x2d0` and `+0x2ec`).
    ///
    /// The test server puts the customization's labels and values in those pairs (`spec/protocol/_STRUCTS.md`,
    /// "CharacterEntry"), so the client takes the first label, 1, for item 1, a chest piece.
    pub fn character(&self, ch: &Character) -> Figure {
        let worn = Appearance::of(ch).visuals.into_iter();
        let mut dress: BTreeMap<u32, Dress> = worn
            .map(|v| (u32::from(v.slot), Dress { display: v.display, color_set: v.color_set, dye: v.dye }))
            .collect();
        let items = self.items();
        for (i, slot) in [1, 2, 3, 4, 5, 6, u32::from(costume::WEAPON_PRIMARY)].into_iter().enumerate() {
            if ch.gear_mask >> i & 1 == 0 {
                dress.remove(&slot);
            } else if let Some((item, dye)) =
                ch.customization.get(i).and_then(|&(id, dye)| Some((items.items.get(&id)?, dye))).filter(|(i, _)| i.item_display != 0)
            {
                dress.insert(slot, Dress { display: item.item_display, color_set: item.color_set, dye });
            }
        }
        Figure::character(ch.race.into(), ch.sex.into(), dress, ch.bones.clone())
    }

    /// `ch`, just created from `CharacterCreation` row `row`, as the server will list it: with the displays of its looks
    /// and the row's gear.
    pub fn created(&self, mut ch: Character, row: u32) -> Character {
        let tables = self.customizations();
        let (race, sex) = (u32::from(ch.race), u32::from(ch.sex));
        let figure = customization::Figure::with_looks(&tables, race, sex, ch.faction, ch.customization.iter().copied());
        let visual = |slot: u32, display_id| ItemVisual { slot: slot as u16, display_id, colour_set_id: 0, dye_data: 0 };
        ch.appearance = figure.visuals(&tables).into_iter().map(|v| visual(v.slot, v.display)).collect();
        ch.gear = self.creation_gear(row).unwrap_or_default().into_iter().map(|(slot, display)| visual(slot, display)).collect();
        ch
    }

    /// The item records: the session's, else read here once.
    fn items(&self) -> Rc<ItemData> {
        Rc::clone(self.items.borrow_mut().get_or_insert_with(|| {
            log::info!("stage: no session; reading the item data");
            Rc::new(crate::units::items(Some(&self.fs)))
        }))
    }

    /// What `CreateCharacter` sends of `figure`: the value of every label, and the changes to the bones of its face.
    pub fn creation_look(&self, figure: &Figure) -> ActorLook {
        let bones = customized::creation_bones(&self.fs, &self.customizations(), &figure.custom);
        ActorLook { labels: figure.custom.chosen(), bones }
    }

    /// The model file at `path` (as the scripts write it).
    pub fn file(&self, path: &str) -> Option<Rc<Rig>> {
        if let Some(known) = self.files.borrow().get(path) {
            return known.clone();
        }
        let start = std::time::Instant::now();
        let rig = Rig::load(&self.fs, path).map(Rc::new);
        log::debug!("stage: {path} read in {:.1?}", start.elapsed());
        self.files.borrow_mut().insert(path.to_owned(), rig.clone());
        rig
    }

    /// The sequences of `model`.
    pub fn sequences(&self, model: &Model) -> Rc<Sequences> {
        Rc::new(Sequences { animations: model.animations.clone(), tables: Rc::clone(&self.sequences) })
    }

    /// The model file at `path` to upload, `None` while its textures are being decoded, and `Some(None)` when it has
    /// nothing to draw.
    pub fn drawn_file(&self, path: &str) -> Option<Option<Rc<FileModel>>> {
        for (path, model) in self.done.1.try_iter() {
            self.decoding.borrow_mut().insert(path, Decoding::Done(Some(Rc::new(model))));
        }
        let mut decoding = self.decoding.borrow_mut();
        match decoding.get(path) {
            Some(Decoding::Done(model)) => return Some(model.clone()),
            Some(Decoding::Asked) => return None,
            None => {}
        }
        let Some(rig) = self.file(path).filter(|r| !(r.model.indices.is_empty() && r.model.effects.is_empty())) else {
            decoding.insert(path.to_owned(), Decoding::Done(None));
            return Some(None);
        };
        let (fs, tx, mut model, name) =
            (Arc::clone(&self.fs), self.done.0.clone(), rig.model.clone(), path.to_owned());
        let spawned = std::thread::Builder::new().name("stage-model".into()).spawn(move || {
            costume::apply_geoset_gating(&mut model, &[], &name);
            crate::particles::free_glow(&mut model);
            let textures = DecodedTextures::decode_all(Arc::clone(&fs), std::slice::from_ref(&model));
            let fx = (!model.effects.is_empty()).then(|| FxModel::load(&fs, &name));
            let fx = fx.transpose().unwrap_or_else(|e| {
                log::warn!("stage: effects of {name}: {e:#}");
                None
            });
            let _ = tx.send((name, FileModel { model, textures, fx: fx.map(Arc::new) }));
        });
        let state = match spawned {
            Ok(_) => Decoding::Asked,
            Err(e) => {
                log::warn!("stage: {path}: {e}");
                Decoding::Done(None)
            }
        };
        decoding.insert(path.to_owned(), state);
        None
    }

    /// The camera and screen the stage is seen with this frame.
    pub fn set_seen(&self, view_proj: Mat4, size: (f32, f32)) {
        self.seen.set((view_proj, size));
    }

    pub fn seen(&self) -> (Mat4, (f32, f32)) {
        self.seen.get()
    }

    fn gear(&self) -> Rc<GearTables> {
        Rc::clone(self.gear.borrow_mut().get_or_insert_with(|| {
            let start = std::time::Instant::now();
            let tables = Rc::new(GearTables::load(&self.fs));
            log::debug!("stage: gear tables read in {:.1?}", start.elapsed());
            tables
        }))
    }

    /// The class of the weapon `figure` holds.
    pub fn weapon(&self, figure: &Figure) -> u32 {
        let held = figure.dress.get(&u32::from(costume::WEAPON_PRIMARY)).map(|d| d.display);
        held.and_then(|d| self.gear().display_types.get(&d).copied()).map_or(0, costume::weapon_class)
    }
}

impl StageHost for StageModels {
    /// Only the map every PreGame script names is drawn ([`backdrop::PREGAME_WORLD_ID`]).
    fn has_map(&self, id: u32) -> bool {
        let built = id == backdrop::PREGAME_WORLD_ID;
        if !built {
            log::warn!("stage: map {id} is not built");
        }
        built
    }

    fn has_file(&self, path: &str) -> bool {
        self.file(path).is_some()
    }

    fn has_body(&self, race: u32, gender: u32) -> bool {
        costume::resolve_body_path(&self.fs, race as u8, gender as u8).is_some()
    }

    /// FUN_14004adb0: the items with kind flag 0x400 and an equipped slot (`+0x154`, `+0x180`), each its type's slot
    /// and its display (`+0x17c`, `+0x184`).
    fn creation_gear(&self, id: u32) -> Option<Vec<(u32, u32)>> {
        let gear = self.gear();
        let row = gear.creations.get(&id)?;
        let items = self.items();
        let worn = row.iter().filter_map(|i| items.items.get(i)).filter(|i| i.kind_flags & 0x400 != 0 && i.slot_flags != 0);
        Some(worn.map(|i| (i.item_slot, i.item_display)).collect())
    }

    /// FUN_14004aed0: each display in its item type's slot.
    fn gear_set(&self, set: u32, class: u32) -> Option<Vec<(u32, u32)>> {
        let gear = self.gear();
        let slot = |display: &u32| gear.type_slots.get(gear.display_types.get(display)?).copied();
        Some(gear.sets.get(&(set, class))?.iter().filter_map(|d| Some((slot(d)?, *d))).collect())
    }

    fn is_drawable(&self, actor: ActorId) -> bool {
        self.posed.borrow().get(&actor).is_some_and(|p| p.drawable)
    }

    fn point(&self, actor: ActorId, point: u32) -> Option<Matrix> {
        let posed = self.posed.borrow();
        let p = posed.get(&actor)?;
        let (_, at) = p.points.iter().find(|(id, _)| u32::from(*id) == point)?;
        Some((p.world * *at).to_cols_array())
    }

    /// A sequence of no length ends with its blend (`FUN_1402f80c0`, `+0x3c`).
    fn length(&self, actor: ActorId, play: &Play) -> Option<f32> {
        let posed = self.posed.borrow();
        let p = posed.get(&actor)?;
        let a = p.sequences.pick(play, p.weapon)?;
        Some(match a.end_ms.saturating_sub(a.start_ms) {
            0 => f32::from(a.blend_ms).max(1.0),
            length => length as f32,
        })
    }

    fn project(&self, at: [f32; 3]) -> ScreenPoint {
        let (view_proj, size) = self.seen();
        project(view_proj, size, Vec3::from_array(at))
    }

    fn customizations(&self) -> Rc<Customizations> {
        Rc::clone(self.customizations.get_or_init(|| {
            let start = std::time::Instant::now();
            let tables = Rc::new(customized::customizations(&self.fs).unwrap_or_default());
            log::debug!("stage: customization read in {:.1?}", start.elapsed());
            tables
        }))
    }

    fn availability(&self) -> Rc<Availability> {
        Rc::clone(self.availability.borrow_mut().get_or_insert_with(|| {
            let account = self.account.borrow();
            let entitlement = |id| account.as_ref().map_or(0, |a| a.account_entitlement(id));
            Rc::new(customized::availability(&self.fs, &self.customizations(), entitlement).unwrap_or_default())
        }))
    }

    fn text(&self, id: u32) -> String {
        let texts = self.texts.get_or_init(|| {
            crate::units::language(&self.fs).map_err(|e| log::warn!("stage: texts: {e}")).ok()
        });
        texts.as_ref().and_then(|t| t.get(id)).unwrap_or_default()
    }
}

/// Where a place is on a screen of `size` (`FUN_14004bdc0`): what is behind the camera is divided by its distance
/// too, not turned about.
fn project(view_proj: Mat4, size: (f32, f32), at: Vec3) -> ScreenPoint {
    let clip = view_proj * at.extend(1.0);
    let p = clip.xyz() / clip.w.abs().max(f32::MIN_POSITIVE);
    let on_screen = clip.w > 0.0 && p.x.abs() <= 1.0 && p.y.abs() <= 1.0;
    ScreenPoint { x: (p.x + 1.0) * 0.5 * size.0, y: (0.5 - p.y * 0.5) * size.1, depth: p.z, on_screen }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sequence(sequence_id: u16, start_ms: u32, end_ms: u32, weight: u16) -> Animation {
        Animation { sequence_id, start_ms, end_ms, weight, ..Default::default() }
    }

    fn play(sequence: u32, seed: u16) -> Play {
        Play {
            sequence, class: 1, loops: true, tells: false, speed: 1.0, from: 0.0, seed, serial: 1, default: false,
        }
    }

    #[test]
    fn a_sequence_is_found_by_its_variants_then_its_fallbacks() {
        let tables = SequenceTables { remap: SequenceRemap::default(), fallbacks: HashMap::from([(7723, 5612)]) };
        let animations = vec![
            sequence(5612, 0, 10, 100), sequence(150, 10, 20, 50), sequence(150, 20, 30, 50), sequence(1122, 40, 40, 100),
        ];
        let s = Sequences { animations, tables: Rc::new(tables) };
        let start = |id, seed| s.pick(&play(id, seed), 0).unwrap().start_ms;
        assert_eq!([start(150, 0), start(150, 0xffff)], [10, 20]);
        // By its fallback, by the stand, and one that holds a single pose.
        assert_eq!([start(7723, 0), start(9999, 0), start(1122, 0)], [0, 10, 40]);
    }

    #[test]
    fn places_are_projected_from_the_corner_down() {
        let view_proj = Mat4::perspective_rh(90f32.to_radians(), 2.0, 1.0, 101.0);
        let p = project(view_proj, (200.0, 100.0), Vec3::new(0.0, 5.0, -10.0));
        assert!((p.x - 100.0).abs() < 1e-3 && (p.y - 25.0).abs() < 1e-3 && p.on_screen, "{p:?}");
        assert!(!project(view_proj, (200.0, 100.0), Vec3::new(0.0, 0.0, 10.0)).on_screen);
    }

    #[test]
    fn an_actor_is_handed_over_with_what_it_wears() {
        let custom = openstar_lua::openstar_rules::customization::Figure::new(&Customizations::default(), 4, 1, 0);
        let mut figure = Figure { custom, ..Default::default() };
        figure.dress.insert(1, Dress { display: 7, color_set: 1, dye: 2 });
        figure.dress.insert(24, Dress { display: 9, ..Default::default() });
        let a = appearance(&figure);
        // The body's own come first, the skin before the rest.
        assert_eq!((a.race, a.sex, a.visuals.iter().map(|v| v.slot).collect::<Vec<_>>()), (4, 1, vec![24, 1]));
        assert_eq!(a.visuals[1], Visual { slot: 1, display: 7, color_set: 1, dye: 2 });
        // A roster character's bones are its own, not what the sliders make.
        assert_eq!(a.bones, FaceBones::default());
        figure.character_bones = Some(vec![0.5]);
        assert_eq!(appearance(&figure).bones, FaceBones::wire(&[0.5]));
    }
}
