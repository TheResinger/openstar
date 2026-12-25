//! Plays the game's movies (`spec/rules/movies.md`): decodes them on a thread of their own, picks the picture that is
//! due, keeps the sound in step, and does so for the movie windows of the UI ([`Movies`]) and for the full-screen
//! scene (`cinematic.rs`). `ui_movie.rs` draws the pictures.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use openstar_audio::{Stream, StreamOpener};
use openstar_lua::openstar_ui::{MovieData, MovieId, MovieState, PreviewId};
use openstar_lua::openstar_rules::movies::{self as rules, Playback};
use openstar_vfs::bink::{self, Info, Movie, Planes};
use openstar_vfs::FileSystem;

/// Pictures decoded ahead of the one on screen, on either side of the channel. The sound decoded with them is as far
/// ahead and more: the files store theirs up to three quarters of a second before the picture it goes with.
const AHEAD: usize = 4;
/// How far the picture may be from the sound before it is brought back to it, in seconds.
const OUT_OF_STEP: f64 = 0.04;
/// The longest a frame of a held movie waits for the decoder ([`held_at`]).
const HELD_WAIT: Duration = Duration::from_millis(200);

/// The `Language.tbl` ID of the client's language. Only the English text is read so far.
pub const LANGUAGE: u32 = 1;

/// What to play, and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// The path in the archives.
    pub path: String,
    /// Track IDs.
    pub tracks: Vec<u32>,
    pub looping: bool,
}

/// A decoded picture.
pub struct Frame {
    pub planes: Planes,
    pub full_range: bool,
}

/// The picture a movie is at, for the renderer.
#[derive(Clone)]
pub struct MovieView {
    pub id: MovieId,
    /// Tells one started movie from every other, and its pictures from one another.
    pub serial: u64,
    pub index: u64,
    pub frame: Arc<Frame>,
}

enum Message {
    Opened(Info, Vec<Stream>),
    /// The next picture, `None` for one that could not be decoded.
    Picture(Option<Planes>),
    Failed(String),
}

/// Reads a movie of the archives, the localised one first.
pub fn read(fs: &FileSystem, path: &str) -> Result<Vec<u8>, String> {
    let path = path.replace('\\', "/");
    let qualified = |a| if path.contains("://") { path.clone() } else { format!("{a}://{path}") };
    fs.read(&qualified("ClientDataEN")).or_else(|_| fs.read(&qualified("ClientData"))).map_err(|e| e.to_string())
}

/// The decoding thread: opens the movie, then gives one picture after the other for as long as they are taken, having
/// pushed the sound stored with each.
fn decode(fs: &FileSystem, source: &Source, opener: Option<StreamOpener>, out: &SyncSender<Message>) -> Result<(), String> {
    let text = |e: bink::BinkError| e.to_string();
    let mut movie = Movie::open(read(fs, &source.path)?).map_err(text)?;
    let tracks = movie.choose_tracks(&source.tracks).map_err(text)?;
    let info = movie.info().clone();
    let streams: Vec<Stream> = opener.iter().flat_map(|o| tracks.iter().map(|t| o.open(t.rate, t.channels))).collect();
    if out.send(Message::Opened(info.clone(), streams.clone())).is_err() {
        return Ok(());
    }
    // A loop's sound lasts as long as its pictures, so that the two stay together through the next ones.
    let length = |rate: u32| u64::from(info.frames) * u64::from(info.rate.1) * u64::from(rate) / u64::from(info.rate.0);
    let whole: Vec<usize> = tracks.iter().map(|t| length(t.rate) as usize * usize::from(t.channels)).collect();
    loop {
        let mut pushed = vec![0; streams.len()];
        while let Some(picture) = movie.next(|n, samples| {
            let Some(stream) = streams.get(n) else { return };
            let left = if source.looping { whole[n] - pushed[n] } else { usize::MAX };
            let samples = &samples[..samples.len().min(left)];
            stream.push(samples);
            pushed[n] += samples.len();
        }) {
            let picture = picture.map_err(|e| log::warn!(target: "movies", "{}: {e}", source.path)).ok();
            if out.send(Message::Picture(picture)).is_err() {
                return Ok(());
            }
        }
        if !source.looping {
            return Ok(());
        }
        for ((stream, pushed), whole) in streams.iter().zip(&pushed).zip(&whole) {
            stream.push(&vec![0; whole - pushed]);
        }
        movie.rewind().map_err(text)?;
    }
}

/// `OPENSTAR_MOVIE_TIME=<seconds>`: every movie goes to that time and stays there, silent, for captures.
fn held_at() -> Option<f64> {
    std::env::var("OPENSTAR_MOVIE_TIME").ok()?.trim().parse().ok()
}

/// The time a movie is at: the clock's, but for the time it was paused, brought back to its sound when they part.
#[derive(Debug, Clone, Copy)]
struct Clock {
    /// The time it was at then, and whether it has gone on since.
    at: f64,
    then: Instant,
    running: bool,
}

impl Clock {
    fn now(&self, now: Instant) -> f64 {
        self.at + if self.running { now.saturating_duration_since(self.then).as_secs_f64() } else { 0.0 }
    }

    fn set(&mut self, at: f64, now: Instant) {
        (self.at, self.then) = (at, now);
    }

    fn run(&mut self, running: bool, now: Instant) {
        if running != self.running {
            self.set(self.now(now), now);
            self.running = running;
        }
    }

    /// Follow the sound that is heard now; by how much the picture was ahead of it.
    fn follow(&mut self, heard: f64, now: Instant) -> f64 {
        let ahead = self.now(now) - heard;
        if ahead.abs() > OUT_OF_STEP {
            self.set(heard, now);
        }
        ahead
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Opening, playing or paused.
    Playing,
    /// It ran out.
    Finished,
    Failed,
}

/// What a movie did, for the log.
#[derive(Debug, Default)]
struct Tally {
    shown: u64,
    skipped: u64,
    /// The most the picture was from the sound, in seconds, but for where they first met.
    apart: f64,
    corrected: u32,
}

/// One movie being played.
pub struct Player {
    serial: u64,
    source: Source,
    messages: Receiver<Message>,
    info: Option<Info>,
    streams: Vec<Stream>,
    playback: Playback,
    /// The pictures decoded and not shown, the first being number `first` through the loops.
    decoded: VecDeque<Option<Planes>>,
    first: u64,
    /// The one on screen, with its number.
    shown: Option<(u64, Arc<Frame>)>,
    /// Since the first picture was shown.
    clock: Option<Clock>,
    held: Option<f64>,
    status: Status,
    tally: Tally,
    opened: Instant,
}

impl Player {
    /// Start `source`, with its sound if there is something to play it with.
    pub fn start(fs: &Arc<FileSystem>, source: Source, sound: Option<StreamOpener>) -> Player {
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        let (sender, messages) = sync_channel(AHEAD);
        let (fs, wanted) = (Arc::clone(fs), source.clone());
        let thread = std::thread::Builder::new().name("movie".into()).spawn(move || {
            if let Err(e) = decode(&fs, &wanted, sound, &sender) {
                let _ = sender.send(Message::Failed(e));
            }
        });
        if let Err(e) = thread {
            log::warn!(target: "movies", "no thread: {e}");
        }
        log::debug!(target: "movies", "{source:?}");
        Player {
            serial: SERIAL.fetch_add(1, Ordering::Relaxed),
            source,
            messages,
            info: None,
            streams: Vec::new(),
            playback: Playback::new(1, (30, 1), false),
            decoded: VecDeque::new(),
            first: 0,
            shown: None,
            clock: None,
            held: held_at(),
            status: Status::Playing,
            tally: Tally::default(),
            opened: Instant::now(),
        }
    }

    /// Take what the decoder has, up to picture `due` and those kept ahead of it.
    fn receive(&mut self, due: u64) {
        let start = Instant::now();
        loop {
            // The late ones are done with, but for the newest.
            while self.decoded.len() > 1 && self.first < due {
                self.decoded.pop_front();
                self.first += 1;
            }
            let wait = self.held.is_some() && self.first + self.decoded.len() as u64 <= due;
            if self.decoded.len() >= AHEAD && !wait {
                return;
            }
            let message = if wait {
                let left = HELD_WAIT.saturating_sub(start.elapsed());
                self.messages.recv_timeout(left).map_err(|e| e == RecvTimeoutError::Disconnected)
            } else {
                self.messages.try_recv().map_err(|e| e == TryRecvError::Disconnected)
            };
            match message {
                Ok(Message::Opened(info, streams)) => {
                    log::info!(
                        target: "movies",
                        "{}: {}x{}, {} frames at {}/{}, {} of {} tracks, opened in {:.0?}",
                        self.source.path, info.width, info.height, info.frames, info.rate.0, info.rate.1,
                        self.source.tracks.iter().filter(|id| info.tracks.iter().any(|t| t.id == **id)).count(),
                        info.tracks.len(), self.opened.elapsed(),
                    );
                    self.playback = Playback::new(info.frames, info.rate, self.source.looping);
                    (self.info, self.streams) = (Some(info), streams);
                }
                Ok(Message::Picture(planes)) => self.decoded.push_back(planes),
                Ok(Message::Failed(e)) => {
                    log::warn!(target: "movies", "{}: {e}", self.source.path);
                    self.status = Status::Failed;
                    return;
                }
                // The end of one that does not loop, or a thread that could not run.
                Err(true) if self.info.is_none() => {
                    self.status = Status::Failed;
                    return;
                }
                Err(_) => return,
            }
        }
    }

    /// Bring the movie to the picture that is due at `now`. It does not start until it is `drawn`
    /// (`FUN_140509d30`), and goes on when it no longer is.
    pub fn tick(&mut self, drawn: bool, paused: bool, volume: f32, now: Instant) -> Status {
        if self.status != Status::Playing {
            return self.status;
        }
        let time = match (self.held, &self.clock) {
            (Some(held), _) => held,
            (None, Some(clock)) => clock.now(now),
            (None, None) => 0.0,
        };
        self.receive(self.playback.due(time));
        if self.status != Status::Playing || self.info.is_none() {
            return self.status;
        }
        let ready = self.first + self.decoded.len() as u64;
        if self.clock.is_none() {
            if !drawn || ready == 0 {
                return self.status;
            }
            self.clock = Some(Clock { at: 0.0, then: now, running: false });
        }
        let clock = self.clock.as_mut().expect("just set");
        let run = !paused && self.held.is_none();
        clock.run(run, now);
        for stream in &self.streams {
            stream.set_volume(volume);
            stream.set_paused(!run);
        }
        // A track that ran out, or that the decoder is late with, says nothing of the time.
        if let Some(sound) = self.streams.first().filter(|s| run && s.played() > 0.0 && s.queued() > 0.0) {
            let ahead = clock.follow(sound.played() - openstar_audio::AHEAD_MS as f64 / 1000.0, now);
            if ahead.abs() > OUT_OF_STEP {
                self.tally.corrected += 1;
            }
            if self.tally.shown > 30 {
                self.tally.apart = self.tally.apart.max(ahead.abs());
            }
        }
        let time = self.held.unwrap_or_else(|| clock.now(now));
        let before = self.shown.as_ref().map(|s| s.0);
        // Brought back to the sound, it may be before the pictures there still are.
        let due = (self.playback.due(time) >= self.first).then(|| self.playback.step(time, ready)).flatten();
        if let Some(due) = due {
            self.decoded.drain(..(due - self.first) as usize);
            self.first = due + 1;
            self.tally.shown += 1;
            self.tally.skipped += due - before.map_or(0, |b| b + 1);
            if let (Some(planes), Some(info)) = (self.decoded.pop_front().flatten(), &self.info) {
                self.shown = Some((due, Arc::new(Frame { planes, full_range: info.full_range })));
            }
            if self.tally.shown.is_multiple_of(30) {
                let sound = self.streams.first().map(|s| (s.played(), s.queued(), s.missed()));
                log::debug!(target: "movies", "{}: picture {due} at {time:.3} s, sound played, queued, missed {sound:.3?}", self.source.path);
            }
        }
        if self.playback.finished() && self.held.is_none() {
            self.end();
            self.status = Status::Finished;
        }
        self.status
    }

    /// Stop it where it is: the picture stays, the sound does not.
    pub fn finish(&mut self) {
        if self.status == Status::Playing {
            self.end();
            self.status = Status::Finished;
        }
    }

    /// Let go of the decoder and the sound.
    fn end(&mut self) {
        let sound: Vec<(f64, f64)> = self.streams.iter().map(|s| (s.played(), s.missed())).collect();
        log::info!(
            target: "movies",
            "{}: {} pictures shown, {} skipped, sound played and missed {sound:.3?} s, at most {:.3} s from it, corrected {} times",
            self.source.path, self.tally.shown, self.tally.skipped, self.tally.apart, self.tally.corrected,
        );
        self.streams.clear();
        self.decoded.clear();
        self.messages = sync_channel(0).1;
    }

    /// The movie's position, for its subtitles.
    pub fn playback(&self) -> &Playback {
        &self.playback
    }

    pub fn view(&self, id: MovieId) -> Option<MovieView> {
        let (index, frame) = self.shown.as_ref()?;
        Some(MovieView { id, serial: self.serial, index: *index, frame: Arc::clone(frame) })
    }

    /// Whether a capture is to wait: for the first picture, or for the one of `OPENSTAR_MOVIE_TIME`.
    pub fn pending(&self) -> bool {
        let there = match self.held {
            Some(held) => self.shown.as_ref().is_some_and(|s| s.0 >= self.playback.due(held)),
            None => self.shown.is_some(),
        };
        self.status == Status::Playing && !there
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        if self.status == Status::Playing && self.shown.is_some() {
            self.end();
        }
    }
}

/// A movie window's movie.
struct Playing {
    generation: u32,
    player: Player,
    /// The window's size when it was last drawn with the movie on. What it shows once the movie is over is what it
    /// was drawn with, until it is drawn anew at another size (`FUN_140509d30`), unless it holds the last frame.
    size: (f32, f32),
    resized: bool,
}

/// The movies of the UI's windows.
#[derive(Default)]
pub struct Movies {
    playing: HashMap<PreviewId, Playing>,
    drawn: HashSet<PreviewId>,
}

/// What became of a window's movie: which one, by its window and start, and how it ended.
pub type Ended = (PreviewId, u32, Status);

impl Movies {
    /// Bring the windows' movies in step with what their scripts asked for, and on by a frame. `drawn` are the movies
    /// in the frame's draw list, with their windows' sizes.
    pub fn sync(
        &mut self, fs: &Arc<FileSystem>, windows: &[(PreviewId, MovieData)], drawn: &[(MovieId, (f32, f32))],
        sound: Option<&StreamOpener>, volume: f32,
    ) -> Vec<Ended> {
        self.playing.retain(|id, _| windows.iter().any(|(w, m)| w == id && m.state != MovieState::None));
        self.drawn.clear();
        let now = Instant::now();
        let mut ended = Vec::new();
        for (id, data) in windows {
            let size = drawn.iter().find(|d| d.0 == MovieId::Window(*id)).map(|d| d.1);
            let started = self.playing.get(id).is_some_and(|p| p.generation == data.start.generation);
            if !started {
                if data.state != MovieState::Playing {
                    continue;
                }
                let source = Source {
                    path: data.start.movie.clone(),
                    tracks: rules::window_tracks(&data.start.audio_track, data.start.default_language_track, LANGUAGE),
                    looping: data.start.looping,
                };
                let player = Player::start(fs, source, sound.cloned());
                let generation = data.start.generation;
                self.playing.insert(*id, Playing { generation, player, size: (0.0, 0.0), resized: false });
            }
            let p = self.playing.get_mut(id).expect("there or just started");
            if data.state == MovieState::Finished {
                p.player.finish();
            }
            if let Some(size) = size {
                self.drawn.insert(*id);
                if p.player.status == Status::Playing {
                    p.size = size;
                } else if size != p.size {
                    p.resized = true;
                }
            }
            let status = p.player.tick(size.is_some(), data.paused, volume, now);
            if status != Status::Playing && data.state == MovieState::Playing {
                ended.push((*id, data.start.generation, status));
            }
        }
        ended
    }

    /// The pictures of the movies drawn.
    pub fn views<'a>(&'a self, windows: &'a [(PreviewId, MovieData)]) -> impl Iterator<Item = MovieView> + 'a {
        windows.iter().filter(|(id, _)| self.drawn.contains(id)).filter_map(|(id, data)| {
            let p = self.playing.get(id).filter(|p| !p.resized || data.start.hold_last_frame)?;
            p.player.view(MovieId::Window(*id))
        })
    }

    /// Whether a capture is to wait for a movie that is drawn.
    pub fn pending(&self) -> bool {
        self.drawn.iter().filter_map(|id| self.playing.get(id)).any(|p| p.player.pending())
    }
}

/// `openstar --dump-movie [<BinkMovie.tbl id or path>]`: what a movie's header says, or without one the table and the
/// movies the client names.
pub fn dump(fs: &FileSystem, movie: Option<&str>) -> anyhow::Result<()> {
    let rows = crate::cinematic::table(fs);
    let Some(movie) = movie else {
        for row in &rows {
            println!("{}: flags {:#x}, {}", row.id, row.flags, row.path);
            print_header(fs, &row.path);
        }
        return Ok(());
    };
    let row = movie.parse::<u32>().ok().and_then(|id| rows.iter().find(|r| r.id == id));
    print_header(fs, row.map_or(movie, |r| &r.path));
    Ok(())
}

fn print_header(fs: &FileSystem, path: &str) {
    let info = read(fs, path).and_then(|b| Movie::open(b).map(|m| m.info().clone()).map_err(|e| e.to_string()));
    let i = match info {
        Ok(info) => info,
        Err(e) => return println!("  {path}: {e}"),
    };
    let seconds = f64::from(i.frames) * f64::from(i.rate.1) / f64::from(i.rate.0);
    let range = if i.full_range { "full range" } else { "video range" };
    println!(
        "  KB2{} {}x{}, {} frames at {}/{} ({seconds:.2} s), {range}{}",
        i.revision, i.width, i.height, i.frames, i.rate.0, i.rate.1, if i.alpha { ", alpha" } else { "" },
    );
    for t in &i.tracks {
        println!("  track {}: {} Hz, {} channels", t.id, t.rate, t.channels);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_stops_in_a_pause_and_goes_back_to_the_sound() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut clock = Clock { at: 0.0, then: start, running: false };
        assert_eq!(clock.now(at(500)), 0.0);
        clock.run(true, at(500));
        clock.run(true, at(800));
        assert!((clock.now(at(1500)) - 1.0).abs() < 1e-9);
        clock.run(false, at(1500));
        clock.run(true, at(2500));
        assert!((clock.now(at(3000)) - 1.5).abs() < 1e-9);
        // In step, more or less: the picture stays smooth.
        assert!((clock.follow(1.48, at(3000)) - 0.02).abs() < 1e-9);
        assert!((clock.now(at(3000)) - 1.5).abs() < 1e-9);
        // Apart: the sound is right.
        clock.follow(1.4, at(3000));
        assert!((clock.now(at(3100)) - 1.5).abs() < 1e-9);
    }

    #[test]
    fn a_movie_that_is_not_there_fails() {
        let dir = std::env::temp_dir().join("openstar-no-archives");
        std::fs::create_dir_all(&dir).unwrap();
        let fs = Arc::new(FileSystem::mount(&dir).unwrap());
        let source = Source { path: "Art\\None.bk2".into(), tracks: vec![0], looping: false };
        let mut player = Player::start(&fs, source, None);
        let start = Instant::now();
        while player.tick(true, false, 1.0, Instant::now()) == Status::Playing && start.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(player.status, Status::Failed);
        assert!(player.view(MovieId::Screen).is_none() && !player.pending());
    }
}
