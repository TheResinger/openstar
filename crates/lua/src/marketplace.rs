//! `MarketplaceLib` (preloaded): the commodity exchange and the auction house: the browse trees, the limits, the
//! auction deposit and the requests for orders and auctions.
//!
//! `RequestOwnedItemAuctions` (`FUN_1407607f0`) sends the empty 0x03ED and `RequestOwnedCommodityOrders`
//! (`FUN_14075f110`) the empty 0x03EC, each through `FUN_1403f4900(DAT_140c65898, opcode, ..)`, and return
//! nothing (`spec/protocol/0x03ED-RequestOwnedItemAuctions.md`, `0x03EC-RequestOwnedCommodityOrders.md`).
//!
//! `RequestCommodityInfo(nItemId)` (`FUN_14075f0d0`) sends 0x03E6 for a nonzero item id
//! (`spec/protocol/0x03E6-RequestCommodityInfo.md`). `RequestItemAuctionsByItems` (`FUN_140760460`) and
//! `RequestItemAuctionsByFamily` / `ByCategory` / `ByType` (`FUN_140760340` / `FUN_1407603a0` / `FUN_140760400`)
//! build 0x07DC through the search builder `FUN_14075fd90`; see [`request_item_auctions`].
//!
//! ## The browse trees
//!
//! Two trees of the `Item2` rows, the commodities (`DAT_140c65bb8`, filter `0x1406197b0`) and the auctionable
//! items (`DAT_140c65bc0`, filter `0x1406198c0`, the same test as `FUN_14041fb40`), built by `FUN_1404cd630`
//! ([`BrowseTree::build`]). Both filters need `bindFlags & 8` clear, `flags & 0xc0` clear, no
//! `expirationTimeMinutes` and the kinds' flag 0x80; a commodity has kind flag 0x8000, an auctionable item has
//! neither 0x8000 nor 0x10000.
//!
//! - `GetCommodityFamilies` / `GetAuctionableFamilies` (`FUN_14075de40` / `FUN_14075de50`, both `FUN_14075db50`):
//!   `{ { nId, strName }, ... }`, the families.
//! - `Get*Categories(nFamilyId)` / `Get*Types(nCategoryId)` (`FUN_14075e0e0` / `e0f0`, `FUN_14075e380` / `e390`):
//!   the categories of a family, the types of a category, the same way; nothing for id 0, an empty table for an id
//!   the tree lacks.
//! - `Get*Items(nTypeId)` (`FUN_14075e7b0` / `e7c0`): the items of a type, `{ nId, strName }`.
//! - `SearchCommodityItems` / `SearchAuctionableItems(strSearch, nFamily, nCategory, nType, fnFilter)`
//!   (`FUN_14075f090` / `FUN_14075f0b0`, both `FUN_14075e7d0`): see [`search`].
//!
//! ## Limits and costs
//!
//! - `GetMaxAuctions` / `GetMaxBids` / `GetMaxCommodityOrders` (`FUN_140760cf0` / `e70` / `ff0`): the integer reward
//!   properties 17 / 16 / 15 (object 0) in the world's tree (`world + 0x1c00`), 0 when absent or not integers.
//! - `GetAuctionsLimit` / `GetBidsLimit` / `GetCommodityLimit(nTier)` (`FUN_140760d90` / `f10` / `FUN_140761090`):
//!   the same properties in the static tree of a premium tier (`FUN_140436d70`, the highest when no number is
//!   given, clamped to it).
//! - `GetItemAuctionCost(itemData)` (`FUN_140760820`): see [`auction_cost`].
//! - `GetItemProperties` (`FUN_140760970`): the `UnitProperty2` rows with a `tooltipDisplayOrder`, flags 4 and 0x10
//!   and not 8, and a name, in table order, as `{ nId, strDisplayName, nSortOrder }`.
//!
//! Not yet: the replies (0x064D OwnedItemAuctions, 0x024C CommodityInfoResults, 0x0563 ItemAuctionSearchResults
//! and the commodity order list) and the order, bid and auction requests.

use std::collections::HashMap;
use std::rc::Rc;

use mlua::{Lua, Table, Value};
use openstar_wire::{
    AuctionFilterBuyoutMax, AuctionFilterEquippableBy, AuctionFilterPropertyValue, AuctionFilterQualityRange,
    AuctionFilterRuneSlot, AuctionFilterU32Range, AuctionSearchFilter, AuctionSearchFilterBody, RequestItemAuctions,
};

use crate::item::{ItemData, ItemDef, LuaItem};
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
/// The first argument is a table of item ids, each an auctionable `Item2` row (the tree `DAT_140c65bc0`'s filter,
/// [`auctionable`]): "must be a table of item ids" for anything else, "invalid item id: <id>" for any other id, "number of items may not exceed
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
        match u32::try_from(id).ok().filter(|id| data.items.get(id).is_some_and(auctionable)) {
            Some(id) => req.item_ids.push(id),
            None => return Err(mlua::Error::runtime(format!("invalid item id: {id}"))),
        }
    }
    request_item_auctions(lua, req, &args[1..])
}

/// `RequestItemAuctionsByFamily` / `ByCategory` / `ByType(nId, ...)` (`FUN_140760340` / `FUN_1407603a0` /
/// `FUN_140760400`): the id (`FUN_140056d60`) as the request's family, category or type, then
/// [`request_item_auctions`]; nothing for id 0. The id is written in 14 bits.
fn request_by_kind(lua: &Lua, args: mlua::MultiValue, set: fn(&mut RequestItemAuctions, u32)) -> mlua::Result<()> {
    let args: Vec<Value> = args.into_iter().collect();
    let id = low(int(lua, args.first().unwrap_or(&Value::Nil)), 32) as u32;
    if id == 0 {
        return Ok(());
    }
    let mut req = RequestItemAuctions::default();
    set(&mut req, id);
    request_item_auctions(lua, req, &args[1..])
}

/// What both tree filters need (`0x1406197b0`, `0x1406198c0`): not bound on pickup (`bindFlags & 8`), neither of
/// `flags & 0xc0`, no expiry, and kind flag 0x80.
fn tradeable(d: &ItemDef) -> bool {
    d.bind_flags & 8 == 0 && d.flags & 0xc0 == 0 && d.expiration_minutes == 0 && d.kind_flags & 0x80 != 0
}

/// The commodity tree's filter (`0x1406197b0`): kind flag 0x8000.
pub fn commodity(d: &ItemDef) -> bool {
    tradeable(d) && d.kind_flags & 0x8000 != 0
}

/// The auctionable tree's filter (`0x1406198c0`, `FUN_14041fb40`): neither kind flag 0x8000 nor 0x10000.
pub fn auctionable(d: &ItemDef) -> bool {
    tradeable(d) && d.kind_flags & 0x8000 == 0 && d.kind_flags & 0x10000 == 0
}

/// One browse tree (`FUN_1404cd630`): each list sorted by name, case-insensitively (`FUN_14018e2c0`; the
/// comparators `FUN_1404cd5e0` and `FUN_1404ce1b0`).
#[derive(Debug, Default)]
pub struct BrowseTree {
    /// Every item that passes the filter.
    pub items: Vec<u32>,
    /// The items by `item2TypeId`.
    pub type_items: HashMap<u32, Vec<u32>>,
    /// The types by their `Item2CategoryId`.
    pub category_types: HashMap<u32, Vec<u32>>,
    /// The categories by their `item2FamilyId`.
    pub family_categories: HashMap<u32, Vec<u32>>,
    /// The families.
    pub families: Vec<u32>,
}

impl BrowseTree {
    /// Every `Item2` row with a name that passes `filter`, under its type; each type with a name under its
    /// category, each category with a name under its family, and each family with a name.
    pub fn build(d: &ItemData, filter: fn(&ItemDef) -> bool) -> BrowseTree {
        let named = |text: u32| !d.text(text).is_empty();
        let sort = |ids: &mut Vec<u32>, name: &dyn Fn(u32) -> u32| {
            ids.sort_by_cached_key(|&id| (crate::chat_text::fold(d.text(name(id))), id));
        };
        let mut tree = BrowseTree::default();
        for (&id, def) in &d.items {
            if named(def.name_text) && filter(def) {
                tree.items.push(id);
                tree.type_items.entry(def.item_type).or_default().push(id);
            }
        }
        let item_name = |id: u32| d.items[&id].name_text;
        sort(&mut tree.items, &item_name);
        for list in tree.type_items.values_mut() {
            sort(list, &item_name);
        }
        let group = |keys: Vec<u32>, rows: &HashMap<u32, crate::item::ItemKindRow>| {
            let mut out: HashMap<u32, Vec<u32>> = HashMap::new();
            for id in keys {
                if let Some(row) = rows.get(&id).filter(|r| named(r.text_id)) {
                    out.entry(row.parent).or_default().push(id);
                }
            }
            for list in out.values_mut() {
                sort(list, &|id| rows[&id].text_id);
            }
            out
        };
        tree.category_types = group(tree.type_items.keys().copied().collect(), &d.types);
        tree.family_categories = group(tree.category_types.keys().copied().collect(), &d.categories);
        tree.families =
            tree.family_categories.keys().copied().filter(|id| d.families.get(id).is_some_and(|r| named(r.text_id))).collect();
        sort(&mut tree.families, &|id| d.families[&id].text_id);
        tree
    }
}

/// Both trees, built on first use from the item data they were built from.
struct BrowseTrees {
    source: Rc<ItemData>,
    commodity: BrowseTree,
    auctionable: BrowseTree,
}

#[derive(Clone, Copy)]
enum Tree {
    Commodity,
    Auctionable,
}

fn trees(lua: &Lua) -> Rc<BrowseTrees> {
    let d = crate::item::data(lua);
    if let Some(t) = lua.app_data_ref::<Rc<BrowseTrees>>() {
        if Rc::ptr_eq(&t.source, &d) {
            return Rc::clone(&t);
        }
    }
    let t = Rc::new(BrowseTrees {
        commodity: BrowseTree::build(&d, commodity),
        auctionable: BrowseTree::build(&d, auctionable),
        source: d,
    });
    lua.set_app_data(Rc::clone(&t));
    t
}

impl BrowseTrees {
    fn get(&self, tree: Tree) -> &BrowseTree {
        match tree {
            Tree::Commodity => &self.commodity,
            Tree::Auctionable => &self.auctionable,
        }
    }
}

/// `{ { nId, strName }, ... }` for `ids`, named by `name`.
fn id_name_list(lua: &Lua, ids: &[u32], name: impl Fn(u32) -> String) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    for &id in ids {
        let e = lua.create_table()?;
        e.set("nId", id)?;
        e.set("strName", name(id))?;
        t.raw_push(e)?;
    }
    Ok(t)
}

/// The list under a nonzero parent id: nothing for 0, empty for an id the tree lacks.
fn children(
    lua: &Lua,
    arg: &Value,
    pick: impl Fn(&BrowseTree, u32) -> Option<&Vec<u32>>,
    tree: Tree,
    name: impl Fn(&ItemData, u32) -> u32,
) -> mlua::Result<mlua::Variadic<Table>> {
    let id = low(int(lua, arg), 32) as u32;
    if id == 0 {
        return Ok(mlua::Variadic::new());
    }
    let trees = trees(lua);
    let d = &trees.source;
    let ids = pick(trees.get(tree), id).map_or(&[][..], Vec::as_slice);
    Ok(mlua::Variadic::from_iter([id_name_list(lua, ids, |id| d.text(name(d, id)).to_owned())?]))
}

/// `GameFormula` row whose `dataint0` caps a search's results (`FUN_14075e7d0`; 50 without the row).
const SEARCH_CAP_FORMULA: u32 = 1095;

/// `FUN_14075e7d0`: `(strSearch, nFamily, nCategory, nType, fnFilter)` over a tree. With a type it walks that type's
/// items, else every item, keeping those of the given family, category and type (each when nonzero) whose name
/// holds `strSearch` case-insensitively (`FUN_14018e5e0`; an empty search matches all) and for which `fnFilter`,
/// when given, returns true (called with the item's `Game.ItemData`). Returns the matches as `{ nId, strName }`,
/// at most `GameFormula` 1095 `dataint0` (50 without the row), and whether there were more.
///
/// A fifth argument that is neither nil nor a function raises "function expected, got <type>". **PROVISIONAL**:
/// the filter's result is read as Lua truth (nil skips the item too); the error's wording beyond the format
/// "%s expected, got %s".
fn search(lua: &Lua, tree: Tree, args: mlua::MultiValue) -> mlua::Result<(Table, bool)> {
    let args: Vec<Value> = args.into_iter().collect();
    let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Nil);
    let filter = match arg(4) {
        Value::Nil => None,
        Value::Function(f) => Some(f),
        // Lua 5.1's type name: mlua calls an integer "integer".
        Value::Integer(_) => return Err(mlua::Error::runtime("function expected, got number")),
        v => return Err(mlua::Error::runtime(format!("function expected, got {}", v.type_name()))),
    };
    let needle = match arg(0) {
        Value::String(s) => crate::chat_text::fold(&s.to_string_lossy()),
        v @ (Value::Integer(_) | Value::Number(_)) => lua.coerce_string(v)?.map_or(String::new(), |s| s.to_string_lossy()),
        _ => String::new(),
    };
    let [family, category, item_type] = [1, 2, 3].map(|i| low(int(lua, &arg(i)), 32) as u32);
    let cap = units(lua).map_or(50, |u| u.formulas().int(SEARCH_CAP_FORMULA, 0, 50)) as usize;
    let trees = trees(lua);
    let d = &trees.source;
    let tree = trees.get(tree);
    let ids = if item_type != 0 {
        tree.type_items.get(&item_type).map_or(&[][..], Vec::as_slice)
    } else {
        tree.items.as_slice()
    };
    let mut found = Vec::new();
    let mut more = false;
    for &id in ids {
        let def = &d.items[&id];
        if (family != 0 && def.family != family)
            || (category != 0 && def.category != category)
            || (item_type != 0 && def.item_type != item_type)
        {
            continue;
        }
        if !needle.is_empty() && !crate::chat_text::fold(d.text(def.name_text)).contains(&needle) {
            continue;
        }
        if let Some(f) = &filter {
            if !truthy(&f.call::<Value>(LuaItem::Data(id))?) {
                continue;
            }
        }
        if found.len() == cap {
            more = true;
            break;
        }
        found.push(id);
    }
    let t = id_name_list(lua, &found, |id| d.text(d.items[&id].name_text).to_owned())?;
    Ok((t, more))
}

/// `FUN_1403e01c0`: the deposit to auction `count` of an item, its sell price (the levels block's `+0x58`,
/// [`ItemDef::sell_price`]) times `GameFormula` 1049 `datafloat0` (0.25 without the row), truncated, at least its
/// `dataint0` (100), per item.
pub fn deposit(def: &ItemDef, count: u32, f: &openstar_rules::Formulas) -> u64 {
    let (_, sell) = def.sell_price(f);
    let rate = f.float(DEPOSIT_FORMULA, 0, 0.25);
    let min = i64::from(f.int(DEPOSIT_FORMULA, 0, 100) as i32);
    let each = ((sell as i64 as f32 * rate) as i64).max(min);
    (each as u64).wrapping_mul(u64::from(count))
}

/// `GameFormula` row of the auction deposit (`FUN_1403e01c0`).
const DEPOSIT_FORMULA: u32 = 1049;

/// `GetItemAuctionCost(itemData)` (`FUN_140760820`): for one of the player's items, the deposit ([`deposit`]) for
/// its stack (`item + 0x78`, 1 when 0), as credits. Nothing for nil or an item that is not an instance; "item is
/// not auctionable" when it needs a repair (`FUN_140569f10`) or fails the auctionable filter.
///
/// **PROVISIONAL**: the instance's virtual check (`vtable + 0x60`) is taken to pass; a value that is not a
/// `Game.ItemData` gives nothing (`FUN_140056ab0` may raise instead).
fn auction_cost(lua: &Lua, v: Value) -> mlua::Result<mlua::Variadic<crate::money::Money>> {
    let Some(inst) = crate::item::instance_of(lua, &v) else { return Ok(mlua::Variadic::new()) };
    let Some(u) = units(lua) else { return Ok(mlua::Variadic::new()) };
    let d = crate::item::data(lua);
    let Some(def) = d.items.get(&inst.item_id) else { return Ok(mlua::Variadic::new()) };
    let damaged = crate::item::needs_repair(def.max_durability(d.durability_bonus), inst.durability);
    if damaged || !auctionable(def) {
        return Err(mlua::Error::runtime("item is not auctionable"));
    }
    let count = if inst.stack_count == 0 { 1 } else { inst.stack_count };
    let cost = crate::money::Money::credits(deposit(def, count, u.formulas()) as i64);
    Ok(mlua::Variadic::from_iter([cost]))
}

/// `MarketplaceLib.GetMaxCommodityOrders`' reward property (`FUN_140760ff0`).
pub const MAX_COMMODITY_ORDERS: u32 = 15;
/// `MarketplaceLib.GetMaxBids`' reward property (`FUN_140760e70`).
pub const MAX_BIDS: u32 = 16;
/// `MarketplaceLib.GetMaxAuctions`' reward property (`FUN_140760cf0`).
pub const MAX_AUCTIONS: u32 = 17;

/// A static reward property at a tier (`FUN_140760d90` and its two siblings): the number argument when given,
/// clamped to the highest tier, else the highest; 0 unless an integer.
fn tier_limit(lua: &Lua, tier: &Value, property: u32) -> u32 {
    let max = crate::account_item::PREMIUM_TIER_MAX;
    let tier = match tier {
        Value::Integer(n) => *n as u32,
        Value::Number(n) => *n as i64 as u32,
        _ => max,
    };
    units(lua)
        .and_then(|u| u.static_reward_property(tier, property, 0, true))
        .map_or(0, |(kind, v)| if kind == 1 { v } else { 0 })
}

/// `GetItemProperties` (`FUN_140760970`).
fn item_properties(lua: &Lua) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(t) };
    for p in &u.rune_tables().properties {
        if p.tooltip_order == 0 || p.flags & 8 != 0 || p.flags & 4 == 0 || p.flags & 0x10 == 0 || p.name.is_empty() {
            continue;
        }
        let e = lua.create_table()?;
        e.set("nId", p.id)?;
        e.set("strDisplayName", p.name.as_str())?;
        e.set("nSortOrder", p.tooltip_order)?;
        t.raw_push(e)?;
    }
    Ok(t)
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
        t.set(
            "RequestItemAuctionsByFamily",
            lua.create_function(|lua, a| request_by_kind(lua, a, |r, id| r.family_id = low(id.into(), 14) as u16))?,
        )?;
        t.set(
            "RequestItemAuctionsByCategory",
            lua.create_function(|lua, a| request_by_kind(lua, a, |r, id| r.category_id = low(id.into(), 14) as u16))?,
        )?;
        t.set(
            "RequestItemAuctionsByType",
            lua.create_function(|lua, a| request_by_kind(lua, a, |r, id| r.type_id = low(id.into(), 14) as u16))?,
        )?;
        for (prefix, tree) in [("Commodity", Tree::Commodity), ("Auctionable", Tree::Auctionable)] {
            t.set(
                format!("Get{prefix}Families"),
                lua.create_function(move |lua, _: mlua::MultiValue| {
                    let trees = trees(lua);
                    let d = &trees.source;
                    id_name_list(lua, &trees.get(tree).families, |id| d.text(d.families[&id].text_id).to_owned())
                })?,
            )?;
            t.set(
                format!("Get{prefix}Categories"),
                lua.create_function(move |lua, v: Value| {
                    children(lua, &v, |t, id| t.family_categories.get(&id), tree, |d, id| d.categories[&id].text_id)
                })?,
            )?;
            t.set(
                format!("Get{prefix}Types"),
                lua.create_function(move |lua, v: Value| {
                    children(lua, &v, |t, id| t.category_types.get(&id), tree, |d, id| d.types[&id].text_id)
                })?,
            )?;
            t.set(
                format!("Get{prefix}Items"),
                lua.create_function(move |lua, v: Value| {
                    children(lua, &v, |t, id| t.type_items.get(&id), tree, |d, id| d.items[&id].name_text)
                })?,
            )?;
        }
        t.set("SearchCommodityItems", lua.create_function(|lua, a| search(lua, Tree::Commodity, a))?)?;
        t.set("SearchAuctionableItems", lua.create_function(|lua, a| search(lua, Tree::Auctionable, a))?)?;
        t.set("GetItemAuctionCost", lua.create_function(auction_cost)?)?;
        t.set("GetItemProperties", lua.create_function(|lua, _: mlua::MultiValue| item_properties(lua))?)?;
        for (name, property) in
            [("GetMaxAuctions", MAX_AUCTIONS), ("GetMaxBids", MAX_BIDS), ("GetMaxCommodityOrders", MAX_COMMODITY_ORDERS)]
        {
            t.set(
                name,
                lua.create_function(move |lua, _: mlua::MultiValue| {
                    Ok(units(lua).map_or(0, |u| u.reward_property_int(property, 0)))
                })?,
            )?;
        }
        for (name, property) in
            [("GetAuctionsLimit", MAX_AUCTIONS), ("GetBidsLimit", MAX_BIDS), ("GetCommodityLimit", MAX_COMMODITY_ORDERS)]
        {
            t.set(name, lua.create_function(move |lua, tier: Value| Ok(tier_limit(lua, &tier, property)))?)?;
        }
        Ok(t)
    }
}
