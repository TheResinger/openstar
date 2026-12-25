//! `GameLib` (preloaded, `FUN_140709460`): the in-game library of the player, the target, the death state, time and
//! the game's enums. Each function cites its binding. The unit functions read the [`Units`] store attached to the
//! Lua state (`LuaRuntime::attach_units`); what the client knows of the session (character, realm, world) comes
//! from the host through [`GameInfo`].
//!
//! Only part of the library's 241 functions exist so far; the rest stay nil, so an addon that calls one reports it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use mlua::{Lua, MultiValue, Table, Value};

use crate::death::{rez_type, DeathState, SERVICE_TOKENS};
use crate::money::{currency_type, Money, WAR_COINS};
use crate::module::ApiModule;
use crate::unit::{units, LuaUnit, Units};

/// The entitlement that lifts the credit and type-2 caps of `CurrencyCap` (`FUN_1403b59f0`).
/// GameFormula 0x942: `dataint0` / `dataint01` are the two salvage key item ids (`FUN_140708ea0`).
const SALVAGE_KEY_FORMULA: u32 = 2370;
/// The inventory locations `FUN_140708ea0` counts the keys in (`FUN_1403ac840`).
const SALVAGE_KEY_MASK: u32 = 0x707;
const CURRENCY_CAP_ENTITLEMENT: u32 = 14;
/// `GameFormula` rows of the credit and type-2 caps without it.
const CREDIT_CAP_FORMULA: u32 = 1115;
const TYPE2_CAP_FORMULA: u32 = 1116;

/// What the host knows of the session, which `GameLib` reports.
#[derive(Debug, Default)]
pub struct GameInfo {
    /// `world + 0x88` (`GetPlayerCharacterName`).
    pub character_name: RefCell<String>,
    /// `DAT_140c635f0 + 0x1678` (`GetRealmName`); nil until known.
    pub realm_name: RefCell<Option<String>>,
    /// `DAT_140c635f0 + 0x1670`: the login account name (`Account.%s.ini`, the addon save folders).
    pub account_name: RefCell<String>,
    /// `DAT_140c635f0 + 0x1668`: 0x03DB's `realm_token`, which names the account's addon save folder.
    pub realm_token: Cell<u32>,
    /// `DAT_140c635f0 + 0x1680`: the current realm id, which 0x0003 ServerHello and 0x0117 CharacterList's
    /// `realm_id` set and the C2S guild and community requests carry; the hosts set it from `NetEvent::RealmId`. 0
    /// before either arrives.
    pub realm_id: Cell<u16>,
    /// `DAT_140c635f0 + 0x16a0`: the selected character's id (0x07DD), 0 before one is chosen.
    pub character_id: Cell<u64>,
    /// `DAT_140c635f0 + 0x1748`: the names of the account's characters on the realm
    /// (`AccountItemLib.GetCharacterNames`), in the character list's order.
    pub character_names: RefCell<Vec<String>>,
    /// The current world's id (`GetCurrentWorldId`: `world + 0x48` vtable + 0x08).
    pub world_id: Cell<u32>,
    /// `world + 0x7b48 == 0x7f` (`IsCharacterLoaded`). PROVISIONAL: the host sets it once it is in the world; the
    /// client's load states before 0x7f are not modelled.
    pub loaded: Cell<bool>,
    /// The host's wall clock, for `GetLocalTime` / `GetServerTime` (`wall_clock`).
    pub wall_clock: RefCell<Option<Rc<dyn crate::wall_clock::WallClock>>>,
    /// `DAT_140c658b8`: the server's `FILETIME` less the client's when 0x0117 CharacterList arrived
    /// (`FUN_140021540`), in 100 ns ticks; see [`GameInfo::set_server_filetime`].
    pub server_time_offset: Cell<i64>,
}

/// The host's [`GameInfo`], once `GameLib` is registered.
pub(crate) fn game_info(lua: &Lua) -> Option<Rc<GameInfo>> {
    lua.app_data_ref::<Rc<GameInfo>>().map(|i| Rc::clone(&i))
}

impl GameInfo {
    /// The names the addon save paths are built from ([`crate::saved_data`]), as far as they are known.
    pub fn save_identity(&self) -> crate::SaveIdentity {
        let account = self.account_name.borrow().clone();
        let character = self.character_name.borrow().clone();
        crate::SaveIdentity {
            account: (!account.is_empty()).then(|| (account, self.realm_token.get())),
            realm: self.realm_name.borrow().clone(),
            character: (self.character_id.get() != 0).then(|| (character, self.character_id.get())),
        }
    }

    /// `FUN_140021540`: 0x0117's server `FILETIME` against the client's UTC clock now.
    pub fn set_server_filetime(&self, server: u64, client_now: u64) {
        self.server_time_offset.set(server.wrapping_sub(client_now) as i64);
    }
}

/// `GameLib`.
pub struct GameLib {
    pub info: Rc<GameInfo>,
    /// The start of `GetTickCount`'s count.
    started: Instant,
}

impl GameLib {
    pub fn new(info: Rc<GameInfo>) -> GameLib {
        GameLib { info, started: Instant::now() }
    }
}

/// A unit handle, or nil.
fn unit_value(lua: &Lua, id: Option<u32>) -> mlua::Result<Value> {
    match id {
        Some(id) => mlua::IntoLua::into_lua(LuaUnit(id), lua),
        None => Ok(Value::Nil),
    }
}

/// The id of a `Unit` argument the client knows (`FUN_1406622c0` then `FUN_1403d90d0`).
fn unit_arg(units: &Units, v: &Value) -> Option<u32> {
    let Value::UserData(ud) = v else { return None };
    let id = ud.borrow::<LuaUnit>().ok()?.0;
    units.get(id).map(|_| id)
}

/// The local player's unit (`world + 0x78`), when the client has it.
fn player(units: &Units) -> Option<u32> {
    units.player().filter(|&id| units.get(id).is_some())
}

/// `tDeathState` (`FUN_14050e830`): what `GameLib.GetPlayerDeathState` returns and the resurrect dialog's events pass.
pub(crate) fn death_state_table(lua: &Lua, d: &DeathState) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    t.set("bIsDead", d.is_dead)?;
    t.set("bHasCasterRezRequest", d.has_caster_rez_request)?;
    // Remaining ms as float seconds (`(float)ms * 0.001`).
    let secs = |ms: u32| f64::from(ms as f32 * 0.001);
    t.set("fDeathPenalty", secs(d.death_penalty_ms))?;
    t.set("fWakeHereCooldown", secs(d.wake_here_cooldown_ms))?;
    t.set("fForceRezTimer", secs(d.force_rez_ms))?;
    // Credits; Service Tokens are account currency 9.
    t.set("monRezCost", Money::credits(d.rez_cost.into()))?;
    t.set("monRezServiceTokenCost", Money::account(SERVICE_TOKENS, d.service_token_cost.into()))?;
    t.set("bWakeHere", d.offers(rez_type::WAKE_HERE))?;
    t.set("bHolocrypt", d.offers(rez_type::HOLOCRYPT))?;
    t.set("bExitInstance", d.offers(rez_type::EXIT_INSTANCE))?;
    t.set("bAcceptCasterRez", d.offers(rez_type::SPELL_CASTER_LOCATION))?;
    t.set("bWakeHereServiceToken", d.offers(rez_type::WAKE_HERE_SERVICE_TOKEN))?;
    Ok(t)
}

impl ApiModule for GameLib {
    fn name(&self) -> &'static str {
        "GameLib"
    }

    /// `GameLib` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn attach(&self, lua: &Lua) -> mlua::Result<()> {
        lua.set_app_data(Rc::clone(&self.info));
        Ok(())
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;

        // 0x1406fba40: a drag's `iData` as an item location, `{eType = bits 8..15, nBagIndex = bits 0..7}`; a value
        // that is not a number (or numeric string) reads as 0.
        t.set(
            "DragDropDataToItemLocation",
            lua.create_function(|lua, v: Value| {
                let n = match &v {
                    Value::Integer(_) | Value::Number(_) | Value::String(_) => crate::costume::to_integer(lua, &v),
                    _ => 0,
                } as u32;
                let loc = lua.create_table()?;
                loc.set("eType", (n >> 8) & 0xff)?;
                loc.set("nBagIndex", n & 0xff)?;
                Ok(loc)
            })?,
        )?;
        // 0x1406fbbd0: `(eType & 0xff) << 8 | nBagIndex & 0xff`, -1 for an `eType` of 300 or more.
        t.set(
            "ItemLocationToDragDropData",
            lua.create_function(|lua, (kind, bag): (Value, Value)| {
                let kind = crate::costume::to_integer(lua, &kind) as i32;
                let bag = crate::costume::to_integer(lua, &bag) as i32;
                Ok(if kind < 300 { i64::from((kind & 0xff) << 8 | bag & 0xff) } else { -1 })
            })?,
        )?;

        // 0x1406f6560: nil without a player unit.
        t.set("GetPlayerUnit", lua.create_function(|lua, ()| unit_value(lua, units(lua).and_then(|u| player(&u))))?)?;
        // 0x1406f8cc0: `world + 0x6720`, the unit the Interact key acts on (`crate::interaction`).
        t.set(
            "GetInteractiveUnit",
            lua.create_function(|lua, ()| {
                unit_value(lua, units(lua).map(|u| u.interact_target()).filter(|&unit| unit != 0))
            })?,
        )?;
        // 0x1406f6700: `world + 0x6490`, the corpse or ghost while dead.
        t.set(
            "GetControlledUnit",
            lua.create_function(|lua, ()| unit_value(lua, units(lua).and_then(|u| u.controlled_unit())))?,
        )?;
        // 0x1406f6780.
        t.set(
            "IsControlledUnit",
            lua.create_function(|lua, v: Value| {
                let Some(units) = units(lua) else { return Ok(false) };
                Ok(unit_arg(&units, &v).is_some_and(|id| Some(id) == units.controlled_unit()))
            })?,
        )?;
        // 0x1406f6730: the controlled unit's target (`+ 0x108`), with a player; nothing otherwise.
        t.set(
            "GetTargetUnit",
            lua.create_function(|lua, ()| {
                let Some(units) = units(lua) else { return Ok(MultiValue::new()) };
                let target = player(&units)
                    .and_then(|_| units.controlled_unit())
                    .and_then(|c| units.get(c).map(|u| u.target))
                    .filter(|&t| t != 0 && units.get(t).is_some());
                Ok(match target {
                    Some(id) => MultiValue::from_vec(vec![unit_value(lua, Some(id))?]),
                    None => MultiValue::new(),
                })
            })?,
        )?;
        // 0x1406f7410: `FUN_14055b0e0` with the unit's id (0 for none or an unknown unit), then true; nothing
        // without a player.
        t.set(
            "SetTargetUnit",
            lua.create_function(|lua, v: Value| {
                let Some(units) = units(lua) else { return Ok(None) };
                if player(&units).is_none() {
                    return Ok(None);
                }
                let id = unit_arg(&units, &v).unwrap_or(0);
                units.target_unit(id);
                Ok(Some(true))
            })?,
        )?;
        // 0x1406f7370: nil for an unknown id.
        t.set(
            "GetUnitById",
            lua.create_function(|lua, id: f64| {
                let id = units(lua).and_then(|u| {
                    let id = id as i64 as u32;
                    u.get(id).map(|_| id)
                });
                unit_value(lua, id)
            })?,
        )?;
        // 0x1406f6610: the effective level (`+ 0x3c`) unless it is 0, the base level (`+ 0x38`) when an argument
        // other than nil or false is given; nil without a player.
        t.set(
            "GetPlayerLevel",
            lua.create_function(|lua, base: Value| {
                let Some(units) = units(lua) else { return Ok(None) };
                let Some(u) = player(&units).and_then(|id| units.get(id)) else { return Ok(None) };
                let base = !matches!(base, Value::Nil | Value::Boolean(false));
                Ok(Some(if base || u.scaled_level == 0 { u.level } else { u.scaled_level }))
            })?,
        )?;
        // 0x1406f7b60: a new money of type `eType` (1 by default) and alt type `eAltType` (0) holding what the
        // character has of it: types 1..14 from the wallet, war coins from the player's group entry (not
        // modelled: 0), anything else 0.
        t.set(
            "GetPlayerCurrency",
            lua.create_function(|lua, (t, alt): (Option<f64>, Option<f64>)| {
                let money_type = t.map_or(currency_type::CREDITS, |t| t as i64 as i32);
                let alt_type = alt.map_or(0, |a| a as i64 as i32);
                let held = match units(lua) {
                    Some(_) if money_type == currency_type::GROUP_CURRENCY && alt_type == WAR_COINS => 0,
                    Some(u) => u.wallet().currency(money_type),
                    None => 0,
                };
                Ok(Money { amount: held as i64, money_type, alt_type, ..Money::default() })
            })?,
        )?;
        // FUN_1406f7a40 -> FUN_1403b59f0: a `Game.Money` of the type (a number or numeric string, else 0) holding
        // the type's `CurrencyType.capAmount` (`i64::MAX` without the row or a cap). Without entitlement 14, credits
        // (1) are capped at `GameFormula` 1115's `dataint0` (500000 without the row) and type 2 at 1116's (5000).
        t.set(
            "CurrencyCap",
            lua.create_function(|lua, v: Value| {
                let money_type = match v {
                    Value::Integer(n) => n as i32,
                    Value::Number(n) => n as i64 as i32,
                    Value::String(s) => s.to_str()?.trim().parse::<f64>().map_or(0, |n| n as i64 as i32),
                    _ => 0,
                };
                let data = crate::money::currency_data(lua);
                let row = u32::try_from(money_type).ok().and_then(|t| data.currencies.get(&t));
                let mut cap = row.map_or(0, |r| r.cap as i64);
                if cap == 0 {
                    cap = i64::MAX;
                }
                let u = units(lua);
                if u.as_ref().map_or(0, |u| u.entitlement_count(CURRENCY_CAP_ENTITLEMENT)) == 0 {
                    let formula = |row, fallback| u.as_ref().map_or(fallback, |u| u.formulas().int(row, 0, fallback));
                    match money_type {
                        1 => cap = i64::from(formula(CREDIT_CAP_FORMULA, 500_000) as i32),
                        2 => cap = i64::from(formula(TYPE2_CAP_FORMULA, 5000) as i32),
                        _ => {}
                    }
                }
                Ok(Money { amount: cap, money_type, ..Money::default() })
            })?,
        )?;
        // FUN_1406f8880: a `Game.Spell` handle on the `Spell4` id (`FUN_1403d3470`, whether or not the tables have
        // it); nothing at all for id 0.
        t.set(
            "GetSpell",
            lua.create_function(|lua, id: f64| {
                let id = id as i64 as i32;
                if id == 0 {
                    return Ok(mlua::MultiValue::new());
                }
                mlua::IntoLuaMulti::into_lua_multi(crate::buff::LuaSpell(id as u32), lua)
            })?,
        )?;
        // 0x140701340: the current match's `MatchType` (`DAT_140c65b98 + 0x10c`) is Arena, Warplot or
        // RatedBattleground (3..=5).
        t.set(
            "InRatedPvpMatch",
            lua.create_function(|lua, ()| {
                Ok(units(lua).is_some_and(|u| u.matching().match_type.wrapping_sub(3) < 3))
            })?,
        )?;
        // FUN_1406f7d60: nil unless reward property 20 (`MoneyTradeLimit`) is an integer other than 0
        // (FUN_1403b5040); then the credits left to trade (`world + 0x1670`).
        t.set(
            "GetMoneyTradeLimit",
            lua.create_function(|lua, ()| {
                Ok(units(lua)
                    .filter(|u| u.reward_property_int(crate::reward_property::MONEY_TRADE_LIMIT, 0) != 0)
                    .map(|u| Money::credits(u.wallet().trade_limit as i64)))
            })?,
        )?;
        // 0x1406f72b0 -> FUN_14050e830.
        t.set(
            "GetPlayerDeathState",
            lua.create_function(|lua, ()| match units(lua) {
                Some(units) => death_state_table(lua, &units.death_state()).map(Value::Table),
                None => Ok(Value::Nil),
            })?,
        )?;

        let info = Rc::clone(&self.info);
        // 0x1406f6800.
        t.set("IsCharacterLoaded", lua.create_function(move |_, ()| Ok(info.loaded.get()))?)?;
        let info = Rc::clone(&self.info);
        // 0x1406f6590: `world + 0x88`, "" when unset.
        t.set("GetPlayerCharacterName", lua.create_function(move |_, ()| Ok(info.character_name.borrow().clone()))?)?;
        let info = Rc::clone(&self.info);
        // 0x1406f6830.
        t.set("GetRealmName", lua.create_function(move |_, ()| Ok(info.realm_name.borrow().clone()))?)?;
        let info = Rc::clone(&self.info);
        // 0x1406fb070.
        t.set("GetCurrentWorldId", lua.create_function(move |_, ()| Ok(info.world_id.get()))?)?;

        // 0x1406f74f0: the client clock (`DAT_140c636a8`) in seconds.
        t.set(
            "GetGameTime",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(0.0, |u| f64::from(u.clock()) * 0.001)))?,
        )?;
        // 0x1406f79b0: Win32 `GetTickCount` (ms since boot) as an int. PROVISIONAL: counted from when the library
        // was built instead; addons only compare two readings.
        let started = self.started;
        t.set("GetTickCount", lua.create_function(move |_, ()| Ok(started.elapsed().as_millis() as i32))?)?;
        // 0x140027fc0: `DAT_140c635f0 + 0x1708`; Openstar is the West build (`CodeEnumGameMode.West`).
        t.set("GetGameMode", lua.create_function(|_, ()| Ok(0))?)?;
        // 0x1406f6110: the float at `+0x20` of the object at `DAT_140c635f0 + 0x150` (0 without it) as a number.
        // PROVISIONAL: that object was not traced; the value is the frame rate the host measures
        // (`Units::set_frame_rate`), 0 until it sets one.
        t.set(
            "GetFrameRate",
            lua.create_function(|lua, ()| Ok(f64::from(units(lua).map_or(0.0, |u| u.frame_rate.get()))))?,
        )?;
        crate::level_up::add_level_up_natives(lua, &t)?;
        crate::reward_rotation::add_reward_rotation_natives(lua, &t)?;
        crate::wall_clock::add_time_natives(lua, &t, Rc::clone(&self.info))?;
        crate::vehicle::add_vehicle_natives(lua, &t)?;
        crate::user_text::add_user_text_natives(lua, &t)?;
        crate::recall::add_recall_natives(lua, &t)?;
        crate::reputation::add_reputation_natives(lua, &t)?;
        crate::taxi::add_taxi_natives(lua, &t)?;
        crate::generic_unlock::add_generic_unlock_natives(lua, &t)?;
        crate::player_info::add_player_info_natives(lua, &t)?;
        t.set(
            "PrepareInfractionReport",
            lua.create_function(|lua, (input, reason): (Value, Value)| {
                crate::incident_report::prepare_from_input(lua, input, reason)
            })?,
        )?;
        t.set(
            "GetLastTargetedPlayerName",
            lua.create_function(|lua, index: Value| Ok(crate::incident_report::last_targeted_name(lua, index)))?,
        )?;
        crate::game_command::add_game_command_natives(lua, &t)?;
        crate::ability_book::add_ability_point_natives(lua, &t)?;
        crate::window::add_world_tooltip_natives(lua, &t)?;
        // FUN_1406f69e0 (`innate`).
        t.set(
            "GetClassInnateAbilitySpells",
            lua.create_function(|lua, ()| crate::innate::class_innate_spells(lua, units(lua).as_deref()))?,
        )?;
        // FUN_1406f6f00 (`innate`).
        t.set(
            "IsCurrentInnateAbilityActive",
            lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.is_current_innate_active())))?,
        )?;
        crate::innate::add_innate_natives(lua, &t)?;
        // FUN_1406d69a0: the active slots of a BagWindow's location (`wnd + 0x44c`; 0, 2 and 10, any other the
        // inventory), else of the inventory (location 1).
        t.set(
            "GetTotalInventorySlots",
            lua.create_function(|lua, wnd: Value| {
                Ok(crate::item::active_slots(lua, crate::bag_window::location_arg(lua, &wnd)))
            })?,
        )?;
        // FUN_1406d6a40: the empty slots (null entries among the descriptor's `+0x0c` active ones) of the same
        // container `GetTotalInventorySlots` reads.
        t.set(
            "GetEmptyInventorySlots",
            lua.create_function(|lua, wnd: Value| {
                Ok(crate::item::empty_slots(lua, crate::bag_window::location_arg(lua, &wnd)))
            })?,
        )?;
        // FUN_1406d6f10 -> FUN_1406d2cb0: the same window argument as `GetTotalInventorySlots`.
        t.set(
            "DoAnyItemsBeginQuest",
            lua.create_function(|lua, wnd: Value| {
                Ok(crate::item::any_item_begins_quest(lua, crate::bag_window::location_arg(lua, &wnd)))
            })?,
        )?;
        // FUN_1406d6ea0: the same window argument.
        t.set(
            "AreAnyItemsNew",
            lua.create_function(|lua, wnd: Value| {
                let location = crate::bag_window::location_arg(lua, &wnd);
                Ok(units(lua).is_some_and(|u| crate::bag_window::any_item_new(&u, location)))
            })?,
        )?;
        crate::reward_property::add_reward_property_natives(lua, &t)?;
        crate::privilege::add_privilege_natives(lua, &t)?;
        crate::dye::add_dye_natives(lua, &t)?;
        crate::target_marker::add_target_marker_natives(lua, &t)?;
        crate::relationship::add_relationship_natives(lua, &t)?;
        // 0x140700c30 -> FUN_1403a8420: the player's stun time left in ms ([`Units::stun_time_remaining_ms`]).
        t.set(
            "GetCCStateStunTimeRemaining",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(0.0, |u| f64::from(u.stun_time_remaining_ms()))))?,
        )?;
        // 0x140708ea0: the salvage keys the player holds: `FUN_1403ac840(world + 0xa0, 0x707, id)` for the two item
        // ids of GameFormula 2370 (`dataint01`, then `dataint0`), summed. PROVISIONAL: the client reads the formula
        // once and caches the ids; here it is read on each call.
        t.set(
            "SalvageKeyCount",
            lua.create_function(|lua, ()| {
                Ok(units(lua).map_or(0.0, |u| {
                    let f = u.formulas();
                    let (a, b) = (f.int(SALVAGE_KEY_FORMULA, 1, 0), f.int(SALVAGE_KEY_FORMULA, 0, 0));
                    f64::from(u.item_count(SALVAGE_KEY_MASK, a) + u.item_count(SALVAGE_KEY_MASK, b))
                }))
            })?,
        )?;
        crate::bug_report::add_bug_report_natives(lua, &t)?;
        crate::tutorial::add_tutorial_natives(lua, &t)?;
        crate::shortcut::add_shortcut_natives(lua, &t)?;
        crate::duel::add_duel_natives(lua, &t)?;
        crate::pet::add_pet_natives(lua, &t)?;
        crate::account_inventory::add_account_inventory_natives(lua, &t)?;
        crate::loot::add_loot_natives(lua, &t)?;
        crate::repair::add_repair_natives(lua, &t)?;
        crate::game_exit::add_game_exit_natives(lua, &t)?;
        crate::spell_threshold::add_spell_threshold_natives(lua, &t)?;
        crate::callouts::add_callout_natives(lua, &t)?;
        crate::interface::add_interface_natives(lua, &t)?;
        crate::cinematic::add_cinematic_natives(lua, &t)?;
        crate::preference::add_preference_natives(lua, &t)?;
        crate::character_flags::add_character_flag_natives(lua, &t)?;
        crate::zone::add_zone_natives(lua, &t)?;
        crate::zone_completion::add_zone_completion_natives(lua, &t)?;
        crate::world_state::add_world_state_natives(lua, &t)?;
        crate::keybinding::add_keybinding_natives(lua, &t)?;
        let info = Rc::clone(&self.info);
        crate::map_zone::add_map_zone_natives(lua, &t, move || info.world_id.get())?;

        crate::catalog::set_library_constants(lua, &t, "GameLib")?;
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use crate::catalog::{enum_entries, enum_value};

    #[test]
    fn enums() {
        let rez: Vec<_> = enum_entries("GameLib", "RezType")
            .unwrap()
            .iter()
            .map(|(k, _)| (*k, enum_value("GameLib", "RezType", k).unwrap()))
            .collect();
        let mut want = vec![("ExitInstance", 32), ("Holocrypt", 2), ("SpellCasterLocation", 4), ("WakeHere", 1), ("WakeHereServiceToken", 64)];
        want.sort();
        let mut rez = rez;
        rez.sort();
        assert_eq!(rez, want);
        assert_eq!(enum_value("GameLib", "CodeEnumAddonSaveLevel", "Character"), Some(4));
        assert_eq!(enum_value("GameLib", "CodeEnumInputMouse", "WheelDown"), Some(6));
        assert_eq!(enum_value("GameLib", "CodeEnumClass", "Spellslinger"), Some(7));
    }
}
