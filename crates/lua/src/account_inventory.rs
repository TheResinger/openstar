//! The account inventory's pending (escrow) items (`*(DAT_140c635f0 + 0x15d0)`): the groups at `mgr + 0x38`
//! that 0x0979 AccountPendingItemsList, 0x0976 AccountPendingItemAdd, 0x0977 AccountPendingItemsClear and 0x097D
//! AccountPendingItemGroupRemove keep, and `AccountItemLib.GetPendingAccountItemGroups` (`FUN_1404e2120`) over
//! them and the `AccountItem.tbl` / `Entitlement.tbl` rows.
//!
//! Not yet: the bound account items (`mgr + 0x68`, 0x096D / 0x0975 / 0x097C), the entitlements the account and
//! the character hold (0x0973 / 0x0974), the ungrouped pending items' own list (`mgr + 0x28`, 0x097E) and the
//! unlock flags `FUN_1404e1d10` adds to each item (`bIsPetUnlock`, `bIsMountUnlock`, `bIsDyeUnlock`, `tUnlockSet`).

use std::collections::{HashMap, HashSet};

use mlua::{Lua, Table};
use openstar_wire::{AccountPendingItemRecord, AnyMessage};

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
}

/// An `Entitlement.tbl` row, its texts resolved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EntitlementRow {
    /// `maxCount`.
    pub max_count: u32,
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
    /// `mgr + 0x10`: the guids 0x0976 added this session (`bIsNew`).
    pub new: HashSet<u64>,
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
                _ => return false,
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
/// **PROVISIONAL**: every caller is treated as unprivileged, so an item's `Item2` row comes as
/// `staticItem = {name, icon}`; the client gives the addon at `world + 0x7340` (the protected AccountInventory) an
/// `item` (`Game.ItemData`) instead. The bound items and held entitlements are not kept yet, so a multi-redeem
/// item never counts as bound and every entitlement count is 0.
pub(crate) fn pending_groups(lua: &Lua, units: &Units, now: Option<u64>) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let inv = units.account_inventory.borrow();
    let tables = &units.account_item_tables;
    let items = crate::item::data(lua);
    let in_world = units.player().is_some();
    // `FUN_1403d2140(player, 0x31)`: the character's count of entitlement 0x31, which blocks gifting.
    let held = |_entitlement: u32| 0u32;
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
                    let s = lua.create_table()?;
                    s.set("name", items.text(def.name_text))?;
                    s.set("icon", def.icon.as_str())?;
                    t.set("staticItem", s)?;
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
                    // Scope 2 counts the account's (`mgr + 0x98`), else the character's.
                    if held(row.entitlement_id) < e.max_count {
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
