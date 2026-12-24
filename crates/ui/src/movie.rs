//! The `Movie` form class, `Apollo.BinkWindow` (vtable `0x140b6a440` over `0x140b5e190`, `spec/rules/movies.md`):
//! which movie a window plays, and how. The client decodes it, tells the window when it is over
//! ([`WindowTree::movie_finished`]) and fills in the picture the window draws ([`TexRef::Movie`](crate::TexRef::Movie));
//! nothing here touches a file or the GPU.

use std::sync::Arc;

use crate::costume::PreviewId;
use crate::draw::{DrawList, Quad, TexRef};
use crate::geom::Rect;
use crate::tree::{EventArg, Window, WindowId, WindowTree};

/// Whose movie a picture is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MovieId {
    /// A window's, across the client's window trees.
    Window(PreviewId),
    /// The one that fills the screen.
    Screen,
}

/// What [`TexRef::Movie`](crate::TexRef::Movie) draws: the movie's current picture on nothing, under `overlay` and cut
/// out by the alpha of `mask`, textures stretched over the quad. The quad's `src` is in pixels of the window.
#[derive(Debug, Clone, PartialEq)]
pub struct MoviePicture {
    pub id: MovieId,
    /// The window's size in pixels, which the picture is fitted into.
    pub size: (f32, f32),
    /// `MaintainAspectRatio`: as large as fits, in the middle; else all over the window.
    pub keep_aspect: bool,
    pub overlay: Option<Arc<str>>,
    pub mask: Option<Arc<str>>,
}

/// What `Play` started: the window's settings then, which the later ones do not change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MovieStart {
    /// Tells one `Play` of a window from the next.
    pub generation: u32,
    /// The movie's path in the archives.
    pub movie: String,
    /// The track numbers `SetAudioTrack` was given, as text.
    pub audio_track: String,
    pub default_language_track: bool,
    pub looping: bool,
    pub hold_last_frame: bool,
}

/// How far a window's movie is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MovieState {
    /// None was started, or it could not be opened (player state 5).
    #[default]
    None,
    /// States 2 to 4.
    Playing,
    /// It ran out, or `Finish` stopped it (state 6).
    Finished,
}

/// A movie window's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovieData {
    /// `SetMovie` (`+0x408`).
    pub movie: String,
    /// `SetAudioTrack` (`+0x410`).
    pub audio_track: String,
    /// `SetExpectedMovieWidth` and `Height` (`+0x418`, `+0x41c`). The class only keeps them: it goes by the movie's
    /// own size.
    pub expected: (i32, i32),
    /// `SetLooping` (`+0x420`).
    pub looping: bool,
    /// `SetHoldLastFrame` (`+0x424`).
    pub hold_last_frame: bool,
    /// `SetDefaultLanguageAudioTrack` (`+0x428`).
    pub default_language_track: bool,
    /// `SetMaintainAspectRatio` (`+0x42c`).
    pub keep_aspect: bool,
    /// `SetOverlay` and `SetMask` (`+0x448`, `+0x458`): textures by path.
    pub overlay: String,
    pub mask: String,
    /// The last `Play`.
    pub start: MovieStart,
    pub state: MovieState,
    /// `Pause`, until `Resume`.
    pub paused: bool,
}

impl Default for MovieData {
    /// What the class's constructor sets (`FUN_140182490`).
    fn default() -> MovieData {
        MovieData {
            movie: String::new(),
            audio_track: String::new(),
            expected: (0x90, 0x60),
            looping: false,
            hold_last_frame: false,
            default_language_track: true,
            keep_aspect: true,
            overlay: String::new(),
            mask: String::new(),
            start: MovieStart::default(),
            state: MovieState::None,
            paused: false,
        }
    }
}

impl MovieData {
    /// From a form's attributes (`FUN_140182f80`), which starts the movie they name.
    pub fn from_attrs<'a>(a: impl Fn(&str) -> Option<&'a str>) -> MovieData {
        let number = |k: &str| a(k).map(|v| v.trim().parse::<i32>().unwrap_or(0));
        let text = |k: &str| a(k).unwrap_or("").to_owned();
        let d = MovieData::default();
        let flag = |k: &str, default: bool| number(k).map_or(default, |n| n != 0);
        let mut data = MovieData {
            movie: text("Movie"),
            audio_track: text("AudioTrack"),
            expected: (number("MovieWidth").unwrap_or(d.expected.0), number("MovieHeight").unwrap_or(d.expected.1)),
            looping: flag("Looping", d.looping),
            hold_last_frame: flag("HoldLastFrame", d.hold_last_frame),
            default_language_track: flag("DefaultAudioTrack", d.default_language_track),
            keep_aspect: flag("MaintainAspectRatio", d.keep_aspect),
            overlay: text("Overlay"),
            mask: text("Mask"),
            ..d
        };
        data.play();
        data
    }

    /// `Play` (`FUN_1405091b0`): from the start, with the settings as they are.
    pub fn play(&mut self) {
        self.start = MovieStart {
            generation: self.start.generation.wrapping_add(1),
            movie: self.movie.clone(),
            audio_track: self.audio_track.clone(),
            default_language_track: self.default_language_track,
            looping: self.looping,
            hold_last_frame: self.hold_last_frame,
        };
        self.state = if self.movie.is_empty() { MovieState::None } else { MovieState::Playing };
        self.paused = false;
    }

    /// `Pause` and `Resume` (`0x140508d60`, `0x140508d80`), which only reach a movie that is open.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused && self.state == MovieState::Playing;
    }

    /// `IsPlaying` (`0x140508da0`): from `Play` to the end, also while it is paused.
    pub fn is_playing(&self) -> bool {
        self.state == MovieState::Playing
    }

    /// `Finish` (`FUN_140001fd0`): it is over, and no event says so.
    pub fn finish(&mut self) {
        self.state = MovieState::Finished;
    }
}

/// A path as the textures are named in the draw list, `None` for no texture.
fn texture(path: &str) -> Option<Arc<str>> {
    let path = path.trim().replace('\\', "/");
    (!path.is_empty()).then(|| path.into())
}

/// Draws a movie window's picture over its client rect.
pub(crate) fn draw_movie(tree: u32, id: WindowId, w: &Window, m: &MovieData, opacity: f32, clip: &Rect, out: &mut DrawList) {
    let size = (w.client.width().round(), w.client.height().round());
    if m.state == MovieState::None || size.0 < 1.0 || size.1 < 1.0 {
        return;
    }
    let id = MovieId::Window(PreviewId { tree, window: id });
    out.push_clipped(
        Quad {
            dst: w.client,
            src: Rect::new(0.0, 0.0, size.0, size.1),
            tile: None,
            tex: TexRef::Movie(MoviePicture {
                id,
                size,
                keep_aspect: m.keep_aspect,
                overlay: texture(&m.overlay),
                mask: texture(&m.mask),
            }),
            color: [1.0, 1.0, 1.0, opacity],
        },
        clip,
    );
    out.movies.push((id, size));
}

impl WindowTree {
    /// Movie window `id`'s state; `None` for a window of another class.
    pub fn movie_mut(&mut self, id: WindowId) -> Option<&mut MovieData> {
        self.get_mut_unlaid(id)?.movie.as_mut()
    }

    /// Every movie window, whether it shows or not: a movie goes on in one that is hidden.
    pub fn movies(&self) -> impl Iterator<Item = (WindowId, &MovieData)> {
        self.windows().filter_map(|(id, w)| Some((id, w.movie.as_ref()?)))
    }

    /// The movie window `id` started as `generation` could not be opened.
    pub fn movie_failed(&mut self, id: WindowId, generation: u32) {
        if let Some(m) = self.movie_mut(id).filter(|m| m.start.generation == generation) {
            m.state = MovieState::None;
        }
    }

    /// The movie window `id` started as `generation` ran out: `MovieFinished(strMovie)`, if the window itself is shown
    /// (`FUN_140508e50`; that a window above it is hidden stops the event only until the window's picture is due
    /// again, which it always is in one that is not drawn).
    pub fn movie_finished(&mut self, id: WindowId, generation: u32) {
        let shown = self.get(id).is_some_and(|w| w.shown);
        let Some(m) = self.movie_mut(id).filter(|m| m.is_playing() && m.start.generation == generation) else { return };
        m.state = MovieState::Finished;
        let movie = m.start.movie.clone();
        if shown {
            self.push_event("MovieFinished", id, vec![EventArg::Str(movie)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::Parent;
    use crate::UiResources;

    fn movie(attrs: &[(&str, &str)]) -> MovieData {
        MovieData::from_attrs(|k| attrs.iter().find(|a| a.0 == k).map(|a| a.1))
    }

    fn window(tree: &mut WindowTree, attrs: &[(&str, &str)]) -> WindowId {
        let mut w = Window::new("Movie", "Movie");
        w.anchor_offsets = [10.0, 10.0, 210.0, 110.0];
        w.movie = Some(movie(attrs));
        tree.insert(w, Parent::Default)
    }

    #[test]
    fn a_form_starts_the_movie_it_names() {
        let m = movie(&[("Movie", "a.bk2"), ("Looping", "1"), ("DefaultAudioTrack", "0"), ("MovieWidth", "144")]);
        assert!(m.is_playing() && m.start.looping && !m.start.default_language_track && m.keep_aspect);
        assert_eq!((m.start.movie.as_str(), m.expected), ("a.bk2", (144, 96)));
        let m = movie(&[("Movie", "")]);
        assert!(!m.is_playing() && !m.looping && m.default_language_track);
    }

    #[test]
    fn play_takes_the_settings_and_finish_ends_it() {
        let mut m = movie(&[]);
        m.movie = "b.bk2".into();
        m.play();
        m.looping = true;
        assert!(!m.start.looping);
        m.set_paused(true);
        assert!(m.paused && m.is_playing());
        m.finish();
        assert!(!m.is_playing());
        let before = m.start.generation;
        m.play();
        assert!(m.is_playing() && m.start.looping && !m.paused && m.start.generation != before);
    }

    #[test]
    fn the_end_is_told_to_a_window_that_shows() {
        let mut tree = WindowTree::default();
        let id = window(&mut tree, &[("Movie", "a.bk2")]);
        let generation = tree.movie_mut(id).unwrap().start.generation;
        tree.movie_finished(id, generation + 1);
        assert!(tree.movie_mut(id).unwrap().is_playing(), "another start's end");
        tree.movie_finished(id, generation);
        tree.movie_finished(id, generation);
        let events = tree.take_events();
        assert_eq!(events.len(), 1);
        assert_eq!((events[0].name.as_str(), &events[0].args[..]), ("MovieFinished", &[EventArg::Str("a.bk2".into())][..]));
        tree.movie_mut(id).unwrap().play();
        tree.get_mut(id).unwrap().shown = false;
        tree.movie_finished(id, generation + 1);
        assert!(tree.take_events().is_empty() && !tree.movie_mut(id).unwrap().is_playing());
        assert_eq!(tree.movies().count(), 1);
    }

    #[test]
    fn the_picture_covers_the_client_rect() {
        let mut tree = WindowTree::default();
        tree.set_screen_size(800.0, 600.0);
        let id = window(&mut tree, &[("Movie", "a.bk2"), ("Mask", "UI\\Mask.tex")]);
        let mut res = UiResources::empty();
        tree.layout(&res);
        let mut list = DrawList::default();
        tree.draw(&mut res, &mut list);
        let of = MovieId::Window(PreviewId { tree: tree.id(), window: id });
        assert_eq!(list.movies, [(of, (200.0, 100.0))]);
        let quad = list.quads.iter().find(|q| matches!(q.tex, TexRef::Movie(_))).unwrap();
        assert_eq!(quad.src, Rect::new(0.0, 0.0, 200.0, 100.0));
        let TexRef::Movie(picture) = &quad.tex else { unreachable!() };
        assert_eq!((picture.overlay.as_deref(), picture.mask.as_deref()), (None, Some("UI/Mask.tex")));
    }
}
