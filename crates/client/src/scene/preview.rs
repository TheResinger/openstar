//! The costume windows' models ([`crate::preview`]), each rendered into a texture as big as its window
//! (`FUN_1404ff5b0`), which the UI draws in the window's place (`FUN_1404f6590`): `spec/rules/costume-window.md`.
//!
//! The model stands at the origin and the camera is one it carries, by `ModelCamera.tbl` id. The texture is cleared
//! to nothing, so what is behind the window shows around the model.
//!
//! **PROVISIONAL**: the light. The client's preview scene (`window+0x870`) sets up its own, which is not read; here
//! it is a plain white one from the front, as strong as the mount in a capture of the real Collectibles window shows.

use openstar_lua::openstar_ui::{CostumeData, PreviewDraw, PreviewId};
use openstar_vfs::m3::Camera;

use super::*;
use crate::preview::PreviewModel;

/// `ModelCamera.tbl`: the ids of the cameras costume windows name. The model's own camera has the same id.
const MODEL_CAMERAS: [(&str, u16); 18] = [
    ("Portrait", 1),
    ("Target", 2),
    ("Quest", 3),
    ("Datachron", 4),
    ("Paperdoll", 5),
    ("Cinematic", 6),
    ("FaceEditor", 27),
    ("HoverboardTarget", 48),
    ("Armor_Head", 49),
    ("Armor_Shoulders", 50),
    ("Boots", 51),
    ("Chest", 52),
    ("Gloves", 53),
    ("Pants", 54),
    ("Weapon_Sword2H", 55),
    ("Pistols1H", 56),
    ("Claws", 57),
    ("Psyblade", 58),
];
const PORTRAIT: u16 = 1;

/// The stand every model is shown in, `ModelSequence` 150.
const STAND: u16 = 150;
/// The vertical field of view a model with none of the cameras is looked at with: the portrait cameras' own (20°).
const FRAME_FOV: f32 = 0.349;
/// Frames a window may go undrawn before its model is let go.
const KEEP_FRAMES: u64 = 300;
/// Item matrices the previews' set 3 holds.
const ITEM_CAPACITY: usize = 1024;
/// The largest texture a window gets.
const MAX_SIZE: u32 = 2048;

/// A window's texture and the depth buffer it is rendered with.
struct Target {
    colour: GpuImage,
    depth: GpuImage,
    extent: vk::Extent2D,
    /// Tells it from the ones before it.
    serial: u64,
}

/// What a frame in flight may still use.
enum Retired {
    Model(Box<Character>),
    Target(Target),
}

/// One costume window's model.
struct Preview {
    key: u64,
    character: Character,
    /// A creature model, drawn unculled as in the world.
    creature: bool,
    cameras: Vec<Camera>,
    /// The bounds' centre and radius, standing.
    bounds: (Vec3, f32),
    target: Option<Target>,
    /// The scene time a model that is not animated is held at: when it began its sequence.
    still_ms: f32,
    /// This frame's camera and how the model is turned; `None` when it is not drawn.
    shot: Option<(CameraPose, Mat4)>,
    /// The first of its item matrices in set 3.
    item: u32,
    drawn: u64,
}

/// The scene's costume windows.
pub(super) struct PreviewPass {
    depth_format: vk::Format,
    colour_format: vk::Format,
    windows: HashMap<PreviewId, Preview>,
    /// Set 3 of every preview, with the pool it is allocated from.
    lighting: Option<(SceneLighting, vk::DescriptorPool)>,
    lighting_offset: u32,
    retired: Vec<(u8, Retired)>,
    frame: u64,
    serial: u64,
}

/// The texture of a drawn costume window: its view and what tells it from an older one of the same window.
#[derive(Debug, Clone, Copy)]
pub struct PreviewView {
    pub id: PreviewId,
    pub view: vk::ImageView,
    pub serial: u64,
}

impl PreviewPass {
    pub(super) fn new(colour_format: vk::Format, depth_format: vk::Format) -> PreviewPass {
        PreviewPass {
            depth_format,
            colour_format,
            windows: HashMap::new(),
            lighting: None,
            lighting_offset: 0,
            retired: Vec::new(),
            frame: 0,
            serial: 0,
        }
    }

    pub(super) fn lighting_set(&self) -> Option<vk::DescriptorSet> {
        self.lighting.as_ref().map(|(l, _)| l.set)
    }

    fn retire(&mut self, preview: Preview) {
        self.retired.push((FRAMES_IN_FLIGHT as u8, Retired::Model(Box::new(preview.character))));
        self.retired.extend(preview.target.map(|t| (FRAMES_IN_FLIGHT as u8, Retired::Target(t))));
    }

    /// Free everything. The GPU must be idle.
    pub(super) fn destroy(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        for (_, p) in std::mem::take(&mut self.windows) {
            self.retire(p);
        }
        for (_, r) in std::mem::take(&mut self.retired) {
            free(device, allocator, r);
        }
        if let Some((mut lighting, pool)) = self.lighting.take() {
            free_buffer(device, allocator, &mut lighting.buffer);
            free_buffer(device, allocator, &mut lighting.tables);
            unsafe { device.destroy_descriptor_pool(pool, None) };
        }
    }
}

fn free(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, retired: Retired) {
    match retired {
        Retired::Model(mut c) => destroy_character(device, allocator, &mut c),
        Retired::Target(t) => {
            destroy_image(device, allocator, Some(t.colour));
            destroy_image(device, allocator, Some(t.depth));
        }
    }
}

/// The skinning matrices of a model with no sequence.
fn rest_skin(bones: &[Bone]) -> Vec<Mat4> {
    world_transforms(bones, None).iter().zip(bones).map(|(m, b)| *m * Mat4::from_cols_array(&b.inverse_bind)).collect()
}

/// The light on a preview's creature (a figure's comes from the shader's legacy path).
fn preview_light() -> ModelLighting {
    let mut sh = [[0.0; 3]; SH_COEFFICIENTS];
    // The constant term: 0.5 on every side (the shader's basis value is 0.2820948).
    sh[0] = [0.5 / 0.282_094_8; 3];
    ModelLighting {
        sh,
        dome_sh: [[0.0; 3]; SH_COEFFICIENTS],
        light_dir: LEGACY_LIGHT.to_array(),
        light_colour: [0.8; 3],
        sun_colour: [0.4; 3],
        post: PostProcess::NEUTRAL,
    }
}

/// The camera of a window: the model's own named `camera`, else the one named `fallback`, else its portrait camera
/// (`FUN_140620de0`), which sits on a bone posed as `skin`. The field of view is the camera's, whatever the window's
/// shape: the real client's paper doll measures so. `None` when the model carries none of them.
fn model_camera(cameras: &[Camera], skin: &[Mat4], camera: &str, fallback: &str) -> Option<CameraPose> {
    let named = |name: &str| MODEL_CAMERAS.iter().find(|c| c.0.eq_ignore_ascii_case(name)).map(|c| c.1);
    let ids = [named(camera), named(fallback), Some(PORTRAIT)];
    let camera = ids.into_iter().flatten().find_map(|id| cameras.iter().find(|c| c.id == id && !c.orthographic))?;
    // Placed as `Rig::camera` places one: it looks down its bone's −Z.
    let bone = *skin.get(camera.bone)?;
    let fov_y = camera.fov.first().map(|k| k.1).filter(|f| (0.01..3.0).contains(f)).unwrap_or(FRAME_FOV);
    Some(CameraPose {
        eye: bone.transform_point3(Vec3::ZERO),
        forward: bone.transform_vector3(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z),
        up: bone.transform_vector3(Vec3::Y).normalize_or(Vec3::Y),
        fov_y,
    })
}

/// A camera in front of a model with none of its own, far enough to take its bounding sphere in (`FUN_1401dfee0`
/// frames by the sphere; **PROVISIONAL**: from where and how closely).
fn framing_camera((centre, radius): (Vec3, f32), aspect: f32) -> CameraPose {
    let half = (FRAME_FOV * 0.5).tan() * aspect.min(1.0);
    let distance = radius.max(0.01) / half.atan().sin();
    CameraPose { eye: centre + Vec3::Z * distance, forward: Vec3::NEG_Z, up: Vec3::Y, fov_y: FRAME_FOV }
}

/// The camera brought `zoom` (0 to 1) of the way to the model's centre.
fn zoomed(camera: CameraPose, centre: Vec3, zoom: f32) -> CameraPose {
    let distance = (centre - camera.eye).dot(camera.forward).max(0.0);
    CameraPose { eye: camera.eye + camera.forward * distance * zoom.clamp(0.0, 1.0), ..camera }
}

impl Preview {
    /// Pose the model at scene time `now_ms` as `data` says, and set the camera up.
    fn update(&mut self, data: &CostumeData, aspect: f32, now_ms: f32, slot: usize) {
        let c = &mut self.character;
        let mut skin = match &mut c.animator {
            Some(anim) => {
                let before = anim.current().id;
                let sequences = [data.sequence.unwrap_or(STAND), STAND];
                anim.play(&sequences, now_ms, &HashMap::new(), None, if data.animated { None } else { Some(0.0) });
                if anim.current().id != before {
                    self.still_ms = now_ms;
                }
                let at = if data.animated { now_ms } else { self.still_ms };
                anim.advance(at);
                anim.pose(at)
            }
            None => rest_skin(&c.body_bones),
        };
        let camera = model_camera(&self.cameras, &skin, &data.camera, &data.fallback_camera)
            .unwrap_or_else(|| framing_camera(self.bounds, aspect));
        let camera = zoomed(camera, self.bounds.0, data.zoom);
        let world = Mat4::from_rotation_y(data.turn.to_radians());
        if self.creature {
            billboard_bones(&mut skin, &c.body_bones, world, camera.eye, camera.up);
        }
        write_character_pose(c, &skin, slot);
        for mesh in std::iter::once(&mut c.mesh).chain(c.attachments.iter_mut().map(|a| &mut a.mesh)) {
            mesh.animate_textures(now_ms, slot);
        }
        self.shot = Some((camera, world));
    }

    /// Its meshes and how each is culled, as in the world.
    fn items(&self) -> impl Iterator<Item = (&Mesh, vk::CullModeFlags)> {
        let body = if self.creature { vk::CullModeFlags::NONE } else { vk::CullModeFlags::BACK };
        let pieces = self.character.attachments.iter().map(|a| {
            (&a.mesh, if a.slot == FACE_SLOT { vk::CullModeFlags::NONE } else { vk::CullModeFlags::BACK })
        });
        std::iter::once((&self.character.mesh, body)).chain(pieces)
    }
}

impl Scene {
    /// Which model costume window `id` has uploaded.
    pub fn preview_key(&self, id: PreviewId) -> Option<u64> {
        self.previews.windows.get(&id).map(|p| p.key)
    }

    /// Costume window `id` shows nothing any more.
    pub fn remove_preview(&mut self, id: PreviewId) {
        if let Some(p) = self.previews.windows.remove(&id) {
            self.previews.retire(p);
        }
    }

    /// Give costume window `id` the model `key`, in place of the one it has.
    pub fn set_preview(&mut self, id: PreviewId, key: u64, model: &PreviewModel, fs: &FileSystem) -> Result<()> {
        if self.previews.lighting.is_none() {
            let pool = create_descriptor_pool(&self.device, 4)?;
            let mut lighting = SceneLighting::new(
                &self.device, &self.allocator, pool, self.lighting_set_layout, ITEM_CAPACITY,
                LightingTables::load(fs).as_ref(), &self.env_map, self.texture_sampler,
            )?;
            lighting.solid = true;
            self.previews.lighting = Some((lighting, pool));
        }
        let pool_size = match model {
            PreviewModel::Figure(_) => 64,
            PreviewModel::Creature { model, .. } => world_view::sets_needed(model) + 64,
        };
        let pool = create_descriptor_pool(&self.device, pool_size)?;
        let built = match model {
            PreviewModel::Figure(costume) => self.build_character(costume, Some(fs), pool).map(|c| (c, &costume.body)),
            PreviewModel::Creature { model, textures, pieces } => {
                self.build_creature(model, textures, pieces, fs, pool).map(|c| (c, &**model))
            }
        };
        let (mut character, body) = built.inspect_err(|_| unsafe { self.device.destroy_descriptor_pool(pool, None) })?;
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        if let Some(anim) = &mut character.animator {
            anim.play(&[STAND], now_ms, &HashMap::new(), None, Some(0.0));
        }
        let skin = character.animator.as_ref().map(|a| a.pose(now_ms));
        let (centre, half) = posed_bounds(body, skin.as_deref());
        let old = self.previews.windows.remove(&id);
        let target = old.and_then(|mut old| {
            let target = old.target.take();
            self.previews.retire(old);
            target
        });
        let preview = Preview {
            key,
            creature: matches!(model, PreviewModel::Creature { .. }),
            character,
            cameras: body.cameras.clone(),
            bounds: (centre, half.length()),
            target,
            still_ms: now_ms,
            shot: None,
            item: 0,
            drawn: self.previews.frame,
        };
        log::debug!(
            target: "ui", "costume window {id:?}: model {key:016x}, {} pieces, cameras {:?}, bounds {:?}",
            preview.character.attachments.len(), preview.cameras.iter().map(|c| c.id).collect::<Vec<_>>(), preview.bounds
        );
        self.previews.windows.insert(id, preview);
        Ok(())
    }

    /// A creature's model with the items it holds, as the world draws one ([`Scene::world_add_model`],
    /// [`Scene::world_add_held`]).
    fn build_creature(
        &self,
        model: &Model,
        textures: &crate::world::DecodedTextures,
        pieces: &[crate::costume::Piece],
        fs: &FileSystem,
        pool: vk::DescriptorPool,
    ) -> Result<Character> {
        // Also for a model that has no vertices to skin: a hoverboard stands on an invisible one, whose cameras are
        // on its bones.
        let mut animator = Animator::new(model);
        if let Some(a) = &mut animator {
            a.full_matrices = true;
        }
        let pose = animator.as_ref().map(|a| a.pose(0.0));
        let mesh = build_mesh(
            &self.device, &self.allocator, self.queue, self.command_pool, pool, &self.shared_sets(), model,
            Some(textures as &dyn TextureSource), false, Mat4::IDENTITY, Vec4::ONE, pose.as_deref(), None,
            LayeredMaterials::All, None,
        )?;
        let skin = pose.unwrap_or_else(|| rest_skin(&model.bones));
        let mut attachments = Vec::new();
        for piece in pieces {
            let Some(id) = piece.anchor else { continue };
            let Some(anchor) = model.attachment(id).and_then(|a| attachment_anchor(&model.bones, a.bone)) else {
                log::debug!(target: "ui", "costume window: no attachment {id} for slot {}", piece.slot);
                continue;
            };
            let bones = piece.model.bones.len().max(1);
            let init = anchored_skin(anchor, bones, &skin);
            let mesh = self.build_character_mesh(&piece.model, Some(&init), None, Some(fs), pool)?;
            attachments.push(Attachment { mesh, slot: piece.slot, driver: vec![None; bones], anchor: Some(anchor) });
        }
        Ok(Character {
            mesh,
            animator,
            body_bones: model.bones.clone(),
            attachments,
            skin_atlas: None,
            armor_atlas: None,
            descriptor_pool: pool,
        })
    }

    /// Set the costume windows drawn this frame up for [`Scene::draw_previews`]: their textures, poses and cameras,
    /// and hand their textures back. Call once a frame, after the wait for frame slot `slot`.
    pub fn prepare_previews(&mut self, slot: usize, draws: &[PreviewDraw]) -> Vec<PreviewView> {
        let (device, allocator) = (self.device.clone(), self.allocator.clone());
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        let pass = &mut self.previews;
        pass.frame += 1;
        for (left, r) in std::mem::take(&mut pass.retired) {
            if left <= 1 {
                free(&device, &allocator, r);
            } else {
                pass.retired.push((left - 1, r));
            }
        }
        let frame = pass.frame;
        let gone: Vec<PreviewId> =
            pass.windows.iter().filter(|(_, p)| frame - p.drawn > KEEP_FRAMES).map(|(&id, _)| id).collect();
        for id in gone {
            if let Some(p) = pass.windows.remove(&id) {
                pass.retire(p);
            }
        }
        let mut views = Vec::new();
        let mut worlds = Vec::new();
        for p in pass.windows.values_mut() {
            p.shot = None;
        }
        for d in draws {
            let extent = vk::Extent2D { width: d.width.clamp(1, MAX_SIZE), height: d.height.clamp(1, MAX_SIZE) };
            let Some(p) = pass.windows.get_mut(&d.id) else { continue };
            p.drawn = frame;
            if p.target.as_ref().is_none_or(|t| t.extent != extent) {
                pass.serial += 1;
                match new_target(&device, &allocator, (pass.colour_format, pass.depth_format), extent, pass.serial) {
                    Ok(t) => {
                        let old = p.target.replace(t);
                        pass.retired.extend(old.map(|t| (FRAMES_IN_FLIGHT as u8, Retired::Target(t))));
                    }
                    Err(e) => {
                        log::warn!(target: "ui", "costume window: {e:#}");
                        continue;
                    }
                }
            }
            let items = 1 + p.character.attachments.len();
            if worlds.len() + items > ITEM_CAPACITY {
                continue;
            }
            p.update(&d.costume, extent.width as f32 / extent.height as f32, now_ms, slot);
            p.item = worlds.len() as u32;
            worlds.extend(std::iter::repeat_n(p.shot.as_ref().map_or(Mat4::IDENTITY, |s| s.1), items));
            views.extend(p.target.as_ref().map(|t| PreviewView { id: d.id, view: t.colour.view, serial: t.serial }));
        }
        if let (Some((lighting, _)), false) = (&mut pass.lighting, worlds.is_empty()) {
            pass.lighting_offset = lighting.write(&preview_light(), &worlds, slot);
        }
        views
    }

    /// Render the costume windows set up this frame into their textures, outside any rendering pass and before the
    /// UI samples them.
    pub fn draw_previews(&self, cb: vk::CommandBuffer) {
        let Some((lighting, _)) = &self.previews.lighting else { return };
        for p in self.previews.windows.values() {
            let (Some((camera, world)), Some(target)) = (&p.shot, &p.target) else { continue };
            unsafe { self.draw_preview(cb, p, target, camera, *world, (lighting.set, self.previews.lighting_offset)) };
        }
    }

    unsafe fn draw_preview(
        &self,
        cb: vk::CommandBuffer,
        p: &Preview,
        target: &Target,
        camera: &CameraPose,
        world: Mat4,
        lighting: (vk::DescriptorSet, u32),
    ) {
        let device = &self.device;
        let range = |aspect| vk::ImageSubresourceRange {
            aspect_mask: aspect,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        };
        texture_barrier(
            device, cb, target.colour.image, range(vk::ImageAspectFlags::COLOR),
            vk::ImageLayout::UNDEFINED, vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            vk::AccessFlags::empty(), vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
            vk::PipelineStageFlags::FRAGMENT_SHADER, vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
        );
        let depth_stages = vk::PipelineStageFlags::EARLY_FRAGMENT_TESTS | vk::PipelineStageFlags::LATE_FRAGMENT_TESTS;
        let depth_access =
            vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_READ | vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE;
        texture_barrier(
            device, cb, target.depth.image, range(vk::ImageAspectFlags::DEPTH),
            vk::ImageLayout::UNDEFINED, vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL,
            vk::AccessFlags::DEPTH_STENCIL_ATTACHMENT_WRITE, depth_access, depth_stages, depth_stages,
        );
        let colour = [vk::RenderingAttachmentInfo::default()
            .image_view(target.colour.view)
            .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .clear_value(vk::ClearValue { color: vk::ClearColorValue { float32: [0.0; 4] } })];
        let depth = vk::RenderingAttachmentInfo::default()
            .image_view(target.depth.view)
            .image_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::DONT_CARE)
            .clear_value(vk::ClearValue { depth_stencil: vk::ClearDepthStencilValue { depth: 1.0, stencil: 0 } });
        let area = vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent: target.extent };
        device.cmd_begin_rendering(
            cb,
            &vk::RenderingInfo::default()
                .render_area(area)
                .layer_count(1)
                .color_attachments(&colour)
                .depth_attachment(&depth),
        );
        device.cmd_bind_descriptor_sets(
            cb, vk::PipelineBindPoint::GRAPHICS, self.pipeline_layout, 3, &[lighting.0], &[lighting.1],
        );
        set_viewport(device, cb, target.extent);
        let aspect = target.extent.width as f32 / target.extent.height as f32;
        let reach = (camera.eye - p.bounds.0).length() + p.bounds.1;
        let far = (reach * 2.0).max(10.0);
        let proj = Mat4::perspective_rh(camera.fov_y, aspect, far * 0.0005, far);
        let mvp = proj * camera.view() * world;
        let eye = world.inverse().transform_point3(camera.eye);
        let forward = Mat3::from_mat4(world).transpose() * camera.forward;
        for blend in Blend::DRAW_ORDER {
            for (i, (mesh, cull)) in p.items().enumerate() {
                self.draw_mesh(
                    cb, mesh, mvp, Some((eye, forward)), LEGACY_LIGHT, false, cull, blend, p.item + i as u32, None, None,
                );
            }
        }
        device.cmd_end_rendering(cb);
        texture_barrier(
            device, cb, target.colour.image, range(vk::ImageAspectFlags::COLOR),
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE, vk::AccessFlags::SHADER_READ,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT, vk::PipelineStageFlags::FRAGMENT_SHADER,
        );
    }
}

fn new_target(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    (colour, depth): (vk::Format, vk::Format),
    extent: vk::Extent2D,
    serial: u64,
) -> Result<Target> {
    use vk::{ImageAspectFlags as Aspect, ImageUsageFlags as Usage};
    let colour = attachment_image(
        device, allocator, colour, extent, Usage::COLOR_ATTACHMENT | Usage::SAMPLED, Aspect::COLOR, "preview.colour",
    )?;
    let depth =
        attachment_image(device, allocator, depth, extent, Usage::DEPTH_STENCIL_ATTACHMENT, Aspect::DEPTH, "preview.depth");
    match depth {
        Ok(depth) => Ok(Target { colour, depth, extent, serial }),
        Err(e) => {
            destroy_image(device, allocator, Some(colour));
            Err(e)
        }
    }
}

/// A single-mip image to render into.
fn attachment_image(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    format: vk::Format,
    extent: vk::Extent2D,
    usage: vk::ImageUsageFlags,
    aspect: vk::ImageAspectFlags,
    name: &str,
) -> Result<GpuImage> {
    let image = unsafe {
        device.create_image(
            &vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(format)
                .extent(vk::Extent3D { width: extent.width, height: extent.height, depth: 1 })
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(usage)
                .initial_layout(vk::ImageLayout::UNDEFINED),
            None,
        )?
    };
    let requirements = unsafe { device.get_image_memory_requirements(image) };
    let allocation = allocator
        .lock()
        .unwrap()
        .allocate(&AllocationCreateDesc {
            name,
            requirements,
            location: MemoryLocation::GpuOnly,
            linear: false,
            allocation_scheme: gpu_allocator::vulkan::AllocationScheme::GpuAllocatorManaged,
        })
        .map_err(|e| anyhow!("allocate {name}: {e}"))?;
    unsafe { device.bind_image_memory(image, allocation.memory(), allocation.offset())? };
    let view = unsafe {
        device.create_image_view(
            &vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format)
                .subresource_range(vk::ImageSubresourceRange {
                    aspect_mask: aspect,
                    base_mip_level: 0,
                    level_count: 1,
                    base_array_layer: 0,
                    layer_count: 1,
                }),
            None,
        )?
    };
    Ok(GpuImage { image, view, allocation: Some(allocation) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(id: u16, bone: usize) -> Camera {
        Camera {
            id, bone, aspect: 1.0, fov: vec![(0, 0.1 * f32::from(id))], orthographic: false, ortho_size: 0.1, near: 0.01,
            far: 100.0,
        }
    }

    #[test]
    fn a_window_looks_through_the_models_camera_of_its_name() {
        // The Human male's paper doll camera: 7.3 m in front of the figure, at 1.196 m.
        let skin = [Mat4::IDENTITY, Mat4::from_translation(Vec3::new(0.0, 1.196, 7.3)), Mat4::from_rotation_y(1.0)];
        let cameras = [camera(1, 0), camera(5, 1), camera(2, 2)];
        let fov = |name, fallback| model_camera(&cameras, &skin, name, fallback).unwrap().fov_y;
        let paperdoll = model_camera(&cameras, &skin, "Paperdoll", "").unwrap();
        assert_eq!(paperdoll.eye, Vec3::new(0.0, 1.196, 7.3));
        assert!((paperdoll.forward - Vec3::NEG_Z).length() < 1e-6 && (paperdoll.up - Vec3::Y).length() < 1e-6);
        assert!((fov("Target", "") - 0.2).abs() < 1e-6);
        // The model has no Datachron camera: the fallback's, then the portrait's.
        assert!((fov("Datachron", "target") - 0.2).abs() < 1e-6);
        assert!((fov("Datachron", "") - 0.1).abs() < 1e-6);
        assert!((fov("NoSuchCamera", "") - 0.1).abs() < 1e-6);
        assert!(model_camera(&cameras[1..2], &skin, "Target", "").is_none());
    }

    #[test]
    fn a_model_with_no_camera_is_framed_by_its_sphere() {
        for aspect in [0.5f32, 1.0, 2.0] {
            let bounds = (Vec3::new(1.0, 2.0, 3.0), 1.5);
            let c = framing_camera(bounds, aspect);
            let clip = Mat4::perspective_rh(c.fov_y, aspect, 0.1, 100.0) * c.view();
            // The sphere's silhouette touches the narrower side of the window.
            let half = (c.fov_y * 0.5).tan() * aspect.min(1.0);
            let distance = (c.eye - bounds.0).length();
            assert!((distance * half.atan().sin() - bounds.1).abs() < 1e-4);
            let centre = clip.project_point3(bounds.0);
            assert!(centre.x.abs() < 1e-5 && centre.y.abs() < 1e-5);
        }
    }

    #[test]
    fn zooming_brings_the_camera_nearer_along_its_view() {
        let c = framing_camera((Vec3::ZERO, 1.0), 1.0);
        let near = zoomed(c, Vec3::ZERO, 0.5);
        assert!((near.eye.z - c.eye.z * 0.5).abs() < 1e-4);
        assert_eq!(zoomed(c, Vec3::ZERO, 0.0).eye, c.eye);
    }
}
