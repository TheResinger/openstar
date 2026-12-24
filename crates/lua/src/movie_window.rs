//! The `BinkWindow` class's natives (method table `0x140c599d0`, registered by `FUN_140509470` for the form class
//! `Movie`) over [`openstar_ui::movie`]: which movie a window plays, and how. The client plays it. Written up in
//! `spec/rules/movies.md`.
//!
//! `Apollo.MovieWindow`'s natives (`MovieWindowSetMovie` and so on, `0x140c58560`), of the class this one is built on,
//! are not built: no form class makes such a window, and no stock addon calls them.

use mlua::{Lua, UserDataMethods, Value, Variadic};
use openstar_ui::{MovieData, WindowId};

use crate::costume::to_integer;
use crate::window::{read, string_arg, ui, Wnd};

type Args = Variadic<Value>;

/// Runs `f` on a movie window's state; nothing on a window of another class.
fn with(lua: &Lua, id: WindowId, f: impl FnOnce(&mut MovieData)) -> mlua::Result<()> {
    let ui = ui(lua)?;
    if let Some(m) = ui.tree.borrow_mut().movie_mut(id) {
        f(m);
    }
    Ok(())
}

fn int(lua: &Lua, args: &Args) -> i32 {
    args.first().map_or(0, |v| to_integer(lua, v)) as i32
}

/// A flag as the natives take it: anything but nil and false.
fn truthy(args: &Args) -> bool {
    !matches!(args.first(), None | Some(Value::Nil | Value::Boolean(false)))
}

/// `SetMask`, which the costume window has too (`0x140509980`).
pub(crate) fn set_mask(lua: &Lua, id: WindowId, mask: String) -> mlua::Result<()> {
    with(lua, id, |m| m.mask = mask)
}

pub(crate) fn add_movie_methods<M: UserDataMethods<Wnd>>(m: &mut M) {
    // 0x1405098a0: what the next `Play` plays.
    m.add_method("SetMovie", |lua, this, args: Args| {
        let movie = string_arg(args.first());
        with(lua, this.0, |m| m.movie = movie)
    });
    // 0x140509910. The costume window has one too, which is not built.
    m.add_method("SetOverlay", |lua, this, args: Args| {
        let overlay = string_arg(args.first());
        with(lua, this.0, |m| m.overlay = overlay)
    });
    // 0x1405099f0, the one function under both names: either sets the height (vtable `+0x258`, `FUN_140182300`). The
    // class uses neither size.
    for name in ["SetExpectedMovieWidth", "SetExpectedMovieHeight"] {
        m.add_method(name, |lua, this, args: Args| {
            let size = int(lua, &args);
            with(lua, this.0, |m| m.expected.1 = size)
        });
    }
    // 0x140509a80.
    m.add_method("SetAudioTrack", |lua, this, args: Args| {
        let tracks = string_arg(args.first());
        with(lua, this.0, |m| m.audio_track = tracks)
    });
    // 0x140509af0, 0x140509b50, 0x140509bb0, 0x140509c10.
    m.add_method("SetLooping", |lua, this, args: Args| with(lua, this.0, |m| m.looping = truthy(&args)));
    m.add_method("SetHoldLastFrame", |lua, this, args: Args| with(lua, this.0, |m| m.hold_last_frame = truthy(&args)));
    m.add_method("SetDefaultLanguageAudioTrack", |lua, this, args: Args| {
        with(lua, this.0, |m| m.default_language_track = truthy(&args))
    });
    m.add_method("SetMaintainAspectRatio", |lua, this, args: Args| with(lua, this.0, |m| m.keep_aspect = truthy(&args)));
    // 0x140509c70, 0x140509c90, 0x140509cb0, 0x140509cd0, 0x140509d10.
    m.add_method("Play", |lua, this, _: Args| with(lua, this.0, MovieData::play));
    m.add_method("Pause", |lua, this, _: Args| with(lua, this.0, |m| m.set_paused(true)));
    m.add_method("Resume", |lua, this, _: Args| with(lua, this.0, |m| m.set_paused(false)));
    m.add_method("IsPlaying", |lua, this, _: Args| {
        Ok(read(lua, this.0, |w| w.movie.as_ref().is_some_and(MovieData::is_playing))?.unwrap_or(false))
    });
    m.add_method("Finish", |lua, this, _: Args| with(lua, this.0, MovieData::finish));
}
