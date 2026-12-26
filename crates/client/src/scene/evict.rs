//! What the world keeps on the GPU for later, and when it lets go of it.
//!
//! A prop's or a creature's model, the figure of a humanoid's look, the item models a creature holds, a spell effect's
//! model and a ground layer are each uploaded once and shared by all that show them, a prop or building counting while it
//! is near enough for the client to have it ([`crate::near`]). They stay for a while after the last
//! of these is gone ([`gpu_memory::keep_seconds`]), as the player may turn round, and go then; the textures models share
//! go with the last model that has them ([`super::PathCache`]). Kept for the world's life they filled a card of 12 GiB
//! within a few flights over one continent.
//!
//! What goes has to be read again when it is next wanted, so [`Scene::world_let_go`] says what went, and those that read
//! each thing once ([`crate::world::Streamer`], [`crate::entities::Entities`]) forget they had.

use super::*;
use crate::gpu_memory::{self, LastUse};

/// How often it is looked for what nothing uses, in seconds.
const EVERY: f32 = 2.0;
const EVERY_SHORT: f32 = 1.0;

/// When each thing the world keeps was last in use, and what became of it.
#[derive(Default)]
pub(super) struct Keeping {
    looked: f32,
    models: LastUse<Arc<str>>,
    buildings: LastUse<Arc<str>>,
    figures: LastUse<Arc<str>>,
    held: LastUse<Arc<str>>,
    effects: LastUse<Arc<str>>,
    ground: LastUse<u32>,
    /// What was made again for having come out short of memory once: it stays as it then is.
    retried: HashSet<Arc<str>>,
    /// What went since [`Scene::world_let_go`] last said.
    pub gone: Gone,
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
    /// went since the last call. Call once a frame.
    pub fn world_let_go(&mut self, used: f32) -> Gone {
        let now = self.start.elapsed().as_secs_f32();
        let Some(w) = &mut self.world else { return Gone::default() };
        let since = now - w.keeping.looked;
        // An allocation that fails every frame has it looked for once a second.
        let short = since >= EVERY_SHORT && gpu_memory::take_shortage();
        if short || since >= EVERY {
            w.keeping.looked = now;
            w.let_go(now, if short { 0.0 } else { gpu_memory::keep_seconds(used) });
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

        let k = &mut self.keeping;
        let models = k.models.stale(self.models.keys().cloned(), &models, now, keep);
        let effects = k.effects.stale(self.effect_models.keys().cloned(), &effects, now, keep);
        let figures = k.figures.stale(self.characters.keys().cloned(), &figures, now, keep);
        let held = k.held.stale(self.held.keys().cloned(), &held, now, keep);
        let ground = k.ground.stale(self.ground.keys().copied(), &ground, now, keep);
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

    fn drop_figure(&mut self, key: &Arc<str>) {
        if let Some(c) = self.characters.remove(key) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stays_moves_up_over_what_goes() {
        let to = moved(5, &HashSet::from([0, 3]));
        assert_eq!(to, [None, Some(0), Some(1), None, Some(2)]);
        assert_eq!(split(vec!['a', 'b', 'c', 'd', 'e'], &to), (vec!['b', 'c', 'e'], vec!['a', 'd']));
        assert_eq!(moved(2, &HashSet::new()), [Some(0), Some(1)]);
    }
}
