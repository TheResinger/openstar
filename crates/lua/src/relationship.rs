//! `GameLib.SearchRelationshipStatusByCharacterName(strName)` (`FUN_1406f9fe0`): every relationship the player has
//! with the character called `strName`, names compared case-insensitively (`FUN_14018e2c0`,
//! [`crate::chat_text::fold`]). The argument is read as a string when it is not nil, "" otherwise. The table has:
//!
//! - `tAccountFriend`: for each account friend (`world + 0x6ab0`), newest first, one of whose online characters
//!   (`+0x68`, name at `+0x30`) has the name, `FUN_1405dc440`'s table ([`AccountFriend::fields`], as
//!   `FriendshipLib.GetAccountList` gives it). A later matching friend overwrites an earlier one.
//! - `tFriend`: the first character friend (`world + 0x6a90`, name `+0xc`) with the name, `FUN_1405dab80`'s table
//!   ([`Friend::fields`]).
//! - `tNeighbor`: the first housing neighbor (`DAT_140c659f0 + 0x1f0`, name `+0xc`) with the name, `FUN_1404b4e40`'s
//!   table (`HousingLib.GetNeighborList`'s entry).
//! - `nPartyIndex`: the primary group member's position (`FUN_140605380`, in `GroupLib.GetGroupMember`'s order)
//!   plus 1, when there is a primary group and a member with the name.
//!
//! **PROVISIONAL:** `tSuggested` (the suggested friends at `world + 0x6aa8`, `FUN_1405dbaa0`) is never set: the
//! suggested list is not kept ([`crate::friendship`]). The character friends' and neighbors' names are not resolved
//! yet (both stay ""), so `tFriend` and `tNeighbor` only match an empty name.

use mlua::{Lua, Table, Value};

use crate::chat_text::fold;
use crate::friendship::{AccountFriend, Friend};
use crate::group::member_at;
use crate::unit::{units, Units};

/// `FUN_140605380`: the 0-based position of the primary group's member called `name` (already folded).
fn party_index(u: &Units, name: &str) -> Option<i64> {
    let groups = u.groups();
    let g = groups.primary.as_ref()?;
    (0..g.members.len() as i64).find(|&n| member_at(g, groups.me, n).is_some_and(|(_, m, _)| fold(&m.name) == name))
}

fn search(lua: &Lua, u: &Units, name: &str) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let name = fold(name);
    let account = {
        let f = u.friendships.borrow();
        f.accounts
            .iter()
            .rev()
            .find(|a| a.characters.iter().any(|c| fold(&c.name) == name))
            .map(|a: &AccountFriend| a.fields(u))
    };
    if let Some(fields) = account {
        out.set("tAccountFriend", crate::ui_event::EventArg::Table(fields).into_value(lua)?)?;
    }
    let friend = u.friendships.borrow().friends.iter().find(|f| fold(&f.name) == name).map(Friend::fields);
    if let Some(fields) = friend {
        out.set("tFriend", crate::ui_event::EventArg::Table(fields).into_value(lua)?)?;
    }
    let neighbor = u.housing_neighbors.borrow().list.iter().find(|n| fold(&n.name) == name).cloned();
    if let Some(n) = neighbor {
        out.set("tNeighbor", crate::housing::neighbor_table(lua, u, &n)?)?;
    }
    if let Some(n) = party_index(u, &name) {
        out.set("nPartyIndex", n + 1)?;
    }
    Ok(out)
}

pub(crate) fn add_relationship_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_1406f9fe0 (module docs); an empty table with no store attached.
    t.set(
        "SearchRelationshipStatusByCharacterName",
        lua.create_function(|lua, name: Value| {
            let name = match name {
                Value::Nil => String::new(),
                v => crate::chat::check_string(lua, v, 1, "SearchRelationshipStatusByCharacterName")?,
            };
            match units(lua) {
                Some(u) => search(lua, &u, &name),
                None => lua.create_table(),
            }
        })?,
    )?;
    Ok(())
}
