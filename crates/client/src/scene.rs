//! Real-time 3D scene renderer: the PreGame backdrops.
//!
//! Draws the login and character-select scenes the way the real client builds
//! them (see [`crate::backdrop`]): the PreGame map's placed props, each screen's
//! sky at 06:00, and the camera carried by the screen's actor rig. On character
//! select the pedestal, alarm lights and the selected character hang off the
//! `MainScene` rig's attachment points. Vulkan 1.3 dynamic rendering lets it
//! compose with the UI passes in [`crate::renderer`] (3D first, into a
//! depth-tested colour+depth pass; the UI second, loading the same colour image).
//!
//! A world's shadow map comes before it all (`scene/shadow_pass.rs`). The sky meshes are drawn first, centred on the camera and unlit (emissive),
//! with no depth. Then every mesh in view is drawn depth-tested, all opaque
//! submeshes first, then alpha-blended, then additive.
//!
//! Shaders are authored in WGSL and compiled to SPIR-V at startup with `naga`,
//! so the build needs no external shader toolchain. naga's SPIR-V writer flips
//! clip-space Y for Vulkan, so the projection here is the plain y-up one.

use anyhow::{anyhow, Result};
use ash::vk;
use glam::{Mat3, Mat4, Quat, Vec3, Vec4};
use gpu_allocator::vulkan::{Allocation, AllocationCreateDesc, Allocator};
use gpu_allocator::MemoryLocation;
use crate::backdrop::{self, Backdrop, CameraPose, Rig};
use crate::costume::{Costume, HoldPoints, WEAPON_PRIMARY};
use crate::gpu_memory;
use crate::env_map::{self, EnvMap, ENV_SIZE};
use crate::graphics::{SamplerSettings, TextureFilter};
use crate::light_grid::{self, LightGrid};
use crate::lights::{LightBlock, Mask, MaskPlace, MAX_LIGHTS};
use crate::rooms;
use crate::textures;
use crate::world;
use openstar_vfs::tex::Levels;
use openstar_lua::openstar_rules::locomotion::{Stance, TurnPose, KEEPS_LOOK_OFF, SEQ_SHUFFLE_LEFT, SEQ_SHUFFLE_RIGHT};
use openstar_lua::openstar_rules::{death::DEATH_CLASS, spell_visual::{BonePriorities, LEGS_CLASSES}};
use openstar_vfs::m3::{Bone, Model};
use openstar_vfs::sky::{ColorLut, ModelLighting, PostProcess, Sky, SH_COEFFICIENTS};
use openstar_vfs::FileSystem;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Instant;

mod actions;
mod builder;
mod clutter_pass;
mod fog;
mod outline;
mod particle_pass;
mod poses;
mod preview;
mod prop_play;
mod ribbon_pass;
mod screen_pass;
mod shadow_pass;
mod shared;
mod sheath;
mod skies;
mod stage;
mod telegraphs;
mod upload;
mod water_pass;
mod world_view;
pub(crate) use shared::{Locked, SharedF32};
pub use actions::{ActionCommand, ActionPlay, EventDelay};
pub(crate) use actions::pick_variant;
pub use particle_pass::{ParticleDraw, NO_TINT};
pub use preview::PreviewView;
pub use ribbon_pass::{FxDraw, RibbonDraw};
pub use screen_pass::{screen_view, ScreenDraw, ScreenEffectsDraw};
pub use sheath::{WeaponSequences, WeaponUse, SEQUENCES as SHEATH_SEQUENCES};
pub use telegraphs::{TelegraphDraw, TelegraphStyle};
pub use water_pass::SceneTargets;
use prop_play::PropPlay;
pub(crate) use world_view::{leaning, WORLD_NEAR};
pub(crate) use world_view::evict::drop_elsewhere;
pub use world_view::{terrain_vertices, tile_placed, EffectMeshDraw, PickShape, TerrainVertices, TilePlaced, UnitDraw, UnitGlow};
pub(crate) use upload::{shutdown as shutdown_uploads, submit as submit_uploads, wait_idle as wait_uploads};

/// The scene's shader, its fog included (`scene/fog.rs`).
fn scene_wgsl() -> String {
    fog::with_fog(include_str!("scene.wgsl"), "lighting.fog")
}

/// The `BodyFace` customization slot (`ItemSlot.tbl`), i.e. the head piece. It is
/// drawn without back-face culling because its eye submesh is wound opposite the
/// skin, so neither single cull mode suits the whole piece.
const FACE_SLOT: u16 = 25;

/// A GPU vertex: position, normal, uv, the skin (four bone indices + four
/// weights), then the vertex colour and layer blend weights (RGBA8 each) —
/// 64 bytes, matching the WGSL inputs. Static meshes set bone 0 with
/// weight 1 so skinning reduces to identity.
#[repr(C)]
#[derive(Clone, Copy)]
struct GpuVertex {
    position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
    bone_indices: [u16; 4],
    bone_weights: [f32; 4],
    colour: [u8; 4],
    blend_weights: [u8; 4],
    /// The second texture-coordinate set (M3 slot 9; a copy of `uv` when the
    /// model has one set). Layers pick theirs per submesh, see
    /// [`MaterialUniform::uv_set`].
    uv1: [f32; 2],
    /// Tangent and bitangent (M3 slots 1 and 3; zero when absent), for the
    /// deferred `ModelPS`'s normal mapping.
    tangent: [f32; 3],
    bitangent: [f32; 3],
}

/// Layered material constants (`scene.wgsl`'s `Material`): a header, then the
/// client's per-layer constants in its own order (`FUN_1403283c0` builds them
/// for `ModelPS`: five channel selectors × four layers, the glow colours, and
/// the height-blend scale and offset).
#[repr(C)]
#[derive(Clone, Copy)]
struct MaterialUniform {
    /// x: layer count (0 = legacy path), y: output mode (see `scene.wgsl`),
    /// z: alpha-test cutoff, w: opacity floor.
    info: [f32; 4],
    channels: [[f32; 4]; 20],
    glow_colour: [[f32; 4]; 4],
    height_scale: [f32; 4],
    height_offset: [f32; 4],
    /// Output-alpha fades as `saturate(x · scale + bias)`: (near scale, near
    /// bias, facing scale, facing bias), the client's cb1[28].zw and cb1[29].zw.
    fades: [f32; 4],
    /// Per-layer UV scale from the layer's UV mode (one layer per component):
    /// each layer samples at `(s·u, s·v + 1 − s)` (see [`uv_mode_scale`]).
    uv_scale: [f32; 4],
    /// x: the layer-combine family (`m3::Material::combine_family`); y: the
    /// layers whose channels read their textures, one bit per layer
    /// (`m3::Material::layer_reads_textures`); zw: the lighting-material ids
    /// (`m3::Material::light_ids`) of a deferred-lit material, else −1 and the second id.
    combine: [f32; 4],
    /// Per-layer animated texture transform, two rows per layer applied
    /// after the UV-mode scale: `u' = r0.x·u + r0.y·v + r0.w`, `v'` from r1
    /// (see [`TextureAnimator`]). Identity for unanimated layers.
    uv_transform: [[f32; 4]; 8],
    /// Per-layer texture-coordinate set (one layer per component): 1 samples
    /// the vertex's second set, 0 its first. From the submesh, see
    /// [`MaterialUniform::with_uv_sets`].
    uv_set: [f32; 4],
    /// How the layers' colour maps, then their normal/mask maps, are read outside 0..1
    /// (`m3::TextureAddress`): U's mode plus 4 × V's, one layer per component.
    address: [[f32; 4]; 2],
}

/// [`MaterialUniform::address`] of a texture that repeats both ways.
const ADDRESS_WRAP: f32 = 5.0;

/// Byte offset of [`MaterialUniform::uv_transform`].
const UV_TRANSFORM_OFFSET: usize = 4 * 4 * 30;

/// The identity rows of [`MaterialUniform::uv_transform`].
pub(crate) const UV_IDENTITY: [[f32; 4]; 8] = {
    let mut rows = [[0.0; 4]; 8];
    let mut i = 0;
    while i < 4 {
        rows[2 * i][0] = 1.0;
        rows[2 * i + 1][1] = 1.0;
        i += 1;
    }
    rows
};

/// Animates one material layer's texture coordinates from an M3 texture
/// animation (`m3::TextureAnimation`, picked by the submesh's
/// `uv_animations`), rewriting that layer's rows of the mesh's material
/// constants each frame. The client evaluates the tracks in its bone update
/// (`FUN_140300fd0`, the `0x20` step) and hands the layer
/// `D · M⁻¹ · D` (row vectors) after the layer's UV-mode matrix
/// (`FUN_1403283c0`), where `M = scale · rotation · translation`,
/// `FUN_1401afc20` is the inverse and `D` (`DAT_140dc0d60`, last row
/// `DAT_140b7aee0` = (0, 1, 0, 1)) maps v to 1 − v. The tracks share the
/// model's timeline with its bones, so they loop the same sequence.
struct TextureAnimator {
    /// Byte offset of the layer's two rows in the mesh's material buffer.
    offset: usize,
    animation: openstar_vfs::m3::TextureAnimation,
    play: PropPlay,
}

impl TextureAnimator {
    fn rows(&self, elapsed_ms: f32) -> [[f32; 4]; 2] {
        texture_rows(&self.animation, &[(self.play.track_time(elapsed_ms), 1.0)])
    }
}

/// The two rows of a layer's [`MaterialUniform::uv_transform`] for texture animation `a` with the sequences at `layers`
/// (their model times, ms, and weights, the oldest first), each track mixed over them as a bone's are.
///
/// A scale of 0 on any axis has no inverse. The client divides by the matrix's determinant all the same (`FUN_1401afc20`),
/// which leaves no coordinate a number, and a texture shrunk to nothing goes: the lines of the Medic's *Quantum Cascade*
/// are gone 200 ms in, while their model plays for two seconds (`[capture]`). **PROVISIONAL**: here the layer is read at
/// its texture's corner then, as a GPU takes a coordinate that is not a number for 0.
pub(crate) fn texture_rows(a: &openstar_vfs::m3::TextureAnimation, layers: &[(f32, f32)]) -> [[f32; 4]; 2] {
    let at = |t: f32| LocalTransform {
        scale: if a.scale.is_empty() { Vec3::ONE } else { sample_vec3(&a.scale, t) },
        rotation: sample_quat(&a.rotation, t),
        translation: sample_vec3(&a.translation, t),
    };
    let Some(((first, _), newer)) = layers.split_first() else { return [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]] };
    let l = newer.iter().fold(at(*first), |l, &(t, w)| if w > 0.0 { blend_transform(&l, &at(t), w) } else { l });
    if l.scale.x * l.scale.y * l.scale.z == 0.0 {
        return [[0.0; 4]; 2];
    }
    let m = Mat4::from_scale_rotation_translation(l.scale, l.rotation, l.translation);
    let flip = Mat4::from_cols(Vec4::X, -Vec4::Y, Vec4::Z, Vec4::new(0.0, 1.0, 0.0, 1.0));
    let uv = flip * m.inverse() * flip;
    let (r0, r1) = (uv.row(0), uv.row(1));
    [[r0.x, r0.y, 0.0, r0.w], [r1.x, r1.y, 0.0, r1.w]]
}

/// The UV scale of a layer's UV mode (`MaterialLayer::uv_mode`, layer
/// `+0x120`). The client indexes a table of eight 4×4 matrices
/// (`DAT_140c79e10`, filled by a static initialiser at `0x14093be50`) and
/// hands `ModelVS` two rows of it per layer (`FUN_1403283c0`). Entry `m` is
/// `diag(s, s, s, 1)` with translation `(0, 1 − s, 0)` for `s = 2^(m − 3)`:
/// mode 3 (the default) is the identity, mode 5 tiles 4×.
/// A layer with an animated texture transform then takes that transform as
/// well ([`TextureAnimator`]).
fn uv_mode_scale(mode: u32) -> f32 {
    match mode {
        0..=7 => 2f32.powi(mode as i32 - 3),
        _ => 1.0,
    }
}

/// Bytes between consecutive [`MaterialUniform`]s in a mesh's uniform buffer:
/// the struct rounded up to the largest `minUniformBufferOffsetAlignment`
/// Vulkan allows (256).
const MATERIAL_UNIFORM_STRIDE: usize = 768;

/// Frames the renderer records ahead of the GPU. Everything the CPU rewrites
/// each frame (skin matrices, animated material rows, the lighting buffer)
/// keeps this many copies, and frame slot `i` writes and binds copy `i`.
pub const FRAMES_IN_FLIGHT: usize = 2;

/// The sky projection's near plane. Sky models are authored small: the world skyboxes are spheres of radius
/// ~0.34 (`Sky_Skybox_EverstarGrove_Main_000.m3`), and a point on one at angle θ off the view axis sits at view
/// depth 0.34·cos θ. At `camera.fovY` 120 (the top of its range) a 16:9 view's corners are ~74° off-axis, so a
/// near plane of 0.1 cut the sphere there and the clear colour showed through as a curved black notch. The sky
/// draws without depth, so a small near plane costs no precision.
const SKY_NEAR: f32 = 0.001;

/// The depth bias of a structure's ranges that lie on another surface (`FUN_1402d3720`, flag 1).
const DECAL_BIAS: f32 = -8.0;

impl MaterialUniform {
    /// Layer `k` of a terrain cell, for `scene.wgsl`'s `land`: its glow, its tiles a metre, and in `combine` how its maps
    /// lie, one more than `Projection` (0 is no layer), with 4 more for one without a normal map.
    fn set_land_layer(&mut self, k: usize, surface: &crate::world::LayerSurface, has_normal: bool) {
        self.glow_colour[k] = surface.glow;
        self.uv_scale[k] = if surface.meters_per_tile > 0.0 { 1.0 / surface.meters_per_tile } else { 1.0 };
        self.combine[k] = surface.projection.min(2) as f32 + if has_normal { 1.0 } else { 5.0 };
        [self.height_scale[k], self.height_offset[k]] = surface.height;
    }

    /// The legacy single-texture path (layer count 0).
    const LEGACY: MaterialUniform = MaterialUniform {
        info: [0.0; 4],
        channels: [[0.0; 4]; 20],
        glow_colour: [[0.0; 4]; 4],
        height_scale: [0.0; 4],
        height_offset: [0.0; 4],
        fades: [0.0, 1.0, 0.0, 1.0],
        uv_scale: [1.0; 4],
        combine: [0.0; 4],
        uv_transform: UV_IDENTITY,
        uv_set: [0.0; 4],
        address: [[ADDRESS_WRAP; 4]; 2],
    };

    /// Read each layer's two textures outside 0..1 as its record in the model's `textures` says. A layer without one
    /// keeps the repeat, which its one-colour stand-in does not show.
    fn with_addresses(
        mut self,
        material: &openstar_vfs::m3::Material,
        textures: &[openstar_vfs::m3::TextureRef],
    ) -> MaterialUniform {
        for (i, layer) in material.layers.iter().take(4).enumerate() {
            for (maps, texture) in self.address.iter_mut().zip([layer.texture_a, layer.texture_b]) {
                if let Some(t) = texture.and_then(|t| textures.get(t)) {
                    maps[i] = t.address[0] as u8 as f32 + 4.0 * t.address[1] as u8 as f32;
                }
            }
        }
        self
    }

    /// The texture coordinates of a structure's layers are only scaled (`InteriorPS`: `v2 * cb0[28].xxyy`), where a
    /// model's stay anchored at v = 1 ([`uv_mode_scale`]): the shader's shift is taken off again.
    fn with_plain_uv_scale(mut self) -> MaterialUniform {
        for (i, s) in self.uv_scale.iter().enumerate() {
            self.uv_transform[2 * i + 1][3] = s - 1.0;
        }
        self
    }

    /// Select each layer's texture-coordinate set from the submesh
    /// (`m3::Submesh::layer_uses_uv1`). The client builds this into the
    /// shader key (`FUN_14030e510`, one bit per layer) and the chosen
    /// `ModelVS` variant reads that layer's coordinates from TEXCOORD1
    /// instead of TEXCOORD0, before the layer's UV-mode and animation rows.
    fn with_uv_sets(mut self, submesh: &openstar_vfs::m3::Submesh) -> MaterialUniform {
        for (i, set) in self.uv_set.iter_mut().enumerate() {
            *set = if submesh.layer_uses_uv1(i) { 1.0 } else { 0.0 };
        }
        self
    }

    /// The constants for an M3 material's first four layers.
    fn from_material(material: &openstar_vfs::m3::Material) -> MaterialUniform {
        let mut u = MaterialUniform::LEGACY;
        let bits = (0..4).filter(|&i| material.layer_reads_textures(i)).fold(0u32, |b, i| b | 1 << i);
        // Blends 0–2 go through the client's deferred passes (draw keys
        // +0x2400 opaque, +0x5A00 translucent; `FUN_1403283c0`) and are lit by
        // `LightSunSkyPS` from the lighting tables, unless material flag 0x2
        // is set: `FUN_140310f70` sends those to the forward list (list 5)
        // whatever their blend. Verified with Frida on the char-select room
        // (2026-12-11): its blend-2 backdrop (flags 0x2) draws in the forward
        // pass with SRC_ALPHA/INV_SRC_ALPHA, not into the G-buffer. zw carry
        // the two lighting ids, or −1 and the second for forward lighting.
        let [a, b] = material.light_ids.map(f32::from);
        let deferred = material.blend <= 2 && material.flags & 0x2 == 0;
        let (id_a, id_b) = if deferred { (a, b) } else { (-1.0, b) };
        // Bit 4: flag 0x8000 keeps the forward pass's fog off (cb2[2].x).
        let clear = if material.flags & 0x8000 != 0 { 1u32 << 4 } else { 0 };
        u.combine = [material.combine_family() as f32, (bits | clear) as f32, id_a, id_b];
        let layers = &material.layers[..material.layers.len().min(4)];
        // How the output meets the blend state (`FUN_1403283c0` and ModelPS):
        // the client scales colour by opacity itself for blends 3–4 and leaves
        // it to SRC_ALPHA for blend 2; its output alpha also carries the fades.
        // Our alpha pipeline is premultiplied and our additive one is
        // SRC_ALPHA/ONE, so: 1 = premultiply by the output alpha (blend 2),
        // 2 = colour × opacity with alpha 1 (blend 3, ONE/ONE), 3 = colour ×
        // opacity with the output alpha (blend 4, SRC_ALPHA/ONE). The
        // modulating blends lerp from a neutral colour (cb2[0].xyz) to the
        // colour by opacity: white for blend 5 (DEST_COLOR/ZERO, `DAT_140c79710`)
        // and 0.5 for blend 6 (DEST_COLOR/SRC_COLOR, 2 × src × dst). Both draw
        // through the 2× pipeline: 4 = blend 6 as is, 5 = blend 5 halved.
        let mode = match Blend::from_material(material.blend) {
            Blend::Opaque => 0.0,
            Blend::Alpha => 1.0,
            Blend::Additive if material.blend == 4 => 3.0,
            Blend::Additive => 2.0,
            Blend::Modulate if material.blend == 5 => 5.0,
            Blend::Modulate => 4.0,
        };
        // Alpha test (cb2[1].xy): blend 1 cuts out at 0.5 with full output
        // alpha; blend 0 never discards; the blended ones discard below 1/255.
        let (cutoff, floor) = match material.blend {
            0 => (0.0, 1.0),
            1 => (0.5, 1.0),
            _ => (1.0 / 255.0, 0.0),
        };
        u.info = [layers.len() as f32, mode, cutoff, floor];
        // Material flag 0x4000 turns on the near-camera and facing fades with the
        // client's per-quality constants (`FUN_1403283c0` reads `DAT_140c423f0`
        // = 0.2 and `DAT_140c42390` = 3.333; both tables hold the same value at
        // every quality). Without it the fades are neutral. Flag 0x2000 adds a
        // soft-particle fade against scene depth (scale 2.0, `DAT_140c422f0`),
        // which needs a depth copy this renderer doesn't make yet.
        if material.flags & 0x4000 != 0 {
            u.fades = [0.2, 0.0, 10.0 / 3.0, 0.0];
        }
        for (i, layer) in layers.iter().enumerate() {
            for c in 0..5 {
                u.channels[4 * c + i] = layer.channel_selector(c);
            }
            // Empty tracks keep the state's initial values (`FUN_1402f39e0`):
            // white glow, height scale 1, offset 0.
            let [r, g, b] = layer.glow_colour.unwrap_or([1.0; 3]);
            u.glow_colour[i] = [r, g, b, 0.0];
            u.height_scale[i] = layer.extra_values[0].unwrap_or(1.0).max(0.0);
            u.height_offset[i] = layer.extra_values[1].unwrap_or(0.0) + 0.001;
            u.uv_scale[i] = uv_mode_scale(layer.uv_mode);
        }
        u
    }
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
    /// premultiplied (the alpha pass, whose blend takes colour as ONE),
    /// w = the legacy path's UV-mode scale (0 is read as 1).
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
    /// Multiplies what is behind: blends 5 (DEST_COLOR/ZERO) and 6
    /// (DEST_COLOR/SRC_COLOR), both through one 2 × src × dst pipeline (see
    /// `MaterialUniform::from_material`). Layered materials only; the legacy
    /// path draws them as [`Blend::Alpha`], as before.
    Modulate,
}

impl Blend {
    /// The order the blend groups draw in, following the client's sort
    /// priorities (`FUN_14032ac20`: blend 2 → 1, 5/6 → 2, 3/4 → 4).
    const DRAW_ORDER: [Blend; 4] = [Blend::Opaque, Blend::Alpha, Blend::Modulate, Blend::Additive];

    /// Classify an M3 material blend value (see `M3Material` blend constants).
    fn from_material(blend: u32) -> Blend {
        match blend {
            0 | 1 => Blend::Opaque,            // opaque / alpha-test
            3 | 4 | 9 | 10 => Blend::Additive, // additive variants
            5 | 6 => Blend::Modulate,          // multiply / 2× modulate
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
    /// Layer 0's UV-mode scale ([`uv_mode_scale`]); the legacy path samples at
    /// `(s·u, s·v + 1 − s)`.
    uv_scale: f32,
    /// Material is two-sided: drawn with culling off.
    two_sided: bool,
    /// Set 2: the layered material (layer textures + constants), or the
    /// scene's legacy set.
    material_set: vk::DescriptorSet,
    /// Drawn by the layered path, which takes the camera in its push constants.
    layered: bool,
    /// The model's submesh it draws (0 for meshes not built from a model), which a per-submesh draw
    /// ([`Frame::submeshes`]) is looked up by.
    submesh: u32,
    /// It lies on another surface and is drawn with its depth pulled forward ([`DECAL_BIAS`]).
    decal: bool,
    /// The model's skin it draws with, whose block [`ItemDraw::skins`] gives.
    skin: Option<DrawSkin>,
}

/// The skin of a [`DrawCall`], by its index in [`openstar_vfs::m3::Model::skins`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum DrawSkin {
    /// Dissolves the submesh.
    Dissolve(usize),
    /// The draw is the glow over the submesh and nothing else.
    Glow(usize),
}

/// `model` as its own mesh is built for the effects. What the client lays on units alone is left out
/// ([`openstar_vfs::m3::Material::is_decal_on_units`]): its sheet is not there to be seen. **PROVISIONAL**: the light it
/// throws on them is not drawn, and the other decals are, as the flat sheets they are in the file. One with a glow for the
/// unit it hangs on gets a point more, which is never drawn, so that the glow has a material set ([`Mesh::glow_set`])
/// even when the model has no mesh.
fn effect_mesh(model: &Model) -> std::borrow::Cow<'_, Model> {
    let on_units = |sm: &openstar_vfs::m3::Submesh| {
        sm.index_count != 0 && sm.material.and_then(|i| model.materials.get(i)).is_some_and(|m| m.is_decal_on_units())
    };
    if !model.glows_on_holder() && !model.submeshes.iter().any(on_units) {
        return std::borrow::Cow::Borrowed(model);
    }
    let mut made = model.clone();
    for (sm, _) in made.submeshes.iter_mut().zip(&model.submeshes).filter(|(_, sm)| on_units(sm)) {
        sm.index_count = 0;
    }
    if model.glows_on_holder() {
        let (start_vertex, start_index) = (made.vertices.len() as u32, made.indices.len() as u32);
        made.vertices.push(openstar_vfs::m3::Vertex {
            position: [0.0; 3], normal: [0.0, 1.0, 0.0], tangent: [0.0; 3], bitangent: [0.0; 3], uv0: [0.0; 2], uv1: [0.0; 2],
            bone_indices: [0; 4], bone_weights: [1.0, 0.0, 0.0, 0.0], colour: [128, 128, 128, 255],
            blend_weights: [255, 0, 0, 0], sway: 0,
        });
        made.indices.extend([0; 3]);
        made.materials.push(openstar_vfs::m3::Material { layers: vec![Default::default()], ..Default::default() });
        let material = Some(made.materials.len() - 1);
        made.submeshes.push(openstar_vfs::m3::Submesh {
            start_index, index_count: 3, start_vertex, vertex_count: 1, material, group_id: -1, anatomy_id: 0,
            geoset_id: 0xFFFF, flags: 0, queries: 0, uv_animations: [0xFFFF; 4], field_18: 0, layer_uv_sets: [3; 4],
            skin: None, over_part: false, part_rank: 0,
        });
    }
    std::borrow::Cow::Owned(made)
}

impl Mesh {
    /// The material set of a draw of the model's glow `skin`, which holds its mask and ramp.
    fn glow_set(&self, skin: usize) -> Option<vk::DescriptorSet> {
        let draws = [&self.additive_draws, &self.alpha_draws, &self.opaque_draws, &self.modulate_draws];
        draws.into_iter().flatten().find(|d| d.skin == Some(DrawSkin::Glow(skin))).map(|d| d.material_set)
    }
}

/// The images of set 2: the layers' four colour maps and four mask maps, then a skin's mask and ramp.
const MATERIAL_VIEWS: usize = 10;
/// Set 2's binding of image `i` of [`MATERIAL_VIEWS`]; binding 8 is the constants.
fn material_binding(i: usize) -> u32 {
    i as u32 + u32::from(i >= 8)
}

/// The sky dome (`SkyVS`/`SkyPS`): a camera-centred cube whose fragments
/// take their colour from the dome SH at their direction (`scene.wgsl`
/// `sky_dome`). The client draws a ring-tessellated dome and evaluates the SH
/// per vertex; evaluating it per pixel is smoother but otherwise the same.
fn build_dome_mesh(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    shared: &SharedSets,
) -> Result<Mesh> {
    let vertices: Vec<GpuVertex> = (0..8u32)
        .map(|i| {
            let p = [i & 1, (i >> 1) & 1, (i >> 2) & 1].map(|b| if b == 1 { 1.0 } else { -1.0 });
            GpuVertex {
                position: p,
                normal: p,
                uv: [0.0; 2],
                bone_indices: [0; 4],
                bone_weights: [1.0, 0.0, 0.0, 0.0],
                colour: [128, 128, 128, 255],
                blend_weights: [255; 4],
                uv1: [0.0; 2],
                tangent: [0.0; 3],
                bitangent: [0.0; 3],
            }
        })
        .collect();
    // Two triangles per face, corner bits (x, y, z) = (1, 2, 4).
    let faces: [[u32; 4]; 6] = [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
    let indices: Vec<u32> = faces.iter().flat_map(|f| [f[0], f[1], f[2], f[0], f[2], f[3]]).collect();
    let vertex_buffer = upload_buffer(
        device, allocator, bytemuck_cast(&vertices), vk::BufferUsageFlags::VERTEX_BUFFER, "scene.dome.vertices",
    )?;
    let index_buffer = upload_buffer(
        device, allocator, bytemuck_cast(&indices), vk::BufferUsageFlags::INDEX_BUFFER, "scene.dome.indices",
    )?;
    let draw = DrawCall {
        first_index: 0,
        index_count: indices.len() as u32,
        vertex_offset: 0,
        descriptor_set: shared.white_set,
        params: [0.0; 4],
        glow: [0.0; 2],
        uv_scale: 1.0,
        two_sided: true,
        submesh: 0,
        decal: false,
        skin: None,
        material_set: shared.legacy_material_set,
        layered: false,
    };
    Ok(Mesh {
        vertex_buffer,
        index_buffer,
        textures: Vec::new(),
        shared: Vec::new(),
        lacks: false,
        pool: None,
        opaque_draws: vec![draw],
        alpha_draws: Vec::new(),
        additive_draws: Vec::new(),
        modulate_draws: Vec::new(),
        shadow_draws: Vec::new(),
        billboard: false,
        anchor: Vec3::ZERO,
        rotation: Mat4::IDENTITY,
        tint: Vec4::ONE,
        skin_set: shared.identity_skin_set,
        skin_buffer: None,
        skin_stride: 0,
        material_buffer: None,
        material_stride: 0,
        texture_animators: Vec::new(),
        dome: true,
        terrain: false,
        far_land: false,
        cells: Vec::new(),
    })
}

/// Which of a model's materials [`build_mesh`] shades through their layers (the
/// client's combine, `scene.wgsl` `layered`); the rest draw only layer 0's
/// colour map on the legacy path.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LayeredMaterials {
    /// Every material (map props, units, the costume windows' models and the PreGame stage's actors, whose figures read their atlases in place of the
    /// slots' textures, and sky models).
    All,
    /// Every material, and the model's skins ([`openstar_vfs::m3::Skin`]) with them. **PROVISIONAL**: only the spell
    /// effect models draw theirs so far; about a thousand props, structures and creatures have some too.
    Effect,
    /// Every material, as `InteriorPS` shades a structure's sector ([`crate::structure`]): as `ModelPS`, but for the
    /// scale of the texture coordinates.
    Structure,
}

/// A GPU buffer plus its allocation.
pub(crate) struct GpuBuffer {
    pub(crate) buffer: vk::Buffer,
    pub(crate) allocation: Option<Allocation>,
}

/// Set 3's storage buffer (`scene.wgsl` `Lighting`): a header of
/// [`LIGHTING_HEADER_VEC4`] vec4s: the sky SH (RGB per coefficient) in the
/// first nine, the direction toward the sun in the tenth, the directional
/// colour in the eleventh, the sun's specular colour in the twelfth (w: 1
/// when the lighting tables loaded), the dome SH in the thirteenth to
/// twenty-first, the tables' sizes in the twenty-second, and after it the fog
/// ([`fog::FogBlock`]), the shadow map's constants and the clouds'
/// ([`skies::CloudBlock`]); then one
/// model-to-world matrix per drawn item, which the
/// layered path uses to bring its model-space normals into the SH's world
/// space. Push constants are full, so the matrices travel here, indexed by
/// the draw's `params.w`.
///
/// Binding 1 holds the client's lighting tables ([`LightingTables`]), written
/// once.
struct SceneLighting {
    buffer: GpuBuffer,
    tables: GpuBuffer,
    /// (constant width, constant height, data width, data height), or zeros
    /// when the tables are missing.
    table_sizes: [f32; 4],
    set: vk::DescriptorSet,
    /// How many item matrices fit.
    capacity: usize,
    /// Bytes between the buffer's per-frame copies.
    stride: u32,
    /// Opaque draws write alpha 1 (a preview's texture, drawn over the UI) instead of their material's.
    solid: bool,
    /// The fog written with the rest: none but in the world.
    fog: fog::FogBlock,
    /// The clouds, likewise.
    clouds: skies::CloudBlock,
    /// The lights that models carry, at most [`MAX_LIGHTS`], and which reach where: none but in the world and on the
    /// PreGame stage.
    lights: Vec<LightBlock>,
    grid: LightGrid,
    /// The skies of the rooms drawn, in their places ([`rooms::Numbers::skies`]).
    room_skies: Vec<ModelLighting>,
}

/// The binding of [`LightMasks`]'s buffer in set 3.
const LIGHT_MASKS_BINDING: u32 = 10;

/// The pictures the lights shine through ([`crate::lights::Mask`]), in one buffer that every set 3 has (`scene.wgsl`
/// `light_masks`). Each is written once, to a part that nothing drawn before reads, and stays.
struct LightMasks {
    buffer: GpuBuffer,
    /// How much of it is taken, in steps of [`MaskPlace::STEP`] texels.
    used: usize,
    places: HashMap<String, MaskPlace>,
}

impl LightMasks {
    /// Room for 64 pictures of the largest size; the files have 34 flat ones and 21 cubes, few of them in any one place.
    const STEPS: usize = 64 * 16;

    fn new(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) -> Result<LightMasks> {
        let size = LightMasks::STEPS * MaskPlace::STEP * 4;
        let buffer = host_buffer(device, allocator, size, vk::BufferUsageFlags::STORAGE_BUFFER, "scene.light_masks")?;
        Ok(LightMasks { buffer, used: 0, places: HashMap::new() })
    }

    fn write_set(&self, device: &ash::Device, set: vk::DescriptorSet) {
        let info = [vk::DescriptorBufferInfo::default().buffer(self.buffer.buffer).offset(0).range(vk::WHOLE_SIZE)];
        let write = vk::WriteDescriptorSet::default()
            .dst_set(set)
            .dst_binding(LIGHT_MASKS_BINDING)
            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
            .buffer_info(&info);
        unsafe { device.update_descriptor_sets(&[write], &[]) };
    }

    /// Put in what of `masks` is not there. Without room for one its lights shine as if they had none.
    fn add(&mut self, masks: &[(String, Mask)]) {
        for (path, mask) in masks {
            if self.places.contains_key(path) {
                continue;
            }
            let steps = mask.texels.len().div_ceil(4 * MaskPlace::STEP);
            let slice = self.buffer.allocation.as_mut().and_then(|a| a.mapped_slice_mut());
            let (Some(slice), true) = (slice, self.used + steps <= LightMasks::STEPS) else {
                log::warn!("scene: no room for the light mask {path}");
                continue;
            };
            slice[self.used * MaskPlace::STEP * 4..][..mask.texels.len()].copy_from_slice(&mask.texels);
            let place = MaskPlace { start: self.used as u32, side: mask.side, cube: mask.is_cube() };
            self.places.insert(path.clone(), place);
            self.used += steps;
        }
    }
}

/// What [`SceneLighting::write`] is told of the items that are not like the rest, each by its index, ascending.
#[derive(Default)]
struct ItemLooks<'a> {
    /// A colour added to them ([`crate::highlight`]).
    added: &'a [(usize, Vec4)],
    /// The props: how much of the sun the map's baked shadows leave them (x) and their tint (yzw).
    props: &'a [(usize, Vec4)],
    /// Those in a building's room: its sky's place and its number ([`rooms::Numbers::of`]).
    rooms: &'a [(usize, (u8, u8))],
    /// Those drawn see-through, with their opacity ([`Frame::faded`]).
    opacity: &'a [(usize, f32)],
}

/// The client's deferred-lighting tables, which `LightSunSkyPS` samples by
/// the G-buffer's lighting-material id (`m3::Material::light_ids`). Both are
/// loaded at renderer start-up (`FUN_140253a90`, as `MaterialConstant.dds`
/// and `MaterialData.dds`; the archive holds them as `.tex`) and bound as t4
/// and t5/t6 (`FUN_14025e420`).
///
/// - `Art\Dev\MaterialConstant` (4 × 69): one row per id. Column 0: the
///   ambient (SH) scale in rgb and the environment map's mip level in w.
///   Column 1: x the lighting mode (the shader's switch; the client also
///   copies it to a CPU table), y/z mode-1 parameters.
/// - `Art\Dev\MaterialData` (256 × 276): four ramps per id, row `4·id + k`:
///   k = 0 diffuse by half-Lambert N·L, 1 specular by (N·H)⁴, 2 rim by
///   facing, 3 environment by facing.
///
/// The texel addressing comes from the constants `FUN_140258fa0` builds
/// (renderer +0x720..+0x78c): constants are read at texel centres, ramps
/// filtered along x with u mapped to texel centres `x·(1 − 1/w) + 0.5/w`.
struct LightingTables {
    constant: openstar_vfs::tex::HalfTexture,
    data: openstar_vfs::tex::HalfTexture,
}

impl LightingTables {
    fn load(fs: &FileSystem) -> Option<LightingTables> {
        let load = |path: &str| {
            let bytes = fs
                .read(path)
                .map_err(|e| log::warn!("lighting table {path}: {e}"))
                .ok()?;
            openstar_vfs::tex::decode_half4(&bytes)
                .map_err(|e| log::warn!("lighting table {path}: {e}"))
                .ok()
        };
        Some(LightingTables {
            constant: load("ClientData://Art/Dev/MaterialConstant.tex")?,
            data: load("ClientData://Art/Dev/MaterialData.tex")?,
        })
    }

    /// Both tables' texels as packed halves (r | g << 16, b | a << 16), the
    /// constants first.
    fn packed(&self) -> Vec<u32> {
        self.constant
            .texels
            .iter()
            .chain(&self.data.texels)
            .flat_map(|t| [t[0] as u32 | (t[1] as u32) << 16, t[2] as u32 | (t[3] as u32) << 16])
            .collect()
    }
}

/// vec4s before the items in [`SceneLighting`]: the sky's, the fog's, the shadow map's, the clouds', the rooms' skies,
/// then the models' lights with the lists of which reach where.
const LIGHTING_HEADER_VEC4: usize = GRID_LISTS_VEC4 + light_grid::ENTRIES / 8;

/// First vec4 of the lists' entries there, after a word for each cell.
const GRID_LISTS_VEC4: usize = GRID_CELLS_VEC4 + light_grid::CELLS / 4;

const GRID_CELLS_VEC4: usize = LIGHTS_VEC4 + MAX_LIGHTS * LIGHT_VEC4;

/// First vec4 of the models' lights there ([`LightBlock`]).
const LIGHTS_VEC4: usize = ROOM_SKIES_VEC4 + (rooms::SKIES - 1) * ROOM_SKY_VEC4;

/// First vec4 of the rooms' skies there, and how many each has: its SH, the way to its sun, its two colours and its
/// dome's SH.
const ROOM_SKIES_VEC4: usize = GRID_VEC4 + light_grid::VIEW_VEC4;
const ROOM_SKY_VEC4: usize = 2 * SH_COEFFICIENTS + 3;

/// First vec4 of [`LightGrid::view`] there.
const GRID_VEC4: usize = CLOUDS_VEC4 + skies::CLOUD_VEC4;

/// vec4s of one of those.
const LIGHT_VEC4: usize = std::mem::size_of::<LightBlock>() / 16;

/// First vec4 of the clouds there.
const CLOUDS_VEC4: usize = SHADOW_VEC4 + 5;

/// First vec4 of the fog in [`SceneLighting`]'s header.
const FOG_START_VEC4: usize = 22;

/// First vec4 of the shadow map's constants there ([`crate::shadow::ShadowFit::constants`]), zeros without one.
const SHADOW_VEC4: usize = FOG_START_VEC4 + fog::FOG_VEC4;

/// Floats of one item there (`scene.wgsl` `Item`): its matrix, the colour added to it, how much of the
/// sun it has, and its room.
const ITEM_FLOATS: usize = 28;

/// First vec4 of the dome SH in [`SceneLighting`]'s header.
const DOME_SH_VEC4: usize = 12;

/// The vec4 of [`SceneLighting`]'s header holding the lighting tables' sizes.
const TABLE_SIZES_VEC4: usize = 21;

impl SceneLighting {
    #[allow(clippy::too_many_arguments)]
    fn new(
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        pool: vk::DescriptorPool,
        layout: vk::DescriptorSetLayout,
        capacity: usize,
        tables: Option<&LightingTables>,
        env_map: &EnvMap,
        shadows: &shadow_pass::ShadowPass,
        masks: &LightMasks,
        texture_samplers: [vk::Sampler; TEXTURE_SAMPLERS],
    ) -> Result<SceneLighting> {
        // One copy per frame in flight, bound at `slot * stride`.
        let (bytes, stride) = per_frame_copies(&vec![0u8; (LIGHTING_HEADER_VEC4 * 4 + capacity * ITEM_FLOATS) * 4]);
        let buffer = upload_buffer(
            device, allocator, &bytes, vk::BufferUsageFlags::STORAGE_BUFFER, "scene.lighting",
        )?;
        let packed = tables.map(LightingTables::packed).unwrap_or_else(|| vec![0; 2]);
        let table_sizes = tables.map_or([0.0; 4], |t| {
            [t.constant.width, t.constant.height, t.data.width, t.data.height].map(|v| v as f32)
        });
        let tables = upload_buffer(
            device, allocator, bytemuck_cast(&packed), vk::BufferUsageFlags::STORAGE_BUFFER,
            "scene.lighting_tables",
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
            .range(stride as vk::DeviceSize)];
        let tables_info = [vk::DescriptorBufferInfo::default()
            .buffer(tables.buffer)
            .offset(0)
            .range(vk::WHOLE_SIZE)];
        let env_info = [vk::DescriptorImageInfo::default()
            .image_view(env_map.cube_view)
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
        let env_sampler_info = [vk::DescriptorImageInfo::default().sampler(env_map.sampler)];
        let writes = [
            vk::WriteDescriptorSet::default()
                .dst_set(set)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::STORAGE_BUFFER_DYNAMIC)
                .buffer_info(&buffer_info),
            vk::WriteDescriptorSet::default()
                .dst_set(set)
                .dst_binding(1)
                .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                .buffer_info(&tables_info),
            vk::WriteDescriptorSet::default()
                .dst_set(set)
                .dst_binding(2)
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .image_info(&env_info),
            vk::WriteDescriptorSet::default()
                .dst_set(set)
                .dst_binding(3)
                .descriptor_type(vk::DescriptorType::SAMPLER)
                .image_info(&env_sampler_info),
        ];
        unsafe { device.update_descriptor_sets(&writes, &[]) };
        shadows.write_set(device, set);
        masks.write_set(device, set);
        write_texture_samplers(device, set, texture_samplers);
        let fog = fog::FogBlock::default();
        Ok(SceneLighting {
            buffer,
            tables,
            table_sizes,
            set,
            capacity,
            stride,
            solid: false,
            fog,
            clouds: skies::CloudBlock::NONE,
            lights: Vec::new(),
            grid: LightGrid::default(),
            room_skies: Vec::new(),
        })
    }

    /// Write the sky lighting and the item matrices into frame `slot`'s copy
    /// (host-mapped; that frame's fence must have been waited on). `shadow` is where the shadow map lies, if there is
    /// one. Returns the dynamic offset to bind set 3 at.
    fn write(
        &mut self,
        light: &ModelLighting,
        shadow: Option<&crate::shadow::ShadowFit>,
        worlds: &[Mat4],
        looks: &ItemLooks,
        slot: usize,
    ) -> u32 {
        // All before the lights, which are put in by themselves: most frames have few of them.
        let mut data = vec![0.0f32; LIGHTS_VEC4 * 4];
        for (i, c) in light.sh.iter().enumerate() {
            data[4 * i..4 * i + 3].copy_from_slice(c);
        }
        let d = 4 * SH_COEFFICIENTS;
        data[d..d + 3].copy_from_slice(&light.light_dir);
        data[d + 4..d + 7].copy_from_slice(&light.light_colour);
        data[d + 7] = if self.solid { 1.0 } else { 0.0 };
        data[d + 8..d + 11].copy_from_slice(&light.sun_colour);
        data[d + 11] = if self.table_sizes[0] > 0.0 { 1.0 } else { 0.0 };
        for (i, c) in light.dome_sh.iter().enumerate() {
            let at = 4 * (DOME_SH_VEC4 + i);
            data[at..at + 3].copy_from_slice(c);
        }
        let at = 4 * TABLE_SIZES_VEC4;
        data[at..at + 4].copy_from_slice(&self.table_sizes);
        let fog: &[f32] = unsafe {
            std::slice::from_raw_parts((&raw const self.fog).cast(), 4 * fog::FOG_VEC4)
        };
        data[4 * FOG_START_VEC4..][..fog.len()].copy_from_slice(fog);
        if let Some(shadow) = shadow {
            let at = 4 * SHADOW_VEC4;
            data[at..at + 20].copy_from_slice(shadow.constants().as_flattened());
        }
        let clouds: &[f32] = unsafe {
            std::slice::from_raw_parts((&raw const self.clouds).cast(), 4 * skies::CLOUD_VEC4)
        };
        data[4 * CLOUDS_VEC4..][..clouds.len()].copy_from_slice(clouds);
        data[4 * GRID_VEC4..][..4 * light_grid::VIEW_VEC4].copy_from_slice(self.grid.view.as_flattened());
        let blocks = data[4 * ROOM_SKIES_VEC4..].as_chunks_mut::<{ 4 * ROOM_SKY_VEC4 }>().0;
        for (block, sky) in blocks.iter_mut().zip(&self.room_skies) {
            let lit = [sky.light_dir, sky.light_colour, sky.sun_colour];
            for (to, from) in block.as_chunks_mut::<4>().0.iter_mut().zip(sky.sh.iter().chain(&lit).chain(&sky.dome_sh)) {
                to[..3].copy_from_slice(from);
            }
        }
        let mut items: Vec<f32> = Vec::with_capacity(worlds.len().min(self.capacity) * ITEM_FLOATS);
        let mut added = looks.added.iter().copied().peekable();
        let mut props = looks.props.iter().copied().peekable();
        let mut rooms = looks.rooms.iter().copied().peekable();
        let mut opacities = looks.opacity.iter().copied().peekable();
        for (i, m) in worlds.iter().take(self.capacity).enumerate() {
            items.extend_from_slice(&m.to_cols_array());
            let colour = added.next_if(|&(item, _)| item == i).map_or(Vec4::ZERO, |(_, c)| c);
            items.extend_from_slice(&colour.to_array());
            let light = props.next_if(|&(item, _)| item == i).map_or(Vec4::ONE, |(_, light)| light);
            items.extend_from_slice(&light.to_array());
            let (sky, number) = rooms.next_if(|&(item, _)| item == i).map_or((0, 0), |(_, room)| room);
            let opacity = opacities.next_if(|&(item, _)| item == i).map_or(1.0, |(_, opacity)| opacity);
            items.extend_from_slice(&[f32::from(sky), f32::from(number), opacity, 0.0]);
        }
        let offset = slot as u32 * self.stride;
        let Some(alloc) = self.buffer.allocation.as_mut() else { return offset };
        let Some(dst) = alloc.mapped_slice_mut() else { return offset };
        let Some(dst) = dst.get_mut(offset as usize..(offset + self.stride) as usize) else { return offset };
        let mut put = |vec4: usize, bytes: &[u8]| {
            if let Some(dst) = dst.get_mut(16 * vec4..) {
                let n = bytes.len().min(dst.len());
                dst[..n].copy_from_slice(&bytes[..n]);
            }
        };
        put(0, bytemuck_cast(&data));
        put(LIGHTS_VEC4, bytemuck_cast(&self.lights[..self.lights.len().min(MAX_LIGHTS)]));
        put(GRID_CELLS_VEC4, bytemuck_cast(&self.grid.cells));
        put(GRID_LISTS_VEC4, bytemuck_cast(&self.grid.entries));
        put(LIGHTING_HEADER_VEC4, bytemuck_cast(&items));
        offset
    }
}

/// A model's outline colour as `scene.wgsl` `Item`'s `added.w` carries it: one more than its 24 bits, 0 for none.
fn packed_outline(colour: Option<[f32; 3]>) -> f32 {
    let byte = |c: f32| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    colour.map_or(0.0, |[r, g, b]| (1 + (byte(r) << 16 | byte(g) << 8 | byte(b))) as f32)
}

/// A GPU image plus its view and allocation.
struct GpuImage {
    image: vk::Image,
    view: vk::ImageView,
    allocation: Option<Allocation>,
}

/// One uploaded model: its geometry buffers, the textures it owns (not those
/// of a [`TextureCache`]), and draws grouped by blend. Freed explicitly via [`Mesh::destroy`].
struct Mesh {
    vertex_buffer: GpuBuffer,
    index_buffer: GpuBuffer,
    textures: Vec<GpuImage>,
    /// The keys of the textures it draws with from the world's [`TextureCache`], which counts it as a user of each.
    shared: Vec<String>,
    /// Some of its textures are drawn white for want of memory.
    lacks: bool,
    /// The pool its sets come from, when it is its own.
    pool: Option<vk::DescriptorPool>,
    opaque_draws: Vec<DrawCall>,
    alpha_draws: Vec<DrawCall>,
    additive_draws: Vec<DrawCall>,
    modulate_draws: Vec<DrawCall>,
    /// The ranges drawn into the shadow map.
    shadow_draws: Vec<shadow_pass::ShadowDraw>,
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
    /// Bytes between the skin buffer's per-frame copies (0: one copy, never
    /// rewritten). Set 1 is bound at `slot * skin_stride`.
    skin_stride: u32,
    /// This mesh's layered-material constants, when it has any.
    material_buffer: Option<GpuBuffer>,
    /// Bytes between the material buffer's per-frame copies: non-zero only
    /// when texture animators rewrite it. Layered draws bind set 2 at
    /// `slot * material_stride`.
    material_stride: u32,
    /// Layers whose texture coordinates animate (rows in `material_buffer`).
    texture_animators: Vec<TextureAnimator>,
    /// The sky dome: drawn with the dome colour (`scene.wgsl` `sky_dome`)
    /// instead of a texture.
    dome: bool,
    /// World terrain: world-space geometry lit by the shader's terrain path.
    terrain: bool,
    /// For terrain, the bounding sphere of each of `opaque_draws`, its cells, in the world; empty for the rest.
    cells: Vec<(Vec3, f32)>,
    /// The land past the view distance: world-space geometry in the fog's colour (`scene/fog.rs`).
    far_land: bool,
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
            gpu_memory::free_image(allocator, a);
        }
    }
}

/// Write a character's pose for frame `slot`: the body's skinning matrices, and
/// each costume piece's, driven by the body bone (same id) that drives it.
fn write_character_pose(c: &mut Character, body_skin: &[Mat4], slot: usize) {
    let sheathed = c.sheathed();
    let stride = c.mesh.skin_stride;
    if let Some(buf) = &mut c.mesh.skin_buffer {
        write_skin_buffer(buf, slot, stride, body_skin);
    }
    for att in &mut c.attachments {
        if att.mesh.skin_buffer.is_none() {
            continue;
        }
        let mats = att.pose(body_skin, sheathed);
        let stride = att.mesh.skin_stride;
        if let Some(buf) = &mut att.mesh.skin_buffer {
            write_skin_buffer(buf, slot, stride, &mats);
        }
    }
}

impl Attachment {
    /// The piece's skinning matrices for the body posed as `body_skin`, with the left and the right weapon model
    /// `sheathed` or not.
    fn pose(&self, body_skin: &[Mat4], sheathed: [bool; 2]) -> Vec<Mat4> {
        match &self.hold {
            Some(hold) => match hold.at(sheathed).or(hold.sheathed).or(hold.drawn) {
                Some(anchor) => anchored_skin(anchor, self.driver.len(), body_skin),
                None => vec![Mat4::IDENTITY; self.driver.len()],
            },
            None => attachment_skin(&self.driver, body_skin),
        }
    }

    /// Whether it is to be seen: a held model hangs from nothing where its weapon has no point.
    fn shown(&self, sheathed: [bool; 2]) -> bool {
        self.hold.as_ref().is_none_or(|h| h.at(sheathed).is_some())
    }
}

/// A point an item model hangs from: a body bone, and the point's transform on top of that bone's skinning matrix
/// ([`attachment_anchor`]).
type Anchor = (usize, Mat4);

/// Where a model held in the hand of `side` (0 the right one's, 1 the left's) hangs while it is sheathed and while it
/// is drawn, `None` for not shown ([`crate::costume::HoldPoints`]).
#[derive(Debug, Clone, Copy)]
struct Hold {
    side: u8,
    sheathed: Option<Anchor>,
    drawn: Option<Anchor>,
}

impl Hold {
    /// The one at `points`, on a body whose points `find` finds; `None` if that body can show it nowhere.
    fn of(side: u8, points: HoldPoints, find: impl Fn(u16) -> Option<Anchor>) -> Option<Hold> {
        let find = |point| if point == 0 { None } else { find(point) };
        let hold = Hold { side, sheathed: find(points.sheathed), drawn: find(points.drawn) };
        hold.sheathed.or(hold.drawn).map(|_| hold)
    }

    /// Where it hangs, the left and the right model being `sheathed` or not.
    fn at(&self, sheathed: [bool; 2]) -> Option<Anchor> {
        if held_sheathed(sheathed, self.side) { self.sheathed } else { self.drawn }
    }

    /// The same for something `offset` off the model's origin.
    fn offset(&self, offset: Mat4) -> Hold {
        let by = |a: Option<Anchor>| a.map(|(bone, at)| (bone, at * offset));
        Hold { side: self.side, sheathed: by(self.sheathed), drawn: by(self.drawn) }
    }
}

/// Whether the model of `side` (0 the right hand's, 1 the left's) is, the left and the right one being `sheathed`.
fn held_sheathed([left, right]: [bool; 2], side: u8) -> bool {
    if side == 1 { left } else { right }
}

impl Character {
    /// Whether its left and its right weapon model are sheathed, for the one drawn with its own animator.
    fn sheathed(&self) -> [bool; 2] {
        self.animator.as_ref().map_or([true; 2], |a| a.actions.weapon.sheathed())
    }
}

/// Free a buffer and its memory.
fn free_buffer(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, buf: &mut GpuBuffer) {
    unsafe { device.destroy_buffer(buf.buffer, None) };
    if let Some(a) = buf.allocation.take() {
        let _ = allocator.lock().unwrap().free(a);
    }
}

/// Free a staged character's GPU objects: its meshes, skin atlas, and its own
/// descriptor pool (which releases every set allocated for it).
fn destroy_character(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, c: &mut Character) {
    c.mesh.destroy(device, allocator);
    for att in &mut c.attachments {
        att.mesh.destroy(device, allocator);
    }
    for image in c.atlases.drain(..) {
        destroy_image(device, allocator, Some(image));
    }
    unsafe { device.destroy_descriptor_pool(c.descriptor_pool, None) };
}

/// The meshes of `c`, the first of which owns its atlases and its pool: to free it as other meshes are, once no frame in
/// flight draws it.
fn character_meshes(c: Character) -> Vec<Mesh> {
    let mut body = c.mesh;
    body.textures.extend(c.atlases);
    body.pool = Some(c.descriptor_pool);
    std::iter::once(body).chain(c.attachments.into_iter().map(|a| a.mesh)).collect()
}

impl Mesh {
    /// Move what its textures' animations play on to scene time `elapsed_ms`, at second `hour` of the day.
    fn advance_play(&mut self, elapsed_ms: f32, hour: u32) {
        self.texture_animators.iter_mut().for_each(|a| a.play.advance(elapsed_ms, hour));
    }

    /// Write this frame's animated texture transforms (see
    /// [`TextureAnimator`]) into the host-mapped material constants.
    /// Write the animated texture rows into frame `slot`'s copy.
    fn animate_textures(&mut self, elapsed_ms: f32, slot: usize) {
        if self.texture_animators.is_empty() {
            return;
        }
        let base = slot * self.material_stride as usize;
        let Some(alloc) = self.material_buffer.as_mut().and_then(|b| b.allocation.as_mut()) else { return };
        let Some(dst) = alloc.mapped_slice_mut() else { return };
        for a in &self.texture_animators {
            let rows = a.rows(elapsed_ms);
            let bytes = bytemuck_cast(&rows);
            let at = base + a.offset;
            if let Some(d) = dst.get_mut(at..at + bytes.len()) {
                d.copy_from_slice(bytes);
            }
        }
    }

    fn destroy(&mut self, device: &ash::Device, allocator: &Arc<Mutex<Allocator>>) {
        for texture in self.textures.drain(..) {
            destroy_image(device, allocator, Some(texture));
        }
        unsafe {
            let mut alloc = allocator.lock().unwrap();
            device.destroy_buffer(self.vertex_buffer.buffer, None);
            if let Some(a) = self.vertex_buffer.allocation.take() {
                let _ = alloc.free(a);
            }
            device.destroy_buffer(self.index_buffer.buffer, None);
            if let Some(a) = self.index_buffer.allocation.take() {
                let _ = alloc.free(a);
            }
            for buf in [&mut self.skin_buffer, &mut self.material_buffer].into_iter().flatten() {
                device.destroy_buffer(buf.buffer, None);
                if let Some(a) = buf.allocation.take() {
                    let _ = alloc.free(a);
                }
            }
            if let Some(pool) = self.pool.take() {
                device.destroy_descriptor_pool(pool, None);
            }
        }
    }
}

/// What of a mesh or a figure is made so far. Dropped before it is done, for want of memory, all of it is let go of: with
/// the upload batch its copies are in, as none of it has been drawn ([`upload::discard`]).
struct Making<'a> {
    device: &'a ash::Device,
    allocator: &'a Arc<Mutex<Allocator>>,
    cache: Option<&'a Locked<TextureCache>>,
    buffers: Vec<GpuBuffer>,
    images: Vec<GpuImage>,
    /// [`Mesh::shared`].
    shared: Vec<String>,
}

impl<'a> Making<'a> {
    fn new(
        device: &'a ash::Device, allocator: &'a Arc<Mutex<Allocator>>, cache: Option<&'a Locked<TextureCache>>,
    ) -> Making<'a> {
        Making { device, allocator, cache, buffers: Vec::new(), images: Vec::new(), shared: Vec::new() }
    }

    /// Take over `mesh`, a part of a figure.
    fn take_mesh(&mut self, mesh: Mesh) {
        self.buffers.extend([mesh.vertex_buffer, mesh.index_buffer]);
        self.buffers.extend(mesh.skin_buffer.into_iter().chain(mesh.material_buffer));
        self.images.extend(mesh.textures);
        self.shared.extend(mesh.shared);
    }
}

impl Drop for Making<'_> {
    fn drop(&mut self) {
        if let Some(cache) = self.cache {
            let mut cache = cache.borrow_mut();
            self.images.extend(self.shared.drain(..).filter_map(|key| cache.release(&key)));
        }
        upload::discard(self.device, self.allocator, std::mem::take(&mut self.buffers), std::mem::take(&mut self.images));
    }
}

/// The pipelines: {scene, sky} × {opaque, alpha, additive}. Scene pipelines
/// depth-test (and opaque writes depth); sky pipelines ignore depth entirely.
struct Pipelines {
    scene_opaque: vk::Pipeline,
    scene_alpha: vk::Pipeline,
    scene_additive: vk::Pipeline,
    scene_modulate: vk::Pipeline,
    /// The scene's opaque and alpha pipelines for what lies on another surface ([`DrawCall::decal`]).
    decal_opaque: vk::Pipeline,
    decal_alpha: vk::Pipeline,
    sky_opaque: vk::Pipeline,
    sky_alpha: vk::Pipeline,
    sky_additive: vk::Pipeline,
    sky_modulate: vk::Pipeline,
    /// The sky's behind the world ([`Pass::Behind`]), by [`Blend::DRAW_ORDER`], and its clouds'.
    sky_behind: [vk::Pipeline; 4],
    cloud_behind: vk::Pipeline,
    /// The clouds, which alone of the sky leave their opacity in the target's alpha.
    cloud: vk::Pipeline,
    /// The marked models into the outline's mask, over the scene's depth as it stands.
    mask: vk::Pipeline,
    /// The see-through models ([`Pass::FadedDepth`], [`Pass::Faded`]): their depth alone, then what is opaque of them,
    /// blended (also what lies on another surface), what is blended and what glows.
    faded_depth: vk::Pipeline,
    faded_solid: vk::Pipeline,
    faded_decal: vk::Pipeline,
    faded_alpha: vk::Pipeline,
    faded_additive: vk::Pipeline,
    /// The glow of an effect over the unit it hangs on ([`Scene::draw_unit_glows`]), with [`Scene::glow_layout`].
    unit_glow: vk::Pipeline,
}

/// How [`Scene::draw_mesh`] draws a mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pass {
    /// With the pipeline of each draw's blend.
    Own,
    /// All with this one.
    With(vk::Pipeline),
    /// The depth of the opaque draws of a model that is to be see-through, so that only its nearest surface shows, as the
    /// client's translucent G-buffer has it (`spec/rules/spell-animation.md` §5.1).
    FadedDepth,
    /// Its colour, by its item's opacity.
    Faded,
    /// The sky after the world, where the world left the depth as it was cleared: only the sky that shows is shaded.
    /// The real client draws its sky first; the picture is the same.
    Behind,
}

impl Pipelines {
    /// The one of the scene's that draws a [`DrawCall::decal`] of `blend`; a glowing or modulating one takes the blend's own.
    fn for_decal(&self, blend: Blend) -> vk::Pipeline {
        match blend {
            Blend::Opaque => self.decal_opaque,
            Blend::Alpha => self.decal_alpha,
            _ => self.for_blend(false, blend),
        }
    }

    fn for_blend(&self, sky: bool, blend: Blend) -> vk::Pipeline {
        match (sky, blend) {
            (false, Blend::Opaque) => self.scene_opaque,
            (false, Blend::Alpha) => self.scene_alpha,
            (false, Blend::Additive) => self.scene_additive,
            (false, Blend::Modulate) => self.scene_modulate,
            (true, Blend::Opaque) => self.sky_opaque,
            (true, Blend::Alpha) => self.sky_alpha,
            (true, Blend::Additive) => self.sky_additive,
            (true, Blend::Modulate) => self.sky_modulate,
        }
    }

    /// The one that draws `d` of `blend` in `pass`.
    fn for_pass(&self, pass: Pass, sky: bool, blend: Blend, d: &DrawCall) -> vk::Pipeline {
        match (pass, blend) {
            (Pass::With(pipeline), _) => pipeline,
            (Pass::Behind, _) => self.sky_behind[Blend::DRAW_ORDER.iter().position(|&b| b == blend).unwrap_or(0)],
            (Pass::FadedDepth, _) => self.faded_depth,
            (Pass::Faded, Blend::Opaque) if d.decal => self.faded_decal,
            (Pass::Faded, Blend::Opaque) => self.faded_solid,
            (Pass::Faded, Blend::Alpha) => self.faded_alpha,
            (Pass::Faded, Blend::Additive) => self.faded_additive,
            _ if d.decal => self.for_decal(blend),
            _ => self.for_blend(sky, blend),
        }
    }
}

/// Sample a `Float3` keyframe track at `t_ms` (linear, clamped at the ends).
fn sample_vec3(track: &[(u32, [f32; 3])], t_ms: f32) -> Vec3 {
    match track {
        [] => Vec3::ZERO,
        [single] => Vec3::from_array(single.1),
        _ => {
            let (i, f) = track_segment(track, t_ms);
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
            let (i, f) = track_segment(track, t_ms);
            quat_of(track[i].1).slerp(quat_of(track[i + 1].1), f)
        }
    }
}

/// A stored quaternion, normalized (int16/16384 values are only near-unit).
fn quat_of(q: [f32; 4]) -> Quat {
    Quat::from_xyzw(q[0], q[1], q[2], q[3]).normalize()
}

/// Build an MVP for a camera-facing billboard sprite under the rotation-only sky
/// view. `placed` is the sprite's pivot after the model's placement rotation and
/// keeps its view-space position; each vertex's in-plane offset from the
/// *unrotated* `pivot` (the quad is authored in model XY around it) is applied
/// straight in view space, so the quad always faces the camera at its authored
/// size. (`view_rot` has no translation, so it rotates the pivot only.)
fn billboard_mvp(proj: Mat4, view_rot: Mat4, placed: Vec3, pivot: Vec3) -> Mat4 {
    let view_anchor = view_rot.transform_point3(placed);
    // model-view: linear part diag(1, 1, 0) screen-aligns the XY offset; the
    // translation restores the pivot's view-space position. The offset must be
    // taken from the model-space pivot: subtracting the rotated one shifted
    // the login sun from above the frame to beside the planet.
    let t = view_anchor - Vec3::new(pivot.x, pivot.y, 0.0);
    let model_view = Mat4::from_cols(
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 1.0, 0.0, 0.0),
        Vec4::ZERO,
        Vec4::new(t.x, t.y, t.z, 1.0),
    );
    proj * model_view
}

/// The placement rotation a `.sky` model gets from its sampled direction
/// (`elevation`/`azimuth` in degrees), as a glam column-major rotation.
/// As the client builds it (`FUN_1407d6080`, ARCHITECTURE.md "Sky model
/// placement"); the PreGame skies match the real client's screenshots.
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
fn track_segment<T>(track: &[(u32, T)], t_ms: f32) -> (usize, f32) {
    // Binary search: a character's tracks carry keys for every sequence on one
    // global timeline (thousands of keys), and this runs per track, per bone,
    // per frame, so a linear scan was the bulk of the scene's frame time.
    let last = track.len() - 1;
    if t_ms <= track[0].0 as f32 {
        return (0, 0.0);
    }
    if t_ms >= track[last].0 as f32 {
        return (last - 1, 1.0);
    }
    // First key strictly after `t_ms` (in 1..=last); its predecessor starts the span.
    let next = track.partition_point(|k| k.0 as f32 <= t_ms).clamp(1, last);
    let i = next - 1;
    let (t0, t1) = (track[i].0 as f32, track[next].0 as f32);
    let span = t1 - t0;
    let f = if span > 0.0 { (t_ms - t0) / span } else { 0.0 };
    (i, f)
}

/// The atlases a character's meshes paint from instead of their embedded
/// textures (see `costume`).
#[derive(Clone, Copy)]
struct CharacterAtlas {
    /// The skin atlas: substitution slots 1 and 2.
    skin: Option<AtlasMaps>,
    /// The armour atlas: substitution slots 5 and 6.
    armor: Option<AtlasMaps>,
    /// The hoverboard's: substitution slots 11 and 12, of the board's own models.
    board: Option<AtlasMaps>,
    /// The guild banner's: substitution slots 9 and 10.
    banner: Option<AtlasMaps>,
}

/// One of a character's atlases on the GPU.
#[derive(Clone, Copy)]
struct AtlasMaps {
    /// Its colour map alone, for the legacy path.
    set: vk::DescriptorSet,
    colour: vk::ImageView,
    /// Its normal map, for the materials' layers.
    normal: vk::ImageView,
}

impl CharacterAtlas {
    /// What a material's texture in substitution slot `slot` is read from.
    fn view(&self, slot: u16) -> Option<vk::ImageView> {
        match slot {
            SKIN_COLOUR_SLOT => self.skin.map(|a| a.colour),
            SKIN_NORMAL_SLOT => self.skin.map(|a| a.normal),
            ARMOR_COLOUR_SLOT => self.armor.map(|a| a.colour),
            ARMOR_NORMAL_SLOT => self.armor.map(|a| a.normal),
            BOARD_COLOUR_SLOT => self.board.map(|a| a.colour),
            BOARD_NORMAL_SLOT => self.board.map(|a| a.normal),
            BANNER_COLOUR_SLOT => self.banner.map(|a| a.colour),
            BANNER_NORMAL_SLOT => self.banner.map(|a| a.normal),
            _ => None,
        }
    }
}

/// Where a layer of a material reads one of its maps from.
#[derive(Debug, PartialEq, Eq)]
enum LayerMap<'a> {
    /// The wearer's atlas of the texture's substitution slot.
    Atlas(vk::ImageView),
    /// The model's own texture: it is in no substitution slot, or the wearer has no atlas for it.
    File(&'a str),
    /// The layer has none, and the map's blank fill stands in.
    Blank,
}

impl<'a> LayerMap<'a> {
    fn of(atlas: Option<&CharacterAtlas>, texture: Option<&'a openstar_vfs::m3::TextureRef>) -> LayerMap<'a> {
        let Some(texture) = texture else { return LayerMap::Blank };
        match atlas.zip(texture.slot).and_then(|(a, slot)| a.view(slot)) {
            Some(view) => LayerMap::Atlas(view),
            None if texture.path.is_empty() => LayerMap::Blank,
            None => LayerMap::File(&texture.path),
        }
    }
}

/// The M3 texture substitution slots of the skin atlas's colour and normal maps.
const SKIN_COLOUR_SLOT: u16 = 1;
const SKIN_NORMAL_SLOT: u16 = 2;

/// The M3 texture substitution slots of the armour atlas's colour and normal maps.
const ARMOR_COLOUR_SLOT: u16 = 5;
const ARMOR_NORMAL_SLOT: u16 = 6;

/// The M3 texture substitution slots of the hoverboard atlas's colour and normal maps.
const BOARD_COLOUR_SLOT: u16 = 11;
const BOARD_NORMAL_SLOT: u16 = 12;

/// The M3 texture substitution slots of the guild banner atlas's colour and normal maps (`PRP_HoloBanner_000.m3`).
const BANNER_COLOUR_SLOT: u16 = 9;
const BANNER_NORMAL_SLOT: u16 = 10;

/// A character standing on the character-select stage: its skinned body mesh,
/// the animator looping its idle, the costume pieces attached to the body
/// skeleton (head/eyes/hair/…). The stage places its model origin (see
/// [`backdrop::StageLayout::character`]).
struct Character {
    mesh: Mesh,
    animator: Option<Animator>,
    /// The body's bones, kept so attachments can be driven even when the body
    /// has no animator (posed at bind).
    body_bones: Arc<Vec<Bone>>,
    /// Costume pieces riding the body skeleton (face, eyes, hair, …).
    attachments: Vec<Attachment>,
    /// The composited atlases ([`CharacterAtlas`]), bound by the body and every piece. Owned
    /// here (not by any one mesh) and freed when the character leaves the stage.
    atlases: Vec<GpuImage>,
    /// Which of their mips the skin's and the armour's begin with, and how often they repeat over a metre
    /// ([`Costume::atlas_densities`]): from these the world tells when a figure needs others.
    atlas_levels: [usize; 2],
    atlas_densities: [Option<f32>; 2],
    /// This character's own descriptor pool (atlas + skin + any embedded-texture
    /// sets). Destroying it frees every set at once when the character leaves the
    /// stage, so switching characters never exhausts the scene's shared pool.
    descriptor_pool: vk::DescriptorPool,
}

/// A skin buffer's set 1 and the bytes between its per-frame copies, bound in place of a mesh's own.
type SkinBinding = (vk::DescriptorSet, u32);

/// A costume piece attached to the body skeleton. The piece is a skinned model
/// with its OWN skeleton that shares some bone ids with the body (see
/// `docs/CHARACTERS.md`): those shared bones are driven by the body's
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
    /// For a rigid piece held at a body attachment point (a weapon): its
    /// points. Every piece bone then takes `body_skin[bone] · offset`, and
    /// `driver` is unused.
    hold: Option<Hold>,
}

pub struct Scene {
    /// The frame slot [`Scene::update`] was last called for: which copy of
    /// the per-frame buffers this frame writes and binds.
    slot: usize,
    device: ash::Device,
    allocator: Arc<Mutex<Allocator>>,
    /// Kept so a character mesh can be built after construction (`set_character`).
    queue: vk::Queue,
    command_pool: vk::CommandPool,
    /// Where the world's models and figures are made into meshes, off this thread.
    builder: builder::Builder,

    pipelines: Pipelines,
    pipeline_layout: vk::PipelineLayout,
    /// [`Scene::pipeline_layout`] with a fifth set, the material of the effect whose glow is drawn on a unit.
    glow_layout: vk::PipelineLayout,
    set_layout: vk::DescriptorSetLayout,
    skin_set_layout: vk::DescriptorSetLayout,
    material_set_layout: vk::DescriptorSetLayout,
    descriptor_pool: vk::DescriptorPool,
    /// Written into every texture set's binding 1, which the shader no longer
    /// reads (see `texture_samplers`).
    sampler: vk::Sampler,
    /// The samplers the scene's textures are read through, in set 3
    /// (from binding 4, by [`TEXTURE_ADDRESSES`]), made from `sampler_settings` ([`crate::graphics`]).
    texture_samplers: [vk::Sampler; TEXTURE_SAMPLERS],
    sampler_settings: SamplerSettings,
    /// The device's largest anisotropy, if it can filter anisotropically.
    max_anisotropy: Option<f32>,
    /// `lod.viewDistance`: the world's far plane and draw distance.
    view_distance: f32,
    /// `lod.farFogDistance`: how far past that the shape of the land shows.
    far_distance: f32,
    /// `world.propScreenHeightPercentMin` ([`crate::graphics::prop_opacity`]).
    prop_height_min: f32,

    /// Shared white 1×1 fallback (used when a texture is missing).
    white: GpuImage,
    /// Descriptor set for the white fallback, reused when building a character.
    white_set: vk::DescriptorSet,
    /// Shared single-identity skin buffer that static meshes bind (set 1).
    identity_skin: GpuBuffer,
    /// Descriptor set for the identity skin, reused when building a character.
    identity_skin_set: vk::DescriptorSet,
    /// [`MaterialUniform::LEGACY`] and the set-2 descriptor set every
    /// single-texture draw binds.
    legacy_material: GpuBuffer,
    legacy_material_set: vk::DescriptorSet,
    /// Set 3: the shown sky's lighting SH and each drawn item's model-to-world
    /// matrix ([`SceneLighting`]), rewritten every frame by [`Scene::frame`]
    /// into that frame slot's copy.
    lighting_set_layout: vk::DescriptorSetLayout,
    lighting: Mutex<SceneLighting>,
    /// The sky rendered into a cube ([`Scene::draw_env`]), which
    /// the deferred light reflects, and when it last was, in ms since the scene began.
    env_map: EnvMap,
    env_drawn_ms: shared::SharedF32,
    /// The lighting's two tables as they were read for the scene, for the lightings made later (the costume
    /// windows'): reading them anew held the first such window's frame up.
    lighting_tables: Option<LightingTables>,
    /// The shadow map and what draws it ([`Scene::draw_shadows`]).
    shadow_pass: shadow_pass::ShadowPass,
    /// What the lights of the stage and the worlds shine through, kept for all of them.
    light_masks: LightMasks,
    /// The world's ground clutter ([`Scene::add_clutter`]).
    clutter_pass: clutter_pass::ClutterPass,
    /// `lod.landLod` ([`Scene::set_land_lod`]).
    land_lod: u32,
    /// The PreGame stage: its actors and the skies over it ([`stage`]).
    stage: stage::StageView,
    /// One uploaded mesh per distinct prop model of the PreGame map.
    prop_meshes: Vec<PropMesh>,
    /// The map's props near either screen, placed in world space.
    props: Vec<PlacedProp>,
    start: Instant,
    /// The scene time of the last update, and the model events the shown character's sequences came to since.
    updated_ms: f32,
    character_events: Vec<ModelCue>,
    /// The player's own figure in the world, if any.
    character: Option<Character>,
    /// The world the player is in; while set, it is drawn instead of the
    /// PreGame backdrops.
    world: Option<world_view::WorldView>,
    /// The ground telegraphs' pass, and what it draws this frame.
    telegraph_pass: Option<telegraphs::TelegraphPass>,
    telegraphs: Option<(Vec<TelegraphDraw>, TelegraphStyle)>,
    /// The model effects' particles' pass, and what it draws this frame.
    particle_pass: Option<particle_pass::ParticlePass>,
    /// The outline to draw this frame, with the unit the player's own figure stands for, and what draws it
    /// (`scene/outline.rs`).
    outline: Option<(crate::outline::OutlineDraw, Option<u32>)>,
    outline_pass: Option<outline::OutlinePass>,
    particle_draws: Vec<FxDraw>,
    /// The world's water and what draws it (`scene/water_pass.rs`).
    water_pass: Option<water_pass::WaterPass>,
    /// The full screen effects over the world (`scene/screen_pass.rs`).
    screen_pass: Option<screen_pass::ScreenPass>,
    /// The UI's costume windows (`scene/preview.rs`).
    previews: preview::PreviewPass,
    /// The shown character's skinning matrices last posed, for its attachment points.
    character_skin: Vec<Mat4>,
}

/// How many items' matrices the scene's set 3 has room for outside the world.
const STAGE_ITEMS: usize = 2048;

/// A prop or actor model uploaded once and drawn at every placement.
struct PropMesh {
    mesh: Mesh,
    /// Drives a skinned model's looping sequence (into `mesh.skin_buffer`).
    animator: Option<PropAnimator>,
    /// Model-space bounding sphere, for far-plane culling.
    center: Vec3,
    radius: f32,
}

/// One placed map prop.
struct PlacedProp {
    mesh: usize,
    world: Mat4,
}

/// The skinning matrices a prop's model is drawn with as its sequence starts ([`PropAnimator`]); `None` for a model
/// that is drawn as its vertices are stored.
pub(crate) fn prop_rest_skin(model: &Model) -> Option<Vec<Mat4>> {
    PropAnimator::new(model).map(|a| a.pose(0.0))
}

/// Loops a skinned prop's sequence: `prop_pose(t) · inverse_bind` per bone.
struct PropAnimator {
    bones: Arc<Vec<Bone>>,
    inverse_bind: Vec<Mat4>,
    play: PropPlay,
}

impl PropAnimator {
    /// What a placed prop plays ([`PropPlay::of`]). **PROVISIONAL**: what an unanimated actor plays was not read.
    fn new(model: &Model) -> Option<PropAnimator> {
        Some(PropAnimator::playing(model, PropPlay::of(model)?))
    }

    /// One for a creature, which stands; its stand can be a single frame, as a cinematic's actors' are.
    fn of_creature(model: &Model) -> Option<PropAnimator> {
        let still = || model.animations.iter().find(|a| a.sequence_id == 150).map(|a| PropPlay::window(a.start_ms, 0));
        let play = PropPlay::sequence(model, 150).or_else(|| PropPlay::of(model)).or_else(still);
        Some(PropAnimator::playing(model, play?))
    }

    fn playing(model: &Model, play: PropPlay) -> PropAnimator {
        PropAnimator {
            bones: model.bones.clone(),
            inverse_bind: model.bones.iter().map(|b| Mat4::from_cols_array(&b.inverse_bind)).collect(),
            play,
        }
    }

    fn pose(&self, elapsed_ms: f32) -> Vec<Mat4> {
        let world = match self.play.layers(elapsed_ms)[..] {
            [(time, _)] => backdrop::prop_pose(&self.bones, time),
            ref layers => blended_world_transforms(&self.bones, layers.iter().copied()),
        };
        world
            .iter()
            .zip(&self.inverse_bind)
            .map(|(w, ib)| *w * *ib)
            .collect()
    }

    /// [`PropAnimator::pose`] with the billboard bones turned toward the
    /// camera, for a model drawn at `world` seen from `eye` with screen-up
    /// `up` (world space).
    fn pose_facing(&self, elapsed_ms: f32, world: Mat4, eye: Vec3, up: Vec3) -> Vec<Mat4> {
        let mut skin = self.pose(elapsed_ms);
        billboard_bones(&mut skin, &self.bones, world, eye, up);
        skin
    }
}

/// Turn the skinning matrices of billboard bones (M3 bone flags `0x1` and
/// `0x80`) toward the camera, as the client's bone update does
/// (`FUN_140300fd0`, two of the `flags & 0x428f` modes; `0x80` is tested
/// first). It works on the bone's skinning matrix in the instance's space,
/// with up `U = (0, 1, 0)` (`DAT_140c77870`, set in `FUN_1401a3470`),
/// `e = −normalize(translation)` toward the camera and `X̂ = normalize(U × e)`;
/// the translation stays, each axis keeps its length:
///
/// - `0x1`: X ← X̂, Y ← e, Z ← −(e × X̂), so the bone's XZ plane faces the
///   camera;
/// - `0x80`: X ← X̂, Y ← e × X̂, Z ← e, so its XY plane does.
///
/// That space is view space: `ModelVS` passes the palette-transformed
/// position on as the pixel shader's view position (`ModelPS` fades on its
/// `−z` and against linear scene depth), so the camera sits at the origin
/// and `U` is screen up. Cross products don't depend on the frame, so this
/// is done in world space with the camera's up. If the client's view space
/// is mirrored, its X axis is flipped, which a round glow doesn't show.
///
/// In `PRP_Planet_All_000` the atmosphere glow quads (material 11) hang on
/// `0x1` bones 3, 11 and 18, and the limb shells of materials 7 and 8 on
/// `0x80` bones 5 and 10: without the turn, the main planet's shell showed
/// as a jagged band across its lower left. The effect models' bones take the
/// other modes too, and hand the turn down to their children
/// ([`standing_transforms`]).
fn billboard_bones(skin: &mut [Mat4], bones: &[Bone], world: Mat4, eye: Vec3, up: Vec3) {
    let inverse_world = world.inverse();
    for (m, bone) in skin.iter_mut().zip(bones) {
        if !is_billboard(bone) {
            continue;
        }
        let s = world * *m;
        if let Some(facing) = turned(bone.flags & 0x81, s, Some(View { eye, up })) {
            *m = inverse_world * facing;
        }
    }
}

/// Where the camera is and which way is up on its screen.
#[derive(Debug, Clone, Copy)]
pub(crate) struct View {
    pub eye: Vec3,
    pub up: Vec3,
}

/// The skinning matrix `s`, in the world, of a bone with M3 flags `flags` turned as `FUN_140300fd0` turns it (from
/// `0x14030290d`), each axis keeping its length, `None` for one left as it is. With `e` toward the camera:
/// - `0x200`, before the others: upright, Y the world's up (the view's `+0x100`), Z ← X × Y and X ← Y × Z, so that it
///   keeps only its heading. It needs no camera;
/// - then the first of `0x80`, `0x1` ([`billboard_bones`]), `0x2` (about its own X: Y ← e × X, Z ← X × Y) and `0x4`
///   (about its own Y: X ← Y × e, Z ← X × Y).
///
/// `0x8` (two bones of the spell effect models) and `0x4000` (none) are not ported.
fn turned(flags: u16, s: Mat4, view: Option<View>) -> Option<Mat4> {
    let axes = [s.x_axis, s.y_axis, s.z_axis].map(|a| a.truncate());
    let lengths = axes.map(Vec3::length);
    // A triad of unit axes, `None` when one has no direction (a bone scaled to nothing).
    let unit = |v: Vec3| v.try_normalize();
    let mut turned = None;
    if flags & 0x200 != 0 {
        turned = unit(axes[0].cross(Vec3::Y)).map(|z| [Vec3::Y.cross(z), Vec3::Y, z]);
    }
    let [x, y, _] = turned.unwrap_or(axes);
    let facing = view.and_then(|view| {
        let e = unit(view.eye - s.w_axis.truncate())?;
        let screen = || unit(view.up.cross(e)).map(|a| (a, e.cross(a)));
        match flags {
            f if f & 0x80 != 0 => screen().map(|(a, b)| [a, b, e]),
            f if f & 0x1 != 0 => screen().map(|(a, b)| [a, e, -b]),
            f if f & 0x2 != 0 => {
                let y = unit(e.cross(x))?;
                Some([unit(x)?, y, unit(x.cross(y))?])
            }
            f if f & 0x4 != 0 => {
                let x = unit(y.cross(e))?;
                Some([x, unit(y)?, unit(x.cross(y))?])
            }
            _ => None,
        }
    });
    let [x, y, z] = facing.or(turned)?;
    let [a, b, c] = lengths;
    Some(Mat4::from_cols((x * a).extend(0.0), (y * b).extend(0.0), (z * c).extend(0.0), s.w_axis))
}

/// The local poses of a model whose bones play different sequences: bone `b` those of `sets[set_of(b)]`.
pub(crate) fn mixed_locals(bones: &[Bone], sets: &[&[(f32, f32)]], set_of: impl Fn(&Bone) -> usize) -> Vec<LocalTransform> {
    let pose = |layers: &&[(f32, f32)]| stacked_pose(bones, layers.iter().copied()).unwrap_or_else(|| local_pose(bones, None));
    let mut poses: Vec<_> = sets.iter().map(pose).collect();
    if poses.len() == 1 {
        return poses.remove(0);
    }
    bones.iter().enumerate().map(|(i, b)| poses[set_of(b)][i]).collect()
}

/// `locals` down the hierarchy of an effect model standing at `world`, with the bones that face the camera or stand
/// upright turned ([`turned`]). Their children build on the turn: `FUN_140300fd0` drops a turned bone's pose, and takes
/// it back from the skinning matrix (`FUN_1402f15d0`) for the first child that asks.
///
/// The bones whose id is in `held` stand where that says, in the world, whatever their tracks and parents (the
/// instance's vtable `+0x1e8` and `+0x1f0`, bone `+0x10`, `FUN_140300fd0` from `0x140301c5c`). What is held is the
/// bone's skinning matrix (`+0x338` is written with it, `0x140301cd7` and `0x140301d47`), so its inverse bind does not
/// move it.
pub(crate) fn standing_transforms(
    bones: &[Bone], locals: &[LocalTransform], world: Mat4, view: Option<View>, held: &[(u16, Mat4)],
) -> Vec<Mat4> {
    if held.is_empty() && bones.iter().all(|b| b.flags & FACING_FLAGS == 0) {
        return compose_pose(bones, locals);
    }
    let from_world = world.inverse();
    compose_turned(bones, locals, |bone, pose| {
        let inverse_bind = Mat4::from_cols_array(&bone.inverse_bind);
        let bind = (inverse_bind.determinant() != 0.0).then(|| inverse_bind.inverse());
        if let Some((_, at)) = held.iter().find(|(id, _)| *id == bone.id) {
            return Some(from_world * *at * bind.unwrap_or(Mat4::IDENTITY));
        }
        if bone.flags & FACING_FLAGS == 0 {
            return None;
        }
        let bind = bind?;
        let s = turned(bone.flags, world * pose * inverse_bind, view)?;
        Some(from_world * s * bind)
    })
}

/// The bone flags [`turned`] acts on.
const FACING_FLAGS: u16 = 0x287;

impl Scene {
    /// Build both PreGame backdrops from the mounted data: the map props near
    /// each screen, both skies and the actor rigs. Missing pieces are logged and
    /// skipped; missing textures fall back to white.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        queue: vk::Queue,
        command_pool: vk::CommandPool,
        // The queue's family, for the command pools of the uploads recorded off this thread.
        queue_family: u32,
        color_format: vk::Format,
        depth_format: vk::Format,
        fs: &FileSystem,
        max_anisotropy: Option<f32>,
        sampler_settings: SamplerSettings,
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

        // --- descriptor set 2: layered material: 4 colour + 4 mask maps, then
        // the constants (binding 8), then a skin's mask and ramp ------------------
        let material_bindings: Vec<vk::DescriptorSetLayoutBinding> = (0..MATERIAL_VIEWS)
            .map(|b| {
                vk::DescriptorSetLayoutBinding::default()
                    .binding(material_binding(b))
                    .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::FRAGMENT)
            })
            .chain(std::iter::once(
                vk::DescriptorSetLayoutBinding::default()
                    .binding(8)
                    .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
                    .descriptor_count(1)
                    .stage_flags(vk::ShaderStageFlags::FRAGMENT),
            ))
            .collect();
        let material_set_layout = unsafe {
            device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&material_bindings),
                None,
            )?
        };

        // --- descriptor set 1: per-mesh skinning-matrix storage buffer -------
        let skin_bindings = [vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER_DYNAMIC)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::VERTEX)];
        let skin_set_layout = unsafe {
            device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&skin_bindings),
                None,
            )?
        };

        // --- descriptor set 3: scene lighting (sky SH + per-item world
        // matrices, the lighting tables, the sky environment cube + sampler, the
        // textures' samplers, the shadow map + sampler)
        let lighting_bindings = [
            (0, vk::DescriptorType::STORAGE_BUFFER_DYNAMIC),
            (1, vk::DescriptorType::STORAGE_BUFFER),
            (2, vk::DescriptorType::SAMPLED_IMAGE),
            (3, vk::DescriptorType::SAMPLER),
            (4, vk::DescriptorType::SAMPLER),
            (5, vk::DescriptorType::SAMPLER),
            (6, vk::DescriptorType::SAMPLER),
            (7, vk::DescriptorType::SAMPLER),
            (shadow_pass::SHADOW_MAP_BINDING, vk::DescriptorType::SAMPLED_IMAGE),
            (shadow_pass::SHADOW_SAMPLER_BINDING, vk::DescriptorType::SAMPLER),
            (LIGHT_MASKS_BINDING, vk::DescriptorType::STORAGE_BUFFER),
        ]
        .map(|(b, ty)| {
            vk::DescriptorSetLayoutBinding::default()
                .binding(b)
                .descriptor_type(ty)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT)
        });
        let lighting_set_layout = unsafe {
            device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&lighting_bindings),
                None,
            )?
        };

        let push_ranges = [vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT)
            .offset(0)
            .size(std::mem::size_of::<PushConstants>() as u32)];
        let set_layouts = [set_layout, skin_set_layout, material_set_layout, lighting_set_layout];
        let pipeline_layout = unsafe {
            device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(&set_layouts)
                    .push_constant_ranges(&push_ranges),
                None,
            )?
        };

        let glow_sets = [set_layout, skin_set_layout, material_set_layout, lighting_set_layout, material_set_layout];
        let glow_layout = unsafe {
            device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&glow_sets).push_constant_ranges(&push_ranges),
                None,
            )?
        };

        // scene = depth test on (opaque writes depth); sky = no depth at all.
        let biased = |depth_test: bool, depth_write: bool, blend: Blend, bias: f32| {
            build_pipeline(
                device, pipeline_layout, vs_module, (fs_module, c"fs_main"), color_format, depth_format,
                depth_test, depth_write, bias, blend_state(blend),
            )
        };
        let build = |depth_test: bool, depth_write: bool, blend: Blend| biased(depth_test, depth_write, blend, 0.0);
        // The sky's models leave the target's alpha as it is (`FUN_1403283c0`: write mask 7, 0xF for the clouds): in the
        // environment cube it is the clouds' alone, which shade the ground.
        let sky_tested = |blend: Blend, depth_test: bool| {
            let rgb = vk::ColorComponentFlags::R | vk::ColorComponentFlags::G | vk::ColorComponentFlags::B;
            let state = blend_state(blend).color_write_mask(rgb);
            build_pipeline(
                device, pipeline_layout, vs_module, (fs_module, c"fs_main"), color_format, depth_format, depth_test, false,
                0.0, state,
            )
        };
        let sky = |blend: Blend| sky_tested(blend, false);
        let mut sky_behind = [vk::Pipeline::null(); 4];
        for (pipeline, blend) in sky_behind.iter_mut().zip(Blend::DRAW_ORDER) {
            *pipeline = sky_tested(blend, true)?;
        }
        let faded = |entry: &std::ffi::CStr, blend: Blend, bias: f32| {
            build_pipeline(
                device, pipeline_layout, vs_module, (fs_module, entry), color_format, depth_format, true, false, bias,
                blend_state(blend),
            )
        };
        let pipelines = Pipelines {
            scene_opaque: build(true, true, Blend::Opaque)?,
            scene_alpha: build(true, false, Blend::Alpha)?,
            scene_additive: build(true, false, Blend::Additive)?,
            scene_modulate: build(true, false, Blend::Modulate)?,
            decal_opaque: biased(true, true, Blend::Opaque, DECAL_BIAS)?,
            decal_alpha: biased(true, false, Blend::Alpha, DECAL_BIAS)?,
            sky_opaque: sky(Blend::Opaque)?,
            sky_alpha: sky(Blend::Alpha)?,
            sky_additive: sky(Blend::Additive)?,
            sky_modulate: sky(Blend::Modulate)?,
            // One over the other: INV_DST_ALPHA, ONE.
            cloud: build(false, false, Blend::Alpha)?,
            sky_behind,
            cloud_behind: build(true, false, Blend::Alpha)?,
            mask: build_pipeline(
                device, pipeline_layout, vs_module, (fs_module, c"fs_mask"), outline::MASK_FORMAT, depth_format,
                true, false, 0.0, blend_state(Blend::Opaque),
            )?,
            faded_depth: build_pipeline(
                device, pipeline_layout, vs_module, (fs_module, c"fs_main"), color_format, depth_format, true, true, 0.0,
                blend_state(Blend::Opaque).color_write_mask(vk::ColorComponentFlags::empty()),
            )?,
            faded_solid: faded(c"fs_faded_solid", Blend::Alpha, 0.0)?,
            faded_decal: faded(c"fs_faded_solid", Blend::Alpha, DECAL_BIAS)?,
            faded_alpha: faded(c"fs_faded_alpha", Blend::Alpha, 0.0)?,
            faded_additive: faded(c"fs_faded_additive", Blend::Additive, 0.0)?,
            unit_glow: build_pipeline(
                device, glow_layout, vs_module, (fs_module, c"fs_unit_glow"), color_format, depth_format, true, false, 0.0,
                blend_state(Blend::Additive),
            )?,
        };
        let shadow_pass = shadow_pass::ShadowPass::new(device, allocator, pipeline_layout, vs_module, fs_module)?;
        let clutter_pass = clutter_pass::ClutterPass::new(
            device, allocator, queue, command_pool, set_layout, lighting_set_layout, color_format, depth_format,
        )?;

        unsafe {
            device.destroy_shader_module(vs_module, None);
            device.destroy_shader_module(fs_module, None);
        }

        // A generous shared pool: every prop's and sky model's textures.
        // (Each staged character gets its own pool; see `set_character`.)
        let descriptor_pool = create_descriptor_pool(device, 1024)?;

        let sampler = unsafe {
            device.create_sampler(
                &vk::SamplerCreateInfo::default()
                    .mag_filter(vk::Filter::LINEAR)
                    .min_filter(vk::Filter::LINEAR)
                    .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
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
        let (identity_skin, identity_skin_set, _) = make_skin_set(
            device, allocator, descriptor_pool, skin_set_layout, &[Mat4::IDENTITY],
        )?;

        let legacy_material = upload_buffer(
            device, allocator, bytemuck_cast(&[MaterialUniform::LEGACY]),
            vk::BufferUsageFlags::UNIFORM_BUFFER, "scene.legacy_material",
        )?;
        let legacy_material_set = allocate_material_set(
            device, descriptor_pool, material_set_layout, legacy_material.buffer, 0,
            [white.view; MATERIAL_VIEWS],
        )?;

        // Room for the PreGame map's props and the character creation's line-up, each with its costume pieces.
        let tables = LightingTables::load(fs);
        let env_map = EnvMap::new(device, allocator, color_format, depth_format)?;
        let texture_samplers = create_texture_samplers(device, sampler_settings, max_anisotropy)?;
        let light_masks = LightMasks::new(device, allocator)?;
        let lighting = SceneLighting::new(
            device, allocator, descriptor_pool, lighting_set_layout, STAGE_ITEMS, tables.as_ref(),
            &env_map, &shadow_pass, &light_masks, texture_samplers,
        )?;

        let start = Instant::now();
        let mut scene = Scene {
            device: device.clone(),
            allocator: allocator.clone(),
            queue,
            command_pool,
            builder: builder::Builder::new(device, allocator, queue, command_pool, queue_family, start),
            pipelines,
            pipeline_layout,
            glow_layout,
            set_layout,
            skin_set_layout,
            material_set_layout,
            descriptor_pool,
            sampler,
            texture_samplers,
            sampler_settings,
            max_anisotropy,
            view_distance: crate::world::LOAD_RADIUS,
            prop_height_min: 4.0,
            far_distance: crate::world::FAR_RADIUS,
            white,
            white_set,
            identity_skin,
            identity_skin_set,
            legacy_material,
            legacy_material_set,
            lighting_set_layout,
            lighting: Mutex::new(lighting),
            env_map,
            shadow_pass,
            light_masks,
            clutter_pass,
            land_lod: crate::graphics::GraphicsSettings::default().land_lod,
            stage: stage::StageView::default(),
            slot: 0,
            prop_meshes: Vec::new(),
            props: Vec::new(),
            start,
            env_drawn_ms: shared::SharedF32::new(f32::NEG_INFINITY),
            lighting_tables: tables,
            updated_ms: 0.0,
            character_events: Vec::new(),
            character: None,
            world: None,
            telegraph_pass: None,
            telegraphs: None,
            particle_pass: None,
            outline: None,
            outline_pass: None,
            particle_draws: Vec::new(),
            water_pass: None,
            screen_pass: None,
            previews: preview::PreviewPass::new(color_format, depth_format),
            character_skin: Vec::new(),
        };
        scene.load_stage_map(fs);
        // `OPENSTAR_SCENE_TIME=<seconds>` starts the scene clock (camera
        // loop, animated props) that far in, for reproducible captures.
        scene.start = std::env::var("OPENSTAR_SCENE_TIME")
            .ok()
            .and_then(|s| s.parse::<f32>().ok())
            .and_then(|secs| Instant::now().checked_sub(std::time::Duration::from_secs_f32(secs.max(0.0))))
            .unwrap_or_else(Instant::now);
        Ok(scene)
    }

    /// The current backdrop's sky post-processing (bloom and colour grade).
    pub fn post_process(&self) -> PostProcess {
        if let Some(w) = &self.world {
            let post = w.post_process();
            // Low health and death take the world's colour (`0x140360c2c`).
            let saturation = post.saturation * self.screen_pass.as_ref().map_or(1.0, |p| p.saturation);
            return PostProcess { saturation, ..post };
        }
        self.stage_sky().map_or(PostProcess::NEUTRAL, |s| s.light.post)
    }

    /// The colour correction of the world's skies; `None` for a scene whose skies have none, as the PreGame ones'.
    pub fn color_lut(&self) -> Option<&Arc<ColorLut>> {
        self.world.as_ref()?.color_lut()
    }

    /// Whether `settings` differ from the texture sampler's, so that
    /// [`Scene::set_sampler`] has something to do.
    pub fn sampler_differs(&self, settings: SamplerSettings) -> bool {
        self.sampler_settings != settings
    }

    /// Every set 3 there is, to rewrite what they share: the textures' samplers and the shadow map.
    fn lighting_sets(&self) -> Vec<vk::DescriptorSet> {
        let own = self.lighting.lock().unwrap().set;
        let others = [
            self.world.as_ref().map(|w| w.lighting_set()),
            self.previews.lighting_set(),
            self.screen_pass.as_ref().and_then(|p| p.lighting_set()),
        ];
        std::iter::once(own).chain(others.into_iter().flatten()).collect()
    }

    /// Read every texture through samplers made for `settings`. The GPU must
    /// be idle (`GfxContext::scene_idle`): set 3 is rewritten in place.
    pub fn set_sampler(&mut self, settings: SamplerSettings) -> Result<()> {
        if self.sampler_settings == settings {
            return Ok(());
        }
        let samplers = create_texture_samplers(&self.device, settings, self.max_anisotropy)?;
        for set in self.lighting_sets() {
            write_texture_samplers(&self.device, set, samplers);
        }
        for old in std::mem::replace(&mut self.texture_samplers, samplers) {
            unsafe { self.device.destroy_sampler(old, None) };
        }
        self.sampler_settings = settings;
        log::info!(target: "cvars", "texture filter {:?}, mip bias {}", settings.filter, settings.lod_bias);
        Ok(())
    }

    /// `lod.viewDistance` and `lod.farFogDistance`: how far the world is drawn, and the land's shape in the fog.
    pub fn set_view_distance(&mut self, distance: f32, far_distance: f32) {
        (self.view_distance, self.far_distance) = (distance, far_distance);
        if let Some(world) = self.world.as_mut() {
            (world.view_distance, world.far_distance) = (distance, far_distance);
        }
    }

    /// `world.propScreenHeightPercentMin`: the props that show smaller are left out.
    pub fn set_prop_height_min(&mut self, percent: f32) {
        self.prop_height_min = percent;
        if let Some(world) = self.world.as_mut() {
            world.prop_height_min = percent;
        }
    }

    /// `lod.landLod`: over 0 the ground's layers cover each other by their heights, and the ground's and its clutter's
    /// normal maps are drawn.
    pub fn set_land_lod(&mut self, level: u32) {
        self.land_lod = level;
    }

    /// Show `costume` as the player's own figure in the world (replacing any
    /// current one): the skinned body looping its idle, plus each costume piece
    /// (head/eyes/hair/…) riding the body skeleton. Pass the same `fs` the scene was built
    /// from so textures resolve.
    pub fn set_character(
        &mut self,
        costume: &Costume,
        fs: Option<&FileSystem>,
    ) -> Result<()> {
        // In the world, the unit in other gear: its weapon stays drawn.
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        let was = self.character.as_ref().filter(|_| self.world.is_some()).and_then(|c| c.animator.as_ref());
        let was = was.map(|a| (a.state(), a.signature(), a.actions.clone()));
        self.clear_character();
        // Sets per character: the atlas, one skin set per mesh (body + pieces), and
        // — only without an atlas — one per embedded texture. 64 is ample.
        let pool = create_descriptor_pool(&self.device, world_view::figure_sets(costume))?;
        match self.build_character(costume, fs.map(|f| f as &dyn TextureSource), pool, None, LayeredMaterials::All, None, [0; 2]) {
            Ok(mut c) => {
                if let (Some(anim), Some((mut state, body, actions))) = (&mut c.animator, was) {
                    let same_body = body == anim.signature();
                    if same_body {
                        // It goes on with what it is doing: a rider is dressed in the board while it jumps on.
                        anim.swap_state(&mut state);
                    }
                    anim.actions = actions.refigured(same_body, now_ms);
                }
                self.character = Some(c);
                Ok(())
            }
            Err(e) => {
                unsafe { self.device.destroy_descriptor_pool(pool, None) };
                Err(e)
            }
        }
    }

    /// What a mesh is made with here, on this thread.
    fn maker(&self) -> Maker<'_> {
        Maker {
            device: &self.device,
            allocator: &self.allocator,
            queue: self.queue,
            command_pool: self.command_pool,
            sets: self.shared_sets(),
            start: self.start,
        }
    }

    /// [`Maker::build_character`] on this thread.
    #[allow(clippy::too_many_arguments)]
    fn build_character(
        &self,
        costume: &Costume,
        fs: Option<&dyn TextureSource>,
        pool: vk::DescriptorPool,
        animator: Option<FigureAnimator>,
        layered: LayeredMaterials,
        cache: Option<&Locked<TextureCache>>,
        first_levels: [usize; 2],
    ) -> Result<Character> {
        self.maker().build_character(costume, fs, pool, animator, layered, cache, first_levels)
    }

    /// [`Maker::build_character_mesh`] on this thread.
    #[allow(clippy::too_many_arguments)]
    fn build_character_mesh(
        &self,
        model: &Model,
        pose: Option<&[Mat4]>,
        atlas_set: Option<CharacterAtlas>,
        layered: LayeredMaterials,
        fs: Option<&dyn TextureSource>,
        pool: vk::DescriptorPool,
        cache: Option<&Locked<TextureCache>>,
    ) -> Result<Mesh> {
        self.maker().build_character_mesh(model, pose, atlas_set, layered, fs, pool, cache)
    }
}

/// What meshes are made with: the device, the scene-wide sets they draw on and the scene's clock. The scene has one for
/// its own thread ([`Scene::maker`]), and the builder's thread one of its own (`scene/builder.rs`).
struct Maker<'a> {
    device: &'a ash::Device,
    allocator: &'a Arc<Mutex<Allocator>>,
    queue: vk::Queue,
    /// Where the uploads are recorded; unused on a thread that records apart ([`upload::apart`]).
    command_pool: vk::CommandPool,
    sets: SharedSets,
    /// When the scene's time began.
    start: Instant,
}

impl Maker<'_> {
    /// Upload `costume` into a staged [`Character`], allocating every descriptor
    /// set from `pool` (which the character then owns).
    #[allow(clippy::too_many_arguments)]
    fn build_character(
        &self,
        costume: &Costume,
        fs: Option<&dyn TextureSource>,
        pool: vk::DescriptorPool,
        animator: Option<FigureAnimator>,
        layered: LayeredMaterials,
        // As `build_mesh` takes it.
        cache: Option<&Locked<TextureCache>>,
        // The mips the skin's and the armour's atlas begin with.
        first_levels: [usize; 2],
    ) -> Result<Character> {
        let model = &costume.body;
        // What is made of it before a failure goes with this.
        let mut making = Making::new(self.device, self.allocator, cache);

        let FigureAnimator(mut animator, body_bones) = animator.unwrap_or_else(|| FigureAnimator::of(costume));
        // Build it at the first idle frame (or bind pose) so it stands correctly
        // from the very first rendered frame.
        let pose: Option<Vec<Mat4>> = if is_skinned(model) {
            Some(match &animator {
                Some(a) => a.pose(0.0),
                None => rest_skin(&model.bones),
            })
        } else {
            None
        };
        // Composite the skin atlas once and bind it to the body and every piece:
        // each model's own UVs address the whole atlas (see `costume`). Its colour
        // map goes to the models' substitution slot 1. When the atlas can't be
        // built, pieces fall back to their embedded textures (bare skin).
        // The normal maps go up with them, slot 2.
        let atlases = &mut making.images;
        type Atlas = crate::costume::SkinAtlas;
        let mut upload_atlas = |atlas: Option<&Atlas>, first: usize, name: &str| -> Result<Option<AtlasMaps>> {
            let Some(atlas) = atlas else { return Ok(None) };
            let mut upload = |levels: &[Vec<u8>]| -> Result<vk::ImageView> {
                let levels: Vec<&[u8]> = levels.iter().skip(first).map(Vec::as_slice).collect();
                let (width, height, format) = (atlas.width >> first, atlas.height >> first, vk::Format::R8G8B8A8_UNORM);
                let img = GpuImage::upload_levels(
                    self.device, self.allocator, self.queue, self.command_pool, width, height, format, &levels, name,
                )?;
                let view = img.view;
                atlases.push(img);
                Ok(view)
            };
            let colour = upload(&atlas.color)?;
            let normal = upload(&atlas.normal)?;
            let set = allocate_texture_set(self.device, pool, self.sets.set_layout, self.sets.sampler, colour)?;
            Ok(Some(AtlasMaps { set, colour, normal }))
        };
        let skin = upload_atlas(costume.skin.as_ref(), first_levels[0], "skin.atlas")?;
        let armor = upload_atlas(costume.armor.as_ref(), first_levels[1], "armor.atlas")?;
        let board = upload_atlas(costume.board.as_ref(), 0, "board.atlas")?;
        let banner = upload_atlas(costume.banner.as_ref(), 0, "banner.atlas")?;
        let worn = skin.is_some() || armor.is_some() || banner.is_some();
        let atlas_set = worn.then_some(CharacterAtlas { skin, armor, board: None, banner });
        let board_set = board.map(|board| CharacterAtlas { skin: None, armor: None, board: Some(board), banner: None });

        let atlases = std::mem::take(&mut making.images);
        let mesh = match self.build_character_mesh(model, pose.as_deref(), atlas_set, layered, fs, pool, cache) {
            Ok(mesh) => mesh,
            Err(e) => {
                making.images = atlases;
                return Err(e);
            }
        };

        // Tail, ear, hair and cloth chains play their keyframes like every other
        // bone: the idle and run sequences animate them (checked against the
        // real client's Aurin tail on character select). There is no physics
        // table in the M3 (see ARCHITECTURE.md "Tails and dangle bones").

        // The body's skinning matrices at t=0, to seed each attachment's initial
        // pose so pieces sit correctly on the very first frame.
        let body_skin0 = pose.clone().unwrap_or_else(|| vec![Mat4::IDENTITY; model.bones.len()]);

        // Diagnostic: OPENSTAR_ONLY_SLOT=<n> renders only that costume slot.
        let only_slot: Option<u16> =
            std::env::var("OPENSTAR_ONLY_SLOT").ok().and_then(|s| s.parse().ok());
        let mut attachments = Vec::new();
        // Of a figure that a piece of cannot be made nothing is left.
        let mut abandon = |mesh: Mesh, atlases: Vec<GpuImage>, attachments: Vec<Attachment>| {
            making.images.extend(atlases);
            making.take_mesh(mesh);
            attachments.into_iter().for_each(|a: Attachment| making.take_mesh(a.mesh));
        };
        for piece in &costume.pieces {
            if only_slot.is_some_and(|s| s != piece.slot) {
                continue;
            }
            let pm = &piece.model;
            if let Some(points) = piece.hold {
                let find = |id| attachment_anchor(&model.bones, model.attachment(id)?.bone);
                let Some(hold) = Hold::of(piece.side, points, find) else {
                    log::warn!("costume piece (slot {}): the body has none of {points:?}; skipping", piece.slot);
                    continue;
                };
                let bones = pm.bones.len().max(1);
                let init = hold.sheathed.map(|anchor| anchored_skin(anchor, bones, &body_skin0));
                // Its own textures: an object model is not painted from the figure's atlases. A hoverboard's have one.
                let init = init.unwrap_or_else(|| vec![Mat4::IDENTITY; bones]);
                let board = board_set.filter(|_| piece.slot != WEAPON_PRIMARY);
                let pmesh = match self.build_character_mesh(pm, Some(&init), board, layered, fs, pool, cache) {
                    Ok(mesh) => mesh,
                    Err(e) => {
                        abandon(mesh, atlases, attachments);
                        return Err(e);
                    }
                };
                log::info!("scene: costume piece slot {} ({} verts) at {points:?}", piece.slot, pm.vertices.len());
                if let Some(a) = animator.as_mut() {
                    a.hold(piece.slot, pm, points, &hold, self.start.elapsed().as_secs_f32() * 1000.0);
                    a.objects.extend(piece.object.clone().map(|object| ((piece.slot, piece.side), object)));
                }
                let driver = vec![None; bones];
                attachments.push(Attachment { mesh: pmesh, slot: piece.slot, driver, hold: Some(hold) });
                continue;
            }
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
            let pmesh = match self.build_character_mesh(pm, Some(&init), atlas_set, layered, fs, pool, cache) {
                Ok(mesh) => mesh,
                Err(e) => {
                    abandon(mesh, atlases, attachments);
                    return Err(e);
                }
            };
            log::info!(
                "scene: costume piece slot {} ({} verts, {} bones, {} driven)",
                piece.slot,
                pm.vertices.len(),
                pm.bones.len(),
                shared,
            );
            attachments.push(Attachment { mesh: pmesh, slot: piece.slot, driver, hold: None });
        }

        log::info!(
            "scene: character ({} verts, {} bones, {} pieces)",
            model.vertices.len(),
            model.bones.len(),
            attachments.len(),
        );
        Ok(Character {
            mesh,
            animator,
            body_bones,
            attachments,
            atlases,
            atlas_levels: first_levels,
            atlas_densities: costume.atlas_densities(),
            descriptor_pool: pool,
        })
    }

    /// Build a skinned character/costume mesh with the scene's shared resources.
    /// When `atlas_set` is set, every submesh paints from the shared skin atlas
    /// (the models' embedded textures are dev placeholders); otherwise each submesh
    /// keeps its own embedded texture.
    #[allow(clippy::too_many_arguments)]
    fn build_character_mesh(
        &self,
        model: &Model,
        pose: Option<&[Mat4]>,
        atlas_set: Option<CharacterAtlas>,
        layered: LayeredMaterials,
        fs: Option<&dyn TextureSource>,
        pool: vk::DescriptorPool,
        cache: Option<&Locked<TextureCache>>,
    ) -> Result<Mesh> {
        build_mesh(
            self.device,
            self.allocator,
            self.queue,
            self.command_pool,
            pool,
            &self.sets,
            model,
            fs,
            false,
            Mat4::IDENTITY,
            Vec4::ONE,
            pose,
            atlas_set,
            layered,
            cache,
        )
    }
}

impl Scene {
    /// Remove the player's figure. The caller must ensure the GPU is
    /// no longer drawing it (see `GfxContext::clear_character`, which waits on
    /// the in-flight frame).
    pub fn clear_character(&mut self) {
        if let Some(mut c) = self.character.take() {
            destroy_character(&self.device, &self.allocator, &mut c);
        }
    }

    /// Play the first of `ids` (`ModelSequence.tbl` ids, in preference order)
    /// the shown character carries; a no-op when it already plays it.
    /// Returns the sequence played, `None` without a character or a match.
    /// `lead_in` and `blend_ms`: see `Animator::play`. `class`: the legs' bone priority class (`locomotion_class`).
    pub fn play_character_sequence(
        &mut self,
        ids: &[u16],
        transitions: &HashMap<(u16, u16), u16>,
        lead_in: Option<u16>,
        blend_ms: Option<f32>,
        class: u32,
        going: f32,
    ) -> Option<u16> {
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        let anim = self.character.as_mut()?.animator.as_mut()?;
        (anim.legs_class, anim.going) = (Some(class), going);
        anim.play(ids, now_ms, transitions, lead_in, blend_ms)
    }

    /// The shown character dies with the first of `ids` it carries, or lies dead at once (see `Animator::die`).
    /// False without a character.
    pub fn character_dies(&mut self, ids: &[u16], lying: bool, table: &BonePriorities) -> bool {
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        let Some(anim) = self.character.as_mut().and_then(|c| c.animator.as_mut()) else { return false };
        anim.die(ids, now_ms as u32 as u16, now_ms, lying, table);
        true
    }

    /// Play the first of `lead_in` the character carries again, then the
    /// first of `ids`, even when that one is already playing (a double jump's
    /// start in the middle of the jump loop). `None` when it carries neither.
    pub fn replay_character_lead_in(&mut self, lead_in: &[u16], ids: &[u16]) -> Option<u16> {
        let now_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        self.character.as_mut()?.animator.as_mut()?.interject(lead_in, ids, now_ms)
    }

    /// Whether the shown character carries sequence `id`; `None` without a
    /// character (or without an animator).
    pub fn character_has_sequence(&self, id: u16) -> Option<bool> {
        let animator = self.character.as_ref()?.animator.as_ref()?;
        Some(animator.sequence(id).is_some())
    }

    /// Advance the animated props and the character, uploading their poses.
    /// Call once per frame before [`Scene::frame`] with the frame's slot
    /// (`0..FRAMES_IN_FLIGHT`): it writes that slot's copy of the host-mapped
    /// skin and material buffers the draw then reads, so the renderer must
    /// have waited on the slot's fence.
    pub fn update(&mut self, slot: usize) {
        self.slot = slot;
        let elapsed_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        if let Some(w) = &mut self.world {
            let part = crate::frame_profile::span("    update: retire");
            w.free_retired_meshes(&self.device, &self.allocator);
            self.clutter_pass.free_retired(&self.device, &self.allocator);
            drop(part);
            w.update(elapsed_ms, slot);
            let part = crate::frame_profile::span("    update: player");
            self.update_character(elapsed_ms);
            drop(part);
            let _part = crate::frame_profile::span("    update: water");
            self.update_water();
            self.updated_ms = elapsed_ms;
            return;
        }
        self.update_stage(elapsed_ms, slot);
    }

    /// Pose the player's figure for this frame.
    fn update_character(&mut self, elapsed_ms: f32) {
        if let Some(c) = &mut self.character {
            if let Some(anim) = &mut c.animator {
                // Only the world asks for the events.
                let from = if self.world.is_some() { self.updated_ms } else { elapsed_ms };
                anim.advance_hearing(from, elapsed_ms, |event| self.character_events.push(event));
            }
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
                None if !c.attachments.is_empty() => Some(rest_skin(&c.body_bones)),
                None => None,
            };
            if let Some(body_skin) = body_skin {
                write_character_pose(c, &body_skin, self.slot);
                self.character_skin = body_skin;
            }
        }
    }

    /// Record the scene draw into `cb` (inside an active dynamic-rendering pass
    /// with a bound colour+depth attachment of the pipeline's formats). The frame is [`Part::Ground`], which may be
    /// recorded into a list of its own beside the rest, then [`Part::Units`] and [`Part::Rest`], with
    /// [`Scene::draw_telegraphs`] before the units and [`Scene::cut_telegraphs`] after them when there are
    /// telegraphs. With water in view [`Part::Clutter`], [`Scene::draw_water`] and [`Part::Blended`] take the
    /// place of [`Part::Rest`].
    /// `mark` labels the GPU time since the last mark (the frame profile's `gpu sky`, `gpu opaque`, ...).
    pub fn draw(&self, cb: vk::CommandBuffer, extent: vk::Extent2D, frame: &Frame, part: Part, mark: &dyn Fn(&'static str)) {
        let device = &self.device;
        let aspect = extent.width.max(1) as f32 / extent.height.max(1) as f32;
        let camera = &frame.camera;
        // Both PreGame screens look through a model-attached camera.
        let fov_y = camera.fov_for_aspect(aspect);
        let view_proj = view_projection(camera, aspect, frame.near, frame.far);

        // The sky is a direction-only dome: the camera sits at the sky's origin
        // and only rotates, so sky models show at their authored angular size
        // with no parallax.
        let view_rot = Mat4::look_at_rh(Vec3::ZERO, camera.forward, camera.up);
        let sky_proj = Mat4::perspective_rh(fov_y, aspect, SKY_NEAR, 5000.0);

        unsafe {
            self.bind_lighting(cb, frame);
            set_viewport(device, cb, extent);

            // The sky goes after the ground, at the far end of the depth, so that what the world hides of it is not
            // shaded. `OPENSTAR_SKY_FIRST=1` draws it first with no depth, as it was, to compare.
            static SKY_FIRST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            let sky_first = *SKY_FIRST.get_or_init(|| std::env::var_os("OPENSTAR_SKY_FIRST").is_some());
            if part == Part::Ground && sky_first {
                self.draw_sky(cb, frame, sky_proj, view_rot, camera.forward, Pass::Own);
                mark("gpu sky");
            }
            // Each item's matrices, once for all four blend passes: the MVP
            // and the camera in the mesh's model space, for the layered
            // path's fades (the eye, and the view direction mapped so that
            // dot(model offset, it) is the world view depth).
            let placed: Vec<(Mat4, Vec3, Vec3)> = frame
                .items
                .iter()
                .map(|&(_, world, _, _)| {
                    let (eye, forward) = in_model(camera, world);
                    (view_proj * world, eye, forward)
                })
                .collect();
            // Then the scene, one blend pass at a time across every mesh, so
            // translucent surfaces land over all the opaque ones.
            let frustum = Frustum::new(view_proj);
            let mut bound = Bound::default();
            // Each item's per-submesh draws, looked up once: searching the list for every item in every pass was a
            // million comparisons a frame in a town.
            let mut submeshes_of: Vec<Option<&ItemDraw>> = vec![None; frame.items.len()];
            for d in frame.submeshes.iter().rev() {
                if let Some(slot) = submeshes_of.get_mut(d.item) {
                    *slot = Some(d);
                }
            }
            for blend in Blend::DRAW_ORDER {
                if blend == Blend::Alpha && part.has(false, false) && part != Part::Overlay {
                    self.draw_faded(cb, &mut bound, frame, &placed);
                }
                for (item, (&(mesh, _, cull, skin), &(mvp, eye, forward))) in frame.items.iter().zip(&placed).enumerate() {
                    if frame.faded.binary_search(&item).is_ok() {
                        continue;
                    }
                    if frame.overlay.contains(&item) != (part == Part::Overlay)
                        || !part.has(blend == Blend::Opaque, frame.ground.contains(&item))
                    {
                        continue;
                    }
                    if mesh.terrain {
                        if blend == Blend::Opaque {
                            self.draw_terrain(cb, &mut bound, mesh, mvp, &frustum, frame.horizon.as_ref());
                        }
                        continue;
                    }
                    // Most items have nothing to draw in the blended passes.
                    let none = match blend {
                        Blend::Opaque => false,
                        Blend::Alpha => mesh.alpha_draws.is_empty() && submeshes_of[item].is_none() && mesh.tint.w >= 254.0 / 255.0,
                        Blend::Additive => mesh.additive_draws.is_empty(),
                        Blend::Modulate => mesh.modulate_draws.is_empty(),
                    };
                    if none {
                        continue;
                    }
                    let submeshes = submeshes_of[item];
                    let item = item as u32;
                    self.draw_mesh(
                        cb, &mut bound, mesh, mvp, Some((eye, forward)), LEGACY_LIGHT, false, cull, blend, item, skin,
                        submeshes, Pass::Own,
                    );
                }
                if blend == Blend::Additive && part.has(false, false) && part != Part::Overlay {
                    self.draw_unit_glows(cb, &mut bound, frame, &placed);
                }
                if blend == Blend::Opaque && part.has_clutter() {
                    mark("gpu opaque");
                    self.draw_clutter(cb, frame, view_proj);
                    self.bind_lighting(cb, frame);
                    bound = Bound { draws: bound.draws, triangles: bound.triangles, ..Bound::default() };
                    mark("gpu clutter");
                    continue;
                }
                mark(match blend {
                    Blend::Opaque => "gpu opaque",
                    Blend::Alpha => "gpu alpha",
                    Blend::Modulate => "gpu modulate",
                    Blend::Additive => "gpu additive",
                });
            }
            if part == Part::Ground && !sky_first {
                // All of it at depth 1, which only what the world left untouched still has.
                set_viewport_depth(device, cb, extent, 1.0, 1.0);
                self.draw_sky(cb, frame, sky_proj, view_rot, camera.forward, Pass::Behind);
                set_viewport(device, cb, extent);
                mark("gpu sky");
            }
            // Every five seconds, as the scene's other counts.
            static LOGGED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let window = self.updated_ms as u64 / 5000;
            if crate::frame_profile::enabled() && LOGGED.swap(window, std::sync::atomic::Ordering::Relaxed) != window {
                let (items, Bound { draws, triangles, .. }) = (frame.items.len(), &bound);
                // How many of the items share their mesh with another, and what one draw for each mesh's uses would
                // leave: what instancing has to gain.
                let mut uses: HashMap<*const Mesh, (usize, usize)> = HashMap::new();
                for &(mesh, _, _, skin) in &frame.items {
                    let each = mesh.opaque_draws.len() + mesh.alpha_draws.len() + mesh.additive_draws.len() + mesh.modulate_draws.len();
                    let key = if skin.is_some() || mesh.terrain { std::ptr::null() } else { mesh as *const Mesh };
                    let e = uses.entry(key).or_insert((0, each));
                    e.0 += 1;
                }
                let (mut skinned, mut plain) = (0usize, 0usize);
                for &(mesh, _, _, skin) in &frame.items {
                    let each = mesh.opaque_draws.len() + mesh.alpha_draws.len() + mesh.additive_draws.len() + mesh.modulate_draws.len();
                    if skin.is_some() { skinned += each } else if !mesh.terrain { plain += each }
                }
                crate::frame_profile::note(format!("scene draws ({part:?})"), format!("{skinned} of skinned items, {plain} of plain ones"));
                if let Some(h) = &frame.horizon {
                    let (asked, hidden) = h.counts();
                    crate::frame_profile::note("horizon", format!(
                        "{} cells of land with {} stretches of curtain; of {asked} props and cells in view it hides {hidden}",
                        h.cells, h.stretches,
                    ));
                }
                let alone = uses.remove(&std::ptr::null()).map_or(0, |u| u.0);
                let shared: usize = uses.values().filter(|u| u.0 > 1).map(|u| u.0).sum();
                let instanced: usize = uses.values().map(|u| u.1).sum();
                crate::frame_profile::note(format!("scene draw ({part:?})"), format!(
                    "{items} items, {draws} draws, {triangles} triangles; {} meshes without a skin, {shared} items share one, {alone} skinned or terrain, {instanced} draws if each mesh were drawn once",
                    uses.len(),
                ));
            }
        }
    }

    /// Draw the see-through items ([`Frame::faded`]), `placed` as [`Scene::draw`] has it.
    unsafe fn draw_faded(&self, cb: vk::CommandBuffer, bound: &mut Bound, frame: &Frame, placed: &[(Mat4, Vec3, Vec3)]) {
        let depth = (Blend::Opaque, Pass::FadedDepth);
        for (blend, pass) in std::iter::once(depth).chain(Blend::DRAW_ORDER.map(|blend| (blend, Pass::Faded))) {
            for &item in &frame.faded {
                let ((mesh, _, cull, skin), (mvp, eye, forward)) = (frame.items[item], placed[item]);
                let submeshes = frame.submeshes.iter().find(|d| d.item == item);
                self.draw_mesh(
                    cb, bound, mesh, mvp, Some((eye, forward)), LEGACY_LIGHT, false, cull, blend, item as u32, skin,
                    submeshes, pass,
                );
            }
        }
    }

    /// Draw the effects' glows over the units they hang on ([`Frame::glows`]), `placed` as [`Scene::draw`] has it: each
    /// submesh of the unit once more, with the effect's skin and no light. **PROVISIONAL**: all as blend 3, which the
    /// skins that cover a whole model have but for a few.
    unsafe fn draw_unit_glows(&self, cb: vk::CommandBuffer, bound: &mut Bound, frame: &Frame, placed: &[(Mat4, Vec3, Vec3)]) {
        for glow in frame.glows.iter().filter(|g| g.block != 0) {
            for item in glow.items.clone() {
                let ((mesh, _, cull, skin), (mvp, eye, forward)) = (frame.items[item], placed[item]);
                let submeshes = frame.submeshes.iter().find(|d| d.item == item);
                bound.mesh(self, cb, mesh, skin);
                bound.pipeline(self, cb, self.pipelines.unit_glow);
                let graphics = vk::PipelineBindPoint::GRAPHICS;
                self.device.cmd_bind_descriptor_sets(cb, graphics, self.glow_layout, 4, &[glow.set], &[0]);
                let draws = [&mesh.opaque_draws, &mesh.alpha_draws, &mesh.additive_draws, &mesh.modulate_draws];
                for d in draws.into_iter().flatten().filter(|d| d.layered && !matches!(d.skin, Some(DrawSkin::Glow(_)))) {
                    let state = match submeshes.map(|s| s.submeshes.get(d.submesh as usize).copied().flatten()) {
                        Some(None) => continue,
                        Some(Some(s)) => s.state,
                        None => 0,
                    };
                    bound.push(self, cb, &PushConstants {
                        mvp: mvp.to_cols_array(),
                        light_dir: [glow.block as f32, 0.0, 0.0, 0.0],
                        tint: [1.0; 4],
                        params: [eye.x, eye.y, eye.z, item as f32],
                        glow: [forward.x, forward.y, forward.z, state as f32],
                    });
                    bound.cull(self, cb, if d.two_sided { vk::CullModeFlags::NONE } else { cull });
                    bound.set(self, cb, 0, d.descriptor_set, None);
                    bound.set(self, cb, 2, d.material_set, Some(self.slot as u32 * mesh.material_stride));
                    bound.draw(self, cb, d);
                }
            }
        }
    }

    /// Render the shown sky into the environment cube ([`EnvMap`]), outside
    /// any rendering pass and before [`Scene::draw`] in the same command
    /// buffer: the client redraws its env map every frame (`FUN_1407cd580`),
    /// one 90° camera per face at the sky's origin.
    pub fn draw_env(&self, cb: vk::CommandBuffer, frame: &Frame) {
        let device = &self.device;
        let extent = vk::Extent2D { width: ENV_SIZE, height: ENV_SIZE };
        let proj = Mat4::perspective_rh(std::f32::consts::FRAC_PI_2, 1.0, 0.1, 5000.0);
        // No more often than the sky can be seen to change: it turns with the hour and its clouds drift, and a frame
        // between two of these keeps the cube of the one before.
        let now = self.start.elapsed().as_secs_f32() * 1000.0;
        if now - self.env_drawn_ms.get() < ENV_EVERY_MS {
            return;
        }
        self.env_drawn_ms.set(now);
        self.env_map.begin(device, cb);
        for face in 0..6 {
            let colour = [vk::RenderingAttachmentInfo::default()
                .image_view(self.env_map.face_views[face])
                .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .clear_value(vk::ClearValue { color: vk::ClearColorValue { float32: [0.0; 4] } })];
            let depth = vk::RenderingAttachmentInfo::default()
                .image_view(self.env_map.depth_view)
                .image_layout(vk::ImageLayout::DEPTH_ATTACHMENT_OPTIMAL)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::DONT_CARE)
                .clear_value(vk::ClearValue {
                    depth_stencil: vk::ClearDepthStencilValue { depth: 1.0, stencil: 0 },
                });
            let info = vk::RenderingInfo::default()
                .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent })
                .layer_count(1)
                .color_attachments(&colour)
                .depth_attachment(&depth);
            let (forward, _) = env_map::face_axes(face);
            unsafe {
                device.cmd_begin_rendering(cb, &info);
                device.cmd_bind_descriptor_sets(
                    cb,
                    vk::PipelineBindPoint::GRAPHICS,
                    self.pipeline_layout,
                    3,
                    &[frame.lighting_set.0],
                    &[frame.lighting_set.1],
                );
                set_viewport(device, cb, extent);
                self.draw_sky(cb, frame, proj, env_map::face_view(face), forward, Pass::Own);
                device.cmd_end_rendering(cb);
            }
        }
        self.env_map.finish(device, cb);
    }

    /// This frame's camera and depth-tested items, with set 3 written for
    /// them. Build it once per frame, after [`Scene::update`], and pass it to
    /// [`Scene::draw_env`] and [`Scene::draw`]. Writes the frame slot's copy
    /// of the lighting buffer (the renderer waited on that slot's fence).
    pub fn frame(&self, extent: vk::Extent2D) -> Frame<'_> {
        let aspect = extent.width.max(1) as f32 / extent.height.max(1) as f32;
        if let Some(w) = &self.world {
            let marked = self.outline.as_ref().map_or((&[][..], None), |(o, player)| (o.models.as_slice(), *player));
            return w.frame(self.character.as_ref(), marked, aspect, self.slot);
        }
        self.stage_frame(aspect)
    }

    /// Draw the shown sky through `proj · view_rot` (a camera at the sky's
    /// origin looking along `forward`). Billboard sprites get a per-frame
    /// camera-facing matrix.
    unsafe fn draw_sky(
        &self, cb: vk::CommandBuffer, frame: &Frame, proj: Mat4, view_rot: Mat4, forward: Vec3, pass: Pass,
    ) {
        let mut bound = Bound::default();
        for (i, &mesh) in frame.skies.iter().enumerate() {
            let item = (frame.items.len() + i) as u32;
            // Sky meshes are camera-centred: the eye sits at the model
            // origin and the view axis is the camera's, unrotated.
            let sky_camera = (Vec3::ZERO, Mat3::from_mat4(mesh.rotation).transpose() * forward);
            let mvp = if mesh.billboard {
                // Place the sprite's pivot by its sampled direction, then
                // face it to the camera at that rotated position.
                let anchor = mesh.rotation.transform_point3(mesh.anchor);
                billboard_mvp(proj, view_rot, anchor, mesh.anchor)
            } else {
                proj * view_rot * mesh.rotation
            };
            for blend in Blend::DRAW_ORDER {
                self.draw_mesh(
                    cb, &mut bound, mesh, mvp, Some(sky_camera), LEGACY_LIGHT, true, vk::CullModeFlags::NONE, blend, item,
                    None, None, pass,
                );
            }
        }
        let frustum = Frustum::new(proj * view_rot);
        for (i, cloud) in frame.clouds.iter().enumerate() {
            if !frustum.intersects_sphere(cloud.centre, cloud.radius) {
                continue;
            }
            let item = frame.items.len() + frame.skies.len() + i;
            self.draw_cloud(cb, cloud, proj * view_rot * cloud.world, item as u32, pass);
        }
        if let Some(mesh) = frame.sky_fog {
            let camera = Some((Vec3::ZERO, forward));
            let (light, cull) = (LEGACY_LIGHT, vk::CullModeFlags::NONE);
            let mut bound = Bound::default();
            self.draw_mesh(
                cb, &mut bound, mesh, proj * view_rot, camera, light, true, cull, Blend::Alpha, 0, None, None, pass,
            );
        }
    }

    /// Record one cloud (`scene.wgsl` `cloud`).
    unsafe fn draw_cloud(&self, cb: vk::CommandBuffer, cloud: &skies::CloudDraw, mvp: Mat4, item: u32, pass: Pass) {
        let (device, mesh, graphics) = (&self.device, cloud.mesh, vk::PipelineBindPoint::GRAPHICS);
        let push = PushConstants {
            mvp: mvp.to_cols_array(),
            light_dir: [0.0, 0.0, 0.0, CLOUD_DRAW],
            tint: [1.0, 1.0, 1.0, cloud.opacity],
            params: [0.0, 0.0, 0.0, item as f32],
            glow: [0.0; 4],
        };
        let pipeline = if pass == Pass::Behind { self.pipelines.cloud_behind } else { self.pipelines.cloud };
        device.cmd_bind_pipeline(cb, graphics, pipeline);
        device.cmd_set_cull_mode(cb, vk::CullModeFlags::NONE);
        device.cmd_bind_vertex_buffers(cb, 0, &[mesh.vertex_buffer.buffer], &[0]);
        device.cmd_bind_index_buffer(cb, mesh.index_buffer.buffer, 0, vk::IndexType::UINT32);
        let stages = vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT;
        device.cmd_push_constants(cb, self.pipeline_layout, stages, 0, push_bytes(&push));
        for d in mesh.opaque_draws.iter().chain(&mesh.alpha_draws) {
            let material = self.slot as u32 * mesh.material_stride;
            device.cmd_bind_descriptor_sets(
                cb, graphics, self.pipeline_layout, 0, &[d.descriptor_set, cloud.skin.0, d.material_set],
                &[self.slot as u32 * cloud.skin.1, material],
            );
            device.cmd_draw_indexed(cb, d.index_count, 1, d.first_index, d.vertex_offset, 0);
        }
    }

    /// Bind `frame`'s set 3.
    unsafe fn bind_lighting(&self, cb: vk::CommandBuffer, frame: &Frame) {
        self.device.cmd_bind_descriptor_sets(
            cb,
            vk::PipelineBindPoint::GRAPHICS,
            self.pipeline_layout,
            3,
            &[frame.lighting_set.0],
            &[frame.lighting_set.1],
        );
    }

    /// Record the cells of the terrain tile `mesh` that `frustum` holds.
    unsafe fn draw_terrain(
        &self, cb: vk::CommandBuffer, bound: &mut Bound, mesh: &Mesh, mvp: Mat4, frustum: &Frustum,
        horizon: Option<&crate::horizon::Horizon>,
    ) {
        let Some(first) = mesh.opaque_draws.first() else { return };
        // A cell in view, and not behind nearer land (`FUN_1403617a0`): the middle of its bounds is in it.
        let seen = |i: usize| {
            mesh.cells.get(i).is_none_or(|&(centre, radius)| {
                frustum.intersects_sphere(centre, radius)
                    && !horizon.is_some_and(|h| h.hides_land(crate::horizon::cell_at(centre.x, centre.z)))
            })
        };
        let mut runs = cells_in_view(&mesh.opaque_draws, seen).peekable();
        if runs.peek().is_none() {
            return;
        }
        bound.mesh(self, cb, mesh, None);
        bound.pipeline(self, cb, self.pipelines.scene_opaque);
        bound.cull(self, cb, vk::CullModeFlags::NONE);
        bound.set(self, cb, 0, first.descriptor_set, None);
        bound.push(self, cb, &PushConstants {
            mvp: mvp.to_cols_array(),
            light_dir: [0.0, 0.0, 0.0, 3.0],
            tint: mesh.tint.to_array(),
            params: [self.land_lod as f32, 0.0, 0.0, 0.0],
            glow: [0.0; 4],
        });
        for (first_index, index_count, material_set) in runs {
            bound.set(self, cb, 2, material_set, Some(0));
            bound.draw(self, cb, &DrawCall { first_index, index_count, ..*first });
        }
    }

    /// Record one mesh's draws of one blend group, over what `bound` says is bound. `sky` selects the depth-less
    /// pipelines and the unlit shading flag.
    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_mesh(
        &self,
        cb: vk::CommandBuffer,
        bound: &mut Bound,
        mesh: &Mesh,
        mvp: Mat4,
        // The camera eye and view depth axis in model space (layered draws).
        camera: Option<(Vec3, Vec3)>,
        light: Vec3,
        sky: bool,
        cull: vk::CullModeFlags,
        blend: Blend,
        // Index of this draw's model-to-world matrix in the set-3 buffer.
        item: u32,
        // Skinning matrices to bind in place of the mesh's own (a unit's pose of a shared figure).
        skin: Option<SkinBinding>,
        // Per-submesh draws ([`Frame::submeshes`]).
        submeshes: Option<&ItemDraw>,
        pass: Pass,
    ) {
        let draws = match blend {
            Blend::Opaque => &mesh.opaque_draws,
            Blend::Alpha => &mesh.alpha_draws,
            Blend::Additive => &mesh.additive_draws,
            Blend::Modulate => &mesh.modulate_draws,
        };
        // An effect's opaque and cut-out submeshes are blended while their render state fades them, as a sky's are while
        // it gives way to another (`FUN_1407d6080`).
        let sky_fades = sky && !mesh.dome && mesh.tint.w < 254.0 / 255.0;
        let fading = |d: &DrawCall| {
            d.layered
                && (sky_fades
                    || submeshes.is_some_and(|s| matches!(s.submeshes.get(d.submesh as usize), Some(Some(s)) if s.fades)))
        };
        let faded = if blend == Blend::Alpha && (submeshes.is_some() || sky_fades) { &mesh.opaque_draws[..] } else { &[] };
        let draws = draws.iter().filter(|d| blend != Blend::Opaque || !fading(d)).chain(faded.iter().filter(|d| fading(d)));
        let mut draws = draws.peekable();
        if draws.peek().is_none() {
            return;
        }
        let mut push = PushConstants {
            mvp: mvp.to_cols_array(),
            light_dir: [
                light.x,
                light.y,
                light.z,
                if mesh.far_land {
                    4.0
                } else if mesh.dome && blend == Blend::Alpha {
                    // The fog laid over the sky (`fog::build_sky_fog_mesh`).
                    5.0
                } else if mesh.dome {
                    2.0
                } else if sky {
                    1.0
                } else {
                    0.0
                },
            ],
            tint: mesh.tint.to_array(),
            params: [0.0; 4],
            glow: [0.0; 4],
        };
        bound.mesh(self, cb, mesh, skin);
        for d in draws {
            // What lies on another surface shows by its bias, whose depth stays the surface's.
            if pass == Pass::FadedDepth && d.decal {
                continue;
            }
            bound.pipeline(self, cb, self.pipelines.for_pass(pass, sky, blend, d));
            let mut state = 0;
            if let Some(submeshes) = submeshes {
                let Some(Some(s)) = submeshes.submeshes.get(d.submesh as usize) else { continue };
                push.tint = (mesh.tint * Vec4::from_array(s.tint)).to_array();
                state = s.state;
                let block = |i: usize| submeshes.skins.get(i).copied().unwrap_or(0);
                // The layered path reads the skin's block where the legacy one has its light; without a state it
                // takes none.
                push.light_dir[0] = match d.skin {
                    Some(DrawSkin::Dissolve(i)) => block(i) as f32,
                    Some(DrawSkin::Glow(i)) if state != 0 && block(i) != 0 => block(i) as f32,
                    Some(DrawSkin::Glow(_)) => continue,
                    None if d.layered => 0.0,
                    None => light.x,
                };
            }
            if d.layered {
                // The layered path has no use for params/glow; they carry the
                // camera instead, and glow.w the submesh's render state.
                let (eye, forward) = camera.unwrap_or((Vec3::ZERO, Vec3::ZERO));
                push.params = [eye.x, eye.y, eye.z, item as f32];
                push.glow = [forward.x, forward.y, forward.z, state as f32];
            } else {
                // The legacy path reads its item for the added colour alone.
                push.params = [d.params[0], d.params[1], d.params[2], item as f32];
                let output = match blend {
                    Blend::Alpha => 1.0,
                    Blend::Opaque => -1.0,
                    _ => 0.0,
                };
                push.glow = [d.glow[0], d.glow[1], output, d.uv_scale];
            }
            bound.push(self, cb, &push);
            bound.cull(self, cb, if d.two_sided { vk::CullModeFlags::NONE } else { cull });
            bound.set(self, cb, 0, d.descriptor_set, None);
            // Only layered draws point into the mesh's own constants; the rest use the scene's single-copy legacy set.
            let offset = if d.layered { self.slot as u32 * mesh.material_stride } else { 0 };
            bound.set(self, cb, 2, d.material_set, Some(offset));
            bound.draw(self, cb, d);
        }
    }
}

/// Which part of a frame [`Scene::draw`] draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The sky and the opaque terrain and props, which telegraphs lie on.
    Ground,
    /// The opaque units, which telegraphs do not lie on.
    Units,
    /// The clutter, then everything translucent.
    Rest,
    /// The clutter alone, which the water lies over.
    Clutter,
    /// Everything translucent, over the water.
    Blended,
    /// The models on the screen, over all of it and the particles; no other part has them.
    Overlay,
}

impl Frame<'_> {
    /// Whether anything lies on the screen ([`Part::Overlay`]).
    pub fn has_overlay(&self) -> bool {
        !self.overlay.is_empty()
    }
}

impl Part {
    /// Whether it has the opaque draws, or the others, of an item that is `ground` (terrain or a prop) or not.
    fn has(self, opaque: bool, ground: bool) -> bool {
        match self {
            Part::Overlay => true,
            Part::Ground => opaque && ground,
            Part::Units => opaque && !ground,
            Part::Clutter => false,
            Part::Rest | Part::Blended => !opaque,
        }
    }

    /// Whether the ground's clutter goes over what it has of the opaque: once a frame, before the water, which shows
    /// it through as it does the ground (`spec/rules/water.md` §8).
    fn has_clutter(self) -> bool {
        matches!(self, Part::Rest | Part::Clutter)
    }
}

/// How an item with render states is drawn: a spell effect model's mesh ([`Frame::submeshes`]).
struct ItemDraw {
    item: usize,
    /// By submesh, `None` for one not drawn.
    submeshes: Vec<Option<SubmeshDraw>>,
    /// By skin of its model, one more than the index in set 3's `worlds` of its block ([`skin_block`]), 0 for none.
    skins: Vec<u32>,
}

/// The glow of an effect over the unit it hangs on ([`Frame::glows`]).
struct GlowDraw {
    /// The unit's items.
    items: std::ops::Range<usize>,
    /// The effect's material set, which holds the glow's mask and ramp.
    set: vk::DescriptorSet,
    /// One more than the index in set 3's `worlds` of its block ([`skin_block`]), 0 when there was no room.
    block: u32,
}

/// How one submesh of an item is drawn ([`Frame::submeshes`]).
#[derive(Debug, Clone, Copy)]
struct SubmeshDraw {
    /// Multiplies the mesh's tint.
    tint: [f32; 4],
    /// One more than the index in set 3's `worlds` of its render state's block ([`effect_state_block`]), 0 for
    /// none. The layered draw takes it in `glow.w`.
    state: u32,
    /// Its state's opacity makes it translucent whatever its material's blend ([`fades`]).
    fades: bool,
}

/// The opacity below which a whole model is translucent (`FUN_140310f70`).
const SEE_THROUGH: f32 = 254.0 / 255.0;

/// Whether a render state's opacity makes an opaque submesh translucent (`FUN_140328ba4`: below 254/255 the draw's
/// alpha floor goes).
fn fades(s: &crate::particles::EffectSubmesh) -> bool {
    s.tint[3] < 254.0 / 255.0
}

/// An effect submesh's render state as the layered shader reads it from set 3 (`scene.wgsl` `effect_state`): the
/// added colour, the rim's colour and strength, and the rim's exponent and whether it [`fades`], as the columns of one
/// matrix; whether its [`uv_blocks`] follow it, and how far after it the matrix of its layers' glow colours is, 0 for
/// none.
fn effect_state_block(s: &crate::particles::EffectSubmesh) -> Mat4 {
    let [r, g, b] = s.add;
    Mat4::from_cols(
        Vec4::new(r, g, b, 0.0),
        Vec4::from_array(s.rim),
        Vec4::new(s.rim_power, if fades(s) { 1.0 } else { 0.0 }, if s.uv.is_some() { 1.0 } else { 0.0 }, match s.glow {
            Some(_) if s.uv.is_some() => 3.0,
            Some(_) => 1.0,
            None => 0.0,
        }),
        Vec4::ZERO,
    )
}

/// An effect submesh's animated texture coordinates as the layered shader reads them (`scene.wgsl` `uv_row`): the
/// rows of layers 0 and 1, then of 2 and 3, as the columns of two matrices.
fn uv_blocks(rows: &[[f32; 4]; 8]) -> [Mat4; 2] {
    [0, 4].map(|at| Mat4::from_cols_array_2d(&[rows[at], rows[at + 1], rows[at + 2], rows[at + 3]]))
}

/// How item `item` is drawn with its model's render `states` and `skins`: their blocks are added to set 3's `worlds`,
/// which has room for `capacity`. Blocks past it are left out (0: no added colour, no rim, no skin, and the texture
/// stands still); otherwise a block is named by one more than its first matrix's index.
fn item_draw(
    item: usize,
    states: &[Option<crate::particles::EffectSubmesh>],
    skins: &[crate::particles::SkinValue],
    worlds: &mut Vec<Mat4>,
    capacity: usize,
) -> ItemDraw {
    let mut push = |blocks: &[Mat4]| {
        if worlds.len() + blocks.len() > capacity {
            return 0;
        }
        let first = worlds.len() as u32 + 1;
        worlds.extend(blocks);
        first
    };
    let draws = states.iter().map(|s| {
        let s = s.as_ref()?;
        let mut blocks = vec![effect_state_block(s)];
        blocks.extend(s.uv.as_ref().map(uv_blocks).into_iter().flatten());
        blocks.extend(s.glow.as_ref().map(Mat4::from_cols_array_2d));
        let state = push(&blocks);
        Some(SubmeshDraw { tint: s.tint, state, fades: state != 0 && fades(s) })
    });
    let submeshes = draws.collect();
    // A skin at 0 is not there (`FUN_140300fd0` leaves it out): the submesh is whole, and does not glow.
    let block = |s: &crate::particles::SkinValue| if s.value == 0.0 { 0 } else { push(&[skin_block(s)]) };
    ItemDraw { item, submeshes, skins: skins.iter().map(block).collect() }
}

/// A skin as the layered shader reads it from set 3 (`scene.wgsl` `skin_pass`), as the columns of one matrix: the
/// client's `cb3` (`FUN_140328ba4`), with the ramp's row as it stands and the kind in the spare room.
fn skin_block(s: &crate::particles::SkinValue) -> Mat4 {
    Mat4::from_cols(
        Vec4::new(2.0 * s.value, s.threshold, if s.gated { 1.0 } else { 0.0 }, f32::from(s.row)),
        Vec4::from_array(s.channels),
        Vec4::new(s.scale[0], s.scale[1], f32::from(s.kind), 0.0),
        Vec4::from_array(s.colour),
    )
}

/// What [`Scene::frame`] sets up for one frame's draws.
pub struct Frame<'a> {
    camera: CameraPose,
    /// Depth-tested items: (mesh, model-to-world, cull). Their set-3 matrices
    /// come first, then the sky meshes'.
    items: Vec<(&'a Mesh, Mat4, vk::CullModeFlags, Option<SkinBinding>)>,
    /// The items that are terrain and props.
    ground: std::ops::Range<usize>,
    /// The items that lie on the screen ([`EffectMeshDraw::ON_SCREEN`]), drawn last and by themselves.
    overlay: std::ops::Range<usize>,
    /// The marked unit's items, which the outline goes around.
    marked: Vec<usize>,
    /// The items drawn see-through, ascending: their opacity is in set 3 ([`ItemLooks::opacity`]).
    faded: Vec<usize>,
    /// Per-submesh draws of some items, by item (the spell effect models' render states, `EffectMeshDraw::states`):
    /// `None` leaves a submesh undrawn.
    submeshes: Vec<ItemDraw>,
    /// The effects' glows over the units they hang on.
    glows: Vec<GlowDraw>,
    /// The skies' meshes, then the clouds (their set-3 matrices follow the items'), then the fog laid over both.
    skies: Vec<&'a Mesh>,
    clouds: Vec<skies::CloudDraw<'a>>,
    sky_fog: Option<&'a Mesh>,
    /// The shadow map to draw. **PROVISIONAL**: the PreGame scenes have none; whether the client's do was not read.
    shadow: Option<shadow_pass::ShadowFrame<'a>>,
    /// Set 3 and its dynamic offset (this frame's copy of the buffer).
    lighting_set: (vk::DescriptorSet, u32),
    /// Clip planes.
    /// What the land hides this frame (`horizon.rs`); the land's own cells are asked as they are drawn.
    horizon: Option<crate::horizon::Horizon>,
    near: f32,
    far: f32,
    /// The fog, as `lighting_set` has it, for the particles.
    fog: fog::FogBlock,
}

/// What a command buffer has bound for the scene's draws, so that only what changes from one draw to the next is
/// recorded. A new one knows of nothing bound.
#[derive(Default)]
struct Bound {
    pipeline: vk::Pipeline,
    cull: Option<vk::CullModeFlags>,
    /// Sets 0 to 2, with their dynamic offset.
    sets: [(vk::DescriptorSet, u32); 3],
    vertices: vk::Buffer,
    push: Option<PushConstants>,
    /// How many draws were recorded, and their triangles.
    draws: usize,
    triangles: u64,
}

impl Bound {
    /// Bind `mesh`'s vertices and its skin (set 1), its own or `skin`.
    unsafe fn mesh(&mut self, s: &Scene, cb: vk::CommandBuffer, mesh: &Mesh, skin: Option<SkinBinding>) {
        // Each mesh has its own two buffers.
        if self.vertices != mesh.vertex_buffer.buffer {
            self.vertices = mesh.vertex_buffer.buffer;
            s.device.cmd_bind_vertex_buffers(cb, 0, &[mesh.vertex_buffer.buffer], &[0]);
            s.device.cmd_bind_index_buffer(cb, mesh.index_buffer.buffer, 0, vk::IndexType::UINT32);
        }
        let (set, stride) = skin.unwrap_or((mesh.skin_set, mesh.skin_stride));
        self.set(s, cb, 1, set, Some(s.slot as u32 * stride));
    }

    /// Bind `set` as set `at`, at its dynamic offset if it has one.
    unsafe fn set(&mut self, s: &Scene, cb: vk::CommandBuffer, at: usize, set: vk::DescriptorSet, offset: Option<u32>) {
        let bound = (set, offset.unwrap_or(0));
        if self.sets[at] != bound {
            self.sets[at] = bound;
            let graphics = vk::PipelineBindPoint::GRAPHICS;
            s.device.cmd_bind_descriptor_sets(cb, graphics, s.pipeline_layout, at as u32, &[set], offset.as_slice());
        }
    }

    unsafe fn pipeline(&mut self, s: &Scene, cb: vk::CommandBuffer, pipeline: vk::Pipeline) {
        if self.pipeline != pipeline {
            self.pipeline = pipeline;
            s.device.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, pipeline);
        }
    }

    unsafe fn cull(&mut self, s: &Scene, cb: vk::CommandBuffer, cull: vk::CullModeFlags) {
        if self.cull != Some(cull) {
            self.cull = Some(cull);
            s.device.cmd_set_cull_mode(cb, cull);
        }
    }

    unsafe fn push(&mut self, s: &Scene, cb: vk::CommandBuffer, push: &PushConstants) {
        if self.push.as_ref().is_none_or(|p| push_bytes(p) != push_bytes(push)) {
            self.push = Some(*push);
            let stages = vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT;
            s.device.cmd_push_constants(cb, s.pipeline_layout, stages, 0, push_bytes(push));
        }
    }

    unsafe fn draw(&mut self, s: &Scene, cb: vk::CommandBuffer, d: &DrawCall) {
        self.draws += 1;
        self.triangles += u64::from(d.index_count / 3);
        s.device.cmd_draw_indexed(cb, d.index_count, 1, d.first_index, d.vertex_offset, 0);
    }
}

/// The draws of a terrain tile's `cells` that `seen` says are in view, by index: those next to one another in the index
/// buffer with the same layers made one, as (first index, index count, material set).
fn cells_in_view(
    cells: &[DrawCall], seen: impl Fn(usize) -> bool,
) -> impl Iterator<Item = (u32, u32, vk::DescriptorSet)> + '_ {
    let mut runs: Vec<(u32, u32, vk::DescriptorSet)> = Vec::new();
    for (_, d) in cells.iter().enumerate().filter(|&(i, _)| seen(i)) {
        match runs.last_mut() {
            Some((first, count, set)) if *first + *count == d.first_index && *set == d.material_set => *count += d.index_count,
            _ => runs.push((d.first_index, d.index_count, d.material_set)),
        }
    }
    runs.into_iter()
}

/// The least time between two renderings of the sky's cube ([`Scene::draw_env`]), in ms.
const ENV_EVERY_MS: f32 = 33.0;

/// `scene.wgsl` `shade`'s way for a cloud (light_dir.w).
const CLOUD_DRAW: f32 = 8.0;

/// The legacy path's stand-in light (skies ignore it; characters still use it
/// until the CC_LIT rigs' M3 lights are decoded).
const LEGACY_LIGHT: Vec3 = Vec3::new(0.398_014_88, 0.597_022_3, 0.696_526_03); // (0.4, 0.6, 0.7) normalized

/// The scene camera's projection times its view, as [`Scene::draw`] uses it.
fn view_projection(camera: &CameraPose, aspect: f32, near: f32, far: f32) -> Mat4 {
    Mat4::perspective_rh(camera.fov_for_aspect(aspect), aspect, near, far) * camera.view()
}

/// The camera's eye and view depth axis in the space of a model placed at `world`.
fn in_model(camera: &CameraPose, world: Mat4) -> (Vec3, Vec3) {
    let eye = world.inverse().transform_point3(camera.eye);
    (eye, Mat3::from_mat4(world).transpose() * camera.forward)
}

/// A view frustum's six planes (`xyz · p + w >= 0` inside), from a
/// `view_proj` with glam's 0..1 clip depth (Gribb and Hartmann).
pub(crate) struct Frustum {
    planes: [Vec4; 6],
}

impl Frustum {
    pub(crate) fn new(view_proj: Mat4) -> Frustum {
        let (r0, r1, r2, r3) = (view_proj.row(0), view_proj.row(1), view_proj.row(2), view_proj.row(3));
        let planes = [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2].map(|p| {
            let len = p.truncate().length();
            if len > 0.0 { p / len } else { p }
        });
        Frustum { planes }
    }

    /// False only when the sphere is wholly outside one plane.
    pub(crate) fn intersects_sphere(&self, center: Vec3, radius: f32) -> bool {
        self.planes.iter().all(|p| p.truncate().dot(center) + p.w >= -radius)
    }
}

fn set_viewport(device: &ash::Device, cb: vk::CommandBuffer, extent: vk::Extent2D) {
    set_viewport_depth(device, cb, extent, 0.0, 1.0);
}

/// The whole of `extent`, its depths laid from `min_depth` to `max_depth`.
fn set_viewport_depth(device: &ash::Device, cb: vk::CommandBuffer, extent: vk::Extent2D, min_depth: f32, max_depth: f32) {
    let viewport = vk::Viewport { x: 0.0, y: 0.0, width: extent.width as f32, height: extent.height as f32, min_depth, max_depth };
    let scissor = vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent };
    unsafe {
        device.cmd_set_viewport(cb, 0, &[viewport]);
        device.cmd_set_scissor(cb, 0, &[scissor]);
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        upload::wait_idle(&self.device, self.queue);
        unsafe {
            let _ = self.device.device_wait_idle();
            self.leave_world();
            self.previews.destroy(&self.device, &self.allocator);
            self.telegraph_pass = None;
            self.particle_pass = None;
            self.outline_pass = None;
            self.water_pass = None;
            self.screen_pass = None;
            if let Some(c) = &mut self.character {
                destroy_character(&self.device, &self.allocator, c);
            }
            self.destroy_stage();
            for pm in &mut self.prop_meshes {
                pm.mesh.destroy(&self.device, &self.allocator);
            }
            // Shared white fallback.
            self.device.destroy_image_view(self.white.view, None);
            self.device.destroy_image(self.white.image, None);
            if let Some(a) = self.white.allocation.take() {
                let _ = self.allocator.lock().unwrap().free(a);
            }
            // Shared identity skin, legacy material and lighting buffers.
            let lighting = self.lighting.get_mut().unwrap();
            let masks = &mut self.light_masks.buffer;
            for buf in [&mut self.identity_skin, &mut self.legacy_material, &mut lighting.buffer, &mut lighting.tables, masks] {
                self.device.destroy_buffer(buf.buffer, None);
                if let Some(a) = buf.allocation.take() {
                    let _ = self.allocator.lock().unwrap().free(a);
                }
            }
            self.env_map.destroy(&self.device, &self.allocator);
            self.shadow_pass.destroy(&self.device, &self.allocator);
            self.clutter_pass.destroy(&self.device, &self.allocator);
            self.device.destroy_sampler(self.sampler, None);
            for sampler in self.texture_samplers {
                self.device.destroy_sampler(sampler, None);
            }
            self.device.destroy_descriptor_pool(self.descriptor_pool, None);
            self.device.destroy_descriptor_set_layout(self.set_layout, None);
            self.device
                .destroy_descriptor_set_layout(self.skin_set_layout, None);
            self.device
                .destroy_descriptor_set_layout(self.material_set_layout, None);
            self.device
                .destroy_descriptor_set_layout(self.lighting_set_layout, None);
            for p in [
                self.pipelines.scene_opaque,
                self.pipelines.scene_alpha,
                self.pipelines.scene_additive,
                self.pipelines.scene_modulate,
                self.pipelines.decal_opaque,
                self.pipelines.decal_alpha,
                self.pipelines.sky_opaque,
                self.pipelines.sky_alpha,
                self.pipelines.sky_additive,
                self.pipelines.sky_modulate,
                self.pipelines.cloud,
                self.pipelines.cloud_behind,
                self.pipelines.sky_behind[0],
                self.pipelines.sky_behind[1],
                self.pipelines.sky_behind[2],
                self.pipelines.sky_behind[3],
                self.pipelines.mask,
                self.pipelines.faded_depth,
                self.pipelines.faded_solid,
                self.pipelines.faded_decal,
                self.pipelines.faded_alpha,
                self.pipelines.faded_additive,
                self.pipelines.unit_glow,
            ] {
                self.device.destroy_pipeline(p, None);
            }
            self.device.destroy_pipeline_layout(self.pipeline_layout, None);
            self.device.destroy_pipeline_layout(self.glow_layout, None);
        }
    }
}

// --- mesh / skybox construction ----------------------------------------------

/// `model`'s indices counting from the mesh's first vertex, where the file's count from each submesh's own
/// (`start_vertex`). `None` where two submeshes share indices, which then cannot be told apart.
fn rebased_indices(model: &Model) -> Option<Vec<u32>> {
    let mut indices = model.indices.clone();
    let mut taken = vec![false; indices.len()];
    for sm in &model.submeshes {
        let range = sm.start_index as usize..(sm.start_index + sm.index_count) as usize;
        for (i, taken) in indices.get_mut(range.clone())?.iter_mut().zip(taken.get_mut(range)?) {
            if std::mem::replace(taken, true) {
                return None;
            }
            *i += sm.start_vertex;
        }
    }
    Some(indices)
}

/// Join the draws that follow one another in the index buffer and are drawn alike into one each.
///
/// A figure is some thirty submeshes, its body cut into the parts a costume can hide and each piece of the costume
/// into its own, nearly all of them with one of a few materials: a draw for each made three quarters of a town's
/// draws. The order is kept, so what blends still blends as it did.
fn merge_draws(draws: &mut Vec<DrawCall>) {
    let alike = |a: &DrawCall, b: &DrawCall| {
        a.first_index + a.index_count == b.first_index
            && a.vertex_offset == b.vertex_offset
            && a.descriptor_set == b.descriptor_set
            && a.material_set == b.material_set
            && a.params == b.params
            && a.glow == b.glow
            && a.uv_scale == b.uv_scale
            && a.two_sided == b.two_sided
            && a.layered == b.layered
            && a.decal == b.decal
            && a.skin == b.skin
    };
    let mut merged: Vec<DrawCall> = Vec::with_capacity(draws.len());
    for d in draws.drain(..) {
        match merged.last_mut().filter(|last| alike(last, &d)) {
            Some(last) => last.index_count += d.index_count,
            None => merged.push(d),
        }
    }
    *draws = merged;
}

/// The scene-wide layouts, sampler and fallback sets a mesh build draws on.
#[derive(Clone, Copy)]
struct SharedSets {
    set_layout: vk::DescriptorSetLayout,
    skin_set_layout: vk::DescriptorSetLayout,
    material_set_layout: vk::DescriptorSetLayout,
    sampler: vk::Sampler,
    white_set: vk::DescriptorSet,
    white_view: vk::ImageView,
    identity_skin_set: vk::DescriptorSet,
    legacy_material_set: vk::DescriptorSet,
}

/// Upload one model into a [`Mesh`]: geometry buffers, per-submesh textures
/// (deduplicated by path, white fallback), and draws grouped by blend.
#[allow(clippy::too_many_arguments)]
fn build_mesh(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    queue: vk::Queue,
    command_pool: vk::CommandPool,
    descriptor_pool: vk::DescriptorPool,
    shared: &SharedSets,
    model: &Model,
    // Where the model's textures come from (`None`: every texture is white).
    fs: Option<&dyn TextureSource>,
    billboard: bool,
    rotation: Mat4,
    tint: Vec4,
    // Per-bone skinning matrices when this mesh is skinned; `None` renders it
    // static (each vertex bound rigidly to the shared identity skin).
    pose: Option<&[Mat4]>,
    // When set, every submesh paints from a character atlas (the skin atlas, or
    // the armour atlas for a submesh whose colour map is substitution slot 5 or
    // 6) instead of its own material texture, and the dev-placeholder skip is
    // bypassed. Used for character models, whose embedded textures are
    // placeholders and whose UVs address the composited atlas. `None` keeps
    // embedded textures.
    atlas_set: Option<CharacterAtlas>,
    // Which materials are shaded through their layers as the client does.
    layered: LayeredMaterials,
    // Holds the textures, shared with the other meshes built from it, and must outlive the mesh.
    // `None`: the mesh owns its textures.
    cache: Option<&Locked<TextureCache>>,
) -> Result<Mesh> {
    let SharedSets { set_layout, skin_set_layout, sampler, white_set, identity_skin_set, .. } = *shared;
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
            colour: v.colour,
            blend_weights: v.blend_weights,
            uv1: v.uv1,
            tangent: v.tangent,
            bitangent: v.bitangent,
        })
        .collect();
    let mut making = Making::new(device, allocator, cache);
    making.buffers.push(device_buffer(
        device, allocator, command_pool, bytemuck_cast(&vertices), vk::BufferUsageFlags::VERTEX_BUFFER,
        "mesh.vertices",
    )?);
    // A figure's indices are uploaded counting from the mesh's first vertex, not each submesh's own, so that
    // submeshes that follow one another with one material can go out as one draw ([`merge_draws`]).
    let figure = atlas_set.is_some() && !matches!(layered, LayeredMaterials::Effect);
    let rebased = if figure { rebased_indices(model) } else { None };
    let vertex_offset = |sm: &openstar_vfs::m3::Submesh| if rebased.is_some() { 0 } else { sm.start_vertex as i32 };
    making.buffers.push(device_buffer(
        device, allocator, command_pool, bytemuck_cast(rebased.as_deref().unwrap_or(&model.indices)),
        vk::BufferUsageFlags::INDEX_BUFFER, "mesh.indices",
    )?);

    let lacks = std::cell::Cell::new(false);
    let mut sets_by_path: HashMap<String, vk::DescriptorSet> = HashMap::new();
    let mut opaque_draws = Vec::new();
    let mut alpha_draws = Vec::new();
    let mut additive_draws = Vec::new();
    let mut modulate_draws = Vec::new();
    // Drawn into the shadow map alone.
    let mut hidden_draws = Vec::new();

    // A texture's view, from the shared cache or uploaded for this mesh alone.
    let load_image = |p: &str, making: &mut Making| -> Result<vk::ImageView> {
        let upload = || load_texture_image(device, allocator, queue, command_pool, fs, p);
        match cache {
            Some(cache) => {
                let key = world::texture_key(p);
                let first = !making.shared.contains(&key);
                let apart = upload::is_apart();
                let held = cache.borrow_mut().held(&key, first, apart).map(|image| image.view);
                let view = match held {
                    Some(view) => view,
                    // Uploaded with the cache free for the other thread.
                    None => {
                        let image = upload()?;
                        let mut cache = cache.borrow_mut();
                        match cache.put(&key, image, first, apart).map(|image| image.view) {
                            Ok(view) => view,
                            // The other thread made it meanwhile: this one's goes, or stays the mesh's own where that
                            // one's is not uploaded for this thread yet.
                            Err(image) => match cache.held(&key, first, apart).map(|image| image.view) {
                                Some(view) => {
                                    drop(cache);
                                    upload::discard(device, allocator, Vec::new(), vec![image]);
                                    view
                                }
                                None => {
                                    let view = image.view;
                                    making.images.push(image);
                                    return Ok(view);
                                }
                            },
                        }
                    }
                };
                if first {
                    making.shared.push(key);
                }
                Ok(view)
            }
            None => {
                let img = upload()?;
                let view = img.view;
                making.images.push(img);
                Ok(view)
            }
        }
    };
    let unavailable = |p: &str, e: anyhow::Error| {
        lacks.set(lacks.get() || gpu_memory::is_shortage(&e));
        gpu_memory::log_failure("scene texture", p, &e);
    };

    // Load a texture by path into a descriptor set, caching by path (white on
    // failure). Used by the embedded-texture path when there is no skin atlas.
    let load_cached =
        |p: &str, making: &mut Making, sets: &mut HashMap<String, vk::DescriptorSet>| {
            if let Some(&s) = sets.get(p) {
                return s;
            }
            let set = load_image(p, making)
                .and_then(|view| allocate_texture_set(device, descriptor_pool, set_layout, sampler, view));
            match set {
                Ok(set) => {
                    sets.insert(p.to_string(), set);
                    set
                }
                Err(e) => {
                    unavailable(p, e);
                    white_set
                }
            }
        };

    // Layered materials: every layer texture as an image view (cached by path,
    // white when missing), and each draw's constants in one uniform buffer.
    let mut views_by_path: HashMap<String, vk::ImageView> = HashMap::new();
    let mut load_view = |p: &str, making: &mut Making| -> vk::ImageView {
        if let Some(&v) = views_by_path.get(p) {
            return v;
        }
        let view = load_image(p, making).unwrap_or_else(|e| {
            unavailable(p, e);
            shared.white_view
        });
        views_by_path.insert(p.to_string(), view);
        view
    };
    let mut uniforms: Vec<u8> = Vec::new();
    let mut texture_animators: Vec<TextureAnimator> = Vec::new();
    // The timeline texture animations loop over: the sequence the bones play
    // (`PropPlay::of`), else the tracks' whole length.
    let play = PropPlay::of(model).unwrap_or_else(|| {
        let end = model
            .texture_animations
            .iter()
            .flat_map(|a| {
                a.scale.iter().map(|k| k.0).chain(a.rotation.iter().map(|k| k.0)).chain(a.translation.iter().map(|k| k.0))
            })
            .max()
            .unwrap_or(0);
        PropPlay::window(0, end)
    });
    // (blend group, index in it, layer views, offset into `uniforms`).
    let mut layered_draws: Vec<(Blend, usize, [vk::ImageView; MATERIAL_VIEWS], usize)> = Vec::new();

    for (submesh, sm) in model.submeshes.iter().enumerate() {
        if sm.index_count == 0 {
            continue;
        }
        let material = sm.material.and_then(|mi| model.materials.get(mi));
        let blend = material
            .map(|m| Blend::from_material(m.blend))
            .unwrap_or(Blend::Opaque);
        // The colour pass leaves these out (`FUN_140310f70`): simple stand-ins that cast the shadows of the detailed
        // submeshes beside them, which in turn are kept out of the shadow map. **PROVISIONAL**: an alpha-tested one is
        // drawn whole (none seen).
        if sm.hidden_in_main_pass() {
            hidden_draws.push(DrawCall {
                first_index: sm.start_index,
                index_count: sm.index_count,
                vertex_offset: vertex_offset(sm),
                descriptor_set: white_set,
                params: [0.0; 4],
                glow: [0.0; 2],
                uv_scale: 1.0,
                two_sided: material.is_some_and(|m| m.is_two_sided()),
                submesh: submesh as u32,
                material_set: shared.legacy_material_set,
                layered: false,
                decal: false,
                skin: None,
            });
            continue;
        }

        if let Some(m) = material.filter(|m| !m.layers.is_empty()) {
            // Soft-particle materials (flag 0x2000) fade against the scene
            // depth (`ModelPS` t11), which this renderer doesn't copy yet, so
            // they draw unfaded. The one in the PreGame scenes is the login
            // planets' atmosphere glow (material 11: camera-facing quads
            // through each planet's centre, see `billboard_bones`), where the
            // planet's near half hides the quad anyway and the fade would
            // only soften the limb. **PROVISIONAL**.
            // Texture slots as `ModelPS` binds them: t0..t3 the layers' colour
            // maps, t4..t7 their normal/mask maps. A missing colour map samples
            // white and a missing mask map the flat `BLANK_Normal`, the fills the
            // client names for empty layer slots (`FUN_140725700`; the draw's
            // own fallbacks, renderer +0x860/+0x868, are **PROVISIONAL**ly taken
            // to be the same). `Art/Dev` fills are real inputs here.
            let blank_normal = load_view(BLANK_NORMAL, &mut making);
            let mut views = [shared.white_view, shared.white_view, shared.white_view, shared.white_view,
                blank_normal, blank_normal, blank_normal, blank_normal, shared.white_view, shared.white_view];
            for (i, layer) in m.layers.iter().take(4).enumerate() {
                for (k, tex) in [layer.texture_a, layer.texture_b].into_iter().enumerate() {
                    let texture = tex.and_then(|t| model.textures.get(t));
                    match LayerMap::of(atlas_set.as_ref(), texture) {
                        LayerMap::Atlas(view) => views[i + 4 * k] = view,
                        LayerMap::File(path) => views[i + 4 * k] = load_view(path, &mut making),
                        LayerMap::Blank => {}
                    }
                }
            }
            // The submesh itself, dissolved by the first dissolve among its skins, then each glow over it, a draw of
            // its own with the glow's blend and no light ([`openstar_vfs::m3::Skin`]). **PROVISIONAL**: which of
            // several dissolves counts, and that a kind 3 glow (a model light's colour) is left out.
            let skins: Vec<usize> = match layered {
                LayeredMaterials::Effect => model.submesh_skins(sm).collect(),
                _ => Vec::new(),
            };
            let dissolve = skins.iter().copied().find(|&i| model.skins[i].kind == openstar_vfs::m3::Skin::DISSOLVE);
            let mut passes = vec![(dissolve.map(DrawSkin::Dissolve), m.clone())];
            passes.extend(skins.into_iter().filter(|&i| model.skins[i].kind == openstar_vfs::m3::Skin::GLOW).map(|i| {
                let blend = u32::from(model.skins[i].blend);
                // Flag 0x2 keeps it out of the deferred light.
                (Some(DrawSkin::Glow(i)), openstar_vfs::m3::Material { blend, flags: m.flags | 0x2, ..m.clone() })
            }));
            for (skin, m) in &passes {
                let blend = Blend::from_material(m.blend);
                if let Some(DrawSkin::Dissolve(i) | DrawSkin::Glow(i)) = *skin {
                    for (view, texture) in [(8, model.skins[i].mask), (9, model.skins[i].ramp)] {
                        let path = texture.and_then(|t| model.textures.get(t)).map(|t| t.path.as_str());
                        if let Some(p) = path.filter(|p| !p.is_empty()) {
                            views[view] = load_view(p, &mut making);
                        }
                    }
                }
                let offset = uniforms.len();
                let constants = MaterialUniform::from_material(m).with_uv_sets(sm).with_addresses(m, &model.textures);
                let structure = layered == LayeredMaterials::Structure;
                let mut constants = if structure { constants.with_plain_uv_scale() } else { constants };
                // Blend 7, the glass of the Mordesh, goes through the translucent G-buffer as blend 2 does, by a
                // `ModelPS` of its own that is not cut by its opacity (`FUN_140310f70`; output mode 6).
                // **PROVISIONAL**: other models' is still drawn as blend 2 and lit as the forward pass is.
                if atlas_set.is_some() && m.blend == 7 && m.flags & 0x2 == 0 {
                    constants.combine[2] = f32::from(m.light_ids[0]);
                    (constants.info[1], constants.info[2]) = (6.0, 0.0);
                }
                uniforms.extend_from_slice(bytemuck_cast(&[constants]));
                uniforms.resize(offset + MATERIAL_UNIFORM_STRIDE, 0);
                // All four, whatever the material's layers: a skin's mask takes the fourth's coordinates. An effect's
                // run on each play's own time instead ([`crate::particles::EffectSubmesh::uv`]).
                let shared_clock = !matches!(layered, LayeredMaterials::Effect);
                for (layer, &index) in sm.uv_animations.iter().enumerate().filter(|_| shared_clock) {
                    if let Some(animation) = model.texture_animations.get(usize::from(index)) {
                        texture_animators.push(TextureAnimator {
                            offset: offset + UV_TRANSFORM_OFFSET + 2 * 16 * layer,
                            animation: animation.clone(),
                            play: play.clone(),
                        });
                    }
                }
                let draw = DrawCall {
                    first_index: sm.start_index,
                    index_count: sm.index_count,
                    vertex_offset: vertex_offset(sm),
                    descriptor_set: white_set,
                    params: [0.0; 4],
                    glow: [0.0; 2],
                    uv_scale: 1.0,
                    two_sided: m.is_two_sided(),
                    submesh: submesh as u32,
                    material_set: shared.legacy_material_set,
                    layered: true,
                    decal: structure && crate::structure::is_decal(sm),
                    skin: *skin,
                };
                let list = match blend {
                    Blend::Opaque => &mut opaque_draws,
                    Blend::Alpha => &mut alpha_draws,
                    Blend::Additive => &mut additive_draws,
                    Blend::Modulate => &mut modulate_draws,
                };
                list.push(draw);
                layered_draws.push((blend, list.len() - 1, views, offset));
            }
            continue;
        }
        let texture = material.and_then(|m| m.diffuse_texture()).and_then(|ti| model.textures.get(ti));
        let path = texture.map(|t| t.path.as_str());

        // Character models paint from the shared skin atlas (their embedded
        // textures are dev placeholders) but for a texture of their own; everything
        // else uses its own embedded texture, skipping dev-placeholder shells.
        let atlas = atlas_set.filter(|_| !texture.is_some_and(is_own_texture)).and_then(|a| {
            match texture.and_then(|t| t.slot) {
                Some(ARMOR_COLOUR_SLOT | ARMOR_NORMAL_SLOT) => a.armor.or(a.skin),
                Some(BOARD_COLOUR_SLOT | BOARD_NORMAL_SLOT) => a.board,
                Some(BANNER_COLOUR_SLOT | BANNER_NORMAL_SLOT) => a.banner,
                _ => a.skin.or(a.armor),
            }
            .map(|a| a.set)
        });
        let set = if let Some(s) = atlas {
            s
        } else {
            if path.is_some_and(is_placeholder_texture) {
                continue;
            }
            match path {
                Some(p) if !p.is_empty() => load_cached(p, &mut making, &mut sets_by_path),
                // No colour map on layer 0: the surface comes from the other
                // material layers, which aren't shaded yet. Drawing it plain
                // white is wrong (a white ring through the login planet), so
                // it is left out.
                _ => continue,
            }
        };

        // Opacity: alpha-tested materials cut out at 0.5 (PROVISIONAL); blended ones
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
            vertex_offset: vertex_offset(sm),
            descriptor_set: set,
            params: [
                cutoff,
                if alpha_from_tex { 1.0 } else { 0.0 },
                if inverted { 1.0 } else { 0.0 },
                0.0,
            ],
            glow: [glow_source as f32, glow_scale],
            uv_scale: material
                .and_then(|m| m.layers.first())
                .map_or(1.0, |l| uv_mode_scale(l.uv_mode)),
            two_sided: material.is_some_and(|m| m.is_two_sided()),
            submesh: submesh as u32,
            material_set: shared.legacy_material_set,
            layered: false,
            decal: false,
            skin: None,
        };
        match blend {
            Blend::Opaque => opaque_draws.push(draw),
            Blend::Alpha | Blend::Modulate => alpha_draws.push(draw),
            Blend::Additive => additive_draws.push(draw),
        }
    }

    // Upload the layered constants and point each layered draw at its own set.
    // Animated texture rows rewrite the constants every frame: those meshes
    // keep one copy per frame in flight.
    let mut material_stride = 0;
    let has_materials = !layered_draws.is_empty();
    if has_materials {
        let buffer = if texture_animators.is_empty() {
            upload_buffer(device, allocator, &uniforms, vk::BufferUsageFlags::UNIFORM_BUFFER, "mesh.materials")?
        } else {
            let (copies, stride) = per_frame_copies(&uniforms);
            material_stride = stride;
            upload_buffer(device, allocator, &copies, vk::BufferUsageFlags::UNIFORM_BUFFER, "mesh.materials")?
        };
        let constants = buffer.buffer;
        making.buffers.push(buffer);
        // Submeshes with the same constants and maps share a set, but where a texture animation rewrites the
        // constants: each of those keeps its own.
        let animated: std::collections::HashSet<usize> =
            texture_animators.iter().map(|a| a.offset - a.offset % MATERIAL_UNIFORM_STRIDE).collect();
        let mut sets_by_material: HashMap<(&[u8], [vk::ImageView; MATERIAL_VIEWS]), vk::DescriptorSet> = HashMap::new();
        for (blend, index, views, offset) in layered_draws {
            let key = (&uniforms[offset..offset + MATERIAL_UNIFORM_STRIDE], views);
            let set = match sets_by_material.get(&key).filter(|_| rebased.is_some() && !animated.contains(&offset)) {
                Some(&set) => set,
                None => {
                    let set = allocate_material_set(
                        device, descriptor_pool, shared.material_set_layout, constants,
                        offset as vk::DeviceSize, views,
                    )?;
                    if !animated.contains(&offset) {
                        sets_by_material.insert(key, set);
                    }
                    set
                }
            };
            let list = match blend {
                Blend::Opaque => &mut opaque_draws,
                Blend::Alpha => &mut alpha_draws,
                Blend::Additive => &mut additive_draws,
                Blend::Modulate => &mut modulate_draws,
            };
            list[index].material_set = set;
        }
    }

    let shadow_draws = shadow_pass::model_casters(model, &opaque_draws, &alpha_draws, &hidden_draws);
    if rebased.is_some() {
        for draws in [&mut opaque_draws, &mut alpha_draws, &mut additive_draws, &mut modulate_draws] {
            merge_draws(draws);
        }
    }
    let anchor = (Vec3::from_array(model.aabb_min) + Vec3::from_array(model.aabb_max)) * 0.5;

    // Skinned meshes own a skin buffer sized to their pose; static meshes share
    // the scene's one-matrix identity skin.
    let (skin_set, skin_buffer, skin_stride) = match pose {
        Some(mats) => {
            let (buf, set, stride) =
                make_skin_set(device, allocator, descriptor_pool, skin_set_layout, mats)?;
            (set, Some(buf), stride)
        }
        None => (identity_skin_set, None, 0),
    };

    // Made: nothing below fails.
    let mut buffers = std::mem::take(&mut making.buffers).into_iter();
    let mut buffer = || buffers.next().expect("pushed above");
    let (vertex_buffer, index_buffer) = (buffer(), buffer());
    let material_buffer = has_materials.then(buffer);
    Ok(Mesh {
        vertex_buffer,
        index_buffer,
        textures: std::mem::take(&mut making.images),
        shared: std::mem::take(&mut making.shared),
        lacks: lacks.get(),
        pool: None,
        opaque_draws,
        alpha_draws,
        additive_draws,
        modulate_draws,
        shadow_draws,
        billboard,
        anchor,
        rotation,
        tint,
        skin_set,
        skin_buffer,
        skin_stride,
        material_buffer,
        material_stride,
        texture_animators,
        dome: false,
        terrain: false,
        far_land: false,
        cells: Vec::new(),
    })
}

/// Uploads one sky model: `(model, rotation, tint, billboard, pose)`.
type SkyUpload<'a> = dyn Fn(&Model, Mat4, Vec4, bool, Option<&[Mat4]>) -> Result<Mesh> + 'a;

/// A loaded sky's meshes, each with its animator when skinned, and the SH it
/// lights models with.
type SkyMeshes = (Vec<(Mesh, Option<PropAnimator>, usize)>, ModelLighting, Sky);

/// Load a sky: parse the `.sky` at `path`, then upload each model it names with
/// `upload(model, rotation, tint, billboard, pose)`. Individual models that fail
/// to load are skipped. Skinned sky models come back with the animator that
/// loops their sequence and the index of their model in the sky. Also returns the
/// SH the sky lights models with at `time` (seconds from midnight) and the sky
/// itself, for a world whose clock runs ([`sky_placement`]).
fn load_sky_meshes<'a>(
    read: &dyn Fn(&str) -> Result<std::borrow::Cow<'a, [u8]>>,
    path: &str,
    time: u32,
    upload: &SkyUpload,
) -> Result<SkyMeshes> {
    let bytes = read(path)?;
    let sky = Sky::parse(&bytes)?;
    let light = sky.model_lighting(time);

    // OPENSTAR_HIDE_SKY=<substr>,... drops sky models whose path contains any
    // of the substrings (case-insensitive), for isolating one layer.
    let hidden: Vec<String> = std::env::var("OPENSTAR_HIDE_SKY")
        .map(|v| v.split(',').map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    let mut meshes = Vec::new();
    for (index, sm) in sky.models.iter().enumerate() {
        let qualified = qualify_path(&sm.path);
        let lower = qualified.to_ascii_lowercase();
        if hidden.iter().any(|h| lower.contains(h.as_str())) {
            continue;
        }
        let model = match read(&qualified).and_then(|b| {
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
        log::debug!(
            "sky model {qualified}: kind {:#x}, {} vertices, {} materials",
            sm.kind,
            model.vertices.len(),
            model.materials.len()
        );
        if log::log_enabled!(log::Level::Trace) {
            for (i, sub) in model.submeshes.iter().enumerate() {
                let Some(mat) = sub.material.and_then(|m| model.materials.get(m)) else { continue };
                let tex: Vec<String> = mat
                    .layers
                    .iter()
                    .map(|l| {
                        let name = |t: Option<usize>| {
                            t.and_then(|t| model.textures.get(t)).map(|t| t.path.clone()).unwrap_or_default()
                        };
                        format!("[{} | {} src {:?} val {:?}]", name(l.texture_a), name(l.texture_b), l.sources, l.channel_values)
                    })
                    .collect();
                log::trace!(
                    "  submesh {i}: {} indices, material {:?} blend {} flags {:#x} type {} layers {}",
                    sub.index_count,
                    sub.material,
                    mat.blend,
                    mat.flags,
                    mat.type_id,
                    tex.join(" ")
                );
            }
        }

        let (rotation, tint) = sky_placement(sm, time);

        // Guard against a genuinely degenerate shell: a non-billboard backdrop
        // is drawn camera-centred (rotation only), so a vertex *at* the origin
        // sits on the camera and smears across the view. Measure only indexed
        // (rendered) vertices — unreferenced padding verts often sit at the
        // origin and must not count. Real shells keep well clear of it.
        // Skinned models are left out: their bones move the geometry away
        // from where it is authored.
        //
        // Sky models with a skeleton play their sequence: the
        // `Sky_HalonRing_Nebula_002` cards are authored around the origin
        // and the sky origin's far side (+Z), and its bones carry them out to
        // z ≈ −2.3..−3.8, in front of the login camera and behind the planet.
        // Drawn in the bind pose they were all behind the camera. The client
        // drives sequence 150 from the time of day instead for models whose
        // per-model flag (`vtbl+0xc0`) has bit 1 (`FUN_1407d6080`): no PreGame
        // sky model sets it, and the worlds' skies pose theirs so
        // (`skies.rs` `animate`). Otherwise the sequence loops on the scene
        // clock like a map prop's ([`PropAnimator`], **PROVISIONAL** as there).
        let animator = if is_skinned(&model) { PropAnimator::new(&model) } else { None };
        const SKY_ORIGIN_CLEARANCE: f32 = 1e-3;
        if !billboard && animator.is_none() {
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

        let pose = animator.as_ref().map(|a| a.pose(0.0));
        match upload(&model, rotation, tint, billboard, pose.as_deref()) {
            Ok(mesh) => meshes.push((mesh, animator, index)),
            Err(e) => log::warn!("skybox mesh {qualified}: {e}"),
        }
    }
    Ok((meshes, light, sky))
}

/// Where a sky model sits and its tint at `time` (seconds from midnight): each carries a time-of-day track of a
/// direction (where it sits on the sky dome) and a tint. The direction is a rotation-only transform (no
/// translation). An untracked model stays at identity with a white tint.
fn sky_placement(model: &openstar_vfs::sky::SkyModel, time: u32) -> (Mat4, Vec4) {
    match model.sample(time) {
        Some(v) => (sky_model_rotation(v.elevation, v.azimuth), Vec4::from_array(v.tint)),
        None => (Mat4::IDENTITY, Vec4::ONE),
    }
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

/// The paths and geoset keys of the item models a body holds, by `ItemSlot` and side.
type ItemObjects = HashMap<(u16, u8), (Arc<str>, Arc<[u16]>)>;

/// Drives a skinned hero through one looping sequence (its idle). It holds the
/// skeleton and the precomputed inverse of the rest pose, so each frame only
/// samples the tracks and multiplies — no per-frame inverse.
struct Animator {
    bones: Arc<Vec<Bone>>,
    /// `inverse(world(rest))` per bone, the bind reference (rest = first key).
    rest_inverse: Vec<Mat4>,
    /// The file's forward bind matrices per bone (a diagnostic).
    bind: Vec<Mat4>,
    /// Every sequence the model carries (`sequence_id` = `ModelSequence.tbl`
    /// ID), for [`Animator::play`].
    sequences: Vec<openstar_vfs::m3::Animation>,
    /// The scene's time of day, s, which records of one sequence are picked by, and whether any has hours of its own.
    hour: u32,
    has_hours: bool,
    /// The sequences being blended, oldest first; the last is the one
    /// playing. Never empty.
    layers: Vec<Layer>,
    /// The sequence to move on to when the playing one, a one-shot lead-in
    /// (a `ModelSequenceTransition.tbl` transition or a start sequence),
    /// ends, and the blend it was asked for.
    queued: Option<(u16, Option<f32>)>,
    /// The bone priority class of the legs' target, when its sequence does not tell it (a weapon's own run). The one-shot
    /// that leads into it has the same: a landing into a run is class 2 like the run, one to a stand class 1.
    legs_class: Option<u32>,
    /// How fast (m/s) the unit goes ahead of its body, for its size: what its legs keep step with.
    going: f32,
    /// The model's poses, and the ones laid over the layers and the actions ([`poses`]).
    poses: Arc<openstar_vfs::m3::Poses>,
    pose_layers: poses::PoseLayers,
    /// The pose of its body type, held under those at a weight ([`Animator::hold_body_type`]).
    body_type: Option<(openstar_vfs::m3::Pose, f32)>,
    /// How long its shuffles last, s, left then right, if it has both.
    shuffles: Option<[f32; 2]>,
    /// The model's middle and draught ([`Model::middle`]).
    extent: [f32; 2],
    /// How high the camera looks at it ([`Model::focus`]).
    focus: Arc<openstar_vfs::m3::FocusHeights>,
    /// The model's events and sounds, on the sequences' timeline.
    events: Vec<openstar_vfs::m3::ModelEvent>,
    sounds: Arc<openstar_vfs::m3::ModelSounds>,
    /// Each bone's priority by sequence class, for the classes an action has needed.
    priorities: HashMap<u32, Vec<i32>>,
    /// What spells play over the layers ([`actions`]).
    actions: actions::Actions,
    /// Compose the hierarchy from whole matrices, as the creature models are ([`backdrop::prop_pose`]).
    full_matrices: bool,
    /// The model's attachment points (`ModelAttachment` id): the skinned bone each follows and its offset from it
    /// ([`attachment_anchor`]).
    points: HashMap<u16, (usize, Mat4)>,
    /// The ones that hang from a billboard bone.
    billboards: HashMap<u16, Billboard>,
    /// The attachment points of the item models the body holds (a weapon), by `ItemSlot`, side (0 the right hand's
    /// model, 1 the left's) and `ModelAttachment` id: the body bone that holds the item and the point's offset from
    /// it, sheathed and drawn.
    held: HashMap<(u16, u8, u16), Hold>,
    /// The render states of the item models' points, as [`Animator::held`] keys them ([`HeldState`]).
    held_states: HashMap<(u16, u8, u16), HeldState>,
    /// The item models' own paths and geoset keys, by `ItemSlot` and side ([`crate::costume::Piece::object`]).
    objects: ItemObjects,
    /// The model's mesh, for the particle emitters that spawn on the unit's mesh ([`crate::particles::SpawnMesh`]).
    spawn: Option<std::sync::Arc<crate::particles::SpawnMesh>>,
    /// The model's render states (header slot `0x0F0`), which the effects held at its points build on
    /// ([`Animator::point_state`]).
    render_states: std::sync::Arc<[openstar_vfs::m3::RenderState]>,
    /// The render state of each attachment point's bone (bone `+0x06`), by `ModelAttachment` id.
    point_states: HashMap<u16, u16>,
}

/// What a model's sequence came to ([`openstar_vfs::m3::ModelEvent`], [`openstar_vfs::m3::ModelSounds`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelCue {
    /// A `ModelEvent` id.
    Event(u32),
    /// A `SoundEvent` id to post.
    Sound(u32),
    /// The `SoundEvent` ids that start and stop a sound that is to be playing now.
    Loop { start: u32, stop: u32 },
}

/// What an [`Animator`] is playing, apart from the model it plays.
#[derive(Clone, Debug)]
struct AnimState {
    layers: Vec<Layer>,
    queued: Option<(u16, Option<f32>)>,
    legs_class: Option<u32>,
    going: f32,
    actions: actions::Actions,
    pose_layers: poses::PoseLayers,
}

/// How many sequences blend at once: the client's play function
/// (`FUN_1402f80c0`) drops the weakest layer past four.
const MAX_LAYERS: usize = 4;

/// One sequence fading in over the layers before it: its weight rises
/// linearly from 0 at `since` to 1 after `blend_ms` (`FUN_1402f1780`), and
/// each layer is stacked over the older ones (`FUN_1402f1f50`), so a layer's
/// share is its weight times what the newer ones leave.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layer {
    clip: Clip,
    since: f32,
    blend_ms: f32,
}

impl Layer {
    fn weight(&self, now_ms: f32) -> f32 {
        if self.blend_ms <= 0.0 {
            1.0
        } else {
            ((now_ms - self.since) / self.blend_ms).clamp(0.0, 1.0)
        }
    }
}

/// One sequence's window on the model's shared timeline, and the scene time
/// (ms) its play began.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Clip {
    id: u16,
    start_ms: f32,
    duration_ms: f32,
    /// The scene time it plays from at `speed`, and how far in it was then.
    offset_ms: f32,
    into_ms: f32,
    /// Loops, or plays once and holds its last frame.
    loops: bool,
    /// How fast it plays.
    speed: f32,
    /// The legs' alone: the speed over the ground it is made for, which has it play as fast as the unit goes
    /// ([`Animator::keep_step`]), or 0.
    ground_speed: f32,
    /// Its bone priority class, when it is not the one its sequence has as the legs'.
    class: Option<u32>,
    /// The sequence's M3 flags, which keep some poses off ([`poses`]).
    flags: u16,
}

impl Clip {
    fn new(anim: &openstar_vfs::m3::Animation, now_ms: f32, loops: bool) -> Clip {
        Clip {
            id: anim.sequence_id,
            start_ms: anim.start_ms as f32,
            duration_ms: anim.end_ms.saturating_sub(anim.start_ms) as f32,
            offset_ms: now_ms,
            into_ms: 0.0,
            loops,
            speed: 1.0,
            ground_speed: 0.0,
            class: None,
            flags: anim.flags,
        }
    }

    /// How far in it is at scene time `now_ms`, the laps it has done included.
    fn into(&self, now_ms: f32) -> f32 {
        self.into_ms + (now_ms - self.offset_ms) * self.speed
    }

    /// The same within the one lap or the one play.
    fn within(&self, now_ms: f32) -> f32 {
        let (d, t) = (self.duration_ms.max(1.0), self.into(now_ms));
        if self.loops { t.rem_euclid(d) } else { t.clamp(0.0, d) }
    }

    /// The track time at scene time `now_ms`.
    fn track_time(&self, now_ms: f32) -> f32 {
        self.start_ms + self.within(now_ms)
    }

    /// Play on at `speed` from scene time `from_ms`, or from its start when that is later.
    fn set_speed(&mut self, speed: f32, from_ms: f32) {
        if speed != self.speed {
            let from_ms = from_ms.max(self.offset_ms);
            (self.into_ms, self.offset_ms, self.speed) = (self.within(from_ms), from_ms, speed);
        }
    }

    /// Whether the clip comes to track time `event_ms` at a scene time from `from_ms` until before `until_ms`.
    fn comes_to(&self, event_ms: f32, from_ms: f32, until_ms: f32) -> bool {
        let into = event_ms - self.start_ms;
        let within = into >= 0.0 && if self.loops { into < self.duration_ms } else { into <= self.duration_ms };
        let from_ms = from_ms.max(self.offset_ms);
        if !within || self.speed == 0.0 || until_ms <= from_ms {
            return false;
        }
        // Told by how far in it is, which goes on from frame to frame without a gap when its speed changes.
        let (from, until, lap) = (self.into(from_ms), self.into(until_ms), self.duration_ms.max(1.0));
        if self.speed > 0.0 {
            let at = if self.loops { into + ((from - into) / lap).ceil() * lap } else { into };
            (from..until).contains(&at)
        } else {
            let at = if self.loops { into + ((from - into) / lap).floor() * lap } else { into };
            at <= from && at > until
        }
    }

    /// When a one-shot clip has played through, at the speed it has.
    fn ends_at(&self) -> f32 {
        self.offset_ms + (self.duration_ms - self.into_ms) / self.speed
    }

    /// Whether a one-shot clip has played through by `now_ms`. One of the legs' that has nothing to keep step with has too
    /// (`0x1402f1884`).
    fn finished(&self, now_ms: f32) -> bool {
        let stands = self.ground_speed != 0.0 && self.speed.abs() < 1e-5;
        !self.loops && (stands || self.into(now_ms) >= self.duration_ms)
    }
}

/// A figure's animator and the body's bones, made ahead of its upload, off the render thread. The bones, with all
/// their keyframes, are the model's own, shared; the animator still copies the model's sequences and events.
pub(crate) struct FigureAnimator(Option<Animator>, Arc<Vec<Bone>>);

impl FigureAnimator {
    pub(crate) fn of(costume: &Costume) -> FigureAnimator {
        let body = &costume.body;
        let mut animator = if is_skinned(body) { Animator::new(body) } else { None };
        if let (Some(a), Some((id, weight))) = (&mut animator, costume.body_pose) {
            a.hold_body_type(id, weight);
        }
        FigureAnimator(animator, body.bones.clone())
    }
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
        // is a follow-up. Heuristics like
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
            sequences: anims.clone(),
            hour: backdrop::SCENE_TIME_OF_DAY,
            has_hours: anims.iter().any(|a| a.hours.0 != a.hours.1),
            // The idle loops whatever its flags say, as it always has here.
            layers: vec![Layer { clip: Clip::new(idle, 0.0, true), since: 0.0, blend_ms: 0.0 }],
            queued: None,
            legs_class: None,
            going: 0.0,
            poses: model.poses.clone(),
            pose_layers: Default::default(),
            body_type: None,
            shuffles: shuffle_seconds(anims),
            extent: [model.middle, model.draught],
            focus: model.focus.clone(),
            events: model.events.clone(),
            sounds: model.sounds.clone(),
            priorities: HashMap::new(),
            actions: actions::Actions::default(),
            full_matrices: false,
            points: model
                .attachments
                .iter()
                .filter_map(|a| Some((a.id, attachment_anchor(&model.bones, a.bone)?)))
                .collect(),
            billboards: model
                .attachments
                .iter()
                .filter_map(|a| Some((a.id, Billboard::of(&model.bones, a.bone)?)))
                .collect(),
            held: HashMap::new(),
            held_states: HashMap::new(),
            objects: HashMap::new(),
            spawn: crate::particles::SpawnMesh::new(model).map(std::sync::Arc::new),
            render_states: model.render_states.clone().into(),
            point_states: model
                .attachments
                .iter()
                .filter_map(|a| Some((a.id, model.bones.get(a.bone)?.render_state)))
                .collect(),
        })
    }

    /// The render state of attachment point `id`'s bone with `layers` playing at scene time `now_ms`, which a model
    /// attached at that point builds its own states on (`FUN_140305b60` passes the parent's evaluated state of the
    /// point's bone, bone `+0x06`, as `FUN_140300fd0`'s frame parameters). The model's own states build on the
    /// default ones, as a model of its own does (`FUN_140300dd0`). `None` for a point the model lacks or a bone whose
    /// state is past the records.
    fn point_state(&self, layers: &[Layer], id: u16, now_ms: f32) -> Option<crate::particles::StateValue> {
        self.state_at(layers, *self.point_states.get(&id)?, now_ms)
    }

    /// [`Animator::point_state`] for point `id` of the item model held in `ItemSlot` `item` on `side`: the item's
    /// state on that point's bone, built on the body's state at the point the item hangs from ([`HeldState`]).
    /// `since_ms` is when the unit took its items, for a unit drawn with a shared figure; `None` for the figure's own.
    /// `sheathed` is whether the unit's left and right weapon models are.
    fn held_point_state(
        &self,
        layers: &[Layer],
        (item, side): (u16, u8),
        id: u16,
        now_ms: f32,
        since_ms: Option<f32>,
        sheathed: [bool; 2],
    ) -> Option<crate::particles::StateValue> {
        let held = self.held_states.get(&(item, side, id))?;
        let anchor = held.points.at(held_sheathed(sheathed, side));
        let root = self.point_state(layers, anchor, now_ms).unwrap_or(crate::particles::StateValue::DEFAULT);
        held.state(root, now_ms, since_ms)
    }

    /// Render state `index` of the model with `layers` playing at scene time `now_ms`, `None` past the records.
    fn state_at(&self, layers: &[Layer], index: u16, now_ms: f32) -> Option<crate::particles::StateValue> {
        let index = usize::from(index);
        if index >= self.render_states.len() {
            return None;
        }
        let shares: Vec<crate::particles::Layer> =
            layers.iter().map(|l| (l.clip.track_time(now_ms), l.weight(now_ms))).collect();
        let main = shares.last()?.0 as u32;
        let at = crate::particles::At { main, layers: &shares };
        let states = crate::particles::render_states(
            &self.render_states,
            at,
            None,
            crate::particles::StateValue::DEFAULT,
        );
        states.get(index).copied()
    }

    /// The model's mesh posed by skinning matrices `skin` this animator posed, placed at `world`.
    pub(crate) fn spawn_mesh(&self, skin: &[Mat4], world: Mat4) -> Option<crate::spell_fx::UnitMesh> {
        let mesh = self.spawn.clone()?;
        Some(crate::spell_fx::UnitMesh { mesh, skin: skin.to_vec(), world })
    }

    /// Attachment point `id` in model space, from skinning matrices `skin` this animator posed. With an `item` slot
    /// and `side`, the point of the item model held there, `None` without one (the costume's vtable `+0x70`,
    /// `FUN_1401e04a0`, as `FUN_14071ccd0` picks an effect's parent), nor of one that is not shown with the left and
    /// the right weapon model `sheathed` or not.
    fn point(&self, skin: &[Mat4], id: u16, (item, side): (u16, u8), sheathed: [bool; 2]) -> Option<Mat4> {
        let (bone, offset) =
            if item == 0 { *self.points.get(&id)? } else { self.held.get(&(item, side, id))?.at(sheathed)? };
        Some(*skin.get(bone)? * offset)
    }

    /// Take the attachment points of `piece`, an item model of `ItemSlot` `slot` held at the body's `points`, which
    /// are at `hold` ([`held_points`]), and their render states ([`held_states`]), at scene time `now_ms`.
    fn hold(&mut self, slot: u16, piece: &Model, points: HoldPoints, hold: &Hold, now_ms: f32) {
        held_points(&mut self.held, slot, piece, hold);
        held_states(&mut self.held_states, (slot, hold.side), piece, points, now_ms);
    }

    /// The sequence playing (the newest layer).
    fn current(&self) -> &Clip {
        &self.layers.last().expect("an animator always has a layer").clip
    }

    /// Move to the first of `ids` the model carries, at scene time `now_ms`.
    /// Returns the sequence aimed at, or `None` (keeping the current one)
    /// when the model has none of them.
    ///
    /// A one-shot lead-in plays first when the model carries one: the
    /// `transitions` row for the move (`ModelSequenceTransition.tbl`: from,
    /// to → transition; a from of 0 matches any sequence, **PROVISIONAL**),
    /// else `lead_in` (a start sequence such as Default_Run_Start).
    ///
    /// Each sequence fades in over its own M3 blend time
    /// ([`openstar_vfs::m3::Animation::blend_ms`]) unless `blend_ms` gives
    /// one for the target, as the client's callers may (`params[7]` of
    /// `FUN_1402f80c0`). The client also shortens a blend by the playback
    /// speed (× min(1, 1/|speed|)) it is asked for, which is 1 for the legs.
    ///
    /// From one sequence that keeps step with the ground to another the feet go on where they are (flag 8 of the same).
    fn play(
        &mut self,
        ids: &[u16],
        now_ms: f32,
        transitions: &HashMap<(u16, u16), u16>,
        lead_in: Option<u16>,
        blend_ms: Option<f32>,
    ) -> Option<u16> {
        let target = ids.iter().find_map(|&id| self.sequence(id))?.sequence_id;
        if self.current().id == target || self.queued.is_some_and(|(q, _)| q == target) {
            return Some(target);
        }
        let via = transitions
            .get(&(self.current().id, target))
            .or_else(|| transitions.get(&(0, target)))
            .copied()
            .and_then(|id| self.sequence(id))
            .or_else(|| lead_in.and_then(|id| self.sequence(id)))
            .filter(|a| a.sequence_id != target)
            .map(|a| (Clip { class: self.legs_class, ..self.leg_clip(a, now_ms, false) }, a.blend_ms as f32));
        let step = self.layers.iter().rev().find(|l| l.clip.ground_speed != 0.0).map(|l| l.clip);
        match via {
            Some((clip, blend)) => {
                self.queued = Some((target, blend_ms));
                self.push(clip, blend, now_ms);
            }
            None => {
                self.queued = None;
                self.start_sequence(target, now_ms, blend_ms);
            }
        }
        if let (Some(old), Some(Layer { clip, .. })) = (step, self.layers.last_mut()) {
            if clip.ground_speed != 0.0 {
                clip.into_ms = old.within(now_ms) / old.duration_ms.max(1.0) * clip.duration_ms;
            }
        }
        Some(target)
    }

    /// Have the sequence on top begin `from_ms` in and play at `speed`, backwards below 0, and then from its end when it is to
    /// begin at 0 (`FUN_1402f80c0`).
    fn begin_at(&mut self, from_ms: f32, speed: f32, now_ms: f32) {
        let Some(Layer { clip, .. }) = self.layers.last_mut() else { return };
        let from_ms = if speed < 0.0 && from_ms == 0.0 { clip.duration_ms } else { from_ms };
        (clip.into_ms, clip.offset_ms, clip.speed) = (from_ms.clamp(0.0, clip.duration_ms), now_ms, speed);
    }

    /// `a` as the legs play it.
    fn leg_clip(&self, a: &openstar_vfs::m3::Animation, now_ms: f32, loops: bool) -> Clip {
        let ground_speed = if self.legs_class.is_some() { a.ground_speed } else { 0.0 };
        Clip { ground_speed, ..Clip::new(a, now_ms, loops) }
    }

    /// Have the legs' sequences that follow the ground play as fast as the unit goes, from scene time `from_ms` on
    /// (`FUN_1402f1780`): the ones that fade out as well.
    fn keep_step(&mut self, from_ms: f32) {
        let going = self.going;
        for clip in self.layers.iter_mut().map(|l| &mut l.clip) {
            if let Some(rate) = openstar_vfs::m3::stride_rate(clip.ground_speed, going) {
                clip.set_speed(rate, from_ms);
            }
        }
    }

    /// Play the first of `lead_in` the model carries once, then the first of
    /// `ids`, whatever is playing now. Returns the sequence aimed at.
    fn interject(&mut self, lead_in: &[u16], ids: &[u16], now_ms: f32) -> Option<u16> {
        let target = ids.iter().find_map(|&id| self.sequence(id))?.sequence_id;
        let a = lead_in.iter().find_map(|&id| self.sequence(id))?;
        let (clip, blend) = (Clip { class: self.legs_class, ..Clip::new(a, now_ms, false) }, a.blend_ms as f32);
        self.queued = Some((target, None));
        self.push(clip, blend, now_ms);
        Some(target)
    }

    /// Play the first of `ids` the model carries (but standing) over everything and hold its last frame, or lie
    /// in that at once when `lying` (a unit first seen dead). `FUN_14046cdc0`'s channel 1; the client draws `seed`
    /// at random. A model with none stands.
    fn die(&mut self, ids: &[u16], seed: u16, now_ms: f32, lying: bool, table: &BonePriorities) {
        let found = ids.iter().filter(|&&id| id != 150).find_map(|&id| self.variant(id, seed)).copied();
        let Some(a) = found.or_else(|| self.sequence(150).copied()) else { return };
        self.queued = None;
        self.prioritise(LEGS_CLASSES.into_iter().chain([DEATH_CLASS]), table);
        let mut clip = Clip::new(&a, now_ms, a.loops());
        clip.class = Some(DEATH_CLASS);
        if lying {
            clip.offset_ms -= clip.duration_ms;
            self.layers = vec![Layer { clip, since: now_ms, blend_ms: 0.0 }];
        } else {
            self.push(clip, a.blend_ms as f32, now_ms);
        }
    }

    /// The model's records of sequence `id` that are for the scene's time of day, or all of them when none is
    /// (`FUN_1402f6c40`, `spec/rules/model-lights.md` §2.1).
    fn records(&self, id: u16) -> impl Iterator<Item = &openstar_vfs::m3::Animation> {
        let of = move |a: &&openstar_vfs::m3::Animation| a.sequence_id == id;
        let any = !self.has_hours || !self.sequences.iter().filter(of).any(|a| a.is_for(self.hour));
        self.sequences.iter().filter(move |a| of(a) && (any || a.is_for(self.hour)))
    }

    /// The model's sequence `id` at this time of day, one with a length before one that is a single frame, which is held:
    /// a mine that lies still, an open barrier that shows nothing.
    fn sequence(&self, id: u16) -> Option<&openstar_vfs::m3::Animation> {
        self.records(id).find(|a| a.end_ms > a.start_ms).or_else(|| self.records(id).next())
    }

    /// Have what goes round follow the scene's time of day, `hour`: when another record of its sequence is for it now, that
    /// one follows at the end of the round, fading in over its own blend time (`FUN_140472190`). With `at_once`, as the
    /// first thing it plays, it is in that one already.
    fn follow_hour(&mut self, hour: u32, now_ms: f32, at_once: bool) {
        self.hour = hour;
        let Layer { clip, since, .. } = *self.layers.last().expect("an animator always has a layer");
        if !self.has_hours || !clip.loops || clip.speed <= 0.0 || self.queued.is_some() {
            return;
        }
        let Some(a) = self.sequence(clip.id).filter(|a| a.start_ms as f32 != clip.start_ms) else { return };
        if at_once {
            let clip = self.leg_clip(a, now_ms, true);
            self.layers = vec![Layer { clip, since: now_ms, blend_ms: 0.0 }];
            return;
        }
        let Some(layer) = self.layers.last_mut().filter(|l| now_ms - since >= l.blend_ms) else { return };
        let (into, round) = (Clip::into(&clip, now_ms), clip.duration_ms.max(1.0));
        layer.clip.into_ms -= (into / round).floor() * round;
        layer.clip.loops = false;
        self.queued = Some((clip.id, None));
    }

    /// Start sequence `id` (which the model carries) with its own loop flag,
    /// fading in over `blend_ms` or else its own blend time.
    fn start_sequence(&mut self, id: u16, now_ms: f32, blend_ms: Option<f32>) {
        if let Some(a) = self.sequence(id) {
            // At a unit's leg sequence's end the client picks its sequence anew (`FUN_140472190`, channel 0), so what it
            // stands in goes round whatever the model says: a prop's state, an emote. **PROVISIONAL**: it draws one of the
            // sequence's variants each time and fades into it.
            // The PreGame stage's models keep the four states of a prop (`AP_State0_Idle` to `AP_State3_Idle`) up the same way;
            // **PROVISIONAL**: their other sequences hold their end.
            let state = matches!(id, 0x45e | 0x460 | 0x462 | 0x1a0e);
            let mut clip = self.leg_clip(a, now_ms, a.loops() || state || self.legs_class.is_some());
            clip.class = self.legs_class;
            let blend = blend_ms.unwrap_or(a.blend_ms as f32);
            self.push(clip, blend, now_ms);
        }
    }

    /// Fade `clip` in over the layers playing. Past [`MAX_LAYERS`] the one
    /// with the least share of the pose goes, as the client drops its
    /// weakest.
    fn push(&mut self, clip: Clip, blend_ms: f32, now_ms: f32) {
        log::debug!(
            "character plays sequence {} ({} ms{}, blend {} ms)",
            clip.id,
            clip.duration_ms,
            if clip.loops { ", loops" } else { "" },
            blend_ms
        );
        self.layers.push(Layer { clip, since: now_ms, blend_ms });
        if self.layers.len() > MAX_LAYERS {
            let shares = self.shares(now_ms);
            let weakest = (0..self.layers.len() - 1)
                .min_by(|&a, &b| shares[a].total_cmp(&shares[b]))
                .unwrap_or(0);
            self.layers.remove(weakest);
        }
    }

    /// Each layer's share of the pose at `now_ms`: its weight times what
    /// the newer layers leave; the oldest takes the rest.
    fn shares(&self, now_ms: f32) -> Vec<f32> {
        let mut left = 1.0;
        let mut shares = vec![0.0; self.layers.len()];
        for (i, layer) in self.layers.iter().enumerate().rev() {
            let w = if i == 0 { 1.0 } else { layer.weight(now_ms) };
            shares[i] = w * left;
            left *= 1.0 - w;
        }
        shares
    }

    /// What tells whether another animator plays the same body: its bones and its sequences' ids and windows.
    fn signature(&self) -> (usize, Vec<(u16, u32, u32)>) {
        (self.bones.len(), self.sequences.iter().map(|a| (a.sequence_id, a.start_ms, a.end_ms)).collect())
    }

    /// A copy of what the animator is playing, for another figure sharing its model to start from.
    fn state(&self) -> AnimState {
        AnimState {
            layers: self.layers.clone(),
            queued: self.queued,
            legs_class: self.legs_class,
            going: self.going,
            actions: actions::Actions::default(),
            pose_layers: Default::default(),
        }
    }

    /// Trade what the animator is playing for `state`: a unit drawn with a shared figure plays its own
    /// sequences through the figure's animator, swapped in and out around its play, advance and pose.
    fn swap_state(&mut self, state: &mut AnimState) {
        std::mem::swap(&mut self.layers, &mut state.layers);
        std::mem::swap(&mut self.queued, &mut state.queued);
        std::mem::swap(&mut self.legs_class, &mut state.legs_class);
        std::mem::swap(&mut self.going, &mut state.going);
        std::mem::swap(&mut self.actions, &mut state.actions);
        std::mem::swap(&mut self.pose_layers, &mut state.pose_layers);
    }

    /// Advance to scene time `now_ms`: drop the layers under one that has
    /// fully faded in, and move on from a lead-in that has played through.
    fn advance(&mut self, now_ms: f32) {
        self.actions.advance(now_ms);
        self.advance_poses(now_ms);
        if let Some(i) = self.layers.iter().rposition(|l| l.weight(now_ms) >= 1.0) {
            self.layers.drain(..i);
        }
        if self.current().finished(now_ms) {
            if let Some((next, blend)) = self.queued.take() {
                // The next clip begins where the lead-in ended, so its loop phase does not depend on frame time.
                let end = self.current().ends_at();
                // Its own sequence again: the record for another time of day ([`Self::follow_hour`]), which goes round too.
                let round = next == self.current().id;
                self.start_sequence(next, end.min(now_ms), blend);
                if let (true, Some(layer)) = (round, self.layers.last_mut()) {
                    layer.clip.loops = true;
                }
            }
        }
    }

    /// [`Animator::advance`], handing over the model events and the sounds its sequences come to from scene time
    /// `from_ms` on, and the sounds that go on now, each time.
    ///
    /// **PROVISIONAL**: of the sequences blending on the legs and on each action channel, the newest one's are told. The
    /// client goes by the sequence that the bone of the event is in.
    fn advance_hearing(&mut self, from_ms: f32, now_ms: f32, mut hear: impl FnMut(ModelCue)) {
        self.keep_step(from_ms);
        if self.events.is_empty() && self.sounds.cues.is_empty() && self.sounds.loops.is_empty() {
            return self.advance(now_ms);
        }
        let (events, sounds) = (&self.events, Arc::clone(&self.sounds));
        let mut tell = |events: &[openstar_vfs::m3::ModelEvent], plays: &[(Clip, f32, f32)]| {
            for (clip, since, until) in plays {
                let comes = |e: &&openstar_vfs::m3::ModelEvent| {
                    clip.comes_to(e.time_ms as f32, since.max(from_ms), until.min(now_ms))
                };
                events.iter().filter(comes).for_each(|e| hear(ModelCue::Event(e.event)));
                sounds.cues.iter().filter(comes).for_each(|e| hear(ModelCue::Sound(e.event)));
            }
        };
        let before = self.plays();
        tell(events, &before);
        self.advance(now_ms);
        // A sequence that followed on another began before now.
        let mut followed = self.plays();
        followed.retain(|(clip, ..)| clip.offset_ms < now_ms && !before.iter().any(|(old, ..)| old == clip));
        tell(&self.events, &followed);
        if !sounds.loops.is_empty() {
            let playing = self.plays();
            let newest = playing.iter().filter(|(_, since, until)| (*since..*until).contains(&now_ms));
            let times: Vec<f32> = newest.map(|(clip, ..)| clip.track_time(now_ms)).collect();
            for l in sounds.loops.iter().filter(|l| times.iter().any(|t| l.is_on(*t))) {
                hear(ModelCue::Loop { start: l.start, stop: l.stop });
            }
        }
    }

    /// Each sequence playing, with the scene time from and up to which it is the newest of its channel.
    fn plays(&self) -> Vec<(Clip, f32, f32)> {
        let until = self.layers.iter().skip(1).map(|l| l.since).chain([f32::INFINITY]);
        let legs = self.layers.iter().zip(until).map(|(l, until)| (l.clip, l.since, until));
        legs.chain(self.actions.plays()).collect()
    }

    /// The skinning matrices at scene time `elapsed_ms`:
    /// `world(pose) * inverse(world(rest))` per bone. The layers' local
    /// poses are stacked oldest first, each blended in by its weight, before
    /// the hierarchy (as `FUN_140307280` folds rotations by slerp), and the
    /// actions mixed in bone by bone ([`Animator::mixed_pose`]), with the poses laid over the whole ([`poses`]).
    fn pose(&self, elapsed_ms: f32) -> Vec<Mat4> {
        if let Some(locals) = self.mixed_pose(elapsed_ms) {
            return self.skin(&self.compose(&locals));
        }
        let layers = self.layers.iter().map(|l| (l.clip.track_time(elapsed_ms), l.weight(elapsed_ms)));
        let mut locals = stacked_pose(&self.bones, layers).expect("an animator always has a layer");
        let keeps_off = |(l, share): (&Layer, f32)| if l.clip.flags & KEEPS_LOOK_OFF != 0 { share } else { 0.0 };
        let held_off: f32 = self.layers.iter().zip(self.shares(elapsed_ms)).map(keeps_off).sum();
        self.lay_poses(&mut locals, |_| held_off, elapsed_ms);
        self.skin(&self.compose(&locals))
    }

    /// Local transforms to model-space bone matrices.
    fn compose(&self, locals: &[LocalTransform]) -> Vec<Mat4> {
        if !self.full_matrices {
            return compose_pose(&self.bones, locals);
        }
        let mut world: Vec<Mat4> = Vec::with_capacity(locals.len());
        for (bone, l) in self.bones.iter().zip(locals) {
            let local = Mat4::from_scale_rotation_translation(l.scale, l.rotation.normalize(), l.translation);
            world.push(bone.parent.and_then(|p| world.get(p)).map_or(local, |p| *p * local));
        }
        world
    }

    /// Model-space bone matrices to skinning matrices.
    fn skin(&self, pose: &[Mat4]) -> Vec<Mat4> {
        pose.iter().zip(&self.rest_inverse).map(|(p, r)| *p * *r).collect()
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
        self.skin(&pose)
    }
}

/// How long the shuffles in `sequences` last, s, left then right; `None` without both (unit `+0x12e0`).
fn shuffle_seconds(sequences: &[openstar_vfs::m3::Animation]) -> Option<[f32; 2]> {
    let of = |id| sequences.iter().find(|a| a.sequence_id == id).map(|a| a.duration_ms() as f32 * 0.001);
    Some([of(SEQ_SHUFFLE_LEFT)?, of(SEQ_SHUFFLE_RIGHT)?])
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
        None => rest_skin(&body.bones),
    };
    let (bc, be) = posed_bounds(body, Some(&body_skin));
    println!(
        "body posed  center [{:.2} {:.2} {:.2}]  half-extents [{:.2} {:.2} {:.2}]  (y range {:.2}..{:.2})",
        bc.x, bc.y, bc.z, be.x, be.y, be.z, bc.y - be.y, bc.y + be.y,
    );

    // The union frame over body + all pieces, as the scene draws them.
    let (mut fmin, mut fmax) = posed_aabb(body, Some(&body_skin));
    for piece in &costume.pieces {
        let driver = piece_driver(&piece.model, &body.bones);
        let (pmin, pmax) = posed_aabb(&piece.model, Some(&attachment_skin(&driver, &body_skin)));
        fmin = fmin.min(pmin);
        fmax = fmax.max(pmax);
    }
    let fc = (fmin + fmax) * 0.5;
    let fe = (fmax - fmin) * 0.5;
    println!(
        "FRAME (body+pieces) center [{:.2} {:.2} {:.2}]  half-extents [{:.2} {:.2} {:.2}]  (y {:.2}..{:.2}, z {:.2}..{:.2})",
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

/// The body bone driving each bone of a costume piece. A piece with per-vertex
/// skin weights rides the body bone by bone ([`piece_drivers`]). A piece with
/// none (every vertex on bone 0 — Granok hair spikes, earrings) is authored in
/// the body's bind space as one rigid part of the head, so all its bones follow
/// the body's head bone (KeyBoneId 73). Always at least one entry, so a bone-less
/// piece still gets a one-matrix skin to ride on.
fn piece_driver(piece: &Model, body_bones: &[Bone]) -> Vec<Option<usize>> {
    if is_skinned(piece) {
        let drivers = piece_drivers(&piece.bones, body_bones);
        // One hung whole on a bone of its own that the body lacks goes with the head too.
        let used = |v: &openstar_vfs::m3::Vertex| drivers.get(v.bone_indices[0] as usize).copied().flatten().is_some();
        if piece.vertices.iter().any(used) {
            return drivers;
        }
    }
    let head = body_bones.iter().position(|b| b.id == HEAD_BONE_ID);
    vec![head; piece.bones.len().max(1)]
}

/// The head's global KeyBoneId (shared by every race's body and head pieces).
const HEAD_BONE_ID: u16 = 73;

/// For each piece bone, the body bone index whose skinning matrix drives it:
/// the body bone with the same name hash, as `FUN_140300fd0` binds a piece's
/// bones to its parent model's (an armour's thighs and forearms carry no
/// KeyBoneId, only the hash), else its nearest ancestor's driver (parents
/// precede children in these files). `None` if no ancestor matches.
fn piece_drivers(piece_bones: &[Bone], body_bones: &[Bone]) -> Vec<Option<usize>> {
    let mut driver = vec![None; piece_bones.len()];
    for (i, b) in piece_bones.iter().enumerate() {
        let own = if b.name_hash != 0 {
            body_bones.iter().position(|bb| bb.name_hash == b.name_hash)
        } else {
            (b.id != u16::MAX).then(|| body_bones.iter().position(|bb| bb.id == b.id)).flatten()
        };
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

/// Whether `bone` has an inverse bind, and so a skinning matrix.
fn has_bind(bone: &Bone) -> bool {
    Mat4::from_cols_array(&bone.inverse_bind).determinant().abs() > 1e-12
}

/// Where an attachment point on bone `bone` is: that bone's skinning matrix, `world · inverse_bind`, as the client has
/// it. A model attached at a point is built on the parent's bone matrix there (`FUN_140305b60`: parent `+0x338`),
/// which is the skinning matrix `FUN_140300fd0` writes, and the point queries read the same one (`FUN_1402fb0f0`,
/// `FUN_1402fb310`). A point's inverse bind is not the inverse of its bone's rest: it gives the point a turn, a size or
/// a place of its own. On the Human male's mirrored right side it is −I, which with the bone's mirrored rest keeps a
/// right claw or sword from hanging back to front; on most other races it scales what is held; on creatures and item
/// models it places the point. So a point also moves with its own bone's animation.
///
/// **PROVISIONAL**: a point whose bone has no inverse bind (none in the game's characters, creatures, items, props or
/// effects) goes by the bone it hangs from ([`bone_anchor`]).
fn attachment_anchor(bones: &[Bone], bone: usize) -> Option<(usize, Mat4)> {
    if has_bind(bones.get(bone)?) { Some((bone, Mat4::IDENTITY)) } else { bone_anchor(bones, bone) }
}

/// Where the bone `bone` itself stands, for one that may skin nothing: the nearest ancestor bone with an inverse bind,
/// and the bone's transform relative to that ancestor's bind frame, from the rest pose (each track's first key)
/// between the two. A bone with no such ancestor stands on its own, if it skins.
fn bone_anchor(bones: &[Bone], bone: usize) -> Option<(usize, Mat4)> {
    let mut ancestor = bones.get(bone)?.parent;
    while let Some(a) = ancestor {
        if has_bind(&bones[a]) {
            break;
        }
        ancestor = bones[a].parent;
    }
    let Some(a) = ancestor else {
        return has_bind(&bones[bone]).then(|| (bone, Mat4::from_cols_array(&bones[bone].inverse_bind).inverse()));
    };
    let rest = world_transforms(bones, None);
    let bind = Mat4::from_cols_array(&bones[a].inverse_bind).inverse();
    Some((a, bind * rest[a].inverse() * rest[bone]))
}

/// Whether [`billboard_bones`] turns `bone`.
fn is_billboard(bone: &Bone) -> bool {
    bone.flags & 0x81 != 0
}

/// An attachment point on a billboard bone. `CHESTCTR_BB` (14) is one on 145 of the 158 character and creature models
/// that have it: it stands out (0.5 m on a playable body, 3 m on a scrab) along the z of a bone in the chest with flag
/// `0x80`, so that it always lies between the chest and the camera. The poses do not carry the turn to the points
/// ([`billboard_bones`] turns the flagged bones alone).
struct Billboard {
    /// The billboard bone, and the skinned bone it follows with its offset from it.
    bone: Bone,
    anchor: (usize, Mat4),
    /// The point in the bone's frame, at rest.
    offset: Vec3,
}

impl Billboard {
    fn of(bones: &[Bone], point: usize) -> Option<Billboard> {
        let (skinned, _) = bone_anchor(bones, point)?;
        let mut parents = std::iter::successors(bones[point].parent, |&i| bones[i].parent);
        // Past the skinned bone the turn is in its pose, if anywhere.
        let bone = parents.find(|&i| i == skinned || is_billboard(&bones[i])).filter(|&i| is_billboard(&bones[i]))?;
        let rest = world_transforms(bones, None);
        let bind = || Mat4::from_cols_array(&bones[bone].inverse_bind).inverse();
        // The point's own place on its bone ([`attachment_anchor`]).
        let on = if has_bind(&bones[point]) { Mat4::from_cols_array(&bones[point].inverse_bind) } else { Mat4::IDENTITY };
        Some(Billboard {
            bone: bones[bone].clone(),
            anchor: if bone == skinned { (bone, bind()) } else { bone_anchor(bones, bone)? },
            offset: (rest[bone].inverse() * rest[point] * on).w_axis.truncate(),
        })
    }

    /// The point in the world, for a model at `world` posed with `skin`, seen from `eye` with screen-up `up`.
    fn point(&self, skin: &[Mat4], world: Mat4, eye: Vec3, up: Vec3) -> Option<Vec3> {
        let mut turned = [*skin.get(self.anchor.0)? * self.anchor.1];
        billboard_bones(&mut turned, std::slice::from_ref(&self.bone), world, eye, up);
        Some((world * turned[0]).transform_point3(self.offset))
    }
}

/// The render state an effect held at a point of an item model builds on (`FUN_140305b60` for the effect, and again
/// for the item model itself, attached at a point of the body): the item's state on the point's bone, built on the
/// body's state at the point the item hangs from, with the item model's own sequence playing ([`ItemPlay`]). Of the
/// 395 weapon models, only `WPN_HeavyGun_Love_000` has anything on its points' bones: a constant rim.
#[derive(Clone, Debug)]
pub(crate) struct HeldState {
    /// The item model's render states.
    records: std::sync::Arc<[openstar_vfs::m3::RenderState]>,
    /// The state of the point's bone (bone `+0x06`).
    index: u16,
    /// The body's `ModelAttachment` ids the item hangs from.
    points: HoldPoints,
    /// The sequence the item model plays, `None` for a model without any (its records read at time 0).
    play: Option<ItemPlay>,
}

/// The sequence an item model plays from when it is loaded (`FUN_1401e6bf0`, after each of the costume item's models
/// loads): `Default_Stand` (150) through the instance's play (vtable `+0x248`, `FUN_1402f80c0`) on channel 0, at
/// speed 1, starting then, with flag `0x80`, so that at its end the instance plays it again itself (no callback is
/// set on these). For a model without 150 the play's lookup (`FUN_1402f6c40`) takes the model's default entry
/// (lookup `+0x1c`), here its first sequence, as for the spell effects (**PROVISIONAL**). The replay's fade over the
/// held last frame is not modelled: the time wraps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ItemPlay {
    /// The sequence's window of the timeline, ms.
    start_ms: u32,
    length_ms: u32,
    /// The scene time the play began, ms.
    since_ms: f32,
}

/// The sequence item models play ([`ItemPlay`]).
const ITEM_SEQUENCE: u16 = 150;

impl ItemPlay {
    /// What a model with sequences `anims` plays from scene time `since_ms` (when the items were taken: a figure's
    /// own, or each unit's, [`HeldState::state`]), `None` for one without any.
    fn new(anims: &[openstar_vfs::m3::Animation], since_ms: f32) -> Option<ItemPlay> {
        let a = anims.iter().find(|a| a.sequence_id == ITEM_SEQUENCE).or_else(|| anims.first())?;
        Some(ItemPlay { start_ms: a.start_ms, length_ms: a.end_ms.saturating_sub(a.start_ms), since_ms })
    }

    /// The model time at scene time `now_ms` for items taken at `since_ms`: the sequence replays from its start at
    /// each end.
    fn time(&self, now_ms: f32, since_ms: f32) -> u32 {
        let t = (now_ms - since_ms).max(0.0) as u32;
        self.start_ms + if self.length_ms > 0 { t % self.length_ms } else { 0 }
    }
}

impl HeldState {
    /// The state at scene time `now_ms` with the item model built on `root`, its body's state at the one of
    /// [`HeldState::points`] it hangs from; `None` past the records. Each unit's item models play from when it took them
    /// (`FUN_1401e6bf0` runs per unit's costume): `since_ms` for a unit drawn with a set shared by several, `None`
    /// for the time the set was taken.
    pub(crate) fn state(
        &self,
        root: crate::particles::StateValue,
        now_ms: f32,
        since_ms: Option<f32>,
    ) -> Option<crate::particles::StateValue> {
        let time = |p: ItemPlay| p.time(now_ms, since_ms.unwrap_or(p.since_ms));
        let at = crate::particles::At { main: self.play.map_or(0, time), layers: &[] };
        crate::particles::render_states(&self.records, at, None, root).get(usize::from(self.index)).copied()
    }
}

/// Put the render states of `piece`'s attachment points ([`HeldState`]), an item model in `ItemSlot` `slot` on `side`
/// held at the body's `points` and taken at scene time `now_ms`, in `states` by slot, side and
/// `ModelAttachment` id.
fn held_states(
    states: &mut HashMap<(u16, u8, u16), HeldState>,
    (slot, side): (u16, u8),
    piece: &Model,
    points: HoldPoints,
    now_ms: f32,
) {
    let records: std::sync::Arc<[openstar_vfs::m3::RenderState]> = piece.render_states.clone().into();
    let play = ItemPlay::new(&piece.animations, now_ms);
    for a in &piece.attachments {
        let Some(b) = piece.bones.get(a.bone) else { continue };
        let held = HeldState { records: records.clone(), index: b.render_state, points, play };
        states.insert((slot, side, a.id), held);
    }
}

/// Put the attachment points of `piece`, an item model in `ItemSlot` `slot` held at `hold`, in `held` by slot, side
/// and `ModelAttachment` id. Its bones stay at their rest pose, as the piece is drawn. A point stands where its bone's skinning matrix at rest
/// (`rest · inverse_bind`) takes the origin, or at the bone itself when it has no inverse bind: the weapons'
/// `WEAPONTRAIL` bones have no tracks, and only their inverse bind matrices place them along the blade, tip to guard,
/// as the mesh runs (**PROVISIONAL**: read from the data, e.g. `WPN_Sword2H_Osun_000.m3`, where the blade runs to
/// z = −2.13 and point 27's inverse bind stands at −2.13).
fn held_points(
    held: &mut HashMap<(u16, u8, u16), Hold>,
    slot: u16,
    piece: &Model,
    hold: &Hold,
) {
    let rest = world_transforms(&piece.bones, None);
    for a in &piece.attachments {
        let Some(b) = piece.bones.get(a.bone) else { continue };
        let inverse = Mat4::from_cols_array(&b.inverse_bind);
        let at = if inverse.determinant().abs() > 1e-12 { rest[a.bone] * inverse } else { rest[a.bone] };
        held.insert((slot, hold.side, a.id), hold.offset(at));
    }
}

/// The skinning matrices of a rigid piece held at `anchor`: every one of its
/// `bones` follows the attachment point.
fn anchored_skin((bone, offset): Anchor, bones: usize, body_skin: &[Mat4]) -> Vec<Mat4> {
    let m = body_skin.get(bone).map_or(offset, |s| *s * offset);
    vec![m; bones]
}

/// M3 bone inheritance flags (a bone may opt out of inheriting a component).
const NO_INHERIT_SCALE: u16 = 0x0010;
const NO_INHERIT_ROTATION: u16 = 0x0020;
const NO_INHERIT_TRANSLATION: u16 = 0x0040;

/// The skinning matrices of a model with no sequence: its rest pose (each track's first key) by its inverse binds,
/// which leaves what it skins as authored and gives its attachment points theirs ([`attachment_anchor`]).
fn rest_skin(bones: &[Bone]) -> Vec<Mat4> {
    world_transforms(bones, None).iter().zip(bones).map(|(m, b)| *m * Mat4::from_cols_array(&b.inverse_bind)).collect()
}

/// Accumulate each bone's world transform down the hierarchy: world scale, rotation and translation are carried
/// *separately* (not by multiplying full matrices) so non-uniform scale doesn't
/// shear children, honouring the per-bone no-inherit flags. `time = Some(t)`
/// samples the tracks at `t`; `None` uses each track's first key (the rest pose).
pub(crate) fn world_transforms(bones: &[Bone], time: Option<f32>) -> Vec<Mat4> {
    compose_pose(bones, &local_pose(bones, time))
}

/// The rest pose, with what `change` makes of a bone's own scale, rotation and translation in model space, for its
/// children too.
pub(crate) fn rest_transforms(bones: &[Bone], change: impl Fn(&Bone, &mut Vec3, &mut Quat, &mut Vec3)) -> Vec<Mat4> {
    compose_changed(bones, &local_pose(bones, None), |bone, scale, rot, trans| {
        change(bone, scale, rot, trans);
        None
    })
}

/// Each bone's world transform with several sequences playing: `layers` are their track times and weights, the
/// oldest first ([`stacked_pose`]). The rest pose without layers.
pub(crate) fn blended_world_transforms(bones: &[Bone], layers: impl IntoIterator<Item = (f32, f32)>) -> Vec<Mat4> {
    match stacked_pose(bones, layers) {
        Some(locals) => compose_pose(bones, &locals),
        None => world_transforms(bones, None),
    }
}

/// The local poses of layers `(track time, weight)` stacked oldest first, each newer one blended in by its weight
/// (`FUN_1402f1f50`; the oldest's weight is not read), before the hierarchy. `None` without layers.
fn stacked_pose(bones: &[Bone], layers: impl IntoIterator<Item = (f32, f32)>) -> Option<Vec<LocalTransform>> {
    let mut layers = layers.into_iter();
    let (first, _) = layers.next()?;
    let mut locals = local_pose(bones, Some(first));
    for (time, w) in layers {
        if w <= 0.0 {
            continue;
        }
        let pose = local_pose(bones, Some(time));
        locals = if w >= 1.0 { pose } else { blend_pose(&locals, &pose, w) };
    }
    Some(locals)
}

/// One bone's local scale, rotation and translation (before its parent's).
#[derive(Clone, Copy)]
pub(crate) struct LocalTransform {
    scale: Vec3,
    rotation: Quat,
    translation: Vec3,
}

/// Every bone's local transform at track time `time` (`None`: each track's
/// first key, the rest pose), as [`world_transforms`] composes them.
fn local_pose(bones: &[Bone], time: Option<f32>) -> Vec<LocalTransform> {
    local_pose_of(bones, time, |_| true)
}

/// [`local_pose`] of the `wanted` bones alone, by index; the others are left untransformed.
fn local_pose_of(bones: &[Bone], time: Option<f32>, wanted: impl Fn(usize) -> bool) -> Vec<LocalTransform> {
    // Diagnostic switch, read once rather than per bone per frame.
    static NO_SCALE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let no_scale = *NO_SCALE.get_or_init(|| std::env::var_os("OPENSTAR_NO_SCALE").is_some());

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

    bones.iter().enumerate().map(|(i, bone)| {
        if !wanted(i) {
            return LocalTransform { scale: Vec3::ONE, rotation: Quat::IDENTITY, translation: Vec3::ZERO };
        }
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
        if no_scale {
            local_scale = Vec3::ONE;
        }
        LocalTransform {
            scale: local_scale,
            rotation: local_q(&bone.rotation),
            translation: local_v(&bone.translation, Vec3::ZERO),
        }
    })
    .collect()
}

/// Blend two local poses bone by bone, before the hierarchy is composed ([`blend_transform`]).
fn blend_pose(a: &[LocalTransform], b: &[LocalTransform], t: f32) -> Vec<LocalTransform> {
    a.iter().zip(b).map(|(a, b)| blend_transform(a, b, t)).collect()
}

/// Blend two local transforms: `t` = 0 is `a`, 1 is `b`. The rotations slerp (the short way), the scales and the
/// translations lerp.
fn blend_transform(a: &LocalTransform, b: &LocalTransform, t: f32) -> LocalTransform {
    LocalTransform {
        scale: a.scale.lerp(b.scale, t),
        rotation: a.rotation.normalize().slerp(b.rotation.normalize(), t),
        translation: a.translation.lerp(b.translation, t),
    }
}

/// Compose local transforms down the hierarchy into model-space bone
/// matrices, honouring the bones' no-inherit flags.
pub(crate) fn compose_pose(bones: &[Bone], locals: &[LocalTransform]) -> Vec<Mat4> {
    compose_changed(bones, locals, |_, _, _, _| None)
}

/// [`compose_pose`], with what `turn` makes of a bone's matrix, if anything, in its place, for its children too.
fn compose_turned(
    bones: &[Bone], locals: &[LocalTransform], turn: impl Fn(&Bone, Mat4) -> Option<Mat4>,
) -> Vec<Mat4> {
    compose_changed(bones, locals, |bone, scale, rot, trans| {
        let m = turn(bone, Mat4::from_scale_rotation_translation(*scale, *rot, *trans))?;
        (*scale, *rot, _) = m.to_scale_rotation_translation();
        Some(m)
    })
}

/// [`compose_pose`], with each bone's own scale, rotation and translation in model space as `change` leaves them for
/// its children, and its matrix made of them unless `change` gives one. The parts are changed as they are kept: taking
/// them back out of a matrix turns a mirrored bone, which would turn its children.
fn compose_changed(
    bones: &[Bone],
    locals: &[LocalTransform],
    change: impl Fn(&Bone, &mut Vec3, &mut Quat, &mut Vec3) -> Option<Mat4>,
) -> Vec<Mat4> {
    let mut w_scale: Vec<Vec3> = Vec::with_capacity(bones.len());
    let mut w_rot: Vec<Quat> = Vec::with_capacity(bones.len());
    let mut w_mat: Vec<Mat4> = Vec::with_capacity(bones.len());
    for (bone, local) in bones.iter().zip(locals) {
        let (local_scale, local_rot, local_trans) = (local.scale, local.rotation, local.translation);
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

        let mut rot = rot.normalize();
        let (mut scale, mut trans) = (scale, trans);
        let given = change(bone, &mut scale, &mut rot, &mut trans);
        let mat = given.unwrap_or_else(|| Mat4::from_scale_rotation_translation(scale, rot, trans));
        w_scale.push(scale);
        w_rot.push(rot);
        w_mat.push(mat);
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
        naga::front::wgsl::parse_str(&scene_wgsl()).map_err(|e| anyhow!("WGSL parse: {e}"))?;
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

/// [`GpuVertex`] as `scene.wgsl` `vs_main` takes it.
fn vertex_layout() -> ([vk::VertexInputBindingDescription; 1], [vk::VertexInputAttributeDescription; 10]) {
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
        // Vertex colour and layer blend weights, RGBA8 each.
        vk::VertexInputAttributeDescription::default()
            .location(5)
            .binding(0)
            .format(vk::Format::R8G8B8A8_UNORM)
            .offset(56),
        vk::VertexInputAttributeDescription::default()
            .location(6)
            .binding(0)
            .format(vk::Format::R8G8B8A8_UNORM)
            .offset(60),
        // The second texture-coordinate set.
        vk::VertexInputAttributeDescription::default()
            .location(7)
            .binding(0)
            .format(vk::Format::R32G32_SFLOAT)
            .offset(64),
        // Tangent and bitangent.
        vk::VertexInputAttributeDescription::default()
            .location(8)
            .binding(0)
            .format(vk::Format::R32G32B32_SFLOAT)
            .offset(72),
        vk::VertexInputAttributeDescription::default()
            .location(9)
            .binding(0)
            .format(vk::Format::R32G32B32_SFLOAT)
            .offset(84),
    ];
    (binding, attrs)
}

/// How a blend group goes over what is drawn.
fn blend_state(blend: Blend) -> vk::PipelineColorBlendAttachmentState {
    match blend {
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
        // The client's blend 6, DEST_COLOR/SRC_COLOR = 2 × src × dst (blend 5,
        // DEST_COLOR/ZERO, comes through it with its colour halved).
        Blend::Modulate => vk::PipelineColorBlendAttachmentState::default()
            .color_write_mask(vk::ColorComponentFlags::RGBA)
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::DST_COLOR)
            .dst_color_blend_factor(vk::BlendFactor::SRC_COLOR)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ZERO)
            .dst_alpha_blend_factor(vk::BlendFactor::ONE)
            .alpha_blend_op(vk::BlendOp::ADD),
    }
}

#[allow(clippy::too_many_arguments)]
fn build_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    vs: vk::ShaderModule,
    (fs, fs_name): (vk::ShaderModule, &std::ffi::CStr),
    color_format: vk::Format,
    depth_format: vk::Format,
    depth_test: bool,
    depth_write: bool,
    // Added to the depth, in the depth format's units; below 0 is nearer.
    depth_bias: f32,
    blend: vk::PipelineColorBlendAttachmentState,
) -> Result<vk::Pipeline> {
    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vs)
            .name(c"vs_main"),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(fs)
            .name(fs_name),
    ];

    let (binding, attrs) = vertex_layout();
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
        .depth_bias_enable(depth_bias != 0.0)
        .depth_bias_constant_factor(depth_bias)
        .line_width(1.0);

    let multisample = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);

    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(depth_test)
        .depth_write_enable(depth_write)
        .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL);

    let blend_attachment = [blend];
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
    let buffer = host_buffer(device, allocator, data.len(), usage, name)?;
    let slice = buffer.allocation.as_ref().and_then(|a| a.mapped_slice()).expect("host-visible");
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), slice.as_ptr() as *mut u8, data.len()) };
    Ok(buffer)
}

/// Create a device-local buffer holding `data`, for vertices or indices the CPU never touches again: copied in
/// by this frame's upload batch (`upload`), which the renderer submits before the frame that draws it. Host-visible
/// memory would have the GPU read every vertex across the bus, every frame.
pub(crate) fn device_buffer(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    command_pool: vk::CommandPool,
    data: &[u8],
    usage: vk::BufferUsageFlags,
    name: &str,
) -> Result<GpuBuffer> {
    let size = data.len().max(4) as vk::DeviceSize;
    let buffer = unsafe {
        device.create_buffer(
            &vk::BufferCreateInfo::default()
                .size(size)
                .usage(usage | vk::BufferUsageFlags::TRANSFER_DST)
                .sharing_mode(vk::SharingMode::EXCLUSIVE),
            None,
        )?
    };
    let requirements = unsafe { device.get_buffer_memory_requirements(buffer) };
    let allocation = gpu_memory::allocate(allocator, &AllocationCreateDesc {
        name,
        requirements,
        location: MemoryLocation::GpuOnly,
        linear: true,
        allocation_scheme: gpu_allocator::vulkan::AllocationScheme::GpuAllocatorManaged,
    });
    let allocation = match allocation {
        Ok(a) => a,
        Err(e) => {
            unsafe { device.destroy_buffer(buffer, None) };
            return Err(e);
        }
    };
    let bound = unsafe { device.bind_buffer_memory(buffer, allocation.memory(), allocation.offset()) };
    let recorded = bound.map_err(anyhow::Error::from).and_then(|()| {
        upload::record(device, allocator, command_pool, &[data], |cb, staging| unsafe {
            let region = vk::BufferCopy { src_offset: 0, dst_offset: 0, size: data.len() as vk::DeviceSize };
            if region.size > 0 {
                device.cmd_copy_buffer(cb, staging, buffer, &[region]);
            }
            let barrier = vk::BufferMemoryBarrier::default()
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::VERTEX_ATTRIBUTE_READ | vk::AccessFlags::INDEX_READ)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .buffer(buffer)
                .offset(0)
                .size(vk::WHOLE_SIZE);
            device.cmd_pipeline_barrier(
                cb,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::VERTEX_INPUT,
                vk::DependencyFlags::empty(),
                &[],
                &[barrier],
                &[],
            );
        })
    });
    if let Err(e) = recorded {
        unsafe { device.destroy_buffer(buffer, None) };
        let _ = allocator.lock().unwrap().free(allocation);
        return Err(e);
    }
    Ok(GpuBuffer { buffer, allocation: Some(allocation) })
}

/// Create a host-visible, mapped buffer of `len` bytes (at least 4).
pub(crate) fn host_buffer(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    len: usize,
    usage: vk::BufferUsageFlags,
    name: &str,
) -> Result<GpuBuffer> {
    let size = len.max(4) as vk::DeviceSize;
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
    let allocation = gpu_memory::allocate(allocator, &AllocationCreateDesc {
        name,
        requirements,
        location: MemoryLocation::CpuToGpu,
        linear: true,
        allocation_scheme: gpu_allocator::vulkan::AllocationScheme::GpuAllocatorManaged,
    })
    .inspect_err(|_| unsafe { device.destroy_buffer(buffer, None) })?;
    unsafe {
        device.bind_buffer_memory(buffer, allocation.memory(), allocation.offset())?;
    }
    if allocation.mapped_slice().is_none() {
        unsafe { device.destroy_buffer(buffer, None) };
        let _ = allocator.lock().unwrap().free(allocation);
        return Err(anyhow!("{name}: allocation not host-visible"));
    }
    Ok(GpuBuffer {
        buffer,
        allocation: Some(allocation),
    })
}

/// A descriptor pool holding up to `count` sets of any of the scene's layouts
/// (texture = sampled image + sampler, skin = dynamic storage buffer,
/// material = eight sampled images + a dynamic uniform buffer, lighting =
/// a dynamic and a plain storage buffer, two sampled images and six samplers).
fn create_descriptor_pool(device: &ash::Device, count: u32) -> Result<vk::DescriptorPool> {
    let sizes = [
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLED_IMAGE)
            .descriptor_count(count * MATERIAL_VIEWS as u32),
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
            .descriptor_count(count),
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::SAMPLER)
            .descriptor_count(count * (2 + TEXTURE_SAMPLERS as u32)),
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::STORAGE_BUFFER)
            .descriptor_count(count + 1),
        vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::STORAGE_BUFFER_DYNAMIC)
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

/// How many samplers the scene's textures are read through.
const TEXTURE_SAMPLERS: usize = 4;

/// What each does outside 0..1 along U and V. The shader folds a mirrored coordinate and fades to the border itself
/// (`scene.wgsl` `layer_texture`).
const TEXTURE_ADDRESSES: [[vk::SamplerAddressMode; 2]; TEXTURE_SAMPLERS] = {
    const WRAP: vk::SamplerAddressMode = vk::SamplerAddressMode::REPEAT;
    const CLAMP: vk::SamplerAddressMode = vk::SamplerAddressMode::CLAMP_TO_EDGE;
    [[WRAP, WRAP], [CLAMP, CLAMP], [WRAP, CLAMP], [CLAMP, WRAP]]
};

/// The scene's texture samplers, by [`TEXTURE_ADDRESSES`].
fn create_texture_samplers(
    device: &ash::Device,
    settings: SamplerSettings,
    max_anisotropy: Option<f32>,
) -> Result<[vk::Sampler; TEXTURE_SAMPLERS]> {
    let mut samplers = [vk::Sampler::null(); TEXTURE_SAMPLERS];
    for i in 0..TEXTURE_SAMPLERS {
        match create_texture_sampler(device, settings, max_anisotropy, TEXTURE_ADDRESSES[i]) {
            Ok(s) => samplers[i] = s,
            Err(e) => {
                for &s in &samplers[..i] {
                    unsafe { device.destroy_sampler(s, None) };
                }
                return Err(e);
            }
        }
    }
    Ok(samplers)
}

/// A texture sampler for the texture filter settings ([`crate::graphics`]). **PROVISIONAL**: bilinear
/// reads the nearest mip level, trilinear blends two, anisotropic adds the device's largest anisotropy (at most 16)
/// where the device has it; the client's own filters are not traced.
fn create_texture_sampler(
    device: &ash::Device,
    settings: SamplerSettings,
    max_anisotropy: Option<f32>,
    [u, v]: [vk::SamplerAddressMode; 2],
) -> Result<vk::Sampler> {
    let mip = match settings.filter {
        TextureFilter::Bilinear => vk::SamplerMipmapMode::NEAREST,
        TextureFilter::Trilinear | TextureFilter::Anisotropic => vk::SamplerMipmapMode::LINEAR,
    };
    let anisotropy = match (settings.filter, max_anisotropy) {
        (TextureFilter::Anisotropic, Some(max)) => Some(max.min(16.0)),
        _ => None,
    };
    let info = vk::SamplerCreateInfo::default()
        .mag_filter(vk::Filter::LINEAR)
        .min_filter(vk::Filter::LINEAR)
        .mipmap_mode(mip)
        .address_mode_u(u)
        .address_mode_v(v)
        .address_mode_w(vk::SamplerAddressMode::REPEAT)
        .mip_lod_bias(settings.lod_bias)
        .anisotropy_enable(anisotropy.is_some())
        .max_anisotropy(anisotropy.unwrap_or(1.0))
        .max_lod(vk::LOD_CLAMP_NONE);
    Ok(unsafe { device.create_sampler(&info, None)? })
}

/// Point set 3's texture samplers (from binding 4) at `samplers`. The set must not be in use by a frame in flight.
fn write_texture_samplers(device: &ash::Device, set: vk::DescriptorSet, samplers: [vk::Sampler; TEXTURE_SAMPLERS]) {
    let infos = samplers.map(|s| [vk::DescriptorImageInfo::default().sampler(s)]);
    let writes: [vk::WriteDescriptorSet; TEXTURE_SAMPLERS] = std::array::from_fn(|i| {
        vk::WriteDescriptorSet::default()
            .dst_set(set)
            .dst_binding(4 + i as u32)
            .descriptor_type(vk::DescriptorType::SAMPLER)
            .image_info(&infos[i])
    });
    unsafe { device.update_descriptor_sets(&writes, &[]) };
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

/// Allocate a set-2 (layered material) descriptor set: `views` at bindings 0..7
/// and the [`MaterialUniform`] at `offset` in `buffer` at binding 8.
fn allocate_material_set(
    device: &ash::Device,
    pool: vk::DescriptorPool,
    layout: vk::DescriptorSetLayout,
    buffer: vk::Buffer,
    offset: vk::DeviceSize,
    views: [vk::ImageView; MATERIAL_VIEWS],
) -> Result<vk::DescriptorSet> {
    let layouts = [layout];
    let set = unsafe {
        device.allocate_descriptor_sets(
            &vk::DescriptorSetAllocateInfo::default()
                .descriptor_pool(pool)
                .set_layouts(&layouts),
        )?[0]
    };
    let image_infos: Vec<[vk::DescriptorImageInfo; 1]> = views
        .iter()
        .map(|&v| {
            [vk::DescriptorImageInfo::default()
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
                .image_view(v)]
        })
        .collect();
    let buffer_info = [vk::DescriptorBufferInfo::default()
        .buffer(buffer)
        .offset(offset)
        .range(std::mem::size_of::<MaterialUniform>() as vk::DeviceSize)];
    let mut writes: Vec<vk::WriteDescriptorSet> = image_infos
        .iter()
        .enumerate()
        .map(|(b, info)| {
            vk::WriteDescriptorSet::default()
                .dst_set(set)
                .dst_binding(material_binding(b))
                .descriptor_type(vk::DescriptorType::SAMPLED_IMAGE)
                .image_info(info)
        })
        .collect();
    writes.push(
        vk::WriteDescriptorSet::default()
            .dst_set(set)
            .dst_binding(8)
            .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC)
            .buffer_info(&buffer_info),
    );
    unsafe { device.update_descriptor_sets(&writes, &[]) };
    Ok(set)
}

/// Upload skinning matrices to a storage buffer, one copy per frame in
/// flight, and make a set-1 descriptor set pointing at the first; returns
/// the bytes between copies. An empty matrix list is treated as a single
/// identity.
fn make_skin_set(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    pool: vk::DescriptorPool,
    layout: vk::DescriptorSetLayout,
    matrices: &[Mat4],
) -> Result<(GpuBuffer, vk::DescriptorSet, u32)> {
    let identity = [Mat4::IDENTITY];
    let matrices = if matrices.is_empty() { &identity[..] } else { matrices };
    let mut data: Vec<f32> = Vec::with_capacity(matrices.len() * 16);
    for m in matrices {
        data.extend_from_slice(&m.to_cols_array());
    }
    let (copies, stride) = per_frame_copies(bytemuck_cast(&data));
    let mut buffer = upload_buffer(device, allocator, &copies, vk::BufferUsageFlags::STORAGE_BUFFER, "mesh.skin")?;

    let layouts = [layout];
    let info = vk::DescriptorSetAllocateInfo::default().descriptor_pool(pool).set_layouts(&layouts);
    let set = match unsafe { device.allocate_descriptor_sets(&info) } {
        Ok(sets) => sets[0],
        Err(e) => {
            free_buffer(device, allocator, &mut buffer);
            return Err(e.into());
        }
    };
    let buffer_info = [vk::DescriptorBufferInfo::default()
        .buffer(buffer.buffer)
        .offset(0)
        .range((data.len() * 4) as vk::DeviceSize)];
    let writes = [vk::WriteDescriptorSet::default()
        .dst_set(set)
        .dst_binding(0)
        .descriptor_type(vk::DescriptorType::STORAGE_BUFFER_DYNAMIC)
        .buffer_info(&buffer_info)];
    unsafe { device.update_descriptor_sets(&writes, &[]) };
    Ok((buffer, set, stride))
}

/// Overwrite frame `slot`'s copy of a skin buffer's matrices (the buffer is
/// host-mapped `CpuToGpu`, its copies `stride` bytes apart). Only writes as
/// many matrices as a copy was sized for.
fn write_skin_buffer(buffer: &mut GpuBuffer, slot: usize, stride: u32, matrices: &[Mat4]) {
    let Some(alloc) = buffer.allocation.as_mut() else { return };
    let Some(dst) = alloc.mapped_slice_mut() else { return };
    let mut data: Vec<f32> = Vec::with_capacity(matrices.len() * 16);
    for m in matrices {
        data.extend_from_slice(&m.to_cols_array());
    }
    let bytes = bytemuck_cast(&data);
    let start = slot * stride as usize;
    let end = if stride == 0 { dst.len() } else { (start + stride as usize).min(dst.len()) };
    let Some(dst) = dst.get_mut(start..end) else { return };
    let n = bytes.len().min(dst.len());
    dst[..n].copy_from_slice(&bytes[..n]);
}

/// Alignment of the per-frame copies in a buffer bound with a dynamic
/// offset: the largest `minUniformBufferOffsetAlignment` /
/// `minStorageBufferOffsetAlignment` Vulkan allows.
const FRAME_COPY_ALIGN: usize = 256;

/// `data` repeated once per frame in flight, each copy starting on a
/// [`FRAME_COPY_ALIGN`] boundary; returns the bytes and the stride.
fn per_frame_copies(data: &[u8]) -> (Vec<u8>, u32) {
    let stride = data.len().next_multiple_of(FRAME_COPY_ALIGN);
    let mut out = vec![0u8; stride * FRAMES_IN_FLIGHT];
    for copy in out.chunks_exact_mut(stride) {
        copy[..data.len()].copy_from_slice(data);
    }
    (out, stride as u32)
}

/// Things made once per texture key ([`world::texture_key`]), shared from then on and let go of with their last user.
///
/// The builder's thread makes them too (`scene/builder.rs`). What it made is `unsent` until the main thread has the
/// upload batch that fills it: until then it is there for that thread alone, and the main one makes its own.
struct PathCache<T> {
    by_path: HashMap<String, (T, usize)>,
    unsent: HashSet<String>,
}

impl<T> PathCache<T> {
    fn new() -> PathCache<T> {
        PathCache { by_path: HashMap::new(), unsent: HashSet::new() }
    }

    /// What `key` was made into, for one more user when `uses`; `None` when it was not, or is not for this thread yet
    /// (`apart`: asked on the builder's).
    fn held(&mut self, key: &str, uses: bool, apart: bool) -> Option<&T> {
        if !apart && self.unsent.contains(key) {
            return None;
        }
        let (made, users) = self.by_path.get_mut(key)?;
        *users += usize::from(uses);
        Some(made)
    }

    /// Keep `made` as what `key` was made into, for one user when `uses`. `Err(made)` when something is kept for it
    /// already: the other thread made it meanwhile.
    fn put(&mut self, key: &str, made: T, uses: bool, apart: bool) -> Result<&T, T> {
        match self.by_path.entry(key.to_string()) {
            Entry::Occupied(_) => Err(made),
            Entry::Vacant(e) => {
                if apart {
                    self.unsent.insert(key.to_string());
                }
                Ok(&e.insert((made, usize::from(uses))).0)
            }
        }
    }

    /// The keys of what the builder's thread made that the main one does not have the uploads of yet.
    fn unsent(&self) -> Vec<String> {
        self.unsent.iter().cloned().collect()
    }

    /// The main thread has the uploads of `keys`.
    fn sent(&mut self, keys: &[String]) {
        keys.iter().for_each(|key| _ = self.unsent.remove(key));
    }

    /// One user of `key` less: what it was made into, when that was the last.
    fn release(&mut self, key: &str) -> Option<T> {
        let (_, users) = self.by_path.get_mut(key)?;
        *users = users.saturating_sub(1);
        if *users > 0 {
            return None;
        }
        self.unsent.remove(key);
        self.by_path.remove(key).map(|(made, _)| made)
    }
}

/// Uploaded textures the models of a world share. Many props paint from the same few kits, so a copy
/// per model runs a 12 GiB card out of memory (docs/WORLD_LOADING.md).
type TextureCache = PathCache<GpuImage>;

/// Where [`build_mesh`] gets its decoded textures: the archives themselves
/// (decoding on the calling thread), or a cache a background thread filled
/// ([`world::DecodedTextures`] for the world's streamed props).
pub(crate) trait TextureSource {
    /// The texture at a model's path (`Art\...\Foo.tex`, either slash, or
    /// already qualified), as the GPU is to have it.
    fn texture(&self, path: &str) -> Result<std::borrow::Cow<'_, Levels>>;
}

impl TextureSource for FileSystem {
    fn texture(&self, path: &str) -> Result<std::borrow::Cow<'_, Levels>> {
        let bytes = self.read(&qualify_path(path))?;
        Ok(std::borrow::Cow::Owned(textures::of_world(&bytes)?))
    }
}

/// Decode a `.tex` (from `fs`) and upload it.
fn load_texture_image(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    queue: vk::Queue,
    command_pool: vk::CommandPool,
    fs: Option<&dyn TextureSource>,
    model_path: &str,
) -> Result<GpuImage> {
    let fs = fs.ok_or_else(|| anyhow!("no mounted data"))?;
    let tex = fs.texture(model_path)?;
    log::debug!("scene texture upload {}x{} {:?} {model_path}", tex.width, tex.height, tex.texels);
    GpuImage::upload(device, allocator, queue, command_pool, &tex, model_path)
}

/// The flat normal map (stored RGBA 0, 128, 255, 128: normal x in A, y in G,
/// masks R = 0 and B = 1) the client puts in an empty
/// layer's normal/mask slot.
const BLANK_NORMAL: &str = "Art\\Dev\\BLANK_Normal.tex";

/// Dev/placeholder textures (solid BLANK fills under `Art/Dev`) are not real art.
fn is_placeholder_texture(path: &str) -> bool {
    let p = path.to_ascii_lowercase().replace('\\', "/");
    p.contains("/dev/") || p.contains("blank_")
}

/// Whether a costume model's texture is drawn as it is and not from an atlas of the wearer: it is in no substitution slot
/// and is real art (the glass of `AMR_Raid_Medic_002_Head`, the whole of `Mannequin_000`).
fn is_own_texture(texture: &openstar_vfs::m3::TextureRef) -> bool {
    texture.slot.is_none() && !texture.path.is_empty() && !is_placeholder_texture(&texture.path)
}

/// Turn an archive-relative asset path (`Art\...\Foo.tex`, backslashes, no
/// prefix) into a VFS-qualified path (`ClientData://Art/.../Foo.tex`).
pub(crate) fn qualify_path(path: &str) -> String {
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
        GpuImage::upload_levels(device, allocator, queue, command_pool, width, height, format, &[rgba], name)
    }

    /// Upload a texture with its mips.
    fn upload(
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        queue: vk::Queue,
        command_pool: vk::CommandPool,
        texture: &Levels,
        name: &str,
    ) -> Result<GpuImage> {
        let texture = textures::for_device(texture);
        let levels: Vec<&[u8]> = texture.levels.iter().map(Vec::as_slice).collect();
        let (width, height, format) = (texture.width, texture.height, textures::format(texture.texels));
        GpuImage::upload_levels(device, allocator, queue, command_pool, width, height, format, &levels, name)
    }

    /// An image in `format` with a mip chain: `levels[i]` is mip `i`,
    /// `max(1, width >> i)` × `max(1, height >> i)` texels.
    #[allow(clippy::too_many_arguments)]
    fn upload_levels(
        device: &ash::Device,
        allocator: &Arc<Mutex<Allocator>>,
        _queue: vk::Queue,
        command_pool: vk::CommandPool,
        width: u32,
        height: u32,
        format: vk::Format,
        levels: &[&[u8]],
        name: &str,
    ) -> Result<GpuImage> {
        let level_count = levels.len().max(1) as u32;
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
                    .mip_levels(level_count)
                    .array_layers(1)
                    .samples(vk::SampleCountFlags::TYPE_1)
                    .tiling(vk::ImageTiling::OPTIMAL)
                    .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED)
                    .initial_layout(vk::ImageLayout::UNDEFINED),
                None,
            )?
        };
        let requirements = unsafe { device.get_image_memory_requirements(image) };
        let allocation = gpu_memory::allocate_image(allocator, &AllocationCreateDesc {
            name,
            requirements,
            location: MemoryLocation::GpuOnly,
            linear: false,
            allocation_scheme: gpu_memory::image_scheme(image, requirements.size),
        })
        .inspect_err(|_| unsafe { device.destroy_image(image, None) })?;
        unsafe { device.bind_image_memory(image, allocation.memory(), allocation.offset())? };

        // Recorded into this frame's upload batch, which the renderer submits before the frame (`upload`).
        let recorded = upload::record(device, allocator, command_pool, levels, |cb, staging_buffer| unsafe {
            let range = vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count,
                base_array_layer: 0,
                layer_count: 1,
            };
            texture_barrier(
                device, cb, image, range,
                vk::ImageLayout::UNDEFINED, vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                vk::AccessFlags::empty(), vk::AccessFlags::TRANSFER_WRITE,
                vk::PipelineStageFlags::TOP_OF_PIPE, vk::PipelineStageFlags::TRANSFER,
            );

            let mut offset = 0u64;
            let regions: Vec<vk::BufferImageCopy> = levels
                .iter()
                .enumerate()
                .map(|(i, level)| {
                    let region = vk::BufferImageCopy::default()
                        .buffer_offset(offset)
                        .image_subresource(vk::ImageSubresourceLayers {
                            aspect_mask: vk::ImageAspectFlags::COLOR,
                            mip_level: i as u32,
                            base_array_layer: 0,
                            layer_count: 1,
                        })
                        .image_extent(vk::Extent3D {
                            width: (extent.width >> i).max(1),
                            height: (extent.height >> i).max(1),
                            depth: 1,
                        });
                    offset += level.len() as u64;
                    region
                })
                .collect();
            device.cmd_copy_buffer_to_image(
                cb, staging_buffer, image, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &regions,
            );

            texture_barrier(
                device, cb, image, range,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL, vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
                vk::AccessFlags::TRANSFER_WRITE, vk::AccessFlags::SHADER_READ,
                vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::FRAGMENT_SHADER,
            );
        });
        if let Err(e) = recorded {
            unsafe { device.destroy_image(image, None) };
            gpu_memory::free_image(allocator, allocation);
            return Err(e);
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
                        level_count,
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

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_vfs::m3::Animation;

    #[test]
    fn a_costumes_texture_of_no_slot_is_its_own() {
        let texture = |slot, path: &str| openstar_vfs::m3::TextureRef {
            slot, path: path.to_string(), address: Default::default(), density: 1.0,
        };
        // The glass of `AMR_Raid_Medic_002_Head`, and the armour beside it, which the atlas paints.
        assert!(is_own_texture(&texture(None, "Art\\Item\\Armor\\Raid\\Raid_Medic_002_Holo_color.tex")));
        assert!(!is_own_texture(&texture(Some(ARMOR_COLOUR_SLOT), "Art\\Item\\Armor\\Raid\\Raid_Medic_002_color.tex")));
        // Fills of the art tools and no map at all stay with the atlas.
        assert!(!is_own_texture(&texture(None, "Art\\Dev\\BLANK_Grey.tex")));
        assert!(!is_own_texture(&texture(None, "")));
    }

    #[test]
    fn a_figures_layers_read_the_atlas_of_their_slot() {
        use ash::vk::Handle;
        let view = vk::ImageView::from_raw;
        let maps = |colour, normal| AtlasMaps { set: vk::DescriptorSet::null(), colour: view(colour), normal: view(normal) };
        let texture = |slot, path: &str| openstar_vfs::m3::TextureRef {
            slot, path: path.to_string(), address: Default::default(), density: 1.0,
        };
        let atlas = CharacterAtlas { skin: Some(maps(1, 2)), armor: Some(maps(5, 6)), board: None, banner: Some(maps(9, 10)) };
        // `AMR_Raid_Spellslinger_002_Head`: its first layer has no maps, the second the armour's.
        let (colour, normal) = (texture(Some(ARMOR_COLOUR_SLOT), "a_color.tex"), texture(Some(ARMOR_NORMAL_SLOT), "a_normal.tex"));
        assert_eq!(LayerMap::of(Some(&atlas), None), LayerMap::Blank);
        assert_eq!(LayerMap::of(Some(&atlas), Some(&colour)), LayerMap::Atlas(view(5)));
        assert_eq!(LayerMap::of(Some(&atlas), Some(&normal)), LayerMap::Atlas(view(6)));
        // Its own where it is in no slot (the glass of `AMR_Raid_Medic_002_Head`), or the wearer has no such atlas.
        assert_eq!(LayerMap::of(Some(&atlas), Some(&texture(None, "glass.tex"))), LayerMap::File("glass.tex"));
        assert_eq!(LayerMap::of(Some(&atlas), Some(&texture(Some(BOARD_COLOUR_SLOT), "b.tex"))), LayerMap::File("b.tex"));
        assert_eq!(LayerMap::of(Some(&atlas), Some(&texture(Some(BANNER_COLOUR_SLOT), "b.tex"))), LayerMap::Atlas(view(9)));
        assert_eq!(LayerMap::of(None, Some(&colour)), LayerMap::File("a_color.tex"));
        assert_eq!(LayerMap::of(Some(&atlas), Some(&texture(None, ""))), LayerMap::Blank);
    }

    #[test]
    fn a_frames_parts_draw_everything_once() {
        let splits: [&[Part]; 2] =
            [&[Part::Ground, Part::Units, Part::Rest], &[Part::Ground, Part::Units, Part::Clutter, Part::Blended]];
        for parts in splits {
            assert_eq!(parts.iter().filter(|p| p.has_clutter()).count(), 1, "{parts:?}");
            for (opaque, ground) in [(true, true), (true, false), (false, true), (false, false)] {
                assert_eq!(parts.iter().filter(|p| p.has(opaque, ground)).count(), 1, "{parts:?} {opaque} {ground}");
            }
        }
    }

    #[test]
    fn a_land_layer_says_how_it_lies() {
        let mut m = MaterialUniform::LEGACY;
        let level = crate::world::LayerSurface { meters_per_tile: 8.0, height: [3.0, 1.0], ..Default::default() };
        m.set_land_layer(0, &level, true);
        m.set_land_layer(2, &crate::world::LayerSurface { projection: 2, glow: [0.1, 0.2, 0.3, 0.4], ..level }, false);
        // Two bits a layer in the client's shader key, `Projection` + 1; a slot no layer is put in stays 0, which covers nothing.
        assert_eq!(m.combine, [1.0, 0.0, 3.0 + 4.0, 0.0]);
        assert_eq!((m.uv_scale[0], m.height_scale[0], m.height_offset[0]), (0.125, 3.0, 1.0));
        assert_eq!((m.glow_colour[0], m.glow_colour[2]), ([0.0; 4], [0.1, 0.2, 0.3, 0.4]));
    }

    #[test]
    fn draws_that_follow_one_another_alike_become_one() {
        use vk::Handle;
        let (a, b) = (vk::DescriptorSet::from_raw(1), vk::DescriptorSet::from_raw(2));
        let part = |first_index: u32, material_set| DrawCall {
            first_index, index_count: 6, vertex_offset: 0, descriptor_set: a, params: [0.0; 4], glow: [0.0; 2],
            uv_scale: 1.0, two_sided: false, material_set, layered: true, submesh: 0,
            decal: false, skin: None,
        };
        // Two with one material, a third with another, a fourth of the first's again, and one after a gap that a
        // hidden part left.
        let mut draws = vec![part(0, a), part(6, a), part(12, b), part(18, a), part(30, a)];
        merge_draws(&mut draws);
        let ranges: Vec<(u32, u32)> = draws.iter().map(|d| (d.first_index, d.index_count)).collect();
        assert_eq!(ranges, [(0, 12), (12, 6), (18, 6), (30, 6)]);
    }

    #[test]
    fn terrain_cells_in_view_side_by_side_are_one_draw() {
        use vk::Handle;
        let (a, b) = (vk::DescriptorSet::from_raw(1), vk::DescriptorSet::from_raw(2));
        let cell = |i: u32, material_set| DrawCall {
            first_index: i * 6, index_count: 6, vertex_offset: 0, descriptor_set: a, params: [0.0; 4], glow: [0.0; 2],
            uv_scale: 1.0, two_sided: false, material_set, layered: false, submesh: 0,
            decal: false, skin: None,
        };
        let cells = [cell(0, a), cell(1, a), cell(2, b), cell(3, b), cell(4, b), cell(5, b)];
        let runs = |seen: &dyn Fn(usize) -> bool| cells_in_view(&cells, seen).collect::<Vec<_>>();
        assert_eq!(runs(&|_| true), [(0, 12, a), (12, 24, b)]);
        assert_eq!(runs(&|i| i != 0 && i != 3), [(6, 6, a), (12, 6, b), (24, 12, b)]);
        assert!(runs(&|_| false).is_empty());
    }

    #[test]
    fn path_cache_makes_each_texture_once() {
        let mut cache = PathCache::new();
        let key = world::texture_key(r"Art\Kit.tex");
        assert!(cache.held(&key, true, false).is_none());
        assert_eq!(cache.put(&key, 1, true, false).copied(), Ok(1));
        for same in [r"Art\Kit.tex", "art/kit.tex", "ClientData://Art/Kit.tex"] {
            assert_eq!(cache.held(&world::texture_key(same), false, false), Some(&1));
        }
        // Made on the other thread meanwhile, the one kept stays.
        assert_eq!(cache.put(&key, 2, true, false).copied(), Err(2));
        assert_eq!(cache.put("art/other.tex", 2, true, false).copied(), Ok(2));
    }

    #[test]
    fn what_the_builder_made_waits_for_its_upload() {
        let mut cache = PathCache::new();
        assert_eq!(cache.put("kit", 1, true, true).copied(), Ok(1));
        // The builder's next mesh draws with it; the main thread's would before it is filled.
        assert_eq!(cache.held("kit", true, true), Some(&1));
        assert!(cache.held("kit", true, false).is_none());
        let unsent = cache.unsent();
        assert_eq!(unsent, ["kit"]);
        cache.sent(&unsent);
        assert_eq!(cache.held("kit", true, false), Some(&1));
        assert!(cache.unsent().is_empty());
        // One that goes unsent is not waited for.
        assert_eq!(cache.put("lost", 2, true, true).copied(), Ok(2));
        assert_eq!((cache.release("lost"), cache.unsent().len()), (Some(2), 0));
    }

    #[test]
    fn a_shared_texture_goes_with_its_last_user() {
        let mut cache = PathCache::new();
        assert_eq!(cache.put("kit", 1, true, false).copied(), Ok(1));
        assert_eq!(cache.held("kit", true, false), Some(&1));
        // A user that draws with it twice counts once.
        cache.held("kit", false, false).unwrap();
        assert_eq!((cache.release("kit"), cache.release("kit"), cache.release("kit")), (None, Some(1), None));
        // Asked for again, it is made again.
        assert!(cache.held("kit", true, false).is_none());
        assert_eq!(cache.put("kit", 2, true, false).copied(), Ok(2));
    }

    const IDLE: u16 = 150;
    const RUN: u16 = 152;
    const TRANSITION: u16 = 626;
    const SIT: u16 = 625;
    /// Every test sequence's own blend time.
    const BLEND: f32 = 200.0;

    /// One root bone whose x translation is 0 through the idle (0..1000 ms),
    /// 10 through the run (1000..2000), 20 through the transition
    /// (3000..3500) and 30 through the sit (4000..5000).
    #[test]
    fn an_item_models_point_builds_on_its_bone_and_the_body_under_it() {
        use crate::particles::StateValue;
        use openstar_vfs::m3::RenderState;
        // The item's root record, then a record under it with a constant blue rim at full strength, exponent 0.25.
        let blue = vec![(0, [255, 101, 0, 255])];
        let rim = RenderState { parent: 0, colour_98: blue, value_b0: 0.25, ..Default::default() };
        let records: std::sync::Arc<[RenderState]> = vec![RenderState { parent: 2, ..Default::default() }, rim].into();
        let points = HoldPoints { sheathed: 7, drawn: 3 };
        let held = HeldState { records, index: 1, points, play: None };
        let body = StateValue { opacity: 0.5, ..StateValue::DEFAULT };
        let s = held.state(body, 0.0, None).expect("a record");
        assert_eq!(s.opacity, 0.5);
        assert_eq!((s.rim, s.rim_power), (glam::Vec4::new(0.0, 101.0 / 255.0, 1.0, 1.0), 0.25));
        assert!(HeldState { index: 2, ..held }.state(body, 0.0, None).is_none());
    }

    #[test]
    fn an_item_model_plays_its_stand_from_when_it_is_taken_and_replays_it() {
        let seq = |sequence_id, start_ms, end_ms| Animation { sequence_id, start_ms, end_ms, ..Default::default() };
        let play = ItemPlay::new(&[seq(5, 0, 100), seq(150, 1000, 1500)], 2000.0).expect("a sequence");
        let time = |now_ms| play.time(now_ms, play.since_ms);
        assert_eq!((time(1000.0), time(2200.0), time(2700.0)), (1000, 1200, 1200));
        // A unit that took the same items later plays them from then.
        assert_eq!(play.time(2700.0, 2600.0), 1100);
        // Without 150, the first sequence.
        assert_eq!(ItemPlay::new(&[seq(5, 300, 400)], 0.0).map(|p| p.time(150.0, 0.0)), Some(350));
        assert_eq!(ItemPlay::new(&[], 0.0), None);
    }

    #[test]
    fn what_lies_on_units_alone_is_no_sheet_and_a_glow_for_them_has_a_material() {
        use openstar_vfs::m3::{Material, Skin, Submesh};
        let submesh = |start_index, material| Submesh {
            start_index, index_count: 3, start_vertex: 0, vertex_count: 3, material: Some(material), group_id: -1,
            anatomy_id: 0, geoset_id: 0xFFFF, flags: 0, queries: 0, uv_animations: [0xFFFF; 4], field_18: 0,
            layer_uv_sets: [3; 4], skin: None, over_part: false, part_rank: 0,
        };
        // The flags of Stealth's sheets, and of most decals.
        let material = |flags| Material { type_id: Material::DECAL, flags, ..Default::default() };
        let mut model = Model {
            indices: vec![0; 6],
            submeshes: vec![submesh(0, 0), submesh(3, 1)],
            materials: vec![material(0x1e00), material(0x1ca0)],
            ..Default::default()
        };
        let counts = |m: &Model| effect_mesh(m).submeshes.iter().map(|s| s.index_count).collect::<Vec<_>>();
        assert_eq!(counts(&model), [0, 3]);
        // A glow of the whole model adds the point it is made with, whose material no other submesh has.
        model.skins = vec![Skin { kind: Skin::GLOW, scope: 0, mask: Some(0), ..Default::default() }];
        let made = effect_mesh(&model);
        assert_eq!((counts(&model), made.submeshes[2].material), (vec![0, 3, 3], Some(2)));
        assert_eq!(made.indices[made.submeshes[2].start_index as usize..].len(), 3);
        // One of a group stays the model's own.
        model.skins[0].scope = Skin::OF_GROUP;
        assert_eq!(counts(&model), [0, 3]);
        model.submeshes.remove(0);
        assert!(matches!(effect_mesh(&model), std::borrow::Cow::Borrowed(_)));
    }

    #[test]
    fn a_submesh_fades_below_full_opacity() {
        let at = |opacity| crate::particles::EffectSubmesh {
            glow: None,
            tint: [1.0, 1.0, 1.0, opacity], add: [0.0; 3], rim: [0.0; 4], rim_power: 2.0, uv: None,
        };
        assert!(!fades(&at(1.0)) && !fades(&at(254.0 / 255.0)));
        assert!(fades(&at(253.0 / 255.0)));
        // The shader reads it beside the rim's exponent.
        assert_eq!(effect_state_block(&at(0.5)).z_axis, Vec4::new(2.0, 1.0, 0.0, 0.0));
        assert_eq!(effect_state_block(&at(1.0)).z_axis, Vec4::new(2.0, 0.0, 0.0, 0.0));
        // And whether texture rows follow, row by row.
        let rows: [[f32; 4]; 8] = std::array::from_fn(|i| [i as f32; 4]);
        let moving = crate::particles::EffectSubmesh { uv: Some(rows), ..at(1.0) };
        assert_eq!(effect_state_block(&moving).z_axis, Vec4::new(2.0, 0.0, 1.0, 0.0));
        // Its glow colours come after those.
        let glowing = crate::particles::EffectSubmesh { glow: Some([[1.0; 4]; 4]), ..moving };
        assert_eq!(effect_state_block(&glowing).z_axis.w, 3.0);
        assert_eq!(effect_state_block(&crate::particles::EffectSubmesh { uv: None, ..glowing }).z_axis.w, 1.0);
        let blocks = uv_blocks(&rows);
        assert!((0..8).all(|row| blocks[row / 4].col(row % 4) == Vec4::splat(row as f32)));
    }

    #[test]
    fn a_swipe_is_uncovered_as_its_texture_grows() {
        // As `WTspike_Combo1_Stage1_OGE.m3` has it: along U from a twentieth of the arc to all of it, then gone.
        let swipe = openstar_vfs::m3::TextureAnimation {
            scale: vec![(200, [0.05, 1.0, 1.0]), (300, [0.7, 1.0, 1.0]), (367, [1.0; 3]), (500, [0.0, 1.0, 1.0])],
            ..Default::default()
        };
        let u = |t: f32, x: f32| {
            let [row, _] = texture_rows(&swipe, &[(t, 1.0)]);
            row[0] * x + row[3]
        };
        // The texture's end, U 1, is at this much of the arc; what is past it holds the texture's edge.
        let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-4, "{a} is not {b}");
        near(u(0.0, 0.05), 1.0);
        near(u(200.0, 0.05), 1.0);
        near(u(300.0, 0.7), 1.0);
        near(u(400.0, 0.8), 0.8 / (1.0 - 33.0 / 133.0));
        assert!(u(200.0, 1.0) > 19.0);
        // Shrunk to nothing it is gone: all of it holds the texture's corner.
        assert_eq!(texture_rows(&swipe, &[(500.0, 1.0)]), [[0.0; 4]; 2]);
        // Two sequences are mixed before the texture is turned back.
        near(texture_rows(&swipe, &[(200.0, 1.0), (300.0, 0.5)])[0][0], 1.0 / 0.375);
    }

    #[test]
    fn a_layers_textures_are_read_outside_as_their_records_say() {
        use openstar_vfs::m3::{Material, MaterialLayer, TextureAddress::*, TextureRef};
        let textures = [[Clamp, Clamp], [Wrap, Border], [Mirror, Wrap]]
            .map(|address| TextureRef { slot: None, path: String::new(), address, density: 1.0 });
        let layer = |texture_a, texture_b| MaterialLayer { texture_a, texture_b, ..Default::default() };
        let layers = vec![layer(Some(0), Some(1)), layer(Some(2), None)];
        let material = Material { layers, ..Default::default() };
        let address = MaterialUniform::LEGACY.with_addresses(&material, &textures).address;
        assert_eq!(address, [[0.0, 6.0, ADDRESS_WRAP, ADDRESS_WRAP], [13.0, ADDRESS_WRAP, ADDRESS_WRAP, ADDRESS_WRAP]]);
        assert!(std::mem::size_of::<MaterialUniform>() <= MATERIAL_UNIFORM_STRIDE);
    }

    #[test]
    fn the_scene_shader_is_valid() {
        let module = naga::front::wgsl::parse_str(&scene_wgsl()).unwrap();
        let all = naga::valid::ValidationFlags::all();
        naga::valid::Validator::new(all, naga::valid::Capabilities::all()).validate(&module).unwrap();
        // The header before the items is as long as the shader's.
        let mut layouter = naga::proc::Layouter::default();
        layouter.update(module.to_ctx()).unwrap();
        let size = |name: &str| {
            let (handle, _) = module.types.iter().find(|(_, t)| t.name.as_deref() == Some(name)).unwrap();
            layouter[handle].size as usize
        };
        assert_eq!(size("Fog"), std::mem::size_of::<fog::FogBlock>());
        assert_eq!(size("Clouds"), skies::CLOUD_VEC4 * 16);
        assert_eq!(size("ModelLight"), std::mem::size_of::<LightBlock>());
        assert_eq!(size("RoomSky"), ROOM_SKY_VEC4 * 16);
        assert_eq!(size("Item"), ITEM_FLOATS * 4);
        assert_eq!(size("Lighting"), LIGHTING_HEADER_VEC4 * 16 + size("Item"));
    }

    #[test]
    fn a_skins_block_is_the_clients_constants() {
        let skin = crate::particles::SkinValue {
            kind: 1, value: 0.35, threshold: 1.0 / 255.0, gated: true, row: 1, channels: [0.0, 1.0, 0.0, 0.0],
            scale: [-1.0, 1.0], colour: [1.0, 0.5, 0.25, 1.0],
        };
        let block = skin_block(&skin);
        assert_eq!(block.x_axis, Vec4::new(0.7, 1.0 / 255.0, 1.0, 1.0));
        assert_eq!(block.y_axis, Vec4::Y);
        assert_eq!(block.z_axis, Vec4::new(-1.0, 1.0, 1.0, 0.0));
        assert_eq!(block.w_axis, Vec4::new(1.0, 0.5, 0.25, 1.0));
        // Set 2's images leave binding 8 to the constants.
        assert_eq!((0..MATERIAL_VIEWS).map(material_binding).collect::<Vec<_>>(), [0, 1, 2, 3, 4, 5, 6, 7, 9, 10]);
    }

    pub(super) fn animator() -> Animator {
        let bone = Bone {
            id: 0,
            name_hash: 0,
            parent: None,
            flags: 0,
            render_state: 0,
            scale: Vec::new(),
            scale_divisor: Vec::new(),
            translation: [(0, 0.0), (999, 0.0), (1000, 10.0), (2000, 10.0), (3000, 20.0), (3500, 20.0), (4000, 30.0), (5000, 30.0)]
                .map(|(t, x)| (t, [x, 0.0, 0.0]))
                .to_vec(),
            rotation: Vec::new(),
            bind: Mat4::IDENTITY.to_cols_array(),
            inverse_bind: Mat4::IDENTITY.to_cols_array(),
            bind_position: [0.0; 3],
        };
        let seq = |sequence_id, flags, start_ms, end_ms| Animation {
            sequence_id, flags, blend_ms: BLEND as u16, start_ms, end_ms, ..Default::default()
        };
        let sequences = vec![
            seq(IDLE, 1, 0, 999),
            seq(RUN, 1, 1000, 2000),
            seq(TRANSITION, 0, 3000, 3500),
            seq(SIT, 1, 4000, 5000),
        ];
        Animator {
            bones: vec![bone].into(),
            rest_inverse: vec![Mat4::IDENTITY],
            bind: vec![Mat4::IDENTITY],
            layers: vec![Layer { clip: Clip::new(&sequences[0], 0.0, true), since: 0.0, blend_ms: 0.0 }],
            sequences,
            hour: 0,
            has_hours: false,
            queued: None,
            legs_class: None,
            going: 0.0,
            poses: Default::default(),
            body_type: None,
            pose_layers: Default::default(),
            shuffles: None,
            extent: [1.0, 1.5],
            focus: Arc::default(),
            events: Vec::new(),
            sounds: Arc::default(),
            priorities: HashMap::new(),
            actions: actions::Actions::default(),
            full_matrices: false,
            points: HashMap::new(),
            billboards: HashMap::new(),
            held: HashMap::new(),
            held_states: HashMap::new(),
            objects: HashMap::new(),
            spawn: None,
            render_states: Vec::new().into(),
            point_states: HashMap::new(),
        }
    }

    #[test]
    fn an_item_slot_point_comes_from_the_item_model_held_on_that_side() {
        let mut a = animator();
        a.points.insert(31, (0, Mat4::from_translation(Vec3::new(0.0, 1.0, 0.0))));
        let along = |x| Some((0, Mat4::from_translation(Vec3::new(x, 0.0, 0.0))));
        a.held.insert((20, 0, 31), Hold { side: 0, sheathed: along(2.0), drawn: along(3.0) });
        let skin = [Mat4::IDENTITY];
        let at = |item| a.point(&skin, 31, item, [true; 2]).map(|m| m.w_axis.truncate());
        assert_eq!(at((0, 0)), Some(Vec3::new(0.0, 1.0, 0.0)));
        assert_eq!(at((20, 0)), Some(Vec3::new(2.0, 0.0, 0.0)));
        // No left-hand item: no point, rather than the body's.
        assert_eq!(at((20, 1)), None);
        // Drawn, it follows the hand.
        let drawn = |sheathed| a.point(&skin, 31, (20, 0), sheathed).map(|m| m.w_axis.x);
        assert_eq!([drawn([true, false]), drawn([false, true])], [Some(3.0), Some(2.0)]);
    }

    #[test]
    fn a_held_model_hangs_where_its_side_is() {
        // The body has the hands and one point on the back.
        let find = |id| [2, 3, 36].iter().position(|&p| p == id).map(|bone| (bone, Mat4::IDENTITY));
        let at = |hold: &Hold, sheathed| hold.at(sheathed).map(|a| a.0);
        let right = Hold::of(0, HoldPoints { sheathed: 36, drawn: 3 }, find).unwrap();
        assert_eq!([at(&right, [false, true]), at(&right, [true, false])], [Some(2), Some(1)]);
        // The left one is not shown on the back.
        let left = Hold::of(1, HoldPoints { sheathed: 0, drawn: 2 }, find).unwrap();
        assert_eq!([at(&left, [true, false]), at(&left, [false, true])], [None, Some(0)]);
        // A body with neither point holds nothing.
        assert!(Hold::of(0, HoldPoints { sheathed: 0, drawn: 204 }, find).is_none());
    }

    #[test]
    fn an_attachment_point_is_its_bones_skinning_matrix() {
        // As the Human male's right claw: the point's bone ends up mirrored, and its inverse bind −I turns it back.
        let mut bones = vec![animator().bones[0].clone(), animator().bones[0].clone()];
        for b in &mut bones {
            b.translation = Vec::new();
        }
        bones[0].scale = vec![(0, [-1.0; 3])];
        (bones[1].parent, bones[1].inverse_bind) = (Some(0), Mat4::from_scale(Vec3::NEG_ONE).to_cols_array());
        let at = |bones: &[Bone], bone| attachment_anchor(bones, bone).map(|(b, offset)| rest_skin(bones)[b] * offset);
        assert_eq!(at(&bones, 1), Some(Mat4::IDENTITY));
        // As a creature's name point: the inverse bind alone places it.
        bones[0].scale = Vec::new();
        let up = Mat4::from_translation(Vec3::new(0.0, 2.5, 0.0));
        bones[1].inverse_bind = up.to_cols_array();
        assert_eq!(at(&bones, 1), Some(up));
        // Without one it goes by the bone it hangs from.
        bones[1].inverse_bind = [0.0; 16];
        assert_eq!(at(&bones, 1), Some(Mat4::IDENTITY));
    }

    #[test]
    fn a_point_on_a_billboard_bone_stays_toward_the_camera() {
        // A skinned bone at the origin, a billboard two metres up, and the point half a metre along its z.
        let mut bones = vec![animator().bones[0].clone(), animator().bones[0].clone(), animator().bones[0].clone()];
        for (b, at) in bones.iter_mut().zip([[0.0; 3], [0.0, 2.0, 0.0], [0.0, 0.0, 0.5]]) {
            (b.parent, b.flags, b.translation) = (None, 0, vec![(0, at)]);
        }
        bones[0].inverse_bind = Mat4::IDENTITY.to_cols_array();
        (bones[1].inverse_bind, bones[1].parent, bones[1].flags) = ([0.0; 16], Some(0), 0x80);
        (bones[2].inverse_bind, bones[2].parent) = ([0.0; 16], Some(1));
        let b = Billboard::of(&bones, 2).expect("a billboard");
        assert!(Billboard::of(&bones, 1).is_none());
        // The same with the billboard skinned too, as in the game's models.
        bones[1].inverse_bind = Mat4::IDENTITY.to_cols_array();
        let skinned = Billboard::of(&bones, 2).expect("a billboard");
        let skin = [Mat4::IDENTITY, Mat4::from_translation(Vec3::new(0.0, 2.0, 0.0))];
        let world = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0)) * Mat4::from_rotation_y(1.0);
        for (eye, at) in [(Vec3::new(10.0, 2.0, 9.0), [10.0, 2.0, 0.5]), (Vec3::new(0.0, 2.0, 0.0), [9.5, 2.0, 0.0])] {
            for b in [&b, &skinned] {
                let point = b.point(&skin, world, eye, Vec3::Y).unwrap();
                assert!((point - Vec3::from_array(at)).length() < 1e-4, "{point}");
            }
        }
    }

    #[test]
    fn an_effect_models_facing_bones_turn_with_their_children() {
        let close = |a: Vec3, b: Vec3| assert!((a - b).length() < 1e-4, "{a} is not {b}");
        // A bone a metre up and its child a metre along its z.
        let mut bones = vec![animator().bones[0].clone(), animator().bones[0].clone()];
        for (b, at) in bones.iter_mut().zip([[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]) {
            (b.parent, b.flags, b.translation) = (None, 0, vec![(0, at)]);
            b.inverse_bind = Mat4::IDENTITY.to_cols_array();
        }
        bones[1].parent = Some(0);
        let view = View { eye: Vec3::new(5.0, 1.0, 0.0), up: Vec3::Y };
        let child = |bones: &[Bone], world: Mat4, view| {
            let pose = standing_transforms(bones, &local_pose(bones, None), world, view, &[]);
            (world * pose[1]).w_axis.truncate()
        };
        // Its z to the camera, whichever way the model stands and at its size; as posed without a camera.
        bones[0].flags = 0x80;
        close(child(&bones, Mat4::IDENTITY, Some(view)), Vec3::new(1.0, 1.0, 0.0));
        close(child(&bones, Mat4::from_rotation_y(2.0), Some(view)), Vec3::new(1.0, 1.0, 0.0));
        close(child(&bones, Mat4::from_scale(Vec3::splat(2.0)), Some(View { eye: Vec3::new(5.0, 2.0, 0.0), up: Vec3::Y })),
            Vec3::new(2.0, 2.0, 0.0));
        close(child(&bones, Mat4::IDENTITY, None), Vec3::new(0.0, 1.0, 1.0));
        // Upright, keeping its heading, with no camera.
        bones[0].flags = 0x200;
        close(child(&bones, Mat4::from_rotation_x(0.5), None), Vec3::new(0.0, 0.5f32.cos(), 1.0 + 0.5f32.sin()));
        // About its own y: the camera's height does not tilt it.
        bones[0].flags = 0x4;
        close(child(&bones, Mat4::IDENTITY, Some(View { eye: Vec3::new(5.0, 9.0, 0.0), up: Vec3::Y })), Vec3::new(1.0, 1.0, 0.0));
        // About its own x: it only tilts.
        bones[0].flags = 0x2;
        close(child(&bones, Mat4::IDENTITY, Some(View { eye: Vec3::new(5.0, 6.0, 5.0), up: Vec3::Y })),
            Vec3::new(0.0, 1.0 + 0.5f32.sqrt(), 0.5f32.sqrt()));
    }

    fn x_at(animator: &mut Animator, now_ms: f32) -> f32 {
        animator.advance(now_ms);
        animator.pose(now_ms)[0].w_axis.x
    }

    #[test]
    fn a_stand_follows_the_time_of_day_at_the_end_of_its_round() {
        // The idle (0) is for the day, and another record of it (30) for the night.
        let mut lamp = animator();
        lamp.sequences[0].hours = (9000, 77400);
        lamp.sequences[3] = openstar_vfs::m3::Animation { sequence_id: IDLE, hours: (77400, 9000), ..lamp.sequences[3] };
        lamp.has_hours = true;
        lamp.follow_hour(43200, 100.0, true);
        assert_eq!(x_at(&mut lamp, 100.0), 0.0);
        // The night comes in its third round, which it plays to the end at 2997.
        for now in [2500.0, 2990.0] {
            lamp.follow_hour(77400, now, false);
            assert_eq!(x_at(&mut lamp, now), 0.0);
        }
        assert!((x_at(&mut lamp, 2997.0 + BLEND / 2.0) - 15.0).abs() < 1e-3);
        assert_eq!(x_at(&mut lamp, 2997.0 + BLEND), 30.0);
        // It goes round there, and one first seen by night is in that record at once.
        lamp.follow_hour(80000, 9000.0, false);
        assert_eq!((x_at(&mut lamp, 9000.0), lamp.current().loops), (30.0, true));
        let mut seen = animator();
        (seen.sequences, seen.has_hours) = (lamp.sequences.clone(), true);
        seen.follow_hour(0, 0.0, true);
        assert_eq!(x_at(&mut seen, 0.0), 30.0);
        // An hour no record is for leaves them all.
        assert_eq!(seen.records(IDLE).count(), 1);
        seen.sequences[0].hours = (9000, 10000);
        seen.sequences[3].hours = (10000, 11000);
        assert_eq!(seen.records(IDLE).count(), 2);
    }

    #[test]
    fn blends_local_transforms() {
        let a = LocalTransform { scale: Vec3::ONE, rotation: Quat::IDENTITY, translation: Vec3::ZERO };
        let b = LocalTransform {
            scale: Vec3::splat(3.0),
            rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            translation: Vec3::new(4.0, 0.0, 0.0),
        };
        let mid = blend_pose(&[a], &[b], 0.5)[0];
        assert!((mid.scale - Vec3::splat(2.0)).length() < 1e-5);
        assert!((mid.translation - Vec3::new(2.0, 0.0, 0.0)).length() < 1e-5);
        assert!(mid.rotation.angle_between(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)) < 1e-4);
        let end = blend_pose(&[a], &[b], 1.0)[0];
        assert!(end.rotation.angle_between(b.rotation) < 1e-4);
    }

    #[test]
    fn stacked_layers_blend_each_newer_one_in_by_its_weight() {
        let bones = animator().bones;
        let x = |layers: &[(f32, f32)]| blended_world_transforms(&bones, layers.iter().copied())[0].w_axis.x;
        // The idle (0) under the run (10) a quarter in, then the sit (30) half in over both.
        assert!((x(&[(500.0, 1.0), (1500.0, 0.25)]) - 2.5).abs() < 1e-4);
        assert!((x(&[(500.0, 1.0), (1500.0, 0.25), (4500.0, 0.5)]) - 16.25).abs() < 1e-4);
        // The oldest's weight is not read, and a layer fully in hides the ones under it.
        assert_eq!(x(&[(1500.0, 0.0)]), 10.0);
        assert_eq!(x(&[(500.0, 1.0), (4500.0, 1.0)]), 30.0);
        // No layers: the rest pose.
        assert_eq!(x(&[]), 0.0);
    }

    #[test]
    fn crossfades_between_sequences() {
        let mut anim = animator();
        assert_eq!(x_at(&mut anim, 100.0), 0.0);
        assert_eq!(anim.play(&[RUN], 100.0, &HashMap::new(), None, None), Some(RUN));
        // Halfway through the run's blend the pose is halfway between the two.
        assert!((x_at(&mut anim, 100.0 + BLEND / 2.0) - 5.0).abs() < 1e-3);
        assert_eq!(x_at(&mut anim, 100.0 + BLEND), 10.0);
        assert_eq!(anim.layers.len(), 1);
        // Asking again for what already plays changes nothing.
        anim.play(&[RUN], 500.0, &HashMap::new(), None, None);
        assert_eq!(anim.layers.len(), 1);
    }

    #[test]
    fn a_callers_blend_overrides_the_sequences() {
        let mut anim = animator();
        anim.play(&[RUN], 0.0, &HashMap::new(), None, Some(400.0));
        assert!((x_at(&mut anim, 100.0) - 2.5).abs() < 1e-3);
        // No blend at all: straight to the run.
        let mut anim = animator();
        anim.play(&[RUN], 0.0, &HashMap::new(), None, Some(0.0));
        assert_eq!(x_at(&mut anim, 0.0), 10.0);
    }

    #[test]
    fn stacks_a_change_made_mid_blend() {
        let mut anim = animator();
        anim.play(&[RUN], 0.0, &HashMap::new(), None, None);
        anim.play(&[SIT], 100.0, &HashMap::new(), None, None);
        assert_eq!(anim.layers.len(), 3);
        // Run at 0.75 over the idle (7.5), the sit at 0.25 over that.
        assert!((x_at(&mut anim, 150.0) - 13.125).abs() < 1e-3);
        // Once the run is fully in, the idle under it goes.
        x_at(&mut anim, 200.0);
        assert_eq!(anim.layers.iter().map(|l| l.clip.id).collect::<Vec<_>>(), [RUN, SIT]);
        assert_eq!(x_at(&mut anim, 300.0), 30.0);
        assert_eq!(anim.layers.len(), 1);
    }

    #[test]
    fn keeps_at_most_four_layers() {
        let mut anim = animator();
        for (i, id) in [RUN, SIT, RUN, SIT, RUN].into_iter().enumerate() {
            anim.play(&[id], i as f32 * 10.0, &HashMap::new(), None, None);
        }
        assert_eq!(anim.layers.len(), MAX_LAYERS);
        assert_eq!(anim.current().id, RUN);
    }

    #[test]
    fn plays_the_transition_once_then_the_target() {
        let mut anim = animator();
        let transitions = HashMap::from([((IDLE, SIT), TRANSITION)]);
        assert_eq!(anim.play(&[SIT], 0.0, &transitions, None, None), Some(SIT));
        assert_eq!(anim.current().id, TRANSITION);
        assert_eq!(anim.queued, Some((SIT, None)));
        // Asked again mid-transition: still on the way.
        anim.play(&[SIT], 100.0, &transitions, None, None);
        assert_eq!(anim.current().id, TRANSITION);
        assert_eq!(x_at(&mut anim, 400.0), 20.0);
        // The transition (500 ms) has played through: on to the target,
        // fading from the transition's last frame.
        assert!((x_at(&mut anim, 500.0 + BLEND / 2.0) - 25.0).abs() < 1e-3);
        assert_eq!(anim.current().id, SIT);
        assert_eq!(anim.queued, None);
        assert_eq!(x_at(&mut anim, 900.0), 30.0);
    }

    #[test]
    fn a_lead_in_plays_once_unless_the_model_lacks_it() {
        let mut anim = animator();
        anim.play(&[RUN], 0.0, &HashMap::new(), Some(TRANSITION), None);
        assert_eq!(anim.current().id, TRANSITION);
        assert_eq!(anim.queued, Some((RUN, None)));
        x_at(&mut anim, 600.0);
        assert_eq!(anim.current().id, RUN);
        // It holds the bones as the legs' target does, whatever its own id is (a weapon's own landing).
        let mut anim = animator();
        anim.legs_class = Some(2);
        anim.play(&[RUN], 0.0, &HashMap::new(), Some(TRANSITION), None);
        assert_eq!((anim.current().id, anim.current().class), (TRANSITION, Some(2)));
        // A lead-in the model does not carry: straight to the target.
        let mut anim = animator();
        anim.play(&[RUN], 0.0, &HashMap::new(), Some(9999), None);
        assert_eq!(anim.current().id, RUN);
    }

    /// A costume window's sequence begins where and goes as fast as its script says.
    #[test]
    fn a_sequence_begins_at_a_frame_and_plays_at_a_speed() {
        let mut anim = animator();
        anim.play(&[RUN], 0.0, &HashMap::new(), None, Some(0.0));
        let length = anim.current().duration_ms;
        let mut within = |from, speed, after: f32| {
            anim.begin_at(from, speed, 100.0);
            anim.current().within(100.0 + after)
        };
        assert_eq!([within(250.0, 1.0, 0.0), within(250.0, 1.0, 100.0), within(250.0, 0.5, 100.0)], [250.0, 350.0, 300.0]);
        // Backwards, and then from the end when it is to begin at 0; past the end is the end; at 0 it stays.
        assert_eq!([within(250.0, -1.0, 100.0), within(0.0, -1.0, 100.0)], [150.0, length - 100.0]);
        assert_eq!(within(250.0, 0.0, 5000.0), 250.0);
    }

    /// The figure with a run made for 8 m/s that has a foot down at its start and halfway, and a sprint like it.
    fn runner() -> Animator {
        use openstar_vfs::m3::ModelEvent;
        let mut anim = animator();
        anim.legs_class = Some(2);
        anim.sequences.push(openstar_vfs::m3::Animation { sequence_id: SPRINT, start_ms: 6000, end_ms: 6800, ..anim.sequences[1] });
        for a in anim.sequences.iter_mut().filter(|a| [RUN, SPRINT].contains(&a.sequence_id)) {
            a.ground_speed = 8.0;
        }
        anim.events = [(1000, 29), (1500, 30), (6000, 29), (6400, 30)].map(|(time_ms, event)| ModelEvent { time_ms, event }).to_vec();
        anim
    }

    const SPRINT: u16 = 282;

    /// The scene times of the steps, in frames of `dt` ms, of a figure that goes as fast as `going` says.
    fn steps(anim: &mut Animator, times: std::ops::Range<f32>, dt: f32, going: impl Fn(f32) -> f32) -> Vec<f32> {
        let (mut heard, mut now) = (Vec::new(), times.start);
        while now < times.end {
            anim.going = going(now);
            anim.advance_hearing(now, now + dt, |_| heard.push(now + dt));
            now += dt;
        }
        heard
    }

    #[test]
    fn the_legs_keep_step_with_the_ground() {
        for (speed, step) in [(8.0, 500.0), (12.0, 333.3), (4.0, 1000.0), (40.0, 250.0), (-8.0, 500.0)] {
            let mut anim = runner();
            anim.play(&[RUN], 0.0, &HashMap::new(), None, None);
            let heard = steps(&mut anim, 0.0..6000.0, 10.0, |_| speed);
            let gaps: Vec<f32> = heard.windows(2).map(|w| w[1] - w[0]).collect();
            assert!(gaps.iter().all(|g| (g - step).abs() <= 11.0), "{speed} m/s: {gaps:?}");
        }
        // One that stands on the spot holds its feet, and what is not the legs' plays as it is.
        let mut anim = runner();
        anim.play(&[RUN], 0.0, &HashMap::new(), None, None);
        assert_eq!(steps(&mut anim, 0.0..3000.0, 10.0, |_| 0.0).len(), 0);
        let mut anim = runner();
        anim.legs_class = None;
        anim.play(&[RUN], 0.0, &HashMap::new(), None, None);
        assert_eq!(steps(&mut anim, 0.0..3000.0, 10.0, |_| 0.0).len(), 6);
    }

    #[test]
    fn no_step_is_lost_or_doubled_as_the_speed_changes() {
        let mut anim = runner();
        anim.play(&[RUN], 0.0, &HashMap::new(), None, None);
        // Gaining speed from 0 to 12 m/s and losing it again, 7 ms a frame: the feet are where the way says.
        let going = |now: f32| 12.0 * (now / 5000.0 * std::f32::consts::PI).sin().max(0.0);
        let heard = steps(&mut anim, 0.0..5000.0, 7.0, going);
        // 12 · 2/π m/s over 5 s is 38.2 m, of 4 m a step, and the one at the start.
        assert_eq!(heard.len(), 10, "{heard:?}");
    }

    #[test]
    fn a_sprint_goes_on_from_the_runs_feet() {
        let mut anim = runner();
        anim.play(&[RUN], 0.0, &HashMap::new(), None, None);
        steps(&mut anim, 0.0..300.0, 10.0, |_| 8.0);
        anim.play(&[SPRINT], 300.0, &HashMap::new(), None, None);
        assert!((anim.current().track_time(300.0) - 6240.0).abs() < 1.0);
        // Out of a stand it starts at its first frame.
        let mut anim = runner();
        steps(&mut anim, 0.0..300.0, 10.0, |_| 0.0);
        anim.play(&[SPRINT], 300.0, &HashMap::new(), None, None);
        assert_eq!(anim.current().track_time(300.0), 6000.0);
    }

    #[test]
    fn a_from_of_zero_matches_any_sequence() {
        let mut anim = animator();
        anim.play(&[SIT], 0.0, &HashMap::from([((0, SIT), TRANSITION)]), None, None);
        assert_eq!(anim.current().id, TRANSITION);
        // No row for the move, or a transition the model lacks: a plain fade.
        let mut anim = animator();
        anim.play(&[SIT], 0.0, &HashMap::from([((RUN, SIT), TRANSITION), ((0, SIT), 9999)]), None, None);
        assert_eq!(anim.current().id, SIT);
    }
}

// The scene is read from two threads at once: the one that records its draws and the one that runs the scripts.
const _: fn() = || {
    fn shared<T: Sync + Send>() {}
    shared::<Scene>();
};
