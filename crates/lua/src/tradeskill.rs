//! The profession manager (world `+0x1698`) and the static tradeskill database (`DAT_140c65b90`, built by
//! `FUN_1405bcf90`) that `CraftingLib` reads. The write-up is `spec/rules/tradeskills.md`.
//!
//! **Static data.** One entry per `Tradeskill.tbl` row: its texts, `flags`, `maxAdditives` and axis names, and
//! its `TradeskillTier.tbl` rows by `tier` (1..10, `+0x20 + (tier - 1) * 0x30`), the highest being its max tier
//! (`+0xc`); the `TradeskillTalentTier.tbl` rows naming it, in table order (`+0x210`, at most 10). The schematics
//! are the `TradeskillSchematic2.tbl` rows the loader keeps (rows whose output or crit output costs a currency
//! other than Credits are left out, `spec/rules/tradeskills.md` §1.1), with each parent's children in table order
//! (`+0x90`). `TradeskillAchievementReward.tbl` maps a schematic to the achievement that rewards it.
//!
//! **Professions.**
//! - 0x0856 ProfessionsLoad (`spec/protocol/0x0856-TradeskillState.md`) replaces every profession. Each takes its
//!   XP, the active bit (`flags & 1`), talent points and picks; its tier is the highest tier whose `requiredXp`
//!   the XP reaches. The profession learns the auto-learn schematics (`flags & 1`) of its tradeskill up to that
//!   tier, then the listed schematic ids are appended (no de-duplication), and the coordinates are kept per
//!   schematic. The relearn cooldown ends `relearn_cooldown_seconds` from now (none for 0).
//! - 0x0860 ProfessionUpdate creates the profession when missing, takes the record and on a tier rise learns the
//!   new tiers' auto-learn schematics it does not know (`FUN_1405e5900`).
//! - 0x085F SchematicAddLearned stores the coordinate and learns the schematic (`CraftingSchematicLearned(idTradeskill,
//!   idSchematic)`); 0x085E SchematicRemoveLearned drops it (`ProfessionUpdated` on a match).
//! - 0x0861 TradeskillRelearnCooldown restarts or clears the cooldown and fires `ProfessionUpdated`.
//! - 0x0854 CraftingCurrentCraft installs the current craft (world `+0x1ad0..`) and fires `CraftingUpdateCurrent`;
//!   0x0853 CraftingFinish fires `CraftingSchematicComplete(idSchematic, bPass, nEarnedXP, arMaterialReturnedIds,
//!   idSchematicCrafted, idItemCrafted)` and clears it.
//! - The supply satchel (world `+0x148`, `spec/rules/tradeskills.md` §4): 0x025E CharacterInitialize's 512 counts,
//!   then 0x0199 SupplySatchelCount (`FUN_1403c0d70`) per material. Crafting counts a material over the
//!   inventory, the satchel, the bank and the shared realm bank (scan mask 0x406, `FUN_1403ac840`).
//!
//! **PROVISIONAL / not built:** the talent bonuses of 0x084C (`FUN_1405e6140` / `FUN_1405e6300`) are taken as
//! none: every multiplier is 1 and every additive bonus 0; `CraftingSchematicLearned`
//! is fired for every 0x085F (the learn path's own checks are not traced); `CraftingDiscoveryHotCold` is not
//! fired.

use std::collections::HashMap;

use mlua::{Lua, MultiValue, Table, UserDataMethods, Value};
use openstar_wire::AnyMessage;

use crate::ui_event::EventArg;
use crate::unit::Units;

/// A `TradeskillTier.tbl` row (`entry + 0x20 + (tier - 1) * 0x30`).
#[derive(Debug, Clone, Copy, Default)]
pub struct TierRow {
    /// `requiredXp` (`+0x00`).
    pub required_xp: u32,
    /// `learnXp` (`+0x04`).
    pub learn_xp: u32,
    /// `craftXp` (`+0x08`).
    pub craft_xp: u32,
    /// `failXp` (`+0x0c`).
    pub fail_xp: u32,
    /// `maxAdditives` (`+0x1c`).
    pub max_additives: u32,
    /// `relearnCost` (`+0x28`, credits).
    pub relearn_cost: u64,
}

/// A `Tradeskill.tbl` row's static entry.
#[derive(Debug, Clone, Default)]
pub struct TradeskillDef {
    /// `localizedTextIdName` (`+0x04`) as text.
    pub name: String,
    /// `localizedTextIdDescription` (`+0x08`) as text.
    pub description: String,
    /// `flags` (`+0x10`): 1 hobby, 2 harvesting, 4 circuit board, 8 coordinate, 0x10 auto-learn.
    pub flags: u32,
    /// `achievementCategoryId` (`+0x14`): the tradeskill's group under the tradeskill achievement roots (5, 46).
    pub achievement_category: u32,
    /// `maxAdditives` (`+0x18`).
    pub max_additives: u32,
    /// `localizedTextIdAxisName00..03` (`+0x200`) as texts.
    pub axis_names: [String; 4],
    /// The tiers by `tier - 1`; the length is the max tier (`+0xc`). A tier without a row is all zeros.
    pub tiers: Vec<TierRow>,
    /// The `TradeskillTalentTier.tbl` rows naming this tradeskill, in table order (`+0x210`, at most 10).
    pub talent_tiers: Vec<u32>,
}

impl TradeskillDef {
    /// `FUN_1405a48c0(entry, tier)`: the `requiredXp` of `tier` clamped to the max tier; 0 for tier 0 or no tiers.
    pub fn tier_xp(&self, tier: u32) -> u32 {
        let tier = tier.min(self.tiers.len() as u32);
        if tier == 0 {
            return 0;
        }
        self.tiers[tier as usize - 1].required_xp
    }

    /// The row of `tier` when `1 <= tier <= max tier`.
    pub fn tier(&self, tier: u32) -> Option<&TierRow> {
        (tier != 0).then(|| self.tiers.get(tier as usize - 1)).flatten()
    }

    /// The highest tier whose `requiredXp` `xp` reaches (0 when none does).
    pub fn tier_for_xp(&self, xp: u32) -> u32 {
        self.tiers.iter().rposition(|t| t.required_xp <= xp).map_or(0, |i| i as u32 + 1)
    }
}

/// A `TradeskillSchematic2.tbl` row the loader kept.
#[derive(Debug, Clone, Copy, Default)]
pub struct SchematicRow {
    /// `tradeSkillId` (`+0x08`).
    pub tradeskill: u32,
    /// `item2IdOutput` (`+0x0c`).
    pub output: u32,
    /// `outputCount` (`+0x14`).
    pub output_count: u32,
    /// `tier` (`+0x1c`).
    pub tier: u32,
    /// `flags` (`+0x20`): 1 auto-learn, 2 discoverable, 4 one-use, 8 auto-craft.
    pub flags: u32,
    /// `item2IdMaterial00..04` (`+0x24`).
    pub materials: [u32; 5],
    /// `materialCost00..04` (`+0x38`).
    pub costs: [u32; 5],
    /// `tradeskillSchematic2IdParent` (`+0x4c`).
    pub parent: u32,
    /// `vectorX` (`+0x50`).
    pub vector_x: f32,
    /// `vectorY` (`+0x54`).
    pub vector_y: f32,
    /// `radius` (`+0x58`).
    pub radius: f32,
    /// `maxAdditives` (`+0x6c`).
    pub max_additives: u32,
    /// `discoverableQuadrant` (`+0x70`).
    pub discoverable_quadrant: u32,
    /// `discoverableAngle` (`+0x78`).
    pub discoverable_angle: f32,
}

/// A `TradeskillTalentTier.tbl` row.
#[derive(Debug, Clone, Copy, Default)]
pub struct TalentTierRow {
    /// `pointsToUnlock` (`+0x08`).
    pub points_to_unlock: u32,
    /// `respecCost` (`+0x0c`).
    pub respec_cost: u32,
    /// `tradeSkillBonusId00..04` (`+0x10`).
    pub bonuses: [u32; 5],
}

/// What `CraftingLib.GetTradeskillTalents` reads of a `TradeskillBonus.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BonusRow {
    /// `iconPath` (`+0x10`).
    pub icon: String,
    /// `localizedTextIdName` (`+0x18`)'s text.
    pub name: String,
    /// `localizedTextIdTooltip` (`+0x1c`)'s text.
    pub tooltip: String,
}

/// The static tradeskill database.
#[derive(Debug, Clone, Default)]
pub struct TradeskillTables {
    pub tradeskills: HashMap<u32, TradeskillDef>,
    pub schematics: HashMap<u32, SchematicRow>,
    /// `localizedTextIdName` (`+0x04`) of the schematics that have one, as text.
    pub schematic_names: HashMap<u32, String>,
    /// Each parent schematic's children, in table order (`+0x90`).
    pub children: HashMap<u32, Vec<u32>>,
    /// The auto-learn schematics (`flags & 1`) of each tradeskill, in table order.
    pub auto_learn: HashMap<u32, Vec<u32>>,
    pub talent_tiers: HashMap<u32, TalentTierRow>,
    /// `TradeskillBonus.tbl` by id.
    pub bonuses: HashMap<u32, BonusRow>,
    /// `TradeskillAchievementReward.tbl`: schematic id -> `achievementId`.
    pub achievement_rewards: HashMap<u32, u32>,
    /// `TradeskillMaterial.tbl` in table order: `(ID, item2IdStatRevolution)`.
    pub materials: Vec<(u32, u32)>,
    /// `TradeskillMaterial.tbl`'s `tradeskillMaterialCategoryId` by material ID.
    pub material_categories: HashMap<u32, u32>,
    /// `TradeskillMaterialCategory.tbl`'s name texts by ID.
    pub material_category_names: HashMap<u32, String>,
    /// The one-use schematics (`flags & 4`) by their `item2IdMaterial00`, each list in table order (`+0xB0`,
    /// read by `FUN_1405be2c0`).
    pub one_use: HashMap<u32, Vec<u32>>,
    /// The schematic a `Spell4` teaches: `dataBits00` of its first effect, when that is of type 38.
    pub taught: HashMap<u32, u32>,
    /// `TradeskillAdditive.tbl` by id (`FUN_140243a00`).
    pub additives: HashMap<u32, AdditiveRow>,
    /// `TradeskillCatalyst.tbl` by id (`FUN_140244280`).
    pub catalysts: HashMap<u32, CatalystRow>,
}

/// A `TradeskillAdditive.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AdditiveRow {
    /// `tradeSkillId` (`+0x04`).
    pub tradeskill: u32,
    /// `tier` (`+0x08`).
    pub tier: u32,
    /// `vectorX` / `vectorY` (`+0x0c` / `+0x10`).
    pub vector: (f32, f32),
    /// `radius` (`+0x14`).
    pub radius: f32,
}

/// A `TradeskillCatalyst.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CatalystRow {
    /// `tradeSkillId` (`+0x04`).
    pub tradeskill: u32,
    /// `tier` (`+0x08`).
    pub tier: u32,
    /// `tradeskillCatalystEnum00..04` (`+0x0c`).
    pub kinds: [u32; 5],
}

impl TradeskillTables {
    /// Indexes the kept schematics, given in table order: the children of each parent and the auto-learn lists.
    pub fn index_schematics(&mut self, rows: impl IntoIterator<Item = (u32, SchematicRow)>) {
        for (id, row) in rows {
            if row.parent != 0 {
                self.children.entry(row.parent).or_default().push(id);
            }
            if row.flags & SCHEMATIC_AUTO_LEARN != 0 {
                self.auto_learn.entry(row.tradeskill).or_default().push(id);
            }
            if row.flags & SCHEMATIC_ONE_USE != 0 && row.materials[0] != 0 {
                self.one_use.entry(row.materials[0]).or_default().push(id);
            }
            self.schematics.insert(id, row);
        }
    }
}

/// Schematic `flags` bit 0: learned with the tier.
pub const SCHEMATIC_AUTO_LEARN: u32 = 1;
/// Schematic `flags` bit 1: found by experimenting.
pub const SCHEMATIC_DISCOVERABLE: u32 = 2;
/// Schematic `flags` bit 2: consumed when used.
pub const SCHEMATIC_ONE_USE: u32 = 4;
/// Schematic `flags` bit 3: crafted with one cast.
pub const SCHEMATIC_AUTO_CRAFT: u32 = 8;

/// One profession (`FUN_1405e7300`'s record).
#[derive(Debug, Clone, Default)]
pub struct Profession {
    /// `+0x08`.
    pub tradeskill: u32,
    /// `+0x0c`: the active bit.
    pub active: bool,
    /// `+0x10`: the record's `word3`, read as flags by `CraftingLib.GetAvailableProperties` (`FUN_14059c210`).
    pub flags: u32,
    pub xp: u32,
    pub tier: u32,
    pub talent_points: u32,
    pub talent_ids: [u32; 10],
    /// `+0x40`: the known schematics, in the order learned.
    pub known: Vec<u32>,
    /// `+0x58`: the coordinates of discovered schematics.
    pub coords: HashMap<u32, (f32, f32)>,
}

/// The current craft (world `+0x1ad0..`).
#[derive(Debug, Clone, Copy)]
pub struct CurrentCraft {
    /// `+0x1ad0`; 0 for none.
    pub schematic: u32,
    /// `+0x1ad4`.
    pub count: u32,
    /// `+0x1b00`.
    pub global_catalyst: u32,
    /// `+0x1b04..+0x1b18`: 0x0854's five `additive_ids`.
    pub used: [u32; 5],
    /// `+0x1b18`.
    pub additive_count: u32,
    /// `+0x1b1c`: 0x0854's `additive_list_count`, how many of `used` the catalyst picker reads.
    pub used_count: u32,
    /// `+0x1b20`, `+0x1b24`.
    pub vector: (f32, f32),
    /// `+0x1b28`.
    pub radius_multiplier: f32,
    /// `+0x1b30`.
    pub discovery_multiplier: f32,
}

impl Default for CurrentCraft {
    /// The record the completion handler restores (`0x1405e67f0..0x1405e681e`). **PROVISIONAL**: the factors are
    /// taken to default to 1.
    fn default() -> Self {
        CurrentCraft {
            schematic: 0,
            count: 0,
            global_catalyst: 0,
            used: [0; 5],
            additive_count: 0,
            used_count: 0,
            vector: (0.0, 0.0),
            radius_multiplier: 1.0,
            discovery_multiplier: 1.0,
        }
    }
}

/// The profession manager's state.
#[derive(Debug, Clone, Default)]
pub struct Professions {
    /// The professions, in the order created.
    pub list: Vec<Profession>,
    /// World `+0x1b38`: the clock (ms) the relearn cooldown ends at, while one runs (`+0x1b34`).
    pub relearn_end: Option<u32>,
    pub craft: CurrentCraft,
    /// World `+0x148`: the supply satchel's count per `TradeskillMaterial.tbl` id below 512 (empty until 0x025E).
    pub satchel: Vec<u16>,
}

impl Professions {
    pub fn get(&self, tradeskill: u32) -> Option<&Profession> {
        self.list.iter().find(|p| p.tradeskill == tradeskill)
    }
}

impl Units {
    /// The profession of `tradeskill`, if the server has sent one.
    pub fn profession(&self, tradeskill: u32) -> Option<Profession> {
        self.professions.borrow().get(tradeskill).cloned()
    }

    /// The current craft.
    pub fn current_craft(&self) -> CurrentCraft {
        self.professions.borrow().craft
    }

    pub(crate) fn tradeskill_tables(&self) -> &TradeskillTables {
        &self.crafting_tables.tradeskill
    }

    /// 0x025E CharacterInitialize's `supply_satchel` (`+0xf0`): 512 little-endian counts (world `+0x148`).
    pub(crate) fn set_supply_satchel(&self, bytes: &[u8; 1024]) {
        self.professions.borrow_mut().satchel =
            (0..512).map(|i| u16::from_le_bytes([bytes[2 * i], bytes[2 * i + 1]])).collect();
    }

    /// The supply satchel's count of `TradeskillMaterial.tbl` row `material` (world `+0x148`), 0 from 512 up.
    pub fn satchel_count(&self, material: u32) -> u32 {
        self.professions.borrow().satchel.get(material as usize).map_or(0, |&n| n.into())
    }

    /// An item's tradeskill material (its record's `+0x1c8`, `FUN_1404422f0`): the last `TradeskillMaterial.tbl`
    /// row below ID 512 whose `item2IdStatRevolution` is the item, 0 for none.
    pub fn material_of(&self, item_id: u32) -> u32 {
        let t = self.tradeskill_tables();
        let row = t.materials.iter().rfind(|&&(id, item)| id < 512 && item == item_id && item != 0);
        row.map_or(0, |&(id, _)| id)
    }

    /// Takes a profession record into `p`: XP, the active bit, talents and the tier the XP reaches.
    fn take_record(&self, p: &mut Profession, r: &openstar_wire::TradeskillRecord) {
        p.xp = r.xp;
        p.active = r.flags & 1 != 0;
        p.flags = r.word3;
        p.talent_points = r.talent_points;
        p.talent_ids = r.talent_ids;
        p.tier = self.tradeskill_tables().tradeskills.get(&r.tradeskill_id).map_or(0, |d| d.tier_for_xp(r.xp));
    }

    /// The auto-learn schematics of `tradeskill` up to `tier`.
    fn auto_learned(&self, tradeskill: u32, tier: u32) -> Vec<u32> {
        let t = self.tradeskill_tables();
        t.auto_learn
            .get(&tradeskill)
            .into_iter()
            .flatten()
            .copied()
            .filter(|id| t.schematics.get(id).is_some_and(|s| s.tier <= tier))
            .collect()
    }

    /// 0x0856, 0x0860, 0x085F, 0x085E, 0x0861, 0x0854, 0x0853 and 0x0199, else the next message handler.
    pub(crate) fn apply_tradeskill(&self, msg: &AnyMessage) -> bool {
        match msg {
            // FUN_1403c0d70: a material row below 512 takes the new count, a rise is told on the loot channel, and
            // `UpdateInventory` is asked for.
            AnyMessage::SupplySatchelCount(m) => {
                let id = usize::from(m.material_id);
                let row = self.tradeskill_tables().materials.iter().find(|&&(row, _)| row as usize == id).copied();
                if let Some((_, item)) = row.filter(|_| id < 512) {
                    let mut pr = self.professions.borrow_mut();
                    if pr.satchel.len() < 512 {
                        pr.satchel.resize(512, 0);
                    }
                    let before = std::mem::replace(&mut pr.satchel[id], m.count);
                    if m.count > before {
                        self.tell_material_gained(item, u32::from(m.count - before));
                    }
                    self.request_event(crate::ui_throttle::Throttled::UpdateInventory);
                }
                true
            }
            AnyMessage::ProfessionsLoad(m) => {
                let mut list = Vec::new();
                for r in &m.tradeskills {
                    let mut p = Profession { tradeskill: r.tradeskill_id, ..Profession::default() };
                    self.take_record(&mut p, r);
                    p.known = self.auto_learned(p.tradeskill, p.tier);
                    list.push(p);
                }
                // The listed schematics go to the profession of their tradeskill, appended as sent.
                let tables = self.tradeskill_tables();
                for id in &m.schematic_ids {
                    let Some(s) = tables.schematics.get(id) else { continue };
                    if let Some(p) = list.iter_mut().find(|p| p.tradeskill == s.tradeskill) {
                        p.known.push(*id);
                    }
                }
                for c in &m.coordinates {
                    let Some(s) = tables.schematics.get(&c.schematic_id) else { continue };
                    if let Some(p) = list.iter_mut().find(|p| p.tradeskill == s.tradeskill) {
                        p.coords.insert(c.schematic_id, (c.x, c.y));
                    }
                }
                let mut pr = self.professions.borrow_mut();
                pr.list = list;
                pr.relearn_end =
                    (m.relearn_cooldown_seconds != 0).then(|| self.clock().wrapping_add(m.relearn_cooldown_seconds * 1000));
                true
            }
            AnyMessage::ProfessionUpdate(m) => {
                let r = &m.record;
                let mut pr = self.professions.borrow_mut();
                let i = match pr.list.iter().position(|p| p.tradeskill == r.tradeskill_id) {
                    Some(i) => i,
                    None => {
                        pr.list.push(Profession { tradeskill: r.tradeskill_id, ..Profession::default() });
                        pr.list.len() - 1
                    }
                };
                let p = &mut pr.list[i];
                let old_tier = p.tier;
                self.take_record(p, r);
                if p.tier > old_tier {
                    // FUN_1405e5900: the new tiers' auto-learn schematics not yet known.
                    for id in self.auto_learned(p.tradeskill, p.tier) {
                        if !p.known.contains(&id) {
                            p.known.push(id);
                        }
                    }
                }
                true
            }
            AnyMessage::SchematicAddLearned(m) => {
                let tables = self.tradeskill_tables();
                if let Some(s) = tables.schematics.get(&m.schematic_id) {
                    let mut pr = self.professions.borrow_mut();
                    if let Some(p) = pr.list.iter_mut().find(|p| p.tradeskill == s.tradeskill) {
                        p.coords.insert(m.schematic_id, (m.x, m.y));
                    }
                    if let Some(p) = pr.list.iter_mut().find(|p| p.tradeskill == m.tradeskill_id) {
                        if !p.known.contains(&m.schematic_id) {
                            p.known.push(m.schematic_id);
                        }
                    }
                }
                self.fire(
                    "CraftingSchematicLearned",
                    vec![EventArg::Int(m.tradeskill_id.into()), EventArg::Int(m.schematic_id.into())],
                );
                true
            }
            AnyMessage::SchematicRemoveLearned(m) => {
                let mut pr = self.professions.borrow_mut();
                if let Some(s) = self.tradeskill_tables().schematics.get(&m.schematic_id) {
                    if let Some(p) = pr.list.iter_mut().find(|p| p.tradeskill == s.tradeskill) {
                        p.coords.remove(&m.schematic_id);
                    }
                }
                // FUN_1405e5ae0: the packet's tradeskill and schematic.
                let removed = pr.list.iter_mut().find(|p| p.tradeskill == m.tradeskill_id).is_some_and(|p| {
                    let before = p.known.len();
                    p.known.retain(|&id| id != m.schematic_id);
                    p.known.len() != before
                });
                drop(pr);
                if removed {
                    self.fire("ProfessionUpdated", vec![]);
                }
                true
            }
            AnyMessage::TradeskillRelearnCooldown(m) => {
                self.professions.borrow_mut().relearn_end =
                    (m.seconds != 0).then(|| self.clock().wrapping_add(m.seconds * 1000));
                self.fire("ProfessionUpdated", vec![]);
                true
            }
            AnyMessage::CraftingCurrentCraft(m) => {
                self.professions.borrow_mut().craft = CurrentCraft {
                    schematic: m.schematic_id.into(),
                    count: m.schematic_count,
                    global_catalyst: m.catalyst_item_id,
                    used: m.additive_ids,
                    additive_count: m.additive_count,
                    used_count: m.additive_list_count,
                    vector: (m.vector_x, m.vector_y),
                    radius_multiplier: m.radius_multiplier,
                    discovery_multiplier: m.discovery_multiplier,
                };
                self.fire("CraftingUpdateCurrent", vec![]);
                true
            }
            AnyMessage::CraftingFinish(m) => {
                let active = self.professions.borrow().craft.schematic;
                let returned = m.returned_item_ids.iter().filter(|&&id| id != 0).map(|&id| EventArg::Int(id.into()));
                self.fire(
                    "CraftingSchematicComplete",
                    vec![
                        EventArg::Int(active.into()),
                        EventArg::Bool(m.passed),
                        EventArg::Int(m.earned_xp.into()),
                        EventArg::List(returned.collect()),
                        EventArg::Int(m.crafted_schematic_id.into()),
                        EventArg::Int(m.crafted_item_id.into()),
                    ],
                );
                self.professions.borrow_mut().craft = CurrentCraft::default();
                true
            }
            other => self.apply_datacube(other),
        }
    }

    /// `FUN_1405e6ec0(tradeskill)`: the relearn cooldown in days an inactive profession of tier above 0 would
    /// start, `ceil(f0 * ln(tier + f1) + f3)` of `GameFormula` 1071 (4.2, 0.7 and -2.9 without the row).
    pub fn relearn_cooldown_days(&self, tradeskill: u32) -> i64 {
        let Some(p) = self.professions.borrow().get(tradeskill).cloned() else { return 0 };
        if p.active || p.tier == 0 {
            return 0;
        }
        let (f0, f1, f3) = match self.formulas().row(1071) {
            Some(r) => (r.floats[0], r.floats[1], r.floats[3]),
            None => (4.2, 0.7, -2.9),
        };
        (f0 * (p.tier as f32 + f1).ln() + f3).ceil() as i64
    }

    /// The count of item `item_id` in the containers of scan mask 0x406 (`FUN_1403ac840`, [`Units::item_count`]):
    /// the inventory (bit 2), the supply satchel (bits 0x42), the bank (4) and the shared realm bank (0x400, world
    /// `+0xe8`). An item counts its stack, 1 when that is 0.
    pub fn crafting_material_count(&self, item_id: u32) -> u32 {
        self.item_count(0x406, item_id)
    }
}

/// Reward property 25: how many of each material the supply satchel holds.
const SATCHEL_STACK_PROPERTY: u32 = 0x19;

/// `Unit:GetSupplySatchelItems`, added with the `Unit` methods (`crate::unit`).
pub(crate) fn add_satchel_methods<M: UserDataMethods<crate::unit::LuaUnit>>(m: &mut M) {
    m.add_method("GetSupplySatchelItems", |lua, this, args: MultiValue| {
        supply_satchel_items(lua, this.0, args.front())
    });
    // FUN_14065efc0: `{ { eTradeskillId } }`, the tradeskill `Creature2.tradeSkillIdTrainer` names, or for -1 every
    // one that is neither a hobby nor learned by itself, in id order (`spec/rules/tradeskills.md` §1.3).
    m.add_method("GetTrainerTradeskills", |lua, this, ()| {
        const EVERY: u32 = u32::MAX;
        const HOBBY_OR_AUTO_LEARN: u32 = 0x11;
        let list = lua.create_table()?;
        let Some(u) = crate::unit::units(lua) else { return Ok(list) };
        let mut taught: Vec<u32> = match u.creature_activation(this.0).tradeskill_trainer {
            0 => Vec::new(),
            EVERY => {
                let all = &u.tradeskill_tables().tradeskills;
                all.iter().filter(|(_, d)| d.flags & HOBBY_OR_AUTO_LEARN == 0).map(|(&id, _)| id).collect()
            }
            id => vec![id],
        };
        taught.sort_unstable();
        for id in taught {
            let t = lua.create_table()?;
            t.set("eTradeskillId", id)?;
            list.raw_push(t)?;
        }
        Ok(list)
    });
}

/// `FUN_14065d2f0`: the local player's materials of at least `min_count` (1 without one), a list per category under
/// the category's name, both in `TradeskillMaterial.tbl`'s order; empty for another unit.
fn supply_satchel_items(lua: &Lua, unit: u32, min_count: Option<&Value>) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(u) = crate::unit::units(lua) else { return Ok(out) };
    if u.player() != Some(unit) || u.get(unit).is_none() {
        return Ok(out);
    }
    let min_count = match min_count {
        None | Some(Value::Nil) => 1,
        Some(v) => crate::quest_log::number_arg(v),
    };
    let max_count = u.reward_property_int(SATCHEL_STACK_PROPERTY, 0);
    let items = crate::item::data(lua);
    let tables = u.tradeskill_tables();
    let mut list = lua.create_table()?;
    let mut category = 0;
    // A list is named when the next category starts, so one without a name is dropped, and category 0's rows stay
    // in the list of the category after them.
    let keep = |list: Table, category: u32| match tables.material_category_names.get(&category) {
        Some(name) => out.set(name.as_str(), list),
        None => Ok(()),
    };
    for &(id, item) in &tables.materials {
        let count = u.satchel_count(id);
        let material = u.material_of(item);
        if count < min_count || !items.items.contains_key(&item) || material == 0 {
            continue;
        }
        let row_category = tables.material_categories.get(&id).copied().unwrap_or(0);
        if category != 0 && category != row_category {
            keep(std::mem::replace(&mut list, lua.create_table()?), category)?;
        }
        let e = lua.create_table()?;
        // The drag's location: only the material ID's low byte fits.
        e.set("idLocation", i64::from(count << 16 | 0x600 | material & 0xff))?;
        e.set("itemMaterial", crate::item::LuaItem::Data(item))?;
        e.set("nCount", count)?;
        e.set("nMaxStackCount", max_count)?;
        list.raw_push(e)?;
        category = row_category;
    }
    keep(list, category)?;
    Ok(out)
}
