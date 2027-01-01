//! The world's built-in shortcuts (`GCBar`): the 36 slots at `DAT_140c89d80` that an ActionBarButton with content
//! type `GCBar` shows (`FUN_1406c5440`: id below 36, `DAT_140c89d80[id]`).
//!
//! `FUN_1405b3270` (from the world's constructor, `FUN_1403e1400`, so with every login) drops those there are and
//! builds them anew, each a shortcut with its own vtable and no spell bound but Sprint's (`FUN_1403982a0(world, 1)`),
//! sets its index (`+0x210`) and copies its default icon (vtable `+0xb0`) into its icon string (`+0x10`). Slots 7, 22,
//! 24 and 25 are never built. Each frame an ActionBarButton update (`FUN_1406c7e60`) runs the shortcut's refresh
//! (vtable `+0x30`), and the button draws the icon string as it is then.
//!
//! The refresh of most built-ins binds a spell when none is bound (`+0x114`, the `Spell4` id, and `+0x118`, its
//! `Spell4Base` id, through `FUN_1405c7620`), then may stop (the button is disabled, `+0xf0` cleared) or run the
//! generic refresh `FUN_1405c8ec0` ([`generic_refresh`]). The icon only changes there, so a built-in that never
//! binds a spell keeps its default icon, and one that stops keeps the icon it last had.
//!
//! Modelled here, the built-ins the stock addons show:
//!
//! | id | refresh | binds | runs the generic refresh when |
//! |----|---------|-------|-------------------------------|
//! | 0 gadget | `FUN_14077e150` | the gadget worn (equipped slot 11) | always (an item shortcut) |
//! | 2 innate | `FUN_14077e040` | the innate record's current entry ([`crate::innate`]) | always |
//! | 8 disembark | `FUN_1405c8ec0` | nothing | always |
//! | 9 loot | `FUN_1405c8ec0` | nothing | always |
//! | 17 interact | `FUN_140001b70` (none) | nothing | never |
//! | 18 bind point | `FUN_14077f830` | `GameFormula` 0x309 | a player and a `BindPoint.tbl` row for the bind point |
//! | 19 house | `FUN_14077f8d0` | `GameFormula` 0x30a | a player and an owned residence (`world + 0x7508`) |
//! | 20 housing | `FUN_14077faa0` | `GameFormula` 0x321 | a player and a world of `World.tbl` type 2, 5 or 7 |
//! | 21 warplot | `FUN_14077f9b0` | `GameFormula` 0x346 | a player and a guild of type 3 |
//! | 26 mount | `FUN_14077fc00` | the mount shortcut (`world + 0x7f6c`) whenever it differs | always |
//! | 27 potion | `FUN_14077fce0` | the potion shortcut's item (`world + 0x7f70`) | always (an item shortcut) |
//! | 28 | `FUN_14077fd60` | `GameFormula` 0x458 | a player |
//! | 29 | `FUN_14077fdd0` | `GameFormula` 0x457 | a player |
//!
//! The other built slots (1, 3..6, 10..16, 23, 30..35), which the Non-Combat Abilities window lists, show their
//! command's icon (vtable `+0xb0`, [`crate::game_command::command_icon`]) as it reads now.
//!
//! A `GameFormula` binding is the row's `dataint0` (`FUN_140200220`, `+0x04`); a spell of 0 or one that is not found
//! leaves the shortcut unbound (`FUN_1405c7960`). Every default icon above is `Icon_ItemMisc_gadget_0001`
//! (`0x1405b3b20`), except the interact one's, `sprAlert_InteractMarkBase` (`0x14077f800`).
//!
//! **PROVISIONAL**: the other built-ins' refreshes (vtable `+0x30`) are not read, so they bind no spell but Sprint's
//! and the default attack's ([`crate::game_command::command_spell`]) and are never disabled; the
//! warplot guild's `+0x230` is taken as 0; spells are looked up in the
//! static spells, not first in the player's own copies (`FUN_1405a5b90`).

use std::collections::HashMap;

use mlua::Lua;

use crate::game_command::{command_icon, command_spell, EMPTY_SLOTS};
use crate::unit::Units;

/// How many built-ins there are (`DAT_140c89d80[0..0x24]`).
pub const BUILTINS: usize = 36;
/// The default icon most built-ins start with (vtable `+0xb0`, `0x1405b3b20`).
pub const DEFAULT_ICON: &str = "Icon_ItemMisc_gadget_0001";
/// The interact built-in's default icon (`0x14077f800`).
pub const INTERACT_ICON: &str = "sprAlert_InteractMarkBase";

/// The gadget built-in, an item shortcut (`DAT_140c89d80`, `FUN_14077e150`).
pub const GADGET: usize = 0;
/// The equipped slot of the gadget.
const GADGET_SLOT: u32 = 11;
/// The innate bar's built-in (`DAT_140c89d90`).
pub const INNATE: usize = 2;
/// The mount built-in (`DAT_140c89e50`).
pub const MOUNT: usize = 26;
/// The potion built-in, an item shortcut (`FUN_14077fce0`).
pub const POTION: usize = 27;

/// `FUN_1403ac840`'s scan mask for an item shortcut's count (`FUN_1405c8ec0` case 1): locations 0, 1, 8 and 9.
const ITEM_SCAN_MASK: u32 = 0x303;
/// `World.tbl` types (mask `0xa4`) where the housing recall (20) refreshes: 2, 5 and 7.
const HOUSING_WORLD_TYPES: u32 = 0xa4;

/// The built-ins' state.
#[derive(Debug, Clone)]
pub struct GcBar {
    /// Each built-in's bound `Spell4` id (`+0x114`), 0 for none.
    spell: [u32; BUILTINS],
    /// Each built-in's icon string (`+0x10`).
    icon: [String; BUILTINS],
    /// What the gadget and the potion show, `None` without one.
    items: [Option<ItemShown>; 2],
}

impl Default for GcBar {
    fn default() -> GcBar {
        GcBar {
            spell: [0; BUILTINS],
            // `FUN_1405b3270` copies each command's icon into its icon string.
            icon: std::array::from_fn(|i| crate::game_command::fixed_icon(i as u32).to_owned()),
            items: [None; 2],
        }
    }
}

/// Whether `FUN_1405b3270` builds slot `id`.
pub fn is_built(id: i32) -> bool {
    usize::try_from(id).is_ok_and(|i| i < BUILTINS && !EMPTY_SLOTS.contains(&(i as u32)))
}

/// Whether built-in `id`'s refresh is modelled (see the module docs).
pub fn is_modelled(id: i32) -> bool {
    matches!(id, 0 | 2 | 8 | 9 | 17..=21 | 26..=29)
}

/// A built-in as a button sees it: its bound spell, if any, and its icon string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Builtin {
    pub spell4_id: Option<u32>,
    pub icon: String,
    /// An item shortcut's item.
    pub item: Option<ItemShown>,
}

/// What a button shows of its item shortcut (type 1): how many the player holds (`FUN_1403ae990`) and the spell the item
/// casts, whose cooldown it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemShown {
    /// Its `Item2` id.
    pub item_id: u32,
    pub count: u32,
    pub spell4_id: Option<u32>,
}

impl ItemShown {
    /// How the count is written: not for one, and "0" when the player holds none.
    pub(crate) fn count_text(&self) -> String {
        if self.count == 1 { String::new() } else { self.count.to_string() }
    }
}

/// The item shortcuts of the shortcut bars, as last refreshed, by `Item2` id.
pub(crate) type BarItems = HashMap<u32, Builtin>;

impl Units {
    /// Built-in `id` as it stands, `None` for a slot that is not built.
    pub(crate) fn gc_bar(&self, id: i32) -> Option<Builtin> {
        if !is_built(id) {
            return None;
        }
        let bar = self.gc_bar.borrow();
        let i = id as usize;
        let item = match i {
            GADGET => bar.items[0],
            POTION => bar.items[1],
            _ => None,
        };
        let spell = (i != POTION && bar.spell[i] != 0).then_some(bar.spell[i]);
        Some(Builtin { spell4_id: spell, icon: bar.icon[i].clone(), item })
    }

    /// The `Item2` id of the gadget worn, 0 for none.
    pub(crate) fn worn_gadget(&self) -> u32 {
        self.item_at(crate::item::EQUIPPED_LOCATION, GADGET_SLOT).map_or(0, |i| i.item_id)
    }

    /// The `Spell4` id bound to built-in `id`, 0 for none.
    pub(crate) fn gc_bar_spell(&self, id: usize) -> u32 {
        self.gc_bar.borrow().spell[id]
    }

    /// `FUN_1405c7960`: binds `spell4_id` onto built-in `id` (`FUN_1405c7620`). A spell of 0, or one that is not
    /// found, leaves the built-in as it was.
    pub(crate) fn bind_gc_bar(&self, id: usize, spell4_id: u32) {
        if spell4_id != 0 && self.spells.get(spell4_id).is_some() {
            self.gc_bar.borrow_mut().spell[id] = spell4_id;
        }
    }

    /// Binds a recall's spell, its `GameFormula` row's `dataint0`, onto built-in `id` while none is bound.
    pub(crate) fn bind_formula_recall(&self, id: usize) {
        let formula = match id {
            18 => 0x309,
            19 => 0x30a,
            20 => 0x321,
            21 => 0x346,
            28 => 0x458,
            29 => 0x457,
            _ => return,
        };
        if self.gc_bar_spell(id) == 0 {
            self.bind_gc_bar(id, self.formulas().int(formula, 0, 0));
        }
    }

    /// `FUN_1405c8ec0` for a spell shortcut (types 3, 4 and 13): first `FUN_1405c8600` (vtable `+0x38`) copies the
    /// bound spell's `Spell4Base.icon` into the icon string when it is not empty; then, for a `Spell4Base` id that
    /// is not 0 and not in the ability list (`world + 0xA90`, `FUN_1403c1780`), `FUN_1405cacc0` wipes it. Nothing
    /// happens with no spell bound.
    fn generic_refresh(&self, id: usize) {
        let spell4_id = self.gc_bar_spell(id);
        let Some(spell) = self.spells.get(spell4_id) else { return };
        let mut bar = self.gc_bar.borrow_mut();
        let icon = self.spells.icon(spell4_id);
        if !icon.is_empty() {
            bar.icon[id] = icon.to_owned();
        }
        if spell.base_id != 0 && !self.abilities().iter().any(|a| a.spell4_base_id == spell.base_id) {
            bar.icon[id].clear();
        }
    }
}

/// The state of a built-in whose refresh is not modelled: its command's spell and icon.
fn show_command(lua: &Lua, units: &Units, id: usize) {
    let spell = command_spell(units, id as u32);
    let icon = command_icon(lua, units, id as u32);
    let mut bar = units.gc_bar.borrow_mut();
    bar.spell[id] = if units.spells.get(spell).is_some() { spell } else { 0 };
    bar.icon[id] = icon;
}

/// Runs built-in `id`'s refresh (vtable `+0x30`), as an ActionBarButton showing it does each frame. Nothing happens
/// for a slot that is not built.
pub(crate) fn refresh(lua: &Lua, units: &Units, id: i32) {
    if !is_built(id) {
        return;
    }
    let i = id as usize;
    if !is_modelled(id) {
        show_command(lua, units, i);
        return;
    }
    let player = units.player().is_some();
    match i {
        GADGET | POTION => refresh_item(lua, units, i),
        INNATE => {
            units.refresh_innate_shortcut();
            units.generic_refresh(i);
        }
        8 | 9 => units.generic_refresh(i),
        18 => {
            if player && units.bind_points.contains_key(&units.bind_point()) {
                units.bind_formula_recall(i);
                units.generic_refresh(i);
            }
        }
        19 => {
            if player && units.housing_basics.get().owned_residence_id != 0 {
                units.bind_formula_recall(i);
                units.generic_refresh(i);
            }
        }
        20 => {
            units.bind_formula_recall(i);
            let world = crate::gamelib::game_info(lua).map_or(0, |g| g.world_id.get());
            let kind = units.map_zones().world_type(world);
            let housing = kind.is_some_and(|t| t <= 7 && (HOUSING_WORLD_TYPES >> t) & 1 != 0);
            if player && housing {
                units.generic_refresh(i);
            }
        }
        21 => {
            units.bind_formula_recall(i);
            if player && units.guilds().list().iter().any(|g| g.kind == 3) {
                units.generic_refresh(i);
            }
        }
        26 => {
            let mount = units.shortcut_mount.get();
            if mount != 0 && mount != units.gc_bar_spell(i) {
                units.bind_gc_bar(i, mount);
            }
            units.generic_refresh(i);
        }
        28 | 29 => {
            if player {
                units.bind_formula_recall(i);
                units.generic_refresh(i);
            }
        }
        _ => {}
    }
}

/// An item's shortcut (type 1): `FUN_1405c7ad0` takes its icon (`+0x1e8`) from the `Item2` row, and the refresh
/// (`FUN_1405c8ec0` case 1) how many the player holds in the locations 0, 1, 8 and 9 (`FUN_1403ac840` with 0x303). `None`
/// without a row. **PROVISIONAL**: a boss token's (`+0x144`), of the warplot bar, is not built.
fn item_shortcut(lua: &Lua, units: &Units, item_id: u32) -> Option<Builtin> {
    let data = crate::item::data(lua);
    let def = data.items.get(&item_id)?;
    let count = units.item_count(ITEM_SCAN_MASK, item_id);
    let item = ItemShown { item_id, count, spell4_id: crate::bag_window::use_spell(units, &data, def) };
    Some(Builtin { spell4_id: None, icon: def.icon.clone(), item: Some(item) })
}

/// The gadget's (`FUN_14077e150`) or the potion's (`FUN_14077fce0`) refresh: it takes the gadget worn or the potion
/// shortcut's item (`world + 0x7f70`). The gadget's icon is the default one while none is worn; an item without an icon
/// leaves the one there is.
fn refresh_item(lua: &Lua, units: &Units, id: usize) {
    let item_id = if id == GADGET { units.worn_gadget() } else { units.shortcut_potion.get() };
    let shown = item_shortcut(lua, units, item_id).filter(|_| item_id != 0);
    let mut bar = units.gc_bar.borrow_mut();
    bar.items[usize::from(id == POTION)] = shown.as_ref().and_then(|s| s.item);
    match shown {
        Some(s) if !s.icon.is_empty() => bar.icon[id] = s.icon,
        None if id == GADGET => bar.icon[id] = DEFAULT_ICON.to_owned(),
        _ => {}
    }
}

/// Refreshes the item shortcut of `item_id` in a shortcut bar. The client builds none of an item without a spell
/// (`FUN_1403c1bf0`).
pub(crate) fn refresh_bar_item(lua: &Lua, units: &Units, item_id: u32) {
    let shown = item_shortcut(lua, units, item_id).filter(|s| s.item.is_some_and(|i| i.spell4_id.is_some()));
    let mut items = units.bar_items.borrow_mut();
    match shown {
        Some(s) => _ = items.insert(item_id, s),
        None => _ = items.remove(&item_id),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::rc::Rc;

    use openstar_rules::cast::{SpellCast, SpellCasts};
    use openstar_rules::formula::FormulaRow;
    use openstar_rules::Formulas;
    use openstar_wire::{AnyMessage, ItemAdd, ItemLocation, ItemRecord, RegisterWorldUnit};

    use super::*;
    use crate::item::{ItemData, ItemDef};

    const PLAYER: u32 = 1;
    const BIND_BASE: u32 = 7575;
    const BIND: u32 = 8568;
    const ILLIUM_BASE: u32 = 900;
    const ILLIUM: u32 = 9001;
    const MOUNT_BASE: u32 = 950;
    const MOUNT: u32 = 9501;
    const POTION_ITEM: u32 = 4000;

    fn units() -> Units {
        let mut spells = SpellCasts::from_spells([
            (BIND, SpellCast { base_id: BIND_BASE, tier: 1, ..Default::default() }),
            (ILLIUM, SpellCast { base_id: ILLIUM_BASE, tier: 1, ..Default::default() }),
            (MOUNT, SpellCast { base_id: MOUNT_BASE, tier: 1, ..Default::default() }),
        ]);
        spells.set_icon(BIND_BASE, "IconSprites:Icon_Bind");
        spells.set_icon(ILLIUM_BASE, "IconSprites:Icon_Illium");
        spells.set_icon(MOUNT_BASE, "IconSprites:Icon_Mount");
        let row = |spell| FormulaRow { ints: [spell, 0, 0, 0, 0], ..Default::default() };
        let formulas = Formulas::from_rows([(0x309, row(BIND)), (0x458, row(ILLIUM))]);
        let u = Units::new(formulas).with_spells(spells).with_bind_points(HashMap::from([(3, "Thayd".to_owned())]));
        u.apply(&AnyMessage::RegisterWorldUnit(RegisterWorldUnit { unit_id: PLAYER, ..Default::default() }));
        u
    }

    /// Adds `item_id` at `location` / `slot`, as 0x0111 ItemAdd does.
    fn add_item(u: &Units, location: u16, slot: u32, item_id: u32) {
        let location = ItemLocation { location, slot };
        let item_guid = u64::from(item_id) << 8 | u64::from(slot);
        let item = ItemRecord { item_guid, item_id, location, ..Default::default() };
        u.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason: 49 }));
    }

    fn icon(lua: &Lua, u: &Units, id: i32) -> String {
        refresh(lua, u, id);
        u.gc_bar(id).unwrap().icon
    }

    #[test]
    fn built_ins_start_with_their_default_icons() {
        let (lua, u) = (Lua::new(), units());
        assert_eq!(icon(&lua, &u, 9), DEFAULT_ICON);
        assert_eq!(icon(&lua, &u, 8), DEFAULT_ICON);
        assert_eq!(icon(&lua, &u, 17), INTERACT_ICON);
        assert_eq!(u.gc_bar(17).unwrap().spell4_id, None);
        // Never built.
        assert_eq!(u.gc_bar(7), None);
        assert_eq!(u.gc_bar(36), None);
        assert_eq!(u.gc_bar(-1), None);
    }

    #[test]
    fn the_other_commands_show_their_own_icons() {
        let (lua, u) = (Lua::new(), units());
        // The Non-Combat Abilities window's rows: the gadget, activate target and the dashes.
        assert_eq!(icon(&lua, &u, 0), DEFAULT_ICON);
        assert_eq!(icon(&lua, &u, 3), DEFAULT_ICON);
        assert_eq!(icon(&lua, &u, 12), "Icon_SkillMisc_UI_misc_dshfwd");
        assert_eq!(icon(&lua, &u, 15), "Icon_SkillMisc_UI_misc_dshrt");
        assert_eq!(u.gc_bar(12).unwrap().spell4_id, None);
    }

    #[test]
    fn the_bind_point_recall_needs_a_player_and_a_bind_point() {
        let (lua, u) = (Lua::new(), units());
        assert_eq!(icon(&lua, &u, 18), DEFAULT_ICON, "no player");
        u.set_player(Some(PLAYER));
        assert_eq!(icon(&lua, &u, 18), DEFAULT_ICON, "unbound");
        assert_eq!(u.gc_bar_spell(18), 0);
        u.bind_point.set(3);
        // Bound to GameFormula 0x309's spell, whose base is not an ability yet: the icon is wiped.
        assert_eq!(icon(&lua, &u, 18), "");
        assert_eq!(u.gc_bar(18).unwrap().spell4_id, Some(BIND));
        add_item(&u, 4, 0, BIND_BASE);
        assert_eq!(icon(&lua, &u, 18), "IconSprites:Icon_Bind");
        // Losing the bind point stops the refresh: the icon stays as it was.
        u.bind_point.set(0);
        assert_eq!(icon(&lua, &u, 18), "IconSprites:Icon_Bind");
    }

    #[test]
    fn formula_recalls_bind_with_a_player() {
        let (lua, u) = (Lua::new(), units());
        add_item(&u, 4, 0, ILLIUM_BASE);
        assert_eq!(icon(&lua, &u, 28), DEFAULT_ICON);
        u.set_player(Some(PLAYER));
        assert_eq!(crate::game_command::bound_spell(&u, 28), 0);
        assert_eq!(icon(&lua, &u, 28), "IconSprites:Icon_Illium");
        // `GetGameCommand` has what a button has bound, and nothing before.
        assert_eq!([28, 29].map(|id| crate::game_command::bound_spell(&u, id)), [ILLIUM, 0]);
        // 29's row (0x457) is missing: nothing binds.
        assert_eq!(icon(&lua, &u, 29), DEFAULT_ICON);
    }

    #[test]
    fn the_default_attack_binds_the_classes_spell_for_the_weapon() {
        use crate::innate::ClassInnate;
        let innate = ClassInnate::from_row([BIND, 0, 0], [0; 3], [0; 3]).with_attacks([ILLIUM, MOUNT]);
        let (lua, u) = (Lua::new(), units().with_class_innates(HashMap::from([(2, innate)])));
        u.update(PLAYER, |p| p.class_id = 2);
        u.set_player(Some(PLAYER));
        let shown = |u: &Units| {
            refresh(&lua, u, 1);
            crate::game_command::bound_spell(u, 1)
        };
        assert_eq!(crate::game_command::bound_spell(&u, 1), 0);
        assert_eq!(shown(&u), MOUNT, "no weapon");
        add_item(&u, 0, 16, 77);
        assert_eq!(shown(&u), ILLIUM);
    }

    #[test]
    fn the_mount_follows_the_mount_shortcut() {
        let (lua, u) = (Lua::new(), units());
        add_item(&u, 4, 0, MOUNT_BASE);
        assert_eq!(icon(&lua, &u, 26), DEFAULT_ICON);
        u.shortcut_mount.set(MOUNT);
        assert_eq!(icon(&lua, &u, 26), "IconSprites:Icon_Mount");
        assert_eq!(u.gc_bar(26).unwrap().spell4_id, Some(MOUNT));
    }

    #[test]
    fn the_gadget_is_the_one_worn() {
        let (lua, u) = (Lua::new(), units());
        let def = ItemDef { icon: "IconSprites:Icon_Gadget".to_owned(), ..Default::default() };
        lua.set_app_data(Rc::new(ItemData { items: HashMap::from([(POTION_ITEM, def)]), ..Default::default() }));
        add_item(&u, 1, 0, POTION_ITEM);
        assert_eq!((icon(&lua, &u, 0).as_str(), u.gc_bar(0).unwrap().item), (DEFAULT_ICON, None));
        add_item(&u, 0, 11, POTION_ITEM);
        assert_eq!(icon(&lua, &u, 0), "IconSprites:Icon_Gadget");
        assert_eq!(u.gc_bar(0).unwrap().item.map(|i| i.item_id), Some(POTION_ITEM));
    }

    #[test]
    fn the_gadgets_ability_in_the_action_set_is_the_gadget_built_in() {
        use openstar_wire::{ActionSet, ActionSetEntry};
        let (lua, u) = (Lua::new(), units());
        u.set_player(Some(PLAYER));
        let def = ItemDef { icon: "IconSprites:Icon_Gadget".to_owned(), special: 5, ..Default::default() };
        let special = crate::item::ItemSpecialRow { spell_on_activate: ILLIUM, ..Default::default() };
        let (items, specials) = (HashMap::from([(POTION_ITEM, def)]), HashMap::from([(5, special)]));
        lua.set_app_data(Rc::new(ItemData { items, specials, ..Default::default() }));
        let set = |reason| {
            let location = ItemLocation { location: 4, slot: 3 };
            let item = ItemRecord { item_guid: 9, item_id: ILLIUM_BASE, location, ..Default::default() };
            u.apply(&AnyMessage::ItemAdd(ItemAdd { item, reason }));
            let location = ItemLocation { location: 4, slot: 8 };
            let entry = ActionSetEntry { shortcut_type: 4, location, object_id: ILLIUM_BASE };
            u.apply(&AnyMessage::ActionSet(ActionSet { result: 1, entries: vec![entry], ..Default::default() }));
        };
        // Added for any other reason it is an ability like the rest.
        set(4);
        assert_eq!(u.button_builtin_unfiltered("LASBar", 8), None);
        set(27);
        // The built-in, but not while no gadget is worn.
        let shown = || {
            refresh(&lua, &u, u.button_builtin_unfiltered("LASBar", 8).unwrap());
            u.button_builtin("LASBar", 8)
        };
        assert_eq!((shown(), u.button_shortcut("LASBar", 8)), (None, None));
        add_item(&u, 0, 11, POTION_ITEM);
        assert_eq!(shown(), Some(0));
        assert_eq!(u.button_shortcut("LASBar", 8).unwrap().icon, "IconSprites:Icon_Gadget");
        assert_eq!(crate::action_set::slot_base_id(&u, 0, 8), Some(ILLIUM_BASE));
        // Its button uses the gadget.
        u.action_bar_mouse("LASBar", 8, openstar_ui::ShortcutSignal::ReleasedInside, Default::default());
        let used = u.shortcut_uses.take();
        assert!(matches!(used[..], [crate::item_use::ShortcutUse::Item { item_id: POTION_ITEM, state: 0, .. }]), "{used:?}");
    }

    #[test]
    fn the_potion_shows_its_item_and_how_many() {
        let (lua, u) = (Lua::new(), units());
        let def = ItemDef { icon: "IconSprites:Icon_Potion".to_owned(), ..Default::default() };
        lua.set_app_data(Rc::new(ItemData { items: HashMap::from([(POTION_ITEM, def)]), ..Default::default() }));
        u.shortcut_potion.set(POTION_ITEM);
        let shown = |count| Some(ItemShown { item_id: POTION_ITEM, count, spell4_id: None });
        assert_eq!(icon(&lua, &u, 27), "IconSprites:Icon_Potion");
        assert_eq!(u.gc_bar(27).unwrap().item, shown(0));
        add_item(&u, 1, 0, POTION_ITEM);
        assert_eq!(icon(&lua, &u, 27), "IconSprites:Icon_Potion");
        assert_eq!(u.gc_bar(27).unwrap().spell4_id, None);
        assert_eq!(u.gc_bar(27).unwrap().item, shown(1));
        assert_eq!([0, 1, 7].map(|n| shown(n).unwrap().count_text()), ["0", "", "7"]);
        assert_eq!(u.gc_bar(26).unwrap().item, None);
    }
}
