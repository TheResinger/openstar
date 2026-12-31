//! Loader for WildStar's **M3** model format (`.m3`).
//!
//! An M3 file is a fixed `0x630`-byte header of *slot descriptors* followed by
//! packed record tables. Each slot descriptor is a `u32` count at the slot
//! offset and an `i64` byte offset at `slot + 8`, measured from a *nested* base
//! (usually the end of the header, or the end of a record table for data that
//! records point at). This loader extracts the pieces a renderer needs — the
//! vertex/index geometry, the submeshes, and the material-to-texture links —
//! and skips the skeleton, animation, particle and lighting tables.
//!
//! The on-disk magic is the four bytes `LDOM` (`0x4D4F444C` read little-endian)
//! and the only supported version is `100`.
//!
//! Format knowledge was reconstructed from WildStar's own files; see
//! `docs/ARCHIVE_FORMAT.md` for the container the models live in.

use std::convert::TryInto;

mod collision;
pub use collision::{CollisionMesh, CollisionNode, CollisionTree};
mod particle;
pub use particle::{Curve, Effect, Emitter, ForceField, Ribbon, ShapeParams, Track, NO_TEXTURE};

/// A decoded M3 model: one shared vertex/index buffer carved into submeshes,
/// each pointing at a material, each material pointing at textures by path.
#[derive(Debug, Clone, Default)]
pub struct Model {
    /// Interleaved, fully decoded vertices (position / normal / uv).
    pub vertices: Vec<Vertex>,
    /// Triangle indices into [`vertices`](Self::vertices), as stored in the file
    /// (counter-clockwise front faces; three per triangle).
    pub indices: Vec<u32>,
    /// Draw ranges, one per submesh.
    pub submeshes: Vec<Submesh>,
    /// Materials, referenced by [`Submesh::material`].
    pub materials: Vec<Material>,
    /// Textures, referenced by [`MaterialLayer`] texture indices.
    pub textures: Vec<TextureRef>,
    /// Axis-aligned bounding box minimum (model space), if the file carries one.
    pub aabb_min: [f32; 3],
    /// Axis-aligned bounding box maximum (model space), if the file carries one.
    pub aabb_max: [f32; 3],
    /// How high its middle is, and how deep it floats in water (header `0x388` and `0x38C`, the model's vtable `+0x4D0` and
    /// `+0x4D8`; `spec/rules/swimming.md` §1).
    pub middle: f32,
    pub draught: f32,
    /// How high above its origin the camera looks at it, near and far ([`FocusHeights`]).
    pub focus: std::sync::Arc<FocusHeights>,
    /// Skeleton bones with their animation tracks (empty for static models).
    /// Camera rigs like `Camera_Login.m3` are expressed entirely as animated
    /// bones; see [`Bone`].
    pub bones: std::sync::Arc<Vec<Bone>>,
    /// Animation sequence headers (empty for static models).
    pub animations: Vec<Animation>,
    /// The poses that can be laid over the animations (header slot `0x080`), and the bones they move.
    pub poses: std::sync::Arc<Poses>,
    /// The events on the animations' shared timeline (header slots `0x280` / `0x290`, see [`ModelEvent`]), by time.
    pub events: Vec<ModelEvent>,
    /// What the animations sound like (header slots `0x2B8` / `0x2C8`, see [`ModelSounds`]).
    pub sounds: std::sync::Arc<ModelSounds>,
    /// Cameras the model carries (header slot `0x328`): the PreGame camera rigs
    /// (`Camera_Login.m3` id 6, `CharacterCreation_MainScene.m3` id 7) and the
    /// portrait cameras every player body and creature ships. Look up by id with
    /// [`Model::camera`].
    pub cameras: Vec<Camera>,
    /// Attachment points (header slot `0x260`): where other models attach
    /// (`AttachToActor` / `FollowActor` in the PreGame Lua). Look up by id with
    /// [`Model::attachment`].
    pub attachments: Vec<Attachment>,
    /// How far the create screen's sliders may change a face's bones (header slot `0x598`, see [`BoneLimits`]).
    pub bone_limits: Vec<BoneLimits>,
    /// Geoset look-up table (header slot `0x200`, one `u32` per geoset id): low 16
    /// bits = the geoset's **key** (0 = never drawn unless a key selects it… see
    /// [`Model::geoset_key`]), bit 16 = on by default. Indexed by
    /// [`Submesh::geoset_id`]. Empty when the model has no geosets.
    pub geoset_lut: Vec<u32>,
    /// Texture-coordinate animations (header slot `0x1E0`), indexed by
    /// [`Submesh::uv_animations`].
    pub texture_animations: Vec<TextureAnimation>,
    /// Collision geometry (header slot `0x490`, see [`CollisionMesh`]). Every
    /// model has at least one record; grass and effects have empty ones.
    pub collision: Vec<CollisionMesh>,
    /// The sequences that have a collision mesh of their own while they play: a sequence id and an index into
    /// [`collision`](Self::collision). The others have the first.
    pub collision_sequences: Vec<(u16, u16)>,
    /// The collision meshes' bounds (header `0x4B0` / `0x4C0`, model space).
    pub collision_min: [f32; 3],
    pub collision_max: [f32; 3],
    /// The particle emitters and ribbons (header slot `0x2F8`, `spec/rules/particles.md`).
    pub effects: Vec<Effect>,
    /// The force fields those effects can feel (header slot `0x308`, `particles.md` §7.2).
    pub force_fields: Vec<ForceField>,
    /// The tables the emitters' mesh spawn shapes pick from (geometry record `+0x98..+0xC0`, `particles.md` §6).
    pub spawn: SpawnTables,
    /// The first `u32` of each `0xB8`-byte record of header slot `0x0F0`, which [`Submesh::field_18`] indexes. Bit 4
    /// keeps a submesh out of geoset-limited particle spawning (`FUN_14032f130`); the records are [`RenderState`]s.
    pub flags_0f0: Vec<u32>,
    /// Header slot `0x0F0`'s records in full: the animated render states the submeshes (`+0x18`) and bones (`+0x06`)
    /// take, each evaluated over its parent's (`FUN_140300fd0`, see [`RenderState`]).
    pub render_states: Vec<RenderState>,
    /// What the model does to the colours of the model it hangs on, or to its own when it hangs on none: the tracks of
    /// a [`RenderState`] in the header itself, from `0x100` on (`FUN_140300fd0`, `FUN_140305c20`,
    /// `spec/rules/spell-animation.md` §5.4). `None` for the nearly all that have none.
    pub overlay: Option<Box<RenderState>>,
    /// How strongly each global sequence ([`GLOBAL_SEQUENCES`]) plays over the others on the bones that take it
    /// ([`RenderState::global_bit`]): the header's byte tracks from `0x20` on, 24 bytes each (`FUN_1402f02e0`,
    /// `spec/rules/spell-animation.md` §5.6).
    pub global_weights: [Vec<(u32, u8)>; 4],
    /// The skins that dissolve the submeshes or draw a glow over them (header slot `0x560`, see [`Skin`]).
    pub skins: Vec<Skin>,
    /// The lights the model carries (header slot `0x318`, see [`Light`]).
    pub lights: Vec<Light>,
}

/// What a [`Light`] shines like (record `+0x00`, the client's table at `0x140b60438` being the identity over them).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightKind {
    /// All round, from its bone.
    Point,
    /// A round cone down its bone's -z.
    Cone,
    /// A cone with an angle of its own along x and along y.
    Pyramid,
    /// Parallel light in a round beam down the bone's -z.
    Cylinder,
    /// Parallel light in a rectangular beam.
    Box,
}

/// One 400-byte record of header slot `0x318`: a light on a bone, sixteen of whose values are animated
/// (`FUN_140300fd0` evaluates them on the bone's time, `FUN_1402fc240` hands them to the renderer;
/// `spec/rules/model-lights.md`). A track without keys keeps [`Light`]'s default, which is 0 where none is named.
///
/// Not read, as nothing traced uses them: `+0x04` (0 to 2) and `+0x0A` (0 or 1), and the last two tracks (`+0x160`,
/// `+0x178`), which the client evaluates and no light seen has.
#[derive(Debug, Clone, PartialEq)]
pub struct Light {
    pub kind: LightKind,
    /// `+0x02`.
    pub bone: usize,
    /// `+0x06`, `+0x08`: what masks the light near by and far off, indices into [`Model::textures`].
    pub masks: [Option<usize>; 2],
    /// `+0x10`: how far up the bone's z a cone's tip is, m.
    pub tip: Vec<(u32, f32)>,
    /// `+0x28`, `+0x40`: how far a beam slants towards the bone's x and y, radians.
    pub slant: [Vec<(u32, f32)>; 2],
    /// `+0x58`: the light that comes from no direction (packed `u32`, bytes B, G, R, A), black by default.
    pub ambient: Vec<(u32, [u8; 4])>,
    /// `+0x70`: the light that does, white by default.
    pub colour: Vec<(u32, [u8; 4])>,
    /// `+0x88`: what both are multiplied by, 1 by default.
    pub intensity: Vec<(u32, f32)>,
    /// `+0xA0` to `+0xE8`: where the edge begins and where it ends, all round (`edge[0]`, `edge[1]`), or along x and
    /// then along y ([`LightKind::Pyramid`], [`LightKind::Box`]). Half angles of a cone in radians, half widths of a
    /// beam in m.
    pub edge: [Vec<(u32, f32)>; 4],
    /// `+0x100`, `+0x118`: the distances over which it comes up from nothing, m.
    pub near: [Vec<(u32, f32)>; 2],
    /// `+0x130`, `+0x148`: the distances over which it goes down to nothing.
    pub far: [Vec<(u32, f32)>; 2],
}

/// One `0xA0`-byte record of header slot `0x560`: a masked pass over a submesh ([`Model::submesh_skins`]), which
/// `ModelPS` draws from a mask (`t12`) and a colour ramp (`t13`) with the constants `cb3` that `FUN_140328ba4` fills
/// from the record and its evaluated tracks (`spec/rules/spell-animation.md` §5.2).
///
/// Not read: `+0x02` (0 to 2), `+0x08` (0 to 5) and `+0x10` (always 1), whose meaning is open, and
/// `+0x0E`, the model light that colours a kind 3 pass.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Skin {
    /// `+0x04`, `+0x0A`: the mask and the ramp, indices into [`Model::textures`].
    pub mask: Option<usize>,
    pub ramp: Option<usize>,
    /// `+0x06`: 1 dissolves the submesh ([`Skin::DISSOLVE`]), 2 draws a glow over it ([`Skin::GLOW`]), 3 is a glow
    /// in the colour of a model light, 0 nothing.
    pub kind: u16,
    /// `+0x0C`: [`Skin::OF_GROUP`] covers the submeshes that name a skin of its group, any other all of the model's.
    pub scope: u16,
    /// `+0x12`: bit 0 needs the mask at 1/255 or more, bit 1 gates the pass by the mask's alpha.
    pub flags: u16,
    /// `+0x14`: the skins with the same group go together ([`Model::submesh_skins`]).
    pub group: u16,
    /// `+0x16`: the material blend a glow pass is drawn with.
    pub blend: u16,
    /// `+0x28`: how far along the ramp the pass is (half floats).
    pub value: Vec<(u32, f32)>,
    /// `+0x40`: the ramp's row.
    pub row: Vec<(u32, u16)>,
    /// `+0x58`: a glow's colour (packed `u32`, bytes B, G, R, A).
    pub colour: Vec<(u32, [u8; 4])>,
    /// `+0x70`: the selector (signed bytes) the mask is dotted with.
    pub channels: Vec<(u32, [i8; 4])>,
    /// `+0x88`: the scale and offset (signed bytes 0 and 1) of what the selector picks.
    pub scale: Vec<(u32, [i8; 4])>,
}

impl Skin {
    pub const DISSOLVE: u16 = 1;
    pub const GLOW: u16 = 2;
    /// [`Skin::scope`] of one that covers only the submeshes naming its group.
    pub const OF_GROUP: u16 = 3;

    /// Whether it is a glow that goes to the model its own hangs on (`FUN_140300fd0`, from `0x140304900`).
    pub fn glows_on_holder(&self) -> bool {
        self.kind == Self::GLOW && self.scope != Self::OF_GROUP && self.mask.is_some()
    }
}

/// One `0xB8`-byte record of header slot `0x0F0`: an animated render state, evaluated each frame over its parent's
/// (`FUN_140300fd0`, the loop over the model's `+0xf0` records into the instance's `+0x1f0` states, 0x60 bytes each).
/// Its tracks have the bones' layout (count, key times, values) with byte values.
#[derive(Debug, Clone, Default)]
pub struct RenderState {
    /// `+0x00`.
    pub flags: u16,
    /// `+0x02`: the record whose evaluated state this one builds on; one past the records for the instance's own.
    pub parent: u16,
    /// `+0x04`: the bone whose sequences its tracks are sampled at (`FUN_1402f53ad`).
    pub bone: u16,
    /// `+0x08`: colour (packed `u32`, bytes / 255), multiplied into the parent's.
    pub colour: Vec<(u32, [u8; 4])>,
    /// `+0x20`: colour (packed `u32`), added to the parent's.
    pub add: Vec<(u32, [u8; 4])>,
    /// `+0x38`: a scalar (byte / 255) multiplied into the parent's state `[8]`.
    pub scalar_38: Vec<(u32, u8)>,
    /// `+0x50`: a scalar combined with the parent's state `[9]` as `a + b − ab`.
    pub scalar_50: Vec<(u32, u8)>,
    /// `+0x68`: a scalar combined with the parent's state `[12]` as `a + b − ab`.
    pub scalar_68: Vec<(u32, u8)>,
    /// `+0x80`: visible (stepped byte), and-ed with the parent's.
    pub visible: Vec<(u32, u8)>,
    /// `+0x98`: a colour (packed `u32`) lerped over the parent's state `[16..20]` by its alpha.
    pub colour_98: Vec<(u32, [u8; 4])>,
    /// `+0xB0`: the larger of it and the parent's state `[20]`.
    pub value_b0: f32,
}

/// The sequences a model plays by itself over whatever else it plays: `Global_Sequence_1..4` (`ModelSequence.tbl`, the
/// ids at `0x140b63958`).
pub const GLOBAL_SEQUENCES: [u16; 4] = [7504, 7505, 7506, 7507];

impl RenderState {
    /// The bit of [`flags`](Self::flags) with which its bones take global sequence `i` ([`GLOBAL_SEQUENCES`]).
    pub const fn global_bit(i: usize) -> u16 {
        8 << i
    }

    /// Whether it has no track, and so leaves its parent's state as it is (the rim's exponent aside).
    pub fn changes_nothing(&self) -> bool {
        self.colour.is_empty() && self.add.is_empty() && self.scalar_38.is_empty() && self.scalar_50.is_empty()
            && self.visible.is_empty() && self.colour_98.is_empty()
    }
}

/// The geometry record's tables for spawning particles on the mesh (`FUN_14032da00`, `spec/rules/particles.md` §6).
/// Empty when the file carries none.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpawnTables {
    /// `+0x98`: per submesh, the vertices before it, then the total (`submeshes + 1` entries).
    pub first_vertex: Vec<u32>,
    /// `+0xA8`: the triangles' running area, the model's whole area being 1 (`f16`, `triangles + 1` entries from 0).
    pub area: Vec<f32>,
    /// `+0xB8`: per submesh, the triangles before it, then the total (`submeshes + 1` entries): where its triangles'
    /// running areas start in [`area`](Self::area).
    pub first_triangle: Vec<u32>,
}

/// One texture-coordinate animation (header slot `0x1E0`, 152-byte records).
/// Its tracks have the bones' formats and are read by the same functions in
/// the client's per-frame update (`FUN_140300fd0`, the `0x20` step): scale
/// at `+0x08` (`FUN_140306eb0`, default 1), rotation at `+0x38`
/// (`FUN_140307280`, default identity) and translation at `+0x68`
/// (`FUN_140307720`, default 0). The track after each (`+0x20`, `+0x50`,
/// `+0x80`) lays the model's poses over it and is not read. The client builds
/// `M = scale · rotation · translation` (row vectors) and gives a layer
/// `D · M⁻¹ · D` (`FUN_1401afc20` inverts; `D` maps v to 1 − v,
/// `DAT_140dc0d60`), after the layer's UV-mode matrix (`FUN_1403283c0`).
#[derive(Debug, Clone, Default)]
pub struct TextureAnimation {
    /// `+0x00`: the bone whose sequences its tracks are sampled at (`FUN_1402f53ad`).
    pub bone: u32,
    pub scale: Vec<(u32, [f32; 3])>,
    pub rotation: Vec<(u32, [f32; 4])>,
    pub translation: Vec<(u32, [f32; 3])>,
}

impl Model {
    /// The skins drawn on `submesh`, as indices into [`Model::skins`]: those of the group of the skin it names, or of
    /// group 0 when it names none. **PROVISIONAL**, from the data: a submesh names one skin although most groups are a
    /// dissolve and its glow, no submesh names a skin of group 0, and the models that are one unnamed mesh with one
    /// group 0 pair (`SwordDisolve_BLU_01.m3`) have no other use for it. `FUN_140310f70`, which queues the draws, is
    /// not read.
    pub fn submesh_skins<'a>(&'a self, submesh: &Submesh) -> impl Iterator<Item = usize> + 'a {
        let named = submesh.skin.and_then(|i| self.skins.get(i)).filter(|s| s.scope == Skin::OF_GROUP).map(|s| s.group);
        let covers = move |s: &Skin| s.mask.is_some() && (s.scope != Skin::OF_GROUP || Some(s.group) == named);
        (0..self.skins.len()).filter(move |&i| covers(&self.skins[i]))
    }

    /// Whether it has a glow for the unit it hangs on: one of its whole model ([`Skin::scope`]).
    pub fn glows_on_holder(&self) -> bool {
        self.skins.iter().any(Skin::glows_on_holder)
    }

    /// The gating key of a geoset id: `None` = ungated (always drawn: the id is out
    /// of the table, e.g. `0xFFFF`), `Some(0)` = no key, `Some(k)` = drawn only when
    /// key `k` is active. An `ItemDisplay`'s `modelMeshId00..03` are such keys.
    pub fn geoset_key(&self, geoset_id: u16) -> Option<u16> {
        self.geoset_lut.get(geoset_id as usize).map(|v| (v & 0xFFFF) as u16)
    }

    /// Whether a geoset is flagged on-by-default (LUT bit 16).
    pub fn geoset_default_on(&self, geoset_id: u16) -> bool {
        self.geoset_lut
            .get(geoset_id as usize)
            .is_some_and(|v| (v >> 16) & 1 != 0)
    }
}

/// A skeleton bone and its animation tracks. A bone's local transform at time
/// *t* composes `Scale(scale(t) / scale_divisor(t))`, `Rotate(rotation(t))` and
/// `Translate(translation(t))`; its world transform accumulates down the
/// hierarchy (honouring the per-bone inheritance flags).
#[derive(Debug, Clone)]
pub struct Bone {
    /// Global skeleton bone id (`KeyBoneId`), shared across a race/sex's models:
    /// a body and its attachment pieces (head, hair, …) name the SAME bone by
    /// this id even though their local bone *indices* differ. Used to drive an
    /// attachment with the body's animated pose (see the costume assembly).
    pub id: u16,
    /// The bone's name hash (record `0x08`; `0` for an unnamed helper). A
    /// costume piece's bone takes its pose from the body bone with the same
    /// hash: `FUN_140300fd0` reads this word and binary-searches the parent
    /// model's bones for it through the hash-sorted bone lookup (header slot
    /// `0x1A0`). Unlike [`Self::id`], every skeleton bone has one.
    pub name_hash: u32,
    /// Parent bone index, or `None` for a root (stored as `0xFFFF` on disk).
    pub parent: Option<usize>,
    /// Bone behaviour flags (billboard / inheritance; see the M3 bone flags).
    pub flags: u16,
    /// Record `+0x06`: the render state ([`Model::render_states`]) it takes. A model attached at an attachment point
    /// on this bone builds its own states over that one (`FUN_140305b60`, `spec/rules/spell-animation.md` §5.1).
    pub render_state: u16,
    /// Scale keyframes `(time_ms, [x, y, z])`, in key-time order (empty = unit).
    pub scale: Vec<(u32, [f32; 3])>,
    /// Scale-divisor keyframes `(time_ms, [x, y, z])`: the scale is divided by
    /// this per component (when non-zero), in key-time order (empty = no divide).
    pub scale_divisor: Vec<(u32, [f32; 3])>,
    /// Translation keyframes `(time_ms, [x, y, z])`, in key-time order.
    pub translation: Vec<(u32, [f32; 3])>,
    /// Rotation keyframes `(time_ms, [x, y, z, w])` (unit quaternions), in order.
    pub rotation: Vec<(u32, [f32; 4])>,
    /// Bind-pose transform (4×4, row-major as stored on disk).
    pub bind: [f32; 16],
    /// Inverse bind-pose transform: the skinning offset that takes a bind-pose
    /// vertex into this bone's local space. A posed skinning matrix is
    /// `bone_world(pose) * inverse_bind`.
    pub inverse_bind: [f32; 16],
    /// Bind-pose position of the bone's origin (model space).
    pub bind_position: [f32; 3],
}

/// An animation sequence header: which sequence, its flags, and its span in ms.
#[derive(Debug, Clone, Copy, Default)]
pub struct Animation {
    pub sequence_id: u16,
    /// Bit 0: it loops. Bits 1, 2 and 3 keep the poses of `ModelPose.tbl` type 1, 2 and 3 off the bones it holds
    /// (`FUN_1402f0c90`).
    pub flags: u16,
    /// How the model stands on sloping ground while it plays (`u16` at 0x04, the client's `groundAlignMode`,
    /// `spec/rules/launch-pads-and-model-poses.md` §3.2): 0 and 1 upright, 2 tilted along its facing, 3 square to the
    /// ground.
    pub ground_align: u16,
    /// Which part of the body the sequence moves (`u16` at 0x06, the runtime record's `+0x10` from `FUN_14030dbb0`):
    /// played as an action it picks the bone priority class (`FUN_14046c8e0`, 0 the whole body, 1 the upper body).
    pub region: u16,
    /// How often this one is picked among the model's sequences with the same id (`u16` at 0x08,
    /// `FUN_1402f6c40`).
    pub weight: u16,
    /// How long (ms) the sequence fades in over the one before it (`u16` at
    /// record offset 0x0A). The client's play function (`FUN_1402f80c0`)
    /// uses it when the caller gives no blend of its own. Movement sequences
    /// on the playable races carry 150, jump starts 0.
    pub blend_ms: u16,
    pub start_ms: u32,
    pub end_ms: u32,
    /// How fast (m/s) what plays it goes over the ground at its own rate, negative backwards (`f32` at 0x14): the client
    /// plays it as much faster as the unit goes ([`stride_rate`]). 0 for one that does not follow the ground.
    pub ground_speed: f32,
    /// The hours it is for, `u32` at 0x18 and 0x1C: from which second of the day until which, over midnight when the
    /// first is the later. Equal for one that is for the whole day, as nearly all are.
    pub hours: (u32, u32),
}

impl Animation {
    /// Whether it may be picked at second `time` of the day (`0x1402f6d10`).
    pub fn is_for(&self, time: u32) -> bool {
        let (from, until) = self.hours;
        match from.cmp(&until) {
            std::cmp::Ordering::Equal => true,
            std::cmp::Ordering::Less => (from..until).contains(&time),
            std::cmp::Ordering::Greater => time < until || time >= from,
        }
    }

    /// Whether this sequence loops (`M3Animation.LoopFlag`, bit 0).
    pub fn loops(&self) -> bool {
        self.flags & 0x1 != 0
    }

    /// Length of the sequence in milliseconds.
    pub fn duration_ms(&self) -> u32 {
        self.end_ms.saturating_sub(self.start_ms)
    }
}

/// The rate a sequence made for `ground_speed` ([`Animation::ground_speed`]) plays at under a unit that goes `speed` m/s
/// ahead of its body, `None` when it does not follow the ground (`0x1402f179f`): at most twice its own, either way.
pub fn stride_rate(ground_speed: f32, speed: f32) -> Option<f32> {
    (ground_speed != 0.0).then(|| (speed / ground_speed).clamp(-2.0, 2.0))
}

/// A pose the model carries (header slot `0x080`, 48-byte records): a short window on the timeline of the bones' pose
/// tracks ([`PoseBone`]), laid over the sequences playing (`FUN_1402f8960`, `spec/rules/spell-animation.md` §4.3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pose {
    /// `ModelPose.tbl` id.
    pub id: u16,
    /// How long (ms) it fades in (`u16` at 0x06).
    pub blend_ms: u16,
    pub start_ms: u32,
    pub end_ms: u32,
}

/// A model's poses and the bones they move.
#[derive(Debug, Clone, Default)]
pub struct Poses {
    pub list: Vec<Pose>,
    pub bones: Vec<PoseBone>,
}

impl Poses {
    /// Pose `id` (`ModelPose.tbl`), if the model carries it (the client's vtable `+0x1c0`).
    pub fn get(&self, id: u16) -> Option<&Pose> {
        self.list.iter().find(|p| p.id == id)
    }
}

/// How the poses move one bone: its second set of tracks, each beside the sequences' own (`FUN_140300fd0`). The values
/// are changes to what the sequences give the bone, in its own frame.
#[derive(Debug, Clone, Default)]
pub struct PoseBone {
    /// Index into [`Model::bones`].
    pub bone: usize,
    pub scale: Vec<(u32, [f32; 3])>,
    pub scale_divisor: Vec<(u32, [f32; 3])>,
    pub rotation: Vec<(u32, [f32; 4])>,
    pub translation: Vec<(u32, [f32; 3])>,
}

/// Something that happens at a moment of the model's animations (a footstep, a swing landing). The record is 8 bytes
/// (slot `0x280`: `u16` kind, then the `u32@4` event id) and the slot at `0x290` holds the sorted times (`u32`, the
/// animations' shared timeline) and, beside them, each time's record index (`u16`). `FUN_1402f6fd0` finds a
/// sequence's event among the records of kind 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelEvent {
    pub time_ms: u32,
    /// `ModelEvent.tbl` id (2 `Hit`).
    pub event: u32,
}

/// The sounds a model's animations play, by `SoundEvent.tbl` id, on the same timeline.
///
/// The slot at `0x2C8` lists the events used (8 bytes, the id at `+4`; `FUN_1402f4233` reads it), the one at `0x2B8` the
/// emitters (40 bytes): `u16` the bone it follows, at `+0x08` the game parameters it moves (not read) and at `+0x18` its
/// loops, 32 bytes each: `u16` the start event's and `u16` the stop event's index, then from `+0x08` a `u8` track, on
/// while it is not 0. A single sound is a record of kind 1 of [`ModelEvent`]'s slot: `u16@4` its emitter, `u16@6` its event.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelSounds {
    /// The single sounds, by time. [`ModelEvent::event`] is a `SoundEvent` id here.
    pub cues: Vec<ModelEvent>,
    pub loops: Vec<SoundLoop>,
}

/// A sound that goes on while the timeline is in a stretch that has it (`FUN_140304404`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundLoop {
    /// `SoundEvent` ids; the stop is 0 for none.
    pub start: u32,
    pub stop: u32,
    /// From when on it plays, or does not, by time.
    pub keys: Vec<(u32, bool)>,
}

impl SoundLoop {
    /// Whether it plays at a time of the timeline: as the last key up to then says, before the first as that one does.
    pub fn is_on(&self, time_ms: f32) -> bool {
        let next = self.keys.partition_point(|key| key.0 as f32 <= time_ms);
        self.keys.get(next.saturating_sub(1)).is_some_and(|key| key.1)
    }
}

/// A camera carried by a model: it sits on a bone and looks down that bone's
/// −Z with +Y up (verified on `Camera_Login.m3`).
///
/// Record layout (56 bytes; checked on 9 models, every record agreeing with the
/// id lookup at slot `0x338`): id `u16@0`, bone `u16@2`, projection `u32@4`
/// (0 perspective, else orthographic), aspect `f32@8`, a FOV track descriptor
/// `@0x10` (half-float radians), orthographic size `f32@0x28`, near
/// `f32@0x2C`, far `f32@0x30`. The client's camera evaluator
/// (`FUN_1402fc550`) builds its projection from these: `cot(fov/2)` on y, so
/// the FOV is vertical; an orthographic camera uses `2 / size` instead.
#[derive(Debug, Clone, PartialEq)]
pub struct Camera {
    /// The camera id the scripts ask for (`AttachCamera(6)` =
    /// `ModelCamera_Cinematic`, `7` = `Cinematic_01`; portraits use 1, 2, 4, 5).
    pub id: u16,
    /// Index into [`Model::bones`] of the bone that carries the camera.
    pub bone: usize,
    /// Authored aspect ratio (1.778 on the PreGame rigs, 1.0/1.333 on portraits).
    pub aspect: f32,
    /// Vertical field of view in radians, keyed by ms on the model's
    /// animation timeline (vertical per `FUN_1402fc550`).
    pub fov: Vec<(u32, f32)>,
    /// Orthographic projection (record `+0x04` non-zero) instead of perspective.
    pub orthographic: bool,
    /// Orthographic view height (`+0x28`; 0.1 on every perspective camera seen).
    pub ortho_size: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    /// The field of view (radians) at `time_ms`: linear between keys, held
    /// before the first key and after the last. `None` if the track is empty.
    pub fn fov_at(&self, time_ms: u32) -> Option<f32> {
        let (first, last) = (self.fov.first()?, self.fov.last()?);
        if time_ms <= first.0 {
            return Some(first.1);
        }
        if time_ms >= last.0 {
            return Some(last.1);
        }
        let next = self.fov.iter().position(|&(t, _)| t > time_ms)?;
        let (t0, v0) = self.fov[next - 1];
        let (t1, v1) = self.fov[next];
        let f = (time_ms - t0) as f32 / (t1 - t0) as f32;
        Some(v0 + (v1 - v0) * f)
    }
}

/// An attachment point: a bone other models attach to by id.
///
/// Records are 4 bytes, `(id u16, bone u16)`; slot `0x270` holds a `u16`
/// id → record lookup (checked to agree on 7 models). Ids are the client's
/// `ModelAttachment` enum (`PropMisc01` = 17, `FXMisc07` = 70, …).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attachment {
    pub id: u16,
    /// Index into [`Model::bones`].
    pub bone: usize,
}

/// The most and the least a bone of a face can be changed by its sliders (`spec/rules/character-customization.md` §3).
///
/// Records are 76 bytes: the bone (`u32@0`), then the lower and upper position, rotation (radians) and scale, three
/// floats each. The slot at `0x5A8` holds a `u16` bone → record lookup, which agrees with the records' own bones on
/// all 122 player faces, and those bones are the 11 with key bone ids 79 to 89 on each.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneLimits {
    /// Index into [`Model::bones`].
    pub bone: usize,
    pub position: [[f32; 3]; 2],
    pub rotation: [[f32; 3]; 2],
    pub scale: [[f32; 3]; 2],
}

/// The heights above the model's origin of the two points a camera that follows it looks at, by the time on the
/// sequences' timeline: header `0x370` (near, the model's vtable `+0x448`, `FUN_1402fc980`) and `0x350` (far, `+0x438`,
/// `FUN_1402fc900`), `f32` tracks. The words before them (`0x368`, `0x348`) name the bones they were made from. Every
/// player body has both; a model with an empty one gives none (`+0x440`, `+0x430`). `spec/rules/camera.md` §5.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FocusHeights {
    pub near: Vec<(u32, f32)>,
    pub far: Vec<(u32, f32)>,
}

impl FocusHeights {
    /// The heights at `track_ms`, near then far: between two keys the line from one to the other, past the ends the
    /// end's. **PROVISIONAL**: how the client reads between keys was not traced; the bones' tracks are read so.
    pub fn at(&self, track_ms: f32) -> [Option<f32>; 2] {
        let of = |keys: &[(u32, f32)]| {
            let next = keys.partition_point(|&(t, _)| t as f32 <= track_ms);
            match (next.checked_sub(1).map(|i| keys[i]), keys.get(next)) {
                (Some((t0, a)), Some(&(t1, b))) => Some(a + (b - a) * (track_ms - t0 as f32) / (t1 - t0).max(1) as f32),
                (Some((_, a)), None) | (None, Some(&(_, a))) => Some(a),
                (None, None) => None,
            }
        };
        [of(&self.near), of(&self.far)]
    }
}

/// A single decoded vertex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// Tangent (slot 1) and bitangent (slot 3), octahedron-packed like the
    /// normal; `[0; 3]` when absent. `ModelVS` decodes and skins them like the
    /// normal and passes them to the deferred `ModelPS`, which rebuilds the
    /// normal-mapped normal as `x·T + y·B + z·N` from the normal map's A (x)
    /// and G (y) (shader 1465; vs112 outputs o8/o9). **PROVISIONAL**: that
    /// slot 1 is T and slot 3 is B is not traced through the client's vertex
    /// repack.
    pub tangent: [f32; 3],
    pub bitangent: [f32; 3],
    pub uv0: [f32; 2],
    pub uv1: [f32; 2],
    /// Up to four bone indices (into [`Model::bones`]) this vertex is skinned to,
    /// already resolved through the bone map. `[0; 4]` on an unskinned model.
    pub bone_indices: [u16; 4],
    /// The weight for each entry of [`bone_indices`](Self::bone_indices), summing
    /// to ~1. `[1, 0, 0, 0]` on an unskinned model (rigid to bone 0).
    pub bone_weights: [f32; 4],
    /// Vertex colour (slot 6) as the shader sees it, RGBA: the file stores the
    /// bytes in B, G, R, A order (see [`read_bgra4`]). The client's vertex shader doubles the
    /// RGB (`ModelVS` scales it by `(2, 2, 2, 1)`), so 128 is neutral; the
    /// pixel shader multiplies lit colour by it and opacity by its alpha.
    /// `[128, 128, 128, 255]` when absent (**PROVISIONAL**: the engine's default
    /// stream for a missing slot is not confirmed).
    pub colour: [u8; 4],
    /// Layer blend weights (slot 7; `ModelPS` input `v5`), x, y, z, w as the
    /// shader sees them: the file stores them in z, y, x, w byte order (see
    /// [`read_bgra4`]). x/y/z weight
    /// the base layers' height blend, w scales the top layer. `[255, 0, 0, 0]` when
    /// absent: the `ModelVS` permutations for a vertex without the slot write
    /// `o5 = (1, 0, 0, 0)` (e.g. shader 0 of `ModelVS.vs_4_0.sho`), so the first
    /// layer has all the weight and a material's further layers none.
    pub blend_weights: [u8; 4],
    /// How far the wind moves it, of 255 (slot 10, one byte; 0 when absent, `FUN_140327110`): the ground clutter's
    /// grass has it (`spec/rules/clutter.md` §2).
    pub sway: u8,
}

/// A contiguous slice of the index buffer drawn with one material.
#[derive(Debug, Clone, Copy)]
pub struct Submesh {
    pub start_index: u32,
    pub index_count: u32,
    pub start_vertex: u32,
    pub vertex_count: u32,
    /// Index into [`Model::materials`], or `None` when out of range.
    pub material: Option<usize>,
    /// LOD group id (`0xFF`/-1 = always drawn). WildStar keeps several LODs in one
    /// model; the renderer draws only the lowest present group plus the always-on
    /// submeshes.
    pub group_id: i8,
    /// Which part of a figure it is (record `+0x22`): the same number in a race's body and in what is worn on it (9 and
    /// 37 the belly, 7 and 8 the shins, 15 the head), 0 for no part. What a costume piece has of a part stands in for the
    /// body's ([`Submesh::stands_in_for`]). Not a texture region: the skin and the armour are one atlas each.
    pub anatomy_id: i16,
    /// Record `+0x24`, 0 or 1: it is worn over its part, which stays (a cuff that leaves the palm bare).
    pub over_part: bool,
    /// Record `+0x26`: its rank among the submeshes of the same part. 0 on nearly every body, 5 to 30 on what is worn.
    pub part_rank: u16,
    /// Geoset id (`groupId | groupRelated << 8`, record `+0x1E`/`+0x1F`): indexes
    /// [`Model::geoset_lut`] to find the key that gates this submesh's visibility
    /// (`0xFFFF` = ungated).
    pub geoset_id: u16,
    /// Render flags (record `+0x38`): `0x02` hidden in the main pass, `0x04`
    /// hidden by the renderer, `0x08` hidden in the shadow pass.
    pub flags: u8,
    /// Record `+0x39`: which of the world's triangle queries take its triangles, as drawn. A query asks a model
    /// for 1, 2 or both (`FUN_1402fd330`); 2 is what the camera is kept out of ([`Submesh::blocks_view`]).
    pub queries: u8,
    /// Per-layer texture animation (record `+0x30`, four `u16`s): an index
    /// into [`Model::texture_animations`], or `0xFFFF` for none
    /// (`FUN_1403283c0` reads it for each of the material's layers).
    pub uv_animations: [u16; 4],
    /// Record `+0x18`: the render state it takes, an index into header slot `0x0F0`'s records
    /// ([`Model::render_states`], `spec/rules/spell-animation.md` §5.1).
    pub field_18: u16,
    /// Per-layer texture-coordinate set (record `+0x28`, four `u16`s):
    /// 1 = the first set, 2 = the second, 3 = the default (the first). See
    /// [`Submesh::layer_uses_uv1`].
    pub layer_uv_sets: [u16; 4],
    /// Record `+0x1C`: the skin it names, an index into [`Model::skins`] (`0xFFFF`: none). See
    /// [`Model::submesh_skins`].
    pub skin: Option<usize>,
}

impl Material {
    /// What its first four layers are made of ([`MaterialLayer::surface`]), 0 for those it has not.
    pub fn surfaces(&self) -> [u32; 4] {
        std::array::from_fn(|i| self.layers.get(i).map_or(0, |l| l.surface))
    }
}

impl Submesh {
    /// Whether material layer `layer` samples the vertex's second
    /// texture-coordinate set. The client's shader key (`FUN_14030e510`)
    /// sets one bit per layer where this field is `2`, and the `ModelVS`
    /// variants with that bit read the layer's UVs from TEXCOORD1 (checked
    /// against the key→shader map: key 8268, the login planet's `[1, 2, 3, 3]`
    /// submeshes, is variant 316, which reads layer 1 from TEXCOORD1; key
    /// 8324, the char-select room's `[2, 1, 3, 3]`, is variant 372, which
    /// reads layer 0 from it). In the PreGame models only submeshes whose two
    /// UV sets differ carry values other than 3.
    pub fn layer_uses_uv1(&self, layer: usize) -> bool {
        self.layer_uv_sets.get(layer) == Some(&2)
    }

    /// Whether the camera is kept out of its triangles: the camera's query (`0x4011`, `FUN_1405d0300`) asks a prop
    /// for 2 (`FUN_140379200`), and a model answers with the drawn triangles of the submeshes that have that bit
    /// (`FUN_1402fd330`).
    pub fn blocks_view(&self) -> bool {
        self.queries & 0x02 != 0
    }

    /// Whether the ray that finds what a unit steps on takes its triangles: it asks a prop for 1 (`0x8009`,
    /// `0x140472924`, `FUN_140379200`), and a model answers with the submeshes that have that bit (`0x1402ff790`).
    pub fn stepped_on(&self) -> bool {
        self.queries & 0x01 != 0
    }

    /// Whether it is drawn instead of `body`, a submesh of the body it is worn on: it is of the same part, does not lie
    /// over it, and does not rank below it.
    ///
    /// Read off the files, **PROVISIONAL** until the client's own code for it is traced (`docs/CHARACTERS.md`).
    pub fn stands_in_for(&self, body: &Submesh) -> bool {
        self.anatomy_id != 0 && self.anatomy_id == body.anatomy_id && !self.over_part && self.part_rank >= body.part_rank
    }

    /// Whether it is drawn instead of `other`, a submesh of something else worn: it is of the same part, does not lie over
    /// it, and ranks above it.
    ///
    /// Read off the files, **PROVISIONAL** as [`Submesh::stands_in_for`] is.
    pub fn outranks(&self, other: &Submesh) -> bool {
        self.stands_in_for(other) && self.part_rank > other.part_rank
    }

    /// Not drawn in the main (colour) pass (flag `0x02`).
    pub fn hidden_in_main_pass(&self) -> bool {
        self.flags & 0x02 != 0
    }
}

/// A material: an ordered list of layers. Layer 0 carries the diffuse texture.
#[derive(Debug, Clone, Default)]
pub struct Material {
    pub layers: Vec<MaterialLayer>,
    pub type_id: u32,
    pub flags: u32,
    pub blend: u32,
    /// Layer-combine mode (record `+0x10`). The client maps it through
    /// `DAT_140b64088` to the pixel-shader family that combines the layers
    /// (`FUN_14030e690`); see [`Material::combine_family`].
    pub combine: u32,
    /// The two lighting-material ids (record bytes `+0x18` and `+0x1C`): rows
    /// of the client's `Art\Dev\MaterialConstant` / `MaterialData` lighting
    /// tables. The deferred `ModelPS` writes both to the G-buffer (cb1[28].xy,
    /// from the runtime material's `+0x58`/`+0x59` in `FUN_1403283c0`) with
    /// layer 0's shader channel as the mix between them, and
    /// `LightSunSkyPS` lights each pixel by those rows.
    /// **PROVISIONAL**: that these file bytes become the runtime `+0x58`/`+0x59`
    /// is inferred from the values (the planet's 43/4, the sky domes' 1/1),
    /// not traced through the loader; the client may also remap the ids
    /// through a renderer table (`+0x8d8`), assumed to be the identity.
    pub light_ids: [u8; 2],
}

impl Material {
    /// [`Material::type_id`] of a decal: the client does not draw its submesh but what is in view within 4 units of the
    /// submesh's plane, coloured by its layers (`FUN_140310f70`, `0x14032af00`, `DecalPS`; `spec/rules/spell-animation.md`
    /// §5.6).
    pub const DECAL: u32 = 2;

    /// The `ModelPS` layer-combine family for [`Material::combine`]
    /// (`DAT_140b64088`: modes 0..11 → 0, 1, 2, 3, 4, 5, 6, 6, 7, 7, 8, 8; out of
    /// range → 0, as `FUN_14030e690` leaves it).
    pub fn combine_family(&self) -> u32 {
        const FAMILY: [u32; 12] = [0, 1, 2, 3, 4, 5, 6, 6, 7, 7, 8, 8];
        FAMILY.get(self.combine as usize).copied().unwrap_or(0)
    }

    /// Whether layer `i` takes any channel from its textures (a non-zero
    /// source). The client sets a shader-key bit per such layer
    /// (`FUN_14030e690`; layer 1 only in families above 0, layers 2–3 only
    /// above 5), and only those layers' channels read the textures: the
    /// others use their constant terms alone.
    pub fn layer_reads_textures(&self, i: usize) -> bool {
        let family = self.combine_family();
        let allowed = match i {
            0 => true,
            1 => family > 0,
            2 | 3 => family > 5,
            _ => false,
        };
        allowed && self.layers.get(i).is_some_and(|l| l.sources.iter().any(|&s| s != 0))
    }

    /// Blend mode 1: alpha-tested cutout (reference value 0.5, **PROVISIONAL**).
    pub fn is_alpha_tested(&self) -> bool {
        self.blend == 1
    }

    /// Material flag `0x4`: draw both faces (no back-face culling).
    pub fn is_two_sided(&self) -> bool {
        self.flags & 0x4 != 0
    }

    /// Whether the client lays it on units alone: a decal ([`Material::DECAL`]) whose flags name the one kind of surface
    /// `0x200` and none of `0x20`, `0x80` and `0x100` (`FUN_14025c730`, `0x14025c7db` and `0x14025ccdb`). **PROVISIONAL**:
    /// that `0x200` is the units is from the data (`Shadow_Smoke_PlayerDecalOnly_PPL.m3` has these flags); who writes the
    /// stencil was not read.
    pub fn is_decal_on_units(&self) -> bool {
        self.type_id == Self::DECAL && self.flags & 0x3a0 == 0x200
    }

    /// Index into [`Model::textures`] for this material's diffuse (albedo) map.
    pub fn diffuse_texture(&self) -> Option<usize> {
        self.layers.first().and_then(|l| l.texture_a)
    }
}

/// One layer of a material. `texture_a` is the colour/albedo map, `texture_b`
/// the normal map, each an index into [`Model::textures`] or `None`.
#[derive(Debug, Clone, Default)]
pub struct MaterialLayer {
    pub texture_a: Option<usize>,
    pub texture_b: Option<usize>,
    /// Channel sources (layer `+0x04`, five `u32`s: height, opacity, gloss, glow,
    /// shader). Values: 0 constant, 1 colour alpha, 2 colour alpha inverted, 3/4
    /// normal blue (inv), 5/6 normal red (inv). **PROVISIONAL**: not traced in
    /// the client's material setup.
    pub sources: [u32; 5],
    /// Per-channel gates (layer `+0x90`, five `u32`s): when non-zero the channel's
    /// value track scales its sampled source.
    pub gates: [u32; 5],
    /// First key of each channel's value track (layer `+0x18 + 0x18·c`; height,
    /// opacity, gloss, glow, shader), `None` when the track has no keys.
    pub channel_values: [Option<f32>; 5],
    /// First key of the layer's glow-colour track (layer `+0x108`, RGB floats).
    pub glow_colour: Option<[f32; 3]>,
    /// The channels' value tracks in full (height, opacity, gloss, glow, shader): `(key time ms, value)`.
    pub channel_tracks: [Vec<(u32, f32)>; 5],
    /// The glow-colour track in full: `(key time ms, RGB)`.
    pub glow_colour_track: Vec<(u32, [f32; 3])>,
    /// First key of the four scalar tracks after the gates (layer `+0xA8`,
    /// `+0xC0`, `+0xD8`, `+0xF0`). `ModelPS` uses the first two as the height
    /// blend's per-layer scale (`max(v, 0)`) and offset (`v + 0.001`)
    /// (`FUN_1403283c0`, layer constants at floats 96..103); the other two are
    /// passed through unused by the shaders read so far.
    pub extra_values: [Option<f32>; 4],
    /// UV transform mode (layer `+0x120`, default 3): indexes a 0x40-byte table
    /// of per-layer texture-coordinate transforms (`DAT_140c79e10`, filled at
    /// start-up) that `ModelVS` applies. The table's contents are not decoded.
    pub uv_mode: u32,
    /// What the layer is made of (layer `+0x124`): a `MaterialType.tbl` id, 0 for none. A ray that hits the material
    /// reports its first four layers' (`FUN_1402fe940`, `0x140300990`), which the steps on it sound by.
    pub surface: u32,
}

impl MaterialLayer {
    /// Whether opacity is read from the colour map's alpha (source 1 or 2).
    pub fn opacity_from_colour_alpha(&self) -> bool {
        matches!(self.sources[1], 1 | 2)
    }

    /// Whether that alpha is inverted (source 2).
    pub fn opacity_inverted(&self) -> bool {
        self.sources[1] == 2
    }

    /// Self-illumination (glow): where it comes from and its scale
    /// (**PROVISIONAL**: not traced in the client). Source 0 = constant (the channel track's
    /// value, default 0 = no glow), 1 = colour alpha, 2 = colour alpha inverted;
    /// a sampled source is scaled by its track value only when its gate is set.
    /// Normal-map sources aren't supported and read as no glow.
    pub fn glow(&self) -> (u32, f32) {
        const GLOW: usize = 3;
        let value = self.channel_values[GLOW];
        match self.sources[GLOW] {
            0 => (0, value.unwrap_or(0.0)),
            s @ (1 | 2) if self.gates[GLOW] != 0 => (s, value.unwrap_or(1.0)),
            s @ (1 | 2) => (s, 1.0),
            _ => (0, 0.0),
        }
    }

    /// The client's per-channel constant for this layer: a vector the pixel
    /// shader dots with `(colour.a, normal.b, normal.r, 1)` sampled from this
    /// layer's two textures to get the channel's value (`FUN_1403282e0` fills
    /// it; `ModelPS` reads it as `cb1[4·channel + layer]`). Source 0 is the
    /// constant `(0, 0, 0, value)`; a sampled source is scaled by the channel's
    /// value only when its gate is set. An empty value track keeps the state's
    /// initial value, [`CHANNEL_DEFAULTS`].
    pub fn channel_selector(&self, channel: usize) -> [f32; 4] {
        let source = self.sources[channel] as usize;
        let selector = CHANNEL_SOURCE_SELECTORS
            .get(source)
            .copied()
            .unwrap_or(CHANNEL_SOURCE_SELECTORS[0]);
        if source == 0 || self.gates[channel] != 0 {
            let value = self.channel_values[channel].unwrap_or(CHANNEL_DEFAULTS[channel]);
            selector.map(|x| x * value)
        } else {
            selector
        }
    }
}

/// A channel's value while its track is empty (height, opacity, gloss, glow,
/// shader). The client evaluates each non-empty layer track every frame into a
/// per-layer state (`FUN_140300fd0`) and skips empty ones, so these are the
/// state's initial values (`FUN_1402f39e0`, which allocates it at 0xE0 bytes a
/// layer). The same initialiser sets the two height-blend tracks after the gates
/// to 1 (scale) and 0 (offset), and the glow colour to white.
pub const CHANNEL_DEFAULTS: [f32; 5] = [1.0, 1.0, 1.0, 0.0, 0.0];

/// Channel-source selectors, indexed by a layer's `sources[c]` and dotted with
/// `(colour.a, normal.b, normal.r, 1)`: 0 constant, 1/2 colour alpha (inverted),
/// 3/4 normal-map blue (inverted), 5/6 normal-map red (inverted). The client
/// builds this table on first use in `FUN_1403282e0` (`DAT_140dc0e20`); the
/// sample vector's order is from `ModelPS` (e.g. permutation 2800 builds it as
/// `(t0.w, t4.z, t4.x, 1)`).
pub const CHANNEL_SOURCE_SELECTORS: [[f32; 4]; 7] = [
    [0.0, 0.0, 0.0, 1.0],
    [1.0, 0.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0, 1.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, -1.0, 0.0, 1.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, -1.0, 1.0],
];

/// A texture reference: an archive-qualified path and an optional substitution
/// slot (`0xFFFF` means "not substitutable", surfaced here as `None`).
#[derive(Debug, Clone)]
pub struct TextureRef {
    pub slot: Option<u16>,
    pub path: String,
    /// How it is read outside 0..1, along U and V (the record's `+0x04`, [`TextureAddress`]).
    pub address: [TextureAddress; 2],
    /// How often it repeats over a metre of the model (the record's `+0x08`): with the distance, the level it is seen at
    /// (`spec/rules/textures.md` §5).
    pub density: f32,
}

/// How a texture is read outside 0..1 along one axis: two bits of the texture record's `u32` at `+0x04`, U in bits 0
/// and 1, V in 2 and 3 (and W in 4 and 5, for a volume). The model hands them with the path to the device
/// (`0x1402f5927`, its vtable `+0x88`, `0x1402633e0`), which keeps a texture for each path and flags; the texture makes
/// its own sampler (`0x1402a1560`), whose address modes come through the table at `0x140ae7e60`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum TextureAddress {
    /// The edge texel goes on.
    #[default]
    Clamp = 0,
    /// It repeats.
    Wrap = 1,
    /// It repeats, every other time mirrored.
    Mirror = 2,
    /// Transparent black (the border colour a model asks for is 0).
    Border = 3,
}

impl TextureAddress {
    /// U's and V's of the record's flags.
    fn of(flags: u32) -> [TextureAddress; 2] {
        [flags, flags >> 2].map(|bits| match bits & 3 {
            0 => TextureAddress::Clamp,
            1 => TextureAddress::Wrap,
            2 => TextureAddress::Mirror,
            _ => TextureAddress::Border,
        })
    }
}

/// Errors produced while parsing an M3 file.
#[derive(Debug, thiserror::Error)]
pub enum M3Error {
    #[error("too short to be an M3 file ({0} bytes)")]
    TooShort(usize),
    #[error("not an M3 model (missing LDOM signature)")]
    BadSignature,
    #[error("unsupported M3 version {0}")]
    BadVersion(u32),
    #[error("{0}")]
    Malformed(String),
}

type Result<T> = std::result::Result<T, M3Error>;

const HEADER_SIZE: usize = 0x630;
const MAGIC: u32 = 0x4D4F_444C; // "LDOM"
const VERSION: u32 = 100;
const SLOT_COUNT: usize = 11;

// Vertex slot indices (mask bit positions / field array indices).
const SLOT_POSITION: usize = 0;
const SLOT_TANGENT: usize = 1;
const SLOT_NORMAL: usize = 2;
const SLOT_BITANGENT: usize = 3;
const SLOT_BONE_INDICES: usize = 4;
const SLOT_BONE_WEIGHTS: usize = 5;
const SLOT_COLOUR: usize = 6;
const SLOT_BLEND_WEIGHTS: usize = 7;
const SLOT_UV0: usize = 8;
const SLOT_UV1: usize = 9;
const SLOT_SWAY: usize = 10;

// Header slot offsets.
const SLOT_ANIMATIONS: usize = 0x010;
/// The poses (see [`Pose`]).
const SLOT_POSES: usize = 0x080;
const POSE_RECORD_SIZE: usize = 48;
/// Animation events and their times (see [`ModelEvent`]).
const SLOT_EVENTS: usize = 0x280;
const SLOT_EVENT_TIMES: usize = 0x290;
const EVENT_RECORD_SIZE: usize = 8;
/// Sound emitters and the sound events they use (see [`ModelSounds`]).
const SLOT_SOUND_EMITTERS: usize = 0x2B8;
const SLOT_SOUND_EVENTS: usize = 0x2C8;
const SOUND_EMITTER_RECORD_SIZE: usize = 0x28;
const SOUND_LOOP_RECORD_SIZE: usize = 0x20;
const SOUND_EVENT_RECORD_SIZE: usize = 8;
/// A [`ModelEvent`] record's kinds.
const EVENT_KIND_MODEL: u16 = 0;
const EVENT_KIND_SOUND: u16 = 1;
const SLOT_TEXTURES: usize = 0x1C0;
const SLOT_MATERIALS: usize = 0x1F0;
const SLOT_BONES: usize = 0x180;
/// Bone map (`M3BoneIds`): the submeshes' bone palettes one after another, a `u16` real bone per entry. A vertex's
/// packed bone index counts from its submesh's palette ([`SUBMESH_BONE_PALETTE`]).
const SLOT_BONE_IDS: usize = 0x1B0;
const SLOT_GEOMETRY: usize = 0x250;
/// `0xB8`-byte records each submesh's `+0x18` indexes ([`Model::flags_0f0`]).
const SLOT_0F0: usize = 0x0F0;
const RECORD_0F0_SIZE: usize = 0xB8;
/// Masked passes over submeshes (`0xA0`-byte records; see [`Skin`]).
const SLOT_SKINS: usize = 0x560;
const SKIN_RECORD_SIZE: usize = 0xA0;
/// The model's lights (`0x190`-byte records; see [`Light`]).
const SLOT_LIGHTS: usize = 0x318;
const LIGHT_RECORD_SIZE: usize = 0x190;
const SLOT_TEXTURE_ANIMATIONS: usize = 0x1E0;
const TEXTURE_ANIMATION_RECORD_SIZE: usize = 152;
/// Geoset look-up table (`u32` per geoset id; see [`Model::geoset_lut`]).
const SLOT_GEOSET_LUT: usize = 0x200;
/// Attachment points (4-byte records; see [`Attachment`]), and the id → record lookup.
const SLOT_ATTACHMENTS: usize = 0x260;
const SLOT_ATTACHMENT_BY_ID: usize = 0x270;
const ATTACHMENT_RECORD_SIZE: usize = 4;
/// Limits of the customizable bones (see [`BoneLimits`]).
const SLOT_BONE_LIMITS: usize = 0x598;
const BONE_LIMITS_RECORD_SIZE: usize = 0x4C;
/// Cameras (56-byte records; see [`Camera`]). An earlier reading took these
/// for physics presets; the id lookup at `0x338` and the PreGame scripts'
/// camera ids show they are cameras. As with attachments, the lookup is not read.
const SLOT_CAMERAS: usize = 0x328;
/// The track descriptors of the heights a camera looks at ([`FocusHeights`]).
const HEADER_FOCUS_FAR: usize = 0x350;
const HEADER_FOCUS_NEAR: usize = 0x370;
const CAMERA_RECORD_SIZE: usize = 56;
const CAMERA_FOV_TRACK: usize = 0x10;
const HEADER_MIDDLE: usize = 0x388;
const HEADER_DRAUGHT: usize = 0x38C;
/// [`Model::global_weights`].
const HEADER_GLOBAL_WEIGHTS: usize = 0x20;
const HEADER_AABB_MIN: usize = 0x390;
const HEADER_AABB_MAX: usize = 0x3A0;

/// Submesh record: the `u16` index in the bone map its vertices' packed bone indices count from
/// (`spec/rules/particles.md` §6.1). `+0x12` is the palette's length and `+0x14` the most bones a vertex uses.
const SUBMESH_BONE_PALETTE: usize = 0x10;

// Record sizes.
const GEOMETRY_RECORD_SIZE: usize = 200;
const SUBMESH_RECORD_SIZE: usize = 112;
const TEXTURE_RECORD_SIZE: usize = 32;
const MATERIAL_RECORD_SIZE: usize = 48;
pub(crate) const MATERIAL_LAYER_SIZE: usize = 296;
const BONE_RECORD_SIZE: usize = 352;
const ANIMATION_RECORD_SIZE: usize = 112;

// Field offsets inside a bone record.
const BONE_ID: usize = 0x00;
const BONE_FLAGS: usize = 0x02;
const BONE_PARENT: usize = 0x04;
const BONE_RENDER_STATE: usize = 0x06;
const BONE_NAME_HASH: usize = 0x08;
const BONE_SCALE_TRACK: usize = 0x10;
const BONE_SCALE_DIVISOR_TRACK: usize = 0x40;
const BONE_ROTATION_TRACK: usize = 0x70;
const BONE_TRANSLATION_TRACK: usize = 0xA0;
/// Each track's counterpart for the poses is the next descriptor ([`PoseBone`]).
const BONE_POSE_TRACK: usize = 0x18;
/// 4×4 bind-pose matrix (16 `f32`, row-major as stored).
const BONE_BIND: usize = 0xD0;
/// 4×4 inverse bind-pose matrix (the skinning offset).
const BONE_INVERSE_BIND: usize = 0x110;
/// Bind-pose position (`Float3`).
const BONE_BIND_POSITION: usize = 0x150;
const NO_PARENT: u16 = 0xFFFF;

// A track descriptor is 24 bytes: u32 key count @0, u64 key-times offset @8,
// u64 values offset @16, both relative to the owning table's nested base.
const TRACK_KEYS_PTR: usize = 0x08;
const TRACK_VALUES_PTR: usize = 0x10;

// Rotation quaternion components are stored as int16, scaled by 1/16384.
const ROTATION_SCALE: f32 = 1.0 / 16384.0;

// Field offsets inside a geometry record.
const GEO_VERTEX_COUNT: usize = 0x18;
const GEO_STRIDE: usize = 0x1C;
const GEO_SLOT_MASK: usize = 0x1E;
const GEO_TYPES: usize = 0x20;
const GEO_OFFSETS: usize = 0x2B;
const GEO_VERTEX_BLOB: usize = 0x38;
const GEO_INDEX_COUNT: usize = 0x68;
const GEO_INDEX_SIZE: usize = 0x6C;
const GEO_INDEX_BLOB: usize = 0x70;
const GEO_SUBMESHES: usize = 0x80;
const GEO_SPAWN_VERTICES: usize = 0x98;
const GEO_SPAWN_AREAS: usize = 0xA8;
const GEO_SPAWN_TRIANGLES: usize = 0xB8;

const NO_TEXTURE_SLOT: u16 = 0xFFFF;

/// Vertex field encodings (`M3FieldType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldType {
    Float3,
    Fixed3,
    PackedOct2,
    Bytes4,
    Half2,
    Other(u8),
}

impl FieldType {
    fn from_u8(v: u8) -> Self {
        match v {
            1 => FieldType::Float3,
            2 => FieldType::Fixed3,
            3 => FieldType::PackedOct2,
            4 => FieldType::Bytes4,
            5 => FieldType::Half2,
            other => FieldType::Other(other),
        }
    }
}

#[derive(Clone, Copy)]
struct Field {
    ty: FieldType,
    /// Byte offset within a vertex, or `None` when the field is absent.
    offset: Option<usize>,
}

const POSITION_SCALE: f32 = 1.0 / 1024.0;
const WEIGHT_SCALE: f32 = 1.0 / 255.0;

impl Model {
    /// Parse an M3 model from its raw file bytes.
    pub fn parse(bytes: &[u8]) -> Result<Model> {
        if bytes.len() < HEADER_SIZE {
            return Err(M3Error::TooShort(bytes.len()));
        }
        if u32_at(bytes, 0)? != MAGIC {
            return Err(M3Error::BadSignature);
        }
        let version = u32_at(bytes, 4)?;
        if version != VERSION {
            return Err(M3Error::BadVersion(version));
        }

        let textures = read_textures(bytes)?;
        let materials = read_materials(bytes)?;

        let mut aabb_min = [0.0f32; 3];
        let mut aabb_max = [0.0f32; 3];
        for c in 0..3 {
            aabb_min[c] = f32_at(bytes, HEADER_AABB_MIN + c * 4)?;
            aabb_max[c] = f32_at(bytes, HEADER_AABB_MAX + c * 4)?;
        }

        // Bones + bone map first: the geometry reader resolves each vertex's
        // packed bone indices through them.
        let bones = read_bones(bytes)?;
        let bone_map = read_bone_map(bytes)?;
        let animations = read_animations(bytes)?;
        // Neither table is needed to draw the model, so a bad one is dropped
        // with a warning instead of failing the parse.
        let cameras = read_cameras(bytes, bones.len()).unwrap_or_else(|e| {
            log::warn!("m3: camera table unreadable: {e}");
            Vec::new()
        });
        let attachments = read_attachments(bytes, bones.len()).unwrap_or_else(|e| {
            log::warn!("m3: attachment table unreadable: {e}");
            Vec::new()
        });

        // Not needed to draw the model either: a bad record is dropped.
        let collision = collision::read_collision(bytes).unwrap_or_else(|e| {
            log::warn!("m3: collision unreadable: {e}");
            Vec::new()
        });
        let collision_sequences = collision::read_sequences(bytes).unwrap_or_else(|e| {
            log::warn!("m3: collision sequences unreadable: {e}");
            Vec::new()
        });
        let mut collision_min = [0.0f32; 3];
        let mut collision_max = [0.0f32; 3];
        for c in 0..3 {
            collision_min[c] = f32_at(bytes, collision::HEADER_COLLISION_MIN + c * 4)?;
            collision_max[c] = f32_at(bytes, collision::HEADER_COLLISION_MAX + c * 4)?;
        }

        let bone_count = bones.len();
        let geometry_count = u32_at(bytes, SLOT_GEOMETRY)? as usize;
        let (vertices, indices, submeshes) = if geometry_count == 0 {
            (Vec::new(), Vec::new(), Vec::new())
        } else {
            read_geometry(bytes, materials.len(), &bone_map, bones.len())?
        };

        Ok(Model {
            vertices,
            indices,
            submeshes,
            materials,
            textures,
            aabb_min,
            aabb_max,
            middle: f32_at(bytes, HEADER_MIDDLE)?,
            // Not needed to draw the model: without them a camera looks at the height it has by itself.
            focus: std::sync::Arc::new(FocusHeights {
                near: read_f32_track(bytes, HEADER_SIZE, HEADER_FOCUS_NEAR).unwrap_or_default(),
                far: read_f32_track(bytes, HEADER_SIZE, HEADER_FOCUS_FAR).unwrap_or_default(),
            }),
            draught: f32_at(bytes, HEADER_DRAUGHT)?,
            bones: std::sync::Arc::new(bones),
            animations,
            // Without them the model plays its sequences alone.
            poses: std::sync::Arc::new(read_poses(bytes).unwrap_or_else(|e| {
                log::warn!("m3: poses unreadable: {e}");
                Poses::default()
            })),
            cameras,
            attachments,
            // Not needed to draw the model: without them the sliders do nothing.
            bone_limits: read_bone_limits(bytes, bone_count).unwrap_or_else(|e| {
                log::warn!("m3: bone limits unreadable: {e}");
                Vec::new()
            }),
            geoset_lut: read_u32_slot(bytes, SLOT_GEOSET_LUT),
            events: read_events(bytes, EVENT_KIND_MODEL).unwrap_or_else(|e| {
                log::warn!("m3: animation events: {e}");
                Vec::new()
            }),
            sounds: std::sync::Arc::new(read_sounds(bytes).unwrap_or_else(|e| {
                log::warn!("m3: sounds: {e}");
                ModelSounds::default()
            })),
            texture_animations: read_texture_animations(bytes).unwrap_or_else(|e| {
                log::warn!("m3: texture animation table unreadable: {e}");
                Vec::new()
            }),
            collision,
            collision_min,
            collision_max,
            collision_sequences,
            // Not needed to draw the mesh: a bad table is dropped.
            effects: particle::read_effects(bytes).unwrap_or_else(|e| {
                log::warn!("m3: particle effects unreadable: {e}");
                Vec::new()
            }),
            force_fields: particle::read_force_fields(bytes).unwrap_or_else(|e| {
                log::warn!("m3: force fields unreadable: {e}");
                Vec::new()
            }),
            render_states: read_render_states(bytes).unwrap_or_else(|e| {
                log::warn!("m3: render states: {e}");
                Vec::new()
            }),
            overlay: read_overlay(bytes),
            global_weights: std::array::from_fn(|i| byte_track(bytes, HEADER_SIZE, HEADER_GLOBAL_WEIGHTS + i * 24)),
            lights: read_lights(bytes, bone_count).unwrap_or_else(|e| {
                log::warn!("m3: lights unreadable: {e}");
                Vec::new()
            }),
            skins: read_skins(bytes).unwrap_or_else(|e| {
                log::warn!("m3: skins: {e}");
                Vec::new()
            }),
            flags_0f0: read_flags_0f0(bytes).unwrap_or_else(|e| {
                log::warn!("m3: header slot 0x0F0 unreadable: {e}");
                Vec::new()
            }),
            spawn: if geometry_count == 0 {
                SpawnTables::default()
            } else {
                read_spawn_tables(bytes).unwrap_or_else(|e| {
                    log::warn!("m3: mesh spawn tables unreadable: {e}");
                    SpawnTables::default()
                })
            },
        })
    }

    /// The camera with this id (`AttachCamera(id)`), if the model carries one.
    pub fn camera(&self, id: u16) -> Option<&Camera> {
        self.cameras.iter().find(|c| c.id == id)
    }

    /// The attachment point with this id, if the model has one.
    pub fn attachment(&self, id: u16) -> Option<&Attachment> {
        self.attachments.iter().find(|a| a.id == id)
    }

    /// Triangle count across every submesh.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}

/// Resolve a slot descriptor at `descriptor` relative to `nested`, returning
/// `(count, data_start)` and verifying `count * element_size` stays in bounds.
pub(crate) fn resolve_array(
    bytes: &[u8],
    descriptor: usize,
    nested: usize,
    element_size: usize,
) -> Result<(usize, usize)> {
    let raw_count = u32_at(bytes, descriptor)? as usize;
    let relative = i64_at(bytes, descriptor + 8)?;
    if relative < 0 {
        return Err(M3Error::Malformed(format!(
            "negative array offset at 0x{descriptor:X}"
        )));
    }
    let start = nested
        .checked_add(relative as usize)
        .ok_or_else(|| M3Error::Malformed("array offset overflow".into()))?;
    let byte_count = raw_count
        .checked_mul(element_size)
        .ok_or_else(|| M3Error::Malformed("array size overflow".into()))?;
    if start > bytes.len() || byte_count > bytes.len() - start {
        return Err(M3Error::Malformed(format!(
            "array at 0x{descriptor:X} runs past end of file"
        )));
    }
    Ok((raw_count, start))
}

pub(crate) fn align_up_16(v: usize) -> usize {
    (v + 15) & !15
}

fn read_textures(bytes: &[u8]) -> Result<Vec<TextureRef>> {
    let count = u32_at(bytes, SLOT_TEXTURES)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let offset = i64_at(bytes, SLOT_TEXTURES + 8)?;
    if offset < 0 {
        return Ok(Vec::new());
    }
    read_texture_records(bytes, HEADER_SIZE + offset as usize, count)
}

/// The `count` texture records at `data` (`FUN_1402ca530` reads the same ones in an `.i3`); their paths follow them.
pub(crate) fn read_texture_records(bytes: &[u8], data: usize, count: usize) -> Result<Vec<TextureRef>> {
    if data + count * TEXTURE_RECORD_SIZE > bytes.len() {
        return Err(M3Error::Malformed("texture table out of bounds".into()));
    }
    let nested = data + align_up_16(count * TEXTURE_RECORD_SIZE);

    let mut textures = Vec::with_capacity(count);
    for i in 0..count {
        let r = data + i * TEXTURE_RECORD_SIZE;
        let slot = u16_at(bytes, r)?;
        let path = read_utf16(bytes, nested, r + 0x10)?;
        textures.push(TextureRef {
            slot: (slot != NO_TEXTURE_SLOT).then_some(slot),
            path,
            address: TextureAddress::of(u32_at(bytes, r + 0x04)?),
            density: f32::from_bits(u32_at(bytes, r + 0x08)?),
        });
    }
    Ok(textures)
}

fn read_materials(bytes: &[u8]) -> Result<Vec<Material>> {
    let count = u32_at(bytes, SLOT_MATERIALS)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let offset = i64_at(bytes, SLOT_MATERIALS + 8)?;
    if offset < 0 {
        return Ok(Vec::new());
    }
    let data = HEADER_SIZE + offset as usize;
    if data + count * MATERIAL_RECORD_SIZE > bytes.len() {
        return Err(M3Error::Malformed("material table out of bounds".into()));
    }
    let nested = data + align_up_16(count * MATERIAL_RECORD_SIZE);

    let mut materials = Vec::with_capacity(count);
    for i in 0..count {
        let r = data + i * MATERIAL_RECORD_SIZE;
        let type_id = u32_at(bytes, r + 0x08)?;
        let combine = u32_at(bytes, r + 0x10)?;
        let flags = u32_at(bytes, r + 0x0C)?;
        let blend = u32_at(bytes, r + 0x14)?;

        let layer_count = u32_at(bytes, r + 0x20)? as usize;
        let layer_offset = i64_at(bytes, r + 0x28)?;
        let mut layers = Vec::new();
        if layer_count > 0 && layer_offset >= 0 {
            let layers_at = nested + layer_offset as usize;
            if layers_at + layer_count * MATERIAL_LAYER_SIZE <= bytes.len() {
                layers = read_layers(bytes, layers_at, layer_count)?;
            }
        }

        let light_ids = [bytes[r + 0x18], bytes[r + 0x1C]];
        materials.push(Material {
            layers,
            type_id,
            combine,
            flags,
            blend,
            light_ids,
        });
    }
    Ok(materials)
}

/// The `count` layer records at `layers_at`, the layout a structure's materials share (`crate::i3`): their tracks' keys
/// follow them.
pub(crate) fn read_layers(bytes: &[u8], layers_at: usize, count: usize) -> Result<Vec<MaterialLayer>> {
    let mut layers = Vec::with_capacity(count);
    for k in 0..count {
        let l = layers_at + k * MATERIAL_LAYER_SIZE;
        let a = u16_at(bytes, l)?;
        let b = u16_at(bytes, l + 2)?;
        let mut sources = [0u32; 5];
        for (c, src) in sources.iter_mut().enumerate() {
            *src = u32_at(bytes, l + 0x04 + c * 4)?;
        }
        let mut gates = [0u32; 5];
        for (c, gate) in gates.iter_mut().enumerate() {
            *gate = u32_at(bytes, l + 0x90 + c * 4)?;
        }
        // Tracks' key/value offsets are relative to the data that follows
        // the layer array.
        let layer_nested = layers_at + align_up_16(count * MATERIAL_LAYER_SIZE);
        let channel_values =
            std::array::from_fn(|c| first_track_value(bytes, l + 0x18 + c * 0x18, layer_nested, 1))
                .map(|v| v.map(|v| v[0]));
        let glow_colour = first_track_value(bytes, l + 0x108, layer_nested, 3)
            .map(|v| [v[0], v[1], v[2]]);
        let extra_values =
            std::array::from_fn(|k| first_track_value(bytes, l + 0xA8 + k * 0x18, layer_nested, 1))
                .map(|v| v.map(|v| v[0]));
        let uv_mode = u32_at(bytes, l + 0x120)?;
        let surface = u32_at(bytes, l + 0x124)?;
        let channel_tracks = std::array::from_fn(|c| {
            read_f32_track(bytes, layer_nested, l + 0x18 + c * 0x18).unwrap_or_default()
        });
        let glow_colour_track = read_vec3_track(bytes, layer_nested, l + 0x108).unwrap_or_default();
        layers.push(MaterialLayer {
            texture_a: texture_index(a),
            texture_b: texture_index(b),
            sources,
            gates,
            channel_values,
            glow_colour,
            channel_tracks,
            glow_colour_track,
            extra_values,
            uv_mode,
            surface,
        });
    }
    Ok(layers)
}

/// A layer's texture reference is a `u16` index; `0xFFFF` means "none".
fn texture_index(v: u16) -> Option<usize> {
    (v != NO_TEXTURE_SLOT).then_some(v as usize)
}

/// Read the animation sequence headers (slot `0x010`).
fn read_animations(bytes: &[u8]) -> Result<Vec<Animation>> {
    let count = u32_at(bytes, SLOT_ANIMATIONS)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let offset = i64_at(bytes, SLOT_ANIMATIONS + 8)?;
    if offset < 0 {
        return Ok(Vec::new());
    }
    let data = HEADER_SIZE + offset as usize;
    if data + count * ANIMATION_RECORD_SIZE > bytes.len() {
        return Err(M3Error::Malformed("animation table out of bounds".into()));
    }
    let mut animations = Vec::with_capacity(count);
    for i in 0..count {
        let r = data + i * ANIMATION_RECORD_SIZE;
        animations.push(Animation {
            sequence_id: u16_at(bytes, r)?,
            flags: u16_at(bytes, r + 2)?,
            ground_align: u16_at(bytes, r + 4)?,
            region: u16_at(bytes, r + 6)?,
            weight: u16_at(bytes, r + 8)?,
            blend_ms: u16_at(bytes, r + 0x0A)?,
            start_ms: u32_at(bytes, r + 0x0C)?,
            end_ms: u32_at(bytes, r + 0x10)?,
            ground_speed: f32_at(bytes, r + 0x14)?,
            hours: (u32_at(bytes, r + 0x18)?, u32_at(bytes, r + 0x1C)?),
        });
    }
    Ok(animations)
}

/// Read the poses (slot `0x080`) and the bones' tracks for them.
fn read_poses(bytes: &[u8]) -> Result<Poses> {
    if u32_at(bytes, SLOT_POSES)? == 0 || u32_at(bytes, SLOT_BONES)? == 0 {
        return Ok(Poses::default());
    }
    let (count, records) = resolve_array(bytes, SLOT_POSES, HEADER_SIZE, POSE_RECORD_SIZE)?;
    let mut poses = Poses::default();
    for r in (0..count).map(|i| records + i * POSE_RECORD_SIZE) {
        poses.list.push(Pose {
            id: u16_at(bytes, r)?,
            blend_ms: u16_at(bytes, r + 6)?,
            start_ms: u32_at(bytes, r + 8)?,
            end_ms: u32_at(bytes, r + 12)?,
        });
    }
    let (count, records) = resolve_array(bytes, SLOT_BONES, HEADER_SIZE, BONE_RECORD_SIZE)?;
    let nested = records + align_up_16(count * BONE_RECORD_SIZE);
    for bone in 0..count {
        let r = records + bone * BONE_RECORD_SIZE + BONE_POSE_TRACK;
        let tracks = PoseBone {
            bone,
            scale: read_half3_track(bytes, nested, r + BONE_SCALE_TRACK)?,
            scale_divisor: read_half3_track(bytes, nested, r + BONE_SCALE_DIVISOR_TRACK)?,
            rotation: read_quat_track(bytes, nested, r + BONE_ROTATION_TRACK)?,
            translation: read_vec3_track(bytes, nested, r + BONE_TRANSLATION_TRACK)?,
        };
        if !(tracks.scale.is_empty() && tracks.rotation.is_empty() && tracks.translation.is_empty()) {
            poses.bones.push(tracks);
        }
    }
    Ok(poses)
}

/// Read the animation events of a kind with their times (slots `0x280` / `0x290`).
fn read_events(bytes: &[u8], kind: u16) -> Result<Vec<ModelEvent>> {
    if u32_at(bytes, SLOT_EVENTS)? == 0 || u32_at(bytes, SLOT_EVENT_TIMES)? == 0 {
        return Ok(Vec::new());
    }
    let (count, records) = resolve_array(bytes, SLOT_EVENTS, HEADER_SIZE, EVENT_RECORD_SIZE)?;
    let (times, keys) = resolve_array(bytes, SLOT_EVENT_TIMES, HEADER_SIZE, 4)?;
    let indices = usize::try_from(i64_at(bytes, SLOT_EVENT_TIMES + 16)?)
        .ok()
        .and_then(|o| o.checked_add(HEADER_SIZE))
        .ok_or_else(|| M3Error::Malformed("event index offset out of range".into()))?;
    let mut events = Vec::with_capacity(times);
    for i in 0..times {
        let index = u16_at(bytes, indices + i * 2)? as usize;
        if index >= count || u16_at(bytes, records + index * EVENT_RECORD_SIZE)? != kind {
            continue;
        }
        let event = u32_at(bytes, records + index * EVENT_RECORD_SIZE + 4)?;
        events.push(ModelEvent { time_ms: u32_at(bytes, keys + i * 4)?, event });
    }
    Ok(events)
}

/// Read the animations' sounds (slots `0x2B8` / `0x2C8`, and the event records of kind 1).
fn read_sounds(bytes: &[u8]) -> Result<ModelSounds> {
    let mut sounds = ModelSounds::default();
    if u32_at(bytes, SLOT_SOUND_EMITTERS)? == 0 || u32_at(bytes, SLOT_SOUND_EVENTS)? == 0 {
        return Ok(sounds);
    }
    let (count, list) = resolve_array(bytes, SLOT_SOUND_EVENTS, HEADER_SIZE, SOUND_EVENT_RECORD_SIZE)?;
    let id = |index: usize| -> Result<u32> {
        if index < count { u32_at(bytes, list + index * SOUND_EVENT_RECORD_SIZE + 4) } else { Ok(0) }
    };
    for cue in read_events(bytes, EVENT_KIND_SOUND)? {
        let event = id((cue.event >> 16) as usize)?;
        if event != 0 {
            sounds.cues.push(ModelEvent { event, ..cue });
        }
    }
    let (emitters, at) = resolve_array(bytes, SLOT_SOUND_EMITTERS, HEADER_SIZE, SOUND_EMITTER_RECORD_SIZE)?;
    let nested = at + align_up_16(emitters * SOUND_EMITTER_RECORD_SIZE);
    for emitter in 0..emitters {
        let descriptor = at + emitter * SOUND_EMITTER_RECORD_SIZE + 0x18;
        if u32_at(bytes, descriptor)? == 0 {
            continue;
        }
        let (loops, records) = resolve_array(bytes, descriptor, nested, SOUND_LOOP_RECORD_SIZE)?;
        let tracks = records + align_up_16(loops * SOUND_LOOP_RECORD_SIZE);
        for record in (0..loops).map(|i| records + i * SOUND_LOOP_RECORD_SIZE) {
            let (start, stop) = (id(u16_at(bytes, record)?.into())?, id(u16_at(bytes, record + 2)?.into())?);
            let (keys, times) = resolve_array(bytes, record + 8, tracks, 4)?;
            let values = usize::try_from(i64_at(bytes, record + 24)?).ok().and_then(|o| o.checked_add(tracks));
            let values = values.and_then(|v| bytes.get(v..v.checked_add(keys)?));
            let values = values.ok_or_else(|| M3Error::Malformed("a sound's track runs past the end".into()))?;
            let keys = (values.iter().enumerate())
                .map(|(i, on)| Ok((u32_at(bytes, times + i * 4)?, *on != 0)))
                .collect::<Result<Vec<_>>>()?;
            if start != 0 && !keys.is_empty() {
                sounds.loops.push(SoundLoop { start, stop, keys });
            }
        }
    }
    Ok(sounds)
}

/// Read the camera table (slot `0x328`). A camera whose bone is out of range is
/// skipped with a warning rather than failing the model.
fn read_cameras(bytes: &[u8], bone_count: usize) -> Result<Vec<Camera>> {
    if u32_at(bytes, SLOT_CAMERAS)? == 0 {
        return Ok(Vec::new());
    }
    let (count, data) = resolve_array(bytes, SLOT_CAMERAS, HEADER_SIZE, CAMERA_RECORD_SIZE)?;
    let nested = data + align_up_16(count * CAMERA_RECORD_SIZE);
    let mut cameras = Vec::with_capacity(count);
    for i in 0..count {
        let r = data + i * CAMERA_RECORD_SIZE;
        let id = u16_at(bytes, r)?;
        let bone = u16_at(bytes, r + 2)? as usize;
        if bone >= bone_count {
            log::warn!("m3: camera {id} sits on bone {bone} of {bone_count}; skipped");
            continue;
        }
        cameras.push(Camera {
            id,
            bone,
            aspect: f32_at(bytes, r + 8)?,
            fov: read_half_track(bytes, nested, r + CAMERA_FOV_TRACK)?,
            orthographic: u32_at(bytes, r + 4)? != 0,
            ortho_size: f32_at(bytes, r + 0x28)?,
            near: f32_at(bytes, r + 0x2C)?,
            far: f32_at(bytes, r + 0x30)?,
        });
    }
    Ok(cameras)
}

/// Read the attachment points (slot `0x260`). Points on an out-of-range bone
/// are skipped with a warning. Where several have an id, the look-up table after them (slot `0x270`: `u16` a record by id,
/// `0xffff` for none) names the one meant: the others are left out.
fn read_attachments(bytes: &[u8], bone_count: usize) -> Result<Vec<Attachment>> {
    if u32_at(bytes, SLOT_ATTACHMENTS)? == 0 {
        return Ok(Vec::new());
    }
    let (count, data) =
        resolve_array(bytes, SLOT_ATTACHMENTS, HEADER_SIZE, ATTACHMENT_RECORD_SIZE)?;
    let (named, table) = match u32_at(bytes, SLOT_ATTACHMENT_BY_ID)? {
        0 => (0, 0),
        _ => resolve_array(bytes, SLOT_ATTACHMENT_BY_ID, HEADER_SIZE, 2)?,
    };
    let mut attachments = Vec::with_capacity(count);
    for i in 0..count {
        let r = data + i * ATTACHMENT_RECORD_SIZE;
        let id = u16_at(bytes, r)?;
        let bone = u16_at(bytes, r + 2)? as usize;
        if bone >= bone_count {
            log::warn!("m3: attachment {id} sits on bone {bone} of {bone_count}; skipped");
            continue;
        }
        let named = if usize::from(id) < named { u16_at(bytes, table + usize::from(id) * 2)? } else { u16::MAX };
        let known = attachments.iter().any(|a: &Attachment| a.id == id);
        if usize::from(named) == i || named == u16::MAX && !known {
            attachments.push(Attachment { id, bone });
        }
    }
    Ok(attachments)
}

/// Read the limits of the customizable bones (`SLOT_BONE_LIMITS`).
fn read_bone_limits(bytes: &[u8], bone_count: usize) -> Result<Vec<BoneLimits>> {
    if u32_at(bytes, SLOT_BONE_LIMITS)? == 0 {
        return Ok(Vec::new());
    }
    let (count, data) = resolve_array(bytes, SLOT_BONE_LIMITS, HEADER_SIZE, BONE_LIMITS_RECORD_SIZE)?;
    let mut limits = Vec::with_capacity(count);
    for r in (0..count).map(|i| data + i * BONE_LIMITS_RECORD_SIZE) {
        let bone = u32_at(bytes, r)? as usize;
        if bone >= bone_count {
            log::warn!("m3: limits of bone {bone} of {bone_count}; skipped");
            continue;
        }
        let mut v = [[[0.0f32; 3]; 2]; 3];
        for (i, f) in v.iter_mut().flatten().flatten().enumerate() {
            *f = f32_at(bytes, r + 4 + i * 4)?;
        }
        let [position, rotation, scale] = v;
        limits.push(BoneLimits { bone, position, rotation, scale });
    }
    Ok(limits)
}

/// Read the skeleton bones with their translation + rotation tracks (slot
/// `0x180`). Track key-times and values are stored out-of-line, at offsets
/// relative to the table's nested base (past the aligned record array).
fn read_bones(bytes: &[u8]) -> Result<Vec<Bone>> {
    let count = u32_at(bytes, SLOT_BONES)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let offset = i64_at(bytes, SLOT_BONES + 8)?;
    if offset < 0 {
        return Ok(Vec::new());
    }
    let data = HEADER_SIZE + offset as usize;
    if data + count * BONE_RECORD_SIZE > bytes.len() {
        return Err(M3Error::Malformed("bone table out of bounds".into()));
    }
    let nested = data + align_up_16(count * BONE_RECORD_SIZE);

    let mut bones = Vec::with_capacity(count);
    for i in 0..count {
        let r = data + i * BONE_RECORD_SIZE;
        let id = u16_at(bytes, r + BONE_ID)?;
        let flags = u16_at(bytes, r + BONE_FLAGS)?;
        let parent_raw = u16_at(bytes, r + BONE_PARENT)?;
        let parent = (parent_raw != NO_PARENT).then_some(parent_raw as usize);
        let scale = read_half3_track(bytes, nested, r + BONE_SCALE_TRACK)?;
        let scale_divisor = read_half3_track(bytes, nested, r + BONE_SCALE_DIVISOR_TRACK)?;
        let translation = read_vec3_track(bytes, nested, r + BONE_TRANSLATION_TRACK)?;
        let rotation = read_quat_track(bytes, nested, r + BONE_ROTATION_TRACK)?;
        let bind = read_matrix(bytes, r + BONE_BIND)?;
        let inverse_bind = read_matrix(bytes, r + BONE_INVERSE_BIND)?;
        let bind_position = [
            f32_at(bytes, r + BONE_BIND_POSITION)?,
            f32_at(bytes, r + BONE_BIND_POSITION + 4)?,
            f32_at(bytes, r + BONE_BIND_POSITION + 8)?,
        ];
        bones.push(Bone {
            id,
            name_hash: u32_at(bytes, r + BONE_NAME_HASH)?,
            parent,
            flags,
            render_state: u16_at(bytes, r + BONE_RENDER_STATE)?,
            scale,
            scale_divisor,
            translation,
            rotation,
            bind,
            inverse_bind,
            bind_position,
        });
    }
    Ok(bones)
}

/// Decode a vertex's skin: four packed bone indices (resolved through its
/// submesh's palette, which starts at `palette` in the bone map) and their
/// weights. A missing weight
/// field means the vertex is rigid to its first bone, and a missing index field that this is the palette's first. Offsets that run past the
/// vertex contribute a zero byte rather than panicking.
fn read_skin(
    vertex: &[u8],
    index_at: Option<usize>,
    weight_at: Option<usize>,
    bone_map: &[u16],
    palette: usize,
    bone_count: usize,
) -> ([u16; 4], [f32; 4]) {
    let byte = |base: Option<usize>, k: usize| -> u8 {
        base.and_then(|o| vertex.get(o + k)).copied().unwrap_or(0)
    };
    let mut indices = [0u16; 4];
    let mut weights = [0.0f32; 4];
    for k in 0..4 {
        indices[k] = resolve_bone(bone_map, palette, bone_count, byte(index_at, k));
        weights[k] = match weight_at {
            Some(_) => byte(weight_at, k) as f32 * WEIGHT_SCALE,
            None if k == 0 => 1.0,
            None => 0.0,
        };
    }
    (indices, weights)
}

/// Read a 4×4 matrix (16 consecutive `f32`, as stored).
fn read_matrix(bytes: &[u8], at: usize) -> Result<[f32; 16]> {
    let mut m = [0.0f32; 16];
    for (i, slot) in m.iter_mut().enumerate() {
        *slot = f32_at(bytes, at + i * 4)?;
    }
    Ok(m)
}

/// The first key's value of a float track record at `track` (`u32` key count,
/// then `i64` key-times and values offsets relative to `nested`), as `n` floats.
/// `None` when the track is empty or out of range.
fn first_track_value(bytes: &[u8], track: usize, nested: usize, n: usize) -> Option<[f32; 3]> {
    let count = u32_at(bytes, track).ok()?;
    if count == 0 {
        return None;
    }
    let values = i64_at(bytes, track + 0x10).ok()?;
    if values < 0 {
        return None;
    }
    let at = nested + values as usize;
    let mut out = [0.0; 3];
    for (c, v) in out.iter_mut().enumerate().take(n) {
        *v = f32_at(bytes, at + c * 4).ok()?;
    }
    Some(out)
}

/// Read a header-slot array of `u32`s (count at `slot`, offset at `slot + 8`
/// relative to the header end). Empty when absent or out of range.
fn read_u32_slot(bytes: &[u8], slot: usize) -> Vec<u32> {
    let (Ok(count), Ok(offset)) = (u32_at(bytes, slot), i64_at(bytes, slot + 8)) else {
        return Vec::new();
    };
    let count = count as usize;
    if count == 0 || offset < 0 {
        return Vec::new();
    }
    let data = HEADER_SIZE + offset as usize;
    if count > (1 << 20) || data + count * 4 > bytes.len() {
        return Vec::new();
    }
    (0..count).filter_map(|i| u32_at(bytes, data + i * 4).ok()).collect()
}

/// Read the texture animations (`SLOT_TEXTURE_ANIMATIONS`).
fn read_texture_animations(bytes: &[u8]) -> Result<Vec<TextureAnimation>> {
    if u32_at(bytes, SLOT_TEXTURE_ANIMATIONS)? == 0 {
        return Ok(Vec::new());
    }
    let (count, data) =
        resolve_array(bytes, SLOT_TEXTURE_ANIMATIONS, HEADER_SIZE, TEXTURE_ANIMATION_RECORD_SIZE)?;
    let nested = data + align_up_16(count * TEXTURE_ANIMATION_RECORD_SIZE);
    (0..count)
        .map(|i| {
            let r = data + i * TEXTURE_ANIMATION_RECORD_SIZE;
            Ok(TextureAnimation {
                bone: u32_at(bytes, r)?,
                scale: read_half3_track(bytes, nested, r + 0x08)?,
                rotation: read_quat_track(bytes, nested, r + 0x38)?,
                translation: read_vec3_track(bytes, nested, r + 0x68)?,
            })
        })
        .collect()
}

/// Read the bone map (`SLOT_BONE_IDS`): the submeshes' palettes of real indices
/// into [`Model::bones`], one after another. Empty when absent.
fn read_bone_map(bytes: &[u8]) -> Result<Vec<u16>> {
    let count = u32_at(bytes, SLOT_BONE_IDS)? as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let offset = i64_at(bytes, SLOT_BONE_IDS + 8)?;
    if offset < 0 {
        return Ok(Vec::new());
    }
    let data = HEADER_SIZE + offset as usize;
    if data + count * 2 > bytes.len() {
        return Ok(Vec::new());
    }
    let mut map = Vec::with_capacity(count);
    for i in 0..count {
        map.push(u16_at(bytes, data + i * 2)?);
    }
    Ok(map)
}

/// Resolve a packed vertex bone index to a real bone index: map through the palette starting at `palette` in the bone
/// map when there is one, else use it directly, clamping out-of-range to bone 0.
fn resolve_bone(bone_map: &[u16], palette: usize, bone_count: usize, packed: u8) -> u16 {
    let packed = packed as usize;
    if bone_map.is_empty() {
        return if packed < bone_count { packed as u16 } else { 0 };
    }
    match bone_map.get(palette + packed) {
        Some(&b) if (b as usize) < bone_count => b,
        _ => 0,
    }
}

/// Read a track descriptor's key-time array and the byte offset of its values.
/// Returns an empty track (and `0`) when there are no keys or the pointers are
/// out of bounds, so a malformed track degrades to "no animation" rather than
/// failing the whole model.
fn read_track_header(
    bytes: &[u8],
    nested: usize,
    desc: usize,
    value_size: usize,
) -> Result<(Vec<u32>, usize)> {
    let count = u32_at(bytes, desc)? as usize;
    if count == 0 {
        return Ok((Vec::new(), 0));
    }
    let keys_off = i64_at(bytes, desc + TRACK_KEYS_PTR)?;
    let values_off = i64_at(bytes, desc + TRACK_VALUES_PTR)?;
    if keys_off < 0 || values_off < 0 {
        return Ok((Vec::new(), 0));
    }
    let keys = nested + keys_off as usize;
    let values = nested + values_off as usize;
    if keys + count * 4 > bytes.len() || values + count * value_size > bytes.len() {
        return Ok((Vec::new(), 0));
    }
    let mut times = Vec::with_capacity(count);
    for i in 0..count {
        times.push(u32_at(bytes, keys + i * 4)?);
    }
    Ok((times, values))
}

/// A `Float` track: one `f32` per key.
fn read_f32_track(bytes: &[u8], nested: usize, desc: usize) -> Result<Vec<(u32, f32)>> {
    let (times, values) = read_track_header(bytes, nested, desc, 4)?;
    times.iter().enumerate().map(|(i, &t)| Ok((t, f32_at(bytes, values + i * 4)?))).collect()
}

/// A `Float3` track: three `f32` per key.
fn read_vec3_track(bytes: &[u8], nested: usize, desc: usize) -> Result<Vec<(u32, [f32; 3])>> {
    let (times, values) = read_track_header(bytes, nested, desc, 12)?;
    let mut out = Vec::with_capacity(times.len());
    for (i, &t) in times.iter().enumerate() {
        let at = values + i * 12;
        out.push((
            t,
            [f32_at(bytes, at)?, f32_at(bytes, at + 4)?, f32_at(bytes, at + 8)?],
        ));
    }
    Ok(out)
}

/// A `Half3` track: three IEEE-754 half floats per key (the scale track's
/// format — six bytes per value, not twelve).
fn read_half3_track(bytes: &[u8], nested: usize, desc: usize) -> Result<Vec<(u32, [f32; 3])>> {
    let (times, values) = read_track_header(bytes, nested, desc, 6)?;
    let mut out = Vec::with_capacity(times.len());
    for (i, &t) in times.iter().enumerate() {
        let at = values + i * 6;
        out.push((
            t,
            [
                half_to_f32(u16_le(bytes, at)),
                half_to_f32(u16_le(bytes, at + 2)),
                half_to_f32(u16_le(bytes, at + 4)),
            ],
        ));
    }
    Ok(out)
}

/// A scalar half-float track: one IEEE-754 half per key (a camera's FOV).
fn read_half_track(bytes: &[u8], nested: usize, desc: usize) -> Result<Vec<(u32, f32)>> {
    let (times, values) = read_track_header(bytes, nested, desc, 2)?;
    Ok(times
        .iter()
        .enumerate()
        .map(|(i, &t)| (t, half_to_f32(u16_le(bytes, values + i * 2))))
        .collect())
}

/// A `Quaternion16` track: four `int16` per key, each scaled by [`ROTATION_SCALE`].
fn read_quat_track(bytes: &[u8], nested: usize, desc: usize) -> Result<Vec<(u32, [f32; 4])>> {
    let (times, values) = read_track_header(bytes, nested, desc, 8)?;
    let mut out = Vec::with_capacity(times.len());
    for (i, &t) in times.iter().enumerate() {
        let at = values + i * 8;
        out.push((
            t,
            [
                i16_at(bytes, at)? as f32 * ROTATION_SCALE,
                i16_at(bytes, at + 2)? as f32 * ROTATION_SCALE,
                i16_at(bytes, at + 4)? as f32 * ROTATION_SCALE,
                i16_at(bytes, at + 6)? as f32 * ROTATION_SCALE,
            ],
        ));
    }
    Ok(out)
}

/// The first `u32` of each of header slot `0x0F0`'s records ([`Model::flags_0f0`]).
fn read_flags_0f0(bytes: &[u8]) -> Result<Vec<u32>> {
    let (n, at) = resolve_array(bytes, SLOT_0F0, HEADER_SIZE, RECORD_0F0_SIZE)?;
    (0..n).map(|i| u32_at(bytes, at + i * RECORD_0F0_SIZE)).collect()
}

/// Header slot `0x0F0`'s records ([`RenderState`]).
fn read_render_states(bytes: &[u8]) -> Result<Vec<RenderState>> {
    let (n, at) = resolve_array(bytes, SLOT_0F0, HEADER_SIZE, RECORD_0F0_SIZE)?;
    let nested = at + align_up_16(n * RECORD_0F0_SIZE);
    let bytes_track = |desc| byte_track(bytes, nested, desc);
    let colour_track = |desc| packed_track(bytes, nested, desc);
    (0..n)
        .map(|i| {
            let r = at + i * RECORD_0F0_SIZE;
            Ok(RenderState {
                flags: u16_at(bytes, r)?,
                parent: u16_at(bytes, r + 2)?,
                bone: u16_at(bytes, r + 4)?,
                colour: colour_track(r + 0x08),
                add: colour_track(r + 0x20),
                scalar_38: bytes_track(r + 0x38),
                scalar_50: bytes_track(r + 0x50),
                scalar_68: bytes_track(r + 0x68),
                visible: bytes_track(r + 0x80),
                colour_98: colour_track(r + 0x98),
                value_b0: f32_at(bytes, r + 0xB0)?,
            })
        })
        .collect()
}

/// A track of bytes, empty when it cannot be read.
fn byte_track(bytes: &[u8], nested: usize, desc: usize) -> Vec<(u32, u8)> {
    let Ok((times, values)) = read_track_header(bytes, nested, desc, 1) else { return Vec::new() };
    times.iter().enumerate().filter_map(|(i, &t)| Some((t, *bytes.get(values + i)?))).collect()
}

/// A track of packed colours, empty when it cannot be read.
fn packed_track(bytes: &[u8], nested: usize, desc: usize) -> Vec<(u32, [u8; 4])> {
    let Ok((times, values)) = read_track_header(bytes, nested, desc, 4) else { return Vec::new() };
    let at = |i: usize| bytes.get(values + i * 4..values + i * 4 + 4).map(|b| [b[0], b[1], b[2], b[3]]);
    times.iter().enumerate().filter_map(|(i, &t)| Some((t, at(i)?))).collect()
}

/// The header's own render state ([`Model::overlay`]).
fn read_overlay(bytes: &[u8]) -> Option<Box<RenderState>> {
    let overlay = RenderState {
        colour: packed_track(bytes, HEADER_SIZE, 0x100),
        add: packed_track(bytes, HEADER_SIZE, 0x118),
        scalar_38: byte_track(bytes, HEADER_SIZE, 0x130),
        scalar_50: byte_track(bytes, HEADER_SIZE, 0x148),
        colour_98: packed_track(bytes, HEADER_SIZE, 0x160),
        value_b0: f32_at(bytes, 0x178).ok()?,
        ..RenderState::default()
    };
    (!overlay.changes_nothing() || overlay.value_b0 != 0.0).then(|| Box::new(overlay))
}

/// Header slot `0x560`'s records ([`Skin`]).
fn read_skins(bytes: &[u8]) -> Result<Vec<Skin>> {
    let (n, at) = resolve_array(bytes, SLOT_SKINS, HEADER_SIZE, SKIN_RECORD_SIZE)?;
    let nested = at + align_up_16(n * SKIN_RECORD_SIZE);
    let texture = |i: u16| (i != 0xFFFF).then_some(usize::from(i));
    let bytes4 = |desc: usize| -> Result<Vec<(u32, [u8; 4])>> {
        let (times, values) = read_track_header(bytes, nested, desc, 4)?;
        Ok(times.iter().zip(bytes[values..].as_chunks::<4>().0).map(|(&t, &b)| (t, b)).collect())
    };
    let signed = |desc| Ok(bytes4(desc)?.into_iter().map(|(t, b)| (t, b.map(|b| b as i8))).collect());
    (0..n)
        .map(|i| {
            let r = at + i * SKIN_RECORD_SIZE;
            let (times, rows) = read_track_header(bytes, nested, r + 0x40, 2)?;
            Ok(Skin {
                mask: texture(u16_at(bytes, r + 0x04)?),
                kind: u16_at(bytes, r + 0x06)?,
                ramp: texture(u16_at(bytes, r + 0x0A)?),
                scope: u16_at(bytes, r + 0x0C)?,
                flags: u16_at(bytes, r + 0x12)?,
                group: u16_at(bytes, r + 0x14)?,
                blend: u16_at(bytes, r + 0x16)?,
                value: read_half_track(bytes, nested, r + 0x28)?,
                row: times.iter().enumerate().map(|(i, &t)| (t, u16_le(bytes, rows + i * 2))).collect(),
                colour: bytes4(r + 0x58)?,
                channels: signed(r + 0x70)?,
                scale: signed(r + 0x88)?,
            })
        })
        .collect()
}

/// Read the lights (slot `0x318`). One of an unknown kind or on a bone that is out of range is skipped with a warning.
fn read_lights(bytes: &[u8], bone_count: usize) -> Result<Vec<Light>> {
    if u32_at(bytes, SLOT_LIGHTS)? == 0 {
        return Ok(Vec::new());
    }
    let (count, data) = resolve_array(bytes, SLOT_LIGHTS, HEADER_SIZE, LIGHT_RECORD_SIZE)?;
    let nested = data + align_up_16(count * LIGHT_RECORD_SIZE);
    let mut lights = Vec::with_capacity(count);
    for i in 0..count {
        let r = data + i * LIGHT_RECORD_SIZE;
        let bone = usize::from(u16_at(bytes, r + 0x02)?);
        let kind = match u16_at(bytes, r)? {
            0 => LightKind::Point,
            1 => LightKind::Cone,
            2 => LightKind::Pyramid,
            3 => LightKind::Cylinder,
            4 => LightKind::Box,
            kind => {
                log::warn!("m3: light {i} is of unknown kind {kind}; skipped");
                continue;
            }
        };
        if bone >= bone_count {
            log::warn!("m3: light {i} sits on bone {bone} of {bone_count}; skipped");
            continue;
        }
        let half = |at: usize| read_half_track(bytes, nested, r + at);
        let packed = |at: usize| -> Result<Vec<(u32, [u8; 4])>> {
            let (times, values) = read_track_header(bytes, nested, r + at, 4)?;
            Ok(times.iter().zip(bytes[values..].as_chunks::<4>().0).map(|(&t, &b)| (t, b)).collect())
        };
        let texture = |at: usize| u16_at(bytes, r + at).map(|t| (t != 0xFFFF).then_some(usize::from(t)));
        lights.push(Light {
            kind,
            bone,
            masks: [texture(0x06)?, texture(0x08)?],
            tip: half(0x10)?,
            slant: [half(0x28)?, half(0x40)?],
            ambient: packed(0x58)?,
            colour: packed(0x70)?,
            intensity: half(0x88)?,
            edge: [half(0xA0)?, half(0xB8)?, half(0xD0)?, half(0xE8)?],
            near: [half(0x100)?, half(0x118)?],
            far: [half(0x130)?, half(0x148)?],
        });
    }
    Ok(lights)
}

/// The first geometry record's mesh spawn tables ([`SpawnTables`]).
fn read_spawn_tables(bytes: &[u8]) -> Result<SpawnTables> {
    let (count, geometry) = resolve_array(bytes, SLOT_GEOMETRY, HEADER_SIZE, GEOMETRY_RECORD_SIZE)?;
    let nested = geometry + align_up_16(GEOMETRY_RECORD_SIZE * count);
    let u32s = |slot: usize| -> Result<Vec<u32>> {
        let (n, at) = resolve_array(bytes, geometry + slot, nested, 4)?;
        (0..n).map(|i| u32_at(bytes, at + i * 4)).collect()
    };
    let (n, at) = resolve_array(bytes, geometry + GEO_SPAWN_AREAS, nested, 2)?;
    let area = (0..n).map(|i| u16_at(bytes, at + i * 2).map(half_to_f32)).collect::<Result<_>>()?;
    Ok(SpawnTables {
        first_vertex: u32s(GEO_SPAWN_VERTICES)?,
        area,
        first_triangle: u32s(GEO_SPAWN_TRIANGLES)?,
    })
}

fn read_geometry(
    bytes: &[u8],
    material_count: usize,
    bone_map: &[u16],
    bone_count: usize,
) -> Result<(Vec<Vertex>, Vec<u32>, Vec<Submesh>)> {
    let (geometry_count, geometry) =
        resolve_array(bytes, SLOT_GEOMETRY, HEADER_SIZE, GEOMETRY_RECORD_SIZE)?;
    if geometry_count == 0 {
        return Ok((Vec::new(), Vec::new(), Vec::new()));
    }
    // WildStar models used here carry a single geometry record.
    let nested = geometry + align_up_16(GEOMETRY_RECORD_SIZE * geometry_count);
    if nested > bytes.len() {
        return Err(M3Error::Malformed("geometry nested base out of bounds".into()));
    }

    let vertex_count = u32_at(bytes, geometry + GEO_VERTEX_COUNT)? as usize;
    let index_count = u32_at(bytes, geometry + GEO_INDEX_COUNT)? as usize;
    let stride = bytes[geometry + GEO_STRIDE] as usize;
    let index_width = bytes[geometry + GEO_INDEX_SIZE] as usize;
    let mask = u16_at(bytes, geometry + GEO_SLOT_MASK)? as usize;

    // Some models (sky placeholders, metadata-only props) carry a geometry
    // record with no vertices. That's a valid empty mesh, not a parse error.
    if vertex_count == 0 || stride == 0 || mask == 0 {
        return Ok((Vec::new(), Vec::new(), Vec::new()));
    }

    // Decode the vertex field table from the slot mask.
    let mut fields = [Field {
        ty: FieldType::Other(0),
        offset: None,
    }; SLOT_COUNT];
    for slot in 0..SLOT_COUNT {
        if mask & (1 << slot) != 0 {
            fields[slot] = Field {
                ty: FieldType::from_u8(bytes[geometry + GEO_TYPES + slot]),
                offset: Some(bytes[geometry + GEO_OFFSETS + slot] as usize),
            };
        }
    }
    // When only one UV stream is present but two are requested, alias UV1 to UV0.
    if mask & 0x300 == 0x100 {
        fields[SLOT_UV1] = fields[SLOT_UV0];
    }

    if fields[SLOT_POSITION].offset.is_none() {
        return Err(M3Error::Malformed("vertex format declares no position".into()));
    }

    if std::env::var("OPENSTAR_M3_FIELDS").is_ok() {
        eprintln!("  stride={stride} mask={mask:#06x} vcount={vertex_count}");
        for slot in 0..SLOT_COUNT {
            if mask & (1 << slot) != 0 {
                eprintln!(
                    "    slot {slot}: type {:?} @ off {:?}",
                    fields[slot].ty, fields[slot].offset
                );
            }
        }
    }

    let (vertex_bytes, vertex_data) = resolve_array(bytes, geometry + GEO_VERTEX_BLOB, nested, 1)?;
    let (index_bytes, index_data) = resolve_array(bytes, geometry + GEO_INDEX_BLOB, nested, 1)?;

    if stride == 0 || vertex_count * stride > vertex_bytes {
        return Err(M3Error::Malformed("vertices do not fit the vertex blob".into()));
    }
    if index_count != 0 && index_width != 2 && index_width != 4 {
        return Err(M3Error::Malformed("index width is neither 2 nor 4".into()));
    }
    if index_count * index_width > index_bytes {
        return Err(M3Error::Malformed("indices do not fit the index blob".into()));
    }

    // Decode every vertex once into the shared buffer.
    let pos = fields[SLOT_POSITION];
    let normal = fields[SLOT_NORMAL];
    let tangent = fields[SLOT_TANGENT];
    let bitangent = fields[SLOT_BITANGENT];
    let uv0 = fields[SLOT_UV0];
    let uv1 = fields[SLOT_UV1];
    let bone_idx = fields[SLOT_BONE_INDICES];
    let bone_wt = fields[SLOT_BONE_WEIGHTS];
    let colour = fields[SLOT_COLOUR];
    let blend_weights = fields[SLOT_BLEND_WEIGHTS];
    // A mesh with no index field still hangs on a bone: its submeshes' palettes hold the one bone it follows (all 10,902
    // such models of the archives, `ARCHITECTURE.md` "Bone palettes").
    let skinned = bone_count != 0;

    let mut vertices = Vec::with_capacity(vertex_count);
    for i in 0..vertex_count {
        let v = &bytes[vertex_data + i * stride..vertex_data + (i + 1) * stride];
        let position = read_position(v, pos)?;
        let n = match normal.offset {
            Some(o) => decode_oct(v, o),
            None => [0.0, 1.0, 0.0],
        };
        let oct_or_zero = |f: Field| match (f.ty, f.offset) {
            (FieldType::PackedOct2, Some(o)) => decode_oct(v, o),
            _ => [0.0; 3],
        };
        let t0 = match uv0.offset {
            Some(o) => read_half2(v, o),
            None => [0.0, 0.0],
        };
        let t1 = match uv1.offset {
            Some(o) => read_half2(v, o),
            None => t0,
        };
        vertices.push(Vertex {
            position,
            normal: n,
            tangent: oct_or_zero(tangent),
            bitangent: oct_or_zero(bitangent),
            uv0: t0,
            uv1: t1,
            // Set from the submeshes below, which hold the bone palettes.
            bone_indices: [0; 4],
            bone_weights: [1.0, 0.0, 0.0, 0.0],
            colour: read_bgra4(v, colour).unwrap_or([128, 128, 128, 255]),
            blend_weights: read_bgra4(v, blend_weights).unwrap_or([255, 0, 0, 0]),
            sway: fields[SLOT_SWAY].offset.and_then(|o| v.get(o)).copied().unwrap_or(0),
        });
    }

    // Decode the index buffer.
    let mut indices = Vec::with_capacity(index_count);
    for i in 0..index_count {
        let at = index_data + i * index_width;
        let idx = if index_width == 2 {
            u16_at(bytes, at)? as u32
        } else {
            u32_at(bytes, at)?
        };
        indices.push(idx);
    }

    let skin = |vertices: &mut [Vertex], first: usize, count: usize, palette: usize| {
        for (i, vertex) in vertices.iter_mut().enumerate().skip(first).take(count) {
            let v = &bytes[vertex_data + i * stride..vertex_data + (i + 1) * stride];
            (vertex.bone_indices, vertex.bone_weights) =
                read_skin(v, bone_idx.offset, bone_wt.offset, bone_map, palette, bone_count);
        }
    };

    // Decode submeshes (draw ranges + material link), each skinning its vertices.
    let (submesh_count, submesh_data) =
        resolve_array(bytes, geometry + GEO_SUBMESHES, nested, SUBMESH_RECORD_SIZE)?;
    let mut submeshes = Vec::with_capacity(submesh_count);
    for i in 0..submesh_count {
        let r = submesh_data + i * SUBMESH_RECORD_SIZE;
        let material_raw = i16_at(bytes, r + 0x16)?;
        let material = if material_raw >= 0 && (material_raw as usize) < material_count {
            Some(material_raw as usize)
        } else {
            None
        };
        if skinned {
            let (first, count) = (u32_at(bytes, r + 0x04)? as usize, u32_at(bytes, r + 0x0C)? as usize);
            skin(&mut vertices, first, count, u16_at(bytes, r + SUBMESH_BONE_PALETTE)? as usize);
        }
        submeshes.push(Submesh {
            start_index: u32_at(bytes, r)?,
            start_vertex: u32_at(bytes, r + 0x04)?,
            index_count: u32_at(bytes, r + 0x08)?,
            vertex_count: u32_at(bytes, r + 0x0C)?,
            material,
            group_id: bytes.get(r + 0x1E).map(|&b| b as i8).unwrap_or(-1),
            anatomy_id: i16_at(bytes, r + 0x22)?,
            over_part: u16_at(bytes, r + 0x24)? != 0,
            part_rank: u16_at(bytes, r + 0x26)?,
            field_18: u16_at(bytes, r + 0x18)?,
            geoset_id: u16_at(bytes, r + 0x1E)?,
            flags: bytes.get(r + 0x38).copied().unwrap_or(0),
            queries: bytes.get(r + 0x39).copied().unwrap_or(0),
            uv_animations: [
                u16_at(bytes, r + 0x30)?,
                u16_at(bytes, r + 0x32)?,
                u16_at(bytes, r + 0x34)?,
                u16_at(bytes, r + 0x36)?,
            ],
            layer_uv_sets: [
                u16_at(bytes, r + 0x28)?,
                u16_at(bytes, r + 0x2A)?,
                u16_at(bytes, r + 0x2C)?,
                u16_at(bytes, r + 0x2E)?,
            ],
            skin: match u16_at(bytes, r + 0x1C)? {
                0xFFFF => None,
                i => Some(usize::from(i)),
            },
        });
    }

    // Fall back to a single whole-buffer submesh if the file declares none.
    if submeshes.is_empty() && index_count >= 3 {
        if skinned {
            skin(&mut vertices, 0, vertex_count, 0);
        }
        submeshes.push(Submesh {
            start_index: 0,
            index_count: index_count as u32,
            start_vertex: 0,
            vertex_count: vertex_count as u32,
            material: None,
            group_id: -1,
            anatomy_id: 0,
            over_part: false,
            part_rank: 0,
            field_18: 0xFFFF,
            geoset_id: 0xFFFF,
            flags: 0,
            queries: 0,
            uv_animations: [0xFFFF; 4],
            layer_uv_sets: [0; 4],
            skin: None,
        });
    }

    Ok((vertices, indices, submeshes))
}

/// A `Bytes4` field's four bytes, or `None` when the field is absent, of another
/// type, or runs past the vertex.
/// A 4-byte field read the way the client's input layouts bind it: every
/// 4-byte vertex element of the model declarations (`COLOR0..4`,
/// `BLENDWEIGHT`, `BLENDINDICES`) uses format index 0 of the DXGI table at
/// `0x140ae7d28`, `B8G8R8A8_UNORM` (0x57; declarations built in
/// `FUN_140276670` from `PTR_DAT_140c38350`, vertex classes 7–9). The shader's
/// x is byte 2 and z is byte 0, so this returns `[b2, b1, b0, b3]`. That the
/// client copies these bytes unchanged into its repacked GPU vertex is
/// **PROVISIONAL** (the repack is not traced), but the login nebula and
/// plasma weights only make sense this way round.
fn read_bgra4(vertex: &[u8], field: Field) -> Option<[u8; 4]> {
    if field.ty != FieldType::Bytes4 {
        return None;
    }
    let o = field.offset?;
    vertex.get(o..o + 4).map(|b| [b[2], b[1], b[0], b[3]])
}

fn read_position(vertex: &[u8], field: Field) -> Result<[f32; 3]> {
    let at = field
        .offset
        .ok_or_else(|| M3Error::Malformed("missing position offset".into()))?;
    match field.ty {
        FieldType::Float3 => Ok([
            f32_at(vertex, at)?,
            f32_at(vertex, at + 4)?,
            f32_at(vertex, at + 8)?,
        ]),
        // Fixed3 (and any other encoding we treat as fixed): int16 * 1/1024.
        _ => Ok([
            i16_at(vertex, at)? as f32 * POSITION_SCALE,
            i16_at(vertex, at + 2)? as f32 * POSITION_SCALE,
            i16_at(vertex, at + 4)? as f32 * POSITION_SCALE,
        ]),
    }
}

pub(crate) fn read_half2(vertex: &[u8], at: usize) -> [f32; 2] {
    [
        half_to_f32(u16_le(vertex, at)),
        half_to_f32(u16_le(vertex, at + 2)),
    ]
}

/// Decode an octahedron-packed unit normal (two bytes).
pub(crate) fn decode_oct(vertex: &[u8], at: usize) -> [f32; 3] {
    let mut u = vertex[at] as f32 * WEIGHT_SCALE * 2.0 - 1.0;
    let mut v = vertex[at + 1] as f32 * WEIGHT_SCALE * 2.0 - 1.0;
    let z = 1.0 - (u.abs() + v.abs());
    if z < 0.0 {
        let su = if u >= 0.0 { 1.0 } else { -1.0 };
        let sv = if v >= 0.0 { 1.0 } else { -1.0 };
        let folded = su * (1.0 - v.abs());
        v = sv * (1.0 - u.abs());
        u = folded;
    }
    let len = (u * u + v * v + z * z).sqrt();
    if len > 0.0 {
        [u / len, v / len, z / len]
    } else {
        [0.0, 1.0, 0.0]
    }
}

/// Read a UTF-16LE string from a slot descriptor at `array_at` relative to
/// `nested`, trimming at the first NUL.
pub(crate) fn read_utf16(bytes: &[u8], nested: usize, array_at: usize) -> Result<String> {
    let count = u32_at(bytes, array_at)? as usize;
    let offset = i64_at(bytes, array_at + 8)?;
    if count == 0 || offset < 0 {
        return Ok(String::new());
    }
    let data = nested + offset as usize;
    if data + count * 2 > bytes.len() {
        return Ok(String::new());
    }
    let mut units = Vec::with_capacity(count);
    for i in 0..count {
        let u = u16_le(bytes, data + i * 2);
        if u == 0 {
            break;
        }
        units.push(u);
    }
    Ok(String::from_utf16_lossy(&units))
}

// --- IEEE-754 half-precision -> single ---------------------------------------

fn half_to_f32(h: u16) -> f32 {
    let sign = (h >> 15) & 1;
    let exp = (h >> 10) & 0x1F;
    let mant = h & 0x3FF;
    let sign_f = if sign == 1 { -1.0 } else { 1.0 };
    match exp {
        0 => sign_f * (mant as f32) * 2f32.powi(-24),
        0x1F => {
            if mant == 0 {
                sign_f * f32::INFINITY
            } else {
                f32::NAN
            }
        }
        _ => sign_f * (1.0 + mant as f32 / 1024.0) * 2f32.powi(exp as i32 - 15),
    }
}

// --- little-endian readers ----------------------------------------------------

pub(crate) fn u16_le(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

pub(crate) fn u16_at(b: &[u8], at: usize) -> Result<u16> {
    b.get(at..at + 2)
        .map(|s| u16::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| M3Error::Malformed(format!("read past end at 0x{at:X}")))
}

fn i16_at(b: &[u8], at: usize) -> Result<i16> {
    b.get(at..at + 2)
        .map(|s| i16::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| M3Error::Malformed(format!("read past end at 0x{at:X}")))
}

pub(crate) fn u32_at(b: &[u8], at: usize) -> Result<u32> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| M3Error::Malformed(format!("read past end at 0x{at:X}")))
}

pub(crate) fn i64_at(b: &[u8], at: usize) -> Result<i64> {
    b.get(at..at + 8)
        .map(|s| i64::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| M3Error::Malformed(format!("read past end at 0x{at:X}")))
}

pub(crate) fn f32_at(b: &[u8], at: usize) -> Result<f32> {
    b.get(at..at + 4)
        .map(|s| f32::from_le_bytes(s.try_into().unwrap()))
        .ok_or_else(|| M3Error::Malformed(format!("read past end at 0x{at:X}")))
}

#[cfg(test)]
mod tests {

    fn layer(sources: [u32; 5], gates: [u32; 5], values: [Option<f32>; 5]) -> MaterialLayer {
        MaterialLayer {
            texture_a: None,
            texture_b: None,
            sources,
            gates,
            channel_values: values,
            glow_colour: None,
            channel_tracks: Default::default(),
            glow_colour_track: Vec::new(),
            extra_values: [None; 4],
            uv_mode: 3,
            surface: 0,
        }
    }

    #[test]
    fn channel_selectors_follow_source_and_gate() {
        // CharacterCreation_BG_001.m3 material 4, layer 0: opacity from the
        // inverted normal-map red, gated by 0.2; glow from the colour alpha,
        // ungated; height has no track, so it keeps its initial 1.
        let l = layer([0, 6, 0, 1, 0], [0, 1, 0, 0, 0], [None, Some(0.2), Some(0.0), Some(0.01), None]);
        assert_eq!(l.channel_selector(0), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(l.channel_selector(1), [0.0, 0.0, -0.2, 0.2]);
        assert_eq!(l.channel_selector(2), [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(l.channel_selector(3), [1.0, 0.0, 0.0, 0.0]);
        // A constant source carries its value in w.
        let c = layer([0; 5], [0; 5], [Some(0.5); 5]);
        assert_eq!(c.channel_selector(4), [0.0, 0.0, 0.0, 0.5]);
    }

    #[test]
    fn combine_family_and_texture_bits_follow_the_client() {
        let textured = layer([0, 1, 0, 0, 0], [0; 5], [None; 5]);
        let constant = layer([0; 5], [0; 5], [None; 5]);
        let material = |combine, layers: Vec<MaterialLayer>| Material { layers, type_id: 0, flags: 0, blend: 4, combine, light_ids: [0; 2] };
        // Modes 6 and 7 share family 6; out-of-range modes fall back to 0.
        assert_eq!(material(7, vec![]).combine_family(), 6);
        assert_eq!(material(11, vec![]).combine_family(), 8);
        assert_eq!(material(12, vec![]).combine_family(), 0);
        // Layer 1's bit needs a family above 0, layers 2-3 one above 5.
        let four = vec![textured.clone(), textured.clone(), textured.clone(), constant.clone()];
        let m = material(0, four.clone());
        assert!(m.layer_reads_textures(0) && !m.layer_reads_textures(1));
        let m = material(4, four.clone());
        assert!(m.layer_reads_textures(1) && !m.layer_reads_textures(2));
        let m = material(6, four);
        assert!(m.layer_reads_textures(2) && !m.layer_reads_textures(3));
    }
    use super::*;

    #[test]
    fn focus_heights_are_read_along_the_timeline() {
        // A Granok male's first keys: a stand, then a sequence that lifts it.
        let far = vec![(1667, 2.2449), (147_667, 2.2449), (150_000, 2.5108)];
        let focus = FocusHeights { near: vec![(1667, 2.7326)], far };
        assert_eq!(focus.at(0.0), [Some(2.7326), Some(2.2449)]);
        assert_eq!(focus.at(100_000.0), [Some(2.7326), Some(2.2449)]);
        let [_, Some(between)] = focus.at(148_833.5) else { panic!() };
        assert!((between - 2.37785).abs() < 1e-4, "{between}");
        assert_eq!(focus.at(9.0e6), [Some(2.7326), Some(2.5108)]);
        assert_eq!(FocusHeights::default().at(0.0), [None, None]);
    }

    fn write_u16(b: &mut [u8], at: usize, v: u16) {
        b[at..at + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn write_i16(b: &mut [u8], at: usize, v: i16) {
        b[at..at + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn write_u32(b: &mut [u8], at: usize, v: u32) {
        b[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn write_i64(b: &mut [u8], at: usize, v: i64) {
        b[at..at + 8].copy_from_slice(&v.to_le_bytes());
    }
    fn write_f32(b: &mut [u8], at: usize, v: f32) {
        b[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }

    #[test]
    fn spawn_tables_are_read_from_the_geometry_record() {
        let nested = HEADER_SIZE + align_up_16(GEOMETRY_RECORD_SIZE);
        let mut buf = vec![0u8; nested + 64];
        write_u32(&mut buf, SLOT_GEOMETRY, 1);
        write_i64(&mut buf, SLOT_GEOMETRY + 8, 0);
        let g = HEADER_SIZE;
        // Two submeshes: vertices 0, 40, 90; triangles 0, 2, 3 with running areas 0, 0.25, 0.5, 1.
        for (slot, count, at) in [(GEO_SPAWN_VERTICES, 3, 0), (GEO_SPAWN_AREAS, 4, 16), (GEO_SPAWN_TRIANGLES, 3, 32)] {
            write_u32(&mut buf, g + slot, count);
            write_i64(&mut buf, g + slot + 8, at);
        }
        for (i, v) in [0u32, 40, 90].into_iter().enumerate() {
            write_u32(&mut buf, nested + i * 4, v);
        }
        for (i, h) in [0x0000u16, 0x3400, 0x3800, 0x3C00].into_iter().enumerate() {
            write_u16(&mut buf, nested + 16 + i * 2, h);
        }
        for (i, t) in [0u32, 2, 3].into_iter().enumerate() {
            write_u32(&mut buf, nested + 32 + i * 4, t);
        }
        let t = read_spawn_tables(&buf).unwrap();
        assert_eq!(t.first_vertex, [0, 40, 90]);
        assert_eq!(t.area, [0.0, 0.25, 0.5, 1.0]);
        assert_eq!(t.first_triangle, [0, 2, 3]);
    }

    #[test]
    fn half_decode_matches_known_values() {
        assert_eq!(half_to_f32(0x0000), 0.0);
        assert_eq!(half_to_f32(0x3C00), 1.0);
        assert_eq!(half_to_f32(0x4000), 2.0);
        assert_eq!(half_to_f32(0xC000), -2.0);
        assert_eq!(half_to_f32(0x3800), 0.5);
    }

    #[test]
    fn oct_decode_cardinal_directions() {
        // (128,128) -> near +Z up
        let n = decode_oct(&[128, 128], 0);
        assert!(n[2] > 0.99, "expected +Z, got {n:?}");
    }

    #[test]
    fn resolve_bone_maps_through_bone_map() {
        // With a map, a packed index selects map[packed]; out-of-range → 0.
        let map = [7u16, 3, 9];
        assert_eq!(resolve_bone(&map, 0, 10, 0), 7);
        assert_eq!(resolve_bone(&map, 0, 10, 1), 3);
        assert_eq!(resolve_bone(&map, 0, 10, 5), 0); // packed past the map
        assert_eq!(resolve_bone(&map, 0, 5, 2), 0); // map[2]=9 >= bone_count 5
        // A later submesh's palette starts further in.
        assert_eq!(resolve_bone(&map, 1, 10, 0), 3);
        assert_eq!(resolve_bone(&map, 1, 10, 2), 0);
        // Without a map, the packed index is used directly (clamped).
        assert_eq!(resolve_bone(&[], 0, 4, 2), 2);
        assert_eq!(resolve_bone(&[], 0, 4, 9), 0);
    }

    #[test]
    fn read_skin_decodes_indices_and_weights() {
        // vertex layout: bone indices at 0..4, weights at 4..8.
        let vertex = [1u8, 0, 2, 0, 230, 25, 0, 0];
        let map = [10u16, 11, 12, 13];
        let (idx, wt) = read_skin(&vertex, Some(0), Some(4), &map, 0, 16);
        assert_eq!(idx, [11, 10, 12, 10]);
        assert!((wt[0] - 230.0 / 255.0).abs() < 1e-6);
        assert!((wt[1] - 25.0 / 255.0).abs() < 1e-6);
        assert_eq!(wt[2], 0.0);

        // No weight field: rigid to the first bone.
        let (_, wt2) = read_skin(&vertex, Some(0), None, &map, 0, 16);
        assert_eq!(wt2, [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn rejects_short_and_bad_signature() {
        assert!(matches!(Model::parse(&[0u8; 8]), Err(M3Error::TooShort(_))));
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0] = b'X';
        assert!(matches!(Model::parse(&buf), Err(M3Error::BadSignature)));
    }

    #[test]
    fn accepts_empty_geometry_header() {
        // Valid signature + version, all tables empty -> an empty model.
        let mut buf = vec![0u8; HEADER_SIZE];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        let model = Model::parse(&buf).expect("empty model parses");
        assert!(model.vertices.is_empty());
        assert!(model.submeshes.is_empty());
        assert!(model.bones.is_empty());
        assert!(model.animations.is_empty());
    }

    #[test]
    fn parses_a_collision_record() {
        // One record: a tree, three vertices, one triangle, one leaf node,
        // laid out as the client's FUN_14030aab0 reads it.
        let (mut buf, rec) = model_with_bones(0, 0x40 + 16 + 36 + 12 + 20 + 16);
        write_u32(&mut buf, 0x490, 1);
        write_i64(&mut buf, 0x498, (rec - HEADER_SIZE) as i64);
        let nested = rec + 0x40;
        let arrays = [(1u32, 0i64), (3, 16), (3, 52), (1, 64)];
        for (k, (n, off)) in arrays.iter().enumerate() {
            write_u32(&mut buf, rec + k * 16, *n);
            write_i64(&mut buf, rec + k * 16 + 8, *off);
        }
        write_u32(&mut buf, nested + 8, 3); // tree index count
        write_u16(&mut buf, nested + 12, 0xFFFF);
        write_u16(&mut buf, nested + 14, 2);
        for (i, v) in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 2.0, 0.0]].iter().enumerate() {
            for c in 0..3 {
                write_f32(&mut buf, nested + 16 + i * 12 + c * 4, v[c]);
            }
        }
        for i in 0..3 {
            write_u32(&mut buf, nested + 52 + i * 4, i as u32);
        }
        write_f32(&mut buf, nested + 64, 0.5);
        write_u32(&mut buf, nested + 64 + 8, 3);
        write_f32(&mut buf, 0x4C4, 2.0);

        let model = Model::parse(&buf).expect("parses");
        let mesh = &model.collision[0];
        assert_eq!(model.collision.len(), 1);
        assert_eq!(mesh.trees[0], CollisionTree { first_node: 0, first_index: 0, index_count: 3, geoset_id: 0xFFFF, kind: 2 });
        assert_eq!(mesh.triangle(0), [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 2.0, 0.0]]);
        assert_eq!(mesh.nodes[0], CollisionNode { split: 0.5, first_index: 0, index_count: 3, left: 0, right: 0 });
        assert_eq!(model.collision_max, [0.0, 2.0, 0.0]);
    }

    /// Real props (needs game data): every collision mesh parses, spans the
    /// header's collision bounds and its node ranges cover the indices.
    #[test]
    #[ignore]
    fn collision_meshes_match_their_bounds() {
        let Ok(patch) = std::env::var("OPENSTAR_DATA_PATH") else { return };
        let fs = crate::FileSystem::mount(&patch).expect("mount");
        for path in [
            "Art/Prop/Natural/Rock/RoundSmoothThinCracks/PRP_Rock_RoundRock_Large_008.m3",
            "Art/Structure/Model/Building_Kits/Osun/Fort_Kit/PRP_Osun_FortKit_Bridge_A.m3",
        ] {
            let model = Model::parse(&fs.read(&format!("ClientData://{path}")).unwrap()).unwrap();
            let mesh = &model.collision[0];
            assert!(!mesh.is_empty(), "{path}");
            for c in 0..3 {
                let lo = mesh.vertices.iter().map(|v| v[c]).fold(f32::MAX, f32::min);
                let hi = mesh.vertices.iter().map(|v| v[c]).fold(f32::MIN, f32::max);
                assert!((lo - model.collision_min[c]).abs() < 0.5 && (hi - model.collision_max[c]).abs() < 0.5, "{path} axis {c}");
            }
            let covered: u32 = mesh.nodes.iter().map(|n| n.index_count).sum();
            assert_eq!(covered as usize, mesh.indices.len(), "{path}");
        }
    }

    /// A model with `bone_count` bare root bones, plus room past them for the
    /// caller's tables. Returns the buffer and the first free offset.
    fn model_with_bones(bone_count: usize, extra: usize) -> (Vec<u8>, usize) {
        let bone_table = HEADER_SIZE;
        let free = bone_table + align_up_16(bone_count * BONE_RECORD_SIZE);
        let mut buf = vec![0u8; free + extra];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());
        write_u32(&mut buf, SLOT_BONES, bone_count as u32);
        write_i64(&mut buf, SLOT_BONES + 8, 0);
        for i in 0..bone_count {
            write_u16(&mut buf, bone_table + i * BONE_RECORD_SIZE + BONE_PARENT, NO_PARENT);
        }
        (buf, free)
    }

    #[test]
    fn each_submesh_skins_through_its_own_palette() {
        // Five bones and a bone map of two palettes, [1, 2] and [3, 4]; two submeshes of one vertex each, whose
        // packed bytes are the same.
        let (mut buf, map) = model_with_bones(5, 0x400);
        let geometry = map + 0x10;
        let nested = geometry + align_up_16(GEOMETRY_RECORD_SIZE);
        let (vertices, submeshes) = (nested, nested + 0x20);
        write_u32(&mut buf, SLOT_BONE_IDS, 4);
        write_i64(&mut buf, SLOT_BONE_IDS + 8, (map - HEADER_SIZE) as i64);
        for (i, bone) in [1u16, 2, 3, 4].into_iter().enumerate() {
            write_u16(&mut buf, map + i * 2, bone);
        }
        write_u32(&mut buf, SLOT_GEOMETRY, 1);
        write_i64(&mut buf, SLOT_GEOMETRY + 8, (geometry - HEADER_SIZE) as i64);
        write_u32(&mut buf, geometry + GEO_VERTEX_COUNT, 2);
        // A vertex: Fixed3 position, padding, bone indices at 8 and weights at 12.
        buf[geometry + GEO_STRIDE] = 16;
        write_u16(&mut buf, geometry + GEO_SLOT_MASK, 1 | 1 << SLOT_BONE_INDICES | 1 << SLOT_BONE_WEIGHTS);
        for (slot, ty, offset) in [(SLOT_POSITION, 2, 0), (SLOT_BONE_INDICES, 4, 8), (SLOT_BONE_WEIGHTS, 4, 12)] {
            buf[geometry + GEO_TYPES + slot] = ty;
            buf[geometry + GEO_OFFSETS + slot] = offset;
        }
        write_u32(&mut buf, geometry + GEO_VERTEX_BLOB, 32);
        write_i64(&mut buf, geometry + GEO_VERTEX_BLOB + 8, (vertices - nested) as i64);
        write_u32(&mut buf, geometry + GEO_SUBMESHES, 2);
        write_i64(&mut buf, geometry + GEO_SUBMESHES + 8, (submeshes - nested) as i64);
        for i in 0..2 {
            buf[vertices + i * 16 + 8..][..8].copy_from_slice(&[1, 0, 0, 0, 255, 0, 0, 0]);
            let r = submeshes + i * SUBMESH_RECORD_SIZE;
            write_u32(&mut buf, r + 0x04, i as u32);
            write_u32(&mut buf, r + 0x0C, 1);
            write_u16(&mut buf, r + SUBMESH_BONE_PALETTE, i as u16 * 2);
            // The elbow cuff and the palm of `AMR_Arcane_Arcane_002_Gloves_Granok_M.m3`.
            for (at, value) in [(0x22, [20, 22][i]), (0x24, i as u16), (0x26, 5)] {
                write_u16(&mut buf, r + at, value);
            }
        }

        let model = Model::parse(&buf).unwrap();
        assert_eq!(model.submeshes.len(), 2);
        assert_eq!(model.vertices.iter().map(|v| v.bone_indices[0]).collect::<Vec<_>>(), [2, 4]);
        assert_eq!(model.vertices[1].bone_weights, [1.0, 0.0, 0.0, 0.0]);
        let parts = model.submeshes.iter().map(|s| (s.anatomy_id, s.over_part, s.part_rank));
        assert_eq!(parts.collect::<Vec<_>>(), [(20, false, 5), (22, true, 5)]);
    }

    #[test]
    fn a_mesh_without_bone_indices_hangs_on_its_palettes_bone() {
        // As `Esper_Sword_1o5S_02FT_BLU.m3`: no index or weight field, and a palette of the one bone that moves it.
        let (mut buf, map) = model_with_bones(8, 0x400);
        let geometry = map + 0x10;
        let nested = geometry + align_up_16(GEOMETRY_RECORD_SIZE);
        write_u32(&mut buf, SLOT_BONE_IDS, 1);
        write_i64(&mut buf, SLOT_BONE_IDS + 8, (map - HEADER_SIZE) as i64);
        write_u16(&mut buf, map, 7);
        write_u32(&mut buf, SLOT_GEOMETRY, 1);
        write_i64(&mut buf, SLOT_GEOMETRY + 8, (geometry - HEADER_SIZE) as i64);
        write_u32(&mut buf, geometry + GEO_VERTEX_COUNT, 1);
        buf[geometry + GEO_STRIDE] = 16;
        write_u16(&mut buf, geometry + GEO_SLOT_MASK, 1);
        buf[geometry + GEO_TYPES + SLOT_POSITION] = 2;
        write_u32(&mut buf, geometry + GEO_VERTEX_BLOB, 16);
        write_u32(&mut buf, geometry + GEO_SUBMESHES, 1);
        write_i64(&mut buf, geometry + GEO_SUBMESHES + 8, 0x10);
        write_u32(&mut buf, nested + 0x10 + 0x0C, 1);

        let model = Model::parse(&buf).unwrap();
        assert_eq!(model.vertices[0].bone_indices[0], 7);
        assert_eq!(model.vertices[0].bone_weights, [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn a_texture_says_how_it_is_read_outside() {
        use TextureAddress::*;
        // Clamped both ways, repeating both ways, border along V, and border along all three axes.
        let (mut buf, at) = model_with_bones(1, 0x100);
        write_u32(&mut buf, SLOT_TEXTURES, 5);
        write_i64(&mut buf, SLOT_TEXTURES + 8, (at - HEADER_SIZE) as i64);
        for (i, flags) in [0x0, 0x5, 0xD, 0x3F, 0x6].into_iter().enumerate() {
            write_u32(&mut buf, at + i * TEXTURE_RECORD_SIZE + 0x04, flags);
        }
        let address: Vec<_> = Model::parse(&buf).unwrap().textures.iter().map(|t| t.address).collect();
        assert_eq!(address, [[Clamp, Clamp], [Wrap, Wrap], [Wrap, Border], [Border, Border], [Mirror, Wrap]]);
    }

    #[test]
    fn a_models_header_colours_what_it_hangs_on() {
        let (mut buf, at) = model_with_bones(1, 0x100);
        assert!(Model::parse(&buf).unwrap().overlay.is_none());
        // Two colour keys, as `Pulsing_Waves_RED.m3` has 41, their times and values from the header's end.
        write_u32(&mut buf, 0x100, 2);
        write_i64(&mut buf, 0x100 + TRACK_KEYS_PTR, (at - HEADER_SIZE) as i64);
        write_i64(&mut buf, 0x100 + TRACK_VALUES_PTR, (at - HEADER_SIZE + 0x10) as i64);
        write_u32(&mut buf, at + 4, 233);
        write_u32(&mut buf, at + 0x10, 0x00E5_4444);
        write_u32(&mut buf, at + 0x14, 0x00E5_4848);
        let overlay = Model::parse(&buf).unwrap().overlay.unwrap();
        assert_eq!(overlay.colour, [(0, [0x44, 0x44, 0xE5, 0]), (233, [0x48, 0x48, 0xE5, 0])]);
        assert!(overlay.add.is_empty());
    }

    #[test]
    fn a_submesh_takes_the_skins_of_its_group() {
        // A dissolve and a glow of group 0, the same of group 1 with the last one keyed, and one with no mask.
        let (mut buf, at) = model_with_bones(1, 0x400);
        write_u32(&mut buf, SLOT_SKINS, 5);
        write_i64(&mut buf, SLOT_SKINS + 8, (at - HEADER_SIZE) as i64);
        let nested = at + align_up_16(5 * SKIN_RECORD_SIZE);
        for (i, (kind, group, mask)) in [(1, 0, 4), (2, 0, 4), (1, 1, 6), (2, 1, 6), (0, 0, 0xFFFF)].into_iter().enumerate() {
            let r = at + i * SKIN_RECORD_SIZE;
            write_u16(&mut buf, r + 0x04, mask);
            write_u16(&mut buf, r + 0x06, kind);
            write_u16(&mut buf, r + 0x0A, 5);
            write_u16(&mut buf, r + 0x0C, if group == 1 { Skin::OF_GROUP } else { 0 });
            write_u16(&mut buf, r + 0x12, 2);
            write_u16(&mut buf, r + 0x14, group);
            write_u16(&mut buf, r + 0x16, 3);
        }
        let last = at + 3 * SKIN_RECORD_SIZE;
        for (track, values) in [(0x28, 0x10), (0x40, 0x20), (0x58, 0x30), (0x70, 0x40), (0x88, 0x50)] {
            write_u32(&mut buf, last + track, if track == 0x28 { 2 } else { 1 });
            write_i64(&mut buf, last + track + TRACK_VALUES_PTR, values);
        }
        write_u32(&mut buf, nested + 4, 1000);
        write_u16(&mut buf, nested + 0x12, 0x3C00);
        write_u16(&mut buf, nested + 0x20, 1);
        buf[nested + 0x30..][..4].copy_from_slice(&[255, 128, 0, 255]);
        buf[nested + 0x40..][..4].copy_from_slice(&[0, 0, 1, 0]);
        buf[nested + 0x50..][..4].copy_from_slice(&[0xFF, 1, 0, 0]);

        let model = Model::parse(&buf).unwrap();
        assert_eq!(model.skins[3], Skin {
            mask: Some(6), ramp: Some(5), kind: Skin::GLOW, scope: Skin::OF_GROUP, flags: 2, group: 1, blend: 3,
            value: vec![(0, 0.0), (1000, 1.0)], row: vec![(0, 1)], colour: vec![(0, [255, 128, 0, 255])],
            channels: vec![(0, [0, 0, 1, 0])], scale: vec![(0, [-1, 1, 0, 0])],
        });
        assert!(model.skins[0].value.is_empty());
        let submesh = |skin| Submesh {
            start_index: 0, index_count: 3, start_vertex: 0, vertex_count: 3, material: None, group_id: -1, anatomy_id: 0,
            over_part: false, part_rank: 0, field_18: 0xFFFF, geoset_id: 0xFFFF, flags: 0, queries: 0,
            uv_animations: [0xFFFF; 4], layer_uv_sets: [3; 4], skin,
        };
        // One names a skin and takes its whole group with those that cover everything; one that names none takes only
        // these, less those with no mask.
        assert_eq!(model.submesh_skins(&submesh(Some(3))).collect::<Vec<_>>(), [0, 1, 2, 3]);
        assert_eq!(model.submesh_skins(&submesh(None)).collect::<Vec<_>>(), [0, 1]);
        assert_eq!(model.submesh_skins(&submesh(Some(9))).count(), 2);
    }

    #[test]
    fn parses_the_limits_of_a_faces_bones() {
        // The chin of Face_01_Human_M.m3 (bone 31 there), and one of a bone that is not.
        let (mut buf, at) = model_with_bones(3, 512);
        write_u32(&mut buf, SLOT_BONE_LIMITS, 2);
        write_i64(&mut buf, SLOT_BONE_LIMITS + 8, (at - HEADER_SIZE) as i64);
        write_u32(&mut buf, at, 2);
        write_f32(&mut buf, at + 0x04, -0.5);
        write_f32(&mut buf, at + 0x18, 0.5);
        write_f32(&mut buf, at + 0x1C, 0.2618);
        write_f32(&mut buf, at + 0x28, -0.5236);
        write_f32(&mut buf, at + 0x34, 0.6);
        write_f32(&mut buf, at + 0x48, 1.375);
        write_u32(&mut buf, at + BONE_LIMITS_RECORD_SIZE, 3);
        assert_eq!(Model::parse(&buf).unwrap().bone_limits, [BoneLimits {
            bone: 2,
            position: [[-0.5, 0.0, 0.0], [0.0, 0.0, 0.5]],
            rotation: [[0.2618, 0.0, 0.0], [-0.5236, 0.0, 0.0]],
            scale: [[0.6, 0.0, 0.0], [0.0, 0.0, 1.375]],
        }]);
    }

    #[test]
    fn parses_cameras_and_attachments() {
        // Shaped like CharacterCreation_MainScene.m3: camera 7 on a bone with an
        // animated FOV (35° → 30°), plus attachment points such as PropMisc01.
        let (mut buf, cams) = model_with_bones(3, 512);
        write_u32(&mut buf, SLOT_CAMERAS, 2);
        write_i64(&mut buf, SLOT_CAMERAS + 8, (cams - HEADER_SIZE) as i64);
        let nested = cams + align_up_16(2 * CAMERA_RECORD_SIZE);

        write_u16(&mut buf, cams, 7); // id
        write_u16(&mut buf, cams + 2, 2); // bone
        write_f32(&mut buf, cams + 8, 1.7778);
        write_u32(&mut buf, cams + CAMERA_FOV_TRACK, 2);
        write_i64(&mut buf, cams + CAMERA_FOV_TRACK + TRACK_KEYS_PTR, 0);
        write_i64(&mut buf, cams + CAMERA_FOV_TRACK + TRACK_VALUES_PTR, 16);
        write_f32(&mut buf, cams + 0x28, 0.1); // ortho size
        write_f32(&mut buf, cams + 0x2C, 0.01); // near
        write_f32(&mut buf, cams + 0x30, 512.0);
        write_u32(&mut buf, nested, 0);
        write_u32(&mut buf, nested + 4, 1000);
        write_u16(&mut buf, nested + 16, 0x3C00); // 1.0 rad
        write_u16(&mut buf, nested + 18, 0x3800); // 0.5 rad
        // A second camera on a bone the model doesn't have: skipped.
        write_u16(&mut buf, cams + CAMERA_RECORD_SIZE, 6);
        write_u16(&mut buf, cams + CAMERA_RECORD_SIZE + 2, 9);

        let atts = nested + 64;
        write_u32(&mut buf, SLOT_ATTACHMENTS, 3);
        write_i64(&mut buf, SLOT_ATTACHMENTS + 8, (atts - HEADER_SIZE) as i64);
        for (i, (id, bone)) in [(17u16, 1u16), (76, 2), (99, 5)].into_iter().enumerate() {
            write_u16(&mut buf, atts + i * 4, id);
            write_u16(&mut buf, atts + i * 4 + 2, bone);
        }

        let model = Model::parse(&buf).expect("model parses");
        assert_eq!(model.cameras.len(), 1);
        let cam = model.camera(7).expect("camera 7");
        assert_eq!(cam.bone, 2);
        assert_eq!(cam.aspect, 1.7778);
        assert_eq!(cam.fov, vec![(0, 1.0), (1000, 0.5)]);
        assert_eq!((cam.near, cam.far), (0.01, 512.0));
        assert!(!cam.orthographic);
        assert_eq!(cam.ortho_size, 0.1);
        assert_eq!(cam.fov_at(0), Some(1.0));
        assert_eq!(cam.fov_at(500), Some(0.75));
        assert_eq!(cam.fov_at(5000), Some(0.5));
        assert!(model.camera(6).is_none());

        assert_eq!(model.attachments.len(), 2);
        assert_eq!(model.attachment(17), Some(&Attachment { id: 17, bone: 1 }));
        assert_eq!(model.attachment(76).map(|a| a.bone), Some(2));
        assert!(model.attachment(99).is_none());
    }

    #[test]
    fn the_table_by_id_names_an_attachment_that_is_there_twice() {
        // As Cine_NPE_Intro_Dorian__player.m3 has 24, on two bones.
        let (mut buf, at) = model_with_bones(3, 64);
        write_u32(&mut buf, SLOT_ATTACHMENTS, 3);
        write_i64(&mut buf, SLOT_ATTACHMENTS + 8, (at - HEADER_SIZE) as i64);
        for (i, (id, bone)) in [(1u16, 1u16), (0, 0), (1, 2)].into_iter().enumerate() {
            write_u16(&mut buf, at + i * 4, id);
            write_u16(&mut buf, at + i * 4 + 2, bone);
        }
        // Without the table the first stands.
        assert_eq!(Model::parse(&buf).unwrap().attachment(1).map(|a| a.bone), Some(1));
        write_u32(&mut buf, SLOT_ATTACHMENT_BY_ID, 2);
        write_i64(&mut buf, SLOT_ATTACHMENT_BY_ID + 8, (at + 16 - HEADER_SIZE) as i64);
        write_u16(&mut buf, at + 16, 1);
        write_u16(&mut buf, at + 18, 2);
        let model = Model::parse(&buf).unwrap();
        assert_eq!((model.attachments.len(), model.attachment(1).map(|a| a.bone)), (2, Some(2)));
    }

    #[test]
    fn parses_the_sounds_of_the_animations() {
        // As Invisible_Board.m3: a landing at 33300, and the flight's loop from 43300 to 46633.
        let (mut buf, at) = model_with_bones(1, 256);
        let slot = |buf: &mut Vec<u8>, slot: usize, count: u32, to: usize| {
            write_u32(buf, slot, count);
            write_i64(buf, slot + 8, (to - HEADER_SIZE) as i64);
        };
        slot(&mut buf, SLOT_EVENTS, 2, at);
        slot(&mut buf, SLOT_EVENT_TIMES, 2, at + 16);
        write_i64(&mut buf, SLOT_EVENT_TIMES + 16, (at + 24 - HEADER_SIZE) as i64);
        write_u16(&mut buf, at, EVENT_KIND_SOUND);
        write_u16(&mut buf, at + 6, 2); // its event
        write_u32(&mut buf, at + 12, 28); // a model event
        for (i, (time, record)) in [(33_300, 0), (33_400, 1)].into_iter().enumerate() {
            write_u32(&mut buf, at + 16 + i * 4, time);
            write_u16(&mut buf, at + 24 + i * 2, record);
        }
        slot(&mut buf, SLOT_SOUND_EVENTS, 3, at + 32);
        for (i, id) in [57_755, 57_759, 57_753].into_iter().enumerate() {
            write_u32(&mut buf, at + 32 + i * 8 + 4, id);
        }
        let emitter = at + 64;
        slot(&mut buf, SLOT_SOUND_EMITTERS, 1, emitter);
        write_u32(&mut buf, emitter + 0x18, 1);
        let record = emitter + align_up_16(SOUND_EMITTER_RECORD_SIZE);
        write_u16(&mut buf, record + 2, 1); // starts with the first, stops with the second
        write_u32(&mut buf, record + 8, 3);
        write_i64(&mut buf, record + 24, 16);
        let track = record + SOUND_LOOP_RECORD_SIZE;
        for (i, time) in [3267, 43_300, 46_633].into_iter().enumerate() {
            write_u32(&mut buf, track + i * 4, time);
        }
        buf[track + 17] = 1;

        let model = Model::parse(&buf).expect("model parses");
        assert_eq!(model.events, [ModelEvent { time_ms: 33_400, event: 28 }]);
        assert_eq!(model.sounds.cues, [ModelEvent { time_ms: 33_300, event: 57_753 }]);
        let [flight] = &model.sounds.loops[..] else { panic!("{:?}", model.sounds.loops) };
        assert_eq!((flight.start, flight.stop), (57_755, 57_759));
        assert_eq!([0.0, 43_299.0, 43_300.0, 46_000.0, 46_633.0].map(|t| flight.is_on(t)), [false, false, true, true, false]);
    }

    #[test]
    fn parses_lights() {
        // The first light of CC_LIT_CharacterSelected.m3, but for its keys of intensity, then one of no kind there is
        // and one on a bone the model does not have.
        let (mut buf, at) = model_with_bones(2, 3 * LIGHT_RECORD_SIZE + 512);
        write_u32(&mut buf, SLOT_LIGHTS, 3);
        write_i64(&mut buf, SLOT_LIGHTS + 8, (at - HEADER_SIZE) as i64);
        let nested = at + align_up_16(3 * LIGHT_RECORD_SIZE);
        for (i, (kind, bone)) in [(3, 1), (9, 0), (0, 7)].into_iter().enumerate() {
            let r = at + i * LIGHT_RECORD_SIZE;
            for (k, v) in [kind, bone, 0, 0xFFFF, 4].into_iter().enumerate() {
                write_u16(&mut buf, r + 2 * k, v);
            }
        }
        // Tracks: where each is, and its keys' values. They lie one after another, 32 bytes each: times, then values.
        let halves: [(usize, &[u16]); 8] = [
            (0x28, &[0x3800]), (0x88, &[0, 0x3C00]), (0xA0, &[0x3400]), (0xB8, &[0x3800]), (0x100, &[0x3000]),
            (0x118, &[0x3400]), (0x130, &[0x4200]), (0x148, &[0x4580]),
        ];
        for (i, (desc, values)) in halves.iter().enumerate() {
            let (track, own) = (at + desc, 32 * i);
            write_u32(&mut buf, track, values.len() as u32);
            write_i64(&mut buf, track + TRACK_KEYS_PTR, own as i64);
            write_i64(&mut buf, track + TRACK_VALUES_PTR, own as i64 + 16);
            for (k, v) in values.iter().enumerate() {
                write_u32(&mut buf, nested + own + 4 * k, 1000 * k as u32);
                write_u16(&mut buf, nested + own + 16 + 2 * k, *v);
            }
        }
        write_u32(&mut buf, at + 0x70, 1);
        write_i64(&mut buf, at + 0x70 + TRACK_KEYS_PTR, 256);
        write_i64(&mut buf, at + 0x70 + TRACK_VALUES_PTR, 272);
        buf[nested + 272..nested + 276].copy_from_slice(&[52, 154, 255, 0]);

        let model = Model::parse(&buf).expect("model parses");
        let one = |v: f32| vec![(0, v)];
        assert_eq!(model.lights, vec![Light {
            kind: LightKind::Cylinder,
            bone: 1,
            masks: [None, Some(4)],
            tip: Vec::new(),
            slant: [one(0.5), Vec::new()],
            ambient: Vec::new(),
            colour: vec![(0, [52, 154, 255, 0])],
            intensity: vec![(0, 0.0), (1000, 1.0)],
            edge: [one(0.25), one(0.5), Vec::new(), Vec::new()],
            near: [one(0.125), one(0.25)],
            far: [one(3.0), one(5.5)],
        }]);
    }

    #[test]
    fn bad_camera_table_does_not_fail_the_model() {
        let (mut buf, _) = model_with_bones(1, 0);
        write_u32(&mut buf, SLOT_CAMERAS, 4);
        write_i64(&mut buf, SLOT_CAMERAS + 8, 1 << 20); // past the end
        let model = Model::parse(&buf).expect("model still parses");
        assert!(model.cameras.is_empty());
        assert_eq!(model.bones.len(), 1);
    }

    #[test]
    fn camera_fov_holds_a_single_key() {
        let cam = Camera {
            id: 6,
            bone: 3,
            aspect: 1.7778,
            fov: vec![(0, 0.8726)],
            orthographic: false,
            ortho_size: 0.1,
            near: 0.01,
            far: 512.0,
        };
        assert_eq!(cam.fov_at(0), Some(0.8726));
        assert_eq!(cam.fov_at(106_667), Some(0.8726));
        assert_eq!(Camera { fov: Vec::new(), ..cam }.fov_at(0), None);
    }

    #[test]
    fn parses_an_animated_bone_chain() {
        // A minimal model with two bones: a root, and a child with a 2-key
        // rotation track and a 1-key translation track. Exercises the bone,
        // animation, and track readers end to end.
        let bone_count = 2usize;
        let bone_table = HEADER_SIZE;
        let nested = bone_table + align_up_16(bone_count * BONE_RECORD_SIZE);
        // Track value/key blobs live past the nested base.
        let trans_keys = 0usize; // offset from nested
        let trans_vals = 16usize;
        let rot_keys = 32usize;
        let rot_vals = 48usize; // two quats * 8 bytes = 16

        let mut buf = vec![0u8; nested + 128];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..8].copy_from_slice(&VERSION.to_le_bytes());

        // One looping animation, 0..1000 ms.
        let anim_table = nested + 96;
        // Grow the buffer to hold the animation record.
        buf.resize(anim_table + ANIMATION_RECORD_SIZE, 0);
        write_u32(&mut buf, SLOT_ANIMATIONS, 1);
        write_i64(&mut buf, SLOT_ANIMATIONS + 8, (anim_table - HEADER_SIZE) as i64);
        write_u16(&mut buf, anim_table, 150); // sequence id
        write_u16(&mut buf, anim_table + 2, 0x1); // loop flag
        write_u16(&mut buf, anim_table + 0x0A, 150); // blend-in ms
        write_u32(&mut buf, anim_table + 0x10, 1000); // end ms

        // Bone table slot.
        write_u32(&mut buf, SLOT_BONES, bone_count as u32);
        write_i64(&mut buf, SLOT_BONES + 8, (bone_table - HEADER_SIZE) as i64);

        // Bone 0: root, no tracks.
        write_u16(&mut buf, bone_table + BONE_PARENT, NO_PARENT);
        // Bone 1: parent 0, translation (1 key), rotation (2 keys).
        let b1 = bone_table + BONE_RECORD_SIZE;
        write_u16(&mut buf, b1 + BONE_PARENT, 0);
        // translation track header
        write_u32(&mut buf, b1 + BONE_TRANSLATION_TRACK, 1);
        write_i64(&mut buf, b1 + BONE_TRANSLATION_TRACK + TRACK_KEYS_PTR, trans_keys as i64);
        write_i64(&mut buf, b1 + BONE_TRANSLATION_TRACK + TRACK_VALUES_PTR, trans_vals as i64);
        // rotation track header
        write_u32(&mut buf, b1 + BONE_ROTATION_TRACK, 2);
        write_i64(&mut buf, b1 + BONE_ROTATION_TRACK + TRACK_KEYS_PTR, rot_keys as i64);
        write_i64(&mut buf, b1 + BONE_ROTATION_TRACK + TRACK_VALUES_PTR, rot_vals as i64);
        // scale track (Half3, 1 key) + scale-divisor track (Half3, 1 key).
        let scale_keys = 64usize;
        let scale_vals = 72usize; // 3 halves = 6 bytes
        let div_keys = 80usize;
        let div_vals = 88usize;
        write_u32(&mut buf, b1 + BONE_SCALE_TRACK, 1);
        write_i64(&mut buf, b1 + BONE_SCALE_TRACK + TRACK_KEYS_PTR, scale_keys as i64);
        write_i64(&mut buf, b1 + BONE_SCALE_TRACK + TRACK_VALUES_PTR, scale_vals as i64);
        write_u32(&mut buf, b1 + BONE_SCALE_DIVISOR_TRACK, 1);
        write_i64(&mut buf, b1 + BONE_SCALE_DIVISOR_TRACK + TRACK_KEYS_PTR, div_keys as i64);
        write_i64(&mut buf, b1 + BONE_SCALE_DIVISOR_TRACK + TRACK_VALUES_PTR, div_vals as i64);

        // Track data (relative to nested).
        write_u32(&mut buf, nested + trans_keys, 0); // one key at t=0
        write_f32(&mut buf, nested + trans_vals, 1.0);
        write_f32(&mut buf, nested + trans_vals + 4, 2.0);
        write_f32(&mut buf, nested + trans_vals + 8, 3.0);
        write_u32(&mut buf, nested + rot_keys, 0); // key times 0, 1000
        write_u32(&mut buf, nested + rot_keys + 4, 1000);
        // identity-ish quats: w = 16384 -> 1.0 after scaling
        write_i16(&mut buf, nested + rot_vals + 6, 16384);
        write_i16(&mut buf, nested + rot_vals + 8 + 6, 16384);
        // scale halves: 2.0, 1.0, 0.5; divisor halves: 2.0, 1.0, 1.0.
        write_u32(&mut buf, nested + scale_keys, 0);
        write_u16(&mut buf, nested + scale_vals, 0x4000); // 2.0
        write_u16(&mut buf, nested + scale_vals + 2, 0x3C00); // 1.0
        write_u16(&mut buf, nested + scale_vals + 4, 0x3800); // 0.5
        write_u32(&mut buf, nested + div_keys, 0);
        write_u16(&mut buf, nested + div_vals, 0x4000); // 2.0
        write_u16(&mut buf, nested + div_vals + 2, 0x3C00); // 1.0
        write_u16(&mut buf, nested + div_vals + 4, 0x3C00); // 1.0

        let model = Model::parse(&buf).expect("animated model parses");
        assert_eq!(model.bones.len(), 2);
        assert_eq!(model.bones[0].parent, None);
        assert_eq!(model.bones[1].parent, Some(0));
        assert_eq!(model.bones[1].translation, vec![(0, [1.0, 2.0, 3.0])]);
        // Half3 scale and divisor decode (6 bytes/value, not 12).
        assert_eq!(model.bones[1].scale, vec![(0, [2.0, 1.0, 0.5])]);
        assert_eq!(model.bones[1].scale_divisor, vec![(0, [2.0, 1.0, 1.0])]);
        assert_eq!(model.bones[1].rotation.len(), 2);
        assert_eq!(model.bones[1].rotation[1].0, 1000);
        assert_eq!(model.bones[1].rotation[0].1, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(model.animations.len(), 1);
        assert!(model.animations[0].loops());
        assert_eq!(model.animations[0].duration_ms(), 1000);
        assert_eq!(model.animations[0].blend_ms, 150);
        assert!(model.poses.list.is_empty() && model.poses.bones.is_empty());

        // A pose, with its own rotation track on the second bone beside the sequences'.
        let pose = buf.len();
        buf.resize(pose + POSE_RECORD_SIZE, 0);
        write_u32(&mut buf, SLOT_POSES, 1);
        write_i64(&mut buf, SLOT_POSES + 8, (pose - HEADER_SIZE) as i64);
        write_u16(&mut buf, pose, 2);
        write_u16(&mut buf, pose + 6, 150);
        write_u32(&mut buf, pose + 8, 1000);
        write_u32(&mut buf, pose + 12, 1033);
        let track = b1 + BONE_ROTATION_TRACK + BONE_POSE_TRACK;
        write_u32(&mut buf, track, 2);
        write_i64(&mut buf, track + TRACK_KEYS_PTR, rot_keys as i64);
        write_i64(&mut buf, track + TRACK_VALUES_PTR, rot_vals as i64);
        let model = Model::parse(&buf).expect("model with a pose parses");
        assert_eq!(model.poses.get(2), Some(&Pose { id: 2, blend_ms: 150, start_ms: 1000, end_ms: 1033 }));
        assert_eq!(model.poses.get(3), None);
        assert_eq!(model.poses.bones.len(), 1);
        assert_eq!((model.poses.bones[0].bone, model.poses.bones[0].rotation.len()), (1, 2));
    }
}
