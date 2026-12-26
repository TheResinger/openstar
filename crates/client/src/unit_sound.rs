//! The sounds of the units in the world (`spec/rules/audio.md` §8): what their spells' effects play
//! ([`crate::cast_anim::CastSound`]), the steps and other moments of their models' sequences on the ground they stand
//! on, the sounds the models name themselves ([`openstar_vfs::m3::ModelSounds`]), and their battle cries (0x0876, 0x0879); the missiles' own sounds are [`crate::spell_missile`]'s. Each unit is a game object of the sound system, with the switches of
//! its sex, race and creature and its health as a parameter. [`openstar_rules::unit_sound`] has the tables; here they
//! are timed, and [`crate::sound::Sound::play_units`] posts what comes due.
//!
//! [`openstar_rules::unit_sound`]: openstar_lua::openstar_rules::unit_sound

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::Instant;

use openstar_audio::Listener;
use openstar_lua::openstar_rules::spell_visual::{EffectSounds, SoundSource};
use openstar_lua::openstar_rules::swim::Footing;
use openstar_lua::openstar_rules::unit_sound::{
    ImpactSounds, ModelEventSounds, UnitLook, UnitVoice, UnitVoiceTables, UnitVoices,
};
use openstar_vfs::FileSystem;

use crate::cast_anim::CastSound;
use crate::units::table;

/// The `SoundContext` rows of the male and the female switch (`FUN_14045aec0`); of type 4, a `SoundSwitch` id.
const MALE_CONTEXT: u32 = 0x3d;
const FEMALE_CONTEXT: u32 = 0x3c;
/// `MaterialType` 22 is not stepped on: the ray goes on through it (`0x1404729d7`).
pub const NO_STEPS: u32 = 22;
/// How often the units' looks are read again, for a change of weapon or armour.
const LOOK_AGAIN_MS: f32 = 1000.0;

/// What the sound system is asked to do for the units, by `SoundSwitch` and `SoundEvent` id.
#[derive(Debug, Clone, PartialEq)]
pub enum UnitSoundCommand {
    Switch { unit: u32, switch: u32 },
    /// The unit's health over its most, -1 for a unit with none (`FUN_140472f70`).
    Health { unit: u32, value: f32 },
    /// It went into the water or came out of it (`FUN_1405b82a0`), `force` 0 to 1 by how fast it rises or sinks.
    Splash { unit: u32, enters: bool, force: f32 },
    /// `culled`: not started from beyond the event's `radius`, nor again within a moment, on whatever unit (post flags
    /// 0x100000 and 0x200000, which come together).
    Post { unit: u32, event: u32, culled: bool },
    /// A sound of the unit's model that goes on until [`UnitSoundCommand::EndLoop`], and the event that stops it.
    Loop { unit: u32, start: u32, stop: u32 },
    EndLoop { unit: u32, start: u32, stop: u32 },
    Gone { unit: u32 },
    /// On a missile's own emitter (`CSpellMissile` `+0x658`), which [`crate::spell_missile`] flies; its posts are not
    /// culled (`FUN_14061b900`).
    MissilePost { missile: u32, event: u32 },
    MissileGone { missile: u32 },
}

/// A frame's worth of the units' sound.
#[derive(Debug, Clone)]
pub struct UnitAudio {
    pub listener: Listener,
    /// Where each unit is.
    pub places: Vec<(u32, [f32; 3])>,
    /// Where each missile is heard from.
    pub missiles: Vec<(u32, [f32; 3])>,
    pub commands: Vec<UnitSoundCommand>,
}

/// A unit this frame.
#[derive(Debug, Clone, Copy)]
pub struct UnitHere {
    pub unit: u32,
    pub at: [f32; 3],
    /// [`UnitSoundCommand::Health`].
    pub health: f32,
    /// In the water to more than half its middle (unit `+0x57c`), and how fast it goes up or down.
    pub wet: bool,
    pub climb: f32,
}

struct Tables {
    voices: UnitVoices,
    steps: ModelEventSounds,
    impacts: ImpactSounds,
}

impl Tables {
    fn load(fs: &FileSystem) -> Option<Tables> {
        let started = Instant::now();
        let read = |name: &str| table(fs, &format!("ClientData://DB/{name}.tbl"));
        let (creature, unit_race, race, item_display) =
            (read("Creature2")?, read("UnitRace")?, read("Race")?, read("ItemDisplay")?);
        let (joins, effects, impacts, contexts) =
            (read("ModelEventVisualJoin")?, read("VisualEffect")?, read("SoundImpactEvents")?, read("SoundContext")?);
        let switch = |context: u32| {
            let (id, event) = (contexts.column_index("ID")?, contexts.column_index("eventId")?);
            (0..contexts.row_count).find(|&r| contexts.u32(r, id) == context).map(|r| contexts.u32(r, event))
        };
        let sexes = [switch(MALE_CONTEXT).unwrap_or(0), switch(FEMALE_CONTEXT).unwrap_or(0)];
        let read = || -> Result<Tables, openstar_lua::openstar_rules::Error> {
            let t = UnitVoiceTables { creature: &creature, unit_race: &unit_race, race: &race, item_display: &item_display };
            Ok(Tables {
                voices: UnitVoices::from_tbls(t, sexes)?,
                steps: ModelEventSounds::from_tbls(&joins, &effects)?,
                impacts: ImpactSounds::from_tbl(&impacts)?,
            })
        };
        let tables = read().map_err(|e| log::warn!("unit sounds: {e}")).ok()?;
        log::info!("unit sounds: read in {:.1?}", started.elapsed());
        Some(tables)
    }
}

/// A unit the sounds know.
#[derive(Debug, Clone)]
struct Heard {
    look: UnitLook,
    voice: UnitVoice,
    /// The `materialType` last stood on (unit `+0x1334`).
    material: u32,
    health: Option<f32>,
    wet: bool,
}

/// An effect's sounds playing on a unit (`FUN_140719510`).
#[derive(Debug, Clone)]
struct Live {
    unit: u32,
    /// The cast that ends it, for one that lasts until then.
    cast: Option<u32>,
    sounds: Arc<EffectSounds>,
    /// The `SoundImpactDescription`s of the caster and of the unit, for an impact that names none.
    impact: (u32, u32),
    /// The caster is the local player.
    local: bool,
    /// When the effect starts and ends, in ms on [`UnitSounds`]' clock.
    starts_at: f32,
    ends_at: Option<f32>,
    /// Ended without a stop event: what it has left still plays.
    ended: bool,
    /// The cues played, by bit.
    played: u8,
    /// Waiting for an effect before it with the same stop event to end ([`EffectSounds::shared`]).
    held: bool,
}

impl Live {
    /// Post the events whose time has come by `now` and that it has not posted yet.
    fn play_due(&mut self, tables: &Tables, now: f32, commands: &mut Vec<UnitSoundCommand>) {
        if self.held {
            return;
        }
        for (bit, cue) in self.sounds.cues.iter().enumerate() {
            if self.played & (1 << bit) != 0 || now < self.starts_at + cue.offset_ms as f32 {
                continue;
            }
            self.played |= 1 << bit;
            let event = match cue.source {
                SoundSource::Event(id) => id,
                SoundSource::Impact { origin, target } => {
                    let or = |own: u32, unit: u32| if own != 0 { own } else { unit };
                    tables.impacts.event(or(origin, self.impact.0), or(target, self.impact.1))
                }
            };
            if event != 0 && (self.local || !cue.local_only) {
                commands.push(UnitSoundCommand::Post { unit: self.unit, event, culled: true });
            }
        }
    }
}

impl Live {
    fn all_played(&self) -> bool {
        self.sounds.cues.len() <= self.played.count_ones() as usize
    }
}

/// The units' sounds and the effects playing them.
pub struct UnitSounds {
    tables: Option<Tables>,
    pending: Option<Receiver<Option<Tables>>>,
    heard: HashMap<u32, Heard>,
    live: Vec<Live>,
    /// The sounds the units' models have going on, by unit and the events that start and stop them, and whether they
    /// were told of again since the last tick.
    loops: HashMap<(u32, u32, u32), bool>,
    commands: Vec<UnitSoundCommand>,
    started: Instant,
    looked_at: f32,
}

impl UnitSounds {
    /// Reads the tables on a background thread; until they arrive the units are silent.
    pub fn new(fs: Arc<FileSystem>) -> UnitSounds {
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new().name("unit-sounds".into()).spawn(move || {
            let _ = tx.send(Tables::load(&fs));
        });
        if let Err(e) = spawned {
            log::warn!("unit sounds: cannot read the tables: {e}");
        }
        UnitSounds {
            tables: None,
            pending: Some(rx),
            heard: HashMap::new(),
            live: Vec::new(),
            loops: HashMap::new(),
            commands: Vec::new(),
            started: Instant::now(),
            looked_at: f32::NEG_INFINITY,
        }
    }

    fn now_ms(&self) -> f32 {
        self.started.elapsed().as_secs_f32() * 1000.0
    }

    /// Every unit is gone (a world change).
    pub fn clear(&mut self) {
        let gone = self.heard.drain().map(|(unit, _)| UnitSoundCommand::Gone { unit });
        self.commands.extend(gone);
        self.live.clear();
        self.loops.clear();
    }

    /// Play or end a cast's sounds, `event_ms` after their own delay. `player` is the local player's unit.
    pub fn cast_sound(&mut self, sound: &CastSound, event_ms: f32, player: Option<u32>) {
        let now = self.now_ms();
        match sound {
            CastSound::Stop { cast } => {
                let ending: Vec<usize> = (0..self.live.len()).filter(|&i| self.live[i].cast == Some(*cast)).collect();
                for i in ending.into_iter().rev() {
                    self.end(i, now);
                }
            }
            CastSound::Play(f) => {
                let impact = |unit: u32, of: fn(&UnitVoice) -> u32| self.heard.get(&unit).map_or(0, |h| of(&h.voice));
                let impact = (impact(f.caster, |v| v.impact_origin), impact(f.play.unit, |v| v.impact_target));
                let starts_at = now + f.play.delay_ms as f32 + event_ms;
                let cast = f.play.duration_ms.is_none().then_some(f.cast);
                let local = Some(f.caster) == player;
                self.start(f.play.unit, cast, &f.play.sounds, impact, local, starts_at, f.play.duration_ms);
            }
        }
    }

    /// A unit's model came to an event of its sequence (`FUN_140472700`). `ground` is the `MaterialType` it steps
    /// on; with none (`None` or 0) the last one stays (`0x140472a25`). `footing` is whether that is under water.
    pub fn model_event(&mut self, unit: u32, event: u32, ground: Option<u32>, footing: Footing) {
        let (Some(tables), Some(heard)) = (&self.tables, self.heard.get_mut(&unit)) else { return };
        if let Some(material) = ground.filter(|&m| m != 0) {
            heard.material = material;
        }
        let sounds = tables.steps.of(event, heard.voice.visual_type, heard.material, footing);
        if sounds.is_empty() {
            return;
        }
        log::debug!(target: "sound", "unit {unit}: model event {event} on material {} {footing:?}, {} effects", heard.material,
            sounds.len());
        let now = self.now_ms();
        let sounds: Vec<_> = sounds.into_iter().map(|s| (s.sounds.clone(), s.delay_ms, s.duration_ms)).collect();
        for (sounds, delay_ms, duration_ms) in sounds {
            self.start(unit, None, &sounds, (0, 0), false, now + delay_ms as f32, duration_ms);
        }
    }

    /// A unit's model came to a sound of its sequence (`0x140305931`: posted with the flags 0x300000).
    pub fn model_sound(&mut self, unit: u32, event: u32) {
        if self.heard.contains_key(&unit) {
            self.commands.push(UnitSoundCommand::Post { unit, event, culled: true });
        }
    }

    /// A unit's model has a sound going on, told each frame it does.
    pub fn model_loop(&mut self, unit: u32, start: u32, stop: u32) {
        if self.heard.contains_key(&unit) && self.loops.insert((unit, start, stop), true).is_none() {
            self.commands.push(UnitSoundCommand::Loop { unit, start, stop });
        }
    }

    /// End the models' sounds that were not told of since the last call.
    fn end_loops(&mut self) {
        let UnitSounds { loops, commands, .. } = self;
        loops.retain(|&(unit, start, stop), told| {
            let on = std::mem::take(told);
            if !on {
                commands.push(UnitSoundCommand::EndLoop { unit, start, stop });
            }
            on
        });
    }

    /// A creature's battle cry at the player (0x0876, `FUN_1403dc950`), or its notice of them (0x0879).
    pub fn cry(&mut self, unit: u32, aggro: bool) {
        let event = self.heard.get(&unit).map_or(0, |h| if aggro { h.voice.aggro } else { h.voice.aware });
        if event != 0 {
            self.commands.push(UnitSoundCommand::Post { unit, event, culled: false });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn start(
        &mut self,
        unit: u32,
        cast: Option<u32>,
        sounds: &Arc<EffectSounds>,
        impact: (u32, u32),
        local: bool,
        starts_at: f32,
        duration_ms: Option<u32>,
    ) {
        if !self.heard.contains_key(&unit) {
            return;
        }
        let shares = |l: &Live| l.unit == unit && l.sounds.shared && l.sounds.stop == sounds.stop && !l.ended;
        let held = sounds.shared && sounds.stop != 0 && self.live.iter().any(shares);
        self.live.push(Live {
            unit,
            cast,
            sounds: sounds.clone(),
            impact,
            local,
            starts_at,
            ends_at: duration_ms.map(|d| starts_at + d as f32),
            ended: false,
            played: 0,
            held,
        });
        // What is due is posted here and now, before anything a later message ends (`0x1407198e0`, from the effect's
        // making): the stop of an effect that ends next takes this one's sound too.
        let now = self.now_ms();
        let UnitSounds { tables: Some(tables), live, commands, .. } = self else { return };
        if let Some(live) = live.last_mut() {
            live.play_due(tables, now, commands);
        }
    }

    /// The effect `i` ends (`FUN_1407191f0`): with a stop event, what it has not played yet never does and the stop
    /// is posted; without one, it plays on. The next effect waiting for its stop event takes its place
    /// (`FUN_140719bb0`).
    fn end(&mut self, i: usize, now: f32) {
        let live = &mut self.live[i];
        live.cast = None;
        live.ends_at = None;
        if live.sounds.stop == 0 {
            live.ended = true;
            if live.all_played() {
                self.live.remove(i);
            }
            return;
        }
        let live = self.live.remove(i);
        if live.held {
            return;
        }
        // With neither flag (`0x14071933b`): from however far, what it stops would else go on.
        self.commands.push(UnitSoundCommand::Post { unit: live.unit, event: live.sounds.stop, culled: false });
        if live.sounds.shared {
            let next = self.live.iter_mut().find(|l| l.held && l.unit == live.unit && l.sounds.stop == live.sounds.stop);
            if let Some(next) = next {
                next.held = false;
                next.starts_at = next.starts_at.max(now);
            }
        }
    }

    /// Follow the units this frame and play what comes due. `look` tells what a unit looks like, asked of the units
    /// not known yet and now and then of all.
    pub fn tick(&mut self, units: &[UnitHere], look: impl Fn(u32) -> UnitLook) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(t) => (self.tables, self.pending) = (t, None),
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let now = self.now_ms();
        self.end_loops();
        let Some(tables) = &self.tables else { return };
        let look_again = now - self.looked_at >= LOOK_AGAIN_MS;
        if look_again {
            self.looked_at = now;
        }
        let gone: Vec<u32> = self.heard.keys().copied().filter(|u| !units.iter().any(|h| h.unit == *u)).collect();
        for unit in gone {
            self.heard.remove(&unit);
            self.live.retain(|l| l.unit != unit);
            self.loops.retain(|l, _| l.0 != unit);
            self.commands.push(UnitSoundCommand::Gone { unit });
        }
        for here in units {
            let unit = here.unit;
            let known = self.heard.get(&unit).map(|h| h.look);
            if known.is_none() || look_again {
                let seen = look(unit);
                if known != Some(seen) {
                    let voice = tables.voices.of(&seen);
                    // Switches are set when the unit is made (`FUN_14045aec0`) and stay.
                    let before = self.heard.get(&unit).map(|h| h.voice.switches.clone()).unwrap_or_default();
                    for &switch in voice.switches.iter().filter(|s| !before.contains(s)) {
                        self.commands.push(UnitSoundCommand::Switch { unit, switch });
                    }
                    let material = self.heard.get(&unit).map_or(0, |h| h.material);
                    let health = self.heard.get(&unit).and_then(|h| h.health);
                    let wet = self.heard.get(&unit).is_some_and(|h| h.wet);
                    self.heard.insert(unit, Heard { look: seen, voice, material, health, wet });
                }
            }
            let Some(heard) = self.heard.get_mut(&unit) else { continue };
            if heard.health != Some(here.health) {
                heard.health = Some(here.health);
                self.commands.push(UnitSoundCommand::Health { unit, value: here.health });
            }
            if std::mem::replace(&mut heard.wet, here.wet) != here.wet {
                // From 1 m/s to 15 (`0x140c4d590`, `0x140c4d5f0`).
                let force = ((here.climb.abs() - 1.0) / 14.0).clamp(0.0, 1.0);
                self.commands.push(UnitSoundCommand::Splash { unit, enters: here.wet, force });
            }
        }
        self.advance(now);
    }

    fn advance(&mut self, now: f32) {
        let UnitSounds { tables: Some(tables), live, commands, .. } = self else { return };
        for live in live.iter_mut() {
            live.play_due(tables, now, commands);
        }
        let mut i = 0;
        while i < self.live.len() {
            let live = &self.live[i];
            if live.ends_at.is_some_and(|end| now >= end) {
                let before = self.live.len();
                self.end(i, now);
                if self.live.len() < before {
                    continue;
                }
            } else if live.all_played() && (live.ended || (live.sounds.stop == 0 && live.cast.is_none())) {
                self.live.remove(i);
                continue;
            }
            i += 1;
        }
    }

    /// What to ask of the sound system since the last call.
    pub fn take(&mut self) -> Vec<UnitSoundCommand> {
        std::mem::take(&mut self.commands)
    }

    /// With the tables given (tests).
    #[cfg(test)]
    fn with_tables(tables: Tables) -> UnitSounds {
        UnitSounds {
            tables: Some(tables),
            pending: None,
            heard: HashMap::new(),
            live: Vec::new(),
            loops: HashMap::new(),
            commands: Vec::new(),
            started: Instant::now(),
            looked_at: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cast_anim::FittedSound;
    use openstar_lua::openstar_rules::spell_visual::{SoundCue, SoundPlay};

    fn sounds(cues: &[(u32, u32)], stop: u32, shared: bool) -> Arc<EffectSounds> {
        let cue = |&(event, offset_ms)| SoundCue { source: SoundSource::Event(event), offset_ms, local_only: false };
        Arc::new(EffectSounds { cues: cues.iter().map(cue).collect(), stop, shared })
    }

    fn known(units: &[u32]) -> UnitSounds {
        let tables = Tables { voices: UnitVoices::default(), steps: ModelEventSounds::default(), impacts: ImpactSounds::default() };
        let mut s = UnitSounds::with_tables(tables);
        for &unit in units {
            let voice = UnitVoice::default();
            s.heard.insert(unit, Heard { look: UnitLook::default(), voice, material: 0, health: Some(1.0), wet: false });
        }
        s
    }

    fn posts(s: &mut UnitSounds, now: f32) -> Vec<u32> {
        s.advance(now);
        s.take().into_iter().filter_map(|c| if let UnitSoundCommand::Post { event, .. } = c { Some(event) } else { None }).collect()
    }

    #[test]
    fn cues_play_at_their_offsets_and_a_stop_cuts_the_rest() {
        let mut s = known(&[1]);
        s.start(1, Some(9), &sounds(&[(10, 0), (11, 100), (12, 500)], 13, false), (0, 0), false, 0.0, None);
        assert_eq!(posts(&mut s, 0.0), [10]);
        assert_eq!(posts(&mut s, 150.0), [11]);
        s.cast_sound(&CastSound::Stop { cast: 9 }, 0.0, None);
        assert_eq!(posts(&mut s, 600.0), [13]);
        assert!(s.live.is_empty());
    }

    #[test]
    fn a_new_casts_sound_starts_before_the_last_ones_stop() {
        // The level-up's music: the second cast lands, then the first is taken away, in one frame.
        let mut s = known(&[1]);
        let music = sounds(&[(10, 0)], 13, false);
        let play = |cast| {
            let play = SoundPlay { unit: 1, sounds: music.clone(), delay_ms: 0, event: 0, duration_ms: None };
            CastSound::Play(Box::new(FittedSound { cast, caster: 1, play, event: None, seed: 0 }))
        };
        s.cast_sound(&play(4), 0.0, Some(1));
        assert_eq!(posts(&mut s, 0.0), [10]);
        s.cast_sound(&play(5), 0.0, Some(1));
        s.cast_sound(&CastSound::Stop { cast: 4 }, 0.0, Some(1));
        let end = s.now_ms();
        assert_eq!(posts(&mut s, end), [10, 13]);
    }

    #[test]
    fn without_a_stop_an_effect_plays_out() {
        let mut s = known(&[1]);
        s.start(1, None, &sounds(&[(10, 0), (11, 100)], 0, false), (0, 0), false, 0.0, Some(0));
        assert_eq!(posts(&mut s, 0.0), [10]);
        assert_eq!(s.live.len(), 1);
        assert_eq!(posts(&mut s, 100.0), [11]);
        assert!(s.live.is_empty());
        // A unit not known is not heard.
        s.start(2, None, &sounds(&[(10, 0)], 0, false), (0, 0), false, 0.0, None);
        assert!(s.live.is_empty());
    }

    #[test]
    fn shared_sounds_take_turns() {
        let mut s = known(&[1]);
        let loop_sound = sounds(&[(20, 0)], 21, true);
        s.start(1, Some(1), &loop_sound, (0, 0), false, 0.0, None);
        s.start(1, Some(2), &loop_sound, (0, 0), false, 0.0, None);
        assert_eq!(posts(&mut s, 0.0), [20]);
        // The second ending first changes nothing; the first ending hands over.
        s.start(1, Some(3), &loop_sound, (0, 0), false, 0.0, None);
        s.cast_sound(&CastSound::Stop { cast: 2 }, 0.0, None);
        assert_eq!(posts(&mut s, 10.0), [0u32; 0]);
        s.cast_sound(&CastSound::Stop { cast: 1 }, 0.0, None);
        assert_eq!(posts(&mut s, 20.0), [21, 20]);
    }

    #[test]
    fn a_models_loop_goes_on_while_it_is_told() {
        let mut s = known(&[1]);
        let told = |s: &mut UnitSounds, on: bool| {
            if on {
                s.model_loop(1, 20, 21);
            }
            s.model_loop(9, 20, 21); // not known
            s.end_loops();
            s.take()
        };
        assert_eq!(told(&mut s, true), [UnitSoundCommand::Loop { unit: 1, start: 20, stop: 21 }]);
        assert_eq!(told(&mut s, true), []);
        assert_eq!(told(&mut s, false), [UnitSoundCommand::EndLoop { unit: 1, start: 20, stop: 21 }]);
        assert_eq!(told(&mut s, false), []);
    }

    #[test]
    fn a_cast_plays_on_its_unit_after_its_event() {
        let mut s = known(&[1, 2]);
        let play = SoundPlay { unit: 2, sounds: sounds(&[(30, 0)], 0, false), delay_ms: 100, event: 2, duration_ms: Some(0) };
        let fitted = FittedSound { cast: 4, caster: 1, play, event: None, seed: 0 };
        s.cast_sound(&CastSound::Play(Box::new(fitted)), 50.0, Some(1));
        let at = s.live[0].starts_at - s.now_ms();
        assert!((140.0..=150.0).contains(&at), "{at}");
        assert!(s.live[0].local);
        s.tick(&[UnitHere { unit: 2, at: [0.0; 3], health: 0.5, wet: false, climb: 0.0 }], |_| UnitLook::default());
        // Unit 1 left, unit 2's health changed.
        let commands = s.take();
        assert!(commands.contains(&UnitSoundCommand::Gone { unit: 1 }));
        assert!(commands.contains(&UnitSoundCommand::Health { unit: 2, value: 0.5 }));
    }
}
