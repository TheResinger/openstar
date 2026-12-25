//! The movies: `spec/rules/movies.md`. When a frame is due, where the picture goes in its window, which audio track is
//! played, how loud, and which movies the client plays by itself.

use openstar_tables::format::Tbl;

/// `BinkMovie.tbl` rows the client names.
pub mod movie {
    pub const CARBINE_LOGO: u32 = 1;
    pub const NCSOFT_LOGO: u32 = 2;
    pub const STORY_TRAILER: u32 = 3;
    pub const EXILE_INTRO: u32 = 4;
    pub const DOMINION_INTRO: u32 = 5;
}

/// The movies of a start with no movie seen yet, one after the other (`FUN_1400531c0`, `FUN_140052d10`). When the last
/// one is over, skipped or not, the client sets [`INTRO_PLAYED`] and from then on starts at the login screen.
pub const START_UP: [u32; 3] = [movie::NCSOFT_LOGO, movie::CARBINE_LOGO, movie::STORY_TRAILER];
/// The console variable that says so.
pub const INTRO_PLAYED: &str = "app.introVideoPlayedStory";
/// The console variable that turns the subtitles on.
pub const SUBTITLES: &str = "draw.subtitles";

/// The `SoundStates` rows the full-screen movies set as they come up and when they are gone (`SoundContext` 158 and
/// 159 of type 3, set by `FUN_14001c730` and `FUN_14001c660`).
pub const SOUND_CONTEXT_STARTED: u32 = 0x9e;
pub const SOUND_CONTEXT_ENDED: u32 = 0x9f;

/// `BinkMovie.tbl` `flags`: how the full-screen scene plays a movie.
pub mod flag {
    /// The cursor shows (`FUN_14001cf60`).
    pub const CURSOR: u32 = 1;
    /// Escape does not end it (`FUN_14001cbc0`), nor the space bar.
    pub const NO_SKIP: u32 = 2;
    /// The last frame stays on when it is over (`FUN_14001c8c0`).
    pub const HOLD_LAST_FRAME: u32 = 4;
    /// The space bar ends it as Escape does.
    pub const SPACE_SKIPS: u32 = 8;
    /// It pauses while the window is not the active one.
    pub const PAUSE_IN_BACKGROUND: u32 = 0x10;
    /// It has a track per language; without this the first track is played.
    pub const LANGUAGE_TRACK: u32 = 0x20;
    /// Its subtitles show whatever [`SUBTITLES`](super::SUBTITLES) says (`FUN_14001ca90`).
    pub const ALWAYS_SUBTITLED: u32 = 0x40;
}

/// The intro a character of this `CharacterCreation.tbl` `factionId` sees, if its start has one
/// ([`crate::character_creation::has_opening_cinematic`], `FUN_140021fb0`): any other faction gets the scene without
/// a movie, which is over at once.
pub fn story_intro(faction: u32) -> Option<u32> {
    match faction {
        0xa6 => Some(movie::DOMINION_INTRO),
        0xa7 => Some(movie::EXILE_INTRO),
        _ => None,
    }
}

/// The audio track with the sound of a client language (`Language.tbl` ID), in a movie that has one per language
/// (`FUN_14001c8c0`, `FUN_1405091b0`): German is 2, French 1 and everything else 0.
pub fn language_track(language: u32) -> u32 {
    match language {
        2 => 2,
        3 => 1,
        _ => 0,
    }
}

/// The track IDs a movie window plays (`FUN_1405091b0`): the numbers in what `SetAudioTrack` was given, whatever is
/// between them, then the language's if `SetDefaultLanguageAudioTrack` is on. None of them, and it is silent.
pub fn window_tracks(audio_track: &str, default_language: bool, language: u32) -> Vec<u32> {
    let numbers = audio_track.split(|c: char| !c.is_ascii_digit()).filter(|n| !n.is_empty());
    let wrapping = |n: &str| n.bytes().fold(0u32, |v, b| v.wrapping_mul(10).wrapping_add(u32::from(b - b'0')));
    numbers.map(wrapping).chain(default_language.then(|| language_track(language))).collect()
}

/// The `GameFormula` row of [`volume`].
pub const LOUDNESS_FORMULA: u32 = 1125;

/// How loud a movie is, 1 being the file's own level: the master volume, the one it follows (`sound.volumeMovie` for a
/// full-screen one, `FUN_14001c8c0`; `sound.volumeUI` for a window's, `FUN_1405090d0`) and `GameFormula` 1125's
/// `datafloat0` multiplied, between 0 and 2.
pub fn volume(master: f32, own: f32, formula: Option<f32>) -> f32 {
    let steps = (master * own * formula.unwrap_or(0.5) * 32_768.0) as i32;
    steps.clamp(0, 0x1_0000) as f32 / 32_768.0
}

/// Where a movie's picture goes in a window, `[left, top, right, bottom]` in the window's pixels (`FUN_140509d30`,
/// `FUN_14001cf60`): the largest that fits in the middle of it, or all of the window when it does not
/// `keep_aspect`. The client reckons with a line less than the picture has, so it reaches a line past where it should.
pub fn picture_rect(movie: (u32, u32), window: (f32, f32), keep_aspect: bool) -> Option<[f32; 4]> {
    let (w, h) = (movie.0 as f32, movie.1 as f32 - 1.0);
    if w <= 1e-5 || h <= 1e-5 {
        return None;
    }
    let (mut across, mut down) = (window.0 / w, window.1 / h);
    let (mut left, mut top) = (0.0, 0.0);
    if keep_aspect {
        if across < down {
            top = (window.1 - across * h) * 0.5;
            down = across;
        } else {
            left = (window.0 - down * w) * 0.5;
            across = down;
        }
    }
    Some([left, top, across * w + left, (h + 1.0) * down + top])
}

/// Which frame of a movie shows when (`FUN_140002d40`, `FUN_140002e60`). Frames are counted from 0 and on through the
/// loops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Playback {
    frames: u32,
    /// Frames a second, as a fraction.
    rate: (u32, u32),
    looping: bool,
    /// The frame to show next.
    next: u64,
}

impl Playback {
    pub fn new(frames: u32, rate: (u32, u32), looping: bool) -> Playback {
        Playback { frames: frames.max(1), rate: (rate.0.max(1), rate.1.max(1)), looping, next: 0 }
    }

    /// The last frame that is due so many seconds after the first one was shown. The one a movie ends with, if it does
    /// not loop, is the one before its last: the client is done as soon as the next frame to show is the last one.
    pub fn due(&self, seconds: f64) -> u64 {
        // The nudge is for a time that is a frame's own but for rounding.
        let due = (seconds.max(0.0) * f64::from(self.rate.0) / f64::from(self.rate.1) + 1e-6) as u64;
        if self.looping { due } else { due.min(self.last()) }
    }

    fn last(&self) -> u64 {
        u64::from(self.frames.saturating_sub(2))
    }

    /// The frame to show now, `None` while the one on screen stays. Late ones are left out: `ready` is how many
    /// frames are decoded. **PROVISIONAL**: how late the client's library (`BinkShouldSkip`) lets a frame be before it
    /// skips it is not read; here it is not shown once the next one is due.
    pub fn step(&mut self, seconds: f64, ready: u64) -> Option<u64> {
        let frame = self.due(seconds).min(ready.checked_sub(1)?);
        (frame >= self.next).then(|| {
            self.next = frame + 1;
            frame
        })
    }

    /// Whether the last frame was shown and the movie does not loop.
    pub fn finished(&self) -> bool {
        !self.looping && self.next > self.last()
    }

    /// The number of the frame on screen in the file, from 1 as the client counts; 0 before the first.
    pub fn frame_number(&self) -> u32 {
        self.next.checked_sub(1).map_or(0, |f| (f % u64::from(self.frames)) as u32 + 1)
    }

    /// When the frame on screen was due, in the client's milliseconds for the subtitles (`FUN_14001cd00`): its number
    /// over the whole frames a second.
    pub fn milliseconds(&self) -> u32 {
        self.frame_number().wrapping_mul(1000) / self.rate.0
    }
}

/// The subtitles of a full-screen movie: `BinkMovieSubtitle.tbl`, whose rows are in the order of their movies and
/// times. Each text stays until the next row's time, one without a text clears it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Subtitles {
    /// `delayMs` and `localizedTextIdDisplayText`.
    rows: Vec<(u32, u32)>,
}

impl Subtitles {
    pub fn load(table: &Tbl, movie: u32) -> Subtitles {
        let columns = ["binkMovieId", "delayMs", "localizedTextIdDisplayText"].map(|c| table.column_index(c));
        let [Some(of), Some(delay), Some(text)] = columns else { return Subtitles::default() };
        let rows = (0..table.row_count).filter(|&r| table.u32(r, of) == movie);
        let rows = rows.map(|r| (table.u32(r, delay), table.u32(r, text)));
        Subtitles { rows: rows.collect() }
    }

    /// The `LocalizedText` ID to show, 0 for none. A row's text shows once its time is past.
    pub fn at(&self, milliseconds: u32) -> u32 {
        let past = self.rows.iter().take_while(|(delay, _)| milliseconds > *delay);
        past.last().map_or(0, |(_, text)| *text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_come_at_their_time_and_late_ones_are_left_out() {
        let mut p = Playback::new(10, (30, 1), false);
        assert_eq!(p.frame_number(), 0);
        assert_eq!(p.step(0.0, 0), None, "nothing is decoded yet");
        assert_eq!(p.step(0.0, 4), Some(0));
        assert_eq!(p.step(0.03, 4), None);
        assert_eq!(p.step(1.0 / 30.0, 4), Some(1));
        // A tenth of a second later: two frames are skipped.
        assert_eq!(p.step(4.0 / 30.0, 8), Some(4));
        assert_eq!(p.frame_number(), 5);
        // One that is due but not decoded holds the picture.
        assert_eq!(p.step(6.0 / 30.0, 5), None);
        assert_eq!(p.step(6.0 / 30.0, 6), Some(5));
        assert!(!p.finished());
    }

    #[test]
    fn a_movie_ends_a_frame_before_its_last_and_one_that_loops_does_not() {
        let mut p = Playback::new(10, (30, 1), false);
        assert_eq!(p.step(60.0, 10), Some(8));
        assert!(p.finished());
        assert_eq!(p.step(60.0, 10), None);
        let mut p = Playback::new(10, (30, 1), true);
        assert_eq!(p.step(10.0 / 30.0, 20), Some(10));
        assert_eq!((p.frame_number(), p.finished()), (1, false));
        for frames in [0, 1, 2] {
            let mut p = Playback::new(frames, (30, 1), false);
            assert_eq!((p.step(0.0, 1), p.finished()), (Some(0), true), "{frames} frames");
        }
    }

    #[test]
    fn a_rate_may_be_a_fraction() {
        let p = Playback::new(1000, (30_000, 1001), false);
        assert_eq!((p.due(1.0), p.due(10.0), p.due(1001.0 / 30_000.0)), (29, 299, 1));
    }

    #[test]
    fn the_picture_fits_its_window() {
        let close = |rect: Option<[f32; 4]>, expected: [f32; 4]| {
            let rect = rect.unwrap();
            assert!(rect.iter().zip(expected).all(|(a, b)| (a - b).abs() < 0.01), "{rect:?} {expected:?}");
        };
        // As wide as the window: bars above and below.
        close(picture_rect((200, 101), (400.0, 300.0), true), [0.0, 50.0, 400.0, 252.0]);
        // As high as it: bars at the sides.
        close(picture_rect((200, 101), (400.0, 100.0), true), [100.0, 0.0, 300.0, 101.0]);
        close(picture_rect((200, 101), (400.0, 300.0), false), [0.0, 0.0, 400.0, 303.0]);
        assert_eq!(picture_rect((200, 1), (400.0, 300.0), true), None);
    }

    #[test]
    fn tracks_are_numbers_and_the_language_s() {
        assert_eq!(window_tracks("", true, 1), [0]);
        assert_eq!(window_tracks("3, 12;x4", true, 2), [3, 12, 4, 2]);
        assert_eq!(window_tracks("1", false, 1), [1]);
        assert!(window_tracks("", false, 1).is_empty());
        assert_eq!([1, 2, 3, 5].map(language_track), [0, 2, 1, 0]);
    }

    #[test]
    fn the_volumes_multiply_in_the_library_s_steps() {
        assert_eq!(volume(1.0, 1.0, Some(1.0)), 1.0);
        assert_eq!(volume(0.5, 0.5, Some(1.0)), 0.25);
        assert_eq!(volume(1.0, 1.0, None), 0.5);
        assert_eq!((volume(1.0, 1.0, Some(9.0)), volume(1.0, -1.0, Some(1.0))), (2.0, 0.0));
    }

    #[test]
    fn a_subtitle_stays_until_the_next() {
        let s = Subtitles { rows: vec![(1800, 7), (4100, 0), (4567, 8)] };
        assert_eq!([0, 1800, 1801, 4100, 4200, 5000].map(|t| s.at(t)), [0, 0, 7, 7, 0, 8]);
        assert_eq!(Subtitles::default().at(9), 0);
        let mut p = Playback::new(100, (30, 1), false);
        p.step(1.0, 100);
        assert_eq!(p.milliseconds(), 1033);
    }

    #[test]
    fn the_intros_are_the_factions() {
        assert_eq!([0xa6, 0xa7, 1].map(story_intro), [Some(5), Some(4), None]);
    }
}
