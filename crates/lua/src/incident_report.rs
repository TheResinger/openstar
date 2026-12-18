//! The client's infraction report object (`Game.IncidentReport`, vtable `PTR_FUN_140b74c90`, 0x68 bytes) and the
//! natives that prepare one for the `ReportPlayer` addon.
//!
//! ## The object
//!
//! A report holds the reported name (`+0x18`), a text (`+0x20`), the description the confirmation shows (`+0x28`,
//! [`IncidentReport::rebuild`] / `FUN_14073e320`), the comment the report sends (`+0x30`), the reported character
//! (`+0x38` realm, `+0x40` character id), the reason (`+0x48`, `IncidentReportLib.CodeEnumReportPlayerReason`), the
//! source (`+0x4c`, `CodeEnumReportPlayerSource`), a context id (`+0x50`), when it was made (`+0x58`), whether it was
//! edited (`+0x60`) and whether to ignore the player too (`+0x64`). The two constructors (`FUN_14073de90`,
//! `FUN_14073e140`) copy the text into the comment; `FUN_14073de90` clears the text for source 0 (`Default`).
//!
//! The class (`FUN_14073e860` registers it with `IncidentReportLib`) has `GetName` (`FUN_14073efc0`, nil without a
//! name), `SetName` (`FUN_14073f060`), `GetDescription` (`FUN_14073ec10`), `GetSource` (`FUN_14073ecb0`, nil above
//! 11), `GetReason` (`FUN_14073ed30`, nil above 3), `SetReason` (`FUN_14073ef30`), `GetAvailableReasons`
//! (`FUN_14073edb0`), `SetPermanentIgnore` / `GetPermanentIgnore` (`FUN_14073f1c0` / `FUN_14073f150`) and `__eq`
//! (`FUN_14073dcc0`, the same object). `IncidentReportLib.is` (`FUN_14073dd50`) tells one apart.
//!
//! ## Where reports come from
//!
//! - `GameLib.PrepareInfractionReport(oInput, nReason)` (`FUN_1407058b0`): see [`prepare_from_input`].
//! - `GameLib.GetLastTargetedPlayerName(nIndex)` (`FUN_140705bd0`): the name in slot `nIndex - 1` of the two last
//!   targeted players (`world + 0x6410`, [`IncidentState::last_targeted`]), which the client's target change
//!   (`FUN_14055b0e0`) keeps: targeting another player unit (kind 0x14 or 0x17) moves it to slot 0 and the
//!   previous slot-0 player to slot 1.
//! - `ChatSystemLib.PrepareInfractionReport(nReportId)` (`FUN_140731740`): the chat line of that report id
//!   (the chat manager's ring at `+0xd8..+0xf0`, entries of 0x30 bytes), source 5 (`Chat`).
//! - `FriendshipLib.PrepareInfractionReportInvite(nId)` (`FUN_14070f5d0`): a character friend invite (source 2,
//!   `FriendRequest`) or, failing that, an account invite (source 9, `AccountFriendRequest`) of that id.
//! - `GroupLib.PrepareInfractionReportInvite()` (`FUN_140744b40`): the received group invite's inviter (source 3,
//!   `PartyRequest`).
//! - `P2PTrading.PrepareInfractionReport()` (`FUN_14074bc70`): the other side of a trade the player did not start
//!   (source 8, `TradeRequest`).
//! - `GuildLib.PrepareInfractionReportInvite()` (`FUN_14075d640`): the pending guild invite 0x0491 keeps (source 6,
//!   `GuildRequest`).
//! - `HousingLib.PrepareInfractionReport()` (`FUN_140737ce0`): the inviter of the last neighbor invite 0x0514 kept
//!   (source 10, `NeighborRequest`).
//!
//! The sources' names are the enum table at `0x140c34b50` (`{ name, value }` pairs, 0 `Default` to 11 `Overturn`)
//! that `FUN_14073e860` registers.
//!
//! Not yet: sending the report (0x06C5, from the `ReportPlayer` action-confirm button, `FUN_14051c9d0` ->
//! `FUN_14073e640`), which needs action-confirm buttons, and the chat ring's lines, which come from received chat
//! messages that do not reach the chat manager yet ([`IncidentState::chat_lines`] stays empty in a session).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use mlua::{Lua, MetaMethod, UserData, UserDataMethods, Value};

use crate::unit::{units, Units};

/// `IncidentReportLib.CodeEnumReportPlayerSource.Default`.
pub const SOURCE_DEFAULT: u32 = 0;
/// `CodeEnumReportPlayerSource.FriendRequest`.
pub const SOURCE_FRIEND_REQUEST: u32 = 2;
/// `CodeEnumReportPlayerSource.PartyRequest`.
pub const SOURCE_PARTY_REQUEST: u32 = 3;
/// `CodeEnumReportPlayerSource.InWorld`.
pub const SOURCE_IN_WORLD: u32 = 4;
/// `CodeEnumReportPlayerSource.Chat`.
pub const SOURCE_CHAT: u32 = 5;
/// `CodeEnumReportPlayerSource.GuildRequest`.
pub const SOURCE_GUILD_REQUEST: u32 = 6;
/// `CodeEnumReportPlayerSource.TradeRequest`.
pub const SOURCE_TRADE_REQUEST: u32 = 8;
/// `CodeEnumReportPlayerSource.AccountFriendRequest`.
pub const SOURCE_ACCOUNT_FRIEND_REQUEST: u32 = 9;
/// `CodeEnumReportPlayerSource.NeighborRequest`.
pub const SOURCE_NEIGHBOR_REQUEST: u32 = 10;

/// `CodeEnumReportPlayerReason.Bot`: `GameLib.PrepareInfractionReport`'s reason when none is given.
const REASON_BOT: u32 = 1;

/// `LocalizedText` of the description, "Report $1n for $2n? \n\n$3n" (`FUN_14073e320`).
pub const DESCRIPTION_TEXT: u32 = 0x986c5;
/// `LocalizedText` 0x6c, "Unknown": the name in the description when the report has none.
pub const UNKNOWN_TEXT: u32 = 0x6c;
/// The reasons' `LocalizedText` in the description: Spam (0 and any other), Bot, Cheat, AFK.
pub const REASON_TEXTS: [u32; 4] = [0x986e9, 0x986ea, 0x986e8, 0x986eb];
/// Every text id above, for the loader to resolve into `Units::ui_texts`.
pub const REPORT_TEXTS: [u32; 6] = [DESCRIPTION_TEXT, UNKNOWN_TEXT, 0x986e9, 0x986ea, 0x986e8, 0x986eb];

/// One report (module docs give the offsets).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IncidentReport {
    /// `+0x18`: the reported name; `None` when there is none.
    pub name: Option<String>,
    /// `+0x20`: the text, "" when the constructor had none.
    pub text: String,
    /// `+0x28`.
    pub description: String,
    /// `+0x30`: the comment sent with the report.
    pub comment: Option<String>,
    /// `+0x38` / `+0x40`: realm and character id, 0 when unknown.
    pub character: (u16, u64),
    /// `+0x48`.
    pub reason: u32,
    /// `+0x4c`.
    pub source: u32,
    /// `+0x50`: the chat line, invite, group, trade partner or unit the report is about.
    pub context: u64,
    /// `+0x60`.
    pub edited: bool,
    /// `+0x64`.
    pub permanent_ignore: bool,
}

impl IncidentReport {
    /// `FUN_14073e140` / `FUN_14073de90`: the text is copied into the comment, then the description is built.
    /// (`FUN_14073de90` clears the text again for source 0; its one such caller sets the comment after.)
    pub fn new(
        texts: &HashMap<u32, String>,
        name: Option<String>,
        text: Option<String>,
        reason: u32,
        source: u32,
        context: u64,
        character: (u16, u64),
    ) -> IncidentReport {
        let mut r = IncidentReport {
            comment: text.clone(),
            text: text.unwrap_or_default(),
            name,
            reason,
            source,
            context,
            character,
            ..IncidentReport::default()
        };
        r.rebuild(texts);
        r
    }

    /// `FUN_14073e320`: for source 12 or reason 4 the description is the text; otherwise "Report <name> for
    /// <reason>? \n\n<text>", the name "Unknown" when there is none.
    pub fn rebuild(&mut self, texts: &HashMap<u32, String>) {
        let text = |id: u32| texts.get(&id).cloned().unwrap_or_default();
        if self.source == 12 || self.reason == 4 {
            self.description = self.text.clone();
            return;
        }
        let name = match &self.name {
            Some(n) if !n.is_empty() => n.clone(),
            _ => text(UNKNOWN_TEXT),
        };
        let reason = match self.reason {
            1..=3 => REASON_TEXTS[self.reason as usize],
            _ => REASON_TEXTS[0],
        };
        self.description = crate::weasel::format_texts(&text(DESCRIPTION_TEXT), &[name, text(reason), self.text.clone()]);
    }

    /// `GetAvailableReasons` (`FUN_14073edb0`): all four for sources 0, 4 and 7 (`Default`, `InWorld`,
    /// `PvpMatch`); Spam alone for 1, 2, 3, 5, 6 and 8; none for the others.
    pub fn available_reasons(&self) -> &'static [u32] {
        match self.source {
            0 | 4 | 7 => &[0, 1, 2, 3],
            1 | 2 | 3 | 5 | 6 | 8 => &[0],
            _ => &[],
        }
    }

    /// `SetReason` (`FUN_14073ef30`): only for sources 0, 4 and 7 (mask 0x91) and a reason up to 3.
    pub fn set_reason(&mut self, reason: u32, texts: &HashMap<u32, String>) {
        if self.source < 8 && 0x91u32 >> self.source & 1 != 0 && reason < 4 {
            self.reason = reason;
            self.rebuild(texts);
            self.edited = true;
        }
    }

    /// `SetName` (`FUN_14073e6d0`): only for source 0; the name becomes the comment too and the text is
    /// cleared. Returns whether it was set.
    pub fn set_name(&mut self, name: &str, texts: &HashMap<u32, String>) -> bool {
        if self.source != SOURCE_DEFAULT {
            return false;
        }
        self.name = Some(name.to_owned());
        self.comment = Some(name.to_owned());
        self.text.clear();
        self.edited = true;
        self.rebuild(texts);
        true
    }
}

/// One of the two last targeted players (`world + 0x6410` / `+0x6418`, 0x30 bytes, vtable `PTR_FUN_140b6c6f0`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LastTargeted {
    /// `+0x10`.
    pub unit_id: u32,
    /// `+0x18`: the unit's name.
    pub name: String,
    /// `+0x20` / `+0x28`: the unit's `+0x1a0` / `+0x1a8`.
    pub character: (u16, u64),
}

/// A line of the chat manager's report ring (0x30 bytes).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatReportLine {
    /// `+0x08`: the sender.
    pub character: (u16, u64),
    /// `+0x20`.
    pub name: String,
    /// `+0x28`.
    pub text: String,
}

/// What the report natives read that no other module keeps.
#[derive(Debug, Clone, Default)]
pub struct IncidentState {
    /// `world + 0x6410`, `+0x6418`: the last targeted player first.
    pub last_targeted: [Option<LastTargeted>; 2],
    /// The chat manager's report ring by report id.
    pub chat_lines: HashMap<u32, ChatReportLine>,
}

impl Units {
    /// The target-change half of `FUN_14055b0e0` that keeps the last targeted players: another player unit
    /// (kind 0x14 or 0x17) already in slot 0 stays; one in slot 1 swaps to slot 0; otherwise slot 0 moves to slot
    /// 1 and the unit takes slot 0.
    pub(crate) fn note_targeted_player(&self, target: u32) {
        if Some(target) == self.player() {
            return;
        }
        let Some(unit) = self.get(target) else { return };
        if unit.kind != 0x14 && unit.kind != 0x17 {
            return;
        }
        let mut s = self.incidents.borrow_mut();
        let slots = &mut s.last_targeted;
        let holds = |slot: &Option<LastTargeted>| slot.as_ref().is_some_and(|t| t.unit_id == target);
        if holds(&slots[0]) {
            return;
        }
        if holds(&slots[1]) {
            slots.swap(0, 1);
            return;
        }
        slots.swap(0, 1);
        let character = unit.character.unwrap_or_default();
        slots[0] = Some(LastTargeted { unit_id: target, name: unit.name.clone(), character });
    }

    /// A line of the chat report ring, as a received chat line would store it (module docs).
    pub fn add_chat_report_line(&self, report_id: u32, line: ChatReportLine) {
        self.incidents.borrow_mut().chat_lines.insert(report_id, line);
    }

    /// `FUN_14070d100`: the last targeted player in `slot` (0 or 1).
    pub fn last_targeted(&self, slot: usize) -> Option<LastTargeted> {
        self.incidents.borrow().last_targeted.get(slot).cloned().flatten()
    }
}

/// A `Game.IncidentReport`: a shared report, as the client's reference-counted one.
#[derive(Debug, Clone)]
pub struct LuaIncidentReport(pub Rc<RefCell<IncidentReport>>);

impl LuaIncidentReport {
    pub fn new(r: IncidentReport) -> LuaIncidentReport {
        LuaIncidentReport(Rc::new(RefCell::new(r)))
    }
}

fn texts(lua: &Lua) -> HashMap<u32, String> {
    let Some(u) = units(lua) else { return HashMap::new() };
    REPORT_TEXTS.iter().filter_map(|&id| Some((id, u.ui_texts.get(&id)?.clone()))).collect()
}

fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

impl UserData for LuaIncidentReport {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            let get = |v: &Value| match v {
                Value::UserData(ud) => ud.borrow::<LuaIncidentReport>().ok().map(|r| Rc::clone(&r.0)),
                _ => None,
            };
            Ok(match (get(&a), get(&b)) {
                (Some(a), Some(b)) => Rc::ptr_eq(&a, &b),
                _ => false,
            })
        });
        m.add_method("GetName", |_, this, ()| Ok(this.0.borrow().name.clone()));
        m.add_method("GetDescription", |_, this, ()| Ok(this.0.borrow().description.clone()));
        m.add_method("GetSource", |_, this, ()| Ok(Some(this.0.borrow().source).filter(|&s| s <= 11)));
        m.add_method("GetReason", |_, this, ()| Ok(Some(this.0.borrow().reason).filter(|&r| r <= 3)));
        m.add_method("GetAvailableReasons", |lua, this, ()| {
            lua.create_sequence_from(this.0.borrow().available_reasons().iter().copied())
        });
        m.add_method("SetReason", |lua, this, reason: Value| {
            let reason = crate::money::to_int(&reason) as u32;
            let t = texts(lua);
            this.0.borrow_mut().set_reason(reason, &t);
            Ok(())
        });
        // FUN_14073f060: the name argument, "" when missing; true when the report took it.
        m.add_method("SetName", |lua, this, name: Value| {
            let name = match name {
                Value::Nil => String::new(),
                v => lua.coerce_string(v)?.map(|s| s.to_string_lossy()).unwrap_or_default(),
            };
            let t = texts(lua);
            Ok(this.0.borrow_mut().set_name(&name, &t))
        });
        // FUN_14073f1c0: the argument's Lua truth (nil and false clear it); either way the report is edited.
        m.add_method("SetPermanentIgnore", |_, this, v: Value| {
            let mut r = this.0.borrow_mut();
            r.permanent_ignore = truthy(&v);
            r.edited = true;
            Ok(())
        });
        // FUN_14073f150: true, or nil when not set.
        m.add_method("GetPermanentIgnore", |_, this, ()| Ok(this.0.borrow().permanent_ignore.then_some(true)));
    }
}

/// `FUN_14073eb30`: a report as a `Game.IncidentReport`; the natives push nil for none.
pub(crate) fn push(r: Option<IncidentReport>) -> Option<LuaIncidentReport> {
    r.map(LuaIncidentReport::new)
}

/// `GameLib.PrepareInfractionReport(oInput, nReason)` (`FUN_1407058b0`). The reason is argument 2 when given
/// (`FUN_140056d60`), else 1 (`Bot`).
///
/// - A number: the last targeted player `oInput - 1` (`FUN_14070d100`), source 4 (`InWorld`), its unit id as the
///   context; nil for an empty slot.
/// - A string: that name, source 0, no character; nil for "".
/// - Anything else: a report with no name, source 0.
pub(crate) fn prepare_from_input(lua: &Lua, input: Value, reason: Value) -> mlua::Result<Option<LuaIncidentReport>> {
    let reason = match &reason {
        Value::Nil => REASON_BOT,
        v => crate::money::to_int(v) as u32,
    };
    let t = texts(lua);
    let report = match &input {
        Value::Integer(_) | Value::Number(_) => {
            let idx = crate::money::to_int(&input).wrapping_sub(1);
            let Some(slot) = usize::try_from(idx).ok().and_then(|i| units(lua).and_then(|u| u.last_targeted(i))) else {
                return Ok(None);
            };
            IncidentReport::new(&t, Some(slot.name), None, reason, SOURCE_IN_WORLD, slot.unit_id.into(), slot.character)
        }
        Value::String(s) => {
            let name = s.to_string_lossy();
            if name.is_empty() {
                return Ok(None);
            }
            // FUN_14073de90 with source 0: the name is the comment, the text cleared.
            let mut r = IncidentReport::new(&t, Some(name.clone()), None, reason, SOURCE_DEFAULT, 0, (0, 0));
            r.comment = Some(name);
            r
        }
        _ => IncidentReport::new(&t, None, None, reason, SOURCE_DEFAULT, 0, (0, 0)),
    };
    Ok(push(Some(report)))
}

/// `GameLib.GetLastTargetedPlayerName(nIndex)` (`FUN_140705bd0`): nil for an empty slot or an empty name.
pub(crate) fn last_targeted_name(lua: &Lua, index: Value) -> Option<String> {
    let idx = usize::try_from(crate::money::to_int(&index).wrapping_sub(1)).ok()?;
    units(lua)?.last_targeted(idx).map(|t| t.name).filter(|n| !n.is_empty())
}

/// `ChatSystemLib.PrepareInfractionReport(nReportId)` (`FUN_140731740`): nil without that line.
pub(crate) fn prepare_for_chat(lua: &Lua, id: Value) -> Option<LuaIncidentReport> {
    let id = crate::money::to_int(&id) as u32;
    let u = units(lua)?;
    let line = u.incidents.borrow().chat_lines.get(&id).cloned()?;
    let t = texts(lua);
    let r = IncidentReport::new(&t, Some(line.name), Some(line.text), 0, SOURCE_CHAT, 0, line.character);
    push(Some(r))
}

/// `FriendshipLib.PrepareInfractionReportInvite(nId)` (`FUN_14070f5d0`): the character invite's name and note
/// with its uuid as the context, else the account invite's display name and note.
pub(crate) fn prepare_for_friend_invite(lua: &Lua, id: Value) -> Option<LuaIncidentReport> {
    let id = crate::money::to_int(&id) as u32;
    let u = units(lua)?;
    let t = texts(lua);
    let f = u.friendships.borrow();
    let r = if let Some(i) = f.invite(id) {
        IncidentReport::new(&t, Some(i.name.clone()), Some(i.note.clone()), 0, SOURCE_FRIEND_REQUEST, i.uuid, (0, 0))
    } else {
        let i = f.account_invite(id)?;
        let (name, note) = (i.display_name.clone(), i.note.clone());
        IncidentReport::new(&t, Some(name), Some(note), 0, SOURCE_ACCOUNT_FRIEND_REQUEST, i.uuid, (0, 0))
    };
    push(Some(r))
}

/// `GroupLib.PrepareInfractionReportInvite()` (`FUN_140744b40`): nil without a received invite; else the inviter's
/// row name (none past the rows), the group id as the context.
pub(crate) fn prepare_for_group_invite(lua: &Lua) -> Option<LuaIncidentReport> {
    let u = units(lua)?;
    let inv = u.groups().invite.clone().filter(|i| i.group_id != 0)?;
    let name = inv.members.get(inv.inviter_index as usize).map(|m| m.name.clone());
    let t = texts(lua);
    push(Some(IncidentReport::new(&t, name, None, 0, SOURCE_PARTY_REQUEST, inv.group_id, (0, 0))))
}

/// `P2PTrading.PrepareInfractionReport()` (`FUN_14074bc70`): nil without a trade, without a player, or when the
/// player started it; else the initiator's name (none when it is not a unit here), its unit id as the context.
pub(crate) fn prepare_for_trade(lua: &Lua) -> Option<LuaIncidentReport> {
    let u = units(lua)?;
    let trade = u.trade()?;
    if Some(trade.initiator) == u.player() || u.player().is_none() {
        return None;
    }
    let name = u.get(trade.initiator).map(|s| s.name.clone());
    let t = texts(lua);
    push(Some(IncidentReport::new(&t, name, None, 0, SOURCE_TRADE_REQUEST, trade.initiator.into(), (0, 0))))
}

/// `GuildLib.PrepareInfractionReportInvite()` (`FUN_14075d640`): nil until 0x0491 has kept an invite (`DAT_140c7de48`
/// 0); else the inviter's name (`DAT_140c7de38`) with the guild's name (`DAT_140c7de40`) as the text, reason 0, the
/// guild id as the context and no character.
pub(crate) fn prepare_for_guild_invite(lua: &Lua) -> Option<LuaIncidentReport> {
    let u = units(lua)?;
    let inv = u.guilds().invite().cloned()?;
    let t = texts(lua);
    let (name, text) = (Some(inv.inviter_name), Some(inv.guild_name));
    push(Some(IncidentReport::new(&t, name, text, 0, SOURCE_GUILD_REQUEST, inv.guild_id, (0, 0))))
}

/// `HousingLib.PrepareInfractionReport()` (`FUN_140737ce0`): nil unless the kept inviter's realm (`mgr + 0x158`) and
/// character id (`+0x160`) are both not 0; else its name (`+0x168`), no text, reason 0, context 0 and its character.
pub(crate) fn prepare_for_neighbor_invite(lua: &Lua) -> Option<LuaIncidentReport> {
    let u = units(lua)?;
    let inv = u.housing_neighbor_inviter()?;
    let t = texts(lua);
    push(Some(IncidentReport::new(&t, Some(inv.name), None, 0, SOURCE_NEIGHBOR_REQUEST, 0, inv.character)))
}
