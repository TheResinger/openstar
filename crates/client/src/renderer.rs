//! Minimal Vulkan 1.3 renderer (ash) for the login screen.
//!
//! The original WildStar client renders with DirectX; Openstar targets Vulkan.
//! This module stands up an instance/device/swapchain and renders the egui UI
//! each frame using `egui-ash-renderer` with Vulkan 1.3 dynamic rendering
//! (no explicit render-pass / framebuffer objects).
//!
//! It records up to [`FRAMES_IN_FLIGHT`] frames ahead of the GPU, so the CPU
//! builds the next frame while the GPU draws the last. Each frame slot has
//! its own command buffer, fence and acquire semaphore; what the CPU rewrites
//! every frame (skin matrices, animated materials, scene lighting, UI
//! vertices) keeps a copy per slot (`scene.rs`, `ui_render.rs`), and the
//! shared render targets are ordered after the previous frame by barriers.

use crate::gpu_memory;
use crate::graphics::GraphicsSettings;
use crate::grey_under::GreyUnder;
use crate::textures;
use crate::post::{self, PostChain, PostOptions};
use crate::scene::{Part, Scene, SceneTargets, FRAMES_IN_FLIGHT};
use crate::movies::MovieView;
use crate::ui_render::UiRenderer;
use openstar_lua::openstar_ui::font::GlyphAtlas;
use openstar_lua::openstar_ui::DrawList;
use anyhow::{anyhow, Context, Result};
use ash::vk;
use egui_ash_renderer::{DynamicRendering, Options, Renderer};
use gpu_allocator::vulkan::{Allocation, AllocationCreateDesc, Allocator, AllocatorCreateDesc};
use gpu_allocator::MemoryLocation;
use openstar_vfs::FileSystem;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use std::collections::HashMap;
use std::ffi::CStr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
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
    /// `video.verticalSync`: present through FIFO; off, through mailbox (or immediately). Changing it marks the
    /// swapchain stale, rebuilt before the next frame.
    vsync: bool,
    swapchain_stale: bool,
    /// The window's size the swapchain was made at, which is not always its `extent`: when the window has another, the
    /// swapchain is rebuilt ([`size_changed`]).
    window_size: (u32, u32),
    /// The graphics quality settings ([`crate::graphics`]): the post chain's options, the scene target's scale
    /// (the depth buffer and the post chain's targets are that fraction of `extent`), the texture sampler and the
    /// view distance the scene is given.
    graphics: GraphicsSettings,
    /// The device's largest sampler anisotropy, if it filters anisotropically.
    max_anisotropy: Option<f32>,

    command_pool: vk::CommandPool,
    /// The family of the queue, which other threads' command pools are made for (`scene/upload.rs`).
    queue_family: u32,
    /// Per frame slot: its command buffer, the semaphore its swapchain image
    /// is acquired with, and the fence its submission signals.
    command_buffers: [vk::CommandBuffer; FRAMES_IN_FLIGHT],
    /// A second pool, and each frame's first list of commands from it ([`FrameStart`]): two lists recorded at once
    /// cannot come from one pool.
    scene_pool: vk::CommandPool,
    scene_buffers: [vk::CommandBuffer; FRAMES_IN_FLIGHT],
    image_available: [vk::Semaphore; FRAMES_IN_FLIGHT],
    in_flight: [vk::Fence; FRAMES_IN_FLIGHT],
    /// Per swapchain image: signalled when its frame is drawn, waited on by
    /// its present (a slot's semaphore could still be held by the
    /// presentation engine when the slot comes round again).
    render_finished: Vec<vk::Semaphore>,
    /// The frame slot the next `render` records into.
    slot: usize,
    /// egui textures freed in each slot's frame, released once that slot's
    /// fence has been waited on again.
    egui_free: [Vec<egui::TextureId>; FRAMES_IN_FLIGHT],

    // Depth buffer for the 3D pass (recreated with the swapchain).
    depth_format: vk::Format,
    depth_image: vk::Image,
    depth_view: vk::ImageView,
    depth_allocation: Option<Allocation>,

    // Optional headless capture: write frame `capture_at` to a PPM then signal
    // done, so the render path can be verified without eyeballing the window.
    // Frames count only while the capture is not held, so `capture_at` is
    // that many frames past the loading.
    frame: u64,
    capture_path: Option<String>,
    capture_at: u64,
    capture_frames: u64,
    /// How many frames in a row to capture yet (`OPENSTAR_CAPTURE_COUNT`), and whether each has its number in its name.
    capture_left: u64,
    capture_run: bool,
    capture_done: bool,
    /// Defers the capture past `capture_at` while set (the selected character is
    /// still loading in the background), so captures always show the figure.
    capture_hold: bool,
    /// Also defers the capture while UI textures are still decoding.
    capture_hold_ui: bool,

    // Dropped (in this order) before the device in `Drop`:
    scene: Option<Scene>,
    /// Bloom and colour grade between the scene and the UI (with the scene).
    post: Option<PostChain>,
    /// The window system's renderer (openstar-ui draw lists).
    ui: Option<UiRenderer>,
    /// While the error screen is up: what turns the frame under it to grey.
    grey: Option<GreyUnder>,
    egui: Option<Renderer>,
    allocator: Option<Arc<Mutex<Allocator>>>,
    /// Per-pass GPU times for OPENSTAR_FRAME_PROFILE (`None` otherwise).
    gpu_timer: Option<crate::frame_profile::GpuTimer>,
    /// `OPENSTAR_GPU_MEMORY`: how often what the allocator holds is logged by kind, and when it last was.
    memory_log: Option<(Duration, Instant)>,
    memory: Memory,
}

/// How often [`GfxContext::measure_memory`] does.
const MEASURE_MEMORY: Duration = Duration::from_millis(250);

/// The device's memory, and the client's part of it.
struct Memory {
    /// Its largest heap of its own, and the size of that, bytes.
    heap: usize,
    size: u64,
    /// It tells the budget of each program.
    has_budget: bool,
    /// `OPENSTAR_GPU_MEMORY_LIMIT` and `OPENSTAR_GPU_MEMORY_STOP_MIB`, bytes.
    limit: Option<u64>,
    stop: Option<u64>,
    /// What the client has and may have, bytes, and when that was asked.
    taken: u64,
    budget: u64,
    at: Option<Instant>,
}

impl Memory {
    fn of(instance: &ash::Instance, device: vk::PhysicalDevice, has_budget: bool) -> Memory {
        let memory = unsafe { instance.get_physical_device_memory_properties(device) };
        let heaps = memory.memory_heaps_as_slice().iter().enumerate();
        let own = heaps.filter(|(_, h)| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL));
        let (heap, size) = own.map(|(i, h)| (i, h.size)).max_by_key(|h| h.1).unwrap_or((0, 0));
        let mib = |name| std::env::var(name).ok()?.parse::<u64>().ok().map(|mib| mib << 20);
        let (limit, stop) = (mib("OPENSTAR_GPU_MEMORY_LIMIT"), mib("OPENSTAR_GPU_MEMORY_STOP_MIB"));
        Memory { heap, size, has_budget, limit, stop, taken: 0, budget: size, at: None }
    }
}

/// The device's name, its driver's version as the driver packs it, and the Vulkan version it has.
fn describe(p: &vk::PhysicalDeviceProperties) -> String {
    let name = p.device_name_as_c_str().unwrap_or_default().to_string_lossy();
    let v = p.api_version;
    let (major, minor, patch) = (vk::api_version_major(v), vk::api_version_minor(v), vk::api_version_patch(v));
    format!("{name} (vendor {:#06x}, driver {:#010x}, Vulkan {major}.{minor}.{patch})", p.vendor_id, p.driver_version)
}

impl GfxContext {
    pub fn new(window: &Window, vsync: bool, graphics: impl FnOnce(u64) -> GraphicsSettings) -> Result<Self> {
        #[cfg(target_os = "macos")]
        let entry = crate::macos::load_vulkan()?;
        #[cfg(not(target_os = "macos"))]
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
        let mut required_ext = ash_window::enumerate_required_extensions(display_handle)?.to_vec();
        // macOS has Vulkan on top of Metal (MoltenVK), which lacks some of it: the loader only tells of such a device when
        // asked to. An app's own MoltenVK has no loader before it, and neither the extension nor a need for it. Elsewhere it
        // is not asked, as a device beside the card's own driver is not to be taken for it.
        let mut flags = vk::InstanceCreateFlags::empty();
        let portability = ash::khr::portability_enumeration::NAME;
        let has_loader = || {
            let known = unsafe { entry.enumerate_instance_extension_properties(None) }.unwrap_or_default();
            known.iter().any(|e| e.extension_name_as_c_str() == Ok(portability))
        };
        if cfg!(target_os = "macos") && has_loader() {
            required_ext.push(portability.as_ptr());
            flags |= vk::InstanceCreateFlags::ENUMERATE_PORTABILITY_KHR;
        }

        let instance_info = vk::InstanceCreateInfo::default()
            .flags(flags)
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
        crate::crash::set_gpu(describe(&unsafe { instance.get_physical_device_properties(physical_device) }));
        // **PROVISIONAL**: the card's memory is taken as the device's largest heap of its own, which on a GPU that
        // shares the machine's memory is a part of that.
        let graphics = graphics(Memory::of(&instance, physical_device, false).size);

        // ---- Logical device (enable dynamic rendering) ----------------
        let queue_priorities = [1.0f32];
        let queue_info = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(queue_family_index)
            .queue_priorities(&queue_priorities)];
        let known = unsafe { instance.enumerate_device_extension_properties(physical_device) }.unwrap_or_default();
        let budget_ext = ash::ext::memory_budget::NAME;
        let has_budget = known.iter().any(|e| e.extension_name_as_c_str() == Ok(budget_ext));
        let mut device_ext = vec![ash::khr::swapchain::NAME.as_ptr()];
        device_ext.extend(has_budget.then_some(budget_ext.as_ptr()));
        // A device that lacks some of Vulkan has this extension, which is then to be enabled with the parts it does have.
        let subset_ext = ash::khr::portability_subset::NAME;
        let mut subset = vk::PhysicalDevicePortabilitySubsetFeaturesKHR::default();
        let is_subset = known.iter().any(|e| e.extension_name_as_c_str() == Ok(subset_ext));
        if is_subset {
            device_ext.push(subset_ext.as_ptr());
            let mut features = vk::PhysicalDeviceFeatures2::default().push_next(&mut subset);
            unsafe { instance.get_physical_device_features2(physical_device, &mut features) };
            log::debug!("the device's part of Vulkan: {subset:?}");
        }

        let mut features13 =
            vk::PhysicalDeviceVulkan13Features::default().dynamic_rendering(true).synchronization2(false);
        // Anisotropic filtering, where the device has it (`lod.textureFilter` 2).
        let has = unsafe { instance.get_physical_device_features(physical_device) };
        let anisotropy = has.sampler_anisotropy != 0;
        // DXT blocks, as every desktop device has.
        let blocks = has.texture_compression_bc != 0;
        textures::set_blocks(blocks);
        textures::set_skip(graphics.texture_skip);
        let max_anisotropy = anisotropy.then(|| {
            unsafe { instance.get_physical_device_properties(physical_device) }.limits.max_sampler_anisotropy
        });
        let features = vk::PhysicalDeviceFeatures::default().sampler_anisotropy(anisotropy).texture_compression_bc(blocks);
        let mut device_info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&queue_info)
            .enabled_extension_names(&device_ext)
            .enabled_features(&features)
            .push_next(&mut features13);
        if is_subset {
            device_info = device_info.push_next(&mut subset);
        }
        let device = unsafe {
            instance.create_device(physical_device, &device_info, None).context("create device")?
        };
        let queue = unsafe { device.get_device_queue(queue_family_index, 0) };

        // ---- Swapchain ------------------------------------------------
        let swapchain_loader = ash::khr::swapchain::Device::new(&instance, &device);
        let window_size = window.inner_size().into();
        let (swapchain, surface_format, extent, images, image_views) = create_swapchain(
            &swapchain_loader,
            &device,
            &surface_loader,
            surface,
            physical_device,
            window,
            vsync,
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
        let command_buffers: [vk::CommandBuffer; FRAMES_IN_FLIGHT] = unsafe {
            device
                .allocate_command_buffers(
                    &vk::CommandBufferAllocateInfo::default()
                        .command_pool(command_pool)
                        .level(vk::CommandBufferLevel::PRIMARY)
                        .command_buffer_count(FRAMES_IN_FLIGHT as u32),
                )?
                .try_into()
                .map_err(|_| anyhow!("command buffer count"))?
        };
        let scene_pool = unsafe {
            device.create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(queue_family_index)
                    .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
                None,
            )?
        };
        let scene_buffers: [vk::CommandBuffer; FRAMES_IN_FLIGHT] = unsafe {
            device
                .allocate_command_buffers(
                    &vk::CommandBufferAllocateInfo::default()
                        .command_pool(scene_pool)
                        .level(vk::CommandBufferLevel::PRIMARY)
                        .command_buffer_count(FRAMES_IN_FLIGHT as u32),
                )?
                .try_into()
                .map_err(|_| anyhow!("command buffer count"))?
        };

        let sem_info = vk::SemaphoreCreateInfo::default();
        let mut image_available = [vk::Semaphore::null(); FRAMES_IN_FLIGHT];
        let mut in_flight = [vk::Fence::null(); FRAMES_IN_FLIGHT];
        for i in 0..FRAMES_IN_FLIGHT {
            image_available[i] = unsafe { device.create_semaphore(&sem_info, None)? };
            in_flight[i] = unsafe {
                device.create_fence(
                    &vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED),
                    None,
                )?
            };
        }
        let render_finished = create_semaphores(&device, images.len())?;
        let gpu_timer = {
            let period = unsafe { instance.get_physical_device_properties(physical_device) }.limits.timestamp_period;
            let families = unsafe { instance.get_physical_device_queue_family_properties(physical_device) };
            let bits = families.get(queue_family_index as usize).map_or(0, |f| f.timestamp_valid_bits);
            crate::frame_profile::GpuTimer::new(&device, period, bits, FRAMES_IN_FLIGHT)
        };

        // ---- Allocator + egui renderer -------------------------------
        let allocator = Allocator::new(&AllocatorCreateDesc {
            instance: instance.clone(),
            device: device.clone(),
            physical_device,
            debug_settings: Default::default(),
            buffer_device_address: false,
            allocation_sizes: gpu_memory::block_sizes(),
        })
        .map_err(|e| anyhow!("create gpu allocator: {e}"))?;
        let limits = unsafe { instance.get_physical_device_properties(physical_device) }.limits;
        gpu_memory::set_most_allocations(limits.max_memory_allocation_count);
        let allocator = Arc::new(Mutex::new(allocator));

        let memory = Memory::of(&instance, physical_device, has_budget);

        // ---- Depth buffer for the 3D pass ----------------------------
        let depth_format = pick_depth_format(&instance, physical_device);
        let (depth_image, depth_view, depth_allocation) =
            create_depth(&device, &allocator, depth_format, scene_extent(extent, graphics.render_scale))?;

        let egui = Renderer::with_default_allocator(
            &instance,
            physical_device,
            device.clone(),
            DynamicRendering { color_attachment_format: surface_format.format, depth_attachment_format: None },
            Options { in_flight_frames: FRAMES_IN_FLIGHT, ..Default::default() },
        )
        .map_err(|e| anyhow!("create egui renderer: {e}"))?;

        let count = std::env::var("OPENSTAR_CAPTURE_COUNT").ok().and_then(|s| s.parse().ok());
        let capture_count: u64 = count.unwrap_or(1).max(1);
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
            vsync,
            swapchain_stale: false,
            window_size,
            graphics,
            max_anisotropy,
            command_pool,
            queue_family: queue_family_index,
            command_buffers,
            scene_pool,
            scene_buffers,
            image_available,
            in_flight,
            render_finished,
            slot: 0,
            egui_free: Default::default(),
            depth_format,
            depth_image,
            depth_view,
            depth_allocation: Some(depth_allocation),
            frame: 0,
            capture_path: std::env::var("OPENSTAR_CAPTURE").ok(),
            capture_at: std::env::var("OPENSTAR_CAPTURE_FRAME")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(90),
            capture_frames: 0,
            capture_left: capture_count,
            capture_run: capture_count > 1,
            capture_done: false,
            capture_hold: false,
            capture_hold_ui: false,
            scene: None,
            post: None,
            ui: None,
            grey: None,
            egui: Some(egui),
            allocator: Some(allocator),
            gpu_timer,
            memory,
            memory_log: std::env::var("OPENSTAR_GPU_MEMORY")
                .ok()
                .and_then(|s| s.parse().ok())
                .map(|s: u64| (Duration::from_secs(s.max(1)), Instant::now())),
        })
    }

    /// Build the 3D PreGame scene from the mounted data, uploading its geometry
    /// and textures. Called once, after the data folder is mounted.
    pub fn set_scene(&mut self, fs: &FileSystem) -> Result<()> {
        let allocator = self.allocator.as_ref().expect("allocator present until drop");
        let scene = Scene::new(
            &self.device,
            allocator,
            self.queue,
            self.command_pool,
            self.queue_family,
            post::SCENE_FORMAT,
            self.depth_format,
            fs,
            self.max_anisotropy,
            self.graphics.sampler,
        )?;
        let target = scene_extent(self.extent, self.graphics.render_scale);
        self.post = Some(PostChain::new(&self.device, allocator, self.surface_format.format, target)?);
        let mut scene = scene;
        scene.set_view_distance(self.graphics.view_distance, self.graphics.far_fog_distance);
        scene.set_shadows(self.graphics.shadows)?;
        scene.set_clutter(self.graphics.clutter);
        scene.set_land_lod(self.graphics.land_lod);
        scene.set_prop_height_min(self.graphics.prop_height_min);
        scene.resize_telegraphs(Some((fs, self.surface_format.format)), target, self.depth_view);
        scene.resize_particles(self.depth_view, self.depth_format);
        scene.resize_outline(target, self.depth_view);
        if let Some(post) = &self.post {
            scene.resize_water(target, post.scene_view(), self.depth_view, self.depth_format);
        }
        scene.set_up_screen_effects(self.surface_format.format);
        self.scene = Some(scene);
        Ok(())
    }

    /// Create the window-system renderer; `fs` supplies sprite textures.
    pub fn init_ui(&mut self, fs: Option<Arc<FileSystem>>) -> Result<()> {
        let allocator = self.allocator.as_ref().expect("allocator present until drop");
        self.ui = Some(UiRenderer::new(&self.device, allocator, self.surface_format.format, fs)?);
        Ok(())
    }

    /// UI textures still decoding (a headless capture waits for none).
    pub fn ui_pending(&self) -> usize {
        self.ui.as_ref().map_or(0, UiRenderer::pending)
    }

    /// Show `costume` as the player's own figure in the world. No-op until a scene exists.
    pub fn set_character(
        &mut self,
        costume: &crate::costume::Costume,
        fs: Option<&FileSystem>,
    ) -> Result<()> {
        if self.scene.is_some() {
            // Replacing the character frees the old one's buffers; the last
            // submitted frame may still be drawing them.
            self.wait_frame_idle();
        }
        if let Some(scene) = self.scene.as_mut() {
            scene.set_character(costume, fs)?;
        }
        Ok(())
    }

    /// Ask how much of the device's memory the client has and may have (its budget: `VK_EXT_memory_budget`, else the
    /// device's whole heap), some times a second, and tell [`gpu_memory`]. `OPENSTAR_GPU_MEMORY_LIMIT` is another budget.
    fn measure_memory(&mut self) {
        if self.memory.at.is_some_and(|at| at.elapsed() < MEASURE_MEMORY) {
            return;
        }
        self.memory.at = Some(Instant::now());
        let mut budget = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
        let mut properties = vk::PhysicalDeviceMemoryProperties2::default();
        if self.memory.has_budget {
            properties = properties.push_next(&mut budget);
        }
        unsafe { self.instance.get_physical_device_memory_properties2(self.physical_device, &mut properties) };
        let heap = self.memory.heap;
        let told = self.memory.has_budget.then(|| (budget.heap_usage[heap], budget.heap_budget[heap]));
        let most = told.map_or(self.memory.size, |t| t.1).min(self.memory.limit.unwrap_or(u64::MAX));
        // The report is a list of every allocation, so it is made only when it matters.
        let near = told.is_none_or(|(taken, _)| taken > most / 2);
        let report = self.allocator.as_ref().filter(|_| near).map(|a| a.lock().unwrap().generate_report());
        let (reserved, used) = report.map_or((0, 0), |r| (r.total_capacity_bytes, r.total_allocated_bytes));
        (self.memory.taken, self.memory.budget) = (told.map_or(reserved, |t| t.0), most);
        gpu_memory::set_room(self.memory.taken, reserved - used, most);
    }

    /// How much of the memory it may have the client has, 0 to 1.
    pub fn memory_used(&self) -> f32 {
        self.memory.taken as f32 / self.memory.budget.max(1) as f32
    }

    /// Whether the client has more than `OPENSTAR_GPU_MEMORY_STOP_MIB`, past which a test run is to end.
    pub fn memory_past_stop(&self) -> bool {
        self.memory.stop.is_some_and(|stop| self.memory.taken > stop)
    }

    /// Log what the allocator holds against the device's memory heaps and its allocation limit.
    pub fn log_memory(&self, when: &str) {
        let Some(allocator) = &self.allocator else { return };
        let report = allocator.lock().unwrap().generate_report();
        let limits = unsafe { self.instance.get_physical_device_properties(self.physical_device) }.limits;
        let mib = |bytes: u64| bytes >> 20;
        log::info!(
            "gpu memory {when}: {} MiB in use, {} MiB reserved in {} blocks (limit {} allocations); device heap {} MiB, the \
             client has {} MiB of a budget of {}",
            mib(report.total_allocated_bytes),
            mib(report.total_capacity_bytes),
            report.blocks.len(),
            limits.max_memory_allocation_count,
            mib(self.memory.size),
            mib(self.memory.taken),
            mib(self.memory.budget),
        );
    }

    /// With `OPENSTAR_GPU_MEMORY`, log what the allocator holds by kind ([`memory_kind`]) and how much of what the scene
    /// keeps, every so often.
    fn log_memory_by_kind(&mut self) {
        let Some((every, last)) = &mut self.memory_log else { return };
        if last.elapsed() < *every {
            return;
        }
        *last = Instant::now();
        self.log_memory("now");
        let Some(allocator) = &self.allocator else { return };
        let report = allocator.lock().unwrap().generate_report();
        let mut kinds: HashMap<String, (usize, u64)> = HashMap::new();
        for a in &report.allocations {
            let (count, bytes) = kinds.entry(memory_kind(&a.name)).or_default();
            *count += 1;
            *bytes += a.size;
        }
        let mut kinds: Vec<_> = kinds.into_iter().collect();
        kinds.sort_by(|a, b| b.1.1.cmp(&a.1.1).then_with(|| a.0.cmp(&b.0)));
        for (kind, (count, bytes)) in kinds {
            log::info!("gpu memory:   {:8.1} MiB in {count:6} of {kind}", bytes as f64 / (1 << 20) as f64);
        }
        if let Some(scene) = &self.scene {
            log::info!("gpu memory:   the scene holds {}", scene.holdings());
        }
    }

    /// The picture's width over its height.
    pub fn aspect(&self) -> f32 {
        self.extent.width as f32 / self.extent.height.max(1) as f32
    }

    /// The picture's height in pixels.
    pub fn height(&self) -> f32 {
        self.extent.height as f32
    }

    /// The scene, to read.
    pub fn scene(&self) -> Option<&Scene> {
        self.scene.as_ref()
    }

    /// The scene, for changes that only add to what it draws (or none).
    pub fn scene_mut(&mut self) -> Option<&mut Scene> {
        self.scene.as_mut()
    }

    /// The scene once the last submitted frame has finished on the GPU, for
    /// changes that free or replace what it may be drawing at once (entering or
    /// leaving a world). World tiles leaving and a new sky need no wait: the
    /// scene retires their meshes until no frame in flight draws them.
    pub fn scene_idle(&mut self) -> Option<&mut Scene> {
        self.scene_idle_if(|_| true)
    }

    /// [`GfxContext::scene_idle`] when `want` says the scene needs the change,
    /// so the wait is only paid when there is something to do.
    pub fn scene_idle_if(&mut self, want: impl FnOnce(&Scene) -> bool) -> Option<&mut Scene> {
        if !want(self.scene.as_ref()?) {
            return None;
        }
        self.wait_frame_idle();
        self.scene.as_mut()
    }

    /// Block until every submitted frame has finished on the GPU, so their
    /// resources can be freed. Just the in-flight fences `render` waits on
    /// anyway (waiting does not reset them, so `render`'s own waits still pass).
    fn wait_frame_idle(&self) {
        let _s = crate::frame_profile::span("gpu idle wait");
        crate::scene::wait_uploads(&self.device, self.queue);
        unsafe {
            let _ = self.device.wait_for_fences(&self.in_flight, true, u64::MAX);
        }
    }

    fn egui(&mut self) -> &mut Renderer {
        self.egui.as_mut().expect("egui renderer present until drop")
    }

    /// `video.verticalSync`: the swapchain is rebuilt before the next frame when it changes.
    pub fn set_vsync(&mut self, on: bool) {
        if self.vsync != on {
            self.vsync = on;
            self.swapchain_stale = true;
        }
    }

    /// The graphics quality settings ([`crate::graphics`]). A new render scale rebuilds the scene's targets before
    /// the next frame; a new texture filter waits for the frames in flight and replaces the scene's sampler.
    pub fn set_graphics(&mut self, graphics: GraphicsSettings) -> Result<()> {
        if graphics.render_scale != self.graphics.render_scale {
            self.swapchain_stale = true;
        }
        if let Some(scene) = self.scene_idle_if(|s| s.sampler_differs(graphics.sampler)) {
            scene.set_sampler(graphics.sampler)?;
        }
        if let Some(scene) = self.scene_idle_if(|s| s.shadow_map_differs(graphics.shadows)) {
            scene.set_shadows(graphics.shadows)?;
        }
        textures::set_skip(graphics.texture_skip);
        if let Some(scene) = self.scene.as_mut() {
            scene.set_view_distance(graphics.view_distance, graphics.far_fog_distance);
            scene.set_shadows(graphics.shadows)?;
            scene.set_clutter(graphics.clutter);
            scene.set_land_lod(graphics.land_lod);
            scene.set_prop_height_min(graphics.prop_height_min);
        }
        self.graphics = graphics;
        Ok(())
    }

    fn recreate_swapchain(&mut self, window: &Window) -> Result<()> {
        unsafe { self.device.device_wait_idle()? };
        // Of the old size; the next frame that needs one makes another.
        self.grey = None;
        self.destroy_swapchain();
        // Read before the swapchain is made, so that a change in between is seen at the next frame.
        self.window_size = window.inner_size().into();
        let (swapchain, surface_format, extent, images, image_views) = create_swapchain(
            &self.swapchain_loader,
            &self.device,
            &self.surface_loader,
            self.surface,
            self.physical_device,
            window,
            self.vsync,
            vk::SwapchainKHR::null(),
        )?;
        if images.len() != self.render_finished.len() {
            for &s in &self.render_finished {
                unsafe { self.device.destroy_semaphore(s, None) };
            }
            self.render_finished = create_semaphores(&self.device, images.len())?;
        }
        self.swapchain = swapchain;
        self.surface_format = surface_format;
        self.extent = extent;
        self.images = images;
        self.image_views = image_views;

        // Rebuild the depth buffer and the scene's targets to match the new extent.
        let target = scene_extent(extent, self.graphics.render_scale);
        self.destroy_depth();
        let (depth_image, depth_view, depth_allocation) =
            create_depth(&self.device, self.allocator.as_ref().unwrap(), self.depth_format, target)?;
        self.depth_image = depth_image;
        self.depth_view = depth_view;
        self.depth_allocation = Some(depth_allocation);
        if let Some(post) = self.post.as_mut() {
            post.resize(target)?;
        }
        if let Some(scene) = self.scene.as_mut() {
            scene.resize_telegraphs(None, target, self.depth_view);
            scene.resize_particles(self.depth_view, self.depth_format);
            scene.resize_outline(target, self.depth_view);
            if let Some(post) = &self.post {
                scene.resize_water(target, post.scene_view(), self.depth_view, self.depth_format);
            }
        }
        Ok(())
    }

    fn destroy_depth(&mut self) {
        unsafe {
            if self.depth_view != vk::ImageView::null() {
                self.device.destroy_image_view(self.depth_view, None);
                self.depth_view = vk::ImageView::null();
            }
            if self.depth_image != vk::Image::null() {
                self.device.destroy_image(self.depth_image, None);
                self.depth_image = vk::Image::null();
            }
            if let Some(a) = self.depth_allocation.take() {
                let _ = self.allocator.as_ref().unwrap().lock().unwrap().free(a);
            }
        }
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

    /// The first part of a frame: waits for the frame this one's slot last held, takes the image to draw to, begins
    /// the frame's commands and brings the scene's animation up to now. `None` when the swapchain had to be made
    /// anew: there is no frame this time. Then [`GfxContext::scene_pass`], whose pass may be recorded on another
    /// thread, and [`GfxContext::finish_frame`].
    pub fn begin_frame(&mut self, window: &Window) -> Result<Option<FrameStart>> {
        self.measure_memory();
        self.log_memory_by_kind();
        let slot = self.slot;
        let fence = self.in_flight[slot];
        unsafe {
            {
                let _t = crate::frame_profile::span("  fence wait");
                self.device.wait_for_fences(&[fence], true, u64::MAX)?;
            }
            if let Some(t) = self.gpu_timer.as_mut() {
                t.collect(&self.device, slot);
            }
            if self.swapchain_stale || size_changed(self.window_size, window.inner_size().into()) {
                self.swapchain_stale = false;
                self.recreate_swapchain(window)?;
            }

            let acquire_span = crate::frame_profile::span("  acquire");
            let acquire = self.swapchain_loader.acquire_next_image(
                self.swapchain,
                u64::MAX,
                self.image_available[slot],
                vk::Fence::null(),
            );
            let image_index = match acquire {
                Ok((idx, _suboptimal)) => idx,
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                    self.recreate_swapchain(window)?;
                    return Ok(None);
                }
                Err(e) => return Err(e.into()),
            };

            drop(acquire_span);

            let cb = self.command_buffers[slot];
            self.device.reset_command_buffer(cb, vk::CommandBufferResetFlags::empty())?;
            self.device.begin_command_buffer(
                cb,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            let mut gpu_timer = self.gpu_timer.take();

            let image = self.images[image_index as usize];

            // UNDEFINED -> COLOR_ATTACHMENT_OPTIMAL, after the acquire
            // semaphore (waited on at COLOR_ATTACHMENT_OUTPUT).
            image_barrier(
                &self.device,
                cb,
                image,
                vk::ImageLayout::UNDEFINED,
                vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
                vk::AccessFlags::empty(),
                vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            );

            // Advance animation before recording the scene pass. Safe here: we
            // waited on this slot's fence above, so the GPU is done reading
            // this slot's copy of the host-mapped buffers it writes.
            if let Some(scene) = self.scene.as_mut() {
                let _t = crate::frame_profile::span("  scene update");
                scene.update(slot);
                let _t = crate::frame_profile::span("    update: screen effects");
                scene.prepare_screen_effects();
            }
            // The scene's first list, from a pool of its own: it is recorded while this one is.
            let first = self.scene_buffers[slot];
            self.device.reset_command_buffer(first, vk::CommandBufferResetFlags::empty())?;
            self.device.begin_command_buffer(
                first,
                &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
            // The GPU's time is counted from the first list on, which runs first.
            if let Some(t) = gpu_timer.as_mut() {
                t.begin(&self.device, first, slot);
            }
            Ok(Some(FrameStart { slot, cb, first, image_index, gpu_timer }))
        }
    }

    /// The scene's pass of the frame `start` began, and the scene it draws: the pass may be recorded on another
    /// thread while this one reads the scene, as the scripts do. `None` without a scene. What [`ScenePass::record`]
    /// returns goes back into `start.gpu_timer`.
    pub fn scene_pass(&mut self, start: &mut FrameStart) -> Option<(ScenePass<'_>, &Scene)> {
        let (scene, post) = (self.scene.as_ref()?, self.post.as_mut()?);
        let pass = ScenePass {
            device: self.device.clone(),
            cb: start.cb,
            first: start.first,
            slot: start.slot,
            post,
            depth_image: self.depth_image,
            depth_view: self.depth_view,
            extent: self.extent,
            view: self.image_views[start.image_index as usize],
            render_scale: self.graphics.render_scale,
            post_options: self.graphics.post,
            gpu_timer: start.gpu_timer.take(),
        };
        Some((pass, scene))
    }

    /// The last part of a frame: the costume windows, the window system's UI and egui over the scene, then the
    /// frame is handed to the GPU and shown.
    #[allow(clippy::too_many_arguments)]
    pub fn finish_frame(
        &mut self,
        start: FrameStart,
        window: &Window,
        pixels_per_point: f32,
        primitives: &[egui::ClippedPrimitive],
        textures_delta: &egui::TexturesDelta,
        ui_frame: Option<(&DrawList, &mut GlyphAtlas)>,
        movies: &[MovieView],
    ) -> Result<()> {
        let FrameStart { slot, cb, first, image_index, gpu_timer } = start;
        let fence = self.in_flight[slot];
        unsafe {
            let prep_span = crate::frame_profile::span("  ui/egui upload");
            // This slot's last frame is done: its egui textures freed since
            // can go (the other slot's frame was waited on before this one's
            // was recorded, so nothing in flight still uses them).
            let freed = std::mem::take(&mut self.egui_free[slot]);
            if !freed.is_empty() {
                self.egui().free_textures(&freed).map_err(|e| anyhow!("egui free_textures: {e}"))?;
            }
            // UI uploads may replace what this slot used. Without a draw list
            // this frame there is no UI (the last one's vertices are not
            // drawn again).
            let mut draw_ui = ui_frame.is_some();
            let fade = ui_frame.as_ref().and_then(|(list, _)| list.greyed_so_far()).map(|(_, fade)| fade);
            match (fade, &self.grey) {
                (Some(_), None) => {
                    let allocator = self.allocator.as_ref().expect("allocator present until drop");
                    match GreyUnder::new(&self.device, allocator, self.extent, self.surface_format.format) {
                        Ok(grey) => self.grey = Some(grey),
                        // The error is worth more than its look.
                        Err(e) => gpu_memory::log_failure("ui:", "the error screen without its grey", &e),
                    }
                }
                (None, Some(_)) => {
                    self.wait_frame_idle();
                    self.grey = None;
                }
                _ => {}
            }
            // The costume windows' models, whose textures the UI's quads name.
            let (costumes, scale) = ui_frame.as_ref().map_or((&[][..], 1.0), |(list, _)| (&list.previews[..], list.scale()));
            let previews = self.scene.as_mut().map(|s| s.prepare_previews(slot, costumes, scale)).unwrap_or_default();
            if let (Some(ui), Some((list, atlas))) = (self.ui.as_mut(), ui_frame) {
                let ready = ui.prepare(slot, self.queue, self.command_pool, list, atlas, &previews, movies);
                // Short of memory the frame goes without the UI, and the next one tries again.
                if let Err(e) = ready {
                    if !gpu_memory::is_shortage(&e) {
                        return Err(e);
                    }
                    gpu_memory::log_failure("ui:", "a frame without it", &e);
                    draw_ui = false;
                }
            }

            // Upload egui textures (does its own internal submit). A replaced
            // texture is destroyed at once, so wait for the other frame too:
            // rare, the overlays' font atlas.
            if !textures_delta.set.is_empty() {
                self.wait_frame_idle();
                let queue = self.queue;
                let pool = self.command_pool;
                self.egui
                    .as_mut()
                    .unwrap()
                    .set_textures(queue, pool, textures_delta.set.as_slice())
                    .map_err(|e| anyhow!("egui set_textures: {e}"))?;
            }

            drop(prep_span);
            let record_span = crate::frame_profile::span("  record");
            let gpu_timer = std::cell::RefCell::new(gpu_timer);
            let device = self.device.clone();
            let gpu_mark = |label: &'static str| {
                if let Some(t) = gpu_timer.borrow_mut().as_mut() {
                    t.mark(&device, cb, slot, label);
                }
            };
            let image = self.images[image_index as usize];
            let view = self.image_views[image_index as usize];
            let extent = self.extent;
            let space_clear = vk::ClearValue {
                color: vk::ClearColorValue { float32: [0.02, 0.03, 0.06, 1.0] },
            };
            if let Some(scene) = self.scene.as_ref() {
                scene.draw_previews(cb);
                gpu_mark("gpu costume windows");
            }


            if let Some(ui) = self.ui.as_mut().filter(|_| draw_ui) {
                ui.copy(cb);
            }

            // ---- Pass 2: window-system UI, then egui (loads pass 1's colour) --
            // When there is no scene yet, this pass clears; otherwise it keeps
            // the 3D image underneath.
            let color_load = if self.scene.is_some() {
                vk::AttachmentLoadOp::LOAD
            } else {
                vk::AttachmentLoadOp::CLEAR
            };
            let color_attachment = [vk::RenderingAttachmentInfo::default()
                .image_view(view)
                .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .load_op(color_load)
                .store_op(vk::AttachmentStoreOp::STORE)
                .clear_value(space_clear)];
            let rendering_info = vk::RenderingInfo::default()
                .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent })
                .layer_count(1)
                .color_attachments(&color_attachment);

            self.device.cmd_begin_rendering(cb, &rendering_info);
            let ui = self.ui.as_ref().filter(|_| draw_ui);
            if let Some(ui) = ui {
                let _t = crate::frame_profile::span("  ui draw");
                ui.draw(cb, extent, false);
            }
            if let (Some(fade), Some(grey)) = (fade, &self.grey) {
                self.device.cmd_end_rendering(cb);
                grey.copy(cb, image);
                let again = [color_attachment[0].load_op(vk::AttachmentLoadOp::LOAD)];
                self.device.cmd_begin_rendering(cb, &rendering_info.color_attachments(&again));
                grey.draw(cb, fade);
            }
            if let Some(ui) = ui {
                ui.draw(cb, extent, true);
            }
            self.egui
                .as_mut()
                .unwrap()
                .cmd_draw(cb, extent, pixels_per_point, primitives)
                .map_err(|e| anyhow!("egui cmd_draw: {e}"))?;
            self.device.cmd_end_rendering(cb);
            gpu_mark("gpu ui");
            self.gpu_timer = gpu_timer.into_inner();

            let held = self.capture_hold || self.capture_hold_ui;
            if !held {
                self.capture_frames += 1;
            }
            let do_capture = self.capture_path.is_some()
                && !self.capture_done
                && !held
                && self.capture_frames > self.capture_at;

            // Optionally copy the finished colour image into a readback buffer
            // before presenting it.
            let readback = if do_capture {
                let buf = create_readback(&self.device, self.allocator.as_ref().unwrap(), extent)?;
                image_barrier(
                    &self.device, cb, image,
                    vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL, vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
                    vk::AccessFlags::COLOR_ATTACHMENT_WRITE, vk::AccessFlags::TRANSFER_READ,
                    vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT, vk::PipelineStageFlags::TRANSFER,
                );
                let region = vk::BufferImageCopy::default()
                    .image_subresource(vk::ImageSubresourceLayers {
                        aspect_mask: vk::ImageAspectFlags::COLOR,
                        mip_level: 0,
                        base_array_layer: 0,
                        layer_count: 1,
                    })
                    .image_extent(vk::Extent3D { width: extent.width, height: extent.height, depth: 1 });
                self.device
                    .cmd_copy_image_to_buffer(cb, image, vk::ImageLayout::TRANSFER_SRC_OPTIMAL, buf.0, &[region]);
                image_barrier(
                    &self.device, cb, image,
                    vk::ImageLayout::TRANSFER_SRC_OPTIMAL, vk::ImageLayout::PRESENT_SRC_KHR,
                    vk::AccessFlags::TRANSFER_READ, vk::AccessFlags::empty(),
                    vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::BOTTOM_OF_PIPE,
                );
                Some(buf)
            } else {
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
                None
            };

            self.device.end_command_buffer(first)?;
            self.device.end_command_buffer(cb)?;
            drop(record_span);
            let submit_span = crate::frame_profile::span("  submit+present");

            let wait_sems = [self.image_available[slot]];
            let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
            let signal_sems = [self.render_finished[image_index as usize]];
            let cbs = [first, cb];
            let submit = vk::SubmitInfo::default()
                .wait_semaphores(&wait_sems)
                .wait_dst_stage_mask(&wait_stages)
                .command_buffers(&cbs)
                .signal_semaphores(&signal_sems);
            // The textures uploaded since the last frame, ahead of the frame that may draw them.
            crate::scene::submit_uploads(&self.device, self.queue)?;
            // Only now: what was uploaded above may have waited for every frame in flight, this slot's last among
            // them.
            self.device.reset_fences(&[fence])?;
            self.device.queue_submit(self.queue, &[submit], fence)?;
            self.slot = (slot + 1) % FRAMES_IN_FLIGHT;

            let swapchains = [self.swapchain];
            let indices = [image_index];
            let present = vk::PresentInfoKHR::default()
                .wait_semaphores(&signal_sems)
                .swapchains(&swapchains)
                .image_indices(&indices);
            match self.swapchain_loader.queue_present(self.queue, &present) {
                Ok(false) => {}
                // Suboptimal. Some compositors say so of every frame, so only a surface of another size counts.
                Ok(true) => {
                    let caps = self
                        .surface_loader
                        .get_physical_device_surface_capabilities(self.physical_device, self.surface)?;
                    let size = caps.current_extent;
                    self.swapchain_stale |= size.width != u32::MAX && size != self.extent;
                }
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                    self.recreate_swapchain(window)?;
                }
                Err(e) => return Err(e.into()),
            }

            drop(submit_span);
            // Freed once this slot's fence has been waited on again.
            self.egui_free[slot].extend_from_slice(&textures_delta.free);

            // Finish a pending capture: wait for the copy, write the PPM, and
            // release the readback buffer.
            if let Some((buffer, allocation)) = readback {
                self.device.device_wait_idle()?;
                if let Some(path) = self.capture_path.clone() {
                    let path = if self.capture_run {
                        let stem = path.strip_suffix(".ppm").unwrap_or(&path);
                        format!("{stem}-{:03}.ppm", self.capture_frames - 1)
                    } else {
                        path
                    };
                    if let Some(slice) = allocation.mapped_slice() {
                        write_ppm_bgra(&path, slice, self.extent);
                        log::info!("captured frame {} to {path}", self.frame);
                    }
                }
                self.device.destroy_buffer(buffer, None);
                let _ = self.allocator.as_ref().unwrap().lock().unwrap().free(allocation);
                self.capture_left = self.capture_left.saturating_sub(1);
                self.capture_done = self.capture_left == 0;
            }

            self.frame += 1;
        }
        Ok(())
    }



    /// Hold a pending headless capture (`true`) until released (`false`).
    pub fn hold_capture(&mut self, hold: bool) {
        self.capture_hold = hold;
    }

    /// Hold a pending headless capture while the UI is still loading.
    pub fn hold_capture_ui(&mut self, hold: bool) {
        self.capture_hold_ui = hold;
    }

    /// Whether a headless capture was asked for (`OPENSTAR_CAPTURE`).
    pub fn captures(&self) -> bool {
        self.capture_path.is_some()
    }

    /// True once a requested headless capture has been written (so the caller
    /// can exit). Always false when no capture was requested.
    pub fn capture_finished(&self) -> bool {
        self.capture_path.is_some() && self.capture_done
    }
}

/// What an allocation called `name` is counted under in [`GfxContext::log_memory_by_kind`]: a texture, which is called by
/// its path, by the first two folders of it.
fn memory_kind(name: &str) -> String {
    let path = name.replace('\\', "/").to_ascii_lowercase();
    if !path.ends_with(".tex") {
        return name.to_string();
    }
    let path = path.rsplit_once("://").map_or(path.as_str(), |(_, p)| p);
    format!("textures of {}", path.split('/').take(2).collect::<Vec<_>>().join("/"))
}

/// A frame between [`GfxContext::begin_frame`] and [`GfxContext::finish_frame`].
pub struct FrameStart {
    slot: usize,
    /// The frame's second list of commands, and the first, which holds what of the scene comes before the units.
    cb: vk::CommandBuffer,
    first: vk::CommandBuffer,
    image_index: u32,
    /// Marks the ends of the GPU's parts of the frame; with the scene's pass while that is recorded.
    gpu_timer: Option<crate::frame_profile::GpuTimer>,
}

impl FrameStart {
    /// The GPU timer, back from the scene's pass ([`ScenePass::record`]).
    pub fn gpu_timer_back(&mut self, timer: Option<crate::frame_profile::GpuTimer>) {
        self.gpu_timer = timer;
    }
}

/// What recording the scene's pass of a frame needs besides the scene ([`GfxContext::scene_pass`]): nothing the
/// rest of the frame touches meanwhile, so that it can be recorded on another thread.
pub struct ScenePass<'a> {
    device: ash::Device,
    cb: vk::CommandBuffer,
    first: vk::CommandBuffer,
    slot: usize,
    post: &'a mut PostChain,
    depth_image: vk::Image,
    depth_view: vk::ImageView,
    extent: vk::Extent2D,
    /// The image the frame is shown from, which the grade writes.
    view: vk::ImageView,
    render_scale: f32,
    post_options: PostOptions,
    gpu_timer: Option<crate::frame_profile::GpuTimer>,
}

impl ScenePass<'_> {
    /// Record the scene's passes: its lists for this frame, the sky's cube, the shadows, the scene itself with its
    /// telegraphs, water, particles and outline, and the bloom, grade and smoothing that write the frame. Returns
    /// the GPU timer it marked its parts with.
    pub fn record(self, scene: &Scene) -> Option<crate::frame_profile::GpuTimer> {
        let ScenePass {
            device, cb, first, slot, post, depth_image, depth_view, extent, view, render_scale, post_options, gpu_timer,
        } = self;
        // Marked from whichever thread records the second list.
        let gpu_timer = Mutex::new(gpu_timer);
        let gpu_mark = |label: &'static str| {
            if let Some(t) = gpu_timer.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).as_mut() {
                t.mark(&device, cb, slot, label);
            }
        };
        let space_clear = vk::ClearValue {
            color: vk::ClearColorValue { float32: [0.02, 0.03, 0.06, 1.0] },
        };
        unsafe {
            // The scene is drawn at `lod.renderTargetScale` of the frame; the grade stretches it over the frame.
            let target = scene_extent(extent, render_scale);
            // This frame's items and lighting, shared by both passes.
            let frame = {
                let _t = crate::frame_profile::span("  scene frame");
                scene.frame(target)
            };
            let depth_clear = vk::ClearValue {
                depth_stencil: vk::ClearDepthStencilValue { depth: 1.0, stencil: 0 },
            };
            let colour_view = post.scene_view();
            // One part of the scene into `into`, in a rendering of its own.
            let draw_into = |into: vk::CommandBuffer, part, load, depth_store, mark: &dyn Fn(&'static str)| {
                // What lies on the screen has no depth to be tested against.
                let depth_load = if part == Part::Overlay { vk::AttachmentLoadOp::CLEAR } else { load };
                let color_attachment = [vk::RenderingAttachmentInfo::default()
                    .image_view(colour_view)
                    .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                    .load_op(load)
                    .store_op(vk::AttachmentStoreOp::STORE)
                    .clear_value(space_clear)];
                let depth_attachment = vk::RenderingAttachmentInfo::default()
                    .image_view(depth_view)
                    .image_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
                    .load_op(depth_load)
                    .store_op(depth_store)
                    .clear_value(depth_clear);
                let rendering_info = vk::RenderingInfo::default()
                    .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent: target })
                    .layer_count(1)
                    .color_attachments(&color_attachment)
                    .depth_attachment(&depth_attachment);
                device.cmd_begin_rendering(into, &rendering_info);
                scene.draw(into, target, &frame, part, mark);
                device.cmd_end_rendering(into);
            };
            let draw = |part, load, depth_store| draw_into(cb, part, load, depth_store, &gpu_mark);
            use vk::{AttachmentLoadOp as Load, AttachmentStoreOp as Store};
            // The particles and the outline test and read the scene's depth after it.
            let (particles, outline) = (scene.has_particles(), scene.has_outline(&frame));
            let (water, underwater) = (scene.has_water(&frame, target), scene.is_underwater());
            let targets = SceneTargets {
                colour: (post.scene_image(), post.scene_view()),
                depth: (depth_image, depth_view),
            };
            let last_store = if particles || outline || underwater { Store::STORE } else { Store::DONT_CARE };
            let telegraphs = scene.has_telegraphs();
            // The frame's commands are two lists, recorded side by side and run one after the other. The first has
            // what comes before the units: the sky's cube, the shadow map, the wind and the ground (the sky, the
            // terrain and the props). The second has the units, the clutter and everything translucent, in
            // renderings that keep what the first drew. `OPENSTAR_ONE_THREAD=1` records them one after the other.
            post.begin_scene(first);
            // UNDEFINED -> DEPTH_ATTACHMENT_OPTIMAL
            depth_barrier(&device, first, depth_image);
            // The GPU's parts of the first list are marked only when the lists are recorded one after the other: the
            // marks are numbered as they are made. Side by side, its time is counted with the second list's first.
            let in_turn = one_thread();
            let mark_first = |label: &'static str| {
                if let Some(t) = gpu_timer.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).as_mut().filter(|_| in_turn) {
                    t.mark(&device, first, slot, label);
                }
            };
            let before_units = || {
                // The shadow map first: the sky's draws below bind the lighting's set, which names it, and one made
                // anew (`Scene::set_shadows`) has no layout until this has drawn it.
                {
                    let _t = crate::frame_profile::span("  shadow draw");
                    scene.draw_shadows(first, &frame);
                }
                mark_first("gpu shadow map");
                // The sky environment cube the scene's lighting reflects.
                scene.draw_env(first, &frame);
                mark_first("gpu env cube");
                scene.draw_wind(first);
                mark_first("gpu wind");
                let _t = crate::frame_profile::span("  scene draw: ground");
                draw_into(first, Part::Ground, Load::CLEAR, Store::STORE, &mark_first);
                mark_first("gpu scene ground");
            };
            let from_units = || {
                let _t = crate::frame_profile::span("  scene draw");
                if telegraphs {
                    // The ground telegraphs lie on the terrain and props, not on the units.
                    scene.draw_telegraphs(cb, target, &frame, depth_image);
                    gpu_mark("gpu telegraphs");
                    draw(Part::Units, Load::LOAD, Store::STORE);
                    gpu_mark("gpu scene units");
                    scene.cut_telegraphs(cb, target, depth_image);
                    gpu_mark("gpu telegraphs");
                } else {
                    draw(Part::Units, Load::LOAD, Store::STORE);
                    gpu_mark("gpu scene units");
                }
                if water {
                    // The water lies over what is opaque and shows it through, under what is translucent.
                    draw(Part::Clutter, Load::LOAD, Store::STORE);
                    gpu_mark("gpu scene solid");
                    scene.draw_water(cb, target, &frame, targets);
                    gpu_mark("gpu water");
                    draw(Part::Blended, Load::LOAD, last_store);
                } else {
                    draw(Part::Rest, Load::LOAD, last_store);
                }
            };
            if in_turn {
                before_units();
                from_units();
            } else {
                type Job<'a> = Mutex<Option<Box<dyn FnOnce() + Send + 'a>>>;
                let jobs: [Job; 2] = [Mutex::new(Some(Box::new(before_units))), Mutex::new(Some(Box::new(from_units)))];
                crate::workers::run(2, 2, &|i| {
                    let job = jobs[i].lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take();
                    job.expect("each is taken once")();
                });
            }
            if underwater {
                scene.draw_underwater(cb, target, &frame, targets);
                gpu_mark("gpu under water");
            }
            gpu_mark("gpu scene");
            if particles {
                let _t = crate::frame_profile::span("  particles draw");
                scene.draw_particles(cb, target, &frame, post.scene_view(), (depth_image, depth_view));
                gpu_mark("gpu particles");
            }
            if outline {
                scene.draw_outline(cb, target, &frame, post.scene_view(), (depth_image, depth_view));
                gpu_mark("gpu outline");
            }
            if frame.has_overlay() {
                // The passes before may have left the depth to be read; it starts anew.
                depth_restart(&device, cb, depth_image);
                draw(Part::Overlay, Load::LOAD, Store::DONT_CARE);
                gpu_mark("gpu overlay");
            }

            // Bloom, the colour grade and the smoothing write the frame.
            // OPENSTAR_NO_POST=1 skips them all (the scene as drawn).
            let (settings, options) = if std::env::var_os("OPENSTAR_NO_POST").is_some() {
                (openstar_vfs::sky::PostProcess::NEUTRAL, PostOptions::NONE)
            } else {
                (scene.post_process(), post_options)
            };
            post.run(cb, &settings, scene.color_lut(), &options, view, extent, &gpu_mark);
            if telegraphs {
                scene.lay_telegraphs(cb, view, extent);
                gpu_mark("gpu telegraphs");
            }
            scene.draw_screen_effects(cb, view, extent);
        }
        gpu_timer.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// `OPENSTAR_ONE_THREAD=1`: the frame's work is done on one thread, in the old order, to compare.
pub fn one_thread() -> bool {
    static ONE_THREAD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ONE_THREAD.get_or_init(|| std::env::var_os("OPENSTAR_ONE_THREAD").is_some())
}

impl Drop for GfxContext {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            crate::scene::shutdown_uploads(&self.device);
            // Release GPU memory owners BEFORE destroying the device: the scene
            // and egui renderer return their allocations to the allocator, then
            // the allocator frees device memory.
            drop(self.scene.take());
            drop(self.post.take());
            drop(self.ui.take());
            drop(self.grey.take());
            drop(self.egui.take());
            self.destroy_depth();
            drop(self.allocator.take());
            if let Some(t) = self.gpu_timer.take() {
                t.destroy(&self.device);
            }
            self.destroy_swapchain();
            for i in 0..FRAMES_IN_FLIGHT {
                self.device.destroy_semaphore(self.image_available[i], None);
                self.device.destroy_fence(self.in_flight[i], None);
            }
            for &s in &self.render_finished {
                self.device.destroy_semaphore(s, None);
            }
            self.device.destroy_command_pool(self.scene_pool, None);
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

/// Create a host-visible buffer sized to hold one RGBA8 frame for readback.
fn create_readback(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    extent: vk::Extent2D,
) -> Result<(vk::Buffer, Allocation)> {
    let size = (extent.width as vk::DeviceSize) * (extent.height as vk::DeviceSize) * 4;
    let buffer = unsafe {
        device.create_buffer(
            &vk::BufferCreateInfo::default()
                .size(size)
                .usage(vk::BufferUsageFlags::TRANSFER_DST)
                .sharing_mode(vk::SharingMode::EXCLUSIVE),
            None,
        )?
    };
    let requirements = unsafe { device.get_buffer_memory_requirements(buffer) };
    let allocation = crate::gpu_memory::allocate_needed(allocator, &AllocationCreateDesc {
        name: "capture-readback",
        requirements,
        location: MemoryLocation::GpuToCpu,
        linear: true,
        allocation_scheme: gpu_allocator::vulkan::AllocationScheme::GpuAllocatorManaged,
    })?;
    unsafe { device.bind_buffer_memory(buffer, allocation.memory(), allocation.offset())? };
    Ok((buffer, allocation))
}

/// Write a BGRA8 framebuffer (the swapchain's format) to a binary PPM (RGB).
fn write_ppm_bgra(path: &str, bgra: &[u8], extent: vk::Extent2D) {
    let (w, h) = (extent.width as usize, extent.height as usize);
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    out.reserve(w * h * 3);
    for px in bgra.as_chunks::<4>().0.iter().take(w * h) {
        out.push(px[2]); // R (from B-G-R-A)
        out.push(px[1]); // G
        out.push(px[0]); // B
    }
    if let Err(e) = std::fs::write(path, out) {
        log::error!("capture write {path}: {e}");
    }
}

/// Transition the depth image UNDEFINED -> DEPTH_ATTACHMENT_OPTIMAL at the start
/// of a frame (its contents are cleared each pass, so the discard is fine).
/// `count` binary semaphores.
fn create_semaphores(device: &ash::Device, count: usize) -> Result<Vec<vk::Semaphore>> {
    (0..count)
        .map(|_| unsafe { device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None) })
        .collect::<std::result::Result<_, _>>()
        .map_err(Into::into)
}

fn depth_barrier(device: &ash::Device, cb: vk::CommandBuffer, image: vk::Image) {
    let tests = vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS;
    depth_discard(device, cb, image, tests);
}

/// The same within a frame, after passes that read the depth in their shaders.
fn depth_restart(device: &ash::Device, cb: vk::CommandBuffer, image: vk::Image) {
    let tests = vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS;
    depth_discard(device, cb, image, tests | vk::PipelineStageFlags::FRAGMENT_SHADER);
}

/// Makes `image` a depth attachment, what is in it lost, once the stages `after` are done with it.
fn depth_discard(device: &ash::Device, cb: vk::CommandBuffer, image: vk::Image, after: vk::PipelineStageFlags) {
    let barrier = vk::ImageMemoryBarrier::default()
        .old_layout(vk::ImageLayout::UNDEFINED)
        .new_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        // After the previous frame's depth writes (it may still be in flight).
        .src_access_mask(vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE)
        .dst_access_mask(
            vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_READ
                | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE,
        )
        .subresource_range(vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::DEPTH,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        });
    unsafe {
        device.cmd_pipeline_barrier(
            cb,
            after,
            vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[barrier],
        );
    }
}

/// Pick a supported depth-only format for the depth attachment.
fn pick_depth_format(instance: &ash::Instance, physical_device: vk::PhysicalDevice) -> vk::Format {
    for &format in &[vk::Format::D32_SFLOAT, vk::Format::D16_UNORM] {
        let props =
            unsafe { instance.get_physical_device_format_properties(physical_device, format) };
        if props
            .optimal_tiling_features
            .contains(vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT)
        {
            return format;
        }
    }
    vk::Format::D32_SFLOAT
}

/// Create a depth image + view sized to `extent`.
fn create_depth(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    format: vk::Format,
    extent: vk::Extent2D,
) -> Result<(vk::Image, vk::ImageView, Allocation)> {
    let image = unsafe {
        device.create_image(
            &vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(format)
                .extent(vk::Extent3D {
                    width: extent.width.max(1),
                    height: extent.height.max(1),
                    depth: 1,
                })
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT | vk::ImageUsageFlags::SAMPLED)
                .initial_layout(vk::ImageLayout::UNDEFINED),
            None,
        )?
    };
    let requirements = unsafe { device.get_image_memory_requirements(image) };
    let allocation = crate::gpu_memory::allocate_needed(allocator, &AllocationCreateDesc {
        name: "depth",
        requirements,
        location: MemoryLocation::GpuOnly,
        linear: false,
        allocation_scheme: gpu_allocator::vulkan::AllocationScheme::GpuAllocatorManaged,
    })?;
    unsafe { device.bind_image_memory(image, allocation.memory(), allocation.offset())? };

    let view = unsafe {
        device.create_image_view(
            &vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format)
                .subresource_range(vk::ImageSubresourceRange {
                    aspect_mask: vk::ImageAspectFlags::DEPTH,
                    base_mip_level: 0,
                    level_count: 1,
                    base_array_layer: 0,
                    layer_count: 1,
                }),
            None,
        )?
    };
    Ok((image, view, allocation))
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

/// Whether a swapchain made for a window of size `made_for` is to be rebuilt now that it is `now`. The driver's own word
/// (out of date) is not enough: a Wayland surface has no size, so nothing says that the window's has changed, and the
/// picture would be stretched from the old one. A minimised window has no size and keeps what it had.
fn size_changed(made_for: (u32, u32), now: (u32, u32)) -> bool {
    now.0 > 0 && now.1 > 0 && now != made_for
}

#[allow(clippy::too_many_arguments)]
fn create_swapchain(
    swapchain_loader: &ash::khr::swapchain::Device,
    device: &ash::Device,
    surface_loader: &ash::khr::surface::Instance,
    surface: vk::SurfaceKHR,
    physical_device: vk::PhysicalDevice,
    window: &Window,
    vsync: bool,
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

    // Vertical sync waits for the display (FIFO, which every surface has); without it a frame is shown as soon as
    // it is done: mailbox, else immediately (`crate::video`).
    let present_mode = if vsync {
        vk::PresentModeKHR::FIFO
    } else {
        [vk::PresentModeKHR::MAILBOX, vk::PresentModeKHR::IMMEDIATE]
            .into_iter()
            .find(|m| present_modes.contains(m))
            .unwrap_or(vk::PresentModeKHR::FIFO)
    };

    let extent = if caps.current_extent.width != u32::MAX {
        caps.current_extent
    } else {
        let size = window.inner_size();
        vk::Extent2D {
            width: size.width.clamp(caps.min_image_extent.width, caps.max_image_extent.width),
            height: size.height.clamp(caps.min_image_extent.height, caps.max_image_extent.height),
        }
    };

    // What the UI is laid out for (the window's size) beside what is drawn into, for reports of a UI that does not fit.
    let size = window.inner_size();
    log::info!(
        "swapchain {}x{} for a window of {}x{} (scale factor {}, surface {})",
        extent.width,
        extent.height,
        size.width,
        size.height,
        window.scale_factor(),
        if caps.current_extent.width != u32::MAX { "with a size" } else { "without a size" },
    );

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
        .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC)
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

/// The scene target for a frame of `extent` at `lod.renderTargetScale` `scale` ([`crate::graphics`]).
fn scene_extent(extent: vk::Extent2D, scale: f32) -> vk::Extent2D {
    let scale = scale.clamp(0.25, 1.0);
    vk::Extent2D {
        width: ((extent.width as f32 * scale).round() as u32).max(1),
        height: ((extent.height as f32 * scale).round() as u32).max(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_swapchain_follows_the_window_s_size() {
        assert!(!size_changed((1280, 800), (1280, 800)));
        assert!(size_changed((1280, 800), (1920, 1080)));
        assert!(size_changed((1280, 800), (1280, 720)));
        // Minimised, and back from it.
        assert!(!size_changed((1280, 800), (0, 0)));
        assert!(size_changed((0, 0), (1280, 800)));
    }

    #[test]
    fn textures_are_counted_by_their_folders() {
        assert_eq!(memory_kind(r"Art\Prop\Natural\Log\PRP_Log_Color.tex"), "textures of art/prop");
        assert_eq!(memory_kind("ClientData://Art/Terrain/Snow/Snow.tex"), "textures of art/terrain");
        assert_eq!(memory_kind("mesh.vertices"), "mesh.vertices");
    }
}
