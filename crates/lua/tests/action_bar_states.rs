//! The states of an ActionBarButton (FUN_1405c8ec0, FUN_1405c8130, FUN_1405c8600, FUN_1406c7e60): refused by what, with
//! which look, the prompt, the charges and the flashes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::cast_rules::{CastRules, Runner, RunnerArt};
use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_ui::tree::ShortcutState;
use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
use openstar_lua::openstar_wire::{
    AbilityCharges, ActionSet, ActionSetEntry, AnyMessage, CharacterInitialize, CharacterInitializeItem, ItemLocation,
    ItemRecord, RegisterWorldUnit, SpellCooldown, SpellFinishWithReason, SpellStart,
};
use openstar_lua::prerequisite::{PrerequisiteEntry, PrerequisiteRow};
use openstar_lua::{CcEntry, GameInfo, GameLib, LuaRuntime, Units};

const PLAYER: u32 = 1;
const FOE: u32 = 2;
/// The slots' spells: base id and `Spell4` id.
const STRIKE: (u32, u32) = (500, 5001);
const HEAL: (u32, u32) = (510, 5101);
const MINES: (u32, u32) = (520, 5201);
const GHOSTLY: (u32, u32) = (530, 5301);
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
            // On a target within 35 m, as an Esper's Bolster.
            (HEAL.1, SpellCast { target_type: 1, max_range: 35.0, ..spell(HEAL) }),
            // For the dead alone (`Spell4Conditions` 13).
            (GHOSTLY.1, SpellCast { caster_conditions_id: 13, ..spell(GHOSTLY) }),
            (MINES.1, SpellCast { charges: [2, 10_000, 1], ..spell(MINES) }),
        ]);
        for (base, id) in [STRIKE, HEAL, MINES, GHOSTLY] {
            spells.add_tier(base, 1, id);
            spells.set_icon(base, "Icon");
        }
        spells.add_conditions(43, 0x4E1, 0);
        spells.add_conditions(13, 0xE1, 1);
        spells.cast_rules.set(
            STRIKE.1,
            CastRules {
                caster_cc: (0b1011, 0),
                runners: [Runner { id: STEALTH_PROMPT, target_type: 0, prerequisite: IN_STEALTH }, Runner::default()],
                ..Default::default()
            },
        );
        spells.cast_rules.set(HEAL.1, CastRules { vertical_range: -1.0, mechanic_flags: 11, ..Default::default() });
        let art = RunnerArt { sprite: "sprAS_Prompt_Stealth".into(), tint: [1.0; 4], rate: 1.0 };
        spells.cast_rules.set_runner_art(STEALTH_PROMPT, art);
        let mut stealth = PrerequisiteRow::default();
        stealth.entries[0] = PrerequisiteEntry { kind: 116, comparison: 1, ..Default::default() };
        let units = Rc::new(
            Units::new(Formulas::from_rows([]))
                .with_spells(spells)
                .with_prerequisites(HashMap::from([(IN_STEALTH, stealth)])),
        );
        for unit_id in [PLAYER, FOE] {
            units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id, ..Default::default() }));
            // Registered without health, a unit is dead.
            units.update(unit_id, |u| u.dead = false);
        }
        units.set_player(Some(PLAYER));
        let slots = [(0, STRIKE), (1, HEAL), (2, MINES), (3, GHOSTLY)];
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
        rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
        rt.exec("Test", "t.lua", br#"W = Apollo.LoadForm(XmlDoc.CreateFromFile("UI/T.xml"), "Main", nil, {})"#).unwrap();
        units.set_clock(1000);
        Bar { rt, tree, units }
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
