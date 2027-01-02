//! The full-screen movies (`FUN_14001c590`, vtable `0x140b552f0`, `spec/rules/movies.md` §4): the logos and the
//! trailer of a first start, and the story intro of a character that has just been made. One plays over everything,
//! on black, with its subtitles, until it is over or Escape is pressed.

use std::sync::Arc;
use std::time::Instant;

use openstar_audio::StreamOpener;
use openstar_lua::openstar_ui::font::{FontDef, TextStyle};
use openstar_lua::openstar_ui::render::draw_text;
use openstar_lua::openstar_ui::tree::TextFlags;
use openstar_lua::openstar_ui::{Color, DrawList, MovieId, MoviePicture, Quad, Rect, TexRef, UiResources};
use openstar_lua::openstar_rules::movies::{self as rules, flag, Subtitles};
use openstar_vfs::tbl::Tbl;
use openstar_vfs::FileSystem;
use winit::event::{ElementState, WindowEvent};
use winit::keyboard::{Key, NamedKey};

use crate::movies::{MovieView, Player, Source, Status, LANGUAGE};

/// The subtitles' font (`FUN_14001cf60`): its size in pixels where the picture is as large as the movie, and how far
/// the text stays from the bottom of the window. **PROVISIONAL**: the last argument of the font's creation, 0x10, is
/// taken for the shadow the UI's fonts have.
const SUBTITLE_FACE: &str = "Cube Offc Cond";
const SUBTITLE_SIZE: f32 = 30.0;
const SUBTITLE_MARGIN: f32 = 10.0;

/// A `BinkMovie.tbl` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: u32,
    pub path: String,
    pub flags: u32,
}

/// `BinkMovie.tbl`.
pub fn table(fs: &FileSystem) -> Vec<Row> {
    let table = fs.read("ClientData://DB/BinkMovie.tbl").map_err(|e| e.to_string());
    let table = match table.and_then(|b| Tbl::parse(&b).map_err(|e| e.to_string())) {
        Ok(table) => table,
        Err(e) => {
            log::warn!(target: "movies", "BinkMovie.tbl: {e}");
            return Vec::new();
        }
    };
    let columns = ["ID", "binkMovieAssetPath", "flags"].map(|c| table.field_index(c));
    let [Some(id), Some(path), Some(flags)] = columns else { return Vec::new() };
    let row = |r| Row { id: table.get_uint(r, id), path: table.get_string(r, path), flags: table.get_uint(r, flags) };
    (0..table.record_count()).map(row).collect()
}

/// The row of a movie by its ID, or one for a file that has none: played as the intros are.
pub fn row(fs: &FileSystem, movie: &str) -> Option<Row> {
    let rows = table(fs);
    match movie.parse::<u32>() {
        Ok(id) => rows.into_iter().find(|r| r.id == id),
        Err(_) => {
            let flags = flag::HOLD_LAST_FRAME | flag::SPACE_SKIPS | flag::LANGUAGE_TRACK;
            Some(rows.into_iter().find(|r| r.path == movie).unwrap_or(Row { id: 0, path: movie.into(), flags }))
        }
    }
}

/// A movie on the whole screen.
pub struct Cinematic {
    flags: u32,
    player: Player,
    size: (u32, u32),
    volume: f32,
    subtitles: Subtitles,
    /// The text ID of the subtitle that shows and its text.
    text: (u32, String),
    focused: bool,
    skipped: bool,
}

impl Cinematic {
    /// Start `row`. `subtitles` is `draw.subtitles`; `volume` stays as it is until the movie ends, as in the client,
    /// which sets it once (`FUN_14001c8c0`).
    pub fn start(fs: &Arc<FileSystem>, row: &Row, subtitles: bool, sound: Option<StreamOpener>, volume: f32) -> Cinematic {
        let has = |f: u32| row.flags & f != 0;
        let track = if has(flag::LANGUAGE_TRACK) { rules::language_track(LANGUAGE) } else { 0 };
        let source = Source { path: row.path.clone(), tracks: vec![track], looping: false };
        let rows = (subtitles || has(flag::ALWAYS_SUBTITLED)).then(|| {
            let table = fs.read("ClientData://DB/BinkMovieSubtitle.tbl").ok()?;
            Some(Subtitles::load(&openstar_tables::format::Tbl::parse(table).ok()?, row.id))
        });
        log::info!(target: "movies", "full screen: {} (flags {:#x})", row.path, row.flags);
        Cinematic {
            flags: row.flags,
            player: Player::start(fs, source, sound),
            size: (0, 0),
            volume,
            subtitles: rows.flatten().unwrap_or_default(),
            text: Default::default(),
            focused: true,
            skipped: false,
        }
    }

    /// The window's messages while it plays (`FUN_14001cbc0`), none of which anything else gets.
    pub fn window_event(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::Focused(focused) => self.focused = *focused,
            WindowEvent::KeyboardInput { event: key, .. } if key.state == ElementState::Pressed => {
                self.skipped |= skips(self.flags, &key.logical_key);
            }
            _ => {}
        }
    }

    /// Escape from a controller, which no window event brings.
    pub fn escape(&mut self) {
        self.skipped |= skips(self.flags, &Key::Named(NamedKey::Escape));
    }

    /// Go on by a frame; `text` gives a `LocalizedText`. Whether the movie is over, skipped or could not be played.
    pub fn tick(&mut self, text: impl Fn(u32) -> String) -> bool {
        if self.skipped {
            self.player.finish();
            return true;
        }
        let paused = !self.focused && self.flags & flag::PAUSE_IN_BACKGROUND != 0;
        let over = self.player.tick(true, paused, self.volume, Instant::now()) != Status::Playing;
        let id = self.subtitles.at(self.player.playback().milliseconds());
        if id != self.text.0 {
            self.text = (id, if id == 0 { String::new() } else { text(id) });
        }
        if let Some(view) = self.view() {
            self.size = (view.frame.planes.width, view.frame.planes.height);
        }
        over
    }

    pub fn view(&self) -> Option<MovieView> {
        self.player.view(MovieId::Screen)
    }

    /// Whether the cursor shows over it.
    pub fn shows_cursor(&self) -> bool {
        self.flags & flag::CURSOR != 0
    }

    /// Whether a capture is to wait for its picture.
    pub fn pending(&self) -> bool {
        self.player.pending()
    }

    /// Draw it (`FUN_14001cf60`): the picture as large as fits in the middle of a black window, and the subtitle at
    /// the bottom, in the middle, as large as the picture.
    pub fn draw(&self, (width, height): (f32, f32), res: &mut UiResources) -> DrawList {
        let mut list = DrawList::default();
        let screen = Rect::new(0.0, 0.0, width, height);
        list.fill(screen, [0.0, 0.0, 0.0, 1.0], &screen);
        let Some([_, top, _, bottom]) = rules::picture_rect(self.size, (width, height), true) else { return list };
        list.push_clipped(
            Quad {
                dst: screen,
                src: screen,
                tile: None,
                tex: TexRef::Movie(Box::new(MoviePicture {
                    id: MovieId::Screen,
                    size: (width, height),
                    keep_aspect: true,
                    overlay: None,
                    mask: None,
                })),
                color: [1.0; 4],
            },
            &screen,
        );
        if !self.text.1.is_empty() {
            let pixels = (SUBTITLE_SIZE * (bottom - top) / self.size.1 as f32 + 0.5).floor();
            let font = FontDef {
                name: SUBTITLE_FACE.into(),
                face: SUBTITLE_FACE.into(),
                // The UI's sizes are in points.
                size: pixels * 0.75,
                bold: false,
                italic: false,
                shadow: true,
                outline: false,
            };
            let style = TextStyle { font, color: Color::WHITE };
            let flags = TextFlags { center: true, bottom: true, wordbreak: true, ..TextFlags::default() };
            let rect = Rect::new(0.0, 0.0, width, height - SUBTITLE_MARGIN);
            draw_text(res, &[(&self.text.1, &style)], rect, flags, 1.0, &screen, &mut list);
        }
        list
    }
}

/// Whether a key ends a movie with these flags.
fn skips(flags: u32, key: &Key) -> bool {
    let ends = match key {
        Key::Named(NamedKey::Escape) => true,
        Key::Named(NamedKey::Space) => flags & flag::SPACE_SKIPS != 0,
        _ => false,
    };
    ends && flags & flag::NO_SKIP == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_and_maybe_space_skip() {
        let (escape, space) = (Key::Named(NamedKey::Escape), Key::Named(NamedKey::Space));
        assert!(skips(44, &escape) && skips(44, &space) && skips(0, &escape) && !skips(0, &space));
        assert!(!skips(44 | flag::NO_SKIP, &escape) && !skips(44, &Key::Named(NamedKey::Enter)));
    }
}
