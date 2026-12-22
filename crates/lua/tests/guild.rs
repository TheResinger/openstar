//! `GuildLib.GetGuilds` (`FUN_14075c0d0`) and the `Game.Guild` getters over the list 0x0497 GuildSnapshot,
//! 0x0493 GuildJoined and 0x0495 GuildLeft keep.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, GuildIdentity, GuildInfo, GuildJoined, GuildLeft, GuildSnapshot};
use openstar_lua::{GuildLib, GuildTypeLib, LuaRuntime, Units};

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GuildLib).unwrap();
    rt.register(GuildTypeLib).unwrap();
    rt.eval(
        "t",
        "GuildLib = require 'GuildLib' GuildTypeLib = require 'GuildTypeLib' Log = {} \
         Obj = { Change = function() Log[#Log + 1] = 'change' end, \
                 Motd = function(_, g) Log[#Log + 1] = 'motd:' .. g:GetName() end } \
         Apollo.RegisterEventHandler('GuildChange', 'Change', Obj) \
         Apollo.RegisterEventHandler('GuildMessageOfTheDay', 'Motd', Obj)",
    )
    .unwrap();
    (rt, units)
}

fn info(id: u64, name: &str, kind: u8, motd: &str) -> GuildInfo {
    GuildInfo {
        guild_id: id,
        name: name.into(),
        guild_type: kind,
        member_count: 10 + id as u32,
        online_member_count: id as u32,
        message_of_the_day: motd.into(),
        ..Default::default()
    }
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let v = rt.eval("t", code).unwrap();
    v.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

const LIST: &str = "local s = '' for _, g in ipairs(GuildLib.GetGuilds()) do \
    s = s .. string.format('%s/%d/%d/%d/%s;', g:GetName(), g:GetType(), g:GetMemberCount(), \
    g:GetOnlineMemberCount(), tostring(g:IsNameplate())) end return s";

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    eval(rt, "local s = table.concat(Log, ',') Log = {} return s")
}

#[test]
fn snapshot_lists_the_guilds_by_descending_id() {
    let (rt, units) = runtime();
    assert_eq!(eval(&rt, "return #GuildLib.GetGuilds()"), "Integer(0)");
    let snap = GuildSnapshot {
        nameplate_index: 1,
        guilds: vec![info(2, "Circle", 2, ""), info(5, "Guild", 1, "hello"), info(3, "Party", 3, "go")],
        ..Default::default()
    };
    units.apply(&AnyMessage::GuildSnapshot(snap));
    assert_eq!(eval(&rt, LIST), r#"String("Guild/1/15/5/true;Party/3/13/3/false;Circle/2/12/2/false;")"#);
    // GuildChange, then a message of the day per new guild with one, by ascending id.
    assert_eq!(log(&rt), r#"String("change,motd:Party,motd:Guild")"#);

    // A second snapshot updates, drops the unlisted guild and announces only the new one.
    let snap = GuildSnapshot {
        nameplate_index: u32::MAX,
        guilds: vec![info(5, "Guild2", 1, "hello"), info(9, "Arena", 4, "new")],
        ..Default::default()
    };
    units.apply(&AnyMessage::GuildSnapshot(snap));
    assert_eq!(eval(&rt, LIST), r#"String("Arena/4/19/9/false;Guild2/1/15/5/false;")"#);
    assert_eq!(log(&rt), r#"String("change,motd:Arena")"#);
}

#[test]
fn joined_and_left_update_the_list() {
    let (rt, units) = runtime();
    units.apply(&AnyMessage::GuildJoined(GuildJoined {
        info: info(4, "Warband", 3, ""),
        is_nameplate: true,
        ..Default::default()
    }));
    assert_eq!(eval(&rt, LIST), r#"String("Warband/3/14/4/true;")"#);
    assert_eq!(log(&rt), r#"String("change")"#);
    rt.eval("t", "Held = GuildLib.GetGuilds()[1]").unwrap();
    assert_eq!(
        eval(&rt, "return Held == GuildLib.GetGuilds()[1], GuildTypeLib.is(Held), GuildTypeLib.is({})"),
        "Boolean(true) Boolean(true) Boolean(false)"
    );

    // The realm is not compared.
    units.apply(&AnyMessage::GuildLeft(GuildLeft { guild: GuildIdentity { realm_id: 77, guild_id: 4 } }));
    assert_eq!(eval(&rt, LIST), r#"String("")"#);
    assert_eq!(log(&rt), r#"String("change")"#);
    // A held object of a guild that has gone answers nothing.
    assert_eq!(eval(&rt, "return Held:GetName(), Held:GetRanks(), Held:IsNameplate()"), "Nil Nil Boolean(false)");
    let err = rt.eval("t", "return Held:GetPerks()").unwrap_err().to_string();
    assert!(err.contains("Guild:GetPerks is not implemented"), "{err}");
}

mod natives {
    //! `CanInvite`, `Accept` / `Decline` (0x0490), `GetCreateCost`, `GetPermissions`, `Create` (0x0481), the banner
    //! parts and the `GameFormula.tbl` constants.

    use std::collections::HashMap;
    use std::rc::Rc;

    use openstar_lua::guild::{GuildPermission, GuildStandardPartRow, GuildTables, CREATE_RANK_TEXTS};
    use openstar_lua::openstar_rules::{FormulaRow, Formulas};
    use openstar_lua::{ClientRequest, GuildLib, LuaRuntime, Units};

    use super::eval;

    fn runtime(formulas: Formulas) -> (LuaRuntime, Rc<Units>) {
        let perm = |lua: &str, flags: u32, index: u32| GuildPermission {
            lua_variable: lua.into(),
            name: format!("{lua} name"),
            description: String::new(),
            type_flags: flags,
            display_index: index,
            ..Default::default()
        };
        let tables = GuildTables {
            permissions: vec![
                perm("bCommunityOnly", 128, 29),
                perm("bRankCreate", 142, 0),
                perm("bChangeRankPermissions", 142, 1),
                perm("bSpendInfluence", 2, 2),
                perm("bAll", 0, 1),
            ],
            standard_parts: [4, 9].into_iter().collect(),
            standard_part_rows: [(9, 4, "Star"), (4, 3, "Plain"), (12, 3, "Stripes"), (7, 1, "Cloth")]
                .into_iter()
                .map(|(id, part_type, name)| GuildStandardPartRow { id, part_type, name: name.into() })
                .collect(),
        };
        let texts: HashMap<u32, String> =
            CREATE_RANK_TEXTS[0].1.iter().zip(["Master", "Council", "Member"]).map(|(&id, s)| (id, s.to_string())).collect();
        let units = Rc::new(Units::new(formulas).with_guild_tables(tables).with_ui_texts(texts));
        let mut rt = LuaRuntime::new().unwrap();
        rt.attach_units(Rc::clone(&units));
        rt.register(GuildLib).unwrap();
        rt.eval("t", "GuildLib = require 'GuildLib'").unwrap();
        (rt, units)
    }

    #[test]
    fn banner_icons_list_the_parts_of_their_type_in_row_order() {
        let (rt, _units) = runtime(Formulas::from_rows([]));
        let list = |f: &str| {
            eval(
                &rt,
                &format!(
                    "local s = '' for _, p in ipairs(GuildLib.{f}()) do s = s .. p.idBannerPart .. '=' .. p.strName \
                     .. ';' end return s"
                ),
            )
        };
        assert_eq!(list("GetBannerBackgroundIcons"), r#"String("4=Plain;12=Stripes;")"#);
        assert_eq!(list("GetBannerForegroundIcons"), r#"String("9=Star;")"#);
        assert_eq!(list("GetBannerScanLines"), r#"String("")"#);
    }

    #[test]
    fn formula_constants_and_bank_withdraw_limits() {
        let row = |v: u32| FormulaRow { ints: [v, 0, 0, 0, 0], ..Default::default() };
        let mut rows = vec![(0x3b1, row(100)), (0x2e8, row(2_500_000)), (0x3fc, row(200_000))];
        rows.extend((0x2f5..=0x2fa).zip([1, 2, 5, 10, 25, 50]).map(|(id, v)| (id, row(v))));
        let (rt, _units) = runtime(Formulas::from_rows(rows));
        assert_eq!(
            eval(
                &rt,
                "return GuildLib.GetHolomarkModifyCost(), GuildLib.GetGuildInfluenceLimit(), \
                 GuildLib.GetGuildInfluenceDailyBonus(), table.concat(GuildLib.GetBankWithdrawLimits(), ',')"
            ),
            r#"Integer(100) Integer(2500000) Integer(200000) String("0,1,2,5,10,25,50,-1")"#
        );
        // Without the rows every value is 0, the last limit still -1.
        let (rt, _units) = runtime(Formulas::from_rows([]));
        assert_eq!(
            eval(&rt, "return GuildLib.GetHolomarkModifyCost(), table.concat(GuildLib.GetBankWithdrawLimits(), ',')"),
            r#"Integer(0) String("0,0,0,0,0,0,0,-1")"#
        );
    }

    #[test]
    fn permissions_by_type_and_display_index() {
        let (rt, _units) = runtime(Formulas::from_rows([]));
        let list = |kind: &str| {
            eval(
                &rt,
                &format!(
                    "local s = '' for i, p in ipairs(GuildLib.GetPermissions({kind})) do \
                     s = s .. i .. '=' .. p.strLuaVariable .. '/' .. p.strName .. '/' .. p.strDescription .. ';' end return s"
                ),
            )
        };
        assert_eq!(
            list("GuildLib.GuildType_Guild"),
            r#"String("1=bRankCreate/bRankCreate name/;2=bChangeRankPermissions/bChangeRankPermissions name/;3=bAll/bAll name/;4=bSpendInfluence/bSpendInfluence name/;")"#
        );
        assert_eq!(
            list("GuildLib.GuildType_Community"),
            r#"String("1=bRankCreate/bRankCreate name/;2=bChangeRankPermissions/bChangeRankPermissions name/;3=bAll/bAll name/;4=bCommunityOnly/bCommunityOnly name/;")"#
        );
    }

    #[test]
    fn create_costs_and_can_invite() {
        let (rt, _units) = runtime(Formulas::from_rows([(0x2fc, FormulaRow { ints: [5_000_000, 0, 0, 0, 0], ..Default::default() })]));
        assert_eq!(
            eval(
                &rt,
                "return GuildLib.GetCreateCost(GuildLib.GuildType_Guild):GetAmount(), \
                 GuildLib.GetCreateCost(GuildLib.GuildType_Community):GetAmount(), \
                 GuildLib.GetCreateCost(GuildLib.GuildType_Community):GetMoneyType(), \
                 GuildLib.GetCreateCost(GuildLib.GuildType_Circle), GuildLib.CanInvite(GuildLib.GuildType_Guild)"
            ),
            "Integer(5000000) Integer(1000000) Integer(1) Nil Boolean(false)"
        );
    }

    #[test]
    fn minimum_levels_and_alternate_cost() {
        let int0 = |v: u32| FormulaRow { ints: [v, 0, 0, 0, 0], ..Default::default() };
        let (rt, _units) = runtime(Formulas::from_rows([
            (1044, int0(10)),
            (872, int0(30)),
            (1159, FormulaRow { ints: [1_000_000, 250, 0, 0, 0], ..Default::default() }),
        ]));
        assert_eq!(
            eval(
                &rt,
                "return GuildLib.GetMinimumLevel(GuildLib.GuildType_Guild), \
                 GuildLib.GetMinimumLevel(GuildLib.GuildType_WarParty), \
                 GuildLib.GetMinimumLevel(GuildLib.GuildType_Circle)"
            ),
            "Integer(10) Integer(30) Nil"
        );
        assert_eq!(
            eval(
                &rt,
                "local m = GuildLib.GetAlternateCreateCost(GuildLib.GuildType_Community) \
                 return m:GetAmount(), m:GetMoneyType(), m:GetAccountCurrencyType(), \
                 GuildLib.GetAlternateCreateCost(GuildLib.GuildType_Guild)"
            ),
            "Integer(250) Integer(15) Integer(9) Nil"
        );

        // Without the rows: level 0, and 100 of the account currency.
        let (rt, _units) = runtime(Formulas::from_rows([]));
        assert_eq!(
            eval(
                &rt,
                "return GuildLib.GetMinimumLevel(GuildLib.GuildType_Guild), \
                 GuildLib.GetAlternateCreateCost(GuildLib.GuildType_Community):GetAmount()"
            ),
            "Integer(0) Integer(100)"
        );

        // An amount of 0 is no cost.
        let (rt, _units) = runtime(Formulas::from_rows([(1159, FormulaRow::default())]));
        assert_eq!(eval(&rt, "return GuildLib.GetAlternateCreateCost(GuildLib.GuildType_Community)"), "Nil");
    }

    #[test]
    fn accept_and_decline_answer_the_invite() {
        let (rt, units) = runtime(Formulas::from_rows([]));
        eval(&rt, "GuildLib.Accept() GuildLib.Decline()");
        let answers: Vec<_> = units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::GuildInviteRespond(m) => m.accepted,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(answers, vec![true, false]);
    }

    #[test]
    fn create_sends_the_charter() {
        let (rt, units) = runtime(Formulas::from_rows([]));
        eval(
            &rt,
            "Results = {} Res = { On = function(_, g, n, r, e) Results[#Results + 1] = tostring(g) .. ':' .. n .. ':' .. r .. ':' .. e end } \
             Apollo.RegisterEventHandler('GuildResult', 'On', Res)",
        );
        // Default rank names, a standard with one known part and one unknown.
        eval(
            &rt,
            "GuildLib.Create('Order', GuildLib.GuildType_Guild, nil, 'Officer', nil, \
             { tBackgroundIcon = { idPart = 4, idColor1 = 2, idColor2 = '3' }, tForegroundIcon = { idPart = 5, idColor1 = 1 } })",
        );
        // The alternate cost flag; a community and an empty name are refused.
        eval(&rt, "GuildLib.Create('Ring', GuildLib.GuildType_Circle, 'A', 'B', 'C', true)");
        eval(&rt, "GuildLib.Create('Hood', GuildLib.GuildType_Community)");
        eval(&rt, "GuildLib.Create('', GuildLib.GuildType_Guild)");
        let sent: Vec<_> = units
            .drain_requests()
            .into_iter()
            .map(|r| match r {
                ClientRequest::GuildCreate(m) => m,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(sent.len(), 2);
        let c = &sent[0].charter;
        assert_eq!(sent[0].registrar_unit_id, 0);
        assert_eq!((c.guild_type, c.name.to_string_lossy()), (1, "Order".into()));
        assert_eq!(
            (c.master_rank_name.to_string_lossy(), c.council_rank_name.to_string_lossy(), c.member_rank_name.to_string_lossy()),
            ("Master".into(), "Officer".into(), "Member".into())
        );
        let bg = &c.standard.background_icon;
        assert_eq!((bg.part_id, bg.dye_ramp_1, bg.dye_ramp_2, bg.dye_ramp_3), (4, 2, 3, 0));
        assert_eq!(c.standard.foreground_icon.part_id, 0);
        assert!(!c.use_alternate_cost);
        assert_eq!((sent[1].charter.guild_type, sent[1].charter.use_alternate_cost), (2, true));
        rt.fire_unit_events();
        assert_eq!(eval(&rt, "return table.concat(Results, ';')"), r#"String("nil::0:3")"#);
    }
}
