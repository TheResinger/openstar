//! Draws a zone map's picture ([`MapPicture`]) for [`crate::ui_render`]: its own pipeline over the UI's vertices, with
//! the zone's art as the texture and the hexes and their colours in a storage buffer.

use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Result};
use ash::vk;
use gpu_allocator::vulkan::Allocator;
use openstar_lua::openstar_ui::zone_map::{HexColors, MapPicture, BASE_COLORS, MAP_SIZE, OVERLAY_DEFAULT};

use crate::scene::{upload_buffer, GpuBuffer, FRAMES_IN_FLIGHT};
use crate::ui_render::{build_pipeline, compile};

/// Descriptor sets the pool can hold: the maps shown at once in each frame in flight.
const MAX_MAPS: u32 = 16;

/// A picture's buffer, kept while the picture is drawn.
struct Uploaded {
    picture: Arc<MapPicture>,
    buffer: GpuBuffer,
    set: vk::DescriptorSet,
}

pub struct ZoneMapPass {
    set_layout: vk::DescriptorSetLayout,
    pub layout: vk::PipelineLayout,
    pub pipeline: vk::Pipeline,
    pool: vk::DescriptorPool,
    slots: [Vec<Uploaded>; FRAMES_IN_FLIGHT],
}

impl ZoneMapPass {
    /// `ui_set` is the UI's descriptor set layout (a texture and its sampler), `push` its push constants.
    pub fn new(
        device: &ash::Device,
        ui_set: vk::DescriptorSetLayout,
        push: vk::PushConstantRange,
        color_format: vk::Format,
    ) -> Result<Self> {
        let binding = [vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT)];
        let set_layout = unsafe {
            device.create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&binding), None)?
        };
        let (set_layouts, push) = ([ui_set, set_layout], [push]);
        let layout = unsafe {
            device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&set_layouts).push_constant_ranges(&push),
                None,
            )?
        };
        let module = compile(device, include_str!("ui_zone_map.wgsl"))?;
        let pipeline = build_pipeline(device, layout, module, color_format);
        unsafe { device.destroy_shader_module(module, None) };
        let sizes = [vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::STORAGE_BUFFER)
            .descriptor_count(MAX_MAPS)];
        let pool = unsafe {
            device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET)
                    .max_sets(MAX_MAPS)
                    .pool_sizes(&sizes),
                None,
            )?
        };
        Ok(Self { set_layout, layout, pipeline: pipeline?, pool, slots: Default::default() })
    }

    /// The descriptor set of `picture` in frame slot `slot`, uploading it when the slot does not have it yet. Call
    /// after the slot's fence wait.
    pub fn set(
        &mut self,
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        slot: usize,
        picture: &Arc<MapPicture>,
    ) -> Result<vk::DescriptorSet> {
        if let Some(u) = self.slots[slot].iter().find(|u| Arc::ptr_eq(&u.picture, picture)) {
            return Ok(u.set);
        }
        let words = picture_words(picture);
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_ne_bytes()).collect();
        let layouts = [self.set_layout];
        let info = vk::DescriptorSetAllocateInfo::default().descriptor_pool(self.pool).set_layouts(&layouts);
        let set = unsafe { device.allocate_descriptor_sets(&info)? }[0];
        let buffer = upload_buffer(device, allocator, &bytes, vk::BufferUsageFlags::STORAGE_BUFFER, "ui.zone_map")?;
        let whole = [vk::DescriptorBufferInfo::default().buffer(buffer.buffer).range(vk::WHOLE_SIZE)];
        let write = vk::WriteDescriptorSet::default()
            .dst_set(set)
            .dst_binding(0)
            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
            .buffer_info(&whole);
        unsafe { device.update_descriptor_sets(&[write], &[]) };
        self.slots[slot].push(Uploaded { picture: picture.clone(), buffer, set });
        Ok(set)
    }

    /// Free what slot `slot` no longer draws: `used` are the sets it does.
    pub fn trim(
        &mut self,
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        slot: usize,
        used: impl Fn(&Arc<MapPicture>) -> bool,
    ) {
        let (kept, gone) = std::mem::take(&mut self.slots[slot]).into_iter().partition(|u| used(&u.picture));
        self.slots[slot] = kept;
        for u in gone {
            self.free(device, allocator, u);
        }
    }

    fn free(&self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, mut u: Uploaded) {
        unsafe {
            let _ = device.free_descriptor_sets(self.pool, &[u.set]);
            device.destroy_buffer(u.buffer.buffer, None);
        }
        if let Some(a) = u.buffer.allocation.take() {
            let _ = allocator.lock().map_err(|e| anyhow!("{e}")).map(|mut l| l.free(a));
        }
    }

    pub fn destroy(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        for slot in 0..FRAMES_IN_FLIGHT {
            self.trim(device, allocator, slot, |_| false);
        }
        unsafe {
            device.destroy_descriptor_pool(self.pool, None);
            device.destroy_pipeline(self.pipeline, None);
            device.destroy_pipeline_layout(self.layout, None);
            device.destroy_descriptor_set_layout(self.set_layout, None);
        }
    }
}

/// The `Map` of ui_zone_map.wgsl.
fn picture_words(p: &MapPicture) -> Vec<u32> {
    let mut words: Vec<u32> = p.bounds.iter().map(|v| *v as u32).collect();
    // Type 0 is there whether or not a type is set, as what lies past the bounds takes its colours.
    let overlay: Vec<HexColors> = if p.overlay.is_empty() { vec![OVERLAY_DEFAULT] } else { p.overlay.clone() };
    let rows = overlay.iter().chain(&BASE_COLORS);
    words.extend([p.origin[0].to_bits(), p.origin[1].to_bits(), (p.scale * MAP_SIZE).to_bits(), rows.clone().count() as u32]);
    for c in rows.flat_map(|r| [r.fill, r.edge]) {
        words.extend([c.r, c.g, c.b, c.a].map(f32::to_bits));
    }
    words.extend(p.cells.iter().map(|&[state, over]| u32::from(state) | u32::from(over) << 8));
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_compiles_and_the_buffer_is_laid_out_for_it() {
        let module = naga::front::wgsl::parse_str(include_str!("ui_zone_map.wgsl")).unwrap();
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap();
        let words = picture_words(&MapPicture {
            art: "a.tex".into(),
            bounds: [-1, 2, 1, 3],
            scale: 0.5,
            origin: [-10.0, 20.0],
            cells: vec![[2, MapPicture::NO_OVERLAY], [1, 0]],
            overlay: Vec::new(),
        });
        assert_eq!(words[..4], [u32::MAX, 2, 1, 3]);
        assert_eq!(words[4..8], [(-10.0f32).to_bits(), 20.0f32.to_bits(), 1024.0f32.to_bits(), 4]);
        // Four rows of eight, then the cells.
        assert_eq!(words[8..12], [0, 0, 0, 1.0f32.to_bits()]);
        assert_eq!(words[8 + 32..], [0xff02, 1]);
    }
}
