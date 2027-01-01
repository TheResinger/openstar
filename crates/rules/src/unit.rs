//! What a formula reads from a unit: its `UnitProperty2` values, level, kind and vitals.
//!
//! The client keeps each property as a `(fBase, fValue)` pair at `unit + 0x5c0 + id * 8`; formulas read `fValue`
//! (`unit + 0x5c4 + id * 8`) through `FUN_140466a70`, which returns nothing for ids `>= 0xc5` (197). Players and
//! creatures read the same slots (`spec/rules/combat-formulas.md` §4.1).

use openstar_tables::format::Tbl;

use crate::{column, Error};

/// Number of property slots the client reads (`FUN_140466a70` bounds ids to `< 0xc5`).
pub const PROPERTY_COUNT: u32 = 197;

/// `UnitProperty2.tbl` ids the combat formulas read (`enumName` verbatim).
pub mod prop {
    pub const STRENGTH: u32 = 0;
    pub const DEXTERITY: u32 = 1;
    pub const TECHNOLOGY: u32 = 2;
    pub const MAGIC: u32 = 3;
    pub const WISDOM: u32 = 4;
    /// `BaseFocusPool`.
    pub const MAX_FOCUS: u32 = 5;
    pub const FOCUS_RECOVERY_RATING: u32 = 6;
    /// `BaseHealth`: the unit's maximum health (`GetMaxHealth`, `CUnit` vtable + 0x48 = `FUN_1404602d0`, reads
    /// `unit + 0x5fc`).
    pub const BASE_HEALTH: u32 = 7;
    /// `ResourceMax_0..10`: the maximum of class resource 0..10, as `FUN_140466360` reads them
    /// (`unit + 0x60c, 0x614, ..., 0x63c, 0x6f4, 0x754, 0x764, 0x774`).
    pub const RESOURCE_MAX: [u32; 11] = [9, 10, 11, 12, 13, 14, 15, 38, 50, 52, 54];
    pub const LIFESTEAL_RATING: u32 = 25;
    pub const RESIST_PHYSICAL: u32 = 26;
    pub const RESIST_TECH: u32 = 27;
    pub const RESIST_MAGIC: u32 = 28;
    pub const MULTI_HIT_RATING: u32 = 29;
    pub const STRIKETHROUGH_RATING: u32 = 32;
    pub const DEFLECT_RATING: u32 = 33;
    pub const CRIT_RATING: u32 = 34;
    pub const ASSAULT_RATING: u32 = 35;
    pub const SUPPORT_RATING: u32 = 36;
    pub const CRIT_MITIGATION_RATING: u32 = 37;
    pub const STAMINA: u32 = 40;
    /// `ShieldCapacityMax` (`GetShieldCapacityMax`, `CUnit` vtable + 0x78 = `FUN_140482420`, reads `unit + 0x70c`).
    pub const SHIELD_CAPACITY_MAX: u32 = 41;
    pub const ARMOR: u32 = 42;
    /// `InterruptArmor_Threshold`: the innate maximum interrupt armor, -1 for unbreakable (`unit + 0x724`).
    pub const INTERRUPT_ARMOR_THRESHOLD: u32 = 44;
    pub const DEFLECT_CRIT_RATING: u32 = 43;
    pub const CRIT_SEVERITY_RATING: u32 = 47;
    pub const PVP_OFFENSE_RATING: u32 = 48;
    pub const PVP_DEFENSE_RATING: u32 = 49;
    pub const INTENSITY_RATING: u32 = 56;
    pub const VIGOR_RATING: u32 = 57;
    pub const GLANCE_RATING: u32 = 58;
    pub const ARMOR_PIERCE_RATING: u32 = 59;
    pub const MULTI_HIT_SEVERITY_RATING: u32 = 60;
    pub const GLANCE_MITIGATION_RATING: u32 = 61;
    pub const REFLECT_AMOUNT_RATING: u32 = 62;
    pub const REFLECT_CHANCE_RATING: u32 = 63;
    pub const CC_RESILIENCE_RATING: u32 = 64;
    pub const BASE_DEFLECT: u32 = 101;
    pub const BASE_CRIT: u32 = 102;
    pub const BASE_MITIGATION: u32 = 103;
    pub const BASE_STRIKETHROUGH: u32 = 104;
    pub const BASE_DEFLECT_CRIT: u32 = 105;
    /// `BaseFocusRecoveryInCombat`.
    pub const BASE_FOCUS_RECOVERY: u32 = 107;
    /// `BaseFocusRecoveryOutofCombat`.
    pub const BASE_FOCUS_RECOVERY_OUT_OF_COMBAT: u32 = 108;
    pub const BASE_MULTI_HIT_SEVERITY: u32 = 112;
    pub const BASE_ARMOR_PIERCE: u32 = 122;
    pub const IGNORE_SHIELD_BASE: u32 = 123;
    pub const CRIT_SEVERITY_MULTIPLIER: u32 = 127;
    pub const FOCUS_COST_MODIFIER: u32 = 135;
    pub const COOLDOWN_REDUCTION_MODIFIER: u32 = 136;
    pub const BASE_LIFESTEAL: u32 = 137;
    /// `DamageDealtMultiplier` for damage type 0 (Spell); types 1–3 follow (`FUN_140565600`: `damageType + 0x8c`).
    pub const DAMAGE_DEALT_MULTIPLIER_SPELL: u32 = 140;
    pub const BASE_MITIGATION_PHYSICAL: u32 = 144;
    pub const BASE_MITIGATION_TECH: u32 = 145;
    pub const BASE_MITIGATION_MAGIC: u32 = 146;
    pub const BASE_TENACITY: u32 = 147;
    pub const BASE_HOPE: u32 = 148;
    pub const BASE_TOUGHNESS: u32 = 149;
    pub const HEROISM: u32 = 153;
    pub const BASE_MULTI_HIT: u32 = 154;
    pub const BASE_REFLECT_AMOUNT: u32 = 155;
    pub const BASE_REFLECT_CHANCE: u32 = 156;
    pub const BASE_CRIT_MITIGATION: u32 = 157;
    pub const BASE_INTENSITY: u32 = 158;
    pub const BASE_GLANCE: u32 = 164;
    pub const CC_DURATION_MODIFIER: u32 = 165;
    /// `PvPOffensePctOffset`: added to both PvP outgoing multipliers (`FUN_140464600`, `FUN_140464750`).
    pub const PVP_OFFENSE_BONUS: u32 = 166;
    /// `PvPDefensePctOffset`: subtracted from the PvP damage-taken multiplier (`FUN_140464930`).
    pub const PVP_DEFENSE_BONUS: u32 = 167;
    pub const TENACITY_RATING: u32 = 168;
    pub const HOPE_RATING: u32 = 169;
    pub const TOUGHNESS_RATING: u32 = 170;
    pub const MENACE: u32 = 173;
    /// `ShieldMitigationMax`.
    pub const SHIELD_MITIGATION_MAX: u32 = 175;
    pub const SHIELD_REGEN_PCT: u32 = 176;
    /// `ShieldTickTime`, in ms.
    pub const SHIELD_TICK_TIME: u32 = 177;
    /// `ShieldRebootTime`, in ms.
    pub const SHIELD_REBOOT_TIME: u32 = 178;
    pub const BASE_GLANCE_MITIGATION: u32 = 195;
    pub const BASE_VIGOR: u32 = 196;
}

/// `unit_kind` values (`unit + 0x80`; `spec/rules/creature-presentation.md` §1.3) the combat formulas test.
pub mod kind {
    pub const NON_PLAYER: u32 = 0;
    pub const VEHICLE: u32 = 3;
    /// Carries who stands on it along.
    pub const PLATFORM: u32 = 11;
    /// A drop on the ground.
    pub const PINATA_LOOT: u32 = 18;
    pub const PLAYER: u32 = 20;
    pub const GHOST: u32 = 23;
    /// Stops a mover by its model's collision mesh, as a platform does, and carries nobody.
    pub const SIMPLE_COLLIDABLE: u32 = 32;
}

/// A unit as the combat formulas see it. Vitals are the client's integer getters (`vtable + 0x40..0x78`).
pub trait CombatUnit {
    /// `fValue` of property `id`, 0 for ids the client does not hold.
    fn prop(&self, id: u32) -> f32;
    /// The unit's level (`unit + 0x38`).
    fn level(&self) -> u32;
    /// The level it is scaled to, 0 when unscaled (`unit + 0x3c`).
    fn scaled_level(&self) -> u32 {
        0
    }
    /// `unit_kind` (`unit + 0x80`), see [`kind`].
    fn unit_kind(&self) -> u32;
    fn health(&self) -> u32 {
        0
    }
    fn max_health(&self) -> u32 {
        0
    }
    fn shield(&self) -> u32 {
        0
    }
    fn max_shield(&self) -> u32 {
        0
    }

    /// The level formulas use: the scaled level when set, else the level (`FUN_1403b5030`).
    fn effective_level(&self) -> u32 {
        match self.scaled_level() {
            0 => self.level(),
            l => l,
        }
    }
}

/// A unit's property values, starting from `UnitProperty2.defaultValue` as the client does for units without a
/// `Creature2` row (`FUN_1404584b0`), then overwritten by what the server sends.
#[derive(Debug, Clone, PartialEq)]
pub struct UnitProperties {
    values: Vec<f32>,
}

impl UnitProperties {
    /// All properties zero.
    pub fn zeroed() -> UnitProperties {
        UnitProperties { values: vec![0.0; PROPERTY_COUNT as usize] }
    }

    /// `defaultValue` of every row of a parsed `UnitProperty2.tbl`.
    pub fn defaults(tbl: &Tbl) -> Result<UnitProperties, Error> {
        let id = column(tbl, "ID")?;
        let default = column(tbl, "defaultValue")?;
        let mut p = UnitProperties::zeroed();
        for r in 0..tbl.row_count {
            p.set(tbl.u32(r, id), tbl.f32(r, default));
        }
        Ok(p)
    }

    pub fn get(&self, id: u32) -> f32 {
        self.values.get(id as usize).copied().unwrap_or(0.0)
    }

    /// Sets property `id`; ids the client does not hold are ignored.
    pub fn set(&mut self, id: u32, value: f32) {
        if let Some(v) = self.values.get_mut(id as usize) {
            *v = value;
        }
    }
}

impl Default for UnitProperties {
    fn default() -> Self {
        UnitProperties::zeroed()
    }
}
