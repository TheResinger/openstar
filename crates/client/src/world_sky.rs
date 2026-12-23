//! Which sky the world is under: the one of the cell the player stands in, or one that a client event sets over it
//! ([`openstar_rules::client_event`], `spec/rules/phasing.md` §6), as `Sky\Death.sky` over the dead. The other sky comes
//! in and goes at the rate the skies' files give (`spec/rules/weather.md` §4), the world's light, its grade and
//! colour correction, its fog and the dome's colour going from one's to the other's. The skies are read on threads of
//! their own.
//!
//! **PROVISIONAL**: only one sky's models are drawn, those of the one with the larger share, where the client fades
//! both. The neighbouring cells' skies do not blend at all yet.
//!
//! [`openstar_rules::client_event`]: openstar_lua::openstar_rules::client_event

use std::collections::HashMap;
use std::sync::Arc;
use std::thread::JoinHandle;

use openstar_lua::openstar_rules::client_event::{ClientEvents, EVENT_DEATH};
use openstar_lua::Units;
use openstar_tables::format::Tbl;
use openstar_vfs::sky::Sky;
use openstar_vfs::FileSystem;

use crate::scene::{OtherSky, Scene};
use crate::world::PreparedSky;

const EVENTS: &str = "ClientData://DB/ClientEvent.tbl";
const ACTIONS: &str = "ClientData://DB/ClientEventAction.tbl";

/// The sky of the place and the one over it.
pub struct WorldSkies {
    fs: Arc<FileSystem>,
    events: ClientEvents,
    /// Whether the player was dead last frame.
    dead: bool,
    clock_ms: f64,
    /// The sky being read and decoded, by `WorldSky` id, and one that is but whose turn has not come.
    job: Option<(u32, JoinHandle<PreparedSky>)>,
    prepared: Option<PreparedSky>,
    /// The light of the skies read: the cell's, the one over it and the one shown.
    skies: HashMap<u32, Arc<Sky>>,
    over: Over,
}

/// The sky over the place's own (group 2 of the sky manager's weights).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Over {
    /// 0 for none.
    id: u32,
    /// 0 none of it, 1 nothing else.
    share: f32,
}

impl Over {
    /// `dt` seconds on toward `wanted`, whose light is there, or without one away; `rate` gives a sky's blend rate.
    fn advance(&mut self, dt: f32, wanted: Option<u32>, cell: Option<u32>, rate: impl Fn(u32) -> f32) {
        if let Some(id) = wanted.filter(|&id| id != self.id) {
            // PROVISIONAL: one sky over another takes its place at once; the client fades between the two.
            self.id = id;
        }
        let under = cell.map_or_else(|| rate(self.id), &rate);
        let step = (under + (rate(self.id) - under) * self.share) * dt;
        self.share = (self.share + if wanted.is_some() { step } else { -step }).clamp(0.0, 1.0);
        if self.share <= 0.0 && wanted.is_none() {
            *self = Over::default();
        }
    }
}

impl WorldSkies {
    pub fn new(fs: Arc<FileSystem>, world: u32) -> WorldSkies {
        let table = |path: &str| {
            let bytes = fs.read(path).map_err(anyhow::Error::from);
            bytes.and_then(|b| Ok(Tbl::parse(b)?)).map_err(|e| log::warn!("{path}: {e:#}")).ok()
        };
        let events = table(EVENTS).zip(table(ACTIONS)).and_then(|(e, a)| {
            ClientEvents::from_tbls(&e, &a).map_err(|e| log::warn!("{EVENTS}: {e}")).ok()
        });
        let mut events = events.unwrap_or_default();
        events.enter(world);
        WorldSkies {
            fs,
            events,
            dead: false,
            clock_ms: 0.0,
            job: None,
            prepared: None,
            skies: HashMap::new(),
            over: Over::default(),
        }
    }

    /// Whether a sky is still being read.
    pub fn reading(&self) -> bool {
        self.job.is_some()
    }

    /// The weather's skies: the place's, giving way to the one over it.
    pub fn weather(&self, mut place: Vec<(u32, f32)>) -> Vec<(u32, f32)> {
        if self.over.share > 0.0 {
            for (_, weight) in &mut place {
                *weight *= 1.0 - self.over.share;
            }
            place.push((self.over.id, self.over.share));
        }
        place
    }

    /// The skies whose winds blow, with their weights: that of the cell whose sky is `cell`, and the one over it.
    /// **PROVISIONAL**: not the neighbouring cells' skies.
    pub fn winds(&self, cell: Option<u32>) -> Vec<(u32, Arc<Sky>, f32)> {
        let both = [(cell, 1.0 - self.over.share), (Some(self.over.id), self.over.share)];
        let of = |(id, weight): (Option<u32>, f32)| Some((id?, self.skies.get(&id?)?.clone(), weight));
        both.into_iter().filter(|b| b.1 > 0.0).filter_map(of).collect()
    }

    /// One frame, `dt` seconds on, in the cell whose sky is `cell`.
    pub fn tick(&mut self, dt: f32, scene: &mut Scene, cell: Option<u32>, units: Option<&Units>) {
        self.follow_events(dt, units);
        self.collect();
        let (shown, wanted) = (scene.world_sky(), self.events.sky());
        let ready = wanted.filter(|id| self.skies.contains_key(id));
        let rate = |id: u32| self.skies.get(&id).map_or(1.0, |s| s.blend_rate);
        self.over.advance(dt, ready, cell, rate);
        let due = if self.over.share >= 0.5 { Some(self.over.id) } else { cell };
        if let Some(sky) = self.prepared.take_if(|p| Some(p.id) == due && shown != due) {
            let _s = crate::frame_profile::span("stream: sky");
            scene.world_set_sky(&sky);
        }
        // Read what is to show, then what will.
        let shown = scene.world_sky();
        let next = [due, wanted, cell.filter(|_| self.over.id != 0)];
        if let Some(id) = next.into_iter().flatten().find(|&id| shown != Some(id)) {
            self.read(id);
        }
        let under = shown == Some(self.over.id);
        let share = if under { 1.0 - self.over.share } else { self.over.share };
        let other = if under { cell } else { Some(self.over.id) };
        // The place's colour correction stays under a sky without one, so its sky is told even when nothing else is
        // left of it.
        let other = other.and_then(|id| self.skies.get(&id)).filter(|_| share > 0.0 || under);
        scene.world_blend_sky(other.map(|s| OtherSky { sky: s.clone(), share, over: !under }));
        let over = self.over.id;
        self.skies.retain(|id, _| [Some(over), wanted, cell, shown].contains(&Some(*id)));
    }

    fn follow_events(&mut self, dt: f32, units: Option<&Units>) {
        self.clock_ms += f64::from(dt) * 1000.0;
        let now_ms = self.clock_ms as u64 as u32;
        let Some((units, player)) = units.and_then(|u| Some((u, u.player()?))) else { return };
        // An event with no prerequisite always may.
        let passes = |id: u32| id == 0 || units.check_prerequisite(player, id) == Some(true);
        let dead = units.get(player).is_some_and(|u| u.dead);
        if std::mem::replace(&mut self.dead, dead) != dead {
            self.events.trigger(EVENT_DEATH, dead.into(), now_ms, passes);
        }
        self.events.advance(now_ms, passes);
    }

    fn read(&mut self, sky: u32) {
        if self.job.as_ref().is_some_and(|(id, _)| *id == sky) || self.prepared.as_ref().is_some_and(|p| p.id == sky) {
            return;
        }
        let fs = self.fs.clone();
        let job = std::thread::Builder::new().name("world-sky".into()).spawn(move || PreparedSky::load(fs, sky));
        match job {
            // A job for another sky still running is left to finish on its own.
            Ok(job) => self.job = Some((sky, job)),
            Err(e) => log::warn!("world: sky thread: {e}"),
        }
    }

    /// Take the sky that has been read.
    fn collect(&mut self) {
        let Some((id, job)) = self.job.take_if(|(_, job)| job.is_finished()) else { return };
        match job.join() {
            Ok(prepared) => {
                self.skies.extend(prepared.sky.clone().map(|s| (id, s)));
                self.prepared = Some(prepared);
            }
            Err(_) => log::warn!("world: reading sky {id} panicked"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sky_comes_over_and_goes_at_its_rate() {
        let rate = |id: u32| if id == 97 { 0.5 } else { 1.0 };
        let mut over = Over::default();
        over.advance(1.0, None, Some(3), rate);
        assert_eq!(over, Over::default());
        // From the place's rate to its own.
        over.advance(0.5, Some(97), Some(3), rate);
        assert_eq!(over, Over { id: 97, share: 0.5 });
        over.advance(0.4, Some(97), Some(3), rate);
        assert!((over.share - 0.8).abs() < 1e-6);
        over.advance(5.0, Some(97), Some(3), rate);
        assert_eq!(over.share, 1.0);
        over.advance(1.0, None, Some(3), rate);
        assert_eq!(over, Over { id: 97, share: 0.5 });
        over.advance(1.0, None, Some(3), rate);
        assert_eq!(over, Over::default());
    }
}
