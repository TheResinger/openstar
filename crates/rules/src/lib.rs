//! The client's game rules, as `spec/rules/*.md` specifies them and `WildStar64.exe` executes them.
//!
//! Each module follows one rule spec and cites the client functions it mirrors. Only what the client itself computes
//! lives here (character-sheet stats, tooltip values, PvP multipliers); outcomes the server decides (hit rolls,
//! mitigation order, threat) reach the client resolved in messages and are not guessed at.
//!
//! - [`formula`]: `GameFormula.tbl`, the constants every formula reads.
//! - [`unit`]: the unit properties (`UnitProperty2.tbl`) a formula reads from a unit.
//! - [`cinematic`]: `spec/rules/cinematics.md`: the timeline of a scripted cinematic, its camera, bars, fades and texts.
//! - [`client_event`]: `spec/rules/phasing.md` §6: the skies the client shows for what happens to the
//!   player, death first.
//! - [`combat`]: `spec/rules/combat-formulas.md` §1–3 and §5: rating curves, secondary stats, Assault/Support Power,
//!   the power softcap and the PvP multipliers.
//! - [`creature`]: `spec/rules/creature-stats.md` §1: a creature's base properties from its level, archetype,
//!   difficulty and tier.
//! - [`cast`]: a cast's duration and whether it shows a cast bar (`spec/protocol/0x07FF-SpellStart.md`).
//! - [`buff`]: `spec/rules/spell-effects.md` §4: which targets of a cast get a buff, how long it lasts and which
//!   buff bar lists it.
//! - [`customization`]: `spec/rules/character-customization.md`: the looks and face sliders of the create screen, the
//!   code they are saved as and what they show.
//! - [`dash`]: `spec/rules/forced-movement.md` §3.4: the player's evade dash and the dash that breaks a knockdown.
//! - [`death`]: `spec/rules/creature-presentation.md` §5.1: which units die and the sequence of a death.
//! - [`highlight`]: `spec/rules/unit-highlight.md` §4: the flash on a unit that is hit and the pulse on one that can
//!   be used.
//! - [`item`]: `spec/rules/item-data.md` §6: an item's stats from its level, stat and budget rows and slot.
//! - [`cc_state`]: `spec/rules/spell-effects.md` §5.4: what a unit under crowd control may not do.
//! - [`cc_visual`]: `spec/protocol/0x087F-UnitCCStateSet.md`: the visual effects a crowd-control state shows.
//! - [`locomotion`]: `spec/rules/locomotion.md` §4–5: a moving unit's gear and the sequence it plays.
//! - [`missile`]: `spec/rules/spell-visuals-and-beams.md` §6: the missiles a spell launches, between which units,
//!   their flight's speed, arc, scale and pose weight, and their sounds (`spec/rules/audio.md` §8.7).
//! - [`movies`]: `spec/rules/movies.md`: when a movie's frame is due, where its picture goes, its audio track and volume,
//!   its subtitles, and the movies the client plays by itself.
//! - [`screen_effect`]: `spec/rules/full-screen-effects.md`: the overlays over the world, of low health and others, and
//!   the colour they and the player's death leave it.
//! - [`spell`]: `spec/rules/combat-formulas.md` §4: a `Spell4Effects` row's magnitude as the client's tooltip
//!   evaluator computes it.
//! - [`spell_visual`]: `spec/rules/spell-animation.md`: the model sequences and sounds a spell plays on its caster
//!   and targets, by weapon, and which of several sequences playing at once moves each bone.
//! - [`spline`]: `spec/rules/cinematics.md` §5: the paths of `Spline2.tbl` that cameras and units move along.
//! - [`stealth`]: `spec/rules/spell-effects.md` §9: how see-through a unit in stealth is.
//! - [`telegraph`]: `spec/rules/telegraphs.md`: the ground telegraphs a spell draws, their shapes, timing and colours.
//! - [`unit_sound`]: `spec/rules/audio.md` §8: what units sound like when they step, hit and are hit.
//! - [`vehicle`]: `spec/rules/vehicles.md`: the seats, poses, speeds and movement rules of what units ride.
//! - [`loot`]: `spec/rules/creature-presentation.md` §5.3: the loot on the ground, what it looks like and how it falls.
//!
//! No I/O: tables come in as parsed [`openstar_tables::format::Tbl`]s.

pub mod ability_queue;
pub mod buff;
pub mod cast;
pub mod cast_rules;
pub mod cc_state;
pub mod cc_visual;
pub mod character_creation;
pub mod cinematic;
pub mod client_event;
pub mod combat;
pub mod creature;
pub mod customization;
pub mod dash;
pub mod death;
pub mod emote;
pub mod faction;
pub mod formula;
pub mod global_cooldown;
pub mod highlight;
pub mod item;
pub mod locomotion;
pub mod loot;
pub mod missile;
pub mod movies;
pub mod screen_effect;
pub mod spell;
pub mod spell_visual;
pub mod spline;
pub mod stealth;
pub mod swim;
pub mod telegraph;
pub mod tooltip_data;
pub mod unit;
pub mod unit_sound;
pub mod vehicle;

pub use buff::{EffectTiming, EffectTimings};
pub use cast::{SpellCast, SpellCasts};
pub use cc_state::{CcFlags, CcHold};
pub use cc_visual::CcVisuals;
pub use creature::{CreatureStats, CreatureTables};
pub use customization::Customizations;
pub use faction::Factions;
pub use formula::{FormulaRow, Formulas};
pub use loot::LootTables;
pub use spell_visual::{BonePriorities, SequenceRemap, SpellVisuals};
pub use telegraph::Telegraphs;
pub use unit::{CombatUnit, UnitProperties};
pub use vehicle::{UnitVehicle, Vehicles};

/// A table the rules read is missing a column they need.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("table {table} has no column {column}")]
    MissingColumn { table: String, column: &'static str },
}

/// The index of `column` in `tbl`, or [`Error::MissingColumn`].
pub(crate) fn column(tbl: &openstar_tables::format::Tbl, column: &'static str) -> Result<usize, Error> {
    tbl.column_index(column).ok_or_else(|| Error::MissingColumn { table: tbl.name.clone(), column })
}
