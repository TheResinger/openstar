//! Draws the movies' pictures ([`crate::movies`]) for [`crate::ui_render`]: their planes as textures, copied in by the
//! frame that first shows each, and a pipeline over the UI's vertices that turns them into colour as the client's
//! shaders do.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Result};
use ash::vk;
use gpu_allocator::vulkan::{Allocation, AllocationCreateDesc, AllocationScheme, Allocator};
use gpu_allocator::MemoryLocation;
use openstar_lua::openstar_rules::movies::picture_rect;

use crate::movies::{Frame, MovieView};
use crate::scene::{texture_barrier, upload_buffer, GpuBuffer, FRAMES_IN_FLIGHT};
use crate::ui_render::{build_pipeline, color_range, compile};

/// The movies there may be at once, and those being let go of.
const MAX_MOVIES: u32 = 16;
/// Luma and the two chroma planes, in the order of the client's textures 0 to 2.
const PLANES: usize = 3;

struct Plane {
    image: vk::Image,
    view: vk::ImageView,
    allocation: Option<Allocation>,
    size: (u32, u32),
}

/// A movie's textures.
struct Uploaded {
    planes: Vec<Plane>,
    set: vk::DescriptorSet,
    /// The picture they have, once one was copied.
    index: Option<u64>,
    /// The picture this frame copies, and where it is until then.
    next: Option<(u64, GpuBuffer)>,
}

pub struct MoviePass {
    set_layout: vk::DescriptorSetLayout,
    pub layout: vk::PipelineLayout,
    pub pipeline: vk::Pipeline,
    pool: vk::DescriptorPool,
    /// By [`MovieView::serial`].
    movies: HashMap<u64, Uploaded>,
    /// What each frame slot copied from, and the movies gone since, freed when the slot comes round.
    staging: [Vec<GpuBuffer>; FRAMES_IN_FLIGHT],
    retired: [Vec<Uploaded>; FRAMES_IN_FLIGHT],
}

impl MoviePass {
    /// `ui_set` is the UI's descriptor set layout (here the overlay, the sampler and the mask), `push` its push
    /// constants.
    pub fn new(
        device: &ash::Device,
        ui_set: vk::DescriptorSetLayout,
        push: vk::PushConstantRange,
        color_format: vk::Format,
    ) -> Result<Self> {
        let bindings: Vec<_> = (0..PLANES as u32)
            .map(|i| {
                vk::DescriptorSetLayoutBinding::default()
                    .binding(i)
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::FRAGMENT)
            })
            .collect();
        let set_layout = unsafe {
            device.create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings), None)?
        };
        let (set_layouts, push) = ([ui_set, set_layout], [push]);
        let layout = unsafe {
            device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&set_layouts).push_constant_ranges(&push),
                None,
            )?
        };
        let module = compile(device, include_str!("ui_movie.wgsl"))?;
        let pipeline = build_pipeline(device, layout, module, color_format);
        unsafe { device.destroy_shader_module(module, None) };
        let sizes = [vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLED_IMAGE)
            .descriptor_count(MAX_MOVIES * PLANES as u32)];
        let pool = unsafe {
            device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET)
                    .max_sets(MAX_MOVIES)
                    .pool_sizes(&sizes),
                None,
            )?
        };
        Ok(Self {
            set_layout,
            layout,
            pipeline: pipeline?,
            pool,
            movies: HashMap::new(),
            staging: Default::default(),
            retired: Default::default(),
        })
    }

    /// Make ready for `movies`, the ones this frame of slot `slot` shows. Call after the slot's fence wait and before
    /// [`copy`](Self::copy).
    pub fn prepare(
        &mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, slot: usize, movies: &[MovieView],
    ) -> Result<()> {
        for buffer in std::mem::take(&mut self.staging[slot]) {
            free_buffer(device, allocator, buffer);
        }
        for movie in std::mem::take(&mut self.retired[slot]) {
            self.free(device, allocator, movie);
        }
        let gone: Vec<u64> = self.movies.keys().copied().filter(|s| movies.iter().all(|m| m.serial != *s)).collect();
        for serial in gone {
            self.retired[slot].extend(self.movies.remove(&serial));
        }
        for m in movies {
            if !self.movies.contains_key(&m.serial) {
                let movie = self.create(device, allocator, &m.frame)?;
                self.movies.insert(m.serial, movie);
            }
            let movie = self.movies.get_mut(&m.serial).expect("just put there");
            if movie.index != Some(m.index) {
                let p = &m.frame.planes;
                let bytes = [&p.y[..], &p.cr, &p.cb].concat();
                let buffer = upload_buffer(device, allocator, &bytes, vk::BufferUsageFlags::TRANSFER_SRC, "ui.movie")?;
                if let Some((_, unused)) = movie.next.replace((m.index, buffer)) {
                    free_buffer(device, allocator, unused);
                }
            }
        }
        Ok(())
    }

    /// The set of a movie's planes, once [`prepare`](Self::prepare) has them.
    pub fn set(&self, serial: u64) -> Option<vk::DescriptorSet> {
        self.movies.get(&serial).map(|m| m.set)
    }

    /// Record the copies of this frame's new pictures, outside of any rendering. The barriers also wait for the frame
    /// before, which may still be drawn with the last picture.
    pub fn copy(&mut self, device: &ash::Device, cb: vk::CommandBuffer, slot: usize) {
        for movie in self.movies.values_mut() {
            let Some((index, buffer)) = movie.next.take() else { continue };
            let mut offset = 0;
            for plane in &movie.planes {
                let (old, access, stage) = match movie.index {
                    None => (vk::ImageLayout::UNDEFINED, vk::AccessFlags::empty(), vk::PipelineStageFlags::TOP_OF_PIPE),
                    Some(_) => (
                        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                        vk::AccessFlags::SHADER_READ,
                        vk::PipelineStageFlags::FRAGMENT_SHADER,
                    ),
                };
                let copying = vk::ImageLayout::TRANSFER_DST_OPTIMAL;
                let transfer = vk::PipelineStageFlags::TRANSFER;
                texture_barrier(
                    device, cb, plane.image, color_range(), old, copying, access, vk::AccessFlags::TRANSFER_WRITE, stage,
                    transfer,
                );
                let region = vk::BufferImageCopy::default()
                    .buffer_offset(offset)
                    .image_subresource(vk::ImageSubresourceLayers {
                        aspect_mask: vk::ImageAspectFlags::COLOR,
                        mip_level: 0,
                        base_array_layer: 0,
                        layer_count: 1,
                    })
                    .image_extent(vk::Extent3D { width: plane.size.0, height: plane.size.1, depth: 1 });
                unsafe { device.cmd_copy_buffer_to_image(cb, buffer.buffer, plane.image, copying, &[region]) };
                offset += u64::from(plane.size.0) * u64::from(plane.size.1);
                texture_barrier(
                    device, cb, plane.image, color_range(), copying, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                    vk::AccessFlags::TRANSFER_WRITE, vk::AccessFlags::SHADER_READ, transfer,
                    vk::PipelineStageFlags::FRAGMENT_SHADER,
                );
            }
            movie.index = Some(index);
            self.staging[slot].push(buffer);
        }
    }

    fn create(&self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, frame: &Frame) -> Result<Uploaded> {
        let p = &frame.planes;
        let sizes = [(p.width, p.height), p.chroma_size(), p.chroma_size()];
        let planes = sizes.into_iter().map(|size| create_plane(device, allocator, size)).collect::<Result<Vec<_>>>()?;
        let layouts = [self.set_layout];
        let info = vk::DescriptorSetAllocateInfo::default().descriptor_pool(self.pool).set_layouts(&layouts);
        let set = unsafe { device.allocate_descriptor_sets(&info)? }[0];
        let images: Vec<_> = planes
            .iter()
            .map(|p| {
                [vk::DescriptorImageInfo::default()
                    .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                    .image_view(p.view)]
            })
            .collect();
        let write = |(i, image)| {
            vk::WriteDescriptorSet::default()
                .dst_set(set)
                .dst_binding(i as u32)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .image_info(image)
        };
        let writes: Vec<_> = images.iter().enumerate().map(|(i, image)| write((i, image))).collect();
        unsafe { device.update_descriptor_sets(&writes, &[]) };
        Ok(Uploaded { planes, set, index: None, next: None })
    }

    fn free(&self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, movie: Uploaded) {
        unsafe {
            let _ = device.free_descriptor_sets(self.pool, &[movie.set]);
        }
        for mut plane in movie.planes {
            unsafe {
                device.destroy_image_view(plane.view, None);
                device.destroy_image(plane.image, None);
            }
            free_allocation(allocator, plane.allocation.take());
        }
        if let Some((_, buffer)) = movie.next {
            free_buffer(device, allocator, buffer);
        }
    }

    pub fn destroy(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        for buffer in self.staging.iter_mut().flat_map(std::mem::take).collect::<Vec<_>>() {
            free_buffer(device, allocator, buffer);
        }
        let retired = self.retired.iter_mut().flat_map(std::mem::take);
        for movie in retired.chain(self.movies.drain().map(|(_, m)| m)).collect::<Vec<_>>() {
            self.free(device, allocator, movie);
        }
        unsafe {
            device.destroy_descriptor_pool(self.pool, None);
            device.destroy_pipeline(self.pipeline, None);
            device.destroy_pipeline_layout(self.layout, None);
            device.destroy_descriptor_set_layout(self.set_layout, None);
        }
    }
}

/// `Push::kind` and `Push::picture` of ui_movie.wgsl for a picture in a window of `size`; `None` for one with nothing
/// to show.
pub fn push(frame: &Frame, size: (f32, f32), keep_aspect: bool, overlay: bool, mask: bool) -> Option<(u32, [f32; 4])> {
    let picture = picture_rect((frame.planes.width, frame.planes.height), size, keep_aspect)?;
    Some((u32::from(overlay) | u32::from(mask) << 1 | u32::from(frame.full_range) << 2, picture))
}

fn create_plane(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, size: (u32, u32)) -> Result<Plane> {
    let info = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(vk::Format::R8_UNORM)
        .extent(vk::Extent3D { width: size.0, height: size.1, depth: 1 })
        .mip_levels(1)
        .array_layers(1)
        .samples(vk::SampleCountFlags::TYPE_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED)
        .initial_layout(vk::ImageLayout::UNDEFINED);
    let image = unsafe { device.create_image(&info, None)? };
    let allocation = allocator
        .lock()
        .map_err(|e| anyhow!("{e}"))?
        .allocate(&AllocationCreateDesc {
            name: "ui.movie",
            requirements: unsafe { device.get_image_memory_requirements(image) },
            location: MemoryLocation::GpuOnly,
            linear: false,
            allocation_scheme: AllocationScheme::GpuAllocatorManaged,
        })
        .map_err(|e| anyhow!("allocate a movie's plane: {e}"))?;
    unsafe { device.bind_image_memory(image, allocation.memory(), allocation.offset())? };
    let info = vk::ImageViewCreateInfo::default()
        .image(image)
        .view_type(vk::ImageViewType::TYPE_2D)
        .format(vk::Format::R8_UNORM)
        .subresource_range(color_range());
    let view = unsafe { device.create_image_view(&info, None)? };
    Ok(Plane { image, view, allocation: Some(allocation), size })
}

fn free_buffer(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, mut buffer: GpuBuffer) {
    unsafe { device.destroy_buffer(buffer.buffer, None) };
    free_allocation(allocator, buffer.allocation.take());
}

fn free_allocation(allocator: &Arc<Mutex<Allocator>>, allocation: Option<Allocation>) {
    if let (Some(a), Ok(mut allocator)) = (allocation, allocator.lock()) {
        let _ = allocator.free(a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_vfs::bink::Planes;

    #[test]
    fn the_shader_compiles() {
        let module = naga::front::wgsl::parse_str(include_str!("ui_movie.wgsl")).unwrap();
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap();
    }

    #[test]
    fn a_picture_says_what_there_is_to_it() {
        let planes = Planes { width: 200, height: 101, y: Vec::new(), cr: Vec::new(), cb: Vec::new(), alpha: None };
        let mut frame = Frame { planes, full_range: true };
        assert_eq!(push(&frame, (400.0, 300.0), true, false, false), Some((4, [0.0, 50.0, 400.0, 252.0])));
        assert_eq!(push(&frame, (400.0, 300.0), true, true, true).unwrap().0, 7);
        frame.full_range = false;
        assert_eq!(push(&frame, (400.0, 300.0), true, false, true).unwrap().0, 2);
        frame.planes.height = 1;
        assert_eq!(push(&frame, (400.0, 300.0), true, false, false), None);
    }
}
