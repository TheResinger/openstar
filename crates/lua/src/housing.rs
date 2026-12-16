//! `HousingLib` (preloaded, `FUN_140737da0`): so far the decor edit mode, control mode and dye options, outside any housing plot.
//!
//! The housing manager at `DAT_140c7dfb0` finds the current plot with `FUN_1405b1510`: its `+0x30`, else the
//! player's residence by world `+0x6490`'s `+0x17e8` / `+0x17ec`, else `+0x28` unless a residence of type 5 is
//! listed. Openstar handles none of the housing messages that fill it, so there is never a plot.
//! - `SetEditMode(bEdit)` (`FUN_140736a50`): when `bEdit` differs from the edit flag at `*DAT_140c659f0`, calls
//!   `FUN_1404b59b0`, which stores it, re-places the plot's decor (with a plot only) and fires
//!   `HousingEditModeChanged` with the new flag (format `"b"`, `DAT_1409ec214`).
//! - `GetControlMode()` (`FUN_140736cb0`): 1 with no plot or a plot whose `+0xc0` is 4, else
//!   `DAT_140c659f0 + 0xd4`.
//! - `SetControlMode(eMode)` (`FUN_140736d30`): with a plot whose `+0xc0` is not 4, stores the mode (a number,
//!   else 0) at `DAT_140c659f8 + 0xd4`; nothing with no plot.
//! - `GetDecorColorOptions()` (`FUN_1407324b0`): a list with one `{ id, strName }` per id in the dye set at
//!   `DAT_140c659f8 + 0xe8` that has a `ColorShift.tbl` row (`strName` from its text id at `+0x10`). The housing
//!   state's constructor (`FUN_1404c89b0`) makes that set empty. **PROVISIONAL**: the message that fills it is not
//!   traced; none of the housing messages are handled, so the list is empty.
//!
//! - 0x010E HousingIdentifiers (`FUN_1403cd6d0`) stores the owned residence id (`world + 0x7508`), fires
//!   `HousingBasicsUpdated`, and `HousingPrivacyUpdated` when the privacy flags' bit 0x1 changes
//!   (`spec/protocol/0x010E-HousingIdentifiers.md`); `IsResidenceOwner()` (`0x140731aa0`) is whether that id is
//!   not 0.
//!
//! - `RefreshUI()` (`FUN_140733330`): see [`Units::refresh_housing_ui`].
//! - `GetPlot(n)` (`FUN_140736270`): the current residence's plot `n`; no value at all without a residence.
//! - `RequestVendorList()` (`FUN_1407363b0`): sends 0x0525 for the current residence (`+0x08` / `+0x10`); none
//!   without one.
//! - `GetResidence()` (`FUN_140736230`): the current residence (`FUN_1405b1510`) as a `Residence` object
//!   (`FUN_1404339c0`, by its id at `+0xbc`); with none it returns no value at all, which is always the case here.
//!
//! - `IsHousingWorld()` (`FUN_140731a20`): whether the current world's `World.tbl` type is 2, 5 or 7 (mask 0xa4);
//!   false with no row.
//!
//! - `IsOnMyResidence()` (`FUN_140731ad0`): whether the current plot's owner (`+0x20`) is the player
//!   (`DAT_140c635f0 + 0x16a0`); false with no plot.
//!
//! - `IsOnMyCommunity()` (`0x140731b30`): whether a listed residence of type 5 belongs to the player's community
//!   (guild type 7); the residence list (`DAT_140c7dfc0`) is never filled here, so false.
//!
//! Not yet: the plots, residences and the other natives; 0x04DF's removal of the own residence.

use std::cell::Cell;
use std::rc::Rc;

use mlua::{Lua, Table, Value};

use crate::module::ApiModule;
use crate::money::Money;
use crate::ui_event::EventArg;
use openstar_wire::AnyMessage;

use crate::unit::{units, ClientRequest, Units};

/// What 0x010E sets: `world + 0x7508` and the flags at `+0x7518`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HousingBasics {
    pub owned_residence_id: u64,
    pub flags: u32,
}

impl Units {
    /// `HousingLib.RefreshUI` (`FUN_140733330`) with no plot. The client first asks the community guild (type 3)
    /// for its plots when the residence manager has one (`DAT_140c7dfe0`), then `FUN_14053adc0(world)` updates the
    /// housing panels from the player's residence (`world + 0x6490` `+0x17e8`) and the panel state (`world +
    /// 0x74f4`, 0 until housing messages set it). With no residence: on a warplot map (`World.tbl` `type` 8, `world +
    /// 0x7258` `+0x14`) it fires `HousingPanelControlOpen(0, residence, false)`; elsewhere `HousingPanelControlClose`
    /// and `WarPartyBattleClose`. Nothing without a controlled unit. PROVISIONAL: the player's residence id at
    /// `+0x17e8` is not kept, so it is 0.
    pub(crate) fn refresh_housing_ui(&self, world_type: Option<u32>) {
        if self.player().is_none() {
            return;
        }
        if world_type == Some(8) {
            self.fire("HousingPanelControlOpen", vec![EventArg::Int(0), EventArg::Int(0), EventArg::Bool(false)]);
        } else {
            self.fire("HousingPanelControlClose", vec![]);
            self.fire("WarPartyBattleClose", vec![]);
        }
    }

    /// Applies 0x010E; returns whether `msg` was it.
    pub(crate) fn apply_housing(&self, msg: &AnyMessage) -> bool {
        let AnyMessage::HousingIdentifiers(m) = msg else { return self.apply_reward_track(msg) };
        let old = self.housing_basics.replace(HousingBasics { owned_residence_id: m.owned_residence_id, flags: m.flags });
        self.fire("HousingBasicsUpdated", vec![]);
        if (old.flags ^ m.flags) & 1 != 0 {
            self.fire("HousingPrivacyUpdated", vec![]);
        }
        true
    }
}

/// `HousingLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct HousingLib;

/// `GameFormula.tbl` row with a community's rename cost (`FUN_1407379f0`).
const COMMUNITY_RENAME_FORMULA: u32 = 0x95b;

/// Account currency 9, Service Tokens.
const SERVICE_TOKENS: i32 = 9;

/// The first community (`GuildType` 7) in the guild list (`FUN_140731c90`'s search): its id and flags.
fn community(lua: &Lua) -> Option<(u64, u32)> {
    let u = units(lua)?;
    let g = u.guilds();
    g.list().iter().find(|g| g.kind == 7).map(|g| (g.id, g.flags))
}

impl ApiModule for HousingLib {
    fn name(&self) -> &'static str {
        "HousingLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `*DAT_140c659f0`: 0 at start.
        let edit = Rc::new(Cell::new(false));
        let e = Rc::clone(&edit);
        t.set(
            "SetEditMode",
            lua.create_function(move |lua, v: Value| {
                // Lua truthiness of argument 1.
                let on = !matches!(v, Value::Nil | Value::Boolean(false));
                if on != e.get() {
                    // FUN_1404b59b0, with no plot to re-place.
                    e.set(on);
                    if let Some(u) = units(lua) {
                        u.fire("HousingEditModeChanged", vec![EventArg::Bool(on)]);
                    }
                }
                Ok(())
            })?,
        )?;
        t.set(
            "IsResidenceOwner",
            lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.housing_basics.get().owned_residence_id != 0)))?,
        )?;
        // 0x140731c90: whether the guild list (`DAT_140c7de18`) has a community (type 7).
        t.set("HasCommunity", lua.create_function(|lua, ()| Ok(community(lua).is_some()))?)?;
        // FUN_140737680: the community's privacy, `Private` (3) when its flag 0x10 (`guild + 0x14`) is set, else
        // `Public` (0). **PROVISIONAL**: without a community the native is not traced; nil is given.
        t.set(
            "GetCommunityPrivacyLevel",
            lua.create_function(|lua, ()| Ok(community(lua).map(|(_, flags)| if flags & 0x10 != 0 { 3 } else { 0 })))?,
        )?;
        // FUN_1407379f0: with a community, `{ monCreditCost, monServiceTokenCost }` from `GameFormula` 0x95b
        // (`dataint0` credits, `dataint01` Service Tokens: money type 15, account currency 9; 0 without the row);
        // nil without one.
        t.set(
            "GetCommunityRenameCosts",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua).filter(|_| community(lua).is_some()) else { return Ok(Value::Nil) };
                let t = lua.create_table()?;
                t.set("monCreditCost", Money::credits(i64::from(u.formulas().int(COMMUNITY_RENAME_FORMULA, 0, 0))))?;
                t.set(
                    "monServiceTokenCost",
                    Money::account(SERVICE_TOKENS, i64::from(u.formulas().int(COMMUNITY_RENAME_FORMULA, 1, 0))),
                )?;
                Ok(Value::Table(t))
            })?,
        )?;
        // FUN_1407367d0 / FUN_140736890: 0x0531 with only the character / community name set; an empty name fires
        // `HousingResult("", 3)` / `HousingResult("", 62)` (format `Si`) instead.
        for (name, result, by_character) in [("RequestVisitPlayer", 3, true), ("RequestVisitCommunityByName", 62, false)]
        {
            t.set(
                name,
                lua.create_function(move |lua, v: Value| {
                    let Some(u) = units(lua) else { return Ok(()) };
                    let text = match &v {
                        Value::String(s) => s.to_string_lossy().to_string(),
                        Value::Integer(i) => i.to_string(),
                        Value::Number(n) => n.to_string(),
                        _ => String::new(),
                    };
                    if text.is_empty() {
                        u.fire("HousingResult", vec![EventArg::Str(String::new()), EventArg::Int(result)]);
                        return Ok(());
                    }
                    let mut m = openstar_wire::VisitHousingResidence::default();
                    if by_character {
                        m.character_name = text.as_str().into();
                    } else {
                        m.community_name = text.as_str().into();
                    }
                    u.push_request(ClientRequest::VisitHousingResidence(m));
                    Ok(())
                })?,
            )?;
        }
        // No plot: 1 (`DecorControlMode.Local`).
        t.set("GetControlMode", lua.create_function(|_, ()| Ok(1))?)?;
        // FUN_140736d30: with a plot whose `+0xc0` is not 4, stores argument 1 (a number, else 0) at
        // `DAT_140c659f8 + 0xd4` and passes it to the placement control; nothing with no plot. No error either way.
        t.set("SetControlMode", lua.create_function(|_, _: mlua::MultiValue| Ok(()))?)?;
        // The dye set is empty (see the module notes).
        t.set("GetDecorColorOptions", lua.create_function(|lua, ()| lua.create_table())?)?;
        // FUN_140736230: the current residence (`FUN_1405b1510`, its id at `+0xbc`) as a `Residence` object, else no
        // value at all. There is never a plot, so it returns nothing.
        t.set("GetResidence", lua.create_function(|_, ()| Ok(mlua::MultiValue::new()))?)?;
        // FUN_1407363b0: with a current residence, sends 0x0525 with its `+0x08` / `+0x10`; there is never one here.
        t.set("RequestVendorList", lua.create_function(|_, ()| Ok(()))?)?;
        // FUN_140736270: the current residence's plot `n` (1-based, `+0xe8`, `0xc0` bytes each, count `+0x110`) as
        // a plot object (`FUN_1406a5110`), else no value at all with no residence.
        t.set("GetPlot", lua.create_function(|_, _: mlua::MultiValue| Ok(()))?)?;
        // FUN_140731a20: the current world's `World.tbl` row (`FUN_14024acc0`); false without one, else whether its
        // type is at most 7 and in the mask 0xa4 (types 2, 5 and 7).
        t.set(
            "IsHousingWorld",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(false) };
                let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
                Ok(u.map_zones().world_type(world).is_some_and(|t| t <= 7 && (0xa4u32 >> t) & 1 != 0))
            })?,
        )?;
        // FUN_140731ad0: whether the current plot (`FUN_1405b1510`)'s owner at `+0x20` is the player's id at
        // `DAT_140c635f0 + 0x16a0`; false with no plot, which is always the case here.
        t.set("IsOnMyResidence", lua.create_function(|_, ()| Ok(false))?)?;
        // 0x140731b30: with a community among the guilds (`DAT_140c7de18`, type 7 at `+0x10`), whether a listed
        // residence (`DAT_140c7dfc0`..`DAT_140c7dfc8`) of type 5 (`+0x30`) belongs to it (`+0x28` against the
        // community's id); false otherwise. No residences are ever listed here, so false.
        t.set("IsOnMyCommunity", lua.create_function(|_, ()| Ok(false))?)?;
        t.set(
            "RefreshUI",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
                    u.refresh_housing_ui(u.map_zones().world_type(world));
                }
                Ok(())
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "HousingLib")?;
        Ok(t)
    }
}
