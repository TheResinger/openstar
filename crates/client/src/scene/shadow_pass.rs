//! Draws the sun's shadow map ([`crate::shadow`], `spec/rules/sun-shadows.md`): the depths of what casts, seen from the
//! light, before the scene, which reads them through set 3. As the client has it, one 16-bit map, no colour, a bias of 8
//! depth units and one slope, and a comparison sampler that blends four texels.

use super::*;
use crate::shadow::{submesh_casts, ShadowFit, ShadowSettings};

/// The client's format 0x15, a bias unit of which is 1/65536 (`DAT_140ae5228`).
const SHADOW_FORMAT: vk::Format = vk::Format::D16_UNORM;
/// The device's depth bias for the models and the terrain in the shadow pass (`FUN_1403283c0`, `FUN_140361a10`).
const DEPTH_BIAS: f32 = 8.0;
const SLOPE_BIAS: f32 = 1.0;
/// Set 3's bindings for the map and its sampler.
pub(super) const SHADOW_MAP_BINDING: u32 = 8;
pub(super) const SHADOW_SAMPLER_BINDING: u32 = 9;
const SHADOW_READ: vk::ImageLayout = vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL;

/// One range of a mesh drawn into the shadow map.
pub(super) struct ShadowDraw {
    first_index: u32,
    index_count: u32,
    vertex_offset: i32,
    two_sided: bool,
    /// What cuts holes in it, `None` for a solid one, which is drawn without a pixel shader.
    cutout: Option<Cutout>,
    /// Its own bounding sphere in the world, for a part of a mesh too large to draw whole (a terrain cell).
    sphere: Option<(Vec3, f32)>,
}

/// An alpha-tested range's material, as its [`DrawCall`] has it.
struct Cutout {
    descriptor_set: vk::DescriptorSet,
    material_set: vk::DescriptorSet,
    params: [f32; 4],
    uv_scale: f32,
    layered: bool,
}

/// The ranges of a model's mesh that cast: those of its submeshes the light's lists take, from the draws made for them.
/// A submesh the colour pass leaves out can cast, and has a draw of its own in `hidden`.
pub(super) fn model_casters(model: &Model, solid: &[DrawCall], blended: &[DrawCall], hidden: &[DrawCall]) -> Vec<ShadowDraw> {
    let draws = solid.iter().chain(blended).chain(hidden);
    let draws = draws.filter(|d| !matches!(d.skin, Some(DrawSkin::Glow(_))));
    draws
        .filter_map(|d| {
            let submesh = model.submeshes.get(d.submesh as usize)?;
            let material = submesh.material.and_then(|m| model.materials.get(m));
            if !submesh_casts(submesh.flags, material) {
                return None;
            }
            // The legacy path has its cutoff in the draw, 0 for one that does not test.
            let tests = material.is_some_and(|m| m.blend == 1) && (d.layered || d.params[0] > 0.0);
            Some(ShadowDraw {
                first_index: d.first_index,
                index_count: d.index_count,
                vertex_offset: d.vertex_offset,
                two_sided: d.two_sided,
                cutout: tests.then_some(Cutout {
                    descriptor_set: d.descriptor_set,
                    material_set: d.material_set,
                    params: d.params,
                    uv_scale: d.uv_scale,
                    layered: d.layered,
                }),
                sphere: None,
            })
        })
        .collect()
}

/// A tile's cells, which cast too (`FUN_140361a10`), each with its bounds.
pub(super) fn terrain_casters(terrain: &world::TerrainMesh) -> Vec<ShadowDraw> {
    let cells = terrain.cells.iter();
    cells
        .map(|cell| {
            let first = cell.first_index as usize;
            let indices = terrain.indices.get(first..first + cell.index_count as usize).unwrap_or_default();
            let (min, max) = indices
                .iter()
                .filter_map(|&i| terrain.vertices.get(i as usize))
                .map(|v| Vec3::from_array(v.position))
                .fold((Vec3::MAX, Vec3::MIN), |(min, max), p| (min.min(p), max.max(p)));
            ShadowDraw {
                first_index: cell.first_index,
                index_count: cell.index_count,
                vertex_offset: 0,
                two_sided: false,
                cutout: None,
                sphere: Some(((min + max) * 0.5, (max - min).length() * 0.5)),
            }
        })
        .collect()
}

/// A mesh to draw into the map: where it stands, how it is culled, and its unit's own pose.
pub(super) type Caster<'a> = (&'a Mesh, Mat4, vk::CullModeFlags, Option<SkinBinding>);

/// What the map is drawn from this frame.
pub(super) struct ShadowFrame<'a> {
    pub fit: ShadowFit,
    pub casters: Vec<Caster<'a>>,
}

/// The map, its sampler, and the pipelines that draw into it.
pub(super) struct ShadowPass {
    pub settings: ShadowSettings,
    map: GpuImage,
    map_size: u32,
    sampler: vk::Sampler,
    solid: vk::Pipeline,
    cutout: vk::Pipeline,
}

impl ShadowPass {
    pub(super) fn new(
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        layout: vk::PipelineLayout,
        vs: vk::ShaderModule,
        fs: vk::ShaderModule,
    ) -> Result<ShadowPass> {
        let settings = ShadowSettings::default();
        let map = create_map(device, allocator, settings.map_size)?;
        // `FUN_1402a7490`: format 0x15 compares with LESS_EQUAL, through MIN_MAG_LINEAR_MIP_POINT, clamped.
        let sampler = unsafe {
            device.create_sampler(
                &vk::SamplerCreateInfo::default()
                    .mag_filter(vk::Filter::LINEAR)
                    .min_filter(vk::Filter::LINEAR)
                    .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
                    .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .compare_enable(true)
                    .compare_op(vk::CompareOp::LESS_OR_EQUAL),
                None,
            )?
        };
        let pipeline = |fs| shadow_pipeline(device, layout, vs, fs);
        Ok(ShadowPass {
            settings, map, map_size: settings.map_size, sampler, solid: pipeline(None)?, cutout: pipeline(Some(fs))?,
        })
    }

    /// Point a set 3 at the map. It must not be in use by a frame in flight.
    pub(super) fn write_set(&self, device: &ash::Device, set: vk::DescriptorSet) {
        let map = [vk::DescriptorImageInfo::default().image_view(self.map.view).image_layout(SHADOW_READ)];
        let sampler = [vk::DescriptorImageInfo::default().sampler(self.sampler)];
        let write = |binding, ty| vk::WriteDescriptorSet::default().dst_set(set).dst_binding(binding).descriptor_type(ty);
        let writes = [
            write(SHADOW_MAP_BINDING, vk::DescriptorType::SAMPLED_IMAGE).image_info(&map),
            write(SHADOW_SAMPLER_BINDING, vk::DescriptorType::SAMPLER).image_info(&sampler),
        ];
        unsafe { device.update_descriptor_sets(&writes, &[]) };
    }

    pub(super) fn destroy(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        unsafe {
            device.destroy_pipeline(self.solid, None);
            device.destroy_pipeline(self.cutout, None);
            device.destroy_sampler(self.sampler, None);
        }
        let map = std::mem::replace(
            &mut self.map,
            GpuImage { image: vk::Image::null(), view: vk::ImageView::null(), allocation: None },
        );
        destroy_image(device, allocator, Some(map));
    }
}

impl Scene {
    /// Whether [`Scene::set_shadows`] would make another map, which takes an idle GPU.
    pub fn shadow_map_differs(&self, settings: ShadowSettings) -> bool {
        self.shadow_pass.map_size != settings.map_size
    }

    /// `draw.shadows` and `lod.shadowMapSize`. The GPU must be idle if [`Scene::shadow_map_differs`].
    pub fn set_shadows(&mut self, settings: ShadowSettings) -> Result<()> {
        self.shadow_pass.settings = settings;
        if let Some(world) = self.world.as_mut() {
            world.shadows = settings;
        }
        if !self.shadow_map_differs(settings) {
            return Ok(());
        }
        let map = create_map(&self.device, &self.allocator, settings.map_size)?;
        destroy_image(&self.device, &self.allocator, Some(std::mem::replace(&mut self.shadow_pass.map, map)));
        self.shadow_pass.map_size = settings.map_size;
        let sets = [Some(self.lighting.lock().unwrap().set), self.world.as_ref().map(|w| w.lighting_set()), self.previews.lighting_set()];
        for set in sets.into_iter().flatten() {
            self.shadow_pass.write_set(&self.device, set);
        }
        log::info!(target: "cvars", "shadow map of {} texels", settings.map_size);
        Ok(())
    }

    /// Draw `frame`'s shadow map, outside any rendering pass and before [`Scene::draw`] in the same command buffer.
    /// Without shadows the map is only brought to the layout the scene's set names.
    pub fn draw_shadows(&self, cb: vk::CommandBuffer, frame: &Frame) {
        let (device, pass) = (&self.device, &self.shadow_pass);
        let range = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::DEPTH,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        };
        let depth_stages = vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS;
        // The frame before may still be reading it.
        let reading = vk::PipelineStageFlags::FRAGMENT_SHADER;
        let Some(shadow) = &frame.shadow else {
            texture_barrier(
                device, cb, pass.map.image, range, vk::ImageLayout::UNDEFINED, SHADOW_READ, vk::AccessFlags::empty(),
                vk::AccessFlags::SHADER_READ, reading, reading,
            );
            return;
        };
        texture_barrier(
            device, cb, pass.map.image, range, vk::ImageLayout::UNDEFINED, vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL,
            vk::AccessFlags::empty(),
            vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_READ | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE,
            reading, depth_stages,
        );
        let extent = vk::Extent2D { width: pass.map_size, height: pass.map_size };
        let depth = vk::RenderingAttachmentInfo::default()
            .image_view(pass.map.view)
            .image_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .clear_value(vk::ClearValue { depth_stencil: vk::ClearDepthStencilValue { depth: 1.0, stencil: 0 } });
        let info = vk::RenderingInfo::default()
            .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent })
            .layer_count(1)
            .depth_attachment(&depth);
        let mut draws = 0usize;
        unsafe {
            device.cmd_begin_rendering(cb, &info);
            set_viewport(device, cb, extent);
            self.bind_lighting(cb, frame);
            for caster in &shadow.casters {
                draws += self.draw_caster(cb, caster, &shadow.fit);
            }
            device.cmd_end_rendering(cb);
        }
        // Every five seconds, as the scene's other counts.
        static LOGGED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let window = self.updated_ms as u64 / 5000;
        if crate::frame_profile::enabled() && LOGGED.swap(window, std::sync::atomic::Ordering::Relaxed) != window {
            log::info!(target: "perf", "shadow map: {} casters, {draws} draws", shadow.casters.len());
        }
        texture_barrier(
            device, cb, pass.map.image, range, vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL, SHADOW_READ,
            vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE, vk::AccessFlags::SHADER_READ, depth_stages, reading,
        );
    }

    /// Draw one mesh into the map; returns how many draws it took.
    unsafe fn draw_caster(&self, cb: vk::CommandBuffer, &(mesh, world, cull, skin): &Caster, fit: &ShadowFit) -> usize {
        let in_reach = |d: &&ShadowDraw| d.sphere.is_none_or(|(centre, radius)| fit.casts(centre, radius));
        let mut draws = mesh.shadow_draws.iter().filter(in_reach).peekable();
        if draws.peek().is_none() {
            return 0;
        }
        let device = &self.device;
        let mut push = PushConstants {
            mvp: (fit.view_proj * world).to_cols_array(),
            light_dir: [0.0; 4],
            tint: mesh.tint.to_array(),
            params: [0.0; 4],
            glow: [0.0; 4],
        };
        let bind = |set: u32, sets: vk::DescriptorSet, offsets: &[u32]| unsafe {
            device.cmd_bind_descriptor_sets(
                cb, vk::PipelineBindPoint::GRAPHICS, self.pipeline_layout, set, &[sets], offsets,
            );
        };
        let send = |push: &PushConstants| unsafe {
            let stages = vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT;
            device.cmd_push_constants(cb, self.pipeline_layout, stages, 0, push_bytes(push));
        };
        device.cmd_bind_vertex_buffers(cb, 0, &[mesh.vertex_buffer.buffer], &[0]);
        device.cmd_bind_index_buffer(cb, mesh.index_buffer.buffer, 0, vk::IndexType::UINT32);
        bind(
            1,
            skin.map_or(mesh.skin_set, |s| s.0),
            &[self.slot as u32 * skin.map_or(mesh.skin_stride, |s| s.1)],
        );
        send(&push);
        let (mut bound, mut count) = (None, 0);
        for d in draws {
            let pipeline = if d.cutout.is_some() { self.shadow_pass.cutout } else { self.shadow_pass.solid };
            if bound != Some(pipeline) {
                device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, pipeline);
                bound = Some(pipeline);
            }
            if let Some(c) = &d.cutout {
                push.params = c.params;
                push.glow[3] = if c.layered { 0.0 } else { c.uv_scale };
                send(&push);
                bind(0, c.descriptor_set, &[]);
                bind(2, c.material_set, &[if c.layered { self.slot as u32 * mesh.material_stride } else { 0 }]);
            }
            device.cmd_set_cull_mode(cb, if d.two_sided { vk::CullModeFlags::NONE } else { cull });
            device.cmd_draw_indexed(cb, d.index_count, 1, d.first_index, d.vertex_offset, 0);
            count += 1;
        }
        count
    }
}

fn create_map(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, size: u32) -> Result<GpuImage> {
    unsafe {
        let image = device.create_image(
            &vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(SHADOW_FORMAT)
                .extent(vk::Extent3D { width: size, height: size, depth: 1 })
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT | vk::ImageUsageFlags::SAMPLED)
                .initial_layout(vk::ImageLayout::UNDEFINED),
            None,
        )?;
        let allocation = env_map::bind(device, allocator, image, "scene.shadow_map")?;
        let view = device.create_image_view(
            &vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(SHADOW_FORMAT)
                .subresource_range(vk::ImageSubresourceRange {
                    aspect_mask: vk::ImageAspectFlags::DEPTH,
                    base_mip_level: 0,
                    level_count: 1,
                    base_array_layer: 0,
                    layer_count: 1,
                }),
            None,
        )?;
        Ok(GpuImage { image, view, allocation: Some(allocation) })
    }
}

/// A pipeline that writes depth alone, with `fs` (`scene.wgsl` `fs_shadow`) to cut holes or no pixel shader.
fn shadow_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    vs: vk::ShaderModule,
    fs: Option<vk::ShaderModule>,
) -> Result<vk::Pipeline> {
    let mut stages = vec![vk::PipelineShaderStageCreateInfo::default()
        .stage(vk::ShaderStageFlags::VERTEX)
        .module(vs)
        .name(c"vs_main")];
    if let Some(fs) = fs {
        stages.push(
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::FRAGMENT)
                .module(fs)
                .name(c"fs_shadow"),
        );
    }
    let (binding, attributes) = vertex_layout();
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&binding)
        .vertex_attribute_descriptions(&attributes);
    let input_assembly =
        vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
    let raster = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .depth_bias_enable(true)
        .depth_bias_constant_factor(DEPTH_BIAS)
        .depth_bias_slope_factor(SLOPE_BIAS)
        .line_width(1.0);
    let multisample =
        vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let depth = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(true)
        .depth_write_enable(true)
        .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL);
    let blend = vk::PipelineColorBlendStateCreateInfo::default();
    let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR, vk::DynamicState::CULL_MODE];
    let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
    let mut rendering = vk::PipelineRenderingCreateInfo::default().depth_attachment_format(SHADOW_FORMAT);
    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport)
        .rasterization_state(&raster)
        .multisample_state(&multisample)
        .depth_stencil_state(&depth)
        .color_blend_state(&blend)
        .dynamic_state(&dynamic)
        .layout(layout)
        .push_next(&mut rendering);
    let made = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None) };
    Ok(made.map_err(|(_, e)| anyhow!("create shadow pipeline: {e}"))?[0])
}
