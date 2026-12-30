//! What the client plays: the music and ambience of the PreGame screens and the world's zones (`zone_sound.rs`), and the
//! addons' `Sound.Play`, at the Options screen's volumes, and the units' sounds (`unit_sound.rs`), from where they
//! are (`spec/rules/audio.md`). The sounds themselves are `openstar-audio`'s business; here table rows become its
//! events.
//!
//! Not there yet: the zones' reverb, and `Sound.PlayFile`.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::Instant;

use openstar_audio::{AudioSystem, Codebooks, Handle, StreamOpener, VfsAudioFiles};
use openstar_audio::Place as Heard;
use openstar_lua::sound::Speaker;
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

/// The `SoundContext` rows, of type 1, for a loading screen that comes up (`0x1400363c8`) and one that goes
/// (`FUN_1400340c0`, `FUN_1404d5940`): the rest is quieter under it.
const LOADING_CONTEXTS: [u32; 2] = [0x7f, 0x80];
/// The same for a player that is not dead and one that is (`0x14061521b`, `world + 0x79d4`), posted as it changes and
/// first of all.
const DEATH_CONTEXTS: [u32; 2] = [0x52, 0x51];
/// The same for the start and the end of a voice on the communicator (`FUN_140712ce0`).
const COMMUNICATOR_CONTEXTS: [u32; 2] = [0x69, 0x6a];
/// How long after one voice the next starts, in milliseconds. **PROVISIONAL**: the queue they wait in
/// (`DAT_140c65a28`) has it at `+0x98`, whose value was not read; it is 510 to 530 in the real-client capture of
/// 2026-12-25.
const VOICE_GAP: u64 = 500;
/// A voice that waited longer is dropped (`PlayerNotificationType` 2, `lifetimeMs`).
const VOICE_LIFETIME: u64 = 5000;

/// The state groups the zones' music changes with, as `FUN_1406139c0` sets them: whether the player is in combat, and
/// how hard the fight is.
const COMBAT_GROUP: u32 = 3_782_024_871;
const IN_COMBAT: u32 = 3_189_526_517;
const OUT_OF_COMBAT: u32 = 1_133_636_385;
const DIFFICULTY_GROUP: u32 = 1_687_897_867;
const NO_DIFFICULTY: u32 = 1_820_468_361;

/// The `SoundContext` rows, of type 3, for the player's faction (`0x140613f11`): what a housing zone's music goes by.
const DOMINION_CONTEXT: u32 = 0x8b;
const EXILE_CONTEXT: u32 = 0x8c;
const DOMINION: u32 = 166;
const EXILE: u32 = 167;
/// The same for a silenced client and one that is heard (`FUN_140051e90`): the bus above all others goes down 96 dB.
const SILENT_CONTEXT: u32 = 0xa9;
const HEARD_CONTEXT: u32 = 0xaa;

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
/// The one the voices on the communicator come from.
const COMMUNICATOR: u64 = 4;
/// The units' game objects are this and their id.
const UNITS: u64 = 1 << 32;
/// The missiles' game objects are this and their number (`unit_sound.rs`).
const MISSILES: u64 = 2 << 32;
/// How long what plays on a unit that is gone fades out. **PROVISIONAL**: the client releases the unit's emitter;
/// what that does to its sounds is not traced. 500 ms is what the client's visual effects fade over when the world
/// goes (`FUN_1407199a0`).
const GONE_FADE_MS: u32 = 500;
/// How much farther than its radius a unit's going sound is let go, so that it does not come and go at the edge.
const LOOP_LEEWAY: f32 = 1.1;
/// The `SoundContext` row of the parameter, of type 2, that is 1 on the communicator's game object (`0x14043caaa`): the
/// voices' effect is switched off by it at 0, so of all who speak only the communicator sounds as a radio.
const RADIO_CONTEXT: u32 = 0x68;
/// The `SoundContext` row of the units' health parameter (`FUN_140472f70`), of type 2.
const HEALTH_CONTEXT: u32 = 0x75;
/// The rows of a unit's splash out of the water and into it, of type 1, and of how hard it is, of type 2
/// (`FUN_1405b82a0`).
const SPLASH_CONTEXTS: [u32; 2] = [0xa3, 0xa2];
const SPLASH_FORCE_CONTEXTS: [u32; 2] = [0xa5, 0xa4];
/// The rows posted as the camera comes out of the water and goes under it, which muffle what is heard there.
const WATER_CONTEXTS: [u32; 2] = [0x57, 0x56];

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
        "soundEventIdAmbientUnderwater",
    ];
    let kit = |[parent, zone, inherit, set, intro, mood, day, night, stop, pre_stop, under]: [u32; 11], [wait]: [f32; 1]| {
        let values = Kit {
            music: Some(sets.get(&set).copied().unwrap_or_default()),
            intro: Some(intro),
            intro_wait: Some(wait),
            mood: Some(mood),
            day: Some(day),
            night: Some(night),
            stop: Some(stop),
            pre_stop: Some(pre_stop),
            under: Some(under),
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
            faction: units.player().and_then(|unit| units.get(unit)).map_or(0, |unit| unit.initial_faction),
            time_of_day: units.time_of_day(),
            under_water: session.eye_under_water(),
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
    /// The player's faction of `Faction2.tbl` (`world + 0x1bf0`), 0 while they have no unit.
    pub faction: u32,
    /// Seconds since midnight, `None` when the server has not said.
    pub time_of_day: Option<f32>,
    /// The camera is under water.
    pub under_water: bool,
}

/// When each event was last posted, by its `SoundEvent` ID, in milliseconds. A spell that hits five starts the sound of its
/// hit on each, and one is heard: the effects' and the models' posts carry the flag 0x200000, by which the client leaves out
/// an event posted, on whatever object, no more than 50 ms ago (`0x140346a8e`, the times at `0x140c43cc0`).
#[derive(Default)]
struct Posted(HashMap<u32, u64>);

impl Posted {
    const REPEAT_MS: u64 = 50;

    fn just_now(&self, event: u32, now: u64) -> bool {
        self.0.get(&event).is_some_and(|last| now - last <= Self::REPEAT_MS)
    }

    fn at(&mut self, event: u32, now: u64) {
        self.0.insert(event, now);
    }
}

/// The game objects of the units and missiles that are there. A world's end takes its session with it, and with that
/// what the session had still to say of them, so what is to fall silent then is known here.
#[derive(Default)]
struct Emitters(HashSet<u64>);

impl Emitters {
    fn placed(&mut self, objects: impl Iterator<Item = u64>) {
        self.0.extend(objects);
    }

    fn gone(&mut self, object: u64) {
        self.0.remove(&object);
    }

    /// Every one that is left, which are gone with this.
    fn take_all(&mut self) -> HashSet<u64> {
        std::mem::take(&mut self.0)
    }
}

/// Posts events by their `SoundEvent` IDs.
struct Events<'a> {
    system: &'a AudioSystem,
    table: Option<&'a Table>,
}

impl Poster for Events<'_> {
    /// An event there is no row for has nothing to play.
    fn post(&mut self, event: u32, object: u64) -> Handle {
        let name = |t: &Table| Some(t.0.get_string(t.0.record_for_id(event)?, t.0.field_index("name")?));
        log::debug!(target: "sound", "event {event} ({}) on {object}", self.table.and_then(name).unwrap_or_default());
        let hash = self.table.and_then(|t| t.get(event, "hash"));
        hash.map_or_else(Handle::empty, |hash| self.system.post(hash, object))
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
    /// Those of the splashes, out of the water and into it.
    splash_force: [Option<u32>; 2],
    /// Whether the camera was last under water.
    under_water: bool,
    /// When each event was last posted on a unit or a missile.
    posted: Posted,
    /// The state group and the state of each `SoundContext` row that names one (type 3).
    states: HashMap<u32, (u32, u32)>,
    /// Each volume setting with its game parameter's hash.
    volumes: Vec<(&'static str, u32)>,
    /// The events a cinematic and its camera post as they come and go, whether they are there, its music's kit and what
    /// plays its voice.
    cinematic_events: [[u32; 2]; 2],
    cinematic: [bool; 2],
    cinematic_kit: Option<u32>,
    voice: Handle,
    /// The voices waiting, since when, the one speaking and when the last one was over.
    voices: VecDeque<(Speaker, u32, u64)>,
    speaking: Option<(Speaker, Handle)>,
    /// What plays on the tutorial's channel.
    tutorial: Handle,
    tutorial_plays: bool,
    /// The datacube's sound that plays.
    datacube: Option<Handle>,
    voice_over: u64,
    /// The voice of a call on the communicator was over since the host last asked.
    spam_over: bool,
    /// Whether a loading screen is up, and whether the player is dead, `None` before the world.
    loading: bool,
    dead: Option<bool>,
    /// The sounds the units' models have going on, by unit and their start and stop events, each with its handle while it
    /// is near enough to play.
    loops: HashMap<(u32, u32, u32), Option<Handle>>,
    emitters: Emitters,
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
    faction: u32,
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
        let (mut health, mut radio) = (None, None);
        let mut splash_force = [None; 2];
        let [mut first_loading, mut ghost] = [Kit::default(); 2];
        let mut context_states = HashMap::new();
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
            if let Some(parameters) = Table::load(fs, "SoundParameter") {
                [health, radio] = [HEALTH_CONTEXT, RADIO_CONTEXT].map(|c| parameters.get(contexts.get(c, "eventId")?, "hash"));
                splash_force = SPLASH_FORCE_CONTEXTS.map(|c| parameters.get(contexts.get(c, "eventId")?, "hash"));
            }
            // Rows of type 3: a `SoundStates` ID.
            if let Some(states) = Table::load(fs, "SoundStates") {
                let rows = contexts.rows(["type", "eventId"], [], |row, []| row);
                let state = |id| Some((states.get(id, "soundGroupHash")?, states.get(id, "nameHash")?));
                let rows = rows.iter().filter(|(_, row)| row[0] == 3);
                context_states = rows.filter_map(|(context, row)| Some((*context, state(row[1])?))).collect();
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
        if let Some(radio) = radio {
            system.set_object_parameter(COMMUNICATOR, radio, 1.0);
        }
        let seed = std::time::SystemTime::UNIX_EPOCH.elapsed().map_or(1, |t| t.as_nanos() as u64);
        let mut sound = Sound {
            system,
            ui_contexts: Table::load(fs, "SoundUIContext"),
            sound_contexts: Table::load(fs, "SoundContext"),
            events,
            switches: Table::load(fs, "SoundSwitch"),
            health,
            splash_force,
            under_water: false,
            posted: Posted::default(),
            states: context_states,
            volumes,
            cinematic_events,
            cinematic: [false; 2],
            cinematic_kit: None,
            voice: Handle::default(),
            voices: VecDeque::new(),
            speaking: None,
            tutorial: Handle::default(),
            datacube: None,
            tutorial_plays: false,
            voice_over: 0,
            spam_over: false,
            loading: false,
            dead: None,
            loops: HashMap::new(),
            emitters: Emitters::default(),
            kits,
            contexts: zone_contexts,
            first_loading,
            ghost,
            playing: ZoneSound::new(seed),
            kit: Default::default(),
            was_in_world: false,
            in_combat: None,
            faction: 0,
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
        self.set_context_state(if playing { SOUND_CONTEXT_STARTED } else { SOUND_CONTEXT_ENDED });
    }

    /// Set the state a `SoundContext` row names (`FUN_140051cc0`).
    fn set_context_state(&self, context: u32) {
        if let Some(&(group, state)) = self.states.get(&context) {
            log::debug!(target: "sound", "sound context {context:#x}: state {state} of group {group}");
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

    /// `FUN_140051e90`: everything plays on unheard while muted, or in the background without the setting for it.
    fn update_silence(&self) {
        let silent = self.muted || !(self.focused || self.in_background);
        self.set_context_state(if silent { SILENT_CONTEXT } else { HEARD_CONTEXT });
        self.system.set_silent(silent);
    }

    /// Play the music and ambience of where the player is. Called every frame.
    ///
    /// **PROVISIONAL**: of the client's layers of kits only the zone's and the dead player's are there. Housing music,
    /// client events, soldier holdouts and visual effects have theirs too.
    pub fn set_place(&mut self, place: Place) {
        let before = self.kit;
        let loading = matches!(place, Place::Loading);
        if std::mem::replace(&mut self.loading, loading) != loading {
            self.play_context(LOADING_CONTEXTS[usize::from(!loading)], UI);
        }
        match place {
            Place::PreGame(context) => {
                self.was_in_world = false;
                self.dead = None;
                // A row that names no kit is silent (`FUN_1400518a0`).
                self.kit = (self.contexts.get(&context).copied().unwrap_or_default(), false);
            }
            Place::Loading if !self.was_in_world => self.kit = (self.first_loading, false),
            // Going from one world to another, what was playing goes on (`FUN_14003dea0`).
            Place::Loading => {}
            Place::World(here) => {
                self.was_in_world = true;
                if self.dead.replace(here.dead) != Some(here.dead) {
                    self.play_context(DEATH_CONTEXTS[usize::from(here.dead)], UI);
                }
                let zone = here.zone.map_or(Kit::default(), |zone| self.kits.of_zone(zone));
                let kit = if here.dead && here.zone.is_some() { self.ghost.over(zone) } else { zone };
                // **PROVISIONAL**: a visual effect's layer is taken to be over them all.
                let kit = self.cinematic_kit.map_or(kit, |id| self.kits.kit(id).over(kit));
                let kit = if here.under_water { kit.under_water() } else { kit };
                // **PROVISIONAL**: day until the server says what time it is.
                self.kit = (kit, here.time_of_day.is_some_and(|time| !DAYTIME.contains(&time)));
                if self.in_combat.replace(here.in_combat) != Some(here.in_combat) {
                    log::debug!(target: "sound", "in combat: {}", here.in_combat);
                    self.system.set_state(COMBAT_GROUP, if here.in_combat { IN_COMBAT } else { OUT_OF_COMBAT });
                }
                if std::mem::replace(&mut self.faction, here.faction) != here.faction {
                    match here.faction {
                        DOMINION => self.set_context_state(DOMINION_CONTEXT),
                        EXILE => self.set_context_state(EXILE_CONTEXT),
                        // The last one stays.
                        _ => {}
                    }
                }
                let difficulty = here.difficulty.map_or(0, |now| now.max(self.difficulty));
                if difficulty != self.difficulty {
                    log::debug!(target: "sound", "combat difficulty: {difficulty}");
                    self.difficulty = difficulty;
                    self.system.set_state(DIFFICULTY_GROUP, difficulty_state(difficulty));
                }
            }
        }
        // On the way out of a world the last word is that the camera is out of the water.
        let under_water = matches!(place, Place::World(here) if here.under_water);
        if std::mem::replace(&mut self.under_water, under_water) != under_water {
            self.play_context(WATER_CONTEXTS[usize::from(under_water)], UI);
        }
        if self.kit != before {
            log::debug!(target: "sound", "{place:?}: {:?}", self.kit);
        }
        let now = self.started.elapsed().as_millis() as u64;
        let mut events = Events { system: &self.system, table: self.events.as_ref() };
        self.playing.update(&self.kit.0, self.kit.1, now, &mut events);
        self.play_voices(now);
    }

    /// The voices one after the other (`FUN_1404cf990`).
    fn play_voices(&mut self, now: u64) {
        if let Some((speaker, _)) = self.speaking.take_if(|(_, handle)| handle.is_over()) {
            self.voice_over = now;
            if let Speaker::Communicator { spam } = speaker {
                self.play_context(COMMUNICATOR_CONTEXTS[1], COMMUNICATOR);
                self.spam_over |= spam;
            }
        }
        while self.speaking.is_none() && (self.voice_over == 0 || now >= self.voice_over + VOICE_GAP) {
            let Some((speaker, event, since)) = self.voices.pop_front() else { return };
            if now > since + VOICE_LIFETIME {
                self.spam_over |= speaker == Speaker::Communicator { spam: true };
                continue;
            }
            let object = match speaker {
                Speaker::Unit(unit) => UNITS | unit as u64,
                Speaker::Communicator { .. } => {
                    self.play_context(COMMUNICATOR_CONTEXTS[0], COMMUNICATOR);
                    COMMUNICATOR
                }
            };
            let mut events = Events { system: &self.system, table: self.events.as_ref() };
            self.speaking = Some((speaker, events.post(event, object)));
        }
    }

    /// Whether what played on the tutorial's channel came to its end since the last call.
    pub fn take_tutorial_over(&mut self) -> bool {
        let over = self.tutorial_plays && self.tutorial.is_over();
        self.tutorial_plays &= !over;
        over
    }

    /// Whether the voice of a call on the communicator was over since the last call.
    pub fn take_spam_over(&mut self) -> bool {
        std::mem::take(&mut self.spam_over)
    }

    /// Whether a datacube's sound was over since the last call.
    pub fn take_datacube_over(&mut self) -> bool {
        self.datacube.take_if(|handle| handle.is_over()).is_some()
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

    /// The world is left, for another or for the PreGame screens: what plays on its units and missiles fades out.
    pub fn leave_world(&mut self) {
        self.loops.clear();
        for object in self.emitters.take_all() {
            self.system.forget(object, GONE_FADE_MS);
        }
    }

    /// Place the units and play what they ask for. Called every frame in the world.
    pub fn play_units(&mut self, audio: UnitAudio) {
        let places: HashMap<u32, Heard> =
            audio.places.iter().map(|&(unit, at)| (unit, audio.listener.place(at))).collect();
        let missiles = audio.missiles.iter().map(|&(missile, at)| (MISSILES | missile as u64, audio.listener.place(at)));
        let units = places.iter().map(|(&unit, &place)| (UNITS | unit as u64, place));
        let placed: Vec<(u64, Heard)> = units.chain(missiles).collect();
        self.emitters.placed(placed.iter().map(|p| p.0));
        self.system.set_places(placed);
        let now = self.started.elapsed().as_millis() as u64;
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
                UnitSoundCommand::Splash { unit, enters, force } => {
                    let (way, object) = (usize::from(enters), UNITS | unit as u64);
                    if let Some(parameter) = self.splash_force[way] {
                        self.system.set_object_parameter(object, parameter, force);
                    }
                    self.play_context(SPLASH_CONTEXTS[way], object);
                }
                UnitSoundCommand::Post { unit, event, culled } => {
                    // `FUN_140340210`: one with a radius is not started from beyond it.
                    let distance = places.get(&unit).map_or(0.0, |p| p.distance);
                    if culled && distance > self.radius(event) {
                        continue;
                    }
                    if culled && !self.repeats(event) && self.posted.just_now(event, now) {
                        log::debug!(target: "sound", "event {event} on {unit}: just posted");
                        continue;
                    }
                    self.posted.at(event, now);
                    let mut events = Events { system: &self.system, table: self.events.as_ref() };
                    events.post(event, UNITS | unit as u64);
                }
                UnitSoundCommand::Loop { unit, start, stop } => {
                    self.loops.insert((unit, start, stop), None);
                }
                UnitSoundCommand::EndLoop { unit, start, stop } => {
                    if let Some(Some(handle)) = self.loops.remove(&(unit, start, stop)) {
                        self.end_loop(unit, stop, &handle);
                    }
                }
                UnitSoundCommand::Gone { unit } => {
                    self.loops.retain(|l, _| l.0 != unit);
                    self.emitters.gone(UNITS | unit as u64);
                    self.system.forget(UNITS | unit as u64, GONE_FADE_MS);
                }
                UnitSoundCommand::MissilePost { missile, event } => {
                    self.posted.at(event, now);
                    let mut events = Events { system: &self.system, table: self.events.as_ref() };
                    events.post(event, MISSILES | missile as u64);
                }
                UnitSoundCommand::MissileGone { missile } => {
                    self.emitters.gone(MISSILES | missile as u64);
                    self.system.forget(MISSILES | missile as u64, GONE_FADE_MS);
                }
            }
        }
        // **PROVISIONAL**: what the client does with one that is out of its radius when it starts, or goes out of it, is not
        // traced. Here it plays while it is within.
        let mut loops = std::mem::take(&mut self.loops);
        for (&(unit, start, stop), playing) in &mut loops {
            let distance = places.get(&unit).map_or(0.0, |p| p.distance);
            match playing {
                Some(handle) if distance > self.radius(start) * LOOP_LEEWAY => {
                    self.end_loop(unit, stop, handle);
                    *playing = None;
                }
                None if distance <= self.radius(start) => {
                    let mut events = Events { system: &self.system, table: self.events.as_ref() };
                    *playing = Some(events.post(start, UNITS | unit as u64));
                }
                _ => {}
            }
        }
        self.loops = loops;
    }

    /// Whether an event may be posted again at once (`SoundEvent.flags` 0x40000, `0x1407190ee`).
    fn repeats(&self, event: u32) -> bool {
        self.events.as_ref().and_then(|t| t.get(event, "flags")).unwrap_or(0) & 0x4_0000 != 0
    }

    /// How far off an event is started from, in metres (`SoundEvent.radius`, 0 for any distance).
    fn radius(&self, event: u32) -> f32 {
        let radius = self.events.as_ref().and_then(|t| {
            Some(t.0.get_single(t.0.record_for_id(event)?, t.0.field_index("radius")?))
        });
        radius.filter(|r| *r > 0.0).unwrap_or(f32::INFINITY)
    }

    /// End a sound of a unit's model, by its stop event or, with none, a fade.
    fn end_loop(&self, unit: u32, stop: u32, handle: &Handle) {
        let mut events = Events { system: &self.system, table: self.events.as_ref() };
        match stop {
            0 => events.stop(handle, GONE_FADE_MS),
            stop => drop(events.post(stop, UNITS | unit as u64)),
        }
    }

    /// Play what an addon asked for.
    pub fn play_request(&mut self, request: SoundRequest) {
        match request {
            SoundRequest::Tutorial(event) => {
                let mut events = Events { system: &self.system, table: self.events.as_ref() };
                events.stop(&self.tutorial, 0);
                self.tutorial = event.map_or_else(Handle::default, |e| events.post(e, UI));
                self.tutorial_plays = event.is_some();
            }
            SoundRequest::Event(event) => {
                let mut events = Events { system: &self.system, table: self.events.as_ref() };
                drop(events.post(event, UI));
            }
            SoundRequest::Datacube(event) => {
                let mut events = Events { system: &self.system, table: self.events.as_ref() };
                if let Some(playing) = &self.datacube {
                    events.stop(playing, 0);
                }
                // One that is only stopped is over when the frame asks.
                if let Some(event) = event {
                    self.datacube = Some(events.post(event, UI));
                }
            }
            SoundRequest::Voice { speaker, event } => {
                self.voices.push_back((speaker, event, self.started.elapsed().as_millis() as u64));
            }
            SoundRequest::Named(name) => {
                let row = self.ui_contexts.as_ref().and_then(|t| {
                    let field = t.0.field_index("luaVariableName")?;
                    let row = (0..t.0.record_count()).find(|&r| t.0.get_string(r, field).eq_ignore_ascii_case(&name))?;
                    Some(t.0.get_uint(row, 0))
                });
                log::debug!(target: "sound", "a window's sound: {name}");
                if let Some(id) = row {
                    self.play_request(SoundRequest::UiContext(id as i32));
                }
            }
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
            SoundRequest::Context(id) => self.play_context(id, UI),
            SoundRequest::File(path) => log::debug!(target: "sound", "not played yet: {path}"),
        }
    }

    /// `FUN_140051af0`: the event of a `SoundContext` row that names one (type 1).
    fn play_context(&self, id: u32, object: u64) {
        let row = self.sound_contexts.as_ref();
        let event = row.and_then(|t| (t.get(id, "type")? == 1).then(|| t.get(id, "eventId"))?);
        log::debug!(target: "sound", "sound context {id:#x}: event {event:?}");
        if let Some(event) = event {
            Events { system: &self.system, table: self.events.as_ref() }.post(event, object);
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
    fn an_event_is_not_posted_twice_in_a_moment() {
        let mut posted = Posted::default();
        assert!(!posted.just_now(7148, 1000));
        posted.at(7148, 1000);
        // As a capture has them: one for the targets of a frame, and the next 63 ms later.
        assert!(posted.just_now(7148, 1000) && posted.just_now(7148, 1050) && !posted.just_now(43868, 1000));
        assert!(!posted.just_now(7148, 1051));
    }

    #[test]
    fn what_is_still_there_goes_with_the_world() {
        let mut emitters = Emitters::default();
        emitters.placed([UNITS | 7, UNITS | 8, MISSILES | 7].into_iter());
        emitters.placed([UNITS | 7, UNITS | 8].into_iter());
        emitters.gone(UNITS | 8);
        assert_eq!(emitters.take_all(), HashSet::from([UNITS | 7, MISSILES | 7]));
        assert!(emitters.take_all().is_empty());
    }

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
