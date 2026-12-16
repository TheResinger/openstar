//! The local player's abilities and the cast requests built from them.
//!
//! The client keeps two containers: the active ability list `world + 0xA90` (`Spell4Base` ids by index,
//! filled by the `location == 4` item records of 0x025E CharacterInitialize and 0x0111 ItemAdd, emptied
//! by 0x014A AbilityItemRemove) and the Ability Book `world + 0xAA8` (each ability's tier per spec, from
//! 0x01A0 AbilityBook and 0x017B AbilityUpdate). A cast names the ability by its index in the list
//! (0x009A CastAbilitySlot, 0x04DB AbilityButton); the `Spell4` row it runs is the ability at its tier
//! in the current spec (`FUN_1405a4b80` -> `FUN_1403bad30`).

use std::collections::{BTreeMap, HashMap, HashSet};

use openstar_wire::{AbilityButton, AnyMessage, CastAbilitySlot, RespecAmps};

use crate::ui_event::EventArg;
use crate::unit::{ClientRequest, Units};

/// `ItemLocation.location` of an ability record.
const ABILITY_LOCATION: u16 = 4;
/// Specs in the Ability Book; 0x017B's `spec_index` 4 means all of them.
pub(crate) const SPECS: usize = 4;
/// Action sets at `world + 0xAC0`, one per spec.
const ACTION_SETS: u8 = 4;
/// The temporary shortcut bars at `world + 0x10C0` / `+0x10E8`.
pub(crate) const SHORTCUT_BARS: usize = 9;
/// Slots per action set.
pub(crate) const ACTION_SET_SLOTS: u8 = 0x30;

/// One entry of the active ability list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ability {
    /// Index in `world + 0xA90`: the record's `location.slot`, the number 0x009A / 0x04DB send.
    pub index: u16,
    pub spell4_base_id: u32,
    /// Its Ability Book tier in the current spec: 0 = known but not on the action set.
    pub tier: u8,
    /// The `Spell4` row a cast of it runs, if the spell tables have it.
    pub spell4_id: Option<u32>,
}

#[derive(Debug, Default)]
pub(crate) struct Abilities {
    /// `world + 0xA90`: `Spell4Base` id by index.
    list: BTreeMap<u16, u32>,
    /// `world + 0xAA8`: tier per spec, by `Spell4Base` id.
    book: HashMap<u32, [u8; SPECS]>,
    /// The current spec (`world + 0x6DEC`, set by 0x0175 SpecChanged).
    spec: u8,
    /// `world + 0xAC0`: the four action sets' shortcuts (`shortcut_type`, `object_id`) by (set, slot), from 0x019D
    /// ActionSet. An absent slot is empty.
    action_sets: HashMap<(u8, u8), (u8, u32)>,
    /// `world + 0x1448`: each action set's 0x019D `set_flags` (bit 0: unlocked).
    set_flags: [u8; ACTION_SETS as usize],
    /// `world + 0x6DD8` / `+ 0x6DE0`: unspent and total ability points, from 0x0169 AbilityPoints.
    points: (u32, u32),
    /// `world + 0x6E64`: the signed AMP power bonus (0x025E `+0xa6`, 0x01A1 AmpPowerUpdate).
    amp_bonus: i16,
    /// `world + 0x6E70 + spec * 0x10`: the committed AMPs (`EldanAugmentation` ids) per spec, from 0x01A3 AmpList.
    amps: [Vec<u16>; SPECS],
    /// `world + 0x6EB0` / `+0x6EB8`: the staged (uncommitted) AMPs of the current spec. Nothing stages them yet
    /// (`AbilityBook.UpdateEldanAugmentationSpec` is not built), so this stays empty outside tests.
    pending_amps: Vec<u16>,
    /// `EldanAugmentation.tbl` and `EldanAugmentationCategory.tbl`.
    amp_table: AmpTable,
    /// `world + 0x10C0`: whether each of the nine shortcut bars (`ActionSetLib.CodeEnumShortcutSet`) is shown,
    /// from 0x016C ActionBarShortcutBar and 0x016B ActionBarShortcutDynamic.
    shortcut_bars: [bool; SHORTCUT_BARS],
}

impl Abilities {
    fn add(&mut self, location: u16, slot: u32, spell4_base_id: u32) {
        if location == ABILITY_LOCATION {
            if let Ok(index) = u16::try_from(slot) {
                self.list.insert(index, spell4_base_id);
            }
        }
    }

    fn tier(&self, spell4_base_id: u32) -> u8 {
        self.tier_in(spell4_base_id, self.spec)
    }

    /// The tier in `spec`; a spec past the last means the current one.
    fn tier_in(&self, spell4_base_id: u32, spec: u8) -> u8 {
        let s = if usize::from(spec) < SPECS { spec } else { self.spec };
        self.book.get(&spell4_base_id).map_or(0, |t| t[usize::from(s) % SPECS])
    }

    fn set_tier(&mut self, spell4_base_id: u32, spec: u8, tier: u8) {
        let tiers = self.book.entry(spell4_base_id).or_default();
        match usize::from(spec) {
            s if s < SPECS => tiers[s] = tier,
            // 4: every spec (FUN_1403badb0 / FUN_1403baea0).
            _ => *tiers = [tier; SPECS],
        }
    }
}

impl Units {
    /// Takes the ability messages; false for any other.
    pub(crate) fn apply_ability(&self, msg: &AnyMessage) -> bool {
        let mut a = self.abilities.borrow_mut();
        match msg {
            AnyMessage::CharacterInitialize(m) => {
                self.set_currency_totals(&m.currency_totals);
                // `+0x88`: `money_trade_limit` (`spec/protocol/0x025E-CharacterInitialize.md`).
                self.set_trade_limit(m.unknown_88);
                self.set_pvp_server(m.unknown_4f4);
                // `+0x4f0` / `+0xdc`: the gear score and attribute points (`crate::world_state`).
                self.set_character_scores(m.unknown_4f0, m.unknown_d8_to_e0[1]);
                // `+0xd4`: the bind point (`0x1403b61fa`).
                self.bind_point.set(u32::from(m.unknown_d4));
                // `+0xd0`: the current keyset (world `+0x7590`, `crate::keybinding`).
                self.init_input_key_set(m.unknown_d0);
                // `+0xd8`: the active costume slot (`world + 0xa40`, `crate::costume`).
                self.costume_index.set(m.unknown_d8_to_e0[0] as i32);
                // `+0x90..+0xa0`: XP, rest XP, the item proficiencies and Elder Points (`crate::xp`).
                self.set_initial_xp(&m.unknown_90_to_a0);
                // `+0xa6`: the AMP power bonus (`spec/protocol/0x01A1-AmpPowerUpdate.md`).
                a.amp_bonus = m.unknown_a6;
                // `+0xa4`: the current spec (`world + 0x6DEC`, `0x1403b6092`).
                a.spec = m.unknown_a4;
                // `+0x500`: the character's entitlements (`crate::entitlement`).
                self.load_character_entitlements(&m.records_500);
                // `+0xf0`: the supply satchel (world `+0x148`, `crate::tradeskill`).
                self.set_supply_satchel(&m.supply_satchel);
                for item in &m.items {
                    let r = &item.record;
                    a.add(r.location.location, r.location.slot, r.item_id);
                    self.add_item_record(r);
                }
            }
            AnyMessage::ItemAdd(m) => {
                a.add(m.item.location.location, m.item.location.slot, m.item.item_id);
                self.add_item_record(&m.item);
            }
            // FUN_1403b7e80: the location is not checked.
            AnyMessage::AbilityItemRemove(m) => {
                if let Ok(index) = u16::try_from(m.slot) {
                    a.list.remove(&index);
                }
            }
            // FUN_1403b92a0: updates in place, never clears.
            AnyMessage::AbilityBook(m) => {
                for e in &m.entries {
                    a.set_tier(e.spell4_base_id, e.spec_index, e.tier);
                }
            }
            AnyMessage::AbilityUpdate(m) => {
                if m.known {
                    // FUN_1403badb0 activates at tier 1; a tier of 0 leaves an active ability's tier alone
                    // (FUN_1403bb200 clamps to the ability's tiers, which this store does not know).
                    let tier = match (m.tier, a.tier_in(m.spell4_base_id, m.spec_index)) {
                        (0, t) => t.max(1),
                        (t, _) => t,
                    };
                    a.set_tier(m.spell4_base_id, m.spec_index, tier);
                } else {
                    a.set_tier(m.spell4_base_id, m.spec_index, 0);
                }
            }
            // FUN_1403cd930, on result 0 (Ok).
            AnyMessage::SpecChanged(m) if m.result == 0 => a.spec = m.spec_index,
            AnyMessage::SpecChanged(_) => {}
            // FUN_1403b97a0: only the listed slots change; a set past 3 fails, a slot past 0x2F is skipped, and
            // type 0 (FUN_1403c1bf0 returns no shortcut) empties the slot.
            AnyMessage::ActionSet(m) if m.action_set_index < ACTION_SETS => {
                a.set_flags[usize::from(m.action_set_index)] = m.set_flags;
                for e in &m.entries {
                    let Ok(slot) = u8::try_from(e.location.slot) else { continue };
                    if slot >= ACTION_SET_SLOTS {
                        continue;
                    }
                    if e.shortcut_type == 0 {
                        a.action_sets.remove(&(m.action_set_index, slot));
                    } else {
                        a.action_sets.insert((m.action_set_index, slot), (e.shortcut_type, e.object_id));
                    }
                }
            }
            AnyMessage::ActionSet(_) => {}
            // FUN_1403b95c0. The staged count (`+0x6DDC`) it also adjusts is not kept: nothing stages edits yet.
            AnyMessage::AbilityPoints(m) => a.points = (m.available_points, m.total_points),
            AnyMessage::AmpPowerUpdate(m) => a.amp_bonus = m.power_bonus,
            // FUN_1403d1c60: replaces the spec's list and clears the pending additions.
            AnyMessage::AmpList(m) if usize::from(m.spec_index) < SPECS => {
                a.amps[usize::from(m.spec_index)] = m.amp_ids.clone();
                a.pending_amps.clear();
            }
            AnyMessage::AmpList(_) => {}
            // FUN_1403b9920: a set id of 0 hides the bar; any other shows it. **PROVISIONAL**: the client hides it
            // too when `ActionBarShortcutSet.tbl` has no such row, which is not checked, and `ShowActionBarShortcut`
            // (whose count needs that row) is fired only for the clear.
            AnyMessage::ActionBarShortcutBar(m) if usize::from(m.bar_index) < SHORTCUT_BARS => {
                self.pet_bar_from_set(m);
                let shown = m.shortcut_set_id != 0;
                a.shortcut_bars[usize::from(m.bar_index)] = shown;
                if !shown {
                    self.fire("ShowActionBarShortcut", vec![EventArg::Int(m.bar_index.into()), EventArg::Bool(false), EventArg::Int(0)]);
                }
            }
            // FUN_1403b9c60: an empty list, or any zero object id, hides the bar.
            AnyMessage::ActionBarShortcutDynamic(m) if usize::from(m.bar_index) < SHORTCUT_BARS => {
                self.pet_bar_dynamic(m);
                let count = m.object_ids.len().min(12);
                if m.object_ids.iter().any(|&id| id == 0) {
                    a.shortcut_bars[usize::from(m.bar_index)] = false;
                } else {
                    a.shortcut_bars[usize::from(m.bar_index)] = count > 0;
                    let args = vec![EventArg::Int(m.bar_index.into()), EventArg::Bool(count > 0), EventArg::Int(count as i64)];
                    self.fire("ShowActionBarShortcut", args);
                }
            }
            // A bar past 8 is out of bounds in the client.
            AnyMessage::ActionBarShortcutBar(_) | AnyMessage::ActionBarShortcutDynamic(_) => {}
            other => return self.apply_combat_state(other),
        }
        true
    }

    /// The active ability list in index order.
    pub fn abilities(&self) -> Vec<Ability> {
        let a = self.abilities.borrow();
        a.list
            .iter()
            .map(|(&index, &spell4_base_id)| {
                let tier = a.tier(spell4_base_id);
                Ability { index, spell4_base_id, tier, spell4_id: self.spells.spell4_for(spell4_base_id, tier) }
            })
            .collect()
    }

    /// The Ability Book (`world + 0xAA8`) in `Spell4Base` id order: each ability's tier per spec.
    pub(crate) fn ability_book(&self) -> Vec<(u32, [u8; SPECS])> {
        let a = self.abilities.borrow();
        let mut book: Vec<(u32, [u8; SPECS])> = a.book.iter().map(|(&id, &t)| (id, t)).collect();
        book.sort_unstable_by_key(|&(id, _)| id);
        book
    }

    /// The shortcut (`shortcut_type`, `object_id`) in `slot` of action set `set`, if any.
    pub(crate) fn action_set_slot(&self, set: u8, slot: u8) -> Option<(u8, u32)> {
        self.abilities.borrow().action_sets.get(&(set, slot)).copied()
    }

    /// Unspent and total ability points (`world + 0x6DD8` / `+ 0x6DE0`).
    pub(crate) fn ability_points(&self) -> (u32, u32) {
        self.abilities.borrow().points
    }

    /// Whether shortcut bar `bar` (`world + 0x10C0`) is shown.
    pub(crate) fn shortcut_bar_shown(&self, bar: usize) -> bool {
        self.abilities.borrow().shortcut_bars.get(bar).copied().unwrap_or(false)
    }

    /// Sets the `EldanAugmentation` rows and the `EldanAugmentationCategory` ids.
    pub fn with_amp_table(self, table: AmpTable) -> Units {
        self.abilities.borrow_mut().amp_table = table;
        self
    }

    /// How many action sets 0x019D unlocked (bit 0 of `world + 0x1448[set]`).
    pub(crate) fn unlocked_specs(&self) -> usize {
        self.abilities.borrow().set_flags.iter().filter(|f| *f & 1 != 0).count()
    }

    /// Total AMP power (`world + 0x6E60`, `FUN_1403cdbf0`): 0 below `GameFormula` 942 `dataint0`, else
    /// `trunc((level - dataint0) * datafloat0) + dataint01` plus the Primal Matrix bonus (`+0x6E68`, from 0x06DF,
    /// which is not decoded yet and so taken as 0) and the AMP bonus (`+0x6E64`). **PROVISIONAL**: the client
    /// stores the total when those messages arrive; it is computed on demand here.
    pub(crate) fn total_amp_power(&self) -> i16 {
        const ROW: u32 = 942;
        let level = self.player().and_then(|p| self.get(p).map(|u| u.level)).unwrap_or(0);
        let f = self.formulas();
        let min = f.int(ROW, 0, 10);
        if level < min {
            return 0;
        }
        let base = f.int(ROW, 1, 4) as i32;
        let scale = f.float(ROW, 0, 1.0);
        let total = ((level - min) as f32 * scale) as i32 + base + i32::from(self.abilities.borrow().amp_bonus);
        total as i16
    }

    /// AMP power left (`FUN_1403cdd00`): the total less the `powerCost` of each AMP committed in the current spec.
    /// Pending additions (`world + 0x6EB0`) are not counted, so `GetAvailableLockedInPower` answers the same.
    pub(crate) fn available_amp_power(&self) -> i16 {
        let total = self.total_amp_power();
        let a = self.abilities.borrow();
        let Some(amps) = a.amps.get(usize::from(a.spec)) else { return 0 };
        amps.iter().fold(total, |left, &id| left.wrapping_sub(a.amp_table.power_cost(u32::from(id))))
    }

    /// The current spec (`world + 0x6DEC`).
    pub(crate) fn current_spec(&self) -> u8 {
        self.abilities.borrow().spec
    }

    /// The ability at `index` of the list.
    pub fn ability(&self, index: u16) -> Option<Ability> {
        self.abilities().into_iter().find(|a| a.index == index)
    }

    /// The list index of ability `spell4_base_id` (`FUN_1403c1780`: the first entry that holds it).
    pub fn ability_index(&self, spell4_base_id: u32) -> Option<u16> {
        self.abilities.borrow().list.iter().find(|&(_, &b)| b == spell4_base_id).map(|(&i, _)| i)
    }

    /// The current spec (0..=3).
    pub fn spec(&self) -> u8 {
        self.abilities.borrow().spec
    }

    /// A 0x009A CastAbilitySlot request for the ability at `index` on `target_unit_id` (0 for none), with
    /// the next client cast id (`DAT_140c1e71c`, counted up in `FUN_14053c500`). The cast is remembered
    /// as pending so the server's 0x07FD SpellStartOwn binds to it. None if there is no such ability.
    pub fn request_cast(&self, index: u16, target_unit_id: u32) -> Option<CastAbilitySlot> {
        let ability = self.ability(index)?;
        let client_cast_id = self.next_cast_id.get().wrapping_add(1);
        self.next_cast_id.set(client_cast_id);
        // PROVISIONAL: an ability whose Spell4 row is unknown is remembered with its base id, so its
        // cast still shows; the cast bar rules then find no spell and show none.
        self.begin_own_cast(client_cast_id, ability.spell4_id.unwrap_or(ability.spell4_base_id), target_unit_id);
        Some(CastAbilitySlot {
            client_cast_id,
            slot: index,
            target_unit_id,
            // FUN_14039a040 writes 1 when the client option DAT_140c45e90[..] is off; its meaning is unproven.
            unknown_c: true,
        })
    }

    /// A 0x04DB AbilityButton press (`pressed`) or release of the ability at `index`, as the action bar
    /// sends by default. None if there is no such ability.
    pub fn ability_button(&self, index: u16, target_unit_id: u32, pressed: bool) -> Option<AbilityButton> {
        self.abilities.borrow().list.contains_key(&index).then_some(AbilityButton {
            ability_index: index,
            target_unit_id,
            pressed,
        })
    }
}

/// One `EldanAugmentation.tbl` row (`FUN_1401fd7a0`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AmpRow {
    /// `powerCost` (row `+0x10`, summed as i16).
    pub power_cost: u32,
    /// `eldanAugmentationCategoryId` (row `+0x20`).
    pub category_id: u32,
    /// `eldanAugmentationIdRequired`: the AMP this one needs.
    pub required_id: u32,
}

/// The AMP tables: `EldanAugmentation` rows by id, the `EldanAugmentationCategory` ids (`FUN_1401fd360`) and each
/// AMP's dependents (`FUN_14079b380`).
#[derive(Debug, Clone, Default)]
pub struct AmpTable {
    rows: HashMap<u32, AmpRow>,
    categories: HashSet<u32>,
    dependents: HashMap<u32, Vec<u32>>,
}

impl AmpTable {
    /// The table from its rows and the category ids. **PROVISIONAL**: the dependents map (`DAT_140c65a30 + 0x30`,
    /// read by `FUN_14079b380`) is taken to list, for each AMP, the AMPs whose `eldanAugmentationIdRequired` names
    /// it; the client's builder of that map was not traced.
    pub fn new(rows: impl IntoIterator<Item = (u32, AmpRow)>, categories: impl IntoIterator<Item = u32>) -> AmpTable {
        let rows: HashMap<u32, AmpRow> = rows.into_iter().collect();
        let mut dependents: HashMap<u32, Vec<u32>> = HashMap::new();
        for (&id, row) in &rows {
            if row.required_id != 0 {
                dependents.entry(row.required_id).or_default().push(id);
            }
        }
        for list in dependents.values_mut() {
            list.sort_unstable();
        }
        AmpTable { rows, categories: categories.into_iter().collect(), dependents }
    }

    fn power_cost(&self, id: u32) -> i16 {
        self.rows.get(&id).map_or(0, |r| r.power_cost as i16)
    }

    /// `FUN_1403cdaa0`: every transitive dependent of `id`, each once. The client recurses into every child; a
    /// child already collected is not walked again here, so a cycle in the data cannot loop.
    fn dependents_of(&self, id: u32, out: &mut Vec<u32>) {
        for &child in self.dependents.get(&id).map_or(&[][..], Vec::as_slice) {
            if !out.contains(&child) {
                out.push(child);
                self.dependents_of(child, out);
            }
        }
    }
}

/// `GameFormula` 1118 (0x45E): the respec cost multiplier's curve.
const RESPEC_COST_FORMULA: u32 = 1118;
/// `GameFormula` 1190 (0x4A6): the single-AMP respec scale.
const RESPEC_SINGLE_FORMULA: u32 = 1190;
/// `AbilityBook.CodeEnumAMPRespecType`.
const RESPEC_FULL: u32 = 0;
const RESPEC_SECTION: u32 = 1;
const RESPEC_SINGLE: u32 = 2;

/// An x86 `cvttss2si` to 64 bits: out of range (or NaN) gives `i64::MIN`, where Rust's `as` saturates.
fn cvtt_i64(x: f32) -> i64 {
    if x.is_finite() && x.abs() < 9.223_372e18 { x as i64 } else { i64::MIN }
}

impl Units {
    /// `FUN_1403cdf50`: whether AMP `id` is committed in `spec` (false past 3). The pending list is searched too
    /// when `spec` is the current one and `exclude_pending` is false.
    pub(crate) fn amp_in_spec(&self, id: u32, spec: u8, exclude_pending: bool) -> bool {
        let a = self.abilities.borrow();
        let Some(list) = a.amps.get(usize::from(spec)) else { return false };
        if list.iter().any(|&x| u32::from(x) == id) {
            return true;
        }
        spec == a.spec && !exclude_pending && a.pending_amps.iter().any(|&x| u32::from(x) == id)
    }

    /// `FUN_1403cde70`: the `powerCost` of the current spec's committed AMPs in `category` (0: all of them).
    fn amp_power_in_category(&self, category: u32) -> i16 {
        let a = self.abilities.borrow();
        let Some(list) = a.amps.get(usize::from(a.spec)) else { return 0 };
        list.iter()
            .filter_map(|&id| a.amp_table.rows.get(&u32::from(id)))
            .filter(|r| category == 0 || r.category_id == category)
            .fold(0i16, |sum, r| sum.wrapping_add(r.power_cost as i16))
    }

    /// `FUN_1403d16c0`: the cost of an AMP respec of `kind` (`CodeEnumAMPRespecType`) on `id` (a category for
    /// `Section`, an AMP for `Single`). The player's level (unit `+0x38`, **PROVISIONAL**: read as the unit's
    /// level) feeds `GameFormula` 1118's curve.
    pub fn amp_respec_cost(&self, kind: u32, id: u32) -> u32 {
        if kind > RESPEC_SINGLE {
            return 0;
        }
        let f = self.formulas();
        let (f0, f1, f2) =
            (f.float(RESPEC_COST_FORMULA, 0, 0.117_692), f.float(RESPEC_COST_FORMULA, 1, -4.6), f.float(RESPEC_COST_FORMULA, 2, 4.0));
        let level = self.player().and_then(|p| self.get(p).map(|u| u.level)).unwrap_or(0);
        let curve = (level as f32 + f1).powf(f2) * f0 / (level.wrapping_sub(5) as f32);
        let mult = (cvtt_i64(curve) as u32 as i32).max(1);
        match kind {
            RESPEC_FULL => i32::from(self.amp_power_in_category(0)).wrapping_mul(mult) as u32,
            RESPEC_SECTION => {
                if !self.abilities.borrow().amp_table.categories.contains(&id) {
                    return 0;
                }
                i32::from(self.amp_power_in_category(id)).wrapping_mul(mult) as u32
            }
            _ => {
                let spec = self.current_spec();
                if !self.abilities.borrow().amp_table.rows.contains_key(&id) || !self.amp_in_spec(id, spec, true) {
                    return 0;
                }
                let g = f.float(RESPEC_SINGLE_FORMULA, 0, 1.1);
                let mut set = vec![id];
                self.abilities.borrow().amp_table.dependents_of(id, &mut set);
                let sum = set
                    .iter()
                    .filter(|&&x| self.abilities.borrow().amp_table.rows.contains_key(&x) && self.amp_in_spec(x, spec, true))
                    .fold(0i16, |sum, &x| sum.wrapping_add(self.abilities.borrow().amp_table.power_cost(x)));
                cvtt_i64(mult as f32 * g * f32::from(sum)) as u32
            }
        }
    }

    /// Whether a respec of `kind` on `id` is well formed: `kind` at most 2, a `Section`'s category and a `Single`'s
    /// AMP known (`FUN_140749330`).
    pub(crate) fn amp_respec_target_known(&self, kind: u32, id: u32) -> bool {
        let a = self.abilities.borrow();
        match kind {
            RESPEC_FULL => true,
            RESPEC_SECTION => a.amp_table.categories.contains(&id),
            RESPEC_SINGLE => a.amp_table.rows.contains_key(&id),
            _ => false,
        }
    }

    /// `FUN_1403d1610`: a respec with no cost only undoes the pending AMPs in scope (`FUN_1403d1440`) and fires
    /// `CharacterEldanAugmentationsUpdated`; one with a cost sends 0x0151 RespecAmps for the current spec.
    pub(crate) fn respec_amps(&self, kind: u32, id: u32) {
        if self.amp_respec_cost(kind, id) != 0 {
            self.push_request(ClientRequest::RespecAmps(RespecAmps {
                spec_index: self.current_spec(),
                respec_type: kind as u8,
                id,
            }));
            return;
        }
        let in_spec = kind == RESPEC_SINGLE && self.amp_in_spec(id, self.current_spec(), false);
        {
            let mut a = self.abilities.borrow_mut();
            let a = &mut *a;
            match kind {
                RESPEC_FULL => a.pending_amps.clear(),
                RESPEC_SECTION => {
                    let rows = &a.amp_table.rows;
                    a.pending_amps.retain(|&x| rows.get(&u32::from(x)).is_none_or(|r| r.category_id != id));
                }
                RESPEC_SINGLE if in_spec => {
                    let mut set = vec![id];
                    a.amp_table.dependents_of(id, &mut set);
                    a.pending_amps.retain(|&x| !set.contains(&u32::from(x)));
                }
                _ => {}
            }
        }
        self.fire("CharacterEldanAugmentationsUpdated", Vec::new());
    }

    /// The staged AMPs (`world + 0x6EB0`).
    pub fn pending_amps(&self) -> Vec<u16> {
        self.abilities.borrow().pending_amps.clone()
    }

    /// Replaces the staged AMPs; stands in for `AbilityBook.UpdateEldanAugmentationSpec` until it is built.
    pub fn set_pending_amps(&self, ids: Vec<u16>) {
        self.abilities.borrow_mut().pending_amps = ids;
    }
}
