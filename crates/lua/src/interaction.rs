//! The player's interaction window (world `+0x6640` its unit, `+0x6644` its type) and the `Event_Cancel*` globals
//! that end it (`spec/rules/interaction-windows.md`).
//!
//! All 25 globals (`0x14042ef80`..`0x14042f440`) have the same body: when the interaction's type is the native's,
//! `FUN_1403a71f0(world, 0, 0x65, 1)`, which fires that window's close event (when a unit is held) and sends 0x07EA
//! SetInteraction `{0, 0x65}`. They read no argument and push nothing. Two of them accept several types, tried in
//! order.
//!
//! **PROVISIONAL:** nothing opens an interaction yet, so in play every one of them finds type `0x65` and does nothing.

use mlua::{Function, Lua, MultiValue};
use openstar_wire::SetInteraction;

use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// The interaction type for none (`0x140c48150` entry 101).
pub const END_INTERACTION: u8 = 0x65;

/// Each `Event_Cancel*` global with the interaction types it ends, in the order the client compares them.
pub const CANCEL_GLOBALS: &[(&str, &[u32])] = &[
    ("Event_CancelVending", &[0x31]),
    ("Event_CancelTaxiVendor", &[0x30, 0x2E]),
    ("Event_CancelEngravingStation", &[0x4F]),
    ("Event_CancelConverting", &[0x28, 0x29]),
    ("Event_CancelExperimentation", &[0x1D]),
    ("Event_CancelTradeskillTraining", &[0x2B]),
    ("Event_CancelCrafting", &[0x2C]),
    ("Event_CancelBanking", &[0x42]),
    ("Event_CancelRealmBanking", &[0x43]),
    ("Event_CancelSettlerHub", &[0x1E]),
    ("Event_CancelTraining", &[0x2A]),
    ("Event_CancelHousingMannequin", &[0x50]),
    ("Event_CancelCommodities", &[0x4B]),
    ("Event_CancelAuctionhouse", &[0x4C]),
    ("Event_CancelCREDDExchange", &[0x52]),
    ("Event_CancelDyeWindow", &[0x45]),
    ("Event_CancelGuildBank", &[0x48]),
    ("Event_CancelGuildRegistration", &[0x46]),
    ("Event_CancelWarpartyBank", &[0x49]),
    ("Event_CancelMail", &[0x44]),
    ("Event_CancelCityDirections", &[0x51]),
    ("Event_CancelContractBoard", &[0x55]),
    ("Event_CancelBarber", &[0x56]),
    ("Event_CancelMasterCraftsman", &[0x57]),
    ("Event_CancelCommunityRegistration", &[0x54]),
];

/// The `Event_Cancel*` global `name`, `None` for any other name.
pub(crate) fn cancel_global(lua: &Lua, name: &str) -> mlua::Result<Option<Function>> {
    let Some(&(_, kinds)) = CANCEL_GLOBALS.iter().find(|(n, _)| *n == name) else { return Ok(None) };
    let f = lua.create_function(move |lua, _: MultiValue| {
        if let Some(u) = units(lua) {
            u.cancel_interaction(kinds);
        }
        Ok(())
    })?;
    Ok(Some(f))
}

/// The event `FUN_1403a71f0` fires when it replaces an interaction of type `kind` that had a unit, with the one
/// argument two of them carry; `None` for a type without one.
fn close_event(kind: u32) -> Option<(&'static str, Option<bool>)> {
    let event = match kind {
        0x08 => "HousingGuildNeighborhoodBrokerClose",
        0x0B..=0x13 | 0x25 | 0x33 | 0x3D..=0x3F => "Dialog_Close",
        0x1E => "SettlerHubClose",
        0x24 => return Some(("HideInstanceGameModeDialog", Some(true))),
        0x28 | 0x29 => "ResourceConversionClose",
        0x2A => return Some(("AbilitiesWindowClose", Some(true))),
        0x2B => "CloseTradeskillTrainerWindow",
        0x2C => "CraftingStationClose",
        0x2D => "ShuttlePromptClose",
        0x2E..=0x30 => "TaxiWindowClose",
        0x31 => "CloseVendorWindow",
        0x41 => "MannequinWindowClose",
        0x42 => "HideBank",
        0x43 => "HideRealmBank",
        0x44 => "MailBoxDeactivate",
        0x45 => "HideDye",
        0x46 => "GuildRegistrarClose",
        0x47 => "WarPartyRegistrarClose",
        0x48 => "GuildBankerClose",
        0x49 => "WarPartyBankerClose",
        0x4B => "MarketplaceWindowClose",
        0x4C => "AuctionWindowClose",
        0x4F => "TradeskillEngravingStationClose",
        0x50 => "HousingMannequinClose",
        0x51 => "CityDirectionsClose",
        // Only while the client's `DAT_140c635f0 + 0x1708` is 0. PROVISIONAL: what sets it is not traced; 0 here.
        0x52 => "CREDDExchangeWindowClose",
        0x54 => "CommunityRegistrarClose",
        0x55 => "ContractBoardClose",
        0x56 => "BarberClose",
        0x57 => "MasterCraftsmanClose",
        _ => return None,
    };
    Some((event, None))
}

impl Units {
    /// An `Event_Cancel*` native: ends the interaction when its type is one of `kinds`.
    pub fn cancel_interaction(&self, kinds: &[u32]) {
        for &kind in kinds {
            if self.world.borrow().interaction.1 == kind {
                self.end_interaction();
            }
        }
    }

    /// `FUN_1403a71f0(world, 0, 0x65, 1)`: ends the player's interaction, firing the window's close event when a
    /// unit was held, and sends 0x07EA `{0, 0x65}` (also with nothing to end).
    pub(crate) fn end_interaction(&self) {
        let (unit, kind) = std::mem::replace(&mut self.world.borrow_mut().interaction, (0, u32::from(END_INTERACTION)));
        if let Some((event, arg)) = close_event(kind).filter(|_| unit != 0) {
            self.fire(event, arg.map(EventArg::Bool).into_iter().collect());
        }
        self.push_request(ClientRequest::SetInteraction(SetInteraction { unit_id: 0, interaction_type: END_INTERACTION }));
    }

    /// Opens interaction `kind` with `unit` without its open event (for tests until the interaction messages are
    /// handled).
    pub fn set_interaction(&self, unit: u32, kind: u32) {
        self.world.borrow_mut().interaction = (unit, kind);
    }
}
