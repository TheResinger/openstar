//! `GameLib.GetPrimeLevelAchieved` (`FUN_140708d50` -> `FUN_1403fa980`) over 0x01B2 PlayerPrimeLevels.

use std::rc::Rc;

use openstar_lua::content_finder::{ContentFinderData, MatchWorldRow, VeteranTierRow};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, GroupPrimeLevel, PlayerPrimeLevels};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

fn data() -> ContentFinderData {
    let mut d = ContentFinderData::default();
    let world = |scaling, offset, max| MatchWorldRow {
        veteran_tier_scaling_type: scaling,
        prime_level_offset: offset,
        prime_level_max: max,
        ..Default::default()
    };
    // Scaling type 1 tops out at prime level 10: worlds 100 and 200 allow 10 and 4, world 300's type has no tiers.
    d.worlds.insert(100, world(1, 0, 50));
    d.worlds.insert(200, world(1, 0, 4));
    d.worlds.insert(300, world(3, 0, 50));
    d.veteran_tiers = (1..=10).map(|p| VeteranTierRow { prime_level: p, scaling_type: 1, menace: 0 }).collect();
    d
}

fn achieved(rt: &LuaRuntime, worlds: &str) -> String {
    let code = format!(
        "local g = require('GameLib') local t = {{}} \
         for _, w in ipairs({{ {worlds} }}) do t[#t + 1] = g.GetPrimeLevelAchieved(w) end \
         return table.concat(t, ' ')"
    );
    rt.lua().load(code).eval::<String>().unwrap()
}

#[test]
fn prime_levels_come_from_0x01b2_capped_by_the_world() {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_content_finder(data()));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();

    // No entries: 1, but never past the world's cap (0 for a world without tiers or without a row).
    assert_eq!(achieved(&rt, "100, 200, 300, 999"), "1 1 0 0");

    let entry = |world_id, level| GroupPrimeLevel { world_id, level };
    units.apply(&AnyMessage::PlayerPrimeLevels(PlayerPrimeLevels {
        entries: vec![entry(100, 7), entry(200, 9), entry(100, 3), entry(300, 2)],
    }));
    // The first entry for a world counts; world 200 is capped at its primeLevelMax.
    assert_eq!(achieved(&rt, "100, 200, 300, 999"), "7 4 0 0");

    // A later 0x01B2 replaces the list.
    units.apply(&AnyMessage::PlayerPrimeLevels(PlayerPrimeLevels { entries: vec![entry(200, 2)] }));
    assert_eq!(achieved(&rt, "100, 200"), "1 2");

    assert!(rt.lua().load("require('GameLib').GetPrimeLevelAchieved()").exec().is_err());
}
