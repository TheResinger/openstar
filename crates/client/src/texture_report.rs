//! `--texture-memory <world id> <x> <z> [<distance>]`: what the textures of the models a map places about a point come to on
//! the GPU, from the files alone, with no device. A dev tool to size up a place without going there.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use anyhow::{anyhow, bail};
use glam::{Mat4, Vec3};
use openstar_vfs::area::{self, Area, Prop};
use openstar_vfs::m3::Model;
use openstar_vfs::{tex, FileSystem};

use crate::structure::{self, BuildingRef};
use crate::world::{self, TileId, WorldDef};

/// A picture this high seen at the client's default angle, for the levels by distance.
const HEIGHT: f32 = 1440.0;
const FOV_Y: f32 = 50.0;
/// The nearest a texture is taken to be seen from.
const NEAREST: f32 = 1.0;

/// A model's textures by key, each with how often it repeats in a metre, and how far the model reaches from its origin.
struct Shown {
    textures: Vec<(String, String, f32)>,
    reach: f32,
}

impl Shown {
    fn of(model: &Model) -> Shown {
        let named = model.textures.iter().filter(|t| !t.path.is_empty());
        Shown {
            textures: named.map(|t| (world::texture_key(&t.path), t.path.clone(), t.density)).collect(),
            reach: model.vertices.iter().map(|v| Vec3::from(v.position).length()).fold(0.0, f32::max),
        }
    }
}

pub fn run(fs: Arc<FileSystem>, args: &[String]) -> anyhow::Result<()> {
    let num = |i: usize| args.get(i).and_then(|s| s.parse::<f32>().ok());
    let (Some(id), Some(x), Some(z)) = (num(0), num(1), num(2)) else {
        bail!("usage: --texture-memory <world id> <x> <z> [<distance>]");
    };
    let distance = num(3).unwrap_or(world::LOAD_RADIUS);
    let def = WorldDef::load(&fs, id as u32).ok_or_else(|| anyhow!("no world {id}"))?;
    let load = |t: TileId| Some((t, Arc::new(area::load_tile(&fs, &def.asset_path, t.0, t.1)?)));
    let areas: HashMap<TileId, Arc<Area>> = world::tiles_within(x, z, distance).into_iter().filter_map(load).collect();
    let mut near = crate::near::Near::default();
    near.look(&areas, [x, z], distance);

    // Every model placed, where, and whether what places it is near.
    let mut models: HashMap<String, Shown> = HashMap::new();
    let mut placed: Vec<(String, Mat4, bool)> = Vec::new();
    let mut seen = HashSet::new();
    for prop in areas.values().flat_map(|a| &a.props).filter(|p| seen.insert(p.unique_id)) {
        let near = near.ids().contains(&prop.unique_id);
        for (key, at) in stand(&fs, prop, &mut models) {
            placed.push((key, at, near));
        }
    }
    println!(
        "world {} at ({x}, {z}), {distance} m: {} tiles, {} models placed {} times, {} times by what is near",
        def.id, areas.len(), models.len(), placed.len(), placed.iter().filter(|p| p.2).count(),
    );

    // Metres a pixel covers at one metre's distance (`FUN_14036e3a0`).
    let pixel = 2.0 * (FOV_Y.to_radians() * 0.5).tan() / HEIGHT;
    let mut sizes: HashMap<String, Option<Texture>> = HashMap::new();
    let (mut all, mut wanted) = (HashSet::new(), HashMap::<String, f32>::new());
    for (key, at, near) in &placed {
        let shown = &models[key];
        let (scale, _, position) = at.to_scale_rotation_translation();
        let scale = scale.abs().max_element();
        let off = (Vec3::new(position.x - x, 0.0, position.z - z).length() - shown.reach * scale).max(NEAREST);
        for (texture, path, density) in &shown.textures {
            all.insert(texture.clone());
            let Some(size) = sizes.entry(texture.clone()).or_insert_with(|| Texture::read(&fs, path)) else { continue };
            if *near {
                let level = tex::level_of(size.side, density * off * pixel / scale, 0, 0.0, size.bytes.len());
                let finest = wanted.entry(texture.clone()).or_insert(f32::MAX);
                *finest = finest.min(level as f32);
            }
        }
    }
    let total = |keys: &mut dyn Iterator<Item = &String>, of: &dyn Fn(&str, &Texture) -> usize| -> f64 {
        keys.filter_map(|k| Some(of(k, sizes.get(k)?.as_ref()?))).sum::<usize>() as f64 / 1048576.0
    };
    let whole = |_: &str, t: &Texture| t.bytes.iter().sum();
    println!("{} textures, {} of them of near models; MiB:", all.len(), wanted.len());
    println!("  RGBA8 with one level, of all the tiles place   {:8.0}", total(&mut all.iter(), &|_, t| t.rgba8));
    println!("  as the client has them, with their mips        {:8.0}", total(&mut all.iter(), &whole));
    println!("  the same, one level less (lod.textureLodMin 1) {:8.0}", total(&mut all.iter(), &|_, t| t.bytes.iter().skip(1).sum()));
    println!("  the same, of near models                       {:8.0}", total(&mut wanted.keys(), &whole));
    let by_distance = |k: &str, t: &Texture| t.bytes.iter().skip(wanted[k] as usize).sum();
    println!("  the same, by the level each is seen at         {:8.0}", total(&mut wanted.keys(), &by_distance));

    let mut kinds: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    for t in all.iter().filter_map(|k| sizes.get(k)?.as_ref()) {
        let kind = kinds.entry(format!("{} {:?}", t.codec, t.texels)).or_default();
        *kind = (kind.0 + 1, kind.1 + t.rgba8, kind.2 + t.bytes.iter().sum::<usize>());
    }
    for (kind, (count, before, after)) in kinds {
        println!("  {kind:12} {count:5} textures, {:6.0} -> {:5.0} MiB", before as f64 / 1048576.0, after as f64 / 1048576.0);
    }
    Ok(())
}

/// The models `prop` stands for, and where each does.
fn stand(fs: &FileSystem, prop: &Prop, models: &mut HashMap<String, Shown>) -> Vec<(String, Mat4)> {
    let mut read = |key: &str, model: &dyn Fn() -> Option<Model>| {
        if !models.contains_key(key) {
            let shown = model().map_or(Shown { textures: Vec::new(), reach: 0.0 }, |m| Shown::of(&m));
            models.insert(key.to_string(), shown);
        }
    };
    if world::is_drawn_prop(prop) {
        read(&prop.path, &|| world::parse_model(fs, &prop.path));
        return vec![(prop.path.clone(), crate::backdrop::prop_transform(prop))];
    }
    let Some(building) = BuildingRef::of(prop) else { return Vec::new() };
    let (parts, sectors) = structure::load(fs, &building, |path| structure::read_structure(fs, path).map(Arc::new));
    for sector in &sectors {
        read(&sector.key, &|| structure::read_sector(fs, sector).0);
    }
    for part in parts.parts.iter().filter(|p| !p.sector) {
        read(&part.model, &|| world::parse_model(fs, &part.model));
    }
    let at = structure::place(prop);
    parts.parts.iter().map(|p| (p.model.to_string(), at * p.place)).collect()
}

/// A texture's sizes.
struct Texture {
    /// Its longer side.
    side: u32,
    codec: &'static str,
    texels: tex::Texels,
    /// Its first level as RGBA8.
    rgba8: usize,
    /// Its levels as the client has them.
    bytes: Vec<usize>,
}

impl Texture {
    fn read(fs: &FileSystem, path: &str) -> Option<Texture> {
        let file = fs.read(&crate::backdrop::qualify(path)).ok()?;
        let (width, height) = tex::dimensions(&file)?;
        let (texels, bytes) = tex::level_bytes(&file, 0, true).ok()?;
        let codec = if tex::is_dct(&file) { "DCT" } else { "raw" };
        Some(Texture { side: width.max(height), codec, texels, rgba8: (width * height * 4) as usize, bytes })
    }
}
