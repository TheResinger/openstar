//! The local player's abilities and the cast requests built from them.
//!
//! The client keeps two containers: the active ability list `world + 0xA90` (`Spell4Base` ids by index,
//! filled by the `location == 4` item records of 0x025E CharacterInitialize and 0x0111 ItemAdd, emptied
//! by 0x014A AbilityItemRemove) and the Ability Book `world + 0xAA8` (each ability's tier per spec, from
//! 0x01A0 AbilityBook and 0x017B AbilityUpdate). A cast names the ability by its index in the list
//! (0x009A CastAbilitySlot, 0x04DB AbilityButton); the `Spell4` row it runs is the ability at its tier
//! in the current spec (`FUN_1405a4b80` -> `FUN_1403bad30`).
//!
//! The Limited Action Set edits the ability windows stage before committing them with 0x00B1
//! RequestActionSetChanges (`crate::action_set`) are kept here too:
//! - The staged tiers (`world + 0x1458`, `Spell4Base` id -> tier, in id order) and the staged available points
//!   (`world + 0x6DDC`, -1 when nothing is staged), from `AbilityBook.UpdateSpellTier` (`FUN_140748390`, the stager
//!   `FUN_1403bb340` and the cost delta `FUN_1403bb2b0`) and emptied by `ClearCachedLASUpdates` (`FUN_140748630`).
//!   0x0169 AbilityPoints moves the staged points by the change in the unspent points, clamped to `0..=total`.
//! - The pending AMPs (`world + 0x6EB0`), from `AbilityBook.UpdateEldanAugmentationSpec` (`FUN_1407495c0` ->
//!   `FUN_1403d1b10`), which keeps an AMP only when the spec with it passes the AMP spec validation
//!   (`FUN_1403d02a0`, [`Units::validate_amp_spec`]).
//!
//! **PROVISIONAL** in the staging:
//! - The path level a path ability's tier needs is taken as met ([`crate::ability_book::level_met`]).
//! - The player's override spells (`FUN_1403acd90`) are not modelled: the ability's tier-1 `Spell4` row stands for
//!   the player's spell.
//! - The Ability Book record's cost per tier (`+0x18`) is read from each tier's `Spell4.abilityPointCost`; a tier
//!   the ability does not have costs 0.
//! - In the AMP validation, the required-AMP check (`FUN_1403d5640`) is taken as set inclusion (every
//!   `eldanAugmentationIdRequired` among the spec's AMPs), and a rejected AMP removes the first pending entry equal
//!   to it (`FUN_140334370`'s position argument is lost in the decompile).
//! - In 0x00B1's staged tiers (`FUN_1403bb480`), the record's spell (`+4`) is read as the ability's `Spell4` row at
//!   the record's tier, and `FUN_1403d8c10(spell) == 0` is taken as true.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use openstar_wire::{
    AbilityButton, ActionSetTierRequest, AnyMessage, CastAbilitySlot, RequestActionSetChanges, RespecAmps, SetSpec, CommitAmpSpec,
};

use crate::ui_event::EventArg;
use crate::unit::{ClientRequest, Units};

/// `ItemLocation.location` of an ability record.
const ABILITY_LOCATION: u16 = 4;
/// `Item.CodeEnumItemUpdateReason.Gadget`: the ability added is the worn gadget's.
const GADGET_REASON: u8 = 27;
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
    /// The indices of `list` added for the reason [`GADGET_REASON`] (an entry's `+0x44`, read by its vtable `+0x70`).
    gadgets: HashSet<u16>,
    /// `world + 0xAA8`: tier per spec, by `Spell4Base` id.
    book: HashMap<u32, [u8; SPECS]>,
    /// The current spec (`world + 0x6DEC`, set by 0x0175 SpecChanged).
    pub(crate) spec: u8,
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
    /// `world + 0x6EC0`: a spec's `CodeEnumLimitedActionSetResult` from the last 0x0152 AmpRespecResult.
    pub(crate) amp_resets: BTreeMap<u8, u8>,
    /// `world + 0x6EB0` / `+0x6EB8`: the staged (uncommitted) AMPs of the current spec, from
    /// `AbilityBook.UpdateEldanAugmentationSpec`.
    pending_amps: Vec<u16>,
    /// `world + 0x6DF0` / `+0x6DF4`: the unlocked AMPs (`EldanAugmentation` ids), from 0x025E `unlocked_amp_ids`.
    unlocked_amps: Vec<u16>,
    /// `world + 0x1458`: the staged ability tiers by `Spell4Base` id.
    staged_tiers: BTreeMap<u32, u8>,
    /// `world + 0x6DDC`: the staged available points, `None` for the client's -1 (nothing staged).
    staged_points: Option<u32>,
    /// `EldanAugmentation.tbl` and `EldanAugmentationCategory.tbl`.
    amp_table: AmpTable,
    /// `world + 0x10C0`: whether each of the nine shortcut bars (`ActionSetLib.CodeEnumShortcutSet`) is shown,
    /// from 0x016C ActionBarShortcutBar and 0x016B ActionBarShortcutDynamic.
    shortcut_bars: [bool; SHORTCUT_BARS],
    /// `world + 0x149c`: the floating bar (7 or 8) the floating bar's keys press, the last one shown.
    floating_bar: Option<u8>,
}

impl Abilities {
    /// What an in-world 0x00AD wipes (`FUN_1403b6de0`, `spec/protocol/0x00AD-WorldEntryPrepare.md`): the active
    /// ability list (`FUN_1403b7f50`), the Ability Book (`FUN_1403baba0`) and the shortcut bars (`FUN_1403c2230`).
    /// The rest stays, above all the current spec and the unlocked AMPs: only 0x025E, which a world change does not
    /// repeat, and 0x0175 SpecChanged tell them.
    pub(crate) fn change_world(&mut self) {
        self.list.clear();
        self.gadgets.clear();
        self.book.clear();
        self.shortcut_bars = Default::default();
        self.floating_bar = None;
    }

    /// Shows or hides shortcut bar `bar`. The last of the bars 7 and 8 shown is the floating bar, and there is none once either
    /// is hidden.
    fn show_bar(&mut self, bar: u8, shown: bool) {
        self.shortcut_bars[usize::from(bar)] = shown;
        if matches!(bar, 7 | 8) {
            self.floating_bar = shown.then_some(bar);
        }
    }

    /// Drops the staged tiers (`world + 0x1458`) and points (`+0x6DDC`).
    fn clear_staged_tiers(&mut self) {
        self.staged_tiers.clear();
        self.staged_points = None;
    }

    fn add(&mut self, location: u16, slot: u32, spell4_base_id: u32, reason: u8) {
        if location == ABILITY_LOCATION {
            if let Ok(index) = u16::try_from(slot) {
                self.list.insert(index, spell4_base_id);
                if reason == GADGET_REASON {
                    self.gadgets.insert(index);
                } else {
                    self.gadgets.remove(&index);
                }
            }
        }
    }

    /// The shortcut `FUN_1403c1bf0` builds of an action set's entry: an ability (type 4) in the list as the gadget's is the
    /// gadget built-in.
    fn built_shortcut(&self, kind: u8, object_id: u32) -> (u8, u32) {
        const ABILITY: u8 = 4;
        let index = self.list.iter().find(|&(_, &id)| id == object_id).map(|(i, _)| i);
        if kind == ABILITY && object_id != 0 && index.is_some_and(|i| self.gadgets.contains(i)) {
            return (crate::pet::GAME_COMMAND as u8, crate::gc_bar::GADGET as u32);
        }
        (kind, object_id)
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
        if let AnyMessage::AbilityCharges(m) = msg {
            // It looks its ability up in the list.
            self.set_charges(m.spell4_base_id, m.charges);
            return true;
        }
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
                // `+0xe4` / `+0xe8`: the unlocked AMPs (`world + 0x6DF0` / `+0x6DF4`).
                a.unlocked_amps = m.words_e8.clone();
                // `+0xb0`: the reputations (`FUN_1403cab70`, `crate::reputation`).
                self.load_reputations(&m.record_b0.pairs);
                // `FUN_1403b5f80` -> `FUN_140724100`: every episode's state is computed (`crate::quest_log`).
                self.rebuild_episodes();
                // `+0x500`: the character's entitlements (`crate::entitlement`).
                self.load_character_entitlements(&m.records_500);
                // `+0xf0`: the supply satchel (world `+0x148`, `crate::tradeskill`).
                self.set_supply_satchel(&m.supply_satchel);
                for item in &m.items {
                    let r = &item.record;
                    a.add(r.location.location, r.location.slot, r.item_id, item.reason);
                    self.add_item_record(r);
                }
                // `spec/rules/ui-lifecycle.md`: its only source.
                self.fire("CharacterCreated", Vec::new());
            }
            AnyMessage::ItemAdd(m) => {
                a.add(m.item.location.location, m.item.location.slot, m.item.item_id, m.reason);
                self.item_added(&m.item, m.reason);
            }
            // FUN_1403b7e80: the location is not checked.
            AnyMessage::AbilityItemRemove(m) => {
                if let Ok(index) = u16::try_from(m.slot) {
                    a.list.remove(&index);
                    a.gadgets.remove(&index);
                }
            }
            // FUN_1403b92a0: updates in place, never clears.
            AnyMessage::AbilityBook(m) => {
                for e in &m.entries {
                    a.set_tier(e.spell4_base_id, e.spec_index, e.tier);
                }
                self.fire("AbilityBookChange", Vec::new());
            }
            // FUN_1403cd9e0: the staged tiers, points and AMPs. PROVISIONAL: its combat-log record 0x1f is not kept.
            AnyMessage::ActionSetCacheClear(_) => {
                a.clear_staged_tiers();
                a.pending_amps.clear();
                self.fire("AbilityBookChange", Vec::new());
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
                self.fire("AbilityBookChange", Vec::new());
            }
            // `0x1403f0eea`: on result 0 (Ok) FUN_1403cd930 changes the spec and drops what is staged. PROVISIONAL: its
            // combat-log record 0x20 is not kept.
            AnyMessage::SpecChanged(m) => {
                if m.result == 0 {
                    a.spec = m.spec_index;
                    a.clear_staged_tiers();
                    a.pending_amps.clear();
                }
                self.fire("SpecChanged", vec![EventArg::Int(i64::from(a.spec) + 1), EventArg::Int(m.result.into())]);
            }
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
                        let built = a.built_shortcut(e.shortcut_type, e.object_id);
                        a.action_sets.insert((m.action_set_index, slot), built);
                    }
                }
                if m.result != 1 {
                    self.fire("ActionSetError", vec![EventArg::Int(m.result.into())]);
                }
                a.clear_staged_tiers();
            }
            AnyMessage::ActionSet(_) => {}
            // FUN_1403b95c0: a staged count (`+0x6DDC`) moves by the change in the unspent points, clamped to
            // `0..=total` (`spec/protocol/0x0169-AbilityPoints.md`).
            AnyMessage::AbilityPoints(m) => {
                if let Some(staged) = a.staged_points {
                    let moved = i64::from(staged) + i64::from(m.available_points) - i64::from(a.points.0);
                    a.staged_points = Some(moved.clamp(0, i64::from(m.total_points)) as u32);
                }
                a.points = (m.available_points, m.total_points);
                self.fire("AbilityBookChange", Vec::new());
            }
            AnyMessage::AmpPowerUpdate(m) => a.amp_bonus = m.power_bonus,
            // FUN_1403d1c60: replaces the spec's list and clears the pending additions.
            AnyMessage::AmpList(m) if usize::from(m.spec_index) < SPECS => {
                a.amps[usize::from(m.spec_index)] = m.amp_ids.clone();
                a.pending_amps.clear();
                self.fire("CharacterEldanAugmentationsUpdated", Vec::new());
            }
            AnyMessage::AmpList(_) => {}
            // FUN_1403d1ce0: empties the listed specs; 0x01A3 brings what is left. The results are kept for
            // `AbilityBook.GetEldanAugmentationResetData` (`world + 0x6ec0`). **PROVISIONAL**: only the last message's.
            AnyMessage::AmpRespecResult(m) => {
                a.amp_resets = m.spec_indexes.iter().copied().zip(m.results.iter().copied()).collect();
                for &spec in &m.spec_indexes {
                    if let Some(list) = a.amps.get_mut(usize::from(spec)) {
                        list.clear();
                    }
                }
                a.pending_amps.clear();
                self.fire("CharacterEldanAugmentationsReset", Vec::new());
            }
            // FUN_1403b9920: a set id of 0 hides the bar, any other shows it with how many shortcuts it has; one without an
            // `ActionBarShortcutSet.tbl` row hides it and fires nothing (`spec/protocol/0x016C-ActionBarShortcutBar.md`).
            AnyMessage::ActionBarShortcutBar(m) if usize::from(m.bar_index) < SHORTCUT_BARS => {
                if m.shortcut_set_id == 0 {
                    self.bar_emptied(m.bar_index);
                }
                let count = self.pet_bar_from_set(m);
                let shown = m.shortcut_set_id != 0 && count.is_some();
                a.show_bar(m.bar_index, shown);
                if let Some(count) = count {
                    let args = vec![EventArg::Int(m.bar_index.into()), EventArg::Bool(shown), EventArg::Int(count as i64)];
                    self.fire("ShowActionBarShortcut", args);
                }
            }
            // FUN_1403b9c60: an empty list, or any zero object id, hides the bar.
            AnyMessage::ActionBarShortcutDynamic(m) if usize::from(m.bar_index) < SHORTCUT_BARS => {
                if m.object_ids.is_empty() {
                    self.bar_emptied(m.bar_index);
                }
                self.pet_bar_dynamic(m);
                let count = m.object_ids.len().min(12);
                if m.object_ids.iter().any(|&id| id == 0) {
                    a.show_bar(m.bar_index, false);
                } else {
                    a.show_bar(m.bar_index, count > 0);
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

    /// The bar the floating bar's keys press.
    pub(crate) fn floating_bar(&self) -> Option<u8> {
        self.abilities.borrow().floating_bar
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

    /// AMP power left (`FUN_1403cdd00`): the total less the `powerCost` of each AMP committed in the current spec and,
    /// unless `locked_in`, of each staged one (`world + 0x6EB0`).
    pub(crate) fn available_amp_power(&self, locked_in: bool) -> i16 {
        let total = self.total_amp_power();
        let a = self.abilities.borrow();
        let Some(amps) = a.amps.get(usize::from(a.spec)) else { return 0 };
        let staged = if locked_in { &[][..] } else { &a.pending_amps[..] };
        amps.iter().chain(staged).fold(total, |left, &id| left.wrapping_sub(a.amp_table.power_cost(u32::from(id))))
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

    /// Whether action set `spec` has the unlocked bit (bit 0 of `world + 0x1448[spec]`).
    pub(crate) fn spec_unlocked(&self, spec: u8) -> bool {
        self.abilities.borrow().set_flags.get(usize::from(spec)).is_some_and(|f| f & 1 != 0)
    }

    /// `FUN_1403cd800(spec)`: sends 0x0174 SetSpec, or fires `SpecChanged(spec + 1, eResult)` without sending for an
    /// index over 3 (1), the current spec (2), the controlled unit (`world + 0x6490`) in combat (3, no controlled
    /// unit passes), a set without the unlocked bit (5) or a restricted zone (6, `FUN_1403a11c0`: **PROVISIONAL**,
    /// taken as passed, as in `crate::action_set`). The spec changes only on 0x0175.
    pub(crate) fn request_spec(&self, spec: u8) {
        let code = if spec > 3 {
            1
        } else if spec == self.spec() {
            2
        } else if self.controlled_unit().and_then(|c| self.get(c)).is_some_and(|c| c.in_combat) {
            3
        } else if !self.spec_unlocked(spec) {
            5
        } else {
            self.push_request(ClientRequest::SetSpec(SetSpec { spec_index: spec }));
            return;
        };
        self.fire("SpecChanged", vec![EventArg::Int(i64::from(spec) + 1), EventArg::Int(code)]);
    }

    /// `FUN_1403d19a0`: with staged AMPs, sends 0x01A2 CommitAmpSpec with the current spec's committed AMPs followed
    /// by the staged ones, and empties the staged list. The committed list changes only on 0x01A3.
    pub(crate) fn commit_amps(&self) {
        let ids = {
            let mut a = self.abilities.borrow_mut();
            if a.pending_amps.is_empty() {
                return;
            }
            let mut ids = a.amps.get(usize::from(a.spec)).cloned().unwrap_or_default();
            ids.append(&mut a.pending_amps);
            ids
        };
        self.push_request(ClientRequest::CommitAmpSpec(CommitAmpSpec { amp_ids: ids }));
    }

    /// `NextSpec` / `PrevSpec` (`FUN_140748d40` / `FUN_140748dd0`): from the current spec, the next (or previous)
    /// unlocked one of the four, wrapping; with none, the current spec itself (so `SpecChanged(.., 2)`).
    pub(crate) fn step_spec(&self, forward: bool) -> u8 {
        let mut spec = self.spec();
        for _ in 0..4 {
            spec = match (forward, spec) {
                (true, 3) => 0,
                (true, s) => s + 1,
                (false, 0) => 3,
                (false, s) => s - 1,
            };
            if spec < 4 && self.spec_unlocked(spec) {
                break;
            }
        }
        spec
    }

    /// Remembers a cast of `spell4_id` as pending under the next client cast id (`DAT_140c1e71c`, counted up in
    /// `FUN_14053c500`), which is returned.
    pub(crate) fn new_own_cast(&self, spell4_id: u32, target_unit_id: u32) -> u32 {
        let client_cast_id = self.next_cast_id.get().wrapping_add(1);
        self.next_cast_id.set(client_cast_id);
        self.begin_own_cast(client_cast_id, spell4_id, target_unit_id);
        client_cast_id
    }

    /// A 0x009A CastAbilitySlot request for the ability at `index` on `target_unit_id` (0 for none), with
    /// the next client cast id (`DAT_140c1e71c`, counted up in `FUN_14053c500`). The cast is remembered
    /// as pending so the server's 0x07FD SpellStartOwn binds to it. None if there is no such ability.
    pub fn request_cast(&self, index: u16, target_unit_id: u32) -> Option<CastAbilitySlot> {
        let ability = self.ability(index)?;
        // PROVISIONAL: an ability whose Spell4 row is unknown is remembered with its base id, so its
        // cast still shows; the cast bar rules then find no spell and show none.
        let client_cast_id = self.new_own_cast(ability.spell4_id.unwrap_or(ability.spell4_base_id), target_unit_id);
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
    /// `classId` (row `+0x0c`): the class the AMP is for.
    pub class_id: u32,
    /// `item2IdUnlock` (row `+0x1c`): non-zero for an AMP the player must unlock (0x025E's unlocked AMPs).
    pub unlock_item_id: u32,
    /// `categoryTier` (row `+0x24`): 0, 1 or 2.
    pub category_tier: u32,
    /// `displayRow` (row `+0x04`).
    pub display_row: u32,
    /// `displayColumn` (row `+0x08`).
    pub display_column: u32,
    /// `spell4IdAugment` (row `+0x18`).
    pub spell4_id: u32,
}

/// One `EldanAugmentationCategory.tbl` row: the categories a tier-0 AMP's power counts toward and the power a
/// category's tier 2 and tier 3 AMPs need there (`FUN_1403d02a0`). A second category (`...Category01` non-zero)
/// makes it a hybrid one; no row of build 16042 has one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AmpCategory {
    /// `eldanAugmentationCategoryIdTier2Category00` / `...Category01` (row `+0x04` / `+0x08`).
    pub categories: [u32; 2],
    /// `tier2CostAmount00` / `tier2CostAmount01` (row `+0x0c` / `+0x10`).
    pub tier2_costs: [u32; 2],
    /// `tier3CostAmount00` / `tier3CostAmount01` (row `+0x14` / `+0x18`).
    pub tier3_costs: [u32; 2],
}

impl AmpCategory {
    fn hybrid(&self) -> bool {
        self.categories[1] != 0
    }
}

/// The AMP tables: `EldanAugmentation` rows by id, the `EldanAugmentationCategory` rows (`FUN_1401fd360`) and each
/// AMP's dependents (`FUN_14079b380`).
#[derive(Debug, Clone, Default)]
pub struct AmpTable {
    rows: HashMap<u32, AmpRow>,
    categories: HashMap<u32, AmpCategory>,
    dependents: HashMap<u32, Vec<u32>>,
    /// Each AMP's `localizedTextIdTitle` and `localizedTextIdTooltip` text.
    texts: HashMap<u32, (String, String)>,
    /// Each category's `localizedTextIdName` text.
    category_names: HashMap<u32, String>,
}

impl AmpTable {
    /// The table from its rows and the category ids, each category counting toward itself with no tier costs.
    pub fn new(rows: impl IntoIterator<Item = (u32, AmpRow)>, categories: impl IntoIterator<Item = u32>) -> AmpTable {
        let categories =
            categories.into_iter().map(|id| (id, AmpCategory { categories: [id, 0], ..Default::default() }));
        AmpTable::with_categories(rows, categories)
    }

    /// The table from its rows and the category rows. **PROVISIONAL**: the dependents map (`DAT_140c65a30 + 0x30`,
    /// read by `FUN_14079b380`) is taken to list, for each AMP, the AMPs whose `eldanAugmentationIdRequired` names
    /// it; the client's builder of that map was not traced.
    pub fn with_categories(
        rows: impl IntoIterator<Item = (u32, AmpRow)>,
        categories: impl IntoIterator<Item = (u32, AmpCategory)>,
    ) -> AmpTable {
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
        AmpTable { rows, categories: categories.into_iter().collect(), dependents, ..Default::default() }
    }

    /// The AMPs' title and tooltip texts and the categories' names, by id.
    pub fn with_texts(
        mut self,
        texts: impl IntoIterator<Item = (u32, (String, String))>,
        category_names: impl IntoIterator<Item = (u32, String)>,
    ) -> AmpTable {
        self.texts = texts.into_iter().collect();
        self.category_names = category_names.into_iter().collect();
        self
    }

    /// Whether the table has AMP `id`.
    pub(crate) fn has(&self, id: u32) -> bool {
        self.rows.contains_key(&id)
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

/// One category of `AbilityBook.GetEldanAugmentationData`'s `tCategories`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AmpCategoryData {
    /// `nId`.
    pub id: u32,
    /// `strName`.
    pub name: String,
    /// `fPowerInCategory`: the power the spec's AMPs put in the category.
    pub power: f32,
    /// `nHighestTierUnlocked` (1 to 3).
    pub highest_tier: u32,
    /// `tUnlockedCategories`: `nUnlockCategoryId`, `nTier2Amount`, `nTier3Amount` per tier-2 category.
    pub unlocks: Vec<(u32, u32, u32)>,
}

/// One AMP of `AbilityBook.GetEldanAugmentationData`'s `tAugments`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AmpData {
    /// `nId`.
    pub id: u32,
    /// `eEldanAvailability` (`AbilityBook.CodeEnumEldanAvailability`).
    pub availability: u32,
    /// `bIsCached`: staged and not committed in the spec.
    pub cached: bool,
    pub power_cost: u32,
    pub item_id_unlock: u32,
    /// `bUnlocked`: no unlock item, or the player has unlocked it.
    pub unlocked: bool,
    pub required_id: u32,
    /// `bRequiredOkay`: no required AMP, or it is in the spec.
    pub required_ok: bool,
    pub display_row: u32,
    pub display_column: u32,
    pub category_id: u32,
    /// `nCategoryTier`: the row's `categoryTier` plus one.
    pub category_tier: u32,
    pub spell4_id: u32,
    pub title: String,
    pub description: String,
}

/// `AbilityBook.CodeEnumEldanAvailability`.
pub mod eldan_availability {
    pub const UNAVAILABLE: u32 = 0;
    pub const INACCESSIBLE: u32 = 1;
    pub const INACTIVATED: u32 = 2;
    pub const ACTIVATED: u32 = 3;
}

/// The order `FUN_1403ce4a0` lists the categories in (its `{4, 2, 6, 1, 5, 3}`).
const AMP_CATEGORY_ORDER: [u32; 6] = [4, 2, 6, 1, 5, 3];

/// A category's running totals in `FUN_1403ce4a0` (its 0x30-byte record).
#[derive(Debug, Clone, Copy, Default)]
struct AmpCategoryTotals {
    /// `+0x08` / `+0x0c`: the power toward the tier 2 and tier 3 gates.
    tier_power: [f32; 2],
    /// `+0x10`: `fPowerInCategory`.
    power: f32,
    row: AmpCategory,
    /// `+0x2c`: the highest tier open (0 to 3).
    highest: u32,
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

    /// Whether AMP `id` is one the player has unlocked (`world + 0x6df4`, `FUN_14049d7b0`).
    pub(crate) fn amp_unlocked(&self, id: u32) -> bool {
        self.abilities.borrow().unlocked_amps.iter().any(|&x| u32::from(x) == id)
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
                if !self.abilities.borrow().amp_table.categories.contains_key(&id) {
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
            RESPEC_SECTION => a.amp_table.categories.contains_key(&id),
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

    /// Replaces the staged AMPs (`world + 0x6EB0`) without validating them.
    pub fn set_pending_amps(&self, ids: Vec<u16>) {
        self.abilities.borrow_mut().pending_amps = ids;
    }
}

/// `CodeEnumLimitedActionSetResult` values the AMP spec validation (`FUN_1403d02a0`) answers.
pub(crate) mod amp_result {
    pub const OK: u32 = 1;
    pub const UNKNOWN_CLASS_ID: u32 = 4;
    pub const NOT_ENOUGH_POWER: u32 = 31;
    pub const LOCKED_INLAID: u32 = 32;
    pub const LOCKED_CATEGORY_TIER: u32 = 33;
    pub const INVALID_SERIES: u32 = 34;
    pub const INVALID_ID: u32 = 35;
    pub const INVALID_CATEGORY_ID: u32 = 36;
    pub const INVALID_CATEGORY_TIER: u32 = 37;
}

/// `GameFormula` 942 (0x3AE): its `datafloat01` (row `+0x1c`) splits a hybrid category's AMP power between its two
/// categories.
const AMP_FORMULA: u32 = 942;
/// The class `FUN_1403d02a0` checks the AMPs against with no player unit.
const NO_PLAYER_CLASS: u32 = 0x17;
/// A staged tier at or past this is dropped (`FUN_1403bb340`, `FUN_1403bb480`).
const TIER_LIMIT: u8 = 10;

/// The Limited Action Set edits: staged tiers and AMPs, and the 0x00B1 commit.
impl Units {
    /// The record's cost of `tier` (`+0x18[tier]`): the tier's `Spell4.abilityPointCost` (`FUN_1403ba550`), 0 for a
    /// tier the ability does not have (**PROVISIONAL**).
    fn tier_point_cost(&self, base_id: u32, tier: u8) -> u32 {
        if tier == 0 {
            return 0;
        }
        self.spells.spell4_for(base_id, tier).and_then(|id| self.spells.get(id)).map_or(0, |s| s.ability_point_cost)
    }

    /// `FUN_1403bb2b0(record, a, b)`: the points moving from tier `a` to `b` gives back (negative: costs). Up from a
    /// non-zero tier costs tiers `a + 1 ..= b`; down refunds tiers `a`, `a - 1`, .. above `b`, never tier 1.
    fn tier_points_delta(&self, base_id: u32, a: u8, b: u8) -> i32 {
        if a < b && a != 0 && b > 1 {
            let cost = (a + 1..=b).fold(0u32, |sum, t| sum.wrapping_add(self.tier_point_cost(base_id, t)));
            (cost as i32).wrapping_neg()
        } else if b < a && a > 1 {
            let mut t = a;
            let mut refund = 0u32;
            while t > b && t > 1 {
                refund = refund.wrapping_add(self.tier_point_cost(base_id, t));
                t -= 1;
            }
            refund as i32
        } else {
            0
        }
    }

    /// Whether `EldanAugmentation.tbl` has AMP `id`.
    pub(crate) fn has_amp(&self, id: u32) -> bool {
        self.abilities.borrow().amp_table.has(id)
    }

    /// The staged tier of `base_id` (`world + 0x1458`), if any.
    pub fn staged_tier(&self, base_id: u32) -> Option<u8> {
        self.abilities.borrow().staged_tiers.get(&base_id).copied()
    }

    /// `FUN_1403bb340`: stages tier `new` of `base_id`, for a tier below 10 of an ability with a record in the
    /// current spec. Staging the record's own tier over a staged one removes the entry. The staged points start
    /// from the unspent ones and move by the cost delta, truncated to a signed byte; the sum is compared unsigned
    /// with the total, so one that goes below 0 wraps and is clamped to the total.
    pub(crate) fn stage_tier(&self, base_id: u32, new: u8) {
        if new >= TIER_LIMIT {
            return;
        }
        let Some(record) = crate::ability_book::record_tier(self, base_id) else { return };
        let old = {
            let mut a = self.abilities.borrow_mut();
            let old = a.staged_tiers.get(&base_id).copied();
            match old {
                Some(_) if new == record => {
                    a.staged_tiers.remove(&base_id);
                }
                _ => {
                    a.staged_tiers.insert(base_id, new);
                }
            }
            old.unwrap_or(record)
        };
        let delta = self.tier_points_delta(base_id, old, new) as i8;
        let mut a = self.abilities.borrow_mut();
        let staged = a.staged_points.unwrap_or(a.points.0);
        a.staged_points = Some(((staged as i32).wrapping_add(i32::from(delta)) as u32).min(a.points.1));
    }

    /// `FUN_140748390` past the LAS guard: `Some(false)` where the native answers `false`, `None` where it returns
    /// nothing.
    pub(crate) fn update_spell_tier(&self, base_id: u32, new: u8) -> Option<bool> {
        // FUN_1403acd90 on the tier-1 spell (override spells not modelled), then FUN_1404823c0: one of its
        // `Spell4.spell4TagId00..04` (descriptor `+0x198`) is 1, 2 or 7.
        let Some(spell) = self.spells.spell4_for(base_id, 1).and_then(|id| self.spells.get(id)) else {
            return Some(false);
        };
        if !spell.cooldown_reducible() || !crate::ability_book::known_in_current_spec(self, base_id) {
            return Some(false);
        }
        let Some(record) = crate::ability_book::record_tier(self, base_id) else {
            self.stage_tier(base_id, new);
            return None;
        };
        let cur = self.staged_tier(base_id).filter(|&t| t != 0).unwrap_or(record);
        if new == cur {
            return Some(false);
        }
        if new < cur {
            self.stage_tier(base_id, new);
            return None;
        }
        let tier_spell = self.spells.spell4_for(base_id, new);
        if base_id == 0 || !tier_spell.is_some_and(|s| crate::ability_book::level_met(self, s)) {
            return Some(false);
        }
        let mut avail = {
            let a = self.abilities.borrow();
            a.staged_points.unwrap_or(a.points.0)
        };
        if avail == 0 {
            return Some(false);
        }
        // As far up as the points reach.
        let mut target = new;
        for t in cur + 1..=new {
            let cost = self.tier_point_cost(base_id, t);
            if avail < cost {
                target = t - 1;
                break;
            }
            avail -= cost;
        }
        self.stage_tier(base_id, target);
        None
    }

    /// `FUN_140748630` past its guard: drops the staged tiers and points.
    pub(crate) fn clear_staged_tiers(&self) {
        self.abilities.borrow_mut().clear_staged_tiers();
    }

    /// The points `GameLib.GetAbilityPoints` answers: the staged count (`world + 0x6DDC`) while something is
    /// staged, else the unspent points (`+0x6DD8`).
    pub(crate) fn shown_ability_points(&self) -> u32 {
        let a = self.abilities.borrow();
        a.staged_points.unwrap_or(a.points.0)
    }

    /// `FUN_1403d1b10`: stages AMP `id` and validates the spec with it. On `Ok` (1) it stays and
    /// `CharacterEldanAugmentationsUpdated` fires; otherwise it is taken off again (the first pending entry equal
    /// to it, **PROVISIONAL**) and the validation's result is returned.
    pub(crate) fn update_amp_spec(&self, id: u16) -> u32 {
        self.abilities.borrow_mut().pending_amps.push(id);
        let result = self.validate_amp_spec();
        if result == amp_result::OK {
            self.fire("CharacterEldanAugmentationsUpdated", Vec::new());
            return result;
        }
        let mut a = self.abilities.borrow_mut();
        if let Some(i) = a.pending_amps.iter().position(|&x| x == id) {
            a.pending_amps.remove(i);
        }
        result
    }

    /// `FUN_1403d02a0`: the AMP spec validation over the current spec's committed AMPs followed by the pending ones,
    /// as a `CodeEnumLimitedActionSetResult`.
    /// `FUN_1403ce4a0(spec, out)`, `AbilityBook.GetEldanAugmentationData`'s tables for `spec` (0 to 3): the six
    /// categories in [`AMP_CATEGORY_ORDER`] and the player class's AMPs by id.
    pub(crate) fn eldan_augmentation_data(&self, spec: u8) -> (Vec<AmpCategoryData>, Vec<AmpData>) {
        use eldan_availability::*;
        let class = self.player().and_then(|p| self.get(p).map(|u| u.class_id)).unwrap_or(NO_PLAYER_CLASS);
        let f = self.formulas().float(AMP_FORMULA, 1, 0.5);
        let a = self.abilities.borrow();
        let table = &a.amp_table;
        let committed = a.amps.get(usize::from(spec)).map_or(&[][..], Vec::as_slice);
        let has = |list: &[u16], id: u32| list.iter().any(|&x| u32::from(x) == id);
        // In the spec: committed there, or staged when it is the current spec.
        let in_spec = |id: u32| has(committed, id) || (spec == a.spec && has(&a.pending_amps, id));
        let mut totals: BTreeMap<u32, AmpCategoryTotals> =
            table.categories.iter().map(|(&id, &row)| (id, AmpCategoryTotals { row, ..Default::default() })).collect();
        let mut ids: Vec<u32> = table.rows.iter().filter(|(_, r)| r.class_id == class).map(|(&id, _)| id).collect();
        ids.sort_unstable();
        let mut amps = Vec::with_capacity(ids.len());
        for id in ids {
            let row = table.rows[&id];
            let unlocked = row.unlock_item_id == 0 || has(&a.unlocked_amps, id);
            let active = in_spec(id);
            if active {
                // The AMP's power goes to its category's power categories: whole to a plain one, times
                // `GameFormula` 942 `datafloat01` to each of a hybrid one's, and to the tier gates from its tier on.
                if let Some(cat) = table.categories.get(&row.category_id) {
                    let cost = row.power_cost as f32;
                    let [c0, c1] = cat.categories;
                    let (targets, share, from): (&[u32], f32, u32) = if c1 == 0 {
                        (&[c0][..], cost, 1)
                    } else {
                        (&[c0, c1][..], cost * f, row.category_tier.max(1))
                    };
                    for &c in targets {
                        let t = totals.entry(c).or_default();
                        t.power += share;
                        for tier in from..3 {
                            t.tier_power[(tier - 1) as usize] += share;
                        }
                    }
                }
            }
            // An AMP without texts of its own has its spell's name and description (`0x1403ceb06`). PROVISIONAL: the
            // player's override spells (`FUN_1403acd90`) are not applied.
            let (mut title, mut description) = table.texts.get(&id).cloned().unwrap_or_default();
            if let Some(s) = self.spells.get(row.spell4_id) {
                if title.is_empty() {
                    title = self.spell_text(s.name_text_id).to_owned();
                }
                if description.is_empty() {
                    description = self.spell_text(s.description_text_id).to_owned();
                }
            }
            amps.push(AmpData {
                id,
                availability: if active { ACTIVATED } else if unlocked { INACCESSIBLE } else { UNAVAILABLE },
                cached: has(&a.pending_amps, id) && !has(committed, id),
                power_cost: row.power_cost,
                item_id_unlock: row.unlock_item_id,
                unlocked,
                required_id: row.required_id,
                required_ok: row.required_id == 0 || in_spec(row.required_id),
                display_row: row.display_row,
                display_column: row.display_column,
                category_id: row.category_id,
                category_tier: row.category_tier + 1,
                spell4_id: row.spell4_id,
                title: self.format_text(&title, &[]),
                description: self.format_text(&description, &[]),
            });
        }
        // Each category's highest open tier: 3, lowered for each of its tier-2 categories to 2 when that one's tier 3
        // power reaches the cost, 1 when its tier 2 power does, else 0 (and 0 for a category with no totals).
        let snapshot = totals.clone();
        for t in totals.values_mut() {
            let mut tier = 3;
            for i in 0..2 {
                if tier == 0 {
                    break;
                }
                let c = t.row.categories[i];
                if c == 0 {
                    continue;
                }
                tier = match snapshot.get(&c) {
                    None => 0,
                    Some(s) if (s.tier_power[1] as i64 as u32) >= t.row.tier3_costs[i] => tier.min(2),
                    Some(s) if (s.tier_power[0] as i64 as u32) >= t.row.tier2_costs[i] => tier.min(1),
                    Some(_) => 0,
                };
            }
            t.highest = tier;
        }
        // An unlocked AMP whose tier is open in its category can be activated.
        for amp in &mut amps {
            let highest = totals.get(&amp.category_id).map_or(0, |t| t.highest);
            if amp.availability == INACCESSIBLE && amp.category_tier - 1 <= highest {
                amp.availability = INACTIVATED;
            }
        }
        let categories = AMP_CATEGORY_ORDER
            .iter()
            .map(|&id| {
                let t = totals.get(&id).copied();
                let Some(t) = t else { return AmpCategoryData { highest_tier: 1, unlocks: vec![(0, 0, 0)], ..Default::default() } };
                let n = if t.row.categories[1] != 0 { 2 } else { 1 };
                AmpCategoryData {
                    id,
                    name: table.category_names.get(&id).cloned().unwrap_or_default(),
                    power: t.power,
                    highest_tier: t.highest + 1,
                    unlocks: (0..n).map(|i| (t.row.categories[i], t.row.tier2_costs[i], t.row.tier3_costs[i])).collect(),
                }
            })
            .collect();
        (categories, amps)
    }

    pub(crate) fn validate_amp_spec(&self) -> u32 {
        use amp_result::*;
        let total = i64::from(self.total_amp_power());
        let class = self.player().and_then(|p| self.get(p).map(|u| u.class_id)).unwrap_or(NO_PLAYER_CLASS);
        let f = self.formulas().float(AMP_FORMULA, 1, 0.5);
        let a = self.abilities.borrow();
        if a.pending_amps.is_empty() {
            return OK;
        }
        if total < 1 {
            return NOT_ENOUGH_POWER;
        }
        let table = &a.amp_table;
        let committed = a.amps.get(usize::from(a.spec)).map_or(&[][..], Vec::as_slice);
        // `spent` by the categories a tier-0 AMP counts toward; the rest by the AMP's own category.
        let mut spent: BTreeMap<u32, f32> = BTreeMap::new();
        let mut tier1: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        let mut tier2: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        let mut max_tier: BTreeMap<u32, u32> = BTreeMap::new();
        let mut required = BTreeSet::new();
        let mut present = BTreeSet::new();
        let mut sum = 0i64;
        for id in committed.iter().chain(&a.pending_amps).map(|&x| u32::from(x)) {
            let Some(row) = table.rows.get(&id) else { return INVALID_ID };
            sum += i64::from(row.power_cost);
            if sum > total {
                return NOT_ENOUGH_POWER;
            }
            if row.class_id != class {
                return UNKNOWN_CLASS_ID;
            }
            if row.unlock_item_id != 0 && !a.unlocked_amps.iter().any(|&x| u32::from(x) == id) {
                return LOCKED_INLAID;
            }
            let Some(cat) = table.categories.get(&row.category_id) else { return INVALID_CATEGORY_ID };
            let cost = row.power_cost as f32;
            match row.category_tier {
                0 if cat.hybrid() => {
                    *spent.entry(cat.categories[0]).or_default() += cost * f;
                    *spent.entry(cat.categories[1]).or_default() += cost * f;
                }
                0 => *spent.entry(cat.categories[0]).or_default() += cost,
                tier @ (1 | 2) => {
                    let set = if tier == 1 { &mut tier1 } else { &mut tier2 };
                    set.entry(row.category_id).or_default().insert(id);
                    let m = max_tier.entry(row.category_id).or_default();
                    *m = (*m).max(tier);
                }
                _ => return INVALID_CATEGORY_TIER,
            }
            if row.required_id != 0 {
                required.insert(row.required_id);
            }
            present.insert(id);
        }
        let spent_in = |spent: &BTreeMap<u32, f32>, c: u32| spent.get(&c).copied().unwrap_or(0.0);
        let empty = BTreeSet::new();
        // Each pass walks the categories with a tier 1 or 2 AMP in id order. A: hybrid categories' tier 2 gate, then
        // their tier 1 AMPs' power split between both categories.
        for &cat_id in max_tier.keys() {
            let Some(cat) = table.categories.get(&cat_id) else { return INVALID_ID };
            if !cat.hybrid() {
                continue;
            }
            let [c0, c1] = cat.categories;
            if spent_in(&spent, c0) < cat.tier2_costs[0] as f32 || spent_in(&spent, c1) < cat.tier2_costs[1] as f32 {
                return LOCKED_CATEGORY_TIER;
            }
            for amp in tier1.get(&cat_id).unwrap_or(&empty) {
                let Some(row) = table.rows.get(amp) else { return INVALID_ID };
                *spent.entry(c0).or_default() += row.power_cost as f32 * f;
                *spent.entry(c1).or_default() += row.power_cost as f32 * f;
            }
        }
        // B: the other categories' tier 2 gate, then their tier 1 AMPs at full cost.
        for &cat_id in max_tier.keys() {
            let Some(cat) = table.categories.get(&cat_id) else { return INVALID_CATEGORY_ID };
            if cat.hybrid() {
                continue;
            }
            let c0 = cat.categories[0];
            if spent_in(&spent, c0) < cat.tier2_costs[0] as f32 {
                return LOCKED_CATEGORY_TIER;
            }
            for amp in tier1.get(&cat_id).unwrap_or(&empty) {
                let Some(row) = table.rows.get(amp) else { return INVALID_ID };
                *spent.entry(c0).or_default() += row.power_cost as f32;
            }
        }
        // C: hybrid categories with a tier 2 AMP: the tier 3 gate, then their tier 2 AMPs split.
        for (&cat_id, _) in max_tier.iter().filter(|&(_, &t)| t == 2) {
            let Some(cat) = table.categories.get(&cat_id) else { return INVALID_CATEGORY_ID };
            if !cat.hybrid() {
                continue;
            }
            let [c0, c1] = cat.categories;
            if spent_in(&spent, c0) < cat.tier3_costs[0] as f32 || spent_in(&spent, c1) < cat.tier3_costs[1] as f32 {
                return LOCKED_CATEGORY_TIER;
            }
            for amp in tier2.get(&cat_id).unwrap_or(&empty) {
                let Some(row) = table.rows.get(amp) else { return INVALID_ID };
                *spent.entry(c0).or_default() += row.power_cost as f32 * f;
                *spent.entry(c1).or_default() += row.power_cost as f32 * f;
            }
        }
        // D: the other categories with a tier 2 AMP: the tier 3 gate.
        for (&cat_id, _) in max_tier.iter().filter(|&(_, &t)| t == 2) {
            let Some(cat) = table.categories.get(&cat_id) else { return INVALID_CATEGORY_ID };
            if !cat.hybrid() && spent_in(&spent, cat.categories[0]) < cat.tier3_costs[0] as f32 {
                return LOCKED_CATEGORY_TIER;
            }
        }
        // FUN_1403d5640: **PROVISIONAL**, every required AMP among the spec's.
        if required.is_subset(&present) { OK } else { INVALID_SERIES }
    }

    /// `FUN_1403bb480`'s 0x00B1 RequestActionSetChanges for `slots`: the current spec, the staged tiers of abilities
    /// whose current-spec record has a non-zero tier (below 10, the record's spell known), and the current spec's
    /// committed AMPs followed by the pending ones. **PROVISIONAL**: the record's spell (`+4`) is read as the
    /// ability's `Spell4` row at the record's tier, and `FUN_1403d8c10(spell) == 0` is taken as true.
    pub(crate) fn action_set_changes(&self, slots: Vec<u32>) -> RequestActionSetChanges {
        let staged: Vec<(u32, u8)> = self.abilities.borrow().staged_tiers.iter().map(|(&b, &t)| (b, t)).collect();
        let tiers = staged
            .into_iter()
            .filter(|&(base_id, tier)| {
                let record = crate::ability_book::record_tier(self, base_id).unwrap_or(0);
                base_id != 0 && record != 0 && tier < TIER_LIMIT && self.spells.spell4_for(base_id, record).is_some()
            })
            .map(|(spell4_base_id, tier)| ActionSetTierRequest { spell4_base_id, tier })
            .collect();
        let a = self.abilities.borrow();
        let committed = a.amps.get(usize::from(a.spec)).map_or(&[][..], Vec::as_slice);
        RequestActionSetChanges {
            slot_ids: slots,
            spec_index: a.spec,
            tiers,
            amp_ids: committed.iter().chain(&a.pending_amps).copied().collect(),
        }
    }

    /// Sends 0x00B1 for `slots` and clears the pending AMPs (`world + 0x6EB8 = 0`); the staged tiers stay.
    pub(crate) fn request_action_set_changes(&self, slots: Vec<u32>) {
        let msg = self.action_set_changes(slots);
        self.push_request(ClientRequest::RequestActionSetChanges(msg));
        self.abilities.borrow_mut().pending_amps.clear();
    }
}
