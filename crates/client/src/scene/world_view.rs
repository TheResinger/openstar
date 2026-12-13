//! The world the player is in, as [`Scene`] draws it: the terrain tiles and
//! props [`crate::world::Streamer`] delivers, and the sky of the cell the
//! camera is over. While a world is shown the PreGame backdrops are not drawn.
//!
//! Terrain is untextured for now: lit grey under the sky's light, until the
//! cells' texture layers and blend maps are read (WORLD_LOADING.md).

use super::*;
use crate::world::{self, LoadedModel, LoadedTile, TerrainMesh, TileId, WorldDef};

/// Near plane in the world. **PROVISIONAL**: not traced.
const WORLD_NEAR: f32 = 0.25;
/// Far plane in the world: the view distance ([`world::LOAD_RADIUS`]).
/// **PROVISIONAL**: the client draws `_Low` terrain further, out to
/// `lod.farFogDistance` (1536), and its far plane is not traced.
const WORLD_FAR: f32 = world::LOAD_RADIUS;

/// Item matrices set 3 holds in the world (terrain tiles, props, sky models).
/// Items past it are drawn with an identity matrix's lighting.
const WORLD_ITEM_CAPACITY: usize = 16384;
/// Descriptor sets per world pool; another pool is added when one is full.
const WORLD_POOL_SETS: u32 = 2048;

/// Untextured terrain's albedo as a vertex colour (the shader doubles RGB, so
/// 128 is 1.0; 48 is 0.38). **PROVISIONAL** stand-in until the texture
/// layers are read.
const TERRAIN_GREY: [u8; 4] = [48, 48, 48, 255];

/// The world's GPU state.
pub(super) struct WorldView {
    pub(super) def: WorldDef,
    /// Descriptor pools for everything below, with the sets left in the last.
    pools: Vec<vk::DescriptorPool>,
    sets_left: u32,
    terrain: HashMap<TileId, Mesh>,
    /// Uploaded prop models by `.area` path (`None`: missing or failed).
    models: HashMap<String, Option<usize>>,
    meshes: Vec<PropMesh>,
    /// Placed props by their map-wide unique id.
    props: HashMap<u32, WorldProp>,
    sky_id: Option<u32>,
    sky: Vec<Mesh>,
    sky_animators: Vec<Option<PropAnimator>>,
    light: ModelLighting,
    lighting: Mutex<SceneLighting>,
    camera: CameraPose,
}

/// A prop placed by one or more loaded tiles (a prop spanning tiles is
/// listed in each, under the same unique id).
struct WorldProp {
    path: String,
    world: Mat4,
    tiles: Vec<TileId>,
}

/// What the world holds, for the log and the loading screen.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorldStats {
    pub tiles: usize,
    pub props: usize,
    /// Distinct prop models uploaded.
    pub models: usize,
}

impl Scene {
    /// Switch from the PreGame backdrops to world `def`, the camera at
    /// `camera`. Replaces any world already shown. The GPU must be idle (see
    /// `GfxContext::world`).
    pub fn enter_world(&mut self, def: WorldDef, camera: CameraPose, fs: &FileSystem) -> Result<()> {
        self.leave_world();
        let pool = create_descriptor_pool(&self.device, WORLD_POOL_SETS)?;
        let tables = LightingTables::load(fs);
        let lighting = SceneLighting::new(
            &self.device, &self.allocator, pool, self.lighting_set_layout, WORLD_ITEM_CAPACITY,
            tables.as_ref(), &self.env_map,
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
            pools: vec![pool],
            sets_left: WORLD_POOL_SETS - 1,
            terrain: HashMap::new(),
            models: HashMap::new(),
            meshes: Vec::new(),
            props: HashMap::new(),
            sky_id: None,
            sky: Vec::new(),
            sky_animators: Vec::new(),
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
        });
        Ok(())
    }

    /// Back to the PreGame backdrops, freeing the world. The GPU must be idle.
    pub fn leave_world(&mut self) {
        let Some(mut w) = self.world.take() else { return };
        let (device, allocator) = (&self.device, &self.allocator);
        for mesh in w.terrain.values_mut().chain(w.sky.iter_mut()) {
            mesh.destroy(device, allocator);
        }
        for pm in &mut w.meshes {
            pm.mesh.destroy(device, allocator);
        }
        let lighting = w.lighting.get_mut().unwrap();
        for buf in [&mut lighting.buffer, &mut lighting.tables] {
            unsafe { device.destroy_buffer(buf.buffer, None) };
            if let Some(a) = buf.allocation.take() {
                let _ = allocator.lock().unwrap().free(a);
            }
        }
        for pool in w.pools {
            unsafe { device.destroy_descriptor_pool(pool, None) };
        }
        log::info!("scene: left world {}", w.def.id);
    }

    pub fn world_stats(&self) -> WorldStats {
        self.world.as_ref().map_or_else(WorldStats::default, |w| WorldStats {
            tiles: w.terrain.len(),
            props: w.props.len(),
            models: w.meshes.len(),
        })
    }

    /// The `WorldSky` id the world shows, if one was set.
    pub fn world_sky(&self) -> Option<u32> {
        self.world.as_ref().and_then(|w| w.sky_id)
    }

    pub fn set_world_camera(&mut self, camera: CameraPose) {
        if let Some(w) = &mut self.world {
            w.camera = camera;
        }
    }

    /// Add a streamed tile: its terrain mesh and its props (drawn once their
    /// model arrives, see [`Scene::world_add_model`]).
    pub fn world_add_tile(&mut self, tile: &LoadedTile) {
        let shared = self.shared_sets();
        let terrain = if tile.terrain.indices.is_empty() {
            None
        } else {
            match build_terrain_mesh(&self.device, &self.allocator, &shared, &tile.terrain) {
                Ok(mesh) => Some(mesh),
                Err(e) => {
                    log::warn!("world: terrain of tile {:02x}{:02x}: {e}", tile.id.1, tile.id.0);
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
        if let Some(mut old) = terrain.and_then(|m| w.terrain.insert(tile.id, m)) {
            old.destroy(&self.device, &self.allocator);
        }
        for prop in tile.area.props.iter().filter(|p| world::is_drawn_prop(p)) {
            let placed = w.props.entry(prop.unique_id).or_insert_with(|| WorldProp {
                path: prop.path.clone(),
                world: backdrop::prop_transform(prop),
                tiles: Vec::new(),
            });
            if !placed.tiles.contains(&tile.id) {
                placed.tiles.push(tile.id);
            }
        }
    }

    /// Drop a tile that went out of range: its terrain, and the props no
    /// other loaded tile places. Models stay uploaded for the world's life.
    /// The GPU must be idle.
    pub fn world_remove_tile(&mut self, id: TileId) {
        let Some(w) = &mut self.world else { return };
        if let Some(mut mesh) = w.terrain.remove(&id) {
            mesh.destroy(&self.device, &self.allocator);
        }
        w.props.retain(|_, p| {
            p.tiles.retain(|&t| t != id);
            !p.tiles.is_empty()
        });
    }

    /// Upload a streamed prop model (its textures were decoded on the
    /// streamer's thread).
    pub fn world_add_model(&mut self, loaded: &LoadedModel) {
        let Some(model) = &loaded.model else {
            if let Some(w) = &mut self.world {
                w.models.insert(loaded.path.clone(), None);
            }
            return;
        };
        let Some(pool) = self.world_pool(sets_needed(model)) else { return };
        let shared = self.shared_sets();
        let animator = if is_skinned(model) { PropAnimator::new(model) } else { None };
        let pose = animator.as_ref().map(|a| a.pose(0.0));
        let mesh = build_mesh(
            &self.device, &self.allocator, self.queue, self.command_pool, pool, &shared, model,
            Some(&loaded.textures as &dyn TextureSource), false, Mat4::IDENTITY, Vec4::ONE,
            pose.as_deref(), None, LayeredMaterials::All,
        );
        let Some(w) = &mut self.world else { return };
        let index = match mesh {
            Ok(mesh) => {
                let min = Vec3::from_array(model.aabb_min);
                let max = Vec3::from_array(model.aabb_max);
                w.meshes.push(PropMesh { mesh, animator, center: (min + max) * 0.5, radius: (max - min).length() * 0.5 });
                Some(w.meshes.len() - 1)
            }
            Err(e) => {
                log::warn!("world: prop {}: {e}", loaded.path);
                None
            }
        };
        w.models.insert(loaded.path.clone(), index);
    }

    /// Show `WorldSky` `sky_id` (a no-op if it is already shown). The GPU
    /// must be idle when it changes.
    pub fn world_set_sky(&mut self, sky_id: u32, fs: &FileSystem) {
        if self.world.as_ref().is_none_or(|w| w.sky_id == Some(sky_id)) {
            return;
        }
        let Some(path) = backdrop::sky_path(fs, sky_id) else {
            log::warn!("world: WorldSky {sky_id} not found");
            if let Some(w) = &mut self.world {
                w.sky_id = Some(sky_id);
            }
            return;
        };
        let Some(pool) = self.world_pool(256) else { return };
        let shared = self.shared_sets();
        let (device, allocator, queue, command_pool) = (&self.device, &self.allocator, self.queue, self.command_pool);
        let upload = |m: &Model, r: Mat4, t: Vec4, b: bool, pose: Option<&[Mat4]>| {
            build_mesh(
                device, allocator, queue, command_pool, pool, &shared, m, Some(fs as &dyn TextureSource), b, r, t,
                pose, None, LayeredMaterials::All,
            )
        };
        let loaded = load_sky_meshes(fs, &path, &upload);
        let dome = build_dome_mesh(device, allocator, &shared);
        let Some(w) = &mut self.world else { return };
        for mesh in &mut w.sky {
            mesh.destroy(device, allocator);
        }
        w.sky.clear();
        w.sky_animators.clear();
        w.sky_id = Some(sky_id);
        match loaded {
            Ok((meshes, light)) => {
                match dome {
                    Ok(dome) => {
                        w.sky.push(dome);
                        w.sky_animators.push(None);
                    }
                    Err(e) => log::warn!("world sky dome: {e}"),
                }
                for (mesh, animator) in meshes {
                    w.sky.push(mesh);
                    w.sky_animators.push(animator);
                }
                w.light = light;
                log::info!("world: sky {sky_id} {path}, light {:?} toward {:?}", light.light_colour, light.light_dir);
            }
            Err(e) => {
                if let Ok(mut d) = dome {
                    d.destroy(device, allocator);
                }
                log::warn!("world: sky {path}: {e}");
            }
        }
    }

    /// A descriptor pool of the world's with room for `sets` more sets,
    /// adding one when the current pool is short. Every set of a model's comes
    /// from one pool.
    fn world_pool(&mut self, sets: u32) -> Option<vk::DescriptorPool> {
        let w = self.world.as_mut()?;
        if w.sets_left < sets {
            let size = WORLD_POOL_SETS.max(sets);
            match create_descriptor_pool(&self.device, size) {
                Ok(pool) => {
                    w.pools.push(pool);
                    w.sets_left = size;
                }
                Err(e) => {
                    log::warn!("world: descriptor pool: {e}");
                    return None;
                }
            }
        }
        w.sets_left -= sets;
        w.pools.last().copied()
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
fn sets_needed(model: &Model) -> u32 {
    model.submeshes.len() as u32 * 2 + 1
}

impl WorldView {
    /// This frame's camera, the items in range and the sky, with set 3
    /// written for them (see [`Scene::frame`]).
    pub(super) fn frame(&self) -> Frame<'_> {
        let camera = self.camera;
        let mut items: Vec<(&Mesh, Mat4, vk::CullModeFlags)> = Vec::new();
        for mesh in self.terrain.values() {
            items.push((mesh, Mat4::IDENTITY, vk::CullModeFlags::NONE));
        }
        for prop in self.props.values() {
            let Some(&Some(i)) = self.models.get(&prop.path) else { continue };
            let pm = &self.meshes[i];
            let scale = prop.world.x_axis.truncate().length();
            let center = prop.world.transform_point3(pm.center);
            if (center - camera.eye).length() - pm.radius * scale > WORLD_FAR {
                continue;
            }
            items.push((&pm.mesh, prop.world, vk::CullModeFlags::NONE));
        }
        let lighting_set = {
            let mut lighting = self.lighting.lock().unwrap();
            let worlds: Vec<Mat4> = items
                .iter()
                .map(|&(_, world, _)| world)
                .chain(self.sky.iter().map(|m| m.rotation))
                .collect();
            lighting.write(&self.light, &worlds);
            lighting.set
        };
        Frame { camera, items, skies: &self.sky, lighting_set, near: WORLD_NEAR, far: WORLD_FAR }
    }

    /// Advance animated props and sky models (see [`Scene::update`]).
    pub(super) fn update(&mut self, elapsed_ms: f32) {
        let (eye, view) = (self.camera.eye, self.camera.view());
        let up = Vec3::new(view.x_axis.y, view.y_axis.y, view.z_axis.y);
        // A skinned model's skin buffer is shared by its placements: its
        // billboard bones face the camera from the first one found.
        let mut placement: HashMap<usize, Mat4> = HashMap::new();
        for prop in self.props.values() {
            if let Some(&Some(i)) = self.models.get(&prop.path) {
                placement.entry(i).or_insert(prop.world);
            }
        }
        for (i, pm) in self.meshes.iter_mut().enumerate() {
            pm.mesh.animate_textures(elapsed_ms);
            if let (Some(anim), Some(buf)) = (&pm.animator, &mut pm.mesh.skin_buffer) {
                let world = placement.get(&i).copied().unwrap_or(Mat4::IDENTITY);
                write_skin_buffer(buf, &anim.pose_facing(elapsed_ms, world, eye, up));
            }
        }
        for (mesh, anim) in self.sky.iter_mut().zip(&self.sky_animators) {
            mesh.animate_textures(elapsed_ms);
            if let (Some(anim), Some(buf)) = (anim, &mut mesh.skin_buffer) {
                write_skin_buffer(buf, &anim.pose_facing(elapsed_ms, mesh.rotation, Vec3::ZERO, up));
            }
        }
    }

    pub(super) fn post_process(&self) -> PostProcess {
        self.light.post
    }
}

/// Upload a tile's terrain as one static mesh in world space, drawn opaque
/// through the shader's terrain path (`scene.wgsl`, `light_dir.w` = 3).
fn build_terrain_mesh(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    shared: &SharedSets,
    terrain: &TerrainMesh,
) -> Result<Mesh> {
    let vertices: Vec<GpuVertex> = terrain
        .vertices
        .iter()
        .map(|v| GpuVertex {
            position: v.position,
            normal: v.normal,
            uv: v.uv,
            bone_indices: [0; 4],
            bone_weights: [1.0, 0.0, 0.0, 0.0],
            colour: TERRAIN_GREY,
            blend_weights: [255; 4],
            uv1: v.uv,
            tangent: [0.0; 3],
            bitangent: [0.0; 3],
        })
        .collect();
    let vertex_buffer = upload_buffer(
        device, allocator, bytemuck_cast(&vertices), vk::BufferUsageFlags::VERTEX_BUFFER, "world.terrain.vertices",
    )?;
    let index_buffer = upload_buffer(
        device, allocator, bytemuck_cast(&terrain.indices), vk::BufferUsageFlags::INDEX_BUFFER,
        "world.terrain.indices",
    )?;
    let draw = DrawCall {
        first_index: 0,
        index_count: terrain.indices.len() as u32,
        vertex_offset: 0,
        descriptor_set: shared.white_set,
        params: [0.0; 4],
        glow: [0.0; 2],
        uv_scale: 1.0,
        two_sided: false,
        material_set: shared.legacy_material_set,
        layered: false,
    };
    Ok(Mesh {
        vertex_buffer,
        index_buffer,
        textures: Vec::new(),
        opaque_draws: vec![draw],
        alpha_draws: Vec::new(),
        additive_draws: Vec::new(),
        modulate_draws: Vec::new(),
        billboard: false,
        anchor: Vec3::ZERO,
        rotation: Mat4::IDENTITY,
        tint: Vec4::ONE,
        skin_set: shared.identity_skin_set,
        skin_buffer: None,
        material_buffer: None,
        texture_animators: Vec::new(),
        dome: false,
        terrain: true,
    })
}
