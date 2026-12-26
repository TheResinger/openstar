//! The visual effects the server starts on units, or at places, and ends by their ids (0x0261 and 0x0263; 0x0784, 0x077E and
//! 0x0785; `spec/protocol/0x0261-UnitVisualEffects.md`). What each plays is [`crate::cast_anim`]'s
//! ([`CastAnimations::start_effect_on`]).
//!
//! An effect waits for its unit to be drawn, and while the unit does not have the `Prerequisite` its row asks for. One that
//! runs is stopped when it no longer does, and waits again (`FUN_140575dd0`).
//!
//! **PROVISIONAL**, not done: the entry's second `VisualEffect` and its offset (0 in every message seen), and 0x0264, which
//! starts a whole `Spell4VisualGroup` and has not been seen.

use std::collections::HashMap;

use glam::Vec3;
use openstar_lua::Units;
use openstar_protocol::wire::{AnyMessage, VisualEffectInstance};

use crate::cast_anim::{CastAnimations, Stage};

/// How long the effects on a unit outlast its death, seconds. **PROVISIONAL**: measured on one creature of the real client, whose
/// red was there 1.02 s after 0x088C and gone 1.22 s after it; what ends it was not found.
const AFTER_DEATH: f32 = 1.1;
/// How often the prerequisites are asked again, seconds: the client does when a quest, a public event or the player's death changes.
const ASK_EVERY: f32 = 0.25;

struct Held {
    instance: u32,
    unit: u32,
    effect: u32,
    at: Vec3,
    /// What it plays under, `None` while it waits.
    key: Option<u32>,
}

/// The effects the server started and has not ended.
#[derive(Default)]
pub struct UnitEffects {
    held: Vec<Held>,
    /// The keys of those ended, to stop.
    ended: Vec<u32>,
    /// How long the units with effects have been dead.
    dead: HashMap<u32, f32>,
    until_asked: f32,
}

impl UnitEffects {
    /// Forget every effect (a world change).
    pub fn clear(&mut self) {
        *self = UnitEffects::default();
    }

    pub fn on_message(&mut self, m: &AnyMessage) {
        match m {
            AnyMessage::UnitVisualEffects(m) => m.effects.iter().for_each(|e| self.add(e)),
            AnyMessage::UnitVisualEffect(m) => self.add(&m.effect),
            AnyMessage::VisualEffectEnd(m) => self.end(|h| h.instance == m.instance_id),
            AnyMessage::VisualEffectsEnd(m) => self.end(|h| m.instance_ids.contains(&h.instance)),
            // PROVISIONAL: the client ends what spells hold on the unit, too.
            AnyMessage::UnitVisualEffectsEnd(m) => self.end(|h| h.unit == m.unit_id),
            AnyMessage::UnitDestroy(m) => {
                self.end(|h| h.unit == m.unit_id);
                self.dead.remove(&m.unit_id);
            }
            // The unit comes with its effects anew.
            AnyMessage::RegisterWorldUnit(m) => self.end(|h| h.unit == m.unit_id),
            _ => {}
        }
    }

    fn add(&mut self, e: &VisualEffectInstance) {
        let at = Vec3::new(e.position.x, e.position.y, e.position.z);
        self.held.push(Held { instance: e.instance_id, unit: e.unit_id, effect: e.visual_effect_id, at, key: None });
    }

    fn end(&mut self, which: impl Fn(&Held) -> bool) {
        let ended = &mut self.ended;
        self.held.retain(|h| {
            let ends = which(h);
            ended.extend(h.key.filter(|_| ends));
            !ends
        });
    }

    /// Start and stop what is due, `dt` seconds on. `there` says whether a unit is drawn.
    pub fn tick(&mut self, dt: f32, casts: &mut CastAnimations, stage: &dyn Stage, units: &Units, there: impl Fn(u32) -> bool) {
        for key in self.ended.drain(..) {
            casts.end_effect(key);
        }
        if self.held.is_empty() || !casts.has_tables() {
            return;
        }
        self.dead.retain(|&unit, _| units.get(unit).is_some_and(|u| u.dead));
        for h in &self.held {
            if h.unit != 0 && units.get(h.unit).is_some_and(|u| u.dead) {
                self.dead.entry(h.unit).or_insert(0.0);
            }
        }
        for since in self.dead.values_mut() {
            *since += dt;
        }
        let over: Vec<u32> = self.dead.iter().filter(|d| *d.1 > AFTER_DEATH).map(|d| *d.0).collect();
        if !over.is_empty() {
            self.end(|h| over.contains(&h.unit));
        }
        self.until_asked -= dt;
        let ask = self.until_asked <= 0.0;
        if ask {
            self.until_asked = ASK_EVERY;
        }
        for h in &mut self.held {
            let has = |prerequisite| stage.passes(h.unit, prerequisite);
            match h.key {
                None if h.unit == 0 => h.key = Some(casts.start_effect_at(h.at, h.effect)),
                None if there(h.unit) && ask && casts.effect_prerequisite(h.effect).is_none_or(has) => {
                    h.key = Some(casts.start_effect_if(h.unit, h.effect, stage, has));
                }
                Some(key) if ask && h.unit != 0 && !casts.effect_prerequisite(h.effect).is_none_or(has) => {
                    casts.end_effect(key);
                    h.key = None;
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_protocol::wire::{UnitVisualEffects, UnitVisualEffectsEnd, VisualEffectEnd, VisualEffectsEnd};

    fn effects(of: &[(u32, u32)]) -> AnyMessage {
        let effects = of
            .iter()
            .map(|&(instance_id, unit_id)| VisualEffectInstance { instance_id, unit_id, visual_effect_id: 25831, ..Default::default() })
            .collect();
        UnitVisualEffects { effects }.into()
    }

    fn left(e: &UnitEffects) -> Vec<u32> {
        e.held.iter().map(|h| h.instance).collect()
    }

    #[test]
    fn effects_end_by_their_id_or_with_their_unit() {
        let mut e = UnitEffects::default();
        e.on_message(&effects(&[(1, 10), (2, 10), (3, 11), (4, 12), (5, 12), (6, 13)]));
        // One that runs is stopped.
        e.held[0].key = Some(99);
        e.on_message(&VisualEffectEnd { instance_id: 1 }.into());
        assert_eq!((left(&e), e.ended.as_slice()), (vec![2, 3, 4, 5, 6], [99].as_slice()));
        e.on_message(&VisualEffectsEnd { instance_ids: vec![3, 5, 77] }.into());
        assert_eq!(left(&e), [2, 4, 6]);
        e.on_message(&UnitVisualEffectsEnd { unit_id: 12 }.into());
        assert_eq!(left(&e), [2, 6]);
        e.on_message(&AnyMessage::UnitDestroy(openstar_protocol::wire::UnitDestroy { unit_id: 10, ..Default::default() }));
        assert_eq!(left(&e), [6]);
    }
}
