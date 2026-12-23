//! The clouds that drift over the world (`spec/rules/clouds.md`): models a sky's cloud set lists, let go at one side of a
//! field around the viewer and carried across it at one speed. The scene draws them after the sky's own models
//! ([`crate::scene::Scene::set_clouds`]) and takes the sun's light from what lies under them.
//!
//! `OPENSTAR_HIDE_CLOUDS=1` leaves them out, to compare captures.

use std::collections::HashMap;
use std::sync::Arc;

use glam::{Mat4, Vec3};
use openstar_tables::format::Tbl;
use openstar_vfs::m3::{Model, Submesh};
use openstar_vfs::sky::clouds::CloudSets;
use openstar_vfs::FileSystem;

use crate::particles::Rng;
use crate::world::DecodedTextures;

const SETS: &str = "ClientData://DB/SkyCloudSet.tbl";
const LISTS: &str = "ClientData://DB/SkyTrackCloudSet.tbl";

/// How far the field reaches each way from the viewer (`FUN_1407c4fc0`: 2000 at `0x140b7a174`).
const REACH: f32 = 2000.0;
/// How high the clouds drift over the viewer.
const HEIGHT: f32 = 200.0;
/// Their speed, in units a second (`DAT_140c54e60`).
const SPEED: f32 = 15.0;
/// Where the field's X axis points: turned this far about Y (`DAT_140c54d10`, `FUN_1407c3b60`).
const HEADING_DEGREES: f32 = 45.0;
/// The bands across the field, each with a list of its own (`0x140c3ad70`).
const BANDS: usize = 6;
const BAND_EDGES: [f32; BANDS + 1] = [-REACH, -1200.0, -200.0, 0.0, 200.0, 1200.0, REACH];
/// Where along the field a cloud starts to fade toward its end (`DAT_140c54da0`).
const FADE_FROM: f32 = 1600.0;
/// How fast a cloud's opacity changes, a millisecond (`DAT_140c55760`).
const FADE_RATE: f32 = 0.0003;
/// The clouds of a sky with less weight than this go (`DAT_140c557c0`).
const LEAST_WEIGHT: f32 = 0.3;
/// Models a list has room for.
const LIST_MODELS: usize = 12;

/// A row of `SkyCloudSet.tbl`.
#[derive(Debug, Clone, PartialEq)]
struct Set {
    /// How many clouds the field holds.
    density: f32,
    /// Each band's row of `SkyTrackCloudSet.tbl`, 0 for none.
    bands: [u32; BANDS],
}

/// A model of a `SkyTrackCloudSet.tbl` row.
#[derive(Debug, Clone, PartialEq)]
struct Kind {
    model: Arc<str>,
    least: f32,
    most: f32,
}

/// The two tables.
#[derive(Debug, Clone, Default)]
pub struct CloudTables {
    sets: HashMap<u32, Set>,
    lists: HashMap<u32, Vec<Kind>>,
}

impl CloudTables {
    pub fn load(fs: &FileSystem) -> CloudTables {
        let table = |path: &str| -> anyhow::Result<Tbl> { Ok(Tbl::parse(fs.read(path)?)?) };
        table(SETS).and_then(|sets| CloudTables::from_tbls(&sets, &table(LISTS)?)).unwrap_or_else(|e| {
            log::warn!("clouds: {e:#}");
            CloudTables::default()
        })
    }

    fn from_tbls(sets: &Tbl, lists: &Tbl) -> anyhow::Result<CloudTables> {
        let column = |t: &Tbl, name: &str| t.column_index(name).ok_or_else(|| anyhow::anyhow!("no column {name}"));
        let (id, density) = (column(sets, "ID")?, column(sets, "density")?);
        let bands = (0..BANDS).map(|i| column(sets, &format!("skyTrackCloudSetId{i:02}"))).collect::<Result<Vec<_>, _>>()?;
        let rows = (0..sets.row_count).map(|r| {
            let set = Set { density: sets.f32(r, density), bands: std::array::from_fn(|b| sets.u32(r, bands[b])) };
            (sets.u32(r, id), set)
        });
        let of_sets = rows.collect();
        let (id, count) = (column(lists, "ID")?, column(lists, "count")?);
        let kinds = (0..LIST_MODELS)
            .map(|i| {
                let name = |what: &str| column(lists, &format!("{what}{i:02}"));
                Ok((name("model")?, name("minSize")?, name("maxSize")?))
            })
            .collect::<anyhow::Result<Vec<_>>>()?;
        let rows = (0..lists.row_count).map(|r| {
            let kinds = kinds.iter().take(lists.u32(r, count) as usize).map(|&(model, least, most)| Kind {
                model: lists.str(r, model).into(),
                least: lists.f32(r, least),
                most: lists.f32(r, most),
            });
            (lists.u32(r, id), kinds.collect())
        });
        Ok(CloudTables { sets: of_sets, lists: rows.collect() })
    }

    /// Every model set `id` can let go.
    pub fn models(&self, id: u32) -> impl Iterator<Item = &Arc<str>> {
        let bands = self.sets.get(&id).map_or([0; BANDS], |s| s.bands);
        bands.into_iter().filter_map(|b| self.lists.get(&b)).flatten().map(|k| &k.model).filter(|m| !m.is_empty())
    }

    /// How many clouds the field holds between two sets, none unless both are there.
    fn density(&self, sets: CloudSets) -> f32 {
        let of = |id| self.sets.get(&id).map(|s| s.density);
        of(sets.from).zip(of(sets.to)).map_or(0.0, |(a, b)| a + (b - a) * sets.turn)
    }
}

/// A cloud's model with its textures decoded, ready to upload.
pub struct CloudModel {
    pub model: Model,
    pub textures: Arc<DecodedTextures>,
}

/// Read the models at `paths`, on a loader's thread.
pub fn load_models<'a>(
    fs: &Arc<FileSystem>,
    paths: impl Iterator<Item = &'a Arc<str>>,
) -> HashMap<Arc<str>, Arc<CloudModel>> {
    let mut models: HashMap<Arc<str>, Model> = HashMap::new();
    for path in paths {
        if models.contains_key(path) {
            continue;
        }
        let bytes = fs.read(&crate::scene::qualify_path(path)).map_err(anyhow::Error::from);
        match bytes.and_then(|b| Ok(Model::parse(&b)?)) {
            Ok(model) => drop(models.insert(path.clone(), in_one(model))),
            // `SkyTrackCloudSet.tbl` names some that did not ship.
            Err(e) => log::debug!("clouds: {path}: {e:#}"),
        }
    }
    if models.is_empty() {
        return HashMap::new();
    }
    let textures = Arc::new(DecodedTextures::decode_all(fs.clone(), models.values()));
    let model = |(path, model)| (path, Arc::new(CloudModel { model, textures: textures.clone() }));
    models.into_iter().map(model).collect()
}

/// `model` with its submeshes joined into one draw: a cloud is up to a dozen patches of one material.
fn in_one(mut model: Model) -> Model {
    let Some(&first) = model.submeshes.first() else { return model };
    if model.submeshes.iter().any(|s| s.material != first.material) {
        return model;
    }
    let mut indices = Vec::with_capacity(model.indices.len());
    for s in &model.submeshes {
        let range = s.start_index as usize..(s.start_index + s.index_count) as usize;
        indices.extend(model.indices.get(range).unwrap_or_default().iter().map(|i| i + s.start_vertex));
    }
    model.submeshes = vec![Submesh {
        start_index: 0,
        index_count: indices.len() as u32,
        start_vertex: 0,
        vertex_count: model.vertices.len() as u32,
        ..first
    }];
    model.indices = indices;
    model
}

/// A sky as the clouds take it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CloudSky {
    pub id: u32,
    /// Its weight among all in effect.
    pub weight: f32,
    pub sets: Option<CloudSets>,
}

/// One cloud.
#[derive(Debug, Clone, PartialEq)]
pub struct Cloud {
    /// The same as long as it lasts.
    pub id: u64,
    sky: u32,
    pub model: Arc<str>,
    along: f32,
    across: f32,
    size: f32,
    pub opacity: f32,
}

impl Cloud {
    /// Its place around the viewer, who is at the origin.
    pub fn world(&self) -> Mat4 {
        Mat4::from_rotation_y(HEADING_DEGREES.to_radians())
            * Mat4::from_translation(Vec3::new(self.along, HEIGHT, self.across))
            * Mat4::from_scale(Vec3::splat(self.size))
    }

    /// How much of its way across it has gone, 0 to 1. Its model's sequence runs once over it.
    pub fn progress(&self) -> f32 {
        ((self.along + REACH) / (2.0 * REACH)).clamp(0.0, 1.0)
    }
}

/// All of them.
pub struct CloudField {
    tables: Arc<CloudTables>,
    hidden: bool,
    rng: Rng,
    clouds: Vec<Cloud>,
    /// Whether the field was filled as the world came in; from then on clouds enter at its edge.
    filled: bool,
    since_last_ms: f32,
    /// What each band let go last: sky, set and place in the list.
    last: [Option<(u32, u32, u32)>; BANDS],
    made: u64,
}

impl CloudField {
    pub fn new(tables: Arc<CloudTables>, seed: u64) -> CloudField {
        CloudField {
            tables,
            hidden: std::env::var_os("OPENSTAR_HIDE_CLOUDS").is_some(),
            rng: Rng::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15)),
            clouds: Vec::new(),
            filled: false,
            since_last_ms: 0.0,
            last: [None; BANDS],
            made: 0,
        }
    }

    /// Whether the field has had its first clouds.
    pub fn filled(&self) -> bool {
        self.filled
    }

    /// `dt_ms` on under `skies`, whose clouds show as much as `opacity`. The skies' shares and lists stay as they were
    /// for the clouds already out.
    pub fn tick(&mut self, dt_ms: f32, skies: &[CloudSky], opacity: f32) -> &[Cloud] {
        if self.hidden || skies.is_empty() {
            return &self.clouds;
        }
        if self.filled {
            self.let_go(dt_ms, skies);
        } else {
            self.filled = true;
            self.fill(skies);
        }
        for c in &mut self.clouds {
            c.along += SPEED * dt_ms / 1000.0;
            let weight = skies.iter().find(|s| s.id == c.sky).map_or(0.0, |s| s.weight);
            let target = if weight < LEAST_WEIGHT {
                0.0
            } else {
                ((REACH - c.along.abs()) / (REACH - FADE_FROM)).clamp(0.0, 1.0) * opacity
            };
            let step = FADE_RATE * dt_ms;
            c.opacity += (target - c.opacity).clamp(-step, step);
        }
        self.clouds.retain(|c| c.along <= REACH);
        &self.clouds
    }

    /// Fill the field as the world comes in (`FUN_1407c9d80`).
    fn fill(&mut self, skies: &[CloudSky]) {
        for sky in skies {
            let Some(sets) = sky.sets else { continue };
            let count = (sky.weight * self.tables.density(sets)).floor();
            for band in 0..BANDS {
                let (from, to) = (BAND_EDGES[band], BAND_EDGES[band + 1]);
                for _ in 0..((to - from) * count / (2.0 * REACH)) as u32 {
                    let along = self.rng.range(-REACH, REACH);
                    let across = self.rng.range(from, to);
                    self.add(sky.id, sets, band, along, across);
                }
            }
        }
    }

    /// Let go what is due at the field's edge.
    fn let_go(&mut self, dt_ms: f32, skies: &[CloudSky]) {
        self.since_last_ms += dt_ms;
        // One sky a frame, each as often as its weight says.
        let mut pick = self.rng.range(0.0, 1.0);
        let sky = skies.iter().find(|s| {
            pick -= s.weight;
            pick < 0.0
        });
        let Some((id, sets)) = sky.and_then(|s| Some((s.id, s.sets?))) else { return };
        let due = self.tables.density(sets) * SPEED * self.since_last_ms / 1000.0 / (2.0 * REACH);
        if due < 1.0 {
            return;
        }
        self.since_last_ms = 0.0;
        for _ in 0..due as u32 {
            let across = self.rng.range(-REACH, REACH);
            let band = (0..BANDS).find(|&b| across < BAND_EDGES[b + 1]).unwrap_or(BANDS - 1);
            self.add(id, sets, band, -REACH, across);
        }
    }

    /// A cloud of one of a sky's two sets, never the one its band let go last when it has another.
    fn add(&mut self, sky: u32, sets: CloudSets, band: usize, along: f32, across: f32) {
        let set = if self.rng.range(0.0, 1.0) < sets.turn { sets.to } else { sets.from };
        let Some(kinds) = self.tables.sets.get(&set).and_then(|s| self.tables.lists.get(&s.bands[band])) else { return };
        let Some(end) = (kinds.len() as u32).checked_sub(1) else { return };
        let mut kind = self.rng.randi(0, end);
        if end > 0 && self.last[band] == Some((sky, set, kind)) {
            kind = if kind == end { kind - 1 } else { kind + 1 };
        }
        self.last[band] = Some((sky, set, kind));
        let Kind { model, least, most } = &kinds[kind as usize];
        if model.is_empty() {
            return;
        }
        self.made += 1;
        let size = self.rng.range(*least, *most);
        self.clouds.push(Cloud { id: self.made, sky, model: model.clone(), along, across, size, opacity: 0.0 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(density: f32, kinds: usize) -> CloudField {
        let kind = |i: usize| Kind { model: format!("{i}.m3").into(), least: 0.5, most: 1.0 };
        let tables = CloudTables {
            sets: HashMap::from([(1, Set { density, bands: [7; BANDS] }), (2, Set { density: 0.0, bands: [0; BANDS] })]),
            lists: HashMap::from([(7, (0..kinds).map(kind).collect())]),
        };
        CloudField::new(Arc::new(tables), 1)
    }

    fn sky(weight: f32) -> CloudSky {
        CloudSky { id: 5, weight, sets: Some(CloudSets { from: 1, to: 1, turn: 0.0 }) }
    }

    #[test]
    fn the_field_fills_as_the_world_comes_in() {
        let mut f = field(40.0, 3);
        f.tick(0.0, &[sky(1.0)], 1.0);
        // 40 over the field: 8 in each outer band, 10 in the next, 2 in the middle ones.
        assert_eq!(f.clouds.len(), 40);
        let inner = f.clouds.iter().filter(|c| c.across.abs() < 200.0).count();
        assert_eq!(inner, 4);
        assert!(f.clouds.iter().all(|c| c.opacity == 0.0 && (0.5..=1.0).contains(&c.size)));
        // Half a sky brings half as many, and a set that is not there none.
        let mut half = field(40.0, 3);
        half.tick(0.0, &[sky(0.5)], 1.0);
        assert_eq!(half.clouds.len(), 20);
        let mut none = field(40.0, 3);
        let gone = CloudSky { sets: Some(CloudSets { from: 1, to: 9, turn: 0.0 }), ..sky(1.0) };
        assert!(none.tick(0.0, &[gone], 1.0).is_empty());
    }

    #[test]
    fn clouds_drift_across_and_keep_their_number() {
        let mut f = field(40.0, 3);
        f.tick(0.0, &[sky(1.0)], 1.0);
        let first = f.clouds[0].clone();
        f.tick(1000.0, &[sky(1.0)], 1.0);
        assert!((f.clouds[0].along - first.along - 15.0).abs() < 1e-3);
        assert!((f.clouds[0].opacity - 0.3).abs() < 1e-3 || first.along.abs() > FADE_FROM);
        // After more than one crossing all are new, and about as many.
        for _ in 0..6000 {
            f.tick(50.0, &[sky(1.0)], 1.0);
        }
        assert!(f.clouds.iter().all(|c| c.id > 40));
        assert!((30..=42).contains(&f.clouds.len()), "{}", f.clouds.len());
        assert!(f.clouds.iter().all(|c| c.along >= -REACH && c.along <= REACH));
    }

    #[test]
    fn they_fade_at_the_edges_and_with_their_sky() {
        let mut f = field(40.0, 3);
        f.tick(0.0, &[sky(1.0)], 1.0);
        f.tick(4000.0, &[sky(1.0)], 0.5);
        for c in &f.clouds {
            let edge = ((REACH - c.along.abs()) / 400.0).clamp(0.0, 1.0);
            assert!((c.opacity - 0.5 * edge).abs() < 1e-3, "{c:?}");
        }
        f.tick(4000.0, &[sky(0.2)], 0.5);
        assert!(f.clouds.iter().all(|c| c.opacity == 0.0));
    }

    #[test]
    fn a_band_does_not_repeat_itself() {
        let mut f = field(40.0, 2);
        for _ in 0..20 {
            f.add(5, CloudSets { from: 1, to: 1, turn: 0.0 }, 0, 0.0, -1500.0);
        }
        assert!(f.clouds.windows(2).all(|w| w[0].model != w[1].model));
    }

    #[test]
    fn the_field_drifts_toward_plus_x_minus_z() {
        let at = |along| Cloud {
            id: 0, sky: 0, model: "".into(), along, across: 0.0, size: 2.0, opacity: 0.0,
        };
        let way = (at(100.0).world() - at(0.0).world()).w_axis.truncate();
        assert!((way - Vec3::new(1.0, 0.0, -1.0) * 100.0 * std::f32::consts::FRAC_1_SQRT_2).length() < 1e-3);
        assert_eq!((at(-REACH).progress(), at(0.0).progress(), at(REACH).progress()), (0.0, 0.5, 1.0));
        assert_eq!(at(0.0).world().transform_point3(Vec3::ZERO).y, HEIGHT);
    }
}
