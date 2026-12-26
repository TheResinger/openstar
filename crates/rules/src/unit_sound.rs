//! Which sounds a unit makes (`spec/rules/audio.md` §8): its side of an impact, the steps its model's events
//! ask for, its battle cry, and the switches its sounds choose by.

use std::collections::HashMap;
use std::sync::Arc;

use openstar_tables::format::Tbl;

use crate::spell_visual::{read_effects, EffectSounds};
use crate::swim::Footing;
use crate::{column, Error};


/// `SoundImpactEvents.tbl`: the sound of one thing hitting another (`FUN_140050d30`).
#[derive(Debug, Clone, Default)]
pub struct ImpactSounds {
    /// (`origin`, `target`) → `event`.
    events: HashMap<(u32, u32), u32>,
}

impl ImpactSounds {
    pub fn from_tbl(t: &Tbl) -> Result<ImpactSounds, Error> {
        let (origin, target) = (column(t, "origin")?, column(t, "target")?);
        let (qualifier, event) = (column(t, "qualifier")?, column(t, "event")?);
        let events = (0..t.row_count)
            .filter(|&r| t.u32(r, qualifier) == 0)
            .map(|r| ((t.u32(r, origin), t.u32(r, target)), t.u32(r, event)))
            .collect();
        Ok(ImpactSounds { events })
    }

    /// The `SoundEvent` of `origin` hitting `target` (`SoundImpactDescription` ids), or of the closest there is: what
    /// hits counts for more than what is hit. 0 for none.
    pub fn event(&self, origin: u32, target: u32) -> u32 {
        let keys = [(origin, target), (origin, 0), (0, target), (0, 0)];
        keys.iter().find_map(|key| self.events.get(key)).copied().unwrap_or(0)
    }
}

/// The columns `Creature2` and `UnitRace` share. One a creature leaves 0 is its race's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Voice {
    origin: u32,
    target: u32,
    visual_type: u32,
    aggro: u32,
    aware: u32,
    switch: u32,
}

impl Voice {
    const COLUMNS: [&str; 6] = [
        "soundImpactDescriptionIdOrigin",
        "soundImpactDescriptionIdTarget",
        "unitVisualTypeId",
        "soundEventIdAggro",
        "soundEventIdAware",
        "soundSwitchIdModel",
    ];

    fn new([origin, target, visual_type, aggro, aware, switch]: [u32; 6]) -> Voice {
        Voice { origin, target, visual_type, aggro, aware, switch }
    }

    fn or(self, race: Voice) -> Voice {
        let or = |own, race| if own != 0 { own } else { race };
        Voice {
            origin: or(self.origin, race.origin),
            target: or(self.target, race.target),
            visual_type: or(self.visual_type, race.visual_type),
            aggro: or(self.aggro, race.aggro),
            aware: or(self.aware, race.aware),
            switch: or(self.switch, race.switch),
        }
    }
}

/// What is known of a unit's looks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct UnitLook {
    /// `Creature2` id, 0 for a player.
    pub creature: u32,
    /// `Race` id, and 0 male, 1 female or anything else for neither.
    pub race: u32,
    pub sex: u32,
    /// The `ItemDisplay`s of its weapon and its chest, 0 for none.
    pub weapon: u32,
    pub chest: u32,
}

/// What a unit sounds like.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnitVoice {
    /// The `SoundImpactDescription`s of the unit when it hits (`FUN_140472d80`) and is hit (`FUN_140472e10`).
    pub impact_origin: u32,
    pub impact_target: u32,
    /// What the model's events are looked up by ([`ModelEventSounds`], `FUN_14045aec0`).
    pub visual_type: u32,
    /// `SoundEvent` ids: attacking the player (0x0876) and noticing them (0x0879).
    pub aggro: u32,
    pub aware: u32,
    /// `SoundSwitch` ids.
    pub switches: Vec<u32>,
}

/// The tables [`UnitVoices::from_tbls`] reads.
pub struct UnitVoiceTables<'a> {
    pub creature: &'a Tbl,
    pub unit_race: &'a Tbl,
    pub race: &'a Tbl,
    pub item_display: &'a Tbl,
}

/// What every creature and player race sounds like.
#[derive(Debug, Clone, Default)]
pub struct UnitVoices {
    creatures: HashMap<u32, Voice>,
    /// The voices of the two sexes, by `Race` id.
    races: HashMap<u32, [Voice; 2]>,
    /// `ItemDisplay` id → `soundImpactDescriptionId`.
    items: HashMap<u32, u32>,
    /// The switches for males and females.
    sexes: [u32; 2],
}

impl UnitVoices {
    /// `sexes` are the `SoundSwitch` ids for males and females.
    pub fn from_tbls(t: UnitVoiceTables, sexes: [u32; 2]) -> Result<UnitVoices, Error> {
        let voices = |t: &Tbl| -> Result<Vec<Voice>, Error> {
            let mut columns = [0; 6];
            for (c, name) in columns.iter_mut().zip(Voice::COLUMNS) {
                *c = column(t, name)?;
            }
            Ok((0..t.row_count).map(|r| Voice::new(columns.map(|c| t.u32(r, c)))).collect())
        };
        let id = column(t.unit_race, "ID")?;
        let unit_races: HashMap<u32, Voice> =
            voices(t.unit_race)?.into_iter().enumerate().map(|(r, v)| (t.unit_race.u32(r, id), v)).collect();
        let (id, race) = (column(t.creature, "ID")?, column(t.creature, "unitRaceId")?);
        let of_race = |r| unit_races.get(&t.creature.u32(r, race)).copied().unwrap_or_default();
        let creatures = voices(t.creature)?
            .into_iter()
            .enumerate()
            .map(|(r, v)| (t.creature.u32(r, id), v.or(of_race(r))))
            .collect();
        let r = t.race;
        let (id, origin, target, switch) = (
            column(r, "ID")?,
            column(r, "soundImpactDescriptionIdOrigin")?,
            column(r, "soundImpactDescriptionIdTarget")?,
            column(r, "soundSwitchId")?,
        );
        let types = [column(r, "unitVisualTypeIdMale")?, column(r, "unitVisualTypeIdFemale")?];
        let races = (0..r.row_count)
            .map(|row| {
                let voice = |visual_type| {
                    let visual_type = r.u32(row, visual_type);
                    Voice::new([r.u32(row, origin), r.u32(row, target), visual_type, 0, 0, r.u32(row, switch)])
                };
                (r.u32(row, id), types.map(voice))
            })
            .collect();
        let i = t.item_display;
        let (id, impact) = (column(i, "ID")?, column(i, "soundImpactDescriptionId")?);
        let items = (0..i.row_count).map(|r| (i.u32(r, id), i.u32(r, impact))).collect();
        Ok(UnitVoices { creatures, races, items, sexes })
    }

    /// What a unit of this look sounds like. A weapon decides what it hits with, even one that says nothing, and an
    /// armoured chest what it is hit on.
    pub fn of(&self, look: &UnitLook) -> UnitVoice {
        let race = self.races.get(&look.race).map(|voices| voices[(look.sex != 0) as usize]);
        let creature = self.creatures.get(&look.creature).copied();
        let voice = creature.or(race).unwrap_or_default();
        let item = |display: u32| self.items.get(&display).copied();
        let switches = [
            self.sexes.get(look.sex as usize).copied().unwrap_or(0),
            race.map_or(0, |r| r.switch),
            creature.map_or(0, |c| c.switch),
        ];
        UnitVoice {
            impact_origin: item(look.weapon).unwrap_or(voice.origin),
            impact_target: item(look.chest).filter(|&d| d != 0).unwrap_or(voice.target),
            // `FUN_14045aec0` asks the race first.
            visual_type: race.unwrap_or(voice).visual_type,
            aggro: voice.aggro,
            aware: voice.aware,
            switches: switches.into_iter().filter(|&s| s != 0).collect(),
        }
    }
}

/// The sounds of an effect a model event plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventSound {
    /// `VisualEffect` id.
    pub effect: u32,
    pub sounds: Arc<EffectSounds>,
    pub delay_ms: u32,
    pub duration_ms: Option<u32>,
}

/// `ModelEventVisualJoin.tbl`: what the events of the units' models, such as their steps, sound like on each ground
/// (`FUN_14062f9d0`).
///
/// The rows' `itemVisualTypeId` and `modelSequenceId` are not looked at, all of them being 0.
#[derive(Debug, Clone, Default)]
pub struct ModelEventSounds {
    joins: Joins,
}

/// (`modelEventId`, `unitVisualTypeId`) → (`materialTypeId`, `flags`, sounds).
type Joins = HashMap<(u32, u32), Vec<(u32, u32, EventSound)>>;

impl ModelEventSounds {
    pub fn from_tbls(joins: &Tbl, effects: &Tbl) -> Result<ModelEventSounds, Error> {
        let j = joins;
        let (event, unit, material) =
            (column(j, "modelEventId")?, column(j, "unitVisualTypeId")?, column(j, "materialTypeId")?);
        let (effect, flags) = (column(j, "visualEffectId")?, column(j, "flags")?);
        let effects = read_effects(effects)?;
        let mut joins = Joins::new();
        for r in 0..j.row_count {
            let id = j.u32(r, effect);
            let Some(e) = effects.get(&id) else { continue };
            let Some(sounds) = e.sounds.clone() else { continue };
            let sound = EventSound { effect: id, sounds, delay_ms: e.start_delay_ms, duration_ms: e.duration_ms };
            joins.entry((j.u32(r, event), j.u32(r, unit))).or_default().push((j.u32(r, material), j.u32(r, flags), sound));
        }
        Ok(ModelEventSounds { joins })
    }

    /// What `event` (a `ModelEvent` id) sounds like on a unit of `visual_type` standing on `material` with its feet in
    /// water or not: the rows for any ground, then those for this one, each effect once.
    pub fn of(&self, event: u32, visual_type: u32, material: u32, footing: Footing) -> Vec<&EventSound> {
        let rows = self.joins.get(&(event, visual_type)).map(Vec::as_slice).unwrap_or_default();
        let on = |wanted| {
            rows.iter().filter(move |(material, flags, _)| *material == wanted && footing.hears(*flags)).map(|(.., sound)| sound)
        };
        let mut out: Vec<&EventSound> = Vec::new();
        for sound in on(0).chain(on(material)) {
            if !out.iter().any(|s| s.effect == sound.effect) {
                out.push(sound);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spell_visual::{tests::tbl, SoundSource};

    #[test]
    fn impacts_fall_back_to_the_closest() {
        let t = tbl(
            "SoundImpactEvents",
            &["origin", "target", "qualifier", "event"],
            &[&[1, 2, 0, 10], &[1, 2, 5, 99], &[1, 0, 0, 11], &[0, 2, 0, 12], &[0, 0, 0, 13]],
        );
        let impacts = ImpactSounds::from_tbl(&t).unwrap();
        let events = [(1, 2), (1, 3), (4, 2), (4, 3)].map(|(origin, target)| impacts.event(origin, target));
        assert_eq!(events, [10, 11, 12, 13]);
        assert_eq!(ImpactSounds::default().event(1, 2), 0);
    }

    fn voices() -> UnitVoices {
        let shared = Voice::COLUMNS;
        let creature: Vec<&str> = ["ID", "unitRaceId"].into_iter().chain(shared).collect();
        let unit_race: Vec<&str> = ["ID"].into_iter().chain(shared).collect();
        let race = [
            "ID", "soundImpactDescriptionIdOrigin", "soundImpactDescriptionIdTarget", "unitVisualTypeIdMale",
            "unitVisualTypeIdFemale", "soundSwitchId",
        ];
        UnitVoices::from_tbls(
            UnitVoiceTables {
                creature: &tbl("Creature2", &creature, &[&[100, 9, 0, 61, 0, 700, 0, 0], &[101, 0, 0, 0, 0, 0, 0, 0]]),
                unit_race: &tbl("UnitRace", &unit_race, &[&[9, 50, 60, 40, 701, 702, 30]]),
                race: &tbl("Race", &race, &[&[1, 7, 8, 1, 2, 21]]),
                item_display: &tbl("ItemDisplay", &["ID", "soundImpactDescriptionId"], &[&[500, 5], &[501, 0]]),
            },
            [30, 27],
        )
        .unwrap()
    }

    #[test]
    fn a_creature_takes_after_its_race() {
        let v = voices();
        let found = v.of(&UnitLook { creature: 100, sex: 2, ..Default::default() });
        let voice = UnitVoice {
            impact_origin: 50, impact_target: 61, visual_type: 40, aggro: 700, aware: 702, switches: vec![30],
        };
        assert_eq!(found, voice);
        assert_eq!(v.of(&UnitLook { creature: 101, sex: 2, ..Default::default() }), UnitVoice::default());
    }

    #[test]
    fn a_player_sounds_of_what_they_wear() {
        let v = voices();
        let bare = UnitLook { race: 1, sex: 1, ..Default::default() };
        let voice = v.of(&bare);
        assert_eq!((voice.impact_origin, voice.impact_target, voice.visual_type), (7, 8, 2));
        assert_eq!(voice.switches, [27, 21]);
        let armed = v.of(&UnitLook { weapon: 500, chest: 500, ..bare });
        assert_eq!((armed.impact_origin, armed.impact_target), (5, 5));
        // A weapon that says nothing is still what they hit with, a chest that does is not there.
        let silent = v.of(&UnitLook { weapon: 501, chest: 501, ..bare });
        assert_eq!((silent.impact_origin, silent.impact_target), (0, 8));
    }

    #[test]
    fn steps_sound_of_the_ground() {
        let joins = tbl(
            "ModelEventVisualJoin",
            &["modelEventId", "unitVisualTypeId", "materialTypeId", "visualEffectId", "flags"],
            &[&[29, 1, 4, 10, 0], &[29, 1, 0, 11, 0], &[29, 1, 4, 11, 0], &[29, 1, 5, 12, 2], &[30, 1, 4, 12, 0]],
        );
        let mut columns = vec![
            "ID", "visualType", "startDelay", "duration", "modelSequenceIdTarget00", "modelSequenceIdTarget01",
            "modelSequenceIdTarget02", "flags", "prerequisiteId",
        ];
        columns.push("soundEventId00");
        let effect = |id, event| [id, 7, 5, 0, 0, 0, 0, 0, 0, event];
        let (a, b, c) = (effect(10, 100), effect(11, 101), effect(12, 102));
        let sounds = ModelEventSounds::from_tbls(&joins, &tbl("VisualEffect", &columns, &[&a, &b, &c])).unwrap();
        let events = |event, unit, material| -> Vec<(SoundSource, u32)> {
            sounds.of(event, unit, material, Footing::Dry).iter().map(|s| (s.sounds.cues[0].source, s.delay_ms)).collect()
        };
        assert_eq!(events(29, 1, 4), [(SoundSource::Event(101), 5), (SoundSource::Event(100), 5)]);
        // The rest is for wet ground, where those are not heard.
        assert_eq!(events(29, 1, 5), [(SoundSource::Event(101), 5)]);
        assert!(sounds.of(29, 1, 5, Footing::Shallow).is_empty());
        assert!(events(29, 2, 4).is_empty());
    }
}
