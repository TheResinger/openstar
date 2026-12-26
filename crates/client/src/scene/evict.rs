//! What the world keeps on the GPU for later, and when it lets go of it.
//!
//! A prop's or a creature's model, the figure of a humanoid's look, the item models a creature holds, a spell effect's
//! model and a ground layer are each uploaded once and shared by all that show them, a prop or building counting while it
//! is near enough for the client to have it ([`crate::near`]). They stay for a while after the last
//! of these is gone ([`gpu_memory::keep_seconds`]), as the player may turn round, and go then; the textures models share
//! go with the last model that has them ([`super::PathCache`]). Kept for the world's life they filled a card of 12 GiB
//! within a few flights over one continent.
//!
//! The textures of the water, the clutter and the particles, the clutter's models and the clouds' go by the same rule, each
//! pass knowing what it draws with.
//!
//! What goes has to be read again when it is next wanted, so [`Scene::world_let_go`] says what went, and those that read
//! each thing once ([`crate::world::Streamer`], [`crate::entities::Entities`]) forget they had.

use openstar_vfs::tex;

use super::*;
use crate::costume::{ATLAS_LEVELS, ATLAS_SIDE};
use crate::gpu_memory::{self, LastUse};
use crate::textures;

/// How often it is looked for what nothing uses, in seconds.
const EVERY: f32 = 2.0;
const EVERY_SHORT: f32 = 1.0;
/// How often it is looked how near the figures are seen from.
const EVERY_FIGURES: f32 = 0.25;
/// The atlases of a figure are for this part of the distance it is seen from. The client makes them larger on the GPU the
/// frame they are wanted; here the figure is assembled again, and has until the distance is half for it. That takes a third
/// of a second for each, one after the other, too long for a crowd one runs into: so they are made smaller only while memory
/// is short, where the client always does.
const AHEAD: f32 = 0.5;

/// When each thing the world keeps was last in use, and what became of it.
#[derive(Default)]
pub(super) struct Keeping {
    looked: f32,
    figures_looked: f32,
    models: LastUse<Arc<str>>,
    buildings: LastUse<Arc<str>>,
    figures: LastUse<Arc<str>>,
    held: LastUse<Arc<str>>,
    effects: LastUse<Arc<str>>,
    ground: LastUse<u32>,
    clouds: LastUse<Arc<str>>,
    /// What was made again for having come out short of memory once: it stays as it then is.
    retried: HashSet<Arc<str>>,
    /// What went since [`Scene::world_let_go`] last said.
    pub gone: Gone,
}

type Unused = (Vec<GpuImage>, Vec<vk::DescriptorSet>);

/// Images and descriptor sets nothing draws with any more, until no frame in flight can be drawing with them either.
#[derive(Default)]
pub(in crate::scene) struct Retiring {
    waiting: Vec<(usize, Unused)>,
    /// Sets that can be written again.
    pub spare: Vec<vk::DescriptorSet>,
}

impl Retiring {
    pub fn add(&mut self, images: Vec<GpuImage>, sets: Vec<vk::DescriptorSet>) {
        if !images.is_empty() || !sets.is_empty() {
            self.waiting.push((FRAMES_IN_FLIGHT + 1, (images, sets)));
        }
    }

    /// Free what no frame draws with any more. Call once a frame.
    pub fn frame(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        for (images, sets) in due(&mut self.waiting) {
            images.into_iter().for_each(|image| destroy_image(device, allocator, Some(image)));
            self.spare.extend(sets);
        }
    }

    /// Free all of it; the sets go with their pool. The GPU must be idle.
    pub fn clear(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        let images = self.waiting.drain(..).flat_map(|(_, (images, _))| images);
        images.for_each(|image| destroy_image(device, allocator, Some(image)));
        self.spare.clear();
    }

    /// How many sets wait.
    pub fn sets(&self) -> usize {
        self.waiting.iter().map(|(_, (_, sets))| sets.len()).sum()
    }
}

/// Free `thing` on another thread: a figure's animator has its body's every track, some 17 ms to free, and a town left
/// behind has sixty of them.
fn drop_elsewhere<T: Send + 'static>(thing: T) {
    use std::sync::mpsc::{channel, Sender};
    static TO: std::sync::LazyLock<Option<Sender<Box<dyn Send>>>> = std::sync::LazyLock::new(|| {
        let (tx, rx) = channel::<Box<dyn Send>>();
        let run = std::thread::Builder::new().name("scene-drop".into()).spawn(move || rx.into_iter().for_each(drop));
        run.ok().map(|_| tx)
    });
    // Without the thread, or once it is gone, it is freed here.
    if let Some(to) = &*TO {
        let _ = to.send(Box::new(thing));
    }
}

/// Count one frame off those `waiting`, and take out the ones that have waited theirs.
fn due<T>(waiting: &mut Vec<(usize, T)>) -> Vec<T> {
    waiting.iter_mut().for_each(|(left, _)| *left = left.saturating_sub(1));
    waiting.extract_if(.., |(left, _)| *left == 0).map(|(_, t)| t).collect()
}

/// What the world let go of, which has to be read again to be shown again.
#[derive(Debug, Default)]
pub struct Gone {
    /// The keys of models, buildings, figures and held sets.
    pub keys: Vec<Arc<str>>,
    /// The keys of textures ([`world::texture_key`]).
    pub textures: Vec<String>,
    /// Some of `keys` are in use, and are to be read again now.
    pub wanted: bool,
    /// The keys of figures to be assembled again, which stay until they are: they are seen from nearer or further off than
    /// their atlases are for.
    pub figures: Vec<Arc<str>>,
}

/// Where each of `count` things is once those of `gone` are taken out, `None` for these.
fn moved(count: usize, gone: &HashSet<usize>) -> Vec<Option<usize>> {
    let mut next = 0;
    (0..count)
        .map(|i| {
            let to = (!gone.contains(&i)).then_some(next);
            next += usize::from(to.is_some());
            to
        })
        .collect()
}

/// `list` without those that [`moved`] nowhere, and these.
fn split<T>(list: Vec<T>, to: &[Option<usize>]) -> (Vec<T>, Vec<T>) {
    let (kept, gone): (Vec<_>, Vec<_>) = list.into_iter().zip(to).partition(|(_, to)| to.is_some());
    let only = |list: Vec<(T, &Option<usize>)>| list.into_iter().map(|(t, _)| t).collect();
    (only(kept), only(gone))
}

impl Scene {
    /// Let go of what nothing of the world has used for a while, `used` of the device's memory being taken, or of all that
    /// nothing uses when an allocation has failed; what came out short of memory is then to be made once more. Returns what
    /// went since the last call. Call once a frame, with the picture's height in pixels.
    pub fn world_let_go(&mut self, used: f32, height: f32) -> Gone {
        let now = self.start.elapsed().as_secs_f32();
        self.clutter_pass.retiring.frame(&self.device, &self.allocator);
        if let Some(pass) = &mut self.water_pass {
            pass.retiring.frame(&self.device, &self.allocator);
        }
        if let Some(pass) = &mut self.particle_pass {
            pass.retiring.frame(&self.device, &self.allocator);
        }
        let Some(w) = &mut self.world else { return Gone::default() };
        (w.height, w.tight) = (height, gpu_memory::is_tight(used));
        if now - w.keeping.figures_looked >= EVERY_FIGURES {
            w.keeping.figures_looked = now;
            w.look_at_figures();
        }
        let since = now - w.keeping.looked;
        // An allocation that fails every frame has it looked for once a second.
        let short = since >= EVERY_SHORT && gpu_memory::take_shortage();
        if short || since >= EVERY {
            w.keeping.looked = now;
            let keep = if short { 0.0 } else { gpu_memory::keep_seconds(used) };
            w.let_go(now, keep);
            self.clutter_pass.let_go(now, keep);
            if let Some(pass) = &mut self.water_pass {
                pass.let_go(now, keep);
            }
            if let Some(pass) = &mut self.particle_pass {
                pass.let_go(&self.particle_draws, now, keep);
            }
            if short {
                w.make_again();
            }
        }
        std::mem::take(&mut w.keeping.gone)
    }
}

impl WorldView {
    /// Let go of what nothing has used for `keep` seconds at `now`.
    fn let_go(&mut self, now: f32, keep: f32) {
        // The map's props and buildings, and the units.
        let mut models: HashSet<Arc<str>> = HashSet::new();
        let mut buildings: HashSet<Arc<str>> = HashSet::new();
        let mut use_model = |key: &str| {
            if let Some((key, _)) = self.models.get_key_value(key) {
                if !models.contains(key) {
                    models.insert(key.clone());
                }
            }
        };
        let near = |id: &u32| self.near.as_ref().is_none_or(|ids| ids.contains(id));
        self.props.iter().filter(|(id, _)| near(id)).for_each(|(_, p)| use_model(&p.path));
        for (_, b) in self.placed_buildings.iter().filter(|(id, _)| near(id)) {
            if buildings.contains(b.key.as_str()) {
                continue;
            }
            buildings.insert(b.key.as_str().into());
            let Some(building) = self.buildings.get(&b.key) else { continue };
            building.parts.iter().for_each(|p| use_model(&p.model));
            building.rooms.iter().for_each(|r| use_model(&r.model));
        }
        let (mut figures, mut held) = (HashSet::new(), HashSet::new());
        for u in &self.units {
            use_model(&u.key);
            figures.insert(u.key.clone());
            held.extend(u.held.clone());
        }
        let playing: HashSet<usize> = self.effect_poses.values().map(|p| p.mesh).collect();
        let effects = self.effect_models.iter().filter(|(_, mesh)| mesh.is_some_and(|m| playing.contains(&m)));
        let effects: HashSet<Arc<str>> = effects.map(|(path, _)| path.clone()).collect();
        let ground: HashSet<u32> = self.tile_layers.values().flatten().copied().collect();
        let clouds = self.skies.cloud_models_drawn();

        let k = &mut self.keeping;
        let models = k.models.stale(self.models.keys().cloned(), &models, now, keep);
        let effects = k.effects.stale(self.effect_models.keys().cloned(), &effects, now, keep);
        let figures = k.figures.stale(self.characters.keys().cloned(), &figures, now, keep);
        let held = k.held.stale(self.held.keys().cloned(), &held, now, keep);
        let ground = k.ground.stale(self.ground.keys().copied(), &ground, now, keep);
        let clouds = k.clouds.stale(self.skies.cloud_models(), &clouds, now, keep);
        self.retired_meshes.extend(self.skies.drop_cloud_models(&clouds).map(|mesh| (FRAMES_IN_FLIGHT + 1, mesh)));
        let buildings = k.buildings.stale(self.buildings.keys().map(|key| key.as_str().into()), &buildings, now, keep);

        if !models.is_empty() || !figures.is_empty() || !effects.is_empty() || !ground.is_empty() {
            log::debug!(
                "world: let go of {} models, {} buildings, {} figures, {} held sets, {} effect models and {} ground layers not used for {keep} s",
                models.len(), buildings.len(), figures.len(), held.len(), effects.len(), ground.len(),
            );
        }
        for key in models.iter().chain(&figures).chain(&held) {
            self.keeping.retried.remove(key);
        }
        self.drop_models(&models, &effects);
        figures.iter().for_each(|key| self.drop_figure(key));
        held.iter().for_each(|key| self.drop_held(key));
        for key in &buildings {
            self.buildings.remove(&**key);
        }
        for id in ground {
            let image = self.ground.remove(&id).and_then(|g| g.image);
            self.retired_images.extend(image.map(|image| (FRAMES_IN_FLIGHT + 1, image)));
        }
        self.keeping.gone.keys.extend(models.into_iter().chain(buildings).chain(figures).chain(held));
    }

    /// Have what came out short of memory, or not at all, made once more. What did so twice stays as it is until it is let
    /// go of.
    fn make_again(&mut self) {
        let missed: Vec<Arc<str>> = std::mem::take(&mut self.missed)
            .into_iter()
            .filter(|key| self.keeping.retried.insert(key.clone()))
            .collect();
        if missed.is_empty() {
            return;
        }
        let models: Vec<Arc<str>> = missed.iter().filter(|key| self.models.contains_key(*key)).cloned().collect();
        self.drop_models(&models, &[]);
        for key in &missed {
            self.drop_figure(key);
            self.drop_held(key);
        }
        // The models of a building are asked for with it.
        let of: Vec<Arc<str>> = self
            .buildings
            .iter()
            .filter(|(_, b)| b.parts.iter().any(|p| models.contains(&p.model)))
            .map(|(key, _)| key.as_str().into())
            .collect();
        log::info!("world: making {} things again that there was no memory for", missed.len());
        let gone = &mut self.keeping.gone;
        gone.keys.extend(missed.into_iter().chain(of));
        gone.wanted = true;
    }

    /// Take out the models of `keys` and the effect models of `paths`, whose meshes go once no frame in flight draws them.
    fn drop_models(&mut self, keys: &[Arc<str>], paths: &[Arc<str>]) {
        if keys.is_empty() && paths.is_empty() {
            return;
        }
        let mut meshes: HashSet<usize> = keys.iter().filter_map(|key| self.models.remove(key).flatten()).collect();
        meshes.extend(paths.iter().filter_map(|path| self.effect_models.remove(path).flatten()));
        let mut lamps = HashSet::new();
        for key in keys {
            self.model_shapes.remove(&**key);
            self.sectors.remove(&**key);
            self.creatures.remove(key);
            self.creature_states.remove(key);
            self.cameras.remove(key);
            lamps.extend(self.lamp_of.remove(key));
        }
        let to = moved(self.meshes.len(), &meshes);
        let (kept, gone) = split(std::mem::take(&mut self.meshes), &to);
        self.meshes = kept;
        self.retired_meshes.extend(gone.into_iter().map(|m| (FRAMES_IN_FLIGHT + 1, m.mesh)));
        let at = |i: usize| to.get(i).copied().flatten();
        for mesh in self.models.values_mut().chain(self.effect_models.values_mut()) {
            *mesh = mesh.and_then(at);
        }
        for pose in self.effect_poses.values_mut() {
            pose.mesh = at(pose.mesh).expect("a playing effect's model is in use");
        }
        self.prop_states = std::mem::take(&mut self.prop_states).into_iter().filter_map(|(i, s)| Some((at(i)?, s))).collect();
        let seen = self.model_seen.get_mut();
        seen.resize(to.len(), false);
        *seen = split(std::mem::take(seen), &to).0;
        self.model_posed.resize(to.len(), 0);
        self.model_posed = split(std::mem::take(&mut self.model_posed), &to).0;
        let to = moved(self.lamps.len(), &lamps);
        self.lamps = split(std::mem::take(&mut self.lamps), &to).0;
        for lamp in self.lamp_of.values_mut() {
            *lamp = to[*lamp].expect("its key went with it");
        }
        self.placements = None;
    }

    /// The mips the skin's and the armour's atlas of the figure `key` are to begin with, by the nearest unit that wears it
    /// (`FUN_1401e1a80`); `None` while none does.
    pub(super) fn atlas_levels_seen(&self, key: &str, densities: [Option<f32>; 2]) -> Option<[usize; 2]> {
        let camera = &self.camera;
        let pixel = textures::pixel(camera.fov_for_aspect(self.aspect.get()), self.height);
        let worn = self.units.iter().filter(|u| &*u.key == key).map(|u| {
            let (centre, radius) = self.unit_sphere(key, u.world);
            let scale = u.world.x_axis.truncate().length().max(1e-3);
            textures::metres_per_pixel((centre - camera.eye).length() * AHEAD, radius, WORLD_NEAR, scale, pixel)
        });
        let metres = worn.min_by(f32::total_cmp)?;
        Some(densities.map(|density| atlas_level(density, metres, textures::skip())))
    }

    /// Ask for the figures again whose atlases are too small for how they are seen, or needlessly large while memory is short.
    fn look_at_figures(&mut self) {
        let other = |(key, c): (&Arc<str>, &Character)| {
            let wanted = self.atlas_levels_seen(key, c.atlas_densities)?;
            let differs = wanted.iter().zip(c.atlas_levels).any(|(&wanted, have)| is_other(have, wanted, self.tight));
            (differs && !self.remaking.contains(key)).then(|| key.clone())
        };
        let figures: Vec<Arc<str>> = self.characters.iter().filter_map(other).collect();
        self.remaking.extend(figures.iter().cloned());
        self.keeping.gone.figures.extend(figures);
    }

    fn drop_figure(&mut self, key: &Arc<str>) {
        self.remaking.remove(key);
        if let Some(mut c) = self.characters.remove(key) {
            drop_elsewhere(c.animator.take());
            self.retired_meshes.extend(character_meshes(c).into_iter().map(|m| (FRAMES_IN_FLIGHT + 1, m)));
        }
    }

    fn drop_held(&mut self, key: &Arc<str>) {
        let Some(set) = self.held.remove(key) else { return };
        let retired = &mut self.retired_meshes;
        // The pool goes with the first of them (a set of none has no pool).
        let mut pool = Some(set.pool);
        retired.extend(set.attachments.into_iter().map(|a| (FRAMES_IN_FLIGHT + 1, Mesh { pool: pool.take(), ..a.mesh })));
    }
}

/// The mip an atlas is wanted at that repeats `density` times a metre, a pixel covering `metres`. One that no model of the
/// figure reads has no density and is the smallest there is: the client starts from an infinite one (`FUN_1401e7fb0`).
pub(super) fn atlas_level(density: Option<f32>, metres: f32, least: u32) -> usize {
    density.map_or(ATLAS_LEVELS - 1, |d| tex::level_of(ATLAS_SIDE, d * metres, least, 0.0, ATLAS_LEVELS))
}

/// Whether an atlas that begins with mip `have` is to be made again to begin with `wanted`: at once when that is larger, and
/// only for two steps when smaller, as the client waits too (5 s, `0x1401e1ca2`), and while memory is `tight`.
fn is_other(have: usize, wanted: usize, tight: bool) -> bool {
    wanted < have || tight && wanted >= have + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_atlas_is_as_large_as_it_is_seen() {
        // Half a repeat a metre: 512 texels, which a pixel of 2 mm just about shows one by one.
        let at = |metres| atlas_level(Some(0.5), metres, 0);
        assert_eq!([0.0005, 0.002, 0.004, 0.02, 1.0].map(at), [0, 0, 1, 3, 6]);
        assert_eq!((atlas_level(Some(0.5), 0.0005, 1), atlas_level(None, 0.0005, 0)), (1, 6));
        let other = |tight| [1, 2, 3, 4].map(|wanted| is_other(2, wanted, tight));
        assert_eq!((other(true), other(false)), ([true, false, false, true], [true, false, false, false]));
    }

    #[test]
    fn what_retires_waits_its_frames() {
        let mut waiting = vec![(2, 'a'), (1, 'b')];
        assert_eq!(due(&mut waiting), ['b']);
        waiting.push((3, 'c'));
        assert_eq!(due(&mut waiting), ['a']);
        assert_eq!((due(&mut waiting), due(&mut waiting), waiting.len()), (vec![], vec!['c'], 0));
    }

    #[test]
    fn what_stays_moves_up_over_what_goes() {
        let to = moved(5, &HashSet::from([0, 3]));
        assert_eq!(to, [None, Some(0), Some(1), None, Some(2)]);
        assert_eq!(split(vec!['a', 'b', 'c', 'd', 'e'], &to), (vec!['b', 'c', 'e'], vec!['a', 'd']));
        assert_eq!(moved(2, &HashSet::new()), [Some(0), Some(1)]);
    }
}
