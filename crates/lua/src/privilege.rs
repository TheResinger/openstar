//! The account's privilege restrictions: the account item manager's end times (`*(DAT_140c635f0 + 0x15d0)`
//! `+0x1e8 + privilege * 8`, four of them) from 0x0971 AccountPrivilegeRestrictionUpdate (`FUN_140007180`,
//! `spec/protocol/0x0971-AccountPrivilegeRestrictionUpdate.md`), and `GameLib.IsPrivilegeRestricted`
//! (`FUN_140708710`).
//!
//! 0x0971 stores the system FILETIME plus `days` (`FUN_1401e82f0`, as 0x096E's key time) for a privilege below 4
//! and fires `AccountPrivilegeRestrictionUpdate(ePrivilege, fSeconds, bRestricted)` (`"ifb"`: the seconds are
//! `days * 86400.0`, the flag `FUN_140007220`'s check). `IsPrivilegeRestricted(nPrivilege = 4)` reads an integer
//! when an argument other than nil is given and is true while the FILETIME is before the stored time; 4 and above
//! (so also no argument) are false.
//!
//! **PROVISIONAL:** the end time is measured on the client clock from 0x0971's arrival rather than the system
//! clock (as `daily_login` does for the key time). A negative privilege, which the client indexes the times with
//! unchecked, reads false.

use mlua::{Lua, Table, Value};
use openstar_wire::{AccountPrivilegeRestrictionUpdate, AnyMessage};

use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// The privileges the manager keeps (`FUN_140007180` / `FUN_140007220`: below 4).
pub const PRIVILEGES: usize = 4;
/// FILETIME ticks (100 ns) per day and per millisecond.
const TICKS_PER_DAY: i64 = 864_000_000_000;
const TICKS_PER_MS: i64 = 10_000;

/// One privilege's end time: the client clock (ms) 0x0971 arrived at and the FILETIME ticks from then.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Restriction {
    pub from_ms: u32,
    pub ticks: i64,
}

/// `FUN_1401e82f0`'s offset for `days`: whole days in ticks, plus the fraction's ticks computed as a float.
fn ticks_for(days: f32) -> i64 {
    let whole = days as i32;
    let frac = ((days - whole as f32) * 8.64e11_f32) as i64;
    i64::from(whole).wrapping_mul(TICKS_PER_DAY).wrapping_add(frac)
}

impl Units {
    /// `FUN_140007220`: whether `privilege` is restricted now.
    pub fn is_privilege_restricted(&self, privilege: i64) -> bool {
        let Some(i) = usize::try_from(privilege).ok().filter(|&i| i < PRIVILEGES) else { return false };
        let Some(r) = self.privilege_restrictions.get()[i] else { return false };
        let elapsed = i64::from(self.clock().wrapping_sub(r.from_ms)) * TICKS_PER_MS;
        elapsed < r.ticks
    }

    /// 0x0971 (`FUN_140007180`).
    fn privilege_restriction(&self, m: &AccountPrivilegeRestrictionUpdate) {
        let i = usize::from(m.privilege);
        if i >= PRIVILEGES {
            return;
        }
        let mut all = self.privilege_restrictions.get();
        all[i] = Some(Restriction { from_ms: self.clock(), ticks: ticks_for(m.days) });
        self.privilege_restrictions.set(all);
        let seconds = f64::from(m.days * 86400.0);
        self.fire(
            "AccountPrivilegeRestrictionUpdate",
            vec![
                EventArg::Int(i64::from(m.privilege)),
                EventArg::Float(seconds),
                EventArg::Bool(self.is_privilege_restricted(i as i64)),
            ],
        );
    }

    /// Applies `msg` if it is 0x0971; returns whether it was.
    pub(crate) fn apply_privilege(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::AccountPrivilegeRestrictionUpdate(m) => self.privilege_restriction(m),
            other => return self.apply_customer_survey(other),
        }
        true
    }
}

/// Adds `IsPrivilegeRestricted` to `GameLib`.
pub(crate) fn add_privilege_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_140708710: the argument (4 by default) is read only when one other than nil is given.
    t.set(
        "IsPrivilegeRestricted",
        lua.create_function(|lua, args: mlua::MultiValue| {
            let privilege = match args.into_iter().next() {
                Some(v) if !matches!(v, Value::Nil) => crate::chat::check_integer(&v, 1, "IsPrivilegeRestricted")?,
                _ => PRIVILEGES as i64,
            };
            Ok(units(lua).is_some_and(|u| u.is_privilege_restricted(privilege as i32 as i64)))
        })?,
    )?;
    Ok(())
}
