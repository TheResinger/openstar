//! The account inventory's pending (escrow) items (`*(DAT_140c635f0 + 0x15d0)`): the groups at `mgr + 0x38`
//! that 0x0979 AccountPendingItemsList, 0x0976 AccountPendingItemAdd, 0x0977 AccountPendingItemsClear and 0x097D
//! AccountPendingItemGroupRemove keep, and `AccountItemLib.GetPendingAccountItemGroups` (`FUN_1404e2120`) over
//! them and the `AccountItem.tbl` / `Entitlement.tbl` rows.
//!
//! The bound items (`mgr + 0x68`) come from 0x096D AccountItemList, 0x0975 AccountItemAdd and 0x097C
//! AccountItemRemove, for `AccountItemLib.GetAccountItems` (`FUN_1404e3e10`).
//!
//! Not yet: the entitlements the account and the character hold (0x0973 / 0x0974), the claim cooldowns
//! (`mgr + 0x88`), the ungrouped pending items' own list (`mgr + 0x28`, 0x097E), the instant-event item count
//! (`mgr + 0xcc`) and the unlock flags `FUN_1404e1d10` adds to each item (`bIsPetUnlock`, `bIsMountUnlock`,
//! `bIsDyeUnlock`, `tUnlockSet`).

use std::collections::{HashMap, HashSet};

use mlua::{Lua, Table};
use openstar_wire::{AccountItemRecord, AccountPendingItemRecord, AnyMessage};

use crate::unit::Units;

/// An `AccountItem.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountItemRow {
    /// `flags` (`+0x04`): 1 = cannot be gifted, 2 = redeemable more than once.
    pub flags: u32,
    /// `item2Id` (`+0x08`).
    pub item_id: u32,
    /// `entitlementId` (`+0x0c`).
    pub entitlement_id: u32,
    /// `entitlementCount` (`+0x10`).
    pub entitlement_count: u32,
    /// `entitlementScopeEnum` (`+0x14`): 2 = the account's, else the character's.
    pub entitlement_scope: u32,
    /// `instantEventEnum` (`+0x18`).
    pub instant_event: u32,
    /// `accountCurrencyEnum` (`+0x1c`).
    pub account_currency: u32,
    /// `accountCurrencyAmount` (`+0x20`).
    pub account_currency_amount: u64,
    /// `buttonIcon` (`+0x28`).
    pub button_icon: String,
    /// `prerequisiteId` (`+0x30`).
    pub prerequisite_id: u32,
    /// `accountItemCooldownGroupId` (`+0x34`).
    pub cooldown_group: u32,
}

/// An `Entitlement.tbl` row, its texts resolved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EntitlementRow {
    /// `maxCount`.
    pub max_count: u32,
    /// `flags` (`+0x08`): bit 1 hides it from the UI (`crate::entitlement::ENTITLEMENT_HIDDEN`).
    pub flags: u32,
    /// `localizedTextIdName` (`+0x14`).
    pub name: String,
    /// `localizedTextIdDescription` (`+0x18`).
    pub description: String,
    /// `buttonIcon`.
    pub button_icon: String,
}

/// The tables the account inventory reads, by `ID`.
#[derive(Debug, Clone, Default)]
pub struct AccountItemTables {
    pub items: HashMap<u32, AccountItemRow>,
    pub entitlements: HashMap<u32, EntitlementRow>,
}

/// A group of pending items sharing a `group_id`.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct PendingGroup {
    pub id: String,
    pub items: Vec<AccountPendingItemRecord>,
}

/// The pending items.
#[derive(Debug, Clone, Default)]
pub(crate) struct AccountInventory {
    /// `mgr + 0x38`, in the order the groups were first seen.
    pub groups: Vec<PendingGroup>,
    /// `mgr + 0x28`: the items with no group.
    pub singles: Vec<AccountPendingItemRecord>,
    /// `mgr + 0x08` (a set; its tree at `+0x10`): the guids 0x0976 added this session (`bIsNew`).
    pub new: HashSet<u64>,
    /// `mgr + 0x68`: the bound items, in arrival order.
    pub bound: Vec<AccountItemRecord>,
    /// `mgr + 0x48`: the bound guids 0x0975 added this session (`bIsNew`).
    pub bound_new: HashSet<u64>,
}

impl AccountInventory {
    /// `FUN_140005a90`.
    fn clear(&mut self) {
        self.groups.clear();
        self.singles.clear();
    }

    /// `FUN_140005bf0(mgr, record, is_new)`: into its group (made at the end when new), or the ungrouped list
    /// when `group_id` is empty.
    fn insert(&mut self, item: &AccountPendingItemRecord, is_new: bool) {
        if is_new {
            self.new.insert(item.guid);
        }
        let id = item.group_id.to_string_lossy();
        if id.is_empty() {
            self.singles.push(item.clone());
            return;
        }
        match self.groups.iter_mut().find(|g| g.id == id) {
            Some(g) => g.items.push(item.clone()),
            None => self.groups.push(PendingGroup { id, items: vec![item.clone()] }),
        }
    }

    /// `FUN_1400047c0`: drops the group and its items' new marks.
    fn remove_group(&mut self, id: &str) {
        if let Some(i) = self.groups.iter().position(|g| g.id == id) {
            let g = self.groups.remove(i);
            for item in &g.items {
                self.new.remove(&item.guid);
            }
        }
    }
}

impl Units {
    /// Sets the `AccountItem.tbl` and `Entitlement.tbl` rows.
    pub fn with_account_item_tables(mut self, tables: AccountItemTables) -> Units {
        self.account_item_tables = tables;
        self
    }

    /// `FUN_140006000(mgr, record, from_list)`: a guid already bound is ignored; else the item counts toward its
    /// account currency and, unless it came in 0x096D, is marked new.
    fn bind(&self, inv: &mut AccountInventory, item: &AccountItemRecord, from_list: bool) {
        if inv.bound.iter().any(|b| b.guid == item.guid) {
            return;
        }
        if let Some(row) = self.account_item_tables.items.get(&item.account_item_id) {
            self.wallet.borrow_mut().count_account_item(row.account_currency, true);
        }
        if !from_list {
            inv.bound_new.insert(item.guid);
        }
        inv.bound.push(item.clone());
    }

    /// 0x096D / 0x0975 / 0x097C (`FUN_140004ae0`, `FUN_1400049b0`, `FUN_140004c40`): 0x096D adds to what is
    /// there (the dispatcher `FUN_140003fb0` tail-calls it, nothing clears first). In the world each fires
    /// `AccountInventoryUpdate` then `AccountItemUpdate`; **PROVISIONAL**: before it the events are not queued.
    pub(crate) fn apply_bound_items(&self, msg: &AnyMessage, fire_events: bool) -> bool {
        {
            let mut inv = self.account_inventory.borrow_mut();
            match msg {
                AnyMessage::AccountItemList(m) => {
                    for item in &m.items {
                        self.bind(&mut inv, item, true);
                    }
                }
                AnyMessage::AccountItemAdd(m) => self.bind(&mut inv, &m.item, false),
                AnyMessage::AccountItemRemove(m) => {
                    inv.bound_new.remove(&m.guid);
                    let Some(i) = inv.bound.iter().position(|b| b.guid == m.guid) else { return true };
                    let item = inv.bound.remove(i);
                    if let Some(row) = self.account_item_tables.items.get(&item.account_item_id) {
                        self.wallet.borrow_mut().count_account_item(row.account_currency, false);
                    }
                }
                _ => return false,
            }
        }
        if fire_events {
            self.fire("AccountInventoryUpdate", Vec::new());
            self.fire("AccountItemUpdate", Vec::new());
        }
        true
    }

    /// 0x0979 / 0x0976 / 0x0977 / 0x097D (`FUN_140003fb0`). Returns whether `msg` was one. In the world each fires
    /// `AccountPendingItemsUpdate` then `AccountItemUpdate`; **PROVISIONAL**: before it (`fire_events` false) the
    /// events are not queued, as for 0x097F, since no world addon is there to hear them.
    pub(crate) fn apply_account_inventory(&self, msg: &AnyMessage, fire_events: bool) -> bool {
        {
            let mut inv = self.account_inventory.borrow_mut();
            match msg {
                // FUN_140004540: replaces everything, nothing marked new.
                AnyMessage::AccountPendingItemsList(m) => {
                    inv.clear();
                    for item in &m.items {
                        inv.insert(item, false);
                    }
                }
                // FUN_140004470.
                AnyMessage::AccountPendingItemAdd(m) => inv.insert(&m.item, true),
                AnyMessage::AccountPendingItemsClear(_) => inv.clear(),
                AnyMessage::AccountPendingItemGroupRemove(m) => inv.remove_group(&m.group_id.to_string_lossy()),
                _ => {
                    drop(inv);
                    return self.apply_bound_items(msg, fire_events);
                }
            }
        }
        if fire_events {
            self.fire("AccountPendingItemsUpdate", Vec::new());
            self.fire("AccountItemUpdate", Vec::new());
        }
        true
    }
}

/// `GetPendingAccountItemGroups` (`FUN_1404e2120`): an array of `{index, items, canGift, canReturn, canClaim,
/// icon, giftReturnTimeRemaining?}`. `now` is the UTC `FILETIME` (`GetSystemTimeAsFileTime`), when the host has a
/// clock.
///
/// An item's `Item2` row comes as `item` (`Game.ItemData`) to a caller in the in-game UI's Lua state
/// (`world + 0x7340`, as `GameLib.SetWorldTooltipContainer` also checks), which every caller here is once in the
/// world, and as `staticItem = {name, icon}` before it. The bound items are not kept yet, so a multi-redeem item never
/// counts as bound.
pub(crate) fn pending_groups(lua: &Lua, units: &Units, now: Option<u64>) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let inv = units.account_inventory.borrow();
    let tables = &units.account_item_tables;
    let items = crate::item::data(lua);
    let in_world = units.player().is_some();
    // `FUN_1403d2140(player, 0x31)`: the character's count of entitlement 0x31, which blocks gifting.
    let held = |entitlement: u32| units.entitlement_count(entitlement);
    for (gi, group) in inv.groups.iter().enumerate() {
        let g = lua.create_table()?;
        g.set("index", gi as i64 + 1)?;
        let list = lua.create_table()?;
        let mut can_gift = true;
        let mut can_return = false;
        let mut can_claim = false;
        let mut blocks_claim = false;
        let mut icon = String::new();
        let mut deadline = u64::MAX;
        for rec in &group.items {
            let Some(row) = tables.items.get(&rec.account_item_id) else { continue };
            can_gift = can_gift
                && in_world
                && row.flags & 1 == 0
                && rec.can_return_flag == 0
                && rec.purchase_currency_type != 6
                && held(0x31) == 0;
            can_return = can_return || rec.can_return_flag != 0;
            if icon.is_empty() {
                icon = row.button_icon.clone();
            }
            // Every item from the first returnable one on counts toward the deadline.
            if can_return {
                deadline = deadline.min(rec.gift_return_deadline_filetime);
            }
            let t = lua.create_table()?;
            if row.item_id != 0 {
                if let Some(def) = items.items.get(&row.item_id) {
                    if in_world {
                        t.set("item", crate::item::LuaItem::Data(row.item_id))?;
                    } else {
                        let s = lua.create_table()?;
                        s.set("name", items.text(def.name_text))?;
                        s.set("icon", def.icon.as_str())?;
                        t.set("staticItem", s)?;
                    }
                }
                let multi = row.flags & 2 != 0;
                t.set("multiRedeem", multi)?;
                // A multi-redeem item already bound (`mgr + 0x68`) cannot be claimed again; none are kept yet.
                can_claim = true;
            }
            if row.entitlement_id != 0 {
                if let Some(e) = tables.entitlements.get(&row.entitlement_id) {
                    let et = lua.create_table()?;
                    et.set("name", e.name.as_str())?;
                    et.set("description", e.description.as_str())?;
                    et.set("count", row.entitlement_count)?;
                    et.set("maxCount", e.max_count)?;
                    et.set("icon", e.button_icon.as_str())?;
                    t.set("entitlement", et)?;
                    // Scope 2 counts the account's (`mgr + 0x98`), else the combined count in the world
                    // (`FUN_1403d2140`) and none before it.
                    let count = if row.entitlement_scope == 2 {
                        units.account_entitlement(row.entitlement_id)
                    } else if in_world {
                        held(row.entitlement_id)
                    } else {
                        0
                    };
                    if count < e.max_count {
                        can_claim = true;
                    }
                }
            }
            if row.instant_event != 0 {
                let ev = lua.create_table()?;
                ev.set("eventEnum", row.instant_event)?;
                t.set("instantEvent", ev)?;
                can_claim = true;
            }
            if row.account_currency != 0 {
                let c = lua.create_table()?;
                c.set("accountCurrencyEnum", row.account_currency)?;
                c.set(
                    "monCurrency",
                    crate::money::Money::account(row.account_currency as i32, row.account_currency_amount as i64),
                )?;
                t.set("accountCurrency", c)?;
                can_claim = true;
            }
            // CREDD (account currency 5) and AccountItem 0x16 cannot be claimed while entitlement 0x31 is held.
            if row.account_currency == 5 || rec.account_item_id == 0x16 {
                blocks_claim = true;
            }
            t.set("bIsNew", inv.new.contains(&rec.guid))?;
            list.push(t)?;
        }
        if blocks_claim && in_world && held(0x31) != 0 {
            can_claim = false;
        }
        g.set("items", list)?;
        g.set("canGift", can_gift)?;
        g.set("canReturn", can_return)?;
        g.set("canClaim", can_claim)?;
        g.set("icon", icon)?;
        if deadline != u64::MAX {
            if let Some(now) = now {
                // `(uint)((deadline - now) / 10^7)`, signed division, not clamped.
                let secs = (deadline as i64).wrapping_sub(now as i64) / 10_000_000;
                g.set("giftReturnTimeRemaining", secs as u32)?;
            }
        }
        out.push(g)?;
    }
    Ok(out)
}

/// `GetAccountItems` (`FUN_1404e3e10`): `{}` outside the world, else the bound items whose row has no account
/// currency, each `{index, ...FUN_1404e34b0's fields, bIsNew}`; `index` is the item's place among all the bound
/// items, from 1.
pub(crate) fn account_items(lua: &Lua, units: &Units) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    if units.player().is_none() {
        return Ok(out);
    }
    let inv = units.account_inventory.borrow();
    for (i, rec) in inv.bound.iter().enumerate() {
        let Some(row) = units.account_item_tables.items.get(&rec.account_item_id) else { continue };
        if row.account_currency != 0 {
            continue;
        }
        let t = lua.create_table()?;
        t.set("index", i as i64 + 1)?;
        account_item_fields(lua, units, &t, row)?;
        t.set("bIsNew", inv.bound_new.contains(&rec.guid))?;
        out.push(t)?;
    }
    Ok(out)
}

/// `FUN_1404e34b0`: a bound item's fields from its `AccountItem.tbl` row.
///
/// **PROVISIONAL**: the prerequisite (`prereqId`, checked by the prerequisite
/// system in the world) always passes, an item whose `Item2` row names an unlock (`+0x1d8`, `FUN_140452750`) is
/// not checked, and the claim cooldown is 0.
pub(crate) fn account_item_fields(lua: &Lua, units: &Units, t: &Table, row: &AccountItemRow) -> mlua::Result<()> {
    t.set("multiRedeem", row.flags & 2 != 0)?;
    let mut can_claim = true;
    if row.item_id != 0 && crate::item::data(lua).items.contains_key(&row.item_id) {
        t.set("item", crate::item::LuaItem::Data(row.item_id))?;
    }
    if row.entitlement_id != 0 {
        if let Some(e) = units.account_item_tables.entitlements.get(&row.entitlement_id) {
            let et = lua.create_table()?;
            et.set("name", e.name.as_str())?;
            et.set("description", e.description.as_str())?;
            et.set("count", row.entitlement_count)?;
            et.set("maxCount", e.max_count)?;
            et.set("icon", e.button_icon.as_str())?;
            t.set("entitlement", et)?;
            // The account's count before the world (`mgr + 0x98`), the character's in it.
            let held = units.entitlement_count(row.entitlement_id);
            if e.max_count <= held {
                can_claim = false;
            }
        }
    }
    if row.instant_event != 0 {
        let ev = lua.create_table()?;
        ev.set("eventEnum", row.instant_event)?;
        t.set("instantEvent", ev)?;
        can_claim = false;
    }
    if row.account_currency != 0 {
        t.set(
            "monCurrency",
            crate::money::Money::account(row.account_currency as i32, row.account_currency_amount as i64),
        )?;
    }
    // `mgr + 0x88`: the cooldown group's end less the current time, at least 0.
    let cooldown = 0u32;
    t.set("cooldown", cooldown)?;
    t.set("canClaim", can_claim && cooldown == 0)?;
    t.set("prereqId", row.prerequisite_id)?;
    t.set("icon", row.button_icon.as_str())?;
    Ok(())
}

/// Adds `GameLib.OpenAccountInventory` (`FUN_1407086c0`): with a world, `FUN_1403fa490(world, 0)` fires
/// `OpenStore` (after switching the input mode to 0xcd and logging a telemetry record, which are not kept here),
/// then `AccountInventoryWindowShow` fires; both with no arguments and at once (`FUN_1400ea400` calls each handler
/// as it goes). It returns nothing.
///
/// The stock `AccountInventory` addon answers `AccountInventoryWindowShow` by calling this again, so the call
/// recurses: in the client until its Lua stack check fails, here until the host's dispatch depth limit
/// (`host::MAX_FIRE_DEPTH`, **PROVISIONAL**) drops the innermost fire.
pub(crate) fn add_account_inventory_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "OpenAccountInventory",
        lua.create_function(|lua, ()| {
            if crate::unit::units(lua).is_some() {
                let host = crate::host::host(lua);
                host.fire(lua, "OpenStore", &mlua::MultiValue::new());
                host.fire(lua, "AccountInventoryWindowShow", &mlua::MultiValue::new());
            }
            Ok(())
        })?,
    )?;
    // GameLib.OpenStore (FUN_140708680 -> FUN_1403fa490): with a world, `OpenStore` fires with no arguments through
    // the client's Lua event dispatch (FUN_1400ea3e0), at once; it returns nothing. PROVISIONAL / left out: the UI
    // sound 0xcd it plays, the telemetry record (FUN_140400a20, type 0x23 id 499) and the UI state change
    // (FUN_140048100(world, *(world + 0x7fe0), 3)). `storefront` reads FUN_1403fa490 as firing the event in the
    // store's own Lua state (`world + 0x7fe0`); here it reaches the in-game addons, as for OpenAccountInventory.
    t.set(
        "OpenStore",
        lua.create_function(|lua, ()| {
            if crate::unit::units(lua).is_some() {
                crate::host::host(lua).fire(lua, "OpenStore", &mlua::MultiValue::new());
            }
            Ok(())
        })?,
    )
}
