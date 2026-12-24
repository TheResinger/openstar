//! `AccountItemLib` (preloaded, `FUN_1404e9220`): so far the premium-system natives (`spec/protocol/0x097F-AccountTier.md`)
//! and `GetAccountCurrency` over the wallet (0x0966 / 0x0967, `money`).
//!
//! The premium system is not sent by the server: startup fills `DAT_140c658c8` from the game mode
//! (`FUN_14000b690` → `FUN_140436310`). Openstar is the West build (game mode 0, as `GameLib.GetGameMode`), so
//! the system is `Hybrid` (1), its highest tier 1 and its premium currency 11. The tier is 0x097F's
//! (`FUN_140436ec0`), 255 until it arrives.
//!
//! `GetPendingAccountItemGroups` reads the pending items `account_inventory` keeps.
//!
//! `GetEntitlementCount` reads the entitlements `entitlement` keeps; `GetMaxEntitlementCount` the `Entitlement.tbl`
//! rows.
//!
//! Not yet: the other entitlement natives (`GetAccountEntitlement(s)`, `GetCharacterEntitlement(s)`,
//! `GetEntitlementInfo`).

use std::rc::Rc;

use mlua::{Lua, Table, Value};
use openstar_wire::AccountTier;

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// `CodeEnumPremiumSystem.Hybrid`, the West build's system (`*DAT_140c658c8`).
pub const PREMIUM_SYSTEM: u32 = 1;
/// `DAT_140c658c8 + 0x04` for game mode 0.
pub const PREMIUM_TIER_MAX: u32 = 1;
/// `DAT_140c658c8 + 0x08` for game mode 0: the `AccountCurrencyType` premium purchases use.
pub const PREMIUM_CURRENCY: u32 = 11;
/// `GetAlternativeCurrency` (`FUN_1404e7c20`) for game mode 0.
pub const ALTERNATIVE_CURRENCY: u32 = 6;
/// The tier before 0x097F (`DAT_140c658d0 + 0x08`, set to 0xff by `FUN_1404367e0`).
pub const NO_PREMIUM_TIER: u8 = 0xff;

impl Units {
    /// The account's premium tier (`AccountItemLib.GetPremiumTier`), [`NO_PREMIUM_TIER`] before 0x097F.
    pub fn premium_tier(&self) -> u8 {
        self.premium_tier.get()
    }

    /// 0x097F (`FUN_140003fb0`) in the world: the account's tier, copied to the local player (`player + 0x1b2`),
    /// then `PremiumTierChanged(ePremiumSystem, nTier)`.
    pub(crate) fn account_tier(&self, m: &AccountTier) {
        self.premium_tier.set(m.tier);
        if let Some(id) = self.player() {
            self.update(id, |u| u.premium_tier = m.tier);
        }
        self.fire(
            "PremiumTierChanged",
            vec![EventArg::Int(PREMIUM_SYSTEM.into()), EventArg::Int(m.tier.into())],
        );
    }
}

impl Units {
    /// Applies a message that arrived before the world, which the client keeps in its account managers for the
    /// session: 0x097F sets the tier without the world's event (`FUN_140003fb0` fires it only in a world).
    /// Returns whether it was one.
    pub fn apply_pregame(&self, msg: &openstar_wire::AnyMessage) -> bool {
        match msg {
            openstar_wire::AnyMessage::AccountTier(m) => {
                self.premium_tier.set(m.tier);
                true
            }
            other => {
                self.apply_pregame_wallet(other)
                    || self.apply_account_inventory(other, false)
                    || self.apply_entitlement(other, false)
                    || self.apply_generic_unlock(other, false)
            }
        }
    }
}

/// `AccountItemLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct AccountItemLib {
    /// The host's session info, whose wall clock `GetPendingAccountItemGroups` reads (`giftReturnTimeRemaining`).
    pub info: Option<Rc<crate::GameInfo>>,
}

impl ApiModule for AccountItemLib {
    fn name(&self) -> &'static str {
        "AccountItemLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // 0x1404e7af0 / 0x1404e7b90 / 0x1404e7bd0 / 0x1404e7c20: the startup values (module docs).
        t.set("GetPremiumSystem", lua.create_function(|_, ()| Ok(PREMIUM_SYSTEM))?)?;
        t.set("GetPremiumTierMax", lua.create_function(|_, ()| Ok(PREMIUM_TIER_MAX))?)?;
        t.set("GetPremiumCurrency", lua.create_function(|_, ()| Ok(PREMIUM_CURRENCY))?)?;
        t.set("GetAlternativeCurrency", lua.create_function(|_, ()| Ok(ALTERNATIVE_CURRENCY))?)?;
        // FUN_1404e7b30: the account manager's tier.
        t.set(
            "GetPremiumTier",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(NO_PREMIUM_TIER, |u| u.premium_tier())))?,
        )?;
        // FUN_1404e5640: a `Game.Money` of money type 15 for the account currency, holding the wallet's
        // `mgr + 0xd0 + type * 8` for types below 0x13 and nothing otherwise.
        t.set(
            "GetAccountCurrency",
            lua.create_function(|lua, currency: i32| {
                let amount = units(lua).map_or(0, |u| u.wallet().account_currency(currency));
                Ok(crate::money::Money::account(currency, amount as i64))
            })?,
        )?;
        // FUN_1404e2120: always a table, `{}` before 0x0979 (`account_inventory`).
        let info = self.info.clone();
        t.set(
            "GetPendingAccountItemGroups",
            lua.create_function(move |lua, ()| {
                let now = info.as_ref().and_then(|i| i.wall_clock.borrow().as_ref().map(|c| c.utc_now()));
                match units(lua) {
                    Some(u) => crate::account_inventory::pending_groups(lua, &u, now),
                    None => lua.create_table(),
                }
            })?,
        )?;
        // FUN_1404e3e10: `{}` outside the world (`account_inventory`).
        t.set(
            "GetAccountItems",
            lua.create_function(|lua, ()| match units(lua) {
                Some(u) => crate::account_inventory::account_items(lua, &u),
                None => lua.create_table(),
            })?,
        )?;
        // FUN_1404e7500: the reward property (`reward_property`), nothing outside the world.
        t.set(
            "GetPlayerRewardProperty",
            lua.create_function(|lua, (property, object): (Option<i64>, Option<i64>)| {
                let Some(u) = units(lua) else { return Ok(None) };
                let property = property.unwrap_or(40) as u32;
                crate::reward_property::player_reward_property(lua, &u, property, object.unwrap_or(0) as u32).map(Some)
            })?,
        )?;
        // FUN_1404e7650: the static property of a tier (`reward_property`); each argument read only when not nil.
        t.set(
            "GetStaticRewardPropertyForTier",
            lua.create_function(
                |lua, (tier, property, object, no_entitlements): (Option<i64>, Option<i64>, Option<i64>, Value)| {
                    let Some(u) = units(lua) else { return lua.create_table() };
                    crate::reward_property::static_reward_property_table(
                        lua,
                        &u,
                        tier.unwrap_or(0) as u32,
                        property.unwrap_or(40) as u32,
                        object.unwrap_or(0) as u32,
                        matches!(no_entitlements, Value::Boolean(true)),
                    )
                },
            )?,
        )?;
        // FUN_1404e78d0: the static property's value alone (`reward_property`), the arguments read as for
        // `GetStaticRewardPropertyForTier`; nil with no store.
        t.set(
            "GetStaticRewardPropertyValueForTier",
            lua.create_function(
                |lua, (tier, property, object, no_entitlements): (Option<i64>, Option<i64>, Option<i64>, Value)| {
                    let Some(u) = units(lua) else { return Ok(Value::Nil) };
                    Ok(crate::reward_property::static_reward_property_value(
                        &u,
                        tier.unwrap_or(0) as u32,
                        property.unwrap_or(40) as u32,
                        object.unwrap_or(0) as u32,
                        matches!(no_entitlements, Value::Boolean(true)),
                    )
                    .unwrap_or(Value::Nil))
                },
            )?,
        )?;
        // FUN_1404e7820: the character's property value (`reward_property`); each argument read only when given
        // (types 40 and 0 otherwise), nothing outside the world.
        t.set(
            "GetPlayerRewardPropertyValue",
            lua.create_function(|lua, (property, object): (Option<i64>, Option<i64>)| {
                let Some(u) = units(lua) else { return Ok(mlua::MultiValue::new()) };
                let value = crate::reward_property::player_reward_property_value(
                    &u,
                    property.unwrap_or(40) as u32,
                    object.unwrap_or(0) as u32,
                );
                Ok(value.into_iter().collect())
            })?,
        )?;
        // FUN_1404e6b30: every property of the character's tree, nothing outside the world.
        t.set(
            "GetPlayerRewardProperties",
            lua.create_function(|lua, ()| match units(lua) {
                Some(u) => crate::reward_property::player_reward_properties(lua, &u).map(Some),
                None => Ok(None),
            })?,
        )?;
        // FUN_1404e6f40: every property of a tier's static tree; it answers outside the world too.
        t.set(
            "GetStaticRewardPropertiesForTier",
            lua.create_function(|lua, (tier, no_entitlements): (Option<i64>, Value)| {
                let Some(u) = units(lua) else { return lua.create_table() };
                let without = matches!(no_entitlements, Value::Boolean(true));
                crate::reward_property::static_reward_properties(lua, &u, tier.unwrap_or(0) as u32, without)
            })?,
        )?;
        // FUN_1404e7a00: the `RewardProperty.tbl` row's name (`FUN_14022f2c0`), nil without a row; the second
        // argument is read and ignored.
        t.set(
            "GetRewardPropertyName",
            lua.create_function(|lua, property: Option<i64>| {
                let property = property.unwrap_or(40) as u32;
                Ok(units(lua).and_then(|u| {
                    let tables = &u.static_reward_tables;
                    tables.value_types.contains_key(&property).then(|| tables.names.get(&property).cloned().unwrap_or_default())
                }))
            })?,
        )?;
        // FUN_1404e7dd0: a table of the account's character names.
        let info = self.info.clone();
        t.set(
            "GetCharacterNames",
            lua.create_function(move |_, ()| Ok(info.as_ref().map(|i| i.character_names.borrow().clone()).unwrap_or_default()))?,
        )?;
        if crate::store_ui::is_store(lua) {
            crate::store_ui::add_account_item_natives(lua, &t)?;
        }
        let info = self.info.clone();
        crate::daily_login::add_daily_login_natives(lua, &t, move || {
            info.as_ref().and_then(|i| i.wall_clock.borrow().as_ref().map(|c| c.utc_now()))
        })?;
        crate::entitlement::add_entitlement_natives(lua, &t)?;
        // FUN_1404e6ad0 / FUN_1404e6b00: clear the bound items' (`mgr + 0x48`) / the pending items' (`mgr + 0x08`)
        // new-this-session sets (`FUN_140008410`), so `bIsNew` reads false; no event fires and nothing is sent.
        t.set(
            "MarkAllInventoryItemsAsSeen",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.account_inventory.borrow_mut().bound_new.clear();
                }
                Ok(())
            })?,
        )?;
        t.set(
            "MarkAllPendingItemsAsSeen",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.account_inventory.borrow_mut().new.clear();
                }
                Ok(())
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "AccountItemLib")?;
        Ok(t)
    }
}
