//! `Unit` (preloaded, `FUN_1406481d0`): the library table beside the `Game.Unit` class, with `Unit.is`,
//! `Unit.GetVitalTable` and the unit enums the addons index (`Unit.CodeEnumDisposition.Hostile`, ...).
//!
//! The enums are the client's own: the literal ones are set one by one in `FUN_1406481d0`; `CodeEnumCCState`,
//! `CodeEnumEliteness`, `CodeEnumRank`, `CodeEnumProperties` and `CodeEnumSpellMechanic` are filled in a loop over
//! `{ name, value }` arrays (`0x140c33250`, `0x140c35b90`, `0x140c37120`, `0x140c35160`, `0x140c33450`) and
//! `CodeEnumArchetype`, `CodeEnumRewardInfoType` and `CreatureRisk` by `FUN_1400f0490` over `0x140c33200`,
//! `0x140c31a20` and `0x140c33e40`. All read from the binary.

use mlua::{Lua, Table, Value};

use crate::apollo::set_enum;
use crate::module::ApiModule;
use crate::unit::{units, LuaUnit};

type Enum = (&'static str, &'static [(&'static str, i64)]);

/// The enums `FUN_1406481d0` sets on `Unit`, in its order.
const ENUMS: &[Enum] = &[
    ("CodeEnumDisposition", &[("Hostile", 0), ("Neutral", 1), ("Friendly", 2), ("Unknown", 3)]),
    (
        "CodeEnumCCState",
        &[
            ("Stun", 0),
            ("Sleep", 1),
            ("Root", 2),
            ("Disarm", 3),
            ("Silence", 4),
            ("Polymorph", 5),
            ("Fear", 6),
            ("Hold", 7),
            ("Knockdown", 8),
            ("Vulnerability", 9),
            ("VulnerabilityWithAct", 10),
            ("Disorient", 11),
            ("Disable", 12),
            ("Taunt", 13),
            ("DeTaunt", 14),
            ("Blind", 15),
            ("Knockback", 16),
            ("Pushback", 17),
            ("Pull", 18),
            ("PositionSwitch", 19),
            ("Tether", 20),
            ("Snare", 21),
            ("Interrupt", 22),
            ("Daze", 23),
            ("Subdue", 24),
            ("Grounded", 25),
            ("DisableCinematic", 26),
            ("AbilityRestriction", 27),
        ],
    ),
    ("CodeEnumCCStateStunVictimGameplay", &[("Forward", 1), ("Backward", 2), ("Left", 4), ("Right", 8)]),
    ("CodeEnumEliteness", &[("Solo", 0), ("Group", 1), ("SmallRaid", 2), ("LargeRaid", 3)]),
    (
        "CodeEnumRank",
        &[("Fodder", 0), ("Minion", 1), ("Standard", 2), ("Champion", 3), ("Superior", 4), ("Elite", 5)],
    ),
    ("CodeEnumCastBarType", &[("None", 0), ("Normal", 1), ("Telegraph_Backlash", 2), ("Telegraph_Evade", 3)]),
    ("CodeEnumProperties", PROPERTIES),
    (
        "CodeEnumLevelDifferentialAttribute",
        &[
            ("Grey", 1),
            ("Green", 2),
            ("Cyan", 3),
            ("Blue", 4),
            ("White", 5),
            ("Yellow", 6),
            ("Orange", 7),
            ("Red", 8),
            ("Magenta", 9),
        ],
    ),
    (
        "CodeEnumResourceConversionType",
        &[("Item2Item", 0), ("Item2Rep", 1), ("Prereq2Rep", 2), ("AccountCurrency2Rep", 3)],
    ),
    ("CodeEnumFlightPathType", &[("Local", 0), ("Transfer", 1)]),
    ("CodeEnumFaction", &[("DominionPlayer", 166), ("ExilesPlayer", 167)]),
    ("CodeEnumGender", &[("Male", 0), ("Female", 1), ("Uni", 2)]),
    ("CodeEnumDiminishingReturnState", &[("Linear", 0), ("SoftCap", 1), ("HardCap", 2)]),
    (
        "CodeEnumSpellMechanic",
        &[
            ("None", 0),
            ("Focus", 1),
            ("MedicCore", 2),
            ("Unused03", 3),
            ("SpellSurge", 4),
            ("Kinetic", 5),
            ("Volatility", 6),
        ],
    ),
    (
        "CodeEnumLootItemType",
        &[("StaticItem", 0), ("Cash", 2), ("VirtualItem", 6), ("AdventureSpell", 7), ("AccountItem", 8)],
    ),
    (
        "CodeEnumEUnitStatType",
        &[
            ("Resources0", 0),
            ("Resources1", 1),
            ("Resources2", 2),
            ("Resources3", 3),
            ("Resources4", 4),
            ("Resources5", 5),
            ("Resources6", 6),
            ("Resources7", 7),
            ("Resources8", 8),
            ("Resources9", 9),
            ("Resources10", 10),
        ],
    ),
    (
        "CodeEnumArchetype",
        &[("EliteShields", 12), ("Iconic", 23), ("Townie", 25), ("Guard", 30), ("EliteNoShields", 31)],
    ),
    (
        "CodeEnumRewardInfoType",
        &[
            ("Quest", 0),
            ("Challenge", 1),
            ("Explorer", 2),
            ("Scientist", 3),
            ("Soldier", 4),
            ("Settler", 5),
            ("PublicEvent", 6),
            ("Rival", 7),
            ("Friend", 8),
            ("ScientistSpell", 9),
            ("TSpell", 10),
            ("Contract", 11),
        ],
    ),
    ("CreatureRisk", &[("Minor", 1), ("Average", 2), ("Major", 3)]),
];

/// `Unit.CodeEnumProperties`: the 150 entries of the array at `0x140c35160` (the unit property ids, with gaps).
const PROPERTIES: &[(&str, i64)] = &[
    ("Strength", 0),
    ("Dexterity", 1),
    ("Technology", 2),
    ("Magic", 3),
    ("Wisdom", 4),
    ("BaseFocusPool", 5),
    ("RatingFocusRecovery", 6),
    ("BaseHealth", 7),
    ("HealthRegenMultiplier", 8),
    ("ResourceMax_0", 9),
    ("ResourceMax_1", 10),
    ("ResourceMax_2", 11),
    ("ResourceMax_3", 12),
    ("ResourceMax_4", 13),
    ("ResourceMax_5", 14),
    ("ResourceMax_6", 15),
    ("ResourceRegenMultiplier_0", 16),
    ("ResourceRegenMultiplier_1", 17),
    ("ResourceRegenMultiplier_2", 18),
    ("ResourceRegenMultiplier_3", 19),
    ("ResourceRegenMultiplier_4", 20),
    ("ResourceRegenMultiplier_5", 21),
    ("ResourceRegenMultiplier_6", 22),
    ("InterruptArmor_AfterCCRechargeTime", 23),
    ("InterruptArmor_AfterCCRechargeCount", 24),
    ("RatingLifesteal", 25),
    ("ResistPhysical", 26),
    ("ResistTech", 27),
    ("ResistMagic", 28),
    ("RatingMultiHitChance", 29),
    ("KillingSpreeOutOfCombatGracePeriodMS", 30),
    ("Rating_AvoidReduce", 32),
    ("Rating_AvoidIncrease", 33),
    ("Rating_CritChanceIncrease", 34),
    ("AssaultRating", 35),
    ("SupportRating", 36),
    ("RatingCriticalMitigation", 37),
    ("ResourceMax_7", 38),
    ("ResourceRegenMultiplier_7", 39),
    ("Stamina", 40),
    ("ShieldCapacityMax", 41),
    ("Armor", 42),
    ("Rating_CritChanceDecrease", 43),
    ("InterruptArmor_Threshold", 44),
    ("InterruptArmor_RechargeTime", 45),
    ("InterruptArmor_RechargeCount", 46),
    ("RatingCritSeverityIncrease", 47),
    ("PvPOffensiveRating", 48),
    ("PvPDefensiveRating", 49),
    ("ResourceMax_8", 50),
    ("ResourceRegenMultiplier_8", 51),
    ("ResourceMax_9", 52),
    ("ResourceRegenMultiplier_9", 53),
    ("ResourceMax_10", 54),
    ("ResourceRegenMultiplier_10", 55),
    ("RatingIntensity", 56),
    ("RatingVigor", 57),
    ("RatingGlanceChance", 58),
    ("RatingArmorPierce", 59),
    ("RatingMultiHitAmount", 60),
    ("RatingGlanceAmount", 61),
    ("RatingDamageReflectAmount", 62),
    ("RatingDamageReflectChance", 63),
    ("RatingCCResilience", 64),
    ("MoveSpeedMultiplier", 100),
    ("BaseAvoidChance", 101),
    ("BaseCritChance", 102),
    ("DamageMitigationPctOffset", 103),
    ("BaseAvoidReduceChance", 104),
    ("BaseAvoidCritChance", 105),
    ("StealthDetectionModifier", 106),
    ("BaseFocusRecoveryInCombat", 107),
    ("BaseFocusRecoveryOutofCombat", 108),
    ("SeeThroughStealth", 109),
    ("FrictionMax", 110),
    ("HealToShieldConversion", 111),
    ("BaseMultiHitAmount", 112),
    ("PvPXPMultiplier", 114),
    ("SpellMechanicEnergyRegenOrDecayMultiplier", 117),
    ("SpellMechanicEnergyDecayOverdriveMultiplier", 118),
    ("IgnoreArmorBase", 122),
    ("IgnoreShieldBase", 123),
    ("MaxThreatVsCreature", 124),
    ("BreathDecay", 125),
    ("CCPower", 126),
    ("CriticalHitSeverityMultiplier", 127),
    ("JumpHeight", 129),
    ("GravityMultiplier", 130),
    ("XpMultiplier", 131),
    ("ThreatMultiplier", 132),
    ("NPCSpellExecutionFreqMultiplier", 133),
    ("FallingDamageMultiplier", 134),
    ("FocusCostModifier", 135),
    ("CooldownReductionModifier", 136),
    ("BaseLifesteal", 137),
    ("DamageDealtMultiplierMelee", 138),
    ("DamageDealtMultiplierRanged", 139),
    ("DamageDealtMultiplierSpell", 140),
    ("DamageDealtMultiplierPhysical", 141),
    ("DamageDealtMultiplierTech", 142),
    ("DamageDealtMultiplierMagic", 143),
    ("DamageMitigationPctOffsetPhysical", 144),
    ("DamageMitigationPctOffsetTech", 145),
    ("DamageMitigationPctOffsetMagic", 146),
    ("BaseTenacity", 147),
    ("BaseHope", 148),
    ("BaseToughness", 149),
    ("DamageTakenOffsetPhysical", 150),
    ("DamageTakenOffsetTech", 151),
    ("DamageTakenOffsetMagic", 152),
    ("Heroism", 153),
    ("BaseMultiHitChance", 154),
    ("BaseDamageReflectAmount", 155),
    ("BaseDamageReflectChance", 156),
    ("BaseCriticalMitigation", 157),
    ("BaseIntensity", 158),
    ("DamageTakenMultiplierPhysical", 159),
    ("DamageTakenMultiplierTech", 160),
    ("DamageTakenMultiplierMagic", 161),
    ("HealingMultiplierOutgoing", 162),
    ("HealingMultiplierIncoming", 163),
    ("BaseGlanceChance", 164),
    ("CCDurationModifier", 165),
    ("PvPOffensePctOffset", 166),
    ("PvPDefensePctOffset", 167),
    ("RatingTenacity", 168),
    ("RatingHope", 169),
    ("RatingToughness", 170),
    ("KillSpreeCCVMulitplier", 171),
    ("FocusFinalMultiplier", 172),
    ("Menace", 173),
    ("ShieldMitigationMax", 175),
    ("ShieldRegenPct", 176),
    ("ShieldTickTime", 177),
    ("ShieldRebootTime", 178),
    ("ShieldDamageTypes", 179),
    ("SlowFallMultiplier", 180),
    ("PathXpMultiplier", 181),
    ("ScientistScanBotThoroughnessMultiplier", 182),
    ("ScientistScanBotScanTimeMultiplier", 183),
    ("ScientistScanBotRangeMultiplier", 184),
    ("ScientistScanBotHealthMultiplier", 185),
    ("ScientistScanBotHealthRegenMultiplier", 186),
    ("ScientistScanBotSpeedMultiplier", 187),
    ("SettlerImprovementTimeMultiplier", 188),
    ("CreatureScientistScanMultiplier", 189),
    ("ScientistScanBotCooldownMultiplier", 190),
    ("MountSpeedMultiplier", 191),
    ("BaseGlanceAmount", 195),
    ("BaseVigor", 196),
];

/// `Unit`. `GetVitalTable` reads the vital names of the attached [`Units`](crate::Units).
#[derive(Default)]
pub struct UnitLib;

impl ApiModule for UnitLib {
    fn name(&self) -> &'static str {
        "Unit"
    }

    /// `Unit` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // FUN_140662410: true for a userdata whose metatable is the registry's `Game.Unit`, false for anything else.
        t.set(
            "is",
            lua.create_function(|_, v: Value| Ok(v.as_userdata().is_some_and(|u| u.is::<LuaUnit>())))?,
        )?;
        // FUN_140660680: `{ [Vital.ID] = { strName = <localizedTextIdDisplayText> } }` for every `Vital.tbl` row.
        // PROVISIONAL: the client names a vital from the player's class resource instead when the resource object
        // at `world + 0x6d90` has one for it (`FUN_1406621f0` maps the vital to the resource), and in one game mode
        // (`+0x10c == 4`) gives vital 22, 23 or 24 (by GameFormula 0x363) text 0x899de; neither is modelled.
        t.set(
            "GetVitalTable",
            lua.create_function(|lua, ()| {
                let t = lua.create_table()?;
                if let Some(u) = units(lua) {
                    for (id, name) in u.vital_names() {
                        let e = lua.create_table()?;
                        e.set("strName", name.as_str())?;
                        t.raw_set(*id, e)?;
                    }
                }
                Ok(t)
            })?,
        )?;
        for (name, values) in ENUMS {
            set_enum(lua, &t, name, values)?;
        }
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_values_are_unique_per_enum() {
        for (name, values) in ENUMS {
            let mut seen = std::collections::HashSet::new();
            for (k, v) in *values {
                assert!(seen.insert(*v), "{name}.{k} repeats value {v}");
            }
        }
        assert_eq!(PROPERTIES.len(), 150);
    }
}
