//! The client's unit store ([`Units`]) built from the game data: the `GameFormula.tbl` rows the combat formulas read
//! and the `UnitProperty2.tbl` defaults new units start from. The world session feeds it the server's unit messages
//! (`Units::apply`) and the Lua `Unit` class reads it. `Spell4.tbl` and `Spell4Base.tbl` give the cast rules,
//! `Creature2.tbl` the creatures that tag openly, and with `CreatureLevel.tbl`, `Creature2ArcheType.tbl`,
//! `Creature2Difficulty.tbl`, `Creature2Tier.tbl` and `Creature2OverrideProperties.tbl` the base properties of each
//! creature (`spec/rules/creature-stats.md`).

use openstar_lua::openstar_rules::{CreatureStats, CreatureTables, Formulas, SpellCasts, UnitProperties};
use openstar_lua::{CurrencyData, CurrencyRow, Units};
use openstar_tables::format::{ColType, Tbl};
use openstar_vfs::FileSystem;

const GAME_FORMULA: &str = "ClientData://DB/GameFormula.tbl";
const UNIT_PROPERTY: &str = "ClientData://DB/UnitProperty2.tbl";
const SPELL4: &str = "ClientData://DB/Spell4.tbl";
const SPELL4_BASE: &str = "ClientData://DB/Spell4Base.tbl";
const CREATURE2: &str = "ClientData://DB/Creature2.tbl";
const CREATURE_LEVEL: &str = "ClientData://DB/CreatureLevel.tbl";
const ARCHETYPE: &str = "ClientData://DB/Creature2ArcheType.tbl";
const DIFFICULTY: &str = "ClientData://DB/Creature2Difficulty.tbl";
const TIER: &str = "ClientData://DB/Creature2Tier.tbl";
const OVERRIDES: &str = "ClientData://DB/Creature2OverrideProperties.tbl";
const CURRENCY_TYPE: &str = "ClientData://DB/CurrencyType.tbl";
const ACCOUNT_CURRENCY_TYPE: &str = "ClientData://DB/AccountCurrencyType.tbl";
const LANGUAGE: &str = "ClientDataEN://en-US.bin";

/// The creature stat tables, or `None` (with a warning) if one does not load.
fn creature_stats(fs: &FileSystem, creature: &Tbl) -> Option<CreatureStats> {
    let unit_property = table(fs, UNIT_PROPERTY)?;
    let creature_level = table(fs, CREATURE_LEVEL)?;
    let archetype = table(fs, ARCHETYPE)?;
    let difficulty = table(fs, DIFFICULTY)?;
    let tier = table(fs, TIER)?;
    let overrides = table(fs, OVERRIDES)?;
    CreatureStats::from_tbls(CreatureTables {
        unit_property: &unit_property,
        creature,
        creature_level: &creature_level,
        archetype: &archetype,
        difficulty: &difficulty,
        tier: &tier,
        overrides: &overrides,
    })
    .map_err(|e| log::warn!("creature stats: {e}"))
    .ok()
}

/// `Creature2.flags` bit for open tagging (`Unit:IsTagged` reads `creature def + 0x90 & 0x40000000`).
const OPEN_TAG: u32 = 0x4000_0000;

/// The `Creature2` rows that tag openly.
fn open_tag_creatures(t: &Tbl) -> Vec<u32> {
    let (Some(id), Some(flags)) = (t.column_index("ID"), t.column_index("flags")) else {
        log::warn!("{CREATURE2}: no ID / flags column");
        return Vec::new();
    };
    (0..t.row_count).filter(|&r| t.u32(r, flags) & OPEN_TAG != 0).map(|r| t.u32(r, id)).collect()
}

fn table(fs: &FileSystem, path: &str) -> Option<Tbl> {
    let bytes = fs.read(path).map_err(|e| log::warn!("{path}: {e}")).ok()?;
    Tbl::parse(bytes).map_err(|e| log::warn!("{path}: {e}")).ok()
}

/// The unit store for this game data. Without data (or with a table that does not load) the formulas fall back to
/// their built-in defaults and units start with every property zero.
pub fn load(fs: Option<&FileSystem>) -> Units {
    let formulas = fs
        .and_then(|fs| table(fs, GAME_FORMULA))
        .and_then(|t| Formulas::from_tbl(&t).map_err(|e| log::warn!("{GAME_FORMULA}: {e}")).ok())
        .unwrap_or_else(|| Formulas::from_rows([]));
    let defaults = fs
        .and_then(|fs| table(fs, UNIT_PROPERTY))
        .and_then(|t| UnitProperties::defaults(&t).map_err(|e| log::warn!("{UNIT_PROPERTY}: {e}")).ok())
        .unwrap_or_else(UnitProperties::zeroed);
    let spells = fs
        .and_then(|fs| Some((table(fs, SPELL4)?, table(fs, SPELL4_BASE)?)))
        .and_then(|(s, b)| SpellCasts::from_tbls(&s, &b).map_err(|e| log::warn!("{SPELL4}: {e}")).ok())
        .unwrap_or_default();
    let creature2 = fs.and_then(|fs| table(fs, CREATURE2));
    let open_tag = creature2.as_ref().map(open_tag_creatures).unwrap_or_default();
    let creatures = fs.zip(creature2.as_ref()).and_then(|(fs, c)| creature_stats(fs, c));
    log::info!(
        "unit store: {} spells' cast rules, {} open-tag creatures, creature stats {}",
        spells.len(),
        open_tag.len(),
        if creatures.is_some() { "loaded" } else { "missing" }
    );
    let units = Units::with_defaults(formulas, defaults).with_spells(spells).with_open_tag_creatures(open_tag);
    match creatures {
        Some(c) => units.with_creature_stats(c),
        None => units,
    }
}

/// A currency table's rows by `ID`: `localizedTextId`, `iconName` and, where the table has it, `capAmount`.
fn currency_rows(t: &Tbl, path: &str) -> std::collections::HashMap<u32, CurrencyRow> {
    let col = |name: &str| t.column_index(name);
    let (Some(id), Some(text), Some(icon)) = (col("ID"), col("localizedTextId"), col("iconName")) else {
        log::warn!("{path}: no ID / localizedTextId / iconName column");
        return Default::default();
    };
    let cap = col("capAmount");
    (0..t.row_count)
        .map(|r| {
            let cap = cap.map_or(0, |c| match t.columns[c].ty {
                ColType::U64 => t.u64(r, c),
                _ => u64::from(t.u32(r, c)),
            });
            (t.u32(r, id), CurrencyRow { text_id: t.u32(r, text), icon: t.str(r, icon), cap })
        })
        .collect()
}

/// What the `Money` class reads of the game data: `CurrencyType.tbl`, `AccountCurrencyType.tbl` and the strings
/// they and the denominations name (`en-US.bin`). Empty without data.
pub fn currencies(fs: Option<&FileSystem>) -> CurrencyData {
    let Some(fs) = fs else { return CurrencyData::default() };
    let mut data = CurrencyData::default();
    if let Some(t) = table(fs, CURRENCY_TYPE) {
        data.currencies = currency_rows(&t, CURRENCY_TYPE);
    }
    if let Some(t) = table(fs, ACCOUNT_CURRENCY_TYPE) {
        data.account_currencies = currency_rows(&t, ACCOUNT_CURRENCY_TYPE);
    }
    match fs.read(LANGUAGE).map_err(|e| e.to_string()).and_then(|b| {
        openstar_vfs::ltex::LanguageFile::parse(&b).map_err(|e| e.to_string())
    }) {
        Ok(lang) => {
            for id in data.text_ids() {
                if let Some(s) = lang.get(id) {
                    data.texts.insert(id, s);
                }
            }
        }
        Err(e) => log::warn!("{LANGUAGE}: {e}"),
    }
    data
}
