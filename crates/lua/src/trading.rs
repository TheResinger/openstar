//! `PathMission` (preloaded, `FUN_140679e50`) and `P2PTrading` (preloaded, `FUN_14074be90`): the two libraries
//! `TargetFrame` requires beside `Unit`, as far as they answer without the state behind them.
//!
//! `PathMission.is` recognises the `Game.PathMission` objects of [`crate::path_episode`]. There is no
//! player-to-player trade: `P2PTrading` reads the open trade at
//! `world + 0x6718`, which stays null until a trade starts. Its read functions answer as the client does then;
//! `CancelTrade` (`FUN_14074bb60`) sends 0x018F P2PTradeCancel whether or not a trade is open, and returns 1. The
//! others that act on a trade (`InitiateTrade`, `AcceptInvite`, `DeclineInvite`, `AddItem`, `RemoveItem`,
//! `SetMoney`, `UnCommit`, `PrepareInfractionReport`) are not provided yet, so a call to one fails
//! loudly instead of pretending.
//!
//! `CanInitiateTrade(unit)` (`FUN_14074acc0`) gives a `P2PTradeError`: 3 unless the unit is a known player (kind
//! 20); 19 when the `Trading` reward property (14) is 0 (`FUN_1403a6930`); then `FUN_1403ad990` with the local
//! player (2 without one): 4 when either side is the player and a trade is open (never here), else
//! `FUN_1403ada10`: 7 when the player rides a unit of kind 9 or 3 (`unit + 0xc0`) or the target one of kind 9 or 3;
//! 8 when the gap between them (distance less both radii) is above 6; 10 when either is in combat (`+0x2ac`); 11
//! when either is dead (`+0x250`); else 0. **PROVISIONAL:** other units' positions and radii are not kept, so the
//! range check passes for any target but the player itself (whose gap is never above 0).

use mlua::{Lua, Table, Value};

use crate::unit::{units, LuaUnit, Units};

use crate::module::ApiModule;
use crate::money::Money;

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

/// `P2PTrading`, with no trade open.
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
        t.set("IsTrading", lua.create_function(|_, ()| Ok(false))?)?;
        // FUN_14074b8d0: `{ [1..n] = item }` of the open trade, else an empty table.
        t.set("GetTradeItems", lua.create_function(|lua, ()| lua.create_table())?)?;
        // FUN_14074b9c0 / FUN_14074ba90: the side's money in the trade, a credits `Game.Money` of 0 with none open.
        t.set("GetMyTradeMoney", lua.create_function(|_, ()| Ok(Money::credits(0)))?)?;
        t.set("GetPartnerTradeMoney", lua.create_function(|_, ()| Ok(Money::credits(0)))?)?;
        // 0x14074bbb0 / 0x14074bc10: a side's commit flag, false with no trade.
        t.set("IsPartnerCommitted", lua.create_function(|_, ()| Ok(false))?)?;
        t.set("AmICommitted", lua.create_function(|_, ()| Ok(false))?)?;
        t.set(
            "CancelTrade",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.push_request(crate::unit::ClientRequest::CancelTrade(openstar_wire::P2PTradeCancel {}));
                }
                Ok(1)
            })?,
        )?;
        t.set("CanInitiateTrade", lua.create_function(|lua, v: Value| Ok(can_initiate_trade(lua, &v)))?)?;
        // FUN_14074be30: 1, or `GameFormula` row 0x532's first value when `*DAT_140c658c8 == 2`.
        // PROVISIONAL: what that state is is not known; the default branch is taken.
        t.set("GetMinimumTradeLevel", lua.create_function(|_, ()| Ok(1))?)?;
        crate::catalog::set_library_constants(lua, &t, "P2PTrading")?;
        Ok(t)
    }
}

/// `P2PTradeError` values `CanInitiateTrade` gives.
const NO_PLAYER: u32 = 2;
const INVALID_TARGET: u32 = 3;
const IN_VEHICLE: u32 = 7;
const IN_COMBAT: u32 = 10;
const DEAD: u32 = 11;
const NO_TRADING_RIGHTS: u32 = 19;

/// `FUN_14074acc0` (module docs).
fn can_initiate_trade(lua: &Lua, v: &Value) -> u32 {
    let Some(u) = units(lua) else { return INVALID_TARGET };
    let target = match v {
        Value::UserData(ud) => ud.borrow::<LuaUnit>().ok().map(|h| h.0),
        _ => None,
    };
    let Some(target) = target.filter(|&id| u.get(id).is_some_and(|t| t.kind == 20)) else { return INVALID_TARGET };
    if u.reward_property_int(crate::reward_property::TRADING, 0) == 0 {
        return NO_TRADING_RIGHTS;
    }
    let Some(player) = u.player().filter(|&id| u.get(id).is_some()) else { return NO_PLAYER };
    trade_check(&u, player, target)
}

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
