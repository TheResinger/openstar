//! The weather (`spec/rules/weather.md`): the particle models a sky's `.sky` file lists (falling snow, rain, dust,
//! embers, fireflies), played around the viewer while that sky is in effect. They are effect models like the spells'
//! ([`crate::particles::FxModel`]), whose emitters fill a box around the camera and wrap in it, so they follow the
//! viewer while their particles stay where they were in the world.
//!
//! Several skies blend into each other ([`crate::world_sky::WorldSkies::in_effect`]), and each one's particulates draw as strong as its
//! share among those that have a say in the weather ([`blend::shares`]). The `.sky` files are read on a thread of their own
//! and the models loaded on [`FxLoader`]'s.
//!
//! `particle.envParticleScale` thins what they spawn (`spec/rules/particles.md` §7.1 step 2, `spec/rules/weather.md` §7).
//!
//! `OPENSTAR_HIDE_WEATHER=1` leaves the weather out, to compare captures.
//!
//! Only their particles are drawn. `Grass_LightDirectional_GRN.m3` (Galeras) also holds a human figure with the
//! human's skin and a plain grey sheet, the makers' reference for size and ground, which showed as a T-posed man
//! in a dark sheet wherever that sky had a say. **PROVISIONAL**: that the client draws none of these models'
//! meshes; which of its two switches, if either, sees to that was not read.
//!
//! **PROVISIONAL**: that the models stand at the camera (the sky manager's caller was not read); the switches at the
//! model's vtable `+0x128` and `+0x140`, which the client sets to 1, are not known and do nothing here; that the
//! particle scale thins every emitter of these models and of the water's motes (it is measured on the snow alone).

use std::collections::HashMap;
use std::sync::Arc;
use std::thread::JoinHandle;

use glam::Mat4;
use openstar_vfs::sky::blend::{self, Weights};
use openstar_vfs::sky::{Sky, MAX_PARTICULATES};
use openstar_vfs::FileSystem;

use crate::particles::{FxModel, FxSim, FxSims, Layers};
use crate::scene::{EffectMeshDraw, FxDraw, View, NO_TINT};
use crate::spell_fx::{FxLoader, Playing, Slot, SEQ_STAND};

/// What a `.sky` says of the weather.
#[derive(Debug, Clone, Default)]
struct Listing {
    /// Whether the sky has a say in it ([`Sky::sets_particulates`]).
    counts: bool,
    /// Its models' paths.
    models: Vec<Arc<str>>,
}

/// A sky's listing, or the thread reading it.
enum Listed {
    Reading(JoinHandle<Listing>),
    Ready(Listing),
}

/// One of a sky's models, playing.
struct Playback {
    sky: u32,
    path: Arc<str>,
    fx: Arc<FxModel>,
    sims: FxSims,
    sequence: Playing,
    /// Its opacity, its sky's share.
    opacity: f32,
    skin: Vec<Mat4>,
}

/// The `sky` of the motes in the water, which are no sky's: they are there whole while the eye is under water.
const MOTES: u32 = u32::MAX;


/// The weather around the player.
pub struct Weather {
    fs: Arc<FileSystem>,
    hidden: bool,
    skies: HashMap<u32, Listed>,
    loader: FxLoader,
    playing: Vec<Playback>,
    /// Models started so far: their seeds.
    started: u64,
    /// `particle.envParticleScale` (0..1): how much of its particles the weather spawns.
    pub amount: f32,
}

impl Weather {
    pub fn new(fs: Arc<FileSystem>) -> Weather {
        Weather {
            loader: FxLoader::new(fs.clone(), "weather-fx"),
            fs,
            hidden: std::env::var_os("OPENSTAR_HIDE_WEATHER").is_some(),
            skies: HashMap::new(),
            playing: Vec::new(),
            started: 0,
            amount: 1.0,
        }
    }

    /// Stop everything: another world.
    pub fn clear(&mut self) {
        self.playing.clear();
    }

    /// Advance by `dt` seconds with the camera at `eye` and `skies` (`WorldSky.tbl` ids and weights) in effect, the
    /// overriding groups in by `over`, and return what to draw. `motes` is the model of what drifts in the water the eye is in
    /// (`WorldWaterType.particleFile`), which the client plays at the eye as it does a sky's (`0x14035fe90`).
    pub fn tick(
        &mut self, dt: f32, view: View, skies: &[(u32, Weights)], over: [f32; 2], motes: Option<&Arc<str>>,
    ) -> (Vec<FxDraw>, Vec<EffectMeshDraw>) {
        if self.hidden {
            return Default::default();
        }
        self.loader.poll();
        for &(id, _) in skies {
            self.read(id);
        }
        // A sky still being read has no say yet, as one still loading has none in the client.
        let known: Vec<(u32, Weights, bool)> = skies
            .iter()
            .filter_map(|&(id, w)| match self.skies.get(&id) {
                Some(Listed::Ready(l)) => Some((id, w, l.counts)),
                _ => None,
            })
            .collect();
        let shares = shares(&known, over);
        let share = |p: &Playback| match p.sky {
            MOTES => f32::from(motes == Some(&p.path)),
            id => shares.iter().find(|s| s.0 == id).map_or(0.0, |s| s.1),
        };
        self.playing.retain(|p| share(p) > 0.0);
        for &(id, _) in shares.iter().filter(|s| s.1 > 0.0) {
            self.start(id);
        }
        if let Some(path) = motes {
            self.start_model(MOTES, path);
        }
        let dt_ms = (dt * 1000.0).max(0.0);
        let world = Mat4::from_translation(view.eye);
        for p in &mut self.playing {
            p.opacity = share(p);
            set_amount(&mut p.sims, self.amount);
            p.sequence.clock_ms += dt_ms;
            let layers = p.layers();
            p.skin = p.fx.advance(&mut p.sims, dt_ms, &layers, world, None, None, Some(view));
        }
        let particles = self.playing.iter().flat_map(Playback::draws).collect();
        // No meshes: what the four models with triangles of their own hold is their makers' scenery, not weather
        // (`spec/rules/weather.md` §5).
        let meshes = Vec::new();
        (particles, meshes)
    }

    /// Read sky `id`'s listing off this thread unless that is done or under way.
    fn read(&mut self, id: u32) {
        match self.skies.get(&id) {
            None => {
                let fs = self.fs.clone();
                let job = std::thread::Builder::new().name("weather-sky".into()).spawn(move || listing(&fs, id));
                let listed = match job {
                    Ok(job) => Listed::Reading(job),
                    Err(e) => {
                        log::warn!("weather: sky thread: {e}");
                        Listed::Ready(Listing::default())
                    }
                };
                self.skies.insert(id, listed);
            }
            Some(Listed::Reading(job)) if job.is_finished() => {
                let Some(Listed::Reading(job)) = self.skies.remove(&id) else { return };
                let listing = job.join().unwrap_or_else(|_| {
                    log::warn!("weather: reading sky {id} panicked");
                    Listing::default()
                });
                self.skies.insert(id, Listed::Ready(listing));
            }
            _ => {}
        }
    }

    /// Start sky `id`'s models that are loaded and not playing, and load the others.
    fn start(&mut self, id: u32) {
        let Some(Listed::Ready(listing)) = self.skies.get(&id) else { return };
        for path in listing.models.clone() {
            self.start_model(id, &path);
        }
    }

    /// Start one of `sky`'s models unless it plays, once it is loaded.
    fn start_model(&mut self, sky: u32, path: &Arc<str>) {
        if self.playing.iter().any(|p| p.sky == sky && p.path == *path) {
            return;
        }
        self.loader.request(path);
        let Some(Slot::Ready(fx)) = self.loader.get(path) else { return };
        self.started += 1;
        log::debug!("weather: {} plays {path}", if sky == MOTES { "the water".to_string() } else { format!("sky {sky}") });
        self.playing.push(Playback {
            sky,
            path: path.clone(),
            fx: fx.clone(),
            sims: fx.sims(self.started.wrapping_mul(0x9E37_79B9_7F4A_7C15)),
            sequence: Playing::new(SEQ_STAND, &**fx),
            opacity: 0.0,
            skin: Vec::new(),
        });
    }
}

impl Playback {
    fn layers(&self) -> Layers {
        self.fx.layers([(self.sequence.time(), 1.0)], self.sequence.clock_ms)
    }

    /// Its emitters, faded by its opacity: the client multiplies the opacity curve's samples by the instance's.
    fn draws(&self) -> Vec<FxDraw> {
        let mut draws = self.fx.draws(&self.sims, &self.layers(), NO_TINT);
        for d in &mut draws {
            match d {
                FxDraw::Particles(d) => d.look.opacity = d.look.opacity.map(|o| o * self.opacity),
                FxDraw::Ribbon(d) => d.strip.opacity *= self.opacity,
            }
        }
        draws
    }
}

/// Have every emitter of a weather model spawn `amount` of what it would (`particle.envParticleScale`,
/// `spec/rules/weather.md` §5). Ribbons have no spawn accumulator of this kind.
fn set_amount(sims: &mut FxSims, amount: f32) {
    for (_, sim) in sims {
        if let FxSim::Emitter(sim) = sim {
            sim.amount = amount;
        }
    }
}

/// Read what sky `id`'s file lists.
fn listing(fs: &FileSystem, id: u32) -> Listing {
    let Some(path) = crate::backdrop::sky_path(fs, id) else { return Listing::default() };
    let sky = fs.read(&path).map_err(anyhow::Error::from).and_then(|b| Ok(Sky::parse(&b)?));
    match sky {
        Ok(sky) => Listing {
            counts: sky.sets_particulates,
            models: sky
                .particulates
                .iter()
                .take(MAX_PARTICULATES)
                .filter(|p| !p.is_empty())
                .map(|p| p.as_str().into())
                .collect(),
        },
        Err(e) => {
            log::warn!("weather: {path}: {e:#}");
            Listing::default()
        }
    }
}

/// Each sky's share of the weather, from its id, its weights and whether it has a say in it (`0x1407c6e17`). A sky
/// without a list is left out, so it clears the weather by listing a model of nothing (`None.m3`), not by listing none.
fn shares(skies: &[(u32, Weights, bool)], over: [f32; 2]) -> Vec<(u32, f32)> {
    let weights: Vec<Weights> = skies.iter().map(|s| s.1).collect();
    let (shares, _) = blend::shares(&weights, over, |i| skies[i].2);
    skies.iter().map(|s| s.0).zip(shares).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_blending_skies_share_the_weather_by_their_weights() {
        let place = |skies: &[(u32, f32, bool)]| {
            let skies: Vec<_> = skies.iter().map(|&(id, w, counts)| (id, [w, 0.0, 0.0], counts)).collect();
            shares(&skies, [0.0; 2])
        };
        assert_eq!(place(&[(1, 0.75, true), (2, 0.25, true)]), [(1, 0.75), (2, 0.25)]);
        // A sky with no list leaves the others whole.
        assert_eq!(place(&[(1, 0.25, true), (2, 0.5, false), (3, 0.25, true)]), [(1, 0.5), (2, 0.0), (3, 0.5)]);
        assert_eq!(place(&[(1, 1.0, false)]), [(1, 0.0)]);
        assert_eq!(place(&[(1, 0.0, true)]), [(1, 0.0)]);
        // The dead's sky goes over the place's by its share, but not if it lists nothing.
        let dead = |counts| shares(&[(1, [1.0, 0.0, 0.0], true), (97, [0.0, 0.0, 1.0], counts)], [0.0, 0.25]);
        assert_eq!((dead(true), dead(false)), (vec![(1, 0.75), (97, 0.25)], vec![(1, 1.0), (97, 0.0)]));
    }
}
