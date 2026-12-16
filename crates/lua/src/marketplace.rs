//! `MarketplaceLib` (preloaded): the commodity exchange and the auction house, so far the requests for the
//! player's own orders and auctions.
//!
//! `RequestOwnedItemAuctions` (`FUN_1407607f0`) sends the empty 0x03ED and `RequestOwnedCommodityOrders`
//! (`FUN_14075f110`) the empty 0x03EC, each through `FUN_1403f4900(DAT_140c65898, opcode, ..)`, and return
//! nothing (`spec/protocol/0x03ED-RequestOwnedItemAuctions.md`, `0x03EC-RequestOwnedCommodityOrders.md`).
//!
//! `RequestCommodityInfo(nItemId)` (`FUN_14075f0d0`) sends 0x03E6 for a nonzero item id
//! (`spec/protocol/0x03E6-RequestCommodityInfo.md`). `RequestItemAuctionsByItems` (`FUN_140760460`) builds 0x07DC
//! through the search builder `FUN_14075fd90`; see [`request_item_auctions`].
//!
//! Not yet: the replies (0x064D OwnedItemAuctions, 0x024C CommodityInfoResults, 0x0563 ItemAuctionSearchResults
//! and the commodity order list), `RequestItemAuctionsByFamily` / `ByCategory` / `ByType` (`FUN_140760340` /
//! `FUN_1407603a0` / `FUN_140760400`, the same builder with a family, category or type id, whose own check of that
//! id is not traced) and the other natives.

use mlua::{Lua, Table, Value};
use openstar_wire::{
    AuctionFilterBuyoutMax, AuctionFilterEquippableBy, AuctionFilterPropertyValue, AuctionFilterQualityRange,
    AuctionFilterRuneSlot, AuctionFilterU32Range, AuctionSearchFilter, AuctionSearchFilterBody, RequestItemAuctions,
};

use crate::module::ApiModule;
use crate::unit::{units, ClientRequest};

/// `MarketplaceLib.kAuctionSearchMaxIds`: the most item ids one search names.
pub const MAX_SEARCH_IDS: usize = 10;
/// `MarketplaceLib.kAuctionSearchMaxFilters`: the most filters one search carries.
pub const MAX_SEARCH_FILTERS: usize = 6;
/// `MarketplaceLib.AuctionSort.Property`: sort by an item property, named by the last argument.
const SORT_PROPERTY: u32 = 3;
/// The highest property id a property sort or filter names (`0xc4`, `spec/protocol/0x07DC-RequestItemAuctions.md`).
const MAX_PROPERTY: i64 = 0xc4;

fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

/// A number argument or field as an integer: a number (truncated), a numeric string, else 0.
/// **PROVISIONAL:** the client's reads of these (`lua_tonumber` / `luaL_checkinteger`) are not told apart; a value
/// that is not a number reads as 0 instead of raising an argument error.
fn int(lua: &Lua, v: &Value) -> i64 {
    match v {
        Value::Integer(i) => *i,
        Value::Number(n) => *n as i64,
        Value::String(_) => lua.coerce_number(v.clone()).ok().flatten().map_or(0, |n| n as i64),
        _ => 0,
    }
}

fn float(lua: &Lua, v: &Value) -> f32 {
    match v {
        Value::Integer(i) => *i as f32,
        Value::Number(n) => *n as f32,
        Value::String(_) => lua.coerce_number(v.clone()).ok().flatten().unwrap_or(0.0) as f32,
        _ => 0.0,
    }
}

/// `n`'s low `bits` bits, as the wire writer keeps them.
fn low(n: i64, bits: u32) -> u64 {
    (n as u64) & ((1u64 << bits) - 1)
}

/// One filter table (`FUN_14075f140`): `nType` (`MarketplaceLib.ItemAuctionFilterData`) and its fields, as the stock
/// `MarketplaceAuction` addon writes them (`GetBuyFilterOptions`):
///
/// - 0 `ItemAuctionFilterPropertyMin` / 1 `PropertyMax`: `eProperty`, and `fMin` / `fMax`;
/// - 2 `ItemAuctionFilterLevel` and 3 `ItemAuctionFilterQuality`: `nMin`, `nMax`;
/// - 4 `ItemAuctionFilterRuneSlot`: `eMicrochipType`, `nMin`;
/// - 5 `ItemAuctionFilterBuyoutMax`: `monMax`, a `Game.Money` (or a number);
/// - 6 `ItemAuctionFilterEquippableBy`: `eRace`, `eClass`, `eFaction`, `nLevel`, or the player's own with
///   `bUsePlayer`.
///
/// **PROVISIONAL:** the keys for property max (`fMax`) and the equippable fields come from the spec
/// (`spec/protocol/_STRUCTS.md`, `AuctionFilter*`), not from a stock call (the addon passes only `nType` for 6 and
/// never uses 1); that `bUsePlayer` switches to the player's race, class, faction (`Faction2`, the unit's faction object)
/// and level is the spec's reading. A missing field is 0, and values are cut to their wire widths. A table whose
/// `nType` is not 0..6 gives no filter (whether `FUN_14075f140` raises an error for it is not established).
fn search_filter(lua: &Lua, t: &Table) -> mlua::Result<Option<AuctionSearchFilter>> {
    let get = |k: &str| t.get::<Value>(k);
    let n = |k: &str| -> mlua::Result<i64> { Ok(int(lua, &get(k)?)) };
    let property = |value: &str| -> mlua::Result<AuctionFilterPropertyValue> {
        Ok(AuctionFilterPropertyValue { property_id: low(n("eProperty")?, 8) as u8, value: float(lua, &get(value)?) })
    };
    let body = match n("nType")? {
        0 => AuctionSearchFilterBody::PropertyMin(property("fMin")?),
        1 => AuctionSearchFilterBody::PropertyMax(property("fMax")?),
        2 => AuctionSearchFilterBody::Level(AuctionFilterU32Range {
            min_val: low(n("nMin")?, 32) as u32,
            max_val: low(n("nMax")?, 32) as u32,
        }),
        3 => AuctionSearchFilterBody::Quality(AuctionFilterQualityRange {
            min_quality: low(n("nMin")?, 4) as u8,
            max_quality: low(n("nMax")?, 4) as u8,
        }),
        4 => AuctionSearchFilterBody::RuneSlot(AuctionFilterRuneSlot {
            microchip_type: low(n("eMicrochipType")?, 5) as u8,
            min_slots: low(n("nMin")?, 32) as u32,
        }),
        5 => {
            let v = get("monMax")?;
            let amount = crate::money::money_of(&v).map_or_else(|| int(lua, &v), |m| m.amount);
            AuctionSearchFilterBody::BuyoutMax(AuctionFilterBuyoutMax { max_buyout: amount as u64 })
        }
        6 => {
            let me = if truthy(&get("bUsePlayer")?) {
                units(lua).and_then(|u| {
                    let p = u.get(u.player()?)?;
                    Some((p.race.into(), p.class_id.into(), p.faction.into(), p.level.into()))
                })
            } else {
                None
            };
            let (race, class, faction, level) = match me {
                Some(p) => p,
                None => (n("eRace")?, n("eClass")?, n("eFaction")?, n("nLevel")?),
            };
            AuctionSearchFilterBody::EquippableBy(AuctionFilterEquippableBy {
                race_id: low(race, 14) as u16,
                class_id: low(class, 14) as u16,
                faction_id: low(faction, 14) as u16,
                max_level: low(level, 32) as u32,
            })
        }
        _ => return Ok(None),
    };
    Ok(Some(AuctionSearchFilter { body }))
}

/// The search builder `FUN_14075fd90`, with the arguments after the first: `(nPage, eSortType, bReverse, tFilters,
/// bArg6, bArg7, ePropertySort)`. Fills `req` (whose family, category, type and item ids the caller set) and queues it,
/// unless those are all empty.
///
/// The sort type is at most 3 (`MarketplaceLib.AuctionSort`), else "invalid sort type". The flags are 1 for
/// `bReverse`, 2 and 4 for the sixth and seventh arguments (whose meaning is not known; the stock addon passes nil).
/// The filters are a table of up to 6 filter tables ([`search_filter`]): "must be a table of filter tables" for a
/// value that is not a table, "number of filters may not exceed 6" past that. A property sort needs the eighth
/// argument, a property id up to 0xc4: "sort type 'AuctionSort.Property' requires a property to sort by" without one;
/// the property is 0 for the other sorts.
///
/// **PROVISIONAL:** the order the checks run in; nil for the filters as no filters (the stock addon passes nil); a
/// filters argument that is neither nil nor a table raising the filter table error.
pub(crate) fn request_item_auctions(lua: &Lua, mut req: RequestItemAuctions, args: &[Value]) -> mlua::Result<()> {
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    req.page = low(int(lua, &arg(0)), 32) as u32;
    let sort = int(lua, &arg(1));
    if !(0..=i64::from(SORT_PROPERTY)).contains(&sort) {
        return Err(mlua::Error::runtime("invalid sort type"));
    }
    req.sort_type = sort as u8;
    req.search_flags = u32::from(truthy(&arg(2))) | u32::from(truthy(&arg(4))) << 1 | u32::from(truthy(&arg(5))) << 2;
    match arg(3) {
        Value::Nil => {}
        Value::Table(t) => {
            for pair in t.pairs::<Value, Value>() {
                let (_, v) = pair?;
                let Value::Table(f) = v else { return Err(mlua::Error::runtime("must be a table of filter tables")) };
                if req.filters.len() == MAX_SEARCH_FILTERS {
                    return Err(mlua::Error::runtime(format!(
                        "number of filters may not exceed {MAX_SEARCH_FILTERS}"
                    )));
                }
                if let Some(filter) = search_filter(lua, &f)? {
                    req.filters.push(filter);
                }
            }
        }
        _ => return Err(mlua::Error::runtime("must be a table of filter tables")),
    }
    if sort as u32 == SORT_PROPERTY {
        let property = match arg(6) {
            v @ (Value::Integer(_) | Value::Number(_)) => Some(int(lua, &v)),
            _ => None,
        };
        let Some(property) = property.filter(|p| (0..=MAX_PROPERTY).contains(p)) else {
            return Err(mlua::Error::runtime("sort type 'AuctionSort.Property' requires a property to sort by"));
        };
        req.sort_property = property as u8;
    }
    if req.family_id == 0 && req.category_id == 0 && req.type_id == 0 && req.item_ids.is_empty() {
        return Ok(());
    }
    if let Some(u) = units(lua) {
        u.push_request(ClientRequest::RequestItemAuctions(req));
    }
    Ok(())
}

/// `RequestItemAuctionsByItems(tItemIds, ...)` (`FUN_140760460`): the item ids, then [`request_item_auctions`].
///
/// The first argument is a table of item ids, each an `Item2` row with item data (`DAT_140c65bc0`): "must be a table
/// of item ids" for anything else, "invalid item id: <id>" for an id without data, "number of items may not exceed
/// 10" past ten ids. An empty table sends nothing. **PROVISIONAL:** the ids are read in `lua_next` order, and the
/// count error is raised at the eleventh id, after the ids before it were checked.
fn request_by_items(lua: &Lua, args: mlua::MultiValue) -> mlua::Result<()> {
    let args: Vec<Value> = args.into_iter().collect();
    let Some(Value::Table(ids)) = args.first() else { return Err(mlua::Error::runtime("must be a table of item ids")) };
    let data = crate::item::data(lua);
    let mut req = RequestItemAuctions::default();
    for pair in ids.pairs::<Value, Value>() {
        let (_, v) = pair?;
        let id = int(lua, &v);
        if req.item_ids.len() == MAX_SEARCH_IDS {
            return Err(mlua::Error::runtime(format!("number of items may not exceed {MAX_SEARCH_IDS}")));
        }
        match u32::try_from(id).ok().filter(|id| data.items.contains_key(id)) {
            Some(id) => req.item_ids.push(id),
            None => return Err(mlua::Error::runtime(format!("invalid item id: {id}"))),
        }
    }
    request_item_auctions(lua, req, &args[1..])
}

/// `MarketplaceLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct MarketplaceLib;

impl ApiModule for MarketplaceLib {
    fn name(&self) -> &'static str {
        "MarketplaceLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "MarketplaceLib")?;
        t.set(
            "RequestOwnedItemAuctions",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.push_request(ClientRequest::RequestOwnedItemAuctions(openstar_wire::RequestOwnedItemAuctions {}));
                }
                Ok(())
            })?,
        )?;
        t.set(
            "RequestOwnedCommodityOrders",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.push_request(ClientRequest::RequestOwnedCommodityOrders(
                        openstar_wire::RequestOwnedCommodityOrders {},
                    ));
                }
                Ok(())
            })?,
        )?;
        t.set(
            "RequestCommodityInfo",
            lua.create_function(|lua, v: Value| {
                // FUN_14075f0d0: nothing for item id 0. The id is written in 18 bits.
                let id = low(int(lua, &v), 32) as u32;
                if id != 0 {
                    if let Some(u) = units(lua) {
                        u.push_request(ClientRequest::RequestCommodityInfo(openstar_wire::RequestCommodityInfo {
                            item_id: id & 0x3ffff,
                        }));
                    }
                }
                Ok(())
            })?,
        )?;
        t.set("RequestItemAuctionsByItems", lua.create_function(request_by_items)?)?;
        Ok(t)
    }
}
