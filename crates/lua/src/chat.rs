//! The chat manager (`DAT_140c658a0`): its channels and emote commands, `ChatSystemLib` (preloaded) and the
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

use mlua::{Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value};

use crate::module::ApiModule;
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
        Ok(t)
    }
}
