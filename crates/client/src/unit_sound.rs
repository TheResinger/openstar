//! The sounds of the units in the world (`spec/rules/audio.md` §8): what their spells' effects play
//! ([`crate::cast_anim::CastSound`]), the steps and other moments of their models' sequences on the ground they stand
//! on, and their battle cries (0x0876, 0x0879). Each unit is a game object of the sound system, with the switches of
//! its sex, race and creature and its health as a parameter. [`openstar_rules::unit_sound`] has the tables; here they
//! are timed, and [`crate::sound::Sound::play_units`] posts what comes due.
//!
//! [`openstar_rules::unit_sound`]: openstar_lua::openstar_rules::unit_sound

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::Instant;

use openstar_audio::Listener;
use openstar_lua::openstar_rules::spell_missile::Launch;
use openstar_lua::openstar_rules::spell_visual::{EffectSounds, SoundSource};
use openstar_lua::openstar_rules::unit_sound::{
    ImpactSounds, ModelEventSounds, UnitLook, UnitVoice, UnitVoiceTables, UnitVoices,
};
use openstar_vfs::FileSystem;

use crate::cast_anim::CastSound;
use crate::units::table;

/// The `SoundContext` rows of the male and the female switch (`FUN_14045aec0`); of type 4, a `SoundSwitch` id.
const MALE_CONTEXT: u32 = 0x3d;
const FEMALE_CONTEXT: u32 = 0x3c;
/// `materialType` 22 is not stepped on (`FUN_140472cd0`).
const NO_STEPS: u32 = 22;
/// How often the units' looks are read again, for a change of weapon or armour.
const LOOK_AGAIN_MS: f32 = 1000.0;
/// How far above a unit's feet its missiles leave and land. **PROVISIONAL**: the client flies them between the
/// model attachments `modelAttachmentIdCaster` / `Target`, which are not followed here.
const MISSILE_HEIGHT: f32 = 1.0;
/// How long an ended missile's emitter stays, for what it still plays. **PROVISIONAL**: the client releases it with
/// the missile; what that does to its sounds is not traced.
const MISSILE_LINGER_MS: f32 = 5000.0;

/// What the sound system is asked to do for the units, by `SoundSwitch` and `SoundEvent` id.
#[derive(Debug, Clone, PartialEq)]
pub enum UnitSoundCommand {
    Switch { unit: u32, switch: u32 },
    /// The unit's health over its most, -1 for a unit with none (`FUN_140472f70`).
    Health { unit: u32, value: f32 },
    /// `culled`: not started from beyond the event's `radius` (post flag 0x100000).
    Post { unit: u32, event: u32, culled: bool },
    Gone { unit: u32 },
    /// On a missile's own emitter (`CSpellMissile` `+0x658`); its posts are not culled (`FUN_14061b900`).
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
    fn all_played(&self) -> bool {
        self.sounds.cues.len() <= self.played.count_ones() as usize
    }
}

/// A missile in flight, or a beam, and its sounds (`CSpellMissile`, `spec/rules/audio.md` §8.7). Times are in ms on
/// [`UnitSounds`]' clock.
#[derive(Debug, Clone)]
struct Flying {
    /// Its game object.
    id: u32,
    cast: u32,
    launch: Launch,
    launch_at: f32,
    launched: bool,
    /// When it reaches its target, once launched.
    impact_at: Option<f32>,
    hit: bool,
    /// When its time is up.
    ends_at: Option<f32>,
    /// When it ended, its loop stopped.
    ended_at: Option<f32>,
    /// Where it is heard from.
    at: [f32; 3],
}

/// The point of the segment `a`..`b` nearest `p`.
fn nearest_on_segment(a: [f32; 3], b: [f32; 3], p: [f32; 3]) -> [f32; 3] {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let length2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    if length2 <= f32::EPSILON {
        return a;
    }
    let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1] + (p[2] - a[2]) * d[2]) / length2).clamp(0.0, 1.0);
    [a[0] + d[0] * t, a[1] + d[1] * t, a[2] + d[2] * t]
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The units' sounds and the effects playing them.
pub struct UnitSounds {
    tables: Option<Tables>,
    pending: Option<Receiver<Option<Tables>>>,
    heard: HashMap<u32, Heard>,
    live: Vec<Live>,
    flying: Vec<Flying>,
    next_missile: u32,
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
            flying: Vec::new(),
            next_missile: 0,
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
        let missiles = self.flying.drain(..).map(|f| UnitSoundCommand::MissileGone { missile: f.id });
        self.commands.extend(missiles);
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
                // FUN_1406008c0 from 0x07FE: the cast's missiles that end with it.
                for f in self.flying.iter_mut().filter(|f| f.cast == *cast && f.launch.missile.ends_with_cast()) {
                    Self::land(f, now, &mut self.commands);
                }
            }
            CastSound::Missile { cast, launch } => {
                let id = self.next_missile;
                self.next_missile = self.next_missile.wrapping_add(1);
                let made_at = now + event_ms;
                let missile = &launch.missile;
                // FUN_14061a840: a beam's time counts from when it is made, unless from its launch.
                let ends_at = missile.lasts_ms().filter(|_| !missile.duration_from_launch).map(|d| made_at + d as f32);
                self.flying.push(Flying {
                    id,
                    cast: *cast,
                    launch: *launch,
                    launch_at: made_at + missile.delay_ms as f32,
                    launched: false,
                    impact_at: None,
                    hit: false,
                    ends_at,
                    ended_at: None,
                    at: [0.0; 3],
                });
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

    /// A unit's model came to an event of its sequence (`FUN_140472700`). `ground` is the `materialType` under it,
    /// `None` off the terrain, where the last one stays.
    ///
    /// **PROVISIONAL**: the client casts a ray down and takes the heaviest material of what it hits, props as well as
    /// the terrain; standing on a prop keeps the terrain's last one here.
    pub fn model_event(&mut self, unit: u32, event: u32, ground: Option<u32>) {
        let (Some(tables), Some(heard)) = (&self.tables, self.heard.get_mut(&unit)) else { return };
        if let Some(material) = ground.filter(|&m| m != 0 && m != NO_STEPS) {
            heard.material = material;
        }
        let sounds = tables.steps.of(event, heard.voice.visual_type, heard.material);
        if sounds.is_empty() {
            return;
        }
        log::debug!(target: "sound", "unit {unit}: model event {event} on material {}, {} effects", heard.material,
            sounds.len());
        let now = self.now_ms();
        let sounds: Vec<_> = sounds.into_iter().map(|s| (s.sounds.clone(), s.delay_ms, s.duration_ms)).collect();
        for (sounds, delay_ms, duration_ms) in sounds {
            self.start(unit, None, &sounds, (0, 0), false, now + delay_ms as f32, duration_ms);
        }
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
        self.commands.push(UnitSoundCommand::Post { unit: live.unit, event: live.sounds.stop, culled: true });
        if live.sounds.shared {
            let next = self.live.iter_mut().find(|l| l.held && l.unit == live.unit && l.sounds.stop == live.sounds.stop);
            if let Some(next) = next {
                next.held = false;
                next.starts_at = next.starts_at.max(now);
            }
        }
    }

    /// Follow the units this frame and play what comes due. `ear` is where the listener is, `look` tells what a unit
    /// looks like, asked of the units not known yet and now and then of all.
    pub fn tick(&mut self, units: &[UnitHere], ear: [f32; 3], look: impl Fn(u32) -> UnitLook) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(t) => (self.tables, self.pending) = (t, None),
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let now = self.now_ms();
        self.fly(now, units, ear);
        let Some(tables) = &self.tables else { return };
        let look_again = now - self.looked_at >= LOOK_AGAIN_MS;
        if look_again {
            self.looked_at = now;
        }
        let gone: Vec<u32> = self.heard.keys().copied().filter(|u| !units.iter().any(|h| h.unit == *u)).collect();
        for unit in gone {
            self.heard.remove(&unit);
            self.live.retain(|l| l.unit != unit);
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
                    self.heard.insert(unit, Heard { look: seen, voice, material, health });
                }
            }
            let Some(heard) = self.heard.get_mut(&unit) else { continue };
            if heard.health != Some(here.health) {
                heard.health = Some(here.health);
                self.commands.push(UnitSoundCommand::Health { unit, value: here.health });
            }
        }
        self.advance(now);
    }

    fn advance(&mut self, now: f32) {
        let UnitSounds { tables: Some(tables), live, commands, .. } = self else { return };
        for live in live.iter_mut() {
            if !live.held {
                for (bit, cue) in live.sounds.cues.iter().enumerate() {
                    if live.played & (1 << bit) != 0 || now < live.starts_at + cue.offset_ms as f32 {
                        continue;
                    }
                    live.played |= 1 << bit;
                    let event = match cue.source {
                        SoundSource::Event(id) => id,
                        SoundSource::Impact { origin, target } => {
                            let or = |own: u32, unit: u32| if own != 0 { own } else { unit };
                            tables.impacts.event(or(origin, live.impact.0), or(target, live.impact.1))
                        }
                    };
                    if event != 0 && (live.local || !cue.local_only) {
                        commands.push(UnitSoundCommand::Post { unit: live.unit, event, culled: true });
                    }
                }
            }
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

    /// Fly the missiles (`FUN_14061b900`): launch them after their delay with their birth and loop, move their emitters
    /// (along the flight, or a beam's point nearest `ear`), post their death where they hit, and end them.
    fn fly(&mut self, now: f32, units: &[UnitHere], ear: [f32; 3]) {
        let place = |unit: u32| units.iter().find(|h| h.unit == unit).map(|h| [h.at[0], h.at[1] + MISSILE_HEIGHT, h.at[2]]);
        let commands = &mut self.commands;
        for f in &mut self.flying {
            if f.ended_at.is_some() {
                continue;
            }
            let (Some(from), Some(to)) = (place(f.launch.from), place(f.launch.to)) else {
                // A unit at one of its ends is gone.
                Self::land(f, now, commands);
                continue;
            };
            let missile = f.launch.missile;
            let length = distance(from, to);
            if !f.launched {
                f.at = from;
                if now < f.launch_at {
                    continue;
                }
                f.launched = true;
                f.impact_at = Some(f.launch_at + missile.flight_ms(length));
                if missile.duration_from_launch {
                    f.ends_at = missile.lasts_ms().map(|d| f.launch_at + d as f32);
                }
                for event in [missile.sounds.birth, missile.sounds.loop_start] {
                    if event != 0 {
                        commands.push(UnitSoundCommand::MissilePost { missile: f.id, event });
                    }
                }
            }
            // How far it has come: v t + a t² / 2, up to its target.
            let t = ((now - f.launch_at) / 1000.0).max(0.0);
            let travelled = missile.speed * t + missile.acceleration * t * t / 2.0;
            let reached = (missile.speed <= 0.0 && missile.acceleration <= 0.0) || travelled >= length;
            let share = if reached || length <= f32::EPSILON { 1.0 } else { travelled / length };
            let tip = [from[0] + (to[0] - from[0]) * share, from[1] + (to[1] - from[1]) * share, from[2] + (to[2] - from[2]) * share];
            f.at = if missile.beam { nearest_on_segment(from, tip, ear) } else { tip };
            if !f.hit && f.impact_at.is_some_and(|at| now >= at) {
                f.hit = true;
                if missile.sounds.death != 0 {
                    // On the emitter of the unit hit (unit `+0x1588`).
                    commands.push(UnitSoundCommand::Post { unit: f.launch.to, event: missile.sounds.death, culled: false });
                }
                if !missile.beam {
                    Self::land(f, now, commands);
                    continue;
                }
            }
            if f.ends_at.is_some_and(|at| now >= at) {
                Self::land(f, now, commands);
            }
        }
        let gone = |f: &Flying| f.ended_at.is_some_and(|at| now >= at + MISSILE_LINGER_MS);
        for f in self.flying.iter().filter(|f| gone(f)) {
            commands.push(UnitSoundCommand::MissileGone { missile: f.id });
        }
        self.flying.retain(|f| !gone(f));
    }

    /// A missile ends (`FUN_140622b70`): its loop's stop is posted.
    fn land(f: &mut Flying, now: f32, commands: &mut Vec<UnitSoundCommand>) {
        if f.ended_at.is_some() {
            return;
        }
        f.ended_at = Some(now);
        let sounds = f.launch.missile.sounds;
        if f.launched && sounds.loop_start != 0 && sounds.loop_stop != 0 {
            commands.push(UnitSoundCommand::MissilePost { missile: f.id, event: sounds.loop_stop });
        }
    }

    /// Where each missile is heard from.
    pub fn missile_places(&self) -> Vec<(u32, [f32; 3])> {
        self.flying.iter().map(|f| (f.id, f.at)).collect()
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
            flying: Vec::new(),
            next_missile: 0,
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
            s.heard.insert(unit, Heard { look: UnitLook::default(), voice, material: 0, health: Some(1.0) });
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

    fn missile(launch: Launch) -> (UnitSounds, f32) {
        let mut s = known(&[1, 2]);
        s.cast_sound(&CastSound::Missile { cast: 5, launch }, 0.0, None);
        let start = s.flying[0].launch_at;
        (s, start)
    }

    /// The two units, 20 m apart, and the listener beside the middle of the line between them.
    fn fly(s: &mut UnitSounds, now: f32) -> Vec<UnitSoundCommand> {
        let units = [UnitHere { unit: 1, at: [0.0; 3], health: 1.0 }, UnitHere { unit: 2, at: [20.0, 0.0, 0.0], health: 1.0 }];
        s.fly(now, &units, [10.0, 1.0, 5.0]);
        s.take()
    }

    fn missile_post(missile: u32, event: u32) -> UnitSoundCommand {
        UnitSoundCommand::MissilePost { missile, event }
    }

    #[test]
    fn a_bolt_sounds_as_it_leaves_flies_and_hits() {
        use openstar_lua::openstar_rules::spell_missile::{Missile, MissileSounds};
        let sounds = MissileSounds { birth: 11, loop_start: 12, loop_stop: 13, death: 14 };
        let bolt = Missile { delay_ms: 100, speed: 20.0, phases: u32::MAX, sounds, ..Missile::default() };
        let (mut s, start) = missile(Launch { missile: bolt, from: 1, to: 2 });
        assert!(fly(&mut s, start - 1.0).is_empty(), "not before its delay");
        assert_eq!(fly(&mut s, start), [missile_post(0, 11), missile_post(0, 12)]);
        assert_eq!(s.missile_places(), [(0, [0.0, MISSILE_HEIGHT, 0.0])]);
        assert!(fly(&mut s, start + 500.0).is_empty());
        assert_eq!(s.missile_places()[0].1[0], 10.0, "half way after half its flight");
        // 20 m at 20 m/s: it hits the target after a second, and its loop stops.
        let hit = UnitSoundCommand::Post { unit: 2, event: 14, culled: false };
        assert_eq!(fly(&mut s, start + 1000.0), [hit, missile_post(0, 13)]);
        assert_eq!(fly(&mut s, start + 1000.0 + MISSILE_LINGER_MS), [UnitSoundCommand::MissileGone { missile: 0 }]);
        assert!(s.flying.is_empty());
    }

    #[test]
    fn a_beam_is_heard_nearest_the_listener_until_its_cast_ends() {
        use openstar_lua::openstar_rules::spell_missile::{Missile, MissileSounds};
        let sounds = MissileSounds { loop_start: 12, loop_stop: 13, ..MissileSounds::default() };
        let beam = Missile { beam: true, cast_bound: true, acceleration: 5.0, phases: u32::MAX, sounds, ..Missile::default() };
        let (mut s, start) = missile(Launch { missile: beam, from: 1, to: 2 });
        assert_eq!(fly(&mut s, start), [missile_post(0, 12)]);
        // Reaching 20 m at 5 m/s² takes 2√2 s; then the listener's nearest point is the middle.
        fly(&mut s, start + 3000.0);
        assert_eq!(s.missile_places()[0].1, [10.0, MISSILE_HEIGHT, 0.0]);
        s.cast_sound(&CastSound::Stop { cast: 4 }, 0.0, None);
        assert!(s.take().is_empty(), "another cast");
        s.cast_sound(&CastSound::Stop { cast: 5 }, 0.0, None);
        assert_eq!(s.take(), [missile_post(0, 13)]);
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
        s.tick(&[UnitHere { unit: 2, at: [0.0; 3], health: 0.5 }], [0.0; 3], |_| UnitLook::default());
        // Unit 1 left, unit 2's health changed.
        let commands = s.take();
        assert!(commands.contains(&UnitSoundCommand::Gone { unit: 1 }));
        assert!(commands.contains(&UnitSoundCommand::Health { unit: 2, value: 0.5 }));
    }
}
