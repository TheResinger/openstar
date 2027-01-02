//! The controller's cone (`docs/CONTROLLER.md`).

use openstar_lua::targeting::{Cone, ConeUnit};

const CONE: Cone = Cone { half_angle: 0.6, range: 40.0 };

fn unit(id: u32, degrees: f32, distance: f32) -> ConeUnit {
    ConeUnit { id, angle: degrees.to_radians(), distance }
}

#[test]
fn the_best_is_near_the_middle_and_near() {
    // Straight ahead at 12 m beats 9 m at the cone's edge, but not 5 m a little aside.
    assert_eq!(CONE.best(&[unit(1, 33.0, 9.0), unit(2, 0.0, 12.0)]), Some(2));
    assert_eq!(CONE.best(&[unit(1, 8.0, 5.0), unit(2, 0.0, 12.0)]), Some(1));
    assert_eq!(CONE.best(&[unit(1, 50.0, 9.0), unit(2, 0.0, 41.0), unit(3, 180.0, 2.0)]), None);
    // Right beside the player a unit counts out to a right angle.
    assert_eq!(CONE.best(&[unit(1, 80.0, 3.0)]), Some(1));
}

#[test]
fn right_goes_to_the_right_and_wraps() {
    let units = [unit(1, 10.0, 30.0), unit(2, -20.0, 8.0), unit(3, 25.0, 12.0), unit(4, 120.0, 20.0)];
    assert_eq!(CONE.next(&units, 2, true), Some(1));
    assert_eq!(CONE.next(&units, 1, true), Some(3));
    assert_eq!(CONE.next(&units, 3, true), Some(2));
    assert_eq!(CONE.next(&units, 2, false), Some(3));
    // No target, or one outside the cone: the best.
    assert_eq!(CONE.next(&units, 0, true), CONE.best(&units));
    assert_eq!(CONE.next(&units, 4, false), CONE.best(&units));
    assert_eq!(CONE.next(&units[..1], 1, true), Some(1), "the only one stays");
}
