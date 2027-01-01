//! Using an item for the spell it casts (0x0943, `spec/protocol/_ITEM-USE-ACTION-BARS.md` §2), and the shortcuts that
//! are not a spell's: an item's and a macro's.
//!
//! [`Units::use_item_spell`] is the part of `FUN_1403998e0` and `FUN_140398cc0` from the spell on; what else an item can
//! be used for needs the item data and is [`crate::bag_window::use_item`]'s. A shortcut of an item (type 1, the gadget's
//! and the potion's built-ins) or of a macro (type 2) is activated by a key or the mouse, which [`run_shortcut_uses`] acts
//! on in the next [`crate::window::dispatch`].
//!
//! **PROVISIONAL**, not looked at: the quest an item is for (`Item2.quest2IdActivationRequired`, results 0x1c and 0x1d),
//! which the server then refuses, and standing up first (`controlled + 0x1cc`).

use mlua::Lua;
use openstar_rules::cast_rules::TARGET_RANGE_MAX;

use crate::auto_walk::OnArrival;
use crate::cast_check::Shaken;
use crate::csi::CsiInput;
use crate::ground_reticle::Aimed;
use crate::unit::{units, ClientRequest, Units};
use crate::vehicle::Held;

/// `Spell4CastResult` ids: `ItemNotFound`, `ItemCharges`, `ItemTooHighLevel`.
const NOT_FOUND: u16 = 0x16;
pub(crate) const NO_CHARGES: u16 = 0x19;
const TOO_HIGH_LEVEL: u16 = 0x1a;

/// An item about to cast its spell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemUse {
    pub location: u16,
    pub slot: u32,
    /// The item that was there, which one used later must still be.
    pub guid: u64,
    pub spell4_id: u32,
    /// `Item2.requiredLevel`, and whether it has charges at all (`maxCharges`).
    pub required_level: u32,
    pub charged: bool,
}

/// A shortcut activated with a state (`shortcut` vtable `+0x40`), to be acted on with the item data at hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShortcutUse {
    /// The item with this `Item2` id, and whose button shakes when it is refused.
    Item { item_id: u32, state: u8, of: Shaken },
    Macro(u32),
}

impl Units {
    /// Uses `item` for its spell, or tells why it is refused here. A ground spell arms its reticle first, and with one
    /// armed goes to the place.
    ///
    /// First comes the check that lists every failure (`FUN_14056a070`), of which only the target's, its range among them,
    /// and the prerequisites refuse; so an item whose target is out of reach is refused and not walked there. What the
    /// check before the request refuses for its range ([`Units::sent_check`]) is.
    pub(crate) fn use_item_spell(&self, item: ItemUse) -> Result<(), u16> {
        let ItemUse { spell4_id, .. } = item;
        let held = self.item_at(item.location, item.slot).ok_or(NOT_FOUND)?;
        if let Some(reason) = self.press_failure(spell4_id) {
            return Err(reason);
        }
        let place = self.ground_place().at;
        if self.on_ground(spell4_id) {
            if self.ground_reticle().is_none() {
                self.arm_reticle(Aimed::Item(item), spell4_id);
                return Ok(());
            }
            self.cancel_reticle();
        }
        if item.charged && held.charges == 0 {
            return Err(NO_CHARGES);
        }
        if self.player().and_then(|p| self.get(p)).map_or(0, |s| s.level) < item.required_level {
            return Err(TOO_HIGH_LEVEL);
        }
        if self.disembark_for(spell4_id, Held::Item(item)) {
            return Ok(());
        }
        let check = self.cast_check(spell4_id, self.action_bar.borrow().settings.queue_max_ms);
        let queued = match self.sent_check(spell4_id, &check) {
            Ok(queued) => queued,
            Err((TARGET_RANGE_MAX, unit)) if self.start_cast_walk(OnArrival::Item(item), unit, spell4_id) => return Ok(()),
            Err((reason, _)) => return Err(reason),
        };
        self.send_item_use((item.location, item.slot), spell4_id, (300, u32::MAX), place);
        if !queued {
            self.start_global_cooldown(self.spell(spell4_id).starts_global_cooldown_when_sent());
        }
        Ok(())
    }

    /// The use of `item` that waited for the player to get off what they rode or to walk into range: of the same item at
    /// the same place. Its refusal is told. The client asks for the same item only after a ride.
    pub(crate) fn use_item_again(&self, item: ItemUse) {
        if self.item_at(item.location, item.slot).is_none_or(|i| i.guid != item.guid) {
            return;
        }
        if let Err(reason) = self.use_item_spell(item) {
            self.cast_refused(item.spell4_id, reason);
        }
    }

    /// 0x0943 with the next client cast id, for the item at `from` used on the one at `on`. **PROVISIONAL**: the target is
    /// the player's for the target types the client reads it for (1, 3, 5 and 8), else none.
    pub(crate) fn send_item_use(&self, from: (u16, u32), spell4_id: u32, on: (u16, u32), place: [f32; 3]) {
        let target_unit_id = match self.spells.get(spell4_id).map(|s| s.target_type) {
            Some(1 | 3 | 5 | 8) => self.current_target(),
            _ => 0,
        };
        let client_cast_id = self.next_client_cast();
        self.begin_own_cast(client_cast_id, spell4_id, target_unit_id);
        let at = |(location, slot)| openstar_wire::ItemLocation { location, slot };
        let [x, y, z] = place;
        self.push_request(ClientRequest::ItemUse(openstar_wire::ItemUseRequest {
            client_cast_id,
            item_location: at(from),
            target_unit_id,
            target_item_location: at(on),
            position: openstar_wire::Vector3 { x, y, z },
        }));
    }

    pub(crate) fn queue_shortcut_use(&self, shortcut: ShortcutUse) {
        self.shortcut_uses.borrow_mut().push(shortcut);
    }

    /// The first stack of `item_id`, where an item's shortcut looks for one (`FUN_1405c9590`): worn, in the inventory,
    /// then at the locations 8 and 9.
    pub(crate) fn first_stack(&self, item_id: u32) -> Option<crate::item::ItemInstance> {
        let items = self.items();
        [0, 1, 8, 9].iter().find_map(|&l| items.iter().find(|i| i.location == l && i.item_id == item_id).cloned())
    }
}

/// Acts on the item and macro shortcuts activated since the last call.
///
/// - An item's (`FUN_1405c9590`) uses its first stack on state 0. While an interaction of the client's runs
///   ([`crate::csi`]) nothing is used: the button of the item whose spell is being cast is its input, pressed on state 1
///   and let go on 0.
/// - A macro's (`FUN_1407784c0`) runs its lines.
///
/// The client raises a refusal twice here, once as the item is used and once for the shortcut; it is raised once.
pub(crate) fn run_shortcut_uses(lua: &Lua) {
    let Some(u) = units(lua) else { return };
    for shortcut in std::mem::take(&mut *u.shortcut_uses.borrow_mut()) {
        let (item_id, state, of) = match shortcut {
            ShortcutUse::Item { item_id, state, of } => (item_id, state, of),
            ShortcutUse::Macro(id) => {
                for line in u.macro_by_id(id).map(|m| m.commands).unwrap_or_default() {
                    crate::chat::run_command(lua, &line);
                }
                continue;
            }
        };
        let Some(item) = u.first_stack(item_id) else { continue };
        if u.csi_unit().is_some() {
            let data = crate::item::data(lua);
            let spell = data.items.get(&item_id).and_then(|def| crate::bag_window::use_spell(&u, &data, def));
            let casting = u.current_cast().map(|c| c.spell4_id);
            if spell.is_some() && spell == casting && state < 2 {
                u.csi_input(CsiInput::Process(state == 1));
            }
            continue;
        }
        if state == 0 && crate::bag_window::use_item(lua, &u, &item).is_err() {
            u.shake(of);
        }
    }
}
