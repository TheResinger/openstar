//! The `Event_Cancel*` globals: each ends its own interaction types and no others.

use std::rc::Rc;

use openstar_lua::ingame::install_ingame_globals;
use openstar_lua::interaction::CANCEL_GLOBALS;
use openstar_lua::openstar_rules::formula::Formulas;
use openstar_lua::openstar_wire::SetInteraction;
use openstar_lua::{ClientRequest, LuaRuntime, Units};

const CLOSE: ClientRequest = ClientRequest::SetInteraction(SetInteraction { unit_id: 0, interaction_type: 0x65 });

/// Each global with its types and their close events, read off the client's natives and `FUN_1403a71f0`.
const EXPECTED: &[(&str, &[(u32, &str)])] = &[
    ("Event_CancelVending", &[(0x31, "CloseVendorWindow")]),
    ("Event_CancelTaxiVendor", &[(0x30, "TaxiWindowClose"), (0x2E, "TaxiWindowClose")]),
    ("Event_CancelEngravingStation", &[(0x4F, "TradeskillEngravingStationClose")]),
    ("Event_CancelConverting", &[(0x28, "ResourceConversionClose"), (0x29, "ResourceConversionClose")]),
    ("Event_CancelExperimentation", &[(0x1D, "")]),
    ("Event_CancelTradeskillTraining", &[(0x2B, "CloseTradeskillTrainerWindow")]),
    ("Event_CancelCrafting", &[(0x2C, "CraftingStationClose")]),
    ("Event_CancelBanking", &[(0x42, "HideBank")]),
    ("Event_CancelRealmBanking", &[(0x43, "HideRealmBank")]),
    ("Event_CancelSettlerHub", &[(0x1E, "SettlerHubClose")]),
    ("Event_CancelTraining", &[(0x2A, "AbilitiesWindowClose:true")]),
    ("Event_CancelHousingMannequin", &[(0x50, "HousingMannequinClose")]),
    ("Event_CancelCommodities", &[(0x4B, "MarketplaceWindowClose")]),
    ("Event_CancelAuctionhouse", &[(0x4C, "AuctionWindowClose")]),
    ("Event_CancelCREDDExchange", &[(0x52, "CREDDExchangeWindowClose")]),
    ("Event_CancelDyeWindow", &[(0x45, "HideDye")]),
    ("Event_CancelGuildBank", &[(0x48, "GuildBankerClose")]),
    ("Event_CancelGuildRegistration", &[(0x46, "GuildRegistrarClose")]),
    ("Event_CancelWarpartyBank", &[(0x49, "WarPartyBankerClose")]),
    ("Event_CancelMail", &[(0x44, "MailBoxDeactivate")]),
    ("Event_CancelCityDirections", &[(0x51, "CityDirectionsClose")]),
    ("Event_CancelContractBoard", &[(0x55, "ContractBoardClose")]),
    ("Event_CancelBarber", &[(0x56, "BarberClose")]),
    ("Event_CancelMasterCraftsman", &[(0x57, "MasterCraftsmanClose")]),
    ("Event_CancelCommunityRegistration", &[(0x54, "CommunityRegistrarClose")]),
];

fn runtime() -> (LuaRuntime, Rc<Units>) {
    let units = Rc::new(Units::new(Formulas::default()));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    install_ingame_globals(rt.lua()).unwrap();
    let events: Vec<String> = EXPECTED
        .iter()
        .flat_map(|(_, kinds)| kinds.iter())
        .filter_map(|(_, e)| e.split(':').next().filter(|e| !e.is_empty()))
        .map(|e| format!("'{e}'"))
        .collect();
    let code = format!(
        "Log = {{}} Obj = {{}} for _, e in ipairs({{{}}}) do \
           Obj['On' .. e] = function(self, a) Log[#Log + 1] = a == nil and e or e .. ':' .. tostring(a) end \
           Apollo.RegisterEventHandler(e, 'On' .. e, Obj) end",
        events.join(", ")
    );
    // Registering an event twice keeps one handler, so the repeated names are harmless.
    rt.eval("t", &code).unwrap();
    (rt, units)
}

fn log(rt: &LuaRuntime) -> String {
    rt.fire_unit_events();
    let v = rt.eval("t", "local s = table.concat(Log, ' ') Log = {} return s").unwrap();
    v[0].to_string().unwrap()
}

fn call(rt: &LuaRuntime, name: &str) {
    assert!(rt.eval("t", &format!("return {name}()")).unwrap().is_empty(), "{name}");
}

#[test]
fn each_cancel_ends_its_own_interaction() {
    let (rt, units) = runtime();
    for &(name, kinds) in EXPECTED {
        for &(kind, event) in kinds {
            units.set_interaction(40, kind);
            call(&rt, name);
            assert_eq!(units.drain_requests(), vec![CLOSE], "{name} {kind:#x}");
            assert_eq!(log(&rt), event, "{name} {kind:#x}");
            assert_eq!(units.world_state().interaction, (0, 0x65));
            // Ended: a second close sends nothing.
            call(&rt, name);
            assert!(units.drain_requests().is_empty(), "{name}");
        }
    }
}

#[test]
fn a_cancel_leaves_other_interactions_alone() {
    let (rt, units) = runtime();
    let listed: Vec<&str> = CANCEL_GLOBALS.iter().map(|g| g.0).collect();
    assert_eq!(listed, EXPECTED.iter().map(|g| g.0).collect::<Vec<_>>());
    for &(name, kinds) in EXPECTED {
        for other in (0..=0x65).filter(|k| !kinds.iter().any(|(own, _)| own == k)) {
            units.set_interaction(40, other);
            call(&rt, name);
            assert_eq!(units.world_state().interaction, (40, other), "{name}");
        }
    }
    assert!(units.drain_requests().is_empty());
    assert_eq!(log(&rt), "");
}

#[test]
fn a_cancel_with_no_unit_sends_without_an_event() {
    let (rt, units) = runtime();
    units.set_interaction(0, 0x44);
    call(&rt, "Event_CancelMail");
    assert_eq!(units.drain_requests(), vec![CLOSE]);
    assert_eq!(log(&rt), "");
}
