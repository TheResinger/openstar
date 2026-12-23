//! The PreGame backdrops: the login and character-select 3D scenes, described
//! the way the real client builds them. No GPU here: [`crate::scene`] uploads and
//! draws what this module lays out.
//!
//! Both screens show the same map, World 1559 (`Map\CharacterSelectionLighting`),
//! at 06:00, with a 50° camera and a 0.1–512 depth range (`Login.lua` and
//! `Character.lua`: `SetMap(1559)`, `SetCameraFoVNearFar(50, .1, 512)`,
//! `SetMapTimeOfDay(6*60*60)`). What differs is where the camera is and which
//! actors the scripts add:
//!
//! - **Login** (`Login.lua`): the camera rig `Camera_Login.m3` is placed at
//!   `tPlanetPosition`, attaches camera 6 and loops sequence 150. The map's own
//!   props there (the composite planet and a star shell) are the scene.
//! - **Character select** (`Character.lua`, `CharacterSelect.lua`): the rig
//!   `CharacterCreation_MainScene.m3` at the origin carries camera 7 and the
//!   attachment points. The pedestal follows its `PropMisc01`, the turntable rig
//!   follows the pedestal's, and the character follows the turntable's. Two alarm
//!   lights hang off points 76 and 77. The surrounding room is a map prop.
//!
//! ARCHITECTURE.md ("How the real client builds the PreGame backdrops") has the
//! evidence for each constant.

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

/// `Login.lua`: `AddActorByFile(1, ...)`, positioned at `tPlanetPosition`.
pub const LOGIN_CAMERA_RIG: &str = r"Art\Cinematics\Zones\Login\Camera_Login.m3";
/// `Login.lua` `tPlanetPosition`. Map tile `3a37` places the planet props here.
pub const LOGIN_PLANET_POSITION: Vec3 = Vec3::new(-4369.47, -879.143, -2812.23);
/// `AttachCamera(6) -- ModelCamera_Cinematic`.
const LOGIN_CAMERA_ID: u16 = 6;
/// `Animate(0, 150, 1, true, false, 1, 0)`: sequence 150 at speed 1 from 0.
const LOGIN_SEQUENCE: u16 = 150;

/// `Character.lua`: the camera and anchor rig, `AddActorByFile(10000, ...)` at
/// `kvecPositionShowCenter` (the origin) with scale 1 and no rotation.
pub const MAIN_SCENE_RIG: &str =
    r"Art\Prop\Character_Creation\MainScene\CharacterCreation_MainScene.m3";
/// `AttachCamera(7) -- Cinematic_01`.
const MAIN_SCENE_CAMERA_ID: u16 = 7;
/// `g_cameraAnimation = 150` before a character is chosen.
const MAIN_SCENE_DEFAULT_SEQUENCE: u16 = 150;
/// The turntable rig the character stands on (`AddActorByFile(10001, ...)`).
pub const ROTATION_RIG: &str =
    r"Art\Prop\Character_Creation\MainScene\CharacterCreation_MainScene_CharacterRotation.m3";
/// `characterAttach:Animate(0, APState1Idle, 0, true, false, 0, g_nCharCurrentRot)`:
/// sequence 1120 at speed 0, where the slider is the turn (0..1 = one revolution).
const ROTATION_SEQUENCE: u16 = 1120;
/// `AddActorByFile(10002, ...)`, following `MainScene`'s `PropMisc01`.
pub const PEDESTAL: &str =
    r"Art\Prop\Character_Creation\Background\PRP_CharacterCreation_BG_Pedistal_000.m3";
/// `warningLight1/2`, attached to `MainScene` points 76 and 77.
pub const ALARM_LIGHT: &str = r"Art\Prop\Constructed\Light\Marauder\PRP_AlarmLight_RMC_Red_000.m3";
const ALARM_LIGHT_POINTS: [u16; 2] = [76, 77];
/// `CodeEnumModelAttachment.PropMisc01`.
const PROP_MISC_01: u16 = 17;

/// WorldSky ids the map's `.area` sky layers assign at each screen's position
/// (summed CHNK sky weights; see ARCHITECTURE.md). Resolved through
/// `WorldSky.tbl`: 467 = `Sky\Planets_Character_Login.sky`, 383 =
/// `Sky\Character_Creation_New01.sky`.
const LOGIN_SKY_ID: u32 = 467;
const CHARACTER_SELECT_SKY_ID: u32 = 383;

/// Which PreGame screen the 3D scene shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backdrop {
    Login,
    CharacterSelect,
}

impl Backdrop {
    pub const ALL: [Backdrop; 2] = [Backdrop::Login, Backdrop::CharacterSelect];

    /// The WorldSky id shown on this screen.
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

/// The `MainScene` camera sequence for a character: `Character.lua`
/// `c_cameraZoomAnimation[race][gender][faction]`, which `OnConfigureModel`
/// plays (speed 0, slider 0 = full body, 1 = face). Humans differ by faction
/// (Exile 167, Dominion 166); every other race uses one sequence per sex.
pub fn camera_sequence(race: u32, sex: u32, faction: u32) -> u16 {
    const DOMINION: u32 = 166;
    let female = sex == 1;
    match (race, female) {
        (1, false) if faction == DOMINION => 7738,
        (1, false) => 7725,
        (1, true) if faction == DOMINION => 7739,
        (1, true) => 7726,
        (4, false) => 7727,
        (4, true) => 7728,
        (13, _) => 7729,
        (5, false) => 7730,
        (5, true) => 7731,
        (16, false) => 7732,
        (16, true) => 7733,
        (12, false) => 7734,
        (12, true) => 7735,
        (3, false) => 7736,
        (3, true) => 7737,
        _ => MAIN_SCENE_DEFAULT_SEQUENCE,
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
}

/// How a script plays an actor's sequence: `Animate(slot, sequence, ..., speed,
/// start)`. Speed 0 holds the sequence at `start` (0..1 of its length), which
/// is how the PreGame scripts drive the camera zoom and the turntable.
#[derive(Debug, Clone, Copy)]
pub struct Playback {
    pub sequence: u16,
    pub speed: f32,
    pub start: f32,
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

    /// The track time (ms on the model's shared timeline) of `playback` after
    /// `elapsed` seconds. A sequence the model lacks plays from time 0.
    pub fn time(&self, playback: Playback, elapsed: f32) -> f32 {
        let Some(anim) = self
            .model
            .animations
            .iter()
            .find(|a| a.sequence_id == playback.sequence)
        else {
            return 0.0;
        };
        let start = anim.start_ms as f32;
        let length = anim.end_ms.saturating_sub(anim.start_ms) as f32;
        let offset = playback.start.clamp(0.0, 1.0) * length;
        if playback.speed == 0.0 || length <= 0.0 {
            return start + offset;
        }
        let played = offset + elapsed * 1000.0 * playback.speed;
        if anim.loops() {
            start + played.rem_euclid(length)
        } else {
            start + played.clamp(0.0, length)
        }
    }

    /// Each bone's model-space transform at track time `t_ms`.
    pub fn pose(&self, t_ms: f32) -> Vec<Mat4> {
        rig_pose(&self.model.bones, t_ms)
    }

    /// The model-space transform of attachment point `id`, if the model has it.
    pub fn attachment(&self, pose: &[Mat4], id: u16) -> Option<Mat4> {
        let point = self.model.attachment(id)?;
        pose.get(point.bone).copied()
    }

    /// Camera `id` in world space, for this rig placed at `world` and posed at
    /// `t_ms`. The camera looks down its bone's −Z with +Y up.
    pub fn camera(&self, world: Mat4, pose: &[Mat4], t_ms: f32, id: u16) -> Option<CameraPose> {
        let camera = self.model.camera(id)?;
        // The client places a model camera by its bone's *skinning* matrix,
        // pose · inverse bind (`FUN_1402fc550`: view = inverse(bones[bone]) ·
        // inverse(world), from the instance's 0x40-byte matrix palette).
        // Camera_Login.m3's camera bone has a 14.5° roll in its inverse bind;
        // without it the login planet sits high and the horizon over-tilts.
        // **PROVISIONAL**: that the palette holds pose · inverse bind (not the
        // bare pose) is inferred from the rendered login matching the real
        // client's framing, not read from the palette's writer.
        let inverse_bind = self
            .model
            .bones
            .get(camera.bone)
            .map_or(Mat4::IDENTITY, |b| Mat4::from_cols_array(&b.inverse_bind));
        let bone = world * *pose.get(camera.bone)? * inverse_bind;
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

/// Model-space bone transforms of an actor rig at `t_ms`.
///
/// A bone with animation tracks is placed by them (translation, rotation,
/// scale, relative to its parent). A bone with no tracks at all sits at its
/// bind matrix, carried along by its parent's motion: the `MainScene` rig keeps
/// its fixed attachment points (the alarm lights' ceiling mounts at y = 8.5,
/// turned upside down) only in the bind matrix, with no tracks.
/// **PROVISIONAL**: bones with some tracks ignore the bind matrix, which holds
/// for every rig used here (their tracked bones have identity binds).
pub fn rig_pose(bones: &[Bone], t_ms: f32) -> Vec<Mat4> {
    pose_bones(bones, t_ms, true)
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
/// done (the planet's untracked bones hang off the identity root). The actor
/// rigs keep [`rig_pose`], whose attachment mounts need the bind matrix,
/// though the client reaches them some other way that isn't traced.
pub fn prop_pose(bones: &[Bone], t_ms: f32) -> Vec<Mat4> {
    pose_bones(bones, t_ms, false)
}

fn pose_bones(bones: &[Bone], t_ms: f32, untracked_at_bind: bool) -> Vec<Mat4> {
    let mut world: Vec<Mat4> = Vec::with_capacity(bones.len());
    for bone in bones {
        let parent = bone.parent.and_then(|p| world.get(p).copied());
        let untracked =
            bone.translation.is_empty() && bone.rotation.is_empty() && bone.scale.is_empty();
        let m = if untracked && untracked_at_bind {
            let bind = Mat4::from_cols_array(&bone.bind);
            match (parent, bone.parent) {
                (Some(pw), Some(p)) => {
                    pw * Mat4::from_cols_array(&bones[p].bind).inverse() * bind
                }
                _ => bind,
            }
        } else {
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
            parent.map_or(local, |pw| pw * local)
        };
        world.push(m);
    }
    world
}

/// The login camera at `elapsed` seconds: `Camera_Login.m3` placed at
/// `tPlanetPosition` (zero rotation, scale 1), looping sequence 150.
pub fn login_camera(rig: &Rig, elapsed: f32) -> Option<CameraPose> {
    let playback = Playback { sequence: LOGIN_SEQUENCE, speed: 1.0, start: 0.0 };
    let t = rig.time(playback, elapsed);
    let pose = rig.pose(t);
    let world = Mat4::from_translation(LOGIN_PLANET_POSITION);
    rig.camera(world, &pose, t, LOGIN_CAMERA_ID)
}

/// The character-select actor rigs.
pub struct CharacterStage {
    pub main_scene: Rig,
    pub rotation: Option<Rig>,
    pub pedestal: Option<Rig>,
}

/// Where everything on the character-select stage is this frame.
#[derive(Debug, Clone)]
pub struct StageLayout {
    pub camera: Option<CameraPose>,
    pub pedestal: Mat4,
    pub alarm_lights: Vec<Mat4>,
    /// Where the character's model origin goes.
    pub character: Mat4,
}

impl CharacterStage {
    pub fn load(fs: &FileSystem) -> Option<CharacterStage> {
        Some(CharacterStage {
            main_scene: Rig::load(fs, MAIN_SCENE_RIG)?,
            rotation: Rig::load(fs, ROTATION_RIG),
            pedestal: Rig::load(fs, PEDESTAL),
        })
    }

    /// Lay out the stage. `camera_sequence` is the `MainScene` sequence for the
    /// shown character ([`camera_sequence`], or 150 with none), `zoom` the
    /// camera slider (0 = full body, 1 = face) and `turn` the turntable slider
    /// (`g_nCharCurrentRot`, 0..1 = one revolution).
    pub fn layout(&self, camera_sequence: u16, zoom: f32, turn: f32) -> StageLayout {
        let main = &self.main_scene;
        let t_main = main.time(
            Playback { sequence: camera_sequence, speed: 0.0, start: zoom },
            0.0,
        );
        let main_pose = main.pose(t_main);
        let main_world = Mat4::IDENTITY;
        let camera = main.camera(main_world, &main_pose, t_main, MAIN_SCENE_CAMERA_ID);

        // pedestal:FollowActor(mainScene, PropMisc01)
        let pedestal = main_world * main.attachment(&main_pose, PROP_MISC_01).unwrap_or_default();
        // characterAttach:FollowActor(pedestal, PropMisc01). The pedestal's
        // sequence holds a still skeleton, so its rest pose is used.
        let pedestal_point = self
            .pedestal
            .as_ref()
            .and_then(|p| p.attachment(&p.pose(0.0), PROP_MISC_01))
            .unwrap_or_default();
        let turntable = pedestal * pedestal_point;
        // primary:FollowActor(characterAttach, PropMisc01)
        let character = match &self.rotation {
            Some(rot) => {
                let t = rot.time(
                    Playback { sequence: ROTATION_SEQUENCE, speed: 0.0, start: turn.rem_euclid(1.0) },
                    0.0,
                );
                turntable * rot.attachment(&rot.pose(t), PROP_MISC_01).unwrap_or_default()
            }
            None => turntable,
        };
        let alarm_lights = ALARM_LIGHT_POINTS
            .iter()
            .filter_map(|&id| main.attachment(&main_pose, id))
            .map(|m| main_world * m)
            .collect();
        StageLayout { camera, pedestal, alarm_lights, character }
    }
}

fn sample_scalar(track: &[(u32, f32)], t_ms: f32) -> Option<f32> {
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
    fn untracked_bone_sits_at_its_bind() {
        let mut fixed = bone(Some(0));
        fixed.bind = Mat4::from_translation(Vec3::new(1.0, 8.5, -13.0)).to_cols_array();
        let pose = rig_pose(&[bone(None), fixed], 0.0);
        assert_eq!(pose[1].transform_point3(Vec3::ZERO), Vec3::new(1.0, 8.5, -13.0));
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
        let pose = rig_pose(&[bone(None), spun], 500.0);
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
    }

    #[test]
    fn camera_sequences_match_character_lua() {
        assert_eq!(camera_sequence(1, 0, 167), 7725);
        assert_eq!(camera_sequence(1, 0, 166), 7738);
        assert_eq!(camera_sequence(4, 1, 166), 7728);
        assert_eq!(camera_sequence(13, 1, 167), 7729);
        assert_eq!(camera_sequence(16, 0, 166), 7732);
        assert_eq!(camera_sequence(99, 0, 166), 150);
    }
}
