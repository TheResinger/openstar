//! What a character can be customized with, as the create screen's actors compute it
//! (`spec/rules/character-customization.md`): the looks (face, hair, skin, colours, body type), the bones of the face
//! and their sliders, the code a look is saved as, and the lists a creation sends.
//!
//! [`Customizations`] is the tables, indexed as the client indexes them when it starts (`FUN_14001d450` the looks,
//! `FUN_14043f8c0` the bones). [`Figure`] is what one actor holds, and its methods are the actor's natives:
//!
//! | `Client.ScreenModelActor` | here |
//! |---|---|
//! | `SetLook` (`FUN_14004aad0`) | [`Figure::set_look`] |
//! | `GetLooks` (`FUN_14004ac30`) | [`Figure::looks`] |
//! | `GetLookIndexes` (`FUN_14004aca0`) | [`Figure::look_indexes`] |
//! | `SetBone` (`FUN_14004a960`) | [`Figure::set_bone`] |
//! | `GetBones` (`FUN_14004aa60`) | [`Figure::bones`] |
//! | `GetSliderCodes` (`FUN_14004b360`) | [`Figure::slider_codes`] |
//! | `SetBySliderCodes` (`FUN_14004b450`) | [`Figure::set_by_slider_codes`] |
//! | `GetPresetSliderCodes` (`FUN_14004bb50`) | [`Figure::preset_slider_codes`] |
//! | `SetFaction` (`FUN_14004b1d0`) | [`Figure::set_faction`] |
//!
//! What the figure is drawn with comes out of [`Figure::visuals`] (an item display per slot) and
//! [`Customizations::bone_changes`].

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{Read, Write};

use openstar_tables::format::Tbl;

use crate::{column, Error};

/// Race ids are below this and sexes below [`SEXES`] in the client's arrays (`FUN_1400323e0`).
const RACES: u32 = 0x11;
const SEXES: u32 = 3;
/// The class ids end here; as a class it stands for the actor's own, which the create screen never sets
/// (`FUN_14004b450`, `FUN_140030420`).
const NO_CLASS: u32 = 0x17;

/// `CharacterCustomization.flags`: the row is off.
const ROW_OFF: u32 = 1;
/// The row is on. A row with neither this nor [`ROW_OFF`] is left out too.
const ROW_ON: u32 = 2;
/// The row is no look: its label is a slider that picks the race.
const ROW_RACE: u32 = 4;

/// `CustomizationParameterMap.flags`: the slider does nothing to this bone (kind 2 in `FUN_14043f8c0`).
const MAP_INERT: u32 = 1;

/// `ItemSlot` ids end here (`FUN_140027380`, 0..0x48).
const ITEM_SLOTS: u32 = 0x48;

/// The tables a customization reads.
pub struct CustomizationTables<'a> {
    /// `CharacterCustomization.tbl`
    pub customization: &'a Tbl,
    /// `CharacterCustomizationLabel.tbl`
    pub label: &'a Tbl,
    /// `CharacterCustomizationSelection.tbl`
    pub selection: &'a Tbl,
    /// `CustomizationParameter.tbl`
    pub parameter: &'a Tbl,
    /// `CustomizationParameterMap.tbl`
    pub parameter_map: &'a Tbl,
    /// `CharacterCreationPreset.tbl`
    pub preset: &'a Tbl,
}

/// A `CharacterCustomization.tbl` row: `display` in `slot` for a figure that chose its conditions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LookRow {
    slot: u32,
    display: u32,
    /// The `faction2Id` of the first of its labels that has one; 0 for everybody's.
    faction: u32,
    /// (label, value); one with a 0 is no condition.
    conditions: [(u32, u32); 2],
}

impl LookRow {
    fn conditions(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.conditions.iter().copied().filter(|&(label, value)| label != 0 && value != 0)
    }

    fn is_active(&self, chosen: &BTreeMap<u32, u32>) -> bool {
        self.conditions().all(|(label, value)| chosen.get(&label) == Some(&value))
    }
}

/// A `CharacterCustomizationLabel.tbl` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Label {
    name: u32,
    faction: u32,
    display_index: u32,
}

/// What a slider moves of a bone, in the order of `CustomizationParameter.tbl`'s columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Scale(usize),
    Rotation(usize),
    Position(usize),
}

const PART_COLUMNS: [(&str, Part); 9] = [
    ("sclX", Part::Scale(0)),
    ("sclY", Part::Scale(1)),
    ("sclZ", Part::Scale(2)),
    ("rotX", Part::Rotation(0)),
    ("rotY", Part::Rotation(1)),
    ("rotZ", Part::Rotation(2)),
    ("posX", Part::Position(0)),
    ("posY", Part::Position(1)),
    ("posZ", Part::Position(2)),
];

/// One part of one bone that a slider moves (the 0x10-byte entries of `FUN_14043f8c0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BonePart {
    /// `ModelBone.tbl` id, the key bone id of the face's skeleton.
    bone: u32,
    order: u32,
    part: Part,
    inert: bool,
}

/// The sliders of a race and sex.
#[derive(Debug, Clone, Default)]
struct BoneSliders {
    /// Every part by `dataOrder`: the order of the values in a character's `bones` on the wire.
    wire: Vec<BonePart>,
    /// The parts of each slider, by `CustomizationParameter.tbl` id.
    by_parameter: BTreeMap<u32, Vec<BonePart>>,
}

/// A `CharacterCreationPreset.tbl` row.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Preset {
    race: u32,
    sex: u32,
    faction: u32,
    code: String,
}

/// The customization tables, indexed.
#[derive(Debug, Clone, Default)]
pub struct Customizations {
    /// By race and sex, in table order.
    rows: HashMap<(u32, u32), Vec<LookRow>>,
    /// The factions with rows of their own, and 0. The client keeps an index for each; another faction has none.
    factions: BTreeSet<u32>,
    labels: BTreeMap<u32, Label>,
    /// The labels that pick the race.
    race_sliders: BTreeSet<u32>,
    /// `CharacterCustomizationSelection.tbl`: (label, value).
    selections: BTreeSet<(u32, u32)>,
    /// `CustomizationParameter.tbl`: id to `localizedTextId`.
    parameters: BTreeMap<u32, u32>,
    bones: HashMap<(u32, u32), BoneSliders>,
    presets: Vec<Preset>,
}

impl Customizations {
    pub fn from_tables(t: &CustomizationTables) -> Result<Customizations, Error> {
        let mut out = Customizations { factions: BTreeSet::from([0]), ..Default::default() };

        let l = t.label;
        let (id, name) = (column(l, "ID")?, column(l, "localizedTextId")?);
        let (faction, index) = (column(l, "faction2Id")?, column(l, "displayIndex")?);
        for r in 0..l.row_count {
            let label = Label { name: l.u32(r, name), faction: l.u32(r, faction), display_index: l.u32(r, index) };
            out.labels.insert(l.u32(r, id), label);
        }

        let s = t.selection;
        let (label, value) = (column(s, "characterCustomizationLabelId")?, column(s, "value")?);
        out.selections = (0..s.row_count).map(|r| (s.u32(r, label), s.u32(r, value))).collect();

        let c = t.customization;
        let (race, sex) = (column(c, "raceId")?, column(c, "gender")?);
        let (slot, display) = (column(c, "itemSlotId")?, column(c, "itemDisplayId")?);
        let flags = column(c, "flags")?;
        let labels = [column(c, "characterCustomizationLabelId00")?, column(c, "characterCustomizationLabelId01")?];
        let values = [column(c, "value00")?, column(c, "value01")?];
        for r in 0..c.row_count {
            let on = c.u32(r, flags);
            if on & ROW_OFF != 0 || on & ROW_ON == 0 {
                continue;
            }
            let conditions = [0, 1].map(|i| (c.u32(r, labels[i]), c.u32(r, values[i])));
            if on & ROW_RACE != 0 {
                out.race_sliders.insert(conditions[0].0);
                continue;
            }
            let faction_of = |&(label, _): &(u32, u32)| out.labels.get(&label).map(|l| l.faction).filter(|&f| f != 0);
            let faction = conditions.iter().find_map(faction_of).unwrap_or(0);
            let row = LookRow { slot: c.u32(r, slot), display: c.u32(r, display), faction, conditions };
            out.factions.insert(faction);
            out.rows.entry((c.u32(r, race), c.u32(r, sex))).or_default().push(row);
        }

        let p = t.parameter;
        let (id, name) = (column(p, "ID")?, column(p, "localizedTextId")?);
        let mut columns = Vec::with_capacity(PART_COLUMNS.len());
        for (name, part) in PART_COLUMNS {
            columns.push((column(p, name)?, part));
        }
        // The parts of each parameter and their kind, the cell: 1, or 2 on the squint, which is not applied.
        let mut parts: HashMap<u32, Vec<(Part, u32)>> = HashMap::new();
        for r in 0..p.row_count {
            out.parameters.insert(p.u32(r, id), p.u32(r, name));
            let of_row = columns.iter().map(|&(c, part)| (part, p.u32(r, c))).filter(|&(_, kind)| kind != 0);
            parts.insert(p.u32(r, id), of_row.collect());
        }

        let m = t.parameter_map;
        let (race, sex) = (column(m, "raceId")?, column(m, "genderEnum")?);
        let (bone, parameter) = (column(m, "modelBoneId")?, column(m, "customizationParameterId")?);
        let (order, flags) = (column(m, "dataOrder")?, column(m, "flags")?);
        for r in 0..m.row_count {
            let id = m.u32(r, parameter);
            let sliders = out.bones.entry((m.u32(r, race), m.u32(r, sex))).or_default();
            for &(part, kind) in parts.get(&id).into_iter().flatten() {
                let inert = kind != 1 || m.u32(r, flags) & MAP_INERT != 0;
                let entry = BonePart { bone: m.u32(r, bone), order: m.u32(r, order), part, inert };
                sliders.wire.push(entry);
                sliders.by_parameter.entry(id).or_default().push(entry);
            }
        }
        for sliders in out.bones.values_mut() {
            // Each goes before the first of a greater order, which keeps the table's order among equals.
            sliders.wire.sort_by_key(|p| p.order);
        }

        let p = t.preset;
        let (race, sex) = (column(p, "raceId")?, column(p, "gender")?);
        let (faction, code) = (column(p, "faction2Id")?, column(p, "stringPreset")?);
        for r in 0..p.row_count {
            let (race, sex, faction) = (p.u32(r, race), p.u32(r, sex), p.u32(r, faction));
            out.presets.push(Preset { race, sex, faction, code: p.str(r, code) });
        }
        Ok(out)
    }

    /// The rows of a figure, `None` for one the client has no index for (`FUN_1400321c0`).
    fn rows(&self, race: u32, sex: u32, faction: u32) -> Option<impl Iterator<Item = &LookRow>> {
        let mut rows = self.rows.get(&(race, sex)).filter(|_| self.factions.contains(&faction))?.iter()
            .filter(move |r| r.faction == 0 || r.faction == faction).peekable();
        rows.peek()?;
        Some(rows)
    }

    /// The values each label of a figure offers, both ascending. Labels that no row asks for are not in it.
    fn offered(&self, race: u32, sex: u32, faction: u32) -> BTreeMap<u32, BTreeSet<u32>> {
        let mut out: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        for (label, value) in self.rows(race, sex, faction).into_iter().flatten().flat_map(LookRow::conditions) {
            out.entry(label).or_default().insert(value);
        }
        out
    }

    /// The slider that picks `race` for `faction` (0 for any), if a character can be of that race (`FUN_1400322e0`).
    pub fn race_slider(&self, race: u32, faction: u32) -> Option<u32> {
        let of_faction = |label: &u32| faction == 0 || self.labels.get(label).is_some_and(|l| l.faction == faction);
        self.race_sliders.iter().copied().find(|label| self.selections.contains(&(*label, race)) && of_faction(label))
    }

    /// The faction a race belongs to, by its race sliders: its own, or the lower id for the humans, who have both.
    /// For a figure whose faction is not known.
    pub fn faction_of(&self, race: u32) -> u32 {
        let sliders = self.race_sliders.iter().filter(|label| self.selections.contains(&(**label, race)));
        sliders.filter_map(|label| Some(self.labels.get(label)?.faction)).min().unwrap_or(0)
    }

    /// The races and sexes a character can have, ascending.
    pub fn figures(&self) -> Vec<(u32, u32)> {
        let known = self.rows.keys().copied().filter(|f| self.race_slider(f.0, 0).is_some());
        let mut out: Vec<(u32, u32)> = known.collect();
        out.sort_unstable();
        out
    }

    /// What `sliders` (parameter id, value) change of the face's bones, within the `limits` its model gives each
    /// (`FUN_14002fe90` with the costume's `+0x148`, `FUN_1401e3130`). A bone without limits, and so every one while
    /// the model is not loaded, does not change.
    pub fn bone_changes(
        &self, race: u32, sex: u32, sliders: &[(u32, f32)], limits: impl Fn(u32) -> Option<BoneLimits>,
    ) -> BoneChanges {
        let mut out = BoneChanges::new();
        let Some(of_figure) = self.bones.get(&(race, sex)) else { return out };
        for &(parameter, value) in sliders {
            for p in of_figure.by_parameter.get(&parameter).into_iter().flatten().filter(|p| !p.inert) {
                let Some(limits) = limits(p.bone) else { continue };
                out.entry(p.bone).or_default().set(p.part, limits.reach(p.part, value));
            }
        }
        out
    }

    /// The `bones` a creation sends (`0x025B`) for `changes`: every part a slider names, by `dataOrder`, 0 for the
    /// inert ones and for bones that do not change (costume `+0x140`, `FUN_1401e3580`).
    pub fn wire_bones(&self, race: u32, sex: u32, changes: &BoneChanges) -> Vec<f32> {
        let of_part = |p: &BonePart| match changes.get(&p.bone) {
            Some(change) if !p.inert => change.get(p.part),
            _ => 0.0,
        };
        self.bones.get(&(race, sex)).map(|s| s.wire.iter().map(of_part).collect()).unwrap_or_default()
    }

    /// What a character's `bones` change, read back from the wire (costume `+0x138`, `FUN_1401e2b30`): nothing when
    /// there are not as many as the race and sex has.
    pub fn bone_changes_from_wire(&self, race: u32, sex: u32, bones: &[f32]) -> BoneChanges {
        let mut out = BoneChanges::new();
        let Some(of_figure) = self.bones.get(&(race, sex)).filter(|s| s.wire.len() == bones.len()) else { return out };
        for (p, &value) in of_figure.wire.iter().zip(bones) {
            out.entry(p.bone).or_default().set(p.part, value);
        }
        out
    }
}

/// How far a face's model lets one of its bones be changed (`.m3` header slot `0x598`): the changes at slider -1 and 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneLimits {
    pub position: [[f32; 3]; 2],
    /// Radians.
    pub rotation: [[f32; 3]; 2],
    pub scale: [[f32; 3]; 2],
}

impl BoneLimits {
    /// The change of `part` with its slider at `value`: from none at 0 straight to the limit at each end
    /// (`FUN_1401e3130`). The value is not clamped.
    fn reach(&self, part: Part, value: f32) -> f32 {
        let side = usize::from(value >= 0.0);
        match part {
            // By way of the scale itself, as the client rounds it.
            Part::Scale(i) => 1.0 + (self.scale[side][i] - 1.0) * value.abs() - 1.0,
            Part::Rotation(i) => self.rotation[side][i] * value.abs(),
            Part::Position(i) => self.position[side][i] * value.abs(),
        }
    }
}

/// How a bone differs from the model's: added to a scale of 1, turned by and moved by, in the bone's own frame. `None`
/// where no slider reaches it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BoneChange {
    pub scale: Option<[f32; 3]>,
    /// Radians about x, y and z ([`BoneChange::quaternion`]).
    pub rotation: Option<[f32; 3]>,
    pub position: Option<[f32; 3]>,
}

/// The changes by `ModelBone.tbl` id.
pub type BoneChanges = BTreeMap<u32, BoneChange>;

impl BoneChange {
    fn set(&mut self, part: Part, value: f32) {
        let (of, i) = match part {
            Part::Scale(i) => (&mut self.scale, i),
            Part::Rotation(i) => (&mut self.rotation, i),
            Part::Position(i) => (&mut self.position, i),
        };
        of.get_or_insert([0.0; 3])[i] = value;
    }

    fn get(&self, part: Part) -> f32 {
        let (of, i) = match part {
            Part::Scale(i) => (self.scale, i),
            Part::Rotation(i) => (self.rotation, i),
            Part::Position(i) => (self.position, i),
        };
        of.map_or(0.0, |v| v[i])
    }

    /// The turn as `(x, y, z, w)` (`FUN_1401e2ee0`): about z, then x, then y. It goes on the bone's own, `bone * this`.
    pub fn quaternion(&self) -> Option<[f32; 4]> {
        let [(sx, cx), (sy, cy), (sz, cz)] = self.rotation?.map(|a| (a * 0.5).sin_cos());
        Some([
            cy * sx * cz + sy * cx * sz,
            sy * cx * cz - cy * sx * sz,
            cy * cx * sz - sy * sx * cz,
            cy * cx * cz + sy * sx * sz,
        ])
    }

    /// Whether it is no change at all.
    pub fn is_none(&self) -> bool {
        [self.scale, self.rotation, self.position].iter().flatten().flatten().all(|&v| v == 0.0)
    }
}

/// A look the figure can choose, as `GetLooks` lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookOption {
    /// `sliderId`: the `CharacterCustomizationLabel.tbl` id.
    pub slider_id: u32,
    /// `name`, as its `localizedTextId`.
    pub name: u32,
    /// `nDisplayIndex`: where the screen lists it.
    pub display_index: u32,
    /// `values`, from 1; `count` is how many.
    pub values: Vec<u32>,
    /// `valueIdx`: which of `values` is chosen, from 1.
    pub value_index: usize,
}

/// A slider of the face, as `GetBones` lists it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneOption {
    /// `sliderId`: its place among the figure's sliders, from 0.
    pub slider_id: usize,
    /// `name`, as its `localizedTextId`.
    pub name: u32,
    /// `value`, -1 to 1.
    pub value: f32,
}

/// The display a figure's looks put in an item slot, 0 to empty it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotDisplay {
    pub slot: u32,
    pub display: u32,
}

/// The races and classes a character can be created with (`FUN_14002e8d0`), which decide whether a code can be used.
#[derive(Debug, Clone, Default)]
pub struct Availability {
    /// By race and class: whether it can be used and the entitlement it needs, 0 for none.
    by_race_class: HashMap<(u32, u32), (bool, u32)>,
}

impl Availability {
    /// From `CharacterCreation.tbl`'s enabled rows. `entitlement` is how much of an account entitlement there is.
    pub fn from_table(
        creation: &Tbl, tables: &Customizations, entitlement: impl Fn(u32) -> u32,
    ) -> Result<Availability, Error> {
        let (class, race) = (column(creation, "classId")?, column(creation, "raceId")?);
        let (enabled, required) = (column(creation, "enabled")?, column(creation, "entitlementIdRequired")?);
        let mut out = Availability::default();
        for r in 0..creation.row_count {
            let race = creation.u32(r, race);
            if !creation.bool(r, enabled) || tables.race_slider(race, 0).is_none() {
                continue;
            }
            let entry = out.by_race_class.entry((race, creation.u32(r, class))).or_default();
            match creation.u32(r, required) {
                0 => entry.0 = true,
                id => *entry = (entry.0 || entitlement(id) != 0, id),
            }
        }
        Ok(out)
    }

    fn of(&self, race: u32, class: u32) -> (bool, u32) {
        let known = race < RACES && class < NO_CLASS;
        self.by_race_class.get(&(race, class)).copied().filter(|_| known).unwrap_or_default()
    }
}

/// Why a code gives nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CodeError {
    /// `SetBySliderCodes` returns nothing.
    #[error("not a slider code")]
    Invalid,
    /// It returns a table with `bUnsupportedVersion` alone.
    #[error("a slider code of another version")]
    UnsupportedVersion,
}

/// What `SetBySliderCodes` says of a code it could read. The flags are in its table only when set, and the entitlement
/// only when it is not 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CodeReport {
    /// `nRace`, `nGender` and `nFaction`: whom the code is for.
    pub race: u32,
    pub sex: u32,
    pub faction: u32,
    /// `bRaceUnavailable`, `bRaceDoesntMatch`, `bGenderDoesntMatch`, `bFactionDoesntMatch`.
    pub race_unavailable: bool,
    pub race_differs: bool,
    pub sex_differs: bool,
    pub faction_differs: bool,
    /// `nRequiredEntitlementId`
    pub required_entitlement: u32,
}

impl CodeReport {
    /// Whether the figure took the code's looks and bones; it takes none of a code that is not for it.
    pub fn applied(&self) -> bool {
        !(self.race_unavailable || self.race_differs || self.sex_differs || self.faction_differs)
    }
}

/// One actor's customization (the object at actor `+0x20`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Figure {
    race: u32,
    sex: u32,
    faction: u32,
    /// The chosen value of every label the figure's rows ask for, also of those with one value.
    chosen: BTreeMap<u32, u32>,
    /// The sliders: `CustomizationParameter.tbl` id and value, by id.
    bones: Vec<(u32, f32)>,
}

impl Figure {
    /// A figure with its first looks (`FUN_14002e510`, `FUN_140030e30`): the smallest value of every label, and every
    /// slider at 0. The actors begin with faction 0 and are told theirs after ([`Figure::set_faction`]).
    pub fn new(tables: &Customizations, race: u32, sex: u32, faction: u32) -> Figure {
        let known = race < RACES && sex < SEXES;
        let sliders = tables.bones.get(&(race, sex)).filter(|_| known);
        let bones = sliders.into_iter().flat_map(|s| s.by_parameter.keys()).map(|&id| (id, 0.0)).collect();
        let mut out = Figure { race, sex, faction, chosen: BTreeMap::new(), bones };
        out.reset_looks(tables);
        out
    }

    /// The figure of a character's `(label, value)` pairs. Pairs it does not know are left out.
    pub fn with_looks(
        tables: &Customizations, race: u32, sex: u32, faction: u32, looks: impl IntoIterator<Item = (u32, u32)>,
    ) -> Figure {
        let mut out = Figure::new(tables, race, sex, faction);
        for (label, value) in looks {
            out.set_look(tables, label, value);
        }
        out
    }

    pub fn race(&self) -> u32 {
        self.race
    }

    pub fn sex(&self) -> u32 {
        self.sex
    }

    pub fn faction(&self) -> u32 {
        self.faction
    }

    fn reset_looks(&mut self, tables: &Customizations) {
        let offered = tables.offered(self.race, self.sex, self.faction);
        self.chosen = offered.into_iter().filter_map(|(label, values)| Some((label, *values.first()?))).collect();
    }

    /// `SetFaction`: the looks are the first of the faction's again; the bones stay.
    pub fn set_faction(&mut self, tables: &Customizations, faction: u32) {
        self.faction = faction;
        self.reset_looks(tables);
    }

    /// The rows whose conditions the chosen looks meet, in table order.
    fn active<'t>(&self, tables: &'t Customizations) -> Vec<&'t LookRow> {
        let rows = tables.rows(self.race, self.sex, self.faction).into_iter().flatten();
        rows.filter(|r| r.is_active(&self.chosen)).collect()
    }

    /// `SetLook(sliderId, value)`: choose `value` for the label. Whether the figure changes by it, which is what the
    /// native returns: false for a label or value the figure is not offered, and for a choice that shows nothing new.
    /// No look rules another out: a row that depends on two labels shows with the values both have now.
    ///
    /// A label that picks the race does nothing: the client would turn the figure into that race if the actor's class can
    /// be of it (`FUN_14002eaf0`), but an actor has no class (`spec/rules/character-customization.md` §1.2).
    pub fn set_look(&mut self, tables: &Customizations, slider: u32, value: u32) -> bool {
        if tables.race_sliders.contains(&slider) {
            return false;
        }
        // The label's faction needs no look here: its rows have it.
        let offered = tables.offered(self.race, self.sex, self.faction);
        if !offered.get(&slider).is_some_and(|values| values.contains(&value)) {
            return false;
        }
        let before = self.active(tables);
        self.chosen.insert(slider, value);
        let after = self.active(tables);
        before.len() != after.len() || before.iter().zip(&after).any(|(a, b)| !std::ptr::eq(*a, *b))
    }

    /// `GetLooks()`: the labels with more than one value, by label id. `None` for a figure without looks, for which the
    /// native returns nothing.
    pub fn looks(&self, tables: &Customizations) -> Option<Vec<LookOption>> {
        let (race, sex, faction) = (self.race, self.sex, self.faction);
        let offered = tables.rows(race, sex, faction).map(|_| tables.offered(race, sex, faction))?;
        let mut out = Vec::new();
        for (slider_id, values) in offered {
            let Some(label) = tables.labels.get(&slider_id) else { continue };
            if values.len() < 2 || label.faction != 0 && label.faction != self.faction {
                continue;
            }
            let chosen = self.chosen.get(&slider_id);
            out.push(LookOption {
                slider_id,
                name: label.name,
                display_index: label.display_index,
                value_index: values.iter().position(|v| Some(v) == chosen).map_or(0, |i| i + 1),
                values: values.into_iter().collect(),
            });
        }
        Some(out)
    }

    /// `GetLookIndexes()`: the table of `[sliderId] = valueIdx`.
    pub fn look_indexes(&self, tables: &Customizations) -> Option<BTreeMap<u32, usize>> {
        Some(self.looks(tables)?.into_iter().map(|l| (l.slider_id, l.value_index)).collect())
    }

    /// `GetBones()`: the sliders of the face, by `CustomizationParameter.tbl` id.
    pub fn bones(&self, tables: &Customizations) -> Vec<BoneOption> {
        let option = |(slider_id, &(id, value)): (usize, &(u32, f32))| {
            Some(BoneOption { slider_id, name: *tables.parameters.get(&id)?, value })
        };
        self.bones.iter().enumerate().filter_map(option).collect()
    }

    /// `SetBone(sliderId, value)`: put the slider [`Figure::bones`] lists as `slider` at `value`, which is not clamped.
    /// False without such a slider. The native returns nothing either way.
    pub fn set_bone(&mut self, slider: usize, value: f32) -> bool {
        let Some(bone) = self.bones.get_mut(slider) else { return false };
        bone.1 = value;
        true
    }

    /// The sliders by `CustomizationParameter.tbl` id, for [`Customizations::bone_changes`].
    pub fn sliders(&self) -> &[(u32, f32)] {
        &self.bones
    }

    /// The `(label, value)` pairs a creation sends (`0x025B`'s labels and values, `FUN_140023e90`): the chosen value of
    /// every label, by label id, also of those with one value.
    pub fn chosen(&self) -> Vec<(u32, u32)> {
        self.chosen.iter().map(|(&label, &value)| (label, value)).collect()
    }

    /// The display each slot shows, by slot (`FUN_140031c90`): that of the active row with the most conditions, the
    /// first in the table of several. A slot the looks can fill but do not now has display 0.
    pub fn visuals(&self, tables: &Customizations) -> Vec<SlotDisplay> {
        let mut best: BTreeMap<u32, (usize, u32)> = BTreeMap::new();
        for row in tables.rows(self.race, self.sex, self.faction).into_iter().flatten() {
            let shown = best.entry(row.slot).or_default();
            // One more than its conditions, so that a row without any still beats an empty slot.
            let rank = row.conditions().count() + 1;
            if rank > shown.0 && row.is_active(&self.chosen) {
                *shown = (rank, row.display);
            }
        }
        let shown = best.into_iter().filter(|(slot, _)| *slot < ITEM_SLOTS);
        shown.map(|(slot, (_, display))| SlotDisplay { slot, display }).collect()
    }

    /// The random look of the screen's button (`Character:OnRandomizeCharacterLook`): a random value for every look, one
    /// after the other, the sliders left as they are. `pick(n)` picks one of `n`, from 0.
    pub fn randomize(&mut self, tables: &Customizations, mut pick: impl FnMut(usize) -> usize) {
        for look in self.looks(tables).unwrap_or_default() {
            if let Some(&value) = look.values.get(pick(look.values.len())) {
                self.set_look(tables, look.slider_id, value);
            }
        }
    }

    /// `GetSliderCodes()`: the code of the looks and of the sliders that are not at 0 (`FUN_1400300f0`).
    ///
    /// The client compresses it with zlib 1.2.8 at level 9; another compressor's bytes, and so the text, can differ.
    /// Both read either.
    pub fn slider_codes(&self) -> String {
        let sliders: Vec<(u32, f32)> = self.bones.iter().copied().filter(|b| b.1 != 0.0).collect();
        let mut out = Vec::new();
        let counts = [self.chosen.len() as u32, sliders.len() as u32];
        let header = [CODE_MAGIC, CODE_VERSION, self.race, self.sex, self.faction].into_iter().chain(counts);
        for word in header.chain(self.chosen.iter().flat_map(|(&label, &value)| [label, value])) {
            out.extend(word.to_le_bytes());
        }
        for (id, value) in sliders {
            out.extend(id.to_le_bytes());
            // To the int, then its low 16 bits.
            let steps = ((value * SLIDER_STEPS) as i32 as i16).max(-0x7fff);
            out.extend(steps.to_le_bytes());
        }
        let mut zlib = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        zlib.write_all(&out).and_then(|()| zlib.finish()).map(|z| base64(&z)).expect("written to memory")
    }

    /// `SetBySliderCodes(strCode, eClass)` (`FUN_140030420`): take the looks and sliders of `code`, if it is for this
    /// race, sex and faction and a character of the race can be of `class`. A look the figure does not have is left out
    /// and one the code does not have stays; the sliders the code does not have go to 0.
    pub fn set_by_slider_codes(
        &mut self, tables: &Customizations, code: &str, class: Option<u32>, available: &Availability,
    ) -> Result<CodeReport, CodeError> {
        let code = SliderCode::read(code)?;
        let (is_available, entitlement) = available.of(code.race, class.unwrap_or(NO_CLASS));
        let report = CodeReport {
            race: code.race,
            sex: code.sex,
            faction: code.faction,
            race_unavailable: !is_available,
            race_differs: code.race != self.race,
            sex_differs: code.sex != self.sex,
            faction_differs: code.faction != self.faction,
            required_entitlement: if is_available { 0 } else { entitlement },
        };
        if report.applied() {
            for (label, value) in code.looks {
                self.set_look(tables, label, value);
            }
            for bone in &mut self.bones {
                bone.1 = 0.0;
            }
            for (id, steps) in code.sliders {
                if let Some(bone) = self.bones.iter_mut().find(|b| b.0 == id) {
                    bone.1 = (f32::from(steps) / SLIDER_STEPS).clamp(-1.0, 1.0);
                }
            }
        }
        Ok(report)
    }

    /// `GetPresetSliderCodes()`: the codes of the screen's preset buttons, two for each race, sex and faction
    /// (`CharacterCreationPreset.tbl`, `FUN_1400307c0`).
    pub fn preset_slider_codes<'t>(&self, tables: &'t Customizations) -> Vec<&'t str> {
        let own = |p: &&Preset| (p.race, p.sex, p.faction) == (self.race, self.sex, self.faction);
        tables.presets.iter().filter(own).map(|p| p.code.as_str()).collect()
    }
}

/// The first word of a slider code and the version the client reads.
const CODE_MAGIC: u32 = 0xf00d;
const CODE_VERSION: u32 = 2;
/// Its header: seven words.
const CODE_HEADER: usize = 0x1c;
/// A code that inflates past this is not one (`FUN_14002daf0`).
const CODE_MAX: u64 = 0x10_0000;
/// A slider's 1 in a code.
const SLIDER_STEPS: f32 = 32767.0;

/// A code as read, before it is held against a figure.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SliderCode {
    race: u32,
    sex: u32,
    faction: u32,
    looks: Vec<(u32, u32)>,
    sliders: Vec<(u32, i16)>,
}

impl SliderCode {
    fn read(code: &str) -> Result<SliderCode, CodeError> {
        let packed = from_base64(code).ok_or(CodeError::Invalid)?;
        let mut b = Vec::new();
        let mut inflated = flate2::read::ZlibDecoder::new(&packed[..]).take(CODE_MAX + 1);
        inflated.read_to_end(&mut b).map_err(|_| CodeError::Invalid)?;
        let word = |at: usize| u32::from_le_bytes(b[at..at + 4].try_into().expect("four bytes"));
        if b.len() < CODE_HEADER || b.len() as u64 > CODE_MAX || word(0) != CODE_MAGIC {
            return Err(CodeError::Invalid);
        }
        if word(4) != CODE_VERSION {
            return Err(CodeError::UnsupportedVersion);
        }
        let (looks, sliders) = (word(20) as usize, word(24) as usize);
        if CODE_HEADER as u64 + looks as u64 * 8 + sliders as u64 * 6 != b.len() as u64 {
            return Err(CodeError::Invalid);
        }
        let at_sliders = CODE_HEADER + looks * 8;
        let slider = |i: usize| {
            let at = at_sliders + i * 6;
            (word(at), i16::from_le_bytes([b[at + 4], b[at + 5]]))
        };
        Ok(SliderCode {
            race: word(8),
            sex: word(12),
            faction: word(16),
            looks: (0..looks).map(|i| (word(CODE_HEADER + i * 8), word(CODE_HEADER + i * 8 + 4))).collect(),
            sliders: (0..sliders).map(slider).collect(),
        })
    }
}

/// `L"ABC..."` at `0x140b554b0`: the usual base64 alphabet.
const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `FUN_14002dcf0`
fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let word = group.iter().fold(0, |w, &b| w << 8 | u32::from(b)) << (8 * (3 - group.len()));
        for i in 0..4 {
            let digit = BASE64[(word >> (18 - 6 * i) & 0x3f) as usize];
            out.push(if i <= group.len() { digit as char } else { '=' });
        }
    }
    out
}

/// `FUN_14002e180`: whole groups of four, `=` for one or two of the last. `None` for anything else.
fn from_base64(text: &str) -> Option<Vec<u8>> {
    let units: Vec<u16> = text.encode_utf16().collect();
    if !units.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(units.len() / 4 * 3);
    let mut word = 0u32;
    for (i, &unit) in units.iter().enumerate() {
        word <<= 6;
        match BASE64.iter().position(|&c| u16::from(c) == unit) {
            Some(digit) => word |= digit as u32,
            // The one after the first `=` of two is not looked at.
            None if unit == u16::from(b'=') => {
                match units.len() - i {
                    1 => out.extend([(word >> 16) as u8, (word >> 8) as u8]),
                    2 => out.push((word >> 10) as u8),
                    _ => return None,
                }
                return Some(out);
            }
            None => return None,
        }
        if i % 4 == 3 {
            out.extend([(word >> 16) as u8, (word >> 8) as u8, word as u8]);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use openstar_tables::format::{Cell, ColType, Model};

    use super::*;

    fn tbl(name: &str, columns: &[&str], rows: &[&[u32]]) -> Tbl {
        let model = Model {
            name: name.into(),
            columns: columns.iter().map(|c| (c.to_string(), ColType::U32, 0)).collect(),
            record_size: columns.len() * 4,
            cells: rows.iter().flat_map(|r| r.iter().map(|&v| Cell::W(v))).collect(),
        };
        Tbl::parse(model.to_bytes()).unwrap()
    }

    /// The preset of `CharacterCreationPreset.tbl` row 10: a human woman of the Dominion with three sliders moved.
    const PRESET: &str = "eNrj/cDAwMTAwMAIxcuBmB2ImRkg4mxAzAKVA4mzArEAEHMCsRhUXAKIOYBYEsrnBeJ+R34g+b9eGEh++QgA0d0GmA==";

    fn tables() -> Customizations {
        let customization = tbl(
            "CharacterCustomization",
            &["ID", "raceId", "gender", "itemSlotId", "itemDisplayId", "flags", "characterCustomizationLabelId00",
              "characterCustomizationLabelId01", "value00", "value01"],
            &[
                &[1, 1, 1, 24, 100, 2, 2, 0, 1, 0],
                &[2, 1, 1, 24, 101, 2, 2, 0, 6, 0],
                // Faces of the Exiles (21) and the Dominion (22), each by the skin (2) too.
                &[3, 1, 1, 25, 200, 2, 22, 2, 1, 1],
                &[4, 1, 1, 25, 201, 2, 22, 2, 1, 6],
                &[5, 1, 1, 25, 202, 2, 21, 2, 1, 1],
                &[6, 1, 1, 25, 203, 2, 22, 2, 3, 6],
                // Two for one choice: the first counts, but one with two conditions counts over both.
                &[7, 1, 1, 28, 300, 2, 4, 0, 1, 0],
                &[8, 1, 1, 28, 301, 2, 4, 0, 1, 0],
                &[9, 1, 1, 28, 302, 2, 4, 2, 1, 6],
                // Off, not on, and the race's slider.
                &[10, 1, 1, 28, 303, 3, 4, 0, 2, 0],
                &[11, 1, 1, 28, 304, 0, 4, 0, 2, 0],
                &[12, 1, 0, 0, 0, 6, 27, 0, 1, 0],
                // A label with a single value.
                &[13, 1, 1, 70, 400, 2, 25, 0, 1, 0],
            ],
        );
        let label = tbl(
            "CharacterCustomizationLabel",
            &["ID", "localizedTextId", "faction2Id", "displayIndex"],
            &[
                &[2, 1002, 0, 24], &[4, 1004, 0, 12], &[21, 1021, 166, 2], &[22, 1022, 167, 3], &[25, 1025, 0, 23],
                &[27, 1027, 167, 0],
            ],
        );
        let selection = tbl(
            "CharacterCustomizationSelection",
            &["ID", "characterCustomizationLabelId", "value"],
            &[&[1, 27, 1], &[2, 2, 1]],
        );
        let mut parameter_columns = vec!["ID", "localizedTextId"];
        parameter_columns.extend(PART_COLUMNS.map(|c| c.0));
        let parameter = tbl(
            "CustomizationParameter",
            &parameter_columns,
            &[
                &[13, 2013, 0, 0, 0, 0, 0, 0, 0, 1, 0],
                &[15, 2015, 0, 1, 1, 0, 0, 0, 0, 0, 0],
                &[19, 2019, 1, 1, 1, 0, 0, 0, 0, 0, 0],
                &[12, 2012, 0, 2, 0, 0, 0, 0, 0, 0, 0],
            ],
        );
        let parameter_map = tbl(
            "CustomizationParameterMap",
            &["ID", "raceId", "genderEnum", "modelBoneId", "customizationParameterId", "dataOrder", "flags"],
            &[&[1, 1, 1, 83, 13, 2, 0], &[2, 1, 1, 83, 15, 4, 0], &[3, 1, 1, 79, 19, 1, 0], &[4, 1, 1, 85, 12, 1, 1]],
        );
        let preset = Tbl::parse(
            Model {
                name: "CharacterCreationPreset".into(),
                columns: vec![
                    ("id".into(), ColType::U32, 0), ("raceId".into(), ColType::U32, 0),
                    ("faction2Id".into(), ColType::U32, 0), ("gender".into(), ColType::U32, 0),
                    ("stringPreset".into(), ColType::Str, 0),
                ],
                record_size: 24,
                cells: vec![Cell::W(10), Cell::W(1), Cell::W(167), Cell::W(1), Cell::S(PRESET.into())],
            }
            .to_bytes(),
        )
        .unwrap();
        Customizations::from_tables(&CustomizationTables {
            customization: &customization, label: &label, selection: &selection, parameter: &parameter,
            parameter_map: &parameter_map, preset: &preset,
        })
        .unwrap()
    }

    fn available(t: &Customizations) -> Availability {
        let creation = tbl(
            "CharacterCreation",
            &["ID", "classId", "raceId", "enabled", "entitlementIdRequired"],
            &[&[1, 3, 1, 1, 0], &[2, 4, 1, 0, 0], &[3, 5, 1, 1, 61], &[4, 3, 9, 1, 0]],
        );
        Availability::from_table(&creation, t, |_| 0).unwrap()
    }

    fn shown(f: &Figure, t: &Customizations, slot: u32) -> Option<u32> {
        f.visuals(t).iter().find(|v| v.slot == slot).map(|v| v.display)
    }

    #[test]
    fn a_figure_begins_with_the_smallest_values_of_its_faction() {
        let t = tables();
        let f = Figure::new(&t, 1, 1, 167);
        assert_eq!(f.chosen(), [(2, 1), (4, 1), (22, 1), (25, 1)]);
        assert_eq!([24, 25, 28, 70].map(|s| shown(&f, &t, s)), [Some(100), Some(200), Some(300), Some(400)]);
        // The Exiles' face is another label's; its other value is not offered to them.
        let mut exile = f.clone();
        exile.set_faction(&t, 166);
        assert_eq!(exile.chosen(), [(2, 1), (4, 1), (21, 1), (25, 1)]);
        assert_eq!(shown(&exile, &t, 25), Some(202));
        assert_eq!(t.faction_of(1), 167);
    }

    #[test]
    fn a_figure_without_an_index_has_no_looks() {
        let t = tables();
        assert_eq!(Figure::new(&t, 1, 1, 170).looks(&t), None);
        let mut f = Figure::new(&t, 12, 0, 167);
        assert_eq!((f.looks(&t), f.bones(&t).len(), f.set_look(&t, 2, 1)), (None, 0, false));
    }

    #[test]
    fn looks_list_the_labels_with_a_choice() {
        let t = tables();
        let mut f = Figure::new(&t, 1, 1, 167);
        assert!(f.set_look(&t, 22, 3));
        let looks = f.looks(&t).unwrap();
        assert_eq!(looks.iter().map(|l| l.slider_id).collect::<Vec<_>>(), [2, 22]);
        let face = LookOption { slider_id: 22, name: 1022, display_index: 3, values: vec![1, 3], value_index: 2 };
        assert_eq!(looks[1], face);
        assert_eq!(f.look_indexes(&t).unwrap(), BTreeMap::from([(2, 1), (22, 2)]));
    }

    #[test]
    fn a_look_shows_with_the_values_of_the_others() {
        let t = tables();
        let mut f = Figure::new(&t, 1, 1, 167);
        assert!(f.set_look(&t, 2, 6));
        assert_eq!([24, 25, 28].map(|s| shown(&f, &t, s)), [Some(101), Some(201), Some(302)]);
        // Face 3 comes in one skin only.
        assert!(f.set_look(&t, 22, 3));
        assert_eq!(shown(&f, &t, 25), Some(203));
        assert!(f.set_look(&t, 2, 1));
        assert_eq!(shown(&f, &t, 25), Some(0));
        // Nothing new, no such value, no such label, a race.
        for (label, value) in [(2, 1), (2, 5), (21, 1), (27, 1)] {
            assert!(!f.set_look(&t, label, value), "{label} {value}");
        }
    }

    #[test]
    fn a_code_reads_back() {
        let t = tables();
        let mut f = Figure::new(&t, 1, 1, 167);
        f.set_look(&t, 2, 6);
        f.set_bone(0, -0.5);
        f.set_bone(2, 1.0);
        let mut other = Figure::new(&t, 1, 1, 167);
        other.set_bone(1, 0.25);
        let report = other.set_by_slider_codes(&t, &f.slider_codes(), Some(3), &available(&t)).unwrap();
        assert!(report.applied());
        assert_eq!(other.chosen(), f.chosen());
        let values: Vec<f32> = other.bones(&t).iter().map(|b| b.value).collect();
        // By parameter: the squint (12), the brow's height (13) and thickness (15), the mouth's size (19).
        assert_eq!(values, [-16383.0 / 32767.0, 0.0, 1.0, 0.0]);
    }

    #[test]
    fn the_clients_preset_reads() {
        let t = tables();
        let mut f = Figure::new(&t, 1, 1, 167);
        assert_eq!(f.preset_slider_codes(&t), [PRESET]);
        let code = SliderCode::read(PRESET).unwrap();
        assert_eq!((code.race, code.sex, code.faction), (1, 1, 167));
        assert_eq!(code.looks, [(2, 6), (4, 1), (7, 5), (16, 9), (22, 1), (24, 8), (25, 1)]);
        assert_eq!(code.sliders, [(13, 16783), (15, 32767), (19, -3596)]);
        assert!(f.set_by_slider_codes(&t, PRESET, Some(3), &available(&t)).unwrap().applied());
        assert_eq!(f.chosen(), [(2, 6), (4, 1), (22, 1), (25, 1)]);
        assert_eq!(f.sliders()[2], (15, 1.0));
    }

    #[test]
    fn a_code_for_another_changes_nothing() {
        let t = tables();
        let available = available(&t);
        let mut f = Figure::new(&t, 1, 1, 166);
        let was = f.clone();
        let report = f.set_by_slider_codes(&t, PRESET, Some(3), &available).unwrap();
        assert_eq!(report, CodeReport { race: 1, sex: 1, faction: 167, faction_differs: true, ..Default::default() });
        f.set_faction(&t, 167);
        // A class the race cannot be, one the account has not bought, and none.
        for (class, required_entitlement) in [(Some(4), 0), (Some(5), 61), (None, 0)] {
            let report = f.set_by_slider_codes(&t, PRESET, class, &available).unwrap();
            assert!(report.race_unavailable && !report.applied());
            assert_eq!(report.required_entitlement, required_entitlement);
        }
        f.set_faction(&t, 166);
        assert_eq!(f, was);
    }

    #[test]
    fn what_is_no_code() {
        let pack = |words: &[u32]| {
            let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
            z.write_all(&words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
            base64(&z.finish().unwrap())
        };
        let read = |code: &str| SliderCode::read(code).unwrap_err();
        for code in ["", "abc", "ab!d", "====", &PRESET[..PRESET.len() - 4]] {
            assert_eq!(read(code), CodeError::Invalid, "{code:?}");
        }
        assert_eq!(read(&pack(&[0xf00d, 2, 1, 1, 167, 0])), CodeError::Invalid);
        assert_eq!(read(&pack(&[0xbeef, 2, 1, 1, 167, 0, 0])), CodeError::Invalid);
        assert_eq!(read(&pack(&[0xf00d, 2, 1, 1, 167, 1, 0])), CodeError::Invalid);
        assert_eq!(read(&pack(&[0xf00d, 1, 1, 1, 167, 0, 0])), CodeError::UnsupportedVersion);
        assert!(SliderCode::read(&pack(&[0xf00d, 2, 1, 1, 167, 0, 0])).is_ok());
    }

    #[test]
    fn base64_is_the_usual() {
        for (bytes, text) in [(&b""[..], ""), (b"f", "Zg=="), (b"fo", "Zm8="), (b"foo", "Zm9v"), (b"foob", "Zm9vYg==")] {
            assert_eq!(base64(bytes), text);
            assert_eq!(from_base64(text).as_deref(), Some(bytes));
        }
        assert_eq!(from_base64("Z==="), None);
    }

    fn limits(_: u32) -> Option<BoneLimits> {
        Some(BoneLimits {
            position: [[-0.1, -0.2, -0.3], [0.4, 0.5, 0.6]],
            rotation: [[-1.0; 3], [2.0; 3]],
            scale: [[0.75; 3], [1.5, 1.25, 1.5]],
        })
    }

    #[test]
    fn a_slider_reaches_each_limit_from_none() {
        let t = tables();
        let changes = |value| t.bone_changes(1, 1, &[(13, value), (15, value), (12, value)], limits);
        let low = changes(-0.5)[&83];
        assert_eq!((low.position, low.scale), (Some([0.0, -0.1, 0.0]), Some([0.0, -0.125, -0.125])));
        let high = changes(1.0)[&83];
        assert_eq!((high.position, high.scale), (Some([0.0, 0.5, 0.0]), Some([0.0, 0.25, 0.5])));
        assert!(changes(0.0)[&83].is_none());
        // The squint does nothing.
        assert_eq!(changes(1.0).len(), 1);
        assert!(t.bone_changes(1, 1, &[(13, 1.0)], |_| None).is_empty());
    }

    #[test]
    fn the_wire_holds_every_part_by_its_order() {
        let t = tables();
        let changes = t.bone_changes(1, 1, &[(13, 1.0), (15, 1.0), (19, -1.0)], limits);
        let wire = t.wire_bones(1, 1, &changes);
        // The mouth's scale and the inert squint (order 1), the brow's height (2) and its scale (4).
        assert_eq!(wire, [-0.25, -0.25, -0.25, 0.0, 0.5, 0.25, 0.5]);
        let mut back = t.bone_changes_from_wire(1, 1, &wire);
        assert!(back.remove(&85).unwrap().is_none());
        assert_eq!(back, changes);
        assert!(t.bone_changes_from_wire(1, 1, &wire[1..]).is_empty());
        assert_eq!(t.wire_bones(1, 1, &BoneChanges::new()), [0.0; 7]);
    }

    #[test]
    fn a_turn_is_about_the_bones_axes() {
        let about = |rotation| BoneChange { rotation: Some(rotation), ..Default::default() }.quaternion().unwrap();
        let (s, c) = 0.25f32.sin_cos();
        assert_eq!(about([0.5, 0.0, 0.0]), [s, 0.0, 0.0, c]);
        assert_eq!(about([0.0, 0.5, 0.0]), [0.0, s, 0.0, c]);
        assert_eq!(about([0.0, 0.0, 0.5]), [0.0, 0.0, s, c]);
        assert_eq!(BoneChange::default().quaternion(), None);
    }
}
