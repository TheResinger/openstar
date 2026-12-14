//! `PathMission` (preloaded, `FUN_140679e50`) and `P2PTrading` (preloaded, `FUN_14074be90`): the two libraries
//! `TargetFrame` requires beside `Unit`, as far as they answer without the state behind them.
//!
//! The client has no path missions here, and no player-to-player trade: `P2PTrading` reads the open trade at
//! `world + 0x6718`, which stays null until a trade starts. Its read functions answer as the client does then;
//! the ones that act on a trade (`InitiateTrade`, `AcceptInvite`, `DeclineInvite`, `AddItem`, `RemoveItem`,
//! `SetMoney`, `UnCommit`, `CancelTrade`, `PrepareInfractionReport`) and `CanInitiateTrade` are not provided yet,
//! so a call to one fails loudly instead of pretending.

use mlua::{Lua, Table, Value};

use crate::apollo::set_enum;
use crate::module::ApiModule;
use crate::money::Money;

/// `PathMission.PathMissionDisplayType` (`FUN_140679e50`).
const PATH_MISSION_DISPLAY_TYPE: &[(&str, i64)] = &[
    ("Soldier_Assassination", 1),
    ("Soldier_Defend", 2),
    ("Soldier_Demolition", 3),
    ("Soldier_FirstStrike", 4),
    ("Soldier_Holdout", 5),
    ("Soldier_RescueOp", 6),
    ("Soldier_Security", 7),
    ("Soldier_Swat", 8),
    ("Settler_Cache", 9),
    ("Settler_CivilService", 10),
    ("Settler_Expansion", 11),
    ("Settler_Project", 12),
    ("Settler_PublicSafety", 13),
    ("Scientist_Analysis", 14),
    ("Scientist_Archaeology", 15),
    ("Scientist_Biology", 16),
    ("Scientist_Botany", 17),
    ("Scientist_Chemistry", 18),
    ("Scientist_DatacubeDecryption", 19),
    ("Scientist_Diagnostics", 20),
    ("Scientist_Experimentation", 21),
    ("Scientist_FieldStudy", 22),
    ("Scientist_SpecimenSurvey", 23),
    ("Explorer_Cartography", 24),
    ("Explorer_Exploration", 25),
    ("Explorer_Operations", 26),
    ("Explorer_ScavengerHunt", 27),
    ("Explorer_StakingClaim", 28),
    ("Explorer_Surveillance", 29),
    ("Explorer_Tracking", 30),
    ("Explorer_Vista", 31),
];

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
        // FUN_140678650: true for a `Game.PathMission` userdata. There are none yet, so nothing is one.
        t.set("is", lua.create_function(|_, _: Value| Ok(false))?)?;
        set_enum(lua, &t, "PathMissionDisplayType", PATH_MISSION_DISPLAY_TYPE)?;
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
        // FUN_14074be30: 1, or `GameFormula` row 0x532's first value when `*DAT_140c658c8 == 2`.
        // PROVISIONAL: what that state is is not known; the default branch is taken.
        t.set("GetMinimumTradeLevel", lua.create_function(|_, ()| Ok(1))?)?;
        Ok(t)
    }
}
