//! Turns the frame drawn so far to grey, for what is then drawn over it: the screens under the error screen. The client
//! draws every screen into a texture of its own and puts them together with technique 2 of `Shaders\ScreenPS.sho`
//! (`FUN_140014070`); here the frame is copied and drawn back over itself.

use std::sync::{Arc, Mutex};

use anyhow::Result;
use ash::vk;
use gpu_allocator::vulkan::{Allocation, AllocationCreateDesc, AllocationScheme, Allocator};
use gpu_allocator::MemoryLocation;

use crate::scene::texture_barrier;
use crate::ui_render::{color_range, compile};

/// Made when a frame first needs it and dropped after the last that does, or with the swapchain: the GPU must be done
/// with it by then.
pub struct GreyUnder {
    device: ash::Device,
    allocator: Arc<Mutex<Allocator>>,
    extent: vk::Extent2D,
    image: vk::Image,
    view: vk::ImageView,
    allocation: Option<Allocation>,
    set_layout: vk::DescriptorSetLayout,
    pool: vk::DescriptorPool,
    set: vk::DescriptorSet,
    layout: vk::PipelineLayout,
    pipeline: vk::Pipeline,
}

impl GreyUnder {
    /// For frames of `extent` and `format`.
    pub fn new(
        device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, extent: vk::Extent2D, format: vk::Format,
    ) -> Result<GreyUnder> {
        // Filled in as it is made, so that dropping it after a failure frees what there is (null handles are ignored).
        let mut this = GreyUnder {
            device: device.clone(),
            allocator: Arc::clone(allocator),
            extent,
            image: vk::Image::null(),
            view: vk::ImageView::null(),
            allocation: None,
            set_layout: vk::DescriptorSetLayout::null(),
            pool: vk::DescriptorPool::null(),
            set: vk::DescriptorSet::null(),
            layout: vk::PipelineLayout::null(),
            pipeline: vk::Pipeline::null(),
        };
        unsafe {
            this.image = device.create_image(
                &vk::ImageCreateInfo::default()
                    .image_type(vk::ImageType::TYPE_2D)
                    .format(format)
                    .extent(extent.into())
                    .mip_levels(1)
                    .array_layers(1)
                    .samples(vk::SampleCountFlags::TYPE_1)
                    .tiling(vk::ImageTiling::OPTIMAL)
                    .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED)
                    .initial_layout(vk::ImageLayout::UNDEFINED),
                None,
            )?;
            let allocation = crate::gpu_memory::allocate_needed(allocator, &AllocationCreateDesc {
                name: "grey under",
                requirements: device.get_image_memory_requirements(this.image),
                location: MemoryLocation::GpuOnly,
                linear: false,
                allocation_scheme: AllocationScheme::GpuAllocatorManaged,
            })?;
            let (memory, offset) = (allocation.memory(), allocation.offset());
            this.allocation = Some(allocation);
            device.bind_image_memory(this.image, memory, offset)?;
            this.view = device.create_image_view(
                &vk::ImageViewCreateInfo::default()
                    .image(this.image)
                    .view_type(vk::ImageViewType::TYPE_2D)
                    .format(format)
                    .subresource_range(color_range()),
                None,
            )?;

            let binding = [vk::DescriptorSetLayoutBinding::default()
                .binding(0)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT)];
            this.set_layout = device
                .create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&binding), None)?;
            let size = [vk::DescriptorPoolSize::default().ty(vk::DescriptorType::SAMPLED_IMAGE).descriptor_count(1)];
            this.pool = device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default().max_sets(1).pool_sizes(&size),
                None,
            )?;
            let set_layouts = [this.set_layout];
            this.set = device.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default().descriptor_pool(this.pool).set_layouts(&set_layouts),
            )?[0];
            let image = [vk::DescriptorImageInfo::default()
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .image_view(this.view)];
            let write = vk::WriteDescriptorSet::default()
                .dst_set(this.set)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .image_info(&image);
            device.update_descriptor_sets(&[write], &[]);

            let push = [vk::PushConstantRange::default()
                .stage_flags(vk::ShaderStageFlags::FRAGMENT)
                .offset(0)
                .size(std::mem::size_of::<f32>() as u32)];
            this.layout = device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&set_layouts).push_constant_ranges(&push),
                None,
            )?;
            let module = compile(device, include_str!("grey_under.wgsl"))?;
            let pipeline = crate::post::build_pipeline(device, this.layout, module, module, c"fs_main", format);
            device.destroy_shader_module(module, None);
            this.pipeline = pipeline?;
        }
        Ok(this)
    }

    /// Copy `frame`, outside of any rendering. It is a colour attachment before and after.
    pub fn copy(&self, cb: vk::CommandBuffer, frame: vk::Image) {
        use vk::{AccessFlags as Access, ImageLayout as Layout, PipelineStageFlags as Stage};
        let d = &self.device;
        let barrier = |image, old, new, src, dst, from, to| {
            texture_barrier(d, cb, image, color_range(), old, new, src, dst, from, to);
        };
        barrier(
            frame, Layout::COLOR_ATTACHMENT_OPTIMAL, Layout::TRANSFER_SRC_OPTIMAL,
            Access::COLOR_ATTACHMENT_WRITE, Access::TRANSFER_READ, Stage::COLOR_ATTACHMENT_OUTPUT, Stage::TRANSFER,
        );
        // The frame before this one, on the same queue, may still read its own copy.
        barrier(
            self.image, Layout::UNDEFINED, Layout::TRANSFER_DST_OPTIMAL,
            Access::empty(), Access::TRANSFER_WRITE, Stage::FRAGMENT_SHADER, Stage::TRANSFER,
        );
        let layers = vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        };
        let region =
            vk::ImageCopy::default().src_subresource(layers).dst_subresource(layers).extent(self.extent.into());
        unsafe {
            d.cmd_copy_image(
                cb, frame, Layout::TRANSFER_SRC_OPTIMAL, self.image, Layout::TRANSFER_DST_OPTIMAL, &[region],
            );
        }
        barrier(
            self.image, Layout::TRANSFER_DST_OPTIMAL, Layout::SHADER_READ_ONLY_OPTIMAL,
            Access::TRANSFER_WRITE, Access::SHADER_READ, Stage::TRANSFER, Stage::FRAGMENT_SHADER,
        );
        barrier(
            frame, Layout::TRANSFER_SRC_OPTIMAL, Layout::COLOR_ATTACHMENT_OPTIMAL,
            Access::TRANSFER_READ, Access::COLOR_ATTACHMENT_READ | Access::COLOR_ATTACHMENT_WRITE,
            Stage::TRANSFER, Stage::COLOR_ATTACHMENT_OUTPUT,
        );
    }

    /// Draw the copy over the frame inside an active rendering of it, `fade` (0 to 1) of the way to grey.
    pub fn draw(&self, cb: vk::CommandBuffer, fade: f32) {
        let d = &self.device;
        let area = vk::Rect2D { offset: vk::Offset2D::default(), extent: self.extent };
        let viewport = vk::Viewport {
            x: 0.0,
            y: 0.0,
            width: self.extent.width as f32,
            height: self.extent.height as f32,
            min_depth: 0.0,
            max_depth: 1.0,
        };
        unsafe {
            d.cmd_set_viewport(cb, 0, &[viewport]);
            d.cmd_set_scissor(cb, 0, &[area]);
            d.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, self.pipeline);
            d.cmd_bind_descriptor_sets(cb, vk::PipelineBindPoint::GRAPHICS, self.layout, 0, &[self.set], &[]);
            d.cmd_push_constants(cb, self.layout, vk::ShaderStageFlags::FRAGMENT, 0, &fade.to_ne_bytes());
            d.cmd_draw(cb, 3, 1, 0, 0);
        }
    }
}

impl Drop for GreyUnder {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_pipeline(self.pipeline, None);
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device.destroy_descriptor_pool(self.pool, None);
            self.device.destroy_descriptor_set_layout(self.set_layout, None);
            self.device.destroy_image_view(self.view, None);
            self.device.destroy_image(self.image, None);
        }
        if let Some(a) = self.allocation.take() {
            let _ = self.allocator.lock().unwrap().free(a);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_shader_compiles() {
        let module = naga::front::wgsl::parse_str(include_str!("grey_under.wgsl")).unwrap();
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap();
    }
}
