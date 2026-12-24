//! The actors of the PreGame stage ([`openstar_lua::stage`]) and the place they stand in: their models, uploaded as
//! they come up, posed by the sequences the scripts play, hung from one another and seen by the camera a script
//! attached. `spec/rules/screen-model-stage.md`.
//!
//! The map's props and skies are those of [`backdrop::PREGAME_WORLD_ID`]: the ones around each of the scripts' places
//! are read as the scene is built, and a sky the camera comes under elsewhere, or at another time of day, when it does.
//!
//! **PROVISIONAL**:
//! - The followers are placed in the order they hang, where the client goes by the scripts' numbers and leaves one a
//!   frame behind a leader with a higher number.
//! - A light model (`CC_LIT_*`) goes over to its next sequence at once, where the client blends the two as it does the
//!   bones. `spec/rules/model-lights.md`.
//! - An actor under the mouse is found by the triangles drawn of it, but for what it holds; how closely the client's
//!   ray fits a model (`FUN_14004c4f0`, the map's `+0x1a8`) was not read.
//! - Only slot 0 is shown; no stock script plays another.
//! - A model's camera gives no clip planes: the scripts' stay (the client takes the model's own, `FUN_1402fc550`).

use std::collections::HashSet;
use std::rc::Rc;

use openstar_lua::stage::{Actor, ActorId, Body, Play, Stage, View as StageCameraView};

use super::*;
use crate::costume::Appearance;
use crate::lights::{ModelLights, MAX_LIGHTS};
use crate::loader::{CostumeLoader, Lookup};
use crate::outline::OutlineDraw;
use crate::particles::{EffectSubmesh, FxModel, FxSims, MeshPose, MeshStates};
use crate::stage::{appearance, PosedActor, Sequences, StageModels};

/// How far around an actor's own place its model may reach, m, for leaving out the ones the camera does not see.
const REACH: f32 = 6.0;
/// Skies kept beside the ones read at the start.
const EXTRA_SKIES: usize = 2;

/// A sky of the stage's map at a time of day.
pub(super) struct StageSky {
    id: u32,
    time: u32,
    pub(super) meshes: Vec<Mesh>,
    animators: Vec<Option<PropAnimator>>,
    pub(super) light: ModelLighting,
    pool: vk::DescriptorPool,
}

/// An actor's model as the scene has it.
struct ActorModel {
    /// A file actor's rig.
    rig: Option<Rc<Rig>>,
    /// The lights it carries, and those that shine this frame.
    lights: Option<ModelLights>,
    lit: Vec<LightBlock>,
    /// What is drawn of it, and for a figure what it wears.
    drawn: Option<Character>,
    look: Option<Appearance>,
    /// A file actor's render states, and what they make of its submeshes this frame.
    states: Option<MeshStates>,
    submeshes: Vec<Option<EffectSubmesh>>,
    /// Its particle effects, as they are.
    fx: Option<(Arc<FxModel>, FxSims)>,
    /// Nothing more of it is on the way.
    complete: bool,
    sequences: Option<Rc<Sequences>>,
    weapon: u32,
    /// The box around it, standing, with room for its other poses; and its body's triangles, then each of its pieces',
    /// for the mouse.
    bounds: (Vec3, Vec3),
    shapes: Vec<SkinnedShape>,
    /// What plays in slot 0, and the play it was begun by.
    clip: Option<Clip>,
    serial: u64,
    world: Mat4,
    /// The bones of a figure's points (`ModelAttachment` id).
    point_bones: Vec<(u16, usize)>,
    /// Its points in model space, and the matrices it is drawn with.
    points: Vec<(u16, Mat4)>,
    skin: Option<Vec<Mat4>>,
    /// The camera sees it.
    seen: bool,
}

/// A prop's material states, their clock and what its submeshes draw with.
type PropStates = (MeshStates, (f32, f32), Vec<Option<EffectSubmesh>>);

/// The stage as the scene shows it.
#[derive(Default)]
pub(super) struct StageView {
    actors: HashMap<ActorId, ActorModel>,
    retired: Vec<(u8, Character)>,
    pub(super) skies: Vec<StageSky>,
    /// Of the props that have render states, by mesh: those, when their sequence starts and how long it is, ms, and
    /// what the states make of the submeshes this frame.
    prop_states: HashMap<usize, PropStates>,
    retired_skies: Vec<(u8, StageSky)>,
    sky: Option<usize>,
    /// Skies that could not be read.
    missing: HashSet<(u32, u32)>,
    /// The skies the map has at a chunk's place, as last looked up.
    place: Option<((i32, i32), Option<u32>)>,
    camera: Option<CameraPose>,
    near: f32,
    far: f32,
    hovered: Option<ActorId>,
}

impl ActorModel {
    fn new() -> ActorModel {
        ActorModel {
            rig: None,
            lights: None,
            lit: Vec::new(),
            drawn: None,
            look: None,
            states: None,
            submeshes: Vec::new(),
            fx: None,
            complete: false,
            sequences: None,
            weapon: 0,
            bounds: (Vec3::ZERO, Vec3::ZERO),
            shapes: Vec::new(),
            clip: None,
            serial: 0,
            world: Mat4::IDENTITY,
            point_bones: Vec::new(),
            points: Vec::new(),
            skin: None,
            seen: false,
        }
    }

    /// Begin `play`, which the stage says began at `began` ms.
    fn play(&mut self, play: &Play, began: f32, now_ms: f32) {
        let Some(a) = self.sequences.as_ref().and_then(|s| s.pick(play, self.weapon)).copied() else { return };
        let first = self.clip.is_none();
        self.serial = play.serial;
        let clip = Clip::played(&a, play, began);
        // One of no length holds a pose, and is started over with every blend.
        if self.clip.is_some_and(|c| c.id == clip.id && c.duration_ms == 0.0 && clip.duration_ms == 0.0) {
            return;
        }
        self.clip = Some(clip);
        if let Some(anim) = self.drawn.as_mut().and_then(|c| c.animator.as_mut()) {
            // `FUN_1402f80c0`: at once at speed 0, and faster with the speed past 1.
            let blend = if first || clip.speed == 0.0 { 0.0 } else { f32::from(a.blend_ms) / clip.speed.abs().max(1.0) };
            anim.begin(clip, blend, now_ms);
        }
    }

    /// Light its lights, once it stands where it is this frame.
    fn shine(&mut self, now_ms: f32) {
        self.lit.clear();
        let (Some(rig), Some(lights)) = (&self.rig, &self.lights) else { return };
        let time = self.clip.map_or(0.0, |c| c.track_time(now_ms));
        self.lit = lights.at(time, self.world, &rig.pose(time));
    }

    /// Pose the rig of a file's actor: its points.
    fn pose_rig(&mut self, now_ms: f32) {
        let Some(rig) = &self.rig else { return };
        let pose = rig.pose(self.clip.map_or(0.0, |c| c.track_time(now_ms)));
        self.points.clear();
        self.points.extend(rig.model.attachments.iter().filter_map(|a| Some((a.id, *pose.get(a.bone)?))));
    }

    /// Pose what is drawn, as the camera at `eye` sees it.
    fn pose_drawn(&mut self, now_ms: f32, eye: Vec3, up: Vec3) {
        let Some(c) = &mut self.drawn else { return };
        let Some(anim) = &mut c.animator else { return };
        anim.advance(now_ms);
        let mut skin = anim.pose(now_ms);
        if self.rig.is_some() {
            billboard_bones(&mut skin, &c.body_bones, self.world, eye, up);
        } else {
            // A point is its bone's skinning matrix, as on a rig ([`Rig::pose`]): the sequences move some of them
            // (`SpellMisc01`, which the line-up's names hang from). One whose bone has no inverse bind of its own goes
            // by the bone it hangs from.
            let point = |&(id, bone): &(u16, usize)| {
                let own = c.body_bones.get(bone).filter(|b| Mat4::from_cols_array(&b.inverse_bind).determinant() != 0.0);
                let at = match own {
                    Some(_) => *skin.get(bone)?,
                    None => anim.points.get(&id).and_then(|&(bone, at)| Some(*skin.get(bone)? * at))?,
                };
                Some((id, at))
            };
            self.points.clear();
            self.points.extend(self.point_bones.iter().filter_map(point));
        }
        self.skin = Some(skin);
    }

    /// How far along `o + d·t`, t in 0..=1, in its own space, the figure is met as it is posed.
    fn hit(&self, o: Vec3, d: Vec3) -> Option<f32> {
        box_hit(self.bounds, o, d)?;
        let (c, skin) = (self.drawn.as_ref()?, self.skin.as_ref()?);
        let sheathed = c.sheathed();
        let body = self.shapes.first().and_then(|s| s.hit(skin, o, d));
        let pieces = c.attachments.iter().zip(self.shapes.iter().skip(1)).filter(|(a, _)| a.hold.is_none());
        let pieces = pieces.filter_map(|(a, s)| s.hit(&a.pose(skin, sheathed), o, d));
        pieces.chain(body).reduce(f32::min)
    }

    fn point(&self, id: u32) -> Option<Mat4> {
        self.points.iter().find(|(p, _)| u32::from(*p) == id).map(|(_, at)| *at)
    }
}

/// A model's triangles, posed only when the mouse is about.
struct SkinnedShape {
    vertices: Vec<(Vec3, [u16; 4], [f32; 4])>,
    indices: Vec<u32>,
}

impl SkinnedShape {
    fn new(model: &Model) -> SkinnedShape {
        // Only what is drawn: the geosets that are off have left the submeshes.
        let drawn = model.submeshes.iter().filter_map(|s| {
            let first = s.start_index as usize;
            let of = model.indices.get(first..first + s.index_count as usize)?;
            Some(of.iter().map(|i| i + s.start_vertex))
        });
        SkinnedShape {
            vertices: model.vertices.iter().map(|v| (Vec3::from_array(v.position), v.bone_indices, v.bone_weights)).collect(),
            indices: drawn.flatten().collect(),
        }
    }

    fn hit(&self, skin: &[Mat4], o: Vec3, d: Vec3) -> Option<f32> {
        let posed = |&(at, bones, weights): &(Vec3, [u16; 4], [f32; 4])| -> Vec3 {
            let shares = bones.into_iter().zip(weights).filter(|&(_, w)| w != 0.0);
            shares.map(|(b, w)| skin.get(usize::from(b)).map_or(at, |m| m.transform_point3(at)) * w).sum()
        };
        let positions: Vec<Vec3> = self.vertices.iter().map(posed).collect();
        world_view::triangle_hit(&positions, &self.indices, o, d)
    }
}

impl Clip {
    /// `a` as `play` asks for it, begun at scene time `began` ms.
    fn played(a: &openstar_vfs::m3::Animation, play: &Play, began: f32) -> Clip {
        let mut clip = Clip::new(a, began, a.loops());
        let (from, _) = play.span(clip.duration_ms);
        clip.speed = if play.speed.abs() > 1e-5 { play.speed } else { 0.0 };
        if clip.speed == 0.0 {
            clip.start_ms += from;
        } else {
            clip.offset_ms = began - from / clip.speed;
        }
        clip
    }
}

impl Animator {
    /// Play `clip` over the others, fading in over `blend_ms`; without one it stands alone.
    fn begin(&mut self, clip: Clip, blend_ms: f32, now_ms: f32) {
        self.queued = None;
        if blend_ms <= 0.0 {
            self.layers = vec![Layer { clip, since: now_ms, blend_ms: 0.0 }];
        } else {
            self.push(clip, blend_ms, now_ms);
        }
    }
}

/// The box of `(min, max)` crossed by `o + d·t`, t in 0..=1: how far along.
fn box_hit((min, max): (Vec3, Vec3), o: Vec3, d: Vec3) -> Option<f32> {
    let inverse = d.recip();
    let (a, b) = ((min - o) * inverse, (max - o) * inverse);
    let (enter, leave) = (a.min(b).max_element().max(0.0), a.max(b).min_element().min(1.0));
    (enter <= leave).then_some(enter)
}

/// The transforms of the actors, each from its leader's: `points` gives a leader's attachment point in model space,
/// `None` in the outer option while it has no model. Followers' own transforms are the answers too.
fn placed(
    actors: &std::collections::BTreeMap<i32, Actor>,
    point: &dyn Fn(ActorId, u32) -> Option<Option<Mat4>>,
) -> HashMap<ActorId, Mat4> {
    fn place(
        id: ActorId, by_id: &HashMap<ActorId, &Actor>, point: &dyn Fn(ActorId, u32) -> Option<Option<Mat4>>,
        out: &mut HashMap<ActorId, Mat4>, depth: usize,
    ) -> Mat4 {
        if let Some(world) = out.get(&id) {
            return *world;
        }
        let Some(actor) = by_id.get(&id) else { return Mat4::IDENTITY };
        let own = Mat4::from_cols_array(&actor.world);
        // Actors hung in a ring stand where they were.
        let leader = actor.leader.filter(|l| by_id.contains_key(&l.actor) && depth < by_id.len());
        let world = match leader.map(|l| (l, point(l.actor, l.point))) {
            None | Some((_, None)) => own,
            Some((l, Some(at))) => match (at, l.follows) {
                (Some(at), true) => place(l.actor, by_id, point, out, depth + 1) * at,
                (Some(at), false) if l.point != 0 => place(l.actor, by_id, point, out, depth + 1) * at * own,
                (None, true) => Mat4::IDENTITY,
                _ => own,
            },
        };
        out.insert(id, world);
        world
    }
    let by_id: HashMap<ActorId, &Actor> = actors.values().map(|a| (a.id, a)).collect();
    let mut out = HashMap::new();
    for &id in by_id.keys() {
        place(id, &by_id, point, &mut out, 0);
    }
    out
}

impl Scene {
    /// Read what the scripts' places have of the map: the props around them and their skies.
    pub(super) fn load_stage_map(&mut self, fs: &FileSystem) {
        for place in Backdrop::ALL {
            self.load_stage_sky(fs, place.sky_id(), backdrop::SCENE_TIME_OF_DAY);
        }
        // OPENSTAR_HIDE_PROPS=<substr>,... drops props whose path contains any
        // of the substrings (case-insensitive), to isolate one in a capture.
        let hidden: Vec<String> = std::env::var("OPENSTAR_HIDE_PROPS")
            .map(|v| v.split(',').map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty()).collect())
            .unwrap_or_default();
        // OPENSTAR_SHOW_ALL_PROPS=1 also draws the props held back until the
        // renderer can shade their materials (see `backdrop::is_unshaded_prop`).
        let show_all = std::env::var_os("OPENSTAR_SHOW_ALL_PROPS").is_some();
        let mut by_path: HashMap<String, Option<usize>> = HashMap::new();
        for prop in backdrop::load_props(fs) {
            if prop.path.is_empty() || prop.model_type != openstar_vfs::area::ModelType::M3 {
                continue;
            }
            let lower = prop.path.to_ascii_lowercase();
            if hidden.iter().any(|h| lower.contains(h.as_str())) {
                continue;
            }
            if !show_all && backdrop::is_unshaded_prop(&prop.path) {
                log::info!("scene: holding back {} (its materials aren't shaded yet)", prop.path);
                continue;
            }
            // The client draws what its far plane reaches.
            let pos = Vec3::from_array(prop.position);
            if !Backdrop::ALL.iter().any(|b| (pos - b.anchor()).length() < backdrop::CAMERA_FAR * 2.0) {
                continue;
            }
            let mesh = *by_path.entry(prop.path.clone()).or_insert_with(|| self.load_stage_prop(fs, &prop.path));
            let Some(mesh) = mesh else { continue };
            let world = backdrop::prop_transform(&prop);
            let center = world.transform_point3(self.prop_meshes[mesh].center);
            let radius = self.prop_meshes[mesh].radius * prop.scale;
            if Backdrop::ALL.iter().any(|b| (center - b.anchor()).length() - radius < backdrop::CAMERA_FAR) {
                log::info!("scene: prop {}", prop.path);
                self.props.push(PlacedProp { mesh, world });
            }
        }
        log::info!("scene: {} props ({} models), {} skies", self.props.len(), self.prop_meshes.len(), self.stage.skies.len());
    }

    fn load_stage_prop(&mut self, fs: &FileSystem, path: &str) -> Option<usize> {
        let model = load_model(fs, &backdrop::qualify(path)).filter(|m| !m.indices.is_empty())?;
        let animator = if is_skinned(&model) { PropAnimator::new(&model) } else { None };
        let pose = animator.as_ref().map(|a| a.pose(0.0));
        let (min, max) = (Vec3::from_array(model.aabb_min), Vec3::from_array(model.aabb_max));
        let mesh = self.stage_mesh(&model, fs, self.descriptor_pool, Mat4::IDENTITY, Vec4::ONE, false, pose.as_deref());
        match mesh {
            Ok(mesh) => {
                let (center, radius) = ((min + max) * 0.5, (max - min).length() * 0.5);
                self.prop_meshes.push(PropMesh { mesh, animator, center, radius });
                let index = self.prop_meshes.len() - 1;
                if let Some((states, sequence)) = MeshStates::of(&model).zip(PropAnimator::sequence(&model)) {
                    self.stage.prop_states.insert(index, (states, sequence, Vec::new()));
                }
                Some(index)
            }
            Err(e) => {
                log::warn!("scene prop {path}: {e}");
                None
            }
        }
    }

    /// Upload a map prop or sky model, which shade their material layers.
    #[allow(clippy::too_many_arguments)]
    fn stage_mesh(
        &self, model: &Model, fs: &FileSystem, pool: vk::DescriptorPool, rotation: Mat4, tint: Vec4, billboard: bool,
        pose: Option<&[Mat4]>,
    ) -> Result<Mesh> {
        build_mesh(
            &self.device, &self.allocator, self.queue, self.command_pool, pool, &self.shared_sets(), model,
            Some(fs as &dyn TextureSource), billboard, rotation, tint, pose, None, LayeredMaterials::All, None,
        )
    }

    /// Read `WorldSky` row `id` as it is at `time`; whether it is there.
    fn load_stage_sky(&mut self, fs: &FileSystem, id: u32, time: u32) -> bool {
        let read = || -> Result<StageSky> {
            let path = backdrop::sky_path(fs, id).ok_or_else(|| anyhow!("not in WorldSky.tbl"))?;
            let pool = create_descriptor_pool(&self.device, 512)?;
            let built = || -> Result<StageSky> {
                let (models, light, _) = load_sky_meshes(
                    &|p| Ok(std::borrow::Cow::Owned(fs.read(p)?)),
                    &path,
                    time,
                    &|m, rotation, tint, billboard, pose| self.stage_mesh(m, fs, pool, rotation, tint, billboard, pose),
                )?;
                // The dome goes first: everything else draws over it.
                let dome = build_dome_mesh(&self.device, &self.allocator, &self.shared_sets())?;
                let (mut meshes, mut animators) = (vec![dome], vec![None]);
                for (mesh, animator, _) in models {
                    meshes.push(mesh);
                    animators.push(animator);
                }
                log::info!(
                    "scene: sky {path} at {time}: model SH DC {:?}, light {:?} toward {:?}",
                    light.sh[0], light.light_colour, light.light_dir
                );
                Ok(StageSky { id, time, meshes, animators, light, pool })
            };
            built().inspect_err(|_| unsafe { self.device.destroy_descriptor_pool(pool, None) })
        };
        match read() {
            Ok(sky) => {
                self.stage.skies.push(sky);
                true
            }
            Err(e) => {
                log::warn!("scene: sky {id} unavailable: {e:#}");
                self.stage.missing.insert((id, time));
                false
            }
        }
    }

    /// The sky the camera is under, from the map's cell there (its heaviest one), as it is at `time`. The one before
    /// stays where the map names none.
    fn follow_stage_sky(&mut self, fs: &FileSystem, eye: Vec3, time: u32) {
        let cell = openstar_vfs::area::CELL_SIZE;
        let at = ((eye.x / cell).floor() as i32, (eye.z / cell).floor() as i32);
        if self.stage.place.is_none_or(|(was, _)| was != at) {
            let map = backdrop::world_asset_path(fs, backdrop::PREGAME_WORLD_ID);
            let tile = openstar_vfs::area::tile_at(eye.x, eye.z);
            let area = map.zip(tile).and_then(|(map, (x, z))| openstar_vfs::area::load_tile(fs, &map, x, z));
            let skies = area.zip(tile).map(|(area, tile)| crate::world::skies_at(&area, tile, eye.x, eye.z));
            let id = skies.and_then(|s| s.first().map(|s| s.0));
            log::debug!("stage: sky {id:?} at {eye}");
            self.stage.place = Some((at, id));
        }
        let known = |v: &StageView, id, time| v.skies.iter().position(|s| (s.id, s.time) == (id, time));
        let Some((_, Some(id))) = self.stage.place else { return };
        if self.stage.sky.is_some_and(|s| (self.stage.skies[s].id, self.stage.skies[s].time) == (id, time)) {
            return;
        }
        if known(&self.stage, id, time).is_none() && !self.stage.missing.contains(&(id, time)) {
            if self.stage.skies.len() >= Backdrop::ALL.len() + EXTRA_SKIES {
                let old = self.stage.skies.remove(Backdrop::ALL.len());
                self.stage.retired_skies.push((FRAMES_IN_FLIGHT as u8 + 1, old));
            }
            self.load_stage_sky(fs, id, time);
        }
        let found = known(&self.stage, id, time);
        self.stage.sky = found.or(self.stage.sky.filter(|&s| s < self.stage.skies.len()));
    }

    /// The sky shown.
    pub(super) fn stage_sky(&self) -> Option<&StageSky> {
        self.stage.skies.get(self.stage.sky?)
    }

    /// Bring the scene in step with the scripts' `stage`, on a screen of `size` pixels with the mouse at `cursor`: the
    /// models it lacks are taken from `models` and `costumes` as they come up, the sequences move on, and everything is
    /// placed and posed for [`Scene::frame`]. Call once a frame, before the frame is drawn. Whether every actor's
    /// model is there.
    pub fn show_stage(
        &mut self, stage: &Stage, models: &StageModels, costumes: &mut CostumeLoader, size: (f32, f32),
        cursor: Option<(f32, f32)>,
    ) -> bool {
        let now = self.start.elapsed().as_secs_f64() * 1000.0;
        let now_ms = now as f32;
        self.sync_stage_models(stage, models, costumes);
        // The sequences: their ends, then the ones begun since.
        {
            let mut posed = models.posed.borrow_mut();
            posed.retain(|id, _| self.stage.actors.contains_key(id));
            for (&id, m) in &self.stage.actors {
                let Some(sequences) = &m.sequences else { continue };
                let new = || PosedActor {
                    sequences: Rc::clone(sequences), weapon: 0, world: m.world, points: Vec::new(), drawable: false,
                };
                let p = posed.entry(id).or_insert_with(new);
                (p.sequences, p.weapon) = (Rc::clone(sequences), m.weapon);
            }
        }
        stage.advance(now);
        for a in stage.actors().values() {
            let Some(m) = self.stage.actors.get_mut(&a.id) else { continue };
            if let Some((play, began)) = a.plays[0].zip(a.began(0)).filter(|(p, _)| p.serial != m.serial || m.clip.is_none()) {
                m.play(&play, began as f32, now_ms);
            }
            if let Some(anim) = m.drawn.as_mut().and_then(|c| c.animator.as_mut()) {
                anim.actions.weapon.put(!a.weapon_drawn);
            }
            m.pose_rig(now_ms);
        }
        // Where everything stands, and where it is seen from.
        let worlds = placed(&stage.actors(), &|id, point| {
            let m = self.stage.actors.get(&id).filter(|m| m.sequences.is_some())?;
            Some(m.point(point))
        });
        let followers: Vec<ActorId> =
            stage.actors().values().filter(|a| a.leader.is_some_and(|l| l.follows)).map(|a| a.id).collect();
        for (&id, world) in &worlds {
            if let Some(m) = self.stage.actors.get_mut(&id) {
                m.world = *world;
            }
            if followers.contains(&id) {
                stage.set_world(id, world.to_cols_array());
            }
        }
        let aspect = size.0.max(1.0) / size.1.max(1.0);
        let settings = stage.camera();
        let attached = settings.attached.and_then(|(id, camera)| {
            let m = self.stage.actors.get(&id)?;
            let rig = m.rig.as_ref()?;
            let t = m.clip.map_or(0.0, |c| c.track_time(now_ms));
            rig.camera(m.world, &rig.pose(t), t, camera as u16)
        });
        let camera = match attached {
            Some(c) => {
                stage.set_view(StageCameraView {
                    eye: c.eye.to_array(), at: (c.eye + c.forward).to_array(), up: c.up.to_array(),
                });
                c
            }
            None => {
                let [eye, at, up] = [settings.view.eye, settings.view.at, settings.view.up].map(Vec3::from_array);
                let forward = (at - eye).normalize_or(Vec3::NEG_Z);
                CameraPose { eye, forward, up, fov_y: settings.fov }.unwidened(aspect)
            }
        };
        (self.stage.near, self.stage.far) = (settings.near, settings.far);
        self.stage.camera = Some(camera);
        self.follow_stage_sky(models.fs(), camera.eye, stage.time_of_day());
        let view_proj = view_projection(&camera, aspect, settings.near, settings.far);
        models.set_seen(view_proj, size);
        // The figures the camera sees.
        let frustum = Frustum::new(view_proj);
        let view = camera.view();
        let up = Vec3::new(view.x_axis.y, view.y_axis.y, view.z_axis.y);
        for m in self.stage.actors.values_mut() {
            let scale = m.world.x_axis.truncate().length();
            m.shine(now_ms);
            m.seen = m.drawn.is_some() && frustum.intersects_sphere(m.world.w_axis.truncate(), REACH * scale);
            if m.seen || m.skin.is_none() {
                m.pose_drawn(now_ms, camera.eye, up);
            }
        }
        // The effects of the files' models, which run whether they are seen or not.
        let dt_ms = (now_ms - self.updated_ms).clamp(0.0, 1000.0);
        self.updated_ms = now_ms;
        let seen_from = View { eye: camera.eye, up };
        let mut effects = Vec::new();
        for a in stage.actors().values() {
            // An attached one may spawn on the mesh it hangs on (the deletion's).
            let on = a.leader.filter(|l| !l.follows && l.point != 0).and_then(|l| {
                let m = self.stage.actors.get(&l.actor)?;
                m.drawn.as_ref()?.animator.as_ref()?.spawn_mesh(m.skin.as_ref()?, m.world)
            });
            let Some(m) = self.stage.actors.get_mut(&a.id) else { continue };
            let (Some((fx, sims)), Some(clip)) = (&mut m.fx, &m.clip) else { continue };
            let layers = [(clip.track_time(now_ms), 1.0)];
            let on = on.as_ref().map(|u| MeshPose { mesh: &u.mesh, skin: &u.skin, world: u.world });
            fx.advance(sims, dt_ms, &layers, m.world, on, None, Some(seen_from));
            effects.extend(fx.draws(sims, &layers, m.world.row(0).truncate().length(), NO_TINT));
        }
        self.set_particles(effects);
        let mut posed = models.posed.borrow_mut();
        for (id, m) in &self.stage.actors {
            let Some(p) = posed.get_mut(id) else { continue };
            (p.world, p.drawable) = (m.world, m.complete);
            p.points.clone_from(&m.points);
        }
        drop(posed);
        stage.set_mouse_over(cursor.and_then(|at| self.stage_actor_at(stage, view_proj.inverse(), size, at)));
        self.stage.hovered = stage.mouse_over();
        let colour = self.stage.hovered.and_then(|id| stage.actors().values().find(|a| a.id == id).map(|a| a.highlight));
        self.outline = colour.map(|c| (OutlineDraw { models: Vec::new(), colour: Vec4::from_array(c) }, None));
        self.stage.actors.values().all(|m| m.complete)
    }

    /// The nearest actor that takes the mouse at `cursor`.
    fn stage_actor_at(&self, stage: &Stage, from_clip: Mat4, size: (f32, f32), cursor: (f32, f32)) -> Option<ActorId> {
        let ndc = (2.0 * cursor.0 / size.0 - 1.0, 1.0 - 2.0 * cursor.1 / size.1);
        let [near, far] = [0.0, 1.0].map(|z| from_clip.project_point3(Vec3::new(ndc.0, ndc.1, z)));
        let actors = stage.actors();
        let hits = actors.values().filter(|a| a.mouse).filter_map(|a| {
            let m = self.stage.actors.get(&a.id).filter(|m| m.seen)?;
            let to_model = m.world.inverse();
            let (o, e) = (to_model.transform_point3(near), to_model.transform_point3(far));
            Some((m.hit(o, e - o)?, a.id))
        });
        hits.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, id)| id)
    }

    /// Let go of the models of the actors that are gone, and take up those that have come up for the ones there are.
    fn sync_stage_models(&mut self, stage: &Stage, models: &StageModels, costumes: &mut CostumeLoader) {
        let actors = stage.actors();
        let gone: Vec<ActorId> =
            self.stage.actors.keys().copied().filter(|id| !actors.values().any(|a| a.id == *id)).collect();
        for id in gone {
            let old = self.stage.actors.remove(&id).and_then(|m| m.drawn);
            self.stage.retired.extend(old.map(|c| (FRAMES_IN_FLIGHT as u8 + 1, c)));
        }
        // One figure a frame: an upload takes some milliseconds.
        let mut uploaded = false;
        for a in actors.values() {
            let mut m = self.stage.actors.remove(&a.id).unwrap_or_else(ActorModel::new);
            match &a.body {
                Body::File(path) if !m.complete => self.take_file(&mut m, path, models),
                Body::Figure => self.take_figure(&mut m, a, models, costumes, &mut uploaded),
                Body::File(_) => {}
            }
            self.stage.actors.insert(a.id, m);
        }
    }

    fn take_file(&mut self, m: &mut ActorModel, path: &str, models: &StageModels) {
        if m.rig.is_none() {
            m.rig = models.file(path);
            m.sequences = m.rig.as_ref().map(|r| models.sequences(&r.model));
            m.lights = m.rig.as_ref().and_then(|r| ModelLights::of(&r.model));
        }
        let Some(file) = models.drawn_file(path) else { return };
        m.complete = true;
        let Some(file) = file else { return };
        // Any seed: the client draws one. **PROVISIONAL**: an effect that names geosets (emitter flag 4) and spawns on
        // no mesh plays only with one of them shown, which was not read: Rowsdower's six are its Augmented form's.
        let shown = |keys: [u32; 4]| {
            let of = |s: &openstar_vfs::m3::Submesh| file.model.geoset_key(s.geoset_id).map(u32::from);
            file.model.submeshes.iter().filter_map(of).any(|k| k != 0 && keys.contains(&k))
        };
        let plays = |i: usize| {
            let emitter = file.model.effects.get(i).and_then(|e| e.emitter.as_ref());
            emitter.is_none_or(|e| e.shape_flags & 4 == 0 || (8..=11).contains(&e.shape) || shown(e.geoset_keys))
        };
        m.fx = file.fx.as_ref().map(|fx| {
            let mut sims = fx.sims(m.serial.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            sims.retain(|&(i, _)| plays(i));
            (Arc::clone(fx), sims)
        });
        if file.model.indices.is_empty() {
            return;
        }
        m.states = MeshStates::of(&file.model);
        let built = create_descriptor_pool(&self.device, world_view::sets_needed(&file.model) + 1).and_then(|pool| {
            self.build_creature(&file.model, &file.textures, &[], LayeredMaterials::All, models.fs(), pool)
                .inspect_err(|_| unsafe { self.device.destroy_descriptor_pool(pool, None) })
        });
        match built {
            // The play it was told of goes on in what is drawn.
            Ok(c) => (m.drawn, m.clip, m.skin) = (Some(c), None, None),
            Err(e) => log::warn!("stage: {path}: {e:#}"),
        }
    }

    /// Dress the actor's figure as the script has it, the one before staying until the new one is there.
    fn take_figure(
        &mut self, m: &mut ActorModel, a: &Actor, models: &StageModels, costumes: &mut CostumeLoader,
        uploaded: &mut bool,
    ) {
        let look = appearance(&a.figure);
        if m.look.as_ref() == Some(&look) {
            m.complete = true;
            return;
        }
        m.complete = false;
        // The one that stands alone before those of a crowd.
        costumes.request(&look, a.number == 1 && !matches!(costumes.get(&look), Lookup::Ready(_)));
        let costume = match costumes.get(&look) {
            Lookup::Loading => return,
            Lookup::Failed => {
                (m.look, m.complete) = (Some(look), true);
                return;
            }
            Lookup::Ready(_) if *uploaded => return,
            Lookup::Ready(costume) => costume,
        };
        *uploaded = true;
        let start = Instant::now();
        let sets: u32 = costume.pieces.iter().map(|p| &p.model).chain([&costume.body]).map(world_view::sets_needed).sum();
        let built = create_descriptor_pool(&self.device, sets + 2).and_then(|pool| {
            self.build_character(costume, Some(&**models.fs() as &dyn TextureSource), pool, None, LayeredMaterials::All)
                .inspect_err(|_| unsafe { self.device.destroy_descriptor_pool(pool, None) })
        });
        match built {
            Ok(c) => {
                // The box of the stand it was built in.
                let skin = c.animator.as_ref().map(|a| a.pose(0.0));
                let (min, max) = posed_aabb(&costume.body, skin.as_deref());
                m.bounds = (min - Vec3::splat(1.0), max + Vec3::splat(1.0));
                // The pieces that found no place on the body are not among what is drawn.
                let pieces = c.attachments.iter().filter_map(|a| {
                    let piece = costume.pieces.iter().find(|p| p.slot == a.slot && p.hold.is_some() == a.hold.is_some())?;
                    Some(SkinnedShape::new(&piece.model))
                });
                m.shapes = std::iter::once(SkinnedShape::new(&costume.body)).chain(pieces).collect();
                m.sequences = Some(models.sequences(&costume.body));
                m.point_bones = costume.body.attachments.iter().map(|a| (a.id, a.bone)).collect();
                m.weapon = models.weapon(&a.figure);
                let old = m.drawn.replace(c);
                self.stage.retired.extend(old.map(|c| (FRAMES_IN_FLIGHT as u8 + 1, c)));
                (m.clip, m.skin) = (None, None);
                log::debug!("stage: actor {} uploaded in {:.1?}", a.number, start.elapsed());
            }
            Err(e) => log::warn!("stage: actor {}: {e:#}", a.number),
        }
        (m.look, m.complete) = (Some(look), true);
    }

    /// Write frame `slot`'s copies of what [`Scene::show_stage`] posed, and of the place around it.
    pub(super) fn update_stage(&mut self, elapsed_ms: f32, slot: usize) {
        let (device, allocator) = (&self.device, &self.allocator);
        let v = &mut self.stage;
        for (left, mut c) in std::mem::take(&mut v.retired) {
            if left <= 1 { destroy_character(device, allocator, &mut c) } else { v.retired.push((left - 1, c)) }
        }
        for (left, sky) in std::mem::take(&mut v.retired_skies) {
            if left <= 1 { sky.destroy(device, allocator) } else { v.retired_skies.push((left - 1, sky)) }
        }
        let Some(camera) = v.camera else { return };
        let (eye, view) = (camera.eye, camera.view());
        let up = Vec3::new(view.x_axis.y, view.y_axis.y, view.z_axis.y);
        for (states, (start, length), drawn) in v.prop_states.values_mut() {
            *drawn = states.at(*start + elapsed_ms.rem_euclid(length.max(1.0)));
        }
        for m in v.actors.values_mut().filter(|m| m.seen) {
            // The part of a sequence that blends in over another is not told apart: the last one's time counts.
            m.submeshes = match (&m.states, &m.clip) {
                (Some(states), Some(clip)) => states.at(clip.track_time(elapsed_ms)),
                _ => Vec::new(),
            };
            let Some(c) = &mut m.drawn else { continue };
            if let Some(skin) = &m.skin {
                write_character_pose(c, skin, slot);
            }
            for mesh in std::iter::once(&mut c.mesh).chain(c.attachments.iter_mut().map(|a| &mut a.mesh)) {
                mesh.animate_textures(elapsed_ms, slot);
            }
        }
        // Billboard bones face this frame's camera. A prop mesh's skin buffer
        // is shared by its placements, so it faces from the first one in reach.
        for (i, pm) in self.prop_meshes.iter_mut().enumerate() {
            let near = |p: &&PlacedProp| p.mesh == i && in_reach(p, (pm.center, pm.radius), eye, v.far);
            let Some(world) = self.props.iter().find(near).map(|p| p.world) else { continue };
            pm.mesh.animate_textures(elapsed_ms, slot);
            let stride = pm.mesh.skin_stride;
            if let (Some(anim), Some(buf)) = (&pm.animator, &mut pm.mesh.skin_buffer) {
                write_skin_buffer(buf, slot, stride, &anim.pose_facing(elapsed_ms, world, eye, up));
            }
        }
        // The sky is drawn around the camera: the eye is its origin.
        let Some(sky) = v.sky.and_then(|s| v.skies.get_mut(s)) else { return };
        for (mesh, anim) in sky.meshes.iter_mut().zip(&sky.animators) {
            mesh.animate_textures(elapsed_ms, slot);
            let stride = mesh.skin_stride;
            if let (Some(anim), Some(buf)) = (anim, &mut mesh.skin_buffer) {
                write_skin_buffer(buf, slot, stride, &anim.pose_facing(elapsed_ms, mesh.rotation, Vec3::ZERO, up));
            }
        }
    }

    /// The stage as [`Scene::show_stage`] left it, with set 3 written for it. Before the first one there is nothing to
    /// see.
    pub(super) fn stage_frame(&self) -> Frame<'_> {
        let v = &self.stage;
        let camera = v.camera.unwrap_or(CameraPose {
            eye: Vec3::ZERO, forward: Vec3::NEG_Z, up: Vec3::Y, fov_y: backdrop::CAMERA_FOV_DEG.to_radians(),
        });
        // Everything drawn depth-tested this frame: (mesh, model-to-world, cull).
        // Props and file actors are drawn unculled (many are open or two-sided shells);
        // character meshes cull back faces so closed surfaces (ears especially)
        // don't show their far side, except the head piece, whose eye submesh is
        // wound opposite the skin.
        let mut items: Vec<(&Mesh, Mat4, vk::CullModeFlags, Option<SkinBinding>)> = Vec::new();
        let mut marked = Vec::new();
        // The items drawn with render states.
        let mut stated: Vec<(usize, &[Option<EffectSubmesh>])> = Vec::new();
        if v.camera.is_some() {
            for prop in &self.props {
                let pm = &self.prop_meshes[prop.mesh];
                if in_reach(prop, (pm.center, pm.radius), camera.eye, v.far) {
                    stated.extend(v.prop_states.get(&prop.mesh).map(|s| (items.len(), s.2.as_slice())));
                    items.push((&pm.mesh, prop.world, vk::CullModeFlags::NONE, None));
                }
            }
        }
        let mut actors: Vec<(&ActorId, &ActorModel)> = v.actors.iter().filter(|(_, m)| m.seen).collect();
        actors.sort_by_key(|(id, _)| **id);
        for (id, m) in actors {
            let Some(c) = &m.drawn else { continue };
            let first = items.len();
            stated.extend((!m.submeshes.is_empty()).then_some((first, m.submeshes.as_slice())));
            let body = if m.rig.is_some() { vk::CullModeFlags::NONE } else { vk::CullModeFlags::BACK };
            items.push((&c.mesh, m.world, body, None));
            let sheathed = c.sheathed();
            for att in c.attachments.iter().filter(|a| a.shown(sheathed)) {
                let cull = if att.slot == FACE_SLOT { vk::CullModeFlags::NONE } else { vk::CullModeFlags::BACK };
                items.push((&att.mesh, m.world, cull, None));
            }
            if v.hovered == Some(*id) {
                marked.extend(first..items.len());
            }
        }
        // Set 3: this place's sky SH and every item's model-to-world matrix.
        let sky = self.stage_sky();
        let skies: Vec<&Mesh> = sky.map(|s| s.meshes.iter().collect()).unwrap_or_default();
        let (lighting_set, submeshes) = {
            let mut lighting = self.lighting.lock().unwrap();
            // Sky meshes follow the items: their world is their sky rotation.
            let mut worlds: Vec<Mat4> =
                items.iter().map(|&(_, world, _, _)| world).chain(skies.iter().map(|m| m.rotation)).collect();
            let capacity = lighting.capacity;
            let submeshes: Vec<ItemDraw> =
                stated.into_iter().map(|(item, states)| item_draw(item, states, &[], &mut worlds, capacity)).collect();
            lighting.lights.clear();
            lighting.lights.extend(v.actors.values().flat_map(|m| &m.lit).take(MAX_LIGHTS));
            let offset = lighting.write(sky.map_or(&DARK, |s| &s.light), None, &worlds, &[], &[], self.slot);
            ((lighting.set, offset), submeshes)
        };
        Frame {
            camera,
            items,
            ground: 0..0,
            marked,
            submeshes,
            skies,
            clouds: Vec::new(),
            sky_fog: None,
            shadow: None,
            lighting_set,
            near: if v.near > 0.0 { v.near } else { backdrop::CAMERA_NEAR },
            far: if v.far > 0.0 { v.far } else { backdrop::CAMERA_FAR },
            fog: fog::FogBlock::default(),
        }
    }

    /// Free the actors' models, as a world takes the stage's place. The GPU must be idle.
    pub(super) fn clear_stage(&mut self) {
        let (actors, retired) = (std::mem::take(&mut self.stage.actors), std::mem::take(&mut self.stage.retired));
        let drawn = actors.into_values().filter_map(|m| m.drawn).chain(retired.into_iter().map(|(_, c)| c));
        for mut c in drawn {
            destroy_character(&self.device, &self.allocator, &mut c);
        }
        (self.stage.camera, self.stage.hovered, self.outline) = (None, None, None);
        self.particle_draws.clear();
        self.lighting.lock().unwrap().lights.clear();
    }

    /// Free the stage's models and skies. The GPU must be idle.
    pub(super) fn destroy_stage(&mut self) {
        self.clear_stage();
        let v = std::mem::take(&mut self.stage);
        for sky in v.skies.into_iter().chain(v.retired_skies.into_iter().map(|(_, s)| s)) {
            sky.destroy(&self.device, &self.allocator);
        }
    }
}

impl StageSky {
    fn destroy(mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        for mesh in &mut self.meshes {
            mesh.destroy(device, allocator);
        }
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
    }
}

/// The light where there is no sky.
const DARK: ModelLighting = ModelLighting {
    sh: [[0.0; 3]; SH_COEFFICIENTS],
    dome_sh: [[0.0; 3]; SH_COEFFICIENTS],
    light_dir: [0.0, 1.0, 0.0],
    light_colour: [0.0; 3],
    sun_colour: [0.0; 3],
    post: PostProcess::NEUTRAL,
};

/// Whether the far plane reaches a prop, whose model has its bounds round (centre, radius).
fn in_reach(prop: &PlacedProp, (center, radius): (Vec3, f32), eye: Vec3, far: f32) -> bool {
    let scale = prop.world.x_axis.truncate().length();
    (prop.world.transform_point3(center) - eye).length() - radius * scale <= far
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_lua::stage::Leader;

    fn at(x: f32) -> Mat4 {
        Mat4::from_translation(Vec3::X * x)
    }

    fn animation(length: u32, loops: bool) -> openstar_vfs::m3::Animation {
        openstar_vfs::m3::Animation {
            sequence_id: 7725, flags: u16::from(loops), start_ms: 1000, end_ms: 1000 + length, ..Default::default()
        }
    }

    fn play(speed: f32, from: f32) -> Play {
        Play { sequence: 7725, class: 0, loops: false, tells: true, speed, from, seed: 0, serial: 1, default: false }
    }

    #[test]
    fn a_slider_holds_its_place_in_the_sequence() {
        let a = animation(3301, false);
        for (from, held) in [(0.0, 1000.0), (0.5, 2650.0), (1.0, 4300.0)] {
            let clip = Clip::played(&a, &play(0.0, from), 500.0);
            assert_eq!([clip.track_time(500.0), clip.track_time(9e4)], [held; 2]);
        }
    }

    #[test]
    fn a_zoom_runs_to_the_face_and_back() {
        let a = animation(3300, false);
        let there = Clip::played(&a, &play(6.0, 0.0), 500.0);
        assert_eq!([500.0, 600.0, 1050.0, 2000.0].map(|t| there.track_time(t)), [1000.0, 1600.0, 4300.0, 4300.0]);
        let back = Clip::played(&a, &play(-6.0, 1.0), 500.0);
        assert!((back.track_time(500.0) - 4299.0).abs() < 1e-2);
        assert_eq!([back.track_time(1050.0), back.track_time(2000.0)], [1000.0; 2]);
    }

    #[test]
    fn actors_stand_where_their_leaders_points_are() {
        let stage = Stage::default();
        let mut actors = std::collections::BTreeMap::new();
        let mut add = |number: i32, leader: Option<(u64, u32, bool)>, world: Mat4| {
            let leader = leader.map(|(actor, point, follows)| Leader { actor, point, follows });
            actors.insert(number, Actor::standing(number as u64, number, leader, world.to_cols_array()));
        };
        // 1 follows 10, which follows 20; 2 is attached to 20 and 3 to a point it lacks.
        add(20, None, at(100.0));
        add(10, Some((20, 17, true)), at(-1.0));
        add(1, Some((10, 17, true)), at(-1.0));
        add(2, Some((20, 17, false)), at(1.0));
        add(3, Some((20, 9, true)), at(-1.0));
        // 4's leader has no model yet, and 5 and 6 hang from each other.
        add(4, Some((99, 17, true)), at(7.0));
        add(5, Some((6, 17, true)), at(0.0));
        add(6, Some((5, 17, true)), at(0.0));
        let worlds = placed(&actors, &|id, point| {
            if id == 99 { None } else { Some((point == 17).then(|| at(id as f32))) }
        });
        let x = |id: u64| worlds[&id].w_axis.x;
        assert_eq!([x(20), x(10), x(1), x(2), x(3), x(4)], [100.0, 120.0, 130.0, 121.0, 0.0, 7.0]);
        assert!(x(5).is_finite() && x(6).is_finite());
        assert!(stage.actors().is_empty());
    }

    #[test]
    fn the_box_round_a_figure_is_hit_from_the_front() {
        let figure = (Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 2.0, 0.5));
        let hit = |o: Vec3, to: Vec3| box_hit(figure, o, to - o);
        assert_eq!(hit(Vec3::new(0.0, 1.0, 10.5), Vec3::new(0.0, 1.0, -9.5)), Some(0.5));
        assert_eq!(hit(Vec3::new(0.0, 3.0, 10.5), Vec3::new(0.0, 3.0, -9.5)), None);
        assert_eq!(hit(Vec3::new(0.0, 1.0, -1.0), Vec3::new(0.0, 1.0, -9.5)), None);
    }
}
