//! The skies over the world as [`Scene`] draws them: every sky in effect with its own models, each drawn as strong as its
//! share (`spec/rules/weather.md` §4), under one dome, and the clouds drifting between them and the fog
//! (`spec/rules/clouds.md`).

use std::collections::HashSet;

use openstar_vfs::sky::blend::{Weights, GROUPS};
use openstar_vfs::sky::clouds::{CloudLight, RAMP_COLOURS};

use super::world_view::SkinCopy;
use super::*;
use crate::clouds::{Cloud, CloudModel};

/// How much of the sun a cloud takes from what lies under it (`DAT_140c56280`, `LightSunSkyPS` cb1[10].w).
const CLOUD_STRENGTH: f32 = 0.6;

/// How many cloud models are uploaded a frame at most.
const CLOUD_UPLOADS: usize = 4;

/// `scene.wgsl` `Clouds`: how the clouds are lit, and where their shadows are looked up from.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct CloudBlock {
    sh: [[f32; 4]; SH_COEFFICIENTS],
    ramp: [[f32; 4]; RAMP_COLOURS],
    /// The point the camera looks at; w: how much of the sun a cloud takes, 0 where there are none.
    focus: [f32; 4],
    /// x: how much of the fog the clouds take.
    fog: [f32; 4],
}

/// vec4s of [`CloudBlock`].
pub(super) const CLOUD_VEC4: usize = std::mem::size_of::<CloudBlock>() / 16;

impl CloudBlock {
    pub const NONE: CloudBlock = CloudBlock {
        sh: [[0.0; 4]; SH_COEFFICIENTS],
        ramp: [[0.0; 4]; RAMP_COLOURS],
        focus: [0.0; 4],
        fog: [0.0; 4],
    };

    /// `fog`: how much of it the clouds take ([`openstar_vfs::sky::fog::SkyFog::cloud_fog`]).
    pub fn new(light: &CloudLight, fog: f32, focus: Vec3) -> CloudBlock {
        CloudBlock {
            sh: light.sh.map(|[r, g, b]| [r, g, b, 0.0]),
            ramp: light.ramp,
            focus: focus.extend(CLOUD_STRENGTH).to_array(),
            fog: [fog, 0.0, 0.0, 0.0],
        }
    }
}

/// One of a sky's models.
struct SkyMesh {
    mesh: Mesh,
    animator: Option<PropAnimator>,
    /// Its place in the sky's list.
    model: usize,
}

/// A sky whose models are uploaded.
pub(super) struct ShownSky {
    pub id: u32,
    pub sky: Arc<Sky>,
    /// What its meshes' sets come from, freed with them.
    pool: vk::DescriptorPool,
    meshes: Vec<SkyMesh>,
    pub weights: Weights,
    /// How strong its models are drawn.
    share: f32,
}

impl ShownSky {
    fn destroy(mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        for m in &mut self.meshes {
            m.mesh.destroy(device, allocator);
        }
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
    }
}

/// A cloud model's one mesh, which every cloud of it shares.
struct CloudMesh {
    mesh: Mesh,
    animator: PropAnimator,
    /// Each bone with vertices and the sphere they fill in the bind pose.
    spheres: Vec<(usize, Vec3, f32)>,
}

/// One cloud's pose.
struct CloudPose {
    model: Arc<str>,
    pool: vk::DescriptorPool,
    skin: SkinCopy,
    matrices: Vec<Mat4>,
    world: Mat4,
    opacity: f32,
    /// The sphere around it, about the viewer.
    centre: Vec3,
    radius: f32,
}

impl CloudPose {
    fn destroy(mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        free_buffer(device, allocator, &mut self.skin.buffer);
        unsafe { device.destroy_descriptor_pool(self.pool, None) };
    }
}

/// Everything over the world but its weather.
#[derive(Default)]
pub(super) struct Skies {
    /// The dome and the fog laid over all of it.
    dome: Option<Mesh>,
    fog: Option<Mesh>,
    pub shown: Vec<ShownSky>,
    /// How far each overriding group of weights is in.
    pub over: [f32; GROUPS - 1],
    /// Skies gone, freed once no frame in flight can still draw them: frames left, sky.
    retired: Vec<(usize, ShownSky)>,
    cloud_meshes: HashMap<Arc<str>, Option<CloudMesh>>,
    clouds: HashMap<u64, CloudPose>,
    /// The clouds in the order they are drawn.
    order: Vec<u64>,
    retired_clouds: Vec<(usize, CloudPose)>,
}

/// A cloud to draw: its mesh, its place about the viewer, its pose, its opacity and the sphere around it.
pub(super) struct CloudDraw<'a> {
    pub mesh: &'a Mesh,
    pub world: Mat4,
    pub skin: SkinBinding,
    pub opacity: f32,
    pub centre: Vec3,
    pub radius: f32,
}

impl Skies {
    /// The cloud models held, and those of them a cloud wears.
    pub fn cloud_models(&self) -> Vec<Arc<str>> {
        self.cloud_meshes.keys().cloned().collect()
    }

    pub fn cloud_models_drawn(&self) -> HashSet<Arc<str>> {
        self.clouds.values().map(|c| c.model.clone()).collect()
    }

    /// Take out the cloud models of `keys`; one that a cloud wears again is uploaded again.
    pub fn drop_cloud_models<'a>(&'a mut self, keys: &'a [Arc<str>]) -> impl Iterator<Item = Mesh> + 'a {
        keys.iter().filter_map(|key| self.cloud_meshes.remove(key).flatten()).map(|c| c.mesh)
    }

    pub fn destroy(self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        let clouds = self.cloud_meshes.into_values().flatten().map(|c| c.mesh);
        for mut mesh in self.dome.into_iter().chain(self.fog).chain(clouds) {
            mesh.destroy(device, allocator);
        }
        for sky in self.shown.into_iter().chain(self.retired.into_iter().map(|(_, s)| s)) {
            sky.destroy(device, allocator);
        }
        for pose in self.clouds.into_values().chain(self.retired_clouds.into_iter().map(|(_, c)| c)) {
            pose.destroy(device, allocator);
        }
    }

    /// The meshes to draw before the clouds: the dome, then each sky's models. **PROVISIONAL**: the skies' order, the
    /// weakest last; the client sorts all their models together.
    pub fn meshes(&self) -> Vec<&Mesh> {
        let mut skies: Vec<&ShownSky> = self.shown.iter().filter(|s| s.share > 0.0).collect();
        skies.sort_by(|a, b| b.share.total_cmp(&a.share));
        let dome = self.dome.iter().filter(|_| !self.shown.is_empty());
        dome.chain(skies.into_iter().flat_map(|s| s.meshes.iter().map(|m| &m.mesh))).collect()
    }

    pub fn fog_mesh(&self) -> Option<&Mesh> {
        self.fog.as_ref().filter(|_| !self.shown.is_empty())
    }

    pub fn cloud_draws(&self) -> Vec<CloudDraw<'_>> {
        let draw = |id| {
            let c = self.clouds.get(id).filter(|c| c.opacity > 0.0)?;
            let mesh = &self.cloud_meshes.get(&c.model)?.as_ref()?.mesh;
            let skin = c.skin.binding();
            Some(CloudDraw { mesh, world: c.world, skin, opacity: c.opacity, centre: c.centre, radius: c.radius })
        };
        self.order.iter().filter_map(draw).collect()
    }

    /// Place and tint the skies' models for the time of day, each as strong as its sky's of `shares`.
    pub fn place(&mut self, time: u32, shares: &[f32]) {
        for (sky, &share) in self.shown.iter_mut().zip(shares) {
            sky.share = share;
            for m in &mut sky.meshes {
                if let Some(model) = sky.sky.models.get(m.model) {
                    (m.mesh.rotation, m.mesh.tint) = sky_placement(model, time);
                    m.mesh.tint.w *= share;
                }
            }
        }
    }

    /// Animate what is drawn at `time` of day (seconds), `up` being the camera's, into frame `slot`'s copies.
    ///
    /// A model whose kind has bit 1 does not loop: its sequence is read at `time / 86400` of its length
    /// (`FUN_1407d6080`), so a sun whose bones carry it over the sky stands where the hour puts it. Looped on the
    /// clock it rose and set every three seconds.
    pub fn animate(&mut self, elapsed_ms: f32, time: u32, up: Vec3, slot: usize) {
        for s in &mut self.shown {
            for m in &mut s.meshes {
                m.mesh.animate_textures(elapsed_ms, slot);
                let stride = m.mesh.skin_stride;
                if let (Some(anim), Some(buf)) = (&m.animator, &mut m.mesh.skin_buffer) {
                    let by_the_day = s.sky.models.get(m.model).is_some_and(|model| model.kind & 0x2 != 0);
                    let at = if by_the_day { time as f32 / 86400.0 * anim.play.length_ms() } else { elapsed_ms };
                    write_skin_buffer(buf, slot, stride, &anim.pose_facing(at, m.mesh.rotation, Vec3::ZERO, up));
                }
            }
        }
        for c in self.clouds.values_mut() {
            write_skin_buffer(&mut c.skin.buffer, slot, c.skin.stride, &c.matrices);
        }
    }

    /// Free what no frame in flight draws any more. Call once per frame.
    pub fn free_retired(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        for (left, sky) in std::mem::take(&mut self.retired) {
            if left <= 1 {
                sky.destroy(device, allocator);
            } else {
                self.retired.push((left - 1, sky));
            }
        }
        for (left, cloud) in std::mem::take(&mut self.retired_clouds) {
            if left <= 1 {
                cloud.destroy(device, allocator);
            } else {
                self.retired_clouds.push((left - 1, cloud));
            }
        }
    }
}

/// The spheres `model`'s vertices fill in the bind pose, by the bone that carries each most.
fn bone_spheres(model: &Model) -> Vec<(usize, Vec3, f32)> {
    let mut boxes: HashMap<usize, (Vec3, Vec3)> = HashMap::new();
    for v in &model.vertices {
        let heaviest = (0..4).max_by(|&a, &b| v.bone_weights[a].total_cmp(&v.bone_weights[b])).unwrap_or(0);
        let p = Vec3::from_array(v.position);
        let (low, high) = boxes.entry(v.bone_indices[heaviest] as usize).or_insert((p, p));
        (*low, *high) = (low.min(p), high.max(p));
    }
    boxes.into_iter().map(|(bone, (low, high))| (bone, 0.5 * (low + high), 0.5 * (high - low).length())).collect()
}

/// The sphere around `spheres` posed by `skin` at `world`.
fn posed_sphere(spheres: &[(usize, Vec3, f32)], skin: &[Mat4], world: Mat4) -> (Vec3, f32) {
    let mut around: Option<(Vec3, Vec3)> = None;
    for &(bone, centre, radius) in spheres {
        let m = world * skin.get(bone).copied().unwrap_or(Mat4::IDENTITY);
        let scale = [m.x_axis, m.y_axis, m.z_axis].map(|a| a.truncate().length()).into_iter().fold(0.0, f32::max);
        let (c, r) = (m.transform_point3(centre), Vec3::splat(radius * scale));
        around = Some(around.map_or((c - r, c + r), |(low, high)| (low.min(c - r), high.max(c + r))));
    }
    around.map_or((Vec3::ZERO, 0.0), |(low, high)| (0.5 * (low + high), 0.5 * (high - low).length()))
}

impl Scene {
    /// Upload a sky read ahead; it has no weight until [`Scene::world_weigh_skies`] gives it one. The GPU need not wait.
    pub fn world_add_sky(&mut self, sky: &crate::world::PreparedSky) {
        if self.world.as_ref().is_none_or(|w| w.skies.shown.iter().any(|s| s.id == sky.id)) {
            return;
        }
        let id = sky.id;
        let Some(path) = sky.path.clone() else {
            log::warn!("world: WorldSky {id} not found");
            return;
        };
        let shared = self.shared_sets();
        let (device, allocator, queue, command_pool) = (&self.device, &self.allocator, self.queue, self.command_pool);
        let pool = match create_descriptor_pool(device, 256) {
            Ok(pool) => pool,
            Err(e) => {
                log::warn!("world: sky {path}: {e}");
                return;
            }
        };
        let upload = |m: &Model, r: Mat4, t: Vec4, b: bool, pose: Option<&[Mat4]>| {
            build_mesh(
                device, allocator, queue, command_pool, pool, &shared, m, Some(sky as &dyn TextureSource), b, r, t,
                pose, None, LayeredMaterials::All, None,
            )
        };
        let time = self.world.as_ref().map_or(crate::backdrop::SCENE_TIME_OF_DAY, |w| w.sky_time);
        let (meshes, light, data) = match load_sky_meshes(&|p| sky.read(p), &path, time, &upload) {
            Ok(loaded) => loaded,
            Err(e) => {
                unsafe { device.destroy_descriptor_pool(pool, None) };
                log::warn!("world: sky {path}: {e}");
                return;
            }
        };
        log::info!("world: sky {id} {path}, light {:?} toward {:?}", light.light_colour, light.light_dir);
        let Some(w) = &mut self.world else { return };
        if w.skies.dome.is_none() {
            let made = |what: &str, mesh: Result<Mesh>| mesh.map_err(|e| log::warn!("world sky {what}: {e}")).ok();
            w.skies.dome = made("dome", build_dome_mesh(device, allocator, &shared));
            w.skies.fog = made("fog", super::fog::build_sky_fog_mesh(device, allocator, &shared));
        }
        let meshes = meshes.into_iter().map(|(mesh, animator, model)| SkyMesh { mesh, animator, model }).collect();
        // The sky as it was read ahead, which has its colour correction with it.
        let data = sky.sky.clone().unwrap_or_else(|| Arc::new(data));
        w.skies.shown.push(ShownSky { id, sky: data, pool, meshes, weights: [0.0; GROUPS], share: 0.0 });
    }

    /// Drop sky `id`'s models.
    pub fn world_remove_sky(&mut self, id: u32) {
        let Some(w) = &mut self.world else { return };
        if let Some(i) = w.skies.shown.iter().position(|s| s.id == id) {
            let sky = w.skies.shown.remove(i);
            w.skies.retired.push((FRAMES_IN_FLIGHT + 1, sky));
        }
    }

    /// Give the uploaded skies their weights, 0 to those not named, with the overriding groups in by `over`. A group's
    /// need not add up to 1. With none of them uploaded what was there stays.
    pub fn world_weigh_skies(&mut self, weights: &[(u32, Weights)], over: [f32; GROUPS - 1]) {
        let Some(w) = &mut self.world else { return };
        let of = |id: u32| weights.iter().find(|s| s.0 == id).map_or([0.0; GROUPS], |s| s.1);
        let same = w.skies.over == over && w.skies.shown.iter().all(|s| s.weights == of(s.id));
        if same || !w.skies.shown.iter().any(|s| of(s.id) != [0.0; GROUPS]) {
            return;
        }
        w.skies.over = over;
        for s in &mut w.skies.shown {
            s.weights = of(s.id);
        }
        w.relight();
    }

    /// The time of day the world shows (seconds from midnight), and how much of its clouds the skies then show.
    pub fn world_cloud_state(&self) -> (u32, f32) {
        self.world.as_ref().map_or((0, 1.0), |w| (w.sky_time, w.cloud_light.opacity))
    }

    /// The clouds to draw from now on. A model of `models` is uploaded the first time a cloud wears it.
    pub fn set_clouds(&mut self, clouds: &[Cloud], models: &HashMap<Arc<str>, Arc<CloudModel>>) {
        let mut uploads = 0;
        for c in clouds {
            if uploads == CLOUD_UPLOADS || self.world.as_ref().is_none_or(|w| w.skies.cloud_meshes.contains_key(&c.model)) {
                continue;
            }
            let Some(model) = models.get(&c.model) else { continue };
            uploads += 1;
            let mesh = self.upload_cloud(&c.model, model);
            if let Some(w) = &mut self.world {
                w.skies.cloud_meshes.insert(c.model.clone(), mesh);
            }
        }
        let (device, allocator, layout) = (&self.device, &self.allocator, self.skin_set_layout);
        let Some(w) = &mut self.world else { return };
        let skies = &mut w.skies;
        skies.order.clear();
        for c in clouds {
            let Some(Some(m)) = skies.cloud_meshes.get(&c.model) else { continue };
            // Short of its end, where the sequence would start over.
            let matrices = m.animator.pose(c.progress().min(0.9999) * m.animator.play.length_ms());
            let world = c.world();
            let (centre, radius) = posed_sphere(&m.spheres, &matrices, world);
            log::trace!("cloud {} {} at {centre:.0}, radius {radius:.0}, opacity {:.2}", c.id, c.model, c.opacity);
            skies.order.push(c.id);
            if let Some(pose) = skies.clouds.get_mut(&c.id) {
                (pose.world, pose.opacity, pose.centre, pose.radius) = (world, c.opacity, centre, radius);
                pose.matrices = matrices;
                continue;
            }
            let made = create_descriptor_pool(device, 1).and_then(|pool| {
                match make_skin_set(device, allocator, pool, layout, &matrices) {
                    Ok((buffer, set, stride)) => Ok((pool, SkinCopy { buffer, set, stride })),
                    Err(e) => {
                        unsafe { device.destroy_descriptor_pool(pool, None) };
                        Err(e)
                    }
                }
            });
            match made {
                Ok((pool, skin)) => {
                    let (model, opacity) = (c.model.clone(), c.opacity);
                    let pose = CloudPose { model, pool, skin, matrices, world, opacity, centre, radius };
                    skies.clouds.insert(c.id, pose);
                }
                Err(e) => log::warn!("world: cloud {}: {e}", c.model),
            }
        }
        let gone: Vec<u64> = skies.clouds.keys().copied().filter(|id| !skies.order.contains(id)).collect();
        for id in gone {
            let pose = skies.clouds.remove(&id).expect("listed");
            skies.retired_clouds.push((FRAMES_IN_FLIGHT + 1, pose));
        }
    }

    fn upload_cloud(&mut self, path: &str, cloud: &CloudModel) -> Option<CloudMesh> {
        let model = &cloud.model;
        let animator = PropAnimator::new(model)?;
        let pool = self.model_pool(super::world_view::sets_needed(model))?;
        let shared = self.shared_sets();
        let pose = animator.pose(0.0);
        let mesh = build_mesh(
            &self.device, &self.allocator, self.queue, self.command_pool, pool, &shared, model,
            Some(&*cloud.textures as &dyn TextureSource), false, Mat4::IDENTITY, Vec4::ONE, Some(&pose), None,
            LayeredMaterials::All, self.world.as_ref().map(|w| w.textures()),
        );
        let mesh = self.with_pool(mesh, pool, "world: cloud", path)?;
        Some(CloudMesh { mesh, animator, spheres: bone_spheres(model) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clouds_sphere_holds_its_posed_bones() {
        let spheres = [(0, Vec3::ZERO, 1.0), (1, Vec3::X, 0.5)];
        let skin = [Mat4::IDENTITY, Mat4::from_scale(Vec3::splat(4.0))];
        let (centre, radius) = posed_sphere(&spheres, &skin, Mat4::from_translation(Vec3::Y * 10.0));
        for p in [Vec3::new(-1.0, 10.0, 0.0), Vec3::new(6.0, 10.0, 0.0), Vec3::new(4.0, 12.0, 0.0)] {
            assert!((p - centre).length() <= radius + 1e-4, "{p}");
        }
        assert!(radius < 7.0);
        assert_eq!(posed_sphere(&[], &[], Mat4::IDENTITY), (Vec3::ZERO, 0.0));
    }

    #[test]
    fn no_block_is_no_shadow() {
        assert_eq!((CLOUD_VEC4, CloudBlock::NONE.focus[3]), (27, 0.0));
    }
}
