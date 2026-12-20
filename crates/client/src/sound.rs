//! What the client plays: the PreGame screens' music and the addons' `Sound.Play`, at the Options screen's volumes
//! (`spec/rules/audio.md`). The sounds themselves are `openstar-audio`'s business; here table rows become its events.
//!
//! Not there yet: the zones' music and ambience, creatures, spells and voices, and `Sound.PlayFile`.

use std::sync::Arc;

use openstar_audio::{AudioSystem, Codebooks, VfsAudioFiles};
use openstar_lua::{CVar, ConsoleVariables, SoundRequest};
use openstar_vfs::tbl::Tbl;
use openstar_vfs::FileSystem;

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

/// The `SoundContext` row of the PreGame screens (`FUN_1400338f0`). It is of type 6: a `SoundZoneKit` ID.
const PREGAME_CONTEXT: u32 = 8;

/// The game objects sounds are posted on, so that stopping one's sounds leaves the others alone.
const MUSIC: u64 = 1;
const UI: u64 = 2;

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
}

/// The PreGame music's events, by their hashes.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Music {
    mood: Option<u32>,
    start: Option<u32>,
    stop: Option<u32>,
}

pub struct Sound {
    system: AudioSystem,
    ui_contexts: Option<Table>,
    events: Option<Table>,
    /// Each volume setting with its game parameter's hash.
    volumes: Vec<(&'static str, u32)>,
    music: Music,
    music_on: bool,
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
        let (mut volumes, mut music) = (Vec::new(), Music::default());
        if let Some(contexts) = Table::load(fs, "SoundContext") {
            if let Some(parameters) = Table::load(fs, "SoundParameter") {
                volumes = (VOLUMES.iter())
                    .filter_map(|(name, context)| {
                        Some((*name, parameters.get(contexts.get(*context, "eventId")?, "hash")?))
                    })
                    .collect();
            }
            let kits = Table::load(fs, "SoundZoneKit").zip(Table::load(fs, "SoundMusicSet"));
            if let (Some(kit), Some((kits, sets)), Some(events)) =
                (contexts.get(PREGAME_CONTEXT, "eventId"), kits, &events)
            {
                let hash = |event: Option<u32>| events.get(event?, "hash");
                let set = |column| hash(sets.get(kits.get(kit, "soundMusicSetId")?, column));
                music = Music {
                    mood: hash(kits.get(kit, "soundEventIdMusicMood")),
                    start: set("soundEventIdStart"),
                    stop: set("soundEventIdStop"),
                };
            }
        }
        let mut sound = Sound {
            system,
            ui_contexts: Table::load(fs, "SoundUIContext"),
            events,
            volumes,
            music,
            music_on: false,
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

    /// The window got or lost the focus.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        self.update_silence();
    }

    /// **PROVISIONAL**: how the client silences itself is not traced; here everything plays on unheard.
    fn update_silence(&self) {
        self.system.set_silent(self.muted || !(self.focused || self.in_background));
    }

    /// Play the PreGame screens' music, or stop it on the way into the world. Called every frame.
    ///
    /// **PROVISIONAL**: the music starts over when it ends. Its set has no restart delay and no flags, and what the
    /// client does with those is not traced.
    pub fn set_pregame_music(&mut self, on: bool) {
        if std::mem::replace(&mut self.music_on, on) == on {
            return;
        }
        let post = |event: Option<u32>| event.into_iter().for_each(|e| self.system.post(e, MUSIC));
        if on {
            post(self.music.mood);
            post(self.music.start);
            self.system.set_repeat(MUSIC, self.music.start);
        } else {
            self.system.set_repeat(MUSIC, None);
            post(self.music.stop);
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
