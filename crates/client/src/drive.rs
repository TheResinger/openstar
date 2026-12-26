//! `OPENSTAR_DRIVE=<file>`: a script outside the client gives the window client commands by adding lines to that
//! file, to compare a play session with the real client's (`docs/agents/debugging.md`). Lines there at the start are
//! run too. What each prints goes to the log's `drive` target.

use crate::lua_host::LuaHost;
use crate::play::WorldSession;
use glam::Vec3;
use openstar_net::NetHandle;
use openstar_protocol::wire;
use std::time::{Duration, Instant};

/// How often the file is read.
const EVERY: Duration = Duration::from_millis(50);
/// A walk that comes no nearer for this long is given up.
const STUCK: Duration = Duration::from_secs(4);

pub struct Drive {
    path: String,
    read: usize,
    at: Instant,
    walk: Option<Walk>,
    /// The cast ids `activate` gives, clear of the client's own.
    casts: u32,
}

struct Walk {
    to: Vec3,
    /// The corners after `to`, the last first.
    then: Vec<Vec3>,
    within: f32,
    nearest: f32,
    nearest_at: Instant,
}

impl Drive {
    pub fn from_env() -> Option<Drive> {
        let path = std::env::var("OPENSTAR_DRIVE").ok()?;
        Some(Drive { path, read: 0, at: Instant::now(), walk: None, casts: 0x10000 })
    }

    /// Run the lines added since, and keep a walk going.
    pub fn tick(&mut self, session: &mut WorldSession, lua: &LuaHost, net: Option<&NetHandle>) {
        self.keep_walking(session);
        if self.at.elapsed() < EVERY || session.is_loading() {
            return;
        }
        self.at = Instant::now();
        let Ok(text) = std::fs::read_to_string(&self.path) else { return };
        // A line still being written waits for its end.
        let whole = text.rfind('\n').map_or(0, |i| i + 1);
        let new = text.get(self.read..whole).unwrap_or("").to_owned();
        self.read = whole;
        for line in new.lines().map(str::trim).filter(|l| !l.is_empty()) {
            self.run(line, session, lua, net);
        }
    }

    fn keep_walking(&mut self, session: &mut WorldSession) {
        let Some(walk) = &mut self.walk else { return };
        let away = (walk.to - Vec3::from_array(session.position())) * Vec3::new(1.0, 0.0, 1.0);
        let far = away.length();
        if far < walk.nearest - 0.1 {
            (walk.nearest, walk.nearest_at) = (far, Instant::now());
        }
        let there = far <= walk.within;
        if let Some(next) = walk.then.pop_if(|_| there) {
            (walk.to, walk.nearest, walk.nearest_at) = (next, f32::MAX, Instant::now());
        } else if there || walk.nearest_at.elapsed() > STUCK {
            let how = if there { "there" } else { "stuck" };
            log::info!(target: "drive", "walk: {how} at {:?}, {far:.1} m off", session.position());
            session.drive(None, false);
            self.walk = None;
        } else {
            session.drive(Some((away, None)), true);
        }
    }

    fn run(&mut self, line: &str, session: &mut WorldSession, lua: &LuaHost, net: Option<&NetHandle>) {
        let (cmd, rest) = line.split_once(' ').unwrap_or((line, ""));
        let nums: Vec<f32> = rest.split_whitespace().filter_map(|n| n.parse().ok()).collect();
        let here = Vec3::from_array(session.position());
        match (cmd, nums.as_slice()) {
            ("lua", _) => log::info!(target: "drive", "{} => {}", rest, lua.debug_eval(rest)),
            ("pos", _) => log::info!(target: "drive", "at {here:?} yaw {:.2} {}", session.yaw(), session.told()),
            // `walk <x> <z> [<within m>]`: run there, as autorun does, facing it.
            ("walk", [x, z, rest @ ..]) => {
                let to = Vec3::new(*x, here.y, *z);
                let within = rest.first().copied().unwrap_or(1.0);
                self.walk = Some(Walk { to, then: Vec::new(), within, nearest: f32::MAX, nearest_at: Instant::now() });
            }
            // `way <within m> <x> <z> <x> <z> ...`: the same from corner to corner without a stop, as for a ride.
            ("way", [within, corners @ ..]) if corners.len() >= 2 => {
                let mut then: Vec<Vec3> = corners.as_chunks().0.iter().rev().map(|&[x, z]| Vec3::new(x, here.y, z)).collect();
                let to = then.pop().expect("two numbers or more");
                self.walk = Some(Walk { to, then, within: *within, nearest: f32::MAX, nearest_at: Instant::now() });
            }
            // `face <x> <z> [<pitch>]`: turn the figure and the camera toward a place.
            ("face", [x, z, rest @ ..]) => {
                session.drive(Some((Vec3::new(*x, here.y, *z) - here, Some(rest.first().copied().unwrap_or(-0.2)))), false);
            }
            // `hold <InputAction id>` and `release <InputAction id>`: an action as if its key were down (24 forward, 36 jump,
            // 150 down in the water).
            ("hold" | "release", [action]) => session.hold_action(*action as u32, cmd == "hold"),
            // `put <x> <y> <z>`: be there at once, in a world with no server (on one, it moves the player).
            ("put", [x, y, z]) if session.is_offline() => session.put(Vec3::new(*x, *y, *z)),
            ("stop", _) => {
                self.walk = None;
                session.drive(None, false);
            }
            ("near", _) => {
                let mut units: Vec<_> =
                    session.entities().positions().map(|(id, at, creature)| (at.distance(here), id, at, creature)).collect();
                units.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (far, id, at, creature) in units.into_iter().take(nums.first().map_or(10, |&n| n as usize)) {
                    let name = lua.debug_eval(&format!("local u = GameLib.GetUnitById({id}) return u and u:GetName()"));
                    log::info!(target: "drive", "{id:#x} ({id}) creature {creature} {name} {far:.1} m at {at:.1}");
                }
            }
            // `activate <unit id>`: ask the server to, whether or not the unit offers it here.
            ("activate", _) => {
                let unit = rest.trim().trim_start_matches("0x");
                let id = u32::from_str_radix(unit, if rest.contains("0x") { 16 } else { 10 }).unwrap_or(0);
                self.casts += 1;
                if let Some(net) = net {
                    net.send(&wire::ActivateTarget { client_cast_id: self.casts, target_unit_id: id });
                }
            }
            // `csi <casting id> <Spell4Base id>`: tell the server that a client-side interaction began and went well.
            ("csi", [cast, base]) => {
                for interaction_result in [3, 1] {
                    if let Some(net) = net {
                        let (casting_id, spell4_base_id_plus_one) = (*cast as u32, *base as u32 + 1);
                        net.send(&wire::SpellInteractionResult { casting_id, interaction_result, spell4_base_id_plus_one });
                    }
                }
            }
            _ => log::warn!(target: "drive", "unknown command `{line}`"),
        }
    }
}
