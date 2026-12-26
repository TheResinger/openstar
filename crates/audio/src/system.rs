//! The threads around the engine: one mixes and keeps the device fed, one reads banks and media.

use std::collections::{HashMap, VecDeque};
use std::io::{Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::bank::Bank;
use crate::codebooks::Codebooks;
use crate::decoder::Media;
use crate::engine::{Engine, Handle, MediaRef, RATE};
use crate::files::AudioFiles;
use crate::hash_name;
use crate::output::{Output, Resampler};
use crate::place::Place;
use crate::stream::Stream;

/// The banks with the objects: the buses and settings, the events with their actions, and what those play.
pub const OBJECT_BANKS: [&str; 5] = ["Init", "Events", "Structure_SFX", "Structure_Music", "Structure_Voice"];

/// How far ahead of the device is mixed, in milliseconds: enough for a late wake-up, little enough not to be heard.
pub const AHEAD_MS: usize = 60;
/// Frames mixed at a time, so that media asked for on the way arrives soon after.
const CHUNK: usize = 256;
const POLL: Duration = Duration::from_millis(5);
/// How long after a failure to open the device it is tried again.
const RETRY: Duration = Duration::from_secs(2);
/// Banks kept by the loader for the next media out of them.
const KEPT_BANKS: usize = 4;

enum Command {
    Loaded(Box<Engine>),
    Supply(MediaRef, Option<Media>),
    Post(Handle, u32, u64),
    Stop(Handle, u32),
    State(u32, u32),
    Parameter(u32, f32),
    ObjectParameter(u64, u32, f32),
    Places(Vec<(u64, Place)>),
    Switch(u64, u32, u32),
    Forget(u64, u32),
    Silence(bool),
    Stream(Stream),
    Quit,
}

/// The running sound system. Nothing here blocks or fails: without a device or files there is only silence.
pub struct AudioSystem {
    commands: Sender<Command>,
}

impl AudioSystem {
    /// Start the threads. `files` is made on the loader's thread, and `exe` is the client's executable, which has what
    /// Vorbis is decoded with ([`Codebooks::find_exe`]).
    pub fn start<F: AudioFiles + 'static>(
        files: impl FnOnce() -> F + Send + 'static,
        exe: Option<PathBuf>,
    ) -> std::io::Result<AudioSystem> {
        let (commands, received) = channel();
        let (requests, requested) = channel();
        let supplies = commands.clone();
        std::thread::Builder::new().name("audio loader".into()).spawn(move || {
            let files = files();
            let seed = std::time::SystemTime::UNIX_EPOCH.elapsed().map_or(1, |t| t.as_nanos() as u64);
            let engine = load_engine(&files, exe.as_deref(), seed);
            if supplies.send(Command::Loaded(Box::new(engine))).is_ok() {
                serve_media(&files, &requested, &supplies);
            }
        })?;
        std::thread::Builder::new().name("audio".into()).spawn(move || mix(&received, &requests))?;
        Ok(AudioSystem { commands })
    }

    fn send(&self, command: Command) {
        // The thread only ends with us, or by a panic that was logged.
        let _ = self.commands.send(command);
    }

    /// Run an event (its name's hash) on a game object. The handle tells when all it started is over.
    pub fn post(&self, event: u32, object: u64) -> Handle {
        let handle = Handle::default();
        self.send(Command::Post(handle.clone(), event, object));
        handle
    }

    /// Fade out what an event started, over some milliseconds.
    pub fn stop(&self, handle: &Handle, fade_ms: u32) {
        self.send(Command::Stop(handle.clone(), fade_ms));
    }

    /// Set a state group to a state, by their IDs.
    pub fn set_state(&self, group: u32, state: u32) {
        self.send(Command::State(group, state));
    }

    /// Set a game parameter by its ID.
    pub fn set_parameter(&self, id: u32, value: f32) {
        self.send(Command::Parameter(id, value));
    }

    /// Set a game parameter by its ID for what plays on one game object.
    pub fn set_object_parameter(&self, object: u64, id: u32, value: f32) {
        self.send(Command::ObjectParameter(object, id, value));
    }

    /// Say where some game objects are.
    pub fn set_places(&self, places: Vec<(u64, Place)>) {
        self.send(Command::Places(places));
    }

    /// Set a switch group to a switch, by their IDs, for what starts on a game object from now on.
    pub fn set_switch(&self, object: u64, group: u32, switch: u32) {
        self.send(Command::Switch(object, group, switch));
    }

    /// A game object is gone: what plays on it fades out over some milliseconds.
    pub fn forget(&self, object: u64, fade_ms: u32) {
        self.send(Command::Forget(object, fade_ms));
    }

    /// What plays samples that are not the banks'.
    pub fn streams(&self) -> StreamOpener {
        StreamOpener(self.commands.clone())
    }

    /// Play the streams on without being heard, or be heard again. What events play is silenced by a state of theirs.
    pub fn set_silent(&self, silent: bool) {
        self.send(Command::Silence(silent));
    }
}

/// Opens streams, from any thread and for as long as it is kept.
#[derive(Clone)]
pub struct StreamOpener(Sender<Command>);

impl StreamOpener {
    /// A stream for samples of `channels` channels (1 or 2) at `rate` a second, held until it is told to go on. The
    /// mixer plays it until it is dropped.
    pub fn open(&self, rate: u32, channels: u16) -> Stream {
        let stream = Stream::new(rate, channels);
        let _ = self.0.send(Command::Stream(stream.clone()));
        stream
    }
}

impl Drop for AudioSystem {
    fn drop(&mut self) {
        self.send(Command::Quit);
    }
}

/// An engine with the client's objects and codebooks, as far as they are there.
pub fn load_engine(files: &dyn AudioFiles, exe: Option<&std::path::Path>, seed: u64) -> Engine {
    let start = Instant::now();
    let mut engine = Engine::new(seed);
    for name in OBJECT_BANKS {
        let Some(bytes) = files.bank(hash_name(name)) else {
            log::warn!("no sound bank {name}");
            continue;
        };
        match Bank::parse(&bytes) {
            Ok(bank) => engine.load(bank),
            Err(e) => log::warn!("sound bank {name}: {e}"),
        }
    }
    let codebooks = exe.map(|exe| {
        let bytes = std::fs::read(exe).map_err(|e| e.to_string())?;
        Codebooks::from_exe(&bytes).map_err(|e| e.to_string())
    });
    match codebooks {
        Some(Ok(codebooks)) => engine.set_codebooks(Arc::new(codebooks)),
        Some(Err(e)) => log::warn!("no music or other Vorbis sound: {}: {e}", exe.unwrap_or("".as_ref()).display()),
        None => log::warn!("no music or other Vorbis sound: WildStar64.exe not found (OPENSTAR_CLIENT_EXE sets its path)"),
    }
    log::info!("sound objects loaded in {:.2} s", start.elapsed().as_secs_f32());
    engine
}

/// Reads media, from its own file or out of a bank.
pub struct MediaLoader<'a> {
    files: &'a dyn AudioFiles,
    /// The last banks read, newest first.
    banks: VecDeque<BankMedia>,
}

struct BankMedia {
    id: u32,
    file: Vec<u8>,
    /// Media ID to its range of the file.
    index: HashMap<u32, std::ops::Range<usize>>,
}

impl<'a> MediaLoader<'a> {
    pub fn new(files: &'a dyn AudioFiles) -> Self {
        MediaLoader { files, banks: VecDeque::new() }
    }

    pub fn load(&mut self, media: MediaRef) -> Option<Media> {
        if media.bank == 0 {
            return self.files.media(media.id).map(Media::whole);
        }
        match self.banks.iter().position(|b| b.id == media.bank) {
            Some(i) => {
                let bank = self.banks.remove(i)?;
                self.banks.push_front(bank);
            }
            None => {
                let file = self.files.bank(media.bank)?;
                let bank = Bank::parse(&file).map_err(|e| log::warn!("sound bank {}: {e}", media.bank)).ok()?;
                self.banks.push_front(BankMedia { id: media.bank, file, index: bank.media });
                self.banks.truncate(KEPT_BANKS);
            }
        }
        let bank = self.banks.front()?;
        Some(Media::whole(bank.file.get(bank.index.get(&media.id)?.clone())?.to_vec()))
    }
}

fn serve_media(files: &dyn AudioFiles, requested: &Receiver<MediaRef>, supplies: &Sender<Command>) {
    let mut loader = MediaLoader::new(files);
    while let Ok(media) = requested.recv() {
        let bytes = loader.load(media);
        if bytes.is_none() {
            log::warn!("no media {} (bank {})", media.id, media.bank);
        }
        if supplies.send(Command::Supply(media, bytes)).is_err() {
            return;
        }
    }
}

/// The mixing thread's state, apart from the device.
struct Mixer {
    engine: Option<Box<Engine>>,
    /// What came before the objects were loaded.
    early: Vec<Command>,
    streams: Vec<Stream>,
    silent: bool,
    /// The streams' gain, sliding to 0 or 1 by `silent`.
    gain: f32,
    /// The device's channels ([`Engine::set_channels`]).
    channels: usize,
}

impl Mixer {
    fn new() -> Mixer {
        Mixer { engine: None, early: Vec::new(), streams: Vec::new(), silent: false, gain: 1.0, channels: 2 }
    }

    fn set_channels(&mut self, channels: usize) {
        if std::mem::replace(&mut self.channels, channels) != channels {
            if let Some(engine) = &mut self.engine {
                engine.set_channels(channels);
            }
        }
    }

    /// False to quit.
    fn handle(&mut self, command: Command) -> bool {
        match (command, &mut self.engine) {
            (Command::Quit, _) => return false,
            (Command::Silence(silent), _) => self.silent = silent,
            (Command::Stream(stream), _) => self.streams.push(stream),
            (Command::Loaded(mut engine), _) => {
                engine.set_channels(self.channels);
                self.engine = Some(engine);
                for command in std::mem::take(&mut self.early) {
                    self.handle(command);
                }
            }
            (command, None) => self.early.push(command),
            (Command::Supply(media, bytes), Some(engine)) => engine.supply(media, bytes),
            (Command::Post(handle, event, object), Some(engine)) => {
                engine.post_as(&handle, event, object);
            }
            (Command::Stop(handle, fade), Some(engine)) => engine.stop(&handle, fade),
            (Command::State(group, state), Some(engine)) => engine.set_state(group, state),
            (Command::Parameter(id, value), Some(engine)) => engine.set_parameter(id, value),
            (Command::ObjectParameter(object, id, value), Some(engine)) => {
                engine.set_object_parameter(object, id, value);
            }
            (Command::Places(places), Some(engine)) => {
                places.into_iter().for_each(|(object, place)| engine.set_place(object, place));
            }
            (Command::Switch(object, group, switch), Some(engine)) => engine.set_switch(object, group, switch),
            (Command::Forget(object, fade), Some(engine)) => engine.forget(object, fade),
        }
        true
    }

    fn render(&mut self, out: &mut [f32], requests: &Sender<MediaRef>) {
        match &mut self.engine {
            Some(engine) => {
                for media in engine.take_requests() {
                    let _ = requests.send(media);
                }
                engine.render(out);
            }
            None => out.fill(0.0),
        }
        self.streams.retain(|s| !s.is_over());
        let mut streamed = vec![0.0; out.len()];
        self.streams.iter().for_each(|s| s.mix(&mut streamed));
        // A hundredth of a second from one to the other.
        let step = if self.silent { -100.0 } else { 100.0 } / RATE as f32;
        for (frame, streamed) in out.as_chunks_mut::<2>().0.iter_mut().zip(streamed.as_chunks::<2>().0) {
            self.gain = (self.gain + step).clamp(0.0, 1.0);
            frame.iter_mut().zip(streamed).for_each(|(v, s)| *v += s * self.gain);
        }
    }
}

/// The mix written to a WAV file and not to the device (`OPENSTAR_SOUND_FILE`), to be measured. Its header is put right as
/// it grows, so that a client that is ended leaves a file that can be read.
struct Recording {
    file: std::fs::File,
    frames: u32,
}

impl Recording {
    fn start() -> Option<Recording> {
        let path = std::env::var_os("OPENSTAR_SOUND_FILE")?;
        let file = std::fs::File::create(&path).map_err(|e| log::warn!("{}: {e}", path.display())).ok()?;
        let mut recording = Recording { file, frames: 0 };
        recording.header().map_err(|e| log::warn!("{}: {e}", path.display())).ok()?;
        log::info!("the sound goes to {}", path.display());
        Some(recording)
    }

    fn header(&mut self) -> std::io::Result<()> {
        let size = self.frames.saturating_mul(4);
        let mut header = b"RIFF".to_vec();
        header.extend(size.saturating_add(36).to_le_bytes());
        header.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
        header.extend(RATE.to_le_bytes());
        header.extend((RATE * 4).to_le_bytes());
        header.extend(b"\x04\0\x10\0data");
        header.extend(size.to_le_bytes());
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(&header)?;
        self.file.seek(SeekFrom::End(0)).map(|_| ())
    }

    fn write(&mut self, samples: &[f32]) -> std::io::Result<()> {
        let bytes: Vec<u8> = samples.iter().flat_map(|v| ((v * 32_767.0) as i16).to_le_bytes()).collect();
        self.file.write_all(&bytes)?;
        let before = self.frames;
        self.frames += samples.len() as u32 / 2;
        if before / RATE != self.frames / RATE { self.header() } else { Ok(()) }
    }
}

fn mix(commands: &Receiver<Command>, requests: &Sender<MediaRef>) {
    let mut mixer = Mixer::new();
    let mut output: Option<(Output, Option<Resampler>)> = None;
    let mut tried: Option<Instant> = None;
    let mut recording = Recording::start();
    if recording.is_some() {
        mixer.set_channels(Output::default_channels().unwrap_or(2));
    }
    // Without a device the sound goes on unheard, by the clock.
    let mut clock = Instant::now();
    let (mut chunk, mut resampled) = ([0.0; CHUNK * 2], Vec::new());
    loop {
        let mut next = match commands.recv_timeout(POLL) {
            Ok(command) => Some(command),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        while let Some(command) = next {
            if !mixer.handle(command) {
                return;
            }
            next = commands.try_recv().ok();
        }

        if output.as_ref().is_some_and(|(o, _)| o.lost.load(Ordering::Relaxed)) {
            output = None;
            clock = Instant::now();
        }
        if recording.is_none() && output.is_none() && tried.is_none_or(|t| t.elapsed() > RETRY) {
            match Output::open() {
                Ok(o) => {
                    mixer.set_channels(o.channels);
                    let resampler = (o.rate != RATE).then(|| Resampler::new(o.rate));
                    output = Some((o, resampler));
                }
                // Once, not at every retry.
                Err(e) if tried.is_none() => log::warn!("no sound device: {e}"),
                Err(_) => {}
            }
            tried = Some(Instant::now());
        }

        match &mut output {
            Some((output, resampler)) => {
                let ahead = output.rate as usize * AHEAD_MS / 1000 * 2;
                while output.ring.len() < ahead {
                    mixer.render(&mut chunk, requests);
                    match resampler {
                        Some(resampler) => {
                            resampled.clear();
                            resampler.run(&chunk, &mut resampled);
                            output.ring.push(&resampled);
                        }
                        None => output.ring.push(&chunk),
                    }
                }
            }
            None => {
                let length = Duration::from_secs(CHUNK as u64) / RATE;
                // After a sleep, go on from now and not through all that was missed.
                if clock.elapsed() > Duration::from_secs(1) {
                    clock = Instant::now();
                }
                while clock.elapsed() >= length {
                    mixer.render(&mut chunk, requests);
                    if let Some(Err(e)) = recording.as_mut().map(|r| r.write(&chunk)) {
                        log::warn!("the sound's file: {e}");
                        recording = None;
                    }
                    clock += length;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Banks and media by number, for `MediaLoader`.
    struct Fake(HashMap<u32, Vec<u8>>);

    impl AudioFiles for Fake {
        fn bank(&self, id: u32) -> Option<Vec<u8>> {
            self.0.get(&id).cloned()
        }
        fn media(&self, id: u32) -> Option<Vec<u8>> {
            Some(vec![id as u8])
        }
    }

    #[test]
    fn media_comes_from_its_file_or_its_bank() {
        let chunk = |tag: &[u8; 4], body: &[u32]| {
            let mut c = tag.to_vec();
            c.extend((body.len() as u32 * 4).to_le_bytes());
            c.extend(body.iter().flat_map(|v| v.to_le_bytes()));
            c
        };
        let bank = [chunk(b"BKHD", &[88, 5]), chunk(b"DIDX", &[7, 4, 4]), chunk(b"DATA", &[1, 2])].concat();
        let files = Fake(HashMap::from([(5, bank)]));
        let mut loader = MediaLoader::new(&files);
        let mut load = |bank, id| loader.load(MediaRef { bank, id }).map(|m| m.bytes().to_vec());
        assert_eq!(load(0, 9), Some(vec![9]));
        assert_eq!((load(5, 7), load(5, 7)), (Some(vec![2, 0, 0, 0]), Some(vec![2, 0, 0, 0])));
        assert_eq!((load(5, 8), load(6, 7)), (None, None));
    }

    #[test]
    fn commands_wait_for_the_objects() {
        let mut mixer = Mixer::new();
        assert!(mixer.handle(Command::Parameter(1, 0.5)) && mixer.handle(Command::Silence(true)));
        assert!(mixer.handle(Command::Loaded(Box::new(Engine::new(1)))));
        assert!(mixer.silent && mixer.early.is_empty());
        assert!(!mixer.handle(Command::Quit));
    }

    #[test]
    fn streams_play_without_the_objects_and_as_loud_as_the_mix() {
        let mut mixer = Mixer::new();
        let (commands, received) = channel();
        let (requests, _requested) = channel();
        let stream = StreamOpener(commands).open(RATE, 2);
        mixer.handle(received.try_recv().unwrap());
        stream.push(&[16_384; 4]);
        stream.set_paused(false);
        let mut out = [1.0; 4];
        mixer.render(&mut out, &requests);
        assert_eq!(out, [0.5; 4]);
        drop(stream);
        mixer.render(&mut out, &requests);
        assert!(out == [0.0; 4] && mixer.streams.is_empty());
    }
}
