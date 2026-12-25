//! `GameLib.GetLevelUpUnlock` over the `LevelUpUnlock.tbl` rows.

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::level_up::LevelUpUnlockRow;
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow, Prerequisites};
use openstar_lua::{GameInfo, GameLib, LuaRuntime, UnitState, Units};

const EXILE: u32 = 167;
const DOMINION: u32 = 166;

fn prerequisite(kind: u32, comparison: u32, value: u32) -> PrerequisiteRow {
    let e = PrerequisiteEntry { kind, comparison, object: 0, value };
    PrerequisiteRow { flags: 0, entries: [e, PrerequisiteEntry::default(), PrerequisiteEntry::default()] }
}

/// Prerequisite 19 as `Prerequisite.tbl` has it (type 250, base faction == Exile) and 21 with a type not built.
pub fn prerequisites() -> Prerequisites {
    Prerequisites::from([(19, prerequisite(250, 1, EXILE)), (21, prerequisite(214, 1, 0))])
}

fn runtime() -> LuaRuntime {
    runtime_with(Some(EXILE)).0
}

/// The unlocks 190 (no prerequisite), 11 (prerequisite 19) and 12 (prerequisite 21), and a player of `faction`.
fn runtime_with(faction: Option<u32>) -> (LuaRuntime, Rc<Units>) {
    let contracts = LevelUpUnlockRow {
        id: 190,
        level: 50,
        type_id: 28,
        header: "New Feature".into(),
        description: "Contracts are available.".into(),
        icon: "Icon_Windows_UI_CRB_LevelUp_NewGeneralFeature".into(),
        ..Default::default()
    };
    let zone = LevelUpUnlockRow { id: 11, level: 6, type_id: 3, prerequisite: 19, ..Default::default() };
    let unbuilt = LevelUpUnlockRow { id: 12, level: 6, prerequisite: 21, ..Default::default() };
    let rows = HashMap::from([(190, contracts), (11, zone), (12, unbuilt)]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([])).with_level_up_unlocks(rows).with_prerequisites(prerequisites()),
    );
    if let Some(faction) = faction {
        units.insert(1, UnitState { initial_faction: faction, ..UnitState::default() });
        units.set_player(Some(1));
    }
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    (rt, units)
}

#[test]
fn an_unlock_is_its_row() {
    let rt = runtime();
    let got = rt
        .eval(
            "t",
            "require 'GameLib' local u = GameLib.GetLevelUpUnlock(GameLib.LevelUpUnlock.Contracts) \
             return u.nId, u.nLevel, u.nType, u.strHeader, u.strIcon, u.nExtraData, u.bViewed",
        )
        .unwrap();
    assert_eq!(
        format!("{got:?}"),
        r#"MultiValue([Integer(190), Integer(50), Integer(28), String("New Feature"), String("Icon_Windows_UI_CRB_LevelUp_NewGeneralFeature"), Integer(0), Boolean(false)])"#
    );
}

#[test]
fn unknown_ids_give_nothing() {
    let rt = runtime();
    assert_eq!(format!("{:?}", rt.eval("t", "require 'GameLib' return select('#', GameLib.GetLevelUpUnlock(9999))").unwrap()), "MultiValue([Integer(0)])");
}

#[test]
fn a_prerequisite_gates_the_unlock() {
    let get = "require 'GameLib' local u = GameLib.GetLevelUpUnlock(11) return u and u.nId";
    // Prerequisite 19: the player's base faction is Exile.
    let (rt, _) = runtime_with(Some(EXILE));
    assert_eq!(format!("{:?}", rt.eval("t", get).unwrap()), "MultiValue([Integer(11)])");
    let (rt, _) = runtime_with(Some(DOMINION));
    assert_eq!(format!("{:?}", rt.eval("t", get).unwrap()), "MultiValue([Nil])");
    // No player: the unlock does not apply.
    let (rt, _) = runtime_with(None);
    assert_eq!(format!("{:?}", rt.eval("t", get).unwrap()), "MultiValue([Nil])");
}

#[test]
fn a_prerequisite_the_checker_cannot_evaluate_raises() {
    let rt = runtime();
    let err = rt.eval("t", "require 'GameLib' return GameLib.GetLevelUpUnlock(12)").unwrap_err().to_string();
    assert!(err.contains("FUN_1404a2100"), "{err}");
}

mod pending {
    use std::collections::{BTreeSet, HashMap};
    use std::rc::Rc;

    use openstar_lua::level_up::{LevelUpState, LevelUpUnlockRow};
    use openstar_lua::openstar_rules::Formulas;
    use openstar_lua::openstar_wire::{
        AnyMessage, RegisterUnitCreature, RegisterUnitEntries88, RegisterUnitEntries88Body, RegisterUnitEntries88Tag0,
        RegisterUnitKindBody, RegisterWorldUnit,
    };
    use openstar_lua::{stat, GameInfo, GameLib, LuaRuntime, Units};

    const PLAYER: u32 = 1;

    fn row(id: u32, system: u32, level: u32) -> (u32, LevelUpUnlockRow) {
        (id, LevelUpUnlockRow { id, system, level, ..Default::default() })
    }

    /// A level-12 player and unlocks at levels 0, 3, 10, 12, 20 (system 0) and 2 (system 1, no paths known).
    fn runtime(extra: &[(u32, LevelUpUnlockRow)]) -> (LuaRuntime, Rc<Units>) {
        let mut rows: HashMap<u32, LevelUpUnlockRow> =
            HashMap::from([row(1, 0, 12), row(2, 0, 3), row(3, 0, 10), row(4, 0, 20), row(5, 0, 0), row(6, 1, 2)]);
        rows.extend(extra.iter().cloned());
        let units = Rc::new(
            Units::new(Formulas::from_rows([])).with_level_up_unlocks(rows).with_prerequisites(super::prerequisites()),
        );
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
            unit_id: PLAYER,
            kind_body_08: RegisterUnitKindBody::NonPlayer(RegisterUnitCreature::default()),
            entries_88: vec![RegisterUnitEntries88 {
                stat: stat::LEVEL,
                body: RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0: 12 }),
            }],
            ..Default::default()
        }));
        units.set_player(Some(PLAYER));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
        (rt, units)
    }

    const LIST: &str = "require 'GameLib' local t = GameLib.GetPendingLevelUpUnlocks() local s = '' \
        for i, u in ipairs(t) do s = s .. u.nId .. ':' .. u.nLevel .. (u.bViewed and 'v' or '') .. ' ' end return s";

    #[test]
    fn no_pending_set_gives_nothing() {
        let (rt, units) = runtime(&[]);
        let n = "require 'GameLib' return select('#', GameLib.GetPendingLevelUpUnlocks())";
        assert_eq!(format!("{:?}", rt.eval("t", n).unwrap()), "MultiValue([Integer(0)])");
        units.set_level_up_state(LevelUpState { pending: Some(BTreeSet::new()), ..Default::default() });
        units.set_player(None);
        assert_eq!(format!("{:?}", rt.eval("t", n).unwrap()), "MultiValue([Integer(0)])");
    }

    #[test]
    fn the_set_gains_the_unviewed_unlocks_up_to_the_level_sorted_by_level() {
        let (rt, units) = runtime(&[]);
        units.set_level_up_state(LevelUpState {
            viewed: BTreeSet::from([3]),
            // 4 was pending already and stays, though above the level.
            pending: Some(BTreeSet::from([4])),
        });
        assert_eq!(format!("{:?}", rt.eval("t", LIST).unwrap()), r#"MultiValue([String("2:3 1:12 4:20 ")])"#);
        assert_eq!(units.level_up_state().pending, Some(BTreeSet::from([1, 2, 4])));
    }

    #[test]
    fn a_viewed_pending_unlock_reads_viewed() {
        let (rt, units) = runtime(&[]);
        units.set_level_up_state(LevelUpState { viewed: BTreeSet::from([3]), pending: Some(BTreeSet::from([3])) });
        assert_eq!(format!("{:?}", rt.eval("t", LIST).unwrap()), r#"MultiValue([String("2:3 3:10v 1:12 ")])"#);
    }

    #[test]
    fn an_unviewed_unlock_is_added_only_when_its_prerequisite_passes() {
        // Prerequisite 19 needs an Exile; this player has no faction, so unlock 7 stays out.
        let mut gated = row(7, 0, 5);
        gated.1.prerequisite = 19;
        let (rt, units) = runtime(&[gated]);
        units.set_level_up_state(LevelUpState { pending: Some(BTreeSet::new()), ..Default::default() });
        assert_eq!(format!("{:?}", rt.eval("t", LIST).unwrap()), r#"MultiValue([String("2:3 3:10 1:12 ")])"#);
    }

    #[test]
    fn an_unviewed_unlock_with_an_unbuilt_prerequisite_raises() {
        let mut gated = row(7, 0, 5);
        gated.1.prerequisite = 21;
        let (rt, units) = runtime(&[gated]);
        units.set_level_up_state(LevelUpState { pending: Some(BTreeSet::new()), ..Default::default() });
        let err = rt.eval("t", LIST).unwrap_err().to_string();
        assert!(err.contains("FUN_1404a2100"), "{err}");
        // Viewed, it is not checked.
        units.set_level_up_state(LevelUpState { viewed: BTreeSet::from([7]), pending: Some(BTreeSet::new()) });
        assert_eq!(format!("{:?}", rt.eval("t", LIST).unwrap()), r#"MultiValue([String("2:3 3:10 1:12 ")])"#);
    }

    const FOR_LEVEL: &str = "require 'GameLib' local t = GameLib.GetUnlocksForLevel(...) \
        if t == nil then return 'none' end local s = '' for i, u in ipairs(t) do s = s .. u.nId .. (u.bViewed and 'v' or '') .. ' ' end return s";

    fn for_level(rt: &LuaRuntime, args: &str) -> String {
        format!("{:?}", rt.eval("t", &format!("return (function(...) {FOR_LEVEL} end)({args})")).unwrap())
    }

    #[test]
    fn unlocks_for_a_level_join_the_pending_set_unless_peeked() {
        // 8 and 9 sit at level -1 (any level); 9 is the other system's.
        let (rt, units) = runtime(&[row(8, 0, u32::MAX), row(9, 1, u32::MAX), row(10, 0, 12)]);
        assert_eq!(for_level(&rt, "12, 0, true"), r#"MultiValue([String("1 10 8 ")])"#);
        assert_eq!(units.level_up_state(), LevelUpState::default());

        assert_eq!(for_level(&rt, "12, 0"), r#"MultiValue([String("1 10 8v ")])"#);
        let state = units.level_up_state();
        assert_eq!(state.pending, Some(BTreeSet::from([1, 8, 10])));
        assert_eq!(state.viewed, BTreeSet::from([8]));

        assert_eq!(for_level(&rt, "2, 1, false"), r#"MultiValue([String("6 9v ")])"#);
        assert_eq!(for_level(&rt, "7, 0, 0"), r#"MultiValue([String("8v ")])"#);
        assert_eq!(for_level(&rt, "1, 2"), r#"MultiValue([String("none")])"#);
        units.set_player(None);
        assert_eq!(for_level(&rt, "12, 0"), r#"MultiValue([String("none")])"#);
        assert_eq!(for_level(&rt, "3, 0, true"), r#"MultiValue([String("2 8v ")])"#);
    }
}

/// The Level 4 list of a level 3 Esper: its class ability and the action set slot, and none of the "every level" AMP and
/// tier point unlocks, which level 4 does not grant.
#[test]
fn a_levels_unlocks_are_what_it_grants_the_players_class() {
    use openstar_lua::level_up::SpellUnlock;
    let slot = LevelUpUnlockRow { id: 30, level: 4, type_id: 23, ..Default::default() };
    let tier = LevelUpUnlockRow { id: 170, level: u32::MAX, prerequisite: 23556, ..Default::default() };
    let amp = LevelUpUnlockRow { id: 191, level: u32::MAX, prerequisite: 23592, ..Default::default() };
    let ability = |id, class, name: &str| {
        let spell = SpellUnlock { id, class, level: 4, spell4: 1000 + id, name: name.into(), ..Default::default() };
        spell.unlock("New Class Ability!").unwrap()
    };
    let rows = [slot, tier, amp, ability(648, 3, "Concentrated Blade"), ability(614, 4, "Fissure")];
    let prerequisites = Prerequisites::from([(23556, prerequisite(224, 1, 0)), (23592, prerequisite(225, 1, 0))]);
    let units = Rc::new(
        Units::new(Formulas::from_rows([]))
            .with_level_up_unlocks(rows.into_iter().map(|r| (r.id, r)).collect())
            .with_level_ability_points(HashMap::from([(4, 0), (10, 1)]))
            .with_prerequisites(prerequisites),
    );
    units.insert(1, UnitState { class_id: 3, level: 3, ..UnitState::default() });
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let list = |level: u32| {
        let code = format!(
            "require 'GameLib' local s = '' for _, u in ipairs(GameLib.GetUnlocksForLevel({level}, 0, true)) do \
             s = s .. u.nId .. '@' .. u.nLevel .. ':' .. u.strDescription .. ':' .. u.nExtraData .. ' ' end return s"
        );
        rt.eval("t", &code).unwrap()[0].to_string().unwrap()
    };
    // Ids go out as signed numbers: a class ability's has the top bit.
    let id = (648u32 | 0x8000_0000) as i32;
    assert_eq!(list(4), format!("30@4::0 {id}@4:Concentrated Blade:1648 "));
    assert_eq!(list(10), "170@-1::0 191@-1::0 ");
    // And come back as the same unlock.
    let get = format!("require 'GameLib' local u = GameLib.GetLevelUpUnlock({id}) return u.strHeader, u.nType");
    assert_eq!(format!("{:?}", rt.eval("t", &get).unwrap()), r#"MultiValue([String("New Class Ability!"), Integer(22)])"#);
    // Classes past 0x16 and levels past 99 are not unlocks.
    assert_eq!(SpellUnlock { class: 23, ..Default::default() }.unlock(""), None);
    assert_eq!(SpellUnlock { level: 100, ..Default::default() }.unlock(""), None);
}

#[test]
fn marking_and_resetting_viewed_unlocks() {
    use openstar_lua::level_up::LevelUpState;
    let (rt, units) = runtime_with(Some(EXILE));
    units.set_level_up_state(LevelUpState { pending: Some([11, 190].into_iter().collect()), ..Default::default() });
    let viewed = |rt: &LuaRuntime| {
        rt.eval("t", "require 'GameLib' return GameLib.IsLevelUpUnlockViewed(190)").unwrap()[0].as_boolean()
    };
    assert_eq!(viewed(&rt), Some(false));
    // The native hands back its last argument.
    let back = rt.eval("t", "return GameLib.MarkLevelUpUnlockViewed(190, true)").unwrap();
    assert_eq!(back[0].as_boolean(), Some(true));
    assert_eq!(viewed(&rt), Some(true));
    assert_eq!(units.level_up_state().pending, Some([11].into_iter().collect()));
    rt.eval("t", "GameLib.MarkLevelUpUnlockViewed(190, false)").unwrap();
    assert_eq!(viewed(&rt), Some(false));
    rt.eval("t", "GameLib.MarkLevelUpUnlockViewed(11, 1)").unwrap();
    rt.eval("t", "GameLib.ResetLevelUpUnlocks()").unwrap();
    assert_eq!(units.level_up_state(), LevelUpState::default());
    // Without a player nothing is marked.
    units.set_player(None);
    rt.eval("t", "GameLib.MarkLevelUpUnlockViewed(190, true)").unwrap();
    assert_eq!(viewed(&rt), Some(false));
}

#[test]
fn unlock_types_in_row_order() {
    let types = |types| {
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::new(Units::new(Formulas::from_rows([])).with_level_up_unlock_types(types)));
        rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
        let code = "require 'GameLib' local t = GameLib.GetLevelUpUnlockTypes() if t == nil then return 'nil' end \
                    local s = {} for i, e in ipairs(t) do s[i] = e.nTypeId .. '=' .. e.strHeader end \
                    return #t .. ' ' .. table.concat(s, ',')";
        rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>()
    };
    assert_eq!(types(None), [r#"String("nil")"#]);
    assert_eq!(types(Some(Vec::new())), [r#"String("0 ")"#]);
    let rows = vec![(3, "New Zone".to_string()), (1, "New Ability".to_string())];
    assert_eq!(types(Some(rows)), [r#"String("2 3=New Zone,1=New Ability")"#]);
}

#[test]
fn replay_level_up_sends_once_a_second_up_to_the_players_level() {
    use openstar_lua::ClientRequest;
    let texts = [(0x12002, "Too soon.".to_string())].into_iter().collect();
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_ui_texts(texts));
    units.insert(1, UnitState { level: 10, ..UnitState::default() });
    units.set_player(Some(1));
    units.set_clock(50_000);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    rt.eval(
        "t",
        "require 'GameLib' Log = {} Obj = { Err = function(_, e, s) Log[#Log + 1] = e .. ':' .. s end } \
         Apollo.RegisterEventHandler('GenericError', 'Err', Obj)",
    )
    .unwrap();
    let levels = |units: &Units| {
        units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::PlayerLevelUpBroadcast(m) => m.level,
                other => panic!("unexpected request {other:?}"),
            })
            .collect::<Vec<_>>()
    };
    let log = |rt: &LuaRuntime| {
        rt.fire_unit_events();
        format!("{:?}", rt.eval("t", "local s = table.concat(Log, ',') Log = {} return s").unwrap())
    };
    // A level above the player's does nothing, not even counting against the limit.
    rt.eval("t", "GameLib.ReplayLevelUp(11)").unwrap();
    assert!(levels(&units).is_empty());
    rt.eval("t", "GameLib.ReplayLevelUp(10) GameLib.ReplayLevelUp(4)").unwrap();
    assert_eq!(levels(&units), [10]);
    assert_eq!(log(&rt), r#"MultiValue([String("2:Too soon.")])"#);
    units.set_clock(50_999);
    rt.eval("t", "GameLib.ReplayLevelUp(4)").unwrap();
    assert!(levels(&units).is_empty());
    units.set_clock(51_000);
    rt.eval("t", "GameLib.ReplayLevelUp(4)").unwrap();
    assert_eq!(levels(&units), [4]);
    assert_eq!(log(&rt), r#"MultiValue([String("2:Too soon.")])"#);
}
