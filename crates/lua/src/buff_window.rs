//! The `BuffContainerWindow` class over a unit's buffs: which of them it shows, and the `BuffWindow` it has for each
//! ([`openstar_ui::buff`], `spec/rules/buff-windows.md`).

use std::collections::HashSet;

use mlua::Lua;
use openstar_rules::buff::class;
use openstar_ui::{BuffIcon, MouseButton, Window, WindowId};

use crate::buff::Buff;
use crate::unit::{units, ClientRequest, Units};
use crate::window::{deliver, ui, UiHost};

/// The class.
pub(crate) const CONTAINER: &str = "BuffContainerWindow";

/// The class bits each attribute asks for (`FUN_1405bb6c0`; the names at `0x140b21630`).
const WANTED: [(&str, u32); 7] = [
    ("BeneficialBuffs", class::BENEFICIAL),
    ("HarmfulBuffs", class::HARMFUL),
    ("BuffDispellable", class::BUFF_DISPELLABLE),
    ("BuffNonDispellable", class::BUFF_NON_DISPELLABLE),
    ("DebuffDispellable", class::DEBUFF_DISPELLABLE),
    ("DebuffNonDispellable", class::DEBUFF_NON_DISPELLABLE),
    ("BuffNonDispelRightClickOk", class::BUFF_RIGHT_CLICK_OK),
];

const SIDES: u32 = class::BENEFICIAL | class::HARMFUL;

/// Whether a buff of class bits `class` shows in a container that asks for `wanted` (`FUN_1404692d0`): it has one of the
/// sides asked for, if any is, and one of the dispel classes asked for, if any is.
fn shows(wanted: u32, class: u32) -> bool {
    let one_of = |bits: u32| wanted & bits == 0 || wanted & class & bits != 0;
    one_of(SIDES) && one_of(!SIDES)
}

/// A buff's time left as its icon has it (`FUN_1405b9740`, texts `0x78724` to `0x7872b`: `%dw`, `%dd`, `%dh`, `%dm`, `%ds`,
/// `%.1fs`), in the largest unit it fills, rounded down. The last second is "0s", or with `ShowMS` tenths without the 0
/// before the point.
fn time_text(ms: u32, show_ms: bool) -> String {
    const UNITS: [(u32, char); 5] = [(604_800_000, 'w'), (86_400_000, 'd'), (3_600_000, 'h'), (60_000, 'm'), (1000, 's')];
    if ms == 0 {
        return String::new();
    }
    match UNITS.iter().find(|u| ms >= u.0) {
        Some((unit, letter)) => format!("{}{letter}", ms / unit),
        None if show_ms => format!("{:.1}s", ms as f32 * 0.001)[1..].to_owned(),
        None => "0s".to_owned(),
    }
}

fn icon(u: &Units, w: &Window, b: &Buff) -> BuffIcon {
    let border = |k: &str| w.attr(k).filter(|_| w.has_flag("ShowBuffTypeBorder")).unwrap_or_default().to_owned();
    let left = if w.has_flag("DoNotShowTimeRemaining") { 0 } else { u.buff_time_remaining_ms(b) };
    BuffIcon {
        id: b.id,
        icon: u.spells.icon(b.spell4_id).to_string(),
        class: b.class,
        time: time_text(left, w.has_flag("ShowMS")),
        count: b.count,
        buff_border: border("BuffOverlaySprite"),
        debuff_border: border("DebuffOverlaySprite"),
        ..BuffIcon::default()
    }
}

/// `SetUnit` (`FUN_1405bac80`): the container shows the buffs of `unit`, those there are at once, newest first. The unit it
/// has already changes nothing.
pub(crate) fn set_unit(lua: &Lua, container: WindowId, unit: Option<u32>) -> mlua::Result<()> {
    let ui = ui(lua)?;
    let old = match unit {
        Some(id) => ui.buff_units.borrow_mut().insert(container, id),
        None => ui.buff_units.borrow_mut().remove(&container),
    };
    if old == unit {
        return Ok(());
    }
    let icons: Vec<_> = ui.tree.borrow().buff_icons(container).iter().map(|i| i.0).collect();
    destroy(&ui, &icons);
    if let (Some(u), Some(unit)) = (units(lua), unit) {
        add(&ui, &u, container, u.buffs(unit).iter());
        ui.tree.borrow_mut().arrange_buff_icons(container);
    }
    Ok(())
}

fn destroy(ui: &UiHost, icons: &[WindowId]) {
    for &id in icons {
        let gone = ui.tree.borrow_mut().destroy(id);
        ui.forget(&gone);
    }
}

/// Gives `container` an icon for each of `buffs` it asks for.
fn add<'a>(ui: &UiHost, u: &Units, container: WindowId, buffs: impl Iterator<Item = &'a Buff>) {
    let mut tree = ui.tree.borrow_mut();
    let Some(w) = tree.get(container) else { return };
    let wanted = WANTED.iter().filter(|(name, _)| w.has_flag(name)).fold(0, |bits, (_, bit)| bits | bit);
    let icons: Vec<_> = buffs.filter(|b| shows(wanted, b.class)).map(|b| icon(u, w, b)).collect();
    for i in icons {
        tree.add_buff_icon(container, i);
    }
}

/// Each frame: the containers' icons follow their units' buffs. A new buff's goes to the end of the row
/// (`FUN_1405bbc70`); one whose buff is over is told so (`BuffRemoved`, `FUN_1405b9d00`), closes up and goes.
pub(crate) fn update(lua: &Lua) {
    let (Ok(ui), Some(u)) = (ui(lua), units(lua)) else { return };
    let containers: Vec<_> = ui.buff_units.borrow().iter().map(|(&w, &unit)| (w, unit)).collect();
    for (container, unit) in containers {
        let buffs = u.buffs(unit);
        let icons: Vec<_> =
            ui.tree.borrow().buff_icons(container).iter().filter(|i| !i.1.gone).map(|i| (i.0, i.1.id)).collect();
        if icons.is_empty() && buffs.is_empty() && ui.tree.borrow().buff_icons(container).is_empty() {
            continue;
        }
        let known: HashSet<u32> = icons.iter().map(|i| i.1).collect();
        let mut new: Vec<_> = buffs.iter().filter(|b| !known.contains(&b.id)).collect();
        new.sort_by_key(|b| b.id);
        add(&ui, &u, container, new.into_iter());
        let mut over = Vec::new();
        {
            let mut tree = ui.tree.borrow_mut();
            for (window, id) in icons {
                let now = tree.get(container).and_then(|w| Some(icon(&u, w, buffs.iter().find(|b| b.id == id)?)));
                match now {
                    Some(now) => tree.with_buff_icon(window, |b| *b = BuffIcon { since: b.since, ..now }),
                    None => {
                        tree.end_buff_icon(window);
                        over.push(window);
                    }
                }
            }
        }
        for window in over {
            if let Err(e) = deliver(lua, window, "BuffRemoved", Vec::new()) {
                log::warn!(target: "lua", "BuffRemoved: {e}");
            }
        }
        let closed = ui.tree.borrow_mut().arrange_buff_icons(container);
        destroy(&ui, &closed);
    }
}

/// The spell of the buff icon `window` shows, for its tooltip (`FUN_1405b9fa0`): `None` for another window, and
/// `Some(None)` without a buff.
pub(crate) fn spell(lua: &Lua, window: WindowId) -> Option<Option<u32>> {
    Some(shown(lua, window)?.map(|b| b.spell4_id))
}

fn shown(lua: &Lua, window: WindowId) -> Option<Option<Buff>> {
    let ui = ui(lua).ok()?;
    let tree = ui.tree.borrow();
    let w = tree.get(window)?;
    let icon = w.buff.as_ref()?;
    let unit = ui.buff_units.borrow().get(&w.parent()?).copied();
    Some(unit.filter(|_| !icon.gone).and_then(|unit| units(lua)?.buffs(unit).into_iter().find(|b| b.id == icon.id)))
}

/// `FUN_1405ba010`: the right button let go of on a buff's icon asks the server to end its last cast
/// (`FUN_14039cda0`): with a player, a spell of class 14 or 36, and one of cast method 10 only at the player.
///
/// **PROVISIONAL**: `FUN_1405bcf50`, which holds it back for some windows, is not read.
pub(crate) fn mouse_up(lua: &Lua, window: WindowId, button: i64) {
    if button != MouseButton::Right as i64 {
        return;
    }
    let (Some(Some(buff)), Some(u)) = (shown(lua, window), units(lua)) else { return };
    let Some(cast) = buff.casting_ids.last().and_then(|&id| u.cast(id)) else { return };
    let Some(spell) = u.spells().get(cast.spell4_id) else { return };
    let own = spell.cast_method != 10 || u.player() == Some(cast.target);
    if u.player().is_some() && matches!(spell.spell_class, 14 | 36) && own {
        u.push_request(ClientRequest::CancelBuff(openstar_wire::CancelBuff { casting_id: cast.casting_id }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_container_that_names_no_side_takes_both() {
        // The target frame's: dispel classes only.
        let buffs = class::BUFF_DISPELLABLE | class::BUFF_NON_DISPELLABLE | class::BUFF_RIGHT_CLICK_OK;
        assert!(shows(buffs, class::BENEFICIAL | class::BUFF_RIGHT_CLICK_OK));
        assert!(!shows(buffs, class::HARMFUL | class::DEBUFF_DISPELLABLE));
        assert!(!shows(buffs, class::BENEFICIAL), "a spell of no dispel class");
        assert!(shows(class::BENEFICIAL, class::BENEFICIAL));
        assert!(!shows(class::BENEFICIAL | class::BUFF_DISPELLABLE, class::HARMFUL | class::BUFF_DISPELLABLE));
    }

    #[test]
    fn time_is_written_in_its_largest_unit() {
        let text = |ms| time_text(ms, false);
        assert_eq!([0, 400, 1999, 59_999, 60_000, 7_300_000].map(text), ["", "0s", "1s", "59s", "1m", "2h"]);
        assert_eq!([90_000_000, 1_300_000_000].map(text), ["1d", "2w"]);
        assert_eq!(time_text(540, true), ".5s");
    }
}
