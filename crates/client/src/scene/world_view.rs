//! The world the player is in, as [`Scene`] draws it: the terrain tiles and
//! props [`crate::world::Streamer`] delivers, and the skies over them
//! (`scene/skies.rs`). While a world is shown the PreGame backdrops are not drawn.
//!
//! Terrain blends each cell's four `WorldLayer` textures by the cell's blend
//! map and tints them by its colour map (`scene.wgsl` terrain path,
//! docs/WORLD_LOADING.md).

use std::borrow::Cow;
use std::collections::HashSet;

use glam::Vec4Swizzles;

use super::*;
use openstar_lua::openstar_rules::spell_visual::BonePriorities;
use openstar_vfs::sky::blend::blend;
use openstar_vfs::sky::clouds::{CloudLight, RAMP_COLOURS};
use openstar_vfs::sky::fog::{Gradient, SkyFog};
use crate::costume::Piece;
use crate::lights::{ModelLights, PosedLights};
use crate::rooms::{Numbers, Rooms, SectorFile};
use openstar_lua::openstar_rules::cinematic::pass;
use crate::shadow::{ShadowFit, ShadowSettings};
use super::skies::{CloudBlock, Skies};
use crate::structure::{self, Building, BuildingRef};
use crate::world::{LoadedBuilding, LoadedModel, LoadedTile, TileId, WorldDef};

#[path = "evict.rs"]
pub(super) mod evict;

/// Near plane in the world. **PROVISIONAL**: not traced.
pub(crate) const WORLD_NEAR: f32 = 0.25;
// The far plane in the world is past the far land's end (`lod.farFogDistance`, `WorldView::far`). **PROVISIONAL**:
// the client's own is not traced.

/// Item matrices set 3 holds in the world (terrain tiles, props, sky models).
/// Items past it are drawn with an identity matrix's lighting.
const WORLD_ITEM_CAPACITY: usize = 16384;
/// The size of the pool of set 3 alone, which has more samplers than the other sets the pools are laid out for.
const LIGHTING_POOL_SETS: u32 = 4;

/// Terrain's vertex colour: neutral (the shader doubles RGB, so 128 is 1.0).
const TERRAIN_COLOUR: [u8; 4] = [128, 128, 128, 255];

/// Where a unit at `position` that faces `yaw` is, turned about its own side by the first of `lean`, its head back for a
/// positive one, round the point the second is above its feet (`FUN_1405b5070`, `0x1405b7612` on).
pub fn leaning(position: Vec3, yaw: f32, (by, about): (f32, f32)) -> Mat4 {
    let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(by);
    Mat4::from_rotation_translation(turn, position + Vec3::Y * about) * Mat4::from_translation(Vec3::NEG_Y * about)
}

/// A terrain mesh's vertices as its vertex buffer holds them, built on the streamer's thread ([`terrain_vertices`]).
pub struct TerrainVertices(pub(super) Vec<GpuVertex>);

/// Lay out `terrain`'s vertices for the scene's vertex buffer.
pub fn terrain_vertices(terrain: &world::TerrainMesh) -> TerrainVertices {
    TerrainVertices(
        terrain
            .vertices
            .iter()
            .map(|v| GpuVertex {
                position: v.position,
                normal: v.normal,
                uv: v.uv,
                bone_indices: [0; 4],
                bone_weights: [1.0, 0.0, 0.0, 0.0],
                colour: TERRAIN_COLOUR,
                blend_weights: [255; 4],
                // World X/Z: the layers tile by world distance.
                uv1: [v.position[0], v.position[2]],
                tangent: [0.0; 3],
                bitangent: [0.0; 3],
            })
            .collect(),
    )
}

/// The world's GPU state.
pub(super) struct WorldView {
    pub(super) def: WorldDef,
    /// The pool of the sky's lighting set. The meshes have their own.
    pool: vk::DescriptorPool,
    /// `lod.viewDistance`: nothing further from the point the camera looks at is drawn but the far land.
    pub(super) view_distance: f32,
    /// `lod.farFogDistance`: where that ends.
    pub(super) far_distance: f32,
    /// Where the camera looks at.
    pub(super) focus: Vec3,
    /// The land past the view distance, by tile (`scene/fog.rs`).
    pub(super) far_land: HashMap<TileId, super::fog::FarLand>,
    /// The skies' fog at the time of day ([`WorldView::relight`]).
    fog: SkyFog,
    /// The bands of the skies' dome then.
    gradient: Gradient,
    /// The skies' colour correction, `None` if none of them has one, and the skies it was made of with their shares.
    color_lut: Option<Arc<ColorLut>>,
    lut_parts: Vec<(u32, f32)>,
    /// `OPENSTAR_NO_FOG`: drawn without it, nor the far land, to compare captures.
    no_fog: bool,
    /// The air's fog does not reach the eye then (`scene/water_pass.rs`).
    pub(super) eye_under_water: bool,
    pub(super) shadows: ShadowSettings,
    terrain: HashMap<TileId, Mesh>,
    /// Each terrain tile's world-space bounding sphere, for culling.
    terrain_bounds: HashMap<TileId, (Vec3, f32)>,
    /// Ground layer textures by `WorldLayer` id, kept for the world's life.
    ground: HashMap<u32, GroundTexture>,
    /// Uploaded prop models by `.area` path (`None`: missing or failed).
    models: HashMap<Arc<str>, Option<usize>>,
    /// Each uploaded model's triangles, by the same key, for picking units.
    model_shapes: HashMap<String, std::sync::Arc<PickShape>>,
    meshes: Vec<PropMesh>,
    /// The textures of `meshes`, each uploaded once and kept, like them, for the world's life.
    textures: RefCell<TextureCache>,
    /// Placed props by their map-wide unique id.
    props: HashMap<u32, WorldProp>,
    /// The ids of the props and buildings that are near enough to be there, all of them while `None`.
    near: Option<Arc<HashSet<u32>>>,
    /// Placed buildings, likewise, and what each kind of them is made of, by [`BuildingRef::key`].
    placed_buildings: HashMap<u32, WorldBuilding>,
    buildings: HashMap<String, Arc<Building>>,
    /// The placement each skinned mesh's billboard bones face from (see
    /// [`WorldView::update`]); `None` after props or models change.
    placements: Option<HashMap<usize, Mat4>>,
    /// What is placed: made with `placements`, so that a frame does not look each prop's model up by its path.
    places: Places,
    /// The models that carry lights, and each one's place there by its key in `models`. A model that is nothing but
    /// lights has no mesh.
    lamps: Vec<Lamp>,
    lamp_of: HashMap<Arc<str>, usize>,
    /// The sectors read, by the key of their models.
    sectors: HashMap<String, SectorFile>,
    /// The light of the rooms' skies at a time of day, by sky ([`WorldView::room_light`]).
    room_lights: RefCell<HashMap<u32, (u32, ModelLighting)>>,
    /// The lights of the spell effects playing.
    effect_lights: Vec<LightBlock>,
    pub(super) skies: Skies,
    /// The time of day the skies were last sampled at, in seconds from midnight ([`Scene::world_set_time_of_day`]).
    pub(super) sky_time: u32,
    /// How the clouds are lit then.
    pub(super) cloud_light: CloudLight,
    pub(super) light: ModelLighting,
    lighting: Mutex<SceneLighting>,
    pub(super) camera: CameraPose,
    /// Where the player's character stands: its model-to-world transform.
    player: Option<Mat4>,
    /// Left out of the picture: the camera is at its eyes.
    player_hidden: bool,
    /// The passes a cinematic has turned off ([`pass`]).
    pub(super) passes_off: u32,
    /// The unit it hangs from and the `ModelAttachment` it hangs at ([`Scene::hang_world_player`]).
    player_hangs: Option<(u32, u16)>,
    /// The colour added to the player's figure ([`crate::highlight`]).
    player_added: Vec3,
    /// The colour it is multiplied by ([`UnitDraw::tint`]).
    player_tint: Vec3,
    /// How see-through it is, 1 for not ([`crate::stealth`]).
    player_opacity: f32,
    /// The other units drawn ([`crate::entities`]), replaced every tick.
    units: Vec<UnitDraw>,
    /// The guids of the map's props that units stand for and are drawn as, which the map itself then does not draw.
    bound: HashSet<u64>,
    /// The humanoid units' costumed figures by appearance key: every unit with
    /// the same appearance shares one figure's meshes.
    characters: HashMap<Arc<str>, Character>,
    /// The figures asked for again with other atlases, how high the picture is, in pixels, and whether the device's memory
    /// is short enough for far figures to have small ones.
    remaking: HashSet<Arc<str>>,
    height: f32,
    tight: bool,
    /// What animates the creature models, by the same key as `models`: each unit plays its own sequences.
    creatures: HashMap<Arc<str>, Animator>,
    /// The render states and glow colours of the creature models that have any, by the same key: each unit's are at the
    /// time of its own sequences.
    creature_states: HashMap<Arc<str>, crate::particles::MeshStates>,
    /// The props' models' render states, by their index in `meshes`, with the sequence they play, and what the states make of the submeshes this frame, nothing where that is what the materials say.
    prop_states: HashMap<usize, PropStates>,
    /// The cameras inside the creature models that have any, by the same key.
    cameras: HashMap<Arc<str>, Vec<openstar_vfs::m3::Camera>>,
    /// The item models the creature units hold, by held key ([`crate::entities::held_key`]): every unit of a
    /// display holding the same items shares one set's meshes.
    held: HashMap<Arc<str>, HeldSet>,
    /// Each unit's own pose of its figure or creature model, by unit id.
    poses: HashMap<u32, UnitPose>,
    /// The scene time of the last update, and the (unit, model event)s the units' sequences came to since.
    updated_ms: f32,
    /// The last frame's aspect ratio, for [`update`](Self::update) to tell which units are in view.
    aspect: std::cell::Cell<f32>,
    /// The models (by index in `meshes`) the last frame drew, and how many times each was posed, up to
    /// [`FIRST_POSES`]: a model no frame draws is not animated.
    model_seen: std::cell::RefCell<Vec<bool>>,
    model_posed: Vec<u8>,
    events: Vec<(u32, ModelCue)>,
    /// Poses of units gone, freed once no frame in flight can still read them: frames left, pose.
    retired: Vec<(usize, UnitPose)>,
    /// The spell effect models' own meshes, by model path: their index in `meshes` (`None`: failed).
    effect_models: HashMap<Arc<str>, Option<usize>>,
    /// Each playing effect's pose of its model's mesh, by play id ([`EffectMeshDraw::id`]).
    effect_poses: HashMap<u64, EffectPose>,
    /// Poses of effects gone, freed once no frame in flight can still read them: frames left, pose.
    retired_effects: Vec<(usize, EffectPose)>,
    /// Terrain and sky meshes replaced or gone, freed once no frame in flight can still draw them: frames left,
    /// mesh. Counted down by [`WorldView::free_retired_meshes`] each frame, so dropping a tile or changing the sky
    /// never waits for the GPU.
    pub(super) retired_meshes: Vec<(usize, Mesh)>,
    /// Ground textures gone, likewise.
    retired_images: Vec<(usize, GpuImage)>,
    /// The ground layers each loaded tile is drawn with.
    tile_layers: HashMap<TileId, Vec<u32>>,
    /// When what the world keeps was last in use, and what it is still to say it let go of (`scene/evict.rs`).
    keeping: evict::Keeping,
    /// The models, figures and held sets made without some of what they need for want of memory, or not at all.
    missed: Vec<Arc<str>>,
    /// `ModelSequenceTransition.tbl`, for the units' moves between sequences.
    transitions: HashMap<(u16, u16), u16>,
    /// `ModelBonePriority.tbl`, once read.
    bones: Option<BonePriorities>,
}

/// A model's triangles in bind pose, for the cursor's ray (`play::WorldSession::unit_under_cursor`).
pub struct PickShape {
    pub min: Vec3,
    pub max: Vec3,
    positions: Vec<Vec3>,
    indices: Vec<u32>,
}

impl PickShape {
    fn new(model: &Model) -> PickShape {
        let positions: Vec<Vec3> = model.vertices.iter().map(|v| Vec3::from_array(v.position)).collect();
        let min = positions.iter().copied().reduce(Vec3::min).unwrap_or(Vec3::ZERO);
        let max = positions.iter().copied().reduce(Vec3::max).unwrap_or(Vec3::ZERO);
        PickShape { min, max, positions, indices: model.indices.clone() }
    }

    /// The nearest `t` at which `o + d·t` (t in 0..=1) crosses a triangle.
    pub fn hit(&self, o: Vec3, d: Vec3) -> Option<f32> {
        // The vertex box first (slab test).
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for k in 0..3 {
            if d[k].abs() < 1e-9 {
                if o[k] < self.min[k] || o[k] > self.max[k] {
                    return None;
                }
                continue;
            }
            let (a, b) = ((self.min[k] - o[k]) / d[k], (self.max[k] - o[k]) / d[k]);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
            if t0 > t1 {
                return None;
            }
        }
        triangle_hit(&self.positions, &self.indices, o, d)
    }
}

/// The nearest `t` at which `o + d·t` (t in 0..=1) crosses one of the triangles of `positions` that `indices` name.
pub(super) fn triangle_hit(positions: &[Vec3], indices: &[u32], o: Vec3, d: Vec3) -> Option<f32> {
    let mut best: Option<f32> = None;
    for tri in indices.as_chunks::<3>().0 {
        let p = |i: u32| positions.get(i as usize).copied();
        let (Some(a), Some(b), Some(c)) = (p(tri[0]), p(tri[1]), p(tri[2])) else { continue };
        // Möller–Trumbore, both faces.
        let (e1, e2) = (b - a, c - a);
        let h = d.cross(e2);
        let det = e1.dot(h);
        if det.abs() < 1e-12 {
            continue;
        }
        let s = o - a;
        let u = s.dot(h) / det;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let q = s.cross(e1);
        let v = d.dot(q) / det;
        if v < 0.0 || u + v > 1.0 {
            continue;
        }
        let t = e2.dot(q) / det;
        if (0.0..=1.0).contains(&t) && best.is_none_or(|bt| t < bt) {
            best = Some(t);
        }
    }
    best
}

/// A unit to draw: its model or figure key (in `models` or `characters`),
/// model-to-world transform, and the sequences its figure plays, the first it
/// carries (each followed by its `FallBackID`s).
#[derive(Debug, Clone, PartialEq)]
pub struct UnitDraw {
    pub unit: u32,
    pub key: Arc<str>,
    pub world: Mat4,
    pub sequences: Vec<u16>,
    /// The bone priority class of `sequences` (`locomotion_class` of the motion's own).
    pub legs_class: u32,
    /// A one-shot to play before them, the first the model carries (empty: none), and whether it plays again
    /// over the loop already playing (a double jump's start).
    pub one_shot: Vec<u16>,
    pub replay: bool,
    /// The blend (ms) the target fades in over, instead of its own.
    pub blend_ms: Option<f32>,
    /// A dead unit's death, the first the model carries: it plays instead and its last frame stays. Empty: alive.
    pub death: Vec<u16>,
    /// The key of the item models a creature holds ([`crate::entities::held_key`]), `None` for none.
    pub held: Option<Arc<str>>,
    /// What decides whether its weapon is drawn.
    pub weapon: WeaponUse,
    /// How it shows the turn of its body, which `world` has.
    pub turn: TurnPose,
    /// The colour added to its model and what it holds ([`crate::highlight`]).
    pub added: Vec3,
    /// The colour its model and what it holds are multiplied by: what the effects on it do to it
    /// ([`crate::spell_fx::SpellEffects::overlay`]).
    pub tint: Vec3,
    /// The opacity its model and what it holds are drawn with ([`crate::stealth`]).
    pub opacity: f32,
    /// The colour of the outline a drop's model carries: a shell around it that shows its far side alone. Such a model is
    /// culled; `None` for any other.
    pub outline: Option<[f32; 3]>,
    /// Whether it is in the picture. One that is not plays on all the same.
    pub shown: bool,
    /// A cinematic's actor: its sequences can take it far from where it stands, so it is always posed and never culled.
    pub acts: bool,
    /// The unit it hangs on and the attachment point it hangs from, which places it instead of `world`.
    pub attached: Option<(u32, u16)>,
    /// The guid of the map's prop it stands for ([`crate::entities::Entities::bind_props`]).
    pub prop: Option<u64>,
}

/// A spell effect model's own mesh to draw this frame ([`crate::spell_fx`]), posed by its play.
pub struct EffectMeshDraw {
    /// Which play it is, the same each frame it lasts; with [`EffectMeshDraw::ON_SCREEN`] it is drawn over the world.
    pub id: u64,
    /// The model's path, the key its mesh is uploaded under once.
    pub path: Arc<str>,
    pub fx: Arc<crate::particles::FxModel>,
    /// Where the model stands.
    pub world: Mat4,
    /// Its bones' skinning matrices, blended across its playing sequences as its particles' bones are.
    pub skin: Vec<Mat4>,
    /// What each submesh is drawn with from its render state, `None` for one not drawn
    /// ([`crate::particles::FxModel::submesh_states`]).
    pub states: Vec<Option<crate::particles::EffectSubmesh>>,
    /// Its model's skins ([`crate::particles::FxModel::skin_values`]).
    pub skins: Vec<crate::particles::SkinValue>,
    /// Its lights, in the world ([`crate::particles::FxModel::lights`]).
    pub lights: Vec<LightBlock>,
    /// The colour of the outline its model carries, as [`UnitDraw::outline`].
    pub outline: Option<[f32; 3]>,
}

impl EffectMeshDraw {
    /// The bit of the `id` of a model that lies on the screen, before everything in the world.
    pub const ON_SCREEN: u64 = 1 << 60;
}

/// One playing effect's pose of its model's mesh: a skin buffer of its own, and where it stands.
struct EffectPose {
    /// The mesh's index in `WorldView::meshes`.
    mesh: usize,
    pool: vk::DescriptorPool,
    skin: SkinCopy,
    world: Mat4,
    matrices: Vec<Mat4>,
    states: Vec<Option<crate::particles::EffectSubmesh>>,
    skins: Vec<crate::particles::SkinValue>,
    outline: Option<[f32; 3]>,
}

impl EffectPose {
    fn destroy(mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        free_buffer(device, allocator, &mut self.skin.buffer);
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
    }
}

/// The item models a creature model holds (`crate::costume::held_pieces`), shared by every unit of its display that
/// holds the same items: each unit poses them from its own body.
struct HeldSet {
    /// The pieces, each held at a point of the creature's model.
    attachments: Vec<Attachment>,
    /// Their attachment points by `ItemSlot`, side and `ModelAttachment` id: the creature's bone that holds the item
    /// and the point's offset from it ([`held_points`]).
    points: HashMap<(u16, u8, u16), Hold>,
    /// Their points' render states, keyed as [`HeldSet::points`] are ([`HeldState`]).
    states: HashMap<(u16, u8, u16), HeldState>,
    /// The models' own paths and geoset keys.
    objects: ItemObjects,
    /// The pool their sets come from, freed with them.
    pool: vk::DescriptorPool,
}

/// A skin buffer of a unit's own, and its set 1.
pub(super) struct SkinCopy {
    pub buffer: GpuBuffer,
    pub set: vk::DescriptorSet,
    pub stride: u32,
}

impl SkinCopy {
    pub fn binding(&self) -> SkinBinding {
        (self.set, self.stride)
    }
}

/// One unit's pose of a shared figure or creature model: what the animator plays for it, and the skin buffers the
/// body and its pieces are drawn with for it.
struct UnitPose {
    key: Arc<str>,
    /// Where the unit stands, for a creature's billboard bones.
    world: Mat4,
    /// [`UnitDraw::acts`].
    acts: bool,
    pool: vk::DescriptorPool,
    body: Option<SkinCopy>,
    pieces: Vec<Option<SkinCopy>>,
    state: AnimState,
    sequences: Vec<u16>,
    blend_ms: Option<f32>,
    /// A one-shot asked for and not played yet, and whether it replays.
    one_shot: Option<(Vec<u16>, bool)>,
    death: Vec<u16>,
    /// Whether it was dead when last posed; `None` before the first time (`unit + 0x134c`).
    was_dead: Option<bool>,
    /// The body's skinning matrices last posed, for its attachment points.
    skin: Vec<Mat4>,
    /// The held set ([`HeldSet`]) a creature's `pieces` pose, `None` for none.
    held: Option<Arc<str>>,
    /// The scene time, ms, the unit took the item models it holds (its held set, or its figure's items), from which
    /// they play their sequence ([`HeldState::state`]): each unit's own, though the models are shared.
    held_since_ms: f32,
    /// What decides whether its weapon is drawn, as last told.
    weapon: WeaponUse,
    /// How it shows the turn of its body, as last told.
    turn: TurnPose,
}

/// When `e`'s event falls in its unit's animation, ms (see [`Scene::event_delay_ms`]).
fn event_ms(w: &WorldView, character: Option<&Character>, e: &EventDelay, seed: u16, player: Option<u32>) -> Option<f32> {
    let anim = if Some(e.unit) == player {
        character?.animator.as_ref()?
    } else {
        let key = &w.poses.get(&e.unit)?.key;
        w.characters.get(key).and_then(|c| c.animator.as_ref()).or_else(|| w.creatures.get(key))?
    };
    anim.event_time(&e.sequences, e.event, seed)
}

/// `Default_Stand`, the idle the world's costumed figures loop.
const SEQ_STAND: u16 = 150;
/// A costumed figure's culling sphere: centred this far above its feet, with
/// this radius, both in model units. **PROVISIONAL**: a fixed bound, not the
/// model's own.
const FIGURE_CENTRE_Y: f32 = 1.0;
const FIGURE_RADIUS: f32 = 2.0;
/// How much wider than its culling sphere a unit is still posed, so that what hangs on it (effect models, held
/// items) and its first frame back in view are right.
const POSE_MARGIN: f32 = 2.0;
/// How many frames a newly loaded model is posed whether or not it is drawn, so that each frame in flight's copy
/// of its skin buffer holds a pose before it first shows.
const FIRST_POSES: u8 = 4;

/// A pose of figure `key` for one unit, played by `anim`, with skin buffers of `body` bones and of each of `pieces`'
/// (`None`: not skinned).
fn new_pose(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    layout: vk::DescriptorSetLayout,
    key: &Arc<str>,
    anim: &Animator,
    body: Option<usize>,
    pieces: &[Option<usize>],
) -> Result<UnitPose> {
    let pool = create_descriptor_pool(device, 1 + pieces.len() as u32)?;
    let mut pose = UnitPose {
        key: key.clone(),
        world: Mat4::IDENTITY,
        acts: false,
        pool,
        body: None,
        pieces: Vec::new(),
        state: anim.state(),
        sequences: Vec::new(),
        blend_ms: None,
        one_shot: None,
        death: Vec::new(),
        was_dead: None,
        skin: Vec::new(),
        held: None,
        held_since_ms: 0.0,
        weapon: WeaponUse::default(),
        turn: TurnPose::default(),
    };
    let copy = |count: usize| -> Result<SkinCopy> {
        let (buffer, set, stride) = make_skin_set(device, allocator, pool, layout, &vec![Mat4::IDENTITY; count])?;
        Ok(SkinCopy { buffer, set, stride })
    };
    let made = (|| -> Result<()> {
        pose.body = body.map(&copy).transpose()?;
        for piece in pieces {
            pose.pieces.push(piece.map(&copy).transpose()?);
        }
        Ok(())
    })();
    match made {
        Ok(()) => Ok(pose),
        Err(e) => {
            destroy_pose(device, allocator, pose);
            Err(e)
        }
    }
}

/// Free a unit's pose: its skin buffers and their pool.
fn destroy_pose(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, mut pose: UnitPose) {
    for copy in pose.body.iter_mut().chain(pose.pieces.iter_mut().flatten()) {
        free_buffer(device, allocator, &mut copy.buffer);
    }
    unsafe { device.destroy_descriptor_pool(pose.pool, None) };
}

/// A ground layer's colour map on the GPU (`None`: missing, drawn white) and
/// its tiling.
struct GroundTexture {
    image: Option<GpuImage>,
    meters_per_tile: f32,
    /// [`world::GroundLayer::second_material`].
    second_material: f32,
}

/// A prop placed by one or more loaded tiles (a prop spanning tiles is
/// listed in each, under the same unique id).
struct WorldProp {
    /// [`openstar_vfs::area::Prop::guid`].
    guid: u32,
    path: String,
    world: Mat4,
    /// How much of the sun the map's baked shadows leave it, and whether it casts a shadow of its own.
    sunlight: f32,
    casts: bool,
    /// [`openstar_vfs::area::Prop::colour`].
    colour: Vec4,
    tiles: Vec<TileId>,
}

/// A building placed by one or more loaded tiles ([`crate::structure`]), with a [`WorldProp`]'s fields.
struct WorldBuilding {
    /// [`openstar_vfs::area::Prop::guid`].
    guid: u32,
    /// [`BuildingRef::key`].
    key: String,
    world: Mat4,
    sunlight: f32,
    casts: bool,
    /// [`openstar_vfs::area::Prop::colour`].
    colour: Vec4,
    tiles: Vec<TileId>,
}

/// A prop or a building's part whose model is loaded: the model's index and the [`WorldProp`]'s fields.
#[derive(Clone, Copy)]
struct ListedProp {
    mesh: usize,
    world: Mat4,
    /// How much of the sun reaches it past the baked shadows, then its tint.
    light: Vec4,
    casts: bool,
    /// The sphere around it.
    centre: Vec3,
    radius: f32,
    /// What of it is culled: the back of its faces, which shows nothing unless the material is two-sided (flag `0x4`,
    /// `m3::Material::is_two_sided`). The city's large models are open shells with a smaller hull inside for the
    /// camera (`spec/rules/camera.md` §7), so the camera gets behind their walls, and must see through them from there.
    cull: vk::CullModeFlags,
    /// The room it is in ([`Places::rooms`]).
    room: Option<usize>,
    /// It is a structure's sector, not a prop.
    sector: bool,
}

/// A model that carries lights.
struct Lamp {
    lights: ModelLights,
    player: PropAnimator,
    /// Its lights as they shine now on its placements, and how far from the model's origin they reach.
    posed: PosedLights,
    reach: f32,
}

impl Lamp {
    fn of(model: &Model, mask: impl Fn(&str) -> Option<MaskPlace>) -> Option<Lamp> {
        let lights = ModelLights::of(model, mask)?;
        let play = PropPlay::of(model).unwrap_or_default();
        Some(Lamp { lights, player: PropAnimator::playing(model, play), posed: Default::default(), reach: 0.0 })
    }

    /// Its lights at scene time `elapsed_ms`, at second `hour` of the day.
    fn play(&mut self, elapsed_ms: f32, hour: u32) {
        self.player.play.advance(elapsed_ms, hour);
        self.posed = self.lights.pose_layers(&self.player.play.layers(elapsed_ms), &self.player.pose(elapsed_ms));
        let spheres = self.posed.at(Mat4::IDENTITY, Vec4::ONE).filter_map(|l| l.bounds());
        self.reach = spheres.map(|(centre, radius)| centre.length() + radius).fold(0.0, f32::max);
    }
}

type PropStates = (crate::particles::MeshStates, PropPlay, Vec<Option<crate::particles::EffectSubmesh>>);

/// What the loaded tiles place, by what of it is loaded.
#[derive(Default)]
struct Places {
    /// Every prop whose model is, the buildings' parts among them.
    props: Vec<ListedProp>,
    /// Those that carry lights: the model ([`WorldView::lamps`]), its transform, its colour and opacity, and the room it is
    /// in.
    lamps: Vec<(usize, Mat4, Vec4, Option<usize>)>,
    /// The props left to the units that stand for them ([`WorldView::bound`]), by guid: how they are lit, as a
    /// [`ListedProp`]'s `light`, and whether they cast a shadow.
    bound: HashMap<u64, (Vec4, bool)>,
    rooms: Rooms,
}

impl ListedProp {
    fn new(mesh: usize, of: &PropMesh, world: Mat4, light: Vec4, casts: bool, cull: vk::CullModeFlags) -> ListedProp {
        // The largest of its scales: a structure's own props have one for each axis.
        let scale = [world.x_axis, world.y_axis, world.z_axis].map(|a| a.truncate().length()).into_iter().fold(0.0, f32::max);
        let centre = world.transform_point3(of.center);
        ListedProp { mesh, world, light, casts, cull, centre, radius: of.radius * scale, room: None, sector: false }
    }

    /// The [`pass`] that draws it.
    fn pass(&self) -> u32 {
        if self.sector { pass::STRUCTURES } else { pass::PROPS }
    }
}

/// Every placed prop and part of a building whose model is loaded, every light among them, and every room.
fn list_places(w: &WorldView) -> Places {
    let mut places = Places::default();
    // Each building's rooms first, so that a map's own prop standing in one is found there.
    let rooms: HashMap<u32, Vec<Option<usize>>> = w
        .placed_buildings
        .iter()
        .filter_map(|(&id, b)| Some((id, places.rooms.add(w.buildings.get(&b.key)?, b.world, b.colour, &w.sectors))))
        .collect();
    let mesh = |path: &str| w.models.get(path).copied().flatten();
    let up = |at: Mat4| at.w_axis.truncate();
    for p in w.props.values() {
        if p.guid != 0 && w.bound.contains(&u64::from(p.guid)) {
            places.bound.insert(p.guid.into(), (p.colour.truncate().extend(p.sunlight).wxyz(), p.casts));
            continue;
        }
        let mut room = None;
        if let Some(i) = mesh(&p.path) {
            let light = p.colour.truncate().extend(p.sunlight).wxyz();
            let mut listed = ListedProp::new(i, &w.meshes[i], p.world, light, p.casts, vk::CullModeFlags::BACK);
            room = places.rooms.at(listed.centre);
            listed.room = room;
            places.props.push(listed);
        }
        if let Some(&lamp) = w.lamp_of.get(p.path.as_str()) {
            places.lamps.push((lamp, p.world, p.colour, room.or_else(|| places.rooms.at(up(p.world)))));
        }
    }
    for (id, b) in &w.placed_buildings {
        let Some(building) = w.buildings.get(&b.key) else { continue };
        for part in &building.parts {
            // The building's colour is its parts' as well (`FUN_140378cc0`).
            let (world, tint) = (b.world * part.place, part.tint.extend(1.0) * b.colour);
            // A prop goes by its own flags, not the building's, and by how much sun reaches the building
            // (`FUN_140376790`).
            let casts = if part.sector { b.casts } else { part.casts && b.sunlight > 0.0 };
            let light = tint.truncate().extend(b.sunlight).wxyz();
            let guid = u64::from(part.id) << 32 | u64::from(b.guid);
            if part.id != 0 && b.guid != 0 && w.bound.contains(&guid) {
                places.bound.insert(guid, (light, casts));
                continue;
            }
            let room = match part.room {
                Some(sector) => rooms.get(id).and_then(|r| r.get(sector).copied().flatten()),
                None => places.rooms.at(up(world)),
            };
            if let Some(i) = mesh(&part.model) {
                let listed = ListedProp::new(i, &w.meshes[i], world, light, casts, vk::CullModeFlags::BACK);
                places.props.push(ListedProp { room, sector: part.sector, ..listed });
            }
            if let Some(&lamp) = w.lamp_of.get(&part.model) {
                places.lamps.push((lamp, world, tint, room));
            }
        }
    }
    places
}

/// What the world holds, for the log and the loading screen.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorldStats {
    pub tiles: usize,
    pub props: usize,
    /// Buildings placed.
    pub buildings: usize,
    /// Distinct models uploaded.
    pub models: usize,
}

impl Scene {
    /// Switch from the PreGame backdrops to world `def`, the camera at
    /// `camera`. Replaces any world already shown. The GPU must be idle (see
    /// `GfxContext::world`).
    pub fn enter_world(&mut self, def: WorldDef, camera: CameraPose, fs: &FileSystem) -> Result<()> {
        self.clear_stage();
        self.leave_world();
        let pool = create_descriptor_pool(&self.device, LIGHTING_POOL_SETS)?;
        let tables = LightingTables::load(fs);
        let lighting = SceneLighting::new(
            &self.device, &self.allocator, pool, self.lighting_set_layout, WORLD_ITEM_CAPACITY,
            tables.as_ref(), &self.env_map, &self.shadow_pass, &self.light_masks,
            self.texture_samplers,
        );
        let lighting = match lighting {
            Ok(l) => l,
            Err(e) => {
                unsafe { self.device.destroy_descriptor_pool(pool, None) };
                return Err(e);
            }
        };
        log::info!("scene: entering world {} ({})", def.id, def.asset_path);
        self.world = Some(WorldView {
            def,
            pool,
            view_distance: self.view_distance,
            far_distance: self.far_distance,
            focus: camera.eye,
            far_land: HashMap::new(),
            fog: SkyFog::default(),
            gradient: Gradient::default(),
            no_fog: std::env::var_os("OPENSTAR_NO_FOG").is_some(),
            eye_under_water: false,
            shadows: self.shadow_pass.settings,
            terrain: HashMap::new(),
            terrain_bounds: HashMap::new(),
            ground: HashMap::new(),
            models: HashMap::new(),
            model_shapes: HashMap::new(),
            meshes: Vec::new(),
            textures: RefCell::new(TextureCache::new()),
            props: HashMap::new(),
            near: None,
            placed_buildings: HashMap::new(),
            buildings: HashMap::new(),
            placements: None,
            places: Places::default(),
            lamps: Vec::new(),
            lamp_of: HashMap::new(),
            sectors: HashMap::new(),
            room_lights: RefCell::new(HashMap::new()),
            effect_lights: Vec::new(),
            color_lut: None,
            lut_parts: Vec::new(),
            skies: Skies::default(),
            cloud_light: CloudLight { sh: [[0.0; 3]; SH_COEFFICIENTS], ramp: [[0.0; 4]; RAMP_COLOURS], opacity: 1.0 },
            sky_time: crate::backdrop::SCENE_TIME_OF_DAY,
            light: ModelLighting {
                sh: [[0.3; 3]; SH_COEFFICIENTS],
                dome_sh: [[0.0; 3]; SH_COEFFICIENTS],
                light_dir: [0.0, 1.0, 0.0],
                light_colour: [0.0; 3],
                sun_colour: [0.0; 3],
                post: PostProcess::NEUTRAL,
            },
            lighting: Mutex::new(lighting),
            camera,
            player: None,
            player_hidden: false,
            passes_off: 0,
            player_hangs: None,
            player_added: Vec3::ZERO,
            player_tint: Vec3::ONE,
            player_opacity: 1.0,
            units: Vec::new(),
            bound: HashSet::new(),
            characters: HashMap::new(),
            remaking: HashSet::new(),
            height: 1080.0,
            tight: false,
            creatures: HashMap::new(),
            creature_states: HashMap::new(),
            prop_states: HashMap::new(),
            cameras: HashMap::new(),
            held: HashMap::new(),
            poses: HashMap::new(),
            updated_ms: 0.0,
            aspect: std::cell::Cell::new(16.0 / 9.0),
            model_seen: std::cell::RefCell::new(Vec::new()),
            model_posed: Vec::new(),
            events: Vec::new(),
            retired: Vec::new(),
            effect_models: HashMap::new(),
            effect_poses: HashMap::new(),
            retired_effects: Vec::new(),
            retired_meshes: Vec::new(),
            retired_images: Vec::new(),
            tile_layers: HashMap::new(),
            keeping: Default::default(),
            missed: Vec::new(),
            transitions: HashMap::new(),
            bones: None,
        });
        Ok(())
    }

    /// Back to the PreGame backdrops, freeing the world. The GPU must be idle.
    pub fn leave_world(&mut self) {
        let Some(mut w) = self.world.take() else { return };
        // The shown character is another unit in the next world.
        if let Some(anim) = self.character.as_mut().and_then(|c| c.animator.as_mut()) {
            anim.actions = Default::default();
        }
        self.telegraphs = None;
        self.outline = None;
        self.clutter_pass.leave_world(&self.device, &self.allocator);
        if let Some(pass) = &mut self.water_pass {
            pass.clear();
        }
        let (device, allocator) = (&self.device, &self.allocator);
        let retired = w.retired_meshes.iter_mut().map(|(_, m)| m);
        let far = w.far_land.values_mut().map(|f| &mut f.mesh);
        for mesh in w.terrain.values_mut().chain(retired).chain(far) {
            mesh.destroy(device, allocator);
        }
        w.skies.destroy(device, allocator);
        for pm in &mut w.meshes {
            pm.mesh.destroy(device, allocator);
        }
        for (_, (image, _)) in w.textures.get_mut().by_path.drain() {
            destroy_image(device, allocator, Some(image));
        }
        for image in w.ground.drain().filter_map(|(_, g)| g.image).chain(w.retired_images.drain(..).map(|(_, i)| i)) {
            destroy_image(device, allocator, Some(image));
        }
        for (_, mut c) in w.characters.drain() {
            destroy_character(device, allocator, &mut c);
        }
        for (_, mut h) in w.held.drain() {
            for att in &mut h.attachments {
                att.mesh.destroy(device, allocator);
            }
            unsafe { device.destroy_descriptor_pool(h.pool, None) };
        }
        for pose in w.poses.into_values().chain(w.retired.into_iter().map(|(_, p)| p)) {
            destroy_pose(device, allocator, pose);
        }
        for pose in w.effect_poses.into_values().chain(w.retired_effects.into_iter().map(|(_, p)| p)) {
            pose.destroy(device, allocator);
        }
        let lighting = w.lighting.get_mut().unwrap();
        for buf in [&mut lighting.buffer, &mut lighting.tables] {
            unsafe { device.destroy_buffer(buf.buffer, None) };
            if let Some(a) = buf.allocation.take() {
                let _ = allocator.lock().unwrap().free(a);
            }
        }
        unsafe { device.destroy_descriptor_pool(w.pool, None) };
        log::info!("scene: left world {}", w.def.id);
    }

    pub fn world_stats(&self) -> WorldStats {
        self.world.as_ref().map_or_else(WorldStats::default, |w| WorldStats {
            tiles: w.terrain.len(),
            props: w.props.len(),
            buildings: w.placed_buildings.len(),
            models: w.meshes.len(),
        })
    }

    /// How much the world keeps of each thing, for the log of the GPU's memory.
    pub fn holdings(&self) -> String {
        let Some(w) = &self.world else { return "no world".into() };
        format!(
            "{} tiles, {} models, {} model textures, {} ground layers, {} figures, {} held sets, {} units ({} posed), {} effects \
             playing",
            w.terrain.len(), w.meshes.len(), w.textures.borrow().by_path.len(), w.ground.len(), w.characters.len(),
            w.held.len(), w.units.len(), w.poses.len(), w.effect_poses.len(),
        )
    }

    /// What the world's sky multiplies the minimap's tiles by ([`minimap_tint`]); white without a world.
    pub fn world_map_tint(&self) -> [f32; 3] {
        self.world.as_ref().map_or([1.0; 3], |w| minimap_tint(&w.light))
    }

    pub fn set_world_camera(&mut self, camera: CameraPose) {
        if let Some(w) = &mut self.world {
            w.camera = camera;
        }
    }

    /// Stand the shown character (see [`Scene::set_character`]) at `position`
    /// facing `yaw` (the game's: 0 faces −z). The model faces +z in its own
    /// space, so it turns by `yaw + π`: checked on screen (offline Everstar
    /// capture), where the camera behind the player sees the character's
    /// back. Not traced in the client.
    ///
    /// `lean` turns it about its own side, its head back for a positive one, round a point that high above its feet: how a
    /// swimmer lies in the water.
    pub fn set_world_player(&mut self, position: Vec3, yaw: f32, lean: (f32, f32)) {
        if let Some(w) = &mut self.world {
            w.player = Some(leaning(position, yaw, lean) * Mat4::from_rotation_y(std::f32::consts::PI));
        }
    }

    /// Hang the shown character from an attachment point (`ModelAttachment`) of a unit, or from nothing. Where that unit is
    /// not drawn or lacks the point, it stands as [`Scene::set_world_player`] says.
    pub fn hang_world_player(&mut self, from: Option<(u32, u16)>) {
        if let Some(w) = &mut self.world {
            w.player_hangs = from;
        }
    }

    /// Move what hangs on a unit to where that now stands, its points as they were last posed: for what is asked of their
    /// own points before the next pose.
    pub fn carry_attached(&mut self) {
        if let Some(w) = &mut self.world {
            w.place_attached();
        }
    }

    /// Whether `unit`'s model has attachment point `id`.
    pub fn unit_has_point(&self, unit: u32, id: u16) -> bool {
        self.unit_attachment(unit, None, id, (0, 0)).is_some()
    }

    /// What decides whether the shown character's weapon is drawn, as it is this frame.
    pub fn set_world_player_weapon(&mut self, weapon: &WeaponUse) {
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        let Some(bones) = self.world.as_ref().and_then(|w| w.bones.as_ref()) else { return };
        if let Some(anim) = self.character.as_mut().and_then(|c| c.animator.as_mut()) {
            anim.tell_weapon(weapon, now_ms, bones);
        }
    }

    /// How the player's figure shows the turn of its body, which its placement has ([`Scene::set_world_player`]).
    pub fn set_world_player_turn(&mut self, turn: &TurnPose) {
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        let bones = self.world.as_ref().and_then(|w| w.bones.as_ref());
        if let Some(anim) = self.character.as_mut().and_then(|c| c.animator.as_mut()) {
            anim.turn(turn, now_ms, bones);
        }
    }

    /// The colour added to the player's figure this frame ([`crate::highlight`]) and the one it is multiplied by
    /// ([`UnitDraw::tint`]).
    pub fn set_world_player_colours(&mut self, added: Vec3, tint: Vec3) {
        if let Some(w) = &mut self.world {
            (w.player_added, w.player_tint) = (added, tint);
        }
    }

    /// The opacity the player's figure is drawn with this frame ([`crate::stealth`]).
    pub fn set_world_player_opacity(&mut self, opacity: f32) {
        if let Some(w) = &mut self.world {
            w.player_opacity = opacity;
        }
    }

    /// Leave the shown character out of the picture, for a camera at its eyes.
    pub fn hide_world_player(&mut self, hidden: bool) {
        if let Some(w) = &mut self.world {
            w.player_hidden = hidden;
        }
    }

    /// Leave out what the passes ([`pass`]) of these bits draw.
    pub fn set_world_passes_off(&mut self, off: u32) {
        if let Some(w) = &mut self.world {
            w.passes_off = off;
        }
    }

    /// The other units to draw this frame (see [`UnitDraw`]). A unit whose
    /// model has not arrived yet is skipped. Each unit gets its own pose of its
    /// figure or creature model, so it plays its own sequences.
    /// `transitions` is `ModelSequenceTransition.tbl` (from, to → transition), read once per world.
    pub fn set_world_units(&mut self, units: Vec<UnitDraw>, transitions: &HashMap<(u16, u16), u16>) {
        let (device, allocator, layout) = (&self.device, &self.allocator, self.skin_set_layout);
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        let Some(w) = &mut self.world else { return };
        if w.transitions.is_empty() && !transitions.is_empty() {
            w.transitions = transitions.clone();
        }
        // Free the poses no frame in flight reads any more.
        for (left, pose) in std::mem::take(&mut w.retired) {
            if left <= 1 {
                destroy_pose(device, allocator, pose);
            } else {
                w.retired.push((left - 1, pose));
            }
        }
        let mut seen = HashSet::new();
        for u in &units {
            seen.insert(u.unit);
            // A creature's pose holds the pieces of its held set once that is uploaded; a new set keeps what the unit
            // was playing.
            let held = u.held.clone().filter(|k| w.held.contains_key(k));
            let (mut carried, mut refigured) = (None, None);
            let changed = |p: &UnitPose| p.key != u.key || (p.held != held && w.creatures.contains_key(&u.key));
            if w.poses.get(&u.unit).is_some_and(changed) {
                let old = w.poses.remove(&u.unit).expect("checked");
                if old.key == u.key {
                    carried = Some((old.state.clone(), old.was_dead, old.skin.clone()));
                } else {
                    // In other gear, its weapon stays drawn or sheathed and it goes on with what it is doing.
                    let body = |key: &Arc<str>| w.characters.get(key)?.animator.as_ref().map(Animator::signature);
                    let same_body = body(&old.key).is_some_and(|b| Some(b) == body(&u.key));
                    let actions = old.state.actions.refigured(same_body, now_ms);
                    refigured = Some((actions, same_body.then(|| (old.state.clone(), old.was_dead))));
                }
                w.retired.push((FRAMES_IN_FLIGHT + 1, old));
            }
            if !w.poses.contains_key(&u.unit) {
                // A figure with no animator stands at bind, as every unit wearing it does.
                let pose = if let Some(c) = w.characters.get(&u.key) {
                    let Some(anim) = &c.animator else { continue };
                    let body = c.mesh.skin_buffer.is_some().then_some(c.body_bones.len());
                    let pieces: Vec<Option<usize>> = c
                        .attachments
                        .iter()
                        .map(|att| att.mesh.skin_buffer.is_some().then_some(att.driver.len()))
                        .collect();
                    new_pose(device, allocator, layout, &u.key, anim, body, &pieces)
                } else if let Some(anim) = w.creatures.get(&u.key) {
                    let attachments = held.as_ref().and_then(|k| w.held.get(k)).map_or(&[][..], |h| &h.attachments);
                    let pieces: Vec<Option<usize>> = attachments
                        .iter()
                        .map(|att| att.mesh.skin_buffer.is_some().then_some(att.driver.len()))
                        .collect();
                    new_pose(device, allocator, layout, &u.key, anim, Some(anim.bones.len()), &pieces).map(|mut p| {
                        p.held = held;
                        if let Some((state, was_dead, skin)) = carried {
                            (p.state, p.was_dead, p.skin) = (state, was_dead, skin);
                        }
                        p
                    })
                } else {
                    continue;
                };
                match pose {
                    Ok(mut pose) => {
                        // A new pose takes its items now: a new unit, a new figure or a new held set.
                        pose.held_since_ms = now_ms;
                        if let Some((actions, going_on)) = refigured {
                            if let Some((state, was_dead)) = going_on {
                                (pose.state, pose.was_dead) = (state, was_dead);
                            }
                            pose.state.actions = actions;
                        }
                        w.poses.insert(u.unit, pose);
                    }
                    Err(e) => {
                        crate::gpu_memory::log_failure("world: pose of unit", &u.unit.to_string(), &e);
                        continue;
                    }
                }
            }
            if let Some(pose) = w.poses.get_mut(&u.unit) {
                // One that hangs on another is placed once that is posed; an actor stays where it was until then.
                if u.attached.is_none() || !u.acts {
                    pose.world = u.world;
                }
                pose.acts = u.acts;
                pose.sequences.clone_from(&u.sequences);
                pose.state.legs_class = Some(u.legs_class);
                pose.blend_ms = u.blend_ms;
                pose.weapon = u.weapon;
                pose.turn = u.turn;
                pose.death.clone_from(&u.death);
                if !u.one_shot.is_empty() {
                    pose.one_shot = Some((u.one_shot.clone(), u.replay));
                }
            }
        }
        let gone: Vec<u32> = w.poses.keys().copied().filter(|u| !seen.contains(u)).collect();
        for unit in gone {
            let pose = w.poses.remove(&unit).expect("listed");
            w.retired.push((FRAMES_IN_FLIGHT + 1, pose));
        }
        // A prop goes over from the map to its unit once the unit can be drawn, and back when the unit is gone.
        let ready = |u: &&UnitDraw| matches!(w.models.get(&u.key), Some(Some(_)));
        let bound: HashSet<u64> = units.iter().filter(|u| u.prop.is_some()).filter(ready).filter_map(|u| u.prop).collect();
        if bound != w.bound {
            log::debug!("world: units stand for {} props of the map", bound.len());
            w.bound = bound;
            w.placements = None;
        }
        w.units = units;
    }

    /// Whether `unit` has its model or figure to play sequences on. It is posed from the next frame drawn.
    pub fn unit_there(&self, unit: u32) -> bool {
        self.world.as_ref().is_some_and(|w| w.poses.contains_key(&unit))
    }

    /// Where `unit` is drawn, on what it hangs on too.
    pub fn unit_place(&self, unit: u32) -> Option<Vec3> {
        Some(self.world.as_ref()?.poses.get(&unit)?.world.w_axis.truncate())
    }

    /// When `e`'s event falls in its unit's animation, ms, `player` being the shown character; `None` for a unit not
    /// drawn or an animation without it.
    pub fn event_delay_ms(&self, e: &EventDelay, seed: u16, player: Option<u32>) -> Option<f32> {
        event_ms(self.world.as_ref()?, self.character.as_ref(), e, seed, player)
    }

    /// Whether an action holds `unit` ready to fight, or did until just now (its sheath bits, `FUN_140482370`);
    /// `player` is the shown character.
    pub fn unit_ready(&self, unit: u32, player: Option<u32>) -> bool {
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        if Some(unit) == player {
            return self.character.as_ref().and_then(|c| c.animator.as_ref()).is_some_and(|a| a.actions.ready(now_ms));
        }
        self.world.as_ref().and_then(|w| w.poses.get(&unit)).is_some_and(|p| p.state.actions.ready(now_ms))
    }

    /// What the player's own key that draws and sheathes would ask for (`Weapon::toggled`).
    pub fn weapon_toggle(&self) -> Option<bool> {
        self.character.as_ref()?.animator.as_ref()?.actions.weapon.toggled()
    }

    /// What `unit`'s figure or model says of the turn it holds standing; `player` is the shown character. Whether the
    /// unit is ready or casts is not the scene's to say. A unit not drawn holds none.
    pub fn unit_stance(&self, unit: u32, player: Option<u32>) -> Stance {
        let found = if Some(unit) == player {
            self.character.as_ref().and_then(|c| c.animator.as_ref()).map(|anim| (anim, &anim.actions))
        } else {
            self.world.as_ref().and_then(|w| {
                let pose = w.poses.get(&unit)?;
                let figure = w.characters.get(&pose.key).and_then(|c| c.animator.as_ref());
                Some((figure.or_else(|| w.creatures.get(&pose.key))?, &pose.state.actions))
            })
        };
        found.map_or(Stance::default(), |(anim, actions)| Stance {
            plays: actions.own_plays,
            shuffles: anim.shuffles,
            strafe_poses: anim.strafe_poses(),
            ..Stance::default()
        })
    }

    /// The middle and the draught of `unit`'s figure or model at size 1 ([`openstar_vfs::m3::Model::middle`]), and whether the
    /// sequence its legs play is one made upright that is laid down to swim (M3 sequence flag 0x10, unit `+0x1384`).
    /// `player` is the shown character. `None` for a unit not drawn.
    pub fn unit_afloat(&self, unit: u32, player: Option<u32>) -> Option<([f32; 2], bool)> {
        let lies = |layers: &[Layer]| layers.last().is_some_and(|l| l.clip.flags & 0x10 != 0);
        if Some(unit) == player {
            let anim = self.character.as_ref()?.animator.as_ref()?;
            return Some((anim.extent, lies(&anim.layers)));
        }
        let w = self.world.as_ref()?;
        let pose = w.poses.get(&unit)?;
        let figure = w.characters.get(&pose.key).and_then(|c| c.animator.as_ref());
        Some((figure.or_else(|| w.creatures.get(&pose.key))?.extent, lies(&pose.state.layers)))
    }

    /// Attachment point `id` (`ModelAttachment`) of `unit`'s figure or model in world space, as last posed; `player`
    /// is the shown character. With an `item` slot (`ItemSlot`) and side, the point of the item model the figure
    /// holds there ([`Animator::point`]). `None` for a unit not drawn or a model without that point.
    pub fn unit_attachment(&self, unit: u32, player: Option<u32>, id: u16, item: (u16, u8)) -> Option<Mat4> {
        let w = self.world.as_ref()?;
        if Some(unit) == player {
            let anim = self.character.as_ref()?.animator.as_ref()?;
            return Some(w.player? * anim.point(&self.character_skin, id, item, anim.actions.weapon.sheathed())?);
        }
        let pose = w.poses.get(&unit)?;
        let figure = w.characters.get(&pose.key).and_then(|c| c.animator.as_ref());
        if figure.is_none() && item.0 != 0 {
            // A creature's held item.
            let (bone, offset) = w.held.get(pose.held.as_ref()?)?.points.get(&(item.0, item.1, id))?.at([false; 2])?;
            return Some(pose.world * *pose.skin.get(bone)? * offset);
        }
        let anim = figure.or_else(|| w.creatures.get(&pose.key))?;
        Some(pose.world * anim.point(&pose.skin, id, item, pose.state.actions.weapon.sheathed())?)
    }

    /// Camera `id` of `unit`'s model in world space, as last posed, and its field of view, `None` for the game's
    /// (`FUN_1402fc550`): it is placed by its bone's skinning matrix and looks along that one's −Z. `None` for a unit not
    /// drawn or a model without it.
    pub fn unit_camera(&self, unit: u32, id: u16) -> Option<(Mat4, Option<f32>)> {
        let w = self.world.as_ref()?;
        let pose = w.poses.get(&unit)?;
        let camera = w.cameras.get(&pose.key)?.iter().find(|c| c.id == id)?;
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        // The sequence an action plays is over the unit's own.
        let action = pose.state.actions.plays().map(|(clip, ..)| clip).last();
        let clip = action.or_else(|| pose.state.layers.last().map(|l| l.clip))?;
        let fov = camera.fov_at(clip.track_time(now_ms) as u32).filter(|&f| f != 0.0);
        Some((pose.world * *pose.skin.get(camera.bone)?, fov))
    }

    /// The path of the item model `unit`'s figure or model holds in `item` slot and side, and the geoset keys turned on
    /// in it; `player` is the shown character. `None` for a unit not drawn or one that holds none there.
    pub fn unit_item_model(
        &self, unit: u32, player: Option<u32>, item: (u16, u8),
    ) -> Option<(Arc<str>, Arc<[u16]>)> {
        if Some(unit) == player {
            return self.character.as_ref()?.animator.as_ref()?.objects.get(&item).cloned();
        }
        let w = self.world.as_ref()?;
        let pose = w.poses.get(&unit)?;
        let figure = w.characters.get(&pose.key).and_then(|c| c.animator.as_ref());
        figure.map_or_else(|| w.held.get(pose.held.as_ref()?).map(|h| &h.objects), |a| Some(&a.objects))?.get(&item).cloned()
    }

    /// Where attachment point `id` of `unit` is, as [`unit_attachment`](Self::unit_attachment) says, but turned with
    /// the billboard bone it hangs from for a camera at `eye` with screen-up `up` ([`Billboard`]).
    pub fn unit_attachment_facing(&self, unit: u32, player: Option<u32>, id: u16, eye: Vec3, up: Vec3) -> Option<Vec3> {
        let w = self.world.as_ref()?;
        let (anim, skin, world) = if Some(unit) == player {
            (self.character.as_ref()?.animator.as_ref()?, &self.character_skin, w.player?)
        } else {
            let pose = w.poses.get(&unit)?;
            let figure = w.characters.get(&pose.key).and_then(|c| c.animator.as_ref());
            (figure.or_else(|| w.creatures.get(&pose.key))?, &pose.skin, pose.world)
        };
        match anim.billboards.get(&id) {
            Some(b) => b.point(skin, world, eye, up),
            None => Some((world * anim.point(skin, id, (0, 0), [true; 2])?).w_axis.truncate()),
        }
    }

    /// The render state of attachment point `id`'s bone on `unit`'s figure or model as it plays now
    /// ([`Animator::point_state`]); `player` is the shown character. With an `item` slot and side, of the item model
    /// held there ([`HeldState`]). `None` for a unit not drawn or a point it lacks.
    pub fn unit_point_state(
        &self,
        unit: u32,
        player: Option<u32>,
        id: u16,
        item: (u16, u8),
    ) -> Option<crate::particles::StateValue> {
        let mut state = self.unit_point_state_of(unit, player, id, item)?;
        // The unit's own opacity (its model's `+0xc8`) is in every state under it: what a spell holds on it fades with it.
        let w = self.world.as_ref()?;
        state.opacity *= match Some(unit) == player {
            true => w.player_opacity,
            false => w.units.iter().find(|u| u.unit == unit).map_or(1.0, |u| u.opacity),
        };
        Some(state)
    }

    fn unit_point_state_of(
        &self,
        unit: u32,
        player: Option<u32>,
        id: u16,
        item: (u16, u8),
    ) -> Option<crate::particles::StateValue> {
        let w = self.world.as_ref()?;
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        let (anim, layers, since_ms, sheathed) = if Some(unit) == player {
            let anim = self.character.as_ref()?.animator.as_ref()?;
            (anim, &anim.layers, None, anim.actions.weapon.sheathed())
        } else {
            let pose = w.poses.get(&unit)?;
            let figure = w.characters.get(&pose.key).and_then(|c| c.animator.as_ref());
            if figure.is_none() && item.0 != 0 {
                // A creature's held item.
                let anim = w.creatures.get(&pose.key)?;
                let held = w.held.get(pose.held.as_ref()?)?.states.get(&(item.0, item.1, id))?;
                let root = anim.point_state(&pose.state.layers, held.points.drawn, now_ms);
                let root = root.unwrap_or(crate::particles::StateValue::DEFAULT);
                return held.state(root, now_ms, Some(pose.held_since_ms));
            }
            let anim = figure.or_else(|| w.creatures.get(&pose.key))?;
            (anim, &pose.state.layers, Some(pose.held_since_ms), pose.state.actions.weapon.sheathed())
        };
        match item.0 {
            0 => anim.point_state(layers, id, now_ms),
            _ => anim.held_point_state(layers, item, id, now_ms, since_ms, sheathed),
        }
    }

    /// `unit`'s figure's or model's mesh as last posed, for the particle emitters that spawn on it; `player` is the
    /// shown character. A character's is its body's. `None` for a unit not drawn.
    pub fn unit_mesh(&self, unit: u32, player: Option<u32>) -> Option<crate::spell_fx::UnitMesh> {
        let w = self.world.as_ref()?;
        if Some(unit) == player {
            let anim = self.character.as_ref()?.animator.as_ref()?;
            return anim.spawn_mesh(&self.character_skin, w.player?);
        }
        let pose = w.poses.get(&unit)?;
        let figure = w.characters.get(&pose.key).and_then(|c| c.animator.as_ref());
        let anim = figure.or_else(|| w.creatures.get(&pose.key))?;
        anim.spawn_mesh(&pose.skin, pose.world)
    }

    /// Hand over `ModelBonePriority.tbl` once it is read; until then no unit lies dead.
    pub fn set_world_bones(&mut self, table: &BonePriorities) {
        if let Some(w) = self.world.as_mut().filter(|w| w.bones.is_none()) {
            w.bones = Some(table.clone());
        }
    }

    /// How long after its caster's sequence starts the model event `delay` waits for comes, in ms, 0 when it never does.
    pub fn event_time(&self, delay: &EventDelay, player: Option<u32>, seed: u16) -> f32 {
        self.world.as_ref().map_or(0.0, |w| w.event_time(self.character.as_ref(), player, delay, seed))
    }

    /// The model events and sounds the sequences of the world's units and of `player`, the shown character, came to since
    /// the last call, with the units.
    pub fn take_model_events(&mut self, player: Option<u32>) -> Vec<(u32, ModelCue)> {
        let mut events = self.world.as_mut().map(|w| std::mem::take(&mut w.events)).unwrap_or_default();
        let own = std::mem::take(&mut self.character_events);
        events.extend(player.into_iter().flat_map(|unit| own.iter().map(move |&event| (unit, event))));
        events
    }

    /// Play or end what spells do to the units' poses, `player` being the shown character. A unit not drawn plays
    /// nothing. `table` is `ModelBonePriority.tbl`.
    pub fn play_actions(&mut self, commands: &[ActionCommand], player: Option<u32>, table: &BonePriorities) {
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        let Some(w) = &mut self.world else { return };
        let character = &mut self.character;
        for command in commands {
            let play = match command {
                ActionCommand::Stop { cast } => {
                    for pose in w.poses.values_mut() {
                        pose.state.actions.stop(*cast);
                    }
                    if let Some(anim) = character.as_mut().and_then(|c| c.animator.as_mut()) {
                        anim.actions.stop(*cast);
                    }
                    continue;
                }
                ActionCommand::End { cast } => {
                    for pose in w.poses.values_mut() {
                        pose.state.actions.end_all(*cast);
                    }
                    if let Some(anim) = character.as_mut().and_then(|c| c.animator.as_mut()) {
                        anim.actions.end_all(*cast);
                    }
                    continue;
                }
                ActionCommand::Cut { cast } => {
                    for pose in w.poses.values_mut() {
                        pose.state.actions.cut(*cast, now_ms);
                    }
                    if let Some(anim) = character.as_mut().and_then(|c| c.animator.as_mut()) {
                        anim.actions.cut(*cast, now_ms);
                    }
                    continue;
                }
                ActionCommand::Play(play) => play,
            };
            let event_ms = play.event.as_ref().and_then(|e| event_ms(w, character.as_ref(), e, play.seed, player));
            let event_ms = event_ms.unwrap_or(0.0);
            if Some(play.unit) == player {
                if let Some(anim) = character.as_mut().and_then(|c| c.animator.as_mut()) {
                    anim.start_action(play, event_ms, now_ms, table);
                }
                continue;
            }
            let Some(pose) = w.poses.get_mut(&play.unit) else { continue };
            let figure = w.characters.get_mut(&pose.key).and_then(|c| c.animator.as_mut());
            let Some(anim) = figure.or_else(|| w.creatures.get_mut(&pose.key)) else { continue };
            anim.swap_state(&mut pose.state);
            anim.start_action(play, event_ms, now_ms, table);
            anim.swap_state(&mut pose.state);
        }
    }

    /// Add a streamed tile: its terrain mesh and its props (drawn once their
    /// model arrives, see [`Scene::world_add_model`]).
    pub fn world_add_tile(&mut self, tile: &LoadedTile) {
        self.upload_ground(tile);
        if let Some(w) = &mut self.world {
            w.tile_layers.insert(tile.id, tile.layers.iter().map(|l| l.id).collect());
        }
        self.add_water(tile.id, &tile.area, &tile.water, &tile.water_tables);
        let terrain = if tile.terrain.indices.is_empty() {
            None
        } else {
            match self.build_terrain(tile) {
                Ok(mesh) => Some(mesh),
                Err(e) => {
                    let id = format!("{:02x}{:02x}", tile.id.1, tile.id.0);
                    crate::gpu_memory::log_failure("world: terrain of tile", &id, &e);
                    None
                }
            }
        };
        let Some(w) = &mut self.world else {
            if let Some(mut m) = terrain {
                m.destroy(&self.device, &self.allocator);
            }
            return;
        };
        if let Some(mesh) = terrain {
            w.terrain_bounds.insert(tile.id, terrain_bounds(tile));
            if let Some(old) = w.terrain.insert(tile.id, mesh) {
                w.retired_meshes.push((FRAMES_IN_FLIGHT + 1, old));
            }
        }
        w.placements = None;
        for prop in tile.area.props.iter().filter(|p| world::is_drawn_prop(p)) {
            let placed = w.props.entry(prop.unique_id).or_insert_with(|| WorldProp {
                guid: prop.guid,
                path: prop.path.clone(),
                world: backdrop::prop_transform(prop),
                sunlight: prop.sunlight,
                colour: Vec4::from_array(prop.colour),
                casts: prop.casts_shadow(),
                tiles: Vec::new(),
            });
            if !placed.tiles.contains(&tile.id) {
                placed.tiles.push(tile.id);
            }
        }
        for (prop, building) in tile.area.props.iter().filter_map(|p| Some((p, BuildingRef::of(p)?))) {
            log::debug!("world: {} at {:?}, flags {:#x}", building.key(), prop.position, prop.flags);
            let placed = w.placed_buildings.entry(prop.unique_id).or_insert_with(|| WorldBuilding {
                guid: prop.guid,
                key: building.key(),
                world: structure::place(prop),
                sunlight: prop.sunlight,
                colour: Vec4::from_array(prop.colour),
                casts: prop.casts_shadow(),
                tiles: Vec::new(),
            });
            if !placed.tiles.contains(&tile.id) {
                placed.tiles.push(tile.id);
            }
        }
    }

    /// Which props and buildings are near enough to keep their models for ([`crate::near`]).
    pub fn world_set_near(&mut self, ids: Arc<HashSet<u32>>) {
        if let Some(w) = &mut self.world {
            w.near = Some(ids);
        }
    }

    /// Take what a kind of building is made of; its placements are drawn as its models arrive.
    pub fn world_add_building(&mut self, loaded: LoadedBuilding) {
        if let Some(w) = &mut self.world {
            w.buildings.insert(loaded.key, loaded.building);
            w.placements = None;
        }
    }

    /// Drop a tile that went out of range: its terrain, and the props and buildings no
    /// other loaded tile places. Models stay for a while (`scene/evict.rs`).
    pub fn world_remove_tile(&mut self, id: TileId) {
        self.remove_water(id);
        let Some(w) = &mut self.world else { return };
        if let Some(mesh) = w.terrain.remove(&id) {
            w.retired_meshes.push((FRAMES_IN_FLIGHT + 1, mesh));
        }
        w.terrain_bounds.remove(&id);
        w.tile_layers.remove(&id);
        w.placements = None;
        let still_placed = |tiles: &mut Vec<TileId>| {
            tiles.retain(|&t| t != id);
            !tiles.is_empty()
        };
        w.props.retain(|_, p| still_placed(&mut p.tiles));
        w.placed_buildings.retain(|_, b| still_placed(&mut b.tiles));
    }

    /// A unit model's triangles in model space by its key, for picking;
    /// `None` for a figure or a model not uploaded.
    pub fn world_unit_shape(&self, key: &str) -> Option<std::sync::Arc<PickShape>> {
        self.world.as_ref()?.model_shapes.get(key).cloned()
    }

    /// Whether the world holds the texture under `key` ([`world::texture_key`]) uploaded; it keeps it until it leaves.
    pub fn world_has_texture(&self, key: &str) -> bool {
        self.world.as_ref().is_some_and(|w| w.textures.borrow().by_path.contains_key(key))
    }

    /// Upload a streamed prop model (its textures were decoded on the
    /// streamer's thread).
    pub fn world_add_model(&mut self, loaded: &LoadedModel) {
        if self.world.as_ref().is_some_and(|w| w.models.contains_key(loaded.path.as_str())) {
            return;
        }
        if let Some(w) = &mut self.world {
            if loaded.sector {
                w.sectors.insert(loaded.path.clone(), SectorFile { walls: loaded.solid.clone(), sky: loaded.sky, zone: loaded.zone });
                w.placements = None;
            }
            self.light_masks.add(&loaded.masks);
            let mask = |path: &str| self.light_masks.places.get(path).copied();
            if let Some(lamp) = loaded.model.as_ref().and_then(|m| Lamp::of(m, mask)) {
                w.lamp_of.insert(loaded.path.as_str().into(), w.lamps.len());
                w.lamps.push(lamp);
            }
        }
        let Some(model) = &loaded.model else {
            if let Some(w) = &mut self.world {
                w.models.insert(loaded.path.as_str().into(), None);
            }
            return;
        };
        let Some(pool) = self.model_pool(sets_needed(model)) else {
            if let Some(w) = &mut self.world {
                w.models.insert(loaded.path.as_str().into(), None);
                w.missed.push(loaded.path.as_str().into());
            }
            return;
        };
        let shared = self.shared_sets();
        // A creature bound to its root alone, as the drops on the ground are, moves with it and has its points.
        let creature = loaded.path.starts_with(crate::entities::MODEL_KEY_PREFIX);
        let animator = match creature {
            true => PropAnimator::of_creature(model).filter(|_| !model.bones.is_empty()),
            false => PropAnimator::new(model).filter(|_| is_skinned(model)),
        };
        let pose = animator.as_ref().map(|a| a.pose(0.0));
        let layered = if loaded.sector { LayeredMaterials::Structure } else { LayeredMaterials::All };
        let mesh = build_mesh(
            &self.device, &self.allocator, self.queue, self.command_pool, pool, &shared, model,
            Some(&loaded.textures as &dyn TextureSource), false, Mat4::IDENTITY, Vec4::ONE,
            pose.as_deref(), None, layered, self.world.as_ref().map(|w| &w.textures),
        );
        let missed = mesh.as_ref().map_or_else(crate::gpu_memory::is_shortage, |m| m.lacks);
        let mesh = match mesh {
            // Nothing to draw, as a camera alone.
            Err(_) if model.submeshes.is_empty() => {
                unsafe { self.device.destroy_descriptor_pool(pool, None) };
                None
            }
            mesh => self.with_pool(mesh, pool, "world: model", &loaded.path),
        };
        let Some(w) = &mut self.world else { return };
        if missed {
            w.missed.push(loaded.path.as_str().into());
        }
        // A creature that is only a camera, as a cinematic's can be: nothing of it is drawn.
        if creature && model.submeshes.is_empty() && !model.cameras.is_empty() {
            if let Some(anim) = Animator::new(model) {
                w.creatures.insert(loaded.path.as_str().into(), anim);
                w.cameras.insert(loaded.path.as_str().into(), model.cameras.clone());
            }
        }
        let index = match mesh {
            Some(mesh) => {
                let min = Vec3::from_array(model.aabb_min);
                let max = Vec3::from_array(model.aabb_max);
                w.meshes.push(PropMesh { mesh, animator, center: (min + max) * 0.5, radius: (max - min).length() * 0.5 });
                if let (false, Some(states)) = (creature || loaded.sector, crate::particles::MeshStates::of(model)) {
                    let play = PropPlay::of(model).unwrap_or_default();
                    w.prop_states.insert(w.meshes.len() - 1, (states, play, Vec::new()));
                }
                if !loaded.sector {
                    w.model_shapes.insert(loaded.path.clone(), std::sync::Arc::new(PickShape::new(model)));
                }
                // A creature's units each play their own sequences, posed as its shared idle is.
                if w.meshes.last().is_some_and(|m| creature && m.animator.is_some() && m.mesh.skin_buffer.is_some()) {
                    if let Some(mut anim) = Animator::new(model) {
                        anim.full_matrices = true;
                        w.creatures.insert(loaded.path.as_str().into(), anim);
                        if let Some(states) = crate::particles::MeshStates::of_unit(model) {
                            w.creature_states.insert(loaded.path.as_str().into(), states);
                        }
                        if !model.cameras.is_empty() {
                            w.cameras.insert(loaded.path.as_str().into(), model.cameras.clone());
                        }
                    }
                }
                Some(w.meshes.len() - 1)
            }
            None => None,
        };
        w.models.insert(loaded.path.as_str().into(), index);
        w.placements = None;
    }

    /// Upload a humanoid unit's costume as the figure every unit placed under
    /// `key` (see [`Scene::set_world_units`]) is drawn with, its atlases as large as it is seen when memory is short. A no-op outside a
    /// world, or when `key` already has one and none was asked for in its place ([`Gone::figures`]).
    pub fn world_add_character(
        &mut self,
        key: String,
        costume: &Costume,
        fs: &dyn TextureSource,
        animator: FigureAnimator,
    ) {
        let Some(w) = &mut self.world else { return };
        if !w.remaking.remove(key.as_str()) && w.characters.contains_key(key.as_str()) {
            return;
        }
        let densities = costume.atlas_densities();
        let seen = w.atlas_levels_seen(&key, densities).filter(|_| w.tight);
        let first_levels = seen.unwrap_or(densities.map(|d| evict::atlas_level(d, 0.0, textures::skip())));
        let pool = match create_descriptor_pool(&self.device, figure_sets(costume)) {
            Ok(p) => p,
            Err(e) => {
                log::warn!("world: figure {key}: {e}");
                return;
            }
        };
        let cache = self.world.as_ref().map(|w| &w.textures);
        let mut c = match self.build_character(costume, Some(fs), pool, Some(animator), LayeredMaterials::All, cache, first_levels) {
            Ok(c) => c,
            Err(e) => {
                unsafe { self.device.destroy_descriptor_pool(pool, None) };
                crate::gpu_memory::log_failure("world: figure", &key, &e);
                if let Some(w) = self.world.as_mut().filter(|_| crate::gpu_memory::is_shortage(&e)) {
                    w.missed.push(key.into());
                }
                return;
            }
        };
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        if let Some(anim) = &mut c.animator {
            anim.play(&[SEQ_STAND], now_ms, &HashMap::new(), None, Some(0.0));
        }
        if let Some(w) = &mut self.world {
            log::debug!("world: figure {key} uploaded ({} pieces, atlases from mips {first_levels:?})", c.attachments.len());
            let key: Arc<str> = key.into();
            if c.mesh.lacks || c.attachments.iter().any(|a| a.mesh.lacks) {
                w.missed.push(key.clone());
            }
            if let Some(old) = w.characters.get_mut(&key) {
                // It goes on as it was, with other atlases.
                std::mem::swap(&mut old.animator, &mut c.animator);
            }
            if let Some(old) = w.characters.insert(key, c) {
                w.retired_meshes.extend(character_meshes(old).into_iter().map(|m| (FRAMES_IN_FLIGHT + 1, m)));
            }
        }
    }

    /// Draw the spell effect models' own meshes `draws` this frame: each model's mesh is uploaded the first time one
    /// plays (its textures were decoded on the effects' loader thread), and each play poses it with a skin buffer of
    /// its own, freed once the play is gone and no frame in flight reads it.
    pub fn set_effect_meshes(&mut self, draws: Vec<EffectMeshDraw>) {
        for d in &draws {
            if self.world.as_ref().is_none_or(|w| w.effect_models.contains_key(&d.path)) {
                continue;
            }
            let index = self.upload_effect_model(d);
            if let Some(w) = &mut self.world {
                w.effect_models.insert(d.path.clone(), index);
            }
        }
        let (device, allocator, layout) = (&self.device, &self.allocator, self.skin_set_layout);
        let Some(w) = &mut self.world else { return };
        for (left, pose) in std::mem::take(&mut w.retired_effects) {
            if left <= 1 {
                pose.destroy(device, allocator);
            } else {
                w.retired_effects.push((left - 1, pose));
            }
        }
        w.effect_lights = draws.iter().flat_map(|d| &d.lights).copied().collect();
        let mut seen = HashSet::new();
        for d in draws {
            let Some(&Some(mesh)) = w.effect_models.get(&d.path) else { continue };
            seen.insert(d.id);
            let pose = match w.effect_poses.entry(d.id) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    let made = create_descriptor_pool(device, 1).and_then(|pool| {
                        match make_skin_set(device, allocator, pool, layout, &d.skin) {
                            Ok((buffer, set, stride)) => Ok((pool, SkinCopy { buffer, set, stride })),
                            Err(e) => {
                                unsafe { device.destroy_descriptor_pool(pool, None) };
                                Err(e)
                            }
                        }
                    });
                    match made {
                        Ok((pool, skin)) => {
                            let (world, matrices, states, skins) = (d.world, Vec::new(), Vec::new(), Vec::new());
                            e.insert(EffectPose { mesh, pool, skin, world, matrices, states, skins, outline: None })
                        }
                        Err(e) => {
                            crate::gpu_memory::log_failure("world: effect", &d.path, &e);
                            continue;
                        }
                    }
                }
            };
            pose.world = d.world;
            pose.outline = d.outline;
            pose.matrices = d.skin;
            pose.states = d.states;
            pose.skins = d.skins;
        }
        let gone: Vec<u64> = w.effect_poses.keys().copied().filter(|id| !seen.contains(id)).collect();
        for id in gone {
            let pose = w.effect_poses.remove(&id).expect("listed");
            w.retired_effects.push((FRAMES_IN_FLIGHT + 1, pose));
        }
    }

    /// Upload an effect model's own mesh, skinned, with its textures as decoded on the loader thread; its index in
    /// the world's meshes, `None` when it fails.
    fn upload_effect_model(&mut self, d: &EffectMeshDraw) -> Option<usize> {
        let model = d.fx.model();
        let textures = d.fx.mesh_textures()?;
        let skins: usize = model.submeshes.iter().map(|sm| model.submesh_skins(sm).count()).sum();
        let pool = self.model_pool(sets_needed(model) + skins as u32)?;
        let shared = self.shared_sets();
        let mesh = build_mesh(
            &self.device, &self.allocator, self.queue, self.command_pool, pool, &shared, model,
            Some(textures as &dyn TextureSource), false, Mat4::IDENTITY, Vec4::ONE, Some(&d.skin), None,
            LayeredMaterials::Effect, self.world.as_ref().map(|w| &w.textures),
        );
        let mesh = self.with_pool(mesh, pool, "world: effect model", &d.path)?;
        let w = self.world.as_mut()?;
        let (min, max) = (Vec3::from_array(model.aabb_min), Vec3::from_array(model.aabb_max));
        let (center, radius) = ((min + max) * 0.5, (max - min).length() * 0.5);
        w.meshes.push(PropMesh { mesh, animator: None, center, radius });
        log::debug!("world: effect model {} uploaded", d.path);
        Some(w.meshes.len() - 1)
    }

    /// Upload the item models `pieces` a creature of model key `model` holds, as the set every unit placed with held
    /// key `key` poses (see [`Scene::set_world_units`]). Each is held at its attachment point of the creature's model;
    /// one the model lacks is left out, as a figure's is. Returns `false` while the creature's model is not uploaded
    /// yet (try again later), `true` once done or when it can never be (outside a world, a model with no skeleton).
    pub fn world_add_held(&mut self, key: String, model: &str, pieces: &[Piece], fs: &dyn TextureSource) -> bool {
        let Some(w) = &self.world else { return true };
        if w.held.contains_key(key.as_str()) {
            return true;
        }
        let Some(anim) = w.creatures.get(model) else {
            if w.models.contains_key(model) {
                log::debug!("world: held items {key}: model {model} has no skeleton to hold them");
                return true;
            }
            return false;
        };
        let pool = match create_descriptor_pool(&self.device, pieces.iter().map(|p| sets_needed(&p.model)).sum::<u32>() + 1) {
            Ok(p) => p,
            Err(e) => {
                log::warn!("world: held items {key}: {e}");
                return true;
            }
        };
        let body_skin0 = vec![Mat4::IDENTITY; anim.bones.len()];
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        let mut missed = false;
        let mut set = HeldSet { attachments: Vec::new(), points: HashMap::new(), states: HashMap::new(), objects: HashMap::new(), pool };
        for piece in pieces {
            let Some(points) = piece.hold else { continue };
            let Some(hold) = Hold::of(piece.side, points, |id| anim.points.get(&id).copied()) else {
                log::debug!("world: held items {key} (slot {}): {model} has none of {points:?}", piece.slot);
                continue;
            };
            // Such a costume does not sheathe: both its points are the drawn one (`costume::held_pieces`).
            let Some(anchor) = hold.at([false; 2]) else { continue };
            let bones = piece.model.bones.len().max(1);
            let init = anchored_skin(anchor, bones, &body_skin0);
            match self.build_character_mesh(&piece.model, Some(&init), None, LayeredMaterials::All, Some(fs), pool, Some(&w.textures)) {
                Ok(mesh) => {
                    held_points(&mut set.points, piece.slot, &piece.model, &hold);
                    held_states(&mut set.states, (piece.slot, piece.side), &piece.model, points, now_ms);
                    set.objects.extend(piece.object.clone().map(|object| ((piece.slot, piece.side), object)));
                    let driver = vec![None; bones];
                    set.attachments.push(Attachment { mesh, slot: piece.slot, driver, hold: Some(hold) });
                }
                Err(e) => {
                    missed |= crate::gpu_memory::is_shortage(&e);
                    crate::gpu_memory::log_failure("world: held items", &key, &e);
                }
            }
        }
        missed |= set.attachments.iter().any(|a| a.mesh.lacks);
        if set.attachments.is_empty() {
            unsafe { self.device.destroy_descriptor_pool(std::mem::take(&mut set.pool), None) };
        }
        log::debug!("world: held items {key} on {model}: {} pieces", set.attachments.len());
        if let Some(w) = &mut self.world {
            let key: Arc<str> = key.into();
            if missed {
                w.missed.push(key.clone());
            }
            w.held.insert(key, set);
        }
        true
    }

    /// The sky of the building's room the camera is in, by `WorldSky.tbl` id; `None` in the open air.
    pub fn world_eye_sky(&self) -> Option<u32> {
        let w = self.world.as_ref()?;
        w.places.rooms.sky(w.places.rooms.at(w.camera.eye)?)
    }

    /// The zone of the building's room `at` is in, by `WorldZone.tbl` id; `None` in the open air and where the room has
    /// none.
    pub fn world_room_zone(&self, at: Vec3) -> Option<u32> {
        let rooms = &self.world.as_ref()?.places.rooms;
        rooms.zone(rooms.at(at)?)
    }

    /// The skies that light the rooms near the camera, the nearest first.
    pub fn world_room_skies(&self) -> Vec<u32> {
        self.world.as_ref().map_or_else(Vec::new, |w| w.places.rooms.skies(w.camera.eye, w.view_distance))
    }

    /// The world's time of day in whole seconds from midnight, as the client's world frame gives it to its scene
    /// each frame (`FUN_1403e85d0`: the clock of 0x0845 truncated, to the scene's vtable `+0x70`). The sky's light
    /// and each sky model's place and tint are sampled again when it changes.
    pub fn world_set_time_of_day(&mut self, seconds: u32) {
        let Some(w) = &mut self.world else { return };
        if w.sky_time == seconds {
            return;
        }
        w.sky_time = seconds;
        w.relight();
    }


    /// A descriptor pool of `sets` sets for one model of the world, freed with its mesh ([`Scene::with_pool`]).
    pub(super) fn model_pool(&self, sets: u32) -> Option<vk::DescriptorPool> {
        self.world.as_ref()?;
        create_descriptor_pool(&self.device, sets).map_err(|e| crate::gpu_memory::log_failure("world:", "descriptor pool", &e)).ok()
    }

    /// `mesh` as the owner of the `pool` its sets are from, which goes at once when it could not be made (logged, as
    /// `what` of the kind `kind`).
    pub(super) fn with_pool(&self, mesh: Result<Mesh>, pool: vk::DescriptorPool, kind: &'static str, what: &str) -> Option<Mesh> {
        match mesh {
            Ok(mut mesh) => {
                mesh.pool = Some(pool);
                Some(mesh)
            }
            Err(e) => {
                unsafe { self.device.destroy_descriptor_pool(pool, None) };
                crate::gpu_memory::log_failure(kind, what, &e);
                None
            }
        }
    }

    /// The scene-wide layouts and fallbacks a mesh build draws on.
    pub(super) fn shared_sets(&self) -> SharedSets {
        SharedSets {
            set_layout: self.set_layout,
            skin_set_layout: self.skin_set_layout,
            material_set_layout: self.material_set_layout,
            sampler: self.sampler,
            white_set: self.white_set,
            white_view: self.white.view,
            identity_skin_set: self.identity_skin_set,
            legacy_material_set: self.legacy_material_set,
        }
    }
}

/// An upper bound on the descriptor sets [`build_mesh`] allocates for
/// `model`: a texture set and a material set per submesh, and a skin set.
pub(super) fn sets_needed(model: &Model) -> u32 {
    model.submeshes.len() as u32 * 2 + 1
}

/// The same of a figure: its body, its pieces and its two atlases.
pub(super) fn figure_sets(costume: &Costume) -> u32 {
    let pieces: u32 = costume.pieces.iter().map(|p| sets_needed(&p.model)).sum();
    sets_needed(&costume.body) + pieces + 2
}

/// How long a frame frees retired meshes and images for. **PROVISIONAL**: ours; the client's is not read.
const FREE_BUDGET: std::time::Duration = std::time::Duration::from_millis(3);

impl WorldView {
    /// Free the retired meshes no frame in flight draws any more, for [`FREE_BUDGET`] a frame: a place left behind has a
    /// thousand and more with their textures, which took a second and more to free in one frame. Call once per frame,
    /// after the renderer has waited on the frame's slot.
    pub(super) fn free_retired_meshes(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        let start = std::time::Instant::now();
        for (left, mut mesh) in std::mem::take(&mut self.retired_meshes) {
            if left <= 1 && start.elapsed() < FREE_BUDGET {
                mesh.destroy(device, allocator);
                let textures = self.textures.get_mut();
                for key in mesh.shared.drain(..) {
                    if let Some(image) = textures.release(&key) {
                        destroy_image(device, allocator, Some(image));
                        self.keeping.gone.textures.push(key);
                    }
                }
            } else {
                self.retired_meshes.push((left.saturating_sub(1), mesh));
            }
        }
        for (left, image) in std::mem::take(&mut self.retired_images) {
            if left <= 1 && start.elapsed() < FREE_BUDGET {
                destroy_image(device, allocator, Some(image));
            } else {
                self.retired_images.push((left.saturating_sub(1), image));
            }
        }
        self.skies.free_retired(device, allocator);
    }

    /// The textures its models share.
    pub(super) fn textures(&self) -> &RefCell<TextureCache> {
        &self.textures
    }

    /// Set 3, for rewriting its texture sampler.
    pub(super) fn lighting_set(&self) -> vk::DescriptorSet {
        self.lighting.lock().unwrap().set
    }

    pub(super) fn eye(&self) -> Vec3 {
        self.camera.eye
    }

    /// The skies' fog at the time of day.
    pub(super) fn sky_fog(&self) -> &SkyFog {
        &self.fog
    }

    /// The far plane, which leaves room for the camera behind the point the distances are from.
    fn far(&self) -> f32 {
        self.view_distance.max(self.far_distance) + (self.camera.eye - self.focus).length()
    }

    /// How far from the eye models are drawn: the view distance of the point the camera looks at.
    fn models_end(&self) -> f32 {
        self.view_distance + (self.camera.eye - self.focus).length()
    }

    /// This frame's camera, the items in range and the sky, with set 3
    /// written for them (see [`Scene::frame`]).
    ///
    /// `marked` are the units outlined, and the unit the player's figure stands for ([`Scene::set_outline`]).
    pub(super) fn frame<'a>(
        &'a self,
        character: Option<&'a Character>,
        marked: (&[u32], Option<u32>),
        aspect: f32,
        slot: usize,
    ) -> Frame<'a> {
        let camera = self.camera;
        let (far_plane, far) = (self.far(), self.models_end());
        let fog = super::fog::FogBlock::new(&self.fog, camera.eye, self.focus, self.view_distance, self.far_distance);
        let fog = fog.with_sky(&self.gradient);
        let off = |passes: u32| self.passes_off & passes != 0;
        let fog = if self.no_fog || self.eye_under_water || off(pass::FOG) { fog.clear() } else { fog };
        self.aspect.set(aspect);
        // Terrain and props wholly outside the view are not drawn.
        let frustum = Frustum::new(view_projection(&camera, aspect, WORLD_NEAR, far_plane));
        let mut items: Vec<(&Mesh, Mat4, vk::CullModeFlags, Option<SkinBinding>)> = Vec::new();
        // The items with a colour added to them, by index.
        let mut added: Vec<(usize, Vec4)> = Vec::new();
        let tint = |added: &mut Vec<(usize, Vec4)>, items: std::ops::Range<usize>, colour: Vec3, outline| {
            let colour = colour.extend(super::packed_outline(outline));
            if colour != Vec4::ZERO {
                added.extend(items.map(|i| (i, colour)));
            }
        };
        // The items drawn see-through, with their opacity.
        let mut faded: Vec<(usize, f32)> = Vec::new();
        let fade = |faded: &mut Vec<(usize, f32)>, items: std::ops::Range<usize>, opacity: f32| {
            if opacity < SEE_THROUGH {
                faded.extend(items.map(|i| (i, opacity)));
            }
        };
        // The props and the coloured units: how much of the sun each has, and its tint.
        let mut prop_light: Vec<(usize, Vec4)> = Vec::new();
        let coloured = |light: &mut Vec<(usize, Vec4)>, items: std::ops::Range<usize>, colour: Vec3| {
            if colour != Vec3::ONE {
                light.extend(items.map(|i| (i, Vec4::new(1.0, colour.x, colour.y, colour.z))));
            }
        };
        let mut outlined = Vec::new();
        let is_marked = |unit: u32| marked.0.contains(&unit);
        // The player's character, culled as on the stage (`Scene::frame`).
        if let (Some(c), Some(at), false) = (character, self.player, self.player_hidden) {
            items.push((&c.mesh, at, vk::CullModeFlags::BACK, None));
            let sheathed = c.sheathed();
            for att in c.attachments.iter().filter(|a| a.shown(sheathed)) {
                let cull = if att.slot == FACE_SLOT { vk::CullModeFlags::NONE } else { vk::CullModeFlags::BACK };
                items.push((&att.mesh, at, cull, None));
            }
            // **PROVISIONAL**: the colour goes to the attached models too, as the outline switch does (§3.1).
            tint(&mut added, 0..items.len(), self.player_added, None);
            coloured(&mut prop_light, 0..items.len(), self.player_tint);
            fade(&mut faded, 0..items.len(), self.player_opacity);
            if marked.1.is_some_and(is_marked) {
                outlined.extend(0..items.len());
            }
        }
        let mut seen = self.model_seen.borrow_mut();
        seen.resize(self.meshes.len(), false);
        let ground_start = items.len();
        for (id, mesh) in self.terrain.iter().filter(|_| !off(pass::LAND)) {
            if let Some(&(center, radius)) = self.terrain_bounds.get(id) {
                if !frustum.intersects_sphere(center, radius) {
                    continue;
                }
            }
            items.push((mesh, Mat4::IDENTITY, vk::CullModeFlags::NONE, None));
        }
        for (&id, land) in self.far_land.iter().filter(|_| !off(pass::FAR_LAND)) {
            if land.shows(id, self.focus, self.view_distance, &frustum) {
                items.push((&land.mesh, Mat4::IDENTITY, vk::CullModeFlags::NONE, None));
            }
        }
        // The list `update` made; before the first update after a change, a new one.
        let fresh;
        let places = if self.placements.is_some() {
            &self.places
        } else {
            fresh = list_places(self);
            &fresh
        };
        let numbers = places.rooms.number(camera.eye, far);
        // The rooms of the items in one, by item.
        let mut item_rooms: Vec<(usize, (u8, u8))> = Vec::new();
        let mut in_room = |items: std::ops::Range<usize>, room: Option<usize>| {
            if room.is_some() {
                item_rooms.extend(items.map(|i| (i, numbers.of(room))));
            }
        };
        if let Some(at) = self.player.filter(|_| !items.is_empty()) {
            in_room(0..items.len(), places.rooms.at(over_feet(at)));
        }
        // The props' and the units' models drawn with render states, by item.
        let mut stated: Vec<(usize, Cow<[Option<crate::particles::EffectSubmesh>]>)> = Vec::new();
        for p in places.props.iter().filter(|p| !off(p.pass())) {
            if (p.centre - camera.eye).length() - p.radius > far || !frustum.intersects_sphere(p.centre, p.radius) {
                continue;
            }
            seen[p.mesh] = true;
            prop_light.push((items.len(), p.light));
            let states = self.prop_states.get(&p.mesh).filter(|s| !s.2.is_empty());
            stated.extend(states.map(|s| (items.len(), Cow::Borrowed(s.2.as_slice()))));
            in_room(items.len()..items.len() + 1, p.room);
            items.push((&self.meshes[p.mesh].mesh, p.world, p.cull, None));
        }
        let ground = ground_start..items.len();
        // The other units, culled like props. **PROVISIONAL**: no back-face culling, as for props; the creature
        // models' winding has not been checked.
        for u in self.units.iter().filter(|u| u.shown) {
            let Some(&Some(i)) = self.models.get(&u.key) else { continue };
            let pm = &self.meshes[i];
            let center = u.world.transform_point3(pm.center);
            let radius = pm.radius * u.world.x_axis.truncate().length();
            if !u.acts && ((center - camera.eye).length() - radius > far || !frustum.intersects_sphere(center, radius)) {
                continue;
            }
            seen[i] = true;
            let pose = self.poses.get(&u.unit).filter(|p| p.key == u.key);
            let skin = pose.and_then(|p| p.body.as_ref()).map(SkinCopy::binding);
            let first = items.len();
            if let Some((states, pose)) = self.creature_states.get(&u.key).zip(pose) {
                let states = states.at_layers(&shares(&pose.state.layers, self.updated_ms));
                stated.extend((!states.is_empty()).then_some((first, Cow::Owned(states))));
            }
            // One that stands for a prop is lit, tinted and culled as the prop is.
            let prop = u.prop.and_then(|guid| places.bound.get(&guid));
            prop_light.extend(prop.map(|&(light, _)| (first, light)));
            let cull = if u.outline.is_some() || prop.is_some() { vk::CullModeFlags::BACK } else { vk::CullModeFlags::NONE };
            items.push((&pm.mesh, u.world, cull, skin));
            // The items it holds, culled with it, from its own pose only.
            let held = pose.and_then(|p| Some((p, self.held.get(p.held.as_ref()?)?)));
            if let Some((pose, held)) = held {
                for (att, piece) in held.attachments.iter().zip(&pose.pieces) {
                    let Some(piece) = piece else { continue };
                    items.push((&att.mesh, u.world, vk::CullModeFlags::BACK, Some(piece.binding())));
                }
            }
            if is_marked(u.unit) {
                outlined.extend(first..items.len());
            }
            tint(&mut added, first..items.len(), u.added, u.outline);
            if prop.is_none() {
                coloured(&mut prop_light, first..items.len(), u.tint);
            }
            fade(&mut faded, first..items.len(), u.opacity);
            in_room(first..items.len(), places.rooms.at(over_feet(u.world)));
        }
        // The humanoid units' figures, drawn like the player's.
        for u in self.units.iter().filter(|u| u.shown) {
            let Some(c) = self.characters.get(&u.key) else { continue };
            let world = u.world;
            let center = world.transform_point3(Vec3::Y * FIGURE_CENTRE_Y);
            let radius = FIGURE_RADIUS * world.x_axis.truncate().length();
            if !u.acts && ((center - camera.eye).length() - radius > far || !frustum.intersects_sphere(center, radius)) {
                continue;
            }
            // The unit's own pose, else the figure's shared one.
            let pose = self.poses.get(&u.unit).filter(|p| p.key == u.key);
            let body = pose.and_then(|p| p.body.as_ref()).map(SkinCopy::binding);
            let first = items.len();
            items.push((&c.mesh, world, vk::CullModeFlags::BACK, body));
            let sheathed = pose.map_or([true; 2], |p| p.state.actions.weapon.sheathed());
            for (i, att) in c.attachments.iter().enumerate().filter(|(_, a)| a.shown(sheathed)) {
                let cull = if att.slot == FACE_SLOT { vk::CullModeFlags::NONE } else { vk::CullModeFlags::BACK };
                let skin = pose.and_then(|p| p.pieces.get(i)?.as_ref()).map(SkinCopy::binding);
                items.push((&att.mesh, world, cull, skin));
            }
            tint(&mut added, first..items.len(), u.added, u.outline);
            coloured(&mut prop_light, first..items.len(), u.tint);
            fade(&mut faded, first..items.len(), u.opacity);
            in_room(first..items.len(), places.rooms.at(over_feet(u.world)));
            if is_marked(u.unit) {
                outlined.extend(first..items.len());
            }
        }
        let shadow = self.shadow_fit(aspect).map(|fit| super::shadow_pass::ShadowFrame {
            casters: self.casters(character, &fit, &mut seen),
            fit,
        });
        // The spell effect models' own meshes, each from its play's pose, each submesh drawn with its render state,
        // whose block goes into set 3 after the skies' matrices. **PROVISIONAL**: not culled, and with no back-face
        // culling, as for props; nor outlined with the unit that holds them, although the client marks every model
        // attached to a marked one (`FUN_1402f63f0`): their draws do not name the unit.
        let mut effect_items = Vec::new();
        let on_screen = |id: u64| id & EffectMeshDraw::ON_SCREEN != 0;
        let mut overlay = items.len()..items.len();
        for last in [false, true] {
            overlay.start = items.len();
            for (_, pose) in self.effect_poses.iter().filter(|(&id, _)| on_screen(id) == last) {
                effect_items.push((items.len(), &pose.states, &pose.skins));
                in_room(items.len()..items.len() + 1, places.rooms.at(over_feet(pose.world)));
                let cull = if pose.outline.is_some() { vk::CullModeFlags::BACK } else { vk::CullModeFlags::NONE };
                tint(&mut added, items.len()..items.len() + 1, Vec3::ZERO, pose.outline);
                items.push((&self.meshes[pose.mesh].mesh, pose.world, cull, Some(pose.skin.binding())));
            }
        }
        overlay.end = items.len();
        let (skies, clouds, sky_fog) = (self.skies.meshes(), self.skies.cloud_draws(), self.skies.fog_mesh());
        let (lighting_set, submeshes) = {
            let mut lighting = self.lighting.lock().unwrap();
            let mut worlds: Vec<Mat4> = items
                .iter()
                .map(|&(_, world, _, _)| world)
                .chain(skies.iter().map(|m| m.rotation))
                .chain(clouds.iter().map(|c| c.world))
                .collect();
            let capacity = lighting.capacity;
            let submeshes = effect_items
                .into_iter()
                .map(|(item, states, skins)| (item, states.as_slice(), skins.as_slice()))
                .chain(stated.iter().map(|(item, states)| (*item, &**states, [].as_slice())))
                .map(|(item, states, skins)| item_draw(item, states, skins, &mut worlds, capacity))
                .collect();
            lighting.fog = fog;
            lighting.clouds = if clouds.is_empty() {
                CloudBlock::NONE
            } else {
                CloudBlock::new(&self.cloud_light, self.fog.cloud_fog, self.focus)
            };
            lighting.lights.clear();
            self.gather_lights(places, &numbers, &frustum, far, &mut lighting.lights);
            lighting.grid = LightGrid::new(&lighting.lights, &camera, aspect, far);
            lighting.room_skies = numbers.skies.iter().map(|&sky| self.room_light(sky)).collect();
            self.tell_lights(places, &numbers, &lighting);
            let looks = ItemLooks { added: &added, props: &prop_light, rooms: &item_rooms, opacity: &faded };
            let offset = lighting.write(&self.light, shadow.as_ref().map(|s| &s.fit), &worlds, &looks, slot);
            ((lighting.set, offset), submeshes)
        };
        Frame {
            camera, items, ground, overlay, marked: outlined, faded: faded.into_iter().map(|(i, _)| i).collect(), submeshes, skies, clouds, sky_fog, shadow, lighting_set,
            near: WORLD_NEAR, far: far_plane, fog,
        }
    }

    /// The lights that may show in `frustum` no further than `far` from the eye: of the placed props, the structures,
    /// the units and the spell effects, each with the rooms it shines in, the nearest first. The client draws every light of each model it has
    /// in view (`FUN_140310f70`).
    fn gather_lights(&self, places: &Places, numbers: &Numbers, frustum: &Frustum, far: f32, lights: &mut Vec<LightBlock>) {
        let _s = crate::frame_profile::span("  lights: gather");
        let eye = self.camera.eye;
        let mut found: Vec<(f32, LightBlock)> = Vec::new();
        let in_view = |centre: Vec3, radius: f32| {
            (centre - eye).length() - radius <= far && frustum.intersects_sphere(centre, radius)
        };
        let mut shine = |mut light: LightBlock, room: Option<usize>| {
            let Some(extent) = light.extent() else { return };
            let (centre, radius) = extent.bounds();
            if in_view(centre, radius) {
                light.set_rooms(places.rooms.lit_by(&extent, room, numbers));
                found.push(((centre - eye).length() - radius, light));
            }
        };
        // What is not drawn lights nothing.
        for &(lamp, world, tint, room) in places.lamps.iter().filter(|_| self.passes_off & pass::PROPS == 0) {
            let lamp = &self.lamps[lamp];
            let scale = [world.x_axis, world.y_axis, world.z_axis].map(|a| a.truncate().length()).into_iter().fold(0.0, f32::max);
            if in_view(world.w_axis.truncate(), lamp.reach * scale) {
                lamp.posed.at(world, tint).for_each(|l| shine(l, room));
            }
        }
        for &(light, room) in places.rooms.lights() {
            shine(light, room);
        }
        for u in self.units.iter().filter(|u| u.shown) {
            let Some(lamp) = self.lamp_of.get(&u.key).map(|&i| &self.lamps[i]) else { continue };
            let room = places.rooms.at(over_feet(u.world));
            // One that stands for a prop has its colours.
            let tint = u.prop.and_then(|guid| places.bound.get(&guid)).map_or(Vec4::ONE, |(l, _)| l.yzw().extend(1.0));
            // On the unit's own pose, at the time of the sequence it plays. **PROVISIONAL**: one that is nothing but
            // lights is not posed by itself, and plays what a prop does whatever its unit's state.
            match self.poses.get(&u.unit).filter(|p| p.key == u.key && !p.skin.is_empty()) {
                Some(pose) => {
                    let time = pose.state.layers.last().map_or(0.0, |l| l.clip.track_time(self.updated_ms));
                    lamp.lights.pose(time, &pose.skin).at(u.world, tint).for_each(|l| shine(l, room));
                }
                None => lamp.posed.at(u.world, tint).for_each(|l| shine(l, room)),
            }
        }
        for &light in &self.effect_lights {
            shine(light, places.rooms.at(light.position.truncate()));
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        lights.extend(found.into_iter().map(|l| l.1));
    }

    /// How sky `id` lights a room of a building at the time of day; as the open air is lit until it is there.
    fn room_light(&self, id: u32) -> ModelLighting {
        let Some(sky) = self.skies.shown.iter().find(|s| s.id == id) else { return self.light };
        let mut lights = self.room_lights.borrow_mut();
        match lights.get(&id) {
            Some(&(time, light)) if time == self.sky_time => light,
            _ => {
                let light = sky.sky.model_lighting(self.sky_time);
                lights.insert(id, (self.sky_time, light));
                light
            }
        }
    }

    /// Every five seconds, log how many lights there are and how full the lists of the view's cells (with the frame
    /// profile), and what lights the point the camera looks at (`RUST_LOG=lights=debug`).
    fn tell_lights(&self, places: &Places, numbers: &Numbers, lighting: &SceneLighting) {
        static LAST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let now = self.updated_ms as u32 / 5000;
        if LAST.swap(now, std::sync::atomic::Ordering::Relaxed) == now {
            return;
        }
        if crate::frame_profile::enabled() {
            let (longest, entries) = lighting.grid.load();
            log::info!(target: "perf", "lights: {} in view of {} placed with {} rooms; a cell has {longest} at most, all {entries}",
                lighting.lights.len(), places.lamps.len() + places.rooms.lights().len(), places.rooms.len());
        }
        if !log::log_enabled!(target: "lights", log::Level::Debug) {
            return;
        }
        let room = places.rooms.at(self.focus + Vec3::Y);
        log::debug!(target: "lights", "{:.1} is in room {room:?} (number and sky {:?}) of sky {:?}; the eye's is {:?}",
            self.focus, numbers.of(room), room.and_then(|r| places.rooms.sky(r)), places.rooms.at(self.camera.eye));
        for l in lighting.lights.iter().filter(|l| l.at(self.focus) > 0.0) {
            log::debug!(target: "lights", "kind {} at {:.1}, colour {:.2}, reaches it with {:.2}{}",
                l.x.w, l.position.truncate(), l.colour.truncate(), l.at(self.focus), if l.colour.w > 0.0 { ", masked" } else { "" });
        }
    }

    /// Where the shadow map lies for this camera, with `draw.shadows` on.
    fn shadow_fit(&self, aspect: f32) -> Option<ShadowFit> {
        let s = self.shadows;
        s.on.then(|| ShadowFit::new(&self.camera, aspect, WORLD_NEAR, self.view_distance, s.map_size))
    }

    /// What is drawn into the shadow map: everything the light's reach holds, in view or not, posed as it is drawn.
    /// The player's figure does not cast while it is hidden, nor do the spell effects' models. **PROVISIONAL** for
    /// those: the client lists every model, but few of theirs are solid.
    fn casters<'a>(
        &'a self,
        character: Option<&'a Character>,
        fit: &ShadowFit,
        seen: &mut [bool],
    ) -> Vec<super::shadow_pass::Caster<'a>> {
        let mut casters: Vec<super::shadow_pass::Caster> = Vec::new();
        let (none, back) = (vk::CullModeFlags::NONE, vk::CullModeFlags::BACK);
        let piece_cull = |att: &Attachment| if att.slot == FACE_SLOT { none } else { back };
        // What is see-through casts none (`FUN_140310f70`).
        let shown = character.filter(|_| self.player_opacity >= SEE_THROUGH);
        if let (Some(c), Some(at), false) = (shown, self.player, self.player_hidden) {
            casters.push((&c.mesh, at, back, None));
            let sheathed = c.sheathed();
            casters.extend(c.attachments.iter().filter(|a| a.shown(sheathed)).map(|a| (&a.mesh, at, piece_cull(a), None)));
        }
        for (id, mesh) in self.terrain.iter().filter(|_| self.passes_off & pass::LAND == 0) {
            if self.terrain_bounds.get(id).is_none_or(|&(centre, radius)| fit.casts(centre, radius)) {
                casters.push((mesh, Mat4::IDENTITY, none, None));
            }
        }
        // As in `frame`, the props are listed from the first update on.
        let drawn = |p: &&ListedProp| p.casts && self.placements.is_some() && self.passes_off & p.pass() == 0;
        for p in self.places.props.iter().filter(drawn) {
            let mesh = &self.meshes[p.mesh].mesh;
            if !mesh.shadow_draws.is_empty() && fit.casts(p.centre, p.radius) {
                seen[p.mesh] = true;
                casters.push((mesh, p.world, p.cull, None));
            }
        }
        for u in self.units.iter().filter(|u| u.shown && u.opacity >= SEE_THROUGH) {
            let (centre, radius) = self.unit_sphere(&u.key, u.world);
            if !u.acts && !fit.casts(centre, radius) {
                continue;
            }
            let pose = self.poses.get(&u.unit).filter(|p| p.key == u.key);
            let body = pose.and_then(|p| p.body.as_ref()).map(SkinCopy::binding);
            if u.prop.and_then(|guid| self.places.bound.get(&guid)).is_some_and(|&(_, casts)| !casts) {
                continue;
            }
            if let Some(&Some(i)) = self.models.get(&u.key) {
                seen[i] = true;
                casters.push((&self.meshes[i].mesh, u.world, none, body));
                let held = pose.and_then(|p| Some((p, self.held.get(p.held.as_ref()?)?)));
                if let Some((pose, held)) = held {
                    let pieces = held.attachments.iter().zip(&pose.pieces);
                    casters.extend(pieces.filter_map(|(a, p)| Some((&a.mesh, u.world, back, Some(p.as_ref()?.binding())))));
                }
            }
            if let Some(c) = self.characters.get(&u.key) {
                casters.push((&c.mesh, u.world, back, body));
                let sheathed = pose.map_or([true; 2], |p| p.state.actions.weapon.sheathed());
                for (i, a) in c.attachments.iter().enumerate().filter(|(_, a)| a.shown(sheathed)) {
                    let skin = pose.and_then(|p| p.pieces.get(i)?.as_ref()).map(SkinCopy::binding);
                    casters.push((&a.mesh, u.world, piece_cull(a), skin));
                }
            }
        }
        casters
    }

    /// The sphere around what a unit drawn with `key` at `world` shows: its model's, or a figure's.
    fn unit_sphere(&self, key: &str, world: Mat4) -> (Vec3, f32) {
        let scale = world.x_axis.truncate().length();
        match self.models.get(key) {
            Some(&Some(i)) => (world.transform_point3(self.meshes[i].center), self.meshes[i].radius * scale),
            _ => (world.transform_point3(Vec3::Y * FIGURE_CENTRE_Y), FIGURE_RADIUS * scale),
        }
    }

    /// [`Scene::event_time`], `character` being the player's.
    fn event_time(&self, character: Option<&Character>, player: Option<u32>, delay: &EventDelay, seed: u16) -> f32 {
        let animator = if Some(delay.unit) == player {
            character.and_then(|c| c.animator.as_ref())
        } else {
            self.poses.get(&delay.unit).and_then(|pose| {
                let figure = self.characters.get(&pose.key).and_then(|c| c.animator.as_ref());
                figure.or_else(|| self.creatures.get(&pose.key))
            })
        };
        animator.and_then(|a| a.event_time(&delay.sequences, delay.event, seed)).unwrap_or(0.0)
    }

    /// Advance animated props and sky models (see [`Scene::update`]).
    pub(super) fn update(&mut self, elapsed_ms: f32, slot: usize) {
        let (eye, view) = (self.camera.eye, self.camera.view());
        let up = Vec3::new(view.x_axis.y, view.y_axis.y, view.z_axis.y);
        // A skinned model's skin buffer is shared by its placements: its
        // billboard bones face the camera from the first one found.
        if self.placements.is_none() {
            self.places = list_places(self);
            let mut placement = HashMap::new();
            for p in &self.places.props {
                placement.entry(p.mesh).or_insert(p.world);
            }
            self.placements = Some(placement);
        }
        let (placement, models) = (self.placements.as_ref().expect("made above"), &self.models);
        // A unit's model faces the camera from the first unit wearing it.
        let mut unit_placement: HashMap<usize, Mat4> = HashMap::new();
        for u in &self.units {
            if let Some(&Some(i)) = models.get(&u.key) {
                unit_placement.entry(i).or_insert(u.world);
            }
        }
        let span = crate::frame_profile::span("    update: models");
        // What of the props' models is to be posed, which is done below with the units.
        // A model the last frame did not draw is left as it was, once it has been posed: animating every loaded
        // model took about 4 ms a frame with 700 of them.
        let seen = self.model_seen.get_mut();
        seen.resize(self.meshes.len(), false);
        self.model_posed.resize(self.meshes.len(), 0);
        let mut animated: Vec<(usize, Mat4)> = Vec::new();
        for (i, pm) in self.meshes.iter_mut().enumerate() {
            // In view or not, so that a model's bones, lights and textures all play the same.
            pm.mesh.advance_play(elapsed_ms, self.sky_time);
            if let Some(animator) = &mut pm.animator {
                animator.play.advance(elapsed_ms, self.sky_time);
            }
            if !std::mem::take(&mut seen[i]) && self.model_posed[i] >= FIRST_POSES {
                continue;
            }
            self.model_posed[i] = self.model_posed[i].saturating_add(1).min(FIRST_POSES);
            if pm.animator.is_some() && pm.mesh.skin_buffer.is_some() || !pm.mesh.texture_animators.is_empty() {
                let world = placement.get(&i).or(unit_placement.get(&i)).copied().unwrap_or(Mat4::IDENTITY);
                animated.push((i, world));
            }
        }
        drop(span);
        for lamp in &mut self.lamps {
            lamp.play(elapsed_ms, self.sky_time);
        }
        for (states, play, now) in self.prop_states.values_mut() {
            play.advance(elapsed_ms, self.sky_time);
            *now = states.at_layers(&play.layers(elapsed_ms));
        }
        let span = crate::frame_profile::span("    update: figures");
        // A figure's shared pose is drawn only by a unit that has no pose of its own yet; with none, it is not made.
        let shared: std::collections::HashSet<&str> = self
            .units
            .iter()
            .filter(|u| !self.poses.get(&u.unit).is_some_and(|p| p.key == u.key && p.body.is_some()))
            .map(|u| &*u.key)
            .collect();
        for (key, c) in &mut self.characters {
            if !shared.contains(&**key) {
                continue;
            }
            let Some(anim) = &mut c.animator else { continue };
            anim.advance(elapsed_ms);
            let body_skin = anim.pose(elapsed_ms);
            write_character_pose(c, &body_skin, slot);
        }
        // Each unit's own pose: its play state swapped into its figure's animator for the play, advance and pose.
        // A one-shot plays first (its transition row, if any, before it), or again over the loop for a replay.
        drop(span);
        let span = crate::frame_profile::span("    update: units");
        if crate::frame_profile::enabled() && (elapsed_ms as u64 / 5000) != (self.updated_ms as u64 / 5000) {
            log::info!(target: "perf", "scene update: {} models, {} figures, {} creatures, {} unit poses, {} effect poses",
                self.meshes.len(), self.characters.len(), self.creatures.len(), self.poses.len(), self.effect_poses.len());
        }
        let from_ms = std::mem::replace(&mut self.updated_ms, elapsed_ms);
        // A unit out of view keeps its animation going (its state, and the events its sounds come from) but is not
        // posed: posing every unit the server told of cost about 20 ms a frame in a starting zone.
        let far = self.models_end();
        let frustum = Frustum::new(view_projection(&self.camera, self.aspect.get(), WORLD_NEAR, far));
        // One whose shadow may fall into view is posed too.
        let shadow = self.shadow_fit(self.aspect.get());
        // The units by the animator that plays them (a figure's or a creature model's): a unit swaps its own state
        // into that animator to be posed, so the units of one animator are posed in turn, and the animators'
        // groups side by side.
        let mut groups: Vec<PoseGroup> = Vec::new();
        let mut group_of: HashMap<&str, Option<usize>> = HashMap::new();
        for (key, c) in &mut self.characters {
            // A figure with no animator poses nothing, whatever creature model has its key.
            let index = c.animator.as_mut().map(|anim| {
                groups.push(PoseGroup { anim, figure: Some(c.attachments.as_slice()), jobs: Vec::new(), in_view: 0 });
                groups.len() - 1
            });
            group_of.insert(&**key, index);
        }
        for (key, anim) in &mut self.creatures {
            group_of.entry(&**key).or_insert_with(|| {
                groups.push(PoseGroup { anim, figure: None, jobs: Vec::new(), in_view: 0 });
                Some(groups.len() - 1)
            });
        }
        for (&unit, pose) in &mut self.poses {
            let Some(&Some(group)) = group_of.get(&*pose.key) else { continue };
            let scale = pose.world.x_axis.truncate().length();
            let (centre, radius) = match self.models.get(&pose.key) {
                Some(&Some(i)) => (pose.world.transform_point3(self.meshes[i].center), self.meshes[i].radius * scale),
                _ => (pose.world.transform_point3(Vec3::Y * FIGURE_CENTRE_Y), FIGURE_RADIUS * scale),
            };
            let radius = radius * POSE_MARGIN;
            let in_view = (centre - eye).length() - radius <= far && frustum.intersects_sphere(centre, radius)
                || shadow.is_some_and(|fit| fit.casts(centre, radius));
            // The first pose is always made: the unit's attachment points are read from it.
            let posed = in_view || pose.acts || pose.skin.is_empty();
            groups[group].in_view += usize::from(posed);
            groups[group].jobs.push(PoseJob { unit, pose, posed });
        }
        groups.retain(|g| !g.jobs.is_empty());
        let ctx = PoseContext {
            elapsed_ms,
            from_ms,
            slot,
            eye,
            up,
            transitions: &self.transitions,
            bones: self.bones.as_ref(),
            held: &self.held,
        };
        let posed: usize = groups.iter().map(|g| g.in_view).sum();
        // All of it is independent of one another, so shared between threads. The largest groups first, then the models:
        // the threads take them in order.
        groups.sort_by_key(|g| std::cmp::Reverse(g.in_view));
        let mut work: Vec<PoseWork> = groups.into_iter().map(|g| PoseWork::Units(g, Vec::new())).collect();
        let mut animated = animated.into_iter().peekable();
        work.extend(self.meshes.iter_mut().enumerate().filter_map(|(i, pm)| {
            Some(PoseWork::Model(pm, animated.next_if(|&(at, _)| at == i)?.1))
        }));
        // `OPENSTAR_POSE_THREADS=<n>` fixes the count whatever the number of units, to compare.
        static FORCED: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
        let forced = *FORCED.get_or_init(|| std::env::var("OPENSTAR_POSE_THREADS").ok().and_then(|v| v.parse().ok()));
        let threads = forced.map_or_else(crate::workers::available, |n| n.clamp(1, 64));
        if crate::frame_profile::enabled() && (elapsed_ms as u64 / 5000) != (from_ms as u64 / 5000) {
            log::info!(target: "perf", "scene update: {posed} units posed on {threads} thread(s)");
        }
        crate::workers::for_each(&mut work, threads, |work| match work {
            PoseWork::Units(group, events) => group.run(&ctx, events),
            PoseWork::Model(pm, world) => {
                pm.mesh.animate_textures(elapsed_ms, slot);
                let stride = pm.mesh.skin_stride;
                if let (Some(anim), Some(buf)) = (&pm.animator, &mut pm.mesh.skin_buffer) {
                    write_skin_buffer(buf, slot, stride, &anim.pose_facing(elapsed_ms, *world, eye, up));
                }
            }
        });
        for work in work {
            if let PoseWork::Units(_, events) = work {
                self.events.extend(events);
            }
        }
        drop(span);
        self.place_attached();
        let span = crate::frame_profile::span("    update: effects");
        for pose in self.effect_poses.values_mut() {
            write_skin_buffer(&mut pose.skin.buffer, slot, pose.skin.stride, &pose.matrices);
        }
        drop(span);
        self.skies.animate(elapsed_ms, self.sky_time, up, slot);
    }

    /// Place the units that hang on another at its attachment point as it was just posed (`FUN_140459330`): the point's own
    /// turn is theirs. One whose unit is not there or lacks the point stays where it was.
    fn place_attached(&mut self) {
        let point = |w: &Self, parent: u32, id: u16| {
            let pose = w.poses.get(&parent)?;
            let figure = w.characters.get(&pose.key).and_then(|c| c.animator.as_ref());
            let anim = figure.or_else(|| w.creatures.get(&pose.key))?;
            Some(pose.world * anim.point(&pose.skin, id, (0, 0), [true; 2])?)
        };
        if let Some(at) = self.player_hangs.and_then(|(parent, id)| point(self, parent, id)) {
            self.player = Some(at);
        }
        for i in 0..self.units.len() {
            let Some((parent, id)) = self.units[i].attached else { continue };
            let place = point(self, parent, id);
            let unit = self.units[i].unit;
            if let (Some(place), Some(pose)) = (place, self.poses.get_mut(&unit)) {
                pose.world = place;
            }
            if let Some(pose) = self.poses.get(&unit) {
                self.units[i].world = pose.world;
            }
        }
    }

    /// The light of the skies at the time of day, their fog, their dome's bands, the clouds' light, their models' places and
    /// their colour correction: the only place that sets them, as both the clock and the skies' weights change them. They
    /// add up as in the client ([`blend`], `spec/rules/weather.md` §4).
    pub(super) fn relight(&mut self) {
        if self.skies.shown.is_empty() {
            return;
        }
        let shown = &self.skies.shown;
        let skies: Vec<(&Sky, _)> = shown.iter().map(|s| (&*s.sky, s.weights)).collect();
        let sum = blend(&skies, self.skies.over, self.sky_time);
        (self.light, self.fog, self.gradient, self.cloud_light) = (sum.light, sum.fog, sum.dome, sum.clouds);
        // The cubes do not change over the day, so they are added up again only when the shares do.
        let parts = || shown.iter().zip(&sum.color_luts).filter(|p| *p.1 > 0.0);
        let made_of: Vec<(u32, f32)> = parts().map(|(s, &share)| (s.id, share)).collect();
        if made_of != self.lut_parts {
            let cubes: Vec<_> = parts().filter_map(|(s, &share)| Some((s.sky.color_lut.as_ref()?, share))).collect();
            self.color_lut = (!cubes.is_empty()).then(|| Arc::new(ColorLut::composite(&cubes)));
            self.lut_parts = made_of;
        }
        self.skies.place(self.sky_time, &sum.models);
    }

    pub(super) fn color_lut(&self) -> Option<&Arc<ColorLut>> {
        self.color_lut.as_ref()
    }

    pub(super) fn post_process(&self) -> PostProcess {
        self.light.post
    }
}

/// The place that tells what room something standing at `world` is in: a little over its feet, which are on the floor.
fn over_feet(world: Mat4) -> Vec3 {
    world.w_axis.truncate() + Vec3::Y
}

/// The model time each of a unit's sequences is at, at scene time `now_ms`, and its weight, oldest first.
fn shares(layers: &[Layer], now_ms: f32) -> Vec<crate::particles::Layer> {
    layers.iter().map(|l| (l.clip.track_time(now_ms), l.weight(now_ms))).collect()
}

/// What posing a unit reads besides its own state.
struct PoseContext<'a> {
    elapsed_ms: f32,
    from_ms: f32,
    slot: usize,
    eye: Vec3,
    up: Vec3,
    transitions: &'a HashMap<(u16, u16), u16>,
    bones: Option<&'a BonePriorities>,
    held: &'a HashMap<Arc<str>, HeldSet>,
}

/// A unit to animate, and whether to pose it too (it is in view, or has never been posed).
struct PoseJob<'a> {
    unit: u32,
    pose: &'a mut UnitPose,
    posed: bool,
}

/// A piece of [`WorldView::update`]'s posing.
enum PoseWork<'a> {
    /// The units of one animator, and the (unit, model event)s they came to.
    Units(PoseGroup<'a>, Vec<(u32, ModelCue)>),
    /// A model as its placements share it, and the one its billboard bones face from.
    Model(&'a mut PropMesh, Mat4),
}

/// The units one animator plays: a figure's, with the figure's pieces, or a creature model's, whose units each
/// name the items they hold.
struct PoseGroup<'a> {
    anim: &'a mut Animator,
    figure: Option<&'a [Attachment]>,
    jobs: Vec<PoseJob<'a>>,
    in_view: usize,
}

impl PoseGroup<'_> {
    /// Each unit's own pose: its play state swapped into the animator for the play, advance and pose. A one-shot
    /// plays first (its transition row, if any, before it), or again over the loop for a replay. `events` gets
    /// the (unit, model event)s its sequences came to.
    fn run(&mut self, ctx: &PoseContext, events: &mut Vec<(u32, ModelCue)>) {
        let (elapsed_ms, slot) = (ctx.elapsed_ms, ctx.slot);
        let anim = &mut *self.anim;
        for PoseJob { unit, pose, posed } in &mut self.jobs {
            let unit = *unit;
            let attachments = self.figure.unwrap_or_else(|| {
                let held = pose.held.as_ref().and_then(|k| ctx.held.get(k));
                held.map_or(&[][..], |h| h.attachments.as_slice())
            });
            anim.swap_state(&mut pose.state);
            if let Some(bones) = ctx.bones {
                anim.tell_weapon(&pose.weapon, elapsed_ms, bones);
            }
            anim.turn(&pose.turn, elapsed_ms, ctx.bones);
            let dead = !pose.death.is_empty();
            match pose.one_shot.take() {
                // A unit first drawn dead lies there; one that dies plays it.
                _ if dead => {
                    if let (true, Some(bones)) = (pose.was_dead != Some(true), ctx.bones) {
                        anim.die(&pose.death, elapsed_ms as u32 as u16, elapsed_ms, pose.was_dead.is_none(), bones);
                        pose.was_dead = Some(true);
                    }
                }
                Some((one_shot, true)) => {
                    anim.interject(&one_shot, &pose.sequences, elapsed_ms);
                }
                one_shot => {
                    let lead_in = one_shot.and_then(|(ids, _)| ids.into_iter().find(|&id| anim.sequence(id).is_some()));
                    anim.play(&pose.sequences, elapsed_ms, ctx.transitions, lead_in, pose.blend_ms);
                }
            }
            if !dead {
                pose.was_dead = Some(false);
            }
            anim.advance_hearing(ctx.from_ms, elapsed_ms, |event| events.push((unit, event)));
            if !*posed {
                anim.swap_state(&mut pose.state);
                continue;
            }
            let mut body_skin = anim.pose(elapsed_ms);
            anim.swap_state(&mut pose.state);
            let sheathed = pose.state.actions.weapon.sheathed();
            if anim.full_matrices {
                billboard_bones(&mut body_skin, &anim.bones, pose.world, ctx.eye, ctx.up);
            }
            if let Some(body) = &mut pose.body {
                write_skin_buffer(&mut body.buffer, slot, body.stride, &body_skin);
            }
            for (att, piece) in attachments.iter().zip(&mut pose.pieces) {
                if let Some(piece) = piece {
                    write_skin_buffer(&mut piece.buffer, slot, piece.stride, &att.pose(&body_skin, sheathed));
                }
            }
            pose.skin = body_skin;
        }
    }
}

/// A tile's terrain bounding sphere (its vertices are in world space).
fn terrain_bounds(tile: &LoadedTile) -> (Vec3, f32) {
    let mut min = Vec3::splat(f32::MAX);
    let mut max = Vec3::splat(f32::MIN);
    for v in &tile.terrain.vertices {
        let p = Vec3::from_array(v.position);
        min = min.min(p);
        max = max.max(p);
    }
    if min.x > max.x {
        return (Vec3::ZERO, f32::MAX);
    }
    ((min + max) * 0.5, (max - min).length() * 0.5)
}

impl Scene {
    /// Upload the ground layers `tile` names that no tile brought before.
    fn upload_ground(&mut self, tile: &LoadedTile) {
        for layer in &tile.layers {
            if self.world.as_ref().is_none_or(|w| w.ground.contains_key(&layer.id)) {
                continue;
            }
            let image = layer.colour.as_ref().and_then(|colour| {
                GpuImage::upload(
                    &self.device, &self.allocator, self.queue, self.command_pool, colour, "world.ground",
                )
                .map_err(|e| crate::gpu_memory::log_failure("world: ground layer", &layer.id.to_string(), &e))
                .ok()
            });
            // One there was no memory for is tried again with the next tile that has it.
            if image.is_none() && layer.colour.is_some() {
                continue;
            }
            if let Some(w) = &mut self.world {
                let (meters_per_tile, second_material) = (layer.meters_per_tile, layer.second_material);
                w.ground.insert(layer.id, GroundTexture { image, meters_per_tile, second_material });
            }
        }
    }

    /// Upload a tile's terrain as one static mesh in world space, drawn
    /// opaque through the shader's terrain path (`scene.wgsl`, `light_dir.w`
    /// = 3), one draw per cell. Set 2 carries the cell's four layer colour
    /// maps (t0..t3), the tile's blend and colour map atlases (t4, t5) and the
    /// layers' tiling (`uv_scale`); each distinct set of four layers in the
    /// tile gets one set.
    fn build_terrain(&mut self, tile: &LoadedTile) -> Result<Mesh> {
        let terrain = &tile.terrain;
        let mut combos: Vec<[u32; 4]> = Vec::new();
        for cell in &terrain.cells {
            if !combos.contains(&cell.layers) {
                combos.push(cell.layers);
            }
        }
        let pool = self.model_pool(combos.len() as u32).ok_or_else(|| anyhow!("no descriptor pool"))?;
        self.build_terrain_mesh(tile, &combos, pool)
            .map(|mesh| Mesh { pool: Some(pool), ..mesh })
            .inspect_err(|_| unsafe { self.device.destroy_descriptor_pool(pool, None) })
    }

    /// [`Scene::build_terrain`]'s mesh, with the sets of the tile's `combos` of layers from `pool`.
    fn build_terrain_mesh(&self, tile: &LoadedTile, combos: &[[u32; 4]], pool: vk::DescriptorPool) -> Result<Mesh> {
        let terrain = &tile.terrain;
        let shared = self.shared_sets();
        let (device, allocator) = (&self.device, &self.allocator);
        let mut making = Making::new(device, allocator, None);
        let w = self.world.as_ref().ok_or_else(|| anyhow!("no world"))?;

        let side = world::TILE_MAP_SIDE as u32;
        let upload = |rgba: &[u8], name: &str| {
            GpuImage::upload_rgba(device, allocator, self.queue, self.command_pool, side, side, rgba, name)
        };
        for (rgba, name) in [(&tile.maps.blend, "world.blend"), (&tile.maps.colour, "world.colour")] {
            making.images.push(upload(rgba, name)?);
        }

        let mut uniforms = vec![0u8; combos.len() * MATERIAL_UNIFORM_STRIDE];
        let mut sets = Vec::with_capacity(combos.len());
        for (i, combo) in combos.iter().enumerate() {
            let mut views = [shared.white_view; MATERIAL_VIEWS];
            let mut material = MaterialUniform::LEGACY;
            for (k, id) in combo.iter().enumerate() {
                let Some(g) = w.ground.get(id) else { continue };
                if let Some(img) = &g.image {
                    views[k] = img.view;
                }
                material.height_scale[k] = g.second_material;
                if g.meters_per_tile > 0.0 {
                    material.uv_scale[k] = 1.0 / g.meters_per_tile;
                }
            }
            views[4] = making.images[0].view;
            views[5] = making.images[1].view;
            let offset = i * MATERIAL_UNIFORM_STRIDE;
            let bytes = bytemuck_cast(std::slice::from_ref(&material));
            uniforms[offset..offset + bytes.len()].copy_from_slice(bytes);
            sets.push((offset, views));
        }
        making.buffers.push(upload_buffer(
            device, allocator, &uniforms, vk::BufferUsageFlags::UNIFORM_BUFFER, "world.terrain.material",
        )?);
        let constants = making.buffers[0].buffer;
        let sets: Vec<vk::DescriptorSet> = sets
            .into_iter()
            .map(|(offset, views)| {
                allocate_material_set(device, pool, shared.material_set_layout, constants, offset as u64, views)
            })
            .collect::<Result<_>>()?;

        making.buffers.push(device_buffer(
            device, allocator, self.command_pool, bytemuck_cast(&tile.gpu_vertices.0),
            vk::BufferUsageFlags::VERTEX_BUFFER, "world.terrain.vertices",
        )?);
        making.buffers.push(device_buffer(
            device, allocator, self.command_pool, bytemuck_cast(&terrain.indices), vk::BufferUsageFlags::INDEX_BUFFER,
            "world.terrain.indices",
        )?);
        let draws = terrain
            .cells
            .iter()
            .map(|cell| DrawCall {
                first_index: cell.first_index,
                index_count: cell.index_count,
                vertex_offset: 0,
                descriptor_set: shared.white_set,
                params: [0.0; 4],
                glow: [0.0; 2],
                uv_scale: 1.0,
                two_sided: false,
                submesh: 0,
                decal: false,
                skin: None,
                material_set: sets[combos.iter().position(|c| *c == cell.layers).unwrap_or(0)],
                layered: false,
            })
            .collect();
        let cells = terrain.cells.iter().map(|cell| super::shadow_pass::cell_sphere(terrain, cell)).collect();
        let [material_buffer, vertex_buffer, index_buffer] = std::array::from_fn(|_| making.buffers.remove(0));
        Ok(Mesh {
            vertex_buffer,
            index_buffer,
            textures: std::mem::take(&mut making.images),
            shared: Vec::new(),
            lacks: false,
            pool: None,
            opaque_draws: draws,
            alpha_draws: Vec::new(),
            additive_draws: Vec::new(),
            modulate_draws: Vec::new(),
            shadow_draws: super::shadow_pass::terrain_casters(terrain),
            billboard: false,
            anchor: Vec3::ZERO,
            rotation: Mat4::IDENTITY,
            tint: Vec4::ONE,
            skin_set: shared.identity_skin_set,
            skin_buffer: None,
            skin_stride: 0,
            material_buffer: Some(material_buffer),
            material_stride: 0,
            texture_animators: Vec::new(),
            dome: false,
            terrain: true,
            far_land: false,
            cells,
        })
    }
}

/// The colour the client multiplies the minimap's tiles by (`FUN_1406be680`, `spec/rules/minimap-window.md` §4): the
/// square root of the sky's light on what faces straight up, or of a grey when that is next to none.
/// **PROVISIONAL**: the vector the client adds to the harmonics (`+0x90` of the frame's lighting) is taken to be the
/// light's colour, which stands before the sun's own (`+0xa0`).
fn minimap_tint(light: &ModelLighting) -> [f32; 3] {
    let sh = openstar_vfs::sky::evaluate_sh(&light.sh, [0.0, 1.0, 0.0]);
    let mut c: [f32; 3] = std::array::from_fn(|i| sh[i] + light.light_colour[i]);
    if c.iter().map(|v| v * v).sum::<f32>() <= 0.0289 {
        c = [0.4; 3];
    }
    c.map(|v| v.max(0.0).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_minimap_takes_the_skys_light_from_above() {
        let light = |ambient: f32, light_colour: [f32; 3]| ModelLighting {
            sh: std::array::from_fn(|i| if i == 0 { [ambient / 0.282_094_8; 3] } else { [0.0; 3] }),
            dome_sh: [[0.0; 3]; SH_COEFFICIENTS],
            light_dir: [0.0, 1.0, 0.0],
            light_colour,
            sun_colour: [0.0; 3],
            post: PostProcess::NEUTRAL,
        };
        let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4);
        assert!(near(minimap_tint(&light(0.25, [0.0; 3])), [0.5; 3]));
        assert!(near(minimap_tint(&light(0.25, [0.11, 0.0, 0.39])), [0.6, 0.5, 0.8]));
        // Darker than 0.17 all told is a grey.
        assert!(near(minimap_tint(&light(0.05, [0.0; 3])), [0.4f32.sqrt(); 3]));
        assert!(!near(minimap_tint(&light(0.1, [0.0; 3])), [0.4f32.sqrt(); 3]));
    }
}
