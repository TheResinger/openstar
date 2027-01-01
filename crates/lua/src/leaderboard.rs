//! The leaderboard manager (`DAT_140c65a40`, ten slots built by `FUN_1404d3990`) and `LeaderboardLib` (preloaded):
//! the ranked arena and battleground boards the `Leaderboards` addon lists.
//!
//! Slots 0-6 are the PvP boards (`LeaderboardLib.CodeEnumLeaderboardType` `Arena3v3`, `BattlegroundWarrior` ..
//! `BattlegroundSpellslinger`), each holding one board: the last 0x057A PvpLeaderboardData of its type
//! (`generated_filetime` at `+0x10`, the entries copied by `FUN_1404d4400`) and the time of its last request
//! (`+0x18`). The 0x057A handler (`FUN_1404d3cd0`) stores the snapshot and fires `LeaderboardUpdate(eType)`.
//!
//! A board is stale (`FUN_1404d3820`) when it has no snapshot or `GetSystemTimeAsFileTime` is past
//! `generated_filetime` + 1 hour (36,000,000,000 ticks); the clock is the raw UTC one, not the server time.
//! `FUN_1404d3b40` sends a stale board's request (0x0799 PvpLeaderboardRequest for 0-6, 0x079A
//! PveLeaderboardRequest for 7-9) unless one went out less than 5 s (50,000,000 ticks) ago, and returns whether it
//! sent.
//!
//! `GetLeaderboard(eType, tMatchMakingEntry, nPrimeLevel, nMedal)` (`FUN_14076dc20`) returns nothing without a
//! board; for a stale one it asks for an update and returns `{ bUpdateRequested, bReady = false }`; otherwise
//! `{ bReady = true, eType, tEntries, tOwnEntry }`, each entry `{ nRank, nLastRank, strName, eClass, nRating,
//! tTeamMembers = { { strName, eClass }, ... } }`. `tOwnEntry` (`FUN_14076d880`) starts as text 0x6d975 ("---")
//! with id 0; for the battleground boards, when the player's class (23 without a player) is the board's (1-5 →
//! classes 1-5, 6 → 7) it is the character's name and id. The entries whose character id is that id set its
//! `nRank`, `nLastRank` and `nRating` (the last one wins; 0 otherwise).
//!
//! `GetNextUpdate(eType, tMatchMakingEntry)` (`FUN_14076dac0`, `FUN_14076d660`) is text 0xba5b6 ("Next update in
//! $1t") with the time left before the snapshot is an hour old, or text 0xba5b7 ("Next update coming soon!").
//!
//! **PROVISIONAL / not yet:**
//! - the arena board's own entry (type 0): the client takes the player's 3v3 arena team from the team list
//!   (`DAT_140c7de18`, team type 5), which is not kept here, so it stays "---";
//! - the PvE boards (7-9, per world and prime level, `FUN_1404d3f40` / `FUN_1404d41c0` / `FUN_1404d4880`) are not
//!   decoded: `GetLeaderboard` and `GetNextUpdate` treat them as missing;
//! - `$1t`'s duration grammar is not applied: the time left is written as `h:mm:ss`.

use std::cell::RefCell;

use mlua::{Lua, Table, Value};
use openstar_wire::{AnyMessage, PvpLeaderboardEntry};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// Text 0x6d975, "---": the own entry's name when the player is not on the board.
pub const NO_NAME_TEXT: u32 = 0x6d975;
/// Text 0xba5b6, "Next update in $1t".
pub const NEXT_UPDATE_TEXT: u32 = 0xba5b6;
/// Text 0xba5b7, "Next update coming soon!".
pub const UPDATE_SOON_TEXT: u32 = 0xba5b7;
/// The texts this module reads, for the host to load into the unit store.
pub const LEADERBOARD_TEXTS: [u32; 3] = [NO_NAME_TEXT, NEXT_UPDATE_TEXT, UPDATE_SOON_TEXT];

/// The PvP board types, `Arena3v3` .. `BattlegroundSpellslinger`.
const PVP_TYPES: usize = 7;
/// `FUN_1404d3820`: a snapshot is fresh for an hour, in `FILETIME` ticks.
const FRESH_TICKS: u64 = 36_000_000_000;
/// `FUN_1404d3b40`: the gap between two requests for one board.
const REQUEST_GAP_TICKS: u64 = 50_000_000;
/// The class `FUN_14076d880` takes when there is no player unit.
const NO_PLAYER_CLASS: u32 = 23;

/// A PvP board: its last snapshot and request.
#[derive(Debug, Clone, Default)]
pub struct PvpBoard {
    /// `+0x10`: the snapshot's `generated_filetime`, 0 before any.
    pub generated: u64,
    /// The snapshot's entries, in wire order.
    pub entries: Vec<PvpLeaderboardEntry>,
    /// `+0x18`: when the last request went out (`FILETIME`), 0 before any.
    pub last_request: u64,
}

impl PvpBoard {
    /// `FUN_1404d3820`.
    fn stale(&self, now: u64) -> bool {
        self.generated == 0 || now > self.generated.wrapping_add(FRESH_TICKS)
    }
}

/// The leaderboard manager's PvP slots.
#[derive(Debug, Clone, Default)]
pub struct Leaderboards {
    /// By `CodeEnumLeaderboardType` 0-6.
    pub pvp: [PvpBoard; PVP_TYPES],
}

/// The leaderboard manager, kept in [`Units`].
pub type LeaderboardCell = RefCell<Leaderboards>;

impl Units {
    /// Applies 0x057A PvpLeaderboardData (`FUN_1404d3cd0`); returns whether `msg` was it.
    pub(crate) fn apply_leaderboard(&self, msg: &AnyMessage) -> bool {
        let AnyMessage::PvpLeaderboardData(m) = msg else {
            return false;
        };
        let kind = usize::from(m.leaderboard_type);
        {
            let mut l = self.leaderboards.borrow_mut();
            let Some(board) = l.pvp.get_mut(kind) else { return true };
            board.generated = m.generated_filetime;
            board.entries = m.entries.clone();
        }
        self.fire("LeaderboardUpdate", vec![EventArg::Int(kind as i64)]);
        true
    }

    /// `FUN_1404d3b40` for a PvP board: queues 0x0799 unless one went out in the last 5 s; returns whether it did.
    fn request_pvp_board(&self, kind: usize, now: u64) -> bool {
        let mut l = self.leaderboards.borrow_mut();
        let board = &mut l.pvp[kind];
        if !board.stale(now) || (board.last_request != 0 && now < board.last_request.wrapping_add(REQUEST_GAP_TICKS)) {
            return false;
        }
        board.last_request = now;
        drop(l);
        self.push_request(ClientRequest::PvpLeaderboard(openstar_wire::PvpLeaderboardRequest {
            leaderboard_type: kind as u8,
        }));
        true
    }

    pub(crate) fn ui_text(&self, id: u32) -> String {
        self.ui_texts.get(&id).cloned().unwrap_or_default()
    }
}

/// `GetSystemTimeAsFileTime`, from the host's wall clock (0 without one).
fn utc_now(lua: &Lua) -> u64 {
    crate::gamelib::game_info(lua)
        .and_then(|i| i.wall_clock.borrow().as_ref().map(|c| c.utc_now()))
        .unwrap_or(0)
}

/// `FUN_1400f26a0(arg, 1, 10)`: an integer argument, `default` when it is not a number.
fn int_arg(v: &Value, default: i64) -> i64 {
    match v {
        Value::Integer(i) => *i,
        Value::Number(n) => *n as i64,
        _ => default,
    }
}

/// `FUN_14076d880` for a PvP board: the own entry's name and character id.
fn own_identity(lua: &Lua, u: &Units, kind: usize) -> (String, u64) {
    let none = (u.ui_text(NO_NAME_TEXT), 0);
    // Types 1-5 are classes 1-5, type 6 is class 7 (Spellslinger); type 0, the arena, is not built (see above).
    let board_class = match kind {
        1..=5 => kind as u32,
        6 => 7,
        _ => return none,
    };
    let class = u
        .player()
        .and_then(|p| u.get(p))
        .map_or(NO_PLAYER_CLASS, |p| p.class_id);
    if class != board_class {
        return none;
    }
    let name = crate::gamelib::game_info(lua)
        .map(|i| i.character_name.borrow().clone())
        .unwrap_or_default();
    (name, u.player_character().map_or(0, |(_, id)| id))
}

fn get_leaderboard(lua: &Lua, args: mlua::MultiValue) -> mlua::Result<mlua::MultiValue> {
    let kind = int_arg(args.front().unwrap_or(&Value::Nil), 10);
    let Some(u) = units(lua) else {
        return Ok(mlua::MultiValue::new());
    };
    let Some(kind) = usize::try_from(kind).ok().filter(|&k| k < PVP_TYPES) else {
        return Ok(mlua::MultiValue::new());
    };
    let now = utc_now(lua);
    let out = lua.create_table()?;
    if u.leaderboards.borrow().pvp[kind].stale(now) {
        out.set("bUpdateRequested", u.request_pvp_board(kind, now))?;
        out.set("bReady", false)?;
        return Ok(mlua::MultiValue::from_iter([Value::Table(out)]));
    }
    let (own_name, own_id) = own_identity(lua, &u, kind);
    let (mut own_rank, mut own_last, mut own_rating) = (0, 0, 0);
    let entries = lua.create_table()?;
    for e in &u.leaderboards.borrow().pvp[kind].entries {
        let t = lua.create_table()?;
        t.set("nRank", e.rank)?;
        t.set("nLastRank", e.last_rank)?;
        t.set("strName", e.name.to_string_lossy())?;
        t.set("eClass", e.class_id)?;
        t.set("nRating", e.rating)?;
        let members = lua.create_table()?;
        for m in &e.team_members {
            let mt = lua.create_table()?;
            mt.set("strName", m.name.to_string_lossy())?;
            mt.set("eClass", m.class_id)?;
            members.push(mt)?;
        }
        t.set("tTeamMembers", members)?;
        entries.push(t)?;
        if e.character_id == own_id {
            (own_rank, own_last, own_rating) = (e.rank, e.last_rank, e.rating);
        }
    }
    let own = lua.create_table()?;
    own.set("strName", own_name)?;
    own.set("nRank", own_rank)?;
    own.set("nLastRank", own_last)?;
    own.set("nRating", own_rating)?;
    out.set("bReady", true)?;
    out.set("eType", kind)?;
    out.set("tEntries", entries)?;
    out.set("tOwnEntry", own)?;
    Ok(mlua::MultiValue::from_iter([Value::Table(out)]))
}

fn next_update(lua: &Lua, kind: Value) -> mlua::Result<String> {
    let Some(u) = units(lua) else { return Ok(String::new()) };
    let generated = usize::try_from(int_arg(&kind, 10))
        .ok()
        .and_then(|k| u.leaderboards.borrow().pvp.get(k).map(|b| b.generated))
        .unwrap_or(0);
    let now = utc_now(lua);
    let left_ms = generated.wrapping_add(FRESH_TICKS).saturating_sub(now) / 10_000;
    if generated == 0 || now >= generated.wrapping_add(FRESH_TICKS) || left_ms == 0 {
        return Ok(u.ui_text(UPDATE_SOON_TEXT));
    }
    // "Next update in $1t": the formatter writes milliseconds as a clock.
    Ok(crate::weasel::format(&u.ui_text(NEXT_UPDATE_TEXT), &[crate::weasel::Arg::number(left_ms as f64)], None))
}

/// `LeaderboardLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct LeaderboardLib;

impl ApiModule for LeaderboardLib {
    fn name(&self) -> &'static str {
        "LeaderboardLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "LeaderboardLib")?;
        t.set("GetLeaderboard", lua.create_function(get_leaderboard)?)?;
        t.set(
            "GetNextUpdate",
            lua.create_function(|lua, (kind, _entry): (Value, Value)| next_update(lua, kind))?,
        )?;
        Ok(t)
    }
}
