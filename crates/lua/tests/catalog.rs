//! The generated library catalogue: hand-written libraries agree with it, and a catalogue library registers its
//! constants and natives.

use std::rc::Rc;

use openstar_lua::catalog::{self, Const, LibRows};
use openstar_lua::mlua::{Lua, Table, Value};
use openstar_lua::{
    AccountItemLib, GroupLib, MatchMakingLib, MatchingGameLib, PublicEventLib, StorefrontLib, PlayerPathLib, ApiModule, CatalogLib, CombatFloaterLib, DialogSysLib, GameInfo, GameLib, ItemLib, LuaRuntime, MoneyLib,
    P2PTradingLib, PathEpisodeLib, PathMissionLib, QuestLogLib, EpisodeLib, QuestLib, SpellLib, UnitLib,
};

/// Compare every constant the catalogue lists for a library with the table a module builds.
fn compare(lua: &Lua, path: &str, t: &Table, entries: &[(&str, Const)], out: &mut Vec<String>) {
    for (k, c) in entries {
        let here = format!("{path}.{k}");
        let got: Value = t.raw_get(*k).unwrap();
        match (c, &got) {
            (Const::Table(inner), Value::Table(sub)) => compare(lua, &here, sub, inner, out),
            (Const::Table(_), _) => out.push(format!("{here}: missing table (got {got:?})")),
            (c, got) => {
                let want = catalog::const_value(lua, c).unwrap();
                let (Some(a), Some(b)) = (number(&want), number(got)) else {
                    out.push(format!("{here}: missing (want {want:?})"));
                    continue;
                };
                if a != b {
                    out.push(format!("{here}: {b} but the client sets {a}"));
                }
            }
        }
    }
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Integer(i) => Some(*i as f64),
        Value::Number(n) => Some(*n),
        _ => None,
    }
}

#[test]
fn hand_written_libraries_match_the_catalogue() {
    let lua = Lua::new();
    let modules: Vec<Box<dyn ApiModule>> = vec![
        Box::new(GameLib::new(Rc::new(GameInfo::default()))),
        Box::new(UnitLib),
        Box::new(SpellLib),
        Box::new(CombatFloaterLib::new()),
        Box::new(DialogSysLib),
        Box::new(QuestLib),
        Box::new(PathMissionLib),
        Box::new(PathEpisodeLib),
        Box::new(QuestLogLib),
        Box::new(EpisodeLib),
        Box::new(P2PTradingLib),
        Box::new(ItemLib),
        Box::new(MoneyLib),
        Box::new(PlayerPathLib),
        Box::new(AccountItemLib::default()),
        Box::new(GroupLib),
        Box::new(MatchingGameLib),
        Box::new(MatchMakingLib),
        Box::new(PublicEventLib),
        Box::new(StorefrontLib),
    ];
    let mut mismatches = Vec::new();
    for m in &modules {
        let def = catalog::lib(m.name()).unwrap_or_else(|| panic!("{} is not in the catalogue", m.name()));
        assert_eq!(m.preload(), def.preload, "{}: preload", m.name());
        let t = m.build(&lua).unwrap();
        compare(&lua, m.name(), &t, def.constants, &mut mismatches);
    }
    assert!(mismatches.is_empty(), "{} differences:\n{}", mismatches.len(), mismatches.join("\n"));
}

#[test]
fn a_catalogue_library_has_the_clients_constants_and_natives() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(CatalogLib::new("MarketplaceLib")).unwrap();
    let out: Vec<String> = rt
        .eval(
            "t",
            "assert(MarketplaceLib == nil) require 'MarketplaceLib' \
             local ok, err = pcall(MarketplaceLib.GetCommodityFamilies) \
             return MarketplaceLib.kAuctionSearchPageSize, MarketplaceLib.kMaxCommodityOrder, \
             MarketplaceLib.kfCommodityBuyOrderTaxMultiplier, ok, err",
        )
        .unwrap()
        .iter()
        .map(|v| format!("{v:?}"))
        .collect();
    // No GameFormula rows here: the formula constants take the client's fallbacks (FUN_140761170).
    assert_eq!(out[0], "Integer(30)");
    assert_eq!(out[1], "Integer(200)");
    assert_eq!(out[2], format!("Number({})", 0.02f32 as f64));
    assert_eq!(out[3], "Boolean(false)");
    assert!(out[4].contains("MarketplaceLib.GetCommodityFamilies is not implemented"), "{}", out[4]);
}

#[test]
fn a_hand_written_library_gets_its_unbuilt_natives_as_errors() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let out: Vec<String> = rt
        .eval("t", "require 'GameLib' local ok, err = pcall(GameLib.GetAccountRealmCharacter) return ok, err")
        .unwrap()
        .iter()
        .map(|v| format!("{v:?}"))
        .collect();
    assert_eq!(out[0], "Boolean(false)");
    assert!(out[1].contains("GameLib.GetAccountRealmCharacter is not implemented (client FUN_1406f6380)"), "{}", out[1]);
}

#[test]
fn row_constants_come_from_the_attached_rows() {
    let mut rt = LuaRuntime::new().unwrap();
    let mut rows = LibRows::default();
    rows.tables.insert("ChatChannel", vec![(4, "Say".into()), (9, "Zone".into())]);
    rows.tables.insert("GuildPerk", vec![(3, "BankTab2".into())]);
    rows.tables.insert("StoreLink", vec![(1, "Pets".into())]);
    rows.tables.insert("SoundUIContext", vec![(9, "PlayUIBagClose".into())]);
    rt.attach_lib_rows(Rc::new(rows));
    rt.register_catalog().unwrap();
    let out: Vec<String> = rt
        .eval(
            "t",
            "require 'ChatSystemLib' require 'GuildLib' require 'StorefrontLib' \
             return ChatSystemLib.ChatChannel_Say, ChatSystemLib.ChatChannel_Zone, GuildLib.Perk.BankTab2, \
             StorefrontLib.CodeEnumStoreLink.Signature, StorefrontLib.CodeEnumStoreLink.Pets, Sound.PlayUIBagClose",
        )
        .unwrap()
        .iter()
        .map(|v| format!("{v:?}"))
        .collect();
    assert_eq!(out, ["Integer(4)", "Integer(9)", "Integer(3)", "Integer(-1)", "Integer(1)", "Integer(9)"]);
}

#[test]
fn register_catalog_adds_only_the_missing_libraries() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(QuestLib).unwrap();
    let added = rt.register_catalog().unwrap();
    assert!(!added.contains(&"Quest"));
    assert!(added.contains(&"GroupLib"));
    // Sound, Tooltip and ApolloCursor are registered eagerly in every environment, the rest through preload.
    let out: Vec<String> = rt
        .eval("t", "return Sound ~= nil, Tooltip.TooltipGenerateType_Spell, GroupLib == nil")
        .unwrap()
        .iter()
        .map(|v| format!("{v:?}"))
        .collect();
    assert_eq!(out, ["Boolean(true)", "Integer(4)", "Boolean(true)"]);
}

#[test]
fn tooltip_forms_are_nil_until_replaced() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(openstar_lua::TooltipLib).unwrap();
    let r = rt
        .eval("t", "return Tooltip.GetSpellTooltipForm({}, nil, nil), Tooltip.GetItemTooltipForm(), Tooltip.TooltipGenerateType_Default")
        .unwrap();
    let r: Vec<String> = r.iter().map(|v| format!("{v:?}")).collect();
    assert_eq!(r, ["Nil", "Nil", "Integer(0)"]);
}

#[test]
fn is_tests_the_value_against_the_class() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(openstar_lua::MoneyLib).unwrap();
    rt.register_catalog().unwrap();
    let out: Vec<String> = rt
        .eval(
            "t",
            "require 'Contract' require 'PublicEventObjective' require 'SoldierEvent' require 'Money' \
             require 'QuestHub' require 'ChatChannelLib' \
             return Contract.is({}), PublicEventObjective.is(nil), SoldierEvent.is(Money.new()), \
             type(QuestHub.is), type(ChatChannelLib.is)",
        )
        .unwrap()
        .iter()
        .map(|v| format!("{v:?}"))
        .collect();
    assert_eq!(
        out,
        ["Boolean(false)", "Boolean(false)", "Boolean(false)", r#"String("function")"#, r#"String("function")"#]
    );
}
