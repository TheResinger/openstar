//! `GameLib.GetPrimeLevelAchieved` (`FUN_140708d50` -> `FUN_1403fa980`) and `GetPrimeLevelsAchieved`
//! (`FUN_1407089c0`) over 0x01B2 PlayerPrimeLevels, and the current world's `GetWorldMaxPrimeLevel`
//! (`FUN_140708dd0`) and `GetWorldHeroismMenaceLevel` (`0x140708e60`).

use std::rc::Rc;

use openstar_lua::content_finder::{ContentFinderData, MatchWorldRow, VeteranTierRow};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, GroupPrimeLevel, PlayerPrimeLevels};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

fn data() -> ContentFinderData {
    let mut d = ContentFinderData::default();
    let world = |scaling, offset, max, flags, name_text| MatchWorldRow {
        veteran_tier_scaling_type: scaling,
        prime_level_offset: offset,
        prime_level_max: max,
        flags,
        name_text,
        heroism_menace_level: name_text / 10,
        ..Default::default()
    };
    // Scaling type 1 tops out at prime level 10: worlds 100 and 200 allow 10 and 4, world 300's type has no tiers.
    // Worlds 100 and 300 have flag 0x40.
    d.worlds.insert(100, world(1, 0, 50, 0x41, 1000));
    d.worlds.insert(200, world(1, 0, 4, 0x1, 2000));
    d.worlds.insert(300, world(3, 0, 50, 0x40, 3000));
    d.texts.insert(1000, "Stormtalon".into());
    d.texts.insert(3000, "Skullcano".into());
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

fn listed(rt: &LuaRuntime) -> String {
    let code = "local t = {} for i, e in ipairs(require('GameLib').GetPrimeLevelsAchieved()) do \
                t[#t + 1] = i .. ':' .. e.strWorldName .. '=' .. e.nLevel end return table.concat(t, ' ')";
    rt.lua().load(code).eval::<String>().unwrap()
}

#[test]
fn achieved_list_and_the_current_world() {
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_content_finder(data()));
    let info = Rc::new(GameInfo::default());
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    assert_eq!(listed(&rt), "");

    let entry = |world_id, level| GroupPrimeLevel { world_id, level };
    units.apply(&AnyMessage::PlayerPrimeLevels(PlayerPrimeLevels {
        entries: vec![entry(300, 2), entry(200, 9), entry(999, 5), entry(100, 0), entry(100, 12)],
    }));
    // Flag-0x40 worlds with a level, uncapped, in 0x01B2's order.
    assert_eq!(listed(&rt), "1:Skullcano=2 2:Stormtalon=12");

    let current = |rt: &LuaRuntime| {
        let code = "local g = require('GameLib') \
                    return g.GetWorldMaxPrimeLevel() .. ' ' .. g.GetWorldHeroismMenaceLevel()";
        rt.lua().load(code).eval::<String>().unwrap()
    };
    assert_eq!(current(&rt), "0 0");
    info.world_id.set(100);
    assert_eq!(current(&rt), "10 100");
    info.world_id.set(200);
    assert_eq!(current(&rt), "4 200");
}
