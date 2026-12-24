//! The place the PreGame screens are set in: World 1559 (`Map\CharacterSelectionLighting`), at 06:00, which the
//! scripts name (`Login.lua` and `Character.lua`: `SetMap(1559)`, `SetMapTimeOfDay(6*60*60)`), and the rigs of its
//! actors ([`Rig`]: cameras and attachment points). No GPU here: `scene/stage.rs` draws what the scripts build in it.
//!
//! Two of its places are read as the client starts ([`Backdrop`]): the planet the login's camera rig is put at, and
//! the room round the origin where the characters stand.
//!
//! ARCHITECTURE.md ("How the real client builds the PreGame backdrops") has the evidence, and
//! `spec/rules/screen-model-stage.md` what the scripts do there.

use glam::{Mat4, Quat, Vec3};
use openstar_vfs::m3::{Bone, Model};
use openstar_vfs::{area, tbl::Tbl, FileSystem};

/// `SetMap(1559)` in both PreGame scripts.
pub const PREGAME_WORLD_ID: u32 = 1559;
/// `SetMapTimeOfDay(c_SceneTime)`, `c_SceneTime = 6 * 60 * 60`: seconds from
/// midnight, used to sample the sky's time-of-day tracks.
pub const SCENE_TIME_OF_DAY: u32 = 6 * 60 * 60;
/// `SetCameraFoVNearFar(50, .1, 512)`: the near and far planes. The field of view
/// comes from the attached model camera's own track, which is also 50° on the
/// login rig.
pub const CAMERA_NEAR: f32 = 0.1;
pub const CAMERA_FAR: f32 = 512.0;
/// The script FOV, used when a rig has no camera track.
pub const CAMERA_FOV_DEG: f32 = 50.0;

/// `Login.lua` `tPlanetPosition`. Map tile `3a37` places the planet props here.
pub const LOGIN_PLANET_POSITION: Vec3 = Vec3::new(-4369.47, -879.143, -2812.23);
/// WorldSky ids the map's `.area` sky layers assign at each screen's position
/// (summed CHNK sky weights; see ARCHITECTURE.md). Resolved through
/// `WorldSky.tbl`: 467 = `Sky\Planets_Character_Login.sky`, 383 =
/// `Sky\Character_Creation_New01.sky`.
const LOGIN_SKY_ID: u32 = 467;
const CHARACTER_SELECT_SKY_ID: u32 = 383;

/// The places of the map the PreGame scripts go to first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backdrop {
    Login,
    CharacterSelect,
}

impl Backdrop {
    pub const ALL: [Backdrop; 2] = [Backdrop::Login, Backdrop::CharacterSelect];

    /// The WorldSky id over it.
    pub fn sky_id(self) -> u32 {
        match self {
            Backdrop::Login => LOGIN_SKY_ID,
            Backdrop::CharacterSelect => CHARACTER_SELECT_SKY_ID,
        }
    }

    /// Where this screen's camera rig stands. Map props within the far plane of
    /// it make up the visible scene.
    pub fn anchor(self) -> Vec3 {
        match self {
            Backdrop::Login => LOGIN_PLANET_POSITION,
            Backdrop::CharacterSelect => Vec3::ZERO,
        }
    }
}

/// `Art\...\X.m3` → `ClientData://Art/.../X.m3`.
pub fn qualify(path: &str) -> String {
    format!("ClientData://{}", path.replace('\\', "/"))
}

/// The map's `World.tbl` asset path (`Map\CharacterSelectionLighting`).
pub fn world_asset_path(fs: &FileSystem, world_id: u32) -> Option<String> {
    table_string(fs, "ClientData://DB/World.tbl", world_id, "assetPath")
}

/// A WorldSky id's `.sky` file, qualified (`ClientData://Sky/...`).
pub fn sky_path(fs: &FileSystem, sky_id: u32) -> Option<String> {
    table_string(fs, "ClientData://DB/WorldSky.tbl", sky_id, "assetPath").map(|p| qualify(&p))
}

/// A string field of a `.tbl` row, `None` when the row or field is missing or empty.
pub(crate) fn table_string(fs: &FileSystem, table: &str, id: u32, field: &str) -> Option<String> {
    let tbl = fs.read(table).ok().and_then(|b| Tbl::parse(&b).ok())?;
    let record = tbl.record_for_id(id)?;
    let field = tbl.field_index(field)?;
    Some(tbl.get_string(record, field)).filter(|s| !s.is_empty())
}

/// Map props placed faithfully but held back from drawing because the renderer
/// cannot shade their materials yet; `OPENSTAR_SHOW_ALL_PROPS=1` draws them
/// anyway. Empty for now: the character-select room
/// (`CharacterCreation_BG_001.m3`) was held back while it rendered washed
/// cyan-white under the stand-in light, and draws since the layered path is lit
/// by the sky's model lighting (its sky has none, so only emissive shows).
const UNSHADED_PROPS: &[&str] = &[];

/// Whether `path` is one of the [`UNSHADED_PROPS`].
pub fn is_unshaded_prop(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    UNSHADED_PROPS.iter().any(|p| lower.ends_with(p))
}

/// Every prop placed in the PreGame map.
pub fn load_props(fs: &FileSystem) -> Vec<area::Prop> {
    match world_asset_path(fs, PREGAME_WORLD_ID) {
        Some(map) => area::load_map_props(fs, &map),
        None => {
            log::warn!("backdrop: World {PREGAME_WORLD_ID} has no asset path");
            Vec::new()
        }
    }
}

/// A placed prop's model-to-world transform (`.area` PROp: scale, rotation
/// quaternion, position).
pub fn prop_transform(prop: &area::Prop) -> Mat4 {
    let [x, y, z, w] = prop.rotation;
    Mat4::from_scale_rotation_translation(
        Vec3::splat(prop.scale),
        Quat::from_xyzw(x, y, z, w).normalize(),
        Vec3::from_array(prop.position),
    )
}

/// A camera in world space.
#[derive(Debug, Clone, Copy)]
pub struct CameraPose {
    pub eye: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
    /// Vertical field of view in radians (**PROVISIONAL**: the M3 camera FOV is
    /// assumed vertical, which matches the script's 50°).
    pub fov_y: f32,
}

impl CameraPose {
    /// The way the camera looks over the ground, in radians from north (-z) to the west, as a unit's facing is.
    pub fn yaw(&self) -> f32 {
        (-self.forward.x).atan2(-self.forward.z)
    }
    pub fn view(&self) -> Mat4 {
        Mat4::look_at_rh(self.eye, self.eye + self.forward, self.up)
    }
    /// The vertical FOV the client renders a model camera with in a viewport of
    /// `aspect` (width / height). Narrower than 16:9, it keeps the horizontal
    /// FOV a 16:9 frame would have: `2·atan(tan(fov/2) · (16/9) / aspect)`;
    /// at 16:9 or wider the camera's FOV is used as is (`FUN_14004d360`, the
    /// ScreenModelManager's per-frame update of an attached camera).
    pub fn fov_for_aspect(&self, aspect: f32) -> f32 {
        const AUTHORED_ASPECT: f32 = 16.0 / 9.0;
        if aspect >= AUTHORED_ASPECT || aspect <= 0.0 {
            return self.fov_y;
        }
        2.0 * ((self.fov_y * 0.5).tan() * AUTHORED_ASPECT / aspect).atan()
    }

    /// The camera whose [`fov_for_aspect`](Self::fov_for_aspect) is this one's field of view: `SetCameraFoVNearFar`'s
    /// is not widened in a narrow viewport (`FUN_14004d360`, `0x14004d63d`).
    pub fn unwidened(self, aspect: f32) -> CameraPose {
        let widened = (self.fov_for_aspect(aspect) * 0.5).tan() / (self.fov_y * 0.5).tan();
        CameraPose { fov_y: 2.0 * ((self.fov_y * 0.5).tan() / widened).atan(), ..self }
    }
}

/// A model used as an actor: its skeleton, animations, cameras and attachment
/// points.
pub struct Rig {
    pub model: Model,
}

impl Rig {
    pub fn load(fs: &FileSystem, path: &str) -> Option<Rig> {
        let qualified = qualify(path);
        match fs.read(&qualified).map(|b| Model::parse(&b)) {
            Ok(Ok(model)) => Some(Rig { model }),
            Ok(Err(e)) => {
                log::warn!("backdrop rig {qualified}: {e}");
                None
            }
            Err(e) => {
                log::warn!("backdrop rig {qualified}: {e}");
                None
            }
        }
    }

    /// Each bone's skinning matrix at track time `t_ms`, its pose times its inverse bind ([`prop_pose`]). An
    /// attachment point is its bone's (`FUN_1402fb310`, from the instance's palette `+0x338`), so a point whose bone has
    /// no tracks sits at the *inverse* of its bind: the character creation's line-up on `MainScene`, and
    /// `Camera_RealmSelect_000`'s ship, a thirtieth of its size.
    /// **PROVISIONAL**: a bone with no inverse bind at all (a creature's points) is taken at its pose; what the client
    /// has there was not read.
    pub fn pose(&self, t_ms: f32) -> Vec<Mat4> {
        let skin = |(pose, bone): (Mat4, &Bone)| {
            let inverse_bind = Mat4::from_cols_array(&bone.inverse_bind);
            if inverse_bind.determinant() == 0.0 { pose } else { pose * inverse_bind }
        };
        prop_pose(&self.model.bones, t_ms).into_iter().zip(self.model.bones.iter()).map(skin).collect()
    }

    /// Camera `id` in world space, for this rig placed at `world` and posed as
    /// `skin` at `t_ms`. The camera looks down its bone's −Z with +Y up.
    pub fn camera(&self, world: Mat4, skin: &[Mat4], t_ms: f32, id: u16) -> Option<CameraPose> {
        let camera = self.model.camera(id)?;
        // The client places a model camera by its bone's *skinning* matrix,
        // pose · inverse bind (`FUN_1402fc550`: view = inverse(bones[bone]) ·
        // inverse(world), from the instance's 0x40-byte matrix palette).
        // Camera_Login.m3's camera bone has a 14.5° roll in its inverse bind;
        // without it the login planet sits high and the horizon over-tilts.
        let bone = world * *skin.get(camera.bone)?;
        let fov_y = sample_scalar(&camera.fov, t_ms)
            .filter(|f| *f > 0.01 && *f < 3.0)
            .unwrap_or(CAMERA_FOV_DEG.to_radians());
        Some(CameraPose {
            eye: bone.transform_point3(Vec3::ZERO),
            forward: bone.transform_vector3(Vec3::NEG_Z).normalize(),
            up: bone.transform_vector3(Vec3::Y).normalize(),
            fov_y,
        })
    }
}

/// Model-space bone transforms of a skinned prop or sky model at `t_ms`, as
/// the client's bone update poses them (`FUN_140300fd0`): a missing scale,
/// rotation or translation track takes its default (scale 1, identity, zero),
/// so a bone with no tracks sits at its parent's transform, not at its bind
/// matrix. Its skinning matrix is then just the inverse bind.
/// `PRP_Planet_All_000` depends on it: its limb shell (bone 10) and halo
/// (bone 11) have no tracks and inverse binds that scale by 1.0127 and 0.794;
/// posed at the bind, the shell lay exactly on the planet's surface and
/// fought it in dashes along the limb.
/// **PROVISIONAL**: the client also inherits the parent's scale and rotation
/// into an untracked bone unless its flags 0x10 / 0x20 are set; that is not
/// done (the planet's untracked bones hang off the identity root).
pub fn prop_pose(bones: &[Bone], t_ms: f32) -> Vec<Mat4> {
    let mut world: Vec<Mat4> = Vec::with_capacity(bones.len());
    for bone in bones {
        // The scale divided per component by the scale-divisor track, as
        // the bone update does (`m3::Bone::scale_divisor`, and the
        // character path's `scene::local_pose`). A creature's leg or a
        // mushroom stalk keyed at 4x with a matching divisor otherwise
        // drew 4x its size.
        let divisor = sample_vec3(&bone.scale_divisor, t_ms, Vec3::ONE);
        let scale = sample_vec3(&bone.scale, t_ms, Vec3::ONE);
        let scale = Vec3::select(divisor.abs().cmpgt(Vec3::splat(1e-5)), scale / divisor, scale);
        let local = Mat4::from_scale_rotation_translation(
            scale,
            sample_quat(&bone.rotation, t_ms),
            sample_vec3(&bone.translation, t_ms, Vec3::ZERO),
        );
        world.push(bone.parent.and_then(|p| world.get(p)).map_or(local, |parent| *parent * local));
    }
    world
}

pub(crate) fn sample_scalar(track: &[(u32, f32)], t_ms: f32) -> Option<f32> {
    let (i, f) = segment(track, t_ms)?;
    let a = track[i].1;
    let b = track.get(i + 1).map_or(a, |k| k.1);
    Some(a + (b - a) * f)
}

fn sample_vec3(track: &[(u32, [f32; 3])], t_ms: f32, fallback: Vec3) -> Vec3 {
    match segment(track, t_ms) {
        None => fallback,
        Some((i, f)) => {
            let a = Vec3::from_array(track[i].1);
            let b = track.get(i + 1).map_or(a, |k| Vec3::from_array(k.1));
            a.lerp(b, f)
        }
    }
}

fn sample_quat(track: &[(u32, [f32; 4])], t_ms: f32) -> Quat {
    let q = |v: [f32; 4]| Quat::from_xyzw(v[0], v[1], v[2], v[3]).normalize();
    match segment(track, t_ms) {
        None => Quat::IDENTITY,
        Some((i, f)) => {
            let a = q(track[i].1);
            track.get(i + 1).map_or(a, |k| a.slerp(q(k.1), f))
        }
    }
}

/// The key at or before `t_ms` and the 0..1 blend towards the next one, clamped
/// at both ends. `None` for an empty track.
fn segment<T>(track: &[(u32, T)], t_ms: f32) -> Option<(usize, f32)> {
    let last = track.len().checked_sub(1)?;
    if last == 0 || t_ms <= track[0].0 as f32 {
        return Some((0, 0.0));
    }
    if t_ms >= track[last].0 as f32 {
        return Some((last, 0.0));
    }
    // Binary search: actor tracks hold keys for every sequence on one global
    // timeline (a character skeleton has ~1.5M), sampled per bone per frame.
    let i = track.partition_point(|k| k.0 as f32 <= t_ms).clamp(1, last) - 1;
    let (t0, t1) = (track[i].0 as f32, track[i + 1].0 as f32);
    let span = t1 - t0;
    Some((i, if span > 0.0 { (t_ms - t0) / span } else { 0.0 }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bone(parent: Option<usize>) -> Bone {
        Bone {
            id: 0xFFFF,
            name_hash: 0,
            parent,
            flags: 0,
            render_state: 0,
            scale: Vec::new(),
            scale_divisor: Vec::new(),
            translation: Vec::new(),
            rotation: Vec::new(),
            bind: Mat4::IDENTITY.to_cols_array(),
            inverse_bind: Mat4::IDENTITY.to_cols_array(),
            bind_position: [0.0; 3],
        }
    }

    #[test]
    fn an_untracked_point_sits_at_its_inverse_bind() {
        let mut point = bone(Some(0));
        point.inverse_bind = Mat4::from_translation(Vec3::new(-1.4, -0.7, 0.9)).to_cols_array();
        // One with no inverse bind is taken at its pose.
        let mut bare = bone(Some(0));
        bare.inverse_bind = [0.0; 16];
        bare.translation = vec![(0, [0.0, 2.0, 0.0])];
        let model = Model { bones: vec![bone(None), point, bare].into(), ..Default::default() };
        let at = |i: usize| Rig { model: model.clone() }.pose(0.0)[i].transform_point3(Vec3::ZERO);
        assert_eq!([at(1), at(2)], [Vec3::new(-1.4, -0.7, 0.9), Vec3::new(0.0, 2.0, 0.0)]);
    }

    #[test]
    fn untracked_prop_bone_takes_track_defaults() {
        let mut shell = bone(Some(0));
        shell.bind = Mat4::from_scale(Vec3::splat(0.9875)).to_cols_array();
        let mut root = bone(None);
        root.translation = vec![(0, [0.0, 2.0, 0.0])];
        let pose = prop_pose(&[root, shell], 0.0);
        assert_eq!(pose[1], Mat4::from_translation(Vec3::new(0.0, 2.0, 0.0)));
    }

    #[test]
    fn tracked_bone_follows_its_keys() {
        let mut spun = bone(Some(0));
        spun.translation = vec![(0, [0.0, -0.4, -1.25])];
        spun.rotation = vec![(0, [0.0, 0.0, 0.0, 1.0]), (1000, [0.0, 1.0, 0.0, 0.0])];
        let pose = prop_pose(&[bone(None), spun], 500.0);
        let p = pose[1].transform_point3(Vec3::ZERO);
        assert!((p - Vec3::new(0.0, -0.4, -1.25)).length() < 1e-5);
        // Halfway through a 180° turn about Y: +X maps to -Z.
        let x = pose[1].transform_vector3(Vec3::X);
        assert!((x - Vec3::NEG_Z).length() < 1e-4, "{x}");
    }

    #[test]
    fn segment_clamps_and_blends() {
        let t = [(0u32, ()), (100, ()), (300, ())];
        assert_eq!(segment(&t, -5.0), Some((0, 0.0)));
        assert_eq!(segment(&t, 400.0), Some((2, 0.0)));
        let (i, f) = segment(&t, 200.0).unwrap();
        assert_eq!(i, 1);
        assert!((f - 0.5).abs() < 1e-6);
        // Exactly on an inner key: that key starts the span.
        assert_eq!(segment(&t, 100.0), Some((1, 0.0)));
        assert_eq!(segment::<()>(&[], 1.0), None);
    }

    #[test]
    fn narrow_viewports_keep_the_16_9_horizontal_fov() {
        let c = CameraPose { eye: Vec3::ZERO, forward: Vec3::NEG_Z, up: Vec3::Y, fov_y: 50f32.to_radians() };
        // At and above 16:9 the authored FOV stands.
        assert_eq!(c.fov_for_aspect(16.0 / 9.0), c.fov_y);
        assert_eq!(c.fov_for_aspect(2.39), c.fov_y);
        // At 16:10 the horizontal extent matches the 16:9 frame's.
        let fov = c.fov_for_aspect(1.6);
        let h169 = (c.fov_y * 0.5).tan() * 16.0 / 9.0;
        assert!(((fov * 0.5).tan() * 1.6 - h169).abs() < 1e-5);
        assert!(fov > c.fov_y);
        // One that is not to be widened is seen as it says.
        for aspect in [1.6, 2.39] {
            assert!((c.unwidened(aspect).fov_for_aspect(aspect) - c.fov_y).abs() < 1e-5);
        }
    }
}
