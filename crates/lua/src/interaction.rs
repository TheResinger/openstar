//! Interacting with units (`spec/rules/interaction.md`): the unit the Interact key acts on (`world + 0x6720`), what
//! acting on a unit sends, and the player's open interaction (world `+0x6640` its unit, `+0x6644` its type, an
//! [`crate::activation`] row) with the events that open and close its window.
//!
//! **The interact target** (`FUN_140396a00`, `FUN_1403971c0`; [`Units::update_interaction`], run by
//! [`Units::set_clock`] every frame): the unit under the mouse in its row's reach, else the nearest one in the cones
//! ahead, else the target, among the units whose row has a handler. A change fires `InteractiveUnitChanged(unit,
//! strPrompt)`.
//!
//! **Acting** (`FUN_14039d2c0`; [`Units::act_on`]) runs the row's handler in its reach: 0x07EA SetInteraction for
//! the services and the talk rows, 0x0097 ActivateTarget or 0x00B3 ActivateUnitNoSpell for the spell rows, 0x014F
//! LootRequest, 0x0098, 0x00E4, 0x01B0, 0x014E and 0x0943 for the others. Out of reach the character walks there
//! ([`crate::auto_walk`]).
//!
//! **The interaction** (`FUN_1403a71f0`; [`Units::open_interaction`], [`Units::end_interaction`]): opening one closes
//! the one before with its event, sends 0x07EA and fires the event that opens the window; TalkTo and Vendor wait for
//! 0x0357 and 0x090B. It ends with 0x0237 InteractionClose, the `Event_Cancel*` globals, and when the player or the
//! unit dies or they part (`FUN_1403add00`).
//!
//! All 25 `Event_Cancel*` globals (`0x14042ef80`..`0x14042f440`, `spec/rules/interaction-windows.md`) have the same
//! body: when the interaction's type is the native's, `FUN_1403a71f0(world, 0, 0x65, 1)`, which fires that window's
//! close event (when a unit is held) and sends 0x07EA `{0, 0x65}`. They read no argument and push nothing. Two of
//! them accept several types, tried in order.
//!
//! **PROVISIONAL / not modelled:**
//! - The nearby candidates (`world + 0x6738`) are every unit the host has a position for; the model's `vtable + 0x108`
//!   test is not made.
//! - `FUN_1403ebe80` fails for an activation spell without a `Spell4` row; here the row's own reach stands in for it. The
//!   row `Resurrect` is measured by its own reach, not by the player class's resurrection spell's.
//! - `FUN_1403dd1c0` and `FUN_14047a140`, and the prompts the Interact key answers with no unit (`world + 0x7f20`).
//! - The local cast checks of the spells sent (`FUN_1403988d0`) are not made; the server answers.
//! - The chest (1) without a key item, which opens the store at the item's offer (`FUN_1403fa580`), and the housing
//!   door (6), which sends 0x052F with the decor's ids, do nothing.
//! - The crafting station (`FUN_1403a0d80`, not read) opens as the services do, with `InvokeCraftingWindow`.
//! - Game command 3 ActivateTarget (`0x14077e2c0`) acts on the target; its shortcut for a dead friendly player, which
//!   casts the resurrection whatever the row is, is not made. Command 1 DefaultAttack sends 0x00E3 for a living target
//!   that is not friendly, without the class's basic attack spells (`FUN_140397740`), their range and the walk
//!   toward the target; "held" is always false.
//! - The Fortunes screen (88) does not exist here.

use mlua::{Function, Lua, MultiValue};
use openstar_wire::{
    ActivateTarget, ActivateUnit, ActivateUnitNoSpell, CorpseLootInteractRequest, GalacticArchiveUnlockRequest,
    HeldKeyReport, ItemUseRequest, LootRequest, SetInteraction, TargetPlayerResurrectCast, VehicleBoardRequest,
};

use crate::activation::{rows, ActivationRow, Handler, KIND_PINATA_LOOT, NONE};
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

/// The event that opens the window of interaction type `kind` with `unit` (`FUN_1403a71f0`), `None` for a type that
/// waits for the server or has no window.
fn open_event(kind: u32, unit: u32) -> Option<(&'static str, Vec<EventArg>)> {
    let u = || vec![EventArg::Unit(unit)];
    Some(match kind {
        rows::CONVERT_ITEM | rows::CONVERT_REP => ("ResourceConversionOpen", u()),
        rows::TRAINER => ("ToggleAbilitiesWindow", Vec::new()),
        rows::TRADESKILL_TRAINER => ("InvokeTradeskillTrainerWindow", u()),
        rows::CRAFTING_STATION => ("InvokeCraftingWindow", Vec::new()),
        rows::SHUTTLE => ("InvokeShuttlePrompt", u()),
        rows::FLIGHT_PATH_SETTLER..=rows::FLIGHT_PATH => {
            ("InvokeTaxiWindow", vec![EventArg::Unit(unit), EventArg::Bool(kind == rows::FLIGHT_PATH_SETTLER)])
        }
        rows::MANNEQUIN => ("MannequinWindowOpen", Vec::new()),
        0x42 => ("ShowBank", Vec::new()),
        0x43 => ("ShowRealmBank", Vec::new()),
        rows::MAIL => ("MailBoxActivate", Vec::new()),
        0x45 => ("ShowDye", Vec::new()),
        rows::GUILD_REGISTRAR => ("GuildRegistrarOpen", Vec::new()),
        rows::WAR_PARTY_REGISTRAR => ("WarPartyRegistrarOpen", Vec::new()),
        0x48 => ("GuildBankerOpen", Vec::new()),
        0x49 => ("WarPartyBankerOpen", Vec::new()),
        0x4B => ("ToggleMarketplaceWindow", Vec::new()),
        0x4C => ("ToggleAuctionWindow", Vec::new()),
        0x4F => ("TradeskillEngravingStationOpen", Vec::new()),
        0x50 => ("HousingMannequinOpen", Vec::new()),
        0x52 => ("ToggleCREDDExchangeWindow", Vec::new()),
        0x54 => ("CommunityRegistrarOpen", Vec::new()),
        0x55 => ("ContractBoardOpen", Vec::new()),
        0x56 => ("BarberOpen", Vec::new()),
        0x57 => ("MasterCraftsmanOpen", Vec::new()),
        _ => return None,
    })
}

/// `GameFormula` rows of the nearby cones (`FUN_140396a00`): the narrow and the wide one's width in degrees and reach
/// in metres, with the values they default to.
const NARROW_CONE: [(u32, f32); 2] = [(0x1b6, 30.0), (0x1b8, 20.0)];
const WIDE_CONE: [(u32, f32); 2] = [(0x1b7, 160.0), (0x1b9, 5.0)];

/// How far past its row's reach an interaction holds (`FUN_1403add00`).
const HOLD_MARGIN: f32 = 3.0;

/// `GameFormula` 472's spell: "Bind to Transmatter Terminal" (`FUN_14039c1e0`).
const BIND_SPELL: (u32, u32) = (472, 8566);

/// The tradeskill whose nodes are hit instead of worked with a tool (`FUN_14039d8c0`): Farmer.
const TRADESKILL_FARMER: u32 = 20;

/// The equipped slot of the gathering tool (`WeaponTool`).
const SLOT_TOOL: u32 = 6;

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
    pub fn end_interaction(&self) {
        self.close_interaction((0, u32::from(END_INTERACTION)));
        self.push_request(ClientRequest::SetInteraction(SetInteraction { unit_id: 0, interaction_type: END_INTERACTION }));
    }

    /// Puts `next` in place of the player's interaction, firing the close event of the one before when it held a
    /// unit. A dialog's close ends the dialog too.
    fn close_interaction(&self, next: (u32, u32)) {
        let (unit, kind) = std::mem::replace(&mut self.world.borrow_mut().interaction, next);
        if let Some((event, arg)) = close_event(kind).filter(|_| unit != 0) {
            if event == "Dialog_Close" {
                self.end_dialog();
            }
            self.fire(event, arg.map(EventArg::Bool).into_iter().collect());
        }
    }

    /// The dialog ended on its own: its interaction ends without a close event, with 0x07EA `{0, 0x65}`.
    pub(crate) fn interaction_dropped(&self) {
        self.world.borrow_mut().interaction = (0, u32::from(END_INTERACTION));
        self.push_request(ClientRequest::SetInteraction(SetInteraction { unit_id: 0, interaction_type: END_INTERACTION }));
    }

    /// The player's interaction: its unit and type, `(0, 0x65)` for none.
    pub fn interaction(&self) -> (u32, u32) {
        self.world.borrow().interaction
    }

    /// 0x0237 InteractionClose: ends the interaction when it is with that unit, without telling the server.
    pub(crate) fn interaction_closed(&self, unit: u32) {
        if unit != 0 && self.interaction().0 == unit {
            self.close_interaction((0, u32::from(END_INTERACTION)));
        }
    }

    /// The metres between the player and `unit`, when the host knows where both are.
    pub fn distance_to(&self, unit: u32) -> Option<f32> {
        let (a, b) = (self.unit_position(self.player()?)?, self.unit_position(unit)?);
        Some((0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum::<f32>().sqrt())
    }

    /// `FUN_1403add00(player, unit, range)`: whether an interaction of type `kind` holds: both known and alive, not
    /// hostile, and their edges within the row's reach plus 3 m. A unit the host has no position for is taken to be
    /// near.
    fn interaction_holds(&self, unit: u32, kind: u32) -> bool {
        let Some(player) = self.player() else { return false };
        let alive = |id: u32| self.get(id).is_some_and(|u| !u.dead);
        let reach = crate::activation::ACTIVATION_TABLE.get(kind as usize).map_or(5.0, ActivationRow::reach);
        alive(player)
            && alive(unit)
            && self.disposition(player, unit) >= 1
            && self.edge_distance(unit).is_none_or(|d| d <= reach + HOLD_MARGIN)
    }

    /// `FUN_1403a71f0(world, unit, kind, 1)`: opens interaction `kind` with `unit`. Returns whether it is open.
    pub(crate) fn open_interaction(&self, unit: u32, kind: u32) -> bool {
        if !self.interaction_holds(unit, kind) || self.trade.borrow().is_some() {
            return false;
        }
        if self.interaction() == (unit, kind) && kind != rows::MAIL {
            return true;
        }
        self.close_interaction((unit, kind));
        self.push_request(ClientRequest::SetInteraction(SetInteraction { unit_id: unit, interaction_type: kind as u8 }));
        if kind == crate::world_state::CITY_DIRECTIONS_INTERACTION {
            let list = self.city_direction_list();
            self.fire("CityDirectionsList", vec![EventArg::List(list)]);
        } else if let Some((event, args)) = open_event(kind, unit) {
            self.fire(event, args);
        }
        true
    }

    /// Once a frame (`FUN_140396a00` and the interaction's check): brings the units' rows up to date, chooses the
    /// interact target, and ends an interaction that no longer holds.
    pub(crate) fn update_interaction(&self) {
        self.refresh_activations();
        let (unit, kind) = self.interaction();
        if unit != 0 && !self.interaction_holds(unit, kind) {
            self.end_interaction();
        }
        let nearby = self.nearby_candidate();
        self.interact_nearby.set(nearby);
        let target = self.choose_interact_target(nearby);
        if self.interact_target.replace(target) != target {
            let unit = self.unit_arg(target);
            let prompt = if target == 0 { String::new() } else { self.activation_prompt(target) };
            self.fire("InteractiveUnitChanged", vec![unit, EventArg::Str(prompt)]);
        }
    }

    /// The unit the Interact key acts on (`world + 0x6720`, `GameLib.GetInteractiveUnit`), 0 for none.
    pub fn interact_target(&self) -> u32 {
        self.interact_target.get()
    }

    /// Whether `unit`'s row can be acted on: one is on, with a handler.
    fn actionable(&self, unit: u32) -> Option<&'static ActivationRow> {
        self.get(unit)?;
        let row = self.primary_activation(unit);
        (row.id != NONE && row.handler != Handler::None).then_some(row)
    }

    /// `FUN_1403971c0` outside automatic mouse mode, which nothing here turns on: the unit under the mouse in its
    /// row's reach, else the nearby candidate, else the target.
    fn choose_interact_target(&self, nearby: u32) -> u32 {
        if !self.player().and_then(|p| self.get(p).map(|u| !u.dead)).unwrap_or(false) {
            return 0;
        }
        let over = self.mouse_over();
        let near = |row: &ActivationRow| self.distance_to(over).is_some_and(|d| d <= row.reach());
        if self.actionable(over).is_some_and(near) {
            return over;
        }
        if nearby != 0 {
            return nearby;
        }
        let target = self.player_target();
        if self.actionable(target).is_some() { target } else { 0 }
    }

    /// The nearby candidate (`world + 0x6728`, `FUN_140396a00`): the player's target in the wide cone, else the nearest
    /// unit in the narrow cone ahead of the player, else in the wide one, else the target wherever it is; 0 for none.
    /// With `player.moveToActivate` off the target counts only in reach.
    fn nearby_candidate(&self) -> u32 {
        let Some(player) = self.player().filter(|&p| self.get(p).is_some_and(|u| !u.dead)) else { return 0 };
        let Some(at) = self.unit_position(player) else { return 0 };
        let target = self.player_target();
        let target_counts = self
            .actionable(target)
            .is_some_and(|row| self.walk_settings.get().to_activate || self.in_reach(target, self.reach(target, row)));
        let value = |(row, default): (u32, f32)| self.formulas().float(row, 0, default);
        let cone = |c: [(u32, f32); 2]| ((value(c[0]) * 0.5).to_radians().cos(), value(c[1]));
        let (narrow, wide) = (cone(NARROW_CONE), cone(WIDE_CONE));
        let yaw = self.player_yaw.get();
        let ahead = [-yaw.sin(), -yaw.cos()];
        let mut best: Option<(u8, f32, u32)> = None;
        for (unit, pos) in self.positions_near(at, narrow.1.max(wide.1)) {
            let (dx, dz) = (pos[0] - at[0], pos[2] - at[2]);
            let flat = (dx * dx + dz * dz).sqrt();
            let cos = if flat > 0.0 { (dx * ahead[0] + dz * ahead[1]) / flat } else { 1.0 };
            let distance = (flat * flat + (pos[1] - at[1]).powi(2)).sqrt();
            let within = |(least, reach): (f32, f32)| cos >= least && distance <= reach;
            let is_wide = match (within(narrow), within(wide)) {
                (true, _) => false,
                (_, true) => true,
                _ => continue,
            };
            // The narrow cone beats the wide one, then the nearer wins, then the lower id.
            if unit == target && target_counts && within(wide) {
                return target;
            }
            let key = (u8::from(is_wide), distance, unit);
            let better = best.is_none_or(|b| key.0 < b.0 || key.0 == b.0 && (key.1, key.2) < (b.1, b.2));
            if better && self.actionable(unit).is_some() {
                best = Some(key);
            }
        }
        best.map_or(if target_counts { target } else { 0 }, |b| b.2)
    }

    /// Input action 12 Interact (`FUN_1404d9450(world, down)`): for a living player, the key goes to the client-side
    /// interaction that wants it ([`crate::csi`]); else the interact target becomes the target, and on the press is
    /// acted on. Without one the object `SetInteractHintArrowObject` keeps shows its arrow (`0x1404d952c`), on the
    /// press and on the release.
    pub fn interact(&self, down: bool) {
        if self.player().and_then(|p| self.get(p).map(|u| !u.dead)).unwrap_or(false) && self.csi_key(down) {
            return;
        }
        let unit = self.choose_interact_target(self.nearby_candidate());
        if unit == 0 {
            if self.player().and_then(|p| self.get(p)).is_some_and(|p| !p.dead) {
                self.show_interact_hint_arrow();
            }
            return;
        }
        self.target_unit(unit);
        if down {
            self.act_on(unit);
        }
    }

    /// A game command a click runs ([`crate::targeting::ClickOutcome::GameCommand`]).
    pub fn run_game_command(&self, command: u32) {
        let target = self.player_target();
        match command {
            crate::targeting::GAME_COMMAND_DEFAULT_ATTACK => {
                self.default_attack(target);
            }
            crate::targeting::GAME_COMMAND_ACTIVATE_TARGET => {
                self.act_on(target);
            }
            crate::loot::GAME_COMMAND_VACUUM => {
                self.vacuum_loot();
            }
            _ => log::debug!(target: "interaction", "game command {command} is not built"),
        }
    }

    /// `FUN_140397850`: 0x00E3, or what working `target` takes when it is a gathering node (module docs).
    fn default_attack(&self, target: u32) -> bool {
        let Some(player) = self.player() else { return false };
        let alive = |id: u32| self.get(id).is_some_and(|u| !u.dead);
        if !alive(player) || !alive(target) {
            return false;
        }
        if self.creature_activation(target).harvest.is_some_and(|h| h.tradeskill != TRADESKILL_FARMER) {
            return self.work_node(target);
        }
        if self.disposition(player, target) >= 2 {
            return false;
        }
        self.push_request(ClientRequest::DefaultAttack(HeldKeyReport { held: false }));
        self.end_walk();
        true
    }

    /// The least and most metres between the player and `unit` to act on it by `row` (`FUN_1403ebe80`): its activation
    /// spell's, which the creature's row can set (`FUN_1403ad860`, `FUN_1403ad8f0`), else the row's.
    fn reach(&self, unit: u32, row: &ActivationRow) -> (f32, f32) {
        let own = (0.0, row.reach());
        if row.id == rows::RESURRECT {
            return own;
        }
        let Some(spell) = self.spells.get(self.activation_spell(unit)) else { return own };
        let c = self.creature_activation(unit);
        match c.spell_range {
            (min, max) if max != 0.0 => (min, max),
            _ => (spell.min_range, spell.max_range),
        }
    }

    /// Whether the edges of the player and `unit` are that far apart (`FUN_1403ad690`).
    fn in_reach(&self, unit: u32, (min, max): (f32, f32)) -> bool {
        self.edge_distance(unit).is_some_and(|d| (min <= 0.0 || d >= min) && d <= max)
    }

    /// `FUN_14039d2c0(world, unit)`: acts on `unit` by its row, in reach; out of it the character sets off toward the
    /// unit ([`crate::auto_walk`]) when the row's flag at `+0x09` is set. Returns whether it did either.
    pub fn act_on(&self, unit: u32) -> bool {
        let Some(player) = self.player() else { return false };
        if self.get(player).is_none_or(|p| p.dead) {
            return false;
        }
        let Some(row) = self.actionable(unit) else { return false };
        if self.csi_unit() == Some(unit) {
            return false;
        }
        let reach = self.reach(unit, row);
        if !self.in_reach(unit, reach) {
            log::debug!(target: "interaction", "unit {unit}: {} is out of reach", row.name);
            return row.flag(0x09) && self.start_walk(unit, reach.1, row.id == rows::RESURRECT);
        }
        let done = self.handle(unit, row);
        let outcome = if done { "done" } else { "failed" };
        log::debug!(target: "interaction", "unit {unit}: {} (row {}) {outcome}", row.name, row.id);
        if done {
            if row.flag(0x0d) {
                self.greet(unit);
            }
            self.end_walk();
            // FUN_14049aa10.
            let article = self.creature_activation(unit).archive_article;
            if article != 0 && self.archive_requestable(article) {
                let article_id = article as u16;
                self.push_request(ClientRequest::ArchiveUnlock(GalacticArchiveUnlockRequest { article_id }));
            }
        }
        done
    }

    /// The row's handler (`spec/rules/interaction.md` §3.1).
    fn handle(&self, unit: u32, row: &ActivationRow) -> bool {
        match row.handler {
            Handler::Service | Handler::CraftingStation => self.open_interaction(unit, row.id),
            Handler::Talk => self.open_interaction(unit, rows::TALK_TO),
            Handler::Spell => self.activate_by_spell(unit),
            // FUN_14039d0f0.
            Handler::Collect => {
                if self.loot_is_rolled(unit) {
                    self.fire("PendingLootInteract", vec![EventArg::Unit(unit)]);
                    return false;
                }
                if self.activation_spell(unit) == 0 {
                    self.request_loot(unit, false)
                } else {
                    self.activate_by_spell(unit)
                }
            }
            // FUN_14039cff0.
            Handler::Loot if self.loot_is_rolled(unit) => {
                self.fire("PendingLootInteract", vec![EventArg::Unit(unit)]);
                false
            }
            Handler::Loot => self.request_loot(unit, false),
            Handler::Chest => {
                let keys = self.creature_activation(unit).key_items;
                let held = keys.iter().any(|&k| k != 0 && self.inventory.borrow().values().any(|i| i.item_id == k));
                held && self.activate_by_spell(unit)
            }
            // FUN_14039c1e0.
            Handler::Bind => {
                let client_cast_id = self.next_client_cast();
                self.begin_own_cast(client_cast_id, self.formulas().int(BIND_SPELL.0, 0, BIND_SPELL.1), unit);
                self.push_request(ClientRequest::ActivateUnit(ActivateUnit { client_cast_id, target_unit_id: unit }));
                true
            }
            // FUN_140397ce0: on the target.
            Handler::Resurrect => {
                self.target_unit(unit);
                self.push_request(ClientRequest::ResurrectTarget(TargetPlayerResurrectCast {}));
                true
            }
            // FUN_1403a0f80.
            Handler::Chair => {
                let sit = CorpseLootInteractRequest { unit_id: unit, flag: false };
                self.push_request(ClientRequest::CorpseLootInteract(sit));
                true
            }
            // FUN_14039e260: any free seat.
            Handler::Vehicle => {
                let board = VehicleBoardRequest { vehicle_unit_id: unit, seat_type: 3, seat_index: 0 };
                self.push_request(ClientRequest::BoardVehicle(board));
                true
            }
            // FUN_14039d8c0.
            Handler::TradeskillNode => {
                self.target_unit(unit);
                match self.creature_activation(unit).harvest {
                    Some(h) if h.tradeskill == TRADESKILL_FARMER => self.default_attack(unit),
                    Some(_) => self.work_node(unit),
                    None => false,
                }
            }
            Handler::HousingContributions => {
                self.fire("HousingContributionsOpen", Vec::new());
                true
            }
            Handler::HousingUpkeep => {
                self.fire("HousingPropertyUpkeepOpen", Vec::new());
                true
            }
            Handler::HousingDoor | Handler::Nothing | Handler::None => false,
        }
    }

    pub(crate) fn next_client_cast(&self) -> u32 {
        let id = self.next_cast_id.get().wrapping_add(1);
        self.next_cast_id.set(id);
        id
    }

    /// `FUN_14039d4a0`: 0x00B3 for a unit without an activation spell, else it becomes the target and 0x0097 casts
    /// the spell on it.
    fn activate_by_spell(&self, unit: u32) -> bool {
        let spell = self.activation_spell(unit);
        if spell == 0 {
            self.push_request(ClientRequest::ActivateUnitNoSpell(ActivateUnitNoSpell { unit_id: unit }));
            return true;
        }
        self.target_unit(unit);
        // Refused for riding, it gets off and comes back to this (`FUN_14039c430`).
        if self.disembark_for(spell, crate::vehicle::Held::Activate(unit)) {
            return false;
        }
        let client_cast_id = self.next_client_cast();
        self.begin_activation(client_cast_id, spell, unit);
        self.push_request(ClientRequest::ActivateTarget(ActivateTarget { client_cast_id, target_unit_id: unit }));
        true
    }

    /// `FUN_14039c430` for the unit an activation was held back for.
    pub(crate) fn activate_again(&self, unit: u32) {
        if self.get(unit).is_some() {
            self.activate_by_spell(unit);
        }
    }

    /// `FUN_14039cff0`: 0x014F for the drop or corpse `unit`; a loot unit's owner is its drop's.
    pub fn request_loot(&self, unit: u32, confirmed: bool) -> bool {
        let is_drop = self.get(unit).is_none_or(|u| u.kind == KIND_PINATA_LOOT);
        let owner = if is_drop { self.loot_owner(unit) } else { Some(unit) };
        let Some(owner_unit_id) = owner else { return false };
        self.push_request(ClientRequest::Loot(LootRequest { owner_unit_id, loot_unit_id: unit, confirmed }));
        true
    }

    /// The gathering tool used on node `unit` (0x0943), when the node's prerequisite allows it. **PROVISIONAL**: the
    /// tool's spell is not looked up, so the cast is remembered without one, and the server refuses a bad tool.
    fn work_node(&self, unit: u32) -> bool {
        let player = self.player().unwrap_or(0);
        let preq = self.creature_activation(unit).harvest.map_or(0, |h| h.prerequisite);
        if preq != 0 && self.check_prerequisite(player, preq) == Some(false) {
            return false;
        }
        let Some(tool) = self.item_at(0, SLOT_TOOL) else { return false };
        let client_cast_id = self.next_client_cast();
        self.begin_own_cast(client_cast_id, 0, unit);
        self.push_request(ClientRequest::ItemUse(ItemUseRequest {
            client_cast_id,
            item_location: openstar_wire::ItemLocation { location: tool.location, slot: tool.slot },
            target_unit_id: unit,
            target_item_location: openstar_wire::ItemLocation { location: 300, slot: u32::MAX },
            ..Default::default()
        }));
        true
    }

    /// Opens interaction `kind` with `unit` without its open event or 0x07EA (for tests).
    pub fn set_interaction(&self, unit: u32, kind: u32) {
        self.world.borrow_mut().interaction = (unit, kind);
    }
}
