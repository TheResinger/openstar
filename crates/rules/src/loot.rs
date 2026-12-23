//! The loot on the ground (`spec/rules/creature-presentation.md` §5.3): which creature a drop shows as, its quality's
//! size and visual effect, what its `LootSpell` row keeps a player from, and the fountain it leaves its owner in.

use std::collections::HashMap;

use openstar_tables::format::Tbl;

use crate::{column, Error, Formulas};

/// `Item.CodeEnumLootItemType`.
pub mod kind {
    pub const STATIC_ITEM: u32 = 0;
    pub const CASH: u32 = 2;
    pub const VIRTUAL_ITEM: u32 = 6;
    pub const ADVENTURE_SPELL: u32 = 7;
    pub const ACCOUNT_ITEM: u32 = 8;
    pub const ACCOUNT_CURRENCY: u32 = 9;
}

/// `LootSpell.lootSpellPickupEnumFlags`: the vacuum leaves the drop (`FUN_1403a64f0`), the Interact key does
/// (`FUN_140479560`), walking over it does (`FUN_140459330`).
pub const SPELL_NO_VACUUM: u32 = 1;
pub const SPELL_NO_INTERACT: u32 = 2;
pub const SPELL_NO_WALK_OVER: u32 = 4;

/// The `Creature2` row of a drop no other fits (0x4468).
pub const GENERIC_CREATURE: u32 = 17512;
/// The rows of money from so many copper up (`DAT_140af6b18`, `DAT_140c58bc8`).
const CASH_CREATURES: [(u32, u32); 4] = [(1, 19830), (100, 19828), (10_000, 19829), (1_000_000, 19831)];
/// The `VisualEffect` of a quality with no row (0x3600), and a quest item's (0x3c00).
const PLAIN_EFFECT: u32 = 13824;
const QUEST_EFFECT: u32 = 15360;
/// The outline of a drop whose data names no quality (`DAT_140b7b040`).
const PLAIN_COLOUR: [f32; 3] = [0.394; 3];
/// The `Item2Family` of quest items.
const QUEST_FAMILY: u32 = 24;
/// `GameFormula` 0x44d: from quality `dataint<i>` up, each quality is `datafloat<i>` larger than the one before.
const SIZE_FORMULA: u32 = 0x44d;

/// The drops of a fountain start this far apart (`DAT_140c47fb0`), ms, in a random order.
const FOUNTAIN_STEP_MS: u32 = 50;
/// How far a drop's direction may be past its place in the ring (`DAT_140c48050`), radians.
const FOUNTAIN_JITTER: f32 = 0.5;
/// How long a drop flies (`DAT_140c47c80`, `DAT_140c47ce0`), and one that then goes to the player by itself
/// (`DAT_140c47d40`), ms.
const FLIGHT_MS: (u32, u32) = (700, 1000);
const GIVEN_FLIGHT_MS: u32 = 1000;
/// The nearest a drop lands (`DAT_140c47da0`), how much farther it may, and the nearest for one that goes to the player
/// by itself (`DAT_140c47e90`), metres.
const LANDS_AT: f32 = 4.0;
const LANDS_WITHIN: f32 = 4.0;
const GIVEN_LANDS_AT: f32 = 14.0;
/// What pulls a flying drop down (`DAT_140c47c20`), m/s².
const GRAVITY: f32 = 50.0;

/// What the choice reads of an `Item2` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LootItemKind {
    /// `item2TypeId`, `item2CategoryId`, `item2FamilyId`, `itemQualityId`.
    pub item_type: u32,
    pub category: u32,
    pub family: u32,
    pub quality: u32,
}

/// The `LootPinataInfo` rows' creatures by the one id each row is found under (`FUN_1404423d0`).
#[derive(Debug, Clone, Default)]
struct Pinatas {
    items: HashMap<u32, u32>,
    virtual_items: HashMap<u32, u32>,
    types: HashMap<u32, u32>,
    categories: HashMap<u32, u32>,
    families: HashMap<u32, u32>,
    account_currencies: HashMap<u32, u32>,
}

/// The tables the loot on the ground is chosen with, and the `Item2` rows' kinds.
#[derive(Debug, Clone, Default)]
pub struct LootTables {
    pinatas: Pinatas,
    /// `LootSpell` `(lootSpellPickupEnumFlags, creature2Id, localizedTextIdName)`.
    spells: HashMap<u32, (u32, u32, u32)>,
    /// `VirtualItem` `(item2TypeId, itemQualityId)`.
    virtual_items: HashMap<u32, (u32, u32)>,
    /// `AccountItem` `(item2Id, accountCurrencyEnum)`.
    account_items: HashMap<u32, (u32, u32)>,
    /// `ItemQuality.visualEffectIdLoot`.
    effects: HashMap<u32, u32>,
    /// `ItemQuality.iconColorR` / `G` / `B`.
    colours: HashMap<u32, [f32; 3]>,
    /// The size of each quality's drops.
    sizes: [f32; 8],
    /// `Item2` rows by id.
    pub items: HashMap<u32, LootItemKind>,
}

impl LootTables {
    /// From `LootPinataInfo`, `LootSpell`, `VirtualItem`, `AccountItem` and `ItemQuality`, with no `Item2` rows yet.
    pub fn from_tbls(
        [pinatas, spells, virtual_items, account_items, qualities]: [&Tbl; 5],
        formulas: &Formulas,
    ) -> Result<LootTables, Error> {
        fn rows<const N: usize>(t: &Tbl, names: [&'static str; N]) -> Result<Vec<[u32; N]>, Error> {
            let mut columns = [0; N];
            for (c, name) in columns.iter_mut().zip(names) {
                *c = column(t, name)?;
            }
            Ok((0..t.row_count).map(|r| columns.map(|c| t.u32(r, c))).collect())
        }
        let columns = [
            "item2Id", "virtualItemId", "item2TypeId", "item2CategoryId", "item2FamilyId", "accountCurrencyTypeId",
            "creature2IdChest",
        ];
        let mut p = Pinatas::default();
        for [item, virtual_item, item_type, category, family, currency, creature] in rows(pinatas, columns)? {
            // A row goes by the first of its ids that is set, and an earlier row keeps its place.
            let by = [
                (item, &mut p.items),
                (virtual_item, &mut p.virtual_items),
                (item_type, &mut p.types),
                (category, &mut p.categories),
                (family, &mut p.families),
                (currency, &mut p.account_currencies),
            ];
            if let Some((id, map)) = by.into_iter().find(|(id, _)| *id != 0) {
                map.entry(id).or_insert(creature);
            }
        }
        let spells = rows(spells, ["ID", "lootSpellPickupEnumFlags", "creature2Id", "localizedTextIdName"])?;
        let virtual_items = rows(virtual_items, ["ID", "item2TypeId", "itemQualityId"])?;
        let account_items = rows(account_items, ["ID", "item2Id", "accountCurrencyEnum"])?;
        let rgb = [column(qualities, "iconColorR")?, column(qualities, "iconColorG")?, column(qualities, "iconColorB")?];
        let id = column(qualities, "ID")?;
        let colours = (0..qualities.row_count).map(|r| (qualities.u32(r, id), rgb.map(|c| qualities.f32(r, c)))).collect();
        let qualities = rows(qualities, ["ID", "visualEffectIdLoot"])?;
        Ok(LootTables {
            pinatas: p,
            spells: spells.into_iter().map(|[id, flags, creature, name]| (id, (flags, creature, name))).collect(),
            virtual_items: virtual_items.into_iter().map(|[id, kind, quality]| (id, (kind, quality))).collect(),
            account_items: account_items.into_iter().map(|[id, item, currency]| (id, (item, currency))).collect(),
            effects: qualities.into_iter().map(|[id, effect]| (id, effect)).collect(),
            colours,
            sizes: sizes(formulas),
            items: HashMap::new(),
        })
    }

    /// `LootSpell.lootSpellPickupEnumFlags` of a drop of type `kind`; `None` for one with no such row.
    pub fn spell_flags(&self, kind: u32, id: u32) -> Option<u32> {
        self.spells.get(&id).filter(|_| kind == kind::ADVENTURE_SPELL).map(|s| s.0)
    }

    /// `LootSpell.localizedTextIdName`, 0 for none.
    pub fn spell_name(&self, id: u32) -> u32 {
        self.spells.get(&id).map_or(0, |s| s.2)
    }

    /// The `Item2` row a drop is: its own, or an account item's (`entry + 0x10`, `FUN_1405fe2f0`).
    fn item(&self, kind: u32, id: u32) -> Option<(u32, LootItemKind)> {
        let item = match kind {
            kind::STATIC_ITEM => id,
            kind::ACCOUNT_ITEM => self.account_items.get(&id)?.0,
            _ => return None,
        };
        self.items.get(&item).map(|&i| (item, i))
    }

    /// The `Creature2` row a drop shows as (`FUN_1403da850`); `count` is the amount of money.
    pub fn creature(&self, kind: u32, id: u32, count: u32) -> u32 {
        let p = &self.pinatas;
        // `FUN_1403d8d00`: the item, its type, its category, its family.
        let of_item = |(id, i): (u32, LootItemKind)| {
            let by_type = || p.types.get(&i.item_type).or_else(|| p.categories.get(&i.category));
            p.items.get(&id).or_else(by_type).or_else(|| p.families.get(&i.family)).copied()
        };
        let found = match kind {
            kind::STATIC_ITEM => self.item(kind, id).and_then(of_item),
            kind::CASH => {
                let row = CASH_CREATURES.iter().rev().find(|(least, _)| *least <= count);
                Some(row.unwrap_or(&CASH_CREATURES[0]).1)
            }
            // `FUN_1403d8eb0`: the virtual item, its type.
            kind::VIRTUAL_ITEM => self.virtual_items.get(&id).and_then(|(item_type, _)| {
                p.virtual_items.get(&id).or_else(|| p.types.get(item_type)).copied()
            }),
            kind::ADVENTURE_SPELL => self.spells.get(&id).map(|s| s.1),
            kind::ACCOUNT_ITEM => match self.item(kind, id) {
                Some(item) => of_item(item),
                None => self.account_items.get(&id).filter(|a| a.1 != 0).map(|_| CASH_CREATURES[0].1),
            },
            kind::ACCOUNT_CURRENCY => p.account_currencies.get(&id).copied(),
            _ => None,
        };
        found.filter(|&c| c != 0).unwrap_or(GENERIC_CREATURE)
    }

    /// The quality a drop shows (`FUN_14045f080`): its item's, unless its `data` (`LootItem.unknown_34`) names one.
    pub fn quality(&self, kind: u32, id: u32, data: u32) -> u32 {
        let own = data >> 16 & 0xff;
        if own != 0 {
            return own;
        }
        match (self.item(kind, id), kind, id) {
            (Some((_, item)), ..) => item.quality,
            (None, kind::VIRTUAL_ITEM, _) => self.virtual_items.get(&id).map_or(0, |v| v.1),
            (None, kind::ACCOUNT_CURRENCY, 6) => 7,
            (None, kind::ACCOUNT_CURRENCY, 9) => 4,
            _ => 0,
        }
    }

    /// The colour of a drop's outline (`FUN_1403da9c0`, as `FUN_14045f080` calls it): that of the quality its `data`
    /// names. One whose data names none is plain whatever its item's quality.
    ///
    /// **PROVISIONAL**: quality 8, no row's, asks for the item's own there; it is plain here.
    pub fn outline(&self, data: u32) -> [f32; 3] {
        self.colours.get(&(data >> 16 & 0xff)).copied().unwrap_or(PLAIN_COLOUR)
    }

    /// The size of a drop of `quality` (`SetScale`, over its creature's own).
    pub fn size(&self, quality: u32) -> f32 {
        self.sizes.get(quality as usize).copied().filter(|_| quality != 0).unwrap_or(1.0)
    }

    /// The `VisualEffect` held on a drop that shows `quality` (`FUN_14045f080`).
    pub fn effect(&self, kind: u32, id: u32, quality: u32) -> u32 {
        let quest = match self.item(kind, id) {
            Some((_, item)) => item.family == QUEST_FAMILY,
            None => kind == kind::VIRTUAL_ITEM && self.virtual_items.contains_key(&id) && quality == 0,
        };
        if quest { QUEST_EFFECT } else { self.effects.get(&quality).copied().unwrap_or(PLAIN_EFFECT) }
    }
}

/// The size of each quality (`FUN_1404423d0`, item manager `+0x160`).
fn sizes(formulas: &Formulas) -> [f32; 8] {
    let (mut size, mut step, mut next) = (1.0, 0.0, 0);
    std::array::from_fn(|quality| {
        if next < 5 && formulas.int(SIZE_FORMULA, next, 0) == quality as u32 {
            step = formulas.float(SIZE_FORMULA, next, 0.0);
            next += 1;
        }
        size += step;
        size
    })
}

/// How a drop leaves its owner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Launch {
    /// ms after the fountain starts.
    pub delay_ms: u32,
    /// The way it goes and faces, radians.
    pub angle: f32,
}

/// The launches of `count` drops (`FUN_14047f210`): around the owner in a ring that starts anywhere, or, from a node
/// that is harvested, each anywhere in an arc of its own. `random` draws from 0 up to 1.
pub fn fountain(count: usize, harvest: bool, mut random: impl FnMut() -> f32) -> Vec<Launch> {
    use std::f32::consts::{PI, TAU};
    let mut delays: Vec<u32> = (0..count as u32).map(|i| i * FOUNTAIN_STEP_MS).collect();
    let mut ring = random() * TAU;
    (0..count)
        .map(|_| {
            let angle = if harvest {
                random() * PI * 1.2 + PI * 0.4
            } else {
                ring += TAU / count as f32;
                ring
            };
            let angle = angle + random() * FOUNTAIN_JITTER;
            let pick = (random() * delays.len() as f32) as usize;
            Launch { delay_ms: delays.remove(pick.min(delays.len() - 1)), angle }
        })
        .collect()
}

/// How long a drop flies, ms (`FUN_14045f080`); `given`: it goes to the player by itself after (`explicit_only`).
pub fn flight_ms(given: bool, random: f32) -> u32 {
    if given { GIVEN_FLIGHT_MS } else { FLIGHT_MS.0 + (random * (FLIGHT_MS.1 - FLIGHT_MS.0 + 1) as f32) as u32 }
}

/// How far from its owner a drop lands (`FUN_14045f080`), `owner` and `own` being their hit radii.
pub fn landing_distance(given: bool, owner: f32, own: f32, random: f32) -> f32 {
    let clear = if owner == 0.0 { LANDS_AT } else { owner } + own;
    if given { clear.max(GIVEN_LANDS_AT) } else { clear.max(LANDS_AT) + random * LANDS_WITHIN }
}

/// Where a drop that flies from `from` to `to` in `duration_ms` is `elapsed_ms` after it left (`FUN_1407bbf40` with
/// the launch speed for its gravity).
///
/// **PROVISIONAL**: the client moves it through the world as it does a body and sends it along the path that gives, so
/// what is in the way stops it.
pub fn flight(from: [f32; 3], to: [f32; 3], duration_ms: u32, elapsed_ms: u32) -> [f32; 3] {
    if elapsed_ms >= duration_ms {
        return to;
    }
    let (t, whole) = (elapsed_ms as f32 * 0.001, duration_ms as f32 * 0.001);
    let mut at: [f32; 3] = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * (t / whole));
    at[1] += 0.5 * GRAVITY * t * (whole - t);
    at
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spell_visual::tests::tbl;
    use crate::FormulaRow;

    fn tables() -> LootTables {
        let pinatas = tbl(
            "LootPinataInfo",
            &["ID", "item2Id", "item2TypeId", "item2CategoryId", "item2FamilyId", "virtualItemId",
              "accountCurrencyTypeId", "creature2IdChest"],
            &[
                &[1, 0, 0, 0, 2, 0, 0, 102],
                &[2, 0, 46, 0, 2, 0, 0, 146],
                &[3, 0, 0, 8, 0, 0, 0, 108],
                &[4, 7, 0, 0, 0, 0, 0, 107],
                &[5, 0, 46, 0, 0, 0, 0, 999],
                &[6, 0, 0, 0, 0, 0, 6, 206],
            ],
        );
        let spells = tbl(
            "LootSpell",
            &["ID", "lootSpellPickupEnumFlags", "creature2Id", "localizedTextIdName"],
            &[&[1, 4, 29916, 55], &[2, 0, 0, 0]],
        );
        let virtuals = tbl("VirtualItem", &["ID", "item2TypeId", "itemQualityId"], &[&[1, 46, 0], &[2, 9, 5]]);
        let accounts =
            tbl("AccountItem", &["ID", "item2Id", "accountCurrencyEnum"], &[&[1, 7, 0], &[2, 0, 6], &[3, 0, 0]]);
        let (half, one) = (0.5f32.to_bits(), 1.0f32.to_bits());
        let qualities = tbl(
            "ItemQuality",
            &["ID", "visualEffectIdLoot", "iconColorR", "iconColorG", "iconColorB"],
            &[&[1, 13824, half, half, half], &[4, 13826, 0, half, one]],
        );
        let sizes = FormulaRow { ints: [3, 6, 0, 0, 0], floats: [1.0, 0.0, 0.0, 0.0, 0.0] };
        let formulas = Formulas::from_rows([(SIZE_FORMULA, sizes)]);
        let mut t =
            LootTables::from_tbls([&pinatas, &spells, &virtuals, &accounts, &qualities], &formulas).unwrap();
        let item = |item_type, category, family, quality| LootItemKind { item_type, category, family, quality };
        t.items = HashMap::from([
            (7, item(46, 8, 2, 4)),
            (8, item(46, 8, 2, 1)),
            (9, item(50, 8, 2, 1)),
            (10, item(50, 9, 2, 3)),
            (11, item(50, 9, 24, 2)),
        ]);
        t
    }

    #[test]
    fn an_item_shows_as_the_closest_row() {
        let t = tables();
        let creature = |id| t.creature(kind::STATIC_ITEM, id, 1);
        // The item, its type (the first row of it), its category, its family, and none.
        assert_eq!([7, 8, 9, 10, 11, 99].map(creature), [107, 146, 108, 102, GENERIC_CREATURE, GENERIC_CREATURE]);
    }

    #[test]
    fn money_shows_as_its_largest_coin() {
        let t = tables();
        let coin = |amount| t.creature(kind::CASH, 1, amount);
        assert_eq!([0, 99, 100, 9_999, 10_000, 1_000_000].map(coin), [19830, 19830, 19828, 19828, 19829, 19831]);
    }

    #[test]
    fn the_other_kinds_have_their_own_tables() {
        let t = tables();
        let of = |kind, id| t.creature(kind, id, 1);
        assert_eq!([of(kind::VIRTUAL_ITEM, 1), of(kind::VIRTUAL_ITEM, 2)], [146, GENERIC_CREATURE]);
        assert_eq!([of(kind::ADVENTURE_SPELL, 1), of(kind::ADVENTURE_SPELL, 2)], [29916, GENERIC_CREATURE]);
        assert_eq!([1, 2, 3].map(|id| of(kind::ACCOUNT_ITEM, id)), [107, 19830, GENERIC_CREATURE]);
        assert_eq!([of(kind::ACCOUNT_CURRENCY, 6), of(kind::ACCOUNT_CURRENCY, 7)], [206, GENERIC_CREATURE]);
        assert_eq!([t.spell_flags(7, 1), t.spell_flags(7, 9), t.spell_flags(0, 1)], [Some(4), None, None]);
    }

    #[test]
    fn the_quality_gives_the_effect_and_the_size() {
        let t = tables();
        let show = |kind, id, data| {
            let quality = t.quality(kind, id, data);
            (quality, t.effect(kind, id, quality), t.size(quality))
        };
        assert_eq!(show(kind::STATIC_ITEM, 7, 0), (4, 13826, 3.0));
        // The drop's own data names another quality, one with no row here.
        assert_eq!(show(kind::STATIC_ITEM, 7, 5 << 16), (5, PLAIN_EFFECT, 4.0));
        assert_eq!(show(kind::CASH, 1, 0), (0, PLAIN_EFFECT, 1.0));
        assert_eq!([t.outline(0), t.outline(4 << 16)], [PLAIN_COLOUR, [0.0, 0.5, 1.0]]);
        // Quest items, and virtual ones with no quality, sparkle.
        assert_eq!(show(kind::STATIC_ITEM, 11, 0), (2, QUEST_EFFECT, 1.0));
        assert_eq!(show(kind::VIRTUAL_ITEM, 1, 0), (0, QUEST_EFFECT, 1.0));
        assert_eq!(show(kind::ACCOUNT_ITEM, 1, 0).0, 4);
        assert_eq!([6, 9, 7].map(|id| t.quality(kind::ACCOUNT_CURRENCY, id, 0)), [7, 4, 0]);
        assert_eq!([0, 1, 2, 3, 4, 5, 6, 7, 8].map(|q| t.size(q)), [1.0, 1.0, 1.0, 2.0, 3.0, 4.0, 4.0, 4.0, 1.0]);
    }

    #[test]
    fn a_fountain_goes_all_around_one_after_another() {
        let launches = fountain(4, false, || 0.0);
        let quarter = std::f32::consts::FRAC_PI_2;
        let angles: Vec<f32> = launches.iter().map(|l| l.angle).collect();
        assert_eq!(angles, [quarter, 2.0 * quarter, 3.0 * quarter, 4.0 * quarter]);
        let mut delays: Vec<u32> = fountain(4, false, || 0.99).iter().map(|l| l.delay_ms).collect();
        delays.sort_unstable();
        assert_eq!(delays, [0, 50, 100, 150]);
        assert_eq!(fountain(0, false, || 0.5), []);
        let harvested = fountain(1, true, || 0.0)[0].angle;
        assert!((harvested - 1.256_637).abs() < 1e-4, "{harvested}");
    }

    #[test]
    fn a_drop_flies_over_an_arc_and_lies_where_it_lands() {
        let (from, to) = ([0.0, 10.0, 0.0], [6.0, 12.0, 0.0]);
        assert_eq!(flight(from, to, 1000, 0), from);
        // Halfway, g t² / 8 over the middle.
        assert_eq!(flight(from, to, 1000, 500), [3.0, 11.0 + 6.25, 0.0]);
        assert_eq!(flight(from, to, 1000, 5000), to);
        assert_eq!([flight_ms(false, 0.0), flight_ms(false, 0.999), flight_ms(true, 0.5)], [700, 1000, 1000]);
    }

    #[test]
    fn a_drop_lands_clear_of_its_owner() {
        assert_eq!(landing_distance(false, 1.0, 1.0, 0.0), 4.0);
        assert_eq!(landing_distance(false, 1.0, 1.0, 0.5), 6.0);
        assert_eq!(landing_distance(false, 9.0, 1.0, 0.0), 10.0);
        // An owner with no size counts as 4 m.
        assert_eq!(landing_distance(false, 0.0, 1.0, 0.0), 5.0);
        assert_eq!(landing_distance(true, 1.0, 1.0, 0.7), 14.0);
    }
}
