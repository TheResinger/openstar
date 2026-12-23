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
//! The account friends and account invites (`spec/protocol/`):
//! - `+0x278` (`world + 0x6ab0`): the account friends (`0x88` bytes, `FUN_1405dc130`, next at `+0x80`), newest
//!   first, hashed by `nId` (`+0x168`), by `account_key` (`+0x190`) and by `friend_uuid` (`+0x1b8`);
//! - `+0x280` (`world + 0x6ab8`): the account invites (`0x48` bytes, `FUN_1405dd0c0`, next at `+0x40`), newest
//!   first, hashed by `nId` (`+0x208`) and by `invite_uuid` (`+0x230`).
//!
//! Both take their `nId` from the same counter as the character lists.
//! - 0x03A3 FriendshipAccountFriendsSnapshot (`FUN_1405e0bd0`): adds each friend whose `account_key` is new. A
//!   friend whose last-online count is not 0 is offline: `FUN_1405dcee0` drops its characters, sets its presence
//!   to 3 and fires `FriendshipAccountDataUpdate(nId)` from inside the constructor. Then its characters are added
//!   (`FUN_1405dcbe0`: one already listed by identity only takes the new level and zone). The handler fires
//!   `FriendshipAccountFriendsRecieved(tNewFriends)` with the new friends' tables; it does nothing for an empty
//!   list (the array pointer it tests is null). **PROVISIONAL:** that an empty list has a null array.
//! - 0x03B0 FriendshipAccountRemoved (`FUN_1405e0f80`): fires `FriendshipAccountFriendRemoved(nId)` and drops the
//!   friend with that `friend_uuid`.
//! - 0x039F FriendshipAccountInvitesSnapshot (`FUN_1405e1c10`): adds each invite whose `invite_uuid` is new and
//!   fires `FriendshipAccountInvitesRecieved(tNewInvites)`, also for an empty list.
//! - 0x03A0 FriendshipAccountInviteRemoved (`FUN_1405e1f20`): fires `FriendshipAccountInviteRemoved(nId)` and drops
//!   the invite.
//!
//! An account friend's character asks the realm lookup for its realm name (`FUN_1403f87b0`, callback
//! `FUN_1405e2c10`), which is not built: `strRealm` is text 108 ([`UNKNOWN_REALM_TEXT`]) until it answers.
//!
//! The request natives: `AddByName` sends 0x03B4, `Remove` 0x03C1 and `RespondToInvite` 0x03BC; a missing entry
//! or a note `IsTextValid` rejects fires `FriendshipResult(strName, eResult)` instead. **PROVISIONAL:** the client
//! passes a null name there (`"Si"` with 0), queued as nil.
//!
//! `SetPublicNote(strNote)` (`FUN_14070eee0` → `FUN_1405df1b0`, `spec/protocol/0x03AC-FriendshipSetPublicNote.md`)
//! runs the account throttle (`FUN_1405df7c0`: at least 800 ms on the client clock since the last account request
//! it let through, manager `+0x00`, else `FriendshipResult(nil, ThrottledRequest)`), then checks the note as
//! `CodeEnumUserText` 20 (`FUN_1403e1170`, else `InvalidPublicNote`) and the word filter (else `ContainsProfanity`),
//! and sends 0x03AC unless the presence copy (`+0x290`) is 4. **PROVISIONAL:** the word filter (`DAT_140c65890`) is
//! not loaded, so no note fails it; the throttle's last time starts unset, so the first account request passes,
//! and its `+0x308` guard is taken to be null; the spec records the refusal as code 33 named `InvalidPublicNote`,
//! but the client's enum has `FriendshipResult_InvalidPublicNote` = 32 (33 is `InvalidPublicDisplayName`): the
//! enum's 32 is used here until the code is re-read.
//!
//! `AccountInviteRespond(nId, bAccept)` (`FUN_14070ec40` → `FUN_1405df0e0`) and `AccountRemove(nId)`
//! (`FUN_14070ecb0` → `FUN_1405def50`) run the same throttle, then send 0x03A1 with the account invite's uuid and
//! the answer (false only for nil and false) or 0x03AF with the account friend's uuid. **PROVISIONAL:** an unknown
//! `nId` sends nothing and fires nothing (no event was seen in the decompile). `FUN_14070ec40` reads the answer
//! as false only for none/nil (Lua type 0) and a false boolean (type 1, value 0): a number 0 accepts.
//!
//! `InviteMarkSeen(nId)` (`FUN_14070d9d0` → `FUN_1405de890`) marks an unseen character invite seen (`+0x28`, so its
//! `bIsNew` reads false at once) and links it onto the pending list (`+0x268`); an already-seen invite is not queued
//! again. If the batch timer (`+0x18`) is idle it starts for 30 s, whether or not anything was queued. When it runs
//! out, `FUN_1405df820` takes every pending invite off the list and sends 0x03BD with their uuids when there are 1
//! to 254 of them. **PROVISIONAL:** the timer runs out on the first [`Units::set_clock`] past the 30 s; the uuids go
//! out in marking order; and the pending list keeps the uuid it was marked with, so an invite 0x03BB drops before
//! the batch goes is still sent.
//!
//! `SetPersonalPresenceState(nState[, strAutoResponse])` (`FUN_14070e4a0`) clamps the state to 4 and calls
//! `FUN_1405df560`: an empty away message (`+0x2b0`) takes text 0x86e3e and an empty busy message (`+0x2d0`) text
//! 0x86e40, and if either did, 0x03B7 goes out with both (the client defers it to world entry otherwise, `+0x340`;
//! the addons only run in world). Then, unless the state is the current one (`+0x2f0`) or the current one is 4, it
//! stores the state, fires `FriendshipAccountPersonalStatusUpdate()`, and `FUN_1405df720` sends 0x03A7 while the
//! state differs from the one 0x03A6 gave (`+0x290`) and that one is not 4, through the account throttle, trying
//! again 800 ms after a refusal. It returns the state, or the current one when nothing changed. If that is the
//! state asked for and the text is not empty, presence 1 makes it the away message and presence 2 the busy message
//! (`FUN_1405de2e0`): a text `IsTextValid` rejects as type 7 fires `FriendshipResult(nil, InvalidAutoResponse)`
//! (37) and changes nothing, else the defaults are applied again and 0x03B7 goes out. Going away or busy posts text
//! 0x86e37 / 0x86e39 on the system channel (2, `FUN_140003890`, no sender). **PROVISIONAL:** presence 0's auto-away
//! timer (`FUN_1405df430`, `+0x348`) is not built; a throttle refusal
//! of 0x03A7 also fires `FriendshipResult(nil, ThrottledRequest)` (it is `FUN_1405df7c0`'s) and the retry runs on
//! the first clock step past 800 ms; nothing seen in `FUN_1405df720` updates `+0x290` after a send, so it is left
//! as 0x03A6 gave it; `GetPersonalStatus` reads its away and busy keys at `+0x2b8` / `+0x2d8`, taken to be the
//! same strings.
//!
//! The other setters (each native's comment names its client function and checks):
//! - by character entry: `SetNote` (0x03C7), and `SetType`, `AddByUnit`, `AddByGroupIndex`, `AddBySuggested`, which
//!   all end in `FUN_1405de590` (note as text type 12, then 0x03B3); `VisitResidence` (0x0531) and
//!   `NeighborInvite` (0x0512) with the entry's identity. A missing entry, unit or member fires
//!   `FriendshipResult(nil, 0)`.
//! - `SetLock` (0x00B8) and `SetPersonalIgnoreStrangersState` (0x039E, throttled, only on a change).
//! - by account: `AccountAddByEmail` (0x0397) and `AccountAddByUpgrade` (0x0398) through the throttle, with the note
//!   as text type 22; `SetPublicDisplayName` (0x039B) through the throttle, as type 18; `AccountInviteMarkSeen`
//!   (0x03A2) once per invite; `SetFriendPrivateData` (0x039D, data type 2), as type 19.
//! - `SetAutoResponseMessages`, `SetAwayFromKeyboardMessage` and `SetDoNotDisturbMessage` through `FUN_1405de2e0`.
//!
//! **PROVISIONAL:** the word filter the account natives also run (`DAT_140c65890`, `ContainsProfanity` /
//! `NameUnavailable`) is not loaded, so nothing fails it.
//!
//! `PrepareInfractionReportInvite` (`FUN_14070f5d0`) builds a report from an invite (`incident_report`).
//!
//! Not yet: 0x03C6 FriendshipCharacterLevelUpdate and 0x03C9 FriendshipNoteUpdated (no codec), 0x03C4
//! FriendshipResult's event, the account friends' other updates (0x0399, 0x039A, 0x039C, 0x03A4, 0x03AA, 0x03AD,
//! 0x03AE, 0x03B1, 0x03B2), and the suggested friends (`world + 0x6aa8`: no message that fills it is specced,
//! so `GetSuggestedList` is empty and `GetSuggestedById` finds nothing).

use mlua::{Lua, LuaString, Table, Value};
use openstar_wire::{
    AccountFriendCharacter, AccountFriendEntry, AccountFriendInvite, AnyMessage, CharacterFriendEntry,
    CharacterFriendInvite, CharacterIdentity, FriendshipAccountAddByEmail, FriendshipAccountAddByUpgrade,
    FriendshipAccountInviteMarkSeen, FriendshipAccountInviteRespond, FriendshipAccountRemove,
    FriendshipAccountSetPrivateData, FriendshipAddByIdentity, FriendshipAddByName, FriendshipGetLocationsRequest,
    FriendshipInviteRespond, FriendshipInvitesMarkSeen, FriendshipRemoveByIdentity, FriendshipSetAccountPresenceState,
    FriendshipSetAutoResponseMessages, FriendshipSetIgnoreStrangerInvites, FriendshipSetLock,
    FriendshipSetNoteByIdentity, FriendshipSetPublicDisplayName, FriendshipSetPublicNote, InviteHousingNeighbor,
    ItemCharacterIdentity, VisitHousingResidence,
};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, LuaUnit, Units};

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

/// `LocalizedText` 108 (`0x6c`): an account friend's character's `strRealm` before the realm lookup answers
/// (`FUN_1405dbd60`).
pub const UNKNOWN_REALM_TEXT: u32 = 0x6c;

/// `FUN_1405da960`: the name of `WorldZone.tbl` row `zone`, or of the nearest parent that has one; `None` when
/// none does.
fn zone_name(units: &Units, zone: u32) -> Option<String> {
    let mut row = units.world_zones.get(&zone);
    let mut steps = 0;
    while let Some(r) = row {
        if !r.name.is_empty() {
            return Some(r.name.clone());
        }
        // Guard against a cycle in the table; the client has none to meet.
        steps += 1;
        if steps > 64 {
            break;
        }
        row = units.world_zones.get(&r.parent);
    }
    None
}

/// One of an account friend's online characters (`0x40` bytes, `FUN_1405dbc40`).
#[derive(Debug, Clone, PartialEq)]
pub struct AccountCharacter {
    /// `+0x00` (copied to `+0x30`).
    pub name: String,
    /// `+0x08`.
    pub identity: ItemCharacterIdentity,
    /// `+0x18`.
    pub class_id: u32,
    /// `+0x1c`.
    pub race_id: u32,
    /// `+0x20`.
    pub path_id: u32,
    /// `+0x24`.
    pub level: u32,
    /// `+0x28`: `WorldZone.tbl` id.
    pub world_zone_id: u32,
    /// `+0x2c`.
    pub faction_id: u32,
    /// `+0x38`: from the realm lookup, which is not built.
    pub realm_name: Option<String>,
}

impl AccountCharacter {
    fn new(c: &AccountFriendCharacter) -> AccountCharacter {
        AccountCharacter {
            name: c.character_name.to_string_lossy(),
            identity: c.identity.clone(),
            class_id: c.class_id.into(),
            race_id: c.race_id.into(),
            path_id: c.path_id,
            level: c.level,
            world_zone_id: c.world_zone_id.into(),
            faction_id: c.faction_id.into(),
            realm_name: None,
        }
    }

    /// `FUN_1405dbd60`'s table.
    fn fields(&self, units: &Units) -> Vec<(&'static str, EventArg)> {
        let realm = self.realm_name.clone().unwrap_or_else(|| {
            units.ui_texts.get(&UNKNOWN_REALM_TEXT).cloned().unwrap_or_default()
        });
        vec![
            ("strCharacterName", EventArg::Str(self.name.clone())),
            ("nClassId", EventArg::Int(self.class_id.into())),
            ("nRaceId", EventArg::Int(self.race_id.into())),
            ("nPathId", EventArg::Int(self.path_id.into())),
            ("nLevel", EventArg::Int(self.level.into())),
            ("nFactionId", EventArg::Int(self.faction_id.into())),
            // DAT_1409f390c, an empty string, for a zone with no name.
            ("strWorldZone", EventArg::Str(zone_name(units, self.world_zone_id).unwrap_or_default())),
            ("strRealm", EventArg::Str(realm)),
        ]
    }
}

/// `FriendshipLib.AccountPresenceState` the client gives an offline account friend (`FUN_1405dcee0`).
pub const PRESENCE_OFFLINE: u32 = 3;

/// One account friend (`0x88` bytes, `FUN_1405dc130`).
#[derive(Debug, Clone, PartialEq)]
pub struct AccountFriend {
    /// `+0x00`: the client's id (`nId`).
    pub id: u32,
    /// `+0x10`: `account_key`.
    pub account_key: u32,
    /// `+0x18`: `friend_uuid`.
    pub uuid: u64,
    /// `+0x50`.
    pub public_note: String,
    /// `+0x58`.
    pub private_note: String,
    /// `+0x60`: the account's display name.
    pub display_name: String,
    /// `+0x40`: `FriendshipLib.AccountPresenceState`.
    pub presence: u32,
    /// `+0x08`: days since last online, `None` when the wire gave 0.
    pub last_online_days: Option<f32>,
    /// `+0x68` / `+0x70`: the online characters, in arrival order.
    pub characters: Vec<AccountCharacter>,
}

impl AccountFriend {
    /// `FUN_1405dcbe0`: adds the characters not listed yet; a listed one takes the new level and zone.
    fn add_characters(&mut self, list: &[AccountFriendCharacter]) {
        for c in list {
            if let Some(known) = self.characters.iter_mut().find(|k| k.identity == c.identity) {
                known.level = c.level;
                known.world_zone_id = c.world_zone_id.into();
            } else {
                self.characters.push(AccountCharacter::new(c));
            }
        }
    }

    /// `FUN_1405dc440`'s table.
    pub fn fields(&self, units: &Units) -> Vec<(&'static str, EventArg)> {
        let mut t = vec![
            ("nId", EventArg::Int(self.id.into())),
            ("strPublicNote", EventArg::Str(self.public_note.clone())),
            ("strPrivateNote", EventArg::Str(self.private_note.clone())),
            ("strCharacterName", EventArg::Str(self.display_name.clone())),
            ("nPresenceState", EventArg::Int(self.presence.into())),
        ];
        if self.characters.is_empty() {
            let days = match self.last_online_days {
                None => 0.0,
                Some(d) if d > 0.0 => d,
                Some(_) => 1e-6,
            };
            t.push(("fLastOnline", EventArg::Float(f64::from(days))));
        } else {
            // FUN_1405dc7f0.
            t.push(("fLastOnline", EventArg::Float(0.0)));
            let chars = self.characters.iter().map(|c| EventArg::Table(c.fields(units))).collect();
            t.push(("arCharacters", EventArg::List(chars)));
        }
        t
    }
}

/// One incoming account friend invite (`0x48` bytes, `FUN_1405dd0c0`).
#[derive(Debug, Clone, PartialEq)]
pub struct AccountInvite {
    /// `+0x00`: the client's id (`nId`).
    pub id: u32,
    /// `+0x08`.
    pub uuid: u64,
    /// `+0x10`: the invite type, given as an integer under `strInviteType`.
    pub kind: u32,
    /// `+0x18`.
    pub display_name: String,
    /// `+0x20`.
    pub note: String,
    /// `+0x28`: days until the invite expires, `None` when the wire gave 0.
    pub days_until_expired: Option<f32>,
    /// `+0x30`: bit 0 set once seen.
    pub flags: u32,
}

impl AccountInvite {
    fn new(id: u32, i: &AccountFriendInvite) -> AccountInvite {
        AccountInvite {
            id,
            uuid: i.invite_uuid,
            kind: i.invite_type.into(),
            display_name: i.display_name.to_string_lossy(),
            note: i.note.to_string_lossy(),
            days_until_expired: (i.days_until_expired != 0.0).then_some(i.days_until_expired),
            flags: i.flags,
        }
    }

    /// `FUN_1405dd250`'s table.
    pub fn fields(&self) -> Vec<(&'static str, EventArg)> {
        let days = match self.days_until_expired {
            None => 0.0,
            Some(d) if d > 1e-6 => d,
            Some(_) => 1e-6,
        };
        vec![
            ("nId", EventArg::Int(self.id.into())),
            ("strInviteType", EventArg::Int(self.kind.into())),
            ("strNote", EventArg::Str(self.note.clone())),
            ("strDisplayName", EventArg::Str(self.display_name.clone())),
            ("bIsNew", EventArg::Bool(self.flags & 1 == 0)),
            ("fDaysUntilExpired", EventArg::Float(f64::from(days))),
        ]
    }
}

/// The friendship manager's character and account lists.
#[derive(Debug, Clone, Default)]
pub struct Friendships {
    /// `+0x258`, newest first.
    pub friends: Vec<Friend>,
    /// `+0x260`, newest first.
    pub invites: Vec<FriendInvite>,
    /// `+0x278`, newest first.
    pub accounts: Vec<AccountFriend>,
    /// `+0x280`, newest first.
    pub account_invites: Vec<AccountInvite>,
    /// `+0x288`: the last id given out.
    pub last_id: u32,
    /// `+0x28c`: 0x03BE has arrived.
    pub loaded: bool,
    /// The local player's account status (`GetPersonalStatus`).
    pub personal: PersonalStatus,
    /// `+0x00`: the client clock at the last account request the throttle (`FUN_1405df7c0`) let through.
    pub last_account_request: Option<u32>,
    /// `+0x268`: the uuids of the invites `InviteMarkSeen` marked since the last 0x03BD, in marking order.
    pub invites_seen: Vec<u64>,
    /// `+0x18`: the client clock at which the 0x03BD batch goes out (`FUN_1405df820`), `None` while idle.
    pub invites_seen_due: Option<u32>,
    /// When `FUN_1405df720` tries 0x03A7 again after the throttle refused it, `None` when it is not waiting.
    pub presence_retry_due: Option<u32>,
}

/// The local player's account-friendship status (`+0x290..+0x2f0`), from 0x03A6 and 0x03A5.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PersonalStatus {
    /// `+0x298`: unset (nil) until 0x03A6.
    pub public_note: Option<String>,
    /// `+0x2a0`.
    pub display_name: Option<String>,
    /// `+0x2f0`: the presence `SetPersonalPresenceState` sets and `GetPersonalStatus` reads.
    pub presence: u32,
    /// `+0x290`: the presence as 0x03A6 last gave it. 0x03A7 goes out only while [`Self::presence`] differs, and
    /// neither 0x03A7 nor 0x03AC goes out while this is 4.
    pub server_presence: u32,
    /// `+0x2a8`.
    pub ignore_stranger_invites: bool,
    /// `+0x2b0`: the away (AFK) auto-response, empty until set.
    pub away_message: String,
    /// `+0x2d0`: the do-not-disturb (busy) auto-response, empty until set.
    pub busy_message: String,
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

    /// `FUN_1405e2000`: the account friend with that `nId`.
    pub fn account(&self, id: u32) -> Option<&AccountFriend> {
        self.accounts.iter().find(|a| a.id == id)
    }

    /// `FUN_1405e2270`: the account invite with that `nId`.
    pub fn account_invite(&self, id: u32) -> Option<&AccountInvite> {
        self.account_invites.iter().find(|i| i.id == id)
    }

    /// `FUN_1405dc130` (and `FUN_1405dcee0` for an offline friend) then `FUN_1405dcbe0`. Returns the new friend's
    /// id and whether it came in offline.
    fn add_account(&mut self, e: &AccountFriendEntry) -> Option<(u32, bool)> {
        if self.accounts.iter().any(|a| a.account_key == e.account_key) {
            return None;
        }
        let id = self.next_id();
        let offline = e.last_online_days != 0.0;
        let mut friend = AccountFriend {
            id,
            account_key: e.account_key,
            uuid: e.friend_uuid,
            public_note: e.public_note.to_string_lossy(),
            private_note: e.private_note.to_string_lossy(),
            display_name: e.display_name.to_string_lossy(),
            presence: if offline { PRESENCE_OFFLINE } else { u32::from(e.presence_state) },
            last_online_days: offline.then_some(e.last_online_days),
            characters: Vec::new(),
        };
        friend.add_characters(&e.characters);
        self.accounts.insert(0, friend);
        Some((id, offline))
    }
}

/// The friendship manager, kept in [`Units`].
pub type FriendshipCell = std::cell::RefCell<Friendships>;

impl Units {
    /// The type of the friendship entry for a character (`world + 0x68e8`, by identity), `None` without one.
    pub(crate) fn friendship_kind(&self, (realm, id): (u16, u64)) -> Option<u32> {
        let f = self.friendships.borrow();
        f.friends.iter().find(|f| (f.character.realm_id, f.character.character_id) == (realm, id)).map(|f| f.kind)
    }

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
                let p = &mut f.personal;
                p.public_note = Some(m.public_note.to_string_lossy());
                p.display_name = Some(m.display_name.to_string_lossy());
                p.presence = u32::from(m.presence_state);
                p.server_presence = p.presence;
                p.ignore_stranger_invites = m.ignore_stranger_invites;
                self.fire("FriendshipAccountPersonalStatusUpdate", vec![]);
            }
            // 0x1403f0ac5: only bit 1 is kept.
            AnyMessage::FriendshipAccountPersonalFlagsUpdate(m) => {
                f.personal.ignore_stranger_invites = m.flags & 2 != 0;
                self.fire("FriendshipAccountPersonalStatusUpdate", vec![]);
            }
            // FUN_1405e0bd0.
            AnyMessage::FriendshipAccountFriendsSnapshot(m) => {
                if m.friends.is_empty() {
                    return true;
                }
                let mut added = Vec::new();
                for e in &m.friends {
                    let Some((id, offline)) = f.add_account(e) else { continue };
                    if offline {
                        // FUN_1405dcee0, from inside the constructor.
                        self.fire("FriendshipAccountDataUpdate", vec![EventArg::Int(id.into())]);
                    }
                    if let Some(a) = f.account(id) {
                        added.push(EventArg::Table(a.fields(self)));
                    }
                }
                self.fire("FriendshipAccountFriendsRecieved", vec![EventArg::List(added)]);
            }
            // FUN_1405e0f80.
            AnyMessage::FriendshipAccountRemoved(m) => {
                if let Some(pos) = f.accounts.iter().position(|a| a.uuid == m.friend_uuid) {
                    let a = f.accounts.remove(pos);
                    self.fire("FriendshipAccountFriendRemoved", vec![EventArg::Int(a.id.into())]);
                }
            }
            // FUN_1405e1c10.
            AnyMessage::FriendshipAccountInvitesSnapshot(m) => {
                let mut added = Vec::new();
                for i in &m.invites {
                    if f.account_invites.iter().any(|x| x.uuid == i.invite_uuid) {
                        continue;
                    }
                    let id = f.next_id();
                    let invite = AccountInvite::new(id, i);
                    added.push(EventArg::Table(invite.fields()));
                    f.account_invites.insert(0, invite);
                }
                self.fire("FriendshipAccountInvitesRecieved", vec![EventArg::List(added)]);
            }
            // FUN_1405e1f20.
            AnyMessage::FriendshipAccountInviteRemoved(m) => {
                if let Some(pos) = f.account_invites.iter().position(|i| i.uuid == m.invite_uuid) {
                    let i = f.account_invites.remove(pos);
                    self.fire("FriendshipAccountInviteRemoved", vec![EventArg::Int(i.id.into())]);
                }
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

/// `FUN_140056d60(L, n)` where the client does check the type: a number (or numeric string) as an integer.
fn check_integer(_lua: &Lua, v: &Value, n: usize) -> mlua::Result<u32> {
    match v {
        Value::Integer(i) => Ok(*i as u32),
        Value::Number(x) => Ok(*x as i64 as u32),
        Value::String(s) => s
            .to_str()
            .ok()
            .and_then(|s| s.trim().parse::<f64>().ok())
            .map(|x| x as i64 as u32)
            .ok_or_else(|| mlua::Error::runtime(format!("bad argument #{n} (number expected, got string)"))),
        other => Err(mlua::Error::runtime(format!("bad argument #{n} (number expected, got {})", other.type_name()))),
    }
}

/// The `CodeEnumUserText` type `AddByName` checks its note as (`FUN_1403e1170(note, 0xc)`).
const NOTE_TEXT_TYPE: i64 = 12;
/// `FriendshipResult` values the natives raise themselves (`FriendshipLib.FriendshipResult_*`).
const RESULT_NOT_FOUND: i64 = 0;
const RESULT_INVITE_NOT_FOUND: i64 = 7;
const RESULT_INVALID_NOTE: i64 = 10;
const RESULT_THROTTLED_REQUEST: i64 = 30;
/// `FriendshipResult_InvalidPublicNote` in the client's enum (module docs: the spec reads 33).
const RESULT_INVALID_PUBLIC_NOTE: i64 = 32;
/// The `CodeEnumUserText` type `SetPublicNote` checks its note as (`FUN_1403e1170(note, 20)`).
const PUBLIC_NOTE_TEXT_TYPE: i64 = 20;
/// `FUN_1405df7c0`: the least time between two account requests, in client ms.
const ACCOUNT_THROTTLE_MS: u32 = 800;
/// The presence copy (`+0x290`) for which `FUN_1405df1b0` sends nothing.
const PRESENCE_NO_PUBLIC_NOTE: u32 = 4;

/// `FUN_1405df7c0`: whether an account request may go now. Marks the time when it may, else fires
/// `FriendshipResult(nil, ThrottledRequest)`.
fn account_request_allowed(u: &Units) -> bool {
    let now = u.clock();
    let throttled = {
        let mut f = u.friendships.borrow_mut();
        let throttled = f.last_account_request.is_some_and(|last| now.wrapping_sub(last) < ACCOUNT_THROTTLE_MS);
        if !throttled {
            f.last_account_request = Some(now);
        }
        throttled
    };
    if throttled {
        friendship_result(u, RESULT_THROTTLED_REQUEST);
    }
    !throttled
}

/// `FUN_140056bb0`: a string argument, numbers as Lua formats them; anything else reads as the null string `""`.
fn opt_string(lua: &Lua, v: Value) -> String {
    match v {
        Value::String(s) => s.to_string_lossy(),
        Value::Integer(_) | Value::Number(_) => {
            lua.coerce_string(v).ok().flatten().map(|s| s.to_string_lossy()).unwrap_or_default()
        }
        _ => String::new(),
    }
}

/// `FriendshipResult(strName, eResult)` with the null name the natives pass.
fn friendship_result(u: &Units, result: i64) {
    u.fire("FriendshipResult", vec![EventArg::Nil, EventArg::Int(result)]);
}

/// `FriendshipResult_ContainsProfanity`, for a note the word filter rejects (`FUN_1405ded30`, `FUN_1405dee20`).
const RESULT_CONTAINS_PROFANITY: i64 = 31;
/// `FriendshipResult_InvalidPublicDisplayName` (`FUN_1405df280`).
const RESULT_INVALID_DISPLAY_NAME: i64 = 33;
/// `FriendshipResult_InvalidEmail` (`FUN_1405ded30`).
const RESULT_INVALID_EMAIL: i64 = 34;
/// `FriendshipResult_NameUnavailable`, for a display name the word filter rejects (`FUN_1405df280`).
const RESULT_NAME_UNAVAILABLE: i64 = 39;
/// The `CodeEnumUserText` type `FUN_1405df280` checks a display name as.
const DISPLAY_NAME_TEXT_TYPE: i64 = 18;
/// The `CodeEnumUserText` type `FUN_1405df990` checks an account friend's private note as.
const PRIVATE_NOTE_TEXT_TYPE: i64 = 19;
/// The `CodeEnumUserText` type `FUN_1405ded30` checks an email as.
const EMAIL_TEXT_TYPE: i64 = 21;
/// The `CodeEnumUserText` type the account invites check their note as (`FUN_1405ded30`, `FUN_1405dee20`).
const INVITE_NOTE_TEXT_TYPE: i64 = 22;
/// The `data_type` `SetFriendPrivateData` sends (`FUN_14070ef80` passes 2 to `FUN_1405df990`).
const PRIVATE_DATA_NOTE: u32 = 2;

/// The word filter (`DAT_140c65890`, method `+8`) the account natives run a text through; true when it hits.
/// **PROVISIONAL:** no filter is loaded (`WordFilter.tbl`), so nothing hits, as in `GameLib.IsTextValid`.
fn word_filter_hits(_text: &str) -> bool {
    false
}

/// A Lua truth value as `FUN_14070e010` / `FUN_14070e5d0` read argument 1: false only for none, nil and false.
fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

/// An optional string argument the natives read only when its Lua type is above nil (`type > 0`), else `default`.
fn string_or(lua: &Lua, v: Value, default: &str) -> String {
    if matches!(v, Value::Nil) { default.to_string() } else { opt_string(lua, v) }
}

/// `FUN_1405de590(mgr, identity, eType, note)`: the note as text type 12 (else `FriendshipResult(nil,
/// InvalidNote)`), then 0x03B3.
fn add_by_identity(lua: &Lua, u: &Units, target: ItemCharacterIdentity, kind: u32, note: &str) {
    if !crate::user_text::is_valid_text(lua, note, NOTE_TEXT_TYPE) {
        friendship_result(u, RESULT_INVALID_NOTE);
        return;
    }
    u.push_request(ClientRequest::FriendshipAddByIdentity(FriendshipAddByIdentity {
        target,
        // The writer keeps 4 bits.
        friendship_type: (kind & 0xf) as u8,
        note: note.into(),
    }));
}

/// `FriendshipResult_InvalidAutoResponse`, which `FUN_1405de2e0` fires for an auto-response `IsTextValid` rejects.
const RESULT_INVALID_AUTO_RESPONSE: i64 = 37;
/// The `CodeEnumUserText` type `FUN_1405de2e0` checks an auto-response as (`FUN_1403e1170(text, 7)`).
const AUTO_RESPONSE_TEXT_TYPE: i64 = 7;
/// How long `FUN_1405de890` lets marked invites gather before `FUN_1405df820` sends them (ms).
const INVITES_SEEN_DELAY_MS: u32 = 30_000;
/// The most invites one 0x03BD carries: `FUN_1405df820` sends only when `count - 1 < 0xfe`.
const INVITES_SEEN_MAX: usize = 0xfe;
/// The highest presence `SetPersonalPresenceState` takes (`FUN_14070e4a0` clamps to it); a current presence of 4
/// is never changed (`FUN_1405df560`).
const PRESENCE_MAX: u32 = 4;
/// `AccountPresenceState_Away`.
const PRESENCE_AWAY: u32 = 1;
/// `AccountPresenceState_Busy`.
const PRESENCE_BUSY: u32 = 2;
/// `LocalizedText` the away message takes while it is empty (`FUN_1405df560`).
pub const DEFAULT_AWAY_TEXT: u32 = 0x86e3e;
/// `LocalizedText` the busy message takes while it is empty (`FUN_1405df560`).
pub const DEFAULT_BUSY_TEXT: u32 = 0x86e40;
/// `LocalizedText` of the system chat line for going away (`FUN_1405df560`, presence 1).
pub const AWAY_CHAT_TEXT: u32 = 0x86e37;
/// `ChatChannel_System`, where the presence lines go.
const SYSTEM_CHANNEL: u32 = 2;
/// `LocalizedText` of the system chat line for going busy (`FUN_1405df560`, presence 2).
pub const BUSY_CHAT_TEXT: u32 = 0x86e39;
/// Every text id above, for the loader to resolve into `Units::ui_texts`.
pub const PRESENCE_TEXTS: [u32; 4] = [DEFAULT_AWAY_TEXT, DEFAULT_BUSY_TEXT, AWAY_CHAT_TEXT, BUSY_CHAT_TEXT];

/// Whether the client clock `now` has reached `due`.
fn reached(now: u32, due: Option<u32>) -> bool {
    due.is_some_and(|d| now.wrapping_sub(d) as i32 >= 0)
}

impl Units {
    /// The friendship manager's timers, run from [`Units::set_clock`]: the 0x03BD batch (`FUN_1405df820`) and the
    /// 0x03A7 retry (`FUN_1405df720`).
    pub(crate) fn expire_friendship_timers(&self) {
        let now = self.clock();
        let (flush, retry) = {
            let f = self.friendships.borrow();
            (reached(now, f.invites_seen_due), reached(now, f.presence_retry_due))
        };
        if flush {
            self.flush_invites_seen();
        }
        if retry {
            self.friendships.borrow_mut().presence_retry_due = None;
            self.send_presence();
        }
    }

    /// `FUN_1405df820`: takes every marked invite off the pending list and sends their uuids when there are 1 to
    /// 254 of them.
    fn flush_invites_seen(&self) {
        let invite_uuids = {
            let mut f = self.friendships.borrow_mut();
            f.invites_seen_due = None;
            std::mem::take(&mut f.invites_seen)
        };
        if (1..=INVITES_SEEN_MAX).contains(&invite_uuids.len()) {
            self.push_request(ClientRequest::FriendshipInvitesMarkSeen(FriendshipInvitesMarkSeen { invite_uuids }));
        }
    }

    /// `FUN_1405de890`: marks the character invite with that `nId` seen and queues it for the next 0x03BD, starting
    /// the 30 s batch timer when it is idle.
    fn mark_invite_seen(&self, id: u32) {
        let now = self.clock();
        let mut f = self.friendships.borrow_mut();
        let Some(invite) = f.invites.iter_mut().find(|i| i.id == id) else { return };
        let queued = (invite.seen_state == 0).then(|| {
            invite.seen_state = 1;
            invite.uuid
        });
        f.invites_seen.extend(queued);
        if f.invites_seen_due.is_none() {
            f.invites_seen_due = Some(now.wrapping_add(INVITES_SEEN_DELAY_MS));
        }
    }

    /// `FUN_1405df720`: sends the presence (0x03A7) while it differs from the one 0x03A6 gave, unless that one is 4.
    /// A request the throttle refuses is tried again 800 ms later.
    fn send_presence(&self) {
        let (presence, server) = {
            let p = &self.friendships.borrow().personal;
            (p.presence, p.server_presence)
        };
        if presence == server || server == PRESENCE_NO_PUBLIC_NOTE {
            return;
        }
        // PROVISIONAL: the throttle here is FUN_1405df7c0's, so a refusal also fires FriendshipResult(nil, 30); and
        // the retry runs on the next clock step past the 800 ms, not on a timer of its own.
        if account_request_allowed(self) {
            // The writer keeps 3 bits.
            let presence_state = (presence & 0x7) as u8;
            self.push_request(ClientRequest::FriendshipSetAccountPresenceState(FriendshipSetAccountPresenceState {
                presence_state,
            }));
        } else {
            let due = self.clock().wrapping_add(ACCOUNT_THROTTLE_MS);
            self.friendships.borrow_mut().presence_retry_due = Some(due);
        }
    }

    /// `FUN_1405df560`'s first step: an empty away or busy message takes its default text. Returns whether either
    /// did.
    fn default_auto_responses(&self) -> bool {
        let text = |id: u32| self.ui_texts.get(&id).cloned().unwrap_or_default();
        let mut f = self.friendships.borrow_mut();
        let p = &mut f.personal;
        let mut changed = false;
        if p.away_message.is_empty() {
            p.away_message = text(DEFAULT_AWAY_TEXT);
            changed = true;
        }
        if p.busy_message.is_empty() {
            p.busy_message = text(DEFAULT_BUSY_TEXT);
            changed = true;
        }
        changed
    }

    /// 0x03B7 with the current away and busy messages. The client sends it only in world (`world + 0x7b48 ==
    /// 0x7f`), else it sets `+0x340` to send later; the in-game addons only run in world, so it always goes.
    fn send_auto_responses(&self) {
        let (away, busy) = {
            let p = &self.friendships.borrow().personal;
            (p.away_message.clone(), p.busy_message.clone())
        };
        self.push_request(ClientRequest::FriendshipSetAutoResponseMessages(FriendshipSetAutoResponseMessages {
            away_message: away.as_str().into(),
            busy_message: busy.as_str().into(),
        }));
    }

    /// `FUN_1405df560`: sets the presence; returns the presence now in force.
    fn set_presence_state(&self, state: u32) -> u32 {
        if self.default_auto_responses() {
            self.send_auto_responses();
        }
        let current = self.friendships.borrow().personal.presence;
        if state == current || current == PRESENCE_MAX {
            return current;
        }
        self.friendships.borrow_mut().personal.presence = state;
        self.fire("FriendshipAccountPersonalStatusUpdate", vec![]);
        // FUN_140003890 on the system channel (2), with no sender.
        let line = match state {
            PRESENCE_AWAY => Some(AWAY_CHAT_TEXT),
            PRESENCE_BUSY => Some(BUSY_CHAT_TEXT),
            _ => None,
        };
        if let Some(id) = line {
            let text = self.ui_texts.get(&id).cloned().unwrap_or_default();
            self.system_line(SYSTEM_CHANNEL, 0, text.encode_utf16().collect(), String::new());
        }
        // PROVISIONAL: presence 0 starts the auto-away timer (FUN_1405df430, `+0x348`, from a console variable)
        // and the others stop it; that timer is not built.
        self.send_presence();
        state
    }

    /// `FUN_1405de2e0(mgr, away, busy)`: checks each given message as text type 7 (else `FriendshipResult(nil,
    /// InvalidAutoResponse)` and nothing changes), stores them, applies the defaults and sends 0x03B7.
    fn set_auto_responses(&self, lua: &Lua, away: Option<&str>, busy: Option<&str>) {
        let valid =
            |t: Option<&str>| t.is_none_or(|t| crate::user_text::is_valid_text(lua, t, AUTO_RESPONSE_TEXT_TYPE));
        if !valid(away) || !valid(busy) {
            friendship_result(self, RESULT_INVALID_AUTO_RESPONSE);
            return;
        }
        {
            let p = &mut self.friendships.borrow_mut().personal;
            if let Some(away) = away {
                p.away_message = away.to_string();
            }
            if let Some(busy) = busy {
                p.busy_message = busy.to_string();
            }
        }
        self.default_auto_responses();
        self.send_auto_responses();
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
        // strAwayMsg, strBusyMsg }`; an unset string (a null pointer) leaves its key out. PROVISIONAL: the away and
        // busy messages are read at `+0x2b8` / `+0x2d8` here and written at `+0x2b0` / `+0x2d0` by FUN_1405df560 /
        // FUN_1405de2e0; they are taken to be the same two strings (the text pointer 8 bytes into each), empty
        // meaning unset.
        t.set(
            "GetPersonalStatus",
            lua.create_function(|lua, ()| {
                let p = units(lua).map(|u| u.friendships.borrow().personal.clone()).unwrap_or_default();
                let r = lua.create_table()?;
                r.set("nPresenceState", p.presence)?;
                r.set("strDisplayName", p.display_name)?;
                r.set("strPublicNote", p.public_note)?;
                r.set("bIgnoreStrangerInvites", p.ignore_stranger_invites)?;
                r.set("strAwayMsg", (!p.away_message.is_empty()).then_some(p.away_message))?;
                r.set("strBusyMsg", (!p.busy_message.is_empty()).then_some(p.busy_message))?;
                Ok(r)
            })?,
        )?;
        // 0x14070dfe0: bit 1 of the character flags (world + 0x6328).
        t.set(
            "IsLocked",
            lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.character_flags() & 0x02 != 0)))?,
        )?;
        // FUN_14070f180 walks the suggested friends (world + 0x6aa8). Nothing fills that list, so it is empty.
        t.set("GetSuggestedList", lua.create_function(|lua, ()| lua.create_table())?)?;
        // FUN_14070f370: the suggested friend with that nId (FUN_1405e29a0), none since the list is empty.
        t.set("GetSuggestedById", lua.create_function(|_, _id: Value| Ok(Value::Nil))?)?;
        // FUN_14070e880: the account friends (world + 0x6ab0), newest first.
        t.set(
            "GetAccountList",
            lua.create_function(|lua, ()| {
                let rows = units(lua)
                    .map(|u| u.friendships.borrow().accounts.iter().map(|a| a.fields(&u)).collect())
                    .unwrap_or_default();
                sequence(lua, rows)
            })?,
        )?;
        // FUN_14070ece0: the account friend with that nId (FUN_1405e2000), nothing when there is none.
        t.set(
            "GetAccountById",
            lua.create_function(|lua, v: Value| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let row = u.friendships.borrow().account(id_arg(&v)).map(|a| a.fields(&u));
                row.map_or(Ok(Value::Nil), |r| EventArg::Table(r).into_value(lua))
            })?,
        )?;
        // FUN_14070e690: the account invites (world + 0x6ab8), newest first.
        t.set(
            "GetAccountInviteList",
            lua.create_function(|lua, ()| {
                let rows = units(lua)
                    .map(|u| u.friendships.borrow().account_invites.iter().map(AccountInvite::fields).collect())
                    .unwrap_or_default();
                sequence(lua, rows)
            })?,
        )?;
        // FUN_14070ede0: the account invite with that nId (FUN_1405e2270), nothing when there is none.
        t.set(
            "GetAccountInviteById",
            lua.create_function(|lua, v: Value| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let row = u.friendships.borrow().account_invite(id_arg(&v)).map(AccountInvite::fields);
                row.map_or(Ok(Value::Nil), |r| EventArg::Table(r).into_value(lua))
            })?,
        )?;
        // FUN_14070f070: the unit of the character friend with that nId (by its identity, FUN_1403d9500), else of
        // the suggested friend with it; nothing when neither is in view. The client first walks the account
        // friend's characters with the same lookup but drops what it finds (`0x14070f0ec` falls through to the
        // character friends), so account friends never give a unit.
        t.set(
            "GetUnitById",
            lua.create_function(|lua, v: Value| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let who = u.friendships.borrow().friend(id_arg(&v)).map(|f| f.character.clone());
                let who = who.map(|c| (c.realm_id, c.character_id));
                match who.and_then(|w| u.unit_of_character(w)) {
                    Some(unit) => EventArg::Unit(unit).into_value(lua),
                    None => Ok(Value::Nil),
                }
            })?,
        )?;
        // FUN_14070d1f0: `AddByName(eType, strName[, strRealm[, strNote]])`, the realm and note "" when nil.
        // FUN_1405de4d0 checks the note as text type 12 (FUN_1403e1170): a bad one fires `FriendshipResult(nil, 10)`,
        // else 0x03B4 goes out.
        t.set(
            "AddByName",
            lua.create_function(
                |lua, (kind, name, realm, note): (f64, LuaString, Option<LuaString>, Option<LuaString>)| {
                    let Some(u) = units(lua) else { return Ok(()) };
                    let kind = kind as i64 as u32;
                    let realm = realm.map(|s| s.to_string_lossy()).unwrap_or_default();
                    let note = note.map(|s| s.to_string_lossy()).unwrap_or_default();
                    if !crate::user_text::is_valid_text(lua, &note, NOTE_TEXT_TYPE) {
                        friendship_result(&u, RESULT_INVALID_NOTE);
                        return Ok(());
                    }
                    u.push_request(ClientRequest::FriendshipAddByName(FriendshipAddByName {
                        character_name: name.to_string_lossy().as_str().into(),
                        realm_name: realm.as_str().into(),
                        // The writer keeps 4 bits.
                        friendship_type: (kind & 0xf) as u8,
                        note: note.as_str().into(),
                    }));
                    Ok(())
                },
            )?,
        )?;
        // FUN_14070da00: `Remove(nId, eType)`. An unknown nId fires `FriendshipResult(nil, 0)`; else 0x03C1 with the
        // entry's character identity and eType (read only then).
        t.set(
            "Remove",
            lua.create_function(|lua, (v, kind): (Value, Value)| {
                let Some(u) = units(lua) else { return Ok(()) };
                let target = u.friendships.borrow().friend(id_arg(&v)).map(|f| f.character.clone());
                let Some(target) = target else {
                    friendship_result(&u, RESULT_NOT_FOUND);
                    return Ok(());
                };
                let kind = check_integer(lua, &kind, 2)?;
                u.push_request(ClientRequest::FriendshipRemove(FriendshipRemoveByIdentity {
                    target,
                    friendship_type: (kind & 0xf) as u8,
                }));
                Ok(())
            })?,
        )?;
        // FUN_14070d1a0 -> FUN_1405de7a0: `RespondToInvite(nId, eResponse)`. An unknown invite fires
        // `FriendshipResult(nil, 7)`; else 0x03BC with its uuid and the response.
        t.set(
            "RespondToInvite",
            lua.create_function(|lua, (v, response): (Value, Value)| {
                let Some(u) = units(lua) else { return Ok(()) };
                let id = id_arg(&v);
                let response = check_integer(lua, &response, 2)?;
                let uuid = u.friendships.borrow().invite(id).map(|i| i.uuid);
                match uuid {
                    Some(invite_uuid) => u.push_request(ClientRequest::FriendshipInviteRespond(FriendshipInviteRespond {
                        invite_uuid,
                        // The writer keeps 3 bits.
                        response: (response & 0x7) as u8,
                    })),
                    None => friendship_result(&u, RESULT_INVITE_NOT_FOUND),
                }
                Ok(())
            })?,
        )?;
        // FUN_14070eee0 -> FUN_1405df1b0: `SetPublicNote(strNote)` (module docs).
        t.set(
            "SetPublicNote",
            lua.create_function(|lua, note: Value| {
                let Some(u) = units(lua) else { return Ok(()) };
                if !account_request_allowed(&u) {
                    return Ok(());
                }
                let note = opt_string(lua, note);
                if !crate::user_text::is_valid_text(lua, &note, PUBLIC_NOTE_TEXT_TYPE) {
                    friendship_result(&u, RESULT_INVALID_PUBLIC_NOTE);
                    return Ok(());
                }
                if u.friendships.borrow().personal.server_presence == PRESENCE_NO_PUBLIC_NOTE {
                    return Ok(());
                }
                let public_note = note.as_str().into();
                u.push_request(ClientRequest::FriendshipSetPublicNote(FriendshipSetPublicNote { public_note }));
                Ok(())
            })?,
        )?;
        // FUN_14070ec40 -> FUN_1405df0e0: `AccountInviteRespond(nId, bAccept)`, bAccept false only for nil and false.
        // After the account throttle, 0x03A1 with the account invite's uuid; an unknown nId sends nothing.
        t.set(
            "AccountInviteRespond",
            lua.create_function(|lua, (v, accept): (Value, Value)| {
                let Some(u) = units(lua) else { return Ok(()) };
                let accept = !matches!(accept, Value::Nil | Value::Boolean(false));
                if !account_request_allowed(&u) {
                    return Ok(());
                }
                let uuid = u.friendships.borrow().account_invite(id_arg(&v)).map(|i| i.uuid);
                if let Some(invite_uuid) = uuid {
                    let m = FriendshipAccountInviteRespond { invite_uuid, accept };
                    u.push_request(ClientRequest::FriendshipAccountInviteRespond(m));
                }
                Ok(())
            })?,
        )?;
        // FUN_14070ecb0 -> FUN_1405def50: `AccountRemove(nId)`. After the account throttle, 0x03AF with the account
        // friend's uuid; an unknown nId sends nothing.
        t.set(
            "AccountRemove",
            lua.create_function(|lua, v: Value| {
                let Some(u) = units(lua) else { return Ok(()) };
                if !account_request_allowed(&u) {
                    return Ok(());
                }
                let uuid = u.friendships.borrow().account(id_arg(&v)).map(|a| a.uuid);
                if let Some(friend_uuid) = uuid {
                    u.push_request(ClientRequest::FriendshipAccountRemove(FriendshipAccountRemove { friend_uuid }));
                }
                Ok(())
            })?,
        )?;
        // FUN_14070d9d0 -> FUN_1405de890: `InviteMarkSeen(nId)` (module docs).
        t.set(
            "InviteMarkSeen",
            lua.create_function(|lua, v: Value| {
                if let Some(u) = units(lua) {
                    u.mark_invite_seen(id_arg(&v));
                }
                Ok(())
            })?,
        )?;
        // FUN_14070e4a0: `SetPersonalPresenceState(nState[, strAutoResponse])` (module docs). Returns the presence
        // in force afterwards.
        t.set(
            "SetPersonalPresenceState",
            lua.create_function(|lua, (state, text): (Value, Value)| {
                // PROVISIONAL: the clamp is read as unsigned, so a negative state also becomes 4.
                let state = check_integer(lua, &state, 1)?.min(PRESENCE_MAX);
                let text = opt_string(lua, text);
                let Some(u) = units(lua) else { return Ok(i64::from(state)) };
                let r = u.set_presence_state(state);
                if r == state && !text.is_empty() {
                    match state {
                        PRESENCE_AWAY => u.set_auto_responses(lua, Some(&text), None),
                        PRESENCE_BUSY => u.set_auto_responses(lua, None, Some(&text)),
                        _ => {}
                    }
                }
                Ok(i64::from(r))
            })?,
        )?;
        // FUN_14070dad0 -> FUN_1405de700: `SetNote(nId, strNote)`. An unknown nId fires `FriendshipResult(nil, 0)`;
        // a note text type 12 rejects fires `FriendshipResult(nil, InvalidNote)`; else 0x03C7 with the entry's
        // identity (`+0xb8`).
        t.set(
            "SetNote",
            lua.create_function(|lua, (v, note): (Value, Value)| {
                let id = check_integer(lua, &v, 1)?;
                let Some(u) = units(lua) else { return Ok(()) };
                let target = u.friendships.borrow().friend(id).map(|f| f.character.clone());
                let Some(target) = target else {
                    friendship_result(&u, RESULT_NOT_FOUND);
                    return Ok(());
                };
                let note = opt_string(lua, note);
                if !crate::user_text::is_valid_text(lua, &note, NOTE_TEXT_TYPE) {
                    friendship_result(&u, RESULT_INVALID_NOTE);
                    return Ok(());
                }
                let note = note.as_str().into();
                u.push_request(ClientRequest::FriendshipSetNote(FriendshipSetNoteByIdentity { target, note }));
                Ok(())
            })?,
        )?;
        // FUN_14070db90: `SetType(nId, eType[, strNote])`, the note the entry's own (`+0xd8`) unless given. An
        // unknown nId fires `FriendshipResult(nil, 0)`; else FUN_1405de590 with the entry's identity.
        t.set(
            "SetType",
            lua.create_function(|lua, (v, kind, note): (Value, Value, Value)| {
                let id = check_integer(lua, &v, 1)?;
                let Some(u) = units(lua) else { return Ok(()) };
                let entry = u.friendships.borrow().friend(id).map(|f| (f.character.clone(), f.note.clone()));
                let Some((target, own_note)) = entry else {
                    friendship_result(&u, RESULT_NOT_FOUND);
                    return Ok(());
                };
                let kind = check_integer(lua, &kind, 2)?;
                let note = string_or(lua, note, &own_note);
                add_by_identity(lua, &u, target, kind, &note);
                Ok(())
            })?,
        )?;
        // FUN_14070d360: `AddByUnit(eType, unit[, strNote])`. A unit the client does not know (FUN_1406622c0 then
        // FUN_1403d90d0) fires `FriendshipResult(nil, 0)`; else FUN_1405de590 with the unit's character identity
        // (`unit + 0x1a0`), the note "" unless given. **PROVISIONAL:** a unit with no character identity sends
        // zeros, the client reading its unset `+0x1a0`.
        t.set(
            "AddByUnit",
            lua.create_function(|lua, (kind, unit, note): (Value, Value, Value)| {
                let kind = check_integer(lua, &kind, 1)?;
                let Some(u) = units(lua) else { return Ok(()) };
                let id = match &unit {
                    Value::UserData(ud) => ud.borrow::<LuaUnit>().ok().map(|x| x.0),
                    _ => None,
                };
                let Some(state) = id.and_then(|id| u.get(id)) else {
                    friendship_result(&u, RESULT_NOT_FOUND);
                    return Ok(());
                };
                let (realm_id, character_id) = state.character.unwrap_or_default();
                let note = string_or(lua, note, "");
                add_by_identity(lua, &u, ItemCharacterIdentity { realm_id, character_id }, kind, &note);
                Ok(())
            })?,
        )?;
        // FUN_14070d480: `AddByGroupIndex(eType, nIndex[, strNote])`: the primary group's (`world + 0x6c50`) member
        // at position `nIndex + 1` in GroupLib's order ([`crate::group::member_at`]: 0 is the player's own row).
        // No group or no member there fires `FriendshipResult(nil, 0)`; else FUN_1405de590 with the member's
        // identity (`member + 0x10`), the note "" unless given.
        t.set(
            "AddByGroupIndex",
            lua.create_function(|lua, (kind, idx, note): (Value, Value, Value)| {
                let kind = check_integer(lua, &kind, 1)?;
                let idx = check_integer(lua, &idx, 2)? as i32;
                let Some(u) = units(lua) else { return Ok(()) };
                let who = {
                    let groups = u.groups();
                    groups.primary.as_ref().and_then(|g| {
                        crate::group::member_at(g, groups.me, i64::from(idx) + 1).map(|(_, m, _)| m.identity)
                    })
                };
                let Some((realm_id, character_id)) = who else {
                    friendship_result(&u, RESULT_NOT_FOUND);
                    return Ok(());
                };
                let note = string_or(lua, note, "");
                add_by_identity(lua, &u, ItemCharacterIdentity { realm_id, character_id }, kind, &note);
                Ok(())
            })?,
        )?;
        // FUN_14070d5c0: `AddBySuggested(eType, nId[, strNote])` looks the suggested friend up (FUN_1405e29a0) and
        // sends FUN_1405de590 with it. No message fills the suggested list (module docs), so every nId is unknown
        // and fires `FriendshipResult(nil, 0)`.
        t.set(
            "AddBySuggested",
            lua.create_function(|lua, (kind, v): (Value, Value)| {
                check_integer(lua, &kind, 1)?;
                check_integer(lua, &v, 2)?;
                if let Some(u) = units(lua) {
                    friendship_result(&u, RESULT_NOT_FOUND);
                }
                Ok(())
            })?,
        )?;
        // FUN_14070e010: `SetLock(bLocked)`: 0x00B8 with argument 1's truth value. The flag `IsLocked` reads
        // (`world + 0x6328` bit 1) is not changed here; the server's answer sets it.
        t.set(
            "SetLock",
            lua.create_function(|lua, v: Value| {
                if let Some(u) = units(lua) {
                    u.push_request(ClientRequest::FriendshipSetLock(FriendshipSetLock { locked: truthy(&v) }));
                }
                Ok(())
            })?,
        )?;
        // FUN_14070e5d0: `SetPersonalIgnoreStrangersState(bIgnore)`. When the truth value differs from the flag
        // (`+0x2a8`) and the account throttle lets it through, 0x039E goes out and the flag takes it. Returns the
        // flag in force.
        t.set(
            "SetPersonalIgnoreStrangersState",
            lua.create_function(|lua, v: Value| {
                let want = truthy(&v);
                let Some(u) = units(lua) else { return Ok(false) };
                let current = u.friendships.borrow().personal.ignore_stranger_invites;
                if want == current || !account_request_allowed(&u) {
                    return Ok(current);
                }
                let m = FriendshipSetIgnoreStrangerInvites { ignore_strangers: want };
                u.push_request(ClientRequest::FriendshipSetIgnoreStrangerInvites(m));
                u.friendships.borrow_mut().personal.ignore_stranger_invites = want;
                Ok(want)
            })?,
        )?;
        // FUN_14070e370 / FUN_14070e400 / FUN_14070e450 -> FUN_1405de2e0: `SetAutoResponseMessages(strAway,
        // strBusy)`, `SetAwayFromKeyboardMessage(strAway)`, `SetDoNotDisturbMessage(strBusy)` (module docs). A
        // non-string reads as "".
        t.set(
            "SetAutoResponseMessages",
            lua.create_function(|lua, (away, busy): (Value, Value)| {
                let (away, busy) = (opt_string(lua, away), opt_string(lua, busy));
                if let Some(u) = units(lua) {
                    u.set_auto_responses(lua, Some(&away), Some(&busy));
                }
                Ok(())
            })?,
        )?;
        t.set(
            "SetAwayFromKeyboardMessage",
            lua.create_function(|lua, away: Value| {
                let away = opt_string(lua, away);
                if let Some(u) = units(lua) {
                    u.set_auto_responses(lua, Some(&away), None);
                }
                Ok(())
            })?,
        )?;
        t.set(
            "SetDoNotDisturbMessage",
            lua.create_function(|lua, busy: Value| {
                let busy = opt_string(lua, busy);
                if let Some(u) = units(lua) {
                    u.set_auto_responses(lua, None, Some(&busy));
                }
                Ok(())
            })?,
        )?;
        // FUN_14070ea70 -> FUN_1405ded30: `AccountAddByEmail(strEmail[, strNote])`, the note "" unless given. After
        // the account throttle: the email as text type 21 (else `FriendshipResult(nil, InvalidEmail)`), the note
        // as type 22 (else `InvalidNote`) and through the word filter (else `ContainsProfanity`); then 0x0397.
        t.set(
            "AccountAddByEmail",
            lua.create_function(|lua, (email, note): (Value, Value)| {
                let email = opt_string(lua, email);
                let note = string_or(lua, note, "");
                let Some(u) = units(lua) else { return Ok(()) };
                if !account_request_allowed(&u) {
                    return Ok(());
                }
                let result = if !crate::user_text::is_valid_text(lua, &email, EMAIL_TEXT_TYPE) {
                    RESULT_INVALID_EMAIL
                } else if !crate::user_text::is_valid_text(lua, &note, INVITE_NOTE_TEXT_TYPE) {
                    RESULT_INVALID_NOTE
                } else if word_filter_hits(&note) {
                    RESULT_CONTAINS_PROFANITY
                } else {
                    let m = FriendshipAccountAddByEmail { email: email.as_str().into(), note: note.as_str().into() };
                    u.push_request(ClientRequest::FriendshipAccountAddByEmail(m));
                    return Ok(());
                };
                friendship_result(&u, result);
                Ok(())
            })?,
        )?;
        // FUN_14070eb50 -> FUN_1405dee20: `AccountAddByUpgrade(nId[, strNote])`, the note "" unless given. After the
        // account throttle, the character friend with that nId (none sends nothing), the note as text type 22
        // (else `InvalidNote`) and through the word filter (else `ContainsProfanity`); then 0x0398 with the entry's
        // identity.
        t.set(
            "AccountAddByUpgrade",
            lua.create_function(|lua, (v, note): (Value, Value)| {
                let id = check_integer(lua, &v, 1)?;
                let note = string_or(lua, note, "");
                let Some(u) = units(lua) else { return Ok(()) };
                if !account_request_allowed(&u) {
                    return Ok(());
                }
                let target = u.friendships.borrow().friend(id).map(|f| f.character.clone());
                let Some(target) = target else { return Ok(()) };
                if !crate::user_text::is_valid_text(lua, &note, INVITE_NOTE_TEXT_TYPE) {
                    friendship_result(&u, RESULT_INVALID_NOTE);
                } else if word_filter_hits(&note) {
                    friendship_result(&u, RESULT_CONTAINS_PROFANITY);
                } else {
                    let m = FriendshipAccountAddByUpgrade { target, note: note.as_str().into() };
                    u.push_request(ClientRequest::FriendshipAccountAddByUpgrade(m));
                }
                Ok(())
            })?,
        )?;
        // FUN_14070ec10 -> FUN_1405df020: `AccountInviteMarkSeen(nId)`. An account invite not yet seen (`+0x30`
        // bit 0) is marked seen and 0x03A2 goes out with its uuid; anything else does nothing. No throttle.
        t.set(
            "AccountInviteMarkSeen",
            lua.create_function(|lua, v: Value| {
                let id = check_integer(lua, &v, 1)?;
                let Some(u) = units(lua) else { return Ok(()) };
                let uuid = {
                    let mut f = u.friendships.borrow_mut();
                    f.account_invites.iter_mut().find(|i| i.id == id).filter(|i| i.flags & 1 == 0).map(|i| {
                        i.flags |= 1;
                        i.uuid
                    })
                };
                if let Some(invite_uuid) = uuid {
                    let m = FriendshipAccountInviteMarkSeen { invite_uuid };
                    u.push_request(ClientRequest::FriendshipAccountInviteMarkSeen(m));
                }
                Ok(())
            })?,
        )?;
        // FUN_14070ef30 -> FUN_1405df280: `SetPublicDisplayName(strName)`. After the account throttle: the name as
        // text type 18 (else `InvalidPublicDisplayName`) and through the word filter (else `NameUnavailable`);
        // then 0x039B unless the presence 0x03A6 gave is 4.
        t.set(
            "SetPublicDisplayName",
            lua.create_function(|lua, name: Value| {
                let name = opt_string(lua, name);
                let Some(u) = units(lua) else { return Ok(()) };
                if !account_request_allowed(&u) {
                    return Ok(());
                }
                if !crate::user_text::is_valid_text(lua, &name, DISPLAY_NAME_TEXT_TYPE) {
                    friendship_result(&u, RESULT_INVALID_DISPLAY_NAME);
                } else if word_filter_hits(&name) {
                    friendship_result(&u, RESULT_NAME_UNAVAILABLE);
                } else if u.friendships.borrow().personal.server_presence != PRESENCE_NO_PUBLIC_NOTE {
                    let m = FriendshipSetPublicDisplayName { display_name: name.as_str().into() };
                    u.push_request(ClientRequest::FriendshipSetPublicDisplayName(m));
                }
                Ok(())
            })?,
        )?;
        // FUN_14070ef80 -> FUN_1405df990: `SetFriendPrivateData(nId, strNote)`. An explicit nil note does nothing
        // (an absent one reads as ""). The account friend with that nId (none does nothing), the note as text type
        // 19 (else `InvalidNote`), then 0x039D with data type 2. No throttle.
        t.set(
            "SetFriendPrivateData",
            lua.create_function(|lua, args: mlua::MultiValue| {
                let mut args = args.into_iter();
                let v = args.next().unwrap_or(Value::Nil);
                let id = check_integer(lua, &v, 1)?;
                let note = match args.next() {
                    Some(Value::Nil) => return Ok(()),
                    Some(note) => opt_string(lua, note),
                    None => String::new(),
                };
                let Some(u) = units(lua) else { return Ok(()) };
                let uuid = u.friendships.borrow().account(id).map(|a| a.uuid);
                let Some(friend_uuid) = uuid else { return Ok(()) };
                if !crate::user_text::is_valid_text(lua, &note, PRIVATE_NOTE_TEXT_TYPE) {
                    friendship_result(&u, RESULT_INVALID_NOTE);
                    return Ok(());
                }
                u.push_request(ClientRequest::FriendshipAccountSetPrivateData(FriendshipAccountSetPrivateData {
                    friend_uuid,
                    data_type: PRIVATE_DATA_NOTE,
                    private_note: note.as_str().into(),
                }));
                Ok(())
            })?,
        )?;
        // FUN_14070f470: `VisitResidence(nId)`: 0x0531 with the character friend's identity (`+0xb8`) and every
        // other field zero. An unknown nId fires `FriendshipResult(nil, 0)`.
        t.set(
            "VisitResidence",
            lua.create_function(|lua, v: Value| {
                let id = check_integer(lua, &v, 1)?;
                let Some(u) = units(lua) else { return Ok(()) };
                let who = u.friendships.borrow().friend(id).map(|f| (f.character.realm_id, f.character.character_id));
                let Some((realm_id, character_id)) = who else {
                    friendship_result(&u, RESULT_NOT_FOUND);
                    return Ok(());
                };
                let m = VisitHousingResidence {
                    character: CharacterIdentity { realm_id, character_id },
                    ..Default::default()
                };
                u.push_request(ClientRequest::VisitHousingResidence(m));
                Ok(())
            })?,
        )?;
        // FUN_14070f530: `NeighborInvite(nId)`: 0x0512 with the character friend's identity and no name. An unknown
        // nId fires `FriendshipResult(nil, 0)` and returns nothing. **PROVISIONAL:** after sending, the native
        // returns 1 without pushing a value, so Lua gets the top of its stack: argument 1, returned here.
        t.set(
            "NeighborInvite",
            lua.create_function(|lua, v: Value| {
                let id = check_integer(lua, &v, 1)?;
                let Some(u) = units(lua) else { return Ok(mlua::Variadic::new()) };
                let who = u.friendships.borrow().friend(id).map(|f| (f.character.realm_id, f.character.character_id));
                let Some((realm_id, character_id)) = who else {
                    friendship_result(&u, RESULT_NOT_FOUND);
                    return Ok(mlua::Variadic::new());
                };
                let m = InviteHousingNeighbor {
                    character: CharacterIdentity { realm_id, character_id },
                    name: "".into(),
                };
                u.push_request(ClientRequest::InviteHousingNeighbor(m));
                Ok(mlua::Variadic::from_iter([v]))
            })?,
        )?;
        t.set(
            "PrepareInfractionReportInvite",
            lua.create_function(|lua, id: Value| Ok(crate::incident_report::prepare_for_friend_invite(lua, id)))?,
        )?;
        Ok(t)
    }
}
