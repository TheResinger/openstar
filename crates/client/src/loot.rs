//! The loot on the ground (`spec/rules/creature-presentation.md` §5.3): the drops the unit store has units for
//! ([`openstar_lua::loot`]), each drawn as the creature its kind shows as, flying from its owner to where it lands and
//! holding its quality's visual effect. The store takes them away.
//!
//! A drop is two models: one that shows nothing and moves, tumbling in the air, then turning and bobbing over the ground,
//! and in it the model of the drop's creature ([`crate::entities`]). Taken, it flies to who takes it (`FUN_1403dab40`).
//!
//! **PROVISIONAL**, not done: the missile a collectible has of its own (3956,
//! kind 8); the mark over a quest's item and the die over one rolled for (unit `+0x36a0`, `0x1404684d2..0x140468632`); the
//! drops' sounds (`FUN_140615dd0`); and what stands in the way of a drop's flight.

use std::collections::HashMap;
use std::sync::Arc;

use glam::Vec3;
use openstar_lua::loot::LootFall;
use openstar_lua::openstar_rules::loot::{flight, landing_distance};
use openstar_lua::Units;

use crate::cast_anim::{CastAnimations, Stage};
use crate::collision::{sweep_sphere, TriangleSource};
use crate::entities::Entities;

/// The model event a dying creature's drops leave it at (`FUN_140472590`).
pub const EVENT_BURST: u32 = 0x5b;
/// How long after its time an owner's event is waited for, and how long an owner that is not dead is waited for at all,
/// ms. **PROVISIONAL**: the client waits for the event however long it takes; a chest's comes with its opening, which is
/// not played here.
const LATE_MS: f32 = 500.0;
/// A drop's size as something that falls, metres. **PROVISIONAL**: the client sends a body as large as its model's box.
const DROP_SIZE: f32 = 0.1;
/// How far over and under its owner a drop finds ground (`FUN_14045f080`: 3 m up, half its gravity down), metres.
const GROUND_ABOVE: f32 = 3.0;
const GROUND_BELOW: f32 = 25.0;

/// The `Spell4ClientMissile` a drop flies to who takes it as (`FUN_1403dab40`, 0xF3A).
const TAKEN_MISSILE: u32 = 3898;

/// How a loot unit moves: from its owner to where it lands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    pub from: Vec3,
    pub to: Vec3,
    pub duration_ms: u32,
}

impl Flight {
    /// Where it is `elapsed_ms` after it left.
    pub fn at(&self, elapsed_ms: u32) -> Vec3 {
        flight(self.from.to_array(), self.to.to_array(), self.duration_ms, elapsed_ms).into()
    }
}

/// The way a unit that faces `yaw` looks (0 faces −z).
fn ahead(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

/// The flight of a drop from `from` toward `yaw`, its owner of hit radius `owner` and its own `own`; `given`: it goes to the player by
/// itself after.
fn plan(
    world: &impl TriangleSource,
    (from, yaw): (Vec3, f32),
    fall: &LootFall,
    given: bool,
    (owner, own): (f32, f32),
) -> Flight {
    let to = from + ahead(yaw) * landing_distance(given, owner, own, fall.reach);
    let ground = |above: f32, below: f32| {
        let (top, bottom) = (to + Vec3::Y * above, to - Vec3::Y * below);
        sweep_sphere(world, DROP_SIZE, top, bottom).map(|t| top.lerp(bottom, t) - Vec3::Y * DROP_SIZE)
    };
    // PROVISIONAL: up a steep hillside the client's drop stops where it hits; here it lands higher up.
    let to = ground(GROUND_ABOVE, GROUND_BELOW).or_else(|| ground(GROUND_BELOW, -GROUND_ABOVE)).unwrap_or(to);
    Flight { from, to, duration_ms: fall.duration_ms }
}

/// A drop drawn.
struct Shown {
    /// The key of the visual effect it holds, once that is started.
    effect: Option<u32>,
    /// Where it is, what its model is, how large and its outline, for its flight to who takes it.
    at: Vec3,
    model: Option<Arc<str>>,
    look: (f32, [f32; 3]),
}

/// The drops drawn, by unit.
#[derive(Default)]
pub struct GroundLoot {
    shown: HashMap<u32, Shown>,
    /// The drops taken and not yet sent on their way, and to whom.
    taken: Vec<(Shown, u32)>,
    /// How long each owner with drops waiting has been waited for, ms.
    waits: HashMap<u32, f32>,
}

impl GroundLoot {
    /// Forgets every drop (a world change).
    pub fn clear(&mut self) {
        *self = GroundLoot::default();
    }

    /// Has the owners burst whose event does not come: `event_ms` is when it falls in an owner's death, `None` for a
    /// death without it or an owner not drawn.
    pub fn burst_late(&mut self, dt: f32, units: &Units, event_ms: impl Fn(u32) -> Option<f32>) {
        let owners = units.loot_waiting();
        self.waits.retain(|owner, _| owners.contains(owner));
        for owner in owners {
            let waited = self.waits.entry(owner).or_insert(0.0);
            *waited += dt * 1000.0;
            let dead = units.get(owner).is_some_and(|u| u.dead);
            let wait = if dead { event_ms(owner).map(|at| at + LATE_MS) } else { Some(LATE_MS) };
            if wait.is_none_or(|wait| *waited >= wait) {
                units.burst_loot(owner);
            }
        }
    }

    /// Bring the drops drawn in step with the store's.
    pub fn sync(&mut self, units: &Units, entities: &mut Entities, world: &impl TriangleSource, player: Option<(u32, Vec3)>) {
        if !entities.has_tables() {
            return;
        }
        for (id, taker) in units.take_taken_loot() {
            self.taken.extend(self.shown.remove(&id).map(|s| (s, taker)));
            entities.take_away(id);
        }
        for (id, shown) in &mut self.shown {
            shown.at = entities.place(*id).map_or(shown.at, |p| p.0);
        }
        let drops = units.loot_units();
        self.shown.retain(|id, _| {
            let stays = units.get(*id).is_some();
            if !stays {
                entities.take_away(*id);
            }
            stays
        });
        for (id, d) in drops {
            if self.shown.contains_key(&id) {
                continue;
            }
            let Some(fall) = d.fall else { continue };
            let place = |unit| match player {
                Some((p, at)) if p == unit => Some(at),
                _ => entities.place(unit).map(|p| p.0),
            };
            // One the server made is where it put it.
            let start = match fall.angle {
                Some(angle) => place(d.owner).or(d.at.map(Vec3::from_array)).map(|at| (at, angle)),
                None => entities.place(id),
            };
            let Some(start) = start else { continue };
            let tables = units.loot_tables();
            let creature = tables.creature(d.kind, d.static_id, d.count);
            let size = tables.size(tables.quality(d.kind, d.static_id, d.data));
            let look = (size, tables.outline(d.data));
            let radius = |unit| match player {
                Some((p, _)) if p == unit => Some(crate::telegraph::HIT_RADIUS),
                _ => entities.radius(unit),
            };
            let owner = Some(d.clears).filter(|&u| u != 0).and_then(radius).or_else(|| radius(d.owner));
            let owner = owner.filter(|_| fall.angle.is_some()).unwrap_or(0.0);
            let own = entities.creature_radius(creature, id).unwrap_or(0.0);
            let flight = plan(world, start, &fall, d.explicit_only, (owner, own));
            log::debug!(target: "loot", "drop {id} of {}: creature {creature}, size {size}, {:?} to {:?} in {} ms",
                d.owner, flight.from, flight.to, flight.duration_ms);
            let sent = fall.angle.is_none() && entities.send_loot(id, look, flight);
            if !sent && !entities.place_loot(id, creature, look, start.1, flight) {
                log::warn!("loot: creature {creature} of drop {id} has no display");
            }
            self.shown.insert(id, Shown { effect: None, at: flight.from, model: entities.model_path(id), look });
        }
    }

    /// Start the visual effects of the drops that have none yet.
    pub fn start_effects(&mut self, units: &Units, casts: &mut CastAnimations, stage: &dyn Stage) {
        if !casts.has_tables() {
            return;
        }
        for (drop, taker) in self.taken.drain(..) {
            if let Some(model) = &drop.model {
                casts.launch_model(TAKEN_MISSILE, (model, drop.look.0, drop.look.1), drop.at, taker, stage);
            }
        }
        if self.shown.values().all(|s| s.effect.is_some()) {
            return;
        }
        let tables = units.loot_tables();
        for (id, d) in units.loot_units() {
            if let Some(Shown { effect: effect @ None, .. }) = self.shown.get_mut(&id) {
                let quality = tables.quality(d.kind, d.static_id, d.data);
                *effect = Some(casts.start_effect_on(id, tables.effect(d.kind, d.static_id, quality), stage));
            }
        }
    }
}

/// `OPENSTAR_WORLD_LOOT=<type>:<id>[:<count>],...`: the drops an offline world's creature, or its player, leaves.
pub fn offline_loot() -> Vec<openstar_protocol::wire::LootItem> {
    let Ok(value) = std::env::var("OPENSTAR_WORLD_LOOT") else { return Vec::new() };
    parse_drops(&value).unwrap_or_else(|| {
        log::warn!("OPENSTAR_WORLD_LOOT={value}: expected <type>:<id>[:<count>],...");
        Vec::new()
    })
}

/// The first id of those drops.
const OFFLINE_DROPS: u32 = 0x6000_0000;

fn parse_drops(value: &str) -> Option<Vec<openstar_protocol::wire::LootItem>> {
    let drop = |(i, spec): (usize, &str)| {
        let numbers: Option<Vec<u32>> = spec.trim().split(':').map(|n| n.parse().ok()).collect();
        let (kind, static_id, count) = match numbers?[..] {
            [kind, id] => (kind, id, 1),
            [kind, id, count] => (kind, id, count),
            _ => return None,
        };
        let loot_id = OFFLINE_DROPS + i as u32;
        Some(openstar_protocol::wire::LootItem { loot_id, r#type: kind, static_id, count, can_loot: true, ..Default::default() })
    };
    value.split(',').enumerate().map(drop).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::Triangle;
    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::UnitState;
    use openstar_protocol::wire::{AnyMessage, LootList};

    /// Flat ground at a height.
    struct Ground(f32);

    impl TriangleSource for Ground {
        fn triangles_in_box(&self, _: Vec3, _: Vec3, out: &mut Vec<Triangle>) {
            let v = |x, z| Vec3::new(x, self.0, z);
            out.push([v(-90.0, -90.0), v(-90.0, 90.0), v(90.0, 90.0)]);
            out.push([v(-90.0, -90.0), v(90.0, 90.0), v(90.0, -90.0)]);
        }
    }

    #[test]
    fn a_drop_lands_on_the_ground_ahead_of_it() {
        let fall = LootFall { angle: Some(0.0), duration_ms: 800, reach: 0.5 };
        let f = plan(&Ground(-2.0), (Vec3::ZERO, 0.0), &fall, false, (1.0, 1.0));
        assert!(f.to.distance(Vec3::new(0.0, -2.0, -6.0)) < 0.05, "{:?}", f.to);
        assert_eq!([f.at(0), f.at(800), f.at(9000)], [f.from, f.to, f.to]);
        assert!(f.at(400).y > 1.0);
        // Up a hillside, and with no ground in reach, where it keeps its owner's height.
        assert!((plan(&Ground(9.0), (Vec3::ZERO, 0.0), &fall, false, (1.0, 1.0)).to.y - 9.0).abs() < 0.05);
        assert_eq!(plan(&Ground(-40.0), (Vec3::ZERO, 0.0), &fall, false, (1.0, 1.0)).to.y, 0.0);
    }

    fn corpse_with_a_drop(dead: bool) -> Units {
        let units = Units::new(Formulas::from_rows([]));
        units.wait_for_bursts();
        units.insert(5, UnitState { dead, ..UnitState::default() });
        let items = parse_drops("2:1:10").unwrap();
        units.apply(&AnyMessage::LootList(LootList { owner_unit_id: 5, items, ..Default::default() }));
        units
    }

    #[test]
    fn an_owner_whose_event_does_not_come_bursts_anyway() {
        let (units, mut loot) = (corpse_with_a_drop(true), GroundLoot::default());
        loot.burst_late(1.0, &units, |_| Some(700.0));
        assert_eq!(units.loot_waiting(), [5]);
        loot.burst_late(0.3, &units, |_| Some(700.0));
        assert_eq!(units.loot_waiting(), []);
        assert_eq!(units.loot_units().len(), 1);
        // A death without the event bursts at once, an owner that lives a little later.
        let units = corpse_with_a_drop(true);
        GroundLoot::default().burst_late(0.0, &units, |_| None);
        assert_eq!(units.loot_units().len(), 1);
        let (units, mut loot) = (corpse_with_a_drop(false), GroundLoot::default());
        loot.burst_late(0.4, &units, |_| None);
        assert_eq!(units.loot_waiting(), [5]);
        loot.burst_late(0.2, &units, |_| None);
        assert_eq!(units.loot_waiting(), []);
    }

    #[test]
    fn offline_drops_are_read() {
        let read = |s| parse_drops(s).map(|d| d.iter().map(|i| (i.r#type, i.static_id, i.count)).collect::<Vec<_>>());
        assert_eq!(read("0:1,2:1:250"), Some(vec![(0, 1, 1), (2, 1, 250)]));
        assert_eq!([read("0"), read("a:1"), read("0:1:2:3")], [None, None, None]);
    }
}
