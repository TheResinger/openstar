//! The sky environment cube the deferred light reflects (LightSunSkyPS t7).
//!
//! The client renders its sky into a cube map every frame (`FUN_1407cd580`):
//! for each of the six faces it draws the sky (`FUN_1407cbe00`) and
//! composites any baked sky-layer cubes over it (`CompositeEnvMapPS`). It then
//! builds each mip by downsampling the level above (`DownsampleEnvMapPS`,
//! `FUN_1407cd220`) and filtering it (`FilterEnvMapPS`, `FUN_1407cd3f0`). The
//! light pass binds that cube as t7 (`FUN_14025e8c0`), and falls back to
//! `Art\Dev\SkyReflection.dds` (renderer +0x718, a placeholder meadow and blue
//! sky) when there is none.
//!
//! Here the faces are drawn by [`crate::scene`] through its sky pipelines into
//! [`EnvMap::face_views`], and the mips come from linear blits.
//! Mip 0's alpha is the clouds' opacity, which shades what lies under them
//! (`spec/rules/clouds.md`).
//! **PROVISIONAL**: the client's filter kernel is not ported, and the
//! composited cubes (one a sky, its header's `+0x350` names it) are not drawn.

use anyhow::{anyhow, Result};
use ash::vk;
use glam::{Mat4, Vec3, Vec4};
use gpu_allocator::vulkan::{Allocation, AllocationCreateDesc, AllocationScheme, Allocator};
use gpu_allocator::MemoryLocation;
use std::sync::{Arc, Mutex};

/// Face edge in texels: `lod.envMapSize`'s default, of 128 to 512
/// (`FUN_1407c4c00`). The option is not applied.
pub const ENV_SIZE: u32 = 256;
/// Full mip chain down to 1×1.
pub const ENV_MIPS: u32 = ENV_SIZE.ilog2() + 1;

pub struct EnvMap {
    image: vk::Image,
    allocation: Option<Allocation>,
    /// The whole cube, every mip: what the shader samples.
    pub cube_view: vk::ImageView,
    /// Mip 0 of each face, as colour attachments.
    pub face_views: [vk::ImageView; 6],
    depth: vk::Image,
    depth_allocation: Option<Allocation>,
    pub depth_view: vk::ImageView,
    pub sampler: vk::Sampler,
}

/// World-to-view matrix of cube face `face` (Vulkan order +X, −X, +Y, −Y, +Z,
/// −Z), for a camera at the origin with a y-up projection whose image rows
/// run top to bottom. Each face's image right and up follow the cube-map
/// addressing table (Vulkan spec, "Cube Map Face Selection"): +X's right is
/// −Z and its up +Y, and so on. That basis is mirrored relative to a
/// right-handed camera, so the matrix has determinant −1 (sky draws are not
/// culled).
pub fn face_view(face: usize) -> Mat4 {
    let (forward, right, up) = match face {
        0 => (Vec3::X, Vec3::NEG_Z, Vec3::Y),
        1 => (Vec3::NEG_X, Vec3::Z, Vec3::Y),
        2 => (Vec3::Y, Vec3::X, Vec3::NEG_Z),
        3 => (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        4 => (Vec3::Z, Vec3::X, Vec3::Y),
        _ => (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
    };
    Mat4::from_cols(
        right.extend(0.0),
        up.extend(0.0),
        (-forward).extend(0.0),
        Vec4::W,
    )
    .transpose()
}

/// A face's forward and up axes (for billboards and the layered fades).
pub fn face_axes(face: usize) -> (Vec3, Vec3) {
    let rows = face_view(face).transpose();
    (-rows.z_axis.truncate(), rows.y_axis.truncate())
}

impl EnvMap {
    pub fn new(
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        color_format: vk::Format,
        depth_format: vk::Format,
    ) -> Result<EnvMap> {
        let extent = vk::Extent3D { width: ENV_SIZE, height: ENV_SIZE, depth: 1 };
        let image = unsafe {
            device.create_image(
                &vk::ImageCreateInfo::default()
                    .flags(vk::ImageCreateFlags::CUBE_COMPATIBLE)
                    .image_type(vk::ImageType::TYPE_2D)
                    .format(color_format)
                    .extent(extent)
                    .mip_levels(ENV_MIPS)
                    .array_layers(6)
                    .samples(vk::SampleCountFlags::TYPE_1)
                    .tiling(vk::ImageTiling::OPTIMAL)
                    .usage(
                        vk::ImageUsageFlags::COLOR_ATTACHMENT
                            | vk::ImageUsageFlags::SAMPLED
                            | vk::ImageUsageFlags::TRANSFER_SRC
                            | vk::ImageUsageFlags::TRANSFER_DST,
                    )
                    .initial_layout(vk::ImageLayout::UNDEFINED),
                None,
            )?
        };
        let allocation = bind(device, allocator, image, "scene.env_map")?;
        let depth = unsafe {
            device.create_image(
                &vk::ImageCreateInfo::default()
                    .image_type(vk::ImageType::TYPE_2D)
                    .format(depth_format)
                    .extent(extent)
                    .mip_levels(1)
                    .array_layers(1)
                    .samples(vk::SampleCountFlags::TYPE_1)
                    .tiling(vk::ImageTiling::OPTIMAL)
                    .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT)
                    .initial_layout(vk::ImageLayout::UNDEFINED),
                None,
            )?
        };
        let depth_allocation = bind(device, allocator, depth, "scene.env_depth")?;

        let view = |image, ty, format, aspect, levels, base_layer, layers| unsafe {
            device.create_image_view(
                &vk::ImageViewCreateInfo::default()
                    .image(image)
                    .view_type(ty)
                    .format(format)
                    .subresource_range(vk::ImageSubresourceRange {
                        aspect_mask: aspect,
                        base_mip_level: 0,
                        level_count: levels,
                        base_array_layer: base_layer,
                        layer_count: layers,
                    }),
                None,
            )
        };
        let colour = vk::ImageAspectFlags::COLOR;
        let cube_view = view(image, vk::ImageViewType::CUBE, color_format, colour, ENV_MIPS, 0, 6)?;
        let mut face_views = [vk::ImageView::null(); 6];
        for (f, v) in face_views.iter_mut().enumerate() {
            *v = view(image, vk::ImageViewType::TYPE_2D, color_format, colour, 1, f as u32, 1)?;
        }
        let depth_view = view(
            depth, vk::ImageViewType::TYPE_2D, depth_format, vk::ImageAspectFlags::DEPTH, 1, 0, 1,
        )?;
        let sampler = unsafe {
            device.create_sampler(
                &vk::SamplerCreateInfo::default()
                    .mag_filter(vk::Filter::LINEAR)
                    .min_filter(vk::Filter::LINEAR)
                    .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
                    .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .max_lod(vk::LOD_CLAMP_NONE),
                None,
            )?
        };
        Ok(EnvMap {
            image,
            allocation: Some(allocation),
            cube_view,
            face_views,
            depth,
            depth_allocation: Some(depth_allocation),
            depth_view,
            sampler,
        })
    }

    /// Before the face draws: every level becomes a colour attachment (the
    /// previous frame's contents are discarded) and the depth is cleared on load.
    pub fn begin(&self, device: &ash::Device, cb: vk::CommandBuffer) {
        barrier(
            device, cb, self.image, 0, ENV_MIPS,
            vk::ImageLayout::UNDEFINED, vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            vk::AccessFlags::SHADER_READ, vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
            vk::PipelineStageFlags::FRAGMENT_SHADER, vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
        );
        let depth_barrier = vk::ImageMemoryBarrier::default()
            .old_layout(vk::ImageLayout::UNDEFINED)
            .new_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(self.depth)
            .src_access_mask(vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE)
            .dst_access_mask(vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::DEPTH,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            });
        let stages = vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS;
        unsafe {
            device.cmd_pipeline_barrier(
                cb, stages, stages, vk::DependencyFlags::empty(), &[], &[], &[depth_barrier],
            );
        }
    }

    /// After the face draws: blit each mip from the one above (all six faces
    /// at once), then leave the whole cube readable by fragment shaders.
    pub fn finish(&self, device: &ash::Device, cb: vk::CommandBuffer) {
        barrier(
            device, cb, self.image, 0, 1,
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL, vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE, vk::AccessFlags::TRANSFER_READ,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT, vk::PipelineStageFlags::TRANSFER,
        );
        barrier(
            device, cb, self.image, 1, ENV_MIPS - 1,
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL, vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            vk::AccessFlags::empty(), vk::AccessFlags::TRANSFER_WRITE,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT, vk::PipelineStageFlags::TRANSFER,
        );
        let layers = |mip| vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: mip,
            base_array_layer: 0,
            layer_count: 6,
        };
        let corner = |mip: u32| {
            let s = (ENV_SIZE >> mip).max(1) as i32;
            [vk::Offset3D { x: 0, y: 0, z: 0 }, vk::Offset3D { x: s, y: s, z: 1 }]
        };
        for mip in 1..ENV_MIPS {
            let blit = vk::ImageBlit {
                src_subresource: layers(mip - 1),
                src_offsets: corner(mip - 1),
                dst_subresource: layers(mip),
                dst_offsets: corner(mip),
            };
            unsafe {
                device.cmd_blit_image(
                    cb,
                    self.image,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    self.image,
                    vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                    &[blit],
                    vk::Filter::LINEAR,
                );
            }
            barrier(
                device, cb, self.image, mip, 1,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL, vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                vk::AccessFlags::TRANSFER_WRITE, vk::AccessFlags::TRANSFER_READ,
                vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::TRANSFER,
            );
        }
        barrier(
            device, cb, self.image, 0, ENV_MIPS,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            vk::AccessFlags::TRANSFER_WRITE, vk::AccessFlags::SHADER_READ,
            vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::FRAGMENT_SHADER,
        );
    }

    pub fn destroy(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        unsafe {
            device.destroy_sampler(self.sampler, None);
            device.destroy_image_view(self.cube_view, None);
            for v in self.face_views {
                device.destroy_image_view(v, None);
            }
            device.destroy_image_view(self.depth_view, None);
            device.destroy_image(self.image, None);
            device.destroy_image(self.depth, None);
        }
        let mut allocator = allocator.lock().unwrap();
        for a in [self.allocation.take(), self.depth_allocation.take()].into_iter().flatten() {
            let _ = allocator.free(a);
        }
    }
}

pub(crate) fn bind(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    image: vk::Image,
    name: &str,
) -> Result<Allocation> {
    let requirements = unsafe { device.get_image_memory_requirements(image) };
    let allocation = allocator
        .lock()
        .unwrap()
        .allocate(&AllocationCreateDesc {
            name,
            requirements,
            location: MemoryLocation::GpuOnly,
            linear: false,
            allocation_scheme: AllocationScheme::GpuAllocatorManaged,
        })
        .map_err(|e| anyhow!("allocate {name}: {e}"))?;
    unsafe { device.bind_image_memory(image, allocation.memory(), allocation.offset())? };
    Ok(allocation)
}

#[allow(clippy::too_many_arguments)]
fn barrier(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    base_mip: u32,
    mips: u32,
    old: vk::ImageLayout,
    new: vk::ImageLayout,
    src_access: vk::AccessFlags,
    dst_access: vk::AccessFlags,
    src_stage: vk::PipelineStageFlags,
    dst_stage: vk::PipelineStageFlags,
) {
    crate::scene::texture_barrier(
        device,
        cb,
        image,
        vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: base_mip,
            level_count: mips,
            base_array_layer: 0,
            layer_count: 6,
        },
        old,
        new,
        src_access,
        dst_access,
        src_stage,
        dst_stage,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each face's view maps its forward axis to −z (into the screen), its
    /// right to +x and its up to +y, per the cube addressing table: e.g. on +X
    /// the texel at s = 1 (right) looks along −Z.
    #[test]
    fn face_views_follow_cube_addressing() {
        for face in 0..6 {
            let v = face_view(face);
            let (forward, up) = face_axes(face);
            assert!((v.transform_vector3(forward) - Vec3::NEG_Z).length() < 1e-6);
            assert!((v.transform_vector3(up) - Vec3::Y).length() < 1e-6);
        }
        assert!((face_view(0).transform_vector3(Vec3::NEG_Z) - Vec3::X).length() < 1e-6);
        assert!((face_view(2).transform_vector3(Vec3::NEG_Z) - Vec3::Y).length() < 1e-6);
    }
}
