//! What the client plays: the music and ambience of the PreGame screens and the world's zones (`zone_sound.rs`), and the
//! addons' `Sound.Play`, at the Options screen's volumes, and the units' sounds (`unit_sound.rs`), from where they
//! are (`spec/rules/audio.md`). The sounds themselves are `openstar-audio`'s business; here table rows become its
//! events.
//!
//! Not there yet: voices, the zones' reverb, and `Sound.PlayFile`.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use openstar_audio::{AudioSystem, Codebooks, Handle, StreamOpener, VfsAudioFiles};
use openstar_audio::Place as Heard;
use openstar_lua::{CVar, ConsoleVariables, SoundRequest};
use openstar_lua::openstar_rules::cinematic::{SOUND_CAMERA, SOUND_CINEMATIC};
use openstar_lua::openstar_rules::movies::{SOUND_CONTEXT_ENDED, SOUND_CONTEXT_STARTED};
use openstar_vfs::tbl::Tbl;
use openstar_vfs::FileSystem;

use crate::ingame_ui::GameState;
use crate::play::cutscene::CinematicSound;
use crate::play::WorldSession;
use crate::unit_sound::{UnitAudio, UnitSoundCommand};
use crate::zone_sound::{Kit, KitRow, Kits, MusicSet, Poster, ZoneSound};

/// The volume settings and the `SoundContext` row naming the game parameter each one sets (`FUN_1400516c0` and its
/// neighbours). The row is of type 2, so its `eventId` is a `SoundParameter` ID.
const VOLUMES: [(&str, u32); 6] = [
    ("sound.volumeMaster", 98),
    ("sound.volumeAmbient", 99),
    ("sound.volumeMusic", 100),
    ("sound.volumeSfx", 101),
    ("sound.volumeUI", 102),
    ("sound.volumeVoice", 103),
];
const MUTE: &str = "sound.mute";
const PLAY_IN_BACKGROUND: &str = "sound.playInBackground";

/// The `SoundContext` rows of the error screen (`FUN_1400338f0`), the loading screen after them (`FUN_1400344d0`)
/// and a dead player (`FUN_1406139c0`). They are of type 6: a `SoundZoneKit` ID.
pub const ERROR_CONTEXT: u32 = 8;
const FIRST_LOADING_CONTEXT: u32 = 9;
const GHOST_CONTEXT: u32 = 0x61;

/// The state groups the zones' music changes with, as `FUN_1406139c0` sets them: whether the player is in combat, and
/// how hard the fight is.
const COMBAT_GROUP: u32 = 3_782_024_871;
const IN_COMBAT: u32 = 3_189_526_517;
const OUT_OF_COMBAT: u32 = 1_133_636_385;
const DIFFICULTY_GROUP: u32 = 1_687_897_867;
const NO_DIFFICULTY: u32 = 1_820_468_361;

/// The state for a fight's difficulty ([`openstar_lua::Units::combat_difficulty`]).
fn difficulty_state(difficulty: u32) -> u32 {
    match difficulty {
        1 | 2 => 3_610_904_181,
        3 | 4 => 3_137_241_669,
        5 | 6 => 3_741_794_601,
        7 | 8 => 2_785_888_208,
        9 => 1_220_746_149,
        _ => NO_DIFFICULTY,
    }
}

/// The seconds of the day between which it is not night (`FUN_1406139c0`).
const DAYTIME: std::ops::RangeInclusive<f32> = 20_000.0..=75_600.0;

/// The game object the UI's sounds are posted on. `zone_sound.rs` has the music's and the ambience's.
const UI: u64 = 3;
/// The units' game objects are this and their id.
const UNITS: u64 = 1 << 32;
/// The missiles' game objects are this and their number (`unit_sound.rs`).
const MISSILES: u64 = 2 << 32;
/// How long what plays on a unit that is gone fades out. **PROVISIONAL**: the client releases the unit's emitter;
/// what that does to its sounds is not traced. 500 ms is what the client's visual effects fade over when the world
/// goes (`FUN_1407199a0`).
const GONE_FADE_MS: u32 = 500;
/// The `SoundContext` row of the units' health parameter (`FUN_140472f70`), of type 2.
const HEALTH_CONTEXT: u32 = 0x75;

/// A table's rows by ID.
struct Table(Tbl);

impl Table {
    fn load(fs: &FileSystem, name: &str) -> Option<Table> {
        let bytes = fs.read(&format!("ClientData://DB/{name}.tbl")).map_err(|e| log::warn!("{name}.tbl: {e}")).ok()?;
        Tbl::parse(&bytes).map_err(|e| log::warn!("{name}.tbl: {e}")).ok().map(Table)
    }

    /// A row's value in a column, `None` for a row that is not there or a value of 0, which every reference here uses
    /// for nothing.
    fn get(&self, id: u32, column: &str) -> Option<u32> {
        let (row, field) = (self.0.record_for_id(id)?, self.0.field_index(column)?);
        Some(self.0.get_uint(row, field)).filter(|v| *v != 0)
    }

    /// Every row by its ID, the first column: `make` gets the whole numbers and the floats of the columns named.
    fn rows<const N: usize, const F: usize, T>(
        &self,
        columns: [&str; N],
        floats: [&str; F],
        make: impl Fn([u32; N], [f32; F]) -> T,
    ) -> HashMap<u32, T> {
        let (columns, floats) = (columns.map(|c| self.0.field_index(c)), floats.map(|c| self.0.field_index(c)));
        (0..self.0.record_count())
            .map(|row| {
                let uint = |c: Option<usize>| c.map_or(0, |c| self.0.get_uint(row, c));
                let float = |c: Option<usize>| c.map_or(0.0, |c| self.0.get_single(row, c));
                (self.0.get_uint(row, 0), make(columns.map(uint), floats.map(float)))
            })
            .collect()
    }
}

/// The kits of every zone, from `SoundZoneKit.tbl`, `SoundMusicSet.tbl` and `WorldZone.tbl`.
fn load_kits(fs: &FileSystem) -> Option<Kits> {
    let sets = Table::load(fs, "SoundMusicSet")?.rows(
        ["soundEventIdStart", "soundEventIdStop", "flags"],
        ["restartDelayMin", "restartDelayMax"],
        |[start, stop, flags], [least, most]| MusicSet::new(start, stop, (least, most), flags),
    );
    let columns = [
        "soundZoneKitIdParent",
        "worldZoneId",
        "inheritFlags",
        "soundMusicSetId",
        "soundEventIdIntro",
        "soundEventIdMusicMood",
        "soundEventIdAmbientDay",
        "soundEventIdAmbientNight",
        "soundEventIdAmbientStop",
        "soundEventIdAmbientPreStopOverride",
    ];
    let kit = |[parent, zone, inherit, set, intro, mood, day, night, stop, pre_stop]: [u32; 10], [wait]: [f32; 1]| {
        let values = Kit {
            music: Some(sets.get(&set).copied().unwrap_or_default()),
            intro: Some(intro),
            intro_wait: Some(wait),
            mood: Some(mood),
            day: Some(day),
            night: Some(night),
            stop: Some(stop),
            pre_stop: Some(pre_stop),
        };
        KitRow { zone, parent: parent as i32, inherit, values }
    };
    let rows = Table::load(fs, "SoundZoneKit")?.rows(columns, ["introReplayWait"], kit);
    let zones = Table::load(fs, "WorldZone")?;
    Some(Kits::new(&rows, zones.rows(["parentZoneId", "soundZoneKitId"], [], |[parent, kit], []| (parent, kit))))
}

/// Where the player is, as far as the music and ambience go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// A PreGame screen, with the `SoundContext` row its music is of.
    PreGame(u32),
    Loading,
    World(InWorld),
}

impl Place {
    /// `music`: what `PreGameLib.SetMusic` was last given, on the screens before the world.
    pub fn of(session: Option<&WorldSession>, game: Option<&GameState>, music: Option<u32>) -> Place {
        let Some(session) = session else { return Place::PreGame(music.unwrap_or(ERROR_CONTEXT)) };
        if session.is_loading() {
            return Place::Loading;
        }
        let Some(units) = game.map(|game| &game.units) else { return Place::World(InWorld::default()) };
        // A world with no server has no units either, but is there to be heard.
        let unit = units.controlled_unit().and_then(|unit| units.get(unit));
        Place::World(InWorld {
            zone: (unit.is_some() || session.is_offline()).then(|| units.zone_state().current),
            dead: units.death_state().is_dead,
            in_combat: units.player().and_then(|unit| units.get(unit)).is_some_and(|unit| unit.in_combat),
            difficulty: units.combat_difficulty(),
            time_of_day: units.time_of_day(),
        })
    }
}

/// What the zones' sound depends on (`FUN_1406139c0`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct InWorld {
    /// The zone the player is in, `None` while they have no unit: then nothing plays.
    pub zone: Option<u32>,
    pub dead: bool,
    pub in_combat: bool,
    /// [`openstar_lua::Units::combat_difficulty`].
    pub difficulty: Option<u32>,
    /// Seconds since midnight, `None` when the server has not said.
    pub time_of_day: Option<f32>,
}

/// Posts events by their `SoundEvent` IDs.
struct Events<'a> {
    system: &'a AudioSystem,
    table: Option<&'a Table>,
}

impl Poster for Events<'_> {
    /// An event there is no row for is over from the start.
    fn post(&mut self, event: u32, object: u64) -> Handle {
        let name = |t: &Table| Some(t.0.get_string(t.0.record_for_id(event)?, t.0.field_index("name")?));
        log::debug!(target: "sound", "event {event} ({}) on {object}", self.table.and_then(name).unwrap_or_default());
        let hash = self.table.and_then(|t| t.get(event, "hash"));
        hash.map(|hash| self.system.post(hash, object)).unwrap_or_default()
    }

    fn stop(&mut self, handle: &Handle, fade_ms: u32) {
        self.system.stop(handle, fade_ms);
    }
}

pub struct Sound {
    system: AudioSystem,
    ui_contexts: Option<Table>,
    sound_contexts: Option<Table>,
    events: Option<Table>,
    /// `SoundSwitch.tbl`: a switch's group and value.
    switches: Option<Table>,
    /// The hash of the units' health parameter.
    health: Option<u32>,
    /// The state group and states a full-screen movie sets while it is up and when it is gone.
    movie_states: [Option<(u32, u32)>; 2],
    /// Each volume setting with its game parameter's hash.
    volumes: Vec<(&'static str, u32)>,
    /// The events a cinematic and its camera post as they come and go, whether they are there, its music's kit and what
    /// plays its voice.
    cinematic_events: [[u32; 2]; 2],
    cinematic: [bool; 2],
    cinematic_kit: Option<u32>,
    voice: Handle,
    kits: Kits,
    /// The kits of the `SoundContext` rows that name one (type 6), which `PreGameLib.SetMusic` picks from.
    contexts: HashMap<u32, Kit>,
    /// The kits of [`FIRST_LOADING_CONTEXT`] and [`GHOST_CONTEXT`].
    first_loading: Kit,
    ghost: Kit,
    playing: ZoneSound,
    /// The kit last played, and whether at night.
    kit: (Kit, bool),
    /// Whether the world was seen since the PreGame screens.
    was_in_world: bool,
    in_combat: Option<bool>,
    /// The greatest difficulty of the fight so far, 0 for none (`world + 0x7a10`, 10 for none).
    difficulty: u32,
    started: Instant,
    muted: bool,
    in_background: bool,
    focused: bool,
}

impl Sound {
    /// Start the sound system, `None` when it is turned off: `OPENSTAR_NO_SOUND=1`, or a capture, which nobody hears.
    pub fn start(fs: &Arc<FileSystem>, cvars: &ConsoleVariables) -> Option<Sound> {
        if std::env::var_os("OPENSTAR_NO_SOUND").is_some() || std::env::var_os("OPENSTAR_CAPTURE").is_some() {
            return None;
        }
        let (files, exe) = (Arc::clone(fs), Codebooks::find_exe(fs.root()));
        let system = AudioSystem::start(move || VfsAudioFiles::new(files), exe)
            .map_err(|e| log::warn!("no sound: {e}"))
            .ok()?;
        let events = Table::load(fs, "SoundEvent");
        let kits = load_kits(fs).unwrap_or_default();
        let mut volumes = Vec::new();
        let mut health = None;
        let [mut first_loading, mut ghost] = [Kit::default(); 2];
        let mut movie_states = [None; 2];
        let mut cinematic_events = [[0; 2]; 2];
        let mut zone_contexts = HashMap::new();
        if let Some(contexts) = Table::load(fs, "SoundContext") {
            if let Some(parameters) = Table::load(fs, "SoundParameter") {
                volumes = (VOLUMES.iter())
                    .filter_map(|(name, context)| {
                        Some((*name, parameters.get(contexts.get(*context, "eventId")?, "hash")?))
                    })
                    .collect();
            }
            health = Table::load(fs, "SoundParameter").and_then(|p| p.get(contexts.get(HEALTH_CONTEXT, "eventId")?, "hash"));
            // Rows of type 3: a `SoundStates` ID.
            if let Some(states) = Table::load(fs, "SoundStates") {
                movie_states = [SOUND_CONTEXT_STARTED, SOUND_CONTEXT_ENDED].map(|context| {
                    let state = contexts.get(context, "eventId")?;
                    Some((states.get(state, "soundGroupHash")?, states.get(state, "nameHash")?))
                });
            }
            // Rows of type 1: a `SoundEvent` ID.
            let event = |context| contexts.get(context, "eventId").unwrap_or(0);
            cinematic_events = [SOUND_CINEMATIC, SOUND_CAMERA].map(|rows| rows.map(event));
            let kit = |context| kits.kit(contexts.get(context, "eventId").unwrap_or(0));
            [first_loading, ghost] = [FIRST_LOADING_CONTEXT, GHOST_CONTEXT].map(kit);
            let rows = contexts.rows(["type"], [], |[kind], []| kind);
            zone_contexts = rows.iter().filter(|(_, kind)| **kind == 6).map(|(id, _)| (*id, kit(*id))).collect();
        }
        system.set_state(DIFFICULTY_GROUP, NO_DIFFICULTY);
        let seed = std::time::SystemTime::UNIX_EPOCH.elapsed().map_or(1, |t| t.as_nanos() as u64);
        let mut sound = Sound {
            system,
            ui_contexts: Table::load(fs, "SoundUIContext"),
            sound_contexts: Table::load(fs, "SoundContext"),
            events,
            switches: Table::load(fs, "SoundSwitch"),
            health,
            movie_states,
            volumes,
            cinematic_events,
            cinematic: [false; 2],
            cinematic_kit: None,
            voice: Handle::default(),
            kits,
            contexts: zone_contexts,
            first_loading,
            ghost,
            playing: ZoneSound::new(seed),
            kit: Default::default(),
            was_in_world: false,
            in_combat: None,
            difficulty: 0,
            started: Instant::now(),
            muted: false,
            in_background: true,
            focused: true,
        };
        sound.read_settings(cvars);
        Some(sound)
    }

    /// Whether [`Self::read_settings`] reads a console variable.
    pub fn affected_by(name: &str) -> bool {
        let others = [MUTE, PLAY_IN_BACKGROUND].into_iter();
        VOLUMES.iter().map(|v| v.0).chain(others).any(|n| n.eq_ignore_ascii_case(name))
    }

    pub fn read_settings(&mut self, cvars: &ConsoleVariables) {
        for (name, parameter) in &self.volumes {
            if let Some(CVar::Number(volume)) = cvars.borrow().value(name) {
                self.system.set_parameter(*parameter, *volume as f32);
            }
        }
        self.muted = flag(cvars, MUTE, false);
        self.in_background = flag(cvars, PLAY_IN_BACKGROUND, true);
        self.update_silence();
    }

    /// A full-screen movie came up or is gone (`FUN_140051cc0`): what the music does then is its banks' business.
    pub fn set_movie(&self, playing: bool) {
        if let Some((group, state)) = self.movie_states[usize::from(!playing)] {
            self.system.set_state(group, state);
        }
    }

    /// What plays the movies' sound.
    pub fn streams(&self) -> StreamOpener {
        self.system.streams()
    }

    /// The window got or lost the focus.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        self.update_silence();
    }

    /// **PROVISIONAL**: how the client silences itself is not traced; here everything plays on unheard.
    fn update_silence(&self) {
        self.system.set_silent(self.muted || !(self.focused || self.in_background));
    }

    /// Play the music and ambience of where the player is. Called every frame.
    ///
    /// **PROVISIONAL**: of the client's layers of kits only the zone's and the dead player's are there. Housing music,
    /// client events, soldier holdouts and visual effects have theirs too.
    pub fn set_place(&mut self, place: Place) {
        let before = self.kit;
        match place {
            Place::PreGame(context) => {
                self.was_in_world = false;
                // A row that names no kit is silent (`FUN_1400518a0`).
                self.kit = (self.contexts.get(&context).copied().unwrap_or_default(), false);
            }
            Place::Loading if !self.was_in_world => self.kit = (self.first_loading, false),
            // Going from one world to another, what was playing goes on (`FUN_14003dea0`).
            Place::Loading => {}
            Place::World(here) => {
                self.was_in_world = true;
                let zone = here.zone.map_or(Kit::default(), |zone| self.kits.of_zone(zone));
                let kit = if here.dead && here.zone.is_some() { self.ghost.over(zone) } else { zone };
                // **PROVISIONAL**: a visual effect's layer is taken to be over them all.
                let kit = self.cinematic_kit.map_or(kit, |id| self.kits.kit(id).over(kit));
                // **PROVISIONAL**: day until the server says what time it is.
                self.kit = (kit, here.time_of_day.is_some_and(|time| !DAYTIME.contains(&time)));
                if self.in_combat.replace(here.in_combat) != Some(here.in_combat) {
                    log::debug!(target: "sound", "in combat: {}", here.in_combat);
                    self.system.set_state(COMBAT_GROUP, if here.in_combat { IN_COMBAT } else { OUT_OF_COMBAT });
                }
                let difficulty = here.difficulty.map_or(0, |now| now.max(self.difficulty));
                if difficulty != self.difficulty {
                    log::debug!(target: "sound", "combat difficulty: {difficulty}");
                    self.difficulty = difficulty;
                    self.system.set_state(DIFFICULTY_GROUP, difficulty_state(difficulty));
                }
            }
        }
        if self.kit != before {
            log::debug!(target: "sound", "{place:?}: {:?}", self.kit);
        }
        let now = self.started.elapsed().as_millis() as u64;
        let mut events = Events { system: &self.system, table: self.events.as_ref() };
        self.playing.update(&self.kit.0, self.kit.1, now, &mut events);
    }

    /// Follow a cinematic (`FUN_1406139c0`): what mutes the world for it and gives it back, its music and its voices.
    pub fn play_cinematic(&mut self, now: CinematicSound) {
        let mut events = Events { system: &self.system, table: self.events.as_ref() };
        let is = [now.on, now.camera];
        for (i, was) in self.cinematic.iter_mut().enumerate() {
            if std::mem::replace(was, is[i]) != is[i] {
                match self.cinematic_events[i][usize::from(!is[i])] {
                    0 => {}
                    event => drop(events.post(event, UI)),
                }
            }
        }
        for voice in now.voices {
            events.stop(&self.voice, 0);
            self.voice = if voice == 0 { Handle::default() } else { events.post(voice, UI) };
        }
        self.cinematic_kit = now.kit;
    }

    /// Place the units and play what they ask for. Called every frame in the world.
    pub fn play_units(&mut self, audio: UnitAudio) {
        let places: HashMap<u32, Heard> =
            audio.places.iter().map(|&(unit, at)| (unit, audio.listener.place(at))).collect();
        let missiles = audio.missiles.iter().map(|&(missile, at)| (MISSILES | missile as u64, audio.listener.place(at)));
        let units = places.iter().map(|(&unit, &place)| (UNITS | unit as u64, place));
        self.system.set_places(units.chain(missiles).collect());
        for command in audio.commands {
            match command {
                UnitSoundCommand::Switch { unit, switch } => {
                    let group = self.switches.as_ref().and_then(|t| Some((t.get(switch, "groupHash")?, t.get(switch, "nameHash")?)));
                    if let Some((group, value)) = group {
                        self.system.set_switch(UNITS | unit as u64, group, value);
                    }
                }
                UnitSoundCommand::Health { unit, value } => {
                    if let Some(parameter) = self.health {
                        self.system.set_object_parameter(UNITS | unit as u64, parameter, value);
                    }
                }
                UnitSoundCommand::Post { unit, event, culled } => {
                    // `FUN_140340210`: one with a radius is not started from beyond it.
                    let radius = self.events.as_ref().and_then(|t| {
                        Some(t.0.get_single(t.0.record_for_id(event)?, t.0.field_index("radius")?))
                    });
                    let distance = places.get(&unit).map_or(0.0, |p| p.distance);
                    if culled && radius.is_some_and(|r| r > 0.0 && distance > r) {
                        continue;
                    }
                    let mut events = Events { system: &self.system, table: self.events.as_ref() };
                    events.post(event, UNITS | unit as u64);
                }
                UnitSoundCommand::Gone { unit } => self.system.forget(UNITS | unit as u64, GONE_FADE_MS),
                UnitSoundCommand::MissilePost { missile, event } => {
                    let mut events = Events { system: &self.system, table: self.events.as_ref() };
                    events.post(event, MISSILES | missile as u64);
                }
                UnitSoundCommand::MissileGone { missile } => self.system.forget(MISSILES | missile as u64, GONE_FADE_MS),
            }
        }
    }

    /// Play what an addon asked for.
    pub fn play_request(&self, request: SoundRequest) {
        match request {
            SoundRequest::UiContext(id) => {
                // FUN_1401218f0: the context's event, when there is one.
                let event = u32::try_from(id).ok().and_then(|id| {
                    let event = self.ui_contexts.as_ref()?.get(id, "soundEventId")?;
                    self.events.as_ref()?.get(event, "hash")
                });
                log::debug!(target: "sound", "UI sound {id}: event {event:?}");
                if let Some(event) = event {
                    self.system.post(event, UI);
                }
            }
            SoundRequest::Context(id) => {
                // FUN_140051af0: only a row that names an event (type 1) sounds.
                let event = self.sound_contexts.as_ref().and_then(|t| {
                    (t.get(id, "type")? == 1).then(|| t.get(id, "eventId"))?.filter(|&e| e != 0)
                });
                let event = event.and_then(|e| self.events.as_ref()?.get(e, "hash"));
                log::debug!(target: "sound", "sound context {id}: event {event:?}");
                if let Some(event) = event {
                    self.system.post(event, UI);
                }
            }
            SoundRequest::File(path) => log::debug!(target: "sound", "not played yet: {path}"),
        }
    }
}

fn flag(cvars: &ConsoleVariables, name: &str, default: bool) -> bool {
    match cvars.borrow().value(name) {
        Some(CVar::Bool(b)) => *b,
        Some(CVar::Number(n)) => *n != 0.0,
        _ => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn difficulties_share_a_state_by_twos() {
        let states: Vec<u32> = (0..=10).map(difficulty_state).collect();
        assert_eq!((states[0], states[10]), (NO_DIFFICULTY, NO_DIFFICULTY));
        assert!((1..9).step_by(2).all(|n| states[n] == states[n + 1] && states[n] != states[n + 2]));
        assert_eq!(states[9], 1_220_746_149);
    }

    #[test]
    fn every_setting_is_a_console_variable() {
        let cvars = openstar_lua::new_console_variables();
        for (name, _) in VOLUMES {
            assert!(matches!(cvars.borrow().value(name), Some(CVar::Number(n)) if (0.0..=1.0).contains(n)), "{name}");
            assert!(Sound::affected_by(name));
        }
        assert!(!flag(&cvars, MUTE, true) && flag(&cvars, PLAY_IN_BACKGROUND, false));
        assert!(Sound::affected_by("Sound.Mute") && !Sound::affected_by("ppp.gamma"));
    }
}
