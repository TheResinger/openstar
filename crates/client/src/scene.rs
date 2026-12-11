//! Real-time 3D scene renderer: the login planet in its skybox.
//!
//! This is the first slice of Openstar's world renderer. It draws the Nexus
//! planet ([`openstar_vfs::m3::Model`]) inside the login skybox (a set of star /
//! nebula / distant-planet meshes named by a [`openstar_vfs::sky::Sky`]), with a
//! perspective camera and per-submesh textures. Vulkan 1.3 dynamic rendering lets
//! it compose with the existing egui pass in [`crate::renderer`] (3D first, into
//! a depth-tested colour+depth pass; egui second, loading the same colour image).
//!
//! The skybox meshes are drawn first, centred on the camera and unlit (emissive),
//! with no depth; then the planet is drawn depth-tested on top. Within each mesh
//! submeshes are grouped by material blend (opaque / alpha / additive).
//!
//! Shaders are authored in WGSL and compiled to SPIR-V at startup with `naga`,
//! so the build needs no external shader toolchain.

use anyhow::{anyhow, Result};
use ash::vk;
use glam::{Mat3, Mat4, Quat, Vec3, Vec4};
use gpu_allocator::vulkan::{Allocation, AllocationCreateDesc, Allocator};
use gpu_allocator::MemoryLocation;
use crate::costume::Costume;
use openstar_vfs::m3::{Bone, Model};
use openstar_vfs::{sky::Sky, FileSystem};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const SHADER_WGSL: &str = include_str!("scene.wgsl");

/// The login skybox. This is the sky the login map (World 1559,
/// `Map\CharacterSelectionLighting`) assigns at the login viewpoint — resolved
/// via its `.area` chunks' sky ids → `WorldSky.tbl` id 467. Starfields, the
/// Halon Ring plasma fields, a nebula and a small sun.
const LOGIN_SKY: &str = "ClientData://Sky/Planets_Character_Login.sky";

/// The authentic login camera rig (Login.lua: `Camera_Login.m3` + `Animate`).
const LOGIN_CAMERA: &str = "ClientData://Art/Cinematics/Zones/Login/Camera_Login.m3";

/// Vertical field of view for the login camera.
const FOV_Y: f32 = 45.0;

/// Time of day (seconds since midnight) at which we sample the sky's per-model
/// placement tracks. Noon is the reference's default game clock.
const NOON_SECONDS: u32 = 43_200;

/// How far the camera sits from the planet, in planet radii. Frames the planet
/// large and central as a login backdrop.
const FRAMING_RADII: f32 = 1.8;

/// The `BodyFace` customization slot (`ItemSlot.tbl`), i.e. the head piece. It is
/// drawn without back-face culling because its eye submesh is wound opposite the
/// skin, so neither single cull mode suits the whole piece.
const FACE_SLOT: u16 = 25;

/// A GPU vertex: position, normal, uv, then the skin (four bone indices + four
/// weights) — 56 bytes, matching the WGSL inputs. Static meshes set bone 0 with
/// weight 1 so skinning reduces to identity.
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuVertex {
    position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
    bone_indices: [u16; 4],
    bone_weights: [f32; 4],
}

/// Push constants: the combined model-view-projection matrix, a world-space
/// light direction (xyz; w = 1 marks an unlit/emissive mesh), and an RGBA tint
/// multiplied into the sampled texture.
#[repr(C)]
#[derive(Clone, Copy)]
struct PushConstants {
    mvp: [f32; 16],
    light_dir: [f32; 4],
    tint: [f32; 4],
    /// Per-draw material params: x = alpha-test cutoff (0 = none), y = 1 when
    /// opacity comes from the texture alpha (else alpha is 1), z = 1 to invert it,
    params: [f32; 4],
    /// Glow: x = source (0 constant, 1 texture alpha, 2 texture alpha inverted),
    /// y = scale (the constant itself for source 0), z = 1 when the output must be
    /// premultiplied (the alpha pass, whose blend takes colour as ONE).
    glow: [f32; 4],
}

/// How a submesh's material composites with what's already drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Blend {
    /// Writes depth (scene) / no blend.
    Opaque,
    /// `src.a` over.
    Alpha,
    /// Additive (city lights, atmosphere glow, stars).
    Additive,
}

impl Blend {
    /// Classify an M3 material blend value (see `M3Material` blend constants).
    fn from_material(blend: u32) -> Blend {
        match blend {
            0 | 1 => Blend::Opaque,            // opaque / alpha-test
            3 | 4 | 9 | 10 => Blend::Additive, // additive variants
            _ => Blend::Alpha,                 // 2 (alpha) and other translucent modes
        }
    }
}

/// One draw range with the descriptor set (texture) it uses.
struct DrawCall {
    first_index: u32,
    index_count: u32,
    /// Added to every index: M3 submesh indices are local to the submesh's
    /// first vertex, so each draw offsets into the shared vertex buffer.
    vertex_offset: i32,
    descriptor_set: vk::DescriptorSet,
    /// Material params pushed with this draw (see [`PushConstants::params`]).
    params: [f32; 4],
    /// Glow source and scale (see [`PushConstants::glow`]).
    glow: [f32; 2],
    /// Material is two-sided: drawn with culling off.
    two_sided: bool,
}

/// A GPU buffer plus its allocation.
pub(crate) struct GpuBuffer {
    pub(crate) buffer: vk::Buffer,
    pub(crate) allocation: Option<Allocation>,
}

/// A GPU image plus its view and allocation.
struct GpuImage {
    image: vk::Image,
    view: vk::ImageView,
    allocation: Option<Allocation>,
}

/// One uploaded model: its geometry buffers, owned textures, and draws grouped
/// by blend. Freed explicitly via [`Mesh::destroy`].
struct Mesh {
    vertex_buffer: GpuBuffer,
    index_buffer: GpuBuffer,
    textures: Vec<GpuImage>,
    opaque_draws: Vec<DrawCall>,
    alpha_draws: Vec<DrawCall>,
    additive_draws: Vec<DrawCall>,
    /// A camera-facing sprite (e.g. the sun): its flat quad is re-oriented each
    /// frame to face the camera, pivoting about [`anchor`](Self::anchor).
    billboard: bool,
    /// Model-space centre of the mesh (its AABB centre), the billboard pivot.
    anchor: Vec3,
    /// Placement rotation from the `.sky` model's sampled direction (identity
    /// for the planet and for untracked models). Applied before the sky view.
    rotation: Mat4,
    /// Time-of-day tint from the `.sky` model's track (white for the planet and
    /// for untracked models), multiplied into the material colour.
    tint: Vec4,
    /// Per-bone skinning matrices (set 1). Skinned meshes own a buffer sized to
    /// their skeleton; static meshes reference the scene's shared identity skin.
    skin_set: vk::DescriptorSet,
    /// The skin buffer, when this mesh owns one (skinned). `None` = shared.
    skin_buffer: Option<GpuBuffer>,
}

/// Free a standalone [`GpuImage`] (one not owned by a [`Mesh`]'s texture list),
/// such as the character skin atlas. A no-op for `None`.
fn destroy_image(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, image: Option<GpuImage>) {
    if let Some(mut img) = image {
        unsafe {
            device.destroy_image_view(img.view, None);
            device.destroy_image(img.image, None);
        }
        if let Some(a) = img.allocation.take() {
            let _ = allocator.lock().unwrap().free(a);
        }
    }
}

/// Free a staged character's GPU objects: its meshes, skin atlas, and its own
/// descriptor pool (which releases every set allocated for it).
fn destroy_character(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, c: &mut Character) {
    c.mesh.destroy(device, allocator);
    for att in &mut c.attachments {
        att.mesh.destroy(device, allocator);
    }
    destroy_image(device, allocator, c.skin_atlas.take());
    unsafe { device.destroy_descriptor_pool(c.descriptor_pool, None) };
}

impl Mesh {
    fn destroy(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        unsafe {
            let mut alloc = allocator.lock().unwrap();
            for tex in &mut self.textures {
                device.destroy_image_view(tex.view, None);
                device.destroy_image(tex.image, None);
                if let Some(a) = tex.allocation.take() {
                    let _ = alloc.free(a);
                }
            }
            device.destroy_buffer(self.vertex_buffer.buffer, None);
            if let Some(a) = self.vertex_buffer.allocation.take() {
                let _ = alloc.free(a);
            }
            device.destroy_buffer(self.index_buffer.buffer, None);
            if let Some(a) = self.index_buffer.allocation.take() {
                let _ = alloc.free(a);
            }
            if let Some(skin) = &mut self.skin_buffer {
                device.destroy_buffer(skin.buffer, None);
                if let Some(a) = skin.allocation.take() {
                    let _ = alloc.free(a);
                }
            }
        }
    }
}

/// The six pipelines: {scene, sky} × {opaque, alpha, additive}. Scene pipelines
/// depth-test (and opaque writes depth); sky pipelines ignore depth entirely.
struct Pipelines {
    scene_opaque: vk::Pipeline,
    scene_alpha: vk::Pipeline,
    scene_additive: vk::Pipeline,
    sky_opaque: vk::Pipeline,
    sky_alpha: vk::Pipeline,
    sky_additive: vk::Pipeline,
}

impl Pipelines {
    fn for_blend(&self, sky: bool, blend: Blend) -> vk::Pipeline {
        match (sky, blend) {
            (false, Blend::Opaque) => self.scene_opaque,
            (false, Blend::Alpha) => self.scene_alpha,
            (false, Blend::Additive) => self.scene_additive,
            (true, Blend::Opaque) => self.sky_opaque,
            (true, Blend::Alpha) => self.sky_alpha,
            (true, Blend::Additive) => self.sky_additive,
        }
    }
}

/// The authentic login camera, driven by `Camera_Login.m3`'s animated bone
/// gimbal. The rig is a short chain of bones whose world transform at the leaf
/// gives the camera eye and orientation; sampling it over the looping sequence
/// reproduces the gentle floating motion of the real login screen.
///
/// The rig is authored for the login *map*'s world space, so its motion is
/// retargeted onto our hero planet: the rig's reference focus (where it looks at
/// t = 0) maps to the planet centre, and the rig's eye-to-focus distance scales
/// to a comfortable framing distance. This keeps the authored sway and roll
/// while keeping the planet framed, without needing the full map layout.
struct CameraRig {
    bones: Vec<Bone>,
    /// Index of the leaf bone that carries the camera.
    camera_bone: usize,
    /// Loop length of the sequence, in milliseconds.
    loop_ms: f32,
    /// The point the rig looks at on the forward ray at t = 0 (rig space).
    rig_focus: Vec3,
    /// Eye-to-focus distance at t = 0 (rig space), the rig's natural scale.
    focus_dist: f32,
}

impl CameraRig {
    /// Build a rig from a parsed camera model, or `None` if it has no animated
    /// bones (nothing to drive the camera with).
    fn from_model(model: &Model) -> Option<CameraRig> {
        let bones = &model.bones;
        let animated = bones
            .iter()
            .any(|b| b.rotation.len() > 1 || b.translation.len() > 1);
        if bones.is_empty() || !animated {
            return None;
        }

        // The camera is the leaf: a bone that is no other bone's parent.
        let parents: HashSet<usize> = bones.iter().filter_map(|b| b.parent).collect();
        let camera_bone = (0..bones.len())
            .rev()
            .find(|i| !parents.contains(i))
            .unwrap_or(bones.len() - 1);

        // Loop length: the first looping sequence, else the latest keyframe.
        let anim_loop = model
            .animations
            .iter()
            .find(|a| a.loops() && a.duration_ms() > 0)
            .map(|a| a.duration_ms());
        let max_key = bones
            .iter()
            .flat_map(|b| {
                b.rotation
                    .iter()
                    .map(|k| k.0)
                    .chain(b.translation.iter().map(|k| k.0))
            })
            .max()
            .unwrap_or(0);
        let loop_ms = anim_loop.unwrap_or(max_key).max(1) as f32;

        let mut rig = CameraRig {
            bones: bones.clone(),
            camera_bone,
            loop_ms,
            rig_focus: Vec3::ZERO,
            focus_dist: 1.0,
        };

        // Reference frame at t = 0: look along the forward ray and treat the
        // point at the eye's own distance from the origin as the focus.
        let (eye0, fwd0, _up0) = rig.sample_rig(0.0);
        rig.focus_dist = eye0.length().max(1.0);
        rig.rig_focus = eye0 + fwd0 * rig.focus_dist;
        Some(rig)
    }

    /// Sample the leaf bone's world transform at `t_ms`, returning
    /// `(eye, forward, up)` in rig space.
    fn sample_rig(&self, t_ms: f32) -> (Vec3, Vec3, Vec3) {
        // World transform per bone (parents precede children in these files).
        let mut world: Vec<(Vec3, Quat)> = Vec::with_capacity(self.bones.len());
        for bone in &self.bones {
            let local_t = sample_vec3(&bone.translation, t_ms);
            let local_r = sample_quat(&bone.rotation, t_ms);
            let (pos, rot) = match bone.parent.and_then(|p| world.get(p)) {
                Some(&(ppos, prot)) => (ppos + prot * local_t, prot * local_r),
                None => (local_t, local_r),
            };
            world.push((pos, rot));
        }
        let (eye, rot) = world[self.camera_bone];
        let basis = Mat3::from_quat(rot);
        // Bone convention: -Z forward, +Y up (verified against the login rig).
        (eye, basis * Vec3::NEG_Z, basis * Vec3::Y)
    }

    /// The view matrix at elapsed time `secs`, framing a planet at `center`
    /// with the given `radius`.
    fn view(&self, secs: f32, center: Vec3, radius: f32) -> (Mat4, Vec3, Vec3) {
        let t_ms = (secs * 1000.0).rem_euclid(self.loop_ms);
        let (eye_rig, fwd, up) = self.sample_rig(t_ms);
        let framing = radius * FRAMING_RADII;
        let scale = framing / self.focus_dist;
        let eye = center + (eye_rig - self.rig_focus) * scale;
        (Mat4::look_at_rh(eye, eye + fwd, up), fwd, up)
    }
}

/// Sample a `Float3` keyframe track at `t_ms` (linear, clamped at the ends).
fn sample_vec3(track: &[(u32, [f32; 3])], t_ms: f32) -> Vec3 {
    match track {
        [] => Vec3::ZERO,
        [single] => Vec3::from_array(single.1),
        _ => {
            let (i, f) = track_segment(track.iter().map(|k| k.0), t_ms);
            Vec3::from_array(track[i].1).lerp(Vec3::from_array(track[i + 1].1), f)
        }
    }
}

/// Sample a quaternion keyframe track at `t_ms` (slerp, clamped at the ends).
fn sample_quat(track: &[(u32, [f32; 4])], t_ms: f32) -> Quat {
    match track {
        [] => Quat::IDENTITY,
        [single] => quat_of(single.1),
        _ => {
            let (i, f) = track_segment(track.iter().map(|k| k.0), t_ms);
            quat_of(track[i].1).slerp(quat_of(track[i + 1].1), f)
        }
    }
}

/// A stored quaternion, normalized (int16/16384 values are only near-unit).
fn quat_of(q: [f32; 4]) -> Quat {
    Quat::from_xyzw(q[0], q[1], q[2], q[3]).normalize()
}

/// Build an MVP for a camera-facing billboard sprite under the rotation-only sky
/// view. The sprite's `anchor` keeps its rotated view-space position, but each
/// vertex's in-plane offset from the anchor (the quad is authored in model XY) is
/// applied straight in view space, so the quad always faces the camera at its
/// authored size. (`view_rot` has no translation, so it rotates the anchor only.)
fn billboard_mvp(proj: Mat4, view_rot: Mat4, anchor: Vec3) -> Mat4 {
    let view_anchor = view_rot.transform_point3(anchor);
    // model-view: linear part diag(1, 1, 0) screen-aligns the XY offset; the
    // translation restores the anchor's view-space position.
    let t = view_anchor - Vec3::new(anchor.x, anchor.y, 0.0);
    let model_view = Mat4::from_cols(
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 1.0, 0.0, 0.0),
        Vec4::ZERO,
        Vec4::new(t.x, t.y, t.z, 1.0),
    );
    proj * model_view
}

/// The placement rotation a `.sky` model gets from its sampled direction
/// (`elevation`/`azimuth` in degrees). Mirrors the reference's
/// `SkyLighting.ModelRotation` fed into a Godot `Basis` whose columns are that
/// matrix's rows, reproduced here directly as a glam column-major rotation.
fn sky_model_rotation(elevation: f32, azimuth: f32) -> Mat4 {
    let (sa, ca) = elevation.to_radians().sin_cos();
    let (sb, cb) = azimuth.to_radians().sin_cos();
    let cols = Mat3::from_cols(
        Vec3::new(cb, 0.0, -sb),
        Vec3::new(sb * sa, ca, cb * sa),
        Vec3::new(sb * ca, -sa, cb * ca),
    );
    Mat4::from_mat3(cols)
}

/// Find the keyframe segment containing `t_ms`: the index of the key at or
/// before `t_ms` and the `[0, 1]` blend to the next key.
fn track_segment(times: impl Iterator<Item = u32>, t_ms: f32) -> (usize, f32) {
    let times: Vec<f32> = times.map(|t| t as f32).collect();
    if t_ms <= times[0] {
        return (0, 0.0);
    }
    let last = times.len() - 1;
    if t_ms >= times[last] {
        return (last - 1, 1.0);
    }
    let mut i = 0;
    while i + 1 < last && times[i + 1] <= t_ms {
        i += 1;
    }
    let span = times[i + 1] - times[i];
    let f = if span > 0.0 { (t_ms - times[i]) / span } else { 0.0 };
    (i, f)
}

/// A character standing on the character-select stage: its skinned body mesh,
/// the animator looping its idle, the costume pieces attached to the body
/// skeleton (head/eyes/hair/…), and the posed bounds used to frame the camera.
struct Character {
    mesh: Mesh,
    animator: Option<Animator>,
    /// The body's bones, kept so attachments can be driven even when the body
    /// has no animator (posed at bind).
    body_bones: Vec<Bone>,
    /// Costume pieces riding the body skeleton (face, eyes, hair, …).
    attachments: Vec<Attachment>,
    /// Per body bone: whether it's a soft-body "dangle" bone (tail/hair/cloth) held
    /// at bind. Empty when the model has no physics. See [`dangle_bones`].
    dangle: Vec<bool>,
    /// Centre of the standing (posed) figure, in model space.
    center: Vec3,
    /// Half-extents of the standing figure per axis; the largest is its height.
    extents: Vec3,
    /// The composited skin atlas texture, bound by the body and every piece. Owned
    /// here (not by any one mesh) and freed when the character leaves the stage.
    skin_atlas: Option<GpuImage>,
    /// This character's own descriptor pool (atlas + skin + any embedded-texture
    /// sets). Destroying it frees every set at once when the character leaves the
    /// stage, so switching characters never exhausts the scene's shared pool.
    descriptor_pool: vk::DescriptorPool,
}

/// A costume piece attached to the body skeleton. The piece is a skinned model
/// with its OWN skeleton that shares some bone ids with the body (see
/// `CHARACTER_CUSTOMIZATION.md`): those shared bones are driven by the body's
/// animated pose, so the piece rides the body; the piece's own bones (e.g. a
/// head's facial bones) hang off them at their bind offset.
struct Attachment {
    mesh: Mesh,
    /// The body customization slot this piece fills (`ItemSlot` id), used to pick a
    /// per-piece cull mode (the face/head is drawn unculled so its eye submesh,
    /// wound opposite the skin, still renders).
    slot: u16,
    /// For each piece bone, the body bone index whose skinning matrix drives it:
    /// the bone's own shared id if it has one, else its nearest ancestor's. `None`
    /// for a piece bone with no shared ancestor (stays at its bind position).
    /// The piece is authored directly in the body's bind-world space, so applying
    /// the body bone's skinning matrix (`world_pose · body_inverse_bind`) moves the
    /// piece's vertices from bind to posed world exactly as it moves the body.
    driver: Vec<Option<usize>>,
}

pub struct Scene {
    device: ash::Device,
    allocator: Arc<Mutex<Allocator>>,
    /// Kept so a character mesh can be built after construction (`set_character`).
    queue: vk::Queue,
    command_pool: vk::CommandPool,

    pipelines: Pipelines,
    pipeline_layout: vk::PipelineLayout,
    set_layout: vk::DescriptorSetLayout,
    skin_set_layout: vk::DescriptorSetLayout,
    descriptor_pool: vk::DescriptorPool,
    sampler: vk::Sampler,

    /// Shared white 1×1 fallback (used when a texture is missing).
    white: GpuImage,
    /// Descriptor set for the white fallback, reused when building a character.
    white_set: vk::DescriptorSet,
    /// Shared single-identity skin buffer that static meshes bind (set 1).
    identity_skin: GpuBuffer,
    /// Descriptor set for the identity skin, reused when building a character.
    identity_skin_set: vk::DescriptorSet,

    planet: Mesh,
    skybox: Vec<Mesh>,

    /// Radius / centre of the planet's bounds, for framing the camera.
    radius: f32,
    center: Vec3,
    /// The authentic login camera rig, if `Camera_Login.m3` loaded; otherwise
    /// `draw` falls back to a slow generic orbit.
    camera: Option<CameraRig>,
    start: Instant,
    /// The selected character shown on the char-select stage, if any. When set,
    /// the camera frames it (front, upright) instead of orbiting the planet.
    character: Option<Character>,
    /// User-controlled turntable angle (radians) for the character on the stage:
    /// click-and-drag on the viewport spins the figure about its vertical axis,
    /// as the live client's paper doll does. Reset to 0 (front-facing) whenever
    /// the character changes. See [`Scene::rotate_character`].
    turntable_yaw: f32,
    /// Drives the hero's idle animation each frame (into `planet.skin_buffer`),
    /// when the hero is skinned and has a loopable sequence. `None` leaves the
    /// hero at whatever static pose it was built with (bind pose, or a frozen
    /// `OPENSTAR_POSE_MS`).
    animator: Option<Animator>,
}

impl Scene {
    /// Build the scene: the planet plus the login skybox, uploading geometry and
    /// textures. `fs` supplies textures and the skybox models; missing textures
    /// fall back to white and a missing skybox is simply skipped.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        queue: vk::Queue,
        command_pool: vk::CommandPool,
        color_format: vk::Format,
        depth_format: vk::Format,
        planet_model: &Model,
        fs: Option<&FileSystem>,
    ) -> Result<Scene> {
        let (vs_module, fs_module) = compile_shaders(device)?;

        // --- descriptor set layout: sampled image (0) + sampler (1) ---------
        let bindings = [
            vk::DescriptorSetLayoutBinding::default()
                .binding(0)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
            vk::DescriptorSetLayoutBinding::default()
                .binding(1)
                .descriptor_type(vk::DescriptorType::SAMPLER)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT),
        ];
        let set_layout = unsafe {
            device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                None,
            )?
        };

        // --- descriptor set 1: per-mesh skinning-matrix storage buffer -------
        let skin_bindings = [vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::VERTEX)];
        let skin_set_layout = unsafe {
            device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&skin_bindings),
                None,
            )?
        };

        let push_ranges = [vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT)
            .offset(0)
            .size(std::mem::size_of::<PushConstants>() as u32)];
        let set_layouts = [set_layout, skin_set_layout];
        let pipeline_layout = unsafe {
            device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(&set_layouts)
                    .push_constant_ranges(&push_ranges),
                None,
            )?
        };

        // scene = depth test on (opaque writes depth); sky = no depth at all.
        let build = |depth_test: bool, depth_write: bool, blend: Blend| {
            build_pipeline(
                device, pipeline_layout, vs_module, fs_module, color_format, depth_format,
                depth_test, depth_write, blend,
            )
        };
        let pipelines = Pipelines {
            scene_opaque: build(true, true, Blend::Opaque)?,
            scene_alpha: build(true, false, Blend::Alpha)?,
            scene_additive: build(true, false, Blend::Additive)?,
            sky_opaque: build(false, false, Blend::Opaque)?,
            sky_alpha: build(false, false, Blend::Alpha)?,
            sky_additive: build(false, false, Blend::Additive)?,
        };

        unsafe {
            device.destroy_shader_module(vs_module, None);
            device.destroy_shader_module(fs_module, None);
        }

        // A generous shared pool: the planet plus every skybox mesh's textures.
        // (Each staged character gets its own pool; see `set_character`.)
        let descriptor_pool = create_descriptor_pool(device, 512)?;

        let sampler = unsafe {
            device.create_sampler(
                &vk::SamplerCreateInfo::default()
                    .mag_filter(vk::Filter::LINEAR)
                    .min_filter(vk::Filter::LINEAR)
                    .address_mode_u(vk::SamplerAddressMode::REPEAT)
                    .address_mode_v(vk::SamplerAddressMode::REPEAT)
                    .address_mode_w(vk::SamplerAddressMode::REPEAT)
                    .max_lod(vk::LOD_CLAMP_NONE),
                None,
            )?
        };

        let white = GpuImage::upload_rgba(
            device, allocator, queue, command_pool, 1, 1, &[255, 255, 255, 255], "scene.white",
        )?;
        let white_set =
            allocate_texture_set(device, descriptor_pool, set_layout, sampler, white.view)?;

        // Shared identity skin (one matrix) that every static mesh binds at set 1.
        let (identity_skin, identity_skin_set) = make_skin_set(
            device, allocator, descriptor_pool, skin_set_layout, &[Mat4::IDENTITY],
        )?;

        // --- hero mesh ------------------------------------------------------
        // Normally the login planet. The dev hook OPENSTAR_CHARACTER_MODEL swaps
        // in another model (e.g. a skinned creature) to exercise GPU skinning: if
        // it has a skeleton we pose it (OPENSTAR_POSE_MS, default bind pose) and
        // render it skinned.
        let hero_override = std::env::var("OPENSTAR_CHARACTER_MODEL")
            .ok()
            .and_then(|path| fs.and_then(|fs| load_model(fs, &path)));
        let hero_model: &Model = hero_override.as_ref().unwrap_or(planet_model);

        // A skinned hero animates its idle in-scene unless OPENSTAR_POSE_MS pins
        // it to one frame (a dev probe). The initial pose it's built with is that
        // frozen frame, the idle's first frame, or the bind pose.
        let static_pose_ms = std::env::var("OPENSTAR_POSE_MS")
            .ok()
            .and_then(|s| s.parse::<f32>().ok());
        let animator = if is_skinned(hero_model) && static_pose_ms.is_none() {
            Animator::new(hero_model)
        } else {
            None
        };
        let pose: Option<Vec<Mat4>> = if is_skinned(hero_model) {
            Some(match (&animator, static_pose_ms) {
                (Some(a), _) => a.pose(0.0),
                (None, Some(t)) => skin_matrices(&hero_model.bones, Some(t)),
                (None, None) => vec![Mat4::IDENTITY; hero_model.bones.len()],
            })
        } else {
            None
        };
        let planet = build_mesh(
            device, allocator, queue, command_pool, descriptor_pool, set_layout, skin_set_layout,
            sampler, white_set, identity_skin_set, hero_model, fs, false, Mat4::IDENTITY, Vec4::ONE,
            pose.as_deref(),
            None,
        )?;

        // --- skybox meshes (best-effort) ------------------------------------
        let mut skybox = Vec::new();
        if let Some(fs) = fs {
            match load_sky_meshes(
                device, allocator, queue, command_pool, descriptor_pool, set_layout,
                skin_set_layout, sampler, white_set, identity_skin_set, fs,
            ) {
                Ok(meshes) => skybox = meshes,
                Err(e) => log::warn!("login skybox unavailable: {e}"),
            }
        }
        log::info!(
            "scene: hero ({} verts{}{}) + {} skybox meshes",
            hero_model.vertices.len(),
            if pose.is_some() { ", skinned" } else { "" },
            match &animator {
                Some(a) => format!(", idle {:.2}s loop", a.duration_ms / 1000.0),
                None => String::new(),
            },
            skybox.len(),
        );

        let min = Vec3::from_array(hero_model.aabb_min);
        let max = Vec3::from_array(hero_model.aabb_max);
        let center = (min + max) * 0.5;
        let radius = ((max - min).length() * 0.5).max(1.0);

        // Authentic login camera (best-effort): parse Camera_Login.m3's rig.
        let camera = fs.and_then(load_camera_rig);
        match &camera {
            Some(rig) => log::info!("scene: login camera rig ({:.1}s loop)", rig.loop_ms / 1000.0),
            None => log::info!("scene: no camera rig; using generic orbit"),
        }

        Ok(Scene {
            device: device.clone(),
            allocator: allocator.clone(),
            queue,
            command_pool,
            pipelines,
            pipeline_layout,
            set_layout,
            skin_set_layout,
            descriptor_pool,
            sampler,
            white,
            white_set,
            identity_skin,
            identity_skin_set,
            planet,
            skybox,
            radius,
            center,
            camera,
            start: Instant::now(),
            character: None,
            turntable_yaw: 0.0,
            animator,
        })
    }

    /// Show `costume` as the selected character on the stage (replacing any
    /// current one): the skinned body looping its idle, plus each costume piece
    /// (head/eyes/hair/…) riding the body skeleton. The camera then frames it.
    /// Pass the same `fs` the scene was built from so textures resolve.
    pub fn set_character(&mut self, costume: &Costume, fs: Option<&FileSystem>) -> Result<()> {
        self.clear_character();
        // Sets per character: the atlas, one skin set per mesh (body + pieces), and
        // — only without an atlas — one per embedded texture. 64 is ample.
        let pool = create_descriptor_pool(&self.device, 64)?;
        match self.build_character(costume, fs, pool) {
            Ok(c) => {
                self.character = Some(c);
                Ok(())
            }
            Err(e) => {
                // GPU objects built before the failure are not reclaimed here
                // (rare: out of device memory); the pool at least goes.
                unsafe { self.device.destroy_descriptor_pool(pool, None) };
                Err(e)
            }
        }
    }

    /// Upload `costume` into a staged [`Character`], allocating every descriptor
    /// set from `pool` (which the character then owns).
    fn build_character(
        &self,
        costume: &Costume,
        fs: Option<&FileSystem>,
        pool: vk::DescriptorPool,
    ) -> Result<Character> {
        let model = &costume.body;

        let animator = if is_skinned(model) {
            Animator::new(model)
        } else {
            None
        };
        // Build it at the first idle frame (or bind pose) so it stands correctly
        // from the very first rendered frame.
        let pose: Option<Vec<Mat4>> = if is_skinned(model) {
            Some(match &animator {
                Some(a) => a.pose(0.0),
                None => vec![Mat4::IDENTITY; model.bones.len()],
            })
        } else {
            None
        };
        // Composite the skin atlas once and bind it to the body and every piece:
        // each model's own UVs address the whole atlas (see `costume`). Its colour
        // map goes to the models' substitution slot 1. When the atlas can't be
        // built, pieces fall back to their embedded textures (bare skin).
        let (atlas_set, skin_atlas) = match &costume.skin {
            Some(skin) => {
                let img = GpuImage::upload_rgba(
                    &self.device, &self.allocator, self.queue, self.command_pool,
                    skin.width, skin.height, &skin.color, "skin.atlas.color",
                )?;
                let set = allocate_texture_set(
                    &self.device, pool, self.set_layout, self.sampler, img.view,
                )?;
                (Some(set), Some(img))
            }
            None => (None, None),
        };

        let mesh = self.build_character_mesh(model, pose.as_deref(), atlas_set, fs, pool)?;

        // Soft-body dangle chains (tail/hair/cloth) are simulated by the client,
        // which we don't do yet; their raw idle keyframes fling out. Hold them at
        // bind so they hang naturally. The gate is "carries cameras": every player
        // body ships portrait cameras, so it selects exactly the bodies the hold
        // was verified on (it was once thought to be a physics table, see
        // `m3::Camera`). The real physics data has not been found yet.
        let dangle = if !model.cameras.is_empty() {
            let d = dangle_bones(&model.bones);
            let count = d.iter().filter(|&&x| x).count();
            if count > 0 {
                log::info!("scene: holding {} dangle bone(s) at bind", count);
            }
            d
        } else {
            Vec::new()
        };

        // The body's skinning matrices at t=0, SETTLED (dangle bones held at bind),
        // to seed each attachment's initial pose so pieces sit correctly on the very
        // first frame, and to frame the figure exactly as it is actually drawn.
        let mut body_skin0 = pose.clone().unwrap_or_else(|| vec![Mat4::IDENTITY; model.bones.len()]);
        for (i, &is_dangle) in dangle.iter().enumerate() {
            if is_dangle && i < body_skin0.len() {
                body_skin0[i] = Mat4::IDENTITY;
            }
        }

        // Framing bounds: the union of the posed body and every rendered costume
        // piece, so ears/hair rising above the head (and the settled tail) stay in
        // frame and the figure sits centred.
        let (mut fmin, mut fmax) = posed_aabb(model, Some(&body_skin0));

        // Diagnostic: OPENSTAR_ONLY_SLOT=<n> renders only that costume slot.
        let only_slot: Option<u16> =
            std::env::var("OPENSTAR_ONLY_SLOT").ok().and_then(|s| s.parse().ok());
        let mut attachments = Vec::new();
        for piece in &costume.pieces {
            if only_slot.is_some_and(|s| s != piece.slot) {
                continue;
            }
            let pm = &piece.model;
            let mut driver = piece_driver(pm, &model.bones);
            // Diagnostic: OPENSTAR_ATTACH_WHOLE rigidly binds the entire piece to
            // the body's head bone (id 73), ignoring per-bone drivers.
            if std::env::var("OPENSTAR_ATTACH_WHOLE").is_ok() {
                if let Some(head) = model.bones.iter().position(|b| b.id == 73) {
                    driver = vec![Some(head); pm.bones.len().max(1)];
                }
            }
            let shared = driver.iter().filter(|x| x.is_some()).count();
            if shared == 0 {
                log::warn!(
                    "costume piece (slot {}) shares no bone id with the body; skipping",
                    piece.slot
                );
                continue;
            }
            let init = attachment_skin(&driver, &body_skin0);
            let pmesh = self.build_character_mesh(pm, Some(&init), atlas_set, fs, pool)?;
            // Include the piece in the framing bounds (it is drawn).
            let (pmin, pmax) = posed_aabb(pm, Some(&init));
            fmin = fmin.min(pmin);
            fmax = fmax.max(pmax);
            log::info!(
                "scene: costume piece slot {} ({} verts, {} bones, {} driven)",
                piece.slot,
                pm.vertices.len(),
                pm.bones.len(),
                shared,
            );
            attachments.push(Attachment { mesh: pmesh, slot: piece.slot, driver });
        }

        // Frame from the posed standing bounds (body + pieces), not the
        // animation-inclusive aabb; fall back to a unit box if degenerate.
        let (center, extents) = if fmin.is_finite() && fmax.is_finite() {
            ((fmin + fmax) * 0.5, (fmax - fmin) * 0.5)
        } else {
            (Vec3::ZERO, Vec3::ONE)
        };
        log::info!(
            "scene: character ({} verts, {} bones, {} pieces, extents {:.2},{:.2},{:.2})",
            model.vertices.len(),
            model.bones.len(),
            attachments.len(),
            extents.x,
            extents.y,
            extents.z,
        );
        Ok(Character {
            mesh,
            animator,
            body_bones: model.bones.clone(),
            attachments,
            dangle,
            center,
            extents,
            skin_atlas,
            descriptor_pool: pool,
        })
    }

    /// Build a skinned character/costume mesh with the scene's shared resources.
    /// When `atlas_set` is set, every submesh paints from the shared skin atlas
    /// (the models' embedded textures are dev placeholders); otherwise each submesh
    /// keeps its own embedded texture.
    fn build_character_mesh(
        &self,
        model: &Model,
        pose: Option<&[Mat4]>,
        atlas_set: Option<vk::DescriptorSet>,
        fs: Option<&FileSystem>,
        pool: vk::DescriptorPool,
    ) -> Result<Mesh> {
        build_mesh(
            &self.device,
            &self.allocator,
            self.queue,
            self.command_pool,
            pool,
            self.set_layout,
            self.skin_set_layout,
            self.sampler,
            self.white_set,
            self.identity_skin_set,
            model,
            fs,
            false,
            Mat4::IDENTITY,
            Vec4::ONE,
            pose,
            atlas_set,
        )
    }

    /// Remove the character from the stage (back to framing the planet). The
    /// caller must ensure the GPU is no longer drawing it (see
    /// `GfxContext::clear_character`, which waits on the in-flight frame).
    pub fn clear_character(&mut self) {
        self.turntable_yaw = 0.0;
        if let Some(mut c) = self.character.take() {
            destroy_character(&self.device, &self.allocator, &mut c);
        }
    }

    /// Spin the staged character about its vertical axis by `delta` radians
    /// (click-and-drag turntable, like the live client's paper doll). A no-op
    /// when no character is shown.
    pub fn rotate_character(&mut self, delta: f32) {
        if self.character.is_some() {
            self.turntable_yaw += delta;
        }
    }

    /// Advance the hero's idle animation and upload the new pose. Call once per
    /// frame before [`Scene::draw`], while the GPU is idle (the renderer waits on
    /// its in-flight fence first), since it writes the host-mapped skin buffer the
    /// draw then reads. A no-op when the hero isn't animated.
    pub fn update(&mut self) {
        let elapsed_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        if let (Some(anim), Some(buf)) = (&self.animator, &mut self.planet.skin_buffer) {
            write_skin_buffer(buf, &anim.pose(elapsed_ms));
        }
        if let Some(c) = &mut self.character {
            // The body's skinning matrices this frame; reused to drive the pieces.
            let body_skin = match &c.animator {
                Some(anim) => {
                    // OPENSTAR_CHAR_POSE_MS freezes the character at an absolute
                    // track time (a diagnostic); otherwise it loops its idle.
                    if std::env::var("OPENSTAR_CHAR_IDENTITY").is_ok() {
                        // Diagnostic: all-identity skin = raw authored positions.
                        Some(vec![Mat4::IDENTITY; anim.bind.len()])
                    } else if std::env::var("OPENSTAR_CHAR_BIND").is_ok() {
                        // Diagnostic: the file's forward bind matrices.
                        Some(anim.bind.clone())
                    } else {
                        Some(
                            match std::env::var("OPENSTAR_CHAR_POSE_MS")
                                .ok()
                                .and_then(|s| s.parse::<f32>().ok())
                            {
                                Some(t) => anim.pose_absolute(t),
                                None => anim.pose(elapsed_ms),
                            },
                        )
                    }
                }
                None if !c.attachments.is_empty() => {
                    Some(skin_matrices(&c.body_bones, None))
                }
                None => None,
            };
            if let Some(mut body_skin) = body_skin {
                // Hold soft-body dangle bones at bind (identity skin = authored
                // bind position) instead of their flung idle keyframes.
                for (i, &is_dangle) in c.dangle.iter().enumerate() {
                    if is_dangle && i < body_skin.len() {
                        body_skin[i] = Mat4::IDENTITY;
                    }
                }
                if let Some(buf) = &mut c.mesh.skin_buffer {
                    write_skin_buffer(buf, &body_skin);
                }
                // Each costume piece rides the body: its bones are skinned by the
                // body bone (same id) that drives them.
                for att in &mut c.attachments {
                    if let Some(buf) = &mut att.mesh.skin_buffer {
                        let mats = attachment_skin(&att.driver, &body_skin);
                        write_skin_buffer(buf, &mats);
                    }
                }
            }
        }
    }

    /// Record the scene draw into `cb` (inside an active dynamic-rendering pass
    /// with a bound colour+depth attachment of the pipeline's formats).
    pub fn draw(&self, cb: vk::CommandBuffer, extent: vk::Extent2D) {
        let device = &self.device;
        let aspect = extent.width.max(1) as f32 / extent.height.max(1) as f32;

        let t = self.start.elapsed().as_secs_f32();
        let mut proj = Mat4::perspective_rh(FOV_Y.to_radians(), aspect, 0.1, 5000.0);
        proj.y_axis.y *= -1.0; // Vulkan clip space has +Y down.

        // With a character on the stage, frame it (front, upright); otherwise use
        // the authentic login camera rig, falling back to a slow orbit.
        let (view, forward, up) = match (&self.character, &self.camera) {
            (Some(c), _) => character_view(c, t),
            (None, Some(rig)) => rig.view(t, self.center, self.radius),
            (None, None) => {
                let dist = self.radius * FRAMING_RADII;
                let angle = t * 0.06;
                let eye = self.center
                    + Vec3::new(angle.sin() * dist, self.radius * 0.15, angle.cos() * dist);
                (
                    Mat4::look_at_rh(eye, self.center, Vec3::Y),
                    (self.center - eye).normalize(),
                    Vec3::Y,
                )
            }
        };

        // The planet uses the plain view. The skybox is a direction-only dome:
        // the camera sits at the sky's authoring origin and only *rotates*, so a
        // sky model shows at its authored angular size (a distant moon stays
        // small) and has no parallax — an infinitely distant backdrop. It uses
        // the camera's own orientation (forward + up), so it rolls and pans with
        // the login camera.
        let mvp_scene = proj * view;
        let view_rot = Mat4::look_at_rh(Vec3::ZERO, forward, up);
        let mvp_sky = proj * view_rot;
        let light = Vec3::new(0.4, 0.6, 0.7).normalize();

        unsafe {
            let viewport = vk::Viewport {
                x: 0.0,
                y: 0.0,
                width: extent.width as f32,
                height: extent.height as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            let scissor = vk::Rect2D {
                offset: vk::Offset2D { x: 0, y: 0 },
                extent,
            };
            device.cmd_set_viewport(cb, 0, &[viewport]);
            device.cmd_set_scissor(cb, 0, &[scissor]);

            // Skybox first (unlit, no depth), then the planet (lit, depth-tested).
            // Billboard sprites get a per-frame camera-facing matrix.
            for mesh in &self.skybox {
                let mvp = if mesh.billboard {
                    // Place the sprite's pivot by its sampled direction, then
                    // face it to the camera at that rotated position.
                    let anchor = mesh.rotation.transform_point3(mesh.anchor);
                    billboard_mvp(proj, view_rot, anchor)
                } else {
                    mvp_sky * mesh.rotation
                };
                self.draw_mesh(cb, mesh, mvp, light, true, vk::CullModeFlags::NONE);
            }
            // The character stands on the stage; otherwise the planet is the hero.
            // Character meshes cull their interior/far side so detailed closed
            // surfaces — ears especially — don't bleed through as dark patches. The
            // mesh winding is CCW-front in model space, but the projection flips Y
            // for Vulkan (inverting framebuffer winding), so the faces to cull are
            // FRONT in Vulkan's CCW-front convention. The face/head piece is the
            // exception: its eye submesh is wound opposite the skin, so no single
            // cull mode suits both — it's drawn unculled (it has no bleed-through).
            match &self.character {
                Some(c) => {
                    // Turntable: spin the figure about its vertical axis around its
                    // own centre (identity at yaw 0, so the default framing is
                    // unchanged). The same transform drives body and attachments so
                    // the costume rides with the body.
                    let up = axis_env("OPENSTAR_CHAR_UP").unwrap_or(Vec3::NEG_Y).normalize();
                    let spin = Mat4::from_translation(c.center)
                        * Mat4::from_axis_angle(up, self.turntable_yaw)
                        * Mat4::from_translation(-c.center);
                    let mvp_char = mvp_scene * spin;
                    self.draw_mesh(cb, &c.mesh, mvp_char, light, false, vk::CullModeFlags::FRONT);
                    for att in &c.attachments {
                        let cull = if att.slot == FACE_SLOT {
                            vk::CullModeFlags::NONE
                        } else {
                            vk::CullModeFlags::FRONT
                        };
                        self.draw_mesh(cb, &att.mesh, mvp_char, light, false, cull);
                    }
                }
                None => {
                    self.draw_mesh(cb, &self.planet, mvp_scene, light, false, vk::CullModeFlags::NONE)
                }
            }
        }
    }

    /// Record one mesh's draws, grouped by blend. `sky` selects the depth-less
    /// pipelines and the unlit shading flag.
    unsafe fn draw_mesh(
        &self,
        cb: vk::CommandBuffer,
        mesh: &Mesh,
        mvp: Mat4,
        light: Vec3,
        sky: bool,
        cull: vk::CullModeFlags,
    ) {
        let device = &self.device;
        device.cmd_set_cull_mode(cb, cull);
        let mut push = PushConstants {
            mvp: mvp.to_cols_array(),
            light_dir: [light.x, light.y, light.z, if sky { 1.0 } else { 0.0 }],
            tint: mesh.tint.to_array(),
            params: [0.0; 4],
            glow: [0.0; 4],
        };
        device.cmd_bind_vertex_buffers(cb, 0, &[mesh.vertex_buffer.buffer], &[0]);
        device.cmd_bind_index_buffer(cb, mesh.index_buffer.buffer, 0, vk::IndexType::UINT32);
        // Set 1: this mesh's skinning matrices (identity for static meshes).
        device.cmd_bind_descriptor_sets(
            cb,
            vk::PipelineBindPoint::GRAPHICS,
            self.pipeline_layout,
            1,
            &[mesh.skin_set],
            &[],
        );
        for (blend, draws) in [
            (Blend::Opaque, &mesh.opaque_draws),
            (Blend::Alpha, &mesh.alpha_draws),
            (Blend::Additive, &mesh.additive_draws),
        ] {
            if draws.is_empty() {
                continue;
            }
            device.cmd_bind_pipeline(
                cb,
                vk::PipelineBindPoint::GRAPHICS,
                self.pipelines.for_blend(sky, blend),
            );
            for d in draws {
                push.params = d.params;
                let premultiply = if blend == Blend::Alpha { 1.0 } else { 0.0 };
                push.glow = [d.glow[0], d.glow[1], premultiply, 0.0];
                device.cmd_push_constants(
                    cb,
                    self.pipeline_layout,
                    vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
                    0,
                    push_bytes(&push),
                );
                device.cmd_set_cull_mode(cb, if d.two_sided { vk::CullModeFlags::NONE } else { cull });
                device.cmd_bind_descriptor_sets(
                    cb,
                    vk::PipelineBindPoint::GRAPHICS,
                    self.pipeline_layout,
                    0,
                    &[d.descriptor_set],
                    &[],
                );
                device.cmd_draw_indexed(cb, d.index_count, 1, d.first_index, d.vertex_offset, 0);
            }
        }
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            self.planet.destroy(&self.device, &self.allocator);
            if let Some(c) = &mut self.character {
                destroy_character(&self.device, &self.allocator, c);
            }
            for mesh in &mut self.skybox {
                mesh.destroy(&self.device, &self.allocator);
            }
            // Shared white fallback.
            self.device.destroy_image_view(self.white.view, None);
            self.device.destroy_image(self.white.image, None);
            if let Some(a) = self.white.allocation.take() {
                let _ = self.allocator.lock().unwrap().free(a);
            }
            // Shared identity skin buffer.
            self.device.destroy_buffer(self.identity_skin.buffer, None);
            if let Some(a) = self.identity_skin.allocation.take() {
                let _ = self.allocator.lock().unwrap().free(a);
            }
            self.device.destroy_sampler(self.sampler, None);
            self.device.destroy_descriptor_pool(self.descriptor_pool, None);
            self.device.destroy_descriptor_set_layout(self.set_layout, None);
            self.device
                .destroy_descriptor_set_layout(self.skin_set_layout, None);
            for p in [
                self.pipelines.scene_opaque,
                self.pipelines.scene_alpha,
                self.pipelines.scene_additive,
                self.pipelines.sky_opaque,
                self.pipelines.sky_alpha,
                self.pipelines.sky_additive,
            ] {
                self.device.destroy_pipeline(p, None);
            }
            self.device.destroy_pipeline_layout(self.pipeline_layout, None);
        }
    }
}

// --- mesh / skybox construction ----------------------------------------------

/// Upload one model into a [`Mesh`]: geometry buffers, per-submesh textures
/// (deduplicated by path, white fallback), and draws grouped by blend.
#[allow(clippy::too_many_arguments)]
fn build_mesh(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    queue: vk::Queue,
    command_pool: vk::CommandPool,
    descriptor_pool: vk::DescriptorPool,
    set_layout: vk::DescriptorSetLayout,
    skin_set_layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    white_set: vk::DescriptorSet,
    identity_skin_set: vk::DescriptorSet,
    model: &Model,
    fs: Option<&FileSystem>,
    billboard: bool,
    rotation: Mat4,
    tint: Vec4,
    // Per-bone skinning matrices when this mesh is skinned; `None` renders it
    // static (each vertex bound rigidly to the shared identity skin).
    pose: Option<&[Mat4]>,
    // When set, every submesh paints from this one descriptor set (the shared skin
    // atlas) instead of its own material texture, and the dev-placeholder skip is
    // bypassed. Used for character models, whose embedded textures are placeholders
    // and whose UVs address the composited atlas. `None` keeps embedded textures.
    atlas_set: Option<vk::DescriptorSet>,
) -> Result<Mesh> {
    let skinned = pose.is_some();
    let vertices: Vec<GpuVertex> = model
        .vertices
        .iter()
        .map(|v| GpuVertex {
            position: v.position,
            normal: v.normal,
            uv: v.uv0,
            // Static meshes bind the one-matrix identity skin, so force bone 0.
            bone_indices: if skinned { v.bone_indices } else { [0; 4] },
            bone_weights: if skinned {
                v.bone_weights
            } else {
                [1.0, 0.0, 0.0, 0.0]
            },
        })
        .collect();
    let vertex_buffer = upload_buffer(
        device, allocator, bytemuck_cast(&vertices), vk::BufferUsageFlags::VERTEX_BUFFER,
        "mesh.vertices",
    )?;
    let index_buffer = upload_buffer(
        device, allocator, bytemuck_cast(&model.indices), vk::BufferUsageFlags::INDEX_BUFFER,
        "mesh.indices",
    )?;

    let mut textures: Vec<GpuImage> = Vec::new();
    let mut sets_by_path: HashMap<String, vk::DescriptorSet> = HashMap::new();
    let mut opaque_draws = Vec::new();
    let mut alpha_draws = Vec::new();
    let mut additive_draws = Vec::new();

    // Load a texture by path into a descriptor set, caching by path (white on
    // failure). Used by the embedded-texture path when there is no skin atlas.
    let load_cached =
        |p: &str, textures: &mut Vec<GpuImage>, sets: &mut HashMap<String, vk::DescriptorSet>| {
            if let Some(&s) = sets.get(p) {
                return s;
            }
            match load_texture_set(
                device, allocator, queue, command_pool, descriptor_pool, set_layout, sampler, fs, p,
            ) {
                Ok((img, set)) => {
                    textures.push(img);
                    sets.insert(p.to_string(), set);
                    set
                }
                Err(e) => {
                    log::warn!("scene texture {p} unavailable: {e}");
                    white_set
                }
            }
        };

    for sm in model.submeshes.iter() {
        if sm.index_count == 0 {
            continue;
        }
        let material = sm.material.and_then(|mi| model.materials.get(mi));
        let blend = material
            .map(|m| Blend::from_material(m.blend))
            .unwrap_or(Blend::Opaque);
        let path = material
            .and_then(|m| m.diffuse_texture())
            .and_then(|ti| model.textures.get(ti))
            .map(|t| t.path.as_str());

        // Character models paint from the shared skin atlas (their embedded
        // textures are dev placeholders); everything else uses its own embedded
        // texture, skipping dev-placeholder shells.
        let set = if let Some(s) = atlas_set {
            s
        } else {
            if path.is_some_and(is_placeholder_texture) {
                continue;
            }
            match path {
                Some(p) if !p.is_empty() => load_cached(p, &mut textures, &mut sets_by_path),
                _ => white_set,
            }
        };

        // Opacity: alpha-tested materials cut out at the reference 0.5; blended ones
        // take alpha from the texture only when the layer says so (otherwise the
        // texture alpha is some other channel and the surface is fully opaque).
        let layer = material.and_then(|m| m.layers.first());
        let alpha_from_tex = layer.is_some_and(|l| l.opacity_from_colour_alpha());
        let inverted = layer.is_some_and(|l| l.opacity_inverted());
        // Glow is only honoured on characters: the sky and planet are already drawn
        // full-bright and were tuned without it.
        let (glow_source, glow_scale) = match (layer, atlas_set) {
            (Some(l), Some(_)) => l.glow(),
            _ => (0, 0.0),
        };
        let cutoff = if material.is_some_and(|m| m.is_alpha_tested()) && alpha_from_tex {
            0.5
        } else {
            0.0
        };
        // Non-character meshes (sky, planet) keep their historical behaviour: texture
        // alpha always drives the blended passes.
        let alpha_from_tex = alpha_from_tex || atlas_set.is_none();
        let draw = DrawCall {
            first_index: sm.start_index,
            index_count: sm.index_count,
            vertex_offset: sm.start_vertex as i32,
            descriptor_set: set,
            params: [
                cutoff,
                if alpha_from_tex { 1.0 } else { 0.0 },
                if inverted { 1.0 } else { 0.0 },
                0.0,
            ],
            glow: [glow_source as f32, glow_scale],
            two_sided: material.is_some_and(|m| m.is_two_sided()),
        };
        match blend {
            Blend::Opaque => opaque_draws.push(draw),
            Blend::Alpha => alpha_draws.push(draw),
            Blend::Additive => additive_draws.push(draw),
        }
    }

    let anchor = (Vec3::from_array(model.aabb_min) + Vec3::from_array(model.aabb_max)) * 0.5;

    // Skinned meshes own a skin buffer sized to their pose; static meshes share
    // the scene's one-matrix identity skin.
    let (skin_set, skin_buffer) = match pose {
        Some(mats) => {
            let (buf, set) =
                make_skin_set(device, allocator, descriptor_pool, skin_set_layout, mats)?;
            (set, Some(buf))
        }
        None => (identity_skin_set, None),
    };

    Ok(Mesh {
        vertex_buffer,
        index_buffer,
        textures,
        opaque_draws,
        alpha_draws,
        additive_draws,
        billboard,
        anchor,
        rotation,
        tint,
        skin_set,
        skin_buffer,
    })
}

/// Load the login skybox: parse the `.sky`, then upload each model it names.
/// Individual models that fail to load are skipped.
#[allow(clippy::too_many_arguments)]
fn load_sky_meshes(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    queue: vk::Queue,
    command_pool: vk::CommandPool,
    descriptor_pool: vk::DescriptorPool,
    set_layout: vk::DescriptorSetLayout,
    skin_set_layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    white_set: vk::DescriptorSet,
    identity_skin_set: vk::DescriptorSet,
    fs: &FileSystem,
) -> Result<Vec<Mesh>> {
    let bytes = fs.read(LOGIN_SKY)?;
    let sky = Sky::parse(&bytes)?;

    let mut meshes = Vec::new();
    for sm in &sky.models {
        let qualified = qualify_path(&sm.path);
        let model = match fs.read(&qualified).map_err(anyhow::Error::from).and_then(|b| {
            Model::parse(&b).map_err(anyhow::Error::from)
        }) {
            Ok(m) => m,
            Err(e) => {
                log::warn!("skybox model {qualified} unavailable: {e}");
                continue;
            }
        };
        if model.indices.is_empty() {
            continue;
        }
        // kind bit 0x1 marks a celestial billboard sprite (sun / moon) — a flat
        // quad that must face the camera; domes and nebulae do not set it.
        let billboard = sm.kind & 0x1 != 0;

        // Per-model placement: each sky model carries a time-of-day track of a
        // direction (where it sits on the sky dome) and a tint. The reference
        // places models at noon (its default clock, 43200s) and applies the
        // direction as a rotation-only transform (no translation) plus the tint.
        // An untracked model stays at identity with a white tint.
        let (rotation, tint) = match sm.sample(NOON_SECONDS) {
            Some(v) => (
                sky_model_rotation(v.elevation, v.azimuth),
                Vec4::from_array(v.tint),
            ),
            None => (Mat4::IDENTITY, Vec4::ONE),
        };

        // Guard against a genuinely degenerate shell: a non-billboard backdrop
        // is drawn camera-centred (rotation only), so a vertex *at* the origin
        // sits on the camera and smears across the view. Measure only indexed
        // (rendered) vertices — unreferenced padding verts often sit at the
        // origin and must not count. Real shells keep well clear of it.
        const SKY_ORIGIN_CLEARANCE: f32 = 1e-3;
        if !billboard {
            let nearest = model
                .indices
                .iter()
                .filter_map(|&i| model.vertices.get(i as usize))
                .map(|v| Vec3::from_array(v.position).length())
                .fold(f32::INFINITY, f32::min);
            if nearest < SKY_ORIGIN_CLEARANCE {
                log::warn!(
                    "skybox model {qualified} has geometry on the sky origin \
                     (nearest used vertex {nearest:.4}) — skipping"
                );
                continue;
            }
        }

        match build_mesh(
            device, allocator, queue, command_pool, descriptor_pool, set_layout, skin_set_layout,
            sampler, white_set, identity_skin_set, &model, Some(fs), billboard, rotation, tint, None,
            None,
        ) {
            Ok(mesh) => meshes.push(mesh),
            Err(e) => log::warn!("skybox mesh {qualified}: {e}"),
        }
    }
    Ok(meshes)
}

/// Load and parse the login camera rig from `Camera_Login.m3`. Returns `None`
/// (and logs) if the file is missing or carries no animated bones.
fn load_camera_rig(fs: &FileSystem) -> Option<CameraRig> {
    let bytes = match fs.read(LOGIN_CAMERA) {
        Ok(b) => b,
        Err(e) => {
            log::warn!("login camera {LOGIN_CAMERA} unavailable: {e}");
            return None;
        }
    };
    let model = match Model::parse(&bytes) {
        Ok(m) => m,
        Err(e) => {
            log::warn!("login camera parse failed: {e}");
            return None;
        }
    };
    CameraRig::from_model(&model)
}

/// Load and parse a model from the VFS, logging (and returning `None`) on error.
fn load_model(fs: &FileSystem, qualified: &str) -> Option<Model> {
    match fs.read(qualified) {
        Ok(bytes) => match Model::parse(&bytes) {
            Ok(m) => Some(m),
            Err(e) => {
                log::warn!("character model {qualified} parse failed: {e}");
                None
            }
        },
        Err(e) => {
            log::warn!("character model {qualified} unavailable: {e}");
            None
        }
    }
}

/// Whether a model carries skin bindings worth skinning (a skeleton and at least
/// one vertex bound to something other than bone 0 at full weight).
fn is_skinned(model: &Model) -> bool {
    !model.bones.is_empty()
        && model
            .vertices
            .iter()
            .any(|v| v.bone_weights[0] < 0.999 || v.bone_indices != [0; 4])
}

/// Drives a skinned hero through one looping sequence (its idle). It holds the
/// skeleton and the precomputed inverse of the rest pose, so each frame only
/// samples the tracks and multiplies — no per-frame inverse.
struct Animator {
    bones: Vec<Bone>,
    /// `inverse(world(rest))` per bone, the bind reference (rest = first key).
    rest_inverse: Vec<Mat4>,
    /// The file's forward bind matrices per bone (a diagnostic).
    bind: Vec<Mat4>,
    start_ms: f32,
    duration_ms: f32,
}

impl Animator {
    /// Build an animator for the model's idle, or `None` if it has no usable
    /// looping sequence. M3 tracks share one global timeline across every
    /// sequence, so the idle is played by sampling within its `[start, end]`
    /// window; the idle is the first looping sequence (else the first sequence).
    fn new(model: &Model) -> Option<Animator> {
        let anims = &model.animations;
        // OPENSTAR_IDLE_SEQ=<id> forces a specific sequence (tuning). Otherwise the
        // first looping sequence. NOTE: these character models carry hundreds of
        // sequences on one global timeline, and the right character-select idle is
        // a specific named sequence (Sequence2.tbl → "Idle"); picking it faithfully
        // is a follow-up (see the tail-physics / idle note). Heuristics like
        // "longest loop" land on emotes/leans, so the simple first-loop pick stands
        // until the name lookup is in.
        let forced: Option<u16> = std::env::var("OPENSTAR_IDLE_SEQ").ok().and_then(|s| s.parse().ok());
        let idle = forced
            .and_then(|id| anims.iter().find(|a| a.sequence_id == id && a.end_ms > a.start_ms))
            .or_else(|| anims.iter().find(|a| a.loops() && a.end_ms > a.start_ms))
            .or_else(|| anims.iter().find(|a| a.end_ms > a.start_ms))?;
        // Bind reference per bone. By default the file's authored inverse-bind
        // matrix (consistent across the whole skeleton); the derived first-key
        // rest is available via OPENSTAR_SKIN_FIRSTKEY for comparison.
        let rest_inverse: Vec<Mat4> = if std::env::var("OPENSTAR_SKIN_FIRSTKEY").is_ok() {
            world_transforms(&model.bones, None)
                .iter()
                .map(|m| m.inverse())
                .collect()
        } else {
            model
                .bones
                .iter()
                .map(|b| Mat4::from_cols_array(&b.inverse_bind))
                .collect()
        };
        let rest_inverse: Vec<Mat4> = if std::env::var("OPENSTAR_SKIN_LOCAL").is_ok() {
            vec![Mat4::IDENTITY; model.bones.len()]
        } else {
            rest_inverse
        };
        let bind = model
            .bones
            .iter()
            .map(|b| Mat4::from_cols_array(&b.bind))
            .collect();
        Some(Animator {
            bones: model.bones.clone(),
            rest_inverse,
            bind,
            start_ms: idle.start_ms as f32,
            duration_ms: (idle.end_ms - idle.start_ms) as f32,
        })
    }

    /// The skinning matrices at `elapsed_ms` since the loop began (wrapped into
    /// the idle window): `world(pose) * inverse(world(rest))` per bone.
    fn pose(&self, elapsed_ms: f32) -> Vec<Mat4> {
        self.pose_absolute(self.start_ms + elapsed_ms.rem_euclid(self.duration_ms.max(1.0)))
    }


    /// Skinning matrices for an absolute track time (no wrapping) — a diagnostic.
    fn pose_absolute(&self, t: f32) -> Vec<Mat4> {
        let pose = world_transforms(&self.bones, Some(t));
        if std::env::var("OPENSTAR_BONE_DEBUG").is_ok() {
            let mut far = Vec::new();
            for (i, m) in pose.iter().enumerate() {
                let tr = m.w_axis.truncate();
                if tr.length() > 5.0 {
                    far.push((i, self.bones[i].parent, tr.length()));
                }
            }
            log::info!(
                "pose t={t}: {} bones > 5 units from origin; sample: {:?}",
                far.len(),
                &far[..far.len().min(12)]
            );
        }
        (0..self.bones.len())
            .map(|i| pose[i] * self.rest_inverse[i])
            .collect()
    }
}

/// The centre and half-extents of a model once skinned by `pose` (or at its raw
/// vertices if `pose` is `None`). Characters are authored in a packed bind space,
/// so their standing bounds come from the posed vertices, not the stored aabb.
fn posed_bounds(model: &Model, pose: Option<&[Mat4]>) -> (Vec3, Vec3) {
    let (min, max) = posed_aabb(model, pose);
    if !min.is_finite() {
        return (Vec3::ZERO, Vec3::ONE);
    }
    ((min + max) * 0.5, (max - min) * 0.5)
}

/// The world-space AABB (`min`, `max`) of `model`'s vertices once skinned by
/// `pose` (or at their raw authored positions when `pose` is `None`). Returns a
/// non-finite min/max for an empty mesh; callers decide the fallback. Separated
/// from [`posed_bounds`] so several meshes can be unioned into one frame.
fn posed_aabb(model: &Model, pose: Option<&[Mat4]>) -> (Vec3, Vec3) {
    let skin = |v: &openstar_vfs::m3::Vertex| -> Vec3 {
        let Some(mats) = pose else {
            return Vec3::from_array(v.position);
        };
        let p = Vec3::from_array(v.position);
        let mut acc = Vec3::ZERO;
        for k in 0..4 {
            let w = v.bone_weights[k];
            if w == 0.0 {
                continue;
            }
            let m = mats
                .get(v.bone_indices[k] as usize)
                .copied()
                .unwrap_or(Mat4::IDENTITY);
            acc += m.transform_point3(p) * w;
        }
        acc
    };
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for v in &model.vertices {
        let p = skin(v);
        min = min.min(p);
        max = max.max(p);
    }
    (min, max)
}

/// Debug (no GPU): run the real posing + attachment math and print the posed
/// world bounds of the body and each costume piece, so placement can be checked
/// numerically. A piece's bounds should fall within the body's and at the right
/// region (e.g. a head at the body's head end).
pub fn debug_costume_bounds(costume: &Costume, t_ms_in: f32) {
    let t_ms = std::env::var("OPENSTAR_DEBUG_T")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(t_ms_in);
    let body = &costume.body;
    let animator = Animator::new(body);
    let body_skin = match &animator {
        Some(a) => a.pose(t_ms),
        None => skin_matrices(&body.bones, None),
    };
    let (bc, be) = posed_bounds(body, Some(&body_skin));
    println!(
        "body posed  center [{:.2} {:.2} {:.2}]  half-extents [{:.2} {:.2} {:.2}]  (y range {:.2}..{:.2})",
        bc.x, bc.y, bc.z, be.x, be.y, be.z, bc.y - be.y, bc.y + be.y,
    );

    // The SETTLED body skin (dangle bones held at bind), matching what the scene
    // actually draws and frames, and the union frame over body + all pieces.
    let dangle = if !body.cameras.is_empty() { dangle_bones(&body.bones) } else { Vec::new() };
    let mut settled = body_skin.clone();
    for (i, &d) in dangle.iter().enumerate() {
        if d && i < settled.len() {
            settled[i] = Mat4::IDENTITY;
        }
    }
    let (mut fmin, mut fmax) = posed_aabb(body, Some(&settled));
    for piece in &costume.pieces {
        let driver = piece_driver(&piece.model, &body.bones);
        let (pmin, pmax) = posed_aabb(&piece.model, Some(&attachment_skin(&driver, &settled)));
        fmin = fmin.min(pmin);
        fmax = fmax.max(pmax);
    }
    let fc = (fmin + fmax) * 0.5;
    let fe = (fmax - fmin) * 0.5;
    println!(
        "FRAME (settled body+pieces) center [{:.2} {:.2} {:.2}]  half-extents [{:.2} {:.2} {:.2}]  (y {:.2}..{:.2}, z {:.2}..{:.2})",
        fc.x, fc.y, fc.z, fe.x, fe.y, fe.z, fmin.y, fmax.y, fmin.z, fmax.z,
    );
    // Ground truth: where the body's own key bones sit when posed. The head
    // (id 73) should be at the "up" end; low-id root bones near the feet/base.
    let body_world = world_transforms(&body.bones, Some(t_ms.max(1.0)));
    for (i, b) in body.bones.iter().enumerate() {
        if matches!(b.id, 1 | 62 | 73 | 128) {
            let p = body_world[i].w_axis.truncate();
            println!("  body bone id {} (idx {i}) posed pos [{:.2} {:.2} {:.2}]", b.id, p.x, p.y, p.z);
        }
    }
    for piece in &costume.pieces {
        let pm = &piece.model;
        let driver = piece_driver(pm, &body.bones);
        let pskin = attachment_skin(&driver, &body_skin);
        let (pc, pe) = posed_bounds(pm, Some(&pskin));
        println!(
            "piece slot {} center [{:.2} {:.2} {:.2}]  half-extents [{:.2} {:.2} {:.2}]  (y range {:.2}..{:.2})",
            piece.slot, pc.x, pc.y, pc.z, pe.x, pe.y, pe.z, pc.y - pe.y, pc.y + pe.y,
        );
    }
}

/// A front, upright camera framing a character on the stage. The up axis is the
/// figure's tallest extent; it's viewed along its shallowest horizontal axis (so
/// the wider dimension — a humanoid's shoulders — faces the camera), at a
/// distance that fits its height in the vertical field of view.
fn character_view(c: &Character, _t: f32) -> (Mat4, Vec3, Vec3) {
    // WildStar character models stand along -Y (head up at -Y) and face +Z, so
    // the camera sits on the +Z side (looking along -Z) to see the figure's
    // front rather than its back. Both are overridable for tuning via
    // OPENSTAR_CHAR_UP / OPENSTAR_CHAR_FRONT (e.g. "z", "-y").
    let up = axis_env("OPENSTAR_CHAR_UP").unwrap_or(Vec3::NEG_Y);
    let front = axis_env("OPENSTAR_CHAR_FRONT").unwrap_or(Vec3::Z);

    // Height is the extent along the up axis; depth is along the view direction.
    let half_h = c.extents.dot(up.abs()).max(0.1);
    let depth = c.extents.dot(front.abs());
    let dist = half_h / (FOV_Y.to_radians() * 0.5).tan() * 1.05 + depth;

    // Drop the figure down the frame so its head clears the login logo at the top.
    // The projection flips Y, so world `-up` is the framebuffer-top direction;
    // panning the look-at target (and eye) that way slides the figure DOWN on
    // screen. In half-height units; tunable (negative raises it).
    let drop = std::env::var("OPENSTAR_CHAR_Y_OFFSET")
        .ok()
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(0.35);
    let mut target = c.center - up * (half_h * drop);
    let mut dist = dist;
    // Dev close-up (OPENSTAR_CHAR_ZOOM=<factor>): divide the camera distance and
    // aim at a point `OPENSTAR_CHAR_FOCUS` half-heights above centre (default 0.8,
    // ~the head) — for render-accuracy captures of faces.
    if let Some(zoom) = std::env::var("OPENSTAR_CHAR_ZOOM").ok().and_then(|s| s.parse::<f32>().ok()) {
        let focus = std::env::var("OPENSTAR_CHAR_FOCUS")
            .ok()
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(0.8);
        target = c.center - up * (half_h * focus); // `-up` is toward the head
        dist = (dist - depth) / zoom.max(0.01) + depth;
    }
    let eye = target + front * dist;
    (Mat4::look_at_rh(eye, target, up), (target - eye).normalize(), up)
}

/// A signed unit axis (`i` in 0..3, scaled by `s`).
fn signed_axis(i: usize, s: f32) -> Vec3 {
    match i {
        0 => Vec3::X * s,
        1 => Vec3::Y * s,
        _ => Vec3::Z * s,
    }
}

/// Parse an axis override like `z` or `-y` from an env var, if set.
fn axis_env(var: &str) -> Option<Vec3> {
    let v = std::env::var(var).ok()?;
    let (sign, name) = v.strip_prefix('-').map_or((1.0, v.as_str()), |r| (-1.0, r));
    match name {
        "x" | "X" => Some(signed_axis(0, sign)),
        "y" | "Y" => Some(signed_axis(1, sign)),
        "z" | "Z" => Some(signed_axis(2, sign)),
        _ => None,
    }
}

/// Identify soft-body "dangle" bones (tail, hair, cloth) to hold at their bind
/// pose. WildStar drives these from a physics table at runtime (see
/// `tail-physics` notes); we don't simulate it, so the raw idle keyframes fling
/// them (e.g. the Aurin tail swings out horizontally). As an interim, this holds
/// them still at bind, which reads as a natural hang.
///
/// A dangle bone is one in a long *leaf chain of key-less bones*: the model's
/// structural skeleton carries global KeyBoneIds (spine, limbs, fingers), while
/// the secondary physics chains are built from bones with no id (`0xFFFF`). So a
/// dangle chain is a bone whose entire subtree is key-less and runs at least
/// [`DANGLE_MIN_DEPTH`] bones deep; the top such bone (its parent is *not* a pure
/// key-less subtree) roots the chain, and every bone below it dangles. Finger
/// tips (one key-less bone under a keyed finger) are too shallow to qualify.
fn dangle_bones(bones: &[Bone]) -> Vec<bool> {
    const DANGLE_MIN_DEPTH: usize = 3;
    let n = bones.len();
    // children[i]: indices of bones whose parent is i (parents precede children).
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, b) in bones.iter().enumerate() {
        if let Some(p) = b.parent.filter(|&p| p < n) {
            children[p].push(i);
        }
    }
    // Pass 1 (leaf-ward → root, i.e. reverse index): is this bone's whole subtree
    // key-less, and how deep does it run?
    let mut pure = vec![false; n];
    let mut depth = vec![0usize; n];
    for i in (0..n).rev() {
        let keyless = bones[i].id == u16::MAX;
        let kids_pure = children[i].iter().all(|&c| pure[c]);
        pure[i] = keyless && kids_pure;
        depth[i] = 1 + children[i].iter().map(|&c| depth[c]).max().unwrap_or(0);
    }
    // Pass 2 (root → leaf): a dangle root is a pure, deep bone whose parent is not
    // pure; everything under a dangle bone dangles too.
    let mut dangle = vec![false; n];
    for i in 0..n {
        let parent_pure = bones[i].parent.is_some_and(|p| p < n && pure[p]);
        let is_root = pure[i] && depth[i] >= DANGLE_MIN_DEPTH && !parent_pure;
        dangle[i] = is_root || bones[i].parent.is_some_and(|p| p < i && dangle[p]);
    }
    dangle
}

/// The body bone driving each bone of a costume piece. A piece with per-vertex
/// skin weights rides the body bone by bone ([`piece_drivers`]). A piece with
/// none (every vertex on bone 0 — Granok hair spikes, earrings) is authored in
/// the body's bind space as one rigid part of the head, so all its bones follow
/// the body's head bone (KeyBoneId 73). Always at least one entry, so a bone-less
/// piece still gets a one-matrix skin to ride on.
fn piece_driver(piece: &Model, body_bones: &[Bone]) -> Vec<Option<usize>> {
    if is_skinned(piece) {
        return piece_drivers(&piece.bones, body_bones);
    }
    let head = body_bones.iter().position(|b| b.id == HEAD_BONE_ID);
    vec![head; piece.bones.len().max(1)]
}

/// The head's global KeyBoneId (shared by every race's body and head pieces).
const HEAD_BONE_ID: u16 = 73;

/// For each piece bone, the body bone index whose skinning matrix drives it: the
/// bone's own shared id if it has one, else its nearest ancestor's (parents
/// precede children in these files). `None` if no ancestor shares a body id.
fn piece_drivers(piece_bones: &[Bone], body_bones: &[Bone]) -> Vec<Option<usize>> {
    let mut driver = vec![None; piece_bones.len()];
    for (i, b) in piece_bones.iter().enumerate() {
        let own = (b.id != u16::MAX)
            .then(|| body_bones.iter().position(|bb| bb.id == b.id))
            .flatten();
        driver[i] = own.or_else(|| b.parent.filter(|&p| p < i).and_then(|p| driver[p]));
    }
    driver
}

/// Skinning matrices for a costume piece riding the body skeleton. The piece is
/// authored in the body's bind-world space (its own inverse-bind is identity), so
/// each piece bone is skinned with the BODY's skinning matrix (`world_pose *
/// body_inverse_bind`) for the body bone that drives it — moving the piece's
/// vertices from bind to posed world exactly as that bone moves the body. Bones
/// with no driver stay at their bind position (identity).
fn attachment_skin(driver: &[Option<usize>], body_skin: &[Mat4]) -> Vec<Mat4> {
    driver
        .iter()
        .map(|d| match d {
            Some(bi) if *bi < body_skin.len() => body_skin[*bi],
            _ => Mat4::IDENTITY,
        })
        .collect()
}

/// M3 bone inheritance flags (a bone may opt out of inheriting a component).
const NO_INHERIT_SCALE: u16 = 0x0010;
const NO_INHERIT_ROTATION: u16 = 0x0020;
const NO_INHERIT_TRANSLATION: u16 = 0x0040;

/// Build the skinning matrices for a pose. With `t_ms = None` the model is at its
/// bind pose, so every matrix is identity (it renders undeformed as authored).
///
/// When posing, the skinning matrix is `world(t) * inverse(world(rest))`, where
/// `world(rest)` uses each track's first key — exactly the reference's
/// `EvaluateRest`. Deriving the inverse-bind from the same accumulation (rather
/// than the file's stored matrix) guarantees the rest pose is the identity and
/// avoids any convention mismatch, so deformation is relative to the rest.
fn skin_matrices(bones: &[Bone], t_ms: Option<f32>) -> Vec<Mat4> {
    let Some(t) = t_ms else {
        return vec![Mat4::IDENTITY; bones.len()];
    };
    let rest = world_transforms(bones, None);
    let pose = world_transforms(bones, Some(t));
    (0..bones.len())
        .map(|i| pose[i] * rest[i].inverse())
        .collect()
}

/// Accumulate each bone's world transform down the hierarchy, mirroring the
/// reference `M3PoseRuntime`: world scale, rotation and translation are carried
/// *separately* (not by multiplying full matrices) so non-uniform scale doesn't
/// shear children, honouring the per-bone no-inherit flags. `time = Some(t)`
/// samples the tracks at `t`; `None` uses each track's first key (the rest pose).
fn world_transforms(bones: &[Bone], time: Option<f32>) -> Vec<Mat4> {
    let mut w_scale: Vec<Vec3> = Vec::with_capacity(bones.len());
    let mut w_rot: Vec<Quat> = Vec::with_capacity(bones.len());
    let mut w_mat: Vec<Mat4> = Vec::with_capacity(bones.len());

    let local_v = |track: &[(u32, [f32; 3])], fallback: Vec3| match track {
        [] => fallback,
        [first, ..] => match time {
            Some(t) => sample_vec3(track, t),
            None => Vec3::from_array(first.1),
        },
    };
    let local_q = |track: &[(u32, [f32; 4])]| match track {
        [] => Quat::IDENTITY,
        [first, ..] => match time {
            Some(t) => sample_quat(track, t),
            None => quat_of(first.1),
        },
    };

    for bone in bones {
        // Scale is divided by its divisor track per component (matching the
        // reference), guarding against a zero divisor. Applied to the local
        // scale before inheritance, for both the rest and posed evaluations.
        let mut local_scale = local_v(&bone.scale, Vec3::ONE);
        if !bone.scale_divisor.is_empty() {
            let d = local_v(&bone.scale_divisor, Vec3::ONE);
            for c in 0..3 {
                if d[c].abs() > 1e-5 {
                    local_scale[c] /= d[c];
                }
            }
        }
        if std::env::var("OPENSTAR_NO_SCALE").is_ok() {
            local_scale = Vec3::ONE;
        }
        let local_rot = local_q(&bone.rotation);
        let local_trans = local_v(&bone.translation, Vec3::ZERO);

        let (scale, rot, trans) = match bone.parent.filter(|&p| p < w_mat.len()) {
            Some(p) => (
                if bone.flags & NO_INHERIT_SCALE != 0 {
                    local_scale
                } else {
                    w_scale[p] * local_scale
                },
                if bone.flags & NO_INHERIT_ROTATION != 0 {
                    local_rot
                } else {
                    w_rot[p] * local_rot
                },
                if bone.flags & NO_INHERIT_TRANSLATION != 0 {
                    local_trans
                } else {
                    w_mat[p].transform_point3(local_trans)
                },
            ),
            None => (local_scale, local_rot, local_trans),
        };

        let rot = rot.normalize();
        w_scale.push(scale);
        w_rot.push(rot);
        w_mat.push(Mat4::from_scale_rotation_translation(scale, rot, trans));
    }
    w_mat
}

// --- helpers -----------------------------------------------------------------

/// Reinterpret a slice of plain-old-data as bytes.
fn bytemuck_cast<T: Copy>(slice: &[T]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(slice.as_ptr() as *const u8, std::mem::size_of_val(slice))
    }
}

fn push_bytes(push: &PushConstants) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(
            (push as *const PushConstants) as *const u8,
            std::mem::size_of::<PushConstants>(),
        )
    }
}

/// Compile the embedded WGSL into vertex and fragment SPIR-V shader modules.
fn compile_shaders(device: &ash::Device) -> Result<(vk::ShaderModule, vk::ShaderModule)> {
    let module =
        naga::front::wgsl::parse_str(SHADER_WGSL).map_err(|e| anyhow!("WGSL parse: {e}"))?;
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .map_err(|e| anyhow!("WGSL validate: {e}"))?;

    let options = naga::back::spv::Options::default();
    let spv = naga::back::spv::write_vec(&module, &info, &options, None)
        .map_err(|e| anyhow!("SPIR-V emit: {e}"))?;

    // naga emits all entry points into one module; create one shader module and
    // reference the vertex/fragment entry points by name at pipeline time.
    let create = |words: &[u32]| -> Result<vk::ShaderModule> {
        let info = vk::ShaderModuleCreateInfo::default().code(words);
        Ok(unsafe { device.create_shader_module(&info, None)? })
    };
    let vs = create(&spv)?;
    let fs = create(&spv)?;
    Ok((vs, fs))
}

#[allow(clippy::too_many_arguments)]
fn build_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    vs: vk::ShaderModule,
    fs: vk::ShaderModule,
    color_format: vk::Format,
    depth_format: vk::Format,
    depth_test: bool,
    depth_write: bool,
    blend: Blend,
) -> Result<vk::Pipeline> {
    let vs_name = std::ffi::CString::new("vs_main").unwrap();
    let fs_name = std::ffi::CString::new("fs_main").unwrap();
    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vs)
            .name(&vs_name),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(fs)
            .name(&fs_name),
    ];

    let binding = [vk::VertexInputBindingDescription::default()
        .binding(0)
        .stride(std::mem::size_of::<GpuVertex>() as u32)
        .input_rate(vk::VertexInputRate::VERTEX)];
    let attrs = [
        vk::VertexInputAttributeDescription::default()
            .location(0)
            .binding(0)
            .format(vk::Format::R32G32B32_SFLOAT)
            .offset(0),
        vk::VertexInputAttributeDescription::default()
            .location(1)
            .binding(0)
            .format(vk::Format::R32G32B32_SFLOAT)
            .offset(12),
        vk::VertexInputAttributeDescription::default()
            .location(2)
            .binding(0)
            .format(vk::Format::R32G32_SFLOAT)
            .offset(24),
        // Skin: four bone indices (u16×4) then four weights (f32×4).
        vk::VertexInputAttributeDescription::default()
            .location(3)
            .binding(0)
            .format(vk::Format::R16G16B16A16_UINT)
            .offset(32),
        vk::VertexInputAttributeDescription::default()
            .location(4)
            .binding(0)
            .format(vk::Format::R32G32B32A32_SFLOAT)
            .offset(40),
    ];
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&binding)
        .vertex_attribute_descriptions(&attrs);

    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);

    let viewport_state = vk::PipelineViewportStateCreateInfo::default()
        .viewport_count(1)
        .scissor_count(1);

    let raster = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(vk::CullModeFlags::NONE)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .line_width(1.0);

    let multisample = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);

    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(depth_test)
        .depth_write_enable(depth_write)
        .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL);

    let blend_attachment = [match blend {
        Blend::Opaque => vk::PipelineColorBlendAttachmentState::default()
            .color_write_mask(vk::ColorComponentFlags::RGBA)
            .blend_enable(false),
        // Premultiplied: the shader scales colour by alpha itself, so glow can add
        // light that a mostly-clear surface (Mordesh glass) doesn't attenuate.
        Blend::Alpha => vk::PipelineColorBlendAttachmentState::default()
            .color_write_mask(vk::ColorComponentFlags::RGBA)
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::ONE)
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .alpha_blend_op(vk::BlendOp::ADD),
        Blend::Additive => vk::PipelineColorBlendAttachmentState::default()
            .color_write_mask(vk::ColorComponentFlags::RGBA)
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
            .dst_color_blend_factor(vk::BlendFactor::ONE)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ZERO)
            .dst_alpha_blend_factor(vk::BlendFactor::ONE)
            .alpha_blend_op(vk::BlendOp::ADD),
    }];
    let blend_state =
        vk::PipelineColorBlendStateCreateInfo::default().attachments(&blend_attachment);

    // Cull mode is set per-draw: the skybox is viewed from inside (unculled), while
    // character meshes cull back-faces so interior/far surfaces don't bleed through.
    let dynamic_states = [
        vk::DynamicState::VIEWPORT,
        vk::DynamicState::SCISSOR,
        vk::DynamicState::CULL_MODE,
    ];
    let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);

    let color_formats = [color_format];
    let mut rendering = vk::PipelineRenderingCreateInfo::default()
        .color_attachment_formats(&color_formats)
        .depth_attachment_format(depth_format);

    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&raster)
        .multisample_state(&multisample)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&blend_state)
        .dynamic_state(&dynamic)
        .layout(layout)
        .push_next(&mut rendering);

    let pipeline = unsafe {
        device
            .create_graphics_pipelines(vk::PipelineCache::null(), &[info], None)
            .map_err(|(_, e)| anyhow!("create pipeline: {e}"))?[0]
    };
    Ok(pipeline)
}

/// Create a host-visible buffer and copy `data` into it.
pub(crate) fn upload_buffer(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    data: &[u8],
    usage: vk::BufferUsageFlags,
    name: &str,
) -> Result<GpuBuffer> {
    let size = data.len().max(4) as vk::DeviceSize;
    let buffer = unsafe {
        device.create_buffer(
            &vk::BufferCreateInfo::default()
                .size(size)
                .usage(usage)
                .sharing_mode(vk::SharingMode::EXCLUSIVE),
            None,
        )?
    };
    let requirements = unsafe { device.get_buffer_memory_requirements(buffer) };
    let allocation = allocator
        .lock()
        .unwrap()
        .allocate(&AllocationCreateDesc {
            name,
            requirements,
            location: MemoryLocation::CpuToGpu,
            linear: true,
            allocation_scheme: gpu_allocator::vulkan::AllocationScheme::GpuAllocatorManaged,
        })
        .map_err(|e| anyhow!("allocate {name}: {e}"))?;
    unsafe {
        device.bind_buffer_memory(buffer, allocation.memory(), allocation.offset())?;
    }
    if let Some(slice) = allocation.mapped_slice() {
        let dst = slice.as_ptr() as *mut u8;
        unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), dst, data.len()) };
    } else {
        return Err(anyhow!("{name}: allocation not host-visible"));
    }
    Ok(GpuBuffer {
        buffer,
        allocation: Some(allocation),
    })
}

/// A descriptor pool holding up to `count` sets of any of the scene's layouts
/// (texture = sampled image + sampler, skin = storage buffer).
fn create_descriptor_pool(device: &ash::Device, count: u32) -> Result<vk::DescriptorPool> {
    let sizes = [
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLED_IMAGE)
            .descriptor_count(count),
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLER)
            .descriptor_count(count),
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::STORAGE_BUFFER)
            .descriptor_count(count),
    ];
    Ok(unsafe {
        device.create_descriptor_pool(
            &vk::DescriptorPoolCreateInfo::default()
                .max_sets(count)
                .pool_sizes(&sizes),
            None,
        )?
    })
}

/// Allocate a descriptor set pointing at `view` sampled through `sampler`.
fn allocate_texture_set(
    device: &ash::Device,
    pool: vk::DescriptorPool,
    layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    view: vk::ImageView,
) -> Result<vk::DescriptorSet> {
    let layouts = [layout];
    let set = unsafe {
        device.allocate_descriptor_sets(
            &vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(pool)
                .set_layouts(&layouts),
        )?[0]
    };
    let image_info = [vk::DescriptorImageInfo::default()
        .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
        .image_view(view)];
    let sampler_info = [vk::DescriptorImageInfo::default().sampler(sampler)];
    let writes = [
        vk::WriteDescriptorSet::default()
            .dst_set(set)
            .dst_binding(0)
            .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
            .image_info(&image_info),
        vk::WriteDescriptorSet::default()
            .dst_set(set)
            .dst_binding(1)
            .descriptor_type(vk::DescriptorType::SAMPLER)
            .image_info(&sampler_info),
    ];
    unsafe { device.update_descriptor_sets(&writes, &[]) };
    Ok(set)
}

/// Upload skinning matrices to a storage buffer and make a set-1 descriptor set
/// pointing at it. An empty matrix list is treated as a single identity.
fn make_skin_set(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    pool: vk::DescriptorPool,
    layout: vk::DescriptorSetLayout,
    matrices: &[Mat4],
) -> Result<(GpuBuffer, vk::DescriptorSet)> {
    let identity = [Mat4::IDENTITY];
    let matrices = if matrices.is_empty() { &identity[..] } else { matrices };
    let mut data: Vec<f32> = Vec::with_capacity(matrices.len() * 16);
    for m in matrices {
        data.extend_from_slice(&m.to_cols_array());
    }
    let buffer = upload_buffer(
        device, allocator, bytemuck_cast(&data), vk::BufferUsageFlags::STORAGE_BUFFER, "mesh.skin",
    )?;

    let layouts = [layout];
    let set = unsafe {
        device.allocate_descriptor_sets(
            &vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(pool)
                .set_layouts(&layouts),
        )?[0]
    };
    let buffer_info = [vk::DescriptorBufferInfo::default()
        .buffer(buffer.buffer)
        .offset(0)
        .range((data.len() * 4) as vk::DeviceSize)];
    let writes = [vk::WriteDescriptorSet::default()
        .dst_set(set)
        .dst_binding(0)
        .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
        .buffer_info(&buffer_info)];
    unsafe { device.update_descriptor_sets(&writes, &[]) };
    Ok((buffer, set))
}

/// Overwrite a skin buffer's matrices in place (the buffer is host-mapped
/// `CpuToGpu`). Only writes as many matrices as the buffer was sized for.
fn write_skin_buffer(buffer: &mut GpuBuffer, matrices: &[Mat4]) {
    let Some(alloc) = buffer.allocation.as_mut() else { return };
    let Some(dst) = alloc.mapped_slice_mut() else { return };
    let mut data: Vec<f32> = Vec::with_capacity(matrices.len() * 16);
    for m in matrices {
        data.extend_from_slice(&m.to_cols_array());
    }
    let bytes = bytemuck_cast(&data);
    let n = bytes.len().min(dst.len());
    dst[..n].copy_from_slice(&bytes[..n]);
}

/// Read, decode, upload a `.tex` and make its descriptor set.
#[allow(clippy::too_many_arguments)]
fn load_texture_set(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    queue: vk::Queue,
    command_pool: vk::CommandPool,
    descriptor_pool: vk::DescriptorPool,
    set_layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    fs: Option<&FileSystem>,
    model_path: &str,
) -> Result<(GpuImage, vk::DescriptorSet)> {
    let fs = fs.ok_or_else(|| anyhow!("no mounted data"))?;
    let qualified = qualify_path(model_path);
    let bytes = fs.read(&qualified)?;
    let tex = openstar_vfs::tex::decode(&bytes)?;
    let image = GpuImage::upload_rgba(
        device, allocator, queue, command_pool, tex.width, tex.height, &tex.rgba, model_path,
    )?;
    let set = allocate_texture_set(device, descriptor_pool, set_layout, sampler, image.view)?;
    Ok((image, set))
}

/// Dev/placeholder textures (solid BLANK fills under `Art/Dev`) are not real art.
fn is_placeholder_texture(path: &str) -> bool {
    let p = path.to_ascii_lowercase().replace('\\', "/");
    p.contains("/dev/") || p.contains("blank_")
}

/// Turn an archive-relative asset path (`Art\...\Foo.tex`, backslashes, no
/// prefix) into a VFS-qualified path (`ClientData://Art/.../Foo.tex`).
fn qualify_path(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    // Already qualified (e.g. a costume texture override that carries its own
    // archive prefix) — leave it as-is rather than double-prefixing.
    if normalized.contains("://") {
        normalized
    } else {
        format!("ClientData://{normalized}")
    }
}

impl GpuImage {
    /// Upload an RGBA8 image to a device-local texture, leaving it in
    /// SHADER_READ_ONLY_OPTIMAL, via a staging buffer and a one-time submit.
    #[allow(clippy::too_many_arguments)]
    fn upload_rgba(
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        queue: vk::Queue,
        command_pool: vk::CommandPool,
        width: u32,
        height: u32,
        rgba: &[u8],
        name: &str,
    ) -> Result<GpuImage> {
        let format = vk::Format::R8G8B8A8_UNORM;
        let extent = vk::Extent3D {
            width: width.max(1),
            height: height.max(1),
            depth: 1,
        };

        let image = unsafe {
            device.create_image(
                &vk::ImageCreateInfo::default()
                    .image_type(vk::ImageType::TYPE_2D)
                    .format(format)
                    .extent(extent)
                    .mip_levels(1)
                    .array_layers(1)
                    .samples(vk::SampleCountFlags::TYPE_1)
                    .tiling(vk::ImageTiling::OPTIMAL)
                    .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED)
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
            .map_err(|e| anyhow!("allocate image {name}: {e}"))?;
        unsafe { device.bind_image_memory(image, allocation.memory(), allocation.offset())? };

        let staging = upload_buffer(
            device, allocator, rgba, vk::BufferUsageFlags::TRANSFER_SRC, "scene.staging",
        )?;

        let cb = unsafe {
            device.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(command_pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            )?[0]
        };
        unsafe {
            device.begin_command_buffer(
                cb,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;

            let range = vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            };
            texture_barrier(
                device, cb, image, range,
                vk::ImageLayout::UNDEFINED, vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                vk::AccessFlags::empty(), vk::AccessFlags::TRANSFER_WRITE,
                vk::PipelineStageFlags::TOP_OF_PIPE, vk::PipelineStageFlags::TRANSFER,
            );

            let region = vk::BufferImageCopy::default()
                .image_subresource(vk::ImageSubresourceLayers {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    mip_level: 0,
                    base_array_layer: 0,
                    layer_count: 1,
                })
                .image_extent(extent);
            device.cmd_copy_buffer_to_image(
                cb, staging.buffer, image, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[region],
            );

            texture_barrier(
                device, cb, image, range,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                vk::AccessFlags::TRANSFER_WRITE, vk::AccessFlags::SHADER_READ,
                vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::FRAGMENT_SHADER,
            );

            device.end_command_buffer(cb)?;
            let cbs = [cb];
            let submit = vk::SubmitInfo::default().command_buffers(&cbs);
            device.queue_submit(queue, &[submit], vk::Fence::null())?;
            device.queue_wait_idle(queue)?;
            device.free_command_buffers(command_pool, &[cb]);
        }

        unsafe { device.destroy_buffer(staging.buffer, None) };
        if let Some(a) = staging.allocation {
            let _ = allocator.lock().unwrap().free(a);
        }

        let view = unsafe {
            device.create_image_view(
                &vk::ImageViewCreateInfo::default()
                    .image(image)
                    .view_type(vk::ImageViewType::TYPE_2D)
                    .format(format)
                    .subresource_range(vk::ImageSubresourceRange {
                        aspect_mask: vk::ImageAspectFlags::COLOR,
                        base_mip_level: 0,
                        level_count: 1,
                        base_array_layer: 0,
                        layer_count: 1,
                    }),
                None,
            )?
        };

        Ok(GpuImage {
            image,
            view,
            allocation: Some(allocation),
        })
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn texture_barrier(
    device: &ash::Device,
    cb: vk::CommandBuffer,
    image: vk::Image,
    range: vk::ImageSubresourceRange,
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
        .subresource_range(range);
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
