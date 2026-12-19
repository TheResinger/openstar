//! `spec/rules/creature-presentation.md` §5.1: which units die, and the sequence a dead one plays and then lies in.

use crate::unit::kind;

/// `Default_Death`: what a model without the unit's own death plays (`0x14046ce8e`).
pub const SEQ_DEATH: u16 = 165;
/// The `ModelBonePriority.BoneSetID` of a death (`FUN_14046cdc0`): it holds the whole skeleton over everything else.
pub const DEATH_CLASS: u32 = 4;
/// `Creature2.uiFlags` (`unit + 0x28`) 0x100: the unit lies dead without having died (`FUN_14045ba00`).
pub const UI_FLAG_LIES_DEAD: u32 = 0x100;

/// Unit kinds that never become dead (`FUN_14045ec90`, the mask it tests at `0x14045ecaf`; the spawn tests the same
/// one at `0x140457a53`).
const IMMORTAL_KINDS: u64 = 0x10_42ce_5d12;

/// `unit_kind` of a mount.
const MOUNT: u32 = 7;

/// Whether a unit of `kind` can be dead.
pub fn is_mortal(kind: u32) -> bool {
    kind >= 64 || IMMORTAL_KINDS >> kind & 1 == 0
}

/// The death of a unit of `kind` in `posture` (`unit + 0x1b8`) and locomotion `mode` (`unit + 0x1088`: 0 land, 1
/// swim, 2 hover, 3 fly), `clustered` when it belongs to a unit cluster (`FUN_14046e5f0`).
///
/// **PROVISIONAL**: the first test there is the vtable's `+0x20` on a unit whose vehicle type is not 5; taken to be
/// the vehicles' and mounts' own, with the type left out.
pub fn death_sequence(unit_kind: u32, posture: u32, mode: u32, clustered: bool) -> u16 {
    if matches!(unit_kind, kind::VEHICLE | MOUNT) {
        return 1614; // Default_Dismount
    }
    if unit_kind == 27 {
        return SEQ_DEATH;
    }
    match (posture, mode, clustered) {
        (3, ..) => 1111, // AP_State0_Death
        (4, ..) => 1114,
        (5, ..) => 1117,
        (11, ..) => 6675,
        (_, 1, _) => 692, // Default_Swim_Drown
        (_, 2, false) => 621, // Default_Hover_Death
        (_, 2, true) => 1711,
        (_, 3, false) => 1876, // Default_Fly_Death
        (_, 3, true) => 1886,
        (_, _, false) => SEQ_DEATH,
        (_, _, true) => 1547, // Default_Death_Fast
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creatures_die_and_props_do_not() {
        assert!(is_mortal(0) && is_mortal(20) && is_mortal(99));
        // A chest, a door.
        assert!(!is_mortal(1) && !is_mortal(4));
    }

    #[test]
    fn the_death_follows_the_posture_the_mode_and_the_cluster() {
        assert_eq!([false, true].map(|c| death_sequence(0, 0, 0, c)), [165, 1547]);
        assert_eq!([1, 2, 3].map(|m| death_sequence(0, 0, m, false)), [692, 621, 1876]);
        assert_eq!([1, 2, 3].map(|m| death_sequence(0, 0, m, true)), [692, 1711, 1886]);
        // A posture's own death comes before the mode.
        assert_eq!([3, 4, 5, 11].map(|p| death_sequence(0, p, 2, true)), [1111, 1114, 1117, 6675]);
        assert_eq!(death_sequence(27, 3, 0, true), 165);
    }
}
