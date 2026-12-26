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
//! flag 0x8 and without flag 0x80. Joinable channels (flag 0x80) come from 0x01BC (`FUN_1404039f0`, `crate::chat_inbound`),
//! and the guild, society and war party ones from `FUN_140403e90`, which is not built here yet.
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
//! `PostOnChannel` (`FUN_140730980`) and `ChatChannel:Post` (`FUN_140692df0`) queue `ChatMessage` through the
//! manager's message path ([`Units::fire_chat_line`], see [`post_on_channel`]); the server's lines come through it too
//! (`crate::chat_inbound`). The text goes through the input parse and is cut into segments (`crate::chat_text`).
//!
//! ## Slash commands
//!
//! The client's slash commands live in a case-insensitive map (world `+0x7340`, `+0xe10`; keys compared with
//! `FUN_14018e2c0`) of name to handler, filled by `FUN_1400ec4b0`, which keeps the first registration of a name. The
//! chat manager's setup registers, in this order: each emote row's command text (empty ones included) and its
//! non-empty `universalCommand00/01`, all handled by `FUN_140405e90`; then each channel's commands
//! (`FUN_140407e40`, handler `0x140405e70`, which sends the rest of the line on that channel). A channel's
//! `localizedTextIdCommand` and `localizedTextIdAbbreviation` texts, when not empty, are registered and also put in
//! the manager's own command-to-channel hash (`+0x10`); its `universalCommand00/01` and alternates only when the
//! hash does not have them yet. Lua slash commands (`Apollo.RegisterSlashCommand`) are handlers of the event
//! `SlashCmd_<name>`. `FUN_14063fb40` registers `c` and `cc`, whose handler `FUN_14063fb10` sends the rest of the
//! line as 0x03E0 ServerConsoleCommand (`spec/protocol/0x03E0-ServerConsoleCommand.md`), for the server's console
//! commands (`/c character level 50`); they are registered here after the chat manager's.
//!
//! - `SplitInput(strText)` (`FUN_140730dc0`) returns `{strCommand, strMessage, channelCommand, bValidCommand}`. For
//!   a line starting with `/` it splits the rest at the first run of whitespace (`FUN_14018fbd0`, delimiters
//!   `" \t\r\n"`); a command in the channel hash gives that channel and `bValidCommand`, any other gives the
//!   `Command` channel and `bValidCommand` only when the command map or a `SlashCmd_<command>` handler has it.
//!   Without `/` the whole line is `strMessage`.
//! - `Command(strText)` (`FUN_140731240` -> `FUN_14011b780`): `/name rest` runs `name`'s handler with `rest`, a line
//!   without `/` runs the command named by text 0x65 (`say`) with the whole line; a name the map does not have
//!   fires `SlashCmd_<name>(name, rest)` there and then. `FUN_14011b780` answers `""`, or text 0x16 when the name is
//!   not in the map and no `SlashCmd_<name>` handler ran (`FUN_1400ea3e0`'s result); `Command` drops the answer,
//!   `Apollo.ParseInput` (`FUN_14011b630`) returns it. An empty line, or a `/` with no command after it, runs
//!   nothing.
//! - `GetCommands` (`FUN_140731510`) lists the map's names, then the Lua slash commands (`FUN_1400ecab0`), sorted
//!   when there is more than one.
//!
//! ## Sending
//!
//! `ChatChannel:Send(strText)` (`FUN_140691f00` -> `FUN_140401e40`): on `Command` it runs the line as a command; on
//! `Whisper` (6) it splits off the target (`FUN_14040b680`: the first word, and of the second word what comes before
//! `@`, `-` or `.`, joined by a space, are the name; what follows those delimiters the realm) and sends 0x01D4
//! ChatWhisperSend with the rest; on any other channel it sends 0x01C3 ChatSend. Nothing is sent for an empty line.
//! The text goes through the input parse; when that stopped early `ChatResult(channel,
//! ChatChannelResult_TruncatedText)` is queued first. Each line takes the lowest free slot (1 and up) of the pending
//! table (`+0xf8`, `FUN_140405cb0`) as its `message_id`, and the slot keeps the line until the server's reply (0x01C2
//! shows it, 0x01D3 / 0x01D9 drop it; `crate::chat_inbound`) or for 30 s.
//!
//! `JoinChannel(strName[, strPassword[, nOptions]])` (`FUN_140730c30`) sends 0x01BA for a custom channel (type 18,
//! `spec/protocol/0x01BA-ChatChannelJoinRequest.md`).
//!
//! **PROVISIONAL / not built**: whether `FUN_14063fb40` runs before or after the chat manager's setup (no channel
//! or emote of the shipped tables claims `c` or `cc`, so the order only matters for other data); the other ~170
//! slash commands the client registers (`FUN_140581xxx`,
//! `FUN_14063axxx`, `FUN_1405ddfxx`, `FUN_1404b49xx` and the chat manager's own `/chjoin` etc.), so `GetCommands`,
//! `SplitInput` and `Command` know only the emote and channel commands and the Lua ones; running an emote command
//! (0x037E, `FUN_140405e90`); account whispers (channel 34, which resolve an account friend first); the sort order of
//! `GetCommands` (`LAB_140731a00`), taken as case-insensitive; whether the manager's command hash compares names
//! case-insensitively, as the command map does (taken so), and whether a later channel's command or abbreviation
//! replaces an earlier one there (taken so); the random value of an alien range (`FUN_1401ae6xx`), here a fixed
//! xorshift sequence; the link fields of a message's segments (`FUN_140409330`) and the garbling of alien text; the
//! chat log file (`+0x58`). `ChatResult` and `ChatMessage` are queued with the other UI events, while a Lua slash
//! command runs inside the call.

use std::collections::{BTreeMap, HashMap};

use mlua::{Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value};

use crate::chat_text::{fold, parse_input, segments, split_first, Parsed, COMMAND_CHANNEL, REALM_DELIMITERS, WHITESPACE};
use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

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
    /// `universalCommand00/01` (string columns; `+0x38` / `+0x58` of the channel).
    pub universal: [String; 2],
}

/// Row flag 0x8: the manager's setup builds the channel.
const BUILT_AT_SETUP: u32 = 0x8;
/// Row flag 0x80: a joinable channel, built when the server joins the player to it.
pub(crate) const JOINABLE: u32 = 0x80;
/// Row flag 0x100: left out of `GetChannels`.
pub(crate) const NOT_LISTED: u32 = 0x100;
/// Row flag 0x4: one the player can send on (`FUN_140401cb0`).
const SENDABLE: u32 = 0x4;

/// `ChatChannel_Party`, `_Custom` and `_Instance`.
const PARTY: u32 = 7;
pub(crate) const CUSTOM: u32 = 0x12;
const INSTANCE: u32 = 0x20;
/// The guild, society and war party types, whose `CanSend` asks the guild's rank permissions (`FUN_1405845f0`).
const GUILD_TYPES: [u32; 6] = [0xf, 0x10, 0x11, 0x1d, 0x1e, 0x2f];

/// One channel (`FUN_140401690`): the row's texts are copied onto it, and a joinable channel's commands are the row's
/// with its number filled in (`FUN_140407600`).
#[derive(Debug, Clone, PartialEq)]
pub struct Channel {
    /// Index into the rows.
    pub(crate) row: usize,
    /// `+0x10`.
    pub unique_id: u64,
    /// `+0x00`: bit 0 owner, 1 moderator, 2 muted.
    pub member_flags: u32,
    /// `+0x04` bit 0.
    pub profanity: bool,
    /// `+0x18`: the row's name, or a custom channel's own (0x01BC).
    pub name: String,
    /// `+0x78`, `+0x98`: the command and abbreviation.
    pub command: String,
    pub abbreviation: String,
    /// `+0xb8` / `+0xd8`.
    pub alternates: [String; 2],
    /// `+0x38` / `+0x58`.
    pub universal: [String; 2],
    /// `+0xf8`: the chat zone's name, for a zone-scoped channel (row flag 0x400).
    pub zone_name: String,
    /// The members and their flags from 0x01C0 (`FUN_140401b70`).
    pub members: Vec<(String, u32)>,
}

impl Channel {
    pub(crate) fn new(row: usize, r: &ChatChannelRow, unique_id: u64) -> Channel {
        Channel {
            row,
            unique_id,
            member_flags: 0,
            profanity: false,
            name: r.name.clone(),
            command: r.command.clone(),
            abbreviation: r.abbreviation.clone(),
            alternates: r.alternates.clone(),
            universal: r.universal.clone(),
            zone_name: String::new(),
            members: Vec::new(),
        }
    }
}

/// `FUN_140407b90`: a command template with channel number `n`. The template goes through the text formatter with
/// the number as `$1`; when that changes nothing the number is appended (`%u`). Number 0 formats with no argument.
pub(crate) fn numbered(template: &str, n: u32) -> String {
    if template.is_empty() {
        return String::new();
    }
    let plain = crate::weasel::format(template, &[], None);
    if n == 0 {
        return plain;
    }
    let with = crate::weasel::format(template, &[crate::weasel::Arg::number(f64::from(n))], None);
    if with == plain { format!("{plain}{n}") } else { with }
}

/// `FUN_140407600`'s names for number `n`: the command, abbreviation and two alternates (row `+0x24..+0x30`), then the
/// two universal commands (`+0x10` / `+0x18`).
pub(crate) fn numbered_commands(row: &ChatChannelRow, n: u32) -> [String; 6] {
    [&row.command, &row.abbreviation, &row.alternates[0], &row.alternates[1], &row.universal[0], &row.universal[1]]
        .map(|t| numbered(t, n))
}

/// A line sent and not yet answered (`+0xf8`): 0x01C2 shows it, 0x01D3 and 0x01D9 drop it.
#[derive(Debug, Clone, PartialEq)]
pub struct Pending {
    /// The client clock it was sent at.
    pub sent_at: u32,
    /// The channel it went to: `(6, 0)` or `(34, 0)` for a whisper (`FUN_140403400`).
    pub kind: u32,
    pub unique_id: u64,
    /// The text and formats sent.
    pub text: Vec<u16>,
    pub formats: Vec<crate::chat_text::Format>,
}

/// The chat manager's channels.
#[derive(Default)]
pub struct ChatChannels {
    pub(crate) rows: Vec<ChatChannelRow>,
    pub(crate) channels: Vec<Channel>,
    /// Each `Emotes.tbl` row's `universalCommand00/01`, in row order.
    emote_universal: Vec<[String; 2]>,
    /// Text 0x65, the command a line without `/` runs (`FUN_14011b780`).
    say_command: String,
    /// `+0xf8`: the pending lines by `message_id` (slot 0 unused).
    pub(crate) pending: Vec<Option<Pending>>,
    /// The state of the alien ranges' seeds.
    seed: u32,
    /// `+0xc8`: the chat zone (`WorldZone.tbl` id) from 0x01DA.
    pub(crate) zone: u32,
    /// `+0xe0`: the last report id given to a received line (`FUN_140405ac0`).
    pub(crate) last_report_id: u32,
    /// `LocalizedText` by id, for the server's system lines (0x01C6 / 0x01CA).
    pub(crate) text: Option<crate::communicator::TextLookup>,
    /// The word filter (`DAT_140c65890`, `crate::word_filter`) received lines go through.
    pub(crate) word_filter: Option<std::sync::Arc<crate::word_filter::WordFilter>>,
    /// `chat.filter` (`FUN_140402f20`), as the console variables hold it: copied when a runtime attaches the units and
    /// whenever a script sets or resets a variable ([`Units::sync_console_variables`]).
    pub(crate) filter_cvar: bool,
}

impl std::fmt::Debug for ChatChannels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChatChannels")
            .field("channels", &self.channels)
            .field("pending", &self.pending)
            .field("zone", &self.zone)
            .field("last_report_id", &self.last_report_id)
            .finish_non_exhaustive()
    }
}

impl ChatChannels {
    pub(crate) fn row(&self, c: &Channel) -> &ChatChannelRow {
        &self.rows[c.row]
    }

    pub(crate) fn find(&self, kind: u32, unique_id: u64) -> Option<usize> {
        self.channels.iter().position(|c| self.rows[c.row].id == kind && c.unique_id == unique_id)
    }

    /// The `ChatChannel.tbl` row of type `kind` (`FUN_1401f20e0`).
    pub(crate) fn row_index(&self, kind: u32) -> Option<usize> {
        self.rows.iter().position(|r| r.id == kind)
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
                .map(|(row, r)| Channel::new(row, r, 0))
                .collect();
            channels.sort_by_key(|c| (rows[c.row].id, c.unique_id));
            channels.dedup_by_key(|c| (rows[c.row].id, c.unique_id));
            cc.rows = rows;
            cc.channels = channels;
        }
        self
    }

    /// Each `Emotes.tbl` row's `universalCommand00/01`, in row order, registered as slash commands with the row's
    /// command (module docs).
    pub fn with_emote_universal_commands(self, commands: Vec<[String; 2]>) -> Units {
        self.chat.borrow_mut().emote_universal = commands;
        self
    }

    /// Text 0x65 (`say`): the command `ChatSystemLib.Command` runs a line without `/` with.
    pub fn with_say_command(self, command: String) -> Units {
        self.chat.borrow_mut().say_command = command;
        self
    }

    /// `LocalizedText` by id, for the system lines the server names by text id (0x01C6, 0x01CA).
    pub fn with_chat_text_opt(self, text: Option<crate::communicator::TextLookup>) -> Units {
        self.chat.borrow_mut().text = text;
        self
    }

    /// The word filter received lines go through when the profanity filter is on (`crate::word_filter`).
    pub fn with_word_filter(self, filter: crate::word_filter::WordFilter) -> Units {
        self.chat.borrow_mut().word_filter = Some(std::sync::Arc::new(filter));
        self
    }

    /// Copies the console variables the units read (`chat.filter`, `player.moveSpeed`, `spell.disableAutoTargeting`,
    /// `tutorial.visibilityFlags`, `ui.showHintArrowDistance`) out of `cvars`.
    pub fn sync_console_variables(&self, cvars: &crate::cvars::ConsoleVars) {
        if let Some(crate::CVar::Number(n)) = cvars.get(crate::cvars::PLAYER_MOVE_SPEED) {
            self.move_speed_setting.set(*n as u32);
        }
        self.auto_targeting_off.set(matches!(cvars.get(crate::cvars::DISABLE_AUTO_TARGETING), Some(crate::CVar::Bool(true))));
        self.tutorial_visibility.set(crate::tutorial::visibility_cvar(cvars));
        if let Some(crate::CVar::Bool(on)) = cvars.get(crate::hint_arrow::SHOW_DISTANCE) {
            self.hint_arrow_distance.set(*on);
        }
        let on = matches!(cvars.get(crate::cvars::CHAT_FILTER), Some(crate::CVar::Bool(true)));
        self.chat.borrow_mut().filter_cvar = on;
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
        m.add_function("GetName", |lua, this: Value| with_channel(lua, &this, |_, _, c| Ok(c.name.clone())));
        m.add_function("GetCommand", |lua, this: Value| with_channel(lua, &this, |_, _, c| Ok(c.command.clone())));
        m.add_function("GetAbbreviation", |lua, this: Value| {
            with_channel(lua, &this, |_, _, c| Ok(c.abbreviation.clone()))
        });
        // FUN_140691b20: alternate 0 or 1; nothing for any other index.
        m.add_function("GetAlternate", |lua, (this, i): (Value, i64)| {
            let alt = with_channel(lua, &this, |_, _, c| {
                Ok(usize::try_from(i).ok().and_then(|i| c.alternates.get(i).cloned()))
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
        // FUN_140691f00: argument 2 as a string (`luaL_checkstring`), sent on a channel that still exists.
        m.add_function("Send", |lua, (this, text): (Value, Value)| {
            let text = check_string(lua, text, 2, "Send")?;
            if let Some((kind, id)) = with_channel(lua, &this, |_, cc, c| Ok((cc.row(c).id, c.unique_id)))? {
                channel_send(lua, kind, id, &text);
            }
            Ok(())
        });
        // FUN_140692df0: `PostOnChannel`'s arguments 2..5 on this channel.
        m.add_function("Post", |lua, (this, args): (Value, MultiValue)| {
            if let Some((kind, id)) = with_channel(lua, &this, |_, cc, c| Ok((cc.row(c).id, c.unique_id)))? {
                post_args(lua, kind, id, args, "Post")?;
            }
            Ok(())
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

/// `ChatChannel_Say`: the type a message goes to when its own has no channel (`FUN_1404045c0`'s caller falls back to
/// `(4, 0)`).
const SAY: u32 = 4;
/// `ChatChannel_Whisper` and `_AccountWhisper`.
pub(crate) const WHISPER: u32 = 6;
pub(crate) const ACCOUNT_WHISPER: u32 = 34;
/// `ChatSystemLib.ChatChannelResult_TruncatedText`.
const TRUNCATED_TEXT: i64 = 19;
/// A pending line's slot is freed after this long (`FUN_140405cb0`).
const PENDING_MS: u32 = 30_000;

/// What a slash command runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlashTarget {
    /// Sends the rest of the line on a channel (`0x140405e70`).
    Channel { kind: u32, unique_id: u64 },
    /// Plays an `Emotes.tbl` row (by row index; `FUN_140405e90`).
    Emote(usize),
    /// Sends the rest of the line to the server as 0x03E0 ServerConsoleCommand (`FUN_14063fb10`).
    ServerConsole,
}

/// The server console commands `FUN_14063fb40` registers (`0x1409f40cc` `c`, `0x140b254b4` `cc`), both handled by
/// `FUN_14063fb10` (`spec/protocol/0x03E0-ServerConsoleCommand.md`).
const SERVER_CONSOLE_COMMANDS: [&str; 2] = ["c", "cc"];

/// The slash commands the chat manager registers (module docs).
#[derive(Debug, Default)]
pub struct SlashCommands {
    /// The command map, by folded name: the name as registered and its handler.
    pub commands: BTreeMap<String, (String, SlashTarget)>,
    /// The manager's command-to-channel hash, by folded name.
    pub channels: HashMap<String, (u32, u64)>,
}

impl SlashCommands {
    /// `FUN_1400ec4b0`: the first registration of a name is kept.
    fn register(&mut self, name: &str, target: SlashTarget) {
        self.commands.entry(fold(name)).or_insert_with(|| (name.to_string(), target));
    }

    /// The handler of `name`.
    pub fn get(&self, name: &str) -> Option<SlashTarget> {
        self.commands.get(&fold(name)).map(|(_, t)| *t)
    }

    /// The channel the manager's hash names for `name`.
    pub fn channel(&self, name: &str) -> Option<(u32, u64)> {
        self.channels.get(&fold(name)).copied()
    }
}

impl Units {
    /// The emote and channel slash commands (`FUN_1404050c0`, `FUN_140407e40`).
    pub fn slash_commands(&self) -> SlashCommands {
        let cc = self.chat.borrow();
        let mut out = SlashCommands::default();
        for (row, command) in self.emotes.iter().enumerate() {
            out.register(command, SlashTarget::Emote(row));
            for u in cc.emote_universal.get(row).into_iter().flatten().filter(|u| !u.is_empty()) {
                out.register(u, SlashTarget::Emote(row));
            }
        }
        for c in &cc.channels {
            let row = cc.row(c);
            let target = SlashTarget::Channel { kind: row.id, unique_id: c.unique_id };
            for name in [&c.command, &c.abbreviation].into_iter().filter(|n| !n.is_empty()) {
                out.register(name, target);
                out.channels.insert(fold(name), (row.id, c.unique_id));
            }
            for name in c.universal.iter().chain(&c.alternates).filter(|n| !n.is_empty()) {
                if !out.channels.contains_key(&fold(name)) {
                    out.register(name, target);
                    out.channels.insert(fold(name), (row.id, c.unique_id));
                }
            }
        }
        for name in SERVER_CONSOLE_COMMANDS {
            out.register(name, SlashTarget::ServerConsole);
        }
        out
    }

    /// `FUN_140405cb0`: the lowest free pending slot (1 and up), taken for a line sent now on `(kind, unique_id)`.
    /// Slots older than 30 s are free again.
    fn take_pending_slot(&self, kind: u32, unique_id: u64, parsed: &Parsed) -> u16 {
        let now = self.clock();
        let mut cc = self.chat.borrow_mut();
        for s in cc.pending.iter_mut() {
            if s.as_ref().is_some_and(|p| now.wrapping_sub(p.sent_at) >= PENDING_MS) {
                *s = None;
            }
        }
        if cc.pending.is_empty() {
            cc.pending.push(None);
        }
        let slot = match cc.pending.iter().skip(1).position(Option::is_none) {
            Some(i) => i + 1,
            None => {
                cc.pending.push(None);
                cc.pending.len() - 1
            }
        };
        cc.pending[slot] = Some(Pending {
            sent_at: now,
            kind,
            unique_id,
            text: parsed.text.clone(),
            formats: parsed.formats.clone(),
        });
        slot as u16
    }

    /// `FUN_140405e00`: frees slot `message_id` and returns the line it held; 0 and unknown slots hold nothing.
    pub(crate) fn free_pending(&self, message_id: u16) -> Option<Pending> {
        let mut cc = self.chat.borrow_mut();
        cc.pending.get_mut(usize::from(message_id)).filter(|_| message_id != 0).and_then(Option::take)
    }

    /// The alien range seeds. **PROVISIONAL**: the client takes a random number; this is a fixed sequence.
    fn next_seed(&self) -> u32 {
        let mut cc = self.chat.borrow_mut();
        let mut x = cc.seed ^ 0x9e37_79b9;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        cc.seed = x;
        x
    }

    /// `FUN_140402720` on a channel of type `kind`, with the player's nav point for `<n>`.
    fn parse_chat(&self, kind: u32, text: &str) -> Parsed {
        let wide: Vec<u16> = text.encode_utf16().collect();
        let (pos, zone) = self.world_state().nav_point;
        parse_input(kind, &wide, (zone, pos[0], pos[2]), || self.next_seed())
    }

    fn has_channel(&self, kind: u32, unique_id: u64) -> bool {
        self.chat.borrow().find(kind, unique_id).is_some()
    }
}

fn chat_text_out(parsed: &Parsed, message_id: u16) -> openstar_wire::ChatTextOut {
    openstar_wire::ChatTextOut {
        text: openstar_wire::WString(parsed.text.clone()),
        formats: parsed.formats.iter().map(wire_format).collect(),
        message_id,
    }
}

/// A parsed format as the wire carries it (`FUN_140085af0`); each body keeps the bits its field has.
pub(crate) fn wire_format(f: &crate::chat_text::Format) -> openstar_wire::ChatFormat {
    use crate::chat_text as t;
    use openstar_wire::{
        ChatFormatArticleId, ChatFormatBody as B, ChatFormatFlag, ChatFormatItemGuid, ChatFormatItemId,
        ChatFormatNavPoint, ChatFormatQuestId, ChatFormatU32,
    };
    let v = f.value;
    let body = match f.kind {
        t::ALIEN => B::Alien(ChatFormatU32 { value: v as u32 }),
        t::ROLE_PLAY => B::RolePlay(ChatFormatFlag { value: false }),
        t::ITEM_ID => B::ItemId(ChatFormatItemId { item_id: v as u32 & 0x3_ffff }),
        t::QUEST => B::QuestId(ChatFormatQuestId { quest_id: v as u16 & 0x7fff }),
        t::ARCHIVE_ARTICLE => B::ArchiveArticle(ChatFormatArticleId { article_id: v as u16 & 0x3fff }),
        t::ITEM_GUID => B::ItemGuid(ChatFormatItemGuid { item_guid: v }),
        t::NAV_POINT => {
            B::NavPoint(ChatFormatNavPoint { map_zone_id: f.nav.0 as u16 & 0x3fff, x: f.nav.1, z: f.nav.2 })
        }
        _ => B::Unknown11(ChatFormatU32 { value: v as u32 }),
    };
    openstar_wire::ChatFormat { start: f.start, end: f.end, body }
}

/// `FUN_140401e40`: a line sent on a channel (module docs).
pub(crate) fn channel_send(lua: &Lua, kind: u32, unique_id: u64, text: &str) {
    let Some(u) = units(lua) else { return };
    if kind == COMMAND_CHANNEL {
        run_command(lua, text);
        return;
    }
    if text.is_empty() {
        return;
    }
    if kind == ACCOUNT_WHISPER {
        log::debug!(target: "lua", "account whisper: not built");
        return;
    }
    let truncated = |parsed: &Parsed| {
        if !parsed.complete {
            u.fire("ChatResult", vec![EventArg::ChatChannel(kind, unique_id), EventArg::Int(TRUNCATED_TEXT)]);
        }
    };
    if kind == WHISPER {
        let (name, realm, message) = whisper_target(text);
        let parsed = u.parse_chat(kind, &message);
        truncated(&parsed);
        let message_id = u.take_pending_slot(WHISPER, 0, &parsed);
        u.push_request(ClientRequest::ChatWhisperSend(openstar_wire::ChatWhisperSend {
            target_name: openstar_wire::WString::from(name.as_str()),
            target_realm: openstar_wire::WString::from(realm.as_str()),
            text: chat_text_out(&parsed, message_id),
            is_account_whisper: false,
        }));
        return;
    }
    let parsed = u.parse_chat(kind, text);
    truncated(&parsed);
    let message_id = u.take_pending_slot(kind, unique_id, &parsed);
    u.push_request(ClientRequest::ChatSend(openstar_wire::ChatSend {
        channel: openstar_wire::ChatChannelId { r#type: kind as u16, id: unique_id },
        text: chat_text_out(&parsed, message_id),
    }));
}

/// `FUN_14040b680` (as `FUN_140401e40` calls it): a whisper line's target name, realm and message.
pub fn whisper_target(text: &str) -> (String, String, String) {
    let mut work = text.to_string();
    let mut name = String::new();
    if let Some((first, rest)) = split_first(&work, WHITESPACE) {
        name = first.to_string();
        work = rest.to_string();
    }
    let mut second = String::new();
    if let Some((token, rest)) = split_first(&work, WHITESPACE) {
        second = token.to_string();
        work = rest.to_string();
    }
    let (mut last, mut realm) = (String::new(), String::new());
    if let Some((l, r)) = split_first(&second, REALM_DELIMITERS) {
        last = l.to_string();
        realm = r.to_string();
    }
    if !last.is_empty() {
        name = format!("{name} {last}");
    }
    (name, realm, work)
}

/// The text `FUN_14011b780` answers a command nothing handled with (`FUN_14034bdd0(…, 0x16)`), resolved into
/// `Units::ui_texts` by the loader.
pub const UNKNOWN_COMMAND_TEXT: u32 = 0x16;

/// `FUN_14011b780`: runs a line as a slash command (module docs) and returns what it answers: `""`, or the text
/// [`UNKNOWN_COMMAND_TEXT`] when the command is neither in the map nor handled by a `SlashCmd_<command>` handler.
pub(crate) fn run_command(lua: &Lua, text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let Some(u) = units(lua) else { return String::new() };
    let say = u.chat.borrow().say_command.clone();
    let (command, rest) = match text.strip_prefix('/') {
        Some(line) => match split_first(line, WHITESPACE) {
            Some((c, r)) => (c.to_string(), r.to_string()),
            None => return String::new(),
        },
        None => (say, text.to_string()),
    };
    match u.slash_commands().get(&command) {
        Some(SlashTarget::Channel { kind, unique_id }) => channel_send(lua, kind, unique_id, &rest),
        Some(SlashTarget::Emote(row)) => log::debug!(target: "lua", "emote command /{command} (row {row}): not built"),
        Some(SlashTarget::ServerConsole) => {
            u.push_request(ClientRequest::ServerConsoleCommand(openstar_wire::ServerConsoleCommand {
                command: rest.as_str().into(),
            }))
        }
        None => {
            let unknown = u.ui_texts.get(&UNKNOWN_COMMAND_TEXT).cloned().unwrap_or_default();
            drop(u);
            let args = [command.as_str(), rest.as_str()].map(|s| lua.create_string(s).map(Value::String));
            let ran = match args {
                [Ok(a), Ok(b)] => {
                    let args = MultiValue::from_vec(vec![a, b]);
                    crate::host::host(lua).fire_ran(lua, &format!("SlashCmd_{command}"), &args).1
                }
                _ => false,
            };
            if !ran {
                return unknown;
            }
        }
    }
    String::new()
}

/// `FUN_140730dc0`: `ChatSystemLib.SplitInput`.
fn split_input(lua: &Lua, text: &str) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    let (mut command, mut message) = (String::new(), String::new());
    if let Some(line) = text.strip_prefix('/') {
        if let Some((c, m)) = split_first(line, WHITESPACE) {
            command = c.to_string();
            message = m.to_string();
        }
        let u = units(lua);
        let commands = u.as_ref().map(|u| u.slash_commands()).unwrap_or_default();
        match commands.channel(&command) {
            Some((kind, id)) => {
                t.set("channelCommand", EventArg::ChatChannel(kind, id).into_value(lua)?)?;
                t.set("bValidCommand", true)?;
            }
            None => {
                if u.as_ref().is_some_and(|u| u.has_channel(COMMAND_CHANNEL, 0)) {
                    t.set("channelCommand", EventArg::ChatChannel(COMMAND_CHANNEL, 0).into_value(lua)?)?;
                }
                let lua_command = crate::host::host(lua).has_handlers(&format!("SlashCmd_{command}"));
                if commands.get(&command).is_some() || lua_command {
                    t.set("bValidCommand", true)?;
                }
            }
        }
    } else {
        message = text.to_string();
    }
    t.set("strCommand", command)?;
    t.set("strMessage", message)?;
    Ok(t)
}

/// `FUN_140731510`: `ChatSystemLib.GetCommands`.
fn commands(lua: &Lua) -> mlua::Result<Table> {
    let mut names: Vec<String> =
        units(lua).map(|u| u.slash_commands().commands.into_values().map(|(n, _)| n).collect()).unwrap_or_default();
    names.extend(
        crate::host::host(lua)
            .events_with_prefix("SlashCmd_")
            .into_iter()
            .map(|e| e["SlashCmd_".len()..].to_string()),
    );
    if names.len() > 1 {
        names.sort_by_cached_key(|n| fold(n));
    }
    let out = lua.create_table()?;
    for n in names {
        out.raw_push(n)?;
    }
    Ok(out)
}

fn got(v: &Value) -> &'static str {
    if matches!(v, Value::Nil) { "no value" } else { v.type_name() }
}

/// `luaL_checkinteger` (`FUN_140056d60`): a number, or a string that converts to one, truncated.
pub(crate) fn check_integer(v: &Value, arg: usize, name: &str) -> mlua::Result<i64> {
    let n = match v {
        Value::Integer(i) => return Ok(*i),
        Value::Number(n) => Some(*n),
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()),
        _ => None,
    };
    n.map(|n| n as i64).ok_or_else(|| {
        mlua::Error::runtime(format!("bad argument #{arg} to '{name}' (number expected, got {})", got(v)))
    })
}

/// `luaL_checkstring`: a string, or a number as Lua formats it.
pub(crate) fn check_string(lua: &Lua, v: Value, arg: usize, name: &str) -> mlua::Result<String> {
    match v {
        Value::String(s) => Ok(s.to_string_lossy()),
        Value::Integer(_) | Value::Number(_) => {
            Ok(lua.coerce_string(v)?.map(|s| s.to_string_lossy()).unwrap_or_default())
        }
        v => Err(mlua::Error::runtime(format!("bad argument #{arg} to '{name}' (string expected, got {})", got(&v)))),
    }
}

/// A local line's arguments: `PostOnChannel`'s and `ChatChannel:Post`'s from argument 2 on.
struct PostLine {
    text: String,
    sender: String,
    unit: Option<u32>,
    bubble: bool,
}

/// Arguments 2..5 (text, sender, unit, bubble): `strSender` defaults to `""`; `unitSource` counts only for a unit
/// the client knows, and only then is `nShowBubble` read (`luaL_checkinteger`).
fn post_line(lua: &Lua, args: MultiValue, name: &str) -> mlua::Result<PostLine> {
    let mut args = args.into_iter();
    let text = check_string(lua, args.next().unwrap_or(Value::Nil), 2, name)?;
    let sender = match args.next().unwrap_or(Value::Nil) {
        Value::Nil => String::new(),
        v => check_string(lua, v, 3, name)?,
    };
    let u = units(lua);
    let unit = match args.next() {
        Some(Value::UserData(ud)) => ud
            .borrow::<crate::unit::LuaUnit>()
            .ok()
            .map(|x| x.0)
            .filter(|&id| u.as_ref().is_some_and(|u| u.get(id).is_some())),
        _ => None,
    };
    let bubble = match (unit, args.next().unwrap_or(Value::Nil)) {
        (Some(_), Value::Nil) | (None, _) => false,
        (Some(_), v) => check_integer(&v, 5, name)? != 0,
    };
    Ok(PostLine { text, sender, unit, bubble })
}

/// `ChatChannel:Post` (`FUN_140692df0`): arguments 2..5 on the channel `(kind, unique_id)`.
fn post_args(lua: &Lua, kind: u32, unique_id: u64, args: MultiValue, name: &str) -> mlua::Result<()> {
    let line = post_line(lua, args, name)?;
    post(lua, kind, unique_id, &line);
    Ok(())
}

/// A local line on an existing channel ([`Units::fire_chat_line`]): the text through the input parse, `bSelf`,
/// `bGM` and `bCrossFaction` false, no realm, presence or report id, and the unit's premium tier (`unit + 0x1b2`,
/// else 0).
fn post(lua: &Lua, kind: u32, unique_id: u64, line: &PostLine) {
    let Some(u) = units(lua) else { return };
    let parsed = u.parse_chat(kind, &line.text);
    let premium = line.unit.and_then(|id| u.get(id).map(|s| s.premium_tier)).unwrap_or(0);
    u.fire_chat_line(&ChatLine {
        kind,
        unique_id,
        unit: line.unit.unwrap_or(0),
        sender: line.sender.clone(),
        text: parsed.text,
        formats: parsed.formats,
        bubble: line.bubble,
        premium_tier: premium,
        ..ChatLine::default()
    });
}

/// What `FUN_1404045c0` puts in a `ChatMessage` event.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ChatLine {
    pub kind: u32,
    pub unique_id: u64,
    /// The speaker's unit id, 0 for none: `unitSource` when the client knows it.
    pub unit: u32,
    pub sender: String,
    pub realm: String,
    pub presence: u32,
    pub text: Vec<u16>,
    pub formats: Vec<crate::chat_text::Format>,
    pub is_self: bool,
    pub gm: bool,
    pub auto_response: bool,
    pub bubble: bool,
    pub cross_faction: bool,
    /// `nReportId`, left out when 0.
    pub report_id: u32,
    pub premium_tier: u8,
}

impl Units {
    /// `FUN_1404045c0`: queues `ChatMessage(channel, tMessage)` when the channel exists and its row has no flag
    /// 0x100. `tMessage` (`FUN_1404045c0`'s key order): `bAutoResponse`, `bGM`, `bSelf`, `strSender`, `strRealmName`
    /// (a null realm narrows to `""`: `ChatLog` calls `strRealmName:len()` on every line), `nPresenceState`,
    /// `arMessageSegments` (`{ bAlien, bRolePlay, bProfanity, strText }` each, `FUN_140408850` / `FUN_140409860`),
    /// `unitSource` for a unit the client knows, `bShowChatBubble`, `bCrossFaction`, `nReportId` when not 0, and
    /// `nPremiumTier`. The client also writes the line to the chat log file when one is open, and passes type 0x13
    /// lines to a UI object at `manager + 0xd0`: neither is modelled.
    pub(crate) fn fire_chat_line(&self, line: &ChatLine) {
        let flags = {
            let cc = self.chat.borrow();
            let Some(i) = cc.find(line.kind, line.unique_id) else {
                log::debug!(
                    target: "lua::chat",
                    "line on channel ({}, {}) the manager does not have, dropped: {:?}",
                    line.kind,
                    line.unique_id,
                    line.text
                );
                return;
            };
            cc.row(&cc.channels[i]).flags
        };
        if flags & NOT_LISTED != 0 {
            return;
        }
        let segs = segments(&line.text, &line.formats)
            .into_iter()
            .map(|s| {
                EventArg::Table(vec![
                    ("bAlien", EventArg::Bool(s.alien)),
                    ("bRolePlay", EventArg::Bool(s.role_play)),
                    ("bProfanity", EventArg::Bool(s.profanity)),
                    ("strText", EventArg::Str(s.text)),
                ])
            })
            .collect();
        let mut fields = vec![
            ("bAutoResponse", EventArg::Bool(line.auto_response)),
            ("bGM", EventArg::Bool(line.gm)),
            ("bSelf", EventArg::Bool(line.is_self)),
            ("strSender", EventArg::Str(line.sender.clone())),
            ("strRealmName", EventArg::Str(line.realm.clone())),
            ("nPresenceState", EventArg::Int(line.presence.into())),
            ("arMessageSegments", EventArg::List(segs)),
        ];
        if line.unit != 0 && self.get(line.unit).is_some() {
            fields.push(("unitSource", EventArg::Unit(line.unit)));
        }
        fields.extend([
            ("bShowChatBubble", EventArg::Bool(line.bubble)),
            ("bCrossFaction", EventArg::Bool(line.cross_faction)),
        ]);
        if line.report_id != 0 {
            fields.push(("nReportId", EventArg::Int(line.report_id.into())));
        }
        fields.push(("nPremiumTier", EventArg::Int(line.premium_tier.into())));
        self.fire("ChatMessage", vec![EventArg::ChatChannel(line.kind, line.unique_id), EventArg::Table(fields)]);
    }
}

/// `ChatSystemLib.PostOnChannel(eType, strText[, strSender[, unitSource[, nShowBubble]]])` (`FUN_140730980`): puts a
/// line on the chat manager's channel of type `eType` (unique id 0), or on type 4's when there is none (see
/// [`post`]). **PROVISIONAL**: with no channel of either type the client dereferences null; here nothing happens.
/// The event is queued with the other UI events rather than fired inside the call.
fn post_on_channel(lua: &Lua, args: MultiValue) -> mlua::Result<()> {
    let mut args = args.into_iter();
    let kind = check_integer(&args.next().unwrap_or(Value::Nil), 1, "PostOnChannel")? as u32;
    let line = post_line(lua, args.collect(), "PostOnChannel")?;
    let Some(u) = units(lua) else { return Ok(()) };
    let kind = if u.has_channel(kind, 0) { kind } else { SAY };
    drop(u);
    post(lua, kind, 0, &line);
    Ok(())
}

/// `ChatSystemLib.JoinChannel(strName[, strPassword[, nOptions]])` (`FUN_140730c30`): 0x01BA for the custom channel
/// (type 18) of that name. **PROVISIONAL:** a missing password or options reads as `""` / 0, and the options are
/// passed on as the integer given (the spec has the client forward 0 or 1).
fn join_channel(lua: &Lua, args: MultiValue) -> mlua::Result<()> {
    let mut args = args.into_iter();
    let name = check_string(lua, args.next().unwrap_or(Value::Nil), 1, "JoinChannel")?;
    let password = match args.next().unwrap_or(Value::Nil) {
        Value::Nil => String::new(),
        v => check_string(lua, v, 2, "JoinChannel")?,
    };
    let options = match args.next().unwrap_or(Value::Nil) {
        Value::Nil => 0,
        v => check_integer(&v, 3, "JoinChannel")? as u32,
    };
    if let Some(u) = units(lua) {
        u.push_request(ClientRequest::ChatChannelJoin(openstar_wire::ChatChannelJoinRequest {
            channel_type: CUSTOM as u16,
            channel_name: openstar_wire::WString::from(name.as_str()),
            password: openstar_wire::WString::from(password.as_str()),
            options,
        }));
    }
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
        t.set(
            "PrepareInfractionReport",
            lua.create_function(|lua, id: Value| Ok(crate::incident_report::prepare_for_chat(lua, id)))?,
        )?;
        t.set("GetChannels", lua.create_function(|lua, ()| channels(lua))?)?;
        t.set("PostOnChannel", lua.create_function(post_on_channel)?)?;
        t.set("JoinChannel", lua.create_function(join_channel)?)?;
        t.set(
            "SplitInput",
            lua.create_function(|lua, text: Value| {
                let text = check_string(lua, text, 1, "SplitInput")?;
                split_input(lua, &text)
            })?,
        )?;
        // FUN_140731240: argument 1 as a string; what the command answers is dropped.
        t.set(
            "Command",
            lua.create_function(|lua, text: Value| {
                let text = check_string(lua, text, 1, "Command")?;
                run_command(lua, &text);
                Ok(())
            })?,
        )?;
        t.set("GetCommands", lua.create_function(|lua, ()| commands(lua))?)?;
        Ok(t)
    }
}
