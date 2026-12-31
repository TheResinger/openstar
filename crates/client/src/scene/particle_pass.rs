//! Draws the model effects' particles as the client does (`FUN_140315e90`, `spec/rules/particles.md` §9), with
//! `particle.wgsl`: one instanced draw per emitter, 4 vertices a particle, after the rest of the scene. The effects'
//! ribbons are drawn among them ([`super::ribbon_pass`]).
//!
//! The particle arrays go to the GPU as they are ([`Particle`], read in the shader from a storage buffer where the
//! client binds them as a vertex stream), with each emitter's baked curves, variations and constants beside them. The
//! scene's depth is tested (not written) and read for the soft particles, in a read-only layout.
//!
//! **PROVISIONAL**: the client's device states behind `rec+0x1C` / `+0x20` / `+0x24` are not traced (§10); the blend
//! factors are those the pixel shader's output implies, the depth test the scene's. The particles are drawn after all
//! the translucent meshes, where the client sorts its transparents together.

use super::ribbon_pass::{fx_pipeline, FxDraw, RibbonBatch, RibbonPass, RibbonRange};
use super::world_view::evict::Retiring;
use super::*;
use crate::gpu_memory::LastUse;
use crate::particles::{Look, Particle, LOOK_SAMPLES, VARIATIONS};

/// The shader, its fog included.
fn particle_wgsl() -> String {
    fog::with_fog(include_str!("../particle.wgsl"), "params.fog")
}

/// Emitters drawn at most in a frame, and particles across them; any past either are left out.
const MAX_EMITTERS: usize = 256;
const MAX_PARTICLES: usize = 64 * 1024;
/// Textures kept at most (each a descriptor set).
const MAX_TEXTURES: u32 = 256;
/// The depth's layout while it is tested and sampled.
const DEPTH_READ: vk::ImageLayout = vk::ImageLayout::DEPTH_STENCIL_READ_ONLY_OPTIMAL;

/// One emitter's particles to draw this frame.
#[derive(Debug, Clone)]
pub struct ParticleDraw {
    pub look: Look,
    /// The length of the model matrix's first row, which sizes the quads.
    pub scale: f32,
    /// The axes in the world that quads in a plane are turned in ([`crate::particles::quad_axes`]).
    pub axes: Mat3,
    /// The model instance's tint (R, G, B, A), [`NO_TINT`] for none: with `A` non-zero the particles are drawn grey
    /// and coloured by it (instance `+0x100..0x10C`, `FUN_140315e90`; spec `particles.md` §9.3).
    pub tint: [f32; 4],
    pub particles: Vec<Particle>,
    /// The texture (t0), by its qualified path, decoded; white without one.
    pub texture: Option<(String, Arc<Levels>)>,
    /// The normal map (t4) of an emitter lit by one ([`crate::particles::Lighting::normal_map`]).
    pub normal_map: Option<(String, Arc<Levels>)>,
    /// The textures of the look's texture blend ([`crate::particles::TextureBlend`]): t1 and the map t2.
    pub blend_textures: [Option<(String, Arc<Levels>)>; 2],
}

impl ParticleDraw {
    /// The textures of the shader's sets 1 to 3. The blend that takes both of its textures has the normal map's place
    /// for its map: no lit emitter of the shipped effects has it, and four sets are all a device must allow.
    fn sets(&self) -> [&Option<(String, Arc<Levels>)>; 3] {
        let [t1, t2] = &self.blend_textures;
        match self.look.texture_blend.map_or(0, |b| b.mode) {
            1 => [&self.texture, t2, t1],
            2 => [&self.texture, &self.normal_map, t2],
            _ => [&self.texture, &self.normal_map, t1],
        }
    }
}

/// The constant the draw uses for an instance with no tint (`FUN_140315e90`).
pub const NO_TINT: [f32; 4] = [1.0, 1.0, 1.0, 0.0];

/// `particle.wgsl` `Sample`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct GpuSample {
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
}

/// `particle.wgsl` `Variation`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct GpuVariation {
    angle: [f32; 4],
    speed: [f32; 4],
    accel: [f32; 4],
    flip: [f32; 4],
}

/// `particle.wgsl` `Emitter`.
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuEmitter {
    samples: [GpuSample; LOOK_SAMPLES],
    variations: [GpuVariation; VARIATIONS],
    look: [f32; 4],
    sheet: [f32; 4],
    sheet2: [f32; 4],
    pulse: [f32; 4],
    tint: [f32; 4],
    fade: [f32; 4],
    acceleration: [f32; 4],
    light: [f32; 4],
    specular: [f32; 4],
    target: [f32; 4],
    fogged: [f32; 4],
    axes: [[f32; 4]; 3],
    blend: [f32; 4],
}

/// `particle.wgsl` `Params`, without the emitters.
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuParams {
    view: Mat4,
    projection: Mat4,
    eye: [f32; 4],
    depth: [f32; 4],
    /// The sky's light: its SH, the direction to the sun, the sun's colour and its specular's.
    light: [[f32; 4]; SH_COEFFICIENTS + 3],
    fog: fog::FogBlock,
}

/// `particle.wgsl` `Push`.
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuPush {
    emitter: u32,
    first: u32,
}

const PARAMS_SIZE: usize = std::mem::size_of::<GpuParams>() + MAX_EMITTERS * std::mem::size_of::<GpuEmitter>();
const PARTICLES_SIZE: usize = MAX_PARTICLES * std::mem::size_of::<Particle>();

/// `light` as `particle.wgsl` `Params` holds it.
fn gpu_light(light: Option<&ModelLighting>) -> [[f32; 4]; SH_COEFFICIENTS + 3] {
    let mut to = [[0.0; 4]; SH_COEFFICIENTS + 3];
    if let Some(l) = light {
        let parts = l.sh.iter().chain([&l.light_dir, &l.light_colour, &l.sun_colour]);
        for (to, from) in to.iter_mut().zip(parts) {
            to[..3].copy_from_slice(from);
        }
    }
    to
}

impl GpuEmitter {
    fn new(draw: &ParticleDraw) -> GpuEmitter {
        let (look, scale, tint) = (&draw.look, draw.scale, draw.tint);
        let flag = |b: bool| if b { 1.0 } else { 0.0 };
        let samples = std::array::from_fn(|i| {
            let [r0, g0, b0] = look.colour[0][i];
            let [r1, g1, b1] = look.colour[1][i];
            let [pu, pv] = look.pivot[i];
            GpuSample {
                a: [r0, g0, b0, look.opacity[i]],
                b: [r1, g1, b1, look.size[i]],
                c: [pu, pv, look.stretch[i], look.speed[i]],
            }
        });
        let variations = look.variations.map(|v| GpuVariation {
            angle: [v.angle[0], v.angle[1], v.angle[2], v.colour_mix],
            speed: [v.speed[0], v.speed[1], v.speed[2], v.first_frame as f32],
            accel: [v.acceleration[0], v.acceleration[1], v.acceleration[2], v.pulse_period as f32],
            flip: [v.flip[0], v.flip[1], 0.0, 0.0],
        });
        // How it is lit: 0 not at all, 1 per vertex, 2 by its normal map, 3 with a specular too. An emitter whose
        // normal map did not load, or gave its place up ([`ParticleDraw::sets`]), is lit per vertex.
        let mapped = draw.normal_map.is_some() && look.texture_blend.is_none_or(|b| b.mode != 1);
        let light = look.lighting.map(|l| {
            let kind = match (l.normal_map && mapped, l.specular) {
                (false, _) => 1.0,
                (true, None) => 2.0,
                (true, Some(_)) => 3.0,
            };
            [kind, l.unlit, l.flip[0], l.flip[1]]
        });
        let spherical = look.lighting.and_then(|l| l.spherical);
        GpuEmitter {
            samples,
            variations,
            look: [
                f32::from(look.orientation),
                f32::from(look.rotation_mode),
                f32::from(look.velocity_kind),
                look.soft_distance,
            ],
            sheet: [look.frame_size[0], look.frame_size[1], look.frame_ms as f32, look.frames as f32],
            sheet2: [look.columns as f32, flag(look.sheet_animates), flag(look.sheet_loops), scale],
            pulse: [f32::from(look.pulse), look.pulse_range[0], look.pulse_range[1], look.blend.min(3) as f32],
            tint,
            fade: [look.near_fade[0], look.near_fade[1], flag(look.length_by_speed), look.length],
            acceleration: [look.acceleration[0], look.acceleration[1], look.acceleration[2], flag(spherical.is_some())],
            light: light.unwrap_or_default(),
            specular: look.lighting.and_then(|l| l.specular).unwrap_or_default(),
            target: spherical.map_or([0.0; 4], |([x, y, z], turn)| [x, y, z, turn]),
            fogged: [flag(look.fogged), if look.space_size > 0.0 { 1.0 / look.space_size } else { 0.0 }, 0.0, 0.0],
            axes: [draw.axes.x_axis, draw.axes.y_axis, draw.axes.z_axis].map(|a| a.extend(0.0).to_array()),
            blend: look.texture_blend.map_or([0.0; 4], |b| [f32::from(b.mode), b.start, b.rate, b.sharpness]),
        }
    }
}

/// A texture and its set (set 1).
struct PassTexture {
    image: GpuImage,
    set: vk::DescriptorSet,
}

/// The pass's pipelines, buffers and textures.
pub(super) struct ParticlePass {
    device: ash::Device,
    allocator: Arc<Mutex<Allocator>>,
    frame_layout: vk::DescriptorSetLayout,
    texture_layout: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    pool: vk::DescriptorPool,
    sampler: vk::Sampler,
    /// One per blend mode (`rec+0x1C`, 0..3).
    pipelines: Vec<vk::Pipeline>,
    /// Per frame in flight: the parameters and the particles, and their set.
    params: Vec<GpuBuffer>,
    particles: Vec<GpuBuffer>,
    sets: Vec<vk::DescriptorSet>,
    /// The white stand-in for an emitter without a texture.
    white: Option<PassTexture>,
    textures: HashMap<String, PassTexture>,
    textures_used: LastUse<String>,
    pub(super) retiring: Retiring,
    /// The ribbons' own part, `None` only while the pass is made.
    ribbons: Option<RibbonPass>,
}

/// One effect's place in what the frame's effects are written to.
enum Range {
    Particles { emitter: u32, first: u32, count: u32 },
    Ribbon(RibbonRange),
}

impl ParticlePass {
    fn new(scene: &Scene, depth_format: vk::Format) -> Result<ParticlePass> {
        let device = &scene.device;
        // What is made so far is freed by the drop should a later step fail.
        let mut pass = ParticlePass {
            device: device.clone(),
            allocator: scene.allocator.clone(),
            frame_layout: vk::DescriptorSetLayout::null(),
            texture_layout: vk::DescriptorSetLayout::null(),
            layout: vk::PipelineLayout::null(),
            pool: vk::DescriptorPool::null(),
            sampler: vk::Sampler::null(),
            pipelines: Vec::new(),
            params: Vec::new(),
            particles: Vec::new(),
            sets: Vec::new(),
            white: None,
            textures: HashMap::new(),
            textures_used: LastUse::default(),
            retiring: Retiring::default(),
            ribbons: None,
        };
        let info = vk::SamplerCreateInfo::default()
            .mag_filter(vk::Filter::LINEAR)
            .min_filter(vk::Filter::LINEAR)
            .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
            .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
            .max_lod(vk::LOD_CLAMP_NONE);
        pass.sampler = unsafe { device.create_sampler(&info, None)? };

        let binding = |b: u32, ty, stages| {
            vk::DescriptorSetLayoutBinding::default()
                .binding(b)
                .descriptor_type(ty)
                .descriptor_count(1)
                .stage_flags(stages)
        };
        let (vertex, fragment) = (vk::ShaderStageFlags::VERTEX, vk::ShaderStageFlags::FRAGMENT);
        let frame_bindings = [
            binding(0, vk::DescriptorType::STORAGE_BUFFER, vertex | fragment),
            binding(1, vk::DescriptorType::STORAGE_BUFFER, vertex),
            binding(2, vk::DescriptorType::SAMPLED_IMAGE, fragment),
            binding(3, vk::DescriptorType::SAMPLER, fragment),
            // The ribbons' constants and their repeating sampler.
            binding(4, vk::DescriptorType::STORAGE_BUFFER, vertex | fragment),
            binding(5, vk::DescriptorType::SAMPLER, fragment),
        ];
        let texture_bindings = [binding(0, vk::DescriptorType::SAMPLED_IMAGE, fragment)];
        let frames = FRAMES_IN_FLIGHT as u32;
        let size = |ty, count: u32| vk::DescriptorPoolSize::default().ty(ty).descriptor_count(count);
        let sizes = [
            size(vk::DescriptorType::STORAGE_BUFFER, 3 * frames),
            size(vk::DescriptorType::SAMPLED_IMAGE, frames + MAX_TEXTURES + 1),
            size(vk::DescriptorType::SAMPLER, 2 * frames),
        ];
        let push = [vk::PushConstantRange::default()
            .stage_flags(vertex | fragment)
            .size(std::mem::size_of::<GpuPush>() as u32)];
        unsafe {
            pass.frame_layout = device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&frame_bindings),
                None,
            )?;
            pass.texture_layout = device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&texture_bindings),
                None,
            )?;
            let layouts = [pass.frame_layout, pass.texture_layout, pass.texture_layout, pass.texture_layout];
            pass.layout = device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&layouts).push_constant_ranges(&push),
                None,
            )?;
            pass.pool = device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET)
                    .max_sets(frames + MAX_TEXTURES + 1)
                    .pool_sizes(&sizes),
                None,
            )?;
            let layouts = [pass.frame_layout; FRAMES_IN_FLIGHT];
            pass.sets = device.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default().descriptor_pool(pass.pool).set_layouts(&layouts),
            )?;
        }
        let ribbons = RibbonPass::new(scene, depth_format, pass.frame_layout, pass.texture_layout, push[0])?;
        let sampler = |set, binding, sampler| {
            let info = [vk::DescriptorImageInfo::default().sampler(sampler)];
            let write = vk::WriteDescriptorSet::default()
                .dst_set(set)
                .dst_binding(binding)
                .descriptor_type(vk::DescriptorType::SAMPLER)
                .image_info(&info);
            unsafe { device.update_descriptor_sets(&[write], &[]) };
        };
        for (slot, &set) in pass.sets.iter().enumerate() {
            let params = upload_buffer(
                device, &scene.allocator, &vec![0; PARAMS_SIZE], vk::BufferUsageFlags::STORAGE_BUFFER,
                "particle params",
            )?;
            let particles = upload_buffer(
                device, &scene.allocator, &vec![0; PARTICLES_SIZE], vk::BufferUsageFlags::STORAGE_BUFFER, "particles",
            )?;
            for (b, buffer) in [(0, params.buffer), (1, particles.buffer), (4, ribbons.params(slot))] {
                let info = [vk::DescriptorBufferInfo::default().buffer(buffer).range(vk::WHOLE_SIZE)];
                let write = vk::WriteDescriptorSet::default()
                    .dst_set(set)
                    .dst_binding(b)
                    .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                    .buffer_info(&info);
                unsafe { device.update_descriptor_sets(&[write], &[]) };
            }
            pass.params.push(params);
            pass.particles.push(particles);
            sampler(set, 3, pass.sampler);
            sampler(set, 5, ribbons.sampler);
        }
        pass.ribbons = Some(ribbons);
        let white = GpuImage::upload_rgba(
            device, &scene.allocator, scene.queue, scene.command_pool, 1, 1, &[255; 4], "particle white",
        )?;
        pass.white = Some(pass.texture_set(white)?);

        let module = particle_shader(device)?;
        let mut result = Ok(());
        for blend in 0..4 {
            match particle_pipeline(device, pass.layout, module, depth_format, blend) {
                Ok(p) => pass.pipelines.push(p),
                Err(e) => {
                    result = Err(e);
                    break;
                }
            }
        }
        unsafe { device.destroy_shader_module(module, None) };
        result?;
        Ok(pass)
    }

    /// A set (set 1) for `image`; the image is freed on failure.
    fn texture_set(&mut self, image: GpuImage) -> Result<PassTexture> {
        let layouts = [self.texture_layout];
        let info = vk::DescriptorSetAllocateInfo::default().descriptor_pool(self.pool).set_layouts(&layouts);
        let set = match self.retiring.spare.pop() {
            Some(set) => Ok(vec![set]),
            None => unsafe { self.device.allocate_descriptor_sets(&info) },
        };
        match set {
            Ok(sets) => {
                write_image(&self.device, sets[0], 0, image.view, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
                Ok(PassTexture { image, set: sets[0] })
            }
            Err(e) => {
                destroy_image(&self.device, &self.allocator, Some(image));
                Err(anyhow!("particle texture set: {e}"))
            }
        }
    }

    /// Let go of the textures that none of the effects drawn has had for `keep` seconds at `now`.
    pub(super) fn let_go(&mut self, draws: &[FxDraw], now: f32, keep: f32) {
        let used = draws.iter().flat_map(FxDraw::textures).map(|(key, _)| key.clone()).collect();
        let gone = self.textures_used.stale(self.textures.keys().cloned(), &used, now, keep);
        let gone = gone.iter().filter_map(|key| self.textures.remove(key)).map(|t| (t.image, t.set));
        let (images, sets) = gone.unzip();
        self.retiring.add(images, sets);
    }

    fn set_depth(&self, depth: vk::ImageView) {
        for &set in &self.sets {
            write_image(&self.device, set, 2, depth, DEPTH_READ);
        }
    }

    /// The set of `key`'s texture, or the white one's.
    fn texture(&self, key: Option<&str>) -> vk::DescriptorSet {
        let white = self.white.as_ref().map_or(vk::DescriptorSet::null(), |t| t.set);
        key.and_then(|k| self.textures.get(k)).map_or(white, |t| t.set)
    }
}

impl Drop for ParticlePass {
    fn drop(&mut self) {
        self.retiring.clear(&self.device, &self.allocator);
        for t in self.textures.drain().map(|(_, t)| t).chain(self.white.take()) {
            destroy_image(&self.device, &self.allocator, Some(t.image));
        }
        unsafe {
            for mut b in self.params.drain(..).chain(self.particles.drain(..)) {
                self.device.destroy_buffer(b.buffer, None);
                if let Some(a) = b.allocation.take() {
                    let _ = self.allocator.lock().unwrap().free(a);
                }
            }
            for &p in &self.pipelines {
                self.device.destroy_pipeline(p, None);
            }
            self.device.destroy_sampler(self.sampler, None);
            self.device.destroy_descriptor_pool(self.pool, None);
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_descriptor_set_layout(self.frame_layout, None);
            self.device.destroy_descriptor_set_layout(self.texture_layout, None);
        }
    }
}

impl Scene {
    /// Set up the particles' pass over the scene's depth (`depth`, in `depth_format`), or point it at a new depth. The
    /// GPU must be idle. Without its pipelines the world is drawn with no particles.
    pub fn resize_particles(&mut self, depth: vk::ImageView, depth_format: vk::Format) {
        let pass = match self.particle_pass.take() {
            Some(pass) => Ok(pass),
            None => ParticlePass::new(self, depth_format),
        };
        match pass {
            Ok(pass) => {
                pass.set_depth(depth);
                self.particle_pass = Some(pass);
            }
            Err(e) => log::warn!("particles unavailable: {e:#}"),
        }
    }

    /// The particles and ribbons to draw this frame. Textures seen for the first time are uploaded here.
    pub fn set_particles(&mut self, draws: Vec<FxDraw>) {
        if let Some(pass) = self.particle_pass.as_mut() {
            for (key, tex) in draws.iter().flat_map(FxDraw::textures) {
                let sets = pass.textures.len() + pass.retiring.sets();
                if pass.textures.contains_key(key) || sets >= MAX_TEXTURES as usize {
                    continue;
                }
                let image = GpuImage::upload(&self.device, &self.allocator, self.queue, self.command_pool, tex, key);
                match image.and_then(|image| pass.texture_set(image)) {
                    Ok(t) => {
                        pass.textures.insert(key.clone(), t);
                    }
                    Err(e) => crate::gpu_memory::log_failure("particles: texture", key, &e),
                }
            }
        }
        self.particle_draws = draws;
    }

    /// Whether this frame has particles or ribbons to draw after the scene.
    pub fn has_particles(&self) -> bool {
        !self.particle_draws.is_empty() && self.particle_pass.is_some()
    }

    /// Draw the particles and ribbons over `target` (a colour attachment, left so), outside any rendering pass.
    /// `depth_image` / `depth_view` is the scene's depth, a depth attachment before and after.
    pub fn draw_particles(
        &self,
        cb: vk::CommandBuffer,
        extent: vk::Extent2D,
        frame: &Frame,
        target: vk::ImageView,
        depth: (vk::Image, vk::ImageView),
    ) {
        let Some(pass) = &self.particle_pass else { return };
        let device = &self.device;
        let aspect = extent.width.max(1) as f32 / extent.height.max(1) as f32;
        let camera = &frame.camera;
        let view = Mat4::look_at_rh(Vec3::ZERO, camera.forward, camera.up);
        let params = GpuParams {
            view,
            projection: Mat4::perspective_rh(camera.fov_for_aspect(aspect), aspect, frame.near, frame.far),
            eye: camera.eye.extend(1.0).to_array(),
            depth: [frame.near, frame.far, 0.0, 0.0],
            light: gpu_light(self.world.as_ref().map(|w| &w.light)),
            fog: frame.fog,
        };

        // Each emitter's place in the particle buffer; alpha-blended ones sorted back to front (rec+0x1C == 0). The
        // ribbons are laid for this camera.
        let mut emitters = Vec::new();
        let mut particles: Vec<Particle> = Vec::new();
        let mut ribbons = RibbonBatch::default();
        let mut ranges = Vec::new();
        for fx in &self.particle_draws {
            let draw = match fx {
                FxDraw::Particles(draw) => draw,
                FxDraw::Ribbon(draw) => {
                    ranges.extend(ribbons.add(draw, camera.eye, camera.forward).map(|r| (Range::Ribbon(r), fx)));
                    continue;
                }
            };
            let room = MAX_PARTICLES - particles.len();
            if room == 0 || emitters.len() >= MAX_EMITTERS {
                continue;
            }
            let first = particles.len();
            let mut these: Vec<Particle> = draw.particles.iter().take(room).copied().collect();
            if draw.look.blend == 0 {
                let depth_of = |p: &Particle| (Vec3::from(p.position) - camera.eye).dot(camera.forward);
                these.sort_by(|a, b| depth_of(b).total_cmp(&depth_of(a)));
            }
            particles.extend(these);
            let count = (particles.len() - first) as u32;
            ranges.push((Range::Particles { emitter: emitters.len() as u32, first: first as u32, count }, fx));
            emitters.push(GpuEmitter::new(draw));
        }
        pass.write(self.slot, &params, &emitters, &particles);
        let Some(ribbon_pass) = &pass.ribbons else { return };
        ribbon_pass.write(self.slot, &ribbons);

        let range = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::DEPTH,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        };
        let depth_tests = vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS;
        let depth_write = vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE;
        let depth_read = vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_READ | vk::AccessFlags::SHADER_READ;
        let shading = vk::PipelineStageFlags::FRAGMENT_SHADER;
        texture_barrier(
            device, cb, depth.0, range, vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL, DEPTH_READ, depth_write, depth_read,
            depth_tests, depth_tests | shading,
        );
        self.wait_for_colour(cb);

        let colour = [vk::RenderingAttachmentInfo::default()
            .image_view(target)
            .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::STORE)];
        let depth_attachment = vk::RenderingAttachmentInfo::default()
            .image_view(depth.1)
            .image_layout(DEPTH_READ)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::NONE);
        let info = vk::RenderingInfo::default()
            .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent })
            .layer_count(1)
            .color_attachments(&colour)
            .depth_attachment(&depth_attachment);
        unsafe {
            device.cmd_begin_rendering(cb, &info);
            set_viewport(device, cb, extent);
            let bind = |layout, sets: &[vk::DescriptorSet], push: GpuPush| {
                device.cmd_bind_descriptor_sets(cb, vk::PipelineBindPoint::GRAPHICS, layout, 0, sets, &[]);
                device.cmd_push_constants(
                    cb, layout, vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT, 0,
                    bytemuck_cast(std::slice::from_ref(&push)),
                );
            };
            let frame_set = pass.sets[self.slot];
            let texture = |t: &Option<(String, _)>| pass.texture(t.as_ref().map(|(k, _)| k.as_str()));
            for (range, fx) in ranges {
                match (range, fx) {
                    (Range::Particles { emitter, first, count }, FxDraw::Particles(draw)) if count > 0 => {
                        let pipeline = pass.pipelines[draw.look.blend.min(3) as usize];
                        device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, pipeline);
                        let [t0, t4, blend] = draw.sets().map(texture);
                        let sets = [frame_set, t0, t4, blend];
                        bind(pass.layout, &sets, GpuPush { emitter, first });
                        device.cmd_draw(cb, 4, count, 0, 0);
                    }
                    (Range::Ribbon(range), FxDraw::Ribbon(draw)) => {
                        let [t0, t1, t2] = &draw.textures;
                        let sets = [frame_set, texture(t0), texture(t1), texture(t2)];
                        bind(ribbon_pass.layout, &sets, GpuPush { emitter: range.ribbon, first: 0 });
                        ribbon_pass.draw(cb, self.slot, draw.blend, range);
                    }
                    _ => {}
                }
            }
            device.cmd_end_rendering(cb);
        }
        texture_barrier(
            device, cb, depth.0, range, DEPTH_READ, vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL, vk::AccessFlags::empty(),
            // As an attachment again: no shader reads it at the depth tests.
            vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_READ | depth_write, depth_tests | shading, depth_tests,
        );
    }
}

impl ParticlePass {
    fn write(&self, slot: usize, params: &GpuParams, emitters: &[GpuEmitter], particles: &[Particle]) {
        let map =
            |b: &GpuBuffer| b.allocation.as_ref().and_then(Allocation::mapped_ptr).map(|p| p.as_ptr().cast::<u8>());
        let (Some(to), Some(to_particles)) = (map(&self.params[slot]), map(&self.particles[slot])) else { return };
        let params = bytemuck_cast(std::slice::from_ref(params));
        let emitters = bytemuck_cast(&emitters[..emitters.len().min(MAX_EMITTERS)]);
        let particles = bytemuck_cast(&particles[..particles.len().min(MAX_PARTICLES)]);
        // SAFETY: the buffers hold PARAMS_SIZE and PARTICLES_SIZE bytes, and the GPU is done with this slot's (its
        // fence was waited on).
        unsafe {
            std::ptr::copy_nonoverlapping(params.as_ptr(), to, params.len());
            std::ptr::copy_nonoverlapping(emitters.as_ptr(), to.add(params.len()), emitters.len());
            std::ptr::copy_nonoverlapping(particles.as_ptr(), to_particles, particles.len());
        }
    }
}

pub(super) fn write_image(
    device: &ash::Device,
    set: vk::DescriptorSet,
    binding: u32,
    view: vk::ImageView,
    layout: vk::ImageLayout,
) {
    let info = [vk::DescriptorImageInfo::default().image_view(view).image_layout(layout)];
    let write = vk::WriteDescriptorSet::default()
        .dst_set(set)
        .dst_binding(binding)
        .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
        .image_info(&info);
    unsafe { device.update_descriptor_sets(&[write], &[]) };
}

fn particle_spirv() -> Result<Vec<u32>> {
    let module = naga::front::wgsl::parse_str(&particle_wgsl()).map_err(|e| anyhow!("particle WGSL parse: {e}"))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| anyhow!("particle WGSL validate: {e}"))?;
    naga::back::spv::write_vec(&module, &info, &naga::back::spv::Options::default(), None)
        .map_err(|e| anyhow!("particle SPIR-V emit: {e}"))
}

fn particle_shader(device: &ash::Device) -> Result<vk::ShaderModule> {
    let spv = particle_spirv()?;
    Ok(unsafe { device.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&spv), None)? })
}

/// The colour blend of `rec+0x1C`, read from what `ParticlePS` writes for each (§9.3): 0 alpha, 1 multiply (the
/// shader writes `1 + a × (c − 1)`), 2 additive (`src × alpha + dst`), 3 2× multiply (`0.5 + a × (c − 0.5)`). The
/// target's alpha is kept.
pub(super) fn blend_state(blend: u32) -> vk::PipelineColorBlendAttachmentState {
    use vk::BlendFactor as F;
    let (src, dst) = match blend {
        0 => (F::SRC_ALPHA, F::ONE_MINUS_SRC_ALPHA),
        1 => (F::DST_COLOR, F::ZERO),
        2 => (F::SRC_ALPHA, F::ONE),
        _ => (F::DST_COLOR, F::SRC_COLOR),
    };
    vk::PipelineColorBlendAttachmentState::default()
        .blend_enable(true)
        .src_color_blend_factor(src)
        .dst_color_blend_factor(dst)
        .color_blend_op(vk::BlendOp::ADD)
        .src_alpha_blend_factor(F::ZERO)
        .dst_alpha_blend_factor(F::ONE)
        .alpha_blend_op(vk::BlendOp::ADD)
        .color_write_mask(vk::ColorComponentFlags::RGBA)
}

fn particle_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    module: vk::ShaderModule,
    depth_format: vk::Format,
    blend: u32,
) -> Result<vk::Pipeline> {
    let stage = |stage, name| vk::PipelineShaderStageCreateInfo::default().stage(stage).module(module).name(name);
    let stages = [stage(vk::ShaderStageFlags::VERTEX, c"vs_main"), stage(vk::ShaderStageFlags::FRAGMENT, c"fs_main")];
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default();
    let topology = vk::PrimitiveTopology::TRIANGLE_STRIP;
    fx_pipeline(device, layout, &stages, &vertex_input, topology, depth_format, blend)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_compiles_to_the_structs_we_write() {
        particle_spirv().unwrap();
        let module = naga::front::wgsl::parse_str(&particle_wgsl()).unwrap();
        let mut layouter = naga::proc::Layouter::default();
        layouter.update(module.to_ctx()).unwrap();
        let size = |name: &str| {
            let (handle, _) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some(name)).unwrap();
            layouter[handle].size as usize
        };
        assert_eq!(size("Sample"), std::mem::size_of::<GpuSample>());
        assert_eq!(size("Variation"), std::mem::size_of::<GpuVariation>());
        assert_eq!(size("Emitter"), std::mem::size_of::<GpuEmitter>());
        assert_eq!(size("Push"), std::mem::size_of::<GpuPush>());
        // Fields of one size may change places without changing the struct's.
        let offset = |name: &str, member: &str| {
            let (_, t) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some(name)).unwrap();
            let naga::TypeInner::Struct { members, .. } = &t.inner else { panic!("{name} is no struct") };
            members.iter().find(|m| m.name.as_deref() == Some(member)).unwrap().offset as usize
        };
        assert_eq!(offset("Emitter", "acceleration"), std::mem::offset_of!(GpuEmitter, acceleration));
        assert_eq!(offset("Emitter", "light"), std::mem::offset_of!(GpuEmitter, light));
        assert_eq!(offset("Emitter", "specular"), std::mem::offset_of!(GpuEmitter, specular));
        assert_eq!(offset("Emitter", "axes"), std::mem::offset_of!(GpuEmitter, axes));
        assert_eq!(offset("Emitter", "blend"), std::mem::offset_of!(GpuEmitter, blend));
        assert_eq!(offset("Emitter", "centre"), std::mem::offset_of!(GpuEmitter, target));
        assert_eq!(offset("Emitter", "fogged"), std::mem::offset_of!(GpuEmitter, fogged));
        assert_eq!(offset("Params", "light"), std::mem::offset_of!(GpuParams, light));
        assert_eq!(offset("Params", "fog"), std::mem::offset_of!(GpuParams, fog));
        // The emitters' runtime array counts as one.
        assert_eq!(size("Params"), std::mem::size_of::<GpuParams>() + std::mem::size_of::<GpuEmitter>());
    }
}
