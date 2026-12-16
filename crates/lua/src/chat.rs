//! The chat manager (`DAT_140c658a0`): its channels, emote commands and posted lines, `ChatSystemLib` (preloaded) and the
//! `Game.ChatChannel` class.
//!
//! ## Channels
//!
//! The manager keeps its channels at `+0x00` (count `+0x08`), sorted by (type, unique id) (`FUN_140401220` looks
//! one up). A channel (0x138 bytes, `FUN_140401690`) holds the member flags at `+0x00` (bit 0 owner, 1 moderator,
//! 2 muted, per 0x01BC ChatChannelJoined), its own flags at `+0x04` (bit 0 the profanity filter), the
//! `ChatChannel.tbl` row at `+0x08` (type = `ID`), the unique id at `+0x10`, and these strings: `+0x18` the
//! `localizedTextIdName` text, `+0x38` / `+0x58` `universalCommand00/01`, `+0x78` `localizedTextIdCommand`,
//! `+0x98` `localizedTextIdAbbreviation` and `+0xb8` / `+0xd8` `localizedTextIdAlternate00/01`; `+0x118` the Lua
//! value `SetData` stores.
//!
//! The manager's setup (`FUN_140404ee0`) builds one channel with unique id 0 for each `ChatChannel.tbl` row with
//! flag 0x8 and without flag 0x80. Joinable channels (flag 0x80) come from 0x01BC (`FUN_1404039f0`), and the guild,
//! society and war party ones from `FUN_140403e90`: neither is built here yet, nor the zone renames of 0x01DA.
//!
//! `GetChannels` (`FUN_140730890`) lists them in that order, without those whose row has flag 0x100 (`Support`),
//! as `Game.ChatChannel` handles (`FUN_140433380`) that hold (type, unique id) and look the channel up on each
//! call: a method on a channel that is gone returns nothing.
//!
//! ## Emotes
//!
//! The manager's setup (`FUN_1404050c0`) walks `Emotes.tbl` in row order. For each row it reads the text of
//! `localizedTextIdCommand` (row `+0x40`) with `FUN_14034bdd0`, which never returns null (an id with no text gives
//! the empty string `DAT_140b7b704`), pushes a copy onto the vector at `+0x38` and registers it as a slash command
//! handled by `FUN_140405e90`. It also registers an alternate spelling (`+0x48`) and the row's
//! `universalCommand00/01` strings (`+0x60` / `+0x68`) as commands, which nothing here reads yet.
//!
//! `GetEmotes` (`FUN_1407312b0`) returns the `+0x38` vector as a Lua sequence, so it holds one entry per row,
//! empty strings included: the `ChatLog` addon skips the empty ones itself.
//!
//! ## Posting
//!
//! `PostOnChannel` (`FUN_140730980`) queues `ChatMessage` through the manager's message path (see
//! [`post_on_channel`]); messages from the server do not reach it yet.

use mlua::{Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// A `ChatChannel.tbl` row with its texts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelRow {
    /// `ID`: the channel type (`ChatSystemLib.ChatChannel_*`).
    pub id: u32,
    /// `flags`.
    pub flags: u32,
    /// `localizedTextIdName`'s text.
    pub name: String,
    /// `localizedTextIdCommand`'s text.
    pub command: String,
    /// `localizedTextIdAbbreviation`'s text.
    pub abbreviation: String,
    /// `localizedTextIdAlternate00/01`'s texts.
    pub alternates: [String; 2],
}

/// Row flag 0x8: the manager's setup builds the channel.
const BUILT_AT_SETUP: u32 = 0x8;
/// Row flag 0x80: a joinable channel, built when the server joins the player to it.
const JOINABLE: u32 = 0x80;
/// Row flag 0x100: left out of `GetChannels`.
const NOT_LISTED: u32 = 0x100;
/// Row flag 0x4: one the player can send on (`FUN_140401cb0`).
const SENDABLE: u32 = 0x4;

/// `ChatChannel_Party`, `_Custom` and `_Instance`.
const PARTY: u32 = 7;
const CUSTOM: u32 = 0x12;
const INSTANCE: u32 = 0x20;
/// The guild, society and war party types, whose `CanSend` asks the guild's rank permissions (`FUN_1405845f0`).
const GUILD_TYPES: [u32; 6] = [0xf, 0x10, 0x11, 0x1d, 0x1e, 0x2f];

/// One channel.
#[derive(Debug, Clone, PartialEq)]
pub struct Channel {
    /// Index into the rows.
    row: usize,
    /// `+0x10`.
    pub unique_id: u64,
    /// `+0x00`: bit 0 owner, 1 moderator, 2 muted.
    pub member_flags: u32,
    /// `+0x04` bit 0.
    pub profanity: bool,
}

/// The chat manager's channels.
#[derive(Debug, Default)]
pub struct ChatChannels {
    rows: Vec<ChatChannelRow>,
    channels: Vec<Channel>,
}

impl ChatChannels {
    fn row(&self, c: &Channel) -> &ChatChannelRow {
        &self.rows[c.row]
    }

    fn find(&self, kind: u32, unique_id: u64) -> Option<usize> {
        self.channels.iter().position(|c| self.rows[c.row].id == kind && c.unique_id == unique_id)
    }
}

impl Units {
    /// `ChatChannel.tbl` in row order; builds the channels the manager's setup does (module docs).
    pub fn with_chat_channels(self, rows: Vec<ChatChannelRow>) -> Units {
        {
            let mut cc = self.chat.borrow_mut();
            let mut channels: Vec<Channel> = rows
                .iter()
                .enumerate()
                .filter(|(_, r)| r.flags & BUILT_AT_SETUP != 0 && r.flags & JOINABLE == 0)
                .map(|(row, _)| Channel { row, unique_id: 0, member_flags: 0, profanity: false })
                .collect();
            channels.sort_by_key(|c| (rows[c.row].id, c.unique_id));
            channels.dedup_by_key(|c| (rows[c.row].id, c.unique_id));
            *cc = ChatChannels { rows, channels };
        }
        self
    }

    /// `FUN_140401cb0`: whether the player can send on a channel.
    fn can_send(&self, cc: &ChatChannels, c: &Channel) -> bool {
        let row = cc.row(c);
        if row.flags & SENDABLE == 0 {
            return false;
        }
        let groups = self.groups();
        match row.id {
            // An open-world primary group, or an instance group with a stowed one.
            PARTY => match &groups.primary {
                None => false,
                Some(g) => g.flags & crate::group::FLAG_OPEN_WORLD != 0 || groups.secondary.is_some(),
            },
            // No guilds yet, so no rank to send with.
            t if GUILD_TYPES.contains(&t) => false,
            CUSTOM => c.member_flags & 0xc == 0,
            INSTANCE => groups.primary.as_ref().is_some_and(|g| g.flags & crate::group::FLAG_OPEN_WORLD == 0),
            _ => true,
        }
    }
}

/// A `Game.ChatChannel` handle: (type, unique id).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaChatChannel {
    pub kind: u32,
    pub unique_id: u64,
}

fn handle(v: &Value) -> Option<LuaChatChannel> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaChatChannel>().ok().map(|h| *h)
}

/// Runs `f` on the channel `this` names; nothing when it is not a channel or the channel is gone.
fn with_channel<R>(
    lua: &Lua,
    this: &Value,
    f: impl FnOnce(&Units, &ChatChannels, &Channel) -> mlua::Result<R>,
) -> mlua::Result<Option<R>> {
    let (Some(h), Some(u)) = (handle(this), units(lua)) else { return Ok(None) };
    let cc = u.chat.borrow();
    match cc.find(h.kind, h.unique_id) {
        Some(i) => f(&u, &cc, &cc.channels[i]).map(Some),
        None => Ok(None),
    }
}

fn with_channel_mut(lua: &Lua, this: &Value, f: impl FnOnce(&mut Channel)) {
    let (Some(h), Some(u)) = (handle(this), units(lua)) else { return };
    let mut cc = u.chat.borrow_mut();
    if let Some(i) = cc.find(h.kind, h.unique_id) {
        f(&mut cc.channels[i]);
    }
}

/// The registry table `SetData` keeps each channel's value in, by unique id string.
const DATA_KEY: &str = "openstar.chat_channel_data";

fn data_table(lua: &Lua) -> mlua::Result<Table> {
    match lua.named_registry_value::<Option<Table>>(DATA_KEY)? {
        Some(t) => Ok(t),
        None => {
            let t = lua.create_table()?;
            lua.set_named_registry_value(DATA_KEY, &t)?;
            Ok(t)
        }
    }
}

/// `GetUniqueId` (`FUN_140691820`): `type + (unique id << 32)`, formatted `%llu`.
fn unique_id_string(kind: u32, unique_id: u64) -> String {
    (u64::from(kind).wrapping_add(unique_id << 32)).to_string()
}

impl UserData for LuaChatChannel {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_140691420.
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(matches!((handle(&a), handle(&b)), (Some(a), Some(b)) if a == b))
        });
        m.add_function("GetUniqueId", |lua, this: Value| {
            with_channel(lua, &this, |_, cc, c| Ok(unique_id_string(cc.row(c).id, c.unique_id)))
        });
        // FUN_140691910 / FUN_1406919c0 / FUN_140691a70.
        m.add_function("GetName", |lua, this: Value| with_channel(lua, &this, |_, cc, c| Ok(cc.row(c).name.clone())));
        m.add_function("GetCommand", |lua, this: Value| {
            with_channel(lua, &this, |_, cc, c| Ok(cc.row(c).command.clone()))
        });
        m.add_function("GetAbbreviation", |lua, this: Value| {
            with_channel(lua, &this, |_, cc, c| Ok(cc.row(c).abbreviation.clone()))
        });
        // FUN_140691b20: alternate 0 or 1; nothing for any other index.
        m.add_function("GetAlternate", |lua, (this, i): (Value, i64)| {
            let alt = with_channel(lua, &this, |_, cc, c| {
                Ok(usize::try_from(i).ok().and_then(|i| cc.row(c).alternates.get(i).cloned()))
            })?;
            match alt.flatten() {
                Some(s) => Ok(MultiValue::from_vec(vec![Value::String(lua.create_string(s)?)])),
                None => Ok(MultiValue::new()),
            }
        });
        // FUN_140691c10.
        m.add_function("GetType", |lua, this: Value| with_channel(lua, &this, |_, cc, c| Ok(cc.row(c).id)));
        // FUN_140691c90 .. FUN_140691e80: false for a channel that is gone.
        m.add_function("IsCustom", |lua, this: Value| {
            Ok(with_channel(lua, &this, |_, cc, c| Ok(cc.row(c).id == CUSTOM))?.unwrap_or(false))
        });
        for (name, bit) in [("IsOwner", 0x1u32), ("IsModerator", 0x2), ("IsMuted", 0x4)] {
            m.add_function(name, move |lua, this: Value| {
                Ok(with_channel(lua, &this, |_, _, c| Ok(c.member_flags & bit != 0))?.unwrap_or(false))
            });
        }
        m.add_function("CanSend", |lua, this: Value| {
            Ok(with_channel(lua, &this, |u, cc, c| Ok(u.can_send(cc, c)))?.unwrap_or(false))
        });
        // FUN_1406920a0 / FUN_140692130: argument 2's truth.
        m.add_function("SetProfanity", |lua, (this, on): (Value, Value)| {
            let on = !matches!(on, Value::Nil | Value::Boolean(false));
            with_channel_mut(lua, &this, |c| c.profanity = on);
            Ok(())
        });
        m.add_function("GetProfanity", |lua, this: Value| with_channel(lua, &this, |_, _, c| Ok(c.profanity)));
        // FUN_140691f90 / FUN_140692020: any Lua value, kept per channel.
        m.add_function("SetData", |lua, (this, data): (Value, Value)| {
            if let Some(key) = with_channel(lua, &this, |_, cc, c| Ok(unique_id_string(cc.row(c).id, c.unique_id)))? {
                data_table(lua)?.set(key, data)?;
            }
            Ok(())
        });
        m.add_function("GetData", |lua, this: Value| {
            match with_channel(lua, &this, |_, cc, c| Ok(unique_id_string(cc.row(c).id, c.unique_id)))? {
                Some(key) => data_table(lua)?.get::<Value>(key),
                None => Ok(Value::Nil),
            }
        });
        for &(name, addr) in CHANNEL_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("ChatChannel:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
    }
}

/// The `Game.ChatChannel` methods (`0x140c5ceb0`) not built here.
const CHANNEL_NOT_BUILT: &[(&str, u64)] = &[
    ("Send", 0x140691f00),
    ("GetMembers", 0x140692610),
    ("GetBans", 0x140692760),
    ("RequestMembers", 0x1406928b0),
    ("SetModerator", 0x1406921c0),
    ("SetMute", 0x140692930),
    ("PassOwner", 0x140692a60),
    ("Leave", 0x140692bc0),
    ("CanLeave", 0x140692b40),
    ("Kick", 0x140692c40),
    ("SetPassword", 0x140692d20),
    ("Post", 0x140692df0),
];

fn channels(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    if let Some(u) = units(lua) {
        let cc = u.chat.borrow();
        for c in &cc.channels {
            let row = cc.row(c);
            if row.flags & NOT_LISTED == 0 {
                out.push(LuaChatChannel { kind: row.id, unique_id: c.unique_id })?;
            }
        }
    }
    Ok(out)
}

impl Units {
    /// The emote commands, one per `Emotes.tbl` row in row order (`localizedTextIdCommand`'s text, empty when it
    /// has none).
    pub fn with_emotes(mut self, emotes: Vec<String>) -> Units {
        self.emotes = emotes;
        self
    }
}

fn emotes(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    if let Some(u) = units(lua) {
        for e in &u.emotes {
            out.push(e.as_str())?;
        }
    }
    Ok(out)
}

/// `ChatChannel_Command`: the type whose text the filter copies as is.
const COMMAND: u32 = 1;
/// The type a message goes to when its own has no channel (`FUN_1404045c0`'s caller falls back to `(4, 0)`).
const FALLBACK: u32 = 4;
/// The most UTF-16 units the filter keeps (`FUN_1400a7f20(.., 499)` and its `0x1f3` check).
const MAX_TEXT: usize = 499;

/// `FUN_1403e0ae0`: whether the chat text filter keeps a UTF-16 unit. Control units (below 0x1f, 0x7f..0x9f), the
/// soft hyphen 0xad, the no-break space 0xa0 (which `FUN_140402720` keeps anyway), the line and paragraph
/// separators 0x2028/0x2029, 0xd0a, the byte-order mark 0xfeff, 0xfdd0..0xfdef and 0xfffe/0xffff are dropped. 0x1f
/// itself is kept, as the client's test is `< 0x1f`.
fn chat_unit_allowed(c: u16) -> bool {
    let dropped = c < 0x1f
        || matches!(c, 0x7f | 0xa0 | 0xad)
        || (0x80..0xa0).contains(&c)
        || (0x2028..=0x2029).contains(&c)
        || c == 0xd0a
        || c > 0xfffd
        || c == 0xfeff
        || (0xfdd0..0xfdf0).contains(&c);
    !dropped
}

/// `FUN_140402720`: the text a message on a channel of type `kind` carries. The command channel's is the text as
/// is; any other's keeps the units [`chat_unit_allowed`] passes and 0xa0, up to [`MAX_TEXT`] of them. A `<` followed
/// by `!`, `#`, `*` (the format codes that reset, toggle alien and toggle role-play text), `@`, `I`, `Q`, `i`, `l`
/// (links) or `n` starts a tag (the switch at `0x140402838`), which this filter does not parse yet: such text
/// raises an error. Any other `<` is kept as a character.
fn chat_text(kind: u32, text: &str) -> mlua::Result<String> {
    if kind == COMMAND {
        return Ok(text.to_owned());
    }
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut out = Vec::with_capacity(units.len().min(MAX_TEXT));
    for (i, &c) in units.iter().enumerate() {
        if out.len() >= MAX_TEXT {
            break;
        }
        if !chat_unit_allowed(c) && c != 0xa0 {
            continue;
        }
        if c == u16::from(b'<') {
            if let Some(&n) = units.get(i + 1).filter(|&&n| b"!#*@IQiln".iter().any(|&t| u16::from(t) == n)) {
                return Err(mlua::Error::runtime(format!(
                    "chat text tag <{} is not implemented (client FUN_140402720)",
                    char::from_u32(n.into()).unwrap_or('?')
                )));
            }
        }
        out.push(c);
    }
    Ok(String::from_utf16_lossy(&out))
}

/// `luaL_checkinteger` (`FUN_140056d60`): a number, or a string that converts to one, truncated.
fn check_integer(v: &Value, arg: usize) -> mlua::Result<i64> {
    let n = match v {
        Value::Integer(i) => return Ok(*i),
        Value::Number(n) => Some(*n),
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()),
        _ => None,
    };
    n.map(|n| n as i64).ok_or_else(|| {
        let got = if matches!(v, Value::Nil) { "no value" } else { v.type_name() };
        mlua::Error::runtime(format!("bad argument #{arg} to 'PostOnChannel' (number expected, got {got})"))
    })
}

/// `ChatSystemLib.PostOnChannel(eType, strText[, strSender[, unitSource[, nShowBubble]]])` (`FUN_140730980`): puts a
/// line on the chat manager's channel of type `eType` (unique id 0), or on type 4's when there is none, through
/// `FUN_1404045c0`, which fires `ChatMessage(channel, tMessage)` unless the channel's row has flag 0x100. The text
/// goes through [`chat_text`]; `strSender` defaults to `""`; `unitSource` counts only for a unit the client knows,
/// and only then is `nShowBubble` read (`luaL_checkinteger`). `tMessage` (field names from the stock `ChatLog`'s
/// `OnChatMessage`): `bAutoResponse`, `bGM`, `bSelf` false, `strSender`, `strRealmName` `""` (the caller passes a null
/// realm, which the narrowing `FUN_14018f0e0` turns into an empty string: `ChatLog` calls `strRealmName:len()` on
/// every line), `nPresenceState` 0,
/// `arMessageSegments` (one `{ bAlien, bRolePlay, bProfanity = false, strText }`, as the text has no format codes,
/// `FUN_140408850` / `FUN_140409860`), `unitSource`, `bShowChatBubble`, `bCrossFaction` false and `nPremiumTier` (the
/// unit's, `unit + 0x1b2`, else 0); no `nReportId`. The client also writes the line to the chat log file when one
/// is open, and passes type 0x13 lines to a UI object at `manager + 0xd0`: neither is modelled.
/// **PROVISIONAL**: with no channel of either type the client dereferences null; here nothing happens. The event
/// is queued with the other UI events rather than fired inside the call.
fn post_on_channel(lua: &Lua, args: MultiValue) -> mlua::Result<()> {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let kind = check_integer(&arg(0), 1)? as u32;
    let text = match arg(1) {
        Value::String(s) => s.to_string_lossy(),
        Value::Integer(i) => i.to_string(),
        Value::Number(n) => lua.coerce_string(Value::Number(n))?.map(|s| s.to_string_lossy()).unwrap_or_default(),
        v => {
            let got = if matches!(v, Value::Nil) { "no value" } else { v.type_name() };
            return Err(mlua::Error::runtime(format!(
                "bad argument #2 to 'PostOnChannel' (string expected, got {got})"
            )));
        }
    };
    let sender = match arg(2) {
        Value::Nil => String::new(),
        v => lua.coerce_string(v.clone())?.map(|s| s.to_string_lossy()).ok_or_else(|| {
            mlua::Error::runtime(format!("bad argument #3 to 'PostOnChannel' (string expected, got {})", v.type_name()))
        })?,
    };
    let Some(u) = units(lua) else { return Ok(()) };
    let unit = match arg(3) {
        Value::UserData(ud) => ud.borrow::<crate::unit::LuaUnit>().ok().map(|x| x.0).filter(|&id| u.get(id).is_some()),
        _ => None,
    };
    let bubble = match (unit, arg(4)) {
        (Some(_), Value::Nil) | (None, _) => false,
        (Some(_), v) => check_integer(&v, 5)? != 0,
    };
    let (channel_kind, flags) = {
        let cc = u.chat.borrow();
        let Some(i) = cc.find(kind, 0).or_else(|| cc.find(FALLBACK, 0)) else { return Ok(()) };
        let c = &cc.channels[i];
        (cc.row(c).id, cc.row(c).flags)
    };
    let text = chat_text(channel_kind, &text)?;
    if flags & NOT_LISTED != 0 {
        return Ok(());
    }
    let premium = unit.and_then(|id| u.get(id).map(|s| s.premium_tier)).unwrap_or(0);
    let segment = EventArg::Table(vec![
        ("bAlien", EventArg::Bool(false)),
        ("bRolePlay", EventArg::Bool(false)),
        ("bProfanity", EventArg::Bool(false)),
        ("strText", EventArg::Str(text)),
    ]);
    let mut fields = vec![
        ("bAutoResponse", EventArg::Bool(false)),
        ("bGM", EventArg::Bool(false)),
        ("bSelf", EventArg::Bool(false)),
        ("strSender", EventArg::Str(sender)),
        ("strRealmName", EventArg::Str(String::new())),
        ("nPresenceState", EventArg::Int(0)),
        ("arMessageSegments", EventArg::List(vec![segment])),
    ];
    fields.extend(unit.map(|id| ("unitSource", EventArg::Unit(id))));
    fields.extend([
        ("bShowChatBubble", EventArg::Bool(bubble)),
        ("bCrossFaction", EventArg::Bool(false)),
        ("nPremiumTier", EventArg::Int(premium.into())),
    ]);
    let message = EventArg::Table(fields);
    u.fire("ChatMessage", vec![EventArg::ChatChannel(channel_kind, 0), message]);
    Ok(())
}

/// `ChatSystemLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct ChatSystemLib;

impl ApiModule for ChatSystemLib {
    fn name(&self) -> &'static str {
        "ChatSystemLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "ChatSystemLib")?;
        t.set("GetEmotes", lua.create_function(|lua, ()| emotes(lua))?)?;
        t.set("GetChannels", lua.create_function(|lua, ()| channels(lua))?)?;
        t.set("PostOnChannel", lua.create_function(post_on_channel)?)?;
        Ok(t)
    }
}
