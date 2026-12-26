//! Draws the ground clutter (`crate::clutter`, `spec/rules/clutter.md`) with `clutter.wgsl`, and works out the wind that
//! moves it (`crate::wind`) with `wind.wgsl`.
//!
//! The client writes a mesh of all a cell's clutter and draws it into its translucent G-buffer, whose nearest piece it
//! lights and lays over the opaque scene by its opacity. Here the pieces are instances of their models, drawn twice:
//! their depths alone, then the colour of the nearest, blended.
//!
//! A pass of its own: its pipeline layout shares only set 3 (the light, the fog and the shadow map) with the scene's.

use std::cell::Cell;
use std::collections::HashSet;

use super::world_view::evict::Retiring;
use super::*;
use crate::gpu_memory::LastUse;
use crate::clutter::{fade_constants, CellId, ClutterInstance, ClutterModel, ClutterSettings, ClutterTexture, ClutterVertex, PlacedCell};
use crate::wind::{WindFrame, WindSource};
use openstar_lua::openstar_rules::cinematic;

const CLUTTER_WGSL: &str = include_str!("../clutter.wgsl");
const WIND_WGSL: &str = include_str!("../wind.wgsl");

/// Texels a metre of the wind's map, whose side is twice the clutter's distance (`FUN_140357300`).
const WIND_TEXELS: usize = 2;
/// The longest side it has, at the setting's 128 m.
const WIND_SIDE_MAX: usize = 512;
/// Sources a frame at most; any past it are left out.
const WIND_SOURCES: usize = 64;
/// How hard the bend pulls back, and what is lost of it and of its speed each frame (`0x140c44450`, `0x140c444b0`).
/// The loss is the client's whatever the frame took: here it is made a sixtieth of a second's.
const WIND_SPRING: f32 = 30.0;
const WIND_LOSS: f32 = 0.08;
/// The longest step it is worked out over, s.
const WIND_STEP: f32 = 0.05;
/// Descriptor sets for pairs of textures in each pool.
const POOL_SETS: u32 = 256;

/// `clutter.wgsl` `Clutter`.
#[repr(C)]
#[derive(Clone, Copy)]
struct ClutterBlock {
    view_proj: [f32; 16],
    eye: [f32; 4],
    fade: [f32; 4],
}

/// `wind.wgsl` `Wind`.
#[repr(C)]
#[derive(Clone, Copy)]
struct WindBlock {
    ground: [f32; 4],
    step: [f32; 4],
    sources: [WindSource; WIND_SOURCES],
}

struct GpuModel {
    vertices: GpuBuffer,
    indices: GpuBuffer,
    index_count: u32,
}

struct GpuDraw {
    /// The model's key.
    model: String,
    textures: vk::DescriptorSet,
    two_sided: bool,
    first: u32,
    count: u32,
}

struct GpuCell {
    instances: GpuBuffer,
    draws: Vec<GpuDraw>,
    sphere: (Vec3, f32),
}

/// One frame in flight's constants.
struct FrameSet {
    clutter: GpuBuffer,
    wind: GpuBuffer,
    set: vk::DescriptorSet,
    wind_set: vk::DescriptorSet,
}

pub(super) struct ClutterPass {
    settings: ClutterSettings,
    layout: vk::PipelineLayout,
    frame_layout: vk::DescriptorSetLayout,
    texture_layout: vk::DescriptorSetLayout,
    depth: vk::Pipeline,
    colour: vk::Pipeline,
    wind_layout: vk::PipelineLayout,
    wind_set_layout: vk::DescriptorSetLayout,
    wind_pipeline: vk::Pipeline,
    /// Holds the frames' sets; the others the textures'.
    pool: vk::DescriptorPool,
    texture_pools: Vec<vk::DescriptorPool>,
    sets_left: u32,
    frames: Vec<FrameSet>,
    /// The wind's map, how large the ground was that it last stood for (0: it is to be cleared), and this frame's.
    bends: GpuBuffer,
    bends_size: Cell<f32>,
    wind: WindFrame,
    /// What a clutter without a texture is drawn with: white, and a normal map that says nothing.
    white: GpuImage,
    flat: GpuImage,
    models: HashMap<String, GpuModel>,
    textures: HashMap<String, GpuImage>,
    texture_sets: HashMap<[Option<String>; 2], vk::DescriptorSet>,
    cells: HashMap<CellId, GpuCell>,
    /// Cells and models gone, freed once no frame in flight can still draw them.
    retired: Vec<(usize, GpuBuffer)>,
    models_used: LastUse<String>,
    sets_used: LastUse<[Option<String>; 2]>,
    pub(super) retiring: Retiring,
}

/// The two sides of what a frame's wind stands on: how wide the ground is, and its map's texels along it.
fn wind_extent(distance: f32) -> (f32, usize) {
    let size = 2.0 * distance;
    (size, (size as usize * WIND_TEXELS).clamp(1, WIND_SIDE_MAX))
}

impl WindBlock {
    fn new(frame: &WindFrame, eye: Vec3, distance: f32) -> WindBlock {
        let (size, side) = wind_extent(distance);
        let dt = frame.dt.clamp(0.0, WIND_STEP);
        let count = frame.sources.len().min(WIND_SOURCES);
        let mut sources = [WindSource::default(); WIND_SOURCES];
        // The latest: the ones cut short are the oldest.
        sources[..count].copy_from_slice(&frame.sources[frame.sources.len() - count..]);
        WindBlock {
            ground: [eye.x - distance, eye.z - distance, size / side as f32, side as f32],
            step: [dt, (1.0 - WIND_LOSS).powf(dt * 60.0), WIND_SPRING, count as f32],
            sources,
        }
    }
}

impl ClutterPass {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        queue: vk::Queue,
        command_pool: vk::CommandPool,
        unused_layout: vk::DescriptorSetLayout,
        lighting_layout: vk::DescriptorSetLayout,
        color_format: vk::Format,
        depth_format: vk::Format,
    ) -> Result<ClutterPass> {
        let (vertex, fragment) = (vk::ShaderStageFlags::VERTEX, vk::ShaderStageFlags::FRAGMENT);
        let compute = vk::ShaderStageFlags::COMPUTE;
        let (uniform, storage) = (vk::DescriptorType::UNIFORM_BUFFER, vk::DescriptorType::STORAGE_BUFFER);
        let image = vk::DescriptorType::SAMPLED_IMAGE;
        let set_layout = |bindings: &[(vk::DescriptorType, vk::ShaderStageFlags)]| -> Result<vk::DescriptorSetLayout> {
            let bindings: Vec<_> = bindings
                .iter()
                .enumerate()
                .map(|(i, &(ty, stages))| {
                    vk::DescriptorSetLayoutBinding::default()
                        .binding(i as u32)
                        .descriptor_type(ty)
                        .descriptor_count(1)
                        .stage_flags(stages)
                })
                .collect();
            let info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
            Ok(unsafe { device.create_descriptor_set_layout(&info, None)? })
        };
        let pipeline_layout = |sets: &[vk::DescriptorSetLayout]| -> Result<vk::PipelineLayout> {
            let info = vk::PipelineLayoutCreateInfo::default().set_layouts(sets);
            Ok(unsafe { device.create_pipeline_layout(&info, None)? })
        };
        let frame_layout = set_layout(&[(uniform, vertex | fragment), (storage, vertex)])?;
        let texture_layout = set_layout(&[(image, fragment), (image, fragment)])?;
        let wind_set_layout = set_layout(&[(uniform, compute), (storage, compute)])?;
        let layout = pipeline_layout(&[unused_layout, frame_layout, texture_layout, lighting_layout])?;
        let wind_layout = pipeline_layout(&[wind_set_layout])?;

        let module = shader(device, &clutter_wgsl())?;
        let depth = clutter_pipeline(device, layout, module, (color_format, depth_format), true);
        let colour = clutter_pipeline(device, layout, module, (color_format, depth_format), false);
        unsafe { device.destroy_shader_module(module, None) };
        let module = shader(device, WIND_WGSL)?;
        let stage = vk::PipelineShaderStageCreateInfo::default().stage(compute).module(module).name(c"cs_wind");
        let info = vk::ComputePipelineCreateInfo::default().stage(stage).layout(wind_layout);
        let wind_pipeline = unsafe { device.create_compute_pipelines(vk::PipelineCache::null(), &[info], None) };
        unsafe { device.destroy_shader_module(module, None) };
        let wind_pipeline = wind_pipeline.map_err(|(_, e)| anyhow!("create wind pipeline: {e}"))?[0];

        let frames_in_flight = FRAMES_IN_FLIGHT as u32;
        let sizes = [uniform, storage]
            .map(|ty| vk::DescriptorPoolSize::default().ty(ty).descriptor_count(2 * frames_in_flight));
        let info = vk::DescriptorPoolCreateInfo::default().max_sets(2 * frames_in_flight).pool_sizes(&sizes);
        let pool = unsafe { device.create_descriptor_pool(&info, None)? };
        let bends_bytes = vec![0u8; WIND_SIDE_MAX * WIND_SIDE_MAX * std::mem::size_of::<[f32; 4]>()];
        let bends = device_buffer(
            device, allocator, command_pool, &bends_bytes,
            vk::BufferUsageFlags::STORAGE_BUFFER, "clutter.bends",
        )?;
        let mut frames = Vec::new();
        for _ in 0..FRAMES_IN_FLIGHT {
            let constants = |size: usize, name: &str| {
                upload_buffer(device, allocator, &vec![0; size], vk::BufferUsageFlags::UNIFORM_BUFFER, name)
            };
            let clutter = constants(std::mem::size_of::<ClutterBlock>(), "clutter.constants")?;
            let wind = constants(std::mem::size_of::<WindBlock>(), "clutter.wind")?;
            let layouts = [frame_layout, wind_set_layout];
            let info = vk::DescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&layouts);
            let sets = unsafe { device.allocate_descriptor_sets(&info)? };
            for (set, constants) in [(sets[0], &clutter), (sets[1], &wind)] {
                for (binding, ty, buffer) in [(0, uniform, constants.buffer), (1, storage, bends.buffer)] {
                    let info = [vk::DescriptorBufferInfo::default().buffer(buffer).range(vk::WHOLE_SIZE)];
                    let write = vk::WriteDescriptorSet::default()
                        .dst_set(set)
                        .dst_binding(binding)
                        .descriptor_type(ty)
                        .buffer_info(&info);
                    unsafe { device.update_descriptor_sets(&[write], &[]) };
                }
            }
            frames.push(FrameSet { clutter, wind, set: sets[0], wind_set: sets[1] });
        }
        let texel = |rgba: [u8; 4], name: &str| {
            GpuImage::upload_rgba(device, allocator, queue, command_pool, 1, 1, &rgba, name)
        };
        Ok(ClutterPass {
            settings: ClutterSettings::default(),
            layout,
            frame_layout,
            texture_layout,
            depth: depth?,
            colour: colour?,
            wind_layout,
            wind_set_layout,
            wind_pipeline,
            pool,
            texture_pools: Vec::new(),
            sets_left: 0,
            frames,
            bends,
            bends_size: Cell::new(0.0),
            wind: WindFrame::default(),
            white: texel([255; 4], "clutter.white")?,
            flat: texel([0, 128, 0, 128], "clutter.flat")?,
            models: HashMap::new(),
            textures: HashMap::new(),
            texture_sets: HashMap::new(),
            cells: HashMap::new(),
            retired: Vec::new(),
            models_used: LastUse::default(),
            sets_used: LastUse::default(),
            retiring: Retiring::default(),
        })
    }

    /// Let go of the models and textures no cell has drawn with for `keep` seconds at `now`.
    pub(super) fn let_go(&mut self, now: f32, keep: f32) {
        let draws = || self.cells.values().flat_map(|c| &c.draws);
        let models: HashSet<String> = draws().map(|d| d.model.clone()).collect();
        let drawn: HashSet<vk::DescriptorSet> = draws().map(|d| d.textures).collect();
        let pairs = self.texture_sets.iter().filter(|(_, set)| drawn.contains(set)).map(|(key, _)| key.clone()).collect();
        for key in self.models_used.stale(self.models.keys().cloned(), &models, now, keep) {
            let gone = self.models.remove(&key).into_iter().flat_map(|m| [m.vertices, m.indices]);
            self.retired.extend(gone.map(|buffer| (FRAMES_IN_FLIGHT + 1, buffer)));
        }
        let gone = self.sets_used.stale(self.texture_sets.keys().cloned(), &pairs, now, keep);
        let sets = gone.iter().filter_map(|key| self.texture_sets.remove(key)).collect();
        // A texture goes with the last pair it is in.
        let left: HashSet<&String> = self.texture_sets.keys().flatten().flatten().collect();
        let images = self.textures.extract_if(|key, _| !left.contains(key)).map(|(_, image)| image).collect();
        self.retiring.add(images, sets);
    }

    /// Free the cells no frame in flight draws any more. Once a frame, after the wait for its slot.
    pub(super) fn free_retired(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        for (left, mut buffer) in std::mem::take(&mut self.retired) {
            if left <= 1 {
                free_buffer(device, allocator, &mut buffer);
            } else {
                self.retired.push((left - 1, buffer));
            }
        }
    }

    /// Free all the world's clutter. The GPU must be idle.
    pub(super) fn leave_world(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        let cells = self.cells.drain().map(|(_, c)| c.instances).chain(self.retired.drain(..).map(|(_, b)| b));
        for mut buffer in cells {
            free_buffer(device, allocator, &mut buffer);
        }
        for (_, mut m) in self.models.drain() {
            free_buffer(device, allocator, &mut m.vertices);
            free_buffer(device, allocator, &mut m.indices);
        }
        for (_, image) in self.textures.drain() {
            destroy_image(device, allocator, Some(image));
        }
        self.retiring.clear(device, allocator);
        self.texture_sets.clear();
        for pool in self.texture_pools.drain(..) {
            unsafe { device.destroy_descriptor_pool(pool, None) };
        }
        self.sets_left = 0;
        self.bends_size.set(0.0);
        self.wind = WindFrame::default();
    }

    pub(super) fn destroy(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        self.leave_world(device, allocator);
        for f in &mut self.frames {
            free_buffer(device, allocator, &mut f.clutter);
            free_buffer(device, allocator, &mut f.wind);
        }
        free_buffer(device, allocator, &mut self.bends);
        for image in [&mut self.white, &mut self.flat] {
            unsafe {
                device.destroy_image_view(image.view, None);
                device.destroy_image(image.image, None);
            }
            if let Some(a) = image.allocation.take() {
                crate::gpu_memory::free_image(allocator, a);
            }
        }
        unsafe {
            for pipeline in [self.depth, self.colour, self.wind_pipeline] {
                device.destroy_pipeline(pipeline, None);
            }
            for layout in [self.layout, self.wind_layout] {
                device.destroy_pipeline_layout(layout, None);
            }
            device.destroy_descriptor_pool(self.pool, None);
            for layout in [self.frame_layout, self.texture_layout, self.wind_set_layout] {
                device.destroy_descriptor_set_layout(layout, None);
            }
        }
    }
}

impl Scene {
    pub fn clutter_settings(&self) -> ClutterSettings {
        self.clutter_pass.settings
    }

    /// `lod.clutterDensity` and `lod.clutterDistance`: the distance at once, the density as `clutter::Field` places the
    /// cells again.
    pub fn set_clutter(&mut self, settings: ClutterSettings) {
        self.clutter_pass.settings = settings;
    }

    /// The wind this frame.
    pub fn set_wind(&mut self, wind: WindFrame) {
        self.clutter_pass.wind = wind;
    }

    /// Upload a cell's clutter, and the models and textures of it that no cell brought before.
    pub fn add_clutter(&mut self, cell: &PlacedCell) {
        if self.world.is_none() {
            return;
        }
        let draws: Result<Vec<GpuDraw>> = cell
            .draws
            .iter()
            .map(|d| {
                self.clutter_model(&d.model)?;
                Ok(GpuDraw {
                    model: d.model.key.clone(),
                    textures: self.clutter_textures(&d.textures)?,
                    two_sided: d.two_sided,
                    first: d.first,
                    count: d.count,
                })
            })
            .collect();
        let made = draws.and_then(|draws| {
            let instances = device_buffer(
                &self.device, &self.allocator, self.command_pool, bytemuck_cast(&cell.instances),
                vk::BufferUsageFlags::VERTEX_BUFFER, "clutter.instances",
            )?;
            Ok(GpuCell { instances, draws, sphere: cell.sphere })
        });
        match made {
            Ok(gpu) => {
                if let Some(old) = self.clutter_pass.cells.insert(cell.id, gpu) {
                    self.clutter_pass.retired.push((FRAMES_IN_FLIGHT + 1, old.instances));
                }
            }
            Err(e) => crate::gpu_memory::log_failure("clutter: cell", &format!("{:?}", cell.id), &e),
        }
    }

    pub fn drop_clutter(&mut self, id: CellId) {
        if let Some(old) = self.clutter_pass.cells.remove(&id) {
            self.clutter_pass.retired.push((FRAMES_IN_FLIGHT + 1, old.instances));
        }
    }

    /// Drop every cell's; the models and textures stay.
    pub fn clear_clutter(&mut self) {
        let pass = &mut self.clutter_pass;
        pass.retired.extend(pass.cells.drain().map(|(_, c)| (FRAMES_IN_FLIGHT + 1, c.instances)));
    }

    fn clutter_model(&mut self, model: &ClutterModel) -> Result<()> {
        if self.clutter_pass.models.contains_key(&model.key) {
            return Ok(());
        }
        let buffer = |data: &[u8], usage, name: &str| {
            device_buffer(&self.device, &self.allocator, self.command_pool, data, usage, name)
        };
        let mut vertices =
            buffer(bytemuck_cast(&model.vertices), vk::BufferUsageFlags::VERTEX_BUFFER, "clutter.vertices")?;
        let indices = buffer(bytemuck_cast(&model.indices), vk::BufferUsageFlags::INDEX_BUFFER, "clutter.indices");
        let indices = match indices {
            Ok(i) => i,
            Err(e) => {
                free_buffer(&self.device, &self.allocator, &mut vertices);
                return Err(e);
            }
        };
        let gpu = GpuModel { vertices, indices, index_count: model.indices.len() as u32 };
        self.clutter_pass.models.insert(model.key.clone(), gpu);
        Ok(())
    }

    /// The set of a pair of textures.
    fn clutter_textures(&mut self, textures: &[Option<Arc<ClutterTexture>>; 2]) -> Result<vk::DescriptorSet> {
        let key = [0, 1].map(|i| textures[i].as_ref().map(|t| t.key.clone()));
        if let Some(&set) = self.clutter_pass.texture_sets.get(&key) {
            return Ok(set);
        }
        for t in textures.iter().flatten() {
            if self.clutter_pass.textures.contains_key(&t.key) {
                continue;
            }
            let image = GpuImage::upload(
                &self.device, &self.allocator, self.queue, self.command_pool, &t.image, "clutter.texture",
            )?;
            self.clutter_pass.textures.insert(t.key.clone(), image);
        }
        let (device, pass) = (&self.device, &mut self.clutter_pass);
        let spare = pass.retiring.spare.pop();
        if spare.is_none() && pass.sets_left == 0 {
            let sizes = [vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(2 * POOL_SETS)];
            let info = vk::DescriptorPoolCreateInfo::default().max_sets(POOL_SETS).pool_sizes(&sizes);
            pass.texture_pools.push(unsafe { device.create_descriptor_pool(&info, None)? });
            pass.sets_left = POOL_SETS;
        }
        let set = match spare {
            Some(set) => set,
            None => {
                let layouts = [pass.texture_layout];
                let pool = *pass.texture_pools.last().expect("made above");
                let info = vk::DescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&layouts);
                let set = unsafe { device.allocate_descriptor_sets(&info)? }[0];
                pass.sets_left -= 1;
                set
            }
        };
        for (binding, fallback) in [&pass.white, &pass.flat].into_iter().enumerate() {
            let image = key[binding].as_ref().and_then(|k| pass.textures.get(k)).unwrap_or(fallback);
            let info = [vk::DescriptorImageInfo::default()
                .image_view(image.view)
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
            let write = vk::WriteDescriptorSet::default()
                .dst_set(set)
                .dst_binding(binding as u32)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .image_info(&info);
            unsafe { device.update_descriptor_sets(&[write], &[]) };
        }
        pass.texture_sets.insert(key, set);
        Ok(set)
    }

    /// Work out how the wind bends the grass this frame, outside any rendering pass and before [`Scene::draw`].
    pub fn draw_wind(&self, cb: vk::CommandBuffer) {
        let (device, pass) = (&self.device, &self.clutter_pass);
        let Some(w) = self.world.as_ref().filter(|_| !pass.cells.is_empty()) else { return };
        let block = WindBlock::new(&pass.wind, w.camera.eye, pass.settings.distance);
        let frame = &pass.frames[self.slot];
        write_block(&frame.wind, &block);
        let barrier = |from: (vk::PipelineStageFlags, vk::AccessFlags), to: (vk::PipelineStageFlags, vk::AccessFlags)| {
            let barrier = vk::BufferMemoryBarrier::default()
                .src_access_mask(from.1)
                .dst_access_mask(to.1)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .buffer(pass.bends.buffer)
                .size(vk::WHOLE_SIZE);
            unsafe { device.cmd_pipeline_barrier(cb, from.0, to.0, vk::DependencyFlags::empty(), &[], &[barrier], &[]) };
        };
        use vk::{AccessFlags as Access, PipelineStageFlags as Stage};
        let reading = (Stage::VERTEX_SHADER, Access::SHADER_READ);
        let working = (Stage::COMPUTE_SHADER, Access::SHADER_READ | Access::SHADER_WRITE);
        let size = 2.0 * pass.settings.distance;
        if pass.bends_size.replace(size) != size {
            // It stood for other ground, or was only just made.
            let clearing = (Stage::TRANSFER, Access::TRANSFER_WRITE);
            barrier((reading.0 | clearing.0, reading.1 | clearing.1), clearing);
            unsafe { device.cmd_fill_buffer(cb, pass.bends.buffer, 0, vk::WHOLE_SIZE, 0) };
            barrier(clearing, working);
        } else {
            barrier(reading, working);
        }
        let groups = (block.ground[3] as u32).div_ceil(8);
        unsafe {
            device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::COMPUTE, pass.wind_pipeline);
            let sets = [frame.wind_set];
            device.cmd_bind_descriptor_sets(cb, vk::PipelineBindPoint::COMPUTE, pass.wind_layout, 0, &sets, &[]);
            device.cmd_dispatch(cb, groups, groups, 1);
        }
        barrier(working, reading);
    }

    /// Draw the clutter over the opaque scene, inside its rendering pass (the client's state 10, before anything
    /// translucent). Leaves the scene's own sets to be bound again.
    pub(super) fn draw_clutter(&self, cb: vk::CommandBuffer, frame: &Frame, view_proj: Mat4) {
        let (device, pass) = (&self.device, &self.clutter_pass);
        let off = cinematic::pass::CLUTTER | cinematic::pass::LAND;
        if self.world.as_ref().is_none_or(|w| w.passes_off & off != 0) || pass.cells.is_empty() {
            return;
        }
        let (eye, distance) = (frame.camera.eye, pass.settings.distance);
        let frustum = Frustum::new(view_proj);
        let mut cells: Vec<(f32, &GpuCell)> = pass
            .cells
            .values()
            .map(|c| ((c.sphere.0 - eye).length() - c.sphere.1, c))
            .filter(|(near, c)| *near < distance && frustum.intersects_sphere(c.sphere.0, c.sphere.1))
            .collect();
        cells.sort_by(|a, b| a.0.total_cmp(&b.0));
        let [scale, offset] = fade_constants(distance);
        let (size, side) = wind_extent(distance);
        let set = &pass.frames[self.slot];
        write_block(&set.clutter, &ClutterBlock {
            view_proj: view_proj.to_cols_array(),
            eye: eye.extend(0.0).to_array(),
            fade: [scale, offset, side as f32 / size, if pass.bends_size.get() == size { side as f32 } else { 0.0 }],
        });
        let bind = |index: u32, set: vk::DescriptorSet, offsets: &[u32]| unsafe {
            let point = vk::PipelineBindPoint::GRAPHICS;
            device.cmd_bind_descriptor_sets(cb, point, pass.layout, index, &[set], offsets);
        };
        bind(1, set.set, &[]);
        bind(3, frame.lighting_set.0, &[frame.lighting_set.1]);
        let (mut draws, mut pieces, mut triangles) = (0, 0, 0u64);
        for pipeline in [pass.depth, pass.colour] {
            unsafe { device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, pipeline) };
            let (mut textures, mut two_sided) = (None, None);
            for (_, cell) in &cells {
                unsafe { device.cmd_bind_vertex_buffers(cb, 1, &[cell.instances.buffer], &[0]) };
                for d in &cell.draws {
                    let Some(model) = pass.models.get(&d.model) else { continue };
                    if textures.replace(d.textures) != Some(d.textures) {
                        bind(2, d.textures, &[]);
                    }
                    let cull = if d.two_sided { vk::CullModeFlags::NONE } else { vk::CullModeFlags::BACK };
                    unsafe {
                        if two_sided.replace(d.two_sided) != Some(d.two_sided) {
                            device.cmd_set_cull_mode(cb, cull);
                        }
                        device.cmd_bind_vertex_buffers(cb, 0, &[model.vertices.buffer], &[0]);
                        device.cmd_bind_index_buffer(cb, model.indices.buffer, 0, vk::IndexType::UINT32);
                        device.cmd_draw_indexed(cb, model.index_count, d.count, 0, 0, d.first);
                    }
                    draws += 1;
                    pieces += d.count;
                    triangles += u64::from(d.count) * u64::from(model.index_count / 3);
                }
            }
        }
        // Every five seconds, as the scene's other counts.
        static LOGGED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let window = self.updated_ms as u64 / 5000;
        if crate::frame_profile::enabled() && LOGGED.swap(window, std::sync::atomic::Ordering::Relaxed) != window {
            log::info!(
                target: "perf", "clutter: {} of {} cells, {} pieces, {} triangles, {draws} draws, {} sources of wind",
                cells.len(), pass.cells.len(), pieces / 2, triangles / 2, pass.wind.sources.len(),
            );
        }
    }
}

fn write_block<T: Copy>(buffer: &GpuBuffer, block: &T) {
    let slice = buffer.allocation.as_ref().and_then(|a| a.mapped_slice()).expect("host-visible");
    let bytes = bytemuck_cast(std::slice::from_ref(block));
    assert!(bytes.len() <= slice.len());
    // SAFETY: this frame slot's own constants, which the GPU has done with.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), slice.as_ptr() as *mut u8, bytes.len()) };
}

/// The clutter's shader behind the scene's, whose light and fog it calls.
fn clutter_wgsl() -> String {
    format!("{}\n{CLUTTER_WGSL}", scene_wgsl())
}

fn shader(device: &ash::Device, wgsl: &str) -> Result<vk::ShaderModule> {
    let module = naga::front::wgsl::parse_str(wgsl).map_err(|e| anyhow!("clutter WGSL: {}", e.emit_to_string(wgsl)))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| anyhow!("clutter WGSL validate: {e}"))?;
    let spv = naga::back::spv::write_vec(&module, &info, &naga::back::spv::Options::default(), None)
        .map_err(|e| anyhow!("clutter SPIR-V: {e}"))?;
    Ok(unsafe { device.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&spv), None)? })
}

/// [`ClutterVertex`] and [`ClutterInstance`] as `vs_clutter` takes them: (location, binding, format, offset).
const ATTRIBUTES: [(u32, u32, vk::Format, usize); 13] = [
    (0, 0, vk::Format::R32G32B32_SFLOAT, std::mem::offset_of!(ClutterVertex, position)),
    (1, 0, vk::Format::R32G32B32_SFLOAT, std::mem::offset_of!(ClutterVertex, tangent)),
    (2, 0, vk::Format::R32G32B32_SFLOAT, std::mem::offset_of!(ClutterVertex, bitangent)),
    (3, 0, vk::Format::R32G32_SFLOAT, std::mem::offset_of!(ClutterVertex, uv)),
    (4, 0, vk::Format::R8G8B8A8_UNORM, std::mem::offset_of!(ClutterVertex, colour)),
    (5, 0, vk::Format::R32_SFLOAT, std::mem::offset_of!(ClutterVertex, sway)),
    (6, 1, vk::Format::R32G32B32A32_SFLOAT, std::mem::offset_of!(ClutterInstance, rows)),
    (7, 1, vk::Format::R32G32B32A32_SFLOAT, std::mem::offset_of!(ClutterInstance, rows) + 16),
    (8, 1, vk::Format::R32G32B32A32_SFLOAT, std::mem::offset_of!(ClutterInstance, rows) + 32),
    (9, 1, vk::Format::R32G32B32A32_SFLOAT, std::mem::offset_of!(ClutterInstance, normal)),
    (10, 1, vk::Format::R16G16B16A16_UNORM, std::mem::offset_of!(ClutterInstance, tint)),
    (11, 1, vk::Format::R8G8B8A8_UNORM, std::mem::offset_of!(ClutterInstance, added)),
    (12, 1, vk::Format::R8G8B8A8_UNORM, std::mem::offset_of!(ClutterInstance, glow)),
];

/// The pass that writes the depths alone (`depth`), or the one that colours what is left at them.
fn clutter_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    module: vk::ShaderModule,
    (color_format, depth_format): (vk::Format, vk::Format),
    depth: bool,
) -> Result<vk::Pipeline> {
    let stage = |stage, name| vk::PipelineShaderStageCreateInfo::default().stage(stage).module(module).name(name);
    let stages = [
        stage(vk::ShaderStageFlags::VERTEX, c"vs_clutter"),
        stage(vk::ShaderStageFlags::FRAGMENT, if depth { c"fs_clutter_depth" } else { c"fs_clutter" }),
    ];
    let bindings = [
        (std::mem::size_of::<ClutterVertex>(), vk::VertexInputRate::VERTEX),
        (std::mem::size_of::<ClutterInstance>(), vk::VertexInputRate::INSTANCE),
    ];
    let bindings: [_; 2] = std::array::from_fn(|i| {
        vk::VertexInputBindingDescription::default()
            .binding(i as u32)
            .stride(bindings[i].0 as u32)
            .input_rate(bindings[i].1)
    });
    let attributes = ATTRIBUTES.map(|(location, binding, format, offset)| {
        vk::VertexInputAttributeDescription::default()
            .location(location)
            .binding(binding)
            .format(format)
            .offset(offset as u32)
    });
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&bindings)
        .vertex_attribute_descriptions(&attributes);
    let input_assembly =
        vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
    let raster = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .line_width(1.0);
    let multisample =
        vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(true)
        .depth_write_enable(depth)
        .depth_compare_op(if depth { vk::CompareOp::LESS_OR_EQUAL } else { vk::CompareOp::EQUAL });
    // `CompositePS` over the lit opaque scene: SRC_ALPHA, INV_SRC_ALPHA. The target's own alpha stays.
    let rgb = vk::ColorComponentFlags::R | vk::ColorComponentFlags::G | vk::ColorComponentFlags::B;
    let blend = [vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(if depth { vk::ColorComponentFlags::empty() } else { rgb })
        .blend_enable(!depth)
        .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
        .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .color_blend_op(vk::BlendOp::ADD)
        .src_alpha_blend_factor(vk::BlendFactor::ZERO)
        .dst_alpha_blend_factor(vk::BlendFactor::ONE)
        .alpha_blend_op(vk::BlendOp::ADD)];
    let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend);
    let dynamic = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR, vk::DynamicState::CULL_MODE];
    let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic);
    let formats = [color_format];
    let mut rendering = vk::PipelineRenderingCreateInfo::default()
        .color_attachment_formats(&formats)
        .depth_attachment_format(depth_format);
    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport)
        .rasterization_state(&raster)
        .multisample_state(&multisample)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&blend)
        .dynamic_state(&dynamic)
        .layout(layout)
        .push_next(&mut rendering);
    let made = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None) };
    Ok(made.map_err(|(_, e)| anyhow!("create clutter pipeline: {e}"))?[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The size of `module`'s struct `name` as WGSL lays it out.
    fn size_of(module: &naga::Module, name: &str) -> usize {
        let (_, ty) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some(name)).unwrap();
        ty.inner.size(module.to_ctx()) as usize
    }

    fn parse(wgsl: &str) -> naga::Module {
        let module = naga::front::wgsl::parse_str(wgsl).unwrap_or_else(|e| panic!("{}", e.emit_to_string(wgsl)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap();
        module
    }

    #[test]
    fn the_shaders_compile_to_the_structs_we_write() {
        let module = parse(&clutter_wgsl());
        assert_eq!(size_of(&module, "Clutter"), std::mem::size_of::<ClutterBlock>());
        let entry = module.entry_points.iter().find(|e| e.name == "vs_clutter").unwrap();
        let naga::TypeInner::Struct { members, .. } = &module.types[entry.function.arguments[0].ty].inner else { panic!() };
        assert_eq!(members.len(), ATTRIBUTES.len());
        let wind = parse(WIND_WGSL);
        assert_eq!(size_of(&wind, "Wind"), std::mem::size_of::<WindBlock>());
        assert_eq!(size_of(&wind, "Source"), std::mem::size_of::<WindSource>());
    }

    #[test]
    fn the_winds_map_is_two_texels_a_metre() {
        assert_eq!([32.0, 64.0, 128.0].map(wind_extent), [(64.0, 128), (128.0, 256), (256.0, 512)]);
        let frame = WindFrame { dt: 1.0, sources: vec![WindSource::default(); 70] };
        let block = WindBlock::new(&frame, Vec3::new(10.0, 5.0, -20.0), 64.0);
        assert_eq!((block.ground, block.step[0], block.step[3]), ([-54.0, -84.0, 0.5, 256.0], WIND_STEP, 64.0));
        // At 60 frames a second the client's own loss.
        let block = WindBlock::new(&WindFrame { dt: 1.0 / 60.0, sources: Vec::new() }, Vec3::ZERO, 64.0);
        assert!((block.step[1] - 0.92).abs() < 1e-6);
    }
}
