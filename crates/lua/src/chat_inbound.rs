//! What the server tells the chat manager (`crate::chat`): received lines, the echo of the player's own, results,
//! system lines, the realm's broadcasts and the joinable channels (`spec/protocol/0x01B5`..`0x01DA`, `0x03E1`, `0x075F`).
//!
//! ## Lines
//!
//! - 0x01C8 ChatMessage (`FUN_140402f20`): a line from a sender the friendship manager lists as ignored (type 1,
//!   looked up by character identity when both halves are set) is dropped, and so is an account whisper (34) from
//!   another player who is not on an account friend's character list (`FUN_1405e2090`). A line that is not the
//!   player's own goes into the report ring first (`FUN_140405ac0`: the counter at `+0xe0` goes up by one and is
//!   the line's `nReportId`; the slot keeps the sender's identity, name and text for `PrepareInfractionReport`).
//!   The chat bubble shows when the channel's row has flag 0x10, the speaker is a unit the client knows and the line
//!   is not an auto-response. Then [`Units::fire_chat_line`].
//! - 0x01C2 ChatMessageAccepted (`FUN_140403400`): the pending line of that `message_id` comes back as a 0x01C8 the
//!   client builds itself: on its own channel (a whisper on 6, or 34 for an account whisper), `is_self` set, no
//!   sender identity, the sender name, realm, unit and premium tier from the message, and the local player's
//!   presence (`world + 0x6b28`). The slot is freed whether or not it held a line.
//! - 0x01D3 ChatResult (`FUN_140403850`) frees the slot and fires `ChatResult(channel, eResult)`; 0x01D9
//!   ChatWhisperFailed frees it and fires `ChatTellFailed(channel, strCharacterTo)` on the Whisper or
//!   AccountWhisper channel.
//! - 0x01CA ChatSystemText and 0x01C6 ChatSystemTextId post a line through `FUN_140003890`: no unit, the sender's
//!   `LocalizedText`, the text as it is (no input parse, no formats); an empty text posts nothing.
//! - 0x03E1 RealmBroadcast and 0x075F RealmFirstAchievementAnnounce post on the Realm channel (25) the same way, with
//!   no sender (`Units::realm_broadcast`, `Units::realm_first`). The client posts nothing on the Command channel
//!   (1) itself: its lines come from the addons (`PostOnChannel`) or from 0x01C8.
//!
//! ## Joinable channels
//!
//! 0x01BC ChatChannelJoined (`FUN_1404039f0`) builds a channel the manager does not have yet, when its row has flag
//! 0x80: a custom channel (18) takes the message's name and member flags, a zone-scoped one (row flag 0x400) the chat
//! zone's name (`+0xf8`, `WorldZone.tbl` row `+0xc8`'s own name), and its commands get a number (`FUN_140407990`,
//! [`numbered`]). `ChatJoin(channel)` fires either way. 0x01BF ChatChannelLeft fires `ChatLeave(channel, bKicked,
//! bBanned)` and drops the channel; 0x01DA ChatZoneChanged sets the chat zone, renames the zone-scoped channels and
//! fires `ChatZoneChange(strZoneName)`; 0x01B7 sets the player's member flags (`ChatFlag(channel)`), 0x01B5 fires
//! `ChatAction(channel, eAction, strActor, strActedOn)`, 0x01BB `ChatJoinResult(strChanName, eResult)` and 0x01C0
//! keeps the member list (`ChatList(channel)`).
//!
//! Profanity: the word filter ([`crate::word_filter`], `spec/rules/word-filter.md`) marks a line's hits as type-7
//! ranges when `chat.filter` or the channel's own flag is on.
//!
//! **PROVISIONAL / not built**: the item records of 0x01C2 that turn a
//! pending line's item guid links (type 9) into full items (type 8) are not applied, as the segments carry no link
//! fields yet; the report ring's size (`+0xd8`) is not known, so no slot is reused; a Society channel's number saved
//! in the preferences (`DAT_140c7b310`) is not read; a joined channel's commands are checked against the command map
//! only, not the Lua slash commands (`FUN_1400ec7d0`); the support window's results on channel 19 are not routed;
//! `GetMembers` is not built over the kept member list. The events are queued with the other UI events, so a
//! `ChatLeave` handler finds its channel already gone, where the client fires it first.

use openstar_wire::{AnyMessage, ChatChannelId, ChatFormatBody, WString};

use crate::chat::{
    numbered_commands, Channel, ChatLine, ACCOUNT_WHISPER, CUSTOM, JOINABLE, NOT_LISTED, WHISPER,
};
use crate::chat_text::Format;
use crate::friendship::TYPE_IGNORE;
use crate::incident_report::ChatReportLine;
use crate::ui_event::EventArg;
use crate::unit::Units;

/// `ChatChannel_Realm`, where the realm's broadcasts go.
const REALM: u32 = 25;
/// Row flag 0x10: lines on the channel can show a chat bubble.
const BUBBLE: u32 = 0x10;
/// Row flag 0x400: the channel is named after the chat zone.
const ZONE_SCOPED: u32 = 0x400;
/// `ChatChannel_Society`, whose number may come from the preferences.
const SOCIETY: u32 = 0x11;
/// The highest channel number (`FUN_140407990`).
const MAX_NUMBER: u32 = 99;

/// A wire format as the segment builder reads it.
pub(crate) fn format_of(f: &openstar_wire::ChatFormat) -> Format {
    use ChatFormatBody as B;
    let none = (0, 0.0, 0.0);
    let (value, nav) = match &f.body {
        B::Alien(v) | B::Profanity(v) | B::Unknown11(v) => (u64::from(v.value), none),
        B::ItemId(v) => (u64::from(v.item_id), none),
        B::QuestId(v) => (u64::from(v.quest_id), none),
        B::ArchiveArticle(v) => (u64::from(v.article_id), none),
        B::ItemGuid(v) => (v.item_guid, none),
        B::ItemFull(v) => (v.item_guid, none),
        B::NavPoint(v) => (0, (u32::from(v.map_zone_id), v.x, v.z)),
        B::Unknown0(_) | B::RolePlay(_) | B::Unknown3(_) => (0, none),
    };
    Format { kind: f.body.tag(), start: f.start, end: f.end, value, nav }
}

fn channel_arg(c: &ChatChannelId) -> EventArg {
    EventArg::ChatChannel(u32::from(c.r#type), c.id)
}

impl Units {
    /// The chat messages; `false` for any other message.
    pub(crate) fn apply_chat(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::ChatMessage(m) => self.chat_message(m),
            AnyMessage::ChatMessageAccepted(m) => self.chat_accepted(m),
            AnyMessage::ChatResult(m) => {
                self.free_pending(m.message_id);
                if self.chat_flags(&m.channel).is_some_and(|f| f & NOT_LISTED == 0) {
                    self.fire("ChatResult", vec![channel_arg(&m.channel), EventArg::Int(m.result.into())]);
                }
            }
            AnyMessage::ChatWhisperFailed(m) => {
                self.free_pending(m.message_id);
                let kind = if m.is_account_whisper { ACCOUNT_WHISPER } else { WHISPER };
                if self.chat.borrow().find(kind, 0).is_some() {
                    self.fire(
                        "ChatTellFailed",
                        vec![EventArg::ChatChannel(kind, 0), EventArg::Str(m.target_name.to_string_lossy())],
                    );
                }
            }
            AnyMessage::ChatSystemText(m) => {
                let sender = self.chat_text(m.sender_text_id);
                self.system_line(u32::from(m.channel.r#type), m.channel.id, m.text.0.clone(), sender);
            }
            AnyMessage::ChatSystemTextId(m) => {
                if m.text_id != 0 {
                    let text = self.chat_text(m.text_id).encode_utf16().collect();
                    let sender = self.chat_text(m.sender_text_id);
                    self.system_line(u32::from(m.channel.r#type), m.channel.id, text, sender);
                }
            }
            AnyMessage::RealmBroadcast(m) => self.realm_broadcast(m),
            AnyMessage::RealmFirstAchievementAnnounce(m) => self.realm_first(m),
            AnyMessage::ChatChannelJoined(m) => self.chat_joined(m),
            AnyMessage::ChatChannelLeft(m) => self.chat_left(m),
            AnyMessage::ChatZoneChanged(m) => self.chat_zone_changed(u32::from(m.zone_id)),
            AnyMessage::ChatChannelMemberFlags(m) => {
                let found = {
                    let mut cc = self.chat.borrow_mut();
                    let i = cc.find(u32::from(m.channel.r#type), m.channel.id);
                    i.map(|i| cc.channels[i].member_flags = m.member_flags).is_some()
                };
                if found {
                    self.fire("ChatFlag", vec![channel_arg(&m.channel)]);
                }
            }
            AnyMessage::ChatChannelAction(m) => {
                if self.chat_flags(&m.channel).is_some() {
                    self.fire(
                        "ChatAction",
                        vec![
                            channel_arg(&m.channel),
                            EventArg::Int(m.action.into()),
                            EventArg::Str(m.actor_name.to_string_lossy()),
                            EventArg::Str(m.target_name.to_string_lossy()),
                        ],
                    );
                }
            }
            AnyMessage::ChatChannelJoinResult(m) => self.fire(
                "ChatJoinResult",
                vec![EventArg::Str(m.name.to_string_lossy()), EventArg::Int(m.result.into())],
            ),
            AnyMessage::ChatChannelMemberList(m) => {
                let found = {
                    let mut cc = self.chat.borrow_mut();
                    let i = cc.find(u32::from(m.channel.r#type), m.channel.id);
                    i.map(|i| {
                        cc.channels[i].members = m
                            .member_names
                            .iter()
                            .zip(m.member_flags.iter().copied().chain(std::iter::repeat(0)))
                            .map(|(n, f)| (n.to_string_lossy(), f))
                            .collect();
                    })
                    .is_some()
                };
                if found {
                    self.fire("ChatList", vec![channel_arg(&m.channel)]);
                }
            }
            _ => return false,
        }
        true
    }

    /// 0x03E1 RealmBroadcast in the world (`0x1403ec722`): tier 0 fires `RealmBroadcastTierHigh(text)`, tier 1
    /// `RealmBroadcastTierMedium(text)`, then every tier's text goes on the Realm channel (25) with no sender.
    fn realm_broadcast(&self, m: &openstar_wire::RealmBroadcast) {
        let event = match m.tier {
            0 => Some("RealmBroadcastTierHigh"),
            1 => Some("RealmBroadcastTierMedium"),
            _ => None,
        };
        if let Some(event) = event {
            self.fire(event, vec![EventArg::Str(m.text.to_string_lossy())]);
        }
        self.system_line(REALM, 0, m.text.0.clone(), String::new());
    }

    /// 0x075F RealmFirstAchievementAnnounce (`FUN_1403f38b0`): for an `Achievement.tbl` row, text 0x8361e (0x8361f for
    /// a guild) formatted with the achiever's name as a literal (text 0x6c, "Unknown", when it is empty) and the row's
    /// title (`+0x14`) goes on the Realm channel (25) with no sender, then `RealmFirstAchievementAnnounce(
    /// nAchievementId, bGuild, strName, strMessage)` fires. An unknown row does nothing.
    fn realm_first(&self, m: &openstar_wire::RealmFirstAchievementAnnounce) {
        let id = u32::from(m.achievement_id);
        let title_id = {
            let a = self.achievements.borrow();
            let Some(row) = a.rows.get(&id) else { return };
            row.texts[0]
        };
        let title = self.achievements.borrow().texts.get(&title_id).cloned().unwrap_or_else(|| self.chat_text(title_id));
        let mut name = m.achiever_name.to_string_lossy();
        if name.is_empty() {
            name = self.chat_text(0x6c);
        }
        let template = self.chat_text(if m.is_guild { 0x8361f } else { 0x8361e });
        let args = [
            crate::weasel::Arg { name: Some(name.clone()), literal: true, ..Default::default() },
            crate::weasel::Arg { name: Some(title), ..Default::default() },
        ];
        let text = crate::weasel::format(&template, &args, None);
        self.system_line(REALM, 0, text.encode_utf16().collect(), String::new());
        self.fire(
            "RealmFirstAchievementAnnounce",
            vec![EventArg::Int(id.into()), EventArg::Bool(m.is_guild), EventArg::Str(name), EventArg::Str(text)],
        );
    }

    /// The row flags of the channel `c` names, `None` when the manager has no such channel.
    fn chat_flags(&self, c: &ChatChannelId) -> Option<u32> {
        let cc = self.chat.borrow();
        cc.find(u32::from(c.r#type), c.id).map(|i| cc.row(&cc.channels[i]).flags)
    }

    /// `LocalizedText` `id`, empty for 0 or an id with no text (`FUN_14034bdd0`).
    fn chat_text(&self, id: u32) -> String {
        if id == 0 {
            return String::new();
        }
        let lookup = self.chat.borrow().text.clone();
        lookup.and_then(|t| t(id)).unwrap_or_default()
    }

    /// `FUN_140003890` with no unit: a line on `(kind, unique_id)` as it is, no input parse or formats; an empty
    /// text posts nothing.
    pub(crate) fn system_line(&self, kind: u32, unique_id: u64, text: Vec<u16>, sender: String) {
        if text.is_empty() {
            return;
        }
        self.fire_chat_line(&ChatLine {
            kind,
            unique_id,
            sender,
            text,
            ..ChatLine::default()
        });
    }

    /// `FUN_140402f20`'s profanity pass: when the `chat.filter` console variable is on, or the line's channel is one
    /// the manager has with its own profanity flag (`+0x04` bit 0, `ChatChannel:SetProfanity`) set, each hit of the
    /// word filter's chat set becomes a profanity range (type 7) over the word, its value the client clock. The
    /// client also filters every line in the Chinese game mode (`DAT_140c635f0 + 0x1708`); Openstar is the West build.
    fn profanity_ranges(&self, channel: &ChatChannelId, text: &[u16]) -> Vec<crate::chat_text::Format> {
        let cc = self.chat.borrow();
        let Some(filter) = cc.word_filter.clone() else { return Vec::new() };
        // `chat.filter` (`DAT_140c45f50`, per settings layer, default on).
        let cvar = cc.filter_cvar;
        let own = cc.find(u32::from(channel.r#type), channel.id).is_some_and(|i| cc.channels[i].profanity);
        drop(cc);
        if !cvar && !own {
            return Vec::new();
        }
        let clock = u64::from(self.clock());
        filter
            .find(crate::word_filter::CHAT, text)
            .into_iter()
            .map(|(start, len)| crate::chat_text::Format {
                kind: crate::chat_text::PROFANITY,
                start: start as u16,
                end: (start + len) as u16,
                value: clock,
                nav: (0, 0.0, 0.0),
            })
            .collect()
    }

    /// `FUN_140402f20` (module docs).
    fn chat_message(&self, m: &openstar_wire::ChatMessage) {
        let identity = (m.sender.realm_id, m.sender.character_id);
        let kind = u32::from(m.channel.r#type);
        {
            let friends = self.friendships.borrow();
            if identity.0 != 0 && identity.1 != 0 {
                let ignored = friends.friends.iter().find(|f| {
                    (f.character.realm_id, f.character.character_id) == identity
                });
                if ignored.is_some_and(|f| f.kind == TYPE_IGNORE) {
                    return;
                }
            }
            if kind == ACCOUNT_WHISPER && !m.is_self {
                let known = friends.accounts.iter().flat_map(|a| &a.characters).any(|c| {
                    (c.identity.realm_id, c.identity.character_id) == identity
                });
                if !known {
                    return;
                }
            }
        }
        let flags = self.chat_flags(&m.channel);
        let report_id = if m.is_self {
            0
        } else {
            let id = {
                let mut cc = self.chat.borrow_mut();
                cc.last_report_id = cc.last_report_id.wrapping_add(1);
                cc.last_report_id
            };
            let line = ChatReportLine {
                character: identity,
                name: m.sender_name.to_string_lossy(),
                text: m.text.text.to_string_lossy(),
            };
            self.add_chat_report_line(id, line);
            id
        };
        let bubble = flags.is_some_and(|f| f & BUBBLE != 0)
            && m.unit_id != 0
            && self.get(m.unit_id).is_some()
            && !m.is_auto_response;
        let mut formats: Vec<_> = m.text.formats.iter().map(format_of).collect();
        formats.extend(self.profanity_ranges(&m.channel, &m.text.text.0));
        self.fire_chat_line(&ChatLine {
            kind,
            unique_id: m.channel.id,
            unit: m.unit_id,
            sender: m.sender_name.to_string_lossy(),
            realm: m.sender_realm.to_string_lossy(),
            presence: m.presence_state.into(),
            text: m.text.text.0.clone(),
            formats,
            is_self: m.is_self,
            gm: m.is_gm,
            auto_response: m.is_auto_response,
            bubble,
            cross_faction: m.text.cross_faction,
            report_id,
            premium_tier: m.premium_tier,
        });
    }

    /// `FUN_140403400` (module docs).
    fn chat_accepted(&self, m: &openstar_wire::ChatMessageAccepted) {
        let Some(p) = self.free_pending(m.message_id) else { return };
        let presence = self.friendships.borrow().personal.presence;
        let echo = openstar_wire::ChatMessage {
            channel: ChatChannelId { r#type: p.kind as u16, id: p.unique_id },
            is_gm: m.is_gm,
            is_self: true,
            is_auto_response: false,
            sender: Default::default(),
            sender_name: m.sender_name.clone(),
            sender_realm: m.sender_realm.clone(),
            presence_state: presence as u8,
            text: openstar_wire::ChatText {
                text: WString(p.text),
                formats: p.formats.iter().map(crate::chat::wire_format).collect(),
                cross_faction: false,
                message_id: 0,
            },
            unit_id: m.unit_id,
            premium_tier: m.premium_tier,
        };
        self.chat_message(&echo);
    }

    /// `FUN_1404039f0` (module docs).
    fn chat_joined(&self, m: &openstar_wire::ChatChannelJoined) {
        let (kind, unique_id) = (u32::from(m.channel.r#type), m.channel.id);
        if self.chat.borrow().find(kind, unique_id).is_none() {
            let mut channel = {
                let cc = self.chat.borrow();
                let Some(row) = cc.row_index(kind) else { return };
                let r = &cc.rows[row];
                if r.flags & JOINABLE == 0 {
                    return;
                }
                let mut c = Channel::new(row, r, unique_id);
                if kind == CUSTOM {
                    c.member_flags = m.member_flags;
                    c.name = m.name.to_string_lossy();
                }
                if r.flags & ZONE_SCOPED != 0 {
                    c.zone_name = self.chat_zone_name(cc.zone);
                }
                c
            };
            self.number_channel(&mut channel, m.unknown_20);
            let mut cc = self.chat.borrow_mut();
            let key = |cc: &crate::chat::ChatChannels, c: &Channel| (cc.row(c).id, c.unique_id);
            let at = cc.channels.iter().position(|c| key(&cc, c) > (kind, unique_id)).unwrap_or(cc.channels.len());
            cc.channels.insert(at, channel);
        }
        self.fire("ChatJoin", vec![EventArg::ChatChannel(kind, unique_id)]);
    }

    /// `FUN_140407990`: the channel's number. The one the server asked for, when it fits; then, except for Society
    /// and Custom channels, none; then the lowest of 1..99 that fits ([`numbered_commands`]).
    fn number_channel(&self, channel: &mut Channel, requested: u32) {
        let kind = self.chat.borrow().row(channel).id;
        if requested != 0 && self.try_number(channel, requested) {
            return;
        }
        if kind != SOCIETY && kind != CUSTOM && self.try_number(channel, 0) {
            return;
        }
        for n in 1..=MAX_NUMBER {
            if self.try_number(channel, n) {
                return;
            }
        }
    }

    /// `FUN_140407600`: gives the channel its commands with number `n` unless one of them is a command already.
    fn try_number(&self, channel: &mut Channel, n: u32) -> bool {
        let row = self.chat.borrow().row(channel).clone();
        let names = numbered_commands(&row, n);
        let taken = self.slash_commands();
        if names.iter().filter(|s| !s.is_empty()).any(|s| taken.get(s).is_some()) {
            return false;
        }
        let [command, abbreviation, alt0, alt1, uni0, uni1] = names;
        channel.command = command;
        channel.abbreviation = abbreviation;
        channel.alternates = [alt0, alt1];
        channel.universal = [uni0, uni1];
        true
    }

    /// 0x01BF (`ChatChannelLeft`): only for a joinable channel.
    fn chat_left(&self, m: &openstar_wire::ChatChannelLeft) {
        let (kind, unique_id) = (u32::from(m.channel.r#type), m.channel.id);
        {
            let mut cc = self.chat.borrow_mut();
            let Some(i) = cc.find(kind, unique_id) else { return };
            if cc.row(&cc.channels[i]).flags & JOINABLE == 0 {
                return;
            }
            cc.channels.remove(i);
        }
        self.fire(
            "ChatLeave",
            vec![EventArg::ChatChannel(kind, unique_id), EventArg::Bool(m.reason == 1), EventArg::Bool(m.reason == 2)],
        );
    }

    /// 0x01DA (`ChatZoneChanged`).
    fn chat_zone_changed(&self, zone: u32) {
        let name = self.chat_zone_name(zone);
        {
            let mut cc = self.chat.borrow_mut();
            cc.zone = zone;
            let zoned: Vec<usize> = (0..cc.channels.len())
                .filter(|&i| cc.row(&cc.channels[i]).flags & ZONE_SCOPED != 0)
                .collect();
            for i in zoned {
                cc.channels[i].zone_name = name.clone();
            }
        }
        self.fire("ChatZoneChange", vec![EventArg::Str(name)]);
    }

    /// `WorldZone.tbl` row `zone`'s own name (`FUN_14024db80`, then its `localizedTextIdName`); `""` for none.
    fn chat_zone_name(&self, zone: u32) -> String {
        self.world_zones.get(&zone).map(|r| r.name.clone()).unwrap_or_default()
    }
}
