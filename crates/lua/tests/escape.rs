//! Escape's steps in the client's order (`FUN_1404d8a90`, `openstar_lua::escape`).

use openstar_lua::escape::{escape, Escape};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, RegisterWorldUnit, SpellStart};
use openstar_lua::{ClientRequest, Units};
use openstar_ui::form::FormDoc;
use openstar_ui::tree::Parent;
use openstar_ui::{UiResources, WindowTree};

const PLAYER: u32 = 1;
const MOB: u32 = 2;

const FORM: &str = r#"<Forms>
  <Form Class="Window" Name="Bag" Escapable="1" LAnchorOffset="0" TAnchorOffset="0" RAnchorOffset="100" BAnchorOffset="100"/>
</Forms>"#;

#[test]
fn escape_closes_windows_then_cancels_the_cast_then_clears_the_target_then_opens_options() {
    let units = Units::new(Formulas::from_rows([]));
    for id in [PLAYER, MOB] {
        units.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: id, ..Default::default() }));
    }
    units.set_player(Some(PLAYER));
    units.set_player_target(MOB);
    units.apply(&AnyMessage::SpellStart(SpellStart {
        casting_id: 77,
        spell4_id: 5,
        root_spell4_id: 5,
        caster_unit_id: PLAYER,
        target_unit_id: MOB,
        ..Default::default()
    }));
    units.update(PLAYER, |u| u.casting_id = 77);
    units.drain_requests();

    let res = UiResources::empty();
    let mut tree = WindowTree::default();
    tree.set_screen_size(800.0, 600.0);
    let bag = tree.create_form(&FormDoc::parse(FORM).unwrap().form("Bag").unwrap(), Parent::Default, Some(1), &res);
    assert!(tree.get(bag).unwrap().shown);

    assert_eq!(escape(&units, &mut tree, true), Escape::ClosedWindows);
    assert!(!tree.get(bag).unwrap().shown);
    assert!(units.drain_requests().is_empty(), "no trade open, nothing sent");

    assert_eq!(escape(&units, &mut tree, true), Escape::CancelledCast);
    match units.drain_requests().as_slice() {
        [ClientRequest::CancelCast(c)] => assert_eq!((c.casting_id, c.reason, c.unknown_8), (77, 6, true)),
        other => panic!("{other:?}"),
    }

    assert_eq!(escape(&units, &mut tree, true), Escape::ClearedTarget);
    assert_eq!(units.get(PLAYER).unwrap().target, 0);
    assert!(matches!(units.drain_requests().as_slice(), [ClientRequest::Target(t)] if t.target_unit_id == 0));

    assert_eq!(escape(&units, &mut tree, false), Escape::Nothing);
    assert_eq!(escape(&units, &mut tree, true), Escape::OpenOptions);
}
