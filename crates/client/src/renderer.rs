//! Minimal Vulkan 1.3 renderer (ash) for the login screen.
//!
//! The original WildStar client renders with DirectX; Openstar targets Vulkan.
//! This module stands up an instance/device/swapchain and renders the egui UI
//! each frame using `egui-ash-renderer` with Vulkan 1.3 dynamic rendering
//! (no explicit render-pass / framebuffer objects).
//!
//! It is deliberately a single-frame-in-flight design: correct and easy to read,
//! which is what the MVP needs. Pipelining can come later alongside the real
//! scene renderer.

use anyhow::{anyhow, Context, Result};
use ash::vk;
use egui_ash_renderer::{DynamicRendering, Options, Renderer};
use gpu_allocator::vulkan::{Allocator, AllocatorCreateDesc};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use std::ffi::CStr;
use std::sync::{Arc, Mutex};
use winit::window::Window;

pub struct GfxContext {
    _entry: ash::Entry,
    instance: ash::Instance,

    surface_loader: ash::khr::surface::Instance,
    surface: vk::SurfaceKHR,

    physical_device: vk::PhysicalDevice,
    device: ash::Device,
    queue: vk::Queue,

    swapchain_loader: ash::khr::swapchain::Device,
    swapchain: vk::SwapchainKHR,
    surface_format: vk::SurfaceFormatKHR,
    extent: vk::Extent2D,
    images: Vec<vk::Image>,
    image_views: Vec<vk::ImageView>,

    command_pool: vk::CommandPool,
    command_buffer: vk::CommandBuffer,

    image_available: vk::Semaphore,
    render_finished: vk::Semaphore,
    in_flight: vk::Fence,

    // Dropped (in this order) before the device in `Drop`:
    egui: Option<Renderer>,
    allocator: Option<Arc<Mutex<Allocator>>>,
}

impl GfxContext {
    pub fn new(window: &Window) -> Result<Self> {
        let entry = unsafe { ash::Entry::load().context("load Vulkan loader")? };

        // ---- Instance -------------------------------------------------
        let app_name = CStr::from_bytes_with_nul(b"Openstar\0").unwrap();
        let app_info = vk::ApplicationInfo::default()
            .application_name(app_name)
            .application_version(vk::make_api_version(0, 0, 1, 0))
            .engine_name(app_name)
            .engine_version(vk::make_api_version(0, 0, 1, 0))
            .api_version(vk::API_VERSION_1_3);

        let display_handle = window.display_handle()?.as_raw();
        let window_handle = window.window_handle()?.as_raw();
        let required_ext = ash_window::enumerate_required_extensions(display_handle)?.to_vec();

        let instance_info = vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            .enabled_extension_names(&required_ext);
        let instance =
            unsafe { entry.create_instance(&instance_info, None).context("create instance")? };

        // ---- Surface --------------------------------------------------
        let surface_loader = ash::khr::surface::Instance::new(&entry, &instance);
        let surface = unsafe {
            ash_window::create_surface(&entry, &instance, display_handle, window_handle, None)
                .context("create surface")?
        };

        // ---- Physical device + queue family ---------------------------
        let (physical_device, queue_family_index) =
            pick_physical_device(&instance, &surface_loader, surface)?;

        // ---- Logical device (enable dynamic rendering) ----------------
        let queue_priorities = [1.0f32];
        let queue_info = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(queue_family_index)
            .queue_priorities(&queue_priorities)];
        let device_ext = [ash::khr::swapchain::NAME.as_ptr()];

        let mut features13 =
            vk::PhysicalDeviceVulkan13Features::default().dynamic_rendering(true).synchronization2(false);
        let device_info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&queue_info)
            .enabled_extension_names(&device_ext)
            .push_next(&mut features13);
        let device = unsafe {
            instance.create_device(physical_device, &device_info, None).context("create device")?
        };
        let queue = unsafe { device.get_device_queue(queue_family_index, 0) };

        // ---- Swapchain ------------------------------------------------
        let swapchain_loader = ash::khr::swapchain::Device::new(&instance, &device);
        let (swapchain, surface_format, extent, images, image_views) = create_swapchain(
            &swapchain_loader,
            &device,
            &surface_loader,
            surface,
            physical_device,
            window,
            vk::SwapchainKHR::null(),
        )?;

        // ---- Commands + sync -----------------------------------------
        let command_pool = unsafe {
            device.create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(queue_family_index)
                    .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
                None,
            )?
        };
        let command_buffer = unsafe {
            device.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(command_pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            )?[0]
        };

        let sem_info = vk::SemaphoreCreateInfo::default();
        let image_available = unsafe { device.create_semaphore(&sem_info, None)? };
        let render_finished = unsafe { device.create_semaphore(&sem_info, None)? };
        let in_flight = unsafe {
            device.create_fence(
                &vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED),
                None,
            )?
        };

        // ---- Allocator + egui renderer -------------------------------
        let allocator = Allocator::new(&AllocatorCreateDesc {
            instance: instance.clone(),
            device: device.clone(),
            physical_device,
            debug_settings: Default::default(),
            buffer_device_address: false,
            allocation_sizes: Default::default(),
        })
        .map_err(|e| anyhow!("create gpu allocator: {e}"))?;
        let allocator = Arc::new(Mutex::new(allocator));

        let egui = Renderer::with_gpu_allocator(
            allocator.clone(),
            device.clone(),
            DynamicRendering { color_attachment_format: surface_format.format, depth_attachment_format: None },
            Options { in_flight_frames: 1, ..Default::default() },
        )
        .map_err(|e| anyhow!("create egui renderer: {e}"))?;

        Ok(GfxContext {
            _entry: entry,
            instance,
            surface_loader,
            surface,
            physical_device,
            device,
            queue,
            swapchain_loader,
            swapchain,
            surface_format,
            extent,
            images,
            image_views,
            command_pool,
            command_buffer,
            image_available,
            render_finished,
            in_flight,
            egui: Some(egui),
            allocator: Some(allocator),
        })
    }

    fn egui(&mut self) -> &mut Renderer {
        self.egui.as_mut().expect("egui renderer present until drop")
    }

    fn recreate_swapchain(&mut self, window: &Window) -> Result<()> {
        unsafe { self.device.device_wait_idle()? };
        self.destroy_swapchain();
        let (swapchain, surface_format, extent, images, image_views) = create_swapchain(
            &self.swapchain_loader,
            &self.device,
            &self.surface_loader,
            self.surface,
            self.physical_device,
            window,
            vk::SwapchainKHR::null(),
        )?;
        self.swapchain = swapchain;
        self.surface_format = surface_format;
        self.extent = extent;
        self.images = images;
        self.image_views = image_views;
        Ok(())
    }

    fn destroy_swapchain(&mut self) {
        unsafe {
            for &view in &self.image_views {
                self.device.destroy_image_view(view, None);
            }
            self.image_views.clear();
            if self.swapchain != vk::SwapchainKHR::null() {
                self.swapchain_loader.destroy_swapchain(self.swapchain, None);
                self.swapchain = vk::SwapchainKHR::null();
            }
        }
    }

    /// Render one frame of the egui output. Returns `Ok(())` even when the
    /// swapchain was recreated (the frame is simply skipped).
    pub fn render(
        &mut self,
        window: &Window,
        pixels_per_point: f32,
        primitives: &[egui::ClippedPrimitive],
        textures_delta: &egui::TexturesDelta,
    ) -> Result<()> {
        unsafe {
            self.device.wait_for_fences(&[self.in_flight], true, u64::MAX)?;

            // Upload/free egui textures (does its own internal submit).
            if !textures_delta.set.is_empty() {
                let queue = self.queue;
                let pool = self.command_pool;
                self.egui
                    .as_mut()
                    .unwrap()
                    .set_textures(queue, pool, textures_delta.set.as_slice())
                    .map_err(|e| anyhow!("egui set_textures: {e}"))?;
            }

            let acquire = self.swapchain_loader.acquire_next_image(
                self.swapchain,
                u64::MAX,
                self.image_available,
                vk::Fence::null(),
            );
            let image_index = match acquire {
                Ok((idx, _suboptimal)) => idx,
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                    self.recreate_swapchain(window)?;
                    return Ok(());
                }
                Err(e) => return Err(e.into()),
            };

            self.device.reset_fences(&[self.in_flight])?;

            let cb = self.command_buffer;
            self.device.reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())?;
            self.device.begin_command_buffer(
                cb,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;

            let image = self.images[image_index as usize];
            let view = self.image_views[image_index as usize];

            // UNDEFINED -> COLOR_ATTACHMENT_OPTIMAL
            image_barrier(
                &self.device,
                cb,
                image,
                vk::ImageLayout::UNDEFINED,
                vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
                vk::AccessFlags::empty(),
                vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            );

            let clear = vk::ClearValue {
                color: vk::ClearColorValue { float32: [0.04, 0.05, 0.08, 1.0] },
            };
            let color_attachment = vk::RenderingAttachmentInfo::default()
                .image_view(view)
                .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .clear_value(clear);
            let color_attachments = [color_attachment];
            let rendering_info = vk::RenderingInfo::default()
                .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent: self.extent })
                .layer_count(1)
                .color_attachments(&color_attachments);

            self.device.cmd_begin_rendering(cb, &rendering_info);
            let extent = self.extent;
            self.egui
                .as_mut()
                .unwrap()
                .cmd_draw(cb, extent, pixels_per_point, primitives)
                .map_err(|e| anyhow!("egui cmd_draw: {e}"))?;
            self.device.cmd_end_rendering(cb);

            // COLOR_ATTACHMENT_OPTIMAL -> PRESENT_SRC
            image_barrier(
                &self.device,
                cb,
                image,
                vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
                vk::ImageLayout::PRESENT_SRC_KHR,
                vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
                vk::AccessFlags::empty(),
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
                vk::PipelineStageFlags::BOTTOM_OF_PIPE,
            );

            self.device.end_command_buffer(cb)?;

            let wait_sems = [self.image_available];
            let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
            let signal_sems = [self.render_finished];
            let cbs = [cb];
            let submit = vk::SubmitInfo::default()
                .wait_semaphores(&wait_sems)
                .wait_dst_stage_mask(&wait_stages)
                .command_buffers(&cbs)
                .signal_semaphores(&signal_sems);
            self.device.queue_submit(self.queue, &[submit], self.in_flight)?;

            let swapchains = [self.swapchain];
            let indices = [image_index];
            let present = vk::PresentInfoKHR::default()
                .wait_semaphores(&signal_sems)
                .swapchains(&swapchains)
                .image_indices(&indices);
            match self.swapchain_loader.queue_present(self.queue, &present) {
                Ok(_) => {}
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) | Err(vk::Result::SUBOPTIMAL_KHR) => {
                    self.recreate_swapchain(window)?;
                }
                Err(e) => return Err(e.into()),
            }

            if !textures_delta.free.is_empty() {
                self.egui().free_textures(textures_delta.free.as_slice()).map_err(|e| anyhow!("egui free_textures: {e}"))?;
            }
        }
        Ok(())
    }
}

impl Drop for GfxContext {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            // Release GPU memory owners BEFORE destroying the device:
            // the egui renderer returns its allocations to the allocator,
            // then the allocator frees device memory.
            drop(self.egui.take());
            drop(self.allocator.take());
            self.destroy_swapchain();
            self.device.destroy_semaphore(self.image_available, None);
            self.device.destroy_semaphore(self.render_finished, None);
            self.device.destroy_fence(self.in_flight, None);
            self.device.destroy_command_pool(self.command_pool, None);
            self.device.destroy_device(None);
            self.surface_loader.destroy_surface(self.surface, None);
            self.instance.destroy_instance(None);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn image_barrier(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    old: vk::ImageLayout,
    new: vk::ImageLayout,
    src_access: vk::AccessFlags,
    dst_access: vk::AccessFlags,
    src_stage: vk::PipelineStageFlags,
    dst_stage: vk::PipelineStageFlags,
) {
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(old)
        .new_layout(new)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .src_access_mask(src_access)
        .dst_access_mask(dst_access)
        .subresource_range(vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        });
    unsafe {
        device.cmd_pipeline_barrier(
            cb,
            src_stage,
            dst_stage,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[barrier],
        );
    }
}

fn pick_physical_device(
    instance: &ash::Instance,
    surface_loader: &ash::khr::surface::Instance,
    surface: vk::SurfaceKHR,
) -> Result<(vk::PhysicalDevice, u32)> {
    let devices = unsafe { instance.enumerate_physical_devices()? };
    for pd in devices {
        let props = unsafe { instance.get_physical_device_queue_family_properties(pd) };
        for (i, qf) in props.iter().enumerate() {
            let i = i as u32;
            let graphics = qf.queue_flags.contains(vk::QueueFlags::GRAPHICS);
            let present = unsafe {
                surface_loader.get_physical_device_surface_support(pd, i, surface).unwrap_or(false)
            };
            if graphics && present {
                return Ok((pd, i));
            }
        }
    }
    Err(anyhow!("no suitable Vulkan device with graphics+present support"))
}

fn create_swapchain(
    swapchain_loader: &ash::khr::swapchain::Device,
    device: &ash::Device,
    surface_loader: &ash::khr::surface::Instance,
    surface: vk::SurfaceKHR,
    physical_device: vk::PhysicalDevice,
    window: &Window,
    old: vk::SwapchainKHR,
) -> Result<(vk::SwapchainKHR, vk::SurfaceFormatKHR, vk::Extent2D, Vec<vk::Image>, Vec<vk::ImageView>)>
{
    let caps = unsafe {
        surface_loader.get_physical_device_surface_capabilities(physical_device, surface)?
    };
    let formats =
        unsafe { surface_loader.get_physical_device_surface_formats(physical_device, surface)? };
    let present_modes = unsafe {
        surface_loader.get_physical_device_surface_present_modes(physical_device, surface)?
    };

    let surface_format = formats
        .iter()
        .copied()
        .find(|f| {
            f.format == vk::Format::B8G8R8A8_UNORM
                && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
        })
        .unwrap_or_else(|| formats[0]);

    let present_mode = present_modes
        .iter()
        .copied()
        .find(|&m| m == vk::PresentModeKHR::MAILBOX)
        .unwrap_or(vk::PresentModeKHR::FIFO);

    let extent = if caps.current_extent.width != u32::MAX {
        caps.current_extent
    } else {
        let size = window.inner_size();
        vk::Extent2D {
            width: size.width.clamp(caps.min_image_extent.width, caps.max_image_extent.width),
            height: size.height.clamp(caps.min_image_extent.height, caps.max_image_extent.height),
        }
    };

    let mut image_count = caps.min_image_count + 1;
    if caps.max_image_count > 0 && image_count > caps.max_image_count {
        image_count = caps.max_image_count;
    }

    let info = vk::SwapchainCreateInfoKHR::default()
        .surface(surface)
        .min_image_count(image_count)
        .image_format(surface_format.format)
        .image_color_space(surface_format.color_space)
        .image_extent(extent)
        .image_array_layers(1)
        .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
        .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
        .pre_transform(caps.current_transform)
        .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
        .present_mode(present_mode)
        .clipped(true)
        .old_swapchain(old);

    let swapchain = unsafe { swapchain_loader.create_swapchain(&info, None)? };
    let images = unsafe { swapchain_loader.get_swapchain_images(swapchain)? };
    let image_views = images
        .iter()
        .map(|&image| {
            let view_info = vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(surface_format.format)
                .subresource_range(vk::ImageSubresourceRange {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    base_mip_level: 0,
                    level_count: 1,
                    base_array_layer: 0,
                    layer_count: 1,
                });
            unsafe { device.create_image_view(&view_info, None) }
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;

    Ok((swapchain, surface_format, extent, images, image_views))
}
