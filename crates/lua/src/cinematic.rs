//! The scripted cinematics' side of the addons (`spec/rules/cinematics.md` §8).
//!
//! The stock addon `Cinematics` hears `CinematicsNotify(strMessage, 0)` and asks the player; its buttons call the globals
//! `Cinematics_Play` (`FUN_14050bd70`, which accepts and tells the server) and `Cinematics_Cancel` (`FUN_14050a350`, which
//! does nothing of the kind). `CinematicsCancel`, which it hears too, is raised nowhere in the client.
//! `GameLib.UIStartCinematics` and `UIExitCinematics` (`0x1406f85c0`, `0x1406f8680`) bring the bars and take them away, and
//! `WhiteOutFadeIn` and `WhiteOutFadeOut` (`0x1406f8730`, `0x1406f87c0`) a white cover; no stock addon calls them.
//!
//! The host plays the cinematics: what is asked of it waits in [`Units::drain_cinematic_requests`].

use mlua::{Lua, Table};

use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// What an addon asks of the host's cinematics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CinematicRequest {
    /// Play the one the player was asked about.
    Play,
    Bars(bool),
    WhiteOut(bool),
}

impl Units {
    /// 0x0232 of a cinematic the player is asked about (`FUN_1405cd990`): `CinematicsNotify`.
    pub fn notify_cinematic(&self) {
        let message = openstar_rules::cinematic::NOTICE.to_string();
        self.fire("CinematicsNotify", vec![EventArg::Str(message), EventArg::Int(0)]);
    }

    /// 0x0229 at its time (`FUN_1405cd200`): `StoryPanelDialog_Hide`.
    pub fn hide_story_panel(&self) {
        self.fire("StoryPanelDialog_Hide", Vec::new());
    }

    pub fn drain_cinematic_requests(&self) -> Vec<CinematicRequest> {
        self.cinematic_requests.take()
    }

    /// A `LocalizedText` of a cinematic as it is read, with the player as its argument (`FUN_1405cecb0`).
    pub fn cinematic_text(&self, text: &str) -> String {
        crate::weasel::format(text, &self.player_arg().into_iter().collect::<Vec<_>>(), None)
    }
}

fn asks(lua: &Lua, request: CinematicRequest) -> mlua::Result<mlua::Function> {
    lua.create_function(move |lua, _: mlua::MultiValue| {
        if let Some(u) = units(lua) {
            u.cinematic_requests.borrow_mut().push(request);
        }
        Ok(())
    })
}

/// The in-game global `name`, if it is one of these.
pub(crate) fn global(lua: &Lua, name: &str) -> mlua::Result<Option<mlua::Function>> {
    match name {
        "Cinematics_Play" => asks(lua, CinematicRequest::Play).map(Some),
        "Cinematics_Cancel" => lua.create_function(|_, _: mlua::MultiValue| Ok(())).map(Some),
        _ => Ok(None),
    }
}

/// Adds `UIStartCinematics`, `UIExitCinematics`, `WhiteOutFadeIn` and `WhiteOutFadeOut` to `GameLib`.
pub(crate) fn add_cinematic_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    for (name, request) in [
        ("UIStartCinematics", CinematicRequest::Bars(true)),
        ("UIExitCinematics", CinematicRequest::Bars(false)),
        ("WhiteOutFadeIn", CinematicRequest::WhiteOut(true)),
        ("WhiteOutFadeOut", CinematicRequest::WhiteOut(false)),
    ] {
        t.set(name, asks(lua, request)?)?;
    }
    Ok(())
}
