//! `PathMission` (preloaded, `FUN_140679e50`) and `P2PTrading` (preloaded, `FUN_14074be90`): the two libraries
//! `TargetFrame` requires beside `Unit`, and the player-to-player trade behind the second.
//!
//! `PathMission.is` recognises the `Game.PathMission` objects of [`crate::path_episode`].
//!
//! The open player-to-player trade is the 0x40-byte object at `world + 0x6718` ([`Trade`]): the initiator's unit id
//! (`+0x00`) and commit flag (`+0x04`), the target's (`+0x08`, `+0x0c`), whether the invite was accepted (`+0x10`),
//! the offered items (`+0x18`, 0x50-byte entries holding the 0x018E body as sent) and the two sides' money
//! (`+0x28`, `+0x30`). Every getter takes the player as the initiator when `+0x00` is the player's unit id.
//!
//! - 0x0193 P2PTradeInvite (`FUN_1403a6e60`) creates it for the inviter and fires `P2PTradeInvite(unitInviter)`, or,
//!   when the inviter is not a known unit or a trade is already open, answers with 0x0191 P2PTradeDeclineInvite
//!   instead (`spec/protocol/0x0193-P2PTradeInvite.md`). The trade it creates has the inviter at `+0x00` and the
//!   player, the invitee, as the target at `+0x08`.
//! - 0x0196 P2PTradeResult (`FUN_1403a6fa0`) first applies its code: 3 sets `accepted`, 6 / 7 set / clear the
//!   initiator's commit flag, 8 / 9 the target's. Then it fires `P2PTradeResult(eResult)`, and with `cancel_trade`
//!   also `P2PCancelTrade(eResult)` and destroys the trade (`spec/protocol/0x0196-P2PTradeResult.md`). **Not
//!   built:** code 11's recent-player entry (`FUN_1405e2530(world + 0x6838, ..)`) and chat line, and the other
//!   codes' system chat lines.
//! - 0x018E P2PTradeItemAdded (inline at `0x1403eca70`), 0x0195 P2PTradeItemRemoved (`FUN_1403a6f10`) and 0x0198
//!   P2PTradeMoneyChange (inline at `0x1403ecad4`) change the trade only once it is accepted and while the two
//!   sides are not both committed; then they clear both commit flags and push the entry (`FUN_140718bd0`), erase
//!   the first entry of that `item_unique_id` (`FUN_14079ad50`; **PROVISIONAL:** the others keep their order), or
//!   set the money of the side whose unit id (`+0x00` / `+0x08`) the message names (the flags are cleared even
//!   when it names neither). Each fires `P2PTradeChange()` whenever a trade exists, applied or not.
//!
//! The natives:
//!
//! - `IsTrading` (`0x14074ac90`) is whether the trade exists. `CancelTrade` (`FUN_14074bb60`) sends 0x018F
//!   P2PTradeCancel whether or not a trade is open, and returns 1.
//! - `DeclineInvite` (`FUN_14074aed0`): false with no trade, or when its initiator is the player's own unit (the
//!   player's own trade, not an invite); otherwise it sends the empty 0x0191 and returns true. **PROVISIONAL:**
//!   whether the client also destroys the trade then is not established; it is left until the server's 0x0196
//!   answers (`PlayerDeclinedInvite`, `cancel_trade = 1`).
//! - `CanInitiateTrade(unit)` (`FUN_14074acc0`) gives a `P2PTradeError`: 3 unless the unit is a known player (kind
//!   20); 19 when the `Trading` reward property (14) is 0 (`FUN_1403a6930`); then `FUN_1403ad990` with the local
//!   player (2 without one): 4 when a trade is open, else `FUN_1403ada10`: 7 when the player rides a unit of kind
//!   9 or 3 (`unit + 0xc0`) or the target one of kind 9 or 3; 8 when the gap between them (distance less both
//!   radii) is above 6; 10 when either is in combat (`+0x2ac`); 11 when either is dead (`+0x250`); else 0.
//!   **PROVISIONAL:** other units' positions and radii are not kept, so the range check passes for any target.
//! - `InitiateTrade(unit)` (`FUN_14074ada0` -> `FUN_1403a6a40`) gives the same error; on 0 it creates the trade
//!   with the player as initiator and the unit as target (1 if either id is 0), sends 0x0192 P2PTradeInitiate and
//!   gives 0. **PROVISIONAL:** the call to `FUN_1405598d0(world + 0x70b0)` before the send is not known and skipped.
//! - `AcceptInvite()` (`FUN_14074ae30`): with a trade the player did not start and the `Trading` property set, sends
//!   0x018C P2PTradeAcceptInvite and returns true (the same unknown `FUN_1405598d0` call is skipped); else false.
//! - `AddItem(itemLoc)` (`FUN_14074af50`): the item at bag `itemLoc >> 8 & 0xff`, slot `itemLoc & 0xff` of the
//!   locations `FUN_1403ac780` looks in (0, 1, 2, 10, 5, 8, 9). With a trade, that item and a partner unit,
//!   `FUN_1403adc30` gives 0x11 for an item that cannot be traded to the partner, 0xd when one of the player's
//!   entries already has its `item_unique_id`, 0x15 when the player has 8 entries, else 0, and 0 sends 0x018D
//!   P2PTradeAddItem. It returns true whenever the trade and the item exist (every code is >= 0 and the binary
//!   returns `result >= 0`). **PROVISIONAL:** the tradeable test is a vcall (`+0x68`) not read; an item whose
//!   soulbound flag (bit 0) is set is taken as untradeable.
//! - `RemoveItem(nId)` (`FUN_14074b020` -> `FUN_1403a6c50`): the player's own entry with that `trade_slot_id` is
//!   asked out with 0x0194 P2PTradeRemoveItem (its `item_unique_id`); true when sent.
//! - `SetMoney(amount)` (`FUN_14074b0c0` -> `FUN_1403a6ce0`, the amount read as a u32): with a trade, the player's
//!   current offer is kept as it is (true, nothing sent); more than the player's credits (`world + 0x15f8`), or,
//!   when the `MoneyTradeLimit` reward property is set (`FUN_1403b5040`), more than the trade allowance
//!   (`world + 0x1670`), is refused; so is a trade whose partner is not a known unit; else 0x0197 P2PTradeSetMoney
//!   is sent. **PROVISIONAL:** the refusals return false (the binary returns `result >= 0`; their codes were not
//!   read), and the partner faction check (`+0x1a0` of two kind 0x14 / 0x17 units) is skipped.
//! - `UnCommit()` (`FUN_14074b160`): with a trade, sends 0x0190 P2PTradeCommitToggle and returns true.
//!   [`Units::commit_trade`] is the trade window's `CommitTrade` (`FUN_1403a6e00`): 0x0190 then `P2PTradeCommit()`.
//!   **Not yet** wired to a window. **PROVISIONAL:** `spec/protocol/0x0190-P2PTradeCommitToggle.md` gives 0x0190 a
//!   0-bit payload, so the commit / uncommit flag the senders pass is not on the wire.
//! - `GetTradeItems()` (`FUN_14074b8d0`): `{ [i] = { nId, bIsMine, bIsMoney = false, nQuantity, nItemId,
//!   itemTrading } }` (`FUN_14074b1d0`), `itemTrading` an `Item2` row with its stack count when the row exists.
//!   **PROVISIONAL:** the entry's packed dye, rune and random-property fields are not given to the item.
//! - `GetMyTradeMoney()` / `GetPartnerTradeMoney()` (`FUN_14074b9c0` / `FUN_14074ba90`): a credits `Game.Money` of
//!   the side's money, 0 with no trade.
//! - `AmICommitted()` / `IsPartnerCommitted()` (`0x14074bc10` / `0x14074bbb0`): the side's commit flag, false with no
//!   trade or no player.
//!
//! `PrepareInfractionReport` (`FUN_14074bc70`) builds a report on the trade's initiator (`incident_report`).

use mlua::{Lua, Table, Value};

use crate::item::LuaItem;
use crate::module::ApiModule;
use crate::money::{to_int, Money};
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, LuaUnit, Units};

/// The open trade (`world + 0x6718`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Trade {
    /// `+0x00`: the unit id of the player who started it.
    pub initiator: u32,
    /// `+0x04`: whether the initiator has committed.
    pub initiator_committed: bool,
    /// `+0x08`: the unit id of the player invited.
    pub target: u32,
    /// `+0x0c`: whether the target has committed.
    pub target_committed: bool,
    /// `+0x10`: set by 0x0196 result 3 (`PlayerAcceptedInvite`).
    pub accepted: bool,
    /// `+0x18`: the offered items, each the 0x018E body as sent.
    pub items: Vec<openstar_wire::P2PTradeItemAdded>,
    /// `+0x28`: the initiator's money.
    pub initiator_money: u64,
    /// `+0x30`: the target's money.
    pub target_money: u64,
}

impl Trade {
    /// The guard of 0x018E, 0x0195 and 0x0198: accepted, and not both sides committed.
    fn open_to_change(&self) -> bool {
        self.accepted && !(self.initiator_committed && self.target_committed)
    }
}

/// The location kinds `FUN_1403ac780` looks an item up in.
const TRADE_ITEM_LOCATIONS: [u16; 7] = [0, 1, 2, 10, 5, 8, 9];
/// `FUN_1403adc30`'s codes.
const ITEM_NOT_TRADEABLE: u32 = 0x11;
const ITEM_ALREADY_OFFERED: u32 = 0xd;
const TOO_MANY_ITEMS: u32 = 0x15;
/// The most entries one side may offer (`FUN_1403adc30`: more than 7 fails).
const MAX_ITEMS: usize = 8;

impl Units {
    /// The open trade, if any.
    pub fn trade(&self) -> Option<Trade> {
        self.trade.borrow().clone()
    }

    /// Whether the player started the open trade (`trade[0]` is the player's unit id).
    fn is_initiator(&self, trade: &Trade) -> bool {
        self.player() == Some(trade.initiator)
    }

    /// 0x0193 P2PTradeInvite (`FUN_1403a6e60`).
    pub(crate) fn trade_invite(&self, initiator: u32) {
        if self.trade.borrow().is_some() || self.get(initiator).is_none() {
            self.push_request(ClientRequest::DeclineTrade(openstar_wire::P2PTradeDeclineInvite {}));
            return;
        }
        // The invitee is the target: `[2]` = the player's unit id, `[0]` = the inviter.
        let target = self.player().unwrap_or(0);
        *self.trade.borrow_mut() = Some(Trade { initiator, target, ..Trade::default() });
        self.fire("P2PTradeInvite", vec![EventArg::Unit(initiator)]);
    }

    /// 0x0196 P2PTradeResult (`FUN_1403a6fa0`).
    pub(crate) fn trade_result(&self, result: u8, cancel: bool) {
        if let Some(t) = self.trade.borrow_mut().as_mut() {
            match result {
                3 => t.accepted = true,
                6 => t.initiator_committed = true,
                7 => t.initiator_committed = false,
                8 => t.target_committed = true,
                9 => t.target_committed = false,
                _ => {}
            }
        }
        self.fire("P2PTradeResult", vec![EventArg::Int(result.into())]);
        if cancel {
            *self.trade.borrow_mut() = None;
            self.fire("P2PCancelTrade", vec![EventArg::Int(result.into())]);
        }
    }

    /// Runs `f` on the trade when it is open to change (accepted, not both committed), after clearing both commit
    /// flags; then fires `P2PTradeChange()` if a trade exists. The shape of 0x018E, 0x0195 and 0x0198.
    fn change_trade(&self, f: impl FnOnce(&mut Trade)) {
        let exists = {
            let mut trade = self.trade.borrow_mut();
            if let Some(t) = trade.as_mut().filter(|t| t.open_to_change()) {
                t.initiator_committed = false;
                t.target_committed = false;
                f(t);
            }
            trade.is_some()
        };
        if exists {
            self.fire("P2PTradeChange", Vec::new());
        }
    }

    /// 0x018E P2PTradeItemAdded (inline at `0x1403eca70`; `FUN_140718bd0` pushes the entry).
    pub(crate) fn trade_item_added(&self, m: &openstar_wire::P2PTradeItemAdded) {
        self.change_trade(|t| t.items.push(m.clone()));
    }

    /// 0x0195 P2PTradeItemRemoved (`FUN_1403a6f10`; `FUN_14079ad50` erases the first match).
    pub(crate) fn trade_item_removed(&self, item_unique_id: u64) {
        self.change_trade(|t| {
            if let Some(i) = t.items.iter().position(|e| e.item_unique_id == item_unique_id) {
                t.items.remove(i);
            }
        });
    }

    /// 0x0198 P2PTradeMoneyChange (inline at `0x1403ecad4`).
    pub(crate) fn trade_money_change(&self, unit_id: u32, amount: u64) {
        self.change_trade(|t| {
            if unit_id == t.initiator {
                t.initiator_money = amount;
            } else if unit_id == t.target {
                t.target_money = amount;
            }
        });
    }

    /// `P2PTrading.DeclineInvite()` (`FUN_14074aed0`, module docs).
    pub fn decline_trade_invite(&self) -> bool {
        let Some(initiator) = self.trade.borrow().as_ref().map(|t| t.initiator) else { return false };
        if self.player() == Some(initiator) {
            return false;
        }
        self.push_request(ClientRequest::DeclineTrade(openstar_wire::P2PTradeDeclineInvite {}));
        true
    }

    /// `P2PTrading.CanInitiateTrade(unit)` (`FUN_14074acc0`) for a unit id, `None` for an argument that is no unit.
    pub fn can_initiate_trade(&self, target: Option<u32>) -> u32 {
        let Some(target) = target.filter(|&id| self.get(id).is_some_and(|t| t.kind == 20)) else {
            return INVALID_TARGET;
        };
        if self.reward_property_int(crate::reward_property::TRADING, 0) == 0 {
            return NO_TRADING_RIGHTS;
        }
        let Some(player) = self.player().filter(|&id| self.get(id).is_some()) else { return NO_PLAYER };
        if self.trade.borrow().is_some() {
            return ALREADY_TRADING;
        }
        trade_check(self, player, target)
    }

    /// `P2PTrading.InitiateTrade(unit)` (`FUN_14074ada0` -> `FUN_1403a6a40`, module docs).
    pub fn initiate_trade(&self, target: Option<u32>) -> u32 {
        let error = self.can_initiate_trade(target);
        let (Some(player), Some(target)) = (self.player(), target) else { return error };
        if error != 0 {
            return error;
        }
        *self.trade.borrow_mut() = Some(Trade { initiator: player, target, ..Trade::default() });
        if player == 0 || target == 0 {
            return 1;
        }
        // PROVISIONAL: FUN_1405598d0(world + 0x70b0) is called here; what it does is not known.
        self.push_request(ClientRequest::InitiateTrade(openstar_wire::P2PTradeInitiate { target_unit_id: target }));
        0
    }

    /// `P2PTrading.AcceptInvite()` (`FUN_14074ae30`).
    pub fn accept_trade_invite(&self) -> bool {
        let Some(initiator) = self.trade.borrow().as_ref().map(|t| t.initiator) else { return false };
        if self.player() == Some(initiator) || self.reward_property_int(crate::reward_property::TRADING, 0) == 0 {
            return false;
        }
        // PROVISIONAL: the same unknown FUN_1405598d0 call is skipped.
        self.push_request(ClientRequest::AcceptTrade(openstar_wire::P2PTradeAcceptInvite {}));
        true
    }

    /// `P2PTrading.AddItem(itemLoc)` (`FUN_14074af50`): `FUN_1403adc30`'s code, or `None` with no trade or no item
    /// at that location. 0 sent 0x018D. The partner not resolving gives `Some` with nothing sent.
    pub fn add_trade_item(&self, item_loc: u32) -> Option<u32> {
        let trade = self.trade()?;
        let (bag, slot) = ((item_loc >> 8 & 0xff) as u16, item_loc & 0xff);
        let item = TRADE_ITEM_LOCATIONS.contains(&bag).then(|| self.item_at(bag, slot)).flatten()?;
        let player = self.player();
        let partner = if self.is_initiator(&trade) { trade.target } else { trade.initiator };
        if self.get(partner).is_none() {
            // PROVISIONAL: the binary's result for an unknown partner is not read; it is taken as nothing sent.
            return Some(ITEM_NOT_TRADEABLE);
        }
        let mine: Vec<_> = trade.items.iter().filter(|e| Some(e.owner_unit_id) == player).collect();
        // PROVISIONAL: the vcall `+0x68` is taken as "not soulbound" (ItemInstance::flags bit 0).
        let code = if item.flags & 1 != 0 {
            ITEM_NOT_TRADEABLE
        } else if mine.iter().any(|e| e.item_unique_id == item.guid) {
            ITEM_ALREADY_OFFERED
        } else if mine.len() >= MAX_ITEMS {
            TOO_MANY_ITEMS
        } else {
            0
        };
        if code == 0 {
            let m = openstar_wire::P2PTradeAddItem { item_unique_id: item.guid };
            self.push_request(ClientRequest::AddTradeItem(m));
        }
        Some(code)
    }

    /// `P2PTrading.RemoveItem(nId)` (`FUN_14074b020` -> `FUN_1403a6c50`): whether 0x0194 was sent.
    pub fn remove_trade_item(&self, trade_slot_id: u32) -> bool {
        let player = self.player();
        let unique = self.trade.borrow().as_ref().and_then(|t| {
            t.items
                .iter()
                .find(|e| e.trade_slot_id == trade_slot_id && Some(e.owner_unit_id) == player)
                .map(|e| e.item_unique_id)
        });
        let Some(item_unique_id) = unique else { return false };
        self.push_request(ClientRequest::RemoveTradeItem(openstar_wire::P2PTradeRemoveItem { item_unique_id }));
        true
    }

    /// `P2PTrading.SetMoney(amount)` (`FUN_14074b0c0` -> `FUN_1403a6ce0`, module docs).
    pub fn set_trade_money(&self, amount: u32) -> bool {
        let Some(trade) = self.trade() else { return false };
        let amount = u64::from(amount);
        let current = match self.player() {
            Some(p) if p == trade.initiator => trade.initiator_money,
            Some(p) if p == trade.target => trade.target_money,
            _ => 0,
        };
        if amount == current {
            return true;
        }
        let wallet = self.wallet();
        if amount > wallet.currency(crate::money::currency_type::CREDITS) {
            return false;
        }
        // FUN_1403b5040: the `MoneyTradeLimit` reward property (as `GameLib.GetMoneyTradeLimit`).
        if self.reward_property_int(crate::reward_property::MONEY_TRADE_LIMIT, 0) != 0 && amount > wallet.trade_limit {
            return false;
        }
        let partner = if self.is_initiator(&trade) { trade.target } else { trade.initiator };
        if self.get(partner).is_none() {
            return false;
        }
        // PROVISIONAL: the `+0x1a0` comparison of two kind 0x14 / 0x17 units is skipped.
        self.push_request(ClientRequest::SetTradeMoney(openstar_wire::P2PTradeSetMoney { amount_copper: amount }));
        true
    }

    /// `P2PTrading.UnCommit()` (`FUN_14074b160`): 0x0190 with a trade.
    pub fn uncommit_trade(&self) -> bool {
        if self.trade.borrow().is_none() {
            return false;
        }
        self.push_request(ClientRequest::CommitTrade(openstar_wire::P2PTradeCommitToggle {}));
        true
    }

    /// The trade window's `CommitTrade` (`FUN_1403a6e00`): with a trade, 0x0190 then `P2PTradeCommit()`; whether it
    /// sent. **Not yet** called by a window. PROVISIONAL: `commit` is not on the wire (0x0190 has a 0-bit payload
    /// in `spec/protocol/0x0190-P2PTradeCommitToggle.md`).
    pub fn commit_trade(&self, commit: bool) -> bool {
        let _ = commit;
        if self.trade.borrow().is_none() {
            return false;
        }
        self.push_request(ClientRequest::CommitTrade(openstar_wire::P2PTradeCommitToggle {}));
        self.fire("P2PTradeCommit", Vec::new());
        true
    }

    /// `GetMyTradeMoney` / `GetPartnerTradeMoney` (`FUN_14074b9c0` / `FUN_14074ba90`): 0 with no trade.
    pub fn trade_money(&self, mine: bool) -> u64 {
        let Some(t) = self.trade() else { return 0 };
        if self.is_initiator(&t) == mine { t.initiator_money } else { t.target_money }
    }

    /// `AmICommitted` / `IsPartnerCommitted` (`0x14074bc10` / `0x14074bbb0`): false with no trade or no player.
    pub fn trade_committed(&self, mine: bool) -> bool {
        let Some(t) = self.trade().filter(|_| self.player().is_some()) else { return false };
        if self.is_initiator(&t) == mine { t.initiator_committed } else { t.target_committed }
    }
}

/// `PathMission`.
#[derive(Default)]
pub struct PathMissionLib;

impl ApiModule for PathMissionLib {
    fn name(&self) -> &'static str {
        "PathMission"
    }

    /// `PathMission` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // FUN_140678650: true for a `Game.PathMission` userdata (`path_episode`).
        t.set("is", lua.create_function(|_, v: Value| Ok(crate::path_episode::is_mission(&v)))?)?;
        crate::catalog::set_library_constants(lua, &t, "PathMission")?;
        Ok(t)
    }
}

/// `P2PTrading`.
#[derive(Default)]
pub struct P2PTradingLib;

impl ApiModule for P2PTradingLib {
    fn name(&self) -> &'static str {
        "P2PTrading"
    }

    /// `P2PTrading` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // 0x14074ac90: whether a trade is open (`world + 0x6718`).
        t.set("IsTrading", lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.trade().is_some())))?)?;
        t.set("GetTradeItems", lua.create_function(|lua, ()| trade_items(lua))?)?;
        // FUN_14074b9c0 / FUN_14074ba90: the side's money in the trade, a credits `Game.Money`.
        t.set(
            "GetMyTradeMoney",
            lua.create_function(|lua, ()| Ok(Money::credits(units(lua).map_or(0, |u| u.trade_money(true)) as i64)))?,
        )?;
        t.set(
            "GetPartnerTradeMoney",
            lua.create_function(|lua, ()| Ok(Money::credits(units(lua).map_or(0, |u| u.trade_money(false)) as i64)))?,
        )?;
        // 0x14074bbb0 / 0x14074bc10: a side's commit flag, false with no trade.
        t.set(
            "IsPartnerCommitted",
            lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.trade_committed(false))))?,
        )?;
        t.set("AmICommitted", lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.trade_committed(true))))?)?;
        t.set(
            "CancelTrade",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.push_request(ClientRequest::CancelTrade(openstar_wire::P2PTradeCancel {}));
                }
                Ok(1)
            })?,
        )?;
        t.set(
            "DeclineInvite",
            lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.decline_trade_invite())))?,
        )?;
        t.set(
            "CanInitiateTrade",
            lua.create_function(|lua, v: Value| {
                Ok(units(lua).map_or(INVALID_TARGET, |u| u.can_initiate_trade(unit_of(&v))))
            })?,
        )?;
        t.set(
            "InitiateTrade",
            lua.create_function(|lua, v: Value| {
                Ok(units(lua).map_or(INVALID_TARGET, |u| u.initiate_trade(unit_of(&v))))
            })?,
        )?;
        t.set("AcceptInvite", lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.accept_trade_invite())))?)?;
        t.set(
            "AddItem",
            lua.create_function(|lua, v: Value| {
                Ok(units(lua).is_some_and(|u| u.add_trade_item(to_int(&v) as u32).is_some()))
            })?,
        )?;
        t.set(
            "RemoveItem",
            lua.create_function(|lua, v: Value| {
                Ok(units(lua).is_some_and(|u| u.remove_trade_item(to_int(&v) as u32)))
            })?,
        )?;
        t.set(
            "SetMoney",
            lua.create_function(|lua, v: Value| Ok(units(lua).is_some_and(|u| u.set_trade_money(to_int(&v) as u32))))?,
        )?;
        t.set("UnCommit", lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.uncommit_trade())))?)?;
        // FUN_14074be30: 1, or `GameFormula` row 0x532's first value when `*DAT_140c658c8 == 2`.
        // PROVISIONAL: what that state is is not known; the default branch is taken.
        t.set("GetMinimumTradeLevel", lua.create_function(|_, ()| Ok(1))?)?;
        t.set(
            "PrepareInfractionReport",
            lua.create_function(|lua, _: mlua::MultiValue| Ok(crate::incident_report::prepare_for_trade(lua)))?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "P2PTrading")?;
        Ok(t)
    }
}

/// The unit a Lua argument names (`FUN_1406622c0`).
fn unit_of(v: &Value) -> Option<u32> {
    match v {
        Value::UserData(ud) => ud.borrow::<LuaUnit>().ok().map(|h| h.0),
        _ => None,
    }
}

/// `GetTradeItems` (`FUN_14074b8d0`, each entry `FUN_14074b1d0`): an empty table with no trade.
fn trade_items(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(out) };
    let Some(trade) = u.trade() else { return Ok(out) };
    let player = u.player();
    let data = crate::item::data(lua);
    for (i, e) in trade.items.iter().enumerate() {
        let t = lua.create_table()?;
        t.set("nId", e.trade_slot_id)?;
        t.set("bIsMine", Some(e.owner_unit_id) == player)?;
        t.set("bIsMoney", false)?;
        t.set("nQuantity", e.quantity)?;
        t.set("nItemId", e.item_id)?;
        // PROVISIONAL: the packed dye, rune and random-property fields are not carried (module docs).
        if data.items.contains_key(&e.item_id) {
            t.set("itemTrading", LuaItem::Stack(e.item_id, e.quantity))?;
        }
        out.raw_set(i + 1, t)?;
    }
    Ok(out)
}

/// `P2PTradeError` values `CanInitiateTrade` gives.
const NO_PLAYER: u32 = 2;
const INVALID_TARGET: u32 = 3;
const ALREADY_TRADING: u32 = 4;
const IN_VEHICLE: u32 = 7;
const IN_COMBAT: u32 = 10;
const DEAD: u32 = 11;
const NO_TRADING_RIGHTS: u32 = 19;

/// `FUN_1403ada10` for the player and the target, both known.
fn trade_check(u: &Units, player: u32, target: u32) -> u32 {
    let ridden_kind = |id: u32| u.get(id).and_then(|x| u.get(x.riding.0)).map(|r| r.kind);
    if matches!(ridden_kind(player), Some(9 | 3)) || matches!(ridden_kind(target), Some(9 | 3)) {
        return IN_VEHICLE;
    }
    let both = |f: fn(&crate::unit::UnitState) -> bool| [player, target].iter().any(|&id| u.get(id).is_some_and(|x| f(&x)));
    if both(|x| x.in_combat) {
        return IN_COMBAT;
    }
    if both(|x| x.dead) {
        return DEAD;
    }
    0
}
