//! The world's built-in shortcuts (`GCBar`): the 36 slots at `DAT_140c89d80` that an ActionBarButton with content
//! type `GCBar` shows (`FUN_1406c5440`: id below 36, `DAT_140c89d80[id]`).
//!
//! `FUN_1405b3270` (from the world's set-up, `FUN_1403e1400`) builds them once, each a shortcut with its own vtable,
//! sets its index (`+0x210`) and copies its default icon (vtable `+0xb0`) into its icon string (`+0x10`). Slots 7,
//! 22, 24 and 25 are never built. Each frame an ActionBarButton update (`FUN_1406c7e60`) runs the shortcut's
//! refresh (vtable `+0x30`), and the button draws the icon string as it is then.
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
//! The other built slots (0, 1, 3..6, 10..16, 23, 30..35), which the Non-Combat Abilities window lists, show their
//! command's icon (vtable `+0xb0`, [`crate::game_command::command_icon`]) as it reads now.
//!
//! A `GameFormula` binding is the row's `dataint0` (`FUN_140200220`, `+0x04`); a spell of 0 or one that is not found
//! leaves the shortcut unbound (`FUN_1405c7960`). Every default icon above is `Icon_ItemMisc_gadget_0001`
//! (`0x1405b3b20`), except the interact one's, `sprAlert_InteractMarkBase` (`0x14077f800`).
//!
//! **PROVISIONAL**: the other built-ins' refreshes (vtable `+0x30`) are not read, so they bind no spell but Sprint's
//! and are never disabled (the client greys the gadget's button with no gadget equipped); the warplot guild's `+0x230` is taken as 0; spells are looked up in the static spells, not first in the player's
//! own copies (`FUN_1405a5b90`).

use mlua::Lua;

use crate::game_command::{command_icon, command_spell, EMPTY_SLOTS};
use crate::unit::Units;

/// How many built-ins there are (`DAT_140c89d80[0..0x24]`).
pub const BUILTINS: usize = 36;
/// The default icon most built-ins start with (vtable `+0xb0`, `0x1405b3b20`).
pub const DEFAULT_ICON: &str = "Icon_ItemMisc_gadget_0001";
/// The interact built-in's default icon (`0x14077f800`).
pub const INTERACT_ICON: &str = "sprAlert_InteractMarkBase";

/// The innate bar's built-in (`DAT_140c89d90`).
pub const INNATE: usize = 2;
/// The mount built-in (`DAT_140c89e50`).
pub const MOUNT: usize = 26;
/// The potion built-in, an item shortcut (`FUN_14077fce0`).
pub const POTION: usize = 27;

/// `FUN_1403ac840`'s scan mask for the potion's count (`FUN_1405c8ec0` case 1): locations 0, 1, 8 and 9.
const POTION_SCAN_MASK: u32 = 0x303;
/// `World.tbl` types (mask `0xa4`) where the housing recall (20) refreshes: 2, 5 and 7.
const HOUSING_WORLD_TYPES: u32 = 0xa4;

/// The built-ins' state.
#[derive(Debug, Clone)]
pub struct GcBar {
    /// Each built-in's bound `Spell4` id (`+0x114`), 0 for none.
    spell: [u32; BUILTINS],
    /// Each built-in's icon string (`+0x10`).
    icon: [String; BUILTINS],
}

impl Default for GcBar {
    fn default() -> GcBar {
        GcBar {
            spell: [0; BUILTINS],
            // `FUN_1405b3270` copies each command's icon into its icon string.
            icon: std::array::from_fn(|i| crate::game_command::fixed_icon(i as u32).to_owned()),
        }
    }
}

/// Whether `FUN_1405b3270` builds slot `id`.
pub fn is_built(id: i32) -> bool {
    usize::try_from(id).is_ok_and(|i| i < BUILTINS && !EMPTY_SLOTS.contains(&(i as u32)))
}

/// Whether built-in `id`'s refresh is modelled (see the module docs).
pub fn is_modelled(id: i32) -> bool {
    matches!(id, 2 | 8 | 9 | 17..=21 | 26..=29)
}

/// A built-in as a button sees it: its bound spell, if any, and its icon string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Builtin {
    pub spell4_id: Option<u32>,
    pub icon: String,
}

impl Units {
    /// Built-in `id` as it stands, `None` for a slot that is not built.
    pub(crate) fn gc_bar(&self, id: i32) -> Option<Builtin> {
        if !is_built(id) {
            return None;
        }
        let bar = self.gc_bar.borrow();
        let i = id as usize;
        let spell = (i != POTION && bar.spell[i] != 0).then_some(bar.spell[i]);
        Some(Builtin { spell4_id: spell, icon: bar.icon[i].clone() })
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

    /// Binds `GameFormula` row `formula`'s `dataint0` onto built-in `id` while none is bound.
    fn bind_gc_bar_formula(&self, id: usize, formula: u32) {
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
        INNATE => {
            units.refresh_innate_shortcut();
            units.generic_refresh(i);
        }
        8 | 9 => units.generic_refresh(i),
        18 => {
            if player && units.bind_points.contains_key(&units.bind_point()) {
                units.bind_gc_bar_formula(i, 0x309);
                units.generic_refresh(i);
            }
        }
        19 => {
            if player && units.housing_basics.get().owned_residence_id != 0 {
                units.bind_gc_bar_formula(i, 0x30a);
                units.generic_refresh(i);
            }
        }
        20 => {
            units.bind_gc_bar_formula(i, 0x321);
            let world = crate::gamelib::game_info(lua).map_or(0, |g| g.world_id.get());
            let kind = units.map_zones().world_type(world);
            let housing = kind.is_some_and(|t| t <= 7 && (HOUSING_WORLD_TYPES >> t) & 1 != 0);
            if player && housing {
                units.generic_refresh(i);
            }
        }
        21 => {
            units.bind_gc_bar_formula(i, 0x346);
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
        POTION => refresh_potion(lua, units),
        28 | 29 => {
            if player {
                units.bind_gc_bar_formula(i, if i == 28 { 0x458 } else { 0x457 });
                units.generic_refresh(i);
            }
        }
        _ => {}
    }
}

/// `FUN_14077fce0`: the potion built-in takes the potion shortcut's item (`FUN_1405c7ad0`), then `FUN_1405c8ec0`'s
/// item case: while the player holds the item in locations 0, 1, 8 or 9 (`FUN_1403ac840` with 0x303) and it has an
/// `Item2` row (`FUN_140444550`), the icon string becomes the item's icon (`FUN_1400b5df0`, `+0x1e8`) when that is
/// not empty. Otherwise it keeps the icon it had. **PROVISIONAL**: the item's spell (`FUN_1405c8600`) is not
/// consulted, and `+0x144` is taken as clear.
fn refresh_potion(lua: &Lua, units: &Units) {
    let item = units.shortcut_potion.get();
    if item == 0 || units.item_count(POTION_SCAN_MASK, item) == 0 {
        return;
    }
    let data = crate::item::data(lua);
    let Some(def) = data.items.get(&item) else { return };
    if !def.icon.is_empty() {
        units.gc_bar.borrow_mut().icon[POTION] = def.icon.clone();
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
        assert_eq!(icon(&lua, &u, 28), "IconSprites:Icon_Illium");
        // 29's row (0x457) is missing: nothing binds.
        assert_eq!(icon(&lua, &u, 29), DEFAULT_ICON);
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
    fn the_potion_shows_its_item_while_held() {
        let (lua, u) = (Lua::new(), units());
        let def = ItemDef { icon: "IconSprites:Icon_Potion".to_owned(), ..Default::default() };
        lua.set_app_data(Rc::new(ItemData { items: HashMap::from([(POTION_ITEM, def)]), ..Default::default() }));
        u.shortcut_potion.set(POTION_ITEM);
        assert_eq!(icon(&lua, &u, 27), DEFAULT_ICON, "none held");
        add_item(&u, 1, 0, POTION_ITEM);
        assert_eq!(icon(&lua, &u, 27), "IconSprites:Icon_Potion");
        assert_eq!(u.gc_bar(27).unwrap().spell4_id, None);
    }
}
