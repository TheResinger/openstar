//! Draws the model effects' ribbons (`FUN_140323d50`, `spec/rules/particles.md` §11.6..§11.9) with `ribbon.wgsl`,
//! inside the particles' pass and in the order the effects come ([`FxDraw`]). The strips' vertices are laid here each
//! frame, for they face the camera; the depth, the textures and the blends are the particles'.
//!
//! The texture sampler repeats, where the client goes by the texture's own flags for each axis (header slot `0x1C0`,
//! `+0x04`: clamp, wrap, mirror or border; `spec/rules/spell-animation.md` §5.1), and the depth is tested whatever `rec+0x20`
//! says, as the particles' is.

use super::particle_pass::{blend_state, ParticleDraw};
use super::*;
use crate::post::SCENE_FORMAT;
use crate::ribbons::{Strip, Vertex};

/// The shader, its fog included.
fn ribbon_wgsl() -> String {
    fog::with_fog(include_str!("../ribbon.wgsl"), "params.fog")
}

/// Ribbons drawn at most in a frame, and vertices and indices across them; a ribbon past any of them is left out.
const MAX_RIBBONS: usize = 512;
const MAX_VERTICES: usize = 64 * 1024;
const MAX_INDICES: usize = 256 * 1024;

/// One effect to draw this frame.
#[derive(Debug, Clone)]
pub enum FxDraw {
    Particles(Box<ParticleDraw>),
    Ribbon(Box<RibbonDraw>),
}

impl FxDraw {
    /// The textures it uses, by path.
    pub(super) fn textures(&self) -> impl Iterator<Item = &(String, Arc<Levels>)> {
        let textures = match self {
            FxDraw::Particles(d) => [&d.texture, &d.normal_map, &d.blend_textures[0], &d.blend_textures[1]],
            FxDraw::Ribbon(d) => [&d.textures[0], &d.textures[1], &d.textures[2], &None],
        };
        textures.into_iter().flatten()
    }
}

/// One ribbon to draw this frame.
#[derive(Debug, Clone)]
pub struct RibbonDraw {
    pub strip: Strip,
    /// The blend mode (`rec+0x1C`).
    pub blend: u32,
    /// As [`ParticleDraw::tint`].
    pub tint: [f32; 4],
    /// The soft-edge distance, 0 for none.
    pub soft_distance: f32,
    /// `rec+0x14`: the fog goes over it.
    pub fogged: bool,
    /// Textures t0, t1 and t2, by their qualified path, decoded; white without one.
    pub textures: [Option<(String, Arc<Levels>)>; 3],
}

/// `ribbon.wgsl` `Ribbon`.
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuRibbon {
    row_u: [f32; 4],
    row_v: [f32; 4],
    sheet: [f32; 4],
    stretch: [f32; 4],
    range: [f32; 4],
    tint: [f32; 4],
}

impl GpuRibbon {
    fn new(draw: &RibbonDraw) -> GpuRibbon {
        let s = &draw.strip;
        let [[a, b, c], [d, e, f]] = s.texture_matrix;
        let [origin, scale] = s.stretch.unwrap_or_default();
        let stretched = if s.stretch.is_some() { 1.0 } else { 0.0 };
        GpuRibbon {
            row_u: [a, b, c, draw.soft_distance],
            row_v: [d, e, f, draw.blend.min(3) as f32],
            sheet: s.sheet,
            stretch: [origin, scale, stretched, f32::from(s.texture_blend)],
            range: [s.blend_range[0], s.blend_range[1], s.blend_sharpness, if draw.fogged { 1.0 } else { 0.0 }],
            tint: draw.tint,
        }
    }
}

/// The buffers one frame's ribbons are written to.
struct Buffers {
    ribbons: GpuBuffer,
    vertices: GpuBuffer,
    indices: GpuBuffer,
}

/// The ribbons' pipelines and buffers. The sets are the particles' ([`super::particle_pass::ParticlePass`]).
pub(super) struct RibbonPass {
    device: ash::Device,
    allocator: Arc<Mutex<Allocator>>,
    pub(super) layout: vk::PipelineLayout,
    pub(super) sampler: vk::Sampler,
    /// One per blend mode (`rec+0x1C`, 0..3).
    pipelines: Vec<vk::Pipeline>,
    /// Per frame in flight.
    buffers: Vec<Buffers>,
}

/// This frame's ribbons as laid, before they are written to the pass's buffers.
#[derive(Default)]
pub(super) struct RibbonBatch {
    ribbons: Vec<GpuRibbon>,
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

/// A laid ribbon's place in the batch.
#[derive(Clone, Copy)]
pub(super) struct RibbonRange {
    pub ribbon: u32,
    first: u32,
    count: u32,
}

impl RibbonBatch {
    /// Lay `draw` for a camera at `eye` looking `forward`. `None` when it no longer fits.
    pub fn add(&mut self, draw: &RibbonDraw, eye: Vec3, forward: Vec3) -> Option<RibbonRange> {
        let (vertices, indices) = draw.strip.size();
        if self.ribbons.len() >= MAX_RIBBONS
            || self.vertices.len() + vertices > MAX_VERTICES
            || self.indices.len() + indices > MAX_INDICES
        {
            return None;
        }
        let (ribbon, first) = (self.ribbons.len() as u32, self.indices.len() as u32);
        self.ribbons.push(GpuRibbon::new(draw));
        // Only the alpha blend needs an order.
        draw.strip.build(eye, (draw.blend == 0).then_some(forward), &mut self.vertices, &mut self.indices);
        Some(RibbonRange { ribbon, first, count: self.indices.len() as u32 - first })
    }
}

impl RibbonPass {
    /// `frame_layout` and `texture_layout` are the particles' sets: 0, and 1 for one texture.
    pub fn new(
        scene: &Scene,
        depth_format: vk::Format,
        frame_layout: vk::DescriptorSetLayout,
        texture_layout: vk::DescriptorSetLayout,
        push: vk::PushConstantRange,
    ) -> Result<RibbonPass> {
        let device = &scene.device;
        // What is made so far is freed by the drop should a later step fail.
        let mut pass = RibbonPass {
            device: device.clone(),
            allocator: scene.allocator.clone(),
            layout: vk::PipelineLayout::null(),
            sampler: vk::Sampler::null(),
            pipelines: Vec::new(),
            buffers: Vec::new(),
        };
        let info = vk::SamplerCreateInfo::default()
            .mag_filter(vk::Filter::LINEAR)
            .min_filter(vk::Filter::LINEAR)
            .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
            .address_mode_u(vk::SamplerAddressMode::REPEAT)
            .address_mode_v(vk::SamplerAddressMode::REPEAT)
            .address_mode_w(vk::SamplerAddressMode::REPEAT)
            .max_lod(vk::LOD_CLAMP_NONE);
        pass.sampler = unsafe { device.create_sampler(&info, None)? };
        let layouts = [frame_layout, texture_layout, texture_layout, texture_layout];
        let push = [push];
        let info = vk::PipelineLayoutCreateInfo::default().set_layouts(&layouts).push_constant_ranges(&push);
        pass.layout = unsafe { device.create_pipeline_layout(&info, None)? };
        let buffer = |size: usize, usage, name| {
            upload_buffer(device, &scene.allocator, &vec![0; size], usage, name)
        };
        for _ in 0..FRAMES_IN_FLIGHT {
            let storage = vk::BufferUsageFlags::STORAGE_BUFFER;
            let ribbons = buffer(MAX_RIBBONS * std::mem::size_of::<GpuRibbon>(), storage, "ribbon params")?;
            let vertex = vk::BufferUsageFlags::VERTEX_BUFFER;
            let vertices = buffer(MAX_VERTICES * std::mem::size_of::<Vertex>(), vertex, "ribbon vertices")?;
            let indices = buffer(MAX_INDICES * 4, vk::BufferUsageFlags::INDEX_BUFFER, "ribbon indices")?;
            pass.buffers.push(Buffers { ribbons, vertices, indices });
        }
        let code = ribbon_spirv()?;
        let info = vk::ShaderModuleCreateInfo::default().code(&code);
        let module = unsafe { device.create_shader_module(&info, None)? };
        let mut result = Ok(());
        for blend in 0..4 {
            match ribbon_pipeline(device, pass.layout, module, depth_format, blend) {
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

    /// The buffer of frame `slot`'s ribbons' constants.
    pub fn params(&self, slot: usize) -> vk::Buffer {
        self.buffers[slot].ribbons.buffer
    }

    /// Write `batch` to frame `slot`'s buffers.
    pub fn write(&self, slot: usize, batch: &RibbonBatch) {
        let to = &self.buffers[slot];
        let copy = |b: &GpuBuffer, bytes: &[u8]| {
            let Some(to) = b.allocation.as_ref().and_then(Allocation::mapped_ptr) else { return };
            // SAFETY: a batch stays within the buffers' sizes (RibbonBatch::add), and the GPU is done with this
            // slot's (its fence was waited on).
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), to.as_ptr().cast::<u8>(), bytes.len()) };
        };
        copy(&to.ribbons, bytemuck_cast(&batch.ribbons));
        copy(&to.vertices, bytemuck_cast(&batch.vertices));
        copy(&to.indices, bytemuck_cast(&batch.indices));
    }

    /// Draw one ribbon of frame `slot`, its sets bound and its index pushed.
    pub fn draw(&self, cb: vk::CommandBuffer, slot: usize, blend: u32, range: RibbonRange) {
        let (device, buffers) = (&self.device, &self.buffers[slot]);
        unsafe {
            device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.pipelines[blend.min(3) as usize]);
            device.cmd_bind_vertex_buffers(cb, 0, &[buffers.vertices.buffer], &[0]);
            device.cmd_bind_index_buffer(cb, buffers.indices.buffer, 0, vk::IndexType::UINT32);
            device.cmd_draw_indexed(cb, range.count, 1, range.first, 0, 0);
        }
    }
}

impl Drop for RibbonPass {
    fn drop(&mut self) {
        unsafe {
            for b in self.buffers.drain(..) {
                for mut b in [b.ribbons, b.vertices, b.indices] {
                    self.device.destroy_buffer(b.buffer, None);
                    if let Some(a) = b.allocation.take() {
                        let _ = self.allocator.lock().unwrap().free(a);
                    }
                }
            }
            for &p in &self.pipelines {
                self.device.destroy_pipeline(p, None);
            }
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_sampler(self.sampler, None);
        }
    }
}

fn ribbon_spirv() -> Result<Vec<u32>> {
    let module = naga::front::wgsl::parse_str(&ribbon_wgsl()).map_err(|e| anyhow!("ribbon WGSL parse: {e}"))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| anyhow!("ribbon WGSL validate: {e}"))?;
    naga::back::spv::write_vec(&module, &info, &naga::back::spv::Options::default(), None)
        .map_err(|e| anyhow!("ribbon SPIR-V emit: {e}"))
}

fn ribbon_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    module: vk::ShaderModule,
    depth_format: vk::Format,
    blend: u32,
) -> Result<vk::Pipeline> {
    let stage = |stage, name| vk::PipelineShaderStageCreateInfo::default().stage(stage).module(module).name(name);
    let stages = [stage(vk::ShaderStageFlags::VERTEX, c"vs_main"), stage(vk::ShaderStageFlags::FRAGMENT, c"fs_main")];
    let bindings = [vk::VertexInputBindingDescription::default().stride(std::mem::size_of::<Vertex>() as u32)];
    let attribute = |location, format, offset: usize| {
        vk::VertexInputAttributeDescription::default().location(location).format(format).offset(offset as u32)
    };
    let attributes = [
        attribute(0, vk::Format::R32G32B32_SFLOAT, std::mem::offset_of!(Vertex, position)),
        attribute(1, vk::Format::R8G8B8A8_UNORM, std::mem::offset_of!(Vertex, colour)),
        attribute(2, vk::Format::R32G32_SFLOAT, std::mem::offset_of!(Vertex, uv)),
        attribute(3, vk::Format::R32_SFLOAT, std::mem::offset_of!(Vertex, left)),
    ];
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&bindings)
        .vertex_attribute_descriptions(&attributes);
    fx_pipeline(device, layout, &stages, &vertex_input, vk::PrimitiveTopology::TRIANGLE_LIST, depth_format, blend)
}

/// A pipeline of the effects' pass: both faces, the depth tested and not written, blended by `blend`.
pub(super) fn fx_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    stages: &[vk::PipelineShaderStageCreateInfo],
    vertex_input: &vk::PipelineVertexInputStateCreateInfo,
    topology: vk::PrimitiveTopology,
    depth_format: vk::Format,
    blend: u32,
) -> Result<vk::Pipeline> {
    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default().topology(topology);
    let viewport_state = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
    let raster = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(vk::CullModeFlags::NONE)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .line_width(1.0);
    let multisample =
        vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(true)
        .depth_write_enable(false)
        .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL);
    let attachments = [blend_state(blend)];
    let blend_info = vk::PipelineColorBlendStateCreateInfo::default().attachments(&attachments);
    let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
    let formats = [SCENE_FORMAT];
    let mut rendering = vk::PipelineRenderingCreateInfo::default()
        .color_attachment_formats(&formats)
        .depth_attachment_format(depth_format);
    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(stages)
        .vertex_input_state(vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&raster)
        .multisample_state(&multisample)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&blend_info)
        .dynamic_state(&dynamic)
        .layout(layout)
        .push_next(&mut rendering);
    let pipelines = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None) };
    Ok(pipelines.map_err(|(_, e)| anyhow!("create effect pipeline: {e}"))?[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_compiles_to_the_struct_and_the_vertex_we_write() {
        ribbon_spirv().unwrap();
        let module = naga::front::wgsl::parse_str(&ribbon_wgsl()).unwrap();
        let mut layouter = naga::proc::Layouter::default();
        layouter.update(module.to_ctx()).unwrap();
        let (handle, _) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Ribbon")).unwrap();
        assert_eq!(layouter[handle].size as usize, std::mem::size_of::<GpuRibbon>());
        assert_eq!(std::mem::size_of::<Vertex>(), 28);
        // The frame's constants are the particles' buffer: the fog is where theirs is.
        let fog_at = |module: &naga::Module| {
            let (_, params) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Params")).unwrap();
            let naga::TypeInner::Struct { members, .. } = &params.inner else { panic!("Params is a struct") };
            members.iter().find(|m| m.name.as_deref() == Some("fog")).unwrap().offset
        };
        let particles = fog::with_fog(include_str!("../particle.wgsl"), "params.fog");
        assert_eq!(fog_at(&module), fog_at(&naga::front::wgsl::parse_str(&particles).unwrap()));
    }
}
