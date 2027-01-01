//! The ground reticle (`spec/rules/ground-reticle.md`): the place a spell with `Spell4TargetMechanics.targetType` 4 is
//! aimed at. The first press of such an ability arms it and sends nothing. Its circle then follows the mouse until the
//! ability's second press or a click (Select) casts there with 0x009B CastAbilitySlotAtPosition, or something cancels it
//! ([`Units::cancel_reticle`]).
//!
//! The host asks [`Units::ground_reticle`] each frame and gives the place under the mouse back
//! ([`Units::set_ground_place`]); it draws the circle by [`Units::ground_place_valid`].
//!
//! Abilities, items out of a bag, the spells of the shortcut bars and the context shortcuts' spells are aimed so
//! ([`Aimed`]).
//!
//! **PROVISIONAL**, not built: the creatures of `GameFormula` 0x22a..0x22c, whose surroundings refuse the spells with an effect of type 105
//! (`FUN_140565d40`).

use openstar_rules::cast_rules::{range_failure, NO_LINE_OF_SIGHT, PLACE_NEEDS_NO_SIGHT};

use crate::unit::{ClientRequest, Units};
use crate::vehicle::KIND_VEHICLE;

/// `Spell4TargetMechanics.targetType` of a ground-reticle spell.
pub(crate) const TARGET_TYPE_RETICLE: u32 = 4;

/// A spell waiting for its place (`world + 0x6ce8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroundReticle {
    pub of: Aimed,
    pub spell4_id: u32,
}

/// What casts the armed spell (`world + 0x6cf4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aimed {
    /// Mode 0: the ability at this index of the list (`+0x6cfc`).
    Ability(u16),
    /// Mode 1: an item.
    Item(GroundItem),
    /// Modes 2 to 4 and 6: the spell in a slot of a shortcut bar (`+0x6d00`, `+0x6cfc`).
    Bar { caster: BarCaster, bar: u8, slot: u8 },
    /// Mode 5: a context shortcut's.
    Context,
}

/// An item whose spell is aimed (`world + 0x6cf8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroundItem {
    pub location: u16,
    pub slot: u32,
    /// `Item2.requiredLevel`, and whether it has charges at all (`maxCharges`).
    pub required_level: u32,
    pub charged: bool,
}

/// Who casts a shortcut bar's spell, as the reticle remembers them (`FUN_14039ac90`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarCaster {
    /// Mode 2.
    Player,
    /// Mode 3: one of the player's pets (`+0x6cf0`).
    Pet(u32),
    /// Mode 4: the vehicle the player rides.
    Vehicle,
    /// Mode 6: a click casts nothing.
    Other,
}

/// The place under the mouse (`world + 0x6d10`), and whether the player sees it (`FUN_14047d830`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundPlace {
    pub at: [f32; 3],
    pub in_sight: bool,
}

impl Units {
    /// The armed reticle.
    pub fn ground_reticle(&self) -> Option<GroundReticle> {
        self.ground_reticle.get()
    }

    /// Where the mouse meets the world this frame, `None` where it does not: the place is then the player's own
    /// (`FUN_14053a210`).
    pub fn set_ground_place(&self, place: Option<GroundPlace>) {
        self.ground_place.set(place.filter(|_| self.ground_reticle.get().is_some()));
    }

    /// `world + 0x6d10`.
    pub(crate) fn ground_place(&self) -> GroundPlace {
        self.ground_place.get().unwrap_or(GroundPlace { at: self.player_position.get(), in_sight: true })
    }

    /// Arms the reticle for the spell of `of`.
    pub(crate) fn arm_reticle(&self, of: Aimed, spell4_id: u32) {
        log::debug!(target: "action_bar", "spell {spell4_id}: waits for a place on the ground ({of:?})");
        self.ground_reticle.set(Some(GroundReticle { of, spell4_id }));
    }

    /// Whether `spell4_id` is aimed at a place on the ground.
    pub(crate) fn on_ground(&self, spell4_id: u32) -> bool {
        self.spells.get(spell4_id).is_some_and(|s| s.target_type == TARGET_TYPE_RETICLE)
    }

    /// `FUN_1403a1510`: the reticle goes, and nothing is cast. Escape, letting go of a key held past its debounce, casting
    /// something else, an emptied shortcut bar that had its spell (0x016B, 0x016C) and leaving the world do it. Whether there was one.
    pub(crate) fn cancel_reticle(&self) -> bool {
        self.ground_place.set(None);
        self.ground_reticle.take().is_some()
    }

    /// Select with the reticle armed (`FUN_1404d8db0`): its spell is cast at the place, and nothing is targeted. The
    /// reticle goes even when the cast is refused, except for one that waits for the player to dismount. Whether the click was
    /// the reticle's.
    pub fn reticle_clicked(&self) -> bool {
        let Some(r) = self.ground_reticle.get() else { return false };
        let settings = self.action_bar.borrow().settings;
        let cast = match r.of {
            Aimed::Ability(index) => {
                self.cast_ability(index, r.spell4_id, settings);
                return true;
            }
            Aimed::Item(item) => self.use_on_ground(item, r.spell4_id),
            Aimed::Context => self.cast_context_spell(r.spell4_id),
            Aimed::Bar { caster, bar, slot } => {
                let caster = match caster {
                    BarCaster::Player => self.player(),
                    BarCaster::Pet(unit) => self.get(unit).map(|_| unit),
                    BarCaster::Vehicle => self.player_ridden(&[KIND_VEHICLE]),
                    BarCaster::Other => None,
                };
                caster.map_or(Ok(()), |caster| self.cast_bar_spell(caster, (bar, slot), r.spell4_id, settings))
            }
        };
        if let Err(reason) = cast {
            self.cast_refused(r.spell4_id, reason);
        }
        self.cancel_reticle();
        true
    }

    /// Uses `item` to cast its ground spell `spell4_id` (`FUN_1403998e0`): the first use arms the reticle, the next sends
    /// 0x0943 with the place (`FUN_140398cc0`), or tells why it is refused here.
    ///
    /// **PROVISIONAL**: riding refuses it, where the client may get the player off first (`world + 0x6648` 1).
    pub(crate) fn use_on_ground(&self, item: GroundItem, spell4_id: u32) -> Result<(), u16> {
        /// `ItemNotFound`, `ItemCharges` and `ItemTooHighLevel` (`Spell4CastResult`).
        const NOT_FOUND: u16 = 0x16;
        const NO_CHARGES: u16 = 0x19;
        const TOO_HIGH_LEVEL: u16 = 0x1a;
        let held = self.item_at(item.location, item.slot).ok_or(NOT_FOUND)?;
        let check = self.cast_check(spell4_id, self.action_bar.borrow().settings.queue_max_ms);
        if let Some(&reason) = check.failures.first() {
            return Err(reason);
        }
        if self.ground_reticle().is_none() {
            self.arm_reticle(Aimed::Item(item), spell4_id);
            return Ok(());
        }
        let caster = self.player().unwrap_or(0);
        let (place, failure) = (self.ground_place().at, self.place_failure(spell4_id, caster));
        self.cancel_reticle();
        if item.charged && held.charges == 0 {
            return Err(NO_CHARGES);
        }
        if self.get(caster).map_or(0, |s| s.level) < item.required_level {
            return Err(TOO_HIGH_LEVEL);
        }
        if let Some(reason) = failure {
            return Err(reason);
        }
        let client_cast_id = self.next_client_cast();
        self.begin_own_cast(client_cast_id, spell4_id, 0);
        let [x, y, z] = place;
        self.push_request(ClientRequest::ItemUse(openstar_wire::ItemUseRequest {
            client_cast_id,
            item_location: openstar_wire::ItemLocation { location: held.location, slot: held.slot },
            target_item_location: openstar_wire::ItemLocation { location: 300, slot: u32::MAX },
            position: openstar_wire::Vector3 { x, y, z },
            ..Default::default()
        }));
        Ok(())
    }

    /// How far the place is from the middle of `caster`, up or down too, and how far it reaches.
    fn place_distance(&self, at: [f32; 3], caster: u32) -> (f32, f32, f32) {
        let own = self.player_position.get();
        let from = if self.player() == Some(caster) { own } else { self.unit_position(caster).unwrap_or(own) };
        let d = [0, 1, 2].map(|i| at[i] - from[i]);
        let radius = self.hit_radii.borrow().get(&caster).copied().unwrap_or(0.0);
        (d.iter().map(|v| v * v).sum::<f32>().sqrt(), d[1].abs(), radius)
    }

    /// Whether the armed spell can be cast at the place, by which its circle is coloured (`FUN_14053a210`): always from
    /// where the player is, whoever casts it.
    pub fn ground_place_valid(&self) -> bool {
        let Some(spell) = self.ground_reticle.get().and_then(|r| self.spells.get(r.spell4_id)) else { return false };
        let place = self.ground_place();
        let (distance, _, radius) = self.place_distance(place.at, self.player().unwrap_or(0));
        place.in_sight && (spell.min_range..=spell.max_range).contains(&(distance - radius).abs())
    }

    /// Why `caster` cannot cast `spell4_id` at the place while a reticle is armed (`FUN_1403b0880`): its ranges, then the line of
    /// sight. Without one the place is where the player stands, and is not asked about.
    pub(crate) fn place_failure(&self, spell4_id: u32, caster: u32) -> Option<u16> {
        self.ground_reticle.get()?;
        let spell = self.spells.get(spell4_id)?;
        let place = self.ground_place();
        if place.at.iter().all(|v| v.abs() < 1e-5) {
            return None;
        }
        let rules = self.spells.cast_rules.get(spell4_id);
        let (distance, height, radius) = self.place_distance(place.at, caster);
        let less = |v: f32| (v - radius).max(0.0);
        range_failure(spell.min_range, spell.max_range, rules.vertical_range, less(distance), less(height)).or_else(|| {
            let blind = !place.in_sight && rules.mechanic_flags & PLACE_NEEDS_NO_SIGHT == 0;
            blind.then_some(NO_LINE_OF_SIGHT)
        })
    }
}
