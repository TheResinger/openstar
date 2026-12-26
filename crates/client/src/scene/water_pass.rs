//! Draws the water (`crate::water`, `water.wgsl`, `spec/rules/water.md`) between the opaque scene and the translucent
//! one: it keeps the scene behind it first, whose colour and depth the surface needs, then draws the sheets over it with
//! their own depth. With the eye under water a last pass lays the water's fog over all that is seen from there.

use std::collections::HashSet;

use openstar_vfs::area::{self, Area};
use openstar_vfs::sky::fog::SkyFog;

use super::particle_pass::{blend_state, write_image};
use super::telegraphs::create_mask;
use super::world_view::evict::Retiring;
use super::*;
use crate::gpu_memory::LastUse;
use crate::post::SCENE_FORMAT;
use crate::water::{Draw, LayerState, TileWater, Vertex, WaterFog, WaterTables, MAX_FOGS, MAX_LAYERS};
use crate::world::TileId;
use openstar_lua::openstar_rules::cinematic;

/// The sheets' textures: a colour and a normal map for each of the four layers and the shore.
const LAYER_TEXTURES: usize = 10;
/// Sets of them at most: one for each different set of layers met. Any past it are not drawn.
const MAX_MATERIALS: u32 = 256;
/// The kept depth's format, in metres along the camera's axis.
const DEPTH_COPY_FORMAT: vk::Format = vk::Format::R32_SFLOAT;
const DEPTH_READ: vk::ImageLayout = vk::ImageLayout::DEPTH_STENCIL_READ_ONLY_OPTIMAL;
/// What stands in for a layer's textures that are missing: nothing, and a flat surface.
const NO_COLOUR: [u8; 4] = [0; 4];
const FLAT_NORMAL: [u8; 4] = [128, 128, 255, 128];

/// The shader: the scene's, whose light and fog it uses, and the water's.
fn water_wgsl() -> String {
    format!("{}\n{}", scene_wgsl(), include_str!("../water.wgsl"))
}

/// `water.wgsl` `Water`.
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuWater {
    view_proj: Mat4,
    eye: [f32; 4],
    right: [f32; 4],
    up: [f32; 4],
    forward: [f32; 4],
    lens: [f32; 4],
    size: [f32; 4],
    layers: [LayerState; MAX_LAYERS],
    fogs: [WaterFog; MAX_FOGS],
}

/// `water.wgsl` `WaterPush`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct GpuPush {
    layers: [u32; 4],
    kind: [u32; 4],
    shore: [f32; 4],
}

impl GpuPush {
    fn new(draw: &Draw) -> GpuPush {
        let m = &draw.material;
        let [a, b, c, d, shore] = m.layers;
        GpuPush {
            layers: [a, b, c, d],
            kind: [shore, m.fog, m.inland.into(), m.shore.into()],
            shore: [m.shore_scale, m.shore_tiling, 0.0, 0.0],
        }
    }
}

/// One tile's water, uploaded.
struct Tile {
    vertices: GpuBuffer,
    indices: GpuBuffer,
    draws: Vec<Draw>,
    centre: Vec3,
    radius: f32,
}

/// The scene as it was behind the water, and the sets that read it.
struct Behind {
    colour: GpuImage,
    depth: GpuImage,
}

/// Which of a frame slot's two sets 0: the one the scene is kept from, and the one the kept scene is read by.
const SETS: usize = 2;

/// The pass's pipelines, buffers and textures, and the water of the world shown.
pub(super) struct WaterPass {
    device: ash::Device,
    allocator: Arc<Mutex<Allocator>>,
    frame_layout: vk::DescriptorSetLayout,
    texture_layout: vk::DescriptorSetLayout,
    /// Set 2, which the scene's shader has and this one does not use.
    empty_layout: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    pool: vk::DescriptorPool,
    material_pool: vk::DescriptorPool,
    keep: vk::Pipeline,
    surface: vk::Pipeline,
    under: vk::Pipeline,
    params: Vec<GpuBuffer>,
    sets: Vec<[vk::DescriptorSet; SETS]>,
    behind: Option<Behind>,
    fallback: Vec<GpuImage>,
    tables: Arc<WaterTables>,
    tiles: HashMap<TileId, Tile>,
    areas: HashMap<TileId, Arc<Area>>,
    /// Water of tiles gone, with the frames until none in flight draws it.
    retired: Vec<(usize, Tile)>,
    textures: HashMap<String, Option<GpuImage>>,
    /// Set 1 by the layers it holds; `None` for one that could not be made.
    materials: HashMap<[u32; 5], Option<vk::DescriptorSet>>,
    materials_used: LastUse<[u32; 5]>,
    pub(super) retiring: Retiring,
    /// The fog of the water the eye is in, if it is in any.
    pub(super) eye_in: Option<u32>,
}

impl WaterPass {
    fn new(scene: &Scene, depth_format: vk::Format) -> Result<WaterPass> {
        let device = &scene.device;
        // What is made so far is freed by the drop should a later step fail.
        let mut pass = WaterPass {
            device: device.clone(),
            allocator: scene.allocator.clone(),
            frame_layout: vk::DescriptorSetLayout::null(),
            texture_layout: vk::DescriptorSetLayout::null(),
            empty_layout: vk::DescriptorSetLayout::null(),
            layout: vk::PipelineLayout::null(),
            pool: vk::DescriptorPool::null(),
            material_pool: vk::DescriptorPool::null(),
            keep: vk::Pipeline::null(),
            surface: vk::Pipeline::null(),
            under: vk::Pipeline::null(),
            params: Vec::new(),
            sets: Vec::new(),
            behind: None,
            fallback: Vec::new(),
            tables: Arc::default(),
            tiles: HashMap::new(),
            areas: HashMap::new(),
            retired: Vec::new(),
            textures: HashMap::new(),
            materials: HashMap::new(),
            materials_used: LastUse::default(),
            retiring: Retiring::default(),
            eye_in: None,
        };
        let (vertex, fragment) = (vk::ShaderStageFlags::VERTEX, vk::ShaderStageFlags::FRAGMENT);
        let binding = |b: u32, ty, stages| {
            vk::DescriptorSetLayoutBinding::default()
                .binding(b)
                .descriptor_type(ty)
                .descriptor_count(1)
                .stage_flags(stages)
        };
        let frame_bindings = [
            binding(0, vk::DescriptorType::STORAGE_BUFFER, vertex | fragment),
            binding(1, vk::DescriptorType::SAMPLED_IMAGE, fragment),
            binding(2, vk::DescriptorType::SAMPLED_IMAGE, fragment),
        ];
        let texture_bindings: [_; LAYER_TEXTURES] =
            std::array::from_fn(|i| binding(i as u32, vk::DescriptorType::SAMPLED_IMAGE, fragment));
        let sets = (FRAMES_IN_FLIGHT * SETS) as u32;
        let size = |ty, count: u32| vk::DescriptorPoolSize::default().ty(ty).descriptor_count(count);
        let sizes = [size(vk::DescriptorType::STORAGE_BUFFER, sets), size(vk::DescriptorType::SAMPLED_IMAGE, 2 * sets)];
        let material_sizes = [size(vk::DescriptorType::SAMPLED_IMAGE, MAX_MATERIALS * LAYER_TEXTURES as u32)];
        let push = [vk::PushConstantRange::default()
            .stage_flags(vertex | fragment)
            .size(std::mem::size_of::<GpuPush>() as u32)];
        let layout_of = |bindings: &[vk::DescriptorSetLayoutBinding]| unsafe {
            device.create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(bindings), None)
        };
        let pool_of = |sets: u32, sizes: &[vk::DescriptorPoolSize]| unsafe {
            device.create_descriptor_pool(&vk::DescriptorPoolCreateInfo::default().max_sets(sets).pool_sizes(sizes), None)
        };
        pass.frame_layout = layout_of(&frame_bindings)?;
        pass.texture_layout = layout_of(&texture_bindings)?;
        pass.empty_layout = layout_of(&[])?;
        pass.pool = pool_of(sets, &sizes)?;
        pass.material_pool = pool_of(MAX_MATERIALS, &material_sizes)?;
        let layouts = [pass.frame_layout, pass.texture_layout, pass.empty_layout, scene.lighting_set_layout];
        pass.layout = unsafe {
            device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&layouts).push_constant_ranges(&push),
                None,
            )?
        };
        for _ in 0..FRAMES_IN_FLIGHT {
            let params = upload_buffer(
                device, &scene.allocator, &vec![0; std::mem::size_of::<GpuWater>()],
                vk::BufferUsageFlags::STORAGE_BUFFER, "water params",
            )?;
            let layouts = [pass.frame_layout; SETS];
            let sets = unsafe {
                device.allocate_descriptor_sets(
                    &vk::DescriptorSetAllocateInfo::default().descriptor_pool(pass.pool).set_layouts(&layouts),
                )
            };
            let buffer = [vk::DescriptorBufferInfo::default().buffer(params.buffer).range(vk::WHOLE_SIZE)];
            pass.params.push(params);
            let sets = sets?;
            for &set in &sets {
                let write = vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(0)
                    .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                    .buffer_info(&buffer);
                unsafe { device.update_descriptor_sets(&[write], &[]) };
            }
            pass.sets.push([sets[0], sets[1]]);
        }
        for (texel, name) in [(NO_COLOUR, "water no colour"), (FLAT_NORMAL, "water flat normal")] {
            let image = GpuImage::upload_rgba(
                device, &scene.allocator, scene.queue, scene.command_pool, 1, 1, &texel, name,
            )?;
            pass.fallback.push(image);
        }
        let code = water_spirv()?;
        let module = unsafe { device.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&code), None)? };
        let made = (|| -> Result<()> {
            pass.keep = water_pipeline(device, pass.layout, module, Stage::Keep, depth_format)?;
            pass.surface = water_pipeline(device, pass.layout, module, Stage::Surface, depth_format)?;
            pass.under = water_pipeline(device, pass.layout, module, Stage::Under, depth_format)?;
            Ok(())
        })();
        unsafe { device.destroy_shader_module(module, None) };
        made?;
        Ok(pass)
    }

    /// Read the scene from these from now on, both `extent` large.
    fn set_targets(&mut self, extent: vk::Extent2D, colour: vk::ImageView, depth: vk::ImageView) -> Result<()> {
        self.free_behind();
        let make = |format, name: &str| create_mask(&self.device, &self.allocator, extent, format, name);
        let kept = make(SCENE_FORMAT, "water behind")?;
        let kept_depth = match make(DEPTH_COPY_FORMAT, "water behind depth") {
            Ok(image) => image,
            Err(e) => {
                destroy_image(&self.device, &self.allocator, Some(kept));
                return Err(e);
            }
        };
        for [from, read] in &self.sets {
            write_image(&self.device, *from, 1, colour, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
            write_image(&self.device, *from, 2, depth, DEPTH_READ);
            write_image(&self.device, *read, 1, kept.view, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
            write_image(&self.device, *read, 2, kept_depth.view, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
        }
        self.behind = Some(Behind { colour: kept, depth: kept_depth });
        Ok(())
    }

    fn free_behind(&mut self) {
        if let Some(b) = self.behind.take() {
            destroy_image(&self.device, &self.allocator, Some(b.colour));
            destroy_image(&self.device, &self.allocator, Some(b.depth));
        }
    }

    fn free_tile(&self, mut tile: Tile) {
        free_buffer(&self.device, &self.allocator, &mut tile.vertices);
        free_buffer(&self.device, &self.allocator, &mut tile.indices);
    }

    /// Drop the water of the world that was shown. The GPU must be idle.
    pub(super) fn clear(&mut self) {
        let tiles: Vec<Tile> = self.tiles.drain().map(|(_, t)| t).collect();
        for tile in tiles.into_iter().chain(std::mem::take(&mut self.retired).into_iter().map(|(_, t)| t)) {
            self.free_tile(tile);
        }
        for (_, image) in self.textures.drain() {
            destroy_image(&self.device, &self.allocator, image);
        }
        self.materials.clear();
        self.retiring.clear(&self.device, &self.allocator);
        let _ = unsafe {
            self.device.reset_descriptor_pool(self.material_pool, vk::DescriptorPoolResetFlags::empty())
        };
        self.areas.clear();
        self.eye_in = None;
    }

    /// Set 1 for a sheet's layers, made when they are first met.
    fn add_material(&mut self, layers: [u32; 5]) {
        if self.materials.contains_key(&layers) {
            return;
        }
        let layouts = [self.texture_layout];
        let info = vk::DescriptorSetAllocateInfo::default().descriptor_pool(self.material_pool).set_layouts(&layouts);
        let set = self.retiring.spare.pop().or_else(|| match unsafe { self.device.allocate_descriptor_sets(&info) } {
            Ok(sets) => Some(sets[0]),
            Err(e) => {
                log::warn!("water: no set for layers {layers:?}: {e}");
                None
            }
        });
        if let Some(set) = set {
            for (i, &layer) in layers.iter().enumerate() {
                for (kind, path) in self.tables.textures(layer).into_iter().enumerate() {
                    let image = self.textures.get(path).and_then(Option::as_ref).unwrap_or(&self.fallback[kind]);
                    let at = (i + kind * layers.len()) as u32;
                    write_image(&self.device, set, at, image.view, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
                }
            }
        }
        self.materials.insert(layers, set);
    }

    /// Let go of the sets of layers no tile's water has had for `keep` seconds at `now`, and of the textures none left has.
    pub(super) fn let_go(&mut self, now: f32, keep: f32) {
        let used = self.tiles.values().flat_map(|t| &t.draws).map(|d| d.material.layers).collect();
        let gone = self.materials_used.stale(self.materials.keys().copied(), &used, now, keep);
        if gone.is_empty() {
            return;
        }
        let sets = gone.iter().filter_map(|layers| self.materials.remove(layers).flatten()).collect();
        let left: HashSet<&str> = self.materials.keys().flatten().flat_map(|&layer| self.tables.textures(layer)).collect();
        let images = self.textures.extract_if(|path, _| !left.contains(path.as_str())).filter_map(|(_, image)| image);
        let images = images.collect();
        self.retiring.add(images, sets);
    }

    /// The tiles whose water is in view and within reach.
    fn shown<'a>(&'a self, frustum: &'a Frustum, eye: Vec3, far: f32) -> impl Iterator<Item = &'a Tile> {
        self.tiles.values().filter(move |t| {
            (t.centre - eye).length() - t.radius < far && frustum.intersects_sphere(t.centre, t.radius)
        })
    }

    fn write(&self, slot: usize, params: &GpuWater) {
        let Some(to) = self.params[slot].allocation.as_ref().and_then(Allocation::mapped_ptr) else { return };
        let from = bytemuck_cast(std::slice::from_ref(params));
        // SAFETY: the buffer holds a `GpuWater`, and the GPU is done with this slot's (its fence was waited on).
        unsafe { std::ptr::copy_nonoverlapping(from.as_ptr(), to.as_ptr().cast::<u8>(), from.len()) };
    }
}

impl Drop for WaterPass {
    fn drop(&mut self) {
        self.clear();
        self.free_behind();
        for image in self.fallback.drain(..) {
            destroy_image(&self.device, &self.allocator, Some(image));
        }
        for mut b in std::mem::take(&mut self.params) {
            free_buffer(&self.device, &self.allocator, &mut b);
        }
        unsafe {
            for p in [self.keep, self.surface, self.under] {
                self.device.destroy_pipeline(p, None);
            }
            for pool in [self.pool, self.material_pool] {
                self.device.destroy_descriptor_pool(pool, None);
            }
            self.device.destroy_pipeline_layout(self.layout, None);
            for layout in [self.frame_layout, self.texture_layout, self.empty_layout] {
                self.device.destroy_descriptor_set_layout(layout, None);
            }
        }
    }
}

/// The scene's colour and depth, which are attachments before and after the water's passes.
#[derive(Clone, Copy)]
pub struct SceneTargets {
    pub colour: (vk::Image, vk::ImageView),
    pub depth: (vk::Image, vk::ImageView),
}

impl Scene {
    /// Set up the water's pass over the scene's targets, `extent` large, or point it at new ones. The GPU must be idle.
    /// Without it the world is drawn with no water.
    pub fn resize_water(
        &mut self,
        extent: vk::Extent2D,
        colour: vk::ImageView,
        depth: vk::ImageView,
        depth_format: vk::Format,
    ) {
        let pass = match self.water_pass.take() {
            Some(pass) => Ok(pass),
            None => WaterPass::new(self, depth_format),
        };
        let pass = pass.and_then(|mut pass| pass.set_targets(extent, colour, depth).map(|()| pass));
        self.water_pass = pass.map_err(|e| log::warn!("water unavailable: {e:#}")).ok();
    }

    /// Add a tile's water. The textures and layers it is the first to name are uploaded here.
    pub(super) fn add_water(&mut self, id: TileId, area: &Arc<Area>, water: &TileWater, tables: &Arc<WaterTables>) {
        // `OPENSTAR_NO_WATER`: the world without it, to compare captures.
        if std::env::var_os("OPENSTAR_NO_WATER").is_some() || water.indices.is_empty() {
            return;
        }
        let Some(mut pass) = self.water_pass.take() else { return };
        pass.tables = tables.clone();
        for texture in &water.textures {
            if pass.textures.contains_key(&texture.path) {
                continue;
            }
            let image = texture.image.as_ref().and_then(|image| {
                GpuImage::upload(
                    &self.device, &self.allocator, self.queue, self.command_pool, image, "world.water",
                )
                .map_err(|e| log::warn!("water: {}: {e:#}", texture.path))
                .ok()
            });
            pass.textures.insert(texture.path.clone(), image);
        }
        for draw in &water.draws {
            pass.add_material(draw.material.layers);
        }
        let buffer = |data: &[u8], usage, name| {
            device_buffer(&self.device, &self.allocator, self.command_pool, data, usage, name)
        };
        let vertices = buffer(bytemuck_cast(&water.vertices), vk::BufferUsageFlags::VERTEX_BUFFER, "world.water.vertices");
        let indices = buffer(bytemuck_cast(&water.indices), vk::BufferUsageFlags::INDEX_BUFFER, "world.water.indices");
        match (vertices, indices) {
            (Ok(vertices), Ok(indices)) => {
                let tile = Tile {
                    vertices, indices, draws: water.draws.clone(), centre: water.centre, radius: water.radius,
                };
                pass.areas.insert(id, area.clone());
                if let Some(old) = pass.tiles.insert(id, tile) {
                    pass.retired.push((FRAMES_IN_FLIGHT + 1, old));
                }
            }
            (vertices, indices) => {
                for made in [vertices, indices] {
                    match made {
                        Ok(mut b) => free_buffer(&self.device, &self.allocator, &mut b),
                        Err(e) => log::warn!("water of tile {:02x}{:02x}: {e:#}", id.1, id.0),
                    }
                }
            }
        }
        self.water_pass = Some(pass);
    }

    /// Drop the water of a tile that went out of range.
    pub(super) fn remove_water(&mut self, id: TileId) {
        let Some(pass) = &mut self.water_pass else { return };
        pass.areas.remove(&id);
        if let Some(tile) = pass.tiles.remove(&id) {
            pass.retired.push((FRAMES_IN_FLIGHT + 1, tile));
        }
    }

    /// Free what no frame draws any more, and see whether the eye is under water. Call once a frame.
    pub(super) fn update_water(&mut self) {
        let (Some(pass), Some(w)) = (&mut self.water_pass, &mut self.world) else { return };
        for (left, tile) in std::mem::take(&mut pass.retired) {
            if left <= 1 {
                pass.free_tile(tile);
            } else {
                pass.retired.push((left - 1, tile));
            }
        }
        let eye = w.eye();
        pass.eye_in = area::tile_at(eye.x, eye.z).and_then(|id| {
            let origin = [area::tile_origin(id.0), area::tile_origin(id.1)];
            let water = crate::water::water_over(pass.areas.get(&id)?, origin, eye)?;
            Some(pass.tables.fog_of(water.water_type))
        });
        w.eye_under_water = pass.eye_in.is_some();
    }

    /// Whether this frame has water to draw.
    pub fn has_water(&self, frame: &Frame, extent: vk::Extent2D) -> bool {
        let on = self.world.as_ref().is_some_and(|w| w.passes_off & cinematic::pass::WATER == 0);
        let Some(pass) = self.water_pass.as_ref().filter(|_| on) else { return false };
        let frustum = Frustum::new(frame.view_projection(extent));
        let mut shown = pass.shown(&frustum, frame.camera.eye, frame.far);
        shown.next().is_some()
    }

    /// Whether the eye is under water, so that [`Scene::draw_underwater`] has something to draw.
    pub fn is_underwater(&self) -> bool {
        self.world.is_some() && self.water_pass.as_ref().is_some_and(|p| p.eye_in.is_some())
    }

    /// Draw the water over what is opaque, outside any rendering pass.
    pub fn draw_water(&self, cb: vk::CommandBuffer, extent: vk::Extent2D, frame: &Frame, targets: SceneTargets) {
        let (Some(pass), Some(w)) = (&self.water_pass, &self.world) else { return };
        let device = &self.device;
        pass.write(self.slot, &self.water_params(pass, w.sky_fog(), frame, extent));
        pass.keep_scene(cb, self.slot, extent, targets);
        let frustum = Frustum::new(frame.view_projection(extent));
        let depth = vk::RenderingAttachmentInfo::default()
            .image_view(targets.depth.1)
            .image_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::STORE);
        unsafe {
            pass.begin(cb, extent, targets.colour.1, Some(&depth));
            device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, pass.surface);
            pass.bind(cb, 0, pass.sets[self.slot][1], &[]);
            pass.bind(cb, 3, frame.lighting_set.0, &[frame.lighting_set.1]);
            for tile in pass.shown(&frustum, frame.camera.eye, frame.far) {
                device.cmd_bind_vertex_buffers(cb, 0, &[tile.vertices.buffer], &[0]);
                device.cmd_bind_index_buffer(cb, tile.indices.buffer, 0, vk::IndexType::UINT32);
                for draw in &tile.draws {
                    let Some(&Some(set)) = pass.materials.get(&draw.material.layers) else { continue };
                    pass.bind(cb, 1, set, &[]);
                    pass.push(cb, &GpuPush::new(draw));
                    device.cmd_draw_indexed(cb, draw.index_count, 1, draw.first_index, 0, 0);
                }
            }
            device.cmd_end_rendering(cb);
        }
        self.wait_for_colour(cb);
    }

    /// Lay the fog of the water the eye is in over the scene, outside any rendering pass.
    pub fn draw_underwater(&self, cb: vk::CommandBuffer, extent: vk::Extent2D, frame: &Frame, targets: SceneTargets) {
        let (Some(pass), Some(w)) = (&self.water_pass, &self.world) else { return };
        let Some(fog) = pass.eye_in else { return };
        pass.write(self.slot, &self.water_params(pass, w.sky_fog(), frame, extent));
        pass.keep_scene(cb, self.slot, extent, targets);
        unsafe {
            pass.begin(cb, extent, targets.colour.1, None);
            self.device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, pass.under);
            pass.bind(cb, 0, pass.sets[self.slot][1], &[]);
            pass.bind(cb, 3, frame.lighting_set.0, &[frame.lighting_set.1]);
            pass.push(cb, &GpuPush { kind: [0, fog, 0, 0], ..GpuPush::default() });
            self.device.cmd_draw(cb, 3, 1, 0, 0);
            self.device.cmd_end_rendering(cb);
        }
        self.wait_for_colour(cb);
    }

    fn water_params(&self, pass: &WaterPass, sky: &SkyFog, frame: &Frame, extent: vk::Extent2D) -> GpuWater {
        let camera = &frame.camera;
        let aspect = extent.width.max(1) as f32 / extent.height.max(1) as f32;
        let up_scale = 1.0 / (0.5 * camera.fov_for_aspect(aspect)).tan();
        let view = camera.view();
        let (right, up) = (view.row(0).truncate(), view.row(1).truncate());
        let under = pass.eye_in.is_some();
        GpuWater {
            view_proj: frame.view_projection(extent),
            eye: camera.eye.extend(if under { 1.0 } else { 0.0 }).to_array(),
            right: right.extend(0.0).to_array(),
            up: up.extend(0.0).to_array(),
            forward: (-view.row(2).truncate()).extend(0.0).to_array(),
            lens: [up_scale / aspect, up_scale, frame.near, frame.far],
            size: [extent.width as f32, extent.height as f32, 0.0, 0.0],
            layers: pass.tables.layer_states(self.start.elapsed().as_millis() as u32),
            fogs: pass.tables.fogs(sky, under),
        }
    }
}

impl Frame<'_> {
    fn view_projection(&self, extent: vk::Extent2D) -> Mat4 {
        let aspect = extent.width.max(1) as f32 / extent.height.max(1) as f32;
        view_projection(&self.camera, aspect, self.near, self.far)
    }
}

impl WaterPass {
    /// Copy the scene's colour and its depth, in metres, for the surface to read.
    fn keep_scene(&self, cb: vk::CommandBuffer, slot: usize, extent: vk::Extent2D, targets: SceneTargets) {
        let Some(behind) = &self.behind else { return };
        let device = &self.device;
        let range = |aspect_mask| vk::ImageSubresourceRange {
            aspect_mask, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1,
        };
        let (colour, depth) = (range(vk::ImageAspectFlags::COLOR), range(vk::ImageAspectFlags::DEPTH));
        let (attachment, read) = (vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
        let depth_attachment = vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL;
        use vk::{AccessFlags as Access, PipelineStageFlags as Stages};
        let (output, shading) = (Stages::COLOR_ATTACHMENT_OUTPUT, Stages::FRAGMENT_SHADER);
        let depth_tests = Stages::EARLY_FRAGMENT_TESTS | Stages::LATE_FRAGMENT_TESTS;
        let draws = Access::COLOR_ATTACHMENT_WRITE | Access::COLOR_ATTACHMENT_READ;
        let depth_draws = Access::DEPTH_STENCIL_ATTACHMENT_WRITE | Access::DEPTH_STENCIL_ATTACHMENT_READ;
        let kept = [behind.colour.image, behind.depth.image];
        texture_barrier(
            device, cb, targets.colour.0, colour, attachment, read, Access::COLOR_ATTACHMENT_WRITE, Access::SHADER_READ,
            output, shading,
        );
        texture_barrier(
            device, cb, targets.depth.0, depth, depth_attachment, DEPTH_READ, Access::DEPTH_STENCIL_ATTACHMENT_WRITE,
            Access::SHADER_READ, depth_tests, shading,
        );
        for image in kept {
            texture_barrier(
                device, cb, image, colour, vk::ImageLayout::UNDEFINED, attachment, Access::empty(),
                Access::COLOR_ATTACHMENT_WRITE, shading | output, output,
            );
        }
        let to = [behind.colour.view, behind.depth.view].map(|view| {
            vk::RenderingAttachmentInfo::default()
                .image_view(view)
                .image_layout(attachment)
                .load_op(vk::AttachmentLoadOp::DONT_CARE)
                .store_op(vk::AttachmentStoreOp::STORE)
        });
        let info = vk::RenderingInfo::default()
            .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent })
            .layer_count(1)
            .color_attachments(&to);
        unsafe {
            device.cmd_begin_rendering(cb, &info);
            set_viewport(device, cb, extent);
            device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.keep);
            self.bind(cb, 0, self.sets[slot][0], &[]);
            device.cmd_draw(cb, 3, 1, 0, 0);
            device.cmd_end_rendering(cb);
        }
        for image in kept {
            texture_barrier(
                device, cb, image, colour, attachment, read, Access::COLOR_ATTACHMENT_WRITE, Access::SHADER_READ, output,
                shading,
            );
        }
        texture_barrier(
            device, cb, targets.colour.0, colour, read, attachment, Access::empty(), draws, shading, output,
        );
        texture_barrier(
            device, cb, targets.depth.0, depth, DEPTH_READ, depth_attachment, Access::empty(), depth_draws, shading,
            depth_tests,
        );
    }

    unsafe fn begin(
        &self,
        cb: vk::CommandBuffer,
        extent: vk::Extent2D,
        colour: vk::ImageView,
        depth: Option<&vk::RenderingAttachmentInfo>,
    ) {
        let colour = [vk::RenderingAttachmentInfo::default()
            .image_view(colour)
            .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::STORE)];
        let mut info = vk::RenderingInfo::default()
            .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent })
            .layer_count(1)
            .color_attachments(&colour);
        if let Some(depth) = depth {
            info = info.depth_attachment(depth);
        }
        self.device.cmd_begin_rendering(cb, &info);
        set_viewport(&self.device, cb, extent);
    }

    unsafe fn bind(&self, cb: vk::CommandBuffer, at: u32, set: vk::DescriptorSet, offsets: &[u32]) {
        self.device.cmd_bind_descriptor_sets(cb, vk::PipelineBindPoint::GRAPHICS, self.layout, at, &[set], offsets);
    }

    unsafe fn push(&self, cb: vk::CommandBuffer, push: &GpuPush) {
        let stages = vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT;
        self.device.cmd_push_constants(cb, self.layout, stages, 0, bytemuck_cast(std::slice::from_ref(push)));
    }
}

/// Which of the pass's draws a pipeline is for.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    /// Copy the scene.
    Keep,
    Surface,
    /// The fog seen from under water.
    Under,
}

/// Where each part of a [`Vertex`] is, by location.
fn vertex_attributes() -> [vk::VertexInputAttributeDescription; 7] {
    use vk::Format as F;
    let at = |location, format, offset: usize| {
        vk::VertexInputAttributeDescription::default().location(location).format(format).offset(offset as u32)
    };
    [
        at(0, F::R32G32B32_SFLOAT, std::mem::offset_of!(Vertex, position)),
        at(1, F::R32G32B32_SFLOAT, std::mem::offset_of!(Vertex, normal)),
        at(2, F::R32G32B32_SFLOAT, std::mem::offset_of!(Vertex, tangent)),
        at(3, F::R32G32B32_SFLOAT, std::mem::offset_of!(Vertex, binormal)),
        at(4, F::R32G32_SFLOAT, std::mem::offset_of!(Vertex, uv)),
        at(5, F::R8G8B8A8_UNORM, std::mem::offset_of!(Vertex, colour)),
        at(6, F::R8G8B8A8_UNORM, std::mem::offset_of!(Vertex, weights)),
    ]
}

fn water_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    module: vk::ShaderModule,
    stage: Stage,
    depth_format: vk::Format,
) -> Result<vk::Pipeline> {
    let surface = stage == Stage::Surface;
    let (vs, fs) = match stage {
        Stage::Keep => (c"vs_cover", c"fs_behind"),
        Stage::Surface => (c"vs_water", c"fs_water"),
        Stage::Under => (c"vs_cover", c"fs_under"),
    };
    let shader = |stage, entry| vk::PipelineShaderStageCreateInfo::default().stage(stage).module(module).name(entry);
    let stages = [shader(vk::ShaderStageFlags::VERTEX, vs), shader(vk::ShaderStageFlags::FRAGMENT, fs)];
    let binding = [vk::VertexInputBindingDescription::default().stride(std::mem::size_of::<Vertex>() as u32)];
    let attributes = vertex_attributes();
    let mut vertex_input = vk::PipelineVertexInputStateCreateInfo::default();
    if surface {
        vertex_input = vertex_input.vertex_binding_descriptions(&binding).vertex_attribute_descriptions(&attributes);
    }
    let input_assembly =
        vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport_state = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
    // Both sides show: `FUN_1403638c0` turns the culling off.
    let raster = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(vk::CullModeFlags::NONE)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .line_width(1.0);
    let multisample =
        vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(surface)
        .depth_write_enable(surface)
        .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL);
    let opaque = vk::PipelineColorBlendAttachmentState::default().color_write_mask(vk::ColorComponentFlags::RGBA);
    let attachments = match stage {
        Stage::Keep => vec![opaque; 2],
        Stage::Surface => vec![opaque],
        // The fog's share added, what is left of the scene in its alpha: ONE, SRC_ALPHA. The scene's alpha is kept.
        Stage::Under => vec![blend_state(0)
            .src_color_blend_factor(vk::BlendFactor::ONE)
            .dst_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
            .color_write_mask(vk::ColorComponentFlags::R | vk::ColorComponentFlags::G | vk::ColorComponentFlags::B)],
    };
    let blend_info = vk::PipelineColorBlendStateCreateInfo::default().attachments(&attachments);
    let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
    let formats = [SCENE_FORMAT, DEPTH_COPY_FORMAT];
    let mut rendering =
        vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&formats[..attachments.len()]);
    if surface {
        rendering = rendering.depth_attachment_format(depth_format);
    }
    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&raster)
        .multisample_state(&multisample)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&blend_info)
        .dynamic_state(&dynamic)
        .layout(layout)
        .push_next(&mut rendering);
    let made = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None) };
    Ok(made.map_err(|(_, e)| anyhow!("create water pipeline: {e}"))?[0])
}

fn water_spirv() -> Result<Vec<u32>> {
    let module = naga::front::wgsl::parse_str(&water_wgsl()).map_err(|e| anyhow!("water WGSL parse: {e}"))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| anyhow!("water WGSL validate: {e:?}"))?;
    naga::back::spv::write_vec(&module, &info, &naga::back::spv::Options::default(), None)
        .map_err(|e| anyhow!("water SPIR-V emit: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_compiles_to_the_structs_we_write() {
        water_spirv().unwrap();
        let module = naga::front::wgsl::parse_str(&water_wgsl()).unwrap();
        let mut layouter = naga::proc::Layouter::default();
        layouter.update(module.to_ctx()).unwrap();
        let size = |name: &str| {
            let (handle, _) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some(name)).unwrap();
            layouter[handle].size as usize
        };
        assert_eq!(size("Water"), std::mem::size_of::<GpuWater>());
        assert_eq!(size("WaterLayer"), std::mem::size_of::<LayerState>());
        assert_eq!(size("WaterFog"), std::mem::size_of::<WaterFog>());
        assert_eq!(size("WaterPush"), std::mem::size_of::<GpuPush>());
        assert_eq!(std::mem::size_of::<Vertex>(), 64);
    }
}
