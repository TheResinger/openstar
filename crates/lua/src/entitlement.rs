//! The entitlements the account and the character hold, and `AccountItemLib.GetEntitlementCount` /
//! `GetMaxEntitlementCount`.
//!
//! The account's counts live in the account item manager (`*(DAT_140c635f0 + 0x15d0) + 0x98`, 16-byte entries
//! `{u64 0, u32 id, u32 count}`): 0x0968 AccountEntitlements loads them and 0x0973 AccountEntitlementUpdate
//! changes one (both through `FUN_1400062c0`). The character's live in the world (`world + 0x7f58`, the same
//! entries): 0x025E CharacterInitialize's `records_500` loads them and 0x0918 CharacterEntitlementUpdate changes
//! one (both through `FUN_1403d1e40`). Neither list is ever cleared: an update to an id not held appends it
//! (`spec/protocol/0x0968-AccountEntitlements.md`, `0x0973`, `0x0918`).
//!
//! In the world each upsert fires `AccountEntitlementUpdate` / `CharacterEntitlementUpdate(tEntitlementInfo,
//! strUnlockAnnouncement, bForLoad)` (`FUN_1404312a0` / `FUN_1404313e0`); the announcement is
//! "Entitlement Unlocked: $1n" (`LocalizedText` 0xB2C93) over the entitlement's name when a change, not a load,
//! raised the count of a listed entitlement (`FUN_1403d2200`), and empty otherwise.
//!
//! `AccountItemLib.GetEntitlementInfo(id)` (`FUN_1404e4450`) is the `Entitlement.tbl` row as `{ nId, strName,
//! strDescription, nMaxCount, icon }` (`localizedTextIdName` +0x14, `localizedTextIdDescription` +0x18, `maxCount`
//! +0x04 as stored, `buttonIcon` +0x20), nil for no row or a hidden one (`flags & 2`). `GetAccountEntitlements()`
//! (`FUN_1404e4700`) / `GetCharacterEntitlements()` (`FUN_1404e4af0`) list the held entries in arrival order and
//! `GetAccountEntitlement(id)` (`FUN_1404e4960`) / `GetCharacterEntitlement(id)` (`FUN_1404e4cf0`) give the first entry
//! of that id, each as `FUN_1404e41f0` builds it: the same fields plus `nCount`, skipped (nil) for a count of 0, no
//! row or a hidden row. The character's two answer `{}` / nil outside the world.
//!
//! Not yet: the announcement's chat line (`FUN_140003890`, channel 2), the premium manager's
//! `OnEntitlementUpdated` and the Shared Realm Bank's slot count (`world + 0xf4`, ids 74 / 75).

use mlua::{Lua, Table};
use openstar_wire::AnyMessage;

use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// `LocalizedText` 0xB2C93, "Entitlement Unlocked: $1n" (`FUN_1403d2200`).
pub const UNLOCK_ANNOUNCEMENT_TEXT: u32 = 0xb2c93;

/// `Entitlement.tbl` `flags` bit 1: not listed to the UI (`FUN_1404e41f0`) nor announced (`FUN_1403d2200`).
pub const ENTITLEMENT_HIDDEN: u32 = 2;

/// The held entitlements, `(id, count)` in arrival order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Entitlements {
    /// The account's (`mgr + 0x98`).
    pub account: Vec<(u32, u32)>,
    /// The character's (`world + 0x7f58`).
    pub character: Vec<(u32, u32)>,
}

/// Sets `id`'s count in `list`, appending it when absent. Returns the count before (0 when appended).
fn upsert(list: &mut Vec<(u32, u32)>, id: u32, count: u32) -> u32 {
    match list.iter_mut().find(|(i, _)| *i == id) {
        Some(e) => std::mem::replace(&mut e.1, count),
        None => {
            list.push((id, count));
            0
        }
    }
}

fn find(list: &[(u32, u32)], id: u32) -> u32 {
    list.iter().find(|(i, _)| *i == id).map_or(0, |e| e.1)
}

impl Units {
    /// `FUN_1403d2140(world, id)` in the world: the character's and the account's counts summed, at most the
    /// `Entitlement.tbl` row's `maxCount` (no limit without a row or with 0). Before the world
    /// (`DAT_140c65898` null, taken as no local player) only the account's count, unclamped (`FUN_1404e4ea0`).
    pub fn entitlement_count(&self, id: u32) -> u32 {
        let e = self.entitlements.borrow();
        let account = find(&e.account, id);
        if self.player().is_none() {
            return account;
        }
        account.wrapping_add(find(&e.character, id)).min(self.max_entitlement_count(id))
    }

    /// `AccountItemLib.GetMaxEntitlementCount(id)` (`FUN_1404e4fb0`): the `Entitlement.tbl` row's `maxCount` (`+0x04`,
    /// `FUN_1401fe020`), `u32::MAX` (no limit) when there is no row or it is 0. It needs no world.
    pub fn max_entitlement_count(&self, id: u32) -> u32 {
        match self.account_item_tables.entitlements.get(&id) {
            Some(row) if row.max_count != 0 => row.max_count,
            _ => u32::MAX,
        }
    }

    /// The account's own count of `id` (`mgr + 0x98`), 0 when not held.
    pub fn account_entitlement(&self, id: u32) -> u32 {
        find(&self.entitlements.borrow().account, id)
    }

    /// The held entitlements.
    pub fn entitlements(&self) -> Entitlements {
        self.entitlements.borrow().clone()
    }

    /// 0x0968 / 0x0973 (`FUN_1400062c0`) and 0x0918 (`FUN_1403d1e40`); `fire_events` false before the world,
    /// where the world addons' events are not raised. Returns whether `msg` was one.
    pub(crate) fn apply_entitlement(&self, msg: &AnyMessage, fire_events: bool) -> bool {
        match msg {
            AnyMessage::AccountEntitlements(m) => {
                for e in &m.entries {
                    self.upsert_entitlement(false, e.entitlement_id, e.count, true, fire_events);
                }
            }
            AnyMessage::AccountEntitlementUpdate(m) => {
                self.upsert_entitlement(false, m.entitlement_id, m.count, false, fire_events)
            }
            AnyMessage::CharacterEntitlementUpdate(m) => {
                self.upsert_entitlement(true, u32::from(m.entitlement_id), m.count, false, fire_events)
            }
            _ => return false,
        }
        true
    }

    /// 0x025E's `records_500`: the character's entitlements, each through `FUN_1403d1e40` as a load.
    pub(crate) fn load_character_entitlements(&self, records: &[openstar_wire::IdValue32]) {
        for r in records {
            self.upsert_entitlement(true, u32::from(r.id), r.value, true, true);
        }
    }

    fn upsert_entitlement(&self, character: bool, id: u32, count: u32, load: bool, fire_events: bool) {
        let before = {
            let mut e = self.entitlements.borrow_mut();
            upsert(if character { &mut e.character } else { &mut e.account }, id, count)
        };
        if !fire_events {
            return;
        }
        let announcement = if !load && before < count { self.unlock_announcement(id) } else { String::new() };
        let info = EventArg::Table(vec![("nEntitlementId", EventArg::Int(id.into())), ("nCount", EventArg::Int(count.into()))]);
        let event = if character { "CharacterEntitlementUpdate" } else { "AccountEntitlementUpdate" };
        self.fire(event, vec![info, EventArg::Str(announcement), EventArg::Bool(load)]);
    }

    /// `FUN_1403d2200`: the announcement for a listed entitlement, empty for a hidden one or one without a row.
    fn unlock_announcement(&self, id: u32) -> String {
        match self.account_item_tables.entitlements.get(&id) {
            Some(row) if row.flags & ENTITLEMENT_HIDDEN == 0 => {
                let format = self.ui_texts.get(&UNLOCK_ANNOUNCEMENT_TEXT).map_or("", String::as_str);
                crate::weasel::format_texts(format, std::slice::from_ref(&row.name))
            }
            _ => String::new(),
        }
    }
}

/// `FUN_1404e41f0` / `FUN_1404e4450`'s fields of `id`'s row, `nCount` added when `count` is given; `None` for no row
/// or a hidden one.
fn entitlement_table(lua: &Lua, units: &Units, id: u32, count: Option<u32>) -> mlua::Result<Option<Table>> {
    let Some(row) = units.account_item_tables.entitlements.get(&id) else { return Ok(None) };
    if row.flags & ENTITLEMENT_HIDDEN != 0 {
        return Ok(None);
    }
    let t = lua.create_table()?;
    t.set("nId", id)?;
    t.set("strName", row.name.as_str())?;
    t.set("strDescription", row.description.as_str())?;
    if let Some(count) = count {
        t.set("nCount", count)?;
    }
    t.set("nMaxCount", row.max_count)?;
    t.set("icon", row.button_icon.as_str())?;
    Ok(Some(t))
}

/// `FUN_1404e41f0` over a held list: the entries with a count and a listed row.
fn entitlement_list(lua: &Lua, units: &Units, list: &[(u32, u32)]) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    for &(id, count) in list {
        if count == 0 {
            continue;
        }
        if let Some(t) = entitlement_table(lua, units, id, Some(count))? {
            out.push(t)?;
        }
    }
    Ok(out)
}

/// The first held entry of `id` in `list`, nil when absent or skipped.
fn entitlement_entry(lua: &Lua, units: &Units, list: &[(u32, u32)], id: u32) -> mlua::Result<Option<Table>> {
    match list.iter().find(|(i, _)| *i == id) {
        Some(&(_, count)) if count != 0 => entitlement_table(lua, units, id, Some(count)),
        _ => Ok(None),
    }
}

/// `AccountItemLib.GetEntitlementCount(id)` (`FUN_1404e4ea0`): [`Units::entitlement_count`], 0 with no store. A
/// non-number id counts as 0.
///
/// `AccountItemLib.GetMaxEntitlementCount(id)` (`FUN_1404e4fb0`): [`Units::max_entitlement_count`], the id read the
/// same way (a number, a numeric string converted, else 0; truncated). The unsigned limit becomes a Lua number, so
/// "no limit" is 4294967295, not -1; with no store (no tables) it is that too.
pub(crate) fn add_entitlement_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetEntitlementCount",
        lua.create_function(|lua, id: mlua::Value| {
            let id = crate::quest_log::number_arg(&id);
            Ok(units(lua).map_or(0, |u| u.entitlement_count(id)))
        })?,
    )?;
    t.set(
        "GetMaxEntitlementCount",
        lua.create_function(|lua, id: mlua::Value| {
            let id = crate::quest_log::number_arg(&id);
            Ok(f64::from(units(lua).map_or(u32::MAX, |u| u.max_entitlement_count(id))))
        })?,
    )?;
    t.set(
        "GetEntitlementInfo",
        lua.create_function(|lua, id: mlua::Value| {
            let id = crate::quest_log::number_arg(&id);
            match units(lua) {
                Some(u) => entitlement_table(lua, &u, id, None),
                None => Ok(None),
            }
        })?,
    )?;
    t.set(
        "GetAccountEntitlements",
        lua.create_function(|lua, ()| match units(lua) {
            Some(u) => entitlement_list(lua, &u, &u.entitlements.borrow().account.clone()),
            None => lua.create_table(),
        })?,
    )?;
    t.set(
        "GetAccountEntitlement",
        lua.create_function(|lua, id: mlua::Value| {
            let id = crate::quest_log::number_arg(&id);
            match units(lua) {
                Some(u) => entitlement_entry(lua, &u, &u.entitlements.borrow().account.clone(), id),
                None => Ok(None),
            }
        })?,
    )?;
    t.set(
        "GetCharacterEntitlements",
        lua.create_function(|lua, ()| match units(lua) {
            Some(u) if u.player().is_some() => entitlement_list(lua, &u, &u.entitlements.borrow().character.clone()),
            _ => lua.create_table(),
        })?,
    )?;
    t.set(
        "GetCharacterEntitlement",
        lua.create_function(|lua, id: mlua::Value| {
            let id = crate::quest_log::number_arg(&id);
            match units(lua) {
                Some(u) if u.player().is_some() => {
                    entitlement_entry(lua, &u, &u.entitlements.borrow().character.clone(), id)
                }
                _ => Ok(None),
            }
        })?,
    )
}
