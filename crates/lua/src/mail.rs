//! The mail system (`world + 0x6bc8`, `spec/protocol/_MAIL.md`): the inbox and `MailSystemLib` (preloaded,
//! `FUN_1406b5f60`) with the `Game.MailSystem` message objects.
//!
//! The inbox (`+0x20`, count `+0x28`) is kept in descending mail id order (`FUN_140629a50`, searched by
//! `FUN_140629af0`). 0x05A3 MailList (`FUN_14062a340` → `FUN_140629c20`) inserts each mail whose id is not there yet
//! and ignores the rest; 0x05A7 MailRemoved takes one out.
//!
//! - `GetInbox` (`FUN_1406b45e0`): the inbox in that order, as message objects (`FUN_1406b5ed0`), which hold the
//!   mail id and look the mail up again on each call.
//! - `IsThereUnreadMail` (`FUN_1406b4c70`): whether any mail lacks flag 0x02.
//! - `is` (`FUN_1406b5d90`): whether a value is a message object.
//! - `Game.MailSystem:GetIdStr` (`FUN_1406b4420`): the held id as `%I64u`, whether or not the mail is still there.
//! - `AtMailbox` (`FUN_1406b4da0` → `FUN_1406b4cf0`): whether the nearest mailbox (`+0x00`) is a known mailbox
//!   unit in range; see [`at_mailbox`].
//! - `GetSendCost` (`FUN_1406b4f70` → `FUN_1403e0630`): the credits a mail costs to send; see [`send_cost`].
//! - `MarkMultipleMessagesAsRead` (`FUN_1406b5a40` → `FUN_14062b0b0`): marks mails read and sends 0x0122; see
//!   [`Units::mark_mails_read`].
//! - `TakeAllAttachmentsFromMultipleMessages` (`FUN_1406b56f0` → `FUN_14062aa70`): sends 0x0125 for the listed
//!   mails; see [`Units::take_all_attachments`].
//! - `DeleteMultipleMessages` (`FUN_1406b53a0` → `FUN_14062ad80`): sends 0x011E for the listed mails; see
//!   [`delete_multiple`] and [`Units::delete_mails`].
//! - `GetItemFromInventoryId` (`FUN_1406b46d0`): the player's item at an inventory id; see [`item_from_inventory_id`].
//!
//! - `GetSubjectCharacterLimit` (`0x1406b4f10`) 49, `GetRealmCharacterLimit` (`0x1406b4eb0`) 50,
//!   `GetNameCharacterLimit` (`0x1406b4e80`) 32, `GetMessageCharacterLimit` (`0x1406b4ee0`) 499 and
//!   `GetAttachmentMaxCount` (`0x1406b4f40`) 10: constants.
//!
//! Not yet: `GetMessageInfo` (`FUN_1406b43c0` → `FUN_1406b33f0`) and the other message methods, the `AvailableMail`
//! / `UnavailableMail` events, 0x05A2 / 0x05A8, the per-tick nearest-mailbox search (`FUN_14062a160`, which needs
//! the other units' positions) and the other requests.

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{AnyMessage, MailEntry};

use crate::item::{LuaItem, LOOKUP_LOCATIONS};
use crate::module::ApiModule;
use crate::money::Money;
use crate::reward_rotation::SendLimit;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// Mail flag 0x02: read.
const READ: u32 = 0x02;

/// `GameLib.CodeEnumGenericError` 64, `Mail_Busy`: what `MailResult` gives when the rate limit drops a request.
pub const MAIL_BUSY: i64 = 0x40;
/// `GameLib.CodeEnumGenericError` 161, `Mail_LevelRequirement`: the player is below the level taking all needs.
pub const MAIL_LEVEL_REQUIREMENT: i64 = 0xa1;
/// `GameFormula.tbl` row whose `dataint0` is the level `FUN_14062aa70` asks for (`FUN_140200220(0x939)`), 3 without
/// the row.
const TAKE_ALL_LEVEL_FORMULA: u32 = 0x939;
const MISSING_TAKE_ALL_LEVEL: u32 = 3;

/// The mail system (`world + 0x6bc8`): the nearest mailbox, the request rate limit and the inbox, in descending mail
/// id order.
#[derive(Debug)]
pub struct Inbox {
    /// `+0x00` / `+0x04`: the nearest mailbox unit in range and its edge-to-edge distance, `None` when there is none
    /// (`spec/protocol/_MAIL.md` §2.2).
    nearest_mailbox: Option<(u32, f32)>,
    /// `+0x08..+0x18`: the rate limit the mail requests pass (see [`mail_limit`]).
    limit: SendLimit,
    /// `+0x20`, count `+0x28`.
    mails: Vec<MailEntry>,
}

impl Default for Inbox {
    fn default() -> Inbox {
        Inbox { nearest_mailbox: None, limit: mail_limit(0), mails: Vec::new() }
    }
}

/// The mail system's rate limit as `CWorld::CWorld` (`FUN_1403e1400`, `0x1403e1c2a..0x1403e1c84`) sets it up at
/// `clock` (`spec/protocol/_MAIL.md` §3.1): the window starts 51000 ms back (`+0x08`), no requests in it (`+0x0c`),
/// a new window after 51000 ms (`+0x10`), at most 51 requests (`+0x14`) per 1000 ms window (`+0x18`).
///
/// **PROVISIONAL:** the check is taken to be the one the reward rotation manager's limit of the same five-field layout
/// runs ([`SendLimit::allow`], `FUN_140636ba0`); `FUN_14062b0b0`'s own check is not traced separately.
pub fn mail_limit(clock: u32) -> SendLimit {
    SendLimit { start: clock.wrapping_sub(51_000), count: 0, reset_ms: 51_000, max: 51, window_ms: 1_000 }
}

impl Inbox {
    /// The mails, newest id first.
    pub fn mails(&self) -> &[MailEntry] {
        &self.mails
    }

    fn position(&self, id: u64) -> Result<usize, usize> {
        self.mails.binary_search_by(|m| id.cmp(&m.mail_id))
    }
}

impl Units {
    /// The inbox.
    pub fn inbox(&self) -> std::cell::Ref<'_, Inbox> {
        self.mail.borrow()
    }

    /// Sets the nearest mailbox (`world + 0x6bc8`) and its edge-to-edge distance, which the client finds each world
    /// tick (`FUN_1403e85d0` resets it, `FUN_14062a160` keeps the closest non-hostile kind-12 unit within range).
    /// **PROVISIONAL:** the host does not search for it yet (the store has no unit positions), so nothing calls this
    /// outside tests and `AtMailbox` answers false.
    pub fn set_nearest_mailbox(&self, mailbox: Option<(u32, f32)>) {
        self.mail.borrow_mut().nearest_mailbox = mailbox;
    }

    /// `FUN_14062b0b0` (`spec/protocol/0x0122-MailMarkReadRequest.md`): marks the mails `ids` names read.
    ///
    /// The rate limit is passed first; when it drops the request, `MailResult(64)` (`Mail_Busy`) fires and nothing
    /// else happens. The ids are then taken once each, in order, keeping only mails in the inbox that are not read yet
    /// (`mail + 0x4c & 2`). Each kept mail gets the read flag and fires `MailRead` with its id as `%I64u`, and then
    /// one 0x0122 carries their ids. With none kept nothing is sent.
    pub fn mark_mails_read(&self, ids: &[u64]) {
        let now = self.clock();
        if !self.mail.borrow_mut().limit.allow(now) {
            self.fire("MailResult", vec![EventArg::Int(MAIL_BUSY)]);
            return;
        }
        let mut read = Vec::new();
        {
            let mut inbox = self.mail.borrow_mut();
            for &id in ids {
                if read.contains(&id) {
                    continue;
                }
                if let Ok(at) = inbox.position(id) {
                    let mail = &mut inbox.mails[at];
                    if mail.flags & READ == 0 {
                        mail.flags |= READ;
                        read.push(id);
                    }
                }
            }
        }
        for &id in &read {
            self.fire("MailRead", vec![EventArg::Str(id.to_string())]);
        }
        if !read.is_empty() {
            self.push_request(ClientRequest::MailMarkRead(openstar_wire::MailMarkRead { mail_ids: read }));
        }
    }

    /// `FUN_14062aa70` (`spec/protocol/0x0125-MailTakeAllRequest.md`): takes the attachments and gifts of the mails
    /// `ids` names.
    ///
    /// The rate limit is passed first (`MailResult(64)`, `Mail_Busy`, when it drops the request), then the player's
    /// level must reach `GameFormula` 2361's `dataint0` (`MailResult(161)`, `Mail_LevelRequirement`, else). The ids
    /// are taken once each, keeping those in the inbox, sorted when there is more than one (`FUN_14062b4f0` with
    /// `FUN_14062aa20`, which compares the mails' deadlines at `mail + 0x70`), and one 0x0125 carries them with the
    /// nearest mailbox's unit id (0 for none).
    ///
    /// **PROVISIONAL:** the deadline (`mail + 0x70`, a `FILETIME` the client sets from `expiration_days` when the mail
    /// arrives) is stood in for by the days left as received, and the comparator (`mail2 - mail1`) is read as latest
    /// deadline first; without a player the level is taken as 0; with no mail kept nothing is sent.
    pub fn take_all_attachments(&self, ids: &[u64]) {
        let now = self.clock();
        if !self.mail.borrow_mut().limit.allow(now) {
            self.fire("MailResult", vec![EventArg::Int(MAIL_BUSY)]);
            return;
        }
        let level = self.player().and_then(|p| self.get(p).map(|u| u.level)).unwrap_or(0);
        if level < self.formulas().int(TAKE_ALL_LEVEL_FORMULA, 0, MISSING_TAKE_ALL_LEVEL) {
            self.fire("MailResult", vec![EventArg::Int(MAIL_LEVEL_REQUIREMENT)]);
            return;
        }
        let inbox = self.mail.borrow();
        let mut taken: Vec<u64> = Vec::new();
        for &id in ids {
            if !taken.contains(&id) && inbox.position(id).is_ok() {
                taken.push(id);
            }
        }
        if taken.is_empty() {
            return;
        }
        let expiry = |id: &u64| inbox.position(*id).map_or(0.0, |at| inbox.mails[at].expiry_days);
        if taken.len() > 1 {
            taken.sort_by(|a, b| expiry(b).total_cmp(&expiry(a)));
        }
        let mailbox_unit_id = inbox.nearest_mailbox.map_or(0, |(id, _)| id);
        drop(inbox);
        self.push_request(ClientRequest::MailTakeAll(openstar_wire::MailTakeAll { mail_ids: taken, mailbox_unit_id }));
    }

    /// `FUN_14062ad80` (`spec/protocol/0x011E-MailDeleteRequest.md`): asks the server to delete the mails `ids` names.
    ///
    /// The rate limit is passed first (`MailResult(64)`, `Mail_Busy`, when it drops the request, and nothing else
    /// happens). The ids are then taken once each, in order, keeping those in the inbox (`FUN_140629af0`), and one
    /// 0x011E carries them; with none kept nothing is sent. The inbox is not changed: 0x05A7 MailRemoved takes the
    /// mails out when the server answers.
    pub fn delete_mails(&self, ids: &[u64]) {
        let now = self.clock();
        if !self.mail.borrow_mut().limit.allow(now) {
            self.fire("MailResult", vec![EventArg::Int(MAIL_BUSY)]);
            return;
        }
        let inbox = self.mail.borrow();
        let mut kept: Vec<u64> = Vec::new();
        for &id in ids {
            if !kept.contains(&id) && inbox.position(id).is_ok() {
                kept.push(id);
            }
        }
        drop(inbox);
        if !kept.is_empty() {
            self.push_request(ClientRequest::MailDelete(openstar_wire::MailDelete { mail_ids: kept }));
        }
    }

    /// 0x05A3 / 0x05A7; returns whether `msg` was one of them.
    pub(crate) fn apply_mail(&self, msg: &AnyMessage) -> bool {
        let mut inbox = self.mail.borrow_mut();
        match msg {
            AnyMessage::MailList(m) => {
                for mail in &m.mails {
                    if let Err(at) = inbox.position(mail.mail_id) {
                        inbox.mails.insert(at, mail.clone());
                    }
                }
            }
            AnyMessage::MailRemoved(m) => {
                if let Ok(at) = inbox.position(m.mail_id) {
                    inbox.mails.remove(at);
                }
            }
            _ => return false,
        }
        true
    }
}

/// A `Game.MailSystem` object: a mail id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaMail(pub u64);

fn mail_of(v: &Value) -> Option<LuaMail> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaMail>().ok().map(|m| *m)
}

impl UserData for LuaMail {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_function("GetIdStr", |_, this: Value| Ok(mail_of(&this).filter(|m| m.0 != 0).map(|m| m.0.to_string())));
        for &(name, addr) in MAIL_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("MailSystem:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
    }
}

/// The `Game.MailSystem` methods (`0x140b700b0`) not built here.
const MAIL_NOT_BUILT: &[(&str, u64)] = &[
    ("GetMessageInfo", 0x1406b43c0),
    ("GetExpirationTime", 0x1406b44c0),
    ("GetSenderType", 0x1406b4550),
    ("TakeAllAttachments", 0x1406b4770),
    ("TakeAttachment", 0x1406b4ad0),
    ("MarkAsRead", 0x1406b4be0),
    ("DeleteMessage", 0x1406b4de0),
    ("ReturnToSender", 0x1406b4810),
    ("TakeMoney", 0x1406b4b60),
    ("PayCoD", 0x1406b4ba0),
    ("PrepareInfractionReport", 0x1406b4850),
];

fn inbox(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    if let Some(u) = units(lua) {
        for mail in u.inbox().mails() {
            out.push(LuaMail(mail.mail_id))?;
        }
    }
    Ok(out)
}

/// `MailSystemLib.MarkMultipleMessagesAsRead(tMailSystems)` (`FUN_1406b5a40`): the ids of the `Game.MailSystem`
/// objects in the table, in `lua_next` order, handed to [`Units::mark_mails_read`].
///
/// **PROVISIONAL:** values that are not message objects are skipped, and an argument that is not a table counts as
/// an empty list (which still passes the rate limit); how `FUN_1406b5a40` treats either is not established.
fn mark_multiple_read(lua: &Lua, list: &Value) -> mlua::Result<()> {
    let ids = listed_mails(list)?;
    if let Some(u) = units(lua) {
        u.mark_mails_read(&ids);
    }
    Ok(())
}

/// The ids of the `Game.MailSystem` objects in a table, in `lua_next` order (values that are not message objects are
/// skipped, and a value that is not a table lists none: see [`mark_multiple_read`]).
fn listed_mails(list: &Value) -> mlua::Result<Vec<u64>> {
    let mut ids = Vec::new();
    if let Value::Table(t) = list {
        for pair in t.pairs::<Value, Value>() {
            let (_, v) = pair?;
            if let Some(m) = mail_of(&v) {
                ids.push(m.0);
            }
        }
    }
    Ok(ids)
}

/// `MailSystemLib.TakeAllAttachmentsFromMultipleMessages(tMailSystems)` (`FUN_1406b56f0`): the listed mails' ids
/// handed to [`Units::take_all_attachments`]. **PROVISIONAL:** the table is read as `MarkMultipleMessagesAsRead`'s is.
fn take_all_multiple(lua: &Lua, list: &Value) -> mlua::Result<()> {
    let ids = listed_mails(list)?;
    if let Some(u) = units(lua) {
        u.take_all_attachments(&ids);
    }
    Ok(())
}

/// `MailSystemLib.DeleteMultipleMessages(arMail)` (`FUN_1406b53a0`): the ids of the `Game.MailSystem` objects in the
/// table's array part (keys 1, 2, ... until nil, `FUN_1400fa090` / `FUN_1400fcba0` / `FUN_1400fb8d0`), handed to
/// [`Units::delete_mails`].
///
/// An element that is not a message object (`FUN_140056ab0(L, -1, "Game.MailSystem")`) or holds mail id 0 aborts the
/// whole call: nothing is sent, no event fires and the rate limit is not consumed. An argument that is not a table,
/// or an empty list, never reaches `FUN_14062ad80` either.
fn delete_multiple(lua: &Lua, list: &Value) -> mlua::Result<()> {
    let Value::Table(t) = list else { return Ok(()) };
    let mut ids = Vec::new();
    for v in t.clone().sequence_values::<Value>() {
        match mail_of(&v?) {
            Some(LuaMail(id)) if id != 0 => ids.push(id),
            _ => return Ok(()),
        }
    }
    if ids.is_empty() {
        return Ok(());
    }
    if let Some(u) = units(lua) {
        u.delete_mails(&ids);
    }
    Ok(())
}

/// `MailSystemLib.GetItemFromInventoryId(nInventoryId)` (`FUN_1406b46d0`): the player's item at an inventory id
/// (`location << 8 | slot`).
///
/// Any non-nil argument is read as an integer (`FUN_140056d60`; what is not a number reads 0), no argument as
/// 0xffffffff. Unless the id is 0xffffffff, or the location is 0 and the slot is 0x1f or more, the item there in the
/// world's containers (`FUN_1403ac780(world + 0xa0, ...)`, locations 0, 1, 2, 10, 5, 8, 9) is pushed as a
/// `Game.ItemData` (`FUN_140415d60`), nil when there is none; otherwise nothing is returned.
///
/// **PROVISIONAL:** with no item `FUN_140415d60` is taken to push nil, as `Item.GetItemFromInventoryLoc` does here.
fn item_from_inventory_id(lua: &Lua, arg: Option<Value>) -> mlua::Result<MultiValue> {
    let id = match arg {
        Some(Value::Nil) | None => u32::MAX,
        Some(v) => number(lua, &v) as i64 as u32,
    };
    let (location, slot) = ((id >> 8) & 0xff, id & 0xff);
    if id == u32::MAX || (location == 0 && slot >= 0x1f) {
        return Ok(MultiValue::new());
    }
    let location = location as u16;
    let item = LOOKUP_LOCATIONS
        .contains(&location)
        .then(|| units(lua).and_then(|u| u.item_at(location, slot)))
        .flatten()
        .map(|i| LuaItem::Instance(i.guid));
    Ok(MultiValue::from_vec(vec![lua.pack(item)?]))
}

/// `unit_kind` 12, a mailbox (`Creature2.CreationTypeEnum` 12, `spec/rules/creature-presentation.md`).
const MAILBOX_KIND: u32 = 12;
/// `GameFormula.tbl` row whose `datafloat0` is the mailbox range (`+0x18`), 50 without the row.
const MAILBOX_RANGE_FORMULA: u32 = 237;
const MISSING_MAILBOX_RANGE: f32 = 50.0;

/// `MailSystemLib.AtMailbox()` (`FUN_1406b4da0` → `FUN_1406b4cf0`): whether the unit at `world + 0x6bc8` exists, is a
/// mailbox (`unit + 0x80 == 12`) and is within `GameFormula` 237's range of the player (`FUN_14062b670`).
///
/// **PROVISIONAL:** `FUN_14062b670` is read as the edge-to-edge distance `_MAIL.md` §2.2 describes (3D distance less
/// both bounding radii, at least 0) compared `<=` the range; the client measures it again here, while this uses the
/// distance stored with the nearest mailbox. Without a player unit it answers false. Nothing sets the nearest
/// mailbox yet ([`Units::set_nearest_mailbox`]), so in a session this is false.
pub fn at_mailbox(units: &Units) -> bool {
    let Some((id, distance)) = units.mail.borrow().nearest_mailbox else { return false };
    if id == 0 || units.player().is_none() || !units.get(id).is_some_and(|u| u.kind == MAILBOX_KIND) {
        return false;
    }
    distance <= units.formulas().float(MAILBOX_RANGE_FORMULA, 0, MISSING_MAILBOX_RANGE)
}

/// `GameFormula.tbl` rows `FUN_1403e0370` picks the send cost from: no attachments, and with attachments by delivery
/// speed (1, 2, any other).
const SEND_COST_NO_ATTACHMENTS: u32 = 0x35c;
const SEND_COST_ATTACHMENTS: u32 = 0x35d;
const SEND_COST_ATTACHMENTS_SPEED_1: u32 = 0x35e;
const SEND_COST_ATTACHMENTS_SPEED_2: u32 = 0x35f;
/// `dataint0` (base) and `dataint01` (per item) without the row.
const MISSING_SEND_COST: u32 = 50;
/// At most this many attachments are read from the table; also `GetAttachmentMaxCount` (`0x1406b4f40`, 10.0).
const MAX_ATTACHMENTS: usize = 10;

/// `FUN_1403e0370`: the row a mail's cost comes from.
fn send_cost_row(has_attachments: bool, speed: u32) -> u32 {
    match (has_attachments, speed) {
        (false, _) => SEND_COST_NO_ATTACHMENTS,
        (true, 1) => SEND_COST_ATTACHMENTS_SPEED_1,
        (true, 2) => SEND_COST_ATTACHMENTS_SPEED_2,
        (true, _) => SEND_COST_ATTACHMENTS,
    }
}

/// A table value as `FUN_14005ac80` (`lua_tonumber`) reads it: a number, a string Lua converts to one, else 0.
fn number(lua: &Lua, v: &Value) -> f64 {
    match v {
        Value::Integer(i) => *i as f64,
        Value::Number(n) => *n,
        Value::String(_) => lua.coerce_number(v.clone()).ok().flatten().unwrap_or(0.0),
        _ => 0.0,
    }
}

/// `MailSystemLib.GetSendCost(eDeliverySpeed, arAttachments)` (`FUN_1406b4f70`): a `Game.Money` of credits.
///
/// The attachments are inventory ids (`location << 8 | slot`), read in `lua_next` order; one is kept when its location
/// is not 0 or its slot is below 0x1f, up to 10. Each kept id names the player's item there (`FUN_1403d6540` on the
/// containers at `world + 0xa0`). The cost (`FUN_1403e0630`) is the row's `dataint0` plus its `dataint01` for each
/// item found; the row is picked by whether any id was kept (found or not) and the speed.
///
/// The client then adds, when the row's factor is not 0, the factor times each of two credit amounts on each item
/// (`item + 0x58` when `item + 0x60 == 1`, and `item + 0x70` when `item + 0x78 == 1`), truncated. **PROVISIONAL /
/// left out:** those two amounts are not modelled (`spec/protocol/_ITEM-USE-ACTION-BARS.md` puts the stack count at
/// `item + 0x78`, so which item fields they are is unproven), so those terms are 0 here. The factor would be
/// `datafloat01`: `FUN_1403e0370` copies row `+0x1c` (`datafloat01`) to the cost struct's `+0x10` and `+0x18`
/// (`datafloat0`) to `+0x14`, and `FUN_1403e0630` multiplies by `+0x10` (**PROVISIONAL** reading of that mapping).
pub fn send_cost(lua: &Lua, speed: u32, attachments: &Value) -> mlua::Result<Money> {
    let mut slots: Vec<(u16, u32)> = Vec::new();
    if let Value::Table(t) = attachments {
        for pair in t.pairs::<Value, Value>() {
            if slots.len() == MAX_ATTACHMENTS {
                break;
            }
            let (_, v) = pair?;
            let id = number(lua, &v) as i64 as u32;
            let (location, slot) = ((id >> 8) & 0xff, id & 0xff);
            if location != 0 || slot < 0x1f {
                slots.push((location as u16, slot));
            }
        }
    }
    let row = send_cost_row(!slots.is_empty(), speed);
    let Some(u) = units(lua) else { return Ok(Money::credits(i64::from(MISSING_SEND_COST))) };
    let f = u.formulas();
    let (base, per_item) = (f.int(row, 0, MISSING_SEND_COST), f.int(row, 1, MISSING_SEND_COST));
    let found = slots.iter().filter(|&&(location, slot)| u.item_at(location, slot).is_some()).count() as i64;
    Ok(Money::credits(i64::from(base) + i64::from(per_item) * found))
}

/// `MailSystemLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct MailSystemLib;

impl ApiModule for MailSystemLib {
    fn name(&self) -> &'static str {
        "MailSystemLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "MailSystemLib")?;
        t.set("is", lua.create_function(|_, v: Value| Ok(mail_of(&v).is_some()))?)?;
        t.set("GetInbox", lua.create_function(|lua, ()| inbox(lua))?)?;
        // The limits are constants in the natives.
        for (name, limit) in [
            ("GetSubjectCharacterLimit", 49),
            ("GetRealmCharacterLimit", 50),
            ("GetNameCharacterLimit", 32),
            ("GetMessageCharacterLimit", 499),
            ("GetAttachmentMaxCount", MAX_ATTACHMENTS as i64),
        ] {
            t.set(name, lua.create_function(move |_, ()| Ok(limit))?)?;
        }
        t.set("AtMailbox", lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| at_mailbox(&u))))?)?;
        t.set(
            "GetSendCost",
            lua.create_function(|lua, (speed, attachments): (f64, Value)| {
                send_cost(lua, speed as i64 as u32, &attachments)
            })?,
        )?;
        t.set("MarkMultipleMessagesAsRead", lua.create_function(|lua, list: Value| mark_multiple_read(lua, &list))?)?;
        t.set(
            "TakeAllAttachmentsFromMultipleMessages",
            lua.create_function(|lua, list: Value| take_all_multiple(lua, &list))?,
        )?;
        t.set("DeleteMultipleMessages", lua.create_function(|lua, list: Value| delete_multiple(lua, &list))?)?;
        t.set(
            "GetItemFromInventoryId",
            lua.create_function(|lua, arg: Option<Value>| item_from_inventory_id(lua, arg))?,
        )?;
        t.set(
            "IsThereUnreadMail",
            lua.create_function(|lua, ()| {
                Ok(units(lua).is_some_and(|u| u.inbox().mails().iter().any(|m| m.flags & READ == 0)))
            })?,
        )?;
        Ok(t)
    }
}
