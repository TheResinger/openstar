//! The local player's spell thresholds: the tap, hold and charge-and-release stages of a threshold ability (cast
//! methods 2, 6 and 7), the four S2C messages that drive them, the Apollo events they fire and
//! `GameLib.GetSpellThresholdTimePrcntDone`, which the stock `CastBar` addon reads.
//!
//! The client keeps a `0xb0`-byte entry per threshold spell in a map at `world + 0x1588`, keyed by `spell4_id`:
//! `+0x00` the current 0-based threshold index (i32), `+0x04` the final-reached flag, `+0x08` the window-expired
//! flag, `+0x10` `spell4_base_id`, `+0x14` `cooldown_spell4_id`, `+0x18` `casting_id`, `+0x20` the overall window
//! timer and `+0x68` the stage timer. The spell data comes from the spell descriptor ([`SpellCast`]): its cast method
//! (`+0x18`, `Spell4Base.castMethod`), its threshold time (`+0x184`, `Spell4.thresholdTime`) and its
//! `Spell4Thresholds` rows (`spellMgr + 0x788`; `FUN_140564f40(spell, i)` the row at `i`, `FUN_140564fb0(spell)` the
//! row count; a row's duration is `thresholdDuration`).
//!
//! - 0x0816 SpellThresholdStart (`FUN_1403be940` -> `FUN_1403be620`, `spec/protocol/0x0816-SpellThresholdStart.md`):
//!   ignored for spell 0, an unknown spell, or one that already has an entry. Creates the entry with the three ids,
//!   arms the window timer for `thresholdTime` ms and, for cast method 2 (row 0) or 7 (row 1), the stage timer for
//!   that row's duration when the row exists; fires `StartSpellThreshold(idSpell, nMaxThresholds, eCastMethod)`
//!   with the row count + 1 (the row count for method 7).
//! - 0x0817 SpellThresholdUpdate (`FUN_1403bea90`): for a spell with an entry, stores the index (read as `s8`),
//!   clears `+0x08` and fires `UpdateSpellThreshold(idSpell, index + 1)`. With `n` the row count (minus 1 for method
//!   7): below `n` on method 7, restarts the stage timer for [`Units::threshold_duration_ms`] and fires
//!   `StartSpellThreshold(idSpell, n, 7)`; at or past `n` sets `+0x04`.
//! - The window timer's expiry (`FUN_1403bf2c0`) sets `+0x08`, then for every method but 7 runs the clear path
//!   (`FUN_1403bf4e0(world, spell, 0)`). It runs when [`Units::set_clock`] passes the deadline.
//! - 0x0814 SpellThresholdClear (`FUN_1403bee40` -> `FUN_1403bf4e0`): removes the entry and fires
//!   `ClearSpellThreshold(idSpell)`.
//! - 0x0815 SpellThresholdCancel (`FUN_1403bed60` -> `FUN_1403bef30(world, spell, 0)` -> `FUN_1403bf2c0`): the window
//!   timer's expiry path, without the C2S 0x0801 CancelCast (`spec/protocol/0x0815-SpellThresholdCancel.md`).
//! - `GameLib.GetSpellThresholdTimePrcntDone(idSpell)` (`FUN_1406fad90` -> `FUN_1403c0340`): see
//!   [`Units::threshold_percent_done`].
//!
//! The events fire unless the spell descriptor's `+0x10c & 0x40` is set. **PROVISIONAL**: which `Spell4` /
//! `Spell4Base` column sets that bit is not known (`FUN_140568540` fills `+0x10c` bits 0..4 from `Spell4.uiFlags`,
//! [`openstar_rules::buff`], and bit 26 from the target mechanic; bit 6 was not traced), so they always fire.
//!
//! **PROVISIONAL**: a 0-ms window timer is armed as any other and expires on the next clock advance; 0x0815 leaves
//! the window timer armed (`FUN_1403bef30` calls the callback, it does not cancel the timer), so on method 7 its
//! later expiry sets `+0x08` again; the stage timer's own expiry callback was not traced and does nothing here.
//!
//! Not built: the action-bar shortcut refresh (`FUN_1403c1f50`), the predicted cooldowns 0x0814's `start_cooldown`
//! and a method-6 final threshold start (`FUN_14046b1e0`), the method-2 work in `FUN_1403bf2c0`, `FUN_1403c0760`,
//! `FUN_1405ca390`, the `world + 0x15c0` map, and the threshold release / cancel requests that send 0x0801
//! (`FUN_1403bef30` with a reason, `FUN_1403be120`).

use std::collections::HashMap;

use mlua::{Lua, Table, Value};
use openstar_rules::cast::method;
use openstar_rules::SpellCast;
use openstar_wire::AnyMessage;

use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// Cast method 6 (charge and release, `FUN_1403c0210` / `FUN_1403c0340`).
const CHARGE: u32 = 6;

/// One threshold entry (`world + 0x1588`, 0xb0 bytes).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ThresholdEntry {
    /// `+0x00`: the current 0-based threshold index.
    pub index: i32,
    /// `+0x04`: the final threshold was reached.
    pub final_reached: bool,
    /// `+0x08`: the window timer ran out (or 0x0815 cancelled it).
    pub window_expired: bool,
    /// `+0x10`.
    pub spell4_base_id: u32,
    /// `+0x14`: the spell whose cooldown the clear path starts (0: the threshold spell).
    pub cooldown_spell4_id: u32,
    /// `+0x18`: the server's cast id.
    pub casting_id: u32,
    /// `+0x20`: the client clock (ms) the overall window ends at, `None` once it has fired.
    pub window_deadline: Option<u32>,
    /// `+0x68`: the client clock (ms) the current stage ends at, `None` when not armed.
    pub stage_deadline: Option<u32>,
}

/// The threshold entries by `spell4_id`, kept in [`Units`].
pub type ThresholdMap = std::cell::RefCell<HashMap<u32, ThresholdEntry>>;

/// `FUN_140195f70`: a timer's ms left at `now`, 0 when unarmed or past.
fn remaining(deadline: Option<u32>, now: u32) -> u32 {
    deadline.map_or(0, |d| d.wrapping_sub(now) as i32).max(0) as u32
}

impl Units {
    fn threshold_spell(&self, spell4_id: u32) -> Option<SpellCast> {
        if spell4_id == 0 {
            return None;
        }
        self.spells.get(spell4_id).copied()
    }

    /// The duration of row `i` of the spell's `Spell4Thresholds` (`FUN_140564f40`), `None` without the row.
    fn threshold_row_ms(&self, spell4_id: u32, i: i32) -> Option<u32> {
        let i = usize::try_from(i).ok()?;
        self.spells.thresholds(spell4_id).get(i).map(|&(_, ms)| ms)
    }

    /// The entry of a threshold spell, if it has one.
    pub fn spell_threshold(&self, spell4_id: u32) -> Option<ThresholdEntry> {
        self.thresholds.borrow().get(&spell4_id).copied()
    }

    /// Fires a threshold event unless the descriptor's `+0x10c & 0x40` (PROVISIONAL: always).
    fn fire_threshold(&self, name: &'static str, args: Vec<EventArg>) {
        self.fire(name, args);
    }

    /// `FUN_1403c0210`: the current threshold's duration in ms. 0 for spell 0 or an unknown spell. For a cast method
    /// other than 2 and 6 with an entry: the index (minus 1 once the final threshold is reached), plus 1 on method
    /// 7, names a `Spell4Thresholds` row whose non-zero duration is the answer. Otherwise `thresholdTime`.
    pub fn threshold_duration_ms(&self, spell4_id: u32) -> u32 {
        let Some(spell) = self.threshold_spell(spell4_id) else { return 0 };
        if !matches!(spell.cast_method, method::PRESS_HOLD | CHARGE) {
            if let Some(e) = self.spell_threshold(spell4_id) {
                let mut i = e.index - i32::from(e.final_reached);
                if i != -1 {
                    if spell.cast_method == method::CHARGE_RELEASE {
                        i += 1;
                    }
                    if let Some(ms) = self.threshold_row_ms(spell4_id, i).filter(|&ms| ms != 0) {
                        return ms;
                    }
                }
            }
        }
        spell.threshold_time_ms
    }

    /// `FUN_1403c0340` (`GameLib.GetSpellThresholdTimePrcntDone`): 0 for spell 0, an unknown spell or one without an
    /// entry; 1 once the window has expired; else `(total - remaining) / total` with total
    /// [`Self::threshold_duration_ms`] (0 when that is 0) and remaining the window timer's ms left on cast method 2
    /// or 6, the stage timer's on 7, and 0 otherwise.
    pub fn threshold_percent_done(&self, spell4_id: u32) -> f32 {
        let Some(spell) = self.threshold_spell(spell4_id) else { return 0.0 };
        let Some(e) = self.spell_threshold(spell4_id) else { return 0.0 };
        if e.window_expired {
            return 1.0;
        }
        let total = self.threshold_duration_ms(spell4_id);
        if total == 0 {
            return 0.0;
        }
        let now = self.clock();
        let left = match spell.cast_method {
            method::PRESS_HOLD | CHARGE => remaining(e.window_deadline, now),
            method::CHARGE_RELEASE => remaining(e.stage_deadline, now),
            _ => 0,
        };
        (total as f32 - left as f32) / total as f32
    }

    /// 0x0816 (`FUN_1403be620`).
    fn threshold_start(&self, m: &openstar_wire::SpellThresholdStart) {
        let id = m.spell4_id;
        let Some(spell) = self.threshold_spell(id) else { return };
        if self.thresholds.borrow().contains_key(&id) {
            return;
        }
        let now = self.clock();
        let stage_row = match spell.cast_method {
            method::PRESS_HOLD => self.threshold_row_ms(id, 0),
            method::CHARGE_RELEASE => self.threshold_row_ms(id, 1),
            _ => None,
        };
        // The wire struct still carries the codec's names: `unknown_4` is `spell4_base_id`, `unknown_8`
        // `cooldown_spell4_id` and `unknown_c` `casting_id` (spec/protocol/0x0816-SpellThresholdStart.md).
        let entry = ThresholdEntry {
            spell4_base_id: m.unknown_4,
            cooldown_spell4_id: m.unknown_8,
            casting_id: m.unknown_c,
            window_deadline: Some(now.wrapping_add(spell.threshold_time_ms)),
            stage_deadline: stage_row.map(|ms| now.wrapping_add(ms)),
            ..ThresholdEntry::default()
        };
        self.thresholds.borrow_mut().insert(id, entry);
        let rows = self.spells.thresholds(id).len() as i64;
        let count = if spell.cast_method == method::CHARGE_RELEASE { rows } else { rows + 1 };
        self.fire_threshold(
            "StartSpellThreshold",
            vec![EventArg::Int(id.into()), EventArg::Int(count), EventArg::Int(spell.cast_method.into())],
        );
    }

    /// 0x0817 (`FUN_1403bea90`).
    fn threshold_update(&self, spell4_id: u32, threshold_index: u8) {
        let index = i32::from(threshold_index as i8);
        {
            let mut map = self.thresholds.borrow_mut();
            let Some(e) = map.get_mut(&spell4_id) else { return };
            e.index = index;
            e.window_expired = false;
        }
        let args = vec![EventArg::Int(spell4_id.into()), EventArg::Int((index + 1).into())];
        self.fire_threshold("UpdateSpellThreshold", args);
        let cast_method = self.threshold_spell(spell4_id).map_or(0, |s| s.cast_method);
        let mut n = self.spells.thresholds(spell4_id).len() as i32;
        if cast_method == method::CHARGE_RELEASE {
            n -= 1;
        }
        if index < n {
            if cast_method == method::CHARGE_RELEASE {
                let deadline = self.clock().wrapping_add(self.threshold_duration_ms(spell4_id));
                if let Some(e) = self.thresholds.borrow_mut().get_mut(&spell4_id) {
                    e.stage_deadline = Some(deadline);
                }
                self.fire_threshold(
                    "StartSpellThreshold",
                    vec![EventArg::Int(spell4_id.into()), EventArg::Int(n.into()), EventArg::Int(7)],
                );
            }
        } else if let Some(e) = self.thresholds.borrow_mut().get_mut(&spell4_id) {
            // PROVISIONAL: the method-6 predicted cooldown (`FUN_14046b1e0`) is not started.
            e.final_reached = true;
        }
    }

    /// `FUN_1403bf4e0`: removes the entry and fires `ClearSpellThreshold`. **PROVISIONAL**: spell 0 and an unknown
    /// spell (whose descriptor flag the gate reads) are ignored, and a known spell without an entry still fires, as
    /// the spec describes no early return for a missing entry; the shortcut refresh and cooldown are not built.
    fn threshold_clear(&self, spell4_id: u32) {
        if self.threshold_spell(spell4_id).is_none() {
            return;
        }
        self.thresholds.borrow_mut().remove(&spell4_id);
        self.fire_threshold("ClearSpellThreshold", vec![EventArg::Int(spell4_id.into())]);
    }

    /// `FUN_1403bf2c0`: the window ran out (its timer, or 0x0815).
    fn threshold_window_expired(&self, spell4_id: u32) {
        let cast_method = {
            let mut map = self.thresholds.borrow_mut();
            let Some(e) = map.get_mut(&spell4_id) else { return };
            e.window_expired = true;
            self.spells.get(spell4_id).map_or(0, |s| s.cast_method)
        };
        if cast_method != method::CHARGE_RELEASE {
            self.threshold_clear(spell4_id);
        }
    }

    /// Fires the window timers the clock has passed, in deadline order.
    pub(crate) fn expire_spell_thresholds(&self) {
        let now = self.clock();
        let mut due: Vec<(u32, u32)> = {
            let mut map = self.thresholds.borrow_mut();
            map.iter_mut()
                .filter_map(|(&id, e)| {
                    let d = e.window_deadline?;
                    (now.wrapping_sub(d) as i32 >= 0).then(|| {
                        e.window_deadline = None;
                        (d, id)
                    })
                })
                .collect()
        };
        due.sort_unstable();
        for (_, id) in due {
            self.threshold_window_expired(id);
        }
    }

    /// Applies `msg` if it is 0x0814..0x0817; returns whether it was.
    pub(crate) fn apply_spell_threshold(&self, msg: &AnyMessage) -> bool {
        match msg {
            // PROVISIONAL: `unknown_4` (`start_cooldown`) would start the predicted cooldown; not built.
            AnyMessage::SpellThresholdClear(m) => self.threshold_clear(m.spell4_id),
            AnyMessage::SpellThresholdCancel(m) => {
                if m.spell4_id != 0 && self.threshold_spell(m.spell4_id).is_some() {
                    self.threshold_window_expired(m.spell4_id);
                }
            }
            AnyMessage::SpellThresholdStart(m) => self.threshold_start(m),
            AnyMessage::SpellThresholdUpdate(m) => self.threshold_update(m.spell4_id, m.threshold_index),
            _ => return false,
        }
        true
    }
}

/// Adds `GetSpellThresholdTimePrcntDone` to `GameLib`.
pub(crate) fn add_spell_threshold_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_1406fad90: the argument as a number (numeric strings converted, anything else 0), truncated.
    t.set(
        "GetSpellThresholdTimePrcntDone",
        lua.create_function(|lua, v: Value| {
            let id = match v {
                Value::Integer(n) => n as i32,
                Value::Number(n) => n as i64 as i32,
                Value::String(s) => s.to_str()?.trim().parse::<f64>().map_or(0, |n| n as i64 as i32),
                _ => 0,
            };
            Ok(units(lua).map_or(0.0, |u| u.threshold_percent_done(id as u32)))
        })?,
    )?;
    Ok(())
}
