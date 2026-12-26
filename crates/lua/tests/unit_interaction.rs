//! Interacting with units: the activation rows, the interact target, what acting on a unit sends and the windows it
//! opens (`spec/rules/interaction.md`, `openstar_lua::activation`, `openstar_lua::interaction`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::activation::{ActivationTables, CreatureActivation, Harvest, ACTIVATION_TABLE, NONE};
use openstar_lua::auto_walk::{WalkInput, WalkSettings};
use openstar_lua::communicator::CommunicatorData;
use openstar_lua::dialog::{CreatureDialogText, DialogData};
use openstar_lua::keybinding::{CONTEXT_MOUSE_OVER_HOSTILE, CONTEXT_MOUSE_OVER_INTERACTIVE, CONTEXT_NO_SOFT_TARGET};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::*;
use openstar_lua::path_episode::{PathData, WorldLocation};
use openstar_lua::sound::{SoundRequest, Speaker};
use openstar_lua::quest_log::{QuestData, QuestGates, QuestObjectiveRow, QuestRow};
use openstar_lua::targeting::{PlayerMotion, GAME_COMMAND_ACTIVATE_TARGET, GAME_COMMAND_DEFAULT_ATTACK};
use openstar_lua::taxi::TaxiNodeRow;
use openstar_lua::ui_event::EventArg;
use openstar_lua::{ClientRequest, DialogSysLib, GameInfo, GameLib, LuaRuntime, UnitState, Units};

const PLAYER: u32 = 1;
const NPC: u32 = 2;

fn creature(f: impl FnOnce(&mut CreatureActivation)) -> CreatureActivation {
    let mut c = CreatureActivation::default();
    f(&mut c);
    c
}

/// A quest whose one objective is to talk to creature 10, and one to kill it.
const TALK_QUEST: u16 = 900;
const KILL_QUEST: u16 = 901;

fn quests() -> QuestData {
    let quest = |id: u32| (id, QuestRow { objectives: [id, 0, 0, 0, 0, 0], ..Default::default() });
    let objective = |id, kind| (id, QuestObjectiveRow { kind, data: 10, count: 1, flags: 0x80, ..Default::default() });
    QuestData {
        quests: [quest(900), quest(901)].into_iter().collect(),
        objectives: [objective(900, 3), objective(901, 2)].into_iter().collect(),
        ..Default::default()
    }
}

/// Puts `quest` in state `state` (1 active) and forgets what that said.
fn quest(u: &Units, quest_id: u16, state: u32) {
    u.apply(&AnyMessage::QuestState(QuestState { quest_id, state, dynamic_objective_id: 0 }));
    u.activations_changed();
    u.drain_ui_events();
    u.drain_requests();
}

/// [`store`] with an NPC the player's quest sends them to: it offers `TalkTo`.
fn talker(f: impl FnOnce(&mut CreatureActivation)) -> Units {
    let u = store(creature(f));
    quest(&u, TALK_QUEST, 1);
    u
}

/// A store with the player at the origin looking north (-z) and `NPC` of the creature row `c`, 2 m ahead. The player is
/// level 10 and has tradeskill 1.
fn store(c: CreatureActivation) -> Units {
    let prompts = HashMap::from([(166604, "Talk to $n".to_string()), (7, "Poke $n".to_string())]);
    let tables = ActivationTables { creatures: HashMap::from([(10, c)]), prompts, ..Default::default() };
    let u = Units::new(Formulas::from_rows([])).with_activation_tables(tables).with_quest_data(quests());
    u.insert(PLAYER, UnitState { kind: 20, level: 10, ..Default::default() });
    u.insert(NPC, UnitState { creature_id: 10, name: "Bob".into(), ..Default::default() });
    u.set_player(Some(PLAYER));
    place(&u, [0.0, 0.0, -2.0]);
    let skill = TradeskillRecord { tradeskill_id: 1, flags: 1, ..Default::default() };
    u.apply(&AnyMessage::ProfessionsLoad(ProfessionsLoad { tradeskills: vec![skill], ..Default::default() }));
    u.drain_ui_events();
    u
}

fn place(u: &Units, npc: [f32; 3]) {
    u.set_player_position([0.0; 3]);
    u.set_player_yaw(0.0);
    u.set_unit_positions([(NPC, npc)].into_iter());
}

/// The events queued, each with its arguments.
fn events(u: &Units) -> Vec<String> {
    u.drain_ui_events()
        .into_iter()
        .map(|e| {
            let args: Vec<String> = e.args.iter().map(|a| format!("{a:?}")).collect();
            format!("{}({})", e.name, args.join(", "))
        })
        .collect()
}

fn names(u: &Units) -> Vec<&'static str> {
    u.drain_ui_events().into_iter().map(|e| e.name).collect()
}

fn rows(u: &Units) -> Vec<u32> {
    u.activation_rows(NPC).iter().map(|r| r.id).collect()
}

fn set_interaction(unit_id: u32, interaction_type: u8) -> ClientRequest {
    ClientRequest::SetInteraction(SetInteraction { unit_id, interaction_type })
}

fn target(target_unit_id: u32) -> ClientRequest {
    ClientRequest::Target(TargetUnitChanged { target_unit_id })
}

#[test]
fn the_table_is_in_id_order() {
    for (i, row) in ACTIVATION_TABLE.iter().enumerate() {
        assert_eq!(row.id as usize, i);
    }
    let vendor = &ACTIVATION_TABLE[0x31];
    assert_eq!((vendor.name, vendor.cursor, vendor.reach()), ("Vendor", "Vendor", 6.0));
    // A row with no range reaches 5 m.
    assert_eq!(ACTIVATION_TABLE[4].reach(), 5.0);
}

#[test]
fn the_rows_come_from_the_creature_and_the_lowest_stands_for_the_unit() {
    let u = talker(|c| {
        c.flags = 0x1 | 0x800_0000;
        c.tradeskill_station = 1;
    });
    // 96 QuestTarget marks it for the same quest.
    assert_eq!(rows(&u), [0x25, 0x2C, 0x42, 0x55, 0x60]);
    assert_eq!(u.primary_activation(NPC).name, "TalkTo");
    // A crafting station serves from level 10, and those of its tradeskill.
    u.update(PLAYER, |p| p.level = 9);
    u.activations_changed();
    assert_eq!(rows(&u), [0x25, 0x42, 0x55, 0x60]);
    assert_eq!(rows(&store(creature(|c| c.tradeskill_station = 2))), [0; 0]);
    assert_eq!(rows(&store(creature(|c| c.tradeskill_station = u32::MAX))), [0x2C]);
    // activationFlags 0x800 takes the Spell row away.
    let casts = |flags| store(creature(|c| (c.flags, c.spells[0]) = (flags, (5, 0))));
    assert_eq!((rows(&casts(0x1)), rows(&casts(0x801))), (vec![0x32, 0x42], vec![0x42]));
    // The player and a unit that offers nothing.
    assert_eq!(u.primary_activation(PLAYER).id, NONE);
    assert_eq!(store(CreatureActivation::default()).primary_activation(NPC).id, NONE);
}

#[test]
fn a_changed_row_fires_unit_activation_type_changed_once() {
    let u = talker(|_| {});
    u.set_clock(1);
    events(&u);
    u.update(NPC, |n| n.dead = true);
    u.activations_changed();
    u.set_clock(2);
    assert!(events(&u).contains(&"UnitActivationTypeChanged(Unit(2))".to_string()));
    u.activations_changed();
    u.set_clock(3);
    assert_eq!(names(&u), [""; 0]);
}

#[test]
fn a_vendor_registers_with_its_flag() {
    let u = store(CreatureActivation::default());
    let register = |flags, prerequisite| {
        u.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit {
            unit_id: 5,
            kind_body_08: RegisterUnitKindBody::NonPlayer(RegisterUnitCreature { creature_record_id: 10, quest_objective_index: -1 }),
            unit_flags_80: flags,
            variant_e8: RegisterUnitVariantE8::Tag1(RegisterUnitVariantE8Tag1 { vendor_prerequisite: prerequisite }),
            entries_88: vec![RegisterUnitEntries88 {
                stat: 0,
                body: RegisterUnitEntries88Body::Tag0(RegisterUnitEntries88Tag0 { value_0: 100 }),
            }],
            ..Default::default()
        }));
        u.primary_activation(5).id
    };
    assert_eq!(register(0x4, 0), 0x31);
    assert_eq!(register(0, 0), NONE);
}

#[test]
fn the_mouse_over_unit_is_interactive() {
    let u = store(creature(|c| c.flags = 1));
    u.set_mouse_over(NPC);
    let context = u.input_context(PlayerMotion::default(), false);
    assert_eq!(context, CONTEXT_NO_SOFT_TARGET | CONTEXT_MOUSE_OVER_INTERACTIVE);
    // One that offers nothing counts as hostile when neutral.
    let plain = store(CreatureActivation::default());
    plain.set_mouse_over(NPC);
    let context = plain.input_context(PlayerMotion::default(), false);
    assert_eq!(context, CONTEXT_NO_SOFT_TARGET | CONTEXT_MOUSE_OVER_HOSTILE);
}

#[test]
fn the_interact_target_follows_the_cones_the_mouse_and_the_target() {
    let u = talker(|_| {});
    u.set_clock(1);
    assert_eq!(u.interact_target(), NPC);
    assert_eq!(events(&u), ["InteractiveUnitChanged(Unit(2), Str(\"Talk to Bob\"))"]);
    // Unchanged: nothing more is said.
    u.set_clock(2);
    assert_eq!(names(&u), [""; 0]);
    // 19 m straight ahead is in the narrow cone; to the side it is not, and the wide one reaches 5 m.
    place(&u, [0.0, 0.0, -19.0]);
    u.set_clock(3);
    assert_eq!(u.interact_target(), NPC);
    place(&u, [12.0, 0.0, -14.0]);
    u.set_clock(4);
    assert_eq!(u.interact_target(), 0);
    assert_eq!(events(&u), ["InteractiveUnitChanged(Nil, Str(\"\"))"]);
    place(&u, [3.0, 0.0, -3.0]);
    u.set_clock(5);
    assert_eq!(u.interact_target(), NPC);
    // Behind the player only the mouse finds it, in the row's reach (6 m), or the target anywhere.
    place(&u, [0.0, 0.0, 4.0]);
    u.set_clock(6);
    assert_eq!(u.interact_target(), 0);
    u.set_mouse_over(NPC);
    u.set_clock(7);
    assert_eq!(u.interact_target(), NPC);
    place(&u, [0.0, 0.0, 7.0]);
    u.set_clock(8);
    assert_eq!(u.interact_target(), 0);
    u.target_unit(NPC);
    u.set_clock(9);
    assert_eq!(u.interact_target(), NPC);
}

#[test]
fn a_creature_brings_its_own_prompt() {
    let u = talker(|c| c.prompt = 7);
    u.set_clock(1);
    assert_eq!(events(&u), ["InteractiveUnitChanged(Unit(2), Str(\"Poke Bob\"))"]);
}

#[test]
fn interact_opens_a_service() {
    // Each row's open event, with the arguments its window gets.
    let cases: &[(CreatureActivation, u8, &str)] = &[
        (creature(|c| c.flags = 0x1), 0x42, "ShowBank()"),
        (creature(|c| c.flags = 0x1000_0000), 0x43, "ShowRealmBank()"),
        (creature(|c| c.flags = 0x1000), 0x45, "ShowDye()"),
        (creature(|c| c.flags = 0x100), 0x46, "GuildRegistrarOpen()"),
        (creature(|c| c.flags = 0x8000), 0x48, "GuildBankerOpen()"),
        (creature(|c| c.flags = 0x8_0000), 0x49, "WarPartyBankerOpen()"),
        (creature(|c| c.flags = 0x2_0000), 0x4B, "ToggleMarketplaceWindow()"),
        (creature(|c| c.flags = 0x4_0000), 0x4C, "ToggleAuctionWindow()"),
        (creature(|c| c.flags = 0x40_0000), 0x4F, "TradeskillEngravingStationOpen()"),
        (creature(|c| c.flags = 0x10_0000), 0x50, "HousingMannequinOpen()"),
        (creature(|c| c.flags = 0x80_0000), 0x51, "CityDirectionsList(List([]))"),
        (creature(|c| c.flags = 0x200), 0x47, "WarPartyRegistrarOpen()"),
        (creature(|c| c.flags = 0x400_0000), 0x54, "CommunityRegistrarOpen()"),
        (creature(|c| c.flags = 0x800_0000), 0x55, "ContractBoardOpen()"),
        (creature(|c| c.flags = 0x4000_0000), 0x57, "MasterCraftsmanOpen()"),
        (creature(|c| c.flags = 0x10), 0x2A, "ToggleAbilitiesWindow()"),
        (creature(|c| c.tradeskill_trainer = 1), 0x2B, "InvokeTradeskillTrainerWindow(Unit(2))"),
        (creature(|c| c.tradeskill_station = 1), 0x2C, "InvokeCraftingWindow()"),
    ];
    for &(c, kind, event) in cases {
        let u = store(c);
        u.set_clock(1);
        events(&u);
        u.interact(true);
        assert_eq!(u.drain_requests(), [target(NPC), set_interaction(NPC, kind)], "{kind:#x}");
        assert_eq!(events(&u).last().unwrap(), event);
        assert_eq!(u.interaction(), (NPC, kind.into()));
        // Again with it open: nothing is sent.
        u.interact(true);
        assert_eq!(u.drain_requests(), []);
    }
}

#[test]
fn a_mailbox_opens_again_while_open() {
    let u = store(CreatureActivation::default());
    u.update(NPC, |n| n.kind = 12);
    u.activations_changed();
    u.interact(true);
    assert_eq!(names(&u).last(), Some(&"MailBoxActivate"));
    u.interact(true);
    assert_eq!(names(&u), ["MailBoxDeactivate", "MailBoxActivate"]);
}

#[test]
fn the_key_going_up_only_targets() {
    let u = store(creature(|c| c.flags = 1));
    u.interact(false);
    assert_eq!(u.drain_requests(), [target(NPC)]);
}

#[test]
fn out_of_reach_or_dead_nothing_happens() {
    let u = store(creature(|c| c.flags = 1));
    // With the walk to it off.
    u.set_walk_settings(WalkSettings { to_activate: false, on_self_aoe: true });
    place(&u, [0.0, 0.0, -15.0]);
    assert!(!u.act_on(NPC));
    place(&u, [0.0, 0.0, -2.0]);
    u.update(PLAYER, |p| p.dead = true);
    assert!(!u.act_on(NPC));
    assert_eq!(u.drain_requests(), []);
}

#[test]
fn opening_another_window_closes_the_first() {
    let u = store(creature(|c| c.flags = 0x1));
    assert!(u.act_on(NPC));
    u.insert(3, UnitState { creature_id: 11, kind: 12, ..Default::default() });
    u.set_unit_positions([(NPC, [0.0, 0.0, -2.0]), (3, [1.0, 0.0, 0.0])].into_iter());
    events(&u);
    u.drain_requests();
    assert!(u.act_on(3));
    assert_eq!(names(&u), ["HideBank", "MailBoxActivate"]);
    assert_eq!(u.drain_requests(), [set_interaction(3, 0x44)]);
}

#[test]
fn the_server_closes_an_interaction_without_an_answer() {
    let u = store(creature(|c| c.flags = 0x1));
    u.act_on(NPC);
    events(&u);
    u.drain_requests();
    assert!(u.apply(&AnyMessage::InteractionClose(InteractionClose { unit_id: 9 })));
    assert_eq!(u.interaction(), (NPC, 0x42));
    assert!(u.apply(&AnyMessage::InteractionClose(InteractionClose { unit_id: NPC })));
    assert_eq!(u.interaction(), (0, 0x65));
    assert_eq!(names(&u), ["HideBank"]);
    assert_eq!(u.drain_requests(), []);
}

#[test]
fn walking_away_ends_the_interaction() {
    let u = store(creature(|c| c.flags = 0x1));
    u.set_clock(1);
    u.act_on(NPC);
    events(&u);
    u.drain_requests();
    let reach = u.primary_activation(NPC).reach();
    place(&u, [0.0, 0.0, -(reach + 2.9)]);
    u.set_clock(2);
    assert_eq!(u.interaction(), (NPC, 0x42));
    place(&u, [0.0, 0.0, -(reach + 3.1)]);
    u.set_clock(3);
    assert_eq!(names(&u), ["HideBank"]);
    assert_eq!(u.drain_requests(), [set_interaction(0, 0x65)]);
}

#[test]
fn spells_are_cast_on_the_unit() {
    let u = store(creature(|c| c.spells[0] = (555, 0)));
    assert_eq!(u.primary_activation(NPC).name, "Spell");
    assert!(u.act_on(NPC));
    let requests = u.drain_requests();
    assert_eq!(requests[0], target(NPC));
    let ClientRequest::ActivateTarget(m) = &requests[1] else { panic!("{requests:?}") };
    assert_eq!(m.target_unit_id, NPC);
    assert_ne!(m.client_cast_id, 0);
    // The next cast has another id.
    u.act_on(NPC);
    let ClientRequest::ActivateTarget(next) = &u.drain_requests()[0] else { panic!() };
    assert_ne!(next.client_cast_id, m.client_cast_id);
}

#[test]
fn a_creature_has_its_say_in_the_cast_at_it() {
    let u = store(creature(|c| {
        c.spells[0] = (555, 0);
        (c.cast_time_ms, c.cast_text, c.cast_visuals) = (2000, 7, 40);
    }));
    u.act_on(NPC);
    let requests = u.drain_requests();
    let ClientRequest::ActivateTarget(m) = &requests[1] else { panic!("{requests:?}") };
    let started = SpellStartOwn { client_cast_id: m.client_cast_id, casting_id: 9, target_unit_id: NPC, ..Default::default() };
    u.apply(&AnyMessage::SpellStartOwn(started));
    {
        let cast = u.cast(9).unwrap();
        assert_eq!((cast.duration_ms, cast.visual_group, cast.bar_text), (2000, 40, Some(7)));
    }
    // The spell takes no time of its own; the creature's gives it a bar.
    assert_eq!(u.get(PLAYER).unwrap().casting_id, 9);
    // Of a spell the creature does not list only the text is its.
    let other = SpellStart { casting_id: 10, spell4_id: 556, target_unit_id: NPC, use_target_cast_info: true, ..Default::default() };
    u.apply(&AnyMessage::SpellStart(other));
    let cast = u.cast(10).unwrap();
    assert_eq!((cast.duration_ms, cast.visual_group, cast.bar_text), (0, 0, Some(7)));
}

#[test]
fn a_row_without_a_spell_activates_the_unit() {
    // A datacube's row is a spell row; this creature has no spell.
    let u = store(creature(|c| c.datacube = 4));
    assert_eq!(u.primary_activation(NPC).name, "Datacube");
    assert!(u.act_on(NPC));
    assert_eq!(u.drain_requests(), [ClientRequest::ActivateUnitNoSpell(ActivateUnitNoSpell { unit_id: NPC })]);
}

#[test]
fn collectibles_and_corpses_are_looted() {
    let u = store(CreatureActivation::default());
    for (kind, name) in [(8, "Collect"), (1, "Loot")] {
        u.update(NPC, |n| n.kind = kind);
        u.activations_changed();
        assert_eq!(u.primary_activation(NPC).name, name);
        assert!(u.act_on(NPC));
        let loot = LootRequest { owner_unit_id: NPC, loot_unit_id: NPC, confirmed: false };
        assert_eq!(u.drain_requests(), [ClientRequest::Loot(loot)]);
    }
}

#[test]
fn chairs_vehicles_and_the_dead() {
    let chair = store(creature(|c| c.flags = 0x20_0000));
    // A chair is reached from close by; from 2 m the character walks to it.
    assert!(chair.act_on(NPC));
    assert_eq!((chair.walking_to(), chair.drain_requests()), (Some(NPC), vec![]));
    chair.end_walk();
    place(&chair, [0.0, 0.0, -0.05]);
    assert!(chair.act_on(NPC));
    let sit = CorpseLootInteractRequest { unit_id: NPC, flag: false };
    assert_eq!(chair.drain_requests(), [ClientRequest::CorpseLootInteract(sit)]);

    let vehicle = store(creature(|c| c.seats = 2));
    vehicle.update(NPC, |n| n.kind = openstar_lua::vehicle::KIND_VEHICLE);
    vehicle.activations_changed();
    assert!(vehicle.act_on(NPC));
    let board = VehicleBoardRequest { vehicle_unit_id: NPC, seat_type: 3, seat_index: 0 };
    assert_eq!(vehicle.drain_requests(), [ClientRequest::BoardVehicle(board)]);
}

#[test]
fn a_charter_names_the_registrar_it_is_filed_with() {
    let units = Rc::new(store(creature(|c| c.flags = 0x100)));
    units.act_on(NPC);
    units.drain_requests();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(openstar_lua::GuildLib).unwrap();
    rt.eval("t", "local g = require 'GuildLib' g.Create('Order', 1) g.Create('Band', 3)").unwrap();
    let registrars: Vec<u32> = units
        .drain_requests()
        .into_iter()
        .map(|r| match r {
            ClientRequest::GuildCreate(m) => m.registrar_unit_id,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(registrars, [NPC, 0]);
}

#[test]
fn a_farming_node_is_attacked() {
    let node = |tradeskill| {
        let u = store(creature(|c| c.harvest = Some(Harvest { tradeskill, ..Default::default() })));
        u.update(NPC, |n| n.kind = 5);
        u.activations_changed();
        u
    };
    let u = node(20);
    assert_eq!(u.primary_activation(NPC).name, "TradeskillNode");
    assert!(u.act_on(NPC));
    assert_eq!(u.drain_requests(), [target(NPC), ClientRequest::DefaultAttack(HeldKeyReport { held: false })]);
    // Without a tool equipped a mining node gives nothing.
    let ore = node(13);
    assert!(!ore.act_on(NPC));
    assert_eq!(ore.drain_requests(), [target(NPC)]);
}

#[test]
fn an_archive_article_is_asked_for_once_unlocked_by_the_unit() {
    use openstar_lua::galactic_archive::{ArchiveTables, ArticleRow};
    let archive = ArchiveTables { articles: [(12, ArticleRow::default())].into_iter().collect(), ..Default::default() };
    let u = store(creature(|c| {
        c.flags = 1;
        c.archive_article = 12;
    }))
    .with_archive_tables(archive);
    u.act_on(NPC);
    let ask = ClientRequest::ArchiveUnlock(GalacticArchiveUnlockRequest { article_id: 12 });
    assert_eq!(u.drain_requests(), [set_interaction(NPC, 0x42), ask]);
    u.apply(&AnyMessage::GalacticArchiveArticleUpdate(GalacticArchiveArticleUpdate {
        article_id: 12,
        unlock_mask: 0x8000_0000,
        ..Default::default()
    }));
    u.act_on(NPC);
    assert_eq!(u.drain_requests(), []);
}

#[test]
fn the_clicks_game_commands() {
    let u = store(creature(|c| c.flags = 1));
    u.target_unit(NPC);
    u.drain_requests();
    u.run_game_command(GAME_COMMAND_ACTIVATE_TARGET);
    assert_eq!(u.drain_requests(), [set_interaction(NPC, 0x42)]);
    u.run_game_command(GAME_COMMAND_DEFAULT_ATTACK);
    assert_eq!(u.drain_requests(), [ClientRequest::DefaultAttack(HeldKeyReport { held: false })]);
    u.update(NPC, |n| n.dead = true);
    u.run_game_command(GAME_COMMAND_DEFAULT_ATTACK);
    assert_eq!(u.drain_requests(), []);
}

/// Creature 10 stands at taxi node 1; 1 -> 2 -> 3 are legs, and 1 -> 4 is a shuttle's.
fn taxi_runtime(taxi_node: u32, flags: u32) -> (LuaRuntime, Rc<Units>) {
    let node = |id: u32, kind: u32| TaxiNodeRow {
        id,
        name: format!("Node {id}"),
        flags,
        flight_path_type: kind,
        world_location: id,
        content_tier: id,
        ..Default::default()
    };
    let location = |x: f32| WorldLocation { world: 51, position: [x, 0.0, 0.0], ..Default::default() };
    let paths = PathData { world_locations: (1..=5).map(|i| (i, location(i as f32))).collect(), ..Default::default() };
    let tables = ActivationTables {
        creatures: HashMap::from([(10, creature(|c| c.taxi_node = taxi_node))]),
        ..Default::default()
    };
    let scale = openstar_lua::openstar_rules::FormulaRow { floats: [100.0, 0.0, 0.0, 0.0, 0.0], ..Default::default() };
    let u = Units::new(Formulas::from_rows([(952, scale)]))
        .with_activation_tables(tables)
        .with_path_data(paths)
        .with_taxi_nodes([node(1, 0), node(2, 0), node(3, 0), node(4, 1), node(5, 1)])
        .with_taxi_routes([(11, 1, 2), (12, 2, 3), (13, 4, 5)]);
    u.insert(PLAYER, UnitState { kind: 20, ..Default::default() });
    u.insert(NPC, UnitState { creature_id: 10, ..Default::default() });
    u.set_player(Some(PLAYER));
    place(&u, [0.0, 0.0, -2.0]);
    let units = Rc::new(u);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    let info = Rc::new(GameInfo::default());
    info.world_id.set(51);
    rt.register(GameLib::new(info)).unwrap();
    (rt, units)
}

fn eval(rt: &LuaRuntime, code: &str) -> String {
    let values = rt.eval("t", &format!("local GameLib = require('GameLib') {code}")).unwrap();
    values.iter().map(|v| v.to_string().unwrap()).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_taxi_kiosk() {
    let (rt, u) = taxi_runtime(1, 0);
    assert_eq!(u.primary_activation(NPC).name, "FlightPathNew");
    u.apply(&AnyMessage::TaxiNodeList(TaxiNodeList { taxi_node_ids: vec![1, 2] }));
    assert_eq!(u.primary_activation(NPC).name, "FlightPath");
    events(&u);
    u.act_on(NPC);
    assert_eq!(events(&u), ["InvokeTaxiWindow(Unit(2), Bool(false))"]);
    u.drain_requests();
    let list = "local s = '' for _, n in ipairs(GameLib.GetUnitById(2):GetFlightPaths()) do \
                s = s .. n.idNode .. (n.bUnlocked and 'u' or '-') .. (n.bOrigin and 'o ' or ' ') end return s";
    assert_eq!(eval(&rt, list), "1uo 2u 3- 4- 5- ");
    // Over node 2: 100 * 2^2 + 100 * 3^2.
    let route = "local p = GameLib.GetUnitById(2):GetFlightPathToPoint(3) \
                 return table.concat(p.tRoute, ','), p.tPriceInfo.monPrice1:GetAmount()";
    assert_eq!(eval(&rt, route), "1,2,3 1300");
    assert_eq!(eval(&rt, "return GameLib.GetUnitById(2):GetFlightPathToPoint(4)"), "nil");
    // Node 3 is not unlocked.
    eval(&rt, "GameLib.GetUnitById(2):PurchaseFlightPath(3)");
    assert_eq!(u.drain_requests(), []);
    u.apply(&AnyMessage::TaxiNodeUnlocked(TaxiNodeUnlocked { taxi_node_id: 3 }));
    eval(&rt, "GameLib.GetUnitById(2):PurchaseFlightPath(3)");
    assert_eq!(u.drain_requests(), [ClientRequest::TaxiTravel(TaxiTravel { taxi_route_ids: vec![11, 12] })]);
}

#[test]
fn a_shuttle_and_a_settler_taxi() {
    let (rt, u) = taxi_runtime(4, 0);
    u.act_on(NPC);
    assert_eq!(events(&u).last().unwrap(), "InvokeShuttlePrompt(Unit(2))");
    assert_eq!(eval(&rt, "return GameLib.GetUnitById(2):GetTransferDestination()"), "Node 5");
    u.drain_requests();
    eval(&rt, "GameLib.GetUnitById(2):TakeShuttle()");
    assert_eq!(u.drain_requests(), [ClientRequest::TaxiTravel(TaxiTravel { taxi_route_ids: vec![13] })]);
    let (_rt, u) = taxi_runtime(1, 4);
    u.act_on(NPC);
    assert_eq!(events(&u).last().unwrap(), "InvokeTaxiWindow(Unit(2), Bool(true))");
}

#[test]
fn the_natives_read_the_rows_and_the_interact_target() {
    let u = Rc::new(talker(|c| c.flags = 1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&u));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    assert_eq!(eval(&rt, "return GameLib.GetInteractiveUnit()"), "nil");
    u.set_clock(1);
    assert_eq!(eval(&rt, "return GameLib.GetInteractiveUnit() == GameLib.GetUnitById(2)"), "true");
    let state = "local t = GameLib.GetUnitById(2):GetActivationState() return t.TalkTo ~= nil, t.Bank ~= nil, t.Vendor";
    assert_eq!(eval(&rt, state), "true true nil");
}

#[test]
fn talking_opens_the_dialog_whose_vendor_topic_opens_the_vendor() {
    let u = Rc::new(talker(|_| {}));
    u.update(NPC, |n| n.vendor = Some(0));
    u.activations_changed();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&u));
    rt.register(DialogSysLib).unwrap();
    assert!(u.act_on(NPC));
    assert_eq!(u.drain_requests(), [set_interaction(NPC, 0x25)]);
    assert_eq!(events(&u), [""; 0]);
    u.apply(&AnyMessage::DialogStart(DialogStart { unit_id: NPC, ..Default::default() }));
    assert_eq!(u.drain_requests(), [ClientRequest::DialogOpened(DialogOpened {})]);
    assert_eq!(names(&u), ["Dialog_ShowState"]);
    let topics = u.dialog_list(1);
    assert_eq!(topics.iter().map(|r| r.kind).collect::<Vec<_>>(), [0, 9]);
    u.dialog_select(topics[0].unique_id);
    assert_eq!(names(&u), ["Dialog_ResponseText", "Dialog_Close"]);
    assert_eq!(u.drain_requests(), [set_interaction(NPC, 0x31)]);
    assert_eq!((u.dialog_npc(), u.interaction()), (0, (NPC, 0x31)));
}

/// The voices asked for since the last call.
fn voices(u: &Units) -> Vec<SoundRequest> {
    u.drain_context_sounds().into_iter().filter(|s| matches!(s, SoundRequest::Voice { .. })).collect()
}

#[test]
fn a_vendor_greets_who_opens_it_by_the_quests_it_has() {
    // Lines 1 and 2 are a hello and a return line, 3 the one after its quests.
    let creature = CreatureDialogText {
        hello_lines: [1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        return_lines: [2, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        completed_line: 3,
        ..Default::default()
    };
    let dialog = DialogData {
        line_texts: HashMap::from([(1, 101), (2, 102), (3, 103)]),
        creatures: HashMap::from([(10, creature)]),
        vo: HashMap::from([(101, 7001), (102, 7002), (103, 7003)]),
        text: Some(std::sync::Arc::new(|id| Some(format!("Line {id}.")))),
        ..Default::default()
    };
    let says = |event| [SoundRequest::Voice { speaker: Speaker::Unit(NPC), event }];
    let u = store(CreatureActivation::default()).with_dialog_data(dialog.clone());
    u.update(NPC, |n| n.vendor = Some(0));
    u.activations_changed();
    assert!(u.act_on(NPC));
    assert_eq!(voices(&u), says(7001));
    // One that gives a quest: not started, under way, then done.
    let givers = HashMap::from([(TALK_QUEST.into(), vec![10])]);
    let communicator = CommunicatorData::new([], givers, HashMap::new());
    let u = store(CreatureActivation::default()).with_dialog_data(dialog).with_communicator(communicator);
    u.greet(NPC);
    assert_eq!(voices(&u), says(7001));
    quest(&u, TALK_QUEST, 1);
    u.greet(NPC);
    assert_eq!(voices(&u), says(7002));
    quest(&u, TALK_QUEST, 3);
    u.greet(NPC);
    assert_eq!(voices(&u), says(7003));
}

#[test]
fn ending_the_dialog_ends_its_interaction() {
    let u = talker(|_| {});
    u.act_on(NPC);
    u.drain_requests();
    // An NPC with nothing to say closes at once.
    u.apply(&AnyMessage::DialogStart(DialogStart { unit_id: NPC, ..Default::default() }));
    assert_eq!(u.drain_requests(), [set_interaction(0, 0x65)]);
    assert_eq!(names(&u), ["Dialog_Close"]);
    assert_eq!(u.interaction(), (0, 0x65));
}

#[test]
fn a_unit_event_argument_is_nil_for_no_unit() {
    let u = talker(|_| {});
    u.set_clock(1);
    u.drain_ui_events();
    u.remove(NPC);
    u.set_clock(2);
    let last = u.drain_ui_events().into_iter().rfind(|e| e.name == "InteractiveUnitChanged").unwrap();
    assert_eq!(last.args, [EventArg::Nil, EventArg::Str(String::new())]);
}

#[test]
fn a_dead_or_hostile_or_fighting_unit() {
    // A bank serves neither the dead nor its enemies; the row for a spell serves a dead unit.
    let u = store(creature(|c| {
        c.flags = 1;
        c.spells[0] = (555, 0);
    }));
    assert_eq!(rows(&u), [0x32, 0x42]);
    u.update(NPC, |n| n.dead = true);
    u.activations_changed();
    assert_eq!(u.primary_activation(NPC).name, "Spell");
    u.update(NPC, |n| (n.dead, n.in_combat) = (false, true));
    u.activations_changed();
    assert_eq!((u.primary_activation(NPC).name, rows(&u)), ("Busy", vec![0, 0x32, 0x42]));
    let bank = store(creature(|c| c.flags = 1));
    bank.update(NPC, |n| n.dead = true);
    bank.activations_changed();
    assert_eq!(rows(&bank), [0; 0]);
}

#[test]
fn quests_mark_what_they_want_killed() {
    let u = store(CreatureActivation::default());
    assert_eq!(rows(&u), [0; 0]);
    assert_eq!(u.primary_activation(NPC).id, NONE);
    quest(&u, KILL_QUEST, 1);
    assert_eq!(u.primary_activation(NPC).name, "QuestKill");
    // Nothing to act on, and no outline: the row's flag at +0x0a is clear.
    assert!(!u.act_on(NPC));
    u.set_mouse_over(NPC);
    assert_eq!(u.marked_unit(false), 0);
    quest(&u, KILL_QUEST, 3);
    assert_eq!(u.primary_activation(NPC).id, NONE);
    assert_eq!(u.marked_unit(false), NPC);
}

#[test]
fn a_path_turns_its_rows_on() {
    let on = |path: u8, flags: u32| {
        let u = store(creature(|c| c.flags = flags));
        let m = PathInitialization { active_path: path, path_xp: [0; 4], unlocked_paths: 0xf, last_change_days: 0.0 };
        u.apply(&AnyMessage::PathInitialization(m));
        u.activations_changed();
        rows(&u)
    };
    assert_eq!(on(3, 0x20), [0x22]);
    assert_eq!(on(1, 0x40), [0x1A]);
    assert_eq!(on(1, 0x1_0000), [0x4A]);
    assert_eq!(on(0, 0x1_0060), [0; 0]);
}

#[test]
fn doors_lockboxes_and_portals() {
    let u = store(CreatureActivation::default());
    u.update(NPC, |n| n.kind = 4);
    u.activations_changed();
    assert_eq!(u.primary_activation(NPC).name, "Door");
    u.update(NPC, |n| (n.kind, n.ui_flags) = (0, 0x20_0000));
    u.activations_changed();
    assert_eq!(u.primary_activation(NPC).name, "InstanceLockbox");
    for (kind, expected) in [(0, vec![]), (1, vec![0x24]), (2, vec![]), (3, vec![0x24])] {
        let portal = store(creature(|c| (c.instance_portal, c.instance_portal_type) = (3, Some(kind))));
        assert_eq!(rows(&portal), expected, "type {kind}");
    }
}

#[test]
fn the_nearby_candidate_is_outlined_before_the_target() {
    const OTHER: u32 = 3;
    let u = store(creature(|c| c.flags = 1));
    u.insert(OTHER, UnitState { creature_id: 11, ..Default::default() });
    u.set_unit_positions([(NPC, [0.0, 0.0, -10.0]), (OTHER, [1.0, 0.0, 0.0])].into_iter());
    u.target_unit(OTHER);
    assert_eq!(u.marked_unit(false), OTHER);
    u.set_clock(1);
    assert_eq!(u.marked_unit(false), NPC);
    u.set_mouse_over(OTHER);
    assert_eq!(u.marked_unit(false), OTHER);
    // A chair that offers nothing (another's kill) has no outline.
    let chair = store(creature(|c| c.flags = 0x20_0000));
    chair.set_mouse_over(NPC);
    assert_eq!(chair.marked_unit(false), NPC);
    chair.update(NPC, |n| n.dead = true);
    chair.activations_changed();
    assert_eq!(chair.marked_unit(false), 0);
}

#[test]
fn the_target_comes_before_a_nearer_unit() {
    let u = store(creature(|c| c.flags = 1));
    u.insert(3, UnitState { creature_id: 10, ..Default::default() });
    let put = |npc: [f32; 3]| u.set_unit_positions([(NPC, npc), (3, [0.0, 0.0, -1.0])].into_iter());
    put([0.0, 0.0, -4.0]);
    u.set_clock(1);
    assert_eq!(u.interact_target(), 3);
    u.target_unit(NPC);
    u.set_clock(2);
    assert_eq!(u.interact_target(), NPC);
    // Past the wide cone's 5 m the nearer one wins again.
    put([0.0, 0.0, -9.0]);
    u.set_clock(3);
    assert_eq!(u.interact_target(), 3);
}

/// Walks the player toward the unit at 5 m a second, `ms` at a time, until the walk ends or `steps` are over.
fn walk(u: &Units, at: &mut [f32; 3], clock: &mut u32, steps: u32) -> u32 {
    for n in 0..steps {
        *clock += 50;
        u.set_player_position(*at);
        u.set_clock(*clock);
        match u.walk_step(WalkInput::default()) {
            Some(yaw) => {
                at[0] -= yaw.sin() * 0.25;
                at[2] -= yaw.cos() * 0.25;
            }
            None if u.walking_to().is_none() => return n,
            None => {}
        }
    }
    steps
}

#[test]
fn out_of_reach_the_character_walks_there_and_then_acts() {
    let u = store(creature(|c| c.flags = 1));
    place(&u, [6.0, 0.0, -12.0]);
    u.set_hit_radii([(PLAYER, 1.0), (NPC, 0.5)].into_iter());
    u.target_unit(NPC);
    u.drain_requests();
    assert!(u.act_on(NPC));
    assert_eq!((u.walking_to(), u.drain_requests()), (Some(NPC), vec![]));
    let (mut at, mut clock) = ([0.0; 3], 0);
    assert!(walk(&u, &mut at, &mut clock, 200) < 200);
    // It stopped a bank's 6 m from edge to edge, 7.5 m from the middle, and opened it.
    let left = ((at[0] - 6.0).powi(2) + (at[2] + 12.0).powi(2)).sqrt();
    assert!((7.2..=7.5).contains(&left), "{left}");
    assert_eq!(u.drain_requests(), [set_interaction(NPC, 0x42)]);
    assert_eq!(names(&u).last(), Some(&"ShowBank"));
}

#[test]
fn the_action_waits_three_ticks_in_reach() {
    let u = store(creature(|c| c.flags = 1));
    place(&u, [0.0, 0.0, -8.0]);
    u.target_unit(NPC);
    u.act_on(NPC);
    u.drain_requests();
    place(&u, [0.0, 0.0, -5.0]);
    for _ in 0..3 {
        assert_eq!(u.walk_step(WalkInput::default()), None);
        assert_eq!((u.walking_to(), u.drain_requests()), (Some(NPC), vec![]));
    }
    u.walk_step(WalkInput::default());
    assert_eq!((u.walking_to(), u.drain_requests()), (None, vec![set_interaction(NPC, 0x42)]));
}

#[test]
fn what_ends_the_walk() {
    let start = || {
        let u = store(creature(|c| c.flags = 1));
        place(&u, [0.0, 0.0, -15.0]);
        u.target_unit(NPC);
        assert!(u.act_on(NPC));
        assert_eq!(u.walk_step(WalkInput::default()), Some(0.0));
        u
    };
    // A move or turn key, and being held. In the air it only waits.
    for input in [WalkInput { steered: true, ..Default::default() }, WalkInput { held: true, ..Default::default() }] {
        let u = start();
        assert_eq!((u.walk_step(input), u.walking_to()), (None, None));
    }
    let u = start();
    assert_eq!(u.walk_step(WalkInput { airborne: true, ..Default::default() }), None);
    assert_eq!(u.walk_step(WalkInput::default()), Some(0.0));
    // Another target, or the unit gone.
    u.target_unit(PLAYER);
    assert_eq!(u.walking_to(), None);
    let u = start();
    u.remove(NPC);
    assert_eq!((u.walk_step(WalkInput::default()), u.walking_to()), (None, None));
    // Half a second without getting anywhere.
    let u = start();
    u.set_clock(400);
    assert!(u.walk_step(WalkInput::default()).is_some());
    u.set_clock(501);
    assert_eq!((u.walk_step(WalkInput::default()), u.walking_to()), (None, None));
    // It stands on a ledge above.
    let u = start();
    place(&u, [0.5, 9.0, 0.0]);
    assert_eq!((u.walk_step(WalkInput::default()), u.walking_to()), (None, None));
}

/// [`store`] with the player's path known and an affiliation with an icon of its own.
fn on_a_path(c: CreatureActivation) -> Units {
    let tables = ActivationTables {
        creatures: HashMap::from([(10, c)]),
        affiliation_icons: HashMap::from([(4, "Own.m3".to_string())]),
        ..Default::default()
    };
    let u = Units::new(Formulas::from_rows([])).with_activation_tables(tables).with_quest_data(quests());
    u.insert(PLAYER, UnitState { kind: 20, level: 10, ..Default::default() });
    u.insert(NPC, UnitState { creature_id: 10, ..Default::default() });
    u.set_player(Some(PLAYER));
    place(&u, [0.0, 0.0, -2.0]);
    u.apply(&AnyMessage::PathInitialization(PathInitialization { active_path: 2, ..Default::default() }));
    u
}

#[test]
fn the_row_that_stands_for_a_unit_gives_the_mark_over_its_head() {
    let u = on_a_path(creature(|_| {}));
    assert_eq!(u.overhead_icon(NPC), None);
    quest(&u, TALK_QUEST, 1);
    assert_eq!(u.overhead_icon(NPC).as_deref(), Some("UI\\Interface\\Overheads\\UI_CRB_Overhead_A_Chat.M3"));
    // The affiliation's icon goes before the row's, but only where there is a mark at all.
    let u = on_a_path(creature(|c| c.affiliation = 4));
    assert_eq!(u.overhead_icon(NPC), None);
    quest(&u, TALK_QUEST, 1);
    assert_eq!(u.overhead_icon(NPC).as_deref(), Some("Own.m3"));
}

/// [`on_a_path`]'s Scientist and an NPC who gives quests 1 (the Scientist's, taken and handed in at once) and 2 (the
/// Scientist's), and receives 1.
fn path_quest_giver() -> Units {
    let mut data = QuestData::default();
    for (id, flags) in [(1, 1), (2, 0)] {
        let gates = QuestGates { path: 2, faction: 2, ..Default::default() };
        data.quests.insert(id, QuestRow { flags, gates, ..Default::default() });
    }
    let givers = HashMap::from([(1, vec![10]), (2, vec![10])]);
    let calls = CommunicatorData::new(Vec::new(), givers, HashMap::from([(1, vec![10])]));
    let tables = ActivationTables { creatures: HashMap::from([(10, creature(|_| {}))]), ..Default::default() };
    let u = Units::new(Formulas::from_rows([]))
        .with_activation_tables(tables)
        .with_quest_data(data)
        .with_communicator(calls);
    u.insert(PLAYER, UnitState { kind: 20, level: 10, ..Default::default() });
    u.insert(NPC, UnitState { creature_id: 10, ..Default::default() });
    u.set_player(Some(PLAYER));
    u.apply(&AnyMessage::PathInitialization(PathInitialization { active_path: 2, ..Default::default() }));
    u
}

#[test]
fn a_paths_quest_marks_its_giver_with_the_path() {
    use openstar_lua::activation::Callout;
    let u = Rc::new(path_quest_giver());
    let icon = |u: &Units| u.overhead_icon(NPC).unwrap_or_default().replace("UI\\Interface\\Overheads\\", "");
    // Quest 1 can be handed in at once: QuestReward (11) stands before QuestNew (16), but shows no tick.
    assert_eq!(rows(&u), [11, 16]);
    assert_eq!(icon(&u), "UI_CRB_Overhead_A_Scientist.M3");
    assert_eq!(u.callout(NPC).map(|c| c.0), Some(Callout::Scientist));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&u));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let state = "local t = GameLib.GetUnitById(2):GetActivationState().QuestNew \
        return t.bIsActive, t.bCanInteract, t.bUsePlayerPath, t.bShowOverhead, t.bShowCallout, t.bUseableWhenDead";
    assert_eq!(eval(&rt, state), "true true true true false false");
    // One in progress has the path's other icon, and no callout.
    quest(&u, 1, 3);
    quest(&u, 2, 1);
    assert_eq!(rows(&u), [51]);
    assert_eq!((icon(&u).as_str(), u.callout(NPC)), ("UI_CRB_Overhead_AC_Scientist.M3", None));
}

#[test]
fn something_to_use_has_a_callout() {
    use openstar_lua::activation::Callout;
    let used = |f: &dyn Fn(&mut CreatureActivation)| {
        on_a_path(creature(|c| {
            c.quest_anim = (900, u32::MAX);
            f(c);
        }))
    };
    let u = used(&|_| {});
    assert_eq!(u.callout(NPC), None, "its quest is not active");
    quest(&u, TALK_QUEST, 1);
    // To talk goes before to use, and has the overhead mark instead.
    assert_eq!(u.callout(NPC), None);
    let u = used(&|c| c.quest_anim.0 = 901);
    quest(&u, KILL_QUEST, 1);
    assert_eq!(u.callout(NPC), Some((Callout::Interact, 100.0)), "without the formula row the range is 100 m");
    let near = used(&|c| (c.quest_anim.0, c.callout_range) = (901, Some(12.0)));
    quest(&near, KILL_QUEST, 1);
    assert_eq!(near.callout(NPC), Some((Callout::Interact, 12.0)));
    let lore = on_a_path(creature(|c| c.datacube = 5));
    assert_eq!(lore.callout(NPC).map(|c| c.0), Some(Callout::Lore));
}

#[test]
fn a_quest_is_listed_for_the_units_it_is_after() {
    let u = Rc::new(on_a_path(creature(|_| {})));
    quest(&u, KILL_QUEST, 1);
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&u));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let ask = "require 'GameLib' local t = GameLib.GetUnitById(2):GetRewardInfo() \
        if #t == 0 then return 'none' end local r = t[1] \
        return table.concat({ #t, r.strType, r.eType, r.idQuest, tostring(r.bShowCount), r.nCompleted, r.nNeeded }, ' ')";
    assert_eq!(eval(&rt, ask), "1 Quest 0 901 true 0 1");
    let killed = QuestObjectiveProgress { quest_id: KILL_QUEST, objective_index: 0, count: 1 };
    u.apply(&AnyMessage::QuestObjectiveProgress(killed));
    assert_eq!(eval(&rt, ask), "none");
}
