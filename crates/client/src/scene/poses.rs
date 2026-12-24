//! The poses laid over a figure's sequences for the turn of its body (`spec/rules/locomotion.md` §5.2): the chest that
//! follows the facing over legs that stay, and the upper body turned back on a diagonal.
//!
//! A pose (`ModelPose.tbl`) moves bones by its own tracks, which hold changes to what the sequences give them, scaled
//! by its weight (`spec/rules/spell-animation.md` §4.3). Each of the client's pose channels shows one, fading over the
//! one before it. The two used here are its 1 and 10; the aim, the lean and the claws' poses are not built. Channel 0
//! holds the pose of a figure's body type (`spec/rules/character-customization.md` §4), which never changes on it.

use super::*;
use openstar_lua::openstar_rules::locomotion::{
    look_pose, POSE_LOOK_LEFT, POSE_LOOK_RIGHT, POSE_STRAFE_LEFT, POSE_STRAFE_RIGHT,
};
use openstar_vfs::m3::{Pose, PoseBone};

const LOOK: usize = 0;
const STRAFE: usize = 1;

/// How long a pose channel cleared takes to fade out (`0x96`, `FUN_1402f8960`).
const CLEAR_BLEND_MS: f32 = 150.0;

/// A share of a pose smaller than this is not applied (`0x140b79cc4`).
const NO_WEIGHT: f32 = 1e-5;

/// One pose fading in on a channel, or the channel clearing (`None`).
#[derive(Debug, Clone, Copy)]
struct PosePlay {
    pose: Option<Pose>,
    weight: f32,
    since: f32,
    blend_ms: f32,
}

impl PosePlay {
    fn shown(&self, now_ms: f32) -> f32 {
        if self.blend_ms <= 0.0 { 1.0 } else { ((now_ms - self.since) / self.blend_ms).clamp(0.0, 1.0) }
    }
}

/// The pose channels of a figure.
#[derive(Debug, Clone, Default)]
pub(super) struct PoseLayers {
    channels: [Vec<PosePlay>; 2],
}

impl PoseLayers {
    /// Show `pose` at its weight on `channel`, or clear it, fading over the pose's own time unless `at_once` (the
    /// play's flag 1). The pose on it already only takes the new weight (`FUN_1402f8960`).
    fn show(&mut self, channel: usize, pose: Option<(Pose, f32)>, at_once: bool, now_ms: f32) {
        let plays = &mut self.channels[channel];
        let top = plays.last_mut();
        match (top, pose) {
            (None, None) => return,
            (Some(top), Some((pose, weight))) if top.pose.is_some_and(|p| p.id == pose.id) => {
                top.weight = weight;
                return;
            }
            (Some(PosePlay { pose: None, .. }), None) if !at_once => return,
            _ => {}
        }
        let blend_ms = if at_once { 0.0 } else { pose.map_or(CLEAR_BLEND_MS, |(p, _)| p.blend_ms as f32) };
        plays.push(PosePlay { pose: pose.map(|p| p.0), weight: pose.map_or(0.0, |p| p.1), since: now_ms, blend_ms });
    }

    /// Drop what a pose fully faded in covers, and a channel that has cleared.
    fn advance(&mut self, now_ms: f32) {
        for plays in &mut self.channels {
            if let Some(i) = plays.iter().rposition(|p| p.shown(now_ms) >= 1.0) {
                plays.drain(..i);
                if plays.len() == 1 && plays[0].pose.is_none() {
                    plays.clear();
                }
            }
        }
    }

    /// The poses showing: each one's time on the pose tracks, its weight and the sequence flag that keeps it off.
    fn showing(&self, now_ms: f32) -> Vec<(f32, f32, u16)> {
        let mut out = Vec::new();
        for (channel, plays) in self.channels.iter().enumerate() {
            let mut left = 1.0;
            for play in plays.iter().rev() {
                let shown = play.shown(now_ms);
                let weight = play.weight * shown * left;
                left *= 1.0 - shown;
                if let (Some(pose), true) = (play.pose, weight > NO_WEIGHT) {
                    let at = (pose.start_ms as f32 + now_ms - play.since).min(pose.end_ms as f32);
                    out.push((at, weight, if channel == LOOK { KEEPS_LOOK_OFF } else { 0 }));
                }
            }
        }
        out
    }
}

/// What `bone`'s pose tracks add to `local` from `poses`, each a time and a weight (`FUN_140300fd0`,
/// `0x14030202d..0x14030269c`): the rotations are summed by weight and turned by as much as the weights make, in the
/// bone's own frame.
fn lay(local: &mut LocalTransform, bone: &PoseBone, poses: &[(f32, f32)]) {
    let mut sum = Quat::from_xyzw(0.0, 0.0, 0.0, 0.0);
    let mut total = 0.0;
    for &(at, weight) in poses {
        if !bone.rotation.is_empty() {
            let q = sample_quat(&bone.rotation, at);
            sum = sum + if sum.dot(q) < 0.0 { -q } else { q } * weight;
            total += weight;
        }
        if !bone.translation.is_empty() {
            local.translation += sample_vec3(&bone.translation, at) * weight;
        }
        if !bone.scale.is_empty() {
            let mut scale = sample_vec3(&bone.scale, at);
            if !bone.scale_divisor.is_empty() {
                let by = sample_vec3(&bone.scale_divisor, at);
                scale = Vec3::from_array([0, 1, 2].map(|c| if by[c].abs() > 1e-5 { scale[c] / by[c] } else { scale[c] }));
            }
            local.scale *= Vec3::ONE + (scale - Vec3::ONE) * weight;
        }
    }
    if total > NO_WEIGHT && sum.length_squared() > 1e-10 {
        local.rotation *= Quat::IDENTITY.slerp(sum.normalize(), total);
    }
}

impl Animator {
    /// Whether the model has the poses of both sides, `ModelPose.tbl` ids.
    fn both_poses(&self, [left, right]: [u16; 2]) -> bool {
        self.poses.get(left).is_some() && self.poses.get(right).is_some()
    }

    /// Whether the model can turn its upper body back on a diagonal (unit `+0x12ec`).
    pub(super) fn strafe_poses(&self) -> bool {
        self.both_poses([POSE_STRAFE_LEFT, POSE_STRAFE_RIGHT])
    }

    /// Show `turn` over the sequences: the poses the model has, and its feet stepping round once the bones' priorities
    /// are known (`FUN_14046f1c0`, `FUN_14046cdc0`).
    pub(super) fn turn(&mut self, turn: &TurnPose, now_ms: f32, table: Option<&BonePriorities>) {
        if self.both_poses([POSE_LOOK_LEFT, POSE_LOOK_RIGHT]) {
            let look = look_pose(turn.twist);
            let pose = look.and_then(|(id, weight)| Some((*self.poses.get(id)?, weight)));
            // A whole quarter turn that begins at once fades in; anything less just appears.
            self.pose_layers.show(LOOK, pose, look.is_none_or(|(_, weight)| weight < 1.0), now_ms);
        }
        if self.strafe_poses() {
            let id = if turn.diagonal > 0.0 { POSE_STRAFE_LEFT } else { POSE_STRAFE_RIGHT };
            let pose = self.poses.get(id).filter(|_| turn.diagonal != 0.0).map(|p| (*p, 1.0));
            self.pose_layers.show(STRAFE, pose, pose.is_some(), now_ms);
        }
        self.shuffle(turn.shuffle.filter(|_| table.is_some()), now_ms, table);
    }

    /// Hold pose `id` (`ModelPose.tbl`) at `weight` over all the figure plays, if the model has it (`FUN_1401e4220`: on
    /// channel 0, at once and with no end).
    pub(super) fn hold_body_type(&mut self, id: u16, weight: f32) {
        self.body_type = self.poses.get(id).map(|p| (*p, weight));
    }

    /// Lay the poses over `locals`; `held_off(bone)` is how much of the bone the sequences that keep the look poses off
    /// hold.
    pub(super) fn lay_poses(&self, locals: &mut [LocalTransform], held_off: impl Fn(usize) -> f32, now_ms: f32) {
        let mut showing = self.pose_layers.showing(now_ms);
        showing.extend(self.body_type.map(|(pose, weight)| (pose.end_ms as f32, weight, 0)));
        if showing.is_empty() {
            return;
        }
        for bone in &self.poses.bones {
            let Some(local) = locals.get_mut(bone.bone) else { continue };
            let free = (1.0 - held_off(bone.bone)).max(0.0);
            let of_bone = showing.iter().map(|&(at, w, flag)| (at, if flag != 0 { w * free } else { w }));
            let of_bone: Vec<(f32, f32)> = of_bone.filter(|p| p.1 > NO_WEIGHT).collect();
            lay(local, bone, &of_bone);
        }
    }

    pub(super) fn advance_poses(&mut self, now_ms: f32) {
        self.pose_layers.advance(now_ms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

    /// A stand whose legs (bone 0) no pose moves and whose chest (bone 1) looks 90° to each side and strafes 45°, with
    /// both shuffles.
    fn figure() -> Animator {
        let mut a = super::super::tests::animator();
        let bone = |parent| Bone {
            id: 0, name_hash: 0, parent, flags: 0, render_state: 0, scale: Vec::new(), scale_divisor: Vec::new(),
            translation: Vec::new(), rotation: Vec::new(), bind: Mat4::IDENTITY.to_cols_array(),
            inverse_bind: Mat4::IDENTITY.to_cols_array(), bind_position: [0.0; 3],
        };
        a.bones = vec![bone(None), bone(Some(0))].into();
        a.rest_inverse = vec![Mat4::IDENTITY; 2];
        let pose = |id, start_ms| Pose { id, blend_ms: 150, start_ms, end_ms: start_ms + 33 };
        let turn = |at: u32, angle: f32| (at, Quat::from_rotation_y(angle).to_array());
        a.poses = std::sync::Arc::new(openstar_vfs::m3::Poses {
            list: vec![pose(2, 0), pose(3, 100), pose(250, 200), pose(251, 300)],
            bones: vec![PoseBone {
                bone: 1,
                rotation: vec![
                    turn(0, FRAC_PI_2), turn(33, FRAC_PI_2), turn(100, -FRAC_PI_2), turn(133, -FRAC_PI_2),
                    turn(200, FRAC_PI_4), turn(233, FRAC_PI_4), turn(300, -FRAC_PI_4), turn(333, -FRAC_PI_4),
                ],
                ..Default::default()
            }],
        });
        let shuffle = |sequence_id| openstar_vfs::m3::Animation {
            sequence_id, flags: 1, weight: 100, blend_ms: 100, end_ms: 500, ..Default::default()
        };
        a.sequences.extend([shuffle(606), shuffle(607)]);
        a
    }

    fn table() -> BonePriorities {
        BonePriorities::from_rows([(1, 0, 10), (2, 0, 30), (14, 0, 25)])
    }

    /// The legs' and the chest's heading in degrees at `now_ms`, positive to the left.
    fn headings(a: &mut Animator, turn: TurnPose, now_ms: f32) -> [f32; 2] {
        a.turn(&turn, now_ms, Some(&table()));
        a.advance(now_ms);
        let pose = a.pose(now_ms);
        [0, 1].map(|i: usize| {
            let v = pose[i].transform_vector3(Vec3::Z);
            v.x.atan2(v.z).to_degrees().round()
        })
    }

    fn twist(twist: f32) -> TurnPose {
        TurnPose { twist, ..Default::default() }
    }

    #[test]
    fn the_chest_turns_back_by_the_bodys_turn_and_the_legs_stay() {
        let mut a = figure();
        // A body left of the facing looks right.
        assert_eq!(headings(&mut a, twist(FRAC_PI_4), 0.0), [0.0, -45.0]);
        assert_eq!(headings(&mut a, twist(FRAC_PI_2 / 3.0), 10.0), [0.0, -30.0]);
        assert_eq!(headings(&mut a, twist(-FRAC_PI_4), 20.0), [0.0, 45.0]);
        assert_eq!(headings(&mut a, twist(0.0), 30.0), [0.0, 0.0]);
    }

    #[test]
    fn a_sequence_can_keep_the_look_off_but_not_the_strafe() {
        let mut a = figure();
        a.layers[0].clip.flags = 0xf;
        assert_eq!(headings(&mut a, twist(FRAC_PI_4), 0.0), [0.0, 0.0]);
        let diagonal = TurnPose { diagonal: FRAC_PI_4, ..Default::default() };
        assert_eq!(headings(&mut a, diagonal, 10.0), [0.0, 45.0]);
        // Cleared, it fades out.
        assert_eq!(headings(&mut a, twist(0.0), 20.0), [0.0, 45.0]);
        assert_eq!(headings(&mut a, twist(0.0), 95.0)[1].abs(), 23.0);
        assert_eq!(headings(&mut a, twist(0.0), 180.0), [0.0, 0.0]);
    }

    #[test]
    fn the_shuffle_plays_over_the_stand_until_it_is_told_to_stop() {
        let mut a = figure();
        let shuffling = |a: &Animator| a.plays().iter().any(|(c, _, until)| c.id == 607 && until.is_infinite());
        headings(&mut a, TurnPose { twist: 1.6, shuffle: Some(true), ..Default::default() }, 0.0);
        assert!(shuffling(&a));
        // The look goes on over it.
        assert_eq!(headings(&mut a, TurnPose { twist: FRAC_PI_4, shuffle: Some(true), ..Default::default() }, 200.0), [0.0, -45.0]);
        headings(&mut a, twist(0.0), 500.0);
        headings(&mut a, twist(0.0), 700.0);
        assert!(!shuffling(&a));
    }
}
