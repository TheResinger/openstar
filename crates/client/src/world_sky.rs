//! Which skies the world is under: those of the map's cell around the player, each by its weight there
//! ([`crate::world::skies_at`]), and one that a client event sets over them
//! ([`openstar_rules::client_event`], `spec/rules/phasing.md` §6), as `Sky\Death.sky` over the dead. The other sky comes
//! in and goes at the rate the skies' files give, and one of them fades into the next ([`Over`], `spec/rules/weather.md` §4). The scene adds them all up
//! ([`openstar_vfs::sky::blend`]) and draws their models; their clouds drift in a field of their own
//! ([`crate::clouds`]). The skies are read on threads of their own.
//!
//! While the camera is in a room of a building the room's sky comes over the place's own the same way, in the group
//! between the two (`FUN_140356560`, the scene's `+0xA40` and `+0x3B4`; `spec/rules/structure-i3.md` §4), for all but the
//! light of the open air ([`openstar_vfs::sky::blend::blend`]). The skies of the
//! rooms nearby are read too, as each lights its room ([`Scene::world_room_skies`]).
//!
//! A cinematic can put a sky over all of that, too ([`crate::play::cutscene`]). **PROVISIONAL**: it comes in and goes as an
//! event's does.
//!
//! **PROVISIONAL**: a cell that names no sky keeps the last one's, where the client takes the world's default.
//!
//! [`openstar_rules::client_event`]: openstar_lua::openstar_rules::client_event

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::thread::JoinHandle;

use openstar_lua::openstar_rules::client_event::{ClientEvents, EVENT_DEATH, EVENT_QUEST, EVENT_ZONE, EVENT_ZONE_WITHIN};
use openstar_lua::Units;
use openstar_tables::format::Tbl;
use openstar_vfs::sky::blend::Weights;
use openstar_vfs::sky::Sky;
use openstar_vfs::FileSystem;

use crate::clouds::{self, CloudField, CloudModel, CloudSky, CloudTables};
use crate::scene::Scene;
use crate::world::PreparedSky;

/// How long a sky that is not in effect any more is kept, so that walking along a border does not read it again.
const KEEP_MS: f64 = 20_000.0;

const EVENTS: &str = "ClientData://DB/ClientEvent.tbl";
const ACTIONS: &str = "ClientData://DB/ClientEventAction.tbl";

type CloudModels = HashMap<Arc<str>, Arc<CloudModel>>;

/// The skies of the place and the one over them.
pub struct WorldSkies {
    fs: Arc<FileSystem>,
    events: ClientEvents,
    /// Whether the player was dead last frame.
    dead: bool,
    /// The zone they were in then.
    zone: u32,
    /// What the quests' events' prerequisites came to, by quest; under 0 those of the events that have joined.
    quests: HashMap<u32, Vec<bool>>,
    clock_ms: f64,
    /// The sky being read and decoded with its clouds' models, by `WorldSky` id.
    job: Option<(u32, JoinHandle<(PreparedSky, CloudModels)>)>,
    /// Those that could not be read.
    missing: HashSet<u32>,
    /// The skies in the scene, and when each was last in effect.
    skies: HashMap<u32, (Arc<Sky>, f64)>,
    /// The place's, by id and weight, as last told.
    place: Vec<(u32, f32)>,
    /// The camera's room's.
    room: Over,
    over: Over,
    /// The sky a cinematic puts over the world, before any event's.
    pub cinematic: Option<u32>,
    cloud_tables: Arc<CloudTables>,
    cloud_models: CloudModels,
    clouds: CloudField,
}

/// A sky over the place's own (groups 1 and 2 of the sky manager's weights), and the one it takes the place of: the
/// scene's `+0xA60` (an event's) and `+0xA40` (a room's), with the group's share (`+0x3B8`, `+0x3B4`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Over {
    /// The one coming in or there (`+0x08`), 0 for none.
    id: u32,
    /// The one going (`+0x10`), 0 for none.
    old: u32,
    /// How far the one has taken the other's place (`+0x18`).
    turned: f32,
    /// How much of the group there is: 0 none of it, 1 nothing under it.
    share: f32,
}

impl Over {
    /// `dt` seconds on toward `wanted`, 0 for none (`FUN_1403724f0`): the one coming in at its own blend rate, one
    /// that only goes at `total`, that of all the skies in effect. `rate` gives a sky's.
    fn turn(&mut self, dt: f32, wanted: u32, total: f32, rate: impl Fn(u32) -> f32) {
        if wanted == self.id {
            let rate = if self.id != 0 { rate(self.id) } else { total };
            self.turned = (self.turned + rate * dt).min(1.0);
            if self.turned >= 1.0 {
                self.old = 0;
            }
        } else if wanted == self.old {
            // Back to the one that was going.
            std::mem::swap(&mut self.id, &mut self.old);
            self.turned = 1.0 - self.turned;
        } else {
            (self.old, self.id, self.turned) = (self.id, wanted, 0.0);
        }
    }

    /// The two skies' weights in their group, which count by their shares of the sum (`FUN_1403726d0`).
    fn weights(&self) -> [(u32, f32); 2] {
        match (self.id, self.old) {
            (id, 0) => [(id, 1.0), (0, 0.0)],
            (0, old) => [(old, 1.0), (0, 0.0)],
            (id, old) => [(id, self.turned), (old, 1.0 - self.turned)],
        }
    }

    /// How much of the group these two make up (`FUN_1403726d0`).
    fn most(&self) -> f32 {
        match (self.id, self.old) {
            (0, 0) => 0.0,
            (_, 0) => self.turned,
            (0, _) => 1.0 - self.turned,
            _ => 1.0,
        }
    }

    /// The blend rate of all the skies in effect with these over others whose rate together is `under`, `None` without
    /// any (`0x1407c7631`).
    fn total(&self, under: Option<f32>, rate: impl Fn(u32) -> f32) -> f32 {
        let own: f32 = self.weights().iter().filter(|w| w.0 != 0).map(|&(id, w)| rate(id) * w).sum();
        under.map_or(own, |under| under * (1.0 - self.share) + own * self.share)
    }

    /// An event's sky for a frame: it comes no faster than the skies there let it (`0x140356689`).
    fn advance(&mut self, dt: f32, wanted: Option<u32>, under: Option<f32>, rate: impl Fn(u32) -> f32) {
        let total = self.total(under, &rate);
        self.turn(dt, wanted.unwrap_or(0), total, &rate);
        self.share = self.most().min(self.share + total * dt);
        self.forget();
    }

    /// The sky of the room the camera is in, `None` for the open air: there it goes at the rate of all the skies in
    /// effect (`0x1403568C1`), and is let go of once it is away (`0x14036E900`).
    fn advance_room(&mut self, dt: f32, wanted: Option<u32>, under: Option<f32>, rate: impl Fn(u32) -> f32) {
        let total = self.total(under, &rate);
        self.turn(dt, wanted.unwrap_or(self.id), total, &rate);
        self.share = if wanted.is_some() { self.most() } else { (self.share - total * dt).max(0.0) };
        if wanted.is_none() && self.share <= 0.0 {
            *self = Over::default();
        }
    }

    fn forget(&mut self) {
        if (self.id, self.old) == (0, 0) {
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
        let cloud_tables = Arc::new(CloudTables::load(&fs));
        WorldSkies {
            fs,
            events,
            dead: false,
            zone: 0,
            quests: HashMap::new(),
            clock_ms: 0.0,
            job: None,
            missing: HashSet::new(),
            skies: HashMap::new(),
            place: Vec::new(),
            room: Over::default(),
            over: Over::default(),
            cinematic: None,
            clouds: CloudField::new(cloud_tables.clone(), u64::from(world)),
            cloud_tables,
            cloud_models: HashMap::new(),
        }
    }

    /// Whether a sky is still being read.
    pub fn reading(&self) -> bool {
        self.job.is_some()
    }

    /// The skies in effect with their weights in the client's groups (`spec/rules/weather.md` §4): the place's in the
    /// first, the room's in the next, the one over them in the last; and how far each overriding group is in.
    pub fn in_effect(&self) -> (Vec<(u32, Weights)>, [f32; 2]) {
        let mut skies: Vec<(u32, Weights)> = self.place.iter().map(|&(id, w)| (id, [w, 0.0, 0.0])).collect();
        for (group, over) in [(1, self.room), (2, self.over)].into_iter().filter(|o| o.1.share > 0.0) {
            for (id, weight) in over.weights().into_iter().filter(|w| w.0 != 0) {
                let at = skies.iter().position(|s| s.0 == id).unwrap_or_else(|| {
                    skies.push((id, [0.0; 3]));
                    skies.len() - 1
                });
                skies[at].1[group] = weight;
            }
        }
        (skies, [self.room.share, self.over.share])
    }

    /// The skies in effect that are there, each with its weight among them all: the place's give way to the one over them
    /// (an instance's `+0x5C`, `0x1407d35ac..0x1407d3623`). A sky is in once, whatever its groups. Its clouds and its
    /// winds go by this, whether or not the others have any.
    pub fn weighed(&self) -> Vec<(u32, Arc<Sky>, f32)> {
        let known = || self.place.iter().filter_map(|&(id, w)| Some((id, &self.skies.get(&id)?.0, w)));
        let total = known().map(|k| k.2).sum::<f32>().max(1e-5);
        let [room, over] = [self.room.share * (1.0 - self.over.share), self.over.share];
        let mut skies: Vec<(u32, Arc<Sky>, f32)> =
            known().map(|(id, sky, w)| (id, sky.clone(), w / total * (1.0 - room - over))).collect();
        let of = |over: Over, share: f32| over.weights().map(|(id, w)| (id, w * share));
        for (id, share) in of(self.room, room).into_iter().chain(of(self.over, over)) {
            match skies.iter_mut().find(|s| s.0 == id) {
                Some(s) => s.2 += share,
                None => skies.extend(self.skies.get(&id).map(|s| (id, s.0.clone(), share))),
            }
        }
        skies.retain(|s| s.2 > 0.0);
        skies
    }

    /// One frame, `dt` seconds on, at a place whose skies are `place` by id and weight ([`crate::world::skies_at`]).
    pub fn tick(&mut self, dt: f32, scene: &mut Scene, place: Vec<(u32, f32)>, units: Option<&Units>) {
        self.follow_events(dt, units);
        if !place.is_empty() {
            self.place = place;
        }
        self.collect(scene);
        // Read what is in effect, the heaviest first, and what will be.
        let (room, rooms) = (scene.world_eye_sky(), scene.world_room_skies());
        let of_event = if room.is_some() { self.events.sky_inside() } else { self.events.sky() };
        let wanted = self.cinematic.or(of_event);
        let due = wanted.into_iter().chain(room).chain(self.place.iter().map(|s| s.0)).chain(rooms.iter().copied());
        let missing = due.filter(|id| *id != 0 && !self.skies.contains_key(id) && !self.missing.contains(id));
        let missing: Vec<u32> = missing.collect();
        if let Some(&id) = missing.first() {
            self.read(id);
        }
        let rate = |id: u32| self.skies.get(&id).map_or(1.0, |s| s.0.blend_rate);
        let known: Vec<(f32, f32)> =
            self.place.iter().filter(|s| self.skies.contains_key(&s.0)).map(|&(id, w)| (w, rate(id))).collect();
        let total: f32 = known.iter().map(|k| k.0).sum();
        let under = (total > 1e-5).then(|| known.iter().map(|(w, r)| w * r).sum::<f32>() / total);
        // One whose light is not there yet leaves the one before it.
        let there = |id: Option<u32>, now: Over| match id {
            Some(id) if self.skies.contains_key(&id) => Some(id),
            Some(id) if !self.missing.contains(&id) => Some(now.id).filter(|id| *id != 0),
            _ => None,
        };
        let (room, wanted) = (there(room, self.room), there(wanted, self.over));
        self.room.advance_room(dt, room, under, rate);
        let under = (under.is_some() || self.room.share > 0.0).then(|| self.room.total(under, rate));
        self.over.advance(dt, wanted, under, rate);

        let (skies, over) = self.in_effect();
        scene.world_weigh_skies(&skies, over);
        let used: Vec<u32> = skies.iter().map(|s| s.0).chain(rooms).collect();
        self.drop_unused(scene, &used);
        // The field fills once every sky of the place is there.
        if self.clouds.filled() || (missing.is_empty() && self.job.is_none()) {
            self.tick_clouds(dt, scene);
        }
    }

    fn tick_clouds(&mut self, dt: f32, scene: &mut Scene) {
        let (time, opacity) = scene.world_cloud_state();
        let skies = self.weighed().into_iter();
        let skies: Vec<CloudSky> =
            skies.map(|(id, sky, weight)| CloudSky { id, weight, sets: sky.clouds.sets(time) }).collect();
        let clouds = self.clouds.tick(dt * 1000.0, &skies, opacity);
        scene.set_clouds(clouds, &self.cloud_models);
    }

    /// Let go of the skies that have not been in effect for a while.
    fn drop_unused(&mut self, scene: &mut Scene, used: &[u32]) {
        let now = self.clock_ms;
        self.skies.retain(|id, (_, last)| {
            if used.contains(id) {
                *last = now;
            }
            let keep = now - *last < KEEP_MS;
            if !keep {
                scene.world_remove_sky(*id);
            }
            keep
        });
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
        // A zone tells of itself and of all it is in (`FUN_1405fa730`).
        let zone = units.zone_state().current;
        if std::mem::replace(&mut self.zone, zone) != zone {
            self.events.trigger(EVENT_ZONE, zone, now_ms, passes);
            for outer in self.events.data_of(EVENT_ZONE_WITHIN) {
                if units.is_zone_in_zone(zone, outer) {
                    self.events.trigger(EVENT_ZONE_WITHIN, outer, now_ms, passes);
                }
            }
        }
        // The client fires these as 0x035C, 0x035F and 0x0361 come in (`FUN_1405fbdc0`, `FUN_1405fb830`). They can bring
        // something only where a prerequisite turned, which is what is looked for here.
        for quest in self.events.data_of(EVENT_QUEST).into_iter().chain([0]) {
            let now: Vec<bool> = self.events.prerequisites_of(quest).into_iter().map(passes).collect();
            if self.quests.get(&quest).is_none_or(|last| *last != now) {
                self.quests.insert(quest, now);
                self.events.trigger(EVENT_QUEST, quest, now_ms, passes);
            }
        }
        self.events.advance(now_ms, passes);
    }

    fn read(&mut self, sky: u32) {
        if self.job.is_some() {
            return;
        }
        let (fs, tables) = (self.fs.clone(), self.cloud_tables.clone());
        let job = std::thread::Builder::new().name("world-sky".into()).spawn(move || {
            let prepared = PreparedSky::load(fs.clone(), sky);
            let sets = prepared.sky.iter().flat_map(|s| s.clouds.sets.iter());
            let models = clouds::load_models(&fs, sets.flat_map(|&set| tables.models(set)));
            (prepared, models)
        });
        match job {
            Ok(job) => self.job = Some((sky, job)),
            Err(e) => log::warn!("world: sky thread: {e}"),
        }
    }

    /// Take the sky that has been read.
    fn collect(&mut self, scene: &mut Scene) {
        let Some((id, job)) = self.job.take_if(|(_, job)| job.is_finished()) else { return };
        let Ok((prepared, models)) = job.join() else {
            log::warn!("world: reading sky {id} panicked");
            self.missing.insert(id);
            return;
        };
        let _s = crate::frame_profile::span("stream: sky");
        scene.world_add_sky(&prepared);
        match prepared.sky {
            Some(sky) => drop(self.skies.insert(id, (sky, self.clock_ms))),
            None => drop(self.missing.insert(id)),
        }
        for (path, model) in models {
            self.cloud_models.entry(path).or_insert(model);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.1;

    /// The place's skies turn over at once, as Everstar's do, those over it at 0.5.
    fn rate(id: u32) -> f32 {
        if id == 1 { 1e7 } else { 0.5 }
    }

    fn frames(over: &mut Over, n: usize, wanted: Option<u32>) {
        (0..n).for_each(|_| over.advance(DT, wanted, Some(rate(1)), rate));
    }

    #[test]
    fn a_sky_comes_over_at_its_own_rate() {
        let mut over = Over::default();
        frames(&mut over, 1, None);
        assert_eq!(over, Over::default());
        // The frame it is set, then half of it a second, however fast the place's skies are.
        frames(&mut over, 11, Some(97));
        assert_eq!(over.id, 97);
        assert!((over.share - 0.5).abs() < 1e-5, "{}", over.share);
        frames(&mut over, 10, Some(97));
        assert!((over.share - 1.0).abs() < 1e-5);
        // It goes at the rate of all there is, which is its own until the place shows again.
        frames(&mut over, 1, None);
        assert!(over.share < 1.0 + 1e-5 && over.share > 0.9);
        frames(&mut over, 3, None);
        assert_eq!(over.share, 0.0);
    }

    #[test]
    fn a_slow_place_holds_a_sky_back() {
        let mut over = Over::default();
        (0..11).for_each(|_| over.advance(DT, Some(97), Some(0.25), |_| 2.0));
        assert!(over.share < 0.9 && over.turned == 1.0, "{over:?}");
    }

    #[test]
    fn one_sky_fades_into_another() {
        let mut over = Over::default();
        frames(&mut over, 30, Some(97));
        frames(&mut over, 6, Some(98));
        let [(new, came), (old, left)] = over.weights();
        assert_eq!((new, old, over.share), (98, 97, 1.0));
        assert!((came - 0.25).abs() < 1e-5 && (came + left - 1.0).abs() < 1e-5);
        // Turned back on the way it goes on from there.
        frames(&mut over, 1, Some(97));
        assert!(over.id == 97 && (over.weights()[0].1 - 0.75).abs() < 1e-5);
        frames(&mut over, 10, Some(97));
        assert_eq!((over.id, over.old, over.share), (97, 0, 1.0));
    }

    #[test]
    fn a_rooms_sky_goes_as_the_camera_leaves() {
        let mut room = Over::default();
        let mut on = |n: usize, wanted| {
            (0..n).for_each(|_| room.advance_room(DT, wanted, Some(0.5), rate));
            room
        };
        assert!((on(11, Some(97)).share - 0.5).abs() < 1e-5);
        assert!((on(5, None).share - 0.25).abs() < 1e-5);
        assert_eq!(on(6, None), Over::default());
    }
}
