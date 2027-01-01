//! The states of an ActionBarButton (FUN_1405c8ec0, FUN_1405c8130, FUN_1405c8600, FUN_1406c7e60): refused by what, with
//! which look, the prompt, the charges and the flashes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::cast_rules::{CastRules, Runner, RunnerArt};
use openstar_lua::openstar_rules::{EffectTimings, Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_ui::tree::ShortcutState;
use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
use openstar_lua::openstar_wire::{
    AbilityCharges, AbilityUpdate, ActionSet, ActionSetEntry, AnyMessage, CharacterInitialize, CharacterInitializeItem, ItemAdd,
    ItemLocation, ItemRecord, ItemRemove, ItemStackCount, PetDespawned, PetSpawned, RegisterWorldUnit, SpellCooldown, SpellEffectInfo, SpellFinish,
    SpellFinishWithReason, SpellGo, SpellStart, SpellTargetInfo, UnitIndexedValue,
};
use openstar_lua::item::{ItemData, ItemDef, ItemSpecialRow};
use openstar_lua::collectibles::{MountData, MountEffect};
use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow};
use openstar_lua::targeting::PlayerMotion;
use openstar_lua::{CcEntry, ClientRequest, GameInfo, GameLib, LuaRuntime, Units};

const PLAYER: u32 = 1;
const FOE: u32 = 2;
/// The slots' spells: base id and `Spell4` id.
const STRIKE: (u32, u32) = (500, 5001);
const HEAL: (u32, u32) = (510, 5101);
const MINES: (u32, u32) = (520, 5201);
const GHOSTLY: (u32, u32) = (530, 5301);
const BOLSTER: (u32, u32) = (540, 5401);
const BASH: (u32, u32) = (550, 5501);
const GAMMA: (u32, u32) = (560, 5601);
/// A bot's summon, which asks for stealth here so that it is refused, and the bot's ability at two tiers.
const SUMMON: (u32, u32) = (580, 5801);
const BLITZ: (u32, [u32; 2]) = (590, [5901, 5902]);
/// `Class.tbl` 4.
const MEDIC: u32 = 4;
/// An effect of type 90 that gives Mines three charges more.
const MORE_MINES: u32 = 145891;
/// A potion and the spell it casts.
const POTION: u32 = 4000;
const DRINK: u32 = 5701;
const IN_STEALTH: u32 = 13653;
const STEALTH_PROMPT: u32 = 4;

struct Files;

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        path.eq_ignore_ascii_case("UI/T.xml").then(|| {
            br#"<Forms><Form Class="Window" Name="Main">
                <Control Class="ActionBarButton" Name="Strike" ContentType="LASBar" ContentId="0"/>
                <Control Class="ActionBarButton" Name="Heal" ContentType="LASBar" ContentId="1"/>
                <Control Class="ActionBarButton" Name="Mines" ContentType="LASBar" ContentId="2"/>
                <Control Class="ActionBarButton" Name="Ghostly" ContentType="LASBar" ContentId="3"/>
                <Control Class="ActionBarButton" Name="Bolster" ContentType="LASBar" ContentId="4"/>
                <Control Class="ActionBarButton" Name="Bash" ContentType="LASBar" ContentId="5"/>
                <Control Class="ActionBarButton" Name="Gamma" ContentType="LASBar" ContentId="6"/>
                <Control Class="ActionBarButton" Name="Summon" ContentType="LASBar" ContentId="7"/>
                <Control Class="ActionBarButton" Name="Potion" ContentType="GCBar" ContentId="27"/>
                <Control Class="ActionBarButton" Name="Gadget" ContentType="GCBar" ContentId="0"/>
                <Control Class="ActionBarButton" Name="BarItem" ContentType="SBar" ContentId="12"/>
                <Control Class="ActionBarButton" Name="BarMacro" ContentType="SBar" ContentId="13"/>
                <Control Class="ActionBarButton" Name="BarContext" ContentType="SBar" ContentId="14"/>
            </Form></Forms>"#
                .to_vec()
        })
    }
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

struct Bar {
    rt: LuaRuntime,
    tree: Rc<RefCell<WindowTree>>,
    units: Rc<Units>,
}

impl Bar {
    fn new() -> Bar {
        let spell = |(base_id, _): (u32, u32)| SpellCast { base_id, tier: 1, spell_type: 5, ..Default::default() };
        let mut spells = SpellCasts::from_spells([
            // Round its caster, for the living who neither steer, ride nor sprint (`Spell4Conditions` 43).
            (STRIKE.1, SpellCast { target_type: 2, caster_conditions_id: 43, global_cooldown: 2, ..spell(STRIKE) }),
            // On a target within 35 m.
            (HEAL.1, SpellCast { target_type: 1, max_range: 35.0, ..spell(HEAL) }),
            // For the dead alone (`Spell4Conditions` 13).
            (GHOSTLY.1, SpellCast { caster_conditions_id: 13, ..spell(GHOSTLY) }),
            // Helpful, on a target or on oneself, as an Esper's Bolster, and for one who stands still, as Meditate is
            // (`Spell4Conditions` 2).
            (BOLSTER.1, SpellCast { target_type: 1, caster_conditions_id: 2, max_range: 35.0, ..spell(BOLSTER) }),
            (BASH.1, SpellCast { target_type: 2, ..spell(BASH) }),
            (GAMMA.1, SpellCast { target_type: 2, innate_costs: [(18, 1), (0, 0)], ..spell(GAMMA) }),
            (MINES.1, SpellCast { charges: [2, 10_000, 1], ..spell(MINES) }),
            (SUMMON.1, SpellCast { pet_switch: BLITZ.1[0], caster_prerequisite: IN_STEALTH, target_type: 2, ..spell(SUMMON) }),
            (BLITZ.1[0], SpellCast { target_type: 1, ..spell((BLITZ.0, 0)) }),
            (BLITZ.1[1], SpellCast { target_type: 1, tier: 2, ..spell((BLITZ.0, 0)) }),
            (DRINK, SpellCast { base_id: 570, tier: 1, ..Default::default() }),
        ]);
        for (base, id) in [STRIKE, HEAL, MINES, GHOSTLY, BOLSTER, BASH, GAMMA, SUMMON] {
            spells.add_tier(base, 1, id);
            spells.set_icon(base, "Icon");
        }
        spells.add_tier(BLITZ.0, 1, BLITZ.1[0]);
        spells.add_tier(BLITZ.0, 2, BLITZ.1[1]);
        spells.set_icon(BLITZ.0, "Blitz");
        spells.add_conditions(43, 0x4E1, 0);
        spells.add_conditions(2, 0x6ED, 0);
        spells.add_conditions(13, 0xE1, 1);
        spells.cast_rules.set(
            STRIKE.1,
            CastRules {
                caster_cc: (0b1011, 0),
                runners: [Runner { id: STEALTH_PROMPT, target_type: 0, prerequisite: IN_STEALTH }, Runner::default()],
                ..Default::default()
            },
        );
        spells.cast_rules.set(BASH.1, CastRules { weapon_slot: 1, vertical_range: -1.0, ..Default::default() });
        for (id, mechanic_flags) in [(HEAL.1, 0x10), (BOLSTER.1, 0x0B)] {
            spells.cast_rules.set(id, CastRules { vertical_range: -1.0, mechanic_flags, ..Default::default() });
        }
        let art = RunnerArt { sprite: "sprAS_Prompt_Stealth".into(), tint: [1.0; 4], rate: 1.0 };
        spells.cast_rules.set_runner_art(STEALTH_PROMPT, art);
        let mut stealth = PrerequisiteRow::default();
        stealth.entries[0] = PrerequisiteEntry { kind: 116, comparison: 1, ..Default::default() };
        let mut timings = EffectTimings::default();
        timings.add_bonus_charges(MORE_MINES, MINES.0, 3);
        let units = Rc::new(
            Units::new(Formulas::from_rows([]))
                .with_spells(spells)
                .with_effect_timings(timings)
                // Strike also calls a mount (its effect of type 36), for the depth of water that refuses one.
                .with_mounts(MountData { effects: HashMap::from([(STRIKE.1, MountEffect::default())]), ..Default::default() })
                .with_class_resources(HashMap::from([(MEDIC, [5, 18, 18, 18, 18, 18, 0, 16])]))
                .with_prerequisites(HashMap::from([(IN_STEALTH, stealth)])),
        );
        for unit_id in [PLAYER, FOE] {
            units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id, ..Default::default() }));
            // Registered without health, a unit is dead.
            units.update(unit_id, |u| u.dead = false);
        }
        units.set_player(Some(PLAYER));
        let slots = [(0, STRIKE), (1, HEAL), (2, MINES), (3, GHOSTLY), (4, BOLSTER), (5, BASH), (6, GAMMA), (7, SUMMON)];
        let item = |(slot, (item_id, _)): (u32, (u32, u32))| CharacterInitializeItem {
            record: ItemRecord { item_id, location: ItemLocation { location: 4, slot }, ..Default::default() },
            reason: 0,
        };
        units.apply(&AnyMessage::CharacterInitialize(CharacterInitialize {
            items: slots.map(item).into(),
            ..Default::default()
        }));
        let entry = |(slot, (object_id, _)): (u32, (u32, u32))| ActionSetEntry {
            shortcut_type: 4,
            location: ItemLocation { location: 0, slot },
            object_id,
        };
        units.apply(&AnyMessage::ActionSet(ActionSet {
            action_set_index: 0,
            set_flags: 1,
            result: 1,
            entries: slots.map(entry).into(),
        }));
        let mut rt = LuaRuntime::new().unwrap();
        let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
        rt.attach_ui(Rc::clone(&tree), Rc::new(RefCell::new(UiResources::empty())), Rc::new(Files));
        rt.attach_units(Rc::clone(&units));
        rt.attach_items(Rc::new(ItemData {
            items: HashMap::from([(POTION, ItemDef { icon: "Icon".into(), special: 1, ..Default::default() })]),
            specials: HashMap::from([(1, ItemSpecialRow { spell_on_activate: DRINK, ..Default::default() })]),
            ..Default::default()
        }));
        rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
        rt.exec("Test", "t.lua", br#"W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/T.xml"), "Main", nil, {})"#).unwrap();
        units.set_clock(1000);
        Bar { rt, tree, units }
    }

    /// How many requests a press of the key of slot `slot` sends.
    fn press(&self, slot: u8) -> usize {
        self.units.drain_requests();
        self.units.action_bar_key(slot, true, Default::default(), 0);
        self.units.drain_requests().len()
    }

    /// `name`'s state on the next frame.
    fn state(&self, name: &str) -> ShortcutState {
        self.rt.update(0.0);
        let mut out = None;
        self.tree.borrow_mut().for_each_window_mut(|_, w| {
            if w.name == name {
                out = Some(w.shortcut_state.clone());
            }
        });
        out.unwrap()
    }

    /// Whether `name` is red, darkened, and how much of its colour is left.
    fn look(&self, name: &str) -> (bool, bool, f32) {
        let s = self.state(name);
        (s.refused, s.darkened, s.saturation)
    }

    fn cooldown(&self, kind: u8, id: u32, duration_ms: u32) {
        let m = SpellCooldown { r#type: kind, spell4_id: id, cooldown_id: id, duration_ms };
        self.units.apply(&AnyMessage::SpellCooldown(m));
    }
}

const LIT: (bool, bool, f32) = (false, false, 1.0);
const DARK: (bool, bool, f32) = (true, true, 1.0);

#[test]
fn a_cooldown_greys_the_icon_and_does_not_darken_it() {
    let bar = Bar::new();
    assert_eq!(bar.look("Strike"), LIT);
    bar.cooldown(1, STRIKE.1, 9000);
    assert_eq!(bar.look("Strike"), (true, false, 0.4));
}

#[test]
fn a_targeted_spell_wants_a_target_in_reach() {
    let bar = Bar::new();
    assert_eq!(bar.look("Heal"), DARK, "no target");
    assert_eq!(bar.look("Strike"), LIT, "one round its caster needs none");
    bar.units.update(PLAYER, |u| u.target = FOE);
    bar.units.set_unit_positions([(FOE, [30.0, 0.0, 0.0])].into_iter());
    assert_eq!(bar.look("Heal"), LIT);
    bar.units.set_unit_positions([(FOE, [40.0, 0.0, 0.0])].into_iter());
    assert_eq!(bar.look("Heal"), DARK);
    // A press is kept back for what of the target refuses it, and goes out while only a cooldown does.
    assert_eq!(bar.press(1), 0);
    bar.cooldown(1, STRIKE.1, 9000);
    assert_eq!(bar.press(0), 1);
    // Edge to edge.
    bar.units.set_hit_radii([(FOE, 4.0), (PLAYER, 1.2)].into_iter());
    assert_eq!(bar.look("Heal"), LIT);
}

#[test]
fn the_dead_and_the_living_have_their_own_spells() {
    let bar = Bar::new();
    assert_eq!((bar.look("Strike"), bar.look("Ghostly")), (LIT, DARK));
    bar.units.update(PLAYER, |u| u.dead = true);
    assert_eq!((bar.look("Strike"), bar.look("Ghostly")), (DARK, LIT));
}

#[test]
fn crowd_control_darkens_what_it_stops() {
    let bar = Bar::new();
    let cc = |state| bar.units.update(PLAYER, |u| u.cc = vec![CcEntry { state, instance_id: 1, casting_id: 1 }]);
    cc(2);
    assert_eq!(bar.look("Strike"), LIT, "a root stops no strike");
    cc(0);
    assert_eq!(bar.look("Strike"), DARK, "a stun does");
}

#[test]
fn the_bar_stays_lit_on_a_mount() {
    let bar = Bar::new();
    let mount = RegisterWorldUnit { unit_id: 3, ..Default::default() };
    bar.units.apply(&AnyMessage::RegisterWorldUnit(mount));
    bar.units.update(3, |u| u.kind = 7);
    bar.units.update(PLAYER, |u| u.riding = (3, 0, 0));
    assert_eq!(bar.look("Strike"), LIT);
}

#[test]
fn the_prompt_shows_while_its_prerequisite_holds_and_the_spell_can_be_cast() {
    let bar = Bar::new();
    let prompt = |bar: &Bar| bar.state("Strike").prompt.map(|p| p.0);
    assert_eq!(prompt(&bar), None);
    bar.units.update(PLAYER, |u| u.stealthed = true);
    assert_eq!(prompt(&bar).as_deref(), Some("sprAS_Prompt_Stealth"));
    bar.cooldown(1, STRIKE.1, 9000);
    assert_eq!(prompt(&bar), None);
}

#[test]
fn an_ability_without_charges_left_is_dark_and_counts_them() {
    let bar = Bar::new();
    let charges = |charges| {
        bar.units.apply(&AnyMessage::AbilityCharges(AbilityCharges { spell4_base_id: MINES.0, charges }));
    };
    assert_eq!(bar.state("Strike").count, "");
    charges(5);
    let s = bar.state("Mines");
    assert_eq!((s.count.as_str(), s.refused, s.recharge), ("2", false, 0.0), "no more than it can have");
    bar.units.update(PLAYER, |u| {
        u.props.set(openstar_lua::openstar_rules::unit::prop::COOLDOWN_REDUCTION_MODIFIER, 1.0);
    });
    charges(1);
    assert_eq!(bar.state("Mines").recharge, 1.0);
    bar.units.set_clock(3500);
    charges(0);
    let s = bar.state("Mines");
    assert_eq!((s.count.as_str(), s.darkened, s.recharge), ("0", true, 0.75), "the recharge goes on");
    // One comes back: the next starts anew.
    charges(1);
    assert_eq!(bar.state("Mines").recharge, 1.0);
}

#[test]
fn the_flashes_start_as_a_cooldown_ends_and_a_cast_is_cut_short() {
    let bar = Bar::new();
    bar.cooldown(0, 0, 500);
    bar.cooldown(1, STRIKE.1, 800);
    let s = bar.state("Strike");
    assert_eq!((s.ready_at, s.off_cooldown_at), (None, None));
    bar.units.set_clock(1600);
    let s = bar.state("Strike");
    assert!(s.ready_at.is_some() && s.off_cooldown_at.is_none());
    bar.units.set_clock(1900);
    assert!(bar.state("Strike").off_cooldown_at.is_some());
    assert!(bar.state("Heal").off_cooldown_at.is_none());

    let cast = |casting_id| {
        let m = SpellStart { casting_id, spell4_id: STRIKE.1, caster_unit_id: PLAYER, ..Default::default() };
        bar.units.apply(&AnyMessage::SpellStart(m));
    };
    let end = |casting_id, reason| {
        let m = SpellFinishWithReason { casting_id, reason, ..Default::default() };
        bar.units.apply(&AnyMessage::SpellFinishWithReason(m));
    };
    cast(1);
    end(1, 0);
    assert!(bar.state("Strike").interrupted_at.is_none(), "it ended well");
    cast(2);
    end(2, 11);
    assert!(bar.state("Strike").interrupted_at.is_some());
}

#[test]
fn a_helpful_spell_falls_back_to_its_caster() {
    // On the real client Bolster is lit without a target and with a neutral one, and its press names the caster (capture
    // of 2026-12-26).
    let bar = Bar::new();
    assert_eq!(bar.look("Bolster"), LIT);
    bar.units.update(PLAYER, |u| u.target = FOE);
    bar.units.set_unit_positions([(FOE, [90.0, 0.0, 0.0])].into_iter());
    assert_eq!((bar.look("Bolster"), bar.look("Heal")), (LIT, DARK));
    bar.units.drain_requests();
    bar.units.action_bar_key(4, true, Default::default(), 0);
    let sent = bar.units.drain_requests();
    assert!(matches!(&sent[..], [ClientRequest::AbilityButton(b)] if b.target_unit_id == PLAYER));
}

#[test]
fn how_the_player_moves_darkens_what_wants_them_still() {
    let bar = Bar::new();
    let look = |motion| {
        bar.units.set_player_motion(motion);
        (bar.look("Bolster").1, bar.look("Strike").1)
    };
    let of = PlayerMotion::default;
    assert_eq!(look(of()), (false, false));
    assert_eq!(look(PlayerMotion { moving: true, ..of() }), (true, false));
    assert_eq!(look(PlayerMotion { jumping: true, in_air: true, ..of() }), (true, false));
    assert_eq!(look(PlayerMotion { in_air: true, ..of() }), (true, false));
}

/// `FUN_14039a040`: a mount is not called in water more than a metre over the feet (`GameFormula` 1173), and the press is
/// not sent.
#[test]
fn a_mount_is_refused_in_deep_water() {
    let bar = Bar::new();
    let look = |depth| {
        bar.units.set_player_motion(PlayerMotion { swimming: depth > 1.2, depth, ..Default::default() });
        bar.look("Strike")
    };
    assert_eq!([look(0.0), look(0.9), look(1.5)], [LIT, LIT, DARK]);
    bar.units.drain_requests();
    let press = || {
        bar.units.action_bar_key(0, true, Default::default(), 0);
        bar.units.drain_requests().len()
    };
    assert_eq!(press(), 0);
    // It is none of another spell's business.
    assert_eq!(bar.look("Bolster"), LIT);
    look(0.9);
    assert_eq!(press(), 1);
}

#[test]
fn a_weapons_ability_wants_the_weapon_worn() {
    let bar = Bar::new();
    assert_eq!(bar.look("Bash"), DARK);
    bar.units.apply(&AnyMessage::ItemAdd(ItemAdd {
        item: ItemRecord { item_guid: 9, item_id: 1, location: ItemLocation { location: 0, slot: 16 }, ..Default::default() },
        ..Default::default()
    }));
    assert_eq!(bar.look("Bash"), LIT);
}

#[test]
fn a_cost_in_the_classes_own_vital_is_paid_from_its_resource() {
    // A Medic's Core, vital 18, is the class's resources 1 to 5 (`Class.tbl`).
    let bar = Bar::new();
    bar.units.update(PLAYER, |u| u.class_id = MEDIC);
    assert_eq!(bar.look("Gamma"), DARK);
    bar.units.update(PLAYER, |u| u.resources[1] = 4.0);
    assert_eq!(bar.look("Gamma"), LIT);
    // No class of another vital is refused for it.
    bar.units.update(PLAYER, |u| (u.class_id, u.resources[1]) = (MEDIC + 1, 0.0));
    assert_eq!(bar.look("Gamma"), LIT);
}

/// `FUN_1403b2240`: a unit with counter 6 of 0x08F4 cannot be a target; the player lets go of one that turns so.
#[test]
fn an_invulnerable_target_refuses_what_is_cast_at_it() {
    let bar = Bar::new();
    let counter = |unit_id, index, value| {
        bar.units.apply(&AnyMessage::UnitIndexedValue(UnitIndexedValue { unit_id, index, value }));
    };
    let target = || bar.units.update(PLAYER, |u| u.target = FOE);
    bar.units.set_unit_positions([(FOE, [10.0, 0.0, 0.0])].into_iter());
    target();
    assert_eq!(bar.look("Heal"), LIT);
    bar.units.drain_requests();
    counter(FOE, 6, 1);
    assert_eq!(bar.units.player_target(), 0);
    assert!(matches!(&bar.units.drain_requests()[..], [ClientRequest::Target(t)] if t.target_unit_id == 0));
    // Targeted again it stays so, and the press is kept back.
    target();
    assert_eq!((bar.look("Heal"), bar.look("Strike")), (DARK, LIT), "one round its caster does not ask");
    assert_eq!(bar.press(1), 0);
    counter(FOE, 6, 2);
    assert_eq!(bar.units.player_target(), FOE, "it was invulnerable before");
    counter(FOE, 6, 0);
    assert_eq!(bar.look("Heal"), LIT);
    // What the player is immune to stops no spell of theirs, and an index past the 24 is left alone.
    counter(PLAYER, 6, 1);
    counter(FOE, 24, 1);
    assert_eq!((bar.look("Heal"), bar.look("Bolster"), bar.look("Strike")), (LIT, LIT, LIT));
}

#[test]
fn a_target_on_a_taxi_cannot_be_one() {
    let bar = Bar::new();
    let taxi = 3;
    bar.units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: taxi, ..Default::default() }));
    bar.units.update(PLAYER, |u| u.target = FOE);
    bar.units.set_unit_positions([(FOE, [10.0, 0.0, 0.0])].into_iter());
    bar.units.update(FOE, |u| u.riding = (taxi, 0, 0));
    bar.units.update(taxi, |u| u.kind = 7);
    assert_eq!(bar.look("Heal"), LIT, "a mount is no taxi");
    bar.units.update(taxi, |u| u.kind = 9);
    assert_eq!(bar.look("Heal"), DARK);
}

/// `FUN_1403b43f0`: the target's counters against a school of spells.
#[test]
fn a_target_immune_to_the_school_darkens_the_spell() {
    let bar = Bar::new();
    let counter = |index, value| {
        bar.units.apply(&AnyMessage::UnitIndexedValue(UnitIndexedValue { unit_id: FOE, index, value }));
    };
    bar.units.update(PLAYER, |u| u.target = FOE);
    bar.units.set_unit_positions([(FOE, [10.0, 0.0, 0.0])].into_iter());
    // Against spells of school 0 that help: this one harms.
    counter(10, 1);
    assert_eq!(bar.look("Heal"), LIT);
    counter(7, 1);
    assert_eq!(bar.look("Heal"), DARK);
    assert_eq!(bar.units.player_target(), FOE);
}

/// `FUN_1405da3f0`: an effect of type 90 on the player raises the most charges an ability has while it lasts.
#[test]
fn an_effect_gives_an_ability_more_charges() {
    let bar = Bar::new();
    let charges = |charges| {
        bar.units.apply(&AnyMessage::AbilityCharges(AbilityCharges { spell4_base_id: MINES.0, charges }));
        bar.state("Mines").count
    };
    let gives = |casting_id, unit_id, duration_ms| {
        let caster_unit_id = PLAYER;
        let start = SpellStart { casting_id, spell4_id: BASH.1, caster_unit_id, ..Default::default() };
        bar.units.apply(&AnyMessage::SpellStart(start));
        let effect = SpellEffectInfo {
            spell4_effect_id: MORE_MINES,
            effect_instance_id: casting_id,
            duration_ms,
            ..Default::default()
        };
        let targets = vec![SpellTargetInfo { unit_id, effects: vec![effect], ..Default::default() }];
        bar.units.apply(&AnyMessage::SpellGo(SpellGo { casting_id, targets, ..Default::default() }));
    };
    assert_eq!(charges(5), "2");
    gives(1, FOE, 0);
    assert_eq!(charges(5), "2", "another's is not the player's");
    gives(2, PLAYER, 0);
    assert_eq!(charges(9), "5");
    bar.units.apply(&AnyMessage::SpellFinish(SpellFinish { casting_id: 2, ..Default::default() }));
    assert_eq!(charges(9), "2");
    // One with a length ends by itself.
    gives(3, PLAYER, 4000);
    assert_eq!(charges(9), "5");
    bar.units.set_clock(5000);
    assert_eq!(charges(9), "2");
}

/// The potion's button is an item shortcut: how many the player holds, and the cooldown of the item's spell.
#[test]
fn the_potion_shows_how_many_are_left_and_its_cooldown() {
    let bar = Bar::new();
    let add = |item_guid, slot, stack_count| {
        let location = ItemLocation { location: 1, slot };
        let item = ItemRecord { item_guid, item_id: POTION, location, stack_count, ..Default::default() };
        bar.units.apply(&AnyMessage::ItemAdd(ItemAdd { item, ..Default::default() }));
    };
    let cooldown = |name: &str| {
        let mut out = None;
        bar.tree.borrow_mut().for_each_window_mut(|_, w| {
            if w.name == name {
                out = Some((w.shortcut_cooldown.gone, w.shortcut_cooldown.text.clone()));
            }
        });
        out.unwrap()
    };
    assert_eq!(bar.state("Potion").count, "", "none chosen");
    add(20, 0, 7);
    add(21, 3, 5);
    let choose = format!("require 'GameLib' assert(GameLib.SetShortcutPotion({POTION}))");
    bar.rt.exec("Test", "p.lua", choose.as_bytes()).unwrap();
    let s = bar.state("Potion");
    assert_eq!((s.count.as_str(), s.refused), ("12", false));
    assert_eq!(cooldown("Potion"), (0.0, String::new()));
    let m = ItemStackCount { item_guid: 20, stack_count: 6, ..Default::default() };
    bar.units.apply(&AnyMessage::ItemStackCount(m));
    bar.cooldown(1, DRINK, 40_000);
    bar.units.set_clock(11_000);
    assert_eq!(bar.state("Potion").count, "11");
    assert_eq!(cooldown("Potion"), (0.25, "30s".to_owned()));
    assert_eq!(cooldown("Strike"), (0.0, String::new()));
    bar.cooldown(1, STRIKE.1, 8000);
    bar.units.set_clock(13_000);
    bar.state("Strike");
    assert_eq!(cooldown("Strike"), (0.25, "6s".to_owned()));
}

/// Adds `count` of the potion at `location` and `slot`.
fn add_potion(bar: &Bar, item_guid: u64, location: u16, slot: u32, stack_count: u32) {
    let location = ItemLocation { location, slot };
    let item = ItemRecord { item_guid, item_id: POTION, location, stack_count, ..Default::default() };
    bar.units.apply(&AnyMessage::ItemAdd(ItemAdd { item, ..Default::default() }));
}

/// The places of the items used since the last look.
fn used(bar: &Bar) -> Vec<(u16, u32)> {
    bar.rt.dispatch_ui_events();
    let place = |r| match r {
        ClientRequest::ItemUse(m) => Some((m.item_location.location, m.item_location.slot)),
        _ => None,
    };
    bar.units.drain_requests().into_iter().filter_map(place).collect()
}

/// An item's shortcut in a bar, and the gadget's and the potion's keys, use the first stack: worn, then in the bags.
#[test]
fn an_items_shortcut_uses_its_first_stack() {
    use openstar_lua::action_bar::{GADGET_ACTION, POTION_ACTION};
    let bar = Bar::new();
    let tap = |action| {
        bar.units.item_key(action, true, Default::default(), 0);
        assert_eq!(used(&bar), [], "not before the key comes up");
        bar.units.item_key(action, false, Default::default(), 0);
        used(&bar)
    };
    assert_eq!(tap(POTION_ACTION), [], "none chosen");
    // Only one in the bags can be chosen.
    add_potion(&bar, 19, 1, 0, 1);
    let choose = format!("require 'GameLib' assert(GameLib.SetShortcutPotion({POTION}))");
    bar.rt.exec("Test", "p.lua", choose.as_bytes()).unwrap();
    bar.units.apply(&AnyMessage::ItemRemove(ItemRemove { item_guid: 19, ..Default::default() }));
    assert_eq!(tap(POTION_ACTION), [], "none held");
    let s = bar.state("Potion");
    assert_eq!((s.count.as_str(), s.refused, s.darkened, s.saturation), ("0", true, false, 0.0));
    add_potion(&bar, 20, 1, 4, 1);
    add_potion(&bar, 21, 1, 2, 1);
    assert_eq!(tap(POTION_ACTION), [(1, 2)]);
    assert_eq!(bar.state("Potion").refused_at, None);
    bar.cooldown(1, DRINK, 40_000);
    assert_eq!(tap(POTION_ACTION), [], "on cooldown");
    // The Store and the Options screen have a runtime of their own on the same units, and no buttons.
    let mut other = LuaRuntime::new().unwrap();
    let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "DefaultStratum"])));
    other.attach_ui(tree, Rc::new(RefCell::new(UiResources::empty())), Rc::new(Files));
    other.attach_units(Rc::clone(&bar.units));
    other.update(0.0);
    assert!(bar.state("Potion").refused_at.is_some(), "the button shakes");
    bar.cooldown(1, DRINK, 0);
    assert_eq!(tap(GADGET_ACTION), [], "none worn");
    assert!(bar.state("Gadget").darkened);
    add_potion(&bar, 22, 0, 11, 1);
    assert_eq!(tap(GADGET_ACTION), [(0, 11)]);
    assert!(!bar.state("Gadget").darkened);
}

#[test]
fn a_shortcut_bar_takes_items_and_macros_but_no_context_spells() {
    let bar = Bar::new();
    add_potion(&bar, 20, 1, 4, 3);
    let id = bar.units.create_macro();
    bar.units.set_macro_data(id, true, "", "Mine".into(), "MacroIcon".into(), "/mine dig");
    bar.units.apply(&AnyMessage::ActionBarShortcutDynamic(openstar_lua::openstar_wire::ActionBarShortcutDynamic {
        bar_index: 1,
        unit_id: PLAYER,
        object_ids: vec![POTION, id, DRINK],
        shortcut_types: vec![1, 2, 9],
    }));
    let icon = |name: &str| {
        bar.rt.update(0.0);
        let mut out = String::new();
        bar.tree.borrow_mut().for_each_window_mut(|_, w| if w.name == name { out = w.shortcut_icon.clone() });
        out
    };
    assert_eq!(["BarItem", "BarMacro", "BarContext"].map(icon), ["Icon", "MacroIcon", ""]);
    assert_eq!(bar.state("BarItem").count, "3");
    let tap = |action| {
        bar.units.shortcut_bar_key(action, true, Default::default(), 0);
        bar.units.shortcut_bar_key(action, false, Default::default(), 0);
        used(&bar)
    };
    assert_eq!(tap(190), [(1, 4)]);
    // A refusal shakes the button for a while, and no other.
    assert_eq!(bar.state("BarItem").refused_at, None);
    bar.cooldown(1, DRINK, 40_000);
    assert_eq!(tap(190), []);
    assert!(bar.state("BarItem").refused_at.is_some());
    assert_eq!(bar.state("BarMacro").refused_at, None);
    assert_eq!(tap(192), [], "a context spell's slot is empty");
    let script = "Mine = { On = function(self, c, a) Ran = c .. ' ' .. a end } \
                  Apollo.RegisterSlashCommand('mine', 'On', Mine)";
    bar.rt.exec("Test", "m.lua", script.as_bytes()).unwrap();
    assert_eq!(tap(191), []);
    bar.rt.exec("Test", "m.lua", b"assert(Ran == 'mine dig', tostring(Ran))").unwrap();
}

/// `FUN_1405a4b80`: while the pet an ability summoned lives, its button is the pet's ability, at the tier the Ability Book has.
#[test]
fn a_summons_button_is_its_pets_ability_while_the_pet_lives() {
    let bar = Bar::new();
    let icon = || {
        bar.rt.update(0.0);
        let mut out = String::new();
        bar.tree.borrow_mut().for_each_window_mut(|_, w| {
            if w.name == "Summon" {
                out = w.shortcut_icon.clone();
            }
        });
        out
    };
    let spawned = |pet_unit_id, pet_spell_or_object_id| {
        let m = PetSpawned { pet_unit_id, pet_spell_or_object_id, ..Default::default() };
        bar.units.apply(&AnyMessage::PetSpawned(m));
    };
    assert_eq!((icon().as_str(), bar.press(7)), ("Icon", 0), "the summon itself is refused");
    // Another spell's pet changes nothing, nor does this one's while the book lacks the pet's ability.
    spawned(90, STRIKE.1);
    spawned(91, SUMMON.1);
    assert_eq!(icon(), "Icon");
    let known = AbilityUpdate { spell4_base_id: BLITZ.0, tier: 2, spec_index: 0, known: true };
    bar.units.apply(&AnyMessage::AbilityUpdate(known));
    assert_eq!(icon(), "Blitz");
    bar.units.update(PLAYER, |u| u.target = FOE);
    bar.units.drain_requests();
    bar.units.action_bar_key(7, true, Default::default(), 0);
    // The request names the summon's place in the ability list, and the pet ability's target.
    let sent = bar.units.drain_requests();
    let [ClientRequest::AbilityButton(b)] = &sent[..] else { panic!("{sent:?}") };
    assert_eq!((b.ability_index, b.target_unit_id, b.pressed), (7, FOE, true));
    bar.units.apply(&AnyMessage::PetDespawned(PetDespawned { pet_unit_id: 91 }));
    assert_eq!(icon(), "Icon");
}
