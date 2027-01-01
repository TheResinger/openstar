//! The other units the server registers around the player, as the world draws them: where each stands and which
//! creature model it wears (`spec/rules/creature-presentation.md` §2).
//!
//! - 0x0262 RegisterWorldUnit carries the unit's `Creature2` row (in its kind body) and the `Creature2DisplayInfo`
//!   row the server picked (`display_info_id`, packet `+0x118`, stored at unit `+0xd08` by `FUN_14047c210`); its
//!   entity commands (`entries_98`) place it. 0x0905 UnitModelUpdate changes the display, 0x0638 UnitCommands
//!   move and turn the unit, and 0x0355 UnitDestroy removes it. A world change forgets every unit.
//! - The model is the display row's `assetPath` (the `Creature2DisplayInfo` route of `FUN_140466ec0` /
//!   `FUN_1401dab50`), its submeshes gated by the row's `modelMeshId00..15`, its `assetTexture00..05` in the model's
//!   substitution slots `modelTextureId00..05`, at scale `Creature2.modelScale * Creature2DisplayInfo.scale`
//!   (`FUN_14047a940`).
//! - The facing is `SetRotation`'s `x`, the yaw (0 faces −z, `spec/protocol/_STRUCTS.md`), turned like the player's
//!   figure (the model faces +z).
//! - Between commands the unit moves along its position track, on the client's clock, eased toward each new
//!   key ([`crate::unit_track`]); [`Entities::tick`] plays it each frame.
//! - Each unit's legs follow its `SetState` and `SetMove`: with the moving bit (0x2) its move, turned into the
//!   unit's frame, picks a gear at its display's land speeds (`Creature2DisplayInfo.walkLand` / `runLand`, a
//!   player's 3 and 8 m/s) and the gear a sequence ([`openstar_rules::locomotion`]); airborne (0x4) it plays the
//!   jump loop. A change of motion plays the client's one-shot first (take-off, double jump, landing, start), and
//!   the figure blends between sequences through `ModelSequenceTransition.tbl` and back to standing over
//!   `GameFormula` 270 (`locomotion::one_shot`). **PROVISIONAL**: a unit that has sent no `SetState` (the
//!   `*Defaults` commands derive it from the track) takes its track's speed as its move.
//!
//! - A display row with no `assetPath` (dressed NPCs), or no display at all with a race (players), is a humanoid:
//!   the `Race.tbl` rig of its race and sex (the row's `raceId` / `sex`, else the unit's own from the 0x0262
//!   player body or 0x0905), dressed as `FUN_1404674c0` layers it, each step overriding the same item slot:
//!   the display row's `itemDisplayId00..19` (up to the first 0), the `Creature2OutfitInfo` row's
//!   `itemDisplayId00..05` with their `itemColorSetId00..05` (0x0262 `+0x11c`, 0x0905 `outfit_info_id`), then
//!   the wire visuals (0x0262 `entries_b8`, 0x0905, 0x0933; display 0 empties the slot). A display's slot is
//!   its `ItemDisplay.item2TypeId`'s `Item2Type.itemSlotId`. The figure is assembled by
//!   [`crate::costume::assemble_appearance`] on a worker thread, one per distinct appearance.
//!
//! - A creature model's costume is layered the same way over its display's items, but builds no skin when the
//!   display names no race (costume `+0xb34`, `FUN_1401df8f0`): it holds only its items' object models (the
//!   outfits' weapons). They are assembled on the worker thread once per display and set of items ([`held_key`])
//!   and posed from each unit's body (`spec/rules/creature-presentation.md` §2.2).
//! - A unit the store has dead ([`Units::death_pose`]) plays its death and lies in its last frame, one first drawn
//!   dead from the start (`spec/rules/creature-presentation.md` §5.1).
//!
//! - A unit that stands for one of the map's props has no model of its own: it plays its sequences on the prop, which the
//!   map then does not draw ([`Entities::bind_props`], `spec/rules/doors-and-barriers.md` §2.4).
//!
//! - A scripted cinematic's actors are units here too ([`Entities::place_actor`]), which only it moves and shows.
//!
//! - `Platform` and `SimpleCollidable` units stop a mover by their models' collision meshes ([`Entities::solids`]), and a
//!   unit that stands on another (`SetPlatform`) has its place and its facing in that one's space
//!   ([`Entities::frame`], `spec/rules/locomotion.md` §1.2).
//!
//! **PROVISIONAL**, not done yet: skin FX; the skin and skinned items of a creature display that names a race (cinematic
//! and test models, `LavekaBoss`, `Chua_M`); `Creature2.itemIdDisplayItemRight` (the slot-20 item `FUN_1404674c0`
//! reads at `unit + 0x18`'s `+0x144`) and the items' attached models (`attachedModel`); the other movement
//! commands (velocities, position keys), which leave a unit where its last position put it (a path is walked and a
//! spline gone along, `unit_track`); the facing is eased toward the last `SetRotation` like the position, not played from its own track; the hover
//! and fly ground offsets; and the AOI fade.

use std::cell::{Cell, OnceCell};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

use glam::{Mat4, Quat, Vec3};
use openstar_lua::openstar_rules::emote::{self, Emotes, POSTURE_EMOTE};
use openstar_lua::openstar_rules::locomotion::{self, BodyTurn, Motion, Stance, TurnPose};
use openstar_lua::openstar_rules::spline::{Spline, Splines};
use openstar_lua::openstar_rules::swim::{self, Lie, MODE_SWIM, PLAYER_WATER_SPEEDS, STATE_IN_WATER, STATE_PITCH};
use openstar_lua::openstar_rules::{cinematic, unit};
use openstar_lua::{registered_creature_id, Units};
use openstar_net::NetEvent;
use openstar_protocol::commands::{set_position, set_rotation};
use openstar_protocol::wire::{
    AnyMessage, EntityCommand, EntityCommandBody, RegisterUnitCreature, RegisterUnitEntries88Body, RegisterUnitEntriesB8,
    RegisterUnitKindBody, RegisterUnitVariantF0, RegisterWorldUnit, UnitEmote, F16,
};
use openstar_vfs::FileSystem;

use crate::loot::Flight;
use crate::unit_track::{ease_angle, ease_yaw, ClockFit, PositionTrack, SplineTrack, EASE_RATE};

/// Halvings a second of the body's turn toward its move: `FUN_1405b5070` passes `exp(−dt · ln 2 · 32)` (its
/// `local_3fc`, in `xmm11` at `0x1405b75e8`) to the ease at `0x1405b75ef`. A swimming unit's (mode 1) is
/// [`swim::TURN_RATE`].
pub(crate) const BODY_TURN_RATE: f32 = 32.0;
/// Halvings a second of the way a track goes (unit `+0xfc0`), which `SetRotationDefaults` faces along.
const TRACK_TURN_RATE: f32 = 4.0;
/// A unit that gets on by more than this (m/s) was put there, and has no speed for it (`FUN_1405b5070`).
const JUMP_SPEED: f32 = 1000.0;

use crate::costume::{self, Appearance, Costume, FaceBones, Visual};
use crate::scene::FigureAnimator;
use crate::world::DecodedTextures;
use crate::preview::Look;
use openstar_lua::openstar_ui::{CostumeItem, CostumeLook, CostumeSource};

const CREATURE2: &str = "ClientData://DB/Creature2.tbl";
const DISPLAY_INFO: &str = "ClientData://DB/Creature2DisplayInfo.tbl";
const OUTFIT_INFO: &str = "ClientData://DB/Creature2OutfitInfo.tbl";
const DISPLAY_GROUPS: &str = "ClientData://DB/Creature2DisplayGroupEntry.tbl";
const OUTFIT_GROUPS: &str = "ClientData://DB/Creature2OutfitGroupEntry.tbl";
const ITEM_DISPLAY: &str = "ClientData://DB/ItemDisplay.tbl";
const EMOTE_TRANSITIONS: &str = "ClientData://DB/EmoteSequenceTransition.tbl";
const ITEM2_TYPE: &str = "ClientData://DB/Item2Type.tbl";

/// Whether a unit of a kind stands upright whatever its rotation says (unit `+0x133c`, `0x1405b523d`): the creatures, their
/// riders' mounts and vehicles, the players and the pets. The others, props and platforms, are turned about all three axes.
///
/// **PROVISIONAL**: the client goes by the movement mode, too: one of these that flies or swims leans.
fn is_upright(kind: u32) -> bool {
    matches!(kind, 0 | 3 | 5 | 6 | 7 | 20 | 23 | 24 | 25 | 27)
}

/// Whether a mover, a sight and the camera meet a unit of a kind (its actor's `+0xe4`, `0x14038d520`): only these two.
fn is_solid(kind: u32) -> bool {
    matches!(kind, unit::kind::PLATFORM | unit::kind::SIMPLE_COLLIDABLE)
}

/// `unit_kind`s never drawn: `HiddenSpell` (21, an invisible caster), `Trigger` (22, a volume) and `Camera` (28).
const UNDRAWN_KINDS: [u32; 3] = [21, 22, 28];

/// The `unit_kind`s whose posture opens and closes the prop they stand for: `Door` and `DestructibleDoor`.
const DOOR_KINDS: [u32; 2] = [4, 30];

/// Whether a unit of `kind` in `posture` lets nobody through the prop it stands for: only a door in `AP_State0` does, and
/// one in no state yet is open (`FUN_14046cdc0`). `None` for a unit that is no door, which leaves the prop as it is.
pub(crate) fn shut(kind: u32, posture: u32) -> Option<bool> {
    DOOR_KINDS.contains(&kind).then_some(posture == locomotion::POSTURE_STATE0)
}

/// The bits of the ids the client gives a cinematic's units.
const ACTOR_IDS: u32 = 0xC000_0000;

/// The guid of the prop a binding names (unit `+0x1708`, `+0x1710`); `None` for no prop. The second part is 0 for every
/// prop of a map (`spec/rules/doors-and-barriers.md` §2.3). **PROVISIONAL**: one with it set, as a housing plug's, is told
/// from no other and so left without a model.
pub(crate) fn bound_guid(guid: u64, aux: u32) -> Option<u64> {
    match (guid, aux) {
        (0, _) => None,
        (guid, 0) => Some(guid),
        _ => Some(u64::MAX),
    }
}

/// The posture a unit is registered in, stat 12 (`FUN_140458140`), and its emote, stat 13.
fn spawn_posture(r: &RegisterWorldUnit) -> (u32, u32) {
    let stat = |id| r.entries_88.iter().rfind(|s| s.stat == id).map(|s| &s.body);
    let (posture, with) = match stat(openstar_lua::stat::POSTURE) {
        Some(RegisterUnitEntries88Body::Tag0(v)) => (v.value_0, 0),
        Some(RegisterUnitEntries88Body::Tag2(v)) => (v.value_0, v.value_1),
        _ => (0, 0),
    };
    match stat(openstar_lua::stat::EMOTE) {
        Some(RegisterUnitEntries88Body::Tag0(v)) => (posture, v.value_0),
        _ => (posture, with),
    }
}

/// A unit and the sequence an emote has it stand in, 0 for none.
#[derive(Debug, Clone)]
pub struct Emoting {
    pub creature: u32,
    /// Its model's file: the display's, or a figure's body.
    pub model: Option<String>,
    pub stands: u16,
}

/// What the world draws of a `Creature2DisplayInfo` row.
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayModel {
    /// `assetPath`.
    pub path: String,
    /// `scale`.
    pub scale: f32,
    /// `modelMeshId00..15`, the non-zero ones: the geoset keys switched on.
    pub mesh_keys: Vec<u16>,
    /// `itemDisplayId00..19` up to the first 0.
    pub items: Vec<u32>,
    /// The textures the row puts in the model's substitution slots: `modelTextureId00..05` with
    /// `assetTexture00..05`.
    pub textures: Vec<(u16, String)>,
}

/// A `Creature2DisplayInfo` row with no model: a humanoid's race, sex and item displays.
#[derive(Debug, Clone, PartialEq)]
pub struct HumanoidDisplay {
    /// `raceId` (0: the unit's own race).
    pub race: u8,
    /// `sex`.
    pub sex: u8,
    /// `scale`.
    pub scale: f32,
    /// `itemDisplayId00..19` up to the first 0.
    pub items: Vec<u32>,
}

/// `Creature2DisplayInfo` rows with a model, and `Creature2.modelScale` by id.
#[derive(Debug, Default)]
pub struct DisplayTables {
    pub displays: HashMap<u32, DisplayModel>,
    pub creature_scales: HashMap<u32, f32>,
    pub humanoids: HashMap<u32, HumanoidDisplay>,
    /// `Creature2OutfitInfo`: `(itemDisplayId, itemColorSetId)` up to the first 0 display.
    pub outfits: HashMap<u32, Vec<(u32, u32)>>,
    /// `ItemDisplay` id → item slot (`item2TypeId` → `Item2Type.itemSlotId`).
    pub item_slots: HashMap<u32, u16>,
    /// `ItemDisplay` id → `item2TypeId`.
    pub item_types: HashMap<u32, u32>,
    /// The `ItemDisplay` ids with an `objectModel`: the items a creature model holds.
    pub objects: HashSet<u32>,
    /// `Creature2DisplayInfo` `walkLand` / `runLand` by id.
    pub land_speeds: HashMap<u32, (f32, f32)>,
    /// The same in the water: `walkWater`, `runWater`.
    pub water_speeds: HashMap<u32, (f32, f32)>,
    /// `Creature2DisplayInfo.hitRadius` by id.
    pub hit_radii: HashMap<u32, f32>,
    /// `Race.mountScaleMale` / `mountScaleFemale` by id: the size of what one of that race rides.
    pub mount_scales: HashMap<u8, [f32; 2]>,
    /// `Creature2` id → its `(creature2DisplayGroupId, creature2OutfitGroupId)`, for a creature shown by its id alone
    /// ([`Entities::look`]).
    pub creature_groups: HashMap<u32, (u32, u32)>,
    /// `Creature2DisplayGroupEntry` and `Creature2OutfitGroupEntry` by group.
    pub display_groups: HashMap<u32, Group>,
    pub outfit_groups: HashMap<u32, Group>,
    /// `Creature2.creature2DisplayInfoIdPortraitOverride` by id, where not 0.
    pub portraits: HashMap<u32, u32>,
    pub emotes: Emotes,
}

/// What an emote has the scene play besides what its unit stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmoteCue {
    /// The unit stands otherwise now, with this `VisualEffect` on it until it stands otherwise again, 0 for none.
    Stand { unit: u32, effect: u32 },
    /// A sequence and a `VisualEffect` played once, 0 for none.
    Once { unit: u32, sequence: u16, effect: u32, seed: u32 },
}

/// One unit to draw this frame.
#[derive(Debug, Clone, PartialEq)]
pub struct UnitPlacement {
    pub unit: u32,
    /// The model or figure key ([`model_key`], [`costume_key`]).
    pub key: Arc<str>,
    pub world: Mat4,
    /// The sequences to play, the first the model carries (each before its own `FallBackID`s).
    pub sequences: Vec<u16>,
    /// A one-shot to play first, raised by the change of motion this frame, and whether it plays again over the
    /// loop already playing.
    pub one_shot: Option<(u16, bool)>,
    /// Just come to a stand: the stand blends in over `GameFormula` 270's time.
    pub stopped: bool,
    /// How fast (m/s) it goes ahead of its body, for its size, which its legs keep step with ([`locomotion::going`]).
    pub going: f32,
    /// The sequence the unit died with, while it lies dead: played in place of the others.
    pub death: Option<u16>,
    /// The key of the item models a creature holds ([`held_key`]), `None` for none (and for a figure, which holds
    /// its own).
    pub held: Option<Arc<str>>,
    /// How its figure shows the turn of its body, which `world` has.
    pub turn: TurnPose,
    /// The colour of a drop's outline, `None` for any other unit.
    pub outline: Option<[f32; 3]>,
    /// How a cinematic's actor is shown, `None` for a unit no cinematic does anything with.
    pub actor: Option<Actor>,
    /// The map's prop it is ([`Entities::bind_props`]): `key` and `world` are the prop's then.
    pub prop: Option<u64>,
    /// The unit it hangs in and the `ModelAttachment` it hangs from: the model of a drop's creature, in the drop.
    pub hangs: Option<(u32, u16)>,
}

/// A prop of the map a unit stands for: where it is and what it is made of.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundProp {
    /// [`prop_model_key`] of its model.
    pub key: Arc<str>,
    pub world: Mat4,
}

/// A cinematic's actor, as the scene draws it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Actor {
    /// Whether it is in the picture. One that is not is kept ready.
    pub shown: bool,
    /// The unit it hangs on and the `ModelAttachment` it hangs from.
    pub attached: Option<(u32, u16)>,
}


impl DisplayTables {
    pub fn load(fs: &FileSystem) -> DisplayTables {
        let mut out = DisplayTables::default();
        if let Some(t) = crate::units::table(fs, DISPLAY_INFO) {
            let mesh: Vec<usize> = (0..16).filter_map(|i| t.column_index(&format!("modelMeshId{i:02}"))).collect();
            let items: Vec<usize> = (0..20).filter_map(|i| t.column_index(&format!("itemDisplayId{i:02}"))).collect();
            let textures: Vec<(usize, usize)> = (0..6)
                .filter_map(|i| {
                    Some((t.column_index(&format!("modelTextureId{i:02}"))?, t.column_index(&format!("assetTexture{i:02}"))?))
                })
                .collect();
            let rig = crate::units::columns(&t, DISPLAY_INFO, ["raceId", "sex"]);
            if let Some([id, walk, run]) = crate::units::columns(&t, DISPLAY_INFO, ["ID", "walkLand", "runLand"]) {
                out.land_speeds = (0..t.row_count).map(|r| (t.u32(r, id), (t.f32(r, walk), t.f32(r, run)))).collect();
            }
            if let Some([id, walk, run]) = crate::units::columns(&t, DISPLAY_INFO, ["ID", "walkWater", "runWater"]) {
                out.water_speeds = (0..t.row_count).map(|r| (t.u32(r, id), (t.f32(r, walk), t.f32(r, run)))).collect();
            }
            if let Some([id, radius]) = crate::units::columns(&t, DISPLAY_INFO, ["ID", "hitRadius"]) {
                out.hit_radii = (0..t.row_count).map(|r| (t.u32(r, id), t.f32(r, radius))).collect();
            }
            if let Some([id, path, scale]) = crate::units::columns(&t, DISPLAY_INFO, ["ID", "assetPath", "scale"]) {
                for r in 0..t.row_count {
                    let asset = t.str(r, path);
                    let display_items = || items.iter().map(|&c| t.u32(r, c)).take_while(|&d| d != 0).collect();
                    if asset.is_empty() {
                        if let Some([race, sex]) = rig {
                            let items = display_items();
                            let h = HumanoidDisplay {
                                race: t.u32(r, race) as u8, sex: t.u32(r, sex) as u8, scale: t.f32(r, scale), items,
                            };
                            out.humanoids.insert(t.u32(r, id), h);
                        }
                        continue;
                    }
                    let mesh_keys = mesh.iter().map(|&c| t.u32(r, c) as u16).filter(|&k| k != 0).collect();
                    let textures = textures
                        .iter()
                        .map(|&(slot, path)| (t.u32(r, slot) as u16, t.str(r, path)))
                        .filter(|(slot, path)| *slot != 0 && !path.is_empty())
                        .collect();
                    let model =
                        DisplayModel { path: asset, scale: t.f32(r, scale), mesh_keys, items: display_items(), textures };
                    out.displays.insert(t.u32(r, id), model);
                }
            }
        }
        if let Some(t) = crate::units::table(fs, crate::units::RACE) {
            let columns = ["ID", "mountScaleMale", "mountScaleFemale"];
            if let Some([id, male, female]) = crate::units::columns(&t, crate::units::RACE, columns) {
                out.mount_scales = (0..t.row_count).map(|r| (t.u32(r, id) as u8, [t.f32(r, male), t.f32(r, female)])).collect();
            }
        }
        let emotes = crate::units::table(fs, crate::units::EMOTES).zip(crate::units::table(fs, EMOTE_TRANSITIONS));
        if let Some((emotes, transitions)) = emotes {
            match Emotes::from_tbls(&emotes, &transitions) {
                Ok(emotes) => out.emotes = emotes,
                Err(e) => log::warn!("entities: emotes: {e}"),
            }
        }
        if let Some(t) = crate::units::table(fs, CREATURE2) {
            if let Some([id, scale]) = crate::units::columns(&t, CREATURE2, ["ID", "modelScale"]) {
                out.creature_scales = (0..t.row_count).map(|r| (t.u32(r, id), t.f32(r, scale))).collect();
            }
            out.display_groups = groups(fs, DISPLAY_GROUPS, "creature2DisplayGroupId", "creature2DisplayInfoId");
            out.outfit_groups = groups(fs, OUTFIT_GROUPS, "creature2OutfitGroupId", "creature2OutfitInfoId");
            let columns = ["ID", "creature2DisplayGroupId", "creature2OutfitGroupId", "creature2DisplayInfoIdPortraitOverride"];
            if let Some([id, display, outfit, portrait]) = crate::units::columns(&t, CREATURE2, columns) {
                out.creature_groups =
                    (0..t.row_count).map(|r| (t.u32(r, id), (t.u32(r, display), t.u32(r, outfit)))).collect();
                out.portraits =
                    (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, portrait))).filter(|&(_, d)| d != 0).collect();
            }
        }
        if let Some(t) = crate::units::table(fs, OUTFIT_INFO) {
            let pairs: Vec<(usize, usize)> = (0..6)
                .filter_map(|i| {
                    Some((t.column_index(&format!("itemDisplayId{i:02}"))?, t.column_index(&format!("itemColorSetId{i:02}"))?))
                })
                .collect();
            if let Some([id]) = crate::units::columns(&t, OUTFIT_INFO, ["ID"]) {
                for r in 0..t.row_count {
                    let row = pairs.iter().map(|&(d, c)| (t.u32(r, d), t.u32(r, c))).take_while(|&(d, _)| d != 0).collect();
                    out.outfits.insert(t.u32(r, id), row);
                }
            }
        }
        let type_slots: HashMap<u32, u16> = crate::units::table(fs, ITEM2_TYPE)
            .and_then(|t| {
                let [id, slot] = crate::units::columns(&t, ITEM2_TYPE, ["ID", "itemSlotId"])?;
                Some((0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, slot) as u16)).collect())
            })
            .unwrap_or_default();
        if let Some(t) = crate::units::table(fs, ITEM_DISPLAY) {
            let columns = crate::units::columns(&t, ITEM_DISPLAY, ["ID", "item2TypeId", "objectModel"]);
            if let Some([id, kind, object]) = columns {
                out.item_types = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, kind))).collect();
                out.item_slots = (0..t.row_count)
                    .filter_map(|r| Some((t.u32(r, id), *type_slots.get(&t.u32(r, kind))?)))
                    .collect();
                let objects = (0..t.row_count).filter(|&r| !t.str(r, object).is_empty());
                out.objects = objects.map(|r| t.u32(r, id)).collect();
            }
        }
        let carrier = DisplayModel {
            path: LOOT_CARRIER.into(), scale: 1.0, mesh_keys: Vec::new(), items: Vec::new(), textures: Vec::new(),
        };
        out.displays.insert(LOOT_DISPLAY, carrier);
        log::info!(
            "entities: {} creature displays with a model, {} humanoid displays, {} outfits",
            out.displays.len(),
            out.humanoids.len(),
            out.outfits.len()
        );
        out
    }

    /// The appearance of a humanoid unit and the scale of its display, or `None` for a unit that is not one.
    fn appearance(&self, e: &Entity) -> Option<(Appearance, f32)> {
        if self.displays.contains_key(&e.display_id) {
            return None;
        }
        let display = self.humanoids.get(&e.display_id);
        let race = display.map(|d| d.race).filter(|&r| r != 0).unwrap_or(e.race);
        if race == 0 {
            return None;
        }
        let sex = display.filter(|d| d.race != 0).map_or(e.sex, |d| d.sex);
        let visuals = self.visuals(display.map(|d| d.items.as_slice()).unwrap_or_default(), e);
        let scale = display.map_or(1.0, |d| d.scale) * self.creature_scales.get(&e.creature_id).copied().unwrap_or(1.0);
        // `FUN_140466ec0`: a unit with a display of its own or in another's shape has none.
        let bones = if display.is_none() && !e.morphed { e.bones.clone() } else { FaceBones::default() };
        Some((Appearance { race, sex, visuals, bones }, scale))
    }

    /// The visuals a unit wears over its display's `items`, one per item slot, as `FUN_1404674c0` layers them into
    /// its costume, each step overriding the same slot: the display's items, the outfit's with their colour sets,
    /// then the wire visuals (display 0 empties the slot).
    fn visuals(&self, items: &[u32], e: &Entity) -> Vec<Visual> {
        let mut slots: BTreeMap<u16, Visual> = BTreeMap::new();
        let mut put = |display: u32, color_set: u32, dye: u32| {
            if let Some(&slot) = self.item_slots.get(&display) {
                slots.insert(slot, Visual { slot, display, color_set, dye });
            }
        };
        for &d in items {
            put(d, 0, 0);
        }
        for &(d, set) in self.outfits.get(&e.outfit_id).map(Vec::as_slice).unwrap_or_default() {
            put(d, set, 0);
        }
        for v in e.visuals.values() {
            if v.display == 0 {
                slots.remove(&v.slot);
            } else {
                slots.insert(v.slot, *v);
            }
        }
        slots.into_values().collect()
    }

    /// The item models a creature model `e` holds: the visuals layered on its display with an object model, and
    /// their key; `None` for a unit that is not a creature model or holds none. A display with no race loads only
    /// its items' object models ([`costume::held_pieces`]).
    ///
    /// **PROVISIONAL**, not done: a creature display that names a race (`raceId`, the cinematic and hoverboard
    /// models, `LavekaBoss`, `Chua_M`) builds a skin as a humanoid's costume does, with its items' skinned models;
    /// those are not drawn.
    fn held(&self, e: &Entity) -> Option<(String, Vec<Visual>)> {
        let display = self.displays.get(&e.display_id)?;
        let visuals: Vec<Visual> =
            self.visuals(&display.items, e).into_iter().filter(|v| self.objects.contains(&v.display)).collect();
        (!visuals.is_empty()).then(|| (held_key(e.display_id, &visuals), visuals))
    }

    /// What `e` is drawn with, worked out when it is first asked for and kept until its model or gear changes
    /// ([`Entity::undress`]): it takes a map of its visuals and a hash of them, for every unit several times a frame.
    fn dressed<'a>(&self, e: &'a Entity) -> &'a Dressed {
        e.dressed.get_or_init(|| {
            let appearance = self.appearance(e);
            let model = self.resolve(e.creature_id, e.display_id).filter(|_| e.drawn());
            let drawn_as = match (model, &appearance) {
                (Some((_, scale)), _) => Some((model_key(e.display_id).into(), scale)),
                (None, _) if UNDRAWN_KINDS.contains(&e.kind) || e.prop.is_some() => None,
                (None, Some((appearance, scale))) => Some((costume_key(appearance).into(), *scale)),
                (None, None) => None,
            };
            let worn = appearance.as_ref().map(|(a, _)| a.visuals.as_slice()).unwrap_or_default();
            let worn = worn.iter().chain(e.visuals.values()).find(|v| v.slot == costume::WEAPON_PRIMARY);
            let weapon = worn.map_or(0, |v| v.display);
            Dressed {
                drawn_as,
                held: self.held(e).filter(|_| e.drawn()).map(|(key, visuals)| (key.into(), visuals)),
                weapon_class: self.item_types.get(&weapon).map_or(0, |&kind| costume::weapon_class(kind)),
                appearance: appearance.map(|(a, _)| a),
                assembled: Cell::new(false),
            }
        })
    }

    /// How far an attach mode stands a spell effect off a unit of `creature_id` with `display_id` (`FUN_14071cfe0`):
    /// the display's `hitRadius` at the unit's size (`FUN_14047a940`), times the unit's size again (unit `+0x12c4`),
    /// or the race's hit radius times its size for a unit with no display.
    ///
    /// **PROVISIONAL**: the unit's own size at `+0x12c4` is taken to be its model's, with no size a command or a
    /// spell set.
    pub fn reach(&self, creature_id: u32, display_id: u32) -> f32 {
        let size = self.size(creature_id, display_id);
        let drawn = self.displays.contains_key(&display_id) || self.humanoids.contains_key(&display_id);
        match self.hit_radii.get(&display_id) {
            Some(&radius) if drawn => radius * size * size,
            _ => crate::telegraph::HIT_RADIUS * size,
        }
    }

    /// The hit radius of a unit of `creature_id` with `display_id` (`FUN_1403ad690`): [`reach`](Self::reach) with the
    /// size taken once.
    pub fn hit_radius(&self, creature_id: u32, display_id: u32) -> f32 {
        let size = self.size(creature_id, display_id);
        if size > 0.0 && self.hit_radii.contains_key(&display_id) {
            return self.reach(creature_id, display_id) / size;
        }
        self.reach(creature_id, display_id)
    }

    /// The hit radius of a unit of `creature_id` with `display_id`: the display's `hitRadius` at the unit's size
    /// (`FUN_14047a940`), or the race's for a unit with no display.
    fn radius(&self, creature_id: u32, display_id: u32) -> f32 {
        let size = self.size(creature_id, display_id);
        self.hit_radii.get(&display_id).map_or(crate::telegraph::HIT_RADIUS, |radius| radius * size)
    }

    /// The display and outfit rows a creature draws from its groups with the random number `pick`, the outfit 0 for
    /// none; `None` for a creature with no display.
    fn draw_creature(&self, creature_id: u32, pick: u32) -> Option<(u32, u32)> {
        let (displays, outfits) = self.creature_groups.get(&creature_id)?;
        let display_id = self.display_groups.get(displays)?.draw(pick)?;
        // Another number than the display's.
        let pick = pick.wrapping_mul(0x9e37_79b1).rotate_left(16);
        let outfit_id = self.outfit_groups.get(outfits).and_then(|g| g.draw(pick)).unwrap_or(0);
        Some((display_id, outfit_id))
    }

    /// The size of a unit of `creature_id` with `display_id` (unit `+0x12c4`), as [`reach`](Self::reach) takes it.
    pub fn size(&self, creature_id: u32, display_id: u32) -> f32 {
        let creature = self.creature_scales.get(&creature_id).copied().unwrap_or(1.0);
        let humanoid = || self.humanoids.get(&display_id).map(|d| d.scale);
        let display = self.displays.get(&display_id).map(|d| d.scale).or_else(humanoid);
        creature * display.unwrap_or(1.0)
    }

    /// The model key, path, mesh keys and scale a unit of `creature_id` with `display_id` is drawn with.
    fn resolve(&self, creature_id: u32, display_id: u32) -> Option<(&DisplayModel, f32)> {
        let display = self.displays.get(&display_id)?;
        let creature = self.creature_scales.get(&creature_id).copied().unwrap_or(1.0);
        Some((display, creature * display.scale))
    }
}

/// The entries of a group in the order of its table: each with the weights up to and including its own.
#[derive(Debug, Clone, Default)]
pub struct Group(Vec<(u32, u32)>);

impl Group {
    fn push(&mut self, weight: u32, value: u32) {
        let total = self.0.last().map_or(0, |e| e.0);
        self.0.push((total.saturating_add(weight), value));
    }

    /// `FUN_1404846c0`: of a random number from 1 to the sum of the weights, the first entry that reaches it.
    /// **PROVISIONAL**: a group of no weight gives its first entry.
    fn draw(&self, random: u32) -> Option<u32> {
        let total = self.0.last()?.0;
        let at = if total == 0 { 0 } else { random % total + 1 };
        self.0.iter().find(|e| e.0 >= at).map(|e| e.1)
    }
}

/// The groups of a table of weighted group entries, by `group`.
fn groups(fs: &FileSystem, path: &str, group: &str, value: &str) -> HashMap<u32, Group> {
    let mut out: HashMap<u32, Group> = HashMap::new();
    let Some(t) = crate::units::table(fs, path) else { return out };
    if let Some([group, value, weight]) = crate::units::columns(&t, path, [group, value, "weight"]) {
        for r in 0..t.row_count {
            out.entry(t.u32(r, group)).or_default().push(t.u32(r, weight), t.u32(r, value));
        }
    }
    out
}

/// A creature display's model to be read ([`crate::world::Streamer::request_display_model`]).
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayJob {
    pub key: String,
    pub path: String,
    pub mesh_keys: Vec<u16>,
    pub textures: Vec<(u16, String)>,
}

/// The postures of a drop in the air and on its spot (`FUN_14045f080`, `FUN_14045ef50`).
const POSTURE_FLYING: u32 = 4;
const POSTURE_LANDED: u32 = 5;

/// The displays made for the models `CinematicRace.tbl` names are numbered from here, past every row's.
const RIG_DISPLAYS: u32 = 0x8000_0000;

/// The display made for [`LOOT_CARRIER`].
const LOOT_DISPLAY: u32 = 0x7FFF_FFFF;
/// The model every drop has for its own (`FUN_140466ec0`, `0x140466ef2`): it shows nothing, and its sequences tumble,
/// settle, and then turn and bob what hangs from it, the model of the drop's creature (unit `+0x3698`, `0x14046837c`).
const LOOT_CARRIER: &str = "Art\\Icon\\Animation\\Default\\Icon_Animation_Default_000.m3";
/// The `ModelAttachment` the drop's creature hangs from (`0x1404683fa`).
const LOOT_POINT: u16 = 168;

/// The unit the scene knows the model by that hangs in drop `unit`; no unit the server or the client makes has such an id.
fn loot_model(unit: u32) -> u32 {
    !unit
}

/// What every display model key starts with.
pub const MODEL_KEY_PREFIX: &str = "display:";

/// The streamer key a display's model loads under: one per display row, since its mesh keys gate the model.
pub fn model_key(display_id: u32) -> String {
    format!("{MODEL_KEY_PREFIX}{display_id}")
}

/// The key a map prop's model loads under for the units that stand for one: it plays their sequences, where the map's
/// own copy only loops. `all_parts` as for [`crate::world::show_prop_parts`].
pub fn prop_model_key(path: &str, all_parts: bool) -> String {
    format!("{MODEL_KEY_PREFIX}{}{path}", if all_parts { "whole prop:" } else { "prop:" })
}

/// What every held item set's key starts with.
pub const HELD_KEY_PREFIX: &str = "held:";

/// The key the item models a creature of `display_id` holds (`visuals`) are uploaded under: one per display and
/// set of items, since the creature's model places them.
pub fn held_key(display_id: u32, visuals: &[Visual]) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    visuals.hash(&mut h);
    format!("{HELD_KEY_PREFIX}{display_id}:{:016x}", h.finish())
}

/// What every costumed figure's key starts with.
pub const COSTUME_KEY_PREFIX: &str = "costume:";

/// The key a humanoid appearance's figure is uploaded under.
pub fn costume_key(appearance: &Appearance) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    appearance.hash(&mut h);
    format!("{COSTUME_KEY_PREFIX}{:016x}", h.finish())
}

/// One registered unit.
#[derive(Debug, Clone, Default)]
struct Entity {
    kind: u32,
    creature_id: u32,
    display_id: u32,
    /// `Creature2OutfitInfo` id.
    outfit_id: u32,
    /// `Race.tbl` id and sex of a player (0x0262's player body) or from 0x0905.
    race: u8,
    sex: u8,
    /// The wire visuals by item slot (display 0: emptied).
    visuals: BTreeMap<u16, Visual>,
    /// How its face differs from its model (unit `+0xd28`): from the player body's `words_68` or 0x0931.
    bones: FaceBones,
    /// 0x0905's `is_morphed` (unit `+0xf0`).
    morphed: bool,
    /// The position and facing shown this frame.
    position: Option<Vec3>,
    yaw: f32,
    /// `SetRotation`'s `y` and `z`: how far it leans about its own side and its own front, for a kind that is not kept
    /// upright ([`is_upright`]).
    lean: (f32, f32),
    /// The server's clock mapped to ours, the position track and the facing it turns to.
    clock: ClockFit,
    track: PositionTrack,
    yaw_target: f32,
    /// A `SetRotationSpline`, whose path turns it, and how far its yaw still is from that.
    spin: Option<(SplineTrack, f32)>,
    /// The unit whose space its place, its move and its facing are in (`SetPlatform`), the place there, and that unit
    /// with the yaw it had when it last turned this one along.
    platform: Option<u32>,
    local: Option<Vec3>,
    carried: Option<(u32, f32)>,
    /// Already moved on this frame ([`Entities::tick_solids`]).
    ahead: bool,
    /// Where the frame before left it, for the `entities::shown` log.
    shown: Option<Vec3>,
    /// How far the body is turned from the facing, toward its move or by the turn it holds standing (unit
    /// `+0x12c8`), and how its figure shows that.
    body: BodyTurn,
    turn: TurnPose,
    /// The facing of the last frame, which a turn standing is told from (unit `+0xef4`).
    faced: Option<f32>,
    /// What [`Entities::set_stance`] last said: only a unit ready to fight strafes sideways.
    stance: Stance,
    /// Crowd control keeps the unit from moving (`FUN_14045e630`), as [`Entities::set_held_in_place`] last said.
    no_move: bool,
    /// The last `SetState` (unit `+0x1070`) and `SetMove` (world, m/s), and the track's own speed for a unit that
    /// sends no state.
    state: Option<u32>,
    moving_to: Vec3,
    track_velocity: Vec3,
    /// Whether the move and the facing follow the position track (`SetMoveDefaults`, `SetRotationDefaults`).
    move_default: bool,
    yaw_default: bool,
    /// The unit this one keeps facing (`SetRotationUnit`), until another rotation command.
    face_unit: Option<u32>,
    /// State, move and rotation commands waiting for their time on the client's clock, oldest first.
    pending: VecDeque<(u32, Change)>,
    /// What its legs are doing, and the one-shot the last change of it raised (for one frame).
    motion: Motion,
    one_shot: Option<(u16, bool)>,
    /// Whether it came to a stand this frame.
    stopped: bool,
    /// How fast (m/s) it goes ahead of its body ([`locomotion::going`]).
    going: f32,
    /// Its posture (unit `+0x1b8`), and the one before while the change is not shown yet (`+0x1bc`).
    posture: u32,
    posture_was: Option<u32>,
    /// The emote it stands in with [`POSTURE_EMOTE`] (unit `+0x1cc`), and the one before (`+0x1d0`).
    emote: u32,
    emote_was: u32,
    /// The map's prop it stands for (unit `+0x1708`), the number of its registration, which says which of several
    /// units has the prop, and the prop while it is there and the unit's.
    prop: Option<u64>,
    registered: u32,
    bound: Option<BoundProp>,
    /// The last `SetMode` (unit `+0x1088`): 0 land, 1 swim, 2 hover, 3 fly.
    mode: u32,
    /// How it lies in the water, how far it is drawn above where it is, and the ground under a swimmer.
    lie: Lie,
    lift: f32,
    floor: Option<f32>,
    /// Its model's middle, and whether its legs play what is laid down to swim ([`Entities::set_afloat`]).
    middle: f32,
    lies: bool,
    /// The sequence it died with, `None` while it stands.
    death: Option<u16>,
    /// A drop's size over its creature's (`SetScale`), and its flight and the client time it began.
    size: Option<f32>,
    outline: Option<[f32; 3]>,
    flight: Option<(Flight, u32)>,
    /// What a cinematic makes of its actor, and the path it goes along.
    actor: Option<Actor>,
    path: Option<Path>,
    /// Where the player steers it to, whatever its track says.
    steered: Option<Steered>,
    /// The unit it rides, whose place is its own.
    rides: Option<u32>,
    /// What its run is multiplied by in stealth ([`Entities::set_stealthed`]), `None` out of it.
    stealth_run: Option<f32>,
    /// How much larger it is for the race of who rides it ([`Entities::fit_vehicles`]), `None` for its own size.
    fit: Option<f32>,
    /// What it is drawn with ([`DisplayTables::dressed`]), empty until asked for and after [`Entity::undress`].
    dressed: OnceCell<Dressed>,
}

/// A vehicle the player steers, this frame ([`Entities::steer`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Steered {
    pub position: Vec3,
    pub yaw: f32,
    /// `SetState` and `SetMove` as the server is told them.
    pub state: u32,
    /// `SetMode`.
    pub mode: u32,
    pub moving_to: Vec3,
}

/// A path an actor goes along (`FUN_1405cf290`).
#[derive(Debug, Clone)]
struct Path {
    spline: Arc<Spline>,
    mode: u32,
    /// How many times over a second goes along it, and the client time it began.
    rate: f32,
    began: u32,
    /// Whether it faces the way it goes or the way the path says.
    faces: bool,
}

/// What a unit is drawn with, of its display, its outfit and its gear.
#[derive(Debug, Clone)]
struct Dressed {
    /// Its model's or its figure's key and its size, `None` for a unit not drawn.
    drawn_as: Option<(Arc<str>, f32)>,
    /// A humanoid's look.
    appearance: Option<Appearance>,
    /// The key of the item models a creature holds, and the items.
    held: Option<(Arc<str>, Vec<Visual>)>,
    /// The weapon class it holds ([`costume::weapon_class`]), 0 for none.
    weapon_class: u32,
    /// Whether its figure or its items have been asked of the costume worker.
    assembled: Cell<bool>,
}

/// A command that takes effect at its time (the client keeps each on its own channel's track).
#[derive(Debug, Clone)]
enum Change {
    State(u32),
    Move(Vec3),
    Yaw(f32),
    Mode(u32),
    /// `SetStateDefault`, `SetMoveDefaults` and `SetRotationDefaults`: the state, move and facing follow the
    /// position track from then on.
    StateDefault,
    MoveDefault,
    YawDefault,
    /// `SetRotationUnit`: face that unit from then on (0: none).
    FaceUnit(u32),
    /// `SetRotationSpline`, and whether it turns to it evenly.
    Spin(Box<SplineTrack>, bool),
}

/// The space of a unit others stand on ([`Entities::frame`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub to_world: Mat4,
    pub yaw: f32,
    /// How fast it goes, m/s.
    pub velocity: Vec3,
}

/// A unit a mover collides with ([`Entities::solids`]).
#[derive(Debug, Clone, PartialEq)]
pub struct SolidUnit {
    pub unit: u32,
    /// [`model_key`] of its model.
    pub key: Arc<str>,
    pub world: Mat4,
    /// Whether it carries who stands on it along: a `Platform`, not a `SimpleCollidable` (`FUN_1403a25c0`).
    pub carries: bool,
}

/// What the costume worker assembles.
enum Job {
    /// A humanoid's figure.
    Figure(Appearance),
    /// The item models a creature of display key `model` ([`model_key`]) holds.
    Held { model: String, visuals: Vec<Visual> },
}

/// What the costume worker hands back.
pub enum Assembled {
    /// A figure, and its models' textures decoded here so that the upload on the render thread reads no archive
    /// (decoding them there took about 3 ms a piece, 20 ms and more a figure).
    /// Its animator is made here too ([`FigureAnimator`]).
    Figure(Box<Costume>, DecodedTextures, FigureAnimator),
    /// The item models a creature of display key `model` ([`model_key`]) holds, with their textures decoded.
    Held { model: String, pieces: Vec<costume::Piece>, textures: DecodedTextures },
}

/// The costume worker's jobs, in order but for those put ahead of it: a starting zone's figures take it 15 s and more,
/// and a cinematic does not start without its own.
#[derive(Default)]
struct Jobs {
    /// The jobs, `None` once nobody wants any more.
    queue: Mutex<Option<VecDeque<(String, Job)>>>,
    more: Condvar,
}

impl Jobs {
    fn push(&self, key: String, job: Job, first: bool) {
        if let Some(queue) = &mut *self.queue.lock().unwrap() {
            if first { queue.push_front((key, job)) } else { queue.push_back((key, job)) }
        }
        self.more.notify_one();
    }

    /// The next job, once there is one.
    fn next(&self) -> Option<(String, Job)> {
        let mut queue = self.queue.lock().unwrap();
        loop {
            if let Some(job) = queue.as_mut()?.pop_front() {
                return Some(job);
            }
            queue = self.more.wait(queue).unwrap();
        }
    }
}

impl Drop for CostumeWorker {
    fn drop(&mut self) {
        *self.jobs.queue.lock().unwrap() = None;
        self.jobs.more.notify_all();
    }
}

/// How many costumes are assembled at once. One at a time, a figure every half second, left a town's people standing
/// unseen for half a minute.
const COSTUME_THREADS: usize = 4;

/// Assembles costumes off the render thread: jobs in, `(key, assembled)` out, in the order they are done in.
struct CostumeWorker {
    jobs: Arc<Jobs>,
    done: Receiver<(String, Option<Assembled>)>,
    /// Keys asked for, so each appearance is assembled once.
    asked: HashSet<String>,
}

impl CostumeWorker {
    fn new(fs: Arc<FileSystem>) -> Option<CostumeWorker> {
        let jobs = Arc::new(Jobs { queue: Mutex::new(Some(VecDeque::new())), more: Condvar::new() });
        let (tx, done) = mpsc::channel();
        let work = move |fs: Arc<FileSystem>, queue: Arc<Jobs>, tx: mpsc::Sender<(String, Option<Assembled>)>| {
            while let Some((key, job)) = queue.next() {
                let assembled = match job {
                    Job::Figure(appearance) => {
                        let costume = costume::assemble_appearance(&fs, &appearance);
                        if costume.is_none() {
                            log::warn!("entities: no figure for race {} sex {}", appearance.race, appearance.sex);
                        }
                        costume.map(|c| {
                            let models = std::iter::once(&c.body).chain(c.pieces.iter().map(|p| &p.model));
                            let textures = DecodedTextures::decode_all(fs.clone(), models);
                            let animator = FigureAnimator::of(&c);
                            Assembled::Figure(Box::new(c), textures, animator)
                        })
                    }
                    Job::Held { model, visuals } => {
                        let pieces = costume::held_pieces(&fs, &visuals);
                        let textures = DecodedTextures::decode_all(fs.clone(), pieces.iter().map(|p| &p.model));
                        Some(Assembled::Held { model, pieces, textures })
                    }
                };
                if tx.send((key, assembled)).is_err() {
                    break;
                }
            }
        };
        // Those that started go on with the work if a later one does not.
        let mut started = 0;
        for _ in 0..COSTUME_THREADS {
            let (fs, queue, tx) = (fs.clone(), jobs.clone(), tx.clone());
            match std::thread::Builder::new().name("unit-costumes".into()).spawn(move || work(fs, queue, tx)) {
                Ok(_) => started += 1,
                Err(e) => log::warn!("entities: cannot start a costume thread: {e}"),
            }
        }
        (started > 0).then(|| CostumeWorker { jobs, done, asked: HashSet::new() })
    }
}

/// The units to draw, kept in step with the server's messages.
pub struct Entities {
    player: Option<u32>,
    /// Where the player stands, for the units that face it ([`Entities::set_player_position`]).
    player_at: Option<Vec3>,
    /// The player's `SetMode`, which their death goes by.
    pub player_mode: u32,
    /// What the player looks like (it is drawn by the world session, from the character list).
    player_look: Entity,
    /// The sequence the player died with, `None` while alive.
    player_death: Option<u16>,
    units: HashMap<u32, Entity>,
    tables: Option<DisplayTables>,
    pending_tables: Option<Receiver<DisplayTables>>,
    costumes: Option<CostumeWorker>,
    /// The displays whose models [`Entities::poll_models`] has handed out.
    asked_models: HashSet<u32>,
    /// The client's millisecond clock (`DAT_140c636a8`) counts from here.
    started: Instant,
    /// The clock at the last [`Entities::tick`].
    ticked: u32,
    /// How many units were registered ([`Entity::registered`]).
    registrations: u32,
    /// Emotes that came before the tables, and what those since have to be played.
    early_emotes: Vec<UnitEmote>,
    emote_cues: Vec<EmoteCue>,
    /// The clock of this frame, once [`Entities::tick_solids`] has begun it.
    frame: Option<u32>,
    /// When the message handled next came, on the clock ([`NetEvent::Arrived`]).
    arrived: Option<u32>,
    paths: Paths,
}

/// The paths of `Spline2.tbl`, read on a thread of their own from when the world is entered.
#[derive(Default)]
struct Paths {
    fs: Option<Arc<FileSystem>>,
    pending: Option<Receiver<Option<Arc<Splines>>>>,
    /// Empty when they could not be read.
    read: Option<Option<Arc<Splines>>>,
    found: HashMap<u32, Option<Arc<Spline>>>,
}

impl Paths {
    /// Whether they are read, which the first call sets off.
    fn ready(&mut self) -> bool {
        if self.read.is_some() {
            return true;
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(paths) => self.read = Some(paths),
                Err(mpsc::TryRecvError::Disconnected) => self.read = Some(None),
                Err(mpsc::TryRecvError::Empty) => {}
            }
            return self.read.is_some();
        }
        let Some(fs) = self.fs.clone() else { return false };
        let (tx, rx) = mpsc::channel();
        match std::thread::Builder::new().name("splines".into()).spawn(move || drop(tx.send(read_splines(&fs)))) {
            Ok(_) => self.pending = Some(rx),
            Err(e) => {
                log::warn!("splines: cannot read them: {e}");
                self.read = Some(None);
            }
        }
        false
    }

    fn get(&mut self, id: u32) -> Option<Arc<Spline>> {
        let all = self.read.as_ref()?.as_ref();
        self.found.entry(id).or_insert_with(|| all.and_then(|s| s.get(id)).map(Arc::new)).clone()
    }
}

/// Every path, read once for the units and the cinematics.
pub(crate) fn read_splines(fs: &FileSystem) -> Option<Arc<Splines>> {
    static READ: std::sync::OnceLock<Option<Arc<Splines>>> = std::sync::OnceLock::new();
    READ.get_or_init(|| {
        let table = |path| crate::units::table(fs, path);
        let (splines, nodes) = (table("ClientData://DB/Spline2.tbl")?, table("ClientData://DB/Spline2Node.tbl")?);
        Splines::from_tbls(&splines, &nodes).map_err(|e| log::warn!("splines: {e}")).ok().map(Arc::new)
    })
    .clone()
}

impl Entities {
    /// Reads the display tables on a background thread; units are tracked meanwhile and drawn once they arrive.
    pub fn new(fs: Arc<FileSystem>) -> Entities {
        let (tx, rx) = mpsc::channel();
        let costumes = CostumeWorker::new(fs.clone());
        let mut paths = Paths { fs: Some(fs.clone()), ..Paths::default() };
        // Not at the first need: a taxi stood in the air for the third of a second it takes, and then leapt after it.
        paths.ready();
        let spawned = std::thread::Builder::new().name("display-tables".into()).spawn(move || {
            let _ = tx.send(DisplayTables::load(&fs));
        });
        if let Err(e) = spawned {
            log::warn!("entities: cannot read the display tables: {e}");
        }
        Entities {
            player: None,
            player_at: None,
            player_mode: 0,
            player_look: Entity::default(),
            player_death: None,
            units: HashMap::new(),
            frame: None,
            arrived: None,
            paths,
            tables: None,
            pending_tables: Some(rx),
            costumes,
            asked_models: HashSet::new(),
            started: Instant::now(),
            ticked: 0,
            registrations: 0,
            early_emotes: Vec::new(),
            emote_cues: Vec::new(),
        }
    }

    /// With the tables given (tests).
    #[cfg(test)]
    pub fn with_tables(tables: DisplayTables) -> Entities {
        Entities {
            player: None,
            player_at: None,
            player_mode: 0,
            player_look: Entity::default(),
            player_death: None,
            units: HashMap::new(),
            frame: None,
            arrived: None,
            paths: Paths::default(),
            tables: Some(tables),
            pending_tables: None,
            costumes: None,
            asked_models: HashSet::new(),
            started: Instant::now(),
            ticked: 0,
            registrations: 0,
            early_emotes: Vec::new(),
            emote_cues: Vec::new(),
        }
    }

    /// The client's millisecond clock.
    fn now_ms(&self) -> u32 {
        self.started.elapsed().as_millis() as u32
    }

    /// The clock as the message being handled came. It can have waited, for seconds while the world loads, and a unit's
    /// way along a path counts from there.
    fn came_at(&mut self) -> u32 {
        self.arrived.take().unwrap_or_else(|| self.now_ms())
    }

    /// Say how each unit stands, for the strafes and the turns of the next [`Entities::tick`].
    pub fn set_stance(&mut self, stance: impl Fn(u32) -> Stance) {
        for (&unit, e) in self.units.iter_mut() {
            e.stance = stance(unit);
        }
    }

    /// Say which units crowd control keeps from moving: they stand in the next [`Entities::tick`], whatever their speed.
    pub fn set_held_in_place(&mut self, held: impl Fn(u32) -> bool) {
        for (&unit, e) in self.units.iter_mut() {
            e.no_move = held(unit);
        }
    }

    /// Take `unit` where the player steers it, or leave it where it is, for the server to move again.
    pub fn steer(&mut self, unit: u32, to: Option<Steered>) {
        let now = self.now_ms();
        let Some(e) = self.units.get_mut(&unit) else { return };
        if let (None, Some(last)) = (to, e.steered) {
            e.track.set(now, last.position, false);
            // That is a place in the world.
            (e.platform, e.carried, e.local) = (None, None, None);
        }
        e.steered = to;
    }

    /// Say which unit each unit rides, for the next [`Entities::tick`].
    pub fn set_riders(&mut self, rides: impl Fn(u32) -> Option<u32>) {
        for (&unit, e) in self.units.iter_mut() {
            e.rides = rides(unit);
        }
    }

    /// Say how much slower each unit in stealth runs ([`locomotion::stealth_factor`]), for the next [`Entities::tick`].
    pub fn set_stealthed(&mut self, factor: impl Fn(u32) -> Option<f32>) {
        for (&unit, e) in self.units.iter_mut() {
            e.stealth_run = factor(unit);
        }
    }

    /// Size each vehicle by the race of the rider `by` names, `None` for one that keeps its own (`FUN_14047a940`).
    pub fn fit_vehicles(&mut self, by: impl Fn(u32) -> Option<u32>) {
        let Some(tables) = &self.tables else { return };
        let look = |rider: u32| {
            let e = if Some(rider) == self.player { &self.player_look } else { self.units.get(&rider)? };
            tables.mount_scales.get(&e.race).map(|scales| scales[usize::from(e.sex != 0)])
        };
        let fits: Vec<(u32, Option<f32>)> = self.units.keys().map(|&unit| (unit, by(unit).and_then(look))).collect();
        for (unit, fit) in fits {
            if let Some(e) = self.units.get_mut(&unit) {
                e.fit = fit;
            }
        }
    }

    /// The motion of `unit`, the one-shot this frame's change of it raised, and whether it came to a stand.
    #[allow(clippy::type_complexity)]
    pub fn legs(&self, unit: u32) -> Option<(Motion, Option<(u16, bool)>, bool)> {
        self.units.get(&unit).map(|e| (e.motion, e.one_shot, e.stopped))
    }

    /// How fast (m/s) `unit` goes ahead of its body, for its size (its own frame is as large as it is, unit `+0x1160`).
    pub fn going(&self, unit: u32) -> f32 {
        self.units.get(&unit).map_or(0.0, |e| e.going) / self.size(unit).unwrap_or(1.0).max(0.001)
    }

    /// `walkLand` and `runLand` of `unit`'s display (`FUN_1405b4780`), a player's without one.
    pub fn land_speeds(&self, unit: u32) -> (f32, f32) {
        let display = self.units.get(&unit).map_or(0, |e| e.display_id);
        let speeds = self.tables.as_ref().and_then(|t| t.land_speeds.get(&display)).copied();
        speeds.unwrap_or(locomotion::PLAYER_LAND_SPEEDS)
    }

    /// The same in the water: `walkWater` and `runWater`.
    pub fn water_speeds(&self, unit: u32) -> (f32, f32) {
        let display = self.units.get(&unit).map_or(0, |e| e.display_id);
        let speeds = self.tables.as_ref().and_then(|t| t.water_speeds.get(&display)).copied();
        speeds.unwrap_or(PLAYER_WATER_SPEEDS)
    }

    /// `unit`'s `SetMode`, 0 for one not known.
    pub fn mode(&self, unit: u32) -> u32 {
        self.units.get(&unit).map_or(0, |e| e.mode)
    }

    /// The middle of `unit`, a metre until its model has said, and how fast it goes up or down.
    pub fn afloat(&self, unit: u32) -> (f32, f32) {
        self.units.get(&unit).map_or((1.0, 0.0), |e| (if e.middle > 0.0 { e.middle } else { 1.0 }, e.track_velocity.y))
    }

    /// Say of each swimmer what its model says ([`crate::scene::Scene::unit_afloat`]), for the next [`Entities::tick`].
    pub fn set_afloat(&mut self, afloat: impl Fn(u32) -> Option<([f32; 2], bool)>) {
        for (&unit, e) in self.units.iter_mut().filter(|(_, e)| e.mode == MODE_SWIM) {
            if let Some(([middle, _], lies)) = afloat(unit) {
                (e.middle, e.lies) = (middle.max(0.5), lies);
            }
        }
    }

    /// Say where the ground under each swimmer is, `None` for none near, for the next [`Entities::tick`].
    pub fn set_floors(&mut self, floor: impl Fn(Vec3) -> Option<f32>) {
        for e in self.units.values_mut().filter(|e| e.mode == MODE_SWIM) {
            e.floor = e.position.and_then(&floor);
        }
    }

    /// Say where the player stands, for the units told to face it (`SetRotationUnit`).
    pub fn set_player_position(&mut self, at: Vec3) {
        self.player_at = Some(at);
    }

    /// Move every unit along its track to the present (`FUN_1405b5070` each frame).
    pub fn tick(&mut self) {
        let now = self.frame.take().unwrap_or_else(|| self.now_ms());
        self.tick_at(now);
    }

    /// Begin the frame: move the units a mover collides with on to it, before the player walks on them, and the
    /// `carrier` the player rides in, before the camera goes along. The next [`tick`](Self::tick) is at the same moment
    /// and moves the others.
    pub fn tick_solids(&mut self, carrier: Option<u32>) {
        let now = self.now_ms();
        self.frame = Some(now);
        self.advance_solids(now, carrier);
    }

    fn advance_solids(&mut self, now: u32, carrier: Option<u32>) {
        self.take_paths(now);
        let dt = (now.wrapping_sub(self.ticked) as i32 as f32 * 0.001).max(0.0);
        for (&unit, e) in self.units.iter_mut() {
            // A carrier on a platform is placed once that is.
            let carries = carrier == Some(unit) && e.platform.is_none();
            if (is_solid(e.kind) || carries) && !e.ahead {
                e.advance(now, dt);
                e.ahead = true;
            }
        }
    }

    /// Send the units told to go along a path of the tables on their way, once those are read.
    fn take_paths(&mut self, now: u32) {
        let waits = |e: &Entity| e.track.waits() || e.spin.as_ref().is_some_and(|(track, _)| !track.is_read());
        if !self.units.values().any(waits) || !self.paths.ready() {
            return;
        }
        let speeds = self.tables.as_ref().map(|t| &t.land_speeds);
        for e in self.units.values_mut().filter(|e| waits(e)) {
            // With no such path the facing stays as it is.
            if let Some((mut track, gap)) = e.spin.take() {
                if track.is_read() || track.resolve(|id| self.paths.get(id)) {
                    e.spin = Some((track, gap));
                }
            }
            let run = speeds.and_then(|s| s.get(&e.display_id)).map_or(locomotion::PLAYER_LAND_SPEEDS.1, |s| s.1);
            e.track.resolve(now, run, |id| self.paths.get(id));
        }
    }

    /// The space of `unit` for who stands on it, `None` for one not known or not placed yet (unit `+0x11b0`, which has
    /// its size too).
    pub fn frame(&self, unit: u32) -> Option<Frame> {
        let e = self.units.get(&unit)?;
        let size = self.tables.as_ref().and_then(|t| t.dressed(e).drawn_as.as_ref()).map_or(1.0, |d| e.drawn_size(d.1));
        let to_world = Mat4::from_scale_rotation_translation(Vec3::splat(size), e.turned(), e.position?);
        Some(Frame { to_world, yaw: e.yaw + e.body.offset, velocity: e.track_velocity })
    }

    /// The units a mover collides with, as they are now. One that stands for a prop of the map is that prop there.
    pub fn solids(&self) -> impl Iterator<Item = SolidUnit> + '_ {
        self.units.iter().filter(|(_, e)| is_solid(e.kind) && e.drawn()).filter_map(|(&unit, e)| {
            let (key, scale) = self.tables.as_ref()?.dressed(e).drawn_as.clone()?;
            let world = Mat4::from_scale_rotation_translation(
                Vec3::splat(e.drawn_size(scale)), e.turned() * Quat::from_rotation_y(std::f32::consts::PI), e.position?,
            );
            Some(SolidUnit { unit, key, world, carries: e.kind == unit::kind::PLATFORM })
        })
    }

    fn tick_at(&mut self, now: u32) {
        self.advance_solids(now, None);
        let dt = now.wrapping_sub(self.ticked) as i32 as f32 * 0.001;
        self.ticked = now;
        let shown = log::log_enabled!(target: "entities::shown", log::Level::Debug);
        // `SetRotationUnit` (`FUN_140715730`): the unit faces another's position every frame, moving or not.
        let targets: Vec<(u32, Vec3)> = self.units.iter().filter_map(|(&unit, e)| {
            let target = e.face_unit?;
            let at = if Some(target) == self.player { self.player_at } else { self.units.get(&target)?.position };
            Some((unit, at?))
        }).collect();
        for (unit, at) in targets {
            if let Some(e) = self.units.get_mut(&unit) {
                e.face(at);
            }
        }
        let speeds = self.tables.as_ref().map(|t| (&t.land_speeds, &t.water_speeds));
        let emotes = self.tables.as_ref().map(|t| &t.emotes);
        let aboard = |e: &Entity| e.platform.filter(|_| e.rides.is_none() && e.steered.is_none());
        let frames: HashMap<u32, Frame> = self.units.values().filter_map(aboard).filter_map(|p| Some((p, self.frame(p)?))).collect();
        for (unit, e) in self.units.iter_mut() {
            let before = e.position;
            let on = aboard(e);
            let frame = on.and_then(|p| Some((p, *frames.get(&p)?)));
            e.step_into(frame);
            if !std::mem::take(&mut e.ahead) {
                e.advance(now, dt.max(0.0));
            }
            if on.is_some() {
                // With nothing known of what it stands on it stays where it was.
                e.position = frame.zip(e.local).map(|((_, f), at)| f.to_world.transform_point3(at)).or(before);
            }
            let swims = e.mode == MODE_SWIM;
            let speeds = speeds.and_then(|(land, water)| if swims { water } else { land }.get(&e.display_id)).copied();
            // Stealth slows only what has no display's speeds (`FUN_1405b4780`).
            let speeds = speeds.unwrap_or_else(|| {
                let (walk, run) = if swims { PLAYER_WATER_SPEEDS } else { locomotion::PLAYER_LAND_SPEEDS };
                (walk, run * e.stealth_run.unwrap_or(1.0))
            });
            if let Some(at) = e.position.filter(|_| swims || e.lift != 0.0) {
                e.lift = swim::lift(e.lift, at.y, e.floor, swims, dt.max(0.0));
                if e.lift < 1e-3 {
                    e.lift = 0.0;
                }
            }
            let faced = e.yaw - e.faced.replace(e.yaw).unwrap_or(e.yaw);
            let motion = e.motion(speeds, faced, dt.max(0.0));
            e.set_motion(motion, emotes);
            e.yaw += frame.map_or(0.0, |(_, f)| f.yaw);
            // Not `before`: one moved ahead is there already.
            if let (Some(b), Some(p), true) = (std::mem::replace(&mut e.shown, e.position), e.position, shown) {
                if b != p {
                    log::debug!(target: "entities::shown", "unit {unit} now {now} at ({:.2},{:.2},{:.2}) step {:.3}",
                        p.x, p.y, p.z, (p - b).length());
                }
            }
        }
        // A rider's own place is in its vehicle's space (`SetPlatform`): it is where that is, and hangs from it.
        let seats: Vec<(u32, Vec3, f32)> = self.units.iter().filter_map(|(&unit, e)| {
            let vehicle = self.units.get(&e.rides?)?;
            Some((unit, vehicle.position?, vehicle.yaw))
        }).collect();
        for (unit, at, yaw) in seats {
            if let Some(e) = self.units.get_mut(&unit) {
                (e.position, e.yaw, e.yaw_target) = (Some(at), yaw, yaw);
            }
        }
    }

    pub fn on_net_event(&mut self, ev: &NetEvent) {
        match ev {
            NetEvent::ChangeWorld(_) => {
                self.units.clear();
                self.player_death = None;
                (self.early_emotes, self.emote_cues) = (Vec::new(), Vec::new());
            }
            NetEvent::PlayerUnit(u) => {
                self.player = Some(*u);
                if let Some(e) = self.units.remove(u) {
                    self.player_death = e.death;
                    self.player_look = e;
                }
            }
            NetEvent::Arrived(at) => self.arrived = Some(self.now_ms().wrapping_sub(at.elapsed().as_millis() as u32)),
            NetEvent::EntityCommand(c) => {
                let now = self.came_at();
                if let Some(e) = self.units.get_mut(&c.unit_id) {
                    // `FUN_14057a830`: a reset restarts the clock, then the packet's time is a clock sample.
                    if c.reset_commands {
                        e.clock.reset();
                    }
                    e.clock.sample(c.time, now);
                    if log::log_enabled!(target: "entities::commands", log::Level::Debug) {
                        let parts: Vec<String> = c.commands.iter().map(|cmd| match &cmd.body {
                            EntityCommandBody::SetTime(t) => {
                                let at = e.clock.to_client(t.value).map(|v| v.wrapping_sub(now) as i32);
                                format!("time {} ({at:?} ms from now)", t.value)
                            }
                            EntityCommandBody::SetPosition(p) => format!("pos ({:.2},{:.2},{:.2}) b{}", p.x, p.y, p.z, p.blend as u8),
                            EntityCommandBody::SetState(v) => format!("state {:#x}", v.value),
                            EntityCommandBody::SetRotation(r) => format!("rot {:.3}", r.x),
                            EntityCommandBody::SetMove(m) => format!("move ({:.1},{:.1})", m.value.x.to_f32(), m.value.z.to_f32()),
                            EntityCommandBody::SetPositionPath(p) => {
                                let end = |v: Option<&openstar_protocol::wire::Vector3>| {
                                    v.map(|v| format!("({:.2},{:.2},{:.2})", v.x, v.y, v.z)).unwrap_or_default()
                                };
                                let speed = openstar_protocol::wire::F16(p.unknown_10).to_f32();
                                format!("path {} points {}..{} at {speed:.1} m/s, modes {}/{}, {} ms in, b{}",
                                    p.points.len(), end(p.points.first()), end(p.points.last()), p.unknown_14,
                                    p.unknown_18, p.unknown_1c, p.blend as u8)
                            }
                            b => b.name().to_string(),
                        }).collect();
                        log::debug!(target: "entities::commands", "unit {} t {} now {now} reset {}: {}",
                            c.unit_id, c.time, c.reset_commands as u8, parts.join(", "));
                    }
                    e.apply(&c.commands, now);
                }
            }
            NetEvent::Message(m) => self.on_message(m),
            _ => {}
        }
    }

    fn on_message(&mut self, m: &AnyMessage) {
        match m {
            AnyMessage::RegisterWorldUnit(r) if Some(r.unit_id) == self.player => {
                self.player_look = Entity::registered(r);
            }
            // `FUN_1403d9760` passes over a unit it has. PROVISIONAL: any but a drop on the ground is made anew here.
            AnyMessage::RegisterWorldUnit(r) if self.units.get(&r.unit_id).is_some_and(|e| e.flight.is_some()) => {}
            AnyMessage::RegisterWorldUnit(r) => {
                self.registrations += 1;
                let mut e = Entity { registered: self.registrations, ..Entity::registered(r) };
                // `FUN_1404586e0`: the spawn's server time seeds the clock, the spawn's commands are applied, and
                // `unit_flags_80 & 2` then empties the clock, so the first 0x0638 starts it afresh.
                let now = self.came_at();
                e.clock.sample(r.unknown_90, now);
                e.apply(&r.entries_98, now);
                if r.unit_flags_80 & 0x2 != 0 {
                    e.clock.reset();
                }
                log::debug!(target: "entities::commands", "unit {} registered: flags {:#x}, spawn time {}, now {now}",
                    r.unit_id, r.unit_flags_80, r.unknown_90);
                self.units.insert(r.unit_id, e);
            }
            AnyMessage::UnitModelUpdate(u) => {
                if let Some(e) = self.dressed(u.unit_id) {
                    e.display_id = u.display_info_id;
                    e.outfit_id = u.outfit_info_id as u32;
                    e.race = u.race_id;
                    e.sex = u.gender;
                    e.morphed = u.is_morphed;
                    if u.creature_id != 0 {
                        e.creature_id = u.creature_id;
                    }
                    e.visuals.clear();
                    for v in &u.visuals {
                        let slot = v.unknown_0 as u16;
                        e.visuals.insert(slot, Visual {
                            slot, display: v.unknown_4 as u32, color_set: v.unknown_8 as u32, dye: v.unknown_c,
                        });
                    }
                }
            }
            // `FUN_14045bf30`: unit `+0x1b8`, the last at `+0x1bc`.
            AnyMessage::UnitPostureStateUpdate(p) => {
                // An emote still waiting for the tables came before it, and is over.
                self.early_emotes.retain(|m| m.unit_id != p.unit_id);
                self.set_posture(p.unit_id, p.state_enum.into(), p.visual_or_emote_id.into());
            }
            AnyMessage::UnitEmote(m) => self.emote(m),
            // `FUN_1403da5c0`
            AnyMessage::UnitIdListUpdate(u) => {
                if let Some(e) = self.dressed(u.unit_id) {
                    e.bones = FaceBones::wire(&u.bones);
                }
            }
            AnyMessage::UnitItemVisuals(u) => {
                if let Some(e) = self.dressed(u.unit_id) {
                    for v in &u.visuals {
                        e.put_visual(v);
                    }
                }
            }
            // 0x08A5 removes the loot it names (`FUN_1403db050` -> `FUN_1403d9590`).
            AnyMessage::UnitDestroyedByEvent(d) => {
                self.units.remove(&d.info.removed_unit_id);
            }
            AnyMessage::UnitDestroy(d) => {
                if self.units.remove(&d.unit_id).is_some_and(|e| e.death.is_some()) {
                    log::debug!("unit {}: its corpse is gone", d.unit_id);
                }
            }
            _ => {}
        }
    }

    /// Put `unit` in `posture` with `emote` (`FUN_14045bf30`); a change of its emote ends the effect the last one had on it.
    fn set_posture(&mut self, unit: u32, posture: u32, emote: u32) {
        let Some(e) = self.units.get_mut(&unit).filter(|e| (e.posture, e.emote) != (posture, emote)) else { return };
        e.posture_was = Some(std::mem::replace(&mut e.posture, posture));
        e.emote_was = std::mem::replace(&mut e.emote, emote);
        if e.emote_was != emote {
            let row = self.tables.as_ref().and_then(|t| t.emotes.get(emote));
            self.emote_cues.push(EmoteCue::Stand { unit, effect: row.map_or(0, |r| r.visual_effect) });
        }
    }

    /// The player's own emote as it is asked for (0x037E): the client plays it at once (`FUN_140405e90`).
    pub fn own_emote(&mut self, m: &openstar_protocol::wire::Emote) {
        if let Some(unit_id) = self.player {
            let silent = m.unknown_10;
            let (target_unit_id, has_target) = (m.target_unit_id, m.has_target);
            self.emote(&UnitEmote { emote_id: m.emote_id, seed: m.seed, unit_id, target_unit_id, has_target, silent });
        }
    }

    /// 0x037F (`FUN_1404739b0`): the unit stands as the emote has it, or plays it once.
    ///
    /// **PROVISIONAL**, not done: a stand the player is put in, of whose emotes only the ones played once show; that a
    /// drawn weapon is sheathed (`SheathWeapons`) and the unit turned (`TurnToFace`). The line in the chat is
    /// `openstar_lua`'s (`chat_inbound`).
    fn emote(&mut self, m: &UnitEmote) {
        let Some(tables) = &self.tables else { return self.early_emotes.push(m.clone()) };
        let e = if Some(m.unit_id) == self.player { Some(&self.player_look) } else { self.units.get(&m.unit_id) };
        let Some(e) = e else { return };
        // A rider keeps its seat (`FUN_14047be00`).
        let (unit, rides) = (m.unit_id, e.rides.is_some());
        if m.emote_id == 0 {
            if !rides {
                self.set_posture(unit, 0, 0);
            }
            return;
        }
        let Some(&row) = tables.emotes.get(m.emote_id.into()).filter(|r| r.posture.is_none() || !rides) else { return };
        if let Some(posture) = row.posture {
            self.set_posture(unit, posture, m.emote_id.into());
        }
        let at = match m.target_unit_id {
            _ if !m.has_target => emote::At::Nobody,
            target if target == unit => emote::At::Oneself,
            target if self.units.contains_key(&target) || Some(target) == self.player => emote::At::Other,
            _ => emote::At::Unknown,
        };
        let (sequence, effect) = (row.sequence(at), if row.posture.is_none() { row.visual_effect } else { 0 });
        if sequence != 0 || effect != 0 {
            self.emote_cues.push(EmoteCue::Once { unit, sequence, effect, seed: m.seed });
        }
    }

    /// What `unit` is drawn with and `emote` has it stand in, for the headless report ([`crate::headless_emotes`]).
    pub fn emoting(&self, unit: u32, emote: u32, fs: &FileSystem) -> Option<Emoting> {
        let tables = self.tables.as_ref()?;
        let e = if Some(unit) == self.player { &self.player_look } else { self.units.get(&unit)? };
        let model = match tables.displays.get(&e.display_id) {
            Some(d) => Some(d.path.clone()),
            None => tables.appearance(e).and_then(|(a, _)| crate::costume::resolve_body_path(fs, a.race, a.sex)),
        };
        let row = tables.emotes.get(emote).filter(|r| r.posture == Some(POSTURE_EMOTE) && e.rides.is_none());
        let stands = row.map_or(0, |r| r.stand);
        // One that stands for a prop of the map has no model of its own.
        Some(Emoting { creature: e.creature_id, model: model.filter(|_| e.prop.is_none()), stands })
    }

    /// What the emotes since the last call have to be played.
    pub fn take_emotes(&mut self) -> Vec<EmoteCue> {
        std::mem::take(&mut self.emote_cues)
    }

    /// Register `unit` as a non-player unit of `creature_id` standing at `at` with facing `yaw`, by the message a
    /// server would send, for a world with none; the display and outfit are the first its groups draw. The message, for
    /// the addons' units; `None` for a creature with no display, or before the tables are read.
    pub fn place_creature(&mut self, unit: u32, creature_id: u32, at: Vec3, yaw: f32) -> Option<RegisterWorldUnit> {
        let (display_id, outfit_id) = self.tables.as_ref()?.draw_creature(creature_id, 0)?;
        let body = RegisterUnitCreature { creature_record_id: creature_id, ..Default::default() };
        let message = RegisterWorldUnit {
            unit_id: unit,
            kind_body_08: RegisterUnitKindBody::NonPlayer(body),
            entries_98: vec![set_position(at.to_array(), false), set_rotation([yaw, 0.0, 0.0], false)],
            field_118: display_id,
            field_11c: outfit_id as u16,
            ..Default::default()
        };
        self.on_message(&AnyMessage::RegisterWorldUnit(message.clone()));
        Some(message)
    }

    /// Draw the loot unit `unit` as `creature_id`, `size` times its size and outlined in a colour, on its `flight` and lying where that ends,
    /// facing `yaw`; false for a creature with no display.
    pub fn place_loot(&mut self, unit: u32, creature_id: u32, look: (f32, [f32; 3]), yaw: f32, flight: Flight) -> bool {
        let now = self.now_ms();
        let Some(tables) = &self.tables else { return false };
        // PROVISIONAL: the client draws at random; the unit's id does as well.
        let Some((display_id, outfit_id)) = tables.draw_creature(creature_id, unit) else { return false };
        let e = Entity {
            kind: unit::kind::PINATA_LOOT,
            creature_id,
            display_id,
            outfit_id,
            position: Some(flight.from),
            yaw,
            yaw_target: yaw,
            size: Some(look.0),
            outline: Some(look.1),
            flight: Some((flight, now)),
            posture: POSTURE_FLYING,
            ..Default::default()
        };
        self.units.insert(unit, e);
        true
    }

    /// Get a cinematic's actor ready where it is to be, not in the picture yet (`FUN_1405caf20`): a creature drawn from its
    /// groups, or one that looks like the player. `cinematic` is its `Cinematic` row, which can have a model for the
    /// player's race and sex instead (`rigs`: those by cinematic, race and sex, `FUN_140466ec0`). False before the tables
    /// are read, or the player is known for one that looks like them.
    ///
    /// **PROVISIONAL**: such a model has only its own textures, not the skin and gear the client's costume gives it.
    pub fn place_actor(&mut self, a: &cinematic::Actor, cinematic: u32, rigs: &HashMap<(u32, u32, u32), String>) -> bool {
        let Some(tables) = &mut self.tables else { return false };
        let look = if a.flags & cinematic::actor::PLAYER != 0 {
            if self.player_look.race == 0 && self.player_look.display_id == 0 {
                return false;
            }
            let look = &self.player_look;
            match rigs.get(&(cinematic, look.race.into(), look.sex.into())) {
                Some(path) => {
                    let display_id = RIG_DISPLAYS | cinematic << 8 | u32::from(look.race) << 1 | u32::from(look.sex);
                    let model = DisplayModel {
                        path: path.clone(), scale: 1.0, mesh_keys: Vec::new(), items: Vec::new(), textures: Vec::new(),
                    };
                    tables.displays.insert(display_id, model);
                    Entity { display_id, ..Entity::default() }
                }
                // How they look, and nothing of where they stand and what they do.
                None => Entity {
                    kind: look.kind,
                    creature_id: look.creature_id,
                    display_id: look.display_id,
                    outfit_id: look.outfit_id,
                    race: look.race,
                    sex: look.sex,
                    visuals: look.visuals.clone(),
                    bones: look.bones.clone(),
                    morphed: look.morphed,
                    ..Entity::default()
                },
            }
        } else {
            // PROVISIONAL: the client draws at random; the unit's id does as well.
            let Some((display_id, outfit_id)) = tables.draw_creature(a.creature, a.id) else {
                log::warn!("cinematic: actor {:#x}: creature {} has no display", a.id, a.creature);
                return true;
            };
            Entity { creature_id: a.creature, display_id, outfit_id, ..Entity::default() }
        };
        let e = Entity {
            position: Some(Vec3::from_array(a.at)),
            mode: a.mode,
            actor: Some(Actor::default()),
            prop: bound_guid(a.prop.0, a.prop.1),
            registered: self.registrations + 1,
            ..look
        };
        self.registrations += 1;
        self.units.insert(a.id, e);
        true
    }

    /// What a cinematic makes of `unit`, which need not be an actor of its own: a server can give its units ids of the
    /// actors' kind, and the client then takes them for actors.
    fn acting(&mut self, unit: u32) -> Option<&mut Actor> {
        Some(self.units.get_mut(&unit)?.actor.get_or_insert(Actor { shown: true, attached: None }))
    }

    pub fn show_actor(&mut self, unit: u32, shown: bool) {
        if let Some(actor) = self.acting(unit) {
            actor.shown = shown;
        }
    }

    /// Hang an actor on another unit's attachment point, or let it go.
    pub fn attach_actor(&mut self, unit: u32, to: Option<(u32, u16)>) {
        if let Some(actor) = self.acting(unit) {
            // The client passes over another point of the same unit (`FUN_1405cd200`, case 0x1a).
            if actor.attached.map(|a| a.0) != to.map(|a| a.0) {
                actor.attached = to;
            }
        }
    }

    pub fn turn_actor(&mut self, unit: u32, yaw: f32) {
        if let Some(e) = self.units.get_mut(&unit) {
            (e.yaw, e.yaw_target) = (yaw, yaw);
        }
    }

    pub fn move_actor(&mut self, unit: u32, to: Vec3) {
        if let Some(e) = self.units.get_mut(&unit) {
            e.position = Some(to);
        }
    }

    /// Whether `unit` is another player.
    pub fn is_player(&self, unit: u32) -> bool {
        self.units.get(&unit).is_some_and(|e| e.kind == unit::kind::PLAYER)
    }

    pub fn set_actor_mode(&mut self, unit: u32, mode: u32) {
        if let Some(e) = self.units.get_mut(&unit) {
            e.mode = mode;
        }
    }

    /// Give the units that stand for one of the map's props that prop, found by its guid with `find`, while its tile is
    /// loaded (`FUN_140369aa0`, `FUN_1403675c0`, `FUN_140367760`). Of several the last registered has it, one with a
    /// cinematic's id before any other (`0x140457dad`); the others are not drawn.
    pub fn bind_props(&mut self, find: impl Fn(u64) -> Option<BoundProp>) {
        let mut holders: HashMap<u64, (bool, u32, u32)> = HashMap::new();
        for (&unit, e) in &self.units {
            let Some(prop) = e.prop else { continue };
            let rank = (unit & ACTOR_IDS != 0, e.registered, unit);
            holders.entry(prop).and_modify(|h| *h = rank.max(*h)).or_insert(rank);
        }
        for (unit, e) in self.units.iter_mut().filter(|(_, e)| e.prop.is_some() || e.bound.is_some()) {
            let held = e.prop.filter(|p| holders.get(p).is_some_and(|h| h.2 == *unit));
            e.bound = held.and_then(&find);
        }
    }

    /// The props that units stand for and, of the doors, whether each lets nobody through ([`shut`]).
    pub fn bound(&self) -> impl Iterator<Item = (u64, Option<bool>)> + '_ {
        self.units.values().filter(|e| e.bound.is_some()).filter_map(|e| Some((e.prop?, shut(e.kind, e.posture))))
    }

    /// Send an actor along a path at `speed` metres a second, or as its nodes say below 0 (`FUN_1405cf290`).
    pub fn send_actor(&mut self, unit: u32, spline: Arc<Spline>, mode: u32, speed: f32, faces: bool) {
        let began = self.now_ms();
        if let Some(e) = self.units.get_mut(&unit) {
            let own = spline.rate();
            let rate = if speed < 0.0 || spline.length <= 0.0 { own } else { speed / spline.length };
            e.path = Some(Path { spline, mode, rate, began, faces });
        }
    }

    /// Send the loot unit `unit` the server made on its `flight`, its size and outline as for
    /// [`place_loot`](Self::place_loot); false for a unit that is not drawn.
    pub fn send_loot(&mut self, unit: u32, look: (f32, [f32; 3]), flight: Flight) -> bool {
        let now = self.now_ms();
        let Some(e) = self.units.get_mut(&unit).filter(|e| e.drawn()) else { return false };
        (e.size, e.outline) = (Some(look.0), Some(look.1));
        (e.flight, e.position) = (Some((flight, now)), Some(flight.from));
        (e.posture, e.posture_was) = (POSTURE_FLYING, Some(e.posture));
        true
    }

    /// The path of the model `unit`'s display names.
    pub fn model_path(&self, unit: u32) -> Option<Arc<str>> {
        let display = self.units.get(&unit)?.display_id;
        Some(self.tables.as_ref()?.displays.get(&display)?.path.as_str().into())
    }

    /// What hangs in `unit` as a part of it, by the unit the scene knows it by.
    pub fn part_of(&self, unit: u32) -> Option<u32> {
        self.units.get(&unit).filter(|e| e.carried()).map(|_| loot_model(unit))
    }

    /// Draw `unit` no more.
    pub fn take_away(&mut self, unit: u32) {
        self.units.remove(&unit);
    }

    /// `unit`'s hit radius ([`DisplayTables::radius`]), `None` as for [`reach`](Self::reach).
    pub fn radius(&self, unit: u32) -> Option<f32> {
        let e = self.units.get(&unit)?;
        Some(self.tables.as_ref()?.radius(e.creature_id, e.display_id))
    }

    /// The hit radius of the loot unit `unit` as [`place_loot`](Self::place_loot) draws `creature_id`.
    pub fn creature_radius(&self, creature_id: u32, unit: u32) -> Option<f32> {
        let tables = self.tables.as_ref()?;
        Some(tables.radius(creature_id, tables.draw_creature(creature_id, unit)?.0))
    }

    /// The sequence `unit` died with, `None` while it stands or for a unit not here.
    pub fn death(&self, unit: u32) -> Option<u16> {
        self.units.get(&unit)?.death
    }

    /// The unit whose model or gear a message changes, the player too.
    fn dressed(&mut self, unit: u32) -> Option<&mut Entity> {
        let e = if Some(unit) == self.player { &mut self.player_look } else { self.units.get_mut(&unit)? };
        e.undress();
        Some(e)
    }

    /// What the player looks like now, in what the server last dressed it in; `None` before it is registered or the tables
    /// are read, and in another creature's shape.
    pub fn player_appearance(&self) -> Option<&Appearance> {
        let known = self.player_look.race != 0 && !self.player_look.visuals.is_empty();
        self.tables.as_ref().filter(|_| known)?.dressed(&self.player_look).appearance.as_ref()
    }

    /// The model a costume window with `costume` shows ([`crate::preview`]): its unit's or creature's, with the
    /// window's own items over what it wears. `None` for a unit not here, a creature with no display, or before the
    /// tables are read.
    pub fn look(&self, costume: &CostumeLook) -> Option<Look> {
        let tables = self.tables.as_ref()?;
        let mut e = match costume.source {
            CostumeSource::None => return None,
            CostumeSource::Unit(unit) => {
                let mut e = if Some(unit) == self.player { &self.player_look } else { self.units.get(&unit)? }.clone();
                // The portrait costume `FUN_1404670b0` builds in place of the unit's own.
                if let Some(&display_id) = tables.portraits.get(&e.creature_id) {
                    e = Entity { creature_id: e.creature_id, display_id, ..Entity::default() };
                }
                e
            }
            CostumeSource::Creature(creature_id) => {
                let (display_id, outfit_id) = tables.draw_creature(creature_id, costume.pick)?;
                Entity { creature_id, display_id, outfit_id, ..Entity::default() }
            }
            CostumeSource::Figure { .. } | CostumeSource::GuildStandard => return crate::preview::figure(costume),
        };
        for (&slot, item) in &costume.items {
            // The tool's own slot comes first.
            let tool = e.visuals.get(&costume::TOOL).filter(|_| slot == costume::TOOL_IN_HAND);
            let tool = tool.map(|v| CostumeItem { display: v.display, color_set: v.color_set, dye: v.dye });
            let CostumeItem { display, color_set, dye } = item.or(tool).unwrap_or_default();
            e.visuals.insert(slot, Visual { slot, display, color_set, dye });
        }
        // What the window's own customization made of the unit.
        if let Some((race, sex)) = costume.body {
            (e.race, e.sex, e.bones) = (race, sex, crate::preview::face(&costume.face));
        }
        if let Some(display) = tables.displays.get(&e.display_id) {
            let visuals = tables.held(&e).map(|(_, v)| v).unwrap_or_default();
            return Some(Look::Creature {
                path: display.path.clone(),
                mesh_keys: display.mesh_keys.clone(),
                textures: display.textures.clone(),
                visuals,
            });
        }
        tables.appearance(&e).map(|(appearance, _)| Look::Figure(appearance))
    }

    /// The displays `unit` wears in `slots`, 0 for none.
    pub fn worn<const N: usize>(&self, unit: u32, slots: [u16; N]) -> [u32; N] {
        if Some(unit) == self.player {
            return slots.map(|slot| self.player_look.visuals.get(&slot).map_or(0, |v| v.display));
        }
        let (Some(tables), Some(e)) = (&self.tables, self.units.get(&unit)) else { return [0; N] };
        let dressed = tables.dressed(e).appearance.as_ref().map(|a| a.visuals.as_slice()).unwrap_or_default();
        slots.map(|slot| {
            let worn = dressed.iter().find(|v| v.slot == slot).copied();
            worn.or_else(|| e.visuals.get(&slot).copied()).map_or(0, |v| v.display)
        })
    }

    /// How far `e` is from the player, infinite while either's place is not known: what is nearest is loaded first.
    fn distance(&self, e: &Entity) -> f32 {
        match (self.player_at, e.position) {
            (Some(player), Some(at)) => player.distance(at),
            _ => f32::INFINITY,
        }
    }

    /// Where every unit but the player is, with its creature (0 for a player).
    pub fn positions(&self) -> impl Iterator<Item = (u32, Vec3, u32)> + '_ {
        self.units.iter().filter_map(|(&unit, e)| Some((unit, e.position?, e.creature_id)))
    }

    /// The way each of them faces.
    pub fn yaws(&self) -> impl Iterator<Item = (u32, f32)> + '_ {
        self.units.iter().map(|(&unit, e)| (unit, e.yaw))
    }

    /// Take `unit` for the player, wearing `gear`, in a world with no server to register it.
    pub fn stand_in(&mut self, unit: u32, gear: impl IntoIterator<Item = Visual>) {
        self.player = Some(unit);
        self.player_look.visuals.extend(gear.into_iter().map(|v| (v.slot, v)));
    }

    /// The weapon class `unit` holds ([`costume::weapon_class`]), 0 for none.
    pub fn weapon_class(&self, unit: u32) -> u32 {
        let Some(tables) = &self.tables else { return 0 };
        if Some(unit) != self.player {
            return self.units.get(&unit).map_or(0, |e| tables.dressed(e).weapon_class);
        }
        let [display] = self.worn(unit, [costume::WEAPON_PRIMARY]);
        tables.item_types.get(&display).map_or(0, |&kind| costume::weapon_class(kind))
    }

    /// Lay down or stand up the unit `m` is about, once `units` has applied it. A death keeps the sequence it began
    /// with.
    pub fn follow_deaths(&mut self, m: &AnyMessage, units: &Units) {
        let unit = match m {
            AnyMessage::RegisterWorldUnit(r) => r.unit_id,
            AnyMessage::UnitHealth(h) => h.unit_id,
            AnyMessage::UnitDeathState(d) => d.unit_id,
            AnyMessage::UnitDisplayFlags(f) => f.unit_id,
            _ => return,
        };
        let (death, mode) = if Some(unit) == self.player {
            (&mut self.player_death, self.player_mode)
        } else {
            let Some(e) = self.units.get_mut(&unit) else { return };
            (&mut e.death, e.mode)
        };
        let now = units.death_pose(unit, mode);
        if now.is_some() != death.is_some() {
            log::debug!("unit {unit}: {}", now.map_or("stands up".to_string(), |s| format!("dead, sequence {s}")));
            *death = now;
        }
    }

    /// The sequence the player died with, `None` while alive.
    pub fn player_death(&self) -> Option<u16> {
        self.player_death
    }

    /// Where `unit` stands and its facing.
    pub fn place(&self, unit: u32) -> Option<(Vec3, f32)> {
        let e = self.units.get(&unit)?;
        Some((e.position?, e.yaw))
    }

    /// How far an attach mode stands a spell effect off `unit` ([`DisplayTables::reach`]), `None` for a unit not
    /// known or before the tables are read.
    pub fn reach(&self, unit: u32) -> Option<f32> {
        let e = self.units.get(&unit)?;
        let fit = e.fit.unwrap_or(1.0);
        Some(self.tables.as_ref()?.reach(e.creature_id, e.display_id) * fit * fit)
    }

    /// The units' hit radii (`FUN_1403ad690`: the display's `hitRadius` at the unit's size, once), for how far a unit
    /// is from the player; none before the tables are read.
    pub fn hit_radii(&self) -> impl Iterator<Item = (u32, f32)> + '_ {
        let tables = self.tables.as_ref();
        self.units.iter().filter_map(move |(&unit, e)| {
            Some((unit, tables?.hit_radius(e.creature_id, e.display_id) * e.fit.unwrap_or(1.0)))
        })
    }

    /// Whether the display tables are read.
    pub fn has_tables(&self) -> bool {
        self.tables.is_some()
    }

    /// `unit`'s size ([`DisplayTables::size`], by its rider's race), `None` as for [`reach`](Self::reach).
    pub fn size(&self, unit: u32) -> Option<f32> {
        let e = self.units.get(&unit)?;
        Some(self.tables.as_ref()?.size(e.creature_id, e.display_id) * e.fit.unwrap_or(1.0))
    }

    /// Picks up the display tables once they are read; true when they just arrived.
    pub fn poll_tables(&mut self) -> bool {
        let Some(rx) = &self.pending_tables else { return false };
        match rx.try_recv() {
            Ok(t) => {
                self.tables = Some(t);
                self.pending_tables = None;
                for m in std::mem::take(&mut self.early_emotes) {
                    self.emote(&m);
                }
                true
            }
            Err(mpsc::TryRecvError::Empty) => false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.pending_tables = None;
                false
            }
        }
    }

    /// The last `SetState` of `unit`, 0 for none.
    pub fn state(&self, unit: u32) -> u32 {
        self.units.get(&unit).and_then(|e| e.state).unwrap_or(0)
    }

    /// [`Entities::models`], each handed out once.
    pub fn poll_models(&mut self) -> Vec<DisplayJob> {
        let models = self.models();
        if self.tables.is_some() {
            self.asked_models.extend(self.units.values().filter(|e| e.drawn()).map(|e| e.display_id));
            if self.units.values().any(Entity::carried) {
                self.asked_models.insert(LOOT_DISPLAY);
            }
        }
        models
    }

    /// The display rows the drawn units use that are not yet handed out, one per display.
    pub fn models(&self) -> Vec<DisplayJob> {
        let Some(tables) = &self.tables else { return Vec::new() };
        let mut nearest: HashMap<u32, f32> = HashMap::new();
        for e in self.units.values().filter(|e| e.drawn() && !self.asked_models.contains(&e.display_id)) {
            let near = nearest.entry(e.display_id).or_insert(f32::INFINITY);
            *near = near.min(self.distance(e));
        }
        if !self.asked_models.contains(&LOOT_DISPLAY) && self.units.values().any(Entity::carried) {
            nearest.insert(LOOT_DISPLAY, 0.0);
        }
        nearest_first(nearest)
            .into_iter()
            .filter_map(|id| {
                let d = tables.displays.get(&id)?;
                Some(DisplayJob {
                    key: model_key(id),
                    path: d.path.clone(),
                    mesh_keys: d.mesh_keys.clone(),
                    textures: d.textures.clone(),
                })
            })
            .collect()
    }

    /// Each drawn unit's model or figure key, model-to-world transform and sequences.
    pub fn placements(&self) -> Vec<UnitPlacement> {
        let Some(tables) = &self.tables else { return Vec::new() };
        self.units
            .iter()
            .filter(|(_, e)| e.drawn() || e.race != 0 || e.prop.is_some())
            .filter_map(|(&unit, e)| {
                let position = e.position?;
                if e.prop.is_some() {
                    let bound = e.bound.as_ref()?;
                    return Some(UnitPlacement {
                        unit,
                        key: bound.key.clone(),
                        world: bound.world,
                        sequences: e.sequences(&tables.emotes),
                        one_shot: e.one_shot,
                        stopped: e.stopped,
                        going: 0.0,
                        death: e.death,
                        held: None,
                        turn: TurnPose::default(),
                        outline: e.outline,
                        // The switches that hide a unit work on a model of its own, which this has not
                        // (`FUN_140459330` returns while unit `+0x16f0` is empty).
                        actor: None,
                        prop: e.prop,
                        hangs: None,
                    });
                }
                let dressed = tables.dressed(e);
                let (key, mut scale) = dressed.drawn_as.clone()?;
                if e.carried() {
                    scale = 1.0;
                }
                let held = dressed.held.as_ref().map(|(key, _)| key.clone());
                let size = e.drawn_size(scale);
                let world = if e.lie.is_none() && e.lift == 0.0 {
                    Mat4::from_scale_rotation_translation(
                        Vec3::splat(size),
                        e.turned() * Quat::from_rotation_y(std::f32::consts::PI),
                        position,
                    )
                } else {
                    let lean = (e.lie.pitch - e.lie.lay, e.middle * size);
                    crate::scene::leaning(position + Vec3::Y * e.lift, e.yaw + e.body.offset, lean)
                        * Mat4::from_scale_rotation_translation(
                            Vec3::splat(size), Quat::from_rotation_y(std::f32::consts::PI), Vec3::ZERO,
                        )
                };
                Some(UnitPlacement {
                    unit,
                    key,
                    world,
                    sequences: e.sequences(&tables.emotes),
                    one_shot: e.one_shot,
                    stopped: e.stopped,
                    going: e.going / size,
                    death: e.death,
                    held,
                    turn: e.turn,
                    outline: e.outline,
                    actor: e.actor,
                    prop: None,
                    hangs: None,
                })
            })
            .flat_map(|p| match self.units.get(&p.unit) {
                Some(e) if e.carried() => {
                    // What hangs has the size of what it hangs in, and none of its display's or its creature's.
                    let model = UnitPlacement {
                        unit: loot_model(p.unit),
                        key: model_key(e.display_id).into(),
                        sequences: vec![locomotion::SEQ_STAND],
                        one_shot: None,
                        hangs: Some((p.unit, LOOT_POINT)),
                        ..p.clone()
                    };
                    [Some(UnitPlacement { key: model_key(LOOT_DISPLAY).into(), outline: None, ..p }), Some(model)]
                }
                // Nearly every unit: without a list of its own to hold it.
                _ => [Some(p), None],
            })
            .flatten()
            .collect()
    }

    /// The appearances of the humanoid units not yet asked of the costume worker, each with its figure key.
    pub fn appearances(&self) -> Vec<(Arc<str>, Appearance)> {
        let Some(tables) = &self.tables else { return Vec::new() };
        let mut out: HashMap<Arc<str>, &Appearance> = HashMap::new();
        let mut nearest: HashMap<Arc<str>, f32> = HashMap::new();
        for e in self.units.values().filter(|e| !UNDRAWN_KINDS.contains(&e.kind)) {
            let dressed = tables.dressed(e);
            if let (Some((key, _)), Some(appearance), false) = (&dressed.drawn_as, &dressed.appearance, dressed.assembled.get()) {
                let near = nearest.entry(key.clone()).or_insert(f32::INFINITY);
                *near = near.min(self.distance(e));
                out.entry(key.clone()).or_insert(appearance);
            }
        }
        nearest_first(nearest).into_iter().filter_map(|key| out.remove(&key).map(|a| (key, a.clone()))).collect()
    }

    /// The item sets the creature units hold that are not yet asked of the costume worker: each one's key, its
    /// creature's model key and its visuals.
    pub fn held_sets(&self) -> Vec<(Arc<str>, String, Vec<Visual>)> {
        let Some(tables) = &self.tables else { return Vec::new() };
        let mut out: HashMap<Arc<str>, (String, Vec<Visual>)> = HashMap::new();
        let mut nearest: HashMap<Arc<str>, f32> = HashMap::new();
        for e in self.units.values().filter(|e| e.drawn()) {
            let dressed = tables.dressed(e);
            if let (Some((key, visuals)), false) = (&dressed.held, dressed.assembled.get()) {
                let near = nearest.entry(key.clone()).or_insert(f32::INFINITY);
                *near = near.min(self.distance(e));
                out.entry(key.clone()).or_insert_with(|| (model_key(e.display_id), visuals.clone()));
            }
        }
        nearest_first(nearest)
            .into_iter()
            .filter_map(|key| out.remove(&key).map(|(model, visuals)| (key, model, visuals)))
            .collect()
    }

    /// Queue the figures of the humanoid units and the items of the creature units seen so far for assembly (each
    /// appearance or item set once), and hand back the ones assembled since the last call.
    pub fn poll_costumes(&mut self) -> Vec<(String, Assembled)> {
        let wanted = self.appearances();
        let held = self.held_sets();
        let actors = self.units.values().filter(|e| e.actor.is_some());
        let acting: HashSet<Arc<str>> =
            actors.filter_map(|e| Some(e.dressed.get()?.drawn_as.as_ref()?.0.clone())).collect();
        let Some(worker) = &mut self.costumes else { return Vec::new() };
        // A unit not known yet has no key to ask for: only one dressed is done with.
        for dressed in self.units.values().filter_map(|e| e.dressed.get()) {
            dressed.assembled.set(true);
        }
        for (key, appearance) in wanted {
            let key = key.to_string();
            if worker.asked.insert(key.clone()) {
                log::debug!(
                    "entities: figure {key}: race {} sex {}, {} visuals",
                    appearance.race,
                    appearance.sex,
                    appearance.visuals.len()
                );
                let first = acting.contains(key.as_str());
                worker.jobs.push(key, Job::Figure(appearance), first);
            }
        }
        for (key, model, visuals) in held {
            let key = key.to_string();
            if worker.asked.insert(key.clone()) {
                log::debug!("entities: held items {key}: {visuals:?}");
                worker.jobs.push(key, Job::Held { model, visuals }, false);
            }
        }
        worker.done.try_iter().filter_map(|(key, assembled)| Some((key, assembled?))).collect()
    }

    /// Forget having asked for the models, figures and held items of `keys`, which the scene let go of: they are asked for
    /// again when a unit wears one.
    pub fn forget(&mut self, keys: &[Arc<str>]) {
        if keys.is_empty() {
            return;
        }
        let keys: HashSet<&str> = keys.iter().map(|key| &**key).collect();
        self.asked_models.retain(|&id| !keys.contains(model_key(id).as_str()));
        if let Some(worker) = &mut self.costumes {
            worker.asked.retain(|key| !keys.contains(key.as_str()));
        }
        for dressed in self.units.values().filter_map(|e| e.dressed.get()) {
            let drawn = dressed.drawn_as.as_ref().map(|d| &d.0);
            if drawn.into_iter().chain(dressed.held.as_ref().map(|h| &h.0)).any(|key| keys.contains(&**key)) {
                dressed.assembled.set(false);
            }
        }
    }

    /// Units registered (drawn or not).
    pub fn len(&self) -> usize {
        self.units.len()
    }
}

/// The keys of `nearest` by their distance, the nearest first; ties by key, so the order is the same every run.
fn nearest_first<K: Ord>(nearest: HashMap<K, f32>) -> Vec<K> {
    let mut keys: Vec<(K, f32)> = nearest.into_iter().collect();
    keys.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    keys.into_iter().map(|(k, _)| k).collect()
}

impl Entity {
    /// A registered unit's kind, model and gear.
    fn registered(r: &RegisterWorldUnit) -> Entity {
        let (race, sex, bones) = match &r.kind_body_08 {
            // `0x140456eeb` copies the last list to unit `+0xd28`.
            RegisterUnitKindBody::PlayerCandidate(p) => (p.race, p.sex, FaceBones::Wire(p.words_68.clone())),
            _ => (0, 0, FaceBones::default()),
        };
        let (posture, emote) = spawn_posture(r);
        let mut e = Entity {
            kind: r.kind_body_08.tag(),
            creature_id: registered_creature_id(&r.kind_body_08),
            display_id: r.field_118,
            outfit_id: r.field_11c as u32,
            race,
            sex,
            bones,
            posture,
            emote,
            prop: match &r.variant_f0 {
                RegisterUnitVariantF0::Tag1(p) => bound_guid(p.value_0, p.value_1.into()),
                _ => None,
            },
            ..Default::default()
        };
        e.set_visuals(&r.entries_b8);
        e
    }

    /// Whether the unit wears a display (creature or humanoid). One that stands for a prop of the map has no model of its
    /// own, whether the prop is there or not (`0x140457a6e`).
    fn drawn(&self) -> bool {
        self.display_id != 0 && self.prop.is_none() && !UNDRAWN_KINDS.contains(&self.kind)
    }

    /// Its size in the world, its model's being `scale`.
    fn drawn_size(&self, scale: f32) -> f32 {
        (scale * self.size.unwrap_or(1.0) * self.fit.unwrap_or(1.0)).max(0.001)
    }

    /// How it is turned: about its own axes, the yaw first (`0x1405b5d08..0x1405b5df8`).
    fn turned(&self) -> Quat {
        Quat::from_rotation_y(self.yaw + self.body.offset) * Quat::from_rotation_x(self.lean.0) * Quat::from_rotation_z(self.lean.1)
    }

    /// Put its facing in the space it stands in this frame, for [`advance`](Self::advance) to turn there; the caller puts
    /// it back in the world. One that steps over from another space keeps the way it faces.
    fn step_into(&mut self, frame: Option<(u32, Frame)>) {
        let was = self.carried.take();
        if let Some((platform, f)) = frame {
            self.yaw -= was.filter(|w| w.0 == platform).map_or(f.yaw, |w| w.1);
            self.carried = Some((platform, f.yaw));
        }
        if was.map(|w| w.0) != self.carried.map(|c| c.0) {
            self.faced = None;
        }
    }

    /// Whether it is a drop, whose creature's model hangs in one that moves it ([`LOOT_CARRIER`]).
    fn carried(&self) -> bool {
        self.kind == unit::kind::PINATA_LOOT && self.drawn()
    }

    /// The loops its legs play, the first its model has: standing, its posture's before the plain one.
    fn sequences(&self, emotes: &Emotes) -> Vec<u16> {
        let mut sequences = self.motion.sequences();
        if self.motion == Motion::Idle {
            let emoting = emotes.get(self.emote).filter(|e| self.posture == POSTURE_EMOTE && e.stand != 0).map(|e| e.stand);
            sequences.splice(0..0, emoting.or(locomotion::posture_idle(self.posture)));
        }
        sequences
    }

    /// Forget what it is drawn with, as its model or its gear is about to change.
    fn undress(&mut self) {
        self.dressed.take();
    }

    /// Replace the wire visuals (0x0262 `entries_b8`).
    fn set_visuals(&mut self, visuals: &[RegisterUnitEntriesB8]) {
        self.visuals.clear();
        self.undress();
        for v in visuals {
            self.put_visual(v);
        }
    }

    /// Set one wire visual (`FUN_140466d20`): slot, display, colour set, dye.
    fn put_visual(&mut self, v: &RegisterUnitEntriesB8) {
        let slot = v.value_0 as u16;
        self.visuals.insert(slot, Visual { slot, display: v.value_1 as u32, color_set: v.value_2 as u32, dye: v.value_3 });
    }

    /// Apply commands arrived at client time `now` (`FUN_1405b4ab0`): each runs at `now`, or at the last
    /// `SetTime` before it mapped to the client's clock; positions go on the track, rotations set the facing.
    fn apply(&mut self, commands: &[EntityCommand], now: u32) {
        let mut time = now;
        for c in commands {
            match &c.body {
                EntityCommandBody::SetTime(t) => time = self.clock.to_client(t.value).unwrap_or(now),
                EntityCommandBody::SetPosition(p) => self.track.set(time, Vec3::new(p.x, p.y, p.z), p.blend),
                // `FUN_140713c00` -> `FUN_140781300`: the waypoints, a half-float speed, the two modes and the
                // time already spent on the path. The client times the path from its first evaluation
                // (`FUN_1407813d0`), which for a command with no `SetTime` is the frame it arrives in.
                EntityCommandBody::SetPositionPath(p) => {
                    let points = p.points.iter().map(|v| Vec3::new(v.x, v.y, v.z)).collect();
                    let speed = openstar_protocol::wire::F16(p.unknown_10).to_f32();
                    self.track.set_path(time, points, speed, p.unknown_1c, p.blend);
                }
                // Its place and its facing are in that unit's space from here on. **PROVISIONAL**: at once, as a new
                // position track is, and not at the command's time.
                EntityCommandBody::SetPlatform(p) => {
                    let platform = (p.value != 0).then_some(p.value);
                    if platform != self.platform {
                        (self.platform, self.local) = (platform, None);
                    }
                }
                // `FUN_140781780`, and several paths put together (`FUN_1407819a0`). **PROVISIONAL**: of the chain the
                // climb and the landing (`unknown_18`, `unknown_1c`, by `unknown_30`) are left out.
                EntityCommandBody::SetPosition5(p) => {
                    let at = &p.unknown_c;
                    let track = SplineTrack {
                        ids: vec![p.unknown_0],
                        speed: p.unknown_4,
                        progress: p.unknown_8,
                        mode: p.unknown_14.into(),
                        start: time,
                        elapsed_ms: p.unknown_18,
                        offset: Vec3::new(at.x.to_f32(), at.y.to_f32(), at.z.to_f32()),
                        ..SplineTrack::default()
                    };
                    self.track.set_spline(track, p.unknown_1c);
                }
                EntityCommandBody::SetPosition6(p) => {
                    let at = &p.unknown_20;
                    let track = SplineTrack {
                        ids: p.values.clone(),
                        speed: F16(p.unknown_10).to_f32(),
                        progress: p.unknown_14,
                        mode: p.unknown_28.into(),
                        start: time,
                        elapsed_ms: p.unknown_2c,
                        offset: Vec3::new(at.x.to_f32(), at.y.to_f32(), at.z.to_f32()),
                        ..SplineTrack::default()
                    };
                    self.track.set_spline(track, p.unknown_34);
                }
                // `FUN_1407825e0`, `FUN_1407826c0`.
                EntityCommandBody::SetRotation16(r) => {
                    let track = SplineTrack {
                        ids: vec![r.unknown_0],
                        speed: F16(r.unknown_4).to_f32(),
                        progress: r.unknown_8,
                        mode: r.unknown_c.into(),
                        start: time,
                        elapsed_ms: r.unknown_10,
                        ..SplineTrack::default()
                    };
                    self.pending.push_back((time, Change::Spin(Box::new(track), r.unknown_14)));
                }
                EntityCommandBody::SetRotation17(r) => {
                    let track = SplineTrack {
                        ids: r.values.clone(),
                        speed: F16(r.unknown_10).to_f32(),
                        progress: r.unknown_14,
                        mode: r.unknown_20.into(),
                        start: time,
                        elapsed_ms: r.unknown_24,
                        ..SplineTrack::default()
                    };
                    self.pending.push_back((time, Change::Spin(Box::new(track), r.unknown_2c)));
                }
                EntityCommandBody::SetStateDefault(_) => self.pending.push_back((time, Change::StateDefault)),
                EntityCommandBody::SetMoveDefaults(_) => self.pending.push_back((time, Change::MoveDefault)),
                EntityCommandBody::SetRotationDefaults(_) => self.pending.push_back((time, Change::YawDefault)),
                EntityCommandBody::SetRotationUnit(r) => self.pending.push_back((time, Change::FaceUnit(r.unknown_0))),
                EntityCommandBody::SetState(v) => self.pending.push_back((time, Change::State(v.value))),
                EntityCommandBody::SetMode(v) => self.pending.push_back((time, Change::Mode(v.value))),
                EntityCommandBody::SetMove(m) => {
                    let to = Vec3::new(m.value.x.to_f32(), m.value.y.to_f32(), m.value.z.to_f32());
                    self.pending.push_back((time, Change::Move(to)));
                }
                EntityCommandBody::SetRotation(r) => {
                    // PROVISIONAL: the lean is there at once, blended or not.
                    if !is_upright(self.kind) {
                        self.lean = (r.y, r.z);
                    }
                    // PROVISIONAL: an unblended rotation turns the unit at once, as a new position track does.
                    if !r.blend || self.position.is_none() {
                        self.yaw = r.x;
                    }
                    self.pending.push_back((time, Change::Yaw(r.x)));
                }
                _ => {}
            }
        }
        if self.position.is_none() && self.track.is_set() && self.platform.is_none() {
            self.position = Some(self.track.eval(now));
            self.local = self.position;
        }
        self.take_due(now);
    }

    /// Turn toward the point `at` over the ground (yaw 0 faces −z); a point on the unit keeps the facing.
    fn face(&mut self, at: Vec3) {
        let Some(from) = self.position else { return };
        let to = at - from;
        if to.x * to.x + to.z * to.z > 1e-4 {
            self.yaw_target = (-to.x).atan2(-to.z);
        }
    }

    /// Apply the pending changes whose time has come.
    fn take_due(&mut self, now: u32) {
        while self.pending.front().is_some_and(|(time, _)| now.wrapping_sub(*time) as i32 >= 0) {
            let Some((_, change)) = self.pending.pop_front() else { break };
            if matches!(change, Change::Yaw(_) | Change::YawDefault | Change::FaceUnit(_)) {
                self.spin = None;
            }
            match change {
                Change::State(state) => self.state = Some(state),
                Change::Move(to) => (self.moving_to, self.move_default) = (to, false),
                Change::Yaw(yaw) => (self.yaw_target, self.yaw_default, self.face_unit) = (yaw, false, None),
                Change::Mode(mode) => self.mode = mode,
                Change::StateDefault => self.state = None,
                Change::MoveDefault => self.move_default = true,
                Change::YawDefault => (self.yaw_default, self.face_unit) = (true, None),
                Change::FaceUnit(unit) => (self.yaw_default, self.face_unit) = (false, (unit != 0).then_some(unit)),
                Change::Spin(track, blend) => {
                    (self.yaw_default, self.face_unit) = (false, None);
                    // The gap is measured as its path comes in.
                    self.spin = Some((*track, if blend { f32::NAN } else { 0.0 }));
                }
            }
        }
    }

    /// What the unit's legs are doing (`spec/rules/locomotion.md` §4–5), at land speeds `(walk, run)`, turning its
    /// body toward the move over the `dt` seconds since the last frame, in which its facing turned by `faced`.
    fn motion(&mut self, (walk, run): (f32, f32), faced: f32, dt: f32) -> Motion {
        let (state, moving_to) = match self.state {
            Some(state) if self.move_default => (state, self.track_velocity),
            Some(state) => (state, self.moving_to),
            // PROVISIONAL: no state yet, as from the `*Defaults` commands: moving while the track moves.
            None if self.track_velocity.length_squared() > 1e-4 => (0x102, self.track_velocity),
            None => (0x101, Vec3::ZERO),
        };
        if self.mode == MODE_SWIM {
            // `SetStateDefault` has a swimmer in the water, not on the ground (`FUN_1407831b0`).
            let state = if self.state.is_none() { state & !0x100 | STATE_PITCH | STATE_IN_WATER } else { state };
            return self.swim_motion(state, moving_to, (walk, run), faced, dt);
        }
        self.lie.ease(Lie::default(), dt);
        // The move in the unit's frame: +x to its right, +z ahead (yaw 0 faces −z). The frame is the facing the
        // unit was sent, not the eased one shown, which lags a turn and would make a run look like a strafe.
        let frame = |yaw: f32| {
            let (sy, cy) = yaw.sin_cos();
            (moving_to.dot(Vec3::new(cy, 0.0, -sy)), moving_to.dot(Vec3::new(-sy, 0.0, -cy)))
        };
        let (right, ahead) = frame(self.yaw_target);
        // `FUN_1405b5070`: the body turns toward the move unless it strafes, which only a unit ready to fight
        // does; standing, it holds its turn or, without shuffles, turns back. Every figure drawn is taken to have
        // both strafes (`+0x12e8`).
        let moving = state & 0x2 != 0;
        // Nor does one that dashes or rolls.
        let ready = self.stance.ready && locomotion::dash_start(state).is_none();
        let (turn, strafe) = if moving { locomotion::body_turn(right, ahead, ready) } else { (0.0, None) };
        let twists = moving && ready && self.stance.strafe_poses;
        let diagonal = if twists { locomotion::diagonal_twist(right, ahead) } else { 0.0 };
        // The gear comes from the move in the body's frame, so a diagonal runs forward.
        let (right, ahead) = frame(self.yaw_target + turn);
        let motion = Motion::of(state, &locomotion::gear_speeds(walk, run), right, ahead, strafe);
        // `FUN_14046cdc0`: a dash, a jump and a fall are told first, then crowd control puts the legs to idle (0x27).
        let first = motion.airborne() || matches!(motion, Motion::Dash(_));
        let motion = if self.no_move && !first { Motion::Idle } else { motion };
        let held = if moving {
            self.body.moves(&self.stance);
            false
        } else {
            let idle = motion == Motion::Idle && self.death.is_none();
            self.body.stand(faced, dt, idle, self.mode == 0, &self.stance)
        };
        if !held {
            self.body.offset = ease_angle(self.body.offset, turn, dt, BODY_TURN_RATE);
        }
        self.going = locomotion::going(moving_to.to_array(), self.yaw_target + self.body.offset, motion);
        self.turn = TurnPose::of(&self.body, diagonal, state, self.kind == unit::kind::PLAYER);
        motion
    }

    /// [`motion`](Self::motion) of one that swims: the whole body turns along the move, up and down as well, and nothing
    /// strafes (`FUN_1405b5070`, state bit 0x80).
    fn swim_motion(&mut self, state: u32, moving_to: Vec3, (walk, run): (f32, f32), faced: f32, dt: f32) -> Motion {
        let (sy, cy) = self.yaw_target.sin_cos();
        let moving = state & 0x2 != 0;
        let to = if moving { moving_to } else { Vec3::ZERO };
        let local = (to.dot(Vec3::new(cy, 0.0, -sy)), to.y, to.dot(Vec3::new(-sy, 0.0, -cy)));
        let (lie, turn, backs) = Lie::toward(local, walk, self.lies);
        self.lie.ease(lie, dt);
        let speed = if backs { -to.length() } else { to.length() };
        self.going = speed;
        let motion = Motion::of(state, &locomotion::gear_speeds(walk, run), 0.0, speed, None);
        let first = motion.airborne() || matches!(motion, Motion::Dash(_));
        let motion = if self.no_move && !first { Motion::Idle } else { motion };
        let held = if moving {
            self.body.moves(&self.stance);
            false
        } else {
            self.body.stand(faced, dt, motion == Motion::Idle && self.death.is_none(), false, &self.stance)
        };
        if !held {
            self.body.offset = ease_angle(self.body.offset, turn, dt, swim::TURN_RATE);
        }
        self.turn = TurnPose::of(&self.body, 0.0, state, self.kind == unit::kind::PLAYER);
        motion
    }

    /// Move on to `next`, noting the one-shot the change plays for this frame.
    fn set_motion(&mut self, next: Motion, emotes: Option<&Emotes>) {
        self.one_shot = None;
        // Out of a dash it ends in a sequence of its own, not in the stop (state 0x28).
        self.stopped = next == Motion::Idle && next != self.motion && !matches!(self.motion, Motion::Dash(_));
        if next != self.motion {
            let pitch_3d = self.mode == MODE_SWIM || self.state.is_some_and(|s| s & 0x80 != 0);
            // Nor does it stop with the blend of the land (state 0x28).
            self.stopped &= !pitch_3d;
            self.one_shot = locomotion::one_shot(self.motion, next, pitch_3d);
            self.motion = next;
            // Crowd control goes to idle at once, past the landing and the stop (states 0x18.., 0x28).
            if self.no_move && next == Motion::Idle {
                (self.one_shot, self.stopped) = (None, false);
            }
        } else if let (Some(was), Motion::Idle) = (self.posture_was, next) {
            let into = match self.posture {
                POSTURE_EMOTE => emotes.and_then(|e| e.transition(was, self.emote_was, self.emote)),
                posture => locomotion::posture_change(was, posture),
            };
            self.one_shot = into.map(|id| (id, false));
        }
        // One whose posture changes while it moves comes to a stand in the new one.
        self.posture_was = None;
    }

    /// Move along the track to client time `now`, `dt` seconds after the last frame.
    fn advance(&mut self, now: u32, dt: f32) {
        self.take_due(now);
        if let Some(to) = self.steered {
            (self.position, self.yaw, self.yaw_target) = (Some(to.position), to.yaw, to.yaw);
            (self.state, self.moving_to, self.mode) = (Some(to.state), to.moving_to, to.mode);
            (self.move_default, self.yaw_default, self.face_unit, self.spin) = (false, false, None, None);
            (self.local, self.carried) = (None, None);
            return;
        }
        if let Some(path) = &self.path {
            let progress = now.wrapping_sub(path.began) as f32 * 0.001 * path.rate;
            let sample = path.spline.at(progress, path.mode);
            self.position = Some(Vec3::from_array(sample.position));
            let ahead = if path.faces { Quat::from_array(sample.facing) * Vec3::NEG_Z } else { Vec3::from_array(sample.tangent) };
            if ahead.x * ahead.x + ahead.z * ahead.z > 1e-6 {
                self.yaw_target = (-ahead.x).atan2(-ahead.z);
                self.yaw = self.yaw_target;
            }
            return;
        }
        if let Some((flight, began)) = &self.flight {
            let elapsed = now.wrapping_sub(*began);
            self.position = Some(flight.at(elapsed));
            // The timer's end (`FUN_14045ef50`).
            if elapsed >= flight.duration_ms && self.posture == POSTURE_FLYING {
                (self.posture, self.posture_was) = (POSTURE_LANDED, Some(POSTURE_FLYING));
            }
        }
        if self.track.is_set() && self.flight.is_none() {
            let next = self.track.eval(now);
            if let (Some(before), true) = (self.local.replace(next), dt > 0.0) {
                // Farther than this it was put there and did not go (`FUN_1405b5070`): the end of a path to its start.
                let went = next - before;
                self.track_velocity = if went.length() > JUMP_SPEED * dt { Vec3::ZERO } else { went / dt };
            }
            self.position = Some(next);
        }
        // `SetRotationDefaults`: the facing is the track's direction over the ground (unit `+0xfc0`), kept while
        // the track stands still. yaw 0 faces −z.
        let flat = Vec3::new(self.track_velocity.x, 0.0, self.track_velocity.z);
        if self.yaw_default && flat.length_squared() > 1e-2 {
            self.yaw_target = (-flat.x).atan2(-flat.z);
            // And what does not stand upright points up and down along it.
            if !is_upright(self.kind) {
                let pitch = self.track_velocity.y.atan2(flat.length());
                self.lean = (ease_angle(self.lean.0, pitch, dt, TRACK_TURN_RATE), 0.0);
            }
        }
        if let Some((yaw, pitch, roll)) = self.spin.as_ref().and_then(|(track, _)| track.facing(now)) {
            let Some((_, gap)) = &mut self.spin else { return };
            // PROVISIONAL: a blended one closes the gap as a position does, by halves.
            *gap = ease_angle(if gap.is_nan() { self.yaw - yaw } else { *gap }, 0.0, dt, EASE_RATE);
            (self.yaw_target, self.yaw) = (yaw, yaw + *gap);
            if !is_upright(self.kind) {
                self.lean = (pitch, roll);
            }
            return;
        }
        self.yaw = ease_yaw(self.yaw, self.yaw_target, dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_protocol::wire::{
        RegisterUnitKind20, RegisterUnitRecordOnly, RegisterWorldUnit, UnitCommands, UnitDestroy, UnitItemVisuals,
    };

    #[test]
    fn what_is_nearest_comes_first() {
        let nearest = HashMap::from([(3u32, 40.0), (1, f32::INFINITY), (7, 2.5), (5, 40.0)]);
        assert_eq!(nearest_first(nearest), vec![7, 3, 5, 1]);
    }

    /// `Default_Emote_Cheer`, stood in, and one that is played once with an effect.
    fn emotes() -> Emotes {
        use openstar_tables::format::{Cell, ColType, Model, Tbl};
        let table = |name: &str, columns: &[&str], rows: &[&[u32]]| {
            let model = Model {
                name: name.into(),
                columns: columns.iter().map(|c| (c.to_string(), ColType::U32, 0)).collect(),
                record_size: columns.len() * 4,
                cells: rows.iter().flat_map(|r| r.iter().map(|&v| Cell::W(v))).collect(),
            };
            Tbl::parse(model.to_bytes()).unwrap()
        };
        let columns = [
            "ID", "NoArgAnim", "ArgAnim", "SelfAnim", "NotFoundAnim", "ChangesStandState", "StandState",
            "modelSequenceIdStandState", "visualEffectId",
        ];
        let rows: [&[u32]; 2] = [&[53, 1621, 1621, 1621, 1621, 1, 7, 1621, 0], &[9, 1631, 1632, 1633, 1634, 0, 7, 0, 77]];
        let transitions = ["ID", "emotesIdTo", "standStateFrom", "emotesIdFrom", "modelSequenceId"];
        Emotes::from_tbls(&table("Emotes", &columns, &rows), &table("EmoteSequenceTransition", &transitions, &[&[1, 53, 0, 0, 1697]])).unwrap()
    }

    #[test]
    fn a_creature_registered_in_an_emote_stands_in_it() {
        let mut e = Entities::with_tables(tables());
        let NetEvent::Message(m) = register(7, 21312, [0.0; 3]) else { unreachable!() };
        let AnyMessage::RegisterWorldUnit(mut r) = *m else { unreachable!() };
        r.entries_88 = [(openstar_lua::stat::POSTURE, POSTURE_EMOTE), (openstar_lua::stat::EMOTE, 53)]
            .map(|(stat, value_0)| {
                let value = openstar_protocol::wire::RegisterUnitEntries88Tag0 { value_0 };
                openstar_protocol::wire::RegisterUnitEntries88 { stat, body: RegisterUnitEntries88Body::Tag0(value) }
            })
            .into();
        e.on_message(&AnyMessage::RegisterWorldUnit(r));
        assert_eq!(e.placements()[0].sequences, [1621, 150]);
    }

    #[test]
    fn a_posture_stands_over_an_emote_that_waited_for_the_tables() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&register(7, 21312, [0.0; 3]));
        e.tables = None;
        let emote = UnitEmote { emote_id: 53, seed: 5, unit_id: 7, target_unit_id: 0, has_target: true, silent: true };
        e.on_message(&emote.into());
        e.on_message(&openstar_protocol::wire::UnitPostureStateUpdate { unit_id: 7, state_enum: 3, visual_or_emote_id: 0 }.into());
        let (tx, rx) = mpsc::channel();
        tx.send(tables()).unwrap();
        e.pending_tables = Some(rx);
        assert!(e.poll_tables());
        assert_eq!(e.placements()[0].sequences, [1118, 150]);
    }

    #[test]
    fn the_players_own_unit_plays_an_emote_sent_to_it() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&NetEvent::PlayerUnit(9));
        let emote = UnitEmote { emote_id: 9, seed: 5, unit_id: 9, target_unit_id: 0, has_target: false, silent: false };
        e.on_message(&emote.into());
        assert_eq!(e.take_emotes(), [EmoteCue::Once { unit: 9, sequence: 1631, effect: 77, seed: 5 }]);
    }

    /// The rows the rules' tests write out, and the ones the real server has its creatures do, against the game's table.
    /// Needs game data: `OPENSTAR_DATA_PATH=<Patch> cargo test -p openstar-client -- --ignored real_emote_rows`.
    #[test]
    #[ignore]
    fn real_emote_rows() {
        use openstar_lua::openstar_rules::emote::At;
        let fs = openstar_vfs::FileSystem::mount(std::env::var("OPENSTAR_DATA_PATH").expect("OPENSTAR_DATA_PATH")).unwrap();
        let table = |path| crate::units::table(&fs, path).expect(path);
        let emotes = Emotes::from_tbls(&table(crate::units::EMOTES), &table(EMOTE_TRANSITIONS)).unwrap();
        let row = |id| *emotes.get(id).unwrap_or_else(|| panic!("no emote {id}"));
        // What the creatures stand in: each plays nothing once, whomever it is made at.
        for (id, sequence) in [(35, 475), (43, 151), (50, 150), (53, 1621), (66, 475), (67, 816), (74, 1631), (75, 278),
            (138, 5436), (198, 5638), (199, 5690)]
        {
            let r = row(id);
            assert_eq!((r.posture, r.stand, r.sequence(At::Unknown)), (Some(POSTURE_EMOTE), sequence, 0), "emote {id}");
        }
        // Sigh is played once; no and stand put the unit on its feet, sit and sleep take it down and play nothing once.
        assert_eq!((row(1).posture, row(1).sequence(At::Nobody)), (None, 42));
        assert_eq!((row(3).posture, row(3).sequence(At::Nobody)), (Some(0), 1615));
        assert_eq!((row(15).posture, row(15).sequence(At::Nobody)), (Some(0), 0));
        assert_eq!((row(16).posture, row(16).stand, row(16).sequence(At::Nobody)), (Some(1), 1467, 0));
        assert_eq!((row(32).posture, row(32).stand), (Some(2), 625));
        assert_eq!((row(5).stand, row(5).visual_effect), (1840, 38973));
        // The six transitions: into the sitting emotes.
        for (to, via) in [(17, 1697), (18, 1699), (19, 1701), (20, 1627), (6, 1469), (5, 1469)] {
            assert_eq!(emotes.transition(0, 0, to), Some(via), "into {to}");
        }
    }

    #[test]
    fn the_players_emote_plays_as_it_is_asked_for() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&NetEvent::PlayerUnit(9));
        e.own_emote(&openstar_protocol::wire::Emote { emote_id: 9, seed: 5, ..Default::default() });
        assert_eq!(e.take_emotes(), [EmoteCue::Once { unit: 9, sequence: 1631, effect: 77, seed: 5 }]);
    }

    #[test]
    fn a_creature_stands_in_its_emote_until_its_posture_changes() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&register(7, 21312, [0.0; 3]));
        let emote = |emote_id, target_unit_id| UnitEmote {
            emote_id, seed: 5, unit_id: 7, target_unit_id, has_target: true, silent: true,
        };
        let stands = |e: &Entities| e.placements()[0].sequences.clone();
        // As the real server sends them, with no target and saying so; three seconds later it takes the posture back.
        e.on_message(&emote(53, 0).into());
        e.tick_at(10);
        assert_eq!((stands(&e), e.placements()[0].one_shot), (vec![1621, 150], Some((1697, false))));
        assert_eq!(e.take_emotes(), [EmoteCue::Stand { unit: 7, effect: 0 }]);
        e.on_message(&openstar_protocol::wire::UnitPostureStateUpdate { unit_id: 7, state_enum: 3, visual_or_emote_id: 0 }.into());
        e.tick_at(20);
        assert_eq!((stands(&e), e.placements()[0].one_shot), (vec![1118, 150], None));
        // One that changes nothing about how it stands.
        e.take_emotes();
        e.on_message(&emote(9, 7).into());
        assert_eq!(stands(&e), [1118, 150]);
        assert_eq!(e.take_emotes(), [EmoteCue::Once { unit: 7, sequence: 1633, effect: 77, seed: 5 }]);
    }

    fn tables() -> DisplayTables {
        // A skin item (no object model) and a sword.
        let items = vec![5205, 9100];
        let path = "Art\\Creature\\Dagun\\Dagun.m3".into();
        let textures = vec![(1, "Dagun_Blue.tex".to_string())];
        let display = DisplayModel { path, scale: 2.0, mesh_keys: vec![74], items, textures };
        DisplayTables {
            displays: HashMap::from([(21312, display)]),
            creature_scales: HashMap::from([(500, 1.5)]),
            humanoids: HashMap::from([(
                32799,
                HumanoidDisplay { race: 16, sex: 0, scale: 1.0, items: vec![5205, 5369, 3074] },
            )]),
            outfits: HashMap::from([(8991, vec![(3073, 40), (3075, 41)])]),
            // Skin, face, the display's own legs and the outfit's chest and boots.
            item_slots: HashMap::from([
                (5205, 24), (5369, 25), (3074, 2), (3073, 1), (3075, 5), (3080, 5), (9000, 20), (9100, 20),
            ]),
            land_speeds: HashMap::from([(21312, (3.0, 10.0))]),
            water_speeds: HashMap::from([(21312, (2.25, 7.5))]),
            // A pistol.
            item_types: HashMap::from([(9000, 0x2d)]),
            hit_radii: HashMap::from([(21312, 0.8)]),
            mount_scales: HashMap::from([(1, [0.85, 0.85]), (4, [0.7, 0.75])]),
            objects: HashSet::from([9000, 9100]),
            creature_groups: HashMap::from([(500, (1, 0)), (501, (2, 3))]),
            display_groups: HashMap::from([(1, Group(vec![(1, 21312)])), (2, Group(vec![(1, 32799)]))]),
            outfit_groups: HashMap::from([(3, Group(vec![(1, 8991)]))]),
            portraits: HashMap::from([(502, 32799)]),
            emotes: emotes(),
        }
    }

    #[test]
    fn an_actor_is_kept_back_turned_and_sent_along_a_path() {
        use openstar_lua::openstar_rules::spline::Node;
        let mut e = Entities::with_tables(tables());
        let id = cinematic::ACTOR_BITS | 5;
        let actor = cinematic::Actor { id, creature: 500, mode: 3, at: [1.0, 2.0, 3.0], ..Default::default() };
        assert!(e.place_actor(&actor, 35, &HashMap::new()));
        let shown = |e: &Entities| e.placements()[0].actor.unwrap();
        assert!(!shown(&e).shown);
        // With its display's textures.
        assert_eq!(e.models()[0].textures, [(1, "Dagun_Blue.tex".to_string())]);
        e.show_actor(id, true);
        e.attach_actor(id, Some((7, 23)));
        e.attach_actor(id, Some((7, 24)));
        assert_eq!(shown(&e), Actor { shown: true, attached: Some((7, 23)) });
        e.turn_actor(id, std::f32::consts::PI);
        assert!((e.placements()[0].world.z_axis.z / 3.0 - 1.0).abs() < 1e-4, "its model as it was made");

        let node = |x: f32, time| Node { position: [x, 0.0, 0.0], facing: [0.0, 0.0, 0.0, 1.0], time, ..Node::default() };
        let spline = Spline::new(0, vec![node(-1.0, 0.0), node(0.0, 0.0), node(10.0, 5.0), node(11.0, 0.0)]).unwrap();
        e.send_actor(id, Arc::new(spline), 0, 5.0, false);
        let began = e.units[&id].path.as_ref().unwrap().began;
        e.tick_at(began + 1000);
        let (at, yaw) = e.place(id).unwrap();
        assert!((at.x - 5.0).abs() < 1e-3 && (yaw + std::f32::consts::FRAC_PI_2).abs() < 1e-3);
        // One like the player waits for the player to be known, and a cinematic can have a model for them.
        let double = cinematic::Actor { id: id + 1, flags: cinematic::actor::PLAYER, ..Default::default() };
        assert!(!e.place_actor(&double, 35, &HashMap::new()));
        (e.player_look.race, e.player_look.sex) = (4, 1);
        e.player_look.track.set(0, Vec3::splat(9.0), false);
        assert!(e.place_actor(&double, 35, &HashMap::new()));
        e.tick_at(began + 2000);
        assert_eq!(e.place(id + 1).unwrap().0, Vec3::ZERO, "not where the player stands");
        assert!(e.place_actor(&double, 35, &HashMap::from([((35, 4, 1), "Rig.m3".to_string())])));
        assert!(e.models().iter().any(|j| j.path == "Rig.m3"));
    }

    #[test]
    fn a_mount_has_the_size_of_its_riders_race() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&register(7, 21312, [0.0; 3]));
        let sizes = |e: &Entities| (e.size(7).unwrap(), e.placements()[0].world.to_scale_rotation_translation().0.x);
        let near = |(size, drawn): (f32, f32), to: f32| (size - to).abs() < 1e-5 && (drawn - to).abs() < 1e-5;
        assert!(near(sizes(&e), 3.0));
        // The player, an Aurin woman.
        e.player = Some(1);
        (e.player_look.race, e.player_look.sex) = (4, 1);
        e.fit_vehicles(|unit| (unit == 7).then_some(1));
        assert!(near(sizes(&e), 2.25));
        assert!((e.reach(7).unwrap() - 0.8 * 2.25 * 2.25).abs() < 1e-5);
        // Nobody known rides it.
        e.fit_vehicles(|unit| (unit == 7).then_some(99));
        assert!(near(sizes(&e), 3.0));
    }

    #[test]
    fn the_reach_is_the_hit_radius_at_the_units_size_twice() {
        let t = tables();
        // 0.8 at 1.5 × 2.
        assert!((t.reach(500, 21312) - 0.8 * 9.0).abs() < 1e-5);
        // No display: the race's radius at the creature's size.
        assert!((t.reach(500, 1) - 1.2 * 1.5).abs() < 1e-5);
    }

    fn register(unit_id: u32, display: u32, at: [f32; 3]) -> NetEvent {
        let m = RegisterWorldUnit {
            unit_id,
            kind_body_08: RegisterUnitKindBody::Chest(RegisterUnitRecordOnly { creature_record_id: 500 }),
            entries_98: vec![set_position(at, false), set_rotation([0.5, 0.0, 0.0], false)],
            field_118: display,
            ..Default::default()
        };
        NetEvent::Message(Box::new(AnyMessage::RegisterWorldUnit(m)))
    }

    /// [`register`]'s message for a unit that stands for prop `guid` of the map, in `posture`.
    fn bound(unit_id: u32, guid: u64, posture: u32) -> NetEvent {
        let NetEvent::Message(mut m) = register(unit_id, 100, [1.0, 2.0, 3.0]) else { unreachable!() };
        let AnyMessage::RegisterWorldUnit(r) = &mut *m else { unreachable!() };
        r.kind_body_08 = RegisterUnitKindBody::Door(RegisterUnitRecordOnly { creature_record_id: 9 });
        r.variant_f0 = RegisterUnitVariantF0::Tag1(openstar_protocol::wire::RegisterUnitVariantF0Tag1 { value_0: guid, value_1: 0 });
        r.entries_88 = vec![openstar_protocol::wire::RegisterUnitEntries88 {
            stat: openstar_lua::stat::POSTURE,
            body: RegisterUnitEntries88Body::Tag0(openstar_protocol::wire::RegisterUnitEntries88Tag0 { value_0: posture }),
        }];
        NetEvent::Message(m)
    }

    /// A lifter that goes ten metres along +x in five seconds and back to the start, turned along +x by its nodes, and a
    /// unit on it.
    #[test]
    fn a_platform_goes_along_its_spline_and_takes_its_riders_along() {
        use openstar_lua::openstar_rules::spline::Node;
        use openstar_protocol::wire::{CommandPosition5, CommandRotation16, CommandU32};
        let mut e = Entities::with_tables(tables());
        // Looking along +x is a quarter turn to the right.
        let facing = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2).to_array();
        let node = |x: f32, time| Node { position: [x, 0.0, 0.0], facing, time, ..Node::default() };
        let spline = Spline::new(0, vec![node(-1.0, 0.0), node(0.0, 0.0), node(10.0, 5.0), node(11.0, 5.0)]).map(Arc::new);
        (e.paths.read, e.paths.found) = (Some(None), HashMap::from([(5717, spline)]));

        let NetEvent::Message(mut m) = register(7, 21312, [90.0; 3]) else { unreachable!() };
        let AnyMessage::RegisterWorldUnit(r) = &mut *m else { unreachable!() };
        r.kind_body_08 = RegisterUnitKindBody::Platform(RegisterUnitCreature { creature_record_id: 500, ..Default::default() });
        let own = F16::from_f32(-1.0).0;
        r.entries_98.extend([
            EntityCommandBody::SetRotation16(CommandRotation16 { unknown_0: 5717, unknown_4: own, unknown_c: 2, ..Default::default() }),
            EntityCommandBody::SetPosition5(CommandPosition5 { unknown_0: 5717, unknown_4: -1.0, unknown_14: 2, ..Default::default() }),
        ].map(|body| EntityCommand { body }));
        e.on_net_event(&NetEvent::Message(m));
        let NetEvent::Message(mut m) = register(8, 21312, [0.0, 0.0, 0.0]) else { unreachable!() };
        let AnyMessage::RegisterWorldUnit(r) = &mut *m else { unreachable!() };
        // Half a metre before the lifter's middle, which is three times its model's size.
        r.entries_98 = vec![
            EntityCommand { body: EntityCommandBody::SetPlatform(CommandU32 { value: 7 }) },
            set_position([0.0, 1.0, -0.5], false), set_rotation([0.25, 0.0, 0.0], false),
        ];
        e.on_net_event(&NetEvent::Message(m));

        let began = e.now_ms();
        for i in 0..=100 {
            e.tick_at(began + i * 20);
        }
        let (at, yaw) = e.place(7).unwrap();
        assert!((at.x - 4.0).abs() < 0.1 && at.y == 0.0, "{at}");
        assert!((yaw + std::f32::consts::FRAC_PI_2).abs() < 1e-3, "{yaw}");
        let frame = e.frame(7).unwrap();
        assert!((frame.velocity - Vec3::X * 2.0).length() < 0.01, "{:?}", frame.velocity);
        let (rider, faces) = e.place(8).unwrap();
        assert!((rider - at - Vec3::new(1.5, 3.0, 0.0)).length() < 1e-3, "{rider} on {at}");
        assert!((faces - yaw - 0.25).abs() < 1e-3, "{faces}");
        // It is solid, and the other is not.
        let solids: Vec<SolidUnit> = e.solids().collect();
        assert_eq!((solids.len(), solids[0].unit, solids[0].carries), (1, 7, true));
        assert_eq!(&*solids[0].key, model_key(21312));
        // A command that waited to be handled counts from when it came.
        let waited = std::time::Duration::from_millis(1500);
        e.on_net_event(&NetEvent::Arrived(Instant::now().checked_sub(waited).unwrap()));
        assert!((1500..1600).contains(&e.now_ms().wrapping_sub(e.came_at())));
        // Round again: put back at the start it has no speed of eight metres a frame.
        for i in 101..=300 {
            e.tick_at(began + i * 20);
            assert!(e.frame(7).unwrap().velocity.length() < 1000.0);
        }
        assert!((e.place(7).unwrap().0.x - 2.0).abs() < 0.1);
        // Off it, its place is the world's again.
        e.units.get_mut(&8).unwrap().apply(
            &[EntityCommand { body: EntityCommandBody::SetPlatform(CommandU32 { value: 0 }) }, set_position([5.0; 3], false)], began + 6000,
        );
        e.tick_at(began + 6016);
        assert_eq!(e.place(8).unwrap().0, Vec3::splat(5.0));
    }

    #[test]
    fn what_carries_the_player_is_on_the_frame_before_the_camera_follows() {
        let mut e = Entities::with_tables(tables());
        for unit in [7, 8] {
            e.on_net_event(&register(unit, 21312, [0.0; 3]));
        }
        let began = e.now_ms();
        e.tick_at(began);
        for unit in [7, 8] {
            e.units.get_mut(&unit).unwrap().track.set_path(began, vec![Vec3::ZERO, Vec3::X * 100.0], 30.0, 0, false);
        }
        e.advance_solids(began + 20, Some(7));
        let x = |e: &Entities, unit| e.place(unit).unwrap().0.x;
        assert!((x(&e, 7) - 0.6).abs() < 1e-3 && x(&e, 8) == 0.0, "{} {}", x(&e, 7), x(&e, 8));
        // The rest of the frame moves the other one, and that one no further.
        e.tick_at(began + 20);
        assert!((x(&e, 7) - 0.6).abs() < 1e-3 && (x(&e, 8) - 0.6).abs() < 1e-3);
    }

    #[test]
    fn a_unit_that_stands_for_a_prop_is_drawn_as_the_prop() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&bound(7, 55, 3));
        assert!(e.models().is_empty(), "it has no model of its own");
        e.bind_props(|_| None);
        assert!(e.placements().is_empty(), "nor is it drawn while the prop's tile is not there");
        let at = Mat4::from_translation(Vec3::new(9.0, 8.0, 7.0));
        let find = |guid| (guid == 55).then(|| BoundProp { key: prop_model_key("gate.m3", false).into(), world: at });
        e.bind_props(find);
        let p = &e.placements()[0];
        assert_eq!((p.unit, &*p.key, p.world, p.prop), (7, "display:prop:gate.m3", at, Some(55)));
        assert_eq!(p.sequences, [1118, 150]);
        assert_eq!(e.bound().collect::<Vec<_>>(), [(55, Some(true))]);
        // It opens.
        let open = openstar_protocol::wire::UnitPostureStateUpdate { unit_id: 7, state_enum: 4, visual_or_emote_id: 0 };
        e.on_net_event(&NetEvent::Message(Box::new(AnyMessage::UnitPostureStateUpdate(open))));
        e.tick_at(10);
        let p = &e.placements()[0];
        assert_eq!((p.one_shot, &p.sequences[..]), (Some((1109, false)), &[1120, 150][..]));
        assert_eq!(e.bound().collect::<Vec<_>>(), [(55, Some(false))]);
        e.tick_at(20);
        assert_eq!(e.placements()[0].one_shot, None);
        // The last to come has the prop, one with a cinematic's id before any other.
        e.on_net_event(&bound(0x4000_0001, 55, 3));
        e.on_net_event(&bound(8, 55, 3));
        e.bind_props(find);
        assert_eq!(e.placements().iter().map(|p| p.unit).collect::<Vec<_>>(), [0x4000_0001]);
        e.take_away(0x4000_0001);
        e.bind_props(find);
        assert_eq!(e.placements().iter().map(|p| p.unit).collect::<Vec<_>>(), [8]);
    }

    #[test]
    fn a_drop_flies_to_where_it_turns_over_the_ground() {
        let mut t = tables();
        t.displays.insert(LOOT_DISPLAY, DisplayModel { path: LOOT_CARRIER.into(), ..t.displays[&21312].clone() });
        let mut e = Entities::with_tables(t);
        let flight = Flight { from: Vec3::ZERO, to: Vec3::new(4.0, 1.0, 0.0), duration_ms: 800 };
        assert!(!e.place_loot(7, 99, (1.0, [0.5; 3]), 0.0, flight), "no such creature");
        assert!(e.place_loot(7, 500, (2.0, [0.5; 3]), 0.0, flight));
        assert_eq!(e.models().iter().map(|m| m.key.clone()).collect::<Vec<_>>(), [model_key(LOOT_DISPLAY), model_key(21312)]);
        // A message of its own for it changes nothing.
        e.on_net_event(&register(7, 21312, [50.0; 3]));
        let began = e.units[&7].flight.unwrap().1;
        e.tick_at(began.wrapping_add(5_000));
        let at = e.place(7).unwrap().0;
        assert!(at.distance(Vec3::new(4.0, 1.0, 0.0)) < 1e-4, "{at}");
        // The model that moves it, of its quality's size alone, settles, then turns it over the ground.
        let drawn = e.placements();
        assert_eq!((drawn.len(), &*drawn[0].key), (2, &*model_key(LOOT_DISPLAY)));
        assert!((drawn[0].world.y_axis.length() - 2.0).abs() < 1e-4);
        assert_eq!((drawn[0].one_shot, &drawn[0].sequences[..]), (Some((1113, false)), &[1122, 150][..]));
        assert_eq!((drawn[0].outline, drawn[0].hangs), (None, None));
        // Its creature's hangs in that.
        assert_eq!((&*drawn[1].key, drawn[1].hangs), (&*model_key(21312), Some((7, LOOT_POINT))));
        assert_eq!((drawn[1].outline, &drawn[1].sequences[..]), (Some([0.5; 3]), &[150][..]));
        e.take_away(7);
        assert!(e.place(7).is_none());
    }

    #[test]
    fn a_drop_the_server_made_flies_as_it_draws_it() {
        let mut e = Entities::with_tables(tables());
        let flight = Flight { from: Vec3::ONE, to: Vec3::ZERO, duration_ms: 800 };
        assert!(!e.send_loot(7, (1.0, [0.5; 3]), flight));
        e.on_net_event(&register(7, 21312, [1.0; 3]));
        assert!(e.send_loot(7, (1.0, [0.5; 3]), flight));
        let began = e.units[&7].flight.unwrap().1;
        e.tick_at(began.wrapping_add(800));
        assert_eq!(e.place(7).unwrap().0, Vec3::ZERO);
    }

    #[test]
    fn a_unit_told_to_face_the_player_keeps_turning_to_it_standing_still() {
        use openstar_protocol::wire::CommandRotationUnit;
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&NetEvent::PlayerUnit(99));
        e.on_net_event(&register(7, 21312, [0.0; 3]));
        let face = EntityCommand { body: EntityCommandBody::SetRotationUnit(CommandRotationUnit { unknown_0: 99, blend: false }) };
        e.on_net_event(&NetEvent::EntityCommand(UnitCommands { unit_id: 7, commands: vec![face], ..Default::default() }));
        // yaw 0 faces −z, turning left is positive: +x is a quarter turn right.
        e.set_player_position(Vec3::new(10.0, 0.0, 0.0));
        e.tick();
        assert!((e.units[&7].yaw_target + std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        // The player walks round behind it: the unit has not moved, and turns again.
        e.set_player_position(Vec3::new(0.0, 0.0, -10.0));
        e.tick();
        assert!(e.units[&7].yaw_target.abs() < 1e-5);
        // A plain rotation ends it.
        e.on_net_event(&NetEvent::EntityCommand(UnitCommands {
            unit_id: 7, commands: vec![set_rotation([1.0, 0.0, 0.0], false)], ..Default::default()
        }));
        e.set_player_position(Vec3::new(10.0, 0.0, 0.0));
        e.tick();
        assert!((e.units[&7].yaw_target - 1.0).abs() < 1e-5);
    }

    #[test]
    fn registered_units_are_placed_with_their_display() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&register(7, 21312, [1.0, 2.0, 3.0]));
        // No model for display 9: tracked, not drawn.
        e.on_net_event(&register(8, 9, [0.0; 3]));
        assert_eq!(e.len(), 2);
        let job = DisplayJob {
            key: "display:21312".into(),
            path: "Art\\Creature\\Dagun\\Dagun.m3".into(),
            mesh_keys: vec![74],
            textures: vec![(1, "Dagun_Blue.tex".to_string())],
        };
        assert_eq!(e.models(), [job]);
        let p = e.placements();
        assert_eq!(p.len(), 1);
        let (scale, rot, pos) = p[0].world.to_scale_rotation_translation();
        assert!((scale - Vec3::splat(3.0)).length() < 1e-5, "{scale}");
        assert!((pos - Vec3::new(1.0, 2.0, 3.0)).length() < 1e-5);
        assert!((rot.angle_between(Quat::from_rotation_y(0.5 + std::f32::consts::PI))) < 1e-4);

        let cmd = UnitCommands { unit_id: 7, commands: vec![set_position([5.0, 6.0, 7.0], true)], ..Default::default() };
        e.on_net_event(&NetEvent::EntityCommand(cmd));
        // The blended position is a key on the unit's track: it is reached by playing the track.
        e.tick_at(e.now_ms() + 5000);
        assert!((e.placements()[0].world.w_axis.truncate() - Vec3::new(5.0, 6.0, 7.0)).length() < 1e-4);

        let destroy = AnyMessage::UnitDestroy(UnitDestroy { unit_id: 7, ..Default::default() });
        e.on_net_event(&NetEvent::Message(Box::new(destroy)));
        assert!(e.placements().is_empty());
    }

    #[test]
    fn humanoids_are_dressed_in_the_clients_order() {
        let mut e = Entities::with_tables(tables());
        let m = RegisterWorldUnit {
            unit_id: 9,
            kind_body_08: RegisterUnitKindBody::Chest(RegisterUnitRecordOnly { creature_record_id: 500 }),
            entries_98: vec![set_position([1.0, 2.0, 3.0], false)],
            // The wire swaps the boots and empties the legs.
            entries_b8: vec![
                RegisterUnitEntriesB8 { value_0: 5, value_1: 3080, value_2: 7, value_3: 0x8000_0001 },
                RegisterUnitEntriesB8 { value_0: 2, value_1: 0, value_2: 0, value_3: 0 },
            ],
            field_118: 32799,
            field_11c: 8991,
            ..Default::default()
        };
        e.on_net_event(&NetEvent::Message(Box::new(AnyMessage::RegisterWorldUnit(m))));
        let figures = e.appearances();
        assert_eq!(figures.len(), 1);
        let (key, look) = &figures[0];
        assert_eq!((look.race, look.sex), (16, 0));
        let slots: Vec<(u16, u32, u32, u32)> = look.visuals.iter().map(|v| (v.slot, v.display, v.color_set, v.dye)).collect();
        assert_eq!(slots, [(1, 3073, 40, 0), (5, 3080, 7, 0x8000_0001), (24, 5205, 0, 0), (25, 5369, 0, 0)]);
        let p = e.placements();
        assert_eq!(p.len(), 1);
        assert_eq!(&p[0].key, key);
        assert!((p[0].world.to_scale_rotation_translation().0 - Vec3::splat(1.5)).length() < 1e-5);
    }

    #[test]
    fn creatures_hold_the_object_models_layered_on_their_display() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&register(7, 21312, [0.0; 3]));
        // The display's sword; its skin item has no object model.
        let sets = e.held_sets();
        assert_eq!(sets.len(), 1);
        let (key, model, visuals) = &sets[0];
        assert_eq!(model, "display:21312");
        assert_eq!(visuals.iter().map(|v| (v.slot, v.display)).collect::<Vec<_>>(), [(20, 9100)]);
        assert_eq!(e.placements()[0].held.as_ref(), Some(key));
        // The wire's pistol takes the slot over, and a display 0 empties it.
        let arm = |display| {
            let visuals = vec![RegisterUnitEntriesB8 { value_0: 20, value_1: display, value_2: 0, value_3: 0 }];
            NetEvent::Message(Box::new(AnyMessage::UnitItemVisuals(UnitItemVisuals { unit_id: 7, visuals })))
        };
        e.on_net_event(&arm(9000));
        let sets = e.held_sets();
        assert_eq!(sets[0].2.iter().map(|v| v.display).collect::<Vec<_>>(), [9000]);
        assert_ne!(&sets[0].0, key);
        e.on_net_event(&arm(0));
        assert!(e.held_sets().is_empty());
        assert_eq!(e.placements()[0].held, None);
    }

    #[test]
    fn a_unit_is_drawn_in_its_new_gear_and_model_at_once() {
        use openstar_protocol::wire::UnitModelUpdate;
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&register(7, 32799, [0.0; 3]));
        let look = |e: &Entities| (e.placements()[0].key.clone(), e.worn(7, [2, 20]), e.weapon_class(7));
        let (before, worn, class) = look(&e);
        assert_eq!((worn, class), ([3074, 0], 0));
        let visuals = vec![RegisterUnitEntriesB8 { value_0: 20, value_1: 9000, value_2: 0, value_3: 0 }];
        e.on_net_event(&NetEvent::Message(Box::new(AnyMessage::UnitItemVisuals(UnitItemVisuals { unit_id: 7, visuals }))));
        let (armed, worn, class) = look(&e);
        assert_eq!((worn, class), ([3074, 9000], 5));
        assert_ne!(armed, before);
        let creature = UnitModelUpdate { unit_id: 7, display_info_id: 21312, ..Default::default() };
        e.on_net_event(&NetEvent::Message(Box::new(AnyMessage::UnitModelUpdate(creature))));
        assert_eq!(&*look(&e).0, "display:21312");
    }

    #[test]
    fn players_take_their_race_from_the_register_body() {
        let mut e = Entities::with_tables(tables());
        let body = RegisterUnitKind20 { race: 4, sex: 1, ..Default::default() };
        let m = RegisterWorldUnit {
            unit_id: 10,
            kind_body_08: RegisterUnitKindBody::PlayerCandidate(body),
            entries_98: vec![set_position([0.0; 3], false)],
            entries_b8: vec![RegisterUnitEntriesB8 { value_0: 25, value_1: 5369, value_2: 0, value_3: 0 }],
            ..Default::default()
        };
        e.on_net_event(&NetEvent::Message(Box::new(AnyMessage::RegisterWorldUnit(m))));
        let figures = e.appearances();
        assert_eq!(figures.len(), 1);
        assert_eq!((figures[0].1.race, figures[0].1.sex), (4, 1));
        assert_eq!(figures[0].1.visuals.len(), 1);
    }

    #[test]
    fn a_players_face_differs_until_it_takes_another_shape() {
        let mut e = Entities::with_tables(tables());
        let bones = [0.5f32, 0.0, -0.25];
        let body = RegisterUnitKind20 { race: 4, sex: 1, words_68: bones.map(f32::to_bits).to_vec(), ..Default::default() };
        let m = RegisterWorldUnit {
            unit_id: 10,
            kind_body_08: RegisterUnitKindBody::PlayerCandidate(body),
            entries_98: vec![set_position([0.0; 3], false)],
            ..Default::default()
        };
        let send = |e: &mut Entities, m: AnyMessage| e.on_net_event(&NetEvent::Message(Box::new(m)));
        send(&mut e, AnyMessage::RegisterWorldUnit(m));
        assert_eq!(e.appearances()[0].1.bones, FaceBones::wire(&bones));
        let list = openstar_protocol::wire::UnitIdListUpdate { unit_id: 10, bones: vec![0.75] };
        send(&mut e, AnyMessage::UnitIdListUpdate(list));
        assert_eq!(e.appearances()[0].1.bones, FaceBones::wire(&[0.75]));
        let morph = openstar_protocol::wire::UnitModelUpdate { unit_id: 10, race_id: 3, is_morphed: true, ..Default::default() };
        send(&mut e, AnyMessage::UnitModelUpdate(morph));
        assert_eq!(e.appearances()[0].1.bones, FaceBones::default());
    }

    #[test]
    fn a_unit_walks_between_its_positions() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&register(7, 21312, [0.0; 3]));
        let start = e.now_ms();
        e.tick_at(start);
        // A key 1 m on, half a second ahead of now (a SetTime the clock maps there).
        let now = e.now_ms();
        e.units.get_mut(&7).unwrap().track.set(now + 500, Vec3::new(1.0, 0.0, 0.0), true);
        let mut last = 0.0;
        for i in 1..=40 {
            e.tick_at(now + i * 16);
            let x = e.placements()[0].world.w_axis.x;
            assert!(x >= last - 1e-5 && x - last < 0.1, "frame {i}: {last} -> {x}");
            last = x;
        }
        assert!((0.9..=1.0001).contains(&last), "{last}");
    }

    #[test]
    fn a_unit_plays_the_gear_its_state_and_move_pick() {
        use openstar_protocol::wire::{CommandHalfVector, CommandU32, HalfVector3, F16};
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&register(7, 21312, [0.0; 3]));
        assert_eq!(e.placements()[0].sequences, [150]);
        // Facing yaw 0.5; a move at 8 m/s straight ahead, then 3 m/s back, then to its left.
        let (sy, cy) = 0.5f32.sin_cos();
        let send = |e: &mut Entities, state: u32, m: Vec3, one_shot: Option<(u16, bool)>| {
            let half = HalfVector3 { x: F16::from_f32(m.x), y: F16::from_f32(m.y), z: F16::from_f32(m.z) };
            let commands = vec![
                EntityCommand { body: EntityCommandBody::SetState(CommandU32 { value: state }) },
                EntityCommand { body: EntityCommandBody::SetMove(CommandHalfVector { value: half, blend: true }) },
            ];
            e.on_net_event(&NetEvent::EntityCommand(UnitCommands { unit_id: 7, commands, ..Default::default() }));
            e.tick();
            let p = &e.placements()[0];
            assert_eq!(p.one_shot, one_shot);
            p.sequences.clone()
        };
        let ahead = Vec3::new(-sy, 0.0, -cy);
        let right = Vec3::new(cy, 0.0, -sy);
        // Moving off from standing plays the run's start, a jump its start and the landing its land.
        assert_eq!(send(&mut e, 0x102, ahead * 8.0, Some((1589, false))), [152]);
        assert_eq!(send(&mut e, 0x102, ahead * 3.0, None), [153]);
        assert_eq!(send(&mut e, 0x102, ahead * -3.0, None), [154, 153]);
        // Sideways, sheathed: no strafe, the body turns and it runs. Ready to fight, it strafes.
        assert_eq!(send(&mut e, 0x102, right * -8.0, None), [152]);
        e.set_stance(|_| Stance { ready: true, ..Default::default() });
        assert_eq!(send(&mut e, 0x102, right * -8.0, None), [7544, 152]);
        // A dash to the left turns the body and does not strafe, whatever its speed; one back keeps it.
        let yaw = |e: &Entities| e.units[&7].body.offset;
        assert_eq!(send(&mut e, 0x1102, right * -18.0, None), [7423, 150]);
        assert_eq!(send(&mut e, 0x102, right * -8.0, Some((7426, false))), [7544, 152]);
        assert_eq!(send(&mut e, 0x2102, ahead * -18.0, None), [7427, 150]);
        assert!(yaw(&e).abs() < std::f32::consts::FRAC_PI_2);
        assert_eq!(send(&mut e, 0x102, ahead * 8.0, None), [152]);
        assert_eq!(send(&mut e, 0x146, ahead * 8.0, Some((166, false))), [167, 150]);
        assert_eq!(send(&mut e, 0x946, ahead * 8.0, Some((5472, true))), [167, 150]);
        assert_eq!(send(&mut e, 0x101, Vec3::ZERO, Some((159, false))), [150]);
    }

    #[test]
    fn a_unit_held_by_crowd_control_stands_whatever_its_speed() {
        let mut e = Entity { state: Some(0x102), moving_to: Vec3::new(0.0, 0.0, -8.0), ..Default::default() };
        let mut step = |state: u32, no_move: bool| {
            (e.state, e.no_move) = (Some(state), no_move);
            let motion = e.motion(locomotion::PLAYER_LAND_SPEEDS, 0.0, 0.1);
            e.set_motion(motion, None);
            (e.motion.sequences()[0], e.one_shot, e.stopped)
        };
        assert_eq!(step(0x102, false), (152, Some((1589, false)), false));
        assert_eq!(step(0x102, true), (150, None, false));
        // In the air it keeps the jump, and comes down with no landing.
        assert_eq!(step(0x142, true).0, 167);
        assert_eq!(step(0x102, true), (150, None, false));
        assert_eq!(step(0x102, false).0, 152);
    }

    #[test]
    fn a_standing_units_body_stays_as_its_facing_turns() {
        use openstar_protocol::wire::CommandVector;
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&register(7, 21312, [0.0; 3]));
        e.set_stance(|_| Stance { shuffles: Some([0.5; 2]), ..Default::default() });
        let now = e.now_ms();
        e.tick_at(now);
        let before = e.placements()[0].world;
        // Told to face 0.8 rad further left, it turns there; its body does not, and its chest looks left.
        let body = EntityCommandBody::SetRotation(CommandVector { x: e.units[&7].yaw + 0.8, blend: true, ..Default::default() });
        let commands = vec![EntityCommand { body }];
        e.on_net_event(&NetEvent::EntityCommand(UnitCommands { unit_id: 7, commands, ..Default::default() }));
        for i in 1..=100 {
            e.tick_at(now + i * 16);
        }
        let p = &e.placements()[0];
        assert!(p.world.abs_diff_eq(before, 1e-3) && (p.turn.twist + 0.8).abs() < 1e-2, "{:?}", p.turn);
        // One whose model has no shuffles turns whole.
        e.set_stance(|_| Stance::default());
        for i in 101..=200 {
            e.tick_at(now + i * 16);
        }
        let p = &e.placements()[0];
        assert!(!p.world.abs_diff_eq(before, 0.1) && p.turn.twist.abs() < 1e-3, "{:?}", p.turn);
    }

    #[test]
    fn a_unit_lies_in_the_death_it_began_with() {
        use openstar_protocol::wire::{
            CommandU32, RegisterUnitCreature, RegisterUnitEntries88, RegisterUnitEntries88Body, RegisterUnitEntries88Tag0,
            UnitDeathState, UnitHealth,
        };
        let units = Units::new(openstar_lua::openstar_rules::Formulas::from_rows([]));
        let mut e = Entities::with_tables(tables());
        let mut send = |m: AnyMessage| {
            let ev = NetEvent::Message(Box::new(m));
            e.on_net_event(&ev);
            let NetEvent::Message(m) = &ev else { unreachable!() };
            units.apply(m);
            e.follow_deaths(m, &units);
            e.placements().iter().find(|p| p.unit == 7).map(|p| p.death)
        };
        let spawn = |health: u32| {
            AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
                unit_id: 7,
                kind_body_08: RegisterUnitKindBody::NonPlayer(RegisterUnitCreature { creature_record_id: 500, ..Default::default() }),
                entries_88: vec![RegisterUnitEntries88 {
                    stat: 0,
                    body: RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0: health }),
                }],
                entries_98: vec![
                    set_position([0.0; 3], false),
                    EntityCommand { body: EntityCommandBody::SetMode(CommandU32 { value: 2 }) },
                ],
                field_118: 21312,
                ..Default::default()
            })
        };
        let health = |health, dead_at_zero| AnyMessage::UnitHealth(UnitHealth { unit_id: 7, health, dead_at_zero });
        assert_eq!(send(spawn(100)), Some(None));
        assert_eq!(send(health(0, false)), Some(None));
        // Hovering, it falls out of the air.
        assert_eq!(send(health(0, true)), Some(Some(621)));
        let revived = UnitDeathState { unit_id: 7, dead: false, ..Default::default() };
        assert_eq!(send(AnyMessage::UnitDeathState(revived)), Some(None));
        // Registered with no health it is a corpse.
        assert_eq!(send(spawn(0)), Some(Some(621)));
    }

    #[test]
    fn a_costume_window_shows_the_players_gear_with_its_own_items_over_it() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&NetEvent::PlayerUnit(7));
        e.on_net_event(&register(7, 0, [0.0; 3]));
        e.player_look.race = 16;
        let wear = |value_0, value_1, value_2, value_3| RegisterUnitEntriesB8 { value_0, value_1, value_2, value_3 };
        let visuals = vec![wear(24, 5205, 0, 0), wear(1, 3073, 40, 9), wear(20, 9000, 0, 0)];
        e.on_net_event(&NetEvent::Message(Box::new(AnyMessage::UnitItemVisuals(UnitItemVisuals { unit_id: 7, visuals }))));
        let look = |items: &[(u16, Option<CostumeItem>)]| {
            let costume = CostumeLook { source: CostumeSource::Unit(7), pick: 0, items: items.iter().copied().collect(), ..Default::default() };
            match e.look(&costume) {
                Some(Look::Figure(a)) => {
                    assert_eq!((a.race, a.sex), (16, 0));
                    a.visuals.iter().map(|v| (v.slot, v.display, v.color_set, v.dye)).collect::<Vec<_>>()
                }
                other => panic!("{other:?}"),
            }
        };
        assert_eq!(look(&[]), [(1, 3073, 40, 9), (20, 9000, 0, 0), (24, 5205, 0, 0)]);
        // The window's own item in its own colours, also over the same one, and a slot emptied.
        assert!(look(&[(5, Some(CostumeItem { display: 3080, color_set: 0, dye: 3 }))]).contains(&(5, 3080, 0, 3)));
        assert!(look(&[(1, Some(CostumeItem { display: 3073, color_set: 41, dye: 0 }))]).contains(&(1, 3073, 41, 0)));
        assert!(!look(&[(20, None)]).iter().any(|v| v.0 == 20 && v.1 != 0));
        // Customized in the window, the player is another there: of that race and sex, with that face.
        let mut data = openstar_lua::openstar_ui::CostumeData::default();
        data.show(CostumeSource::Unit(7));
        data.customize((1, 1), vec![(3, 0.5f32.to_bits())], [(24, 1424), (25, 0)]);
        let Some(Look::Figure(a)) = e.look(&data.look) else { panic!("a figure") };
        assert_eq!((a.race, a.sex, &a.bones), (1, 1, &FaceBones::sliders(&[(3, 0.5)])));
        assert!(a.visuals.iter().any(|v| (v.slot, v.display) == (24, 1424)) && a.visuals.iter().any(|v| v.slot == 1));
    }

    #[test]
    fn a_group_draws_by_weight() {
        let mut g = Group::default();
        assert_eq!(g.draw(0), None);
        for (weight, value) in [(1, 10), (0, 20), (3, 30)] {
            g.push(weight, value);
        }
        assert_eq!([0, 1, 2, 3, 4].map(|n| g.draw(n)), [Some(10), Some(30), Some(30), Some(30), Some(10)]);
        assert_eq!(Group(vec![(0, 5)]).draw(9), Some(5));
    }

    #[test]
    fn a_costume_window_shows_a_creature_by_its_id() {
        let mut e = Entities::with_tables(tables());
        let look = |e: &Entities, source| e.look(&CostumeLook { source, ..CostumeLook::default() });
        let Some(Look::Creature { path, mesh_keys, textures, visuals }) = look(&e, CostumeSource::Creature(500)) else {
            panic!("a model")
        };
        assert_eq!((path.as_str(), mesh_keys), ("Art\\Creature\\Dagun\\Dagun.m3", vec![74]));
        assert_eq!(textures, [(1, "Dagun_Blue.tex".to_string())]);
        assert_eq!(visuals.iter().map(|v| (v.slot, v.display)).collect::<Vec<_>>(), [(20, 9100)]);
        // A humanoid is a figure in its display's and outfit's items.
        let Some(Look::Figure(a)) = look(&e, CostumeSource::Creature(501)) else { panic!("a figure") };
        assert_eq!(a.race, 16);
        assert!(a.visuals.iter().any(|v| (v.slot, v.display) == (1, 3073)));
        assert_eq!(look(&e, CostumeSource::Creature(777)), None);
        assert_eq!(look(&e, CostumeSource::Unit(8)), None);
        assert_eq!(look(&e, CostumeSource::None), None);
        // A unit whose creature has a portrait costume shows that.
        e.on_net_event(&register(8, 21312, [0.0; 3]));
        assert!(matches!(look(&e, CostumeSource::Unit(8)), Some(Look::Creature { .. })));
        e.units.get_mut(&8).unwrap().creature_id = 502;
        assert!(matches!(look(&e, CostumeSource::Unit(8)), Some(Look::Figure(_))));
    }

    #[test]
    fn a_creature_placed_without_a_server_is_drawn_as_a_units() {
        let mut e = Entities::with_tables(tables());
        assert!(e.place_creature(8, 777, Vec3::ZERO, 0.0).is_none());
        assert!(e.place_creature(8, 500, Vec3::new(1.0, 2.0, 3.0), 0.5).is_some());
        let placed = e.placements();
        assert_eq!((placed.len(), placed[0].unit, &*placed[0].key), (1, 8, "display:21312"));
        assert_eq!(placed[0].world.w_axis.truncate(), Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(e.poll_models()[0].mesh_keys, [74]);
        assert!(e.poll_models().is_empty(), "handed out once");
    }

    #[test]
    fn the_player_is_not_drawn_here() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&NetEvent::PlayerUnit(7));
        e.on_net_event(&register(7, 21312, [0.0; 3]));
        assert!(e.placements().is_empty());
        // Its weapon is still followed, whether its unit is named before or after it is registered.
        assert_eq!(e.weapon_class(7), 0);
        let arm = |unit_id, display| {
            let visuals = vec![RegisterUnitEntriesB8 { value_0: 20, value_1: display, value_2: 0, value_3: 0 }];
            NetEvent::Message(Box::new(AnyMessage::UnitItemVisuals(UnitItemVisuals { unit_id, visuals })))
        };
        e.on_net_event(&arm(7, 9000));
        assert_eq!(e.weapon_class(7), 5);
        e.on_net_event(&register(8, 21312, [0.0; 3]));
        e.on_net_event(&arm(8, 9000));
        assert_eq!(e.weapon_class(8), 5);
        e.on_net_event(&NetEvent::PlayerUnit(8));
        assert_eq!(e.weapon_class(8), 5);
    }
}
