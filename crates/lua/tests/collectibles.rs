//! `CollectiblesLib.GetMountList` / `GetVanityPetList` over the mount data and the Ability Book, and
//! `PetCustomizationLib` with the `Game.PetCustomization` and `Game.PetFlair` objects (`collectibles.rs`).

use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_rules::{Formulas, SpellCast, SpellCasts};
use openstar_lua::openstar_wire::{
    AbilityBook, AbilityBookEntry, AnyMessage, PetCustomizationRecord, PetCustomizationSnapshot,
    PetCustomizationUpdate, PetFlairCleared, PetFlairUnlocked, PetSetFlairInSlot,
};
use openstar_lua::{
    ClientRequest, CollectiblesLib, LuaRuntime, MountData, MountEffect, PetCustomizationLib, PetFlairRow, PetFlairs,
    Units,
};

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
        ..Default::default()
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

const DOG: u32 = 400; // known
const CAT: u32 = 500; // unknown
const STORE: u32 = 600; // unknown, tag 11: hidden

#[test]
fn vanity_pet_list() {
    let mut spells = SpellCasts::from_spells([
        (4001, mount(DOG, [10, 0, 0, 0, 0])),
        (5001, mount(CAT, [10, 0, 0, 0, 0])),
        (6001, mount(STORE, [10, 11, 0, 0, 0])),
    ]);
    for (base, id) in [(DOG, 4001), (CAT, 5001), (STORE, 6001)] {
        spells.add_tier(base, 1, id);
    }
    let pets = MountData {
        vanity_pets: vec![CAT, STORE, DOG, 999],
        pet_creatures: HashMap::from([(4001, 4242)]),
        ..Default::default()
    };
    let units = Rc::new(Units::new(Formulas::from_rows([])).with_spells(spells).with_mounts(pets));
    units.set_player(Some(1));
    units.apply(&AnyMessage::AbilityBook(AbilityBook {
        entries: vec![AbilityBookEntry { spell4_base_id: DOG, tier: 1, spec_index: 0 }],
    }));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(CollectiblesLib).unwrap();
    rt.eval("t", "C = require('CollectiblesLib') L = C.GetVanityPetList()").unwrap();
    let ask = |e: &str| format!("{:?}", rt.eval("t", &format!("return {e}")).unwrap());
    // The store pet is unknown and tagged 11, and base 999 has no spell: both left out.
    assert_eq!(ask("#L, L[1].nId, L[2].nId"), "MultiValue([Integer(2), Integer(500), Integer(400)])");
    assert_eq!(
        ask("L[1].nSpellId, L[1].bIsKnown, L[1].nPreviewCreatureId, L[2].bIsKnown, L[2].nPreviewCreatureId, \
             L[2].bCanUseOnSecondaryBars, type(L[2].splObject), L[2].nPreviewHoverboardItemDisplay"),
        "MultiValue([Integer(5001), Boolean(false), Integer(0), Boolean(true), Integer(4242), Boolean(true), \
         String(\"userdata\"), Nil])"
    );
    assert_eq!(ask("C.HasPurchasedAllStorePets()"), "MultiValue([Boolean(false)])");
    units.apply(&AnyMessage::AbilityBook(AbilityBook {
        entries: vec![
            AbilityBookEntry { spell4_base_id: DOG, tier: 1, spec_index: 0 },
            AbilityBookEntry { spell4_base_id: STORE, tier: 1, spec_index: 0 },
        ],
    }));
    assert_eq!(ask("C.HasPurchasedAllStorePets(), #C.GetVanityPetList()"), "MultiValue([Boolean(true), Integer(3)])");
}

fn flair(bit: u32, kind: u32, display: [u32; 2], prerequisite: u32) -> PetFlairRow {
    PetFlairRow {
        unlock_bits: [bit, 0],
        kind,
        spell4_id: 0,
        tooltip: format!("tip{bit}"),
        item_displays: display,
        prerequisite,
    }
}

fn bitmap(bits: &[u32]) -> [u8; 64] {
    let mut b = [0u8; 64];
    for &i in bits {
        b[(i / 8) as usize] |= 1 << (7 - i % 8);
    }
    b
}

fn record(pet_type: u8, pet_id: u32, flair: [u32; 4]) -> PetCustomizationRecord {
    PetCustomizationRecord { pet_type, pet_id, custom_name: "".into(), flair_slot_ids: flair }
}

#[test]
fn pet_flair_unlocks_and_slots() {
    // A customizable ground mount (spell 1001) and a mount whose vehicle cannot be customized (2001).
    let mut spells = SpellCasts::from_spells([(1001, mount(HORSE, [5, 0, 0, 0, 0])), (2001, mount(BOARD, [5, 0, 0, 0, 0]))]);
    spells.add_tier(HORSE, 1, 1001);
    spells.add_tier(BOARD, 1, 2001);
    let mounts = MountData {
        bases: vec![HORSE, BOARD],
        effects: HashMap::from([
            (1001, MountEffect { data0: 11, ..Default::default() }),
            (2001, MountEffect { data0: 22, ..Default::default() }),
        ]),
        vehicles: HashMap::from([(11, (1, 0)), (22, (1, 0x4000))]),
        ..Default::default()
    };
    let flairs = PetFlairs::new(HashMap::from([
        (1, flair(127, 2, [6992, 0], 0)), // front, slot 0
        (2, flair(126, 3, [6993, 0], 0)), // back, slot 1
        (3, flair(10, 7, [70, 71], 0)),   // sides, slots 2 and 3
        (4, flair(11, 5, [80, 0], 99)),   // an unknown prerequisite: never usable
        (5, flair(12, 6, [90, 0], 0)),    // not unlocked
    ]));
    let units = Rc::new(
        Units::new(Formulas::from_rows([])).with_spells(spells).with_mounts(mounts).with_pet_flairs(flairs),
    );
    units.set_player(Some(1));
    units.apply(&AnyMessage::PetCustomizationSnapshot(PetCustomizationSnapshot {
        unlocked_flair_bitmap: bitmap(&[127, 126, 10, 11, 300]),
        customizations: vec![record(1, 1001, [1, 0, 3, 0])],
    }));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(PetCustomizationLib).unwrap();
    rt.eval(
        "t",
        "P = require('PetCustomizationLib') Log = {} H = {} \
         function H:OnUnlocked(f) Log[#Log + 1] = 'unlocked:' .. f:GetId() .. ':' .. f:GetFlairType() end \
         function H:OnCleared(...) Log[#Log + 1] = 'cleared:' .. select('#', ...) end \
         Apollo.RegisterEventHandler('PetFlairUnlocked', 'OnUnlocked', H) \
         Apollo.RegisterEventHandler('PetFlairCleared', 'OnCleared', H) \
         C = P.GetCustomization(1, '1001')",
    )
    .unwrap();
    let ask = |e: &str| format!("{:?}", rt.eval("t", &format!("return {e}")).unwrap());
    assert_eq!(
        ask("C:GetPetType(), C:GetObjectId(), C:GetNumSlots(), C == P.GetCustomization(1, 1001), C == P.GetCustomization(2, 1001)"),
        "MultiValue([Integer(1), Integer(1001), Integer(4), Boolean(true), Boolean(false)])"
    );
    assert_eq!(ask("select('#', P.GetCustomization(3, 1)), select('#', P.GetCustomization())"), "MultiValue([Integer(0), Integer(0)])");
    // The unlocked lists by type, in bit order; nothing for a type with none or out of range.
    assert_eq!(
        ask("#P.GetUnlockedPetFlairByType(2), P.GetUnlockedPetFlairByType(7)[1]:GetId(), \
             select('#', P.GetUnlockedPetFlairByType(6)), select('#', P.GetUnlockedPetFlairByType(8)), \
             select('#', P.GetUnlockedPetFlairByType())"),
        "MultiValue([Integer(1), Integer(3), Integer(0), Integer(0), Integer(0)])"
    );
    rt.eval("t", "F1 = C:GetSlotFlair(0) F3 = C:GetSlotFlair(2) F2 = P.GetUnlockedPetFlairByType(3)[1] F4 = P.GetUnlockedPetFlairByType(5)[1]").unwrap();
    assert_eq!(
        ask("F1:GetId(), F1:GetTooltip(), F1:GetItemDisplay(), F1:GetItemDisplay(1), F3:GetItemDisplay(2), F3:GetItemDisplay(3), \
             F1:GetUnlockCount(), F1:GetName(), C:GetSlotFlair(1), select('#', C:GetSlotFlair(4)), F1 == C:GetSlotFlair(0)"),
        "MultiValue([Integer(1), String(\"tip127\"), Integer(6992), Integer(0), Integer(70), Integer(71), Integer(1), \
         String(\"\"), Nil, Integer(0), Boolean(true)])"
    );
    assert_eq!(ask("C:GetPreviewAttachSlot(0), C:GetPreviewAttachSlot(3), C:GetPreviewAttachSlot(4), C:GetPreviewAttachSlot()"),
        "MultiValue([Integer(66), Integer(69), Integer(0), Integer(0)])");
    // The slot rules: front in 0, back in 1, a side flair in 2 or 3 only once while unlocked once.
    assert_eq!(
        ask("C:CanSetFlairInSlot(F1, 0), C:CanSetFlairInSlot(F1, 1), C:CanSetFlairInSlot(F2, 1), C:CanSetFlairInSlot(F3, 3), \
             C:CanSetFlairInSlot(F3, 2), C:CanSetFlairInSlot(F4, 0), C:CanSetFlairInSlot(F1), \
             P.GetCustomization(1, 2001):CanSetFlairInSlot(F1, 0), P.GetCustomization(0, 1):CanSetFlairInSlot(F1, 0)"),
        "MultiValue([Boolean(true), Boolean(false), Boolean(true), Boolean(false), Boolean(true), Boolean(false), \
         Boolean(false), Boolean(false), Boolean(false)])"
    );
    // A second unlock of the side flair lets it go in both side slots.
    units.apply(&AnyMessage::PetFlairUnlocked(PetFlairUnlocked { flair_id: 3 }));
    units.apply(&AnyMessage::PetFlairUnlocked(PetFlairUnlocked { flair_id: 77 }));
    rt.fire_unit_events();
    assert_eq!(ask("F3:GetUnlockCount(), C:CanSetFlairInSlot(F3, 3), Log[1], #Log"),
        "MultiValue([Integer(2), Boolean(true), String(\"unlocked:3:7\"), Integer(1)])");
    assert_eq!(ask("C:SetFlairInSlot(F3, 3), C:SetFlairInSlot(F1, 1), C:ClearFlairInSlot(0)"),
        "MultiValue([Boolean(true), Boolean(false), Boolean(true)])");
    assert_eq!(
        units.drain_requests(),
        vec![
            ClientRequest::PetSetFlairInSlot(PetSetFlairInSlot { pet_type: 1, pet_id: 1001, flair_slot_index: 3, flair_id: 3 }),
            ClientRequest::PetSetFlairInSlot(PetSetFlairInSlot { pet_type: 1, pet_id: 1001, flair_slot_index: 0, flair_id: 0 }),
        ]
    );
    // An update changes the record; a cleared set leaves nothing unlocked.
    units.apply(&AnyMessage::PetCustomizationUpdate(PetCustomizationUpdate { customization: record(1, 1001, [0, 2, 3, 3]) }));
    assert_eq!(ask("C:GetSlotFlair(0), C:GetSlotFlair(1):GetId()"), "MultiValue([Nil, Integer(2)])");
    units.apply(&AnyMessage::PetFlairCleared(PetFlairCleared {}));
    rt.fire_unit_events();
    assert_eq!(
        ask("Log[2], select('#', P.GetUnlockedPetFlairByType(2)), F1:GetUnlockCount(), C:CanSetFlairInSlot(F1, 0), \
             C:CanSetFlairInSlot(F1 and nil, 0)"),
        "MultiValue([String(\"cleared:0\"), Integer(0), Integer(0), Boolean(false), Boolean(false)])"
    );
}
