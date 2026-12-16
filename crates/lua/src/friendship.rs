//! The friendship manager (`world + 0x6838`) and `FriendshipLib` (preloaded, `FUN_14070f700`): the character
//! friends, ignores and rivals, and the incoming character friend invites.
//!
//! The manager keeps two intrusive lists, each pushed at the head, so they read newest first:
//! - `+0x258` (`world + 0x6a90`): the entries (`0x118` bytes, linked by `FUN_1405da9f0`, next at `+0x110`), also
//!   hashed by `nId` (`+0x50`), by `friendship_uuid` (`+0x78`) and by character identity (`+0xa0`);
//! - `+0x260` (`world + 0x6a98`): the invites (`0x80` bytes, linked by `FUN_1405db4d0`, next at `+0x68`), hashed
//!   by `nId` (`+0xc8`) and by `invite_uuid` (`+0xf0`).
//!
//! `nId` is not on the wire: it is a counter at `+0x288` that both lists share, raised by one for each entry or
//! invite the client creates (first id 1).
//!
//! Messages (`spec/protocol/`):
//! - 0x03A6 FriendshipAccountPersonalStatusSnapshot (`FUN_1405e16c0`): the local player's public note (`+0x298`),
//!   display name (`+0x2a0`), presence (`+0x2f0`) and ignore-strangers flag (`+0x2a8`), which `GetPersonalStatus`
//!   reads; 0x03A5 (`0x1403f0ac5`) sets the flag from its bit 1. Both fire `FriendshipAccountPersonalStatusUpdate`.
//! - 0x03BE FriendshipSnapshot (`FUN_1405dfab0`): adds each entry whose uuid is new, sets the loaded flag
//!   (`+0x28c`, `FriendshipLib.IsLoaded`) and fires `FriendshipLoaded()`.
//! - 0x03B5 FriendshipAdded (`FUN_1405dfe00`): adds the entry unless its uuid is known, fires `FriendshipAdd(nId)`.
//! - 0x03C3 FriendshipRemoved (`FUN_1405e04b0`): fires `FriendshipRemove(nId)`, drops the entry, fires
//!   `FriendshipPostRemove()`.
//! - 0x03CB FriendshipTypeUpdated (`FUN_1405e0080`): sets the type, fires `FriendshipUpdate(nId)`.
//! - 0x03CA FriendshipOnlineStatusUpdate (`FUN_1405e01d0`): by character identity; clears the last-online time for
//!   0.0, else sets it that many days back, and marks `FriendshipUpdateOnline` pending (`+0xfc`). The event itself
//!   fires from the character-info lookup's answer (`FUN_1405e2a30`), which is not built.
//! - 0x03BA FriendshipInvitesSnapshot (`FUN_1405e05d0`): adds each invite whose uuid is new and fires
//!   `FriendshipInvitesRecieved(tNewInvites)` (client spelling) with the new invites' tables.
//! - 0x03BB FriendshipInviteRemoved (`FUN_1405e08f0`): fires `FriendshipInviteRemoved(nId)`, drops the invite.
//!
//! An entry's name, faction, class, path, level, zone and online flag come from the character-info lookup the
//! handlers start (`FUN_1403f8660`, 0x0597 / 0x0599, callback `FUN_1405e2a30`) and its realm name from the realm
//! lookup (`FUN_1403f87b0`, callback `FUN_1405e2c10`). Neither lookup is built, so [`Friend::info`] and
//! [`Friend::realm_name`] stay unset and the tables leave those keys out or show the defaults
//! `FUN_1405da9f0` writes, as the client's do until the answers arrive.
//!
//! **PROVISIONAL:** `fLastOnline` and `fDaysUntilExpired` are the day counts as received; the client keeps a
//! timestamp (`FUN_1401e82f0`) and counts from it at each call (`FUN_1401e83a0`), which is not done here.
//!
//! Not yet: 0x03C6 FriendshipCharacterLevelUpdate and 0x03C9 FriendshipNoteUpdated (no codec), 0x03C4
//! FriendshipResult's event, the account friends, account invites and suggested friends (`world + 0x6ab0`,
//! `+0x6ab8`, `+0x6aa8`: no codecs for their snapshots, so their lists are empty), and the request natives.

use mlua::{Lua, Table, Value};
use openstar_wire::{AnyMessage, CharacterFriendEntry, CharacterFriendInvite, FriendshipGetLocationsRequest, ItemCharacterIdentity};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// `CharacterFriendshipType_Friend`.
pub const TYPE_FRIEND: u32 = 0;
/// `CharacterFriendshipType_Ignore`.
pub const TYPE_IGNORE: u32 = 1;
/// `CharacterFriendshipType_Rival`.
pub const TYPE_RIVAL: u32 = 3;
/// Friend and rival at once (`FUN_1405dab80` sets both `bFriend` and `bRival`).
pub const TYPE_FRIEND_RIVAL: u32 = 4;

/// What the character-info lookup (`FUN_1405e2a30`) copies onto an entry.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendInfo {
    /// `+0xe0`.
    pub class_id: u32,
    /// `+0xe4`.
    pub path_id: u32,
    /// `+0xe8`.
    pub level: u32,
    /// `+0xec`, as the name `FUN_1405da960` gives it (`strWorldZone`, left out when `None`).
    pub world_zone: Option<String>,
    /// `+0xf0`.
    pub faction_id: u32,
    /// `+0xf8`: the character is offline (`fLastOnline` is then counted from the last-online time).
    pub offline: bool,
}

/// One character social entry (`FUN_1405da9f0`).
#[derive(Debug, Clone, PartialEq)]
pub struct Friend {
    /// `+0x08`: the client's id (`nId`).
    pub id: u32,
    /// `+0x00`: `friendship_uuid`.
    pub uuid: u64,
    /// `+0xb8`.
    pub character: ItemCharacterIdentity,
    /// `+0xd0`: `CharacterFriendshipType`.
    pub kind: u32,
    /// `+0xd8`.
    pub note: String,
    /// `+0x0c`: the character's name, from the character-info lookup.
    pub name: String,
    /// `+0x4e`: the realm's name, from the realm lookup.
    pub realm_name: String,
    /// `+0xf4` and the fields it guards, from the character-info lookup.
    pub info: Option<FriendInfo>,
    /// `+0xc8`: days since the character was last online, `None` when unset.
    pub last_online_days: Option<f32>,
    /// `+0xfc`: `FriendshipUpdateOnline` waits for the next character-info answer.
    pub online_pending: bool,
}

impl Friend {
    fn new(id: u32, e: &CharacterFriendEntry) -> Friend {
        Friend {
            id,
            uuid: e.friendship_uuid,
            character: e.character.clone(),
            kind: u32::from(e.friendship_type),
            note: e.note.to_string_lossy(),
            name: String::new(),
            realm_name: String::new(),
            info: None,
            last_online_days: None,
            online_pending: false,
        }
    }

    /// `FUN_1405dab80`'s table. Every entry the handlers add is marked resolved (`+0x100 = 1`) at once, so the
    /// whole table is written.
    pub fn fields(&self) -> Vec<(&'static str, EventArg)> {
        // FUN_1405da9f0's defaults until the character-info lookup answers.
        let info = self.info.clone().unwrap_or(FriendInfo { class_id: 0x17, path_id: 4, ..FriendInfo::default() });
        let known = self.info.is_some();
        let mut t = vec![("nId", EventArg::Int(self.id.into()))];
        t.push(("bTemporary", EventArg::Bool(self.uuid < 0x1_0000_0000_0000)));
        if matches!(self.kind, TYPE_FRIEND | TYPE_RIVAL | TYPE_FRIEND_RIVAL) && known {
            t.push(("nClassId", EventArg::Int(info.class_id.into())));
            t.push(("nPathId", EventArg::Int(info.path_id.into())));
        }
        if matches!(self.kind, TYPE_FRIEND | TYPE_FRIEND_RIVAL) {
            let last_online = if !info.offline {
                0.0
            } else {
                match self.last_online_days {
                    None => 0.0,
                    Some(d) if d > 0.0 => d,
                    Some(_) => 1e-6,
                }
            };
            t.push(("fLastOnline", EventArg::Float(f64::from(last_online))));
            if let Some(zone) = &info.world_zone {
                t.push(("strWorldZone", EventArg::Str(zone.clone())));
            }
            t.push(("nLevel", EventArg::Int(info.level.into())));
        }
        if !self.name.is_empty() {
            t.push(("strCharacterName", EventArg::Str(self.name.clone())));
        }
        if !self.realm_name.is_empty() {
            t.push(("strRealmName", EventArg::Str(self.realm_name.clone())));
        }
        t.push(("strNote", EventArg::Str(self.note.clone())));
        t.push(("nFactionId", EventArg::Int(info.faction_id.into())));
        match self.kind {
            TYPE_FRIEND => t.push(("bFriend", EventArg::Bool(true))),
            TYPE_IGNORE => t.push(("bIgnore", EventArg::Bool(true))),
            TYPE_RIVAL => t.push(("bRival", EventArg::Bool(true))),
            TYPE_FRIEND_RIVAL => {
                t.push(("bFriend", EventArg::Bool(true)));
                t.push(("bRival", EventArg::Bool(true)));
            }
            _ => {}
        }
        t
    }
}

/// One incoming character friend invite (`FUN_1405db4d0`).
#[derive(Debug, Clone, PartialEq)]
pub struct FriendInvite {
    /// `+0x00`: the client's id (`nId`).
    pub id: u32,
    /// `+0x10`: `invite_uuid`.
    pub uuid: u64,
    /// `+0x28`: 0 while unseen.
    pub seen_state: u32,
    /// `+0x08`: days until the invite expires, `None` when the wire gave 0.
    pub days_until_expired: Option<f32>,
    /// `+0x58`.
    pub note: String,
    /// `+0x50`.
    pub name: String,
    /// `+0x40`.
    pub class_id: u32,
    /// `+0x44`.
    pub path_id: u32,
    /// `+0x48`.
    pub level: u32,
}

impl FriendInvite {
    fn new(id: u32, i: &CharacterFriendInvite) -> FriendInvite {
        FriendInvite {
            id,
            uuid: i.invite_uuid,
            seen_state: u32::from(i.seen_state),
            days_until_expired: (i.days_until_expired != 0.0).then_some(i.days_until_expired),
            note: i.note.to_string_lossy(),
            name: i.character_name.to_string_lossy(),
            class_id: u32::from(i.class_id),
            path_id: u32::from(i.path_id),
            level: u32::from(i.level),
        }
    }

    /// `FUN_1405db6b0`'s table.
    pub fn fields(&self) -> Vec<(&'static str, EventArg)> {
        let days = match self.days_until_expired {
            None => 0.0,
            Some(d) if d > 1e-6 => d,
            Some(_) => 1e-6,
        };
        vec![
            ("nId", EventArg::Int(self.id.into())),
            ("strCharacterName", EventArg::Str(self.name.clone())),
            ("nClassId", EventArg::Int(self.class_id.into())),
            ("nPathId", EventArg::Int(self.path_id.into())),
            ("nLevel", EventArg::Int(self.level.into())),
            ("bIsNew", EventArg::Bool(self.seen_state == 0)),
            ("strNote", EventArg::Str(self.note.clone())),
            ("fDaysUntilExpired", EventArg::Float(f64::from(days))),
        ]
    }
}

/// The friendship manager's character lists.
#[derive(Debug, Clone, Default)]
pub struct Friendships {
    /// `+0x258`, newest first.
    pub friends: Vec<Friend>,
    /// `+0x260`, newest first.
    pub invites: Vec<FriendInvite>,
    /// `+0x288`: the last id given out.
    pub last_id: u32,
    /// `+0x28c`: 0x03BE has arrived.
    pub loaded: bool,
    /// The local player's account status (`GetPersonalStatus`).
    pub personal: PersonalStatus,
}

/// The local player's account-friendship status (`+0x290..+0x2f0`), from 0x03A6 and 0x03A5.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PersonalStatus {
    /// `+0x298`: unset (nil) until 0x03A6.
    pub public_note: Option<String>,
    /// `+0x2a0`.
    pub display_name: Option<String>,
    /// `+0x2f0` (0x03A6 also copies it to `+0x290`).
    pub presence: u32,
    /// `+0x2a8`.
    pub ignore_stranger_invites: bool,
}

impl Friendships {
    fn next_id(&mut self) -> u32 {
        self.last_id += 1;
        self.last_id
    }

    /// Adds `e` at the head unless its uuid is known; returns the new entry's id.
    fn add(&mut self, e: &CharacterFriendEntry) -> Option<u32> {
        if self.friends.iter().any(|f| f.uuid == e.friendship_uuid) {
            return None;
        }
        let id = self.next_id();
        self.friends.insert(0, Friend::new(id, e));
        Some(id)
    }

    pub fn friend(&self, id: u32) -> Option<&Friend> {
        self.friends.iter().find(|f| f.id == id)
    }

    pub fn invite(&self, id: u32) -> Option<&FriendInvite> {
        self.invites.iter().find(|i| i.id == id)
    }
}

/// The friendship manager, kept in [`Units`].
pub type FriendshipCell = std::cell::RefCell<Friendships>;

impl Units {
    /// Applies `msg` if it is one of the character friendship messages above; returns whether it was.
    pub(crate) fn apply_friendship(&self, msg: &AnyMessage) -> bool {
        let mut f = self.friendships.borrow_mut();
        match msg {
            AnyMessage::FriendshipSnapshot(m) => {
                for e in &m.entries {
                    f.add(e);
                }
                f.loaded = true;
                self.fire("FriendshipLoaded", vec![]);
            }
            AnyMessage::FriendshipAdded(m) => {
                if let Some(id) = f.add(&m.entry) {
                    self.fire("FriendshipAdd", vec![EventArg::Int(id.into())]);
                }
            }
            AnyMessage::FriendshipRemoved(m) => {
                if let Some(pos) = f.friends.iter().position(|e| e.uuid == m.friendship_uuid) {
                    let e = f.friends.remove(pos);
                    self.fire("FriendshipRemove", vec![EventArg::Int(e.id.into())]);
                    self.fire("FriendshipPostRemove", vec![]);
                }
            }
            AnyMessage::FriendshipTypeUpdated(m) => {
                if let Some(e) = f.friends.iter_mut().find(|e| e.uuid == m.friendship_uuid) {
                    e.kind = u32::from(m.friendship_type);
                    self.fire("FriendshipUpdate", vec![EventArg::Int(e.id.into())]);
                }
            }
            AnyMessage::FriendshipOnlineStatusUpdate(m) => {
                if let Some(e) = f.friends.iter_mut().find(|e| e.character == m.character) {
                    e.online_pending = true;
                    e.last_online_days = (m.last_online_days != 0.0).then_some(m.last_online_days);
                }
            }
            AnyMessage::FriendshipInvitesSnapshot(m) => {
                let mut added = Vec::new();
                for i in &m.invites {
                    if f.invites.iter().any(|x| x.uuid == i.invite_uuid) {
                        continue;
                    }
                    let id = f.next_id();
                    let invite = FriendInvite::new(id, i);
                    added.push(EventArg::Table(invite.fields()));
                    f.invites.insert(0, invite);
                }
                self.fire("FriendshipInvitesRecieved", vec![EventArg::List(added)]);
            }
            AnyMessage::FriendshipInviteRemoved(m) => {
                if let Some(pos) = f.invites.iter().position(|i| i.uuid == m.invite_uuid) {
                    let i = f.invites.remove(pos);
                    self.fire("FriendshipInviteRemoved", vec![EventArg::Int(i.id.into())]);
                }
            }
            // FUN_1405e16c0.
            AnyMessage::FriendshipAccountPersonalStatusSnapshot(m) => {
                f.personal = PersonalStatus {
                    public_note: Some(m.public_note.to_string_lossy()),
                    display_name: Some(m.display_name.to_string_lossy()),
                    presence: u32::from(m.presence_state),
                    ignore_stranger_invites: m.ignore_stranger_invites,
                };
                self.fire("FriendshipAccountPersonalStatusUpdate", vec![]);
            }
            // 0x1403f0ac5: only bit 1 is kept.
            AnyMessage::FriendshipAccountPersonalFlagsUpdate(m) => {
                f.personal.ignore_stranger_invites = m.flags & 2 != 0;
                self.fire("FriendshipAccountPersonalStatusUpdate", vec![]);
            }
            other => {
                drop(f);
                return self.apply_guild(other);
            }
        }
        true
    }
}

/// `FUN_140056d60(L, 1)`: the first argument as an integer, 0 for anything else.
fn id_arg(v: &Value) -> u32 {
    match v {
        Value::Integer(i) => *i as u32,
        Value::Number(n) => *n as i64 as u32,
        _ => 0,
    }
}

fn sequence(lua: &Lua, rows: Vec<Vec<(&'static str, EventArg)>>) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    for r in rows {
        out.push(EventArg::Table(r).into_value(lua)?)?;
    }
    Ok(out)
}

/// `FriendshipLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct FriendshipLib;

impl ApiModule for FriendshipLib {
    fn name(&self) -> &'static str {
        "FriendshipLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "FriendshipLib")?;
        // FUN_14070ddc0: the entries, newest first.
        t.set(
            "GetList",
            lua.create_function(|lua, ()| {
                let rows = units(lua)
                    .map(|u| u.friendships.borrow().friends.iter().map(Friend::fields).collect())
                    .unwrap_or_default();
                sequence(lua, rows)
            })?,
        )?;
        // FUN_14070dcc0: the entry with that nId (FUN_1405e2300), nothing when there is none.
        t.set(
            "GetById",
            lua.create_function(|lua, v: Value| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let row = u.friendships.borrow().friend(id_arg(&v)).map(Friend::fields);
                row.map_or(Ok(Value::Nil), |r| EventArg::Table(r).into_value(lua))
            })?,
        )?;
        // FUN_14070d6e0: the invites, newest first.
        t.set(
            "GetInviteList",
            lua.create_function(|lua, ()| {
                let rows = units(lua)
                    .map(|u| u.friendships.borrow().invites.iter().map(FriendInvite::fields).collect())
                    .unwrap_or_default();
                sequence(lua, rows)
            })?,
        )?;
        // FUN_14070d8d0: the invite with that nId (FUN_1405e2380), nothing when there is none.
        t.set(
            "GetInviteById",
            lua.create_function(|lua, v: Value| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let row = u.friendships.borrow().invite(id_arg(&v)).map(FriendInvite::fields);
                row.map_or(Ok(Value::Nil), |r| EventArg::Table(r).into_value(lua))
            })?,
        )?;
        // 0x14070dfb0: world + 0x6ac4.
        t.set(
            "IsLoaded",
            lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.friendships.borrow().loaded)))?,
        )?;
        // FUN_14070e070: the table's distinct integer values; with 1 to 255 of them, FUN_1405de9c0 sends 0x03BF with
        // the character identity of each that names a character friend. An id that names none is looked up among
        // the account friends (`FUN_1405e2000`), which are not tracked, so the account list is empty.
        t.set(
            "GetLocations",
            lua.create_function(|lua, ids: Value| {
                let mut wanted: Vec<u32> = Vec::new();
                if let Value::Table(t) = ids {
                    for pair in t.pairs::<Value, Value>() {
                        let (_, v) = pair?;
                        let id = match v {
                            Value::Integer(i) => i as u32,
                            Value::Number(n) => n as i64 as u32,
                            _ => continue,
                        };
                        if !wanted.contains(&id) {
                            wanted.push(id);
                        }
                    }
                }
                let Some(u) = units(lua).filter(|_| (1..=255).contains(&wanted.len())) else { return Ok(()) };
                let characters = {
                    let f = u.friendships.borrow();
                    wanted.iter().filter_map(|&id| f.friend(id).map(|e| e.character.clone())).collect()
                };
                let request = FriendshipGetLocationsRequest { characters, account_friend_uuids: Vec::new() };
                u.push_request(ClientRequest::FriendshipGetLocations(request));
                Ok(())
            })?,
        )?;
        // FUN_14070e2a0 -> FUN_1405e2d90: `{ nPresenceState, strDisplayName, strPublicNote, bIgnoreStrangerInvites,
        // strAwayMsg, strBusyMsg }`; an unset string (a null pointer) leaves its key out. Nothing traced writes the
        // away and busy messages (`+0x2b8`, `+0x2d8`), so they are left out.
        t.set(
            "GetPersonalStatus",
            lua.create_function(|lua, ()| {
                let p = units(lua).map(|u| u.friendships.borrow().personal.clone()).unwrap_or_default();
                let r = lua.create_table()?;
                r.set("nPresenceState", p.presence)?;
                r.set("strDisplayName", p.display_name)?;
                r.set("strPublicNote", p.public_note)?;
                r.set("bIgnoreStrangerInvites", p.ignore_stranger_invites)?;
                Ok(r)
            })?,
        )?;
        // 0x14070dfe0: bit 1 of the character flags (world + 0x6328).
        t.set(
            "IsLocked",
            lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.character_flags() & 0x02 != 0)))?,
        )?;
        // FUN_14070f180 (world + 0x6aa8), FUN_14070e880 (+0x6ab0) and FUN_14070e690 (+0x6ab8) walk the suggested
        // friends, account friends and account invites. Nothing fills those lists yet, so they are empty.
        for name in ["GetSuggestedList", "GetAccountList", "GetAccountInviteList"] {
            t.set(name, lua.create_function(|lua, ()| lua.create_table())?)?;
        }
        Ok(t)
    }
}
