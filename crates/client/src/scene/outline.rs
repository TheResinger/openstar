//! Draws the outline around the marked unit (`spec/rules/unit-highlight.md` §3.3), with `outline.wgsl`:
//!
//! 1. The marked models again, tested against the scene's depth, into a mask: 1 where they are seen, 0 elsewhere.
//! 2. `edgePS` over the frame: the mask's pixels that have something further away beside them, in the outline's
//!    colour.
//!
//! The client gets the mask from the stencil: the marked models set bit 0x40 as they are drawn, and a full-screen quad
//! under that test copies it out. Our depth has no stencil (`renderer.rs` picks a depth-only format), and giving it one
//! would bring a dynamic stencil state into every pipeline that draws over it, for one unit a frame. Drawing the unit
//! again finds the same pixels: the same vertices land on the same depth (`@invariant` in `scene.wgsl`), and the same
//! texels are left out (`fs_mask` shades as `fs_main` does).
//!
//! **PROVISIONAL**: it goes over the scene and its particles, before the bloom and the grade; where the client's pass
//! stands among those was not read. Nor were its blend modes: the shader's output is premultiplied, so it goes on as
//! such.

use super::particle_pass::write_image;
use super::telegraphs::{create_mask, telegraph_pipeline};
use super::*;
use crate::outline::OutlineDraw;
use crate::post::SCENE_FORMAT;

const OUTLINE_WGSL: &str = include_str!("../outline.wgsl");
pub(super) const MASK_FORMAT: vk::Format = vk::Format::R8_UNORM;
const DEPTH_BINDING: u32 = 0;
const MASK_BINDING: u32 = 1;
/// The depth is tested against while the mask is drawn, then read.
const DEPTH_READ: vk::ImageLayout = vk::ImageLayout::DEPTH_STENCIL_READ_ONLY_OPTIMAL;

/// `outline.wgsl` `Push`.
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuPush {
    colour: [f32; 4],
    planes: [f32; 4],
}

/// The pass's pipeline and mask.
pub(super) struct OutlinePass {
    device: ash::Device,
    allocator: Arc<Mutex<Allocator>>,
    set_layout: vk::DescriptorSetLayout,
    layout: vk::PipelineLayout,
    pool: vk::DescriptorPool,
    set: vk::DescriptorSet,
    pipeline: vk::Pipeline,
    mask: Option<GpuImage>,
}

impl OutlinePass {
    fn new(scene: &Scene) -> Result<OutlinePass> {
        let device = &scene.device;
        // What is made so far is freed by the drop should a later step fail.
        let mut pass = OutlinePass {
            device: device.clone(),
            allocator: scene.allocator.clone(),
            set_layout: vk::DescriptorSetLayout::null(),
            layout: vk::PipelineLayout::null(),
            pool: vk::DescriptorPool::null(),
            set: vk::DescriptorSet::null(),
            pipeline: vk::Pipeline::null(),
            mask: None,
        };
        let bindings = [DEPTH_BINDING, MASK_BINDING].map(|b| {
            vk::DescriptorSetLayoutBinding::default()
                .binding(b)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT)
        });
        let push = [vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::FRAGMENT)
            .size(std::mem::size_of::<GpuPush>() as u32)];
        let sizes = [vk::DescriptorPoolSize::default().ty(vk::DescriptorType::SAMPLED_IMAGE).descriptor_count(2)];
        unsafe {
            pass.set_layout = device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                None,
            )?;
            let layouts = [pass.set_layout];
            pass.layout = device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&layouts).push_constant_ranges(&push),
                None,
            )?;
            pass.pool = device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&sizes),
                None,
            )?;
            pass.set = device.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default().descriptor_pool(pass.pool).set_layouts(&layouts),
            )?[0];
        }
        let code = outline_spirv()?;
        let module = unsafe { device.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&code), None)? };
        let pipeline = telegraph_pipeline(
            device, pass.layout, module, (c"vs_screen", c"fs_edge"), SCENE_FORMAT, vk::CullModeFlags::NONE,
            // The target's alpha stays.
            vk::PipelineColorBlendAttachmentState::default()
                .src_color_blend_factor(vk::BlendFactor::ONE)
                .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
                .color_blend_op(vk::BlendOp::ADD)
                .src_alpha_blend_factor(vk::BlendFactor::ZERO)
                .dst_alpha_blend_factor(vk::BlendFactor::ONE)
                .alpha_blend_op(vk::BlendOp::ADD),
        );
        unsafe { device.destroy_shader_module(module, None) };
        pass.pipeline = pipeline?;
        Ok(pass)
    }

    /// A mask the size of the scene's target, read beside that target's depth. The GPU must be idle.
    fn resize(&mut self, extent: vk::Extent2D, depth: vk::ImageView) -> Result<()> {
        destroy_image(&self.device, &self.allocator, self.mask.take());
        let mask = create_mask(&self.device, &self.allocator, extent, MASK_FORMAT, "outline mask")?;
        write_image(&self.device, self.set, DEPTH_BINDING, depth, DEPTH_READ);
        write_image(&self.device, self.set, MASK_BINDING, mask.view, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
        self.mask = Some(mask);
        Ok(())
    }
}

impl Drop for OutlinePass {
    fn drop(&mut self) {
        destroy_image(&self.device, &self.allocator, self.mask.take());
        unsafe {
            self.device.destroy_pipeline(self.pipeline, None);
            self.device.destroy_descriptor_pool(self.pool, None);
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_descriptor_set_layout(self.set_layout, None);
        }
    }
}

impl Scene {
    /// Set up the outline over the scene's target (`extent`, its depth `depth`), or again for a new one. The GPU must be
    /// idle. Without its pipeline the world is drawn with no outline.
    pub fn resize_outline(&mut self, extent: vk::Extent2D, depth: vk::ImageView) {
        let pass = self.outline_pass.take().map_or_else(|| OutlinePass::new(self), Ok).and_then(|mut pass| {
            pass.resize(extent, depth)?;
            Ok(pass)
        });
        match pass {
            Ok(pass) => self.outline_pass = Some(pass),
            Err(e) => log::warn!("outline unavailable: {e:#}"),
        }
    }

    /// The outline to draw this frame. `player` is the unit the player's own figure stands for.
    pub fn set_outline(&mut self, outline: Option<OutlineDraw>, player: Option<u32>) {
        self.outline = outline.map(|o| (o, player));
    }

    /// Whether `frame` has a unit to outline after the scene.
    pub fn has_outline(&self, frame: &Frame) -> bool {
        self.outline.is_some() && !frame.marked.is_empty() && self.outline_pass.is_some()
    }

    /// Draw the outline over `target` (a colour attachment, left so), outside any rendering pass. `depth` is the scene's
    /// depth, a depth attachment before and after.
    pub fn draw_outline(
        &self,
        cb: vk::CommandBuffer,
        extent: vk::Extent2D,
        frame: &Frame,
        target: vk::ImageView,
        (depth_image, depth_view): (vk::Image, vk::ImageView),
    ) {
        let (Some(pass), Some((outline, _))) = (&self.outline_pass, &self.outline) else { return };
        let Some(mask) = &pass.mask else { return };
        let device = &self.device;
        let colour = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1,
        };
        let depth = vk::ImageSubresourceRange { aspect_mask: vk::ImageAspectFlags::DEPTH, ..colour };
        let as_target = vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL;
        let depth_tests = vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS;
        let (depth_reads, depth_writes) =
            (vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_READ, vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE);
        let shading = vk::PipelineStageFlags::FRAGMENT_SHADER;
        let output = vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT;
        let write = vk::AccessFlags::COLOR_ATTACHMENT_WRITE;

        texture_barrier(
            device, cb, depth_image, depth, vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL, DEPTH_READ, depth_writes,
            depth_reads | vk::AccessFlags::SHADER_READ, depth_tests, depth_tests | shading,
        );
        // Also after the last frame's read of the mask.
        texture_barrier(
            device, cb, mask.image, colour, vk::ImageLayout::UNDEFINED, as_target, vk::AccessFlags::empty(), write,
            shading, output,
        );
        let depth_attachment = vk::RenderingAttachmentInfo::default()
            .image_view(depth_view)
            .image_layout(DEPTH_READ)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::NONE);
        let pass_over = |view, load, depth: Option<&vk::RenderingAttachmentInfo>, draw: &dyn Fn()| {
            let attachment = [vk::RenderingAttachmentInfo::default()
                .image_view(view)
                .image_layout(as_target)
                .load_op(load)
                .store_op(vk::AttachmentStoreOp::STORE)];
            let mut info = vk::RenderingInfo::default()
                .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent })
                .layer_count(1)
                .color_attachments(&attachment);
            if let Some(depth) = depth {
                info = info.depth_attachment(depth);
            }
            unsafe {
                device.cmd_begin_rendering(cb, &info);
                set_viewport(device, cb, extent);
                draw();
                device.cmd_end_rendering(cb);
            }
        };
        pass_over(mask.view, vk::AttachmentLoadOp::CLEAR, Some(&depth_attachment), &|| {
            self.draw_mask(cb, extent, frame);
        });
        texture_barrier(
            device, cb, mask.image, colour, as_target, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL, write,
            vk::AccessFlags::SHADER_READ, output, shading,
        );
        self.wait_for_colour(cb);
        let push = GpuPush { colour: outline.colour.to_array(), planes: [frame.near, frame.far, 0.0, 0.0] };
        pass_over(target, vk::AttachmentLoadOp::LOAD, None, &|| unsafe {
            device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, pass.pipeline);
            device.cmd_bind_descriptor_sets(cb, vk::PipelineBindPoint::GRAPHICS, pass.layout, 0, &[pass.set], &[]);
            let push = bytemuck_cast(std::slice::from_ref(&push));
            device.cmd_push_constants(cb, pass.layout, vk::ShaderStageFlags::FRAGMENT, 0, push);
            device.cmd_draw(cb, 3, 1, 0, 0);
        });
        self.wait_for_colour(cb);
        texture_barrier(
            device, cb, depth_image, depth, DEPTH_READ, vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL,
            vk::AccessFlags::empty(), depth_reads | depth_writes, depth_tests | shading, depth_tests,
        );
    }

    /// The marked items (`Frame::marked`) as [`Scene::draw`] draws them, into the mask.
    fn draw_mask(&self, cb: vk::CommandBuffer, extent: vk::Extent2D, frame: &Frame) {
        let aspect = extent.width.max(1) as f32 / extent.height.max(1) as f32;
        let view_proj = view_projection(&frame.camera, aspect, frame.near, frame.far);
        unsafe {
            self.bind_lighting(cb, frame);
            let mut bound = Bound::default();
            for &item in &frame.marked {
                let (mesh, world, cull, skin) = frame.items[item];
                let (eye, forward) = in_model(&frame.camera, world);
                for blend in Blend::DRAW_ORDER {
                    self.draw_mesh(
                        cb, &mut bound, mesh, view_proj * world, Some((eye, forward)), LEGACY_LIGHT, false, cull,
                        blend, item as u32, skin, None, Pass::With(self.pipelines.mask),
                    );
                }
            }
        }
    }
}

fn outline_spirv() -> Result<Vec<u32>> {
    let module = naga::front::wgsl::parse_str(OUTLINE_WGSL).map_err(|e| anyhow!("outline WGSL parse: {e}"))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| anyhow!("outline WGSL validate: {e}"))?;
    naga::back::spv::write_vec(&module, &info, &naga::back::spv::Options::default(), None)
        .map_err(|e| anyhow!("outline SPIR-V emit: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_compiles_to_the_struct_we_push() {
        outline_spirv().unwrap();
        let module = naga::front::wgsl::parse_str(OUTLINE_WGSL).unwrap();
        let mut layouter = naga::proc::Layouter::default();
        layouter.update(module.to_ctx()).unwrap();
        let (push, _) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some("Push")).unwrap();
        assert_eq!(layouter[push].size as usize, std::mem::size_of::<GpuPush>());
    }

    #[test]
    fn the_scene_shader_draws_the_mask() {
        let module = naga::front::wgsl::parse_str(&scene_wgsl()).unwrap();
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap();
        assert!(module.entry_points.iter().any(|e| e.name == "fs_mask"));
    }
}
