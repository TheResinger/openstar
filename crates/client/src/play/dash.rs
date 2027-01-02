//! The player's dash in the window: the keys that ask for one (`FUN_14039eff0`) and its frames in the walk
//! (`FUN_1403a25c0`). The rules are `openstar_rules::dash`'s, the client's checks `openstar_lua::dash`'s.

use openstar_lua::input_dispatch::ActionEvent;
use openstar_lua::openstar_rules::dash::{Asked, Dash, Direction, Frame, Kind, MoveKeys};
use openstar_lua::Units;

use super::pad::eight_ways;
use super::{
    WorldSession, ACTION_MOUSE_LOOK, ACTION_MOUSE_TURN, ACTION_MOVE_BACKWARD, ACTION_MOVE_FORWARD,
    ACTION_STRAFE_LEFT, ACTION_STRAFE_RIGHT, ACTION_TURN_LEFT, ACTION_TURN_RIGHT,
};

const DEMO_SECONDS: f32 = 3.0;

/// The player's dash, if one is under way.
#[derive(Debug, Default)]
pub(super) struct PlayerDash {
    now: Option<Dash>,
    /// This frame's `SetState` bits.
    pub state: u32,
    /// The server is told of this frame whatever the send interval: an evade dash moves on it, or has just ended
    /// (`FUN_14057a2c0`). A knockdown break is told at the interval.
    pub told: bool,
    /// An evade dash has just begun: its visuals ([`DASH_VISUALS_FORMULA`]) are still to be played.
    ///
    /// [`DASH_VISUALS_FORMULA`]: openstar_lua::openstar_rules::camera::DASH_VISUALS_FORMULA
    pub began: bool,
    /// `OPENSTAR_WORLD_DASH`'s dash, and the seconds until it starts again.
    demo: Option<(Kind, Asked, f32)>,
}

impl PlayerDash {
    /// `OPENSTAR_WORLD_DASH=<forward|back|left|right> [roll]` dashes that way in an offline world every 3 s, or rolls as
    /// out of a knockdown, to capture it.
    pub fn new(offline: bool) -> PlayerDash {
        let value = std::env::var("OPENSTAR_WORLD_DASH").ok().filter(|_| offline).unwrap_or_default();
        let mut words = value.split_whitespace();
        let direction = match words.next() {
            Some("forward") => Direction::Forward,
            Some("back") => Direction::Backward,
            Some("left") => Direction::Left,
            Some("right") => Direction::Right,
            _ => return PlayerDash::default(),
        };
        let kind = if words.next() == Some("roll") { Kind::KnockdownBreak } else { Kind::Evade };
        PlayerDash { demo: Some((kind, Asked::straight(direction), DEMO_SECONDS)), ..Default::default() }
    }

    /// `dt` seconds on toward the next dash of `OPENSTAR_WORLD_DASH`.
    pub fn demo(&mut self, dt: f32, units: Option<&Units>) {
        let (Some((kind, asked, left)), Some(units)) = (&mut self.demo, units) else { return };
        *left -= dt;
        if *left <= 0.0 {
            *left = DEMO_SECONDS;
            self.now = Some(Dash::new(*kind, *asked, units.formulas()));
            self.began = *kind == Kind::Evade;
        }
    }

    /// Whether one is under way, its wait included (world `+0x78d8`, `+0x78ec`).
    pub fn active(&self) -> bool {
        self.now.is_some()
    }

    /// The full speed (m/s) of the one under way, its wait included, which nothing it runs into is hurt by (`0x1403a550a`).
    pub fn full_speed(&self, units: Option<&Units>) -> Option<f32> {
        self.now.zip(units).map(|(dash, units)| dash.kind.rates(units.formulas()).speed)
    }

    pub fn stop(&mut self) {
        *self = PlayerDash { demo: self.demo, ..Default::default() };
    }

    /// The next frame, `dt` seconds on. Crowd control that holds the figure ends an evade dash (`FUN_1403a6590`) and
    /// not a knockdown break, which goes on in place until the server ends the knockdown.
    pub fn frame(&mut self, dt: f32, no_move: bool) -> Option<Frame> {
        self.told = self.now.is_some_and(|d| d.kind == Kind::Evade);
        if no_move && self.told {
            self.now = None;
        }
        let frame = self.now.as_mut().and_then(|d| d.frame(dt * 1000.0));
        if frame.is_none() {
            self.now = None;
        }
        self.state = frame.map_or(0, |f| f.state);
        frame
    }
}

impl WorldSession {
    /// Whether a dash is under way, the wait after a knockdown break included.
    pub fn dashing(&self) -> bool {
        self.dash.active()
    }

    /// An input action that may dash: the dash keys, and a move key tapped twice. `queue_max_ms` is
    /// `player.abilityQueueMax`.
    ///
    /// **PROVISIONAL**: a dash key acts on its press alone. The client's listener does not look at the direction, but
    /// the actions have no up and down state (`InputAction.tbl` `canHaveUpDownState`), so their bindings are taken to
    /// be clicks, which have no release.
    pub fn dash_action(&mut self, ev: &ActionEvent, units: &Units, queue_max_ms: u32) {
        // Not on a vehicle (`FUN_1403a25c0`).
        let ours = self.offline || self.control.is_some() && self.control == self.unit;
        let dead = self.entities.player_death().is_some();
        if !ev.down || self.loading || !ours || dead || self.dash.active() || self.jump {
            return;
        }
        let input = units.key_bindings();
        let down = |id| input.is_action_down(id);
        let mouse_turn = down(ACTION_MOUSE_TURN);
        let strafe = self.turn_keys_strafe(Some(units), mouse_turn);
        let (ahead, side) = eight_ways(self.pad.go);
        let keys = MoveKeys {
            forward: ahead > 0 || down(ACTION_MOVE_FORWARD) || self.autorun || (mouse_turn && down(ACTION_MOUSE_LOOK) && !self.auto_looks),
            backward: ahead < 0 || down(ACTION_MOVE_BACKWARD),
            left: side < 0 || down(ACTION_STRAFE_LEFT) || (strafe && down(ACTION_TURN_LEFT)),
            right: side > 0 || down(ACTION_STRAFE_RIGHT) || (strafe && down(ACTION_TURN_RIGHT)),
        };
        let (double_tap, back) = (self.settings.double_tap_to_dash, self.settings.dash_backward);
        let Some(asked) = Asked::by_action(ev.action, ev.double_hold(), double_tap, keys, back) else { return };
        let grounded = self.body.grounded && !self.body.sliding;
        if let Some(kind) = units.ask_dash(asked, grounded, queue_max_ms) {
            log::debug!(target: "move", "dash {kind:?} {asked:?}");
            self.dash.now = Some(Dash::new(kind, asked, units.formulas()));
            self.dash.began = kind == Kind::Evade;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use openstar_lua::openstar_rules::{FormulaRow, Formulas};

    fn formulas() -> Formulas {
        let row = |ints: [u32; 2], f: [f32; 2]| FormulaRow {
            ints: [ints[0], ints[1], 0, 0, 0],
            floats: [f[0], f[1], 0.0, 0.0, 0.0],
        };
        Formulas::from_rows([
            (267, row([0; 2], [20.0, 18.0])),
            (268, row([500, 500], [0.0; 2])),
            (283, row([500, 0], [0.0; 2])),
            (481, row([0; 2], [11.6, 0.0])),
            (482, row([600, 0], [0.0; 2])),
            (483, row([500, 0], [0.0; 2])),
        ])
    }

    fn dashing(kind: Kind) -> PlayerDash {
        let dash = Dash::new(kind, Asked::straight(Direction::Backward), &formulas());
        PlayerDash { now: Some(dash), ..Default::default() }
    }

    #[test]
    fn an_evade_dash_is_told_every_frame_and_once_more_as_it_ends() {
        let mut d = dashing(Kind::Evade);
        assert_eq!(d.frame(0.1, false).map(|f| (f.starts, f.state)), Some((true, 0x2000)));
        assert!(d.told && d.active());
        assert!(d.frame(0.4, false).is_some() && d.told);
        assert!(d.frame(0.1, false).is_none() && d.told && !d.active() && d.state == 0);
        assert!(d.frame(0.1, false).is_none() && !d.told);
    }

    #[test]
    fn crowd_control_ends_an_evade_dash_and_not_a_knockdown_break() {
        let mut d = dashing(Kind::Evade);
        assert!(d.frame(0.0, false).is_some());
        assert!(d.frame(0.1, true).is_none() && d.told && !d.active());
        let mut d = dashing(Kind::KnockdownBreak);
        assert_eq!(d.frame(0.0, true).map(|f| f.state), Some(0x10000));
        assert_eq!(d.frame(0.7, false).map(|f| (f.ahead, f.state)), Some((0, 0x20000)));
        assert!(!d.told && d.active());
    }

    #[test]
    fn an_evade_dash_keeps_to_its_move_and_a_break_is_steered_by_the_ground() {
        // How far the figure is at `at` seconds and where it stands with no key held. A break starts held by its
        // knockdown, so from rest.
        let run = |kind, fps: f32, at: f32| {
            let mut d = dashing(kind);
            let (mut v, mut metres, mut there) = (Vec3::ZERO, 0.0, 0.0);
            for i in 0..(2.0 * fps) as u32 {
                let frame = d.frame(1.0 / fps, false);
                let held = kind == Kind::KnockdownBreak && i == 0;
                let target = Vec3::Z * if held { 0.0 } else { frame.map_or(0.0, |f| f.speed) };
                if frame.is_some_and(|f| f.takes) {
                    v = target;
                }
                v = super::super::ground_velocity(v, target, 1.0 / fps);
                metres += v.z / fps;
                if (i as f32 + 1.0) / fps <= at {
                    there = metres;
                }
            }
            (there, metres)
        };
        for fps in [60.0, 144.0] {
            // The real client's evade dash on the level: 7.1 to 7.2 m at 471 ms, at rest after 7.56 m.
            let (there, stands) = run(Kind::Evade, fps, 0.471);
            assert!((there - 7.15).abs() < 0.25 && (stands - 7.56).abs() < 0.3, "{there} {stands}");
            // Its knockdown break: 3.84 m at 476 ms, at rest after 4.54 m. Ours is 0.65 m behind on the way: the
            // controller moves the unit by its velocity and half a tenth of a second of its acceleration
            // (`FUN_1407bb5f0`), which the walk does not do yet.
            let (there, stands) = run(Kind::KnockdownBreak, fps, 0.476);
            assert!((there - 3.84).abs() < 0.75 && (stands - 4.54).abs() < 0.4, "{there} {stands}");
        }
    }

    #[test]
    fn the_figure_plays_the_dash_and_its_end() {
        use openstar_lua::openstar_rules::locomotion::{dash_start, one_shot, Motion};
        assert_eq!([0x1102, 0x2102, 0x8100, 0x10102].map(dash_start), [7423, 7427, 6652, 6646].map(Some));
        assert_eq!([0x20100, 0x4100, 0x102].map(dash_start), [None; 3]);
        let go = |gear, strafe| Motion::Move { gear, strafe };
        let ends = [Motion::Idle, go(4, None), go(4, Some(false)), go(3, None), go(0, None)];
        let after = |start| ends.map(|to| one_shot(Motion::Dash(start), to, false).map(|o| o.0));
        assert_eq!(after(7423), [Some(7424), Some(7426), Some(7426), None, None]);
        assert_eq!(after(7427), [Some(7428), None, None, None, Some(7430)]);
        assert_eq!(one_shot(Motion::Dash(7423), go(3, Some(false)), false), None);
    }
}
