//! `CollectiblesLib.GetMountList` over the mount data and the Ability Book (`collectibles.rs`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{AbilityBook, AbilityBookEntry, AnyMessage};
use openstar_lua::{CollectiblesLib, LuaRuntime, MountData, MountEffect, PetCustomizationLib, Units};

const HORSE: u32 = 100; // known, customizable
const BOARD: u32 = 200; // unknown hoverboard, rental
const SECRET: u32 = 300; // unknown, tag 11: hidden

fn mount(base_id: u32, tags: [u32; 5]) -> SpellCast {
    SpellCast { base_id, tier: 1, tags, ..Default::default() }
}

#[test]
fn mount_list() {
    let mut spells = SpellCasts::from_spells([
        (1001, mount(HORSE, [5, 6, 0, 0, 0])),
        (2001, mount(BOARD, [5, 6, 9, 0, 0])),
        (3001, mount(SECRET, [5, 6, 11, 0, 0])),
    ]);
    for (base, id) in [(HORSE, 1001), (BOARD, 2001), (SECRET, 3001)] {
        spells.add_tier(base, 1, id);
    }
    let mounts = MountData {
        bases: vec![BOARD, SECRET, HORSE],
        effects: HashMap::from([
            (1001, MountEffect { data0: 11, data3: 0, data4: 0 }),
            (2001, MountEffect { data0: 22, data3: 23, data4: 77 }),
        ]),
        vehicles: HashMap::from([(11, (1, 0)), (22, (4, 0x4000))]),
    };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells).with_mounts(mounts));
    units.set_player(Some(1));
    units.apply(&AnyMessage::AbilityBook(AbilityBook {
        entries: vec![AbilityBookEntry { spell4_base_id: HORSE, tier: 1, spec_index: 0 }],
    }));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(CollectiblesLib).unwrap();
    rt.register(PetCustomizationLib).unwrap();
    rt.eval("t", "L = require('CollectiblesLib').GetMountList()").unwrap();
    let ask = |e: &str| format!("{:?}", rt.eval("t", &format!("return {e}")).unwrap());
    // The secret mount is unknown and tagged 11: left out, with no gap.
    assert_eq!(ask("#L, L[1].nId, L[2].nId"), "MultiValue([Integer(2), Integer(200), Integer(100)])");
    assert_eq!(
        ask("L[1].nSpellId, L[1].bIsKnown, L[1].nPreviewCreatureId, L[1].nPreviewHoverboardItemDisplay, L[1].bIsHoverboard, L[1].bIsRentalMount, L[1].bCanCustomize"),
        "MultiValue([Integer(2001), Boolean(false), Integer(23), Integer(77), Boolean(true), Boolean(true), Boolean(false)])"
    );
    assert_eq!(
        ask("L[2].bIsKnown, L[2].nPreviewCreatureId, L[2].bIsHoverboard, L[2].bCanCustomize, L[2].bCanUseOnSecondaryBars, type(L[2].splObject), type(L[2].custPetCustomization)"),
        "MultiValue([Boolean(true), Integer(11), Boolean(false), Boolean(true), Boolean(true), String(\"userdata\"), String(\"userdata\")])"
    );
    // CanCustomize: type 0 always, 1 and 2 by the mount's vehicle, others false, type 3 and no type nothing.
    assert_eq!(
        ask("(function() local P = require 'PetCustomizationLib' \
             return P.CanCustomize(P.PetType.GroundMount, 1001), P.CanCustomize(2, 2001), P.CanCustomize(0), \
             P.CanCustomize(1, 9999), P.CanCustomize(4, 1001), select('#', P.CanCustomize(3, 1001)), \
             select('#', P.CanCustomize()) end)()"),
        "MultiValue([Boolean(true), Boolean(false), Boolean(true), Boolean(false), Boolean(false), Integer(0), Integer(0)])"
    );
}
