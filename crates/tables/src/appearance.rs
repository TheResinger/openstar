//! What a character looks like to the client: the item displays per `ItemSlot` that 0x0117 (`visuals_a` /
//! `visuals_b`) and 0x0262 (`entries_b8`) carry.
//!
//! The client never receives the character-create choices back as choices. Its unit and its character-list actor
//! take one display id per `ItemSlot` id (0..72): the body parts a character was customised with are slots like any
//! other (24 BodySkin, 25 BodyFace, 26 BodyEye, 27 BodyEar, 28 BodyHair, 39 BodyFacialHair, 70 BodyType ...), and so
//! is the gear. So the server resolves both lists:
//!
//! * **Body** ([`Looks::body`]): the client's own resolution of customisation choices, read from the final client
//!   (`FUN_14001d450` builds the index from `CharacterCustomization.tbl`, `FUN_140030e30` initialises a character's
//!   choices, `FUN_1400310b0` applies one choice, `FUN_140031c90` picks the display per slot):
//!   - a row takes part when `flags & 1 == 0`, `flags & 2 != 0` and `flags & 4 == 0`; its `raceId` and `gender` must
//!     equal the character's (no wildcard: race 0 rows belong to nobody); its faction is the `faction2Id` of the
//!     first of its two labels that has one, and a row with a faction belongs to that faction's characters only;
//!   - a row's conditions are its (label, value) pairs with both nonzero (0, 1 or 2 of them);
//!   - every label that occurs in a condition of the character's rows has a chosen value: the choice sent for it if
//!     that (label, value) occurs in the rows, else the smallest value that does;
//!   - a row is active when all its conditions equal the chosen values; per `itemSlotId` the active row with the
//!     most conditions wins, the earlier table record on a tie; its `itemDisplayId` is the slot's display.
//! * **Gear** ([`Looks::item`]): `Item2.itemDisplayId`, or when that is 0 the `ItemDisplaySourceEntry` row of the
//!   item's `itemSourceId` and `item2TypeId` whose `itemMinLevel..=itemMaxLevel` holds the item's `powerLevel`
//!   (`FUN_1404445d0`, `FUN_140444130`; not when `Item2.flags & 0x4000`); the slot is `Item2Type.itemSlotId`; the
//!   colour set is `Item2.itemColorSetId`.
//!
//! Columns are read by name at load, so this compiles without the client's tables.

use crate::format::{Error, Tbl};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, OnceLock};

/// One slot's display as the wire carries it (0x0117 Visual16, 0x0262 `entries_b8`): the `ItemSlot` id (7 bits),
/// the `ItemDisplay` id (15 bits), the `ItemColorSet` id (14 bits) and the dye word (0 = the colour set's own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Visual {
    pub slot: u8,
    pub display: u16,
    pub colour_set: u16,
    pub dye: u32,
}

#[derive(Clone, Copy, Debug)]
struct LookRow {
    race: u32,
    sex: u32,
    slot: u32,
    display: u32,
    /// 0 = any faction.
    faction: u32,
    /// (label, value), zero-padded.
    conds: [(u32, u32); 2],
}

impl LookRow {
    fn conditions(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.conds.iter().copied().filter(|&(l, v)| l != 0 && v != 0)
    }
}

#[derive(Clone, Copy, Debug)]
struct ItemLook {
    display: u32,
    source: u32,
    ty: u32,
    power: u32,
    flags: u32,
    colour_set: u32,
}

/// The appearance tables, resolved for lookups.
pub struct Looks {
    /// CharacterCustomization rows that take part, in table record order.
    rows: Vec<LookRow>,
    items: BTreeMap<u32, ItemLook>,
    /// Item2Type id -> ItemSlot id.
    type_slot: BTreeMap<u32, u32>,
    /// (itemSourceId, item2TypeId) -> (min level, max level, display) in table record order.
    sources: BTreeMap<(u32, u32), Vec<(u32, u32, u32)>>,
    /// Creature2 id -> (creature2DisplayGroupId, creature2OutfitGroupId), rows with either set.
    creatures: BTreeMap<u32, (u32, u32)>,
    /// Creature2DisplayGroupEntry: group -> (Creature2DisplayInfo id, weight) in table record order.
    display_groups: BTreeMap<u32, Vec<(u32, u32)>>,
    /// Creature2OutfitGroupEntry: group -> (Creature2OutfitInfo id, weight) in table record order.
    outfit_groups: BTreeMap<u32, Vec<(u32, u32)>>,
    /// ItemDisplay id -> (item2TypeId, itemColorSetId).
    displays: BTreeMap<u32, (u32, u32)>,
    /// Creature2OutfitInfo id -> six (itemDisplayId, itemColorSetId) slots.
    outfits: BTreeMap<u32, [(u32, u32); 6]>,
}

/// One of a group's entries by weight: `pick` is any stable number of the unit (the same unit always looks the same).
fn weighted(entries: &[(u32, u32)], pick: u32) -> u32 {
    let total: u64 = entries.iter().map(|e| e.1.max(1) as u64).sum();
    if total == 0 {
        return 0;
    }
    let mut at = pick as u64 % total;
    for &(id, w) in entries {
        let w = w.max(1) as u64;
        if at < w {
            return id;
        }
        at -= w;
    }
    0
}

fn col(t: &Tbl, name: &str) -> Result<usize, Error> {
    t.column_index(name).ok_or_else(|| Error::Format(format!("{}: no column {name}", t.name)))
}

/// The `ItemSlot` ids of the seven gear slots the character list keeps item ids for, in the order of 0x0117's item
/// arrays and mask bits (`FUN_140027380`: slots 1..=6 are bits 0..=5, slot 20 is bit 6).
pub const LIST_GEAR_SLOTS: [u8; 7] = [1, 2, 3, 4, 5, 6, 20];

impl Looks {
    pub fn load(dir: &Path) -> Result<Looks, Error> {
        let lt = Tbl::open(dir.join("CharacterCustomizationLabel.tbl"))?;
        let (l_id, l_faction) = (col(&lt, "ID")?, col(&lt, "faction2Id")?);
        let label_faction: BTreeMap<u32, u32> = (0..lt.row_count).map(|r| (lt.u32(r, l_id), lt.u32(r, l_faction))).collect();

        let t = Tbl::open(dir.join("CharacterCustomization.tbl"))?;
        let c = |n| col(&t, n);
        let (race, sex, slot, display, flags) = (c("raceId")?, c("gender")?, c("itemSlotId")?, c("itemDisplayId")?, c("flags")?);
        let (l0, l1, v0, v1) =
            (c("characterCustomizationLabelId00")?, c("characterCustomizationLabelId01")?, c("value00")?, c("value01")?);
        let mut rows = Vec::new();
        for r in 0..t.row_count {
            let f = t.u32(r, flags);
            if f & 1 != 0 || f & 2 == 0 || f & 4 != 0 {
                continue;
            }
            let labels = [t.u32(r, l0), t.u32(r, l1)];
            let faction = labels.iter().filter_map(|l| label_faction.get(l).copied()).find(|&f| f != 0).unwrap_or(0);
            rows.push(LookRow {
                race: t.u32(r, race),
                sex: t.u32(r, sex),
                slot: t.u32(r, slot),
                display: t.u32(r, display),
                faction,
                conds: [(labels[0], t.u32(r, v0)), (labels[1], t.u32(r, v1))],
            });
        }

        let t = Tbl::open(dir.join("Item2Type.tbl"))?;
        let (id, slot) = (col(&t, "ID")?, col(&t, "itemSlotId")?);
        let type_slot = (0..t.row_count).map(|r| (t.u32(r, id), t.u32(r, slot))).collect();

        let t = Tbl::open(dir.join("ItemDisplaySourceEntry.tbl"))?;
        let c = |n| col(&t, n);
        let (src, ty, min, max, disp) = (c("itemSourceId")?, c("item2TypeId")?, c("itemMinLevel")?, c("itemMaxLevel")?, c("itemDisplayId")?);
        let mut sources: BTreeMap<(u32, u32), Vec<(u32, u32, u32)>> = BTreeMap::new();
        for r in 0..t.row_count {
            sources.entry((t.u32(r, src), t.u32(r, ty))).or_default().push((t.u32(r, min), t.u32(r, max), t.u32(r, disp)));
        }

        let t = Tbl::open(dir.join("Item2.tbl"))?;
        let c = |n| col(&t, n);
        let (id, display, source, ty) = (c("ID")?, c("itemDisplayId")?, c("itemSourceId")?, c("item2TypeId")?);
        let (power, flags, colour) = (c("powerLevel")?, c("flags")?, c("itemColorSetId")?);
        let items = (0..t.row_count)
            .map(|r| {
                let look = ItemLook {
                    display: t.u32(r, display),
                    source: t.u32(r, source),
                    ty: t.u32(r, ty),
                    power: t.u32(r, power),
                    flags: t.u32(r, flags),
                    colour_set: t.u32(r, colour),
                };
                (t.u32(r, id), look)
            })
            .collect();
        let t = Tbl::open(dir.join("Creature2.tbl"))?;
        let (id, dg, og) = (col(&t, "ID")?, col(&t, "creature2DisplayGroupId")?, col(&t, "creature2OutfitGroupId")?);
        let creatures =
            (0..t.row_count).map(|r| (t.u32(r, id), (t.u32(r, dg), t.u32(r, og)))).filter(|&(_, (d, o))| d != 0 || o != 0).collect();
        let group = |file: &str, g: &str, e: &str| -> Result<BTreeMap<u32, Vec<(u32, u32)>>, Error> {
            let t = Tbl::open(dir.join(file))?;
            let (gc, ec, wc) = (col(&t, g)?, col(&t, e)?, col(&t, "weight")?);
            let mut m: BTreeMap<u32, Vec<(u32, u32)>> = BTreeMap::new();
            for r in 0..t.row_count {
                m.entry(t.u32(r, gc)).or_default().push((t.u32(r, ec), t.u32(r, wc)));
            }
            Ok(m)
        };
        let display_groups = group("Creature2DisplayGroupEntry.tbl", "creature2DisplayGroupId", "creature2DisplayInfoId")?;
        let outfit_groups = group("Creature2OutfitGroupEntry.tbl", "creature2OutfitGroupId", "creature2OutfitInfoId")?;
        let displays = match Tbl::open(dir.join("ItemDisplay.tbl")) {
            Ok(t) => {
                let (id, ty, col_set) = (col(&t, "ID")?, col(&t, "item2TypeId")?, col(&t, "itemColorSetId")?);
                (0..t.row_count).map(|r| (t.u32(r, id), (t.u32(r, ty), t.u32(r, col_set)))).collect()
            }
            Err(Error::Io(_)) => BTreeMap::new(),
            Err(e) => return Err(e),
        };
        let outfits = match Tbl::open(dir.join("Creature2OutfitInfo.tbl")) {
            Ok(t) => {
                let id = col(&t, "ID")?;
                let mut dcols = [0usize; 6];
                let mut ccols = [0usize; 6];
                for k in 0..6 {
                    dcols[k] = col(&t, &format!("itemDisplayId{k:02}"))?;
                    ccols[k] = col(&t, &format!("itemColorSetId{k:02}"))?;
                }
                let mut m = BTreeMap::new();
                for r in 0..t.row_count {
                    let mut pairs = [(0u32, 0u32); 6];
                    for k in 0..6 {
                        pairs[k] = (t.u32(r, dcols[k]), t.u32(r, ccols[k]));
                    }
                    m.insert(t.u32(r, id), pairs);
                }
                m
            }
            Err(Error::Io(_)) => BTreeMap::new(),
            Err(e) => return Err(e),
        };
        Ok(Looks { rows, items, type_slot, sources, creatures, display_groups, outfit_groups, displays, outfits })
    }

    /// The body displays of a character: its race, sex (0 / 1) and `Faction2` id, and the customisation pairs its
    /// creation sent (0x025B `custom_labels` / `custom_values`). Ascending by slot; slots without an active row are
    /// left out.
    pub fn body(&self, race: u32, sex: u32, faction: u32, labels: &[u32], values: &[u32]) -> Vec<Visual> {
        let mine = |r: &&LookRow| r.race == race && r.sex == sex && (r.faction == 0 || r.faction == faction);
        // label -> the values that occur for it; the default choice is the smallest
        let mut offered: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for r in self.rows.iter().filter(mine) {
            for (l, v) in r.conditions() {
                offered.entry(l).or_default().push(v);
            }
        }
        let mut chosen: BTreeMap<u32, u32> = offered.iter().map(|(&l, vs)| (l, vs.iter().copied().min().unwrap_or(0))).collect();
        for (&l, &v) in labels.iter().zip(values) {
            if offered.get(&l).is_some_and(|vs| vs.contains(&v)) {
                chosen.insert(l, v);
            }
        }
        // slot -> (conditions, display) of the best active row; the first record wins a tie
        let mut best: BTreeMap<u32, (usize, u32)> = BTreeMap::new();
        for r in self.rows.iter().filter(mine) {
            if !r.conditions().all(|(l, v)| chosen.get(&l) == Some(&v)) {
                continue;
            }
            let n = r.conditions().count();
            match best.get(&r.slot) {
                Some(&(have, _)) if have >= n => {}
                _ => {
                    best.insert(r.slot, (n, r.display));
                }
            }
        }
        best.into_iter()
            .filter(|&(slot, (_, display))| slot < 0x48 && display != 0)
            .map(|(slot, (_, display))| Visual { slot: slot as u8, display: (display & 0x7FFF) as u16, colour_set: 0, dye: 0 })
            .collect()
    }

    /// The labels a character of this race, sex and faction is customised by (what the create screen sends).
    pub fn labels(&self, race: u32, sex: u32, faction: u32) -> Vec<u32> {
        let mut v: Vec<u32> = self
            .rows
            .iter()
            .filter(|r| r.race == race && r.sex == sex && (r.faction == 0 || r.faction == faction))
            .flat_map(|r| r.conditions().map(|(l, _)| l).collect::<Vec<_>>())
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// An item's slot and display, or `None` for an unknown item, an item without a slot or without a display.
    pub fn item(&self, item_id: u32) -> Option<Visual> {
        let it = self.items.get(&item_id)?;
        let slot = *self.type_slot.get(&it.ty)?;
        let mut display = it.display;
        if display == 0 && it.source != 0 && it.flags & 0x4000 == 0 {
            display = self
                .sources
                .get(&(it.source, it.ty))
                .and_then(|rows| rows.iter().find(|&&(min, max, _)| min <= it.power && it.power <= max))
                .map_or(0, |&(_, _, d)| d);
        }
        (slot != 0 && slot < 0x48 && display != 0).then(|| Visual {
            slot: slot as u8,
            display: (display & 0x7FFF) as u16,
            colour_set: (it.colour_set & 0x3FFF) as u16,
            dye: 0,
        })
    }

    /// What a creature looks like: its `Creature2DisplayInfo` id and `Creature2OutfitInfo` id (0 = none), one entry
    /// of the row's display group and outfit group each, chosen by weight with `pick` (a stable number of the unit).
    /// These are 0x0262's last two fields; the client draws nothing for a unit registered without a display info
    /// (`FUN_14047c210` stores the row at unit+0xD08, which the model setup `FUN_140458a40` reads).
    pub fn creature(&self, creature2_id: u32, pick: u32) -> (u32, u32) {
        let Some(&(dg, og)) = self.creatures.get(&creature2_id) else { return (0, 0) };
        let one = |m: &BTreeMap<u32, Vec<(u32, u32)>>, g: u32| if g == 0 { 0 } else { m.get(&g).map_or(0, |e| weighted(e, pick)) };
        (one(&self.display_groups, dg), one(&self.outfit_groups, og))
    }

    /// Resolve a single `ItemDisplay` id (`Spell4Effects` `effectType 112` `dataBits01`/`02` or an outfit entry) to its
    /// `ItemSlot` and wire `Visual`, using `colour_override` when non-zero or falling back to `ItemDisplay.itemColorSetId`.
    pub fn display_visual(&self, display_id: u32, colour_override: u32) -> Option<Visual> {
        if display_id == 0 {
            return None;
        }
        let &(ty, default_colour) = self.displays.get(&display_id)?;
        let &slot = self.type_slot.get(&ty)?;
        let colour_set = if colour_override != 0 { colour_override } else { default_colour };
        (slot != 0 && slot < 0x48).then(|| Visual {
            slot: slot as u8,
            display: (display_id & 0x7FFF) as u16,
            colour_set: (colour_set & 0x3FFF) as u16,
            dye: 0,
        })
    }

    /// Resolve a `Creature2OutfitInfo` row (`Spell4Effects` `effectType 112` `dataBits00`) into per-slot wire visuals.
    pub fn outfit_visuals(&self, outfit_id: u32) -> Vec<Visual> {
        let Some(pairs) = self.outfits.get(&outfit_id) else { return Vec::new() };
        pairs.iter().filter_map(|&(d, c)| self.display_visual(d, c)).collect()
    }

    /// Resolve all visual slots overridden by a `DisguiseOutfit` (`effectType 112`) payload (`outfit` = `dataBits00`,
    /// `display1` = `dataBits01`, `display2` = `dataBits02`); later overrides win on shared slots so each returned
    /// `Visual` has a unique `slot`.
    pub fn disguise_visuals(&self, outfit_id: u32, display1: u32, display2: u32) -> Vec<Visual> {
        let mut by_slot: BTreeMap<u8, Visual> = BTreeMap::new();
        if outfit_id != 0 {
            for v in self.outfit_visuals(outfit_id) {
                by_slot.insert(v.slot, v);
            }
        }
        for disp in [display1, display2] {
            if let Some(v) = self.display_visual(disp, 0) {
                by_slot.insert(v.slot, v);
            }
        }
        by_slot.into_values().collect()
    }

    /// Base outfit slot visuals of a `Creature2` entry (empty when the creature uses a display model without an outfit).
    pub fn creature_base_outfit_visuals(&self, creature2_id: u32, pick: u32) -> Vec<Visual> {
        let (_, outfit_id) = self.creature(creature2_id, pick);
        if outfit_id == 0 { Vec::new() } else { self.outfit_visuals(outfit_id) }
    }

    /// The displays of what a character wears: one per slot, the first item of a slot wins. Ascending by slot.
    pub fn gear(&self, item_ids: &[u32]) -> Vec<Visual> {
        let mut by_slot: BTreeMap<u8, Visual> = BTreeMap::new();
        for v in item_ids.iter().filter_map(|&i| self.item(i)) {
            by_slot.entry(v.slot).or_insert(v);
        }
        by_slot.into_values().collect()
    }

    /// Body and gear together for the unit registration (one entry per slot; the gear's slots never are body slots).
    pub fn unit(&self, race: u32, sex: u32, faction: u32, labels: &[u32], values: &[u32], item_ids: &[u32]) -> Vec<Visual> {
        let mut v = self.body(race, sex, faction, labels, values);
        for g in self.gear(item_ids) {
            if !v.iter().any(|b| b.slot == g.slot) {
                v.push(g);
            }
        }
        v.sort_by_key(|x| x.slot);
        v
    }
}

static INSTALLED: OnceLock<Arc<Looks>> = OnceLock::new();

/// Make the appearance tables available to the whole process (static client data, loaded once at start). A second
/// call keeps the first.
pub fn install(looks: Arc<Looks>) {
    let _ = INSTALLED.set(looks);
}

/// The installed appearance tables; `None` when the process runs without the client's tables (characters then go
/// out without visuals and an unmodified client draws them as silhouettes).
pub fn installed() -> Option<&'static Looks> {
    INSTALLED.get().map(|a| a.as_ref())
}
