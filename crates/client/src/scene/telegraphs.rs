//! Draws the ground telegraphs as the client does (`FUN_14025afd0`, `FUN_140366270`), with `telegraph.wgsl`:
//!
//! 1. `TelegraphPS` draws each volume's box into a mask over the frame. Every pixel rebuilds the ground's position
//!    from the depth, drops out when it lies outside the volume, and writes how bright the wave is there into the
//!    channel of the telegraph's class. Overlaps keep the brighter value (MAX blending).
//! 2. `TelegraphColorPS` turns the mask into the classes' colours with an outline, weaker on steep ground, in a picture
//!    of its own (the renderer's `+0x790`).
//! 3. The picture is laid over the whole frame, premultiplied, once all of it is drawn and graded (`FUN_14035f590`): over
//!    the clutter, the water and what is translucent, which have no part in the mask.
//!
//! The mask is made from the depth of what is opaque, and only where the stencil has terrain or props, not units.
//! [`Scene::draw`] has no stencil: it draws the ground first, whose depth makes the mask, then the opaque units, and the
//! picture is cleared where those came in front ([`Scene::cut_telegraphs`]).
//!
//! **PROVISIONAL**: the ground's normal comes from the depth, where the client has it in its G-buffer. The mask is 16-bit
//! float. The picture goes on after the smoothing, not before it.

use super::*;
use openstar_lua::openstar_rules::telegraph::{in_half, ColourSet, Look, Volume};
use openstar_lua::openstar_rules::cinematic;

const TELEGRAPH_WGSL: &str = include_str!("../telegraph.wgsl");
const MASK_FORMAT: vk::Format = vk::Format::R16G16B16A16_SFLOAT;
const PICTURE_FORMAT: vk::Format = vk::Format::R8G8B8A8_UNORM;
const GROUND_FORMAT: vk::Format = vk::Format::R32_SFLOAT;
/// Volumes drawn at most; any past it are left out.
const CAPACITY: usize = 256;
/// The edge's wobble on a highlighted telegraph, in metres.
const WOBBLE: f32 = 0.25;
/// The tiles drift one repeat (12 and 16 m) per 12 and 16 s: their shared period.
const TILE_PERIOD_S: f32 = 48.0;

/// Bindings 5 to 11 (`FUN_14025afd0`, `FUN_140366270`).
const TEXTURES: [&str; 7] = [
    "Art\\FX\\Texture\\Telegraphs\\Tiles\\TelegraphsTile_000_Color.tex",
    "Art\\FX\\Texture\\Telegraphs\\Tiles\\TelegraphsTile_001_Color.tex",
    "Art\\FX\\Texture\\Telegraphs\\Tiles\\TelegraphsTile_Active_000_Color.tex",
    "Art\\FX\\Texture\\Telegraphs\\Tiles\\TelegraphsTile_Active_001_Color.tex",
    "Art\\FX\\Texture\\Telegraphs\\Ramps\\TelegraphsWave_Cast_000_ramp.tex",
    "Art\\FX\\Texture\\Telegraphs\\Ramps\\TelegraphsWave_Channel_000_ramp.tex",
    "Art\\Dev\\TelegraphGray_Ramp.tex",
];
const DEPTH_BINDING: u32 = 1;
const MASK_BINDING: u32 = 2;
const SAMPLER_BINDINGS: [u32; 2] = [3, 4];
const TEXTURE_BINDING: u32 = 5;
const PICTURE_BINDING: u32 = 12;
const GROUND_BINDING: u32 = 13;

/// One volume of a telegraph to draw this frame.
#[derive(Debug, Clone, Copy)]
pub struct TelegraphDraw {
    /// The volume's frame to the world.
    pub world: Mat4,
    pub volume: Volume,
    /// The wave's frame to the world, and the radii (x, z) it runs between.
    pub wave_world: Mat4,
    pub wave_span: ([f32; 2], [f32; 2]),
    pub look: Look,
    /// Its class's place in the mask (`Class::slot`).
    pub channel: usize,
    pub upper: bool,
    pub highlighted: bool,
    pub reversed: bool,
    pub seconds: f32,
}

/// The colours and opacities the settings give the mask's channels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TelegraphStyle {
    pub colours: ColourSet,
    pub fill: [f32; 4],
    pub outline: [f32; 4],
}

/// `telegraph.wgsl` `Telegraph`.
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuTelegraph {
    clip: Mat4,
    shape: Mat4,
    wave_frame: Mat4,
    inner: [f32; 4],
    outer: [f32; 4],
    half: [f32; 4],
    wave: [f32; 4],
    base: [f32; 4],
    peak: [f32; 4],
    look: [f32; 4],
}

/// `telegraph.wgsl` `Params`, without the items.
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuParams {
    projection: [f32; 4],
    up: [f32; 4],
    fill: [f32; 4],
    outline: [f32; 4],
    low: [[f32; 4]; 4],
    high: [[f32; 4]; 4],
}

const BUFFER_SIZE: usize = std::mem::size_of::<GpuParams>() + CAPACITY * std::mem::size_of::<GpuTelegraph>();

impl GpuTelegraph {
    /// `None` for a volume with no extent (one just appearing).
    fn new(t: &TelegraphDraw, camera: &CameraPose, projection: Mat4) -> Option<GpuTelegraph> {
        let v = &t.volume;
        let bounds = Vec3::from_array(std::array::from_fn(|i| v.half[i].min(v.outer[i])));
        if bounds.min_element() <= 1e-5 {
            return None;
        }
        // About the eye, to keep the precision far from the world's origin.
        let turn = Mat4::look_at_rh(Vec3::ZERO, camera.forward, camera.up);
        let to_view = |mut world: Mat4| {
            world.w_axis -= camera.eye.extend(0.0);
            turn * world
        };
        let place = to_view(t.world);
        let inverse_square = |r: f32| if r > 1e-5 { 1.0 / (r * r) } else { 0.0 };
        let hole = v.inner[0] > 1e-5;
        let inner = v.inner.map(|r| if hole { inverse_square(r) } else { 0.0 });
        let outer = v.outer.map(inverse_square);
        let ([ix, iz], [ox, oz]) = t.wave_span;
        let scale = |inner: f32, outer: f32| if outer - inner > 1e-5 { 0.5 / (outer - inner) } else { 0.0 };
        let (sx, sz) = (scale(ix, ox), scale(iz, oz));
        let channel = |level: f32| std::array::from_fn(|c| if c == t.channel { in_half(level, t.upper) } else { 0.0 });
        Some(GpuTelegraph {
            clip: projection * place * Mat4::from_scale(bounds),
            shape: place.inverse(),
            wave_frame: to_view(t.wave_world).inverse(),
            inner: [inner[0], inner[1], inner[2], if hole { 1.0 } else { 0.0 }],
            outer: [outer[0], outer[1], outer[2], 0.0],
            half: [v.half[0], v.half[1], v.half[2], (v.angle * 0.5).clamp(0.0, std::f32::consts::PI).cos()],
            wave: [sx, sz, (1.0 - t.look.wave) * 0.5 - sz * iz, t.look.wave_strength],
            base: channel(t.look.base),
            peak: channel(t.look.peak),
            look: [
                t.seconds % TILE_PERIOD_S,
                if t.highlighted { WOBBLE } else { 0.0 },
                f32::from(u8::from(t.reversed)),
                f32::from(u8::from(t.highlighted)),
            ],
        })
    }
}

impl TelegraphStyle {
    fn params(&self, camera: &CameraPose, aspect: f32, near: f32, far: f32) -> GpuParams {
        let tan_y = (camera.fov_for_aspect(aspect) * 0.5).tan();
        let up = Mat3::from_mat4(camera.view()) * Vec3::Y;
        let half = |h: usize| self.colours.map(|c| {
            let [r, g, b] = c[h].map(|v| f32::from(v) / 255.0);
            [r, g, b, 1.0]
        });
        GpuParams {
            projection: [tan_y * aspect, tan_y, near, far],
            up: [up.x, up.y, up.z, 0.0],
            fill: self.fill,
            outline: self.outline,
            low: half(0),
            high: half(1),
        }
    }
}

/// The pass's pipelines, textures and mask.
pub(super) struct TelegraphPass {
    device: ash::Device,
    allocator: Arc<Mutex<Allocator>>,
    set_layout: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    pool: vk::DescriptorPool,
    samplers: Vec<vk::Sampler>,
    pipelines: Vec<vk::Pipeline>,
    textures: Vec<GpuImage>,
    /// A buffer and set per frame in flight.
    buffers: Vec<GpuBuffer>,
    sets: Vec<vk::DescriptorSet>,
    targets: Option<Targets>,
}

/// What the passes draw into, the size of the scene's target.
struct Targets {
    mask: GpuImage,
    /// The telegraphs in colour, premultiplied.
    picture: GpuImage,
    /// The ground's depth where they are, 0 elsewhere.
    ground: GpuImage,
}

/// The pipelines, by index.
const MASK_PIPELINE: usize = 0;
const COLOUR_PIPELINE: usize = 1;
const KEEP_PIPELINE: usize = 2;
const CUT_PIPELINE: usize = 3;
const LAY_PIPELINE: usize = 4;

impl TelegraphPass {
    /// `format` is the frame's.
    fn new(scene: &Scene, fs: &FileSystem, format: vk::Format) -> Result<TelegraphPass> {
        let device = &scene.device;
        // What is made so far is freed by the drop should a later step fail.
        let mut pass = TelegraphPass {
            device: device.clone(),
            allocator: scene.allocator.clone(),
            set_layout: vk::DescriptorSetLayout::null(),
            layout: vk::PipelineLayout::null(),
            pool: vk::DescriptorPool::null(),
            samplers: Vec::new(),
            pipelines: Vec::new(),
            textures: Vec::new(),
            buffers: Vec::new(),
            sets: Vec::new(),
            targets: None,
        };
        for path in TEXTURES {
            pass.textures.push(load_texture_image(
                device, &scene.allocator, scene.queue, scene.command_pool, Some(fs), path,
            )?);
        }
        for address in [vk::SamplerAddressMode::REPEAT, vk::SamplerAddressMode::CLAMP_TO_EDGE] {
            let info = vk::SamplerCreateInfo::default()
                .mag_filter(vk::Filter::LINEAR)
                .min_filter(vk::Filter::LINEAR)
                .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
                .address_mode_u(address)
                .address_mode_v(address)
                .address_mode_w(address);
            pass.samplers.push(unsafe { device.create_sampler(&info, None)? });
        }

        let binding = |b: u32, ty, stages| {
            vk::DescriptorSetLayoutBinding::default()
                .binding(b)
                .descriptor_type(ty)
                .descriptor_count(1)
                .stage_flags(stages)
        };
        let fragment = vk::ShaderStageFlags::FRAGMENT;
        let mut bindings =
            vec![binding(0, vk::DescriptorType::STORAGE_BUFFER, fragment | vk::ShaderStageFlags::VERTEX)];
        let images = [DEPTH_BINDING, MASK_BINDING, PICTURE_BINDING, GROUND_BINDING].into_iter().chain((0..TEXTURES.len() as u32).map(|i| TEXTURE_BINDING + i));
        bindings.extend(images.map(|b| binding(b, vk::DescriptorType::SAMPLED_IMAGE, fragment)));
        bindings.extend(SAMPLER_BINDINGS.map(|b| binding(b, vk::DescriptorType::SAMPLER, fragment)));
        let frames = FRAMES_IN_FLIGHT as u32;
        let size = |ty, count: u32| vk::DescriptorPoolSize::default().ty(ty).descriptor_count(count * frames);
        let sizes = [
            size(vk::DescriptorType::STORAGE_BUFFER, 1),
            size(vk::DescriptorType::SAMPLED_IMAGE, 4 + TEXTURES.len() as u32),
            size(vk::DescriptorType::SAMPLER, 2),
        ];
        unsafe {
            pass.set_layout = device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                None,
            )?;
            let layouts = [pass.set_layout];
            pass.layout =
                device.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().set_layouts(&layouts), None)?;
            pass.pool = device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default().max_sets(frames).pool_sizes(&sizes),
                None,
            )?;
            let layouts = [pass.set_layout; FRAMES_IN_FLIGHT];
            pass.sets = device.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default().descriptor_pool(pass.pool).set_layouts(&layouts),
            )?;
        }
        for &set in &pass.sets {
            let buffer = upload_buffer(
                device, &scene.allocator, &vec![0; BUFFER_SIZE], vk::BufferUsageFlags::STORAGE_BUFFER, "telegraphs",
            )?;
            let info = [vk::DescriptorBufferInfo::default().buffer(buffer.buffer).range(vk::WHOLE_SIZE)];
            pass.buffers.push(buffer);
            let write = vk::WriteDescriptorSet::default()
                .dst_set(set)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                .buffer_info(&info);
            unsafe { device.update_descriptor_sets(&[write], &[]) };
            for (i, t) in pass.textures.iter().enumerate() {
                write_image(device, set, TEXTURE_BINDING + i as u32, t.view);
            }
            for (&b, &sampler) in SAMPLER_BINDINGS.iter().zip(&pass.samplers) {
                let info = [vk::DescriptorImageInfo::default().sampler(sampler)];
                let write = vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(b)
                    .descriptor_type(vk::DescriptorType::SAMPLER)
                    .image_info(&info);
                unsafe { device.update_descriptor_sets(&[write], &[]) };
            }
        }

        let module = telegraph_shader(device)?;
        // The box's far side, so that the camera can stand in it.
        let brighter = vk::PipelineColorBlendAttachmentState::default()
            .src_color_blend_factor(vk::BlendFactor::ONE)
            .dst_color_blend_factor(vk::BlendFactor::ONE)
            .color_blend_op(vk::BlendOp::MAX)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ONE)
            .alpha_blend_op(vk::BlendOp::MAX);
        let over = vk::PipelineColorBlendAttachmentState::default()
            .src_color_blend_factor(vk::BlendFactor::ONE)
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ZERO)
            .dst_alpha_blend_factor(vk::BlendFactor::ONE)
            .alpha_blend_op(vk::BlendOp::ADD);
        let (back, none) = (vk::CullModeFlags::FRONT, vk::CullModeFlags::NONE);
        // In the order of their indices.
        let made = [
            ((c"vs_box", c"fs_mask"), MASK_FORMAT, back, Some(brighter)),
            ((c"vs_screen", c"fs_colour"), PICTURE_FORMAT, none, None),
            ((c"vs_screen", c"fs_keep"), GROUND_FORMAT, none, None),
            ((c"vs_screen", c"fs_cut"), PICTURE_FORMAT, none, None),
            ((c"vs_lay", c"fs_lay"), format, none, Some(over)),
        ]
        .into_iter()
        .try_for_each(|(entry, format, cull, blend)| {
            pass.pipelines.push(screen_pipeline(device, pass.layout, module, entry, format, cull, blend)?);
            Ok(())
        });
        unsafe { device.destroy_shader_module(module, None) };
        made.map(|()| pass)
    }

    /// Targets the size of the scene's, read beside that one's depth. The GPU must be idle.
    fn resize(&mut self, extent: vk::Extent2D, depth: vk::ImageView) -> Result<()> {
        self.free_targets();
        let make = |format, name| create_mask(&self.device, &self.allocator, extent, format, name);
        let mut made = Vec::new();
        for (format, name) in
            [(MASK_FORMAT, "telegraph mask"), (PICTURE_FORMAT, "telegraph picture"), (GROUND_FORMAT, "telegraph ground")]
        {
            match make(format, name) {
                Ok(image) => made.push(image),
                Err(e) => {
                    made.into_iter().for_each(|i| destroy_image(&self.device, &self.allocator, Some(i)));
                    return Err(e);
                }
            }
        }
        let Ok([mask, picture, ground]) = <[GpuImage; 3]>::try_from(made) else { unreachable!("three were made") };
        for &set in &self.sets {
            write_image(&self.device, set, DEPTH_BINDING, depth);
            write_image(&self.device, set, MASK_BINDING, mask.view);
            write_image(&self.device, set, PICTURE_BINDING, picture.view);
            write_image(&self.device, set, GROUND_BINDING, ground.view);
        }
        self.targets = Some(Targets { mask, picture, ground });
        Ok(())
    }

    fn free_targets(&mut self) {
        if let Some(Targets { mask, picture, ground }) = self.targets.take() {
            for image in [mask, picture, ground] {
                destroy_image(&self.device, &self.allocator, Some(image));
            }
        }
    }

    fn write(&self, slot: usize, params: &GpuParams, items: &[GpuTelegraph]) {
        let Some(to) = self.buffers[slot].allocation.as_ref().and_then(Allocation::mapped_ptr) else { return };
        let to = to.as_ptr().cast::<u8>();
        let params = bytemuck_cast(std::slice::from_ref(params));
        let items = bytemuck_cast(&items[..items.len().min(CAPACITY)]);
        // SAFETY: the buffer holds `BUFFER_SIZE` bytes, and the GPU is done with this slot's (its fence was waited on).
        unsafe {
            std::ptr::copy_nonoverlapping(params.as_ptr(), to, params.len());
            std::ptr::copy_nonoverlapping(items.as_ptr(), to.add(params.len()), items.len());
        }
    }
}

impl Drop for TelegraphPass {
    fn drop(&mut self) {
        self.free_targets();
        for t in self.textures.drain(..) {
            destroy_image(&self.device, &self.allocator, Some(t));
        }
        unsafe {
            for mut b in self.buffers.drain(..) {
                self.device.destroy_buffer(b.buffer, None);
                if let Some(a) = b.allocation.take() {
                    let _ = self.allocator.lock().unwrap().free(a);
                }
            }
            for &p in &self.pipelines {
                self.device.destroy_pipeline(p, None);
            }
            for &s in &self.samplers {
                self.device.destroy_sampler(s, None);
            }
            self.device.destroy_descriptor_pool(self.pool, None);
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_descriptor_set_layout(self.set_layout, None);
        }
    }
}

impl Scene {
    /// Set up the telegraphs over the scene's target (`extent`, its depth `depth`), or again for a new one. The GPU
    /// must be idle. To set them up it takes the game's files and the format of the frame they are laid over. Without its
    /// textures or pipelines the world is drawn with no telegraphs.
    pub fn resize_telegraphs(&mut self, setup: Option<(&FileSystem, vk::Format)>, extent: vk::Extent2D, depth: vk::ImageView) {
        if self.telegraph_pass.is_none() && setup.is_none() {
            return;
        }
        let mut build = || -> Result<TelegraphPass> {
            let mut pass = match (self.telegraph_pass.take(), setup) {
                (Some(pass), _) => pass,
                (None, Some((fs, format))) => TelegraphPass::new(self, fs, format)?,
                (None, None) => return Err(anyhow!("not set up")),
            };
            pass.resize(extent, depth)?;
            Ok(pass)
        };
        match build() {
            Ok(pass) => self.telegraph_pass = Some(pass),
            Err(e) => log::warn!("telegraphs unavailable: {e:#}"),
        }
    }

    /// The telegraphs on the ground this frame.
    pub fn set_telegraphs(&mut self, draws: Vec<TelegraphDraw>, style: TelegraphStyle) {
        self.telegraphs = Some((draws, style)).filter(|(d, _)| !d.is_empty());
    }

    /// Whether this frame has telegraphs to draw, for which it is drawn in more parts ([`Scene::draw`]).
    pub fn has_telegraphs(&self) -> bool {
        self.world.as_ref().is_some_and(|w| w.passes_off & cinematic::pass::TELEGRAPHS == 0) && self.telegraphs.is_some() && self.telegraph_pass.is_some()
    }

    /// Draw the telegraphs into their picture, outside any rendering pass, after [`Part::Ground`]. `depth_image` is the
    /// ground's depth, a depth attachment before and after.
    pub fn draw_telegraphs(
        &self,
        cb: vk::CommandBuffer,
        extent: vk::Extent2D,
        frame: &Frame,
        depth_image: vk::Image,
    ) {
        let (Some(pass), Some((draws, style))) = (&self.telegraph_pass, &self.telegraphs) else { return };
        let Some(Targets { mask, picture, ground }) = &pass.targets else { return };
        let device = &self.device;
        let aspect = extent.width.max(1) as f32 / extent.height.max(1) as f32;
        let camera = &frame.camera;
        let projection = Mat4::perspective_rh(camera.fov_for_aspect(aspect), aspect, frame.near, frame.far);
        let items: Vec<GpuTelegraph> =
            draws.iter().filter_map(|t| GpuTelegraph::new(t, camera, projection)).take(CAPACITY).collect();
        pass.write(self.slot, &style.params(camera, aspect, frame.near, frame.far), &items);

        let colour = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1,
        };
        let depth = vk::ImageSubresourceRange { aspect_mask: vk::ImageAspectFlags::DEPTH, ..colour };
        let (as_depth, as_texture) =
            (vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
        let depth_tests = vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS;
        let depth_access =
            vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_READ | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE;
        let shading = vk::PipelineStageFlags::FRAGMENT_SHADER;
        let output = vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT;
        let write = vk::AccessFlags::COLOR_ATTACHMENT_WRITE;

        texture_barrier(
            device, cb, depth_image, depth, as_depth, as_texture, depth_access, vk::AccessFlags::SHADER_READ,
            depth_tests, shading,
        );
        // Also after the last frame's reads of them.
        for image in [mask, picture, ground] {
            texture_barrier(
                device, cb, image.image, colour, vk::ImageLayout::UNDEFINED, vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
                vk::AccessFlags::empty(), write, shading, output,
            );
        }
        let clear = vk::AttachmentLoadOp::CLEAR;
        self.telegraph_draw(cb, pass, extent, mask.view, clear, MASK_PIPELINE, 36, items.len() as u32);
        texture_barrier(
            device, cb, mask.image, colour, vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL, as_texture, write,
            vk::AccessFlags::SHADER_READ, output, shading,
        );
        self.telegraph_draw(cb, pass, extent, picture.view, clear, COLOUR_PIPELINE, 3, 1);
        self.telegraph_draw(cb, pass, extent, ground.view, clear, KEEP_PIPELINE, 3, 1);
        texture_barrier(
            device, cb, ground.image, colour, vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL, as_texture, write,
            vk::AccessFlags::SHADER_READ, output, shading,
        );
        texture_barrier(
            device, cb, depth_image, depth, as_texture, as_depth, vk::AccessFlags::empty(), depth_access, shading,
            depth_tests,
        );
    }

    /// Take out of the telegraphs' picture what [`Part::Units`] drew in front of the ground, outside any rendering pass.
    /// `depth_image` is a depth attachment before and after.
    pub fn cut_telegraphs(&self, cb: vk::CommandBuffer, extent: vk::Extent2D, depth_image: vk::Image) {
        let Some((pass, Targets { picture, .. })) = self.telegraph_pass.as_ref().and_then(|p| Some((p, p.targets.as_ref()?)))
        else {
            return;
        };
        let device = &self.device;
        let colour = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1,
        };
        let depth = vk::ImageSubresourceRange { aspect_mask: vk::ImageAspectFlags::DEPTH, ..colour };
        let (as_depth, as_texture) =
            (vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
        let depth_tests = vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS;
        let depth_access =
            vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_READ | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE;
        let shading = vk::PipelineStageFlags::FRAGMENT_SHADER;
        texture_barrier(
            device, cb, depth_image, depth, as_depth, as_texture, depth_access, vk::AccessFlags::SHADER_READ,
            depth_tests, shading,
        );
        self.wait_for_colour(cb);
        self.telegraph_draw(cb, pass, extent, picture.view, vk::AttachmentLoadOp::LOAD, CUT_PIPELINE, 3, 1);
        texture_barrier(
            device, cb, picture.image, colour, vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL, as_texture,
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE, vk::AccessFlags::SHADER_READ,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT, shading,
        );
        texture_barrier(
            device, cb, depth_image, depth, as_texture, as_depth, vk::AccessFlags::empty(), depth_access, shading,
            depth_tests,
        );
    }

    /// Lay the telegraphs' picture over the finished frame `target` (a colour attachment, left so) of `extent`, outside
    /// any rendering pass.
    pub fn lay_telegraphs(&self, cb: vk::CommandBuffer, target: vk::ImageView, extent: vk::Extent2D) {
        let Some(pass) = self.telegraph_pass.as_ref().filter(|p| p.targets.is_some()) else { return };
        self.wait_for_colour(cb);
        self.telegraph_draw(cb, pass, extent, target, vk::AttachmentLoadOp::LOAD, LAY_PIPELINE, 3, 1);
    }

    /// The scene's colour is written by one rendering pass and blended over by the next.
    pub(super) fn wait_for_colour(&self, cb: vk::CommandBuffer) {
        let write = vk::AccessFlags::COLOR_ATTACHMENT_WRITE;
        let barrier = vk::MemoryBarrier::default()
            .src_access_mask(write)
            .dst_access_mask(write | vk::AccessFlags::COLOR_ATTACHMENT_READ);
        let output = vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT;
        unsafe {
            self.device.cmd_pipeline_barrier(cb, output, output, vk::DependencyFlags::empty(), &[barrier], &[], &[]);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn telegraph_draw(
        &self,
        cb: vk::CommandBuffer,
        pass: &TelegraphPass,
        extent: vk::Extent2D,
        target: vk::ImageView,
        load: vk::AttachmentLoadOp,
        pipeline: usize,
        vertices: u32,
        instances: u32,
    ) {
        let device = &self.device;
        let attachment = [vk::RenderingAttachmentInfo::default()
            .image_view(target)
            .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(load)
            .store_op(vk::AttachmentStoreOp::STORE)
            .clear_value(vk::ClearValue::default())];
        let info = vk::RenderingInfo::default()
            .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent })
            .layer_count(1)
            .color_attachments(&attachment);
        unsafe {
            device.cmd_begin_rendering(cb, &info);
            set_viewport(device, cb, extent);
            device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, pass.pipelines[pipeline]);
            let sets = [pass.sets[self.slot]];
            device.cmd_bind_descriptor_sets(cb, vk::PipelineBindPoint::GRAPHICS, pass.layout, 0, &sets, &[]);
            device.cmd_draw(cb, vertices, instances, 0, 0);
            device.cmd_end_rendering(cb);
        }
    }
}

fn write_image(device: &ash::Device, set: vk::DescriptorSet, binding: u32, view: vk::ImageView) {
    let info =
        [vk::DescriptorImageInfo::default().image_view(view).image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
    let write = vk::WriteDescriptorSet::default()
        .dst_set(set)
        .dst_binding(binding)
        .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
        .image_info(&info);
    unsafe { device.update_descriptor_sets(&[write], &[]) };
}

/// A target for a mask of `format`, read by the pass after the one that draws it.
pub(super) fn create_mask(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    extent: vk::Extent2D,
    format: vk::Format,
    name: &str,
) -> Result<GpuImage> {
    let info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(format)
        .extent(vk::Extent3D { width: extent.width.max(1), height: extent.height.max(1), depth: 1 })
        .mip_levels(1)
        .array_layers(1)
        .samples(vk::SampleCountFlags::TYPE_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED);
    let image = unsafe { device.create_image(&info, None)? };
    let requirements = unsafe { device.get_image_memory_requirements(image) };
    let allocation = allocator
        .lock()
        .unwrap()
        .allocate(&AllocationCreateDesc {
            name,
            requirements,
            location: MemoryLocation::GpuOnly,
            linear: false,
            allocation_scheme: gpu_allocator::vulkan::AllocationScheme::GpuAllocatorManaged,
        })
        .map_err(|e| anyhow!("allocate {name}: {e}"))?;
    let range = vk::ImageSubresourceRange {
        aspect_mask: vk::ImageAspectFlags::COLOR, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1,
    };
    let view = unsafe {
        device.bind_image_memory(image, allocation.memory(), allocation.offset())?;
        device.create_image_view(
            &vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format)
                .subresource_range(range),
            None,
        )?
    };
    Ok(GpuImage { image, view, allocation: Some(allocation) })
}

fn telegraph_spirv() -> Result<Vec<u32>> {
    let module = naga::front::wgsl::parse_str(TELEGRAPH_WGSL).map_err(|e| anyhow!("telegraph WGSL parse: {e}"))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| anyhow!("telegraph WGSL validate: {e}"))?;
    naga::back::spv::write_vec(&module, &info, &naga::back::spv::Options::default(), None)
        .map_err(|e| anyhow!("telegraph SPIR-V emit: {e}"))
}

fn telegraph_shader(device: &ash::Device) -> Result<vk::ShaderModule> {
    let spv = telegraph_spirv()?;
    Ok(unsafe { device.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&spv), None)? })
}

/// A pipeline that draws with no vertex buffer and no depth over a target of `format`.
pub(super) fn telegraph_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    module: vk::ShaderModule,
    (vs, fs): (&std::ffi::CStr, &std::ffi::CStr),
    format: vk::Format,
    cull: vk::CullModeFlags,
    blend: vk::PipelineColorBlendAttachmentState,
) -> Result<vk::Pipeline> {
    screen_pipeline(device, layout, module, (vs, fs), format, cull, Some(blend))
}

/// The same, writing over what is there without `blend`.
fn screen_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    module: vk::ShaderModule,
    (vs, fs): (&std::ffi::CStr, &std::ffi::CStr),
    format: vk::Format,
    cull: vk::CullModeFlags,
    blend: Option<vk::PipelineColorBlendAttachmentState>,
) -> Result<vk::Pipeline> {
    let stage = |stage, name| vk::PipelineShaderStageCreateInfo::default().stage(stage).module(module).name(name);
    let stages = [stage(vk::ShaderStageFlags::VERTEX, vs), stage(vk::ShaderStageFlags::FRAGMENT, fs)];
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default();
    let input_assembly =
        vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport_state = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
    let raster = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(cull)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .line_width(1.0);
    let multisample =
        vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default();
    let state = blend.unwrap_or_default().blend_enable(blend.is_some());
    let attachments = [state.color_write_mask(vk::ColorComponentFlags::RGBA)];
    let blend_state = vk::PipelineColorBlendStateCreateInfo::default().attachments(&attachments);
    let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
    let formats = [format];
    let mut rendering = vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&formats);
    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&raster)
        .multisample_state(&multisample)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&blend_state)
        .dynamic_state(&dynamic)
        .layout(layout)
        .push_next(&mut rendering);
    let pipelines = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None) };
    Ok(pipelines.map_err(|(_, e)| anyhow!("create telegraph pipeline: {e}"))?[0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_lua::openstar_rules::telegraph::TelegraphRow;

    #[test]
    fn the_shader_compiles_to_the_structs_we_write() {
        telegraph_spirv().unwrap();
        let module = naga::front::wgsl::parse_str(TELEGRAPH_WGSL).unwrap();
        let mut layouter = naga::proc::Layouter::default();
        layouter.update(module.to_ctx()).unwrap();
        let size = |name: &str| {
            let (handle, _) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some(name)).unwrap();
            layouter[handle].size as usize
        };
        assert_eq!(size("Telegraph"), std::mem::size_of::<GpuTelegraph>());
        // The items' runtime array counts as one.
        assert_eq!(size("Params"), std::mem::size_of::<GpuParams>() + std::mem::size_of::<GpuTelegraph>());
    }

    #[test]
    fn a_volume_is_found_from_view_space() {
        let row = TelegraphRow { shape: 7, params: [4.0, 4.0, 20.0, 0.0, 0.0, 0.0], flags: 0x200, ..Default::default() };
        let volume = row.volumes(1.2, 5000)[0];
        let at = Mat4::from_translation(Vec3::new(5000.0, 10.0, -3000.0)) * Mat4::from_rotation_y(0.5);
        let t = TelegraphDraw {
            world: at * Mat4::from_translation(Vec3::from_array(volume.centre)),
            volume,
            wave_world: at,
            wave_span: row.wave_span(&volume, 1.2, 5000),
            look: Look { base: 0.1, peak: 0.4, wave: 0.25, wave_strength: 1.0 },
            channel: 1,
            upper: true,
            highlighted: false,
            reversed: false,
            seconds: 50.0,
        };
        let camera = CameraPose {
            eye: Vec3::new(5004.0, 20.0, -2990.0),
            forward: Vec3::new(-0.3, -0.5, -1.0).normalize(),
            up: Vec3::Y,
            fov_y: 1.0,
        };
        let g = GpuTelegraph::new(&t, &camera, Mat4::perspective_rh(1.0, 1.5, 0.25, 640.0)).unwrap();
        // 10 m ahead of the anchor is the middle of the rectangle and halfway along the wave.
        let ahead = at.transform_point3(Vec3::new(0.0, 0.0, -10.0));
        let view = camera.view().transform_point3(ahead);
        assert!(g.shape.transform_point3(view).length() < 0.02);
        let wave = g.wave_frame.transform_point3(view);
        assert!((wave - Vec3::new(0.0, 0.0, -10.0)).length() < 0.02);
        let u = wave.z.abs() * g.wave[1] + g.wave[2];
        assert!((u - 0.625).abs() < 1e-3, "{u}");
        assert_eq!((g.base[1], g.peak[1], g.base[0]), (0.6, 0.9, 0.0));
        // One with no size yet is left out.
        let none = TelegraphDraw { volume: Volume { half: [0.0; 3], ..volume }, ..t };
        assert!(GpuTelegraph::new(&none, &camera, Mat4::IDENTITY).is_none());
    }
}
