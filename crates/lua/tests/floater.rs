//! The text floaters as they live on the screen ([`openstar_lua::floater`]): their key frames, motion, anchors and
//! collisions, from `CombatFloater.ShowTextFloater` on.

use std::cell::Cell;
use std::rc::Rc;

use openstar_lua::combat_floater::Floaters;
use openstar_lua::floater::{FloaterLayer, FloaterStage};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_ui::Color;
use openstar_lua::{CombatFloaterLib, LuaRuntime, LuaUnit, UnitState, Units};

const SCREEN: (f32, f32) = (1000.0, 600.0);

/// Unit 7 at x 3, its chest (14) at y 2; 100 pixels to the metre from the bottom left. Unit 8 is behind the camera.
struct Stage {
    gone: Cell<bool>,
}

impl FloaterStage for Stage {
    fn anchor(&self, unit: u32, attachment: i32) -> Option<[f32; 3]> {
        let y = if attachment == 14 { 2.0 } else { 0.0 };
        (!self.gone.get()).then_some(if unit == 7 { [3.0, y, 0.0] } else { [0.0, 0.0, -1.0] })
    }
    fn project(&self, at: [f32; 3], [right, up]: [f32; 2]) -> Option<(f32, f32)> {
        (at[2] >= 0.0).then_some(((at[0] + right) * 100.0, SCREEN.1 - (at[1] + up) * 100.0))
    }
}

struct Test {
    rt: LuaRuntime,
    queue: Rc<Floaters>,
    layer: FloaterLayer,
    stage: Stage,
}

impl Test {
    fn new() -> Test {
        let units = Rc::new(Units::new(Formulas::from_rows([])));
        units.insert(7, UnitState::default());
        units.insert(8, UnitState::default());
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(units);
        let lib = CombatFloaterLib::new();
        let queue = lib.floaters();
        rt.register(lib).unwrap();
        rt.lua().globals().set("u", LuaUnit(7)).unwrap();
        rt.lua().globals().set("behind", LuaUnit(8)).unwrap();
        rt.eval("t", "require 'CombatFloater' show = CombatFloater.ShowTextFloater").unwrap();
        Test { rt, queue, layer: FloaterLayer::default(), stage: Stage { gone: Cell::new(false) } }
    }

    fn run(&mut self, code: &str) {
        self.rt.eval("t", code).unwrap();
        self.tick(0.0);
    }

    fn tick(&mut self, dt: f64) {
        self.layer.tick(&self.queue, dt);
        // Every text is 40 by 20.
        self.layer.place(&self.stage, SCREEN, &mut |_, _| (40.0, 20.0));
    }

    fn places(&self) -> Vec<(f32, f32)> {
        self.layer.shown().map(|s| (s.2 .0.round(), s.2 .1.round())).collect()
    }

    /// Scale, alpha and colour of the oldest.
    fn look(&self) -> (f32, f32, Color) {
        let look = self.layer.shown().next().expect("a floater").1;
        let round = |v: f32| (v * 1000.0).round() / 1000.0;
        (round(look.scale), round(look.alpha), look.color)
    }
}

#[test]
fn key_frames_run_between_the_frames_that_set_them() {
    let mut t = Test::new();
    // The middle frame sets only the colour, so the scale runs past it.
    t.run(
        "show(u, 'x', { nColor = 0x00ff00, arFrames = { { fTime = 0, fScale = 2 }, { fTime = 0.5, nColor = 0xff0000 }, \
         { fTime = 1, fScale = 1, fAlpha = 1 }, { fTime = 2, fAlpha = 0 } } })",
    );
    let (green, red) = (Color::rgba(0.0, 1.0, 0.0, 1.0), Color::rgba(1.0, 0.0, 0.0, 1.0));
    assert_eq!(t.look(), (2.0, 1.0, green));
    t.tick(0.25);
    assert_eq!(t.look(), (1.75, 1.0, Color::rgba(0.5, 0.5, 0.0, 1.0)));
    t.tick(0.25);
    assert_eq!(t.look(), (1.5, 1.0, red));
    t.tick(1.0);
    assert_eq!(t.look(), (1.0, 0.5, red));
    // It ends with its last frame.
    t.tick(0.49);
    assert_eq!(t.layer.len(), 1);
    t.tick(0.02);
    assert!(t.layer.is_empty());
}

#[test]
fn durations_and_fades_make_frames() {
    let mut t = Test::new();
    t.run(
        "show(u, 'x', { fDuration = 2, fFadeInDuration = 0.2, fFadeOutDuration = 0.5, fEndHoldDuration = 1, \
         fAlpha = 0.8, fVelocityMagnitude = 1 })",
    );
    assert_eq!((t.look().0, t.look().1, t.look().2), (1.0, 0.0, Color::WHITE));
    t.tick(0.1);
    assert_eq!(t.look().1, 0.4);
    t.tick(1.9);
    assert_eq!((t.look().1, t.places()), (0.8, vec![(300.0, 400.0)]));
    // Held where it is, and faded out at the end of the hold.
    t.tick(0.75);
    assert_eq!((t.look().1, t.places()), (0.4, vec![(300.0, 400.0)]));
    t.tick(0.26);
    assert!(t.layer.is_empty());
    // Nothing says how long.
    t.run("show(u, 'x', {})");
    assert!(t.layer.is_empty());
}

#[test]
fn a_floater_starts_at_its_units_point_and_moves() {
    let mut t = Test::new();
    // Half a metre below the chest, then up from 0.5 s on, a metre a second.
    t.run(
        "show(u, 'x', { eLocation = 14, fOffset = -0.5, arFrames = { { fTime = 0 }, \
         { fTime = 0.5, fVelocityDirection = 0, fVelocityMagnitude = 1 }, { fTime = 1.5, fVelocityDirection = 0 }, \
         { fTime = 2 } } })",
    );
    assert_eq!(t.places(), [(300.0, 450.0)]);
    // One long step crosses the frame all the same.
    t.tick(1.0);
    assert_eq!(t.places(), [(300.0, 400.0)]);
    t.tick(0.75);
    assert_eq!(t.places(), [(300.0, 350.0)]);
    // A unit that goes leaves it where it was.
    t.stage.gone.set(true);
    t.tick(0.0);
    assert_eq!(t.places(), [(300.0, 350.0)]);
}

#[test]
fn directions_accelerations_and_delays() {
    let mut t = Test::new();
    t.run(
        "show(u, 'x', { fDuration = 9, nDelay = 500, fOffset = 1, fOffsetDirection = 90, \
         fAccelerationDirection = 180, fAccelerationMagnitude = -2 })",
    );
    assert!(t.places().is_empty() && t.layer.len() == 1);
    t.tick(1.5);
    // A second after the delay: half of 2 m/s2, up. 90 degrees is left.
    assert_eq!(t.places(), [(200.0, 500.0)]);
}

#[test]
fn a_range_picks_one_value_within_it() {
    let mut t = Test::new();
    t.run("for i = 1, 20 do show(u, 'x', { fDuration = 9, eCollisionMode = 2, fVelocityMagnitude = 2, fVelocityMagnitudeRange = 2 }) end");
    // More than the 5 a unit may have by default: the oldest went.
    assert_eq!(t.layer.len(), 5);
    t.tick(1.0);
    let ups: Vec<f32> = t.places().iter().map(|p| 600.0 - p.1).collect();
    assert!(ups.iter().all(|u| (100.0..=300.0).contains(u)), "{ups:?}");
    assert!(ups.iter().any(|u| *u != ups[0]), "{ups:?}");
}

#[test]
fn screen_floaters_go_by_pixels_from_the_centre() {
    let mut t = Test::new();
    t.run("show(behind, 'zone', { fDuration = 1, bUseScreenPos = true, fOffset = -280, eCollisionMode = 2 }) show(behind, 'x', { fDuration = 1 })");
    // The unit behind the camera shows its other floater nowhere.
    assert_eq!(t.places(), [(500.0, 20.0)]);
}

#[test]
fn new_floaters_keep_clear_of_their_units_others() {
    let mut t = Test::new();
    t.run("for i = 1, 3 do show(u, 'x', { fDuration = 9, eCollisionMode = 1 }) end");
    assert_eq!(t.places(), [(300.0, 600.0), (300.0, 620.0), (300.0, 640.0)]);
    t.run("CombatFloater.HideTextFloater(u)");
    t.run("for i = 1, 3 do show(u, 'x', { fDuration = 9, eCollisionMode = 0, fExpandCollisionBoxWidth = 2 }) end");
    assert_eq!(t.places(), [(300.0, 600.0), (380.0, 600.0), (220.0, 600.0)]);
    // Ignoring collisions it neither moves nor is in the way.
    t.run("CombatFloater.HideTextFloater(u)");
    t.run("show(u, 'x', { fDuration = 9, eCollisionMode = 2 }) show(u, 'x', { fDuration = 9, eCollisionMode = 1 })");
    assert_eq!(t.places(), [(300.0, 600.0), (300.0, 600.0)]);
}

#[test]
fn a_floater_hidden_by_its_handle_goes_and_one_that_runs_out_is_told() {
    let mut t = Test::new();
    t.run("first = show(u, 'a', { fDuration = 9, eCollisionMode = 2 }) show(u, 'b', { fDuration = 1, eCollisionMode = 2 })");
    assert_eq!(t.layer.len(), 2);
    t.run("CombatFloater.HideTextFloater(first)");
    assert_eq!(t.layer.len(), 1);
    // Hidden: the addon knows. Run out: `MessageFinished` is owed.
    assert!(t.layer.take_ended().is_empty());
    t.tick(2.0);
    assert_eq!((t.layer.len(), t.layer.take_ended().len()), (0, 1));
}

#[test]
fn the_oldest_goes_past_the_limits() {
    let mut t = Test::new();
    t.run(
        "CombatFloater.SetMaxFloaterCount(3) CombatFloater.SetMaxFloaterPerUnitCount(2) \
         for _, s in ipairs({ 'a', 'b', 'c' }) do show(u, s, { fDuration = 9 }) end \
         for _, s in ipairs({ 'd', 'e' }) do show(behind, s, { fDuration = 9, bUseScreenPos = true }) end",
    );
    let texts: Vec<_> = t.layer.shown().map(|s| s.0.to_owned()).collect();
    assert_eq!(texts, ["c", "d", "e"]);
}
