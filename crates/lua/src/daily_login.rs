//! The account's daily login rewards: the account item manager's day counters (`*(DAT_140c635f0 + 0x15d0)`
//! `+0x180..+0x18c`) from 0x096E DailyLoginRewardState (`FUN_140005540`,
//! `spec/protocol/0x096E-DailyLoginRewardState.md`), and `AccountItemLib.GetDailyLoginRewardsAvailable`
//! (`FUN_1404e65a0`).
//!
//! 0x096E sets the counters and arms a timer for `rollover_ms`; each time it fires (`FUN_140006890`) the login day
//! (`+0x180`) and `+0x184` go up by one and it rearms for 86 400 000 ms. Here the elapsed days are counted when read.
//!
//! `GetDailyLoginRewardsAvailable` lists the `DailyLoginReward.tbl` rows (`FUN_1403e0840`, in table order, stopping
//! at the first row past the login day) whose `loginDay` is after the claimed day (`+0x188`) and at most the login
//! day, whose `dailyLoginRewardTypeEnum` is 0 and whose `rewardObjectValue` names an `AccountItem.tbl` row. Each is
//! `{ nLoginDay, eDailyLoginRewardType, eDailyLoginRewardTier, bRewarded, tReward }` (`FUN_1404e62f0`), `bRewarded`
//! being `loginDay <= claimed day` and `tReward` the account item's fields (`FUN_1404e34b0`).
//!
//! `GetDailyLoginRewards(nFrom = 1, nTo = -1)` (`FUN_1404e67e0`) gives the same rows for `nFrom..=nTo`, `nTo`
//! read unsigned (so by default every row).
//!
//! **Not modelled:** the `DailyLoginUpdate` event (its argument table, `FUN_140003c90`, is not derived), the f32
//! and 3-bit fields of 0x096E (`+0x1d8`, `+0x1e0`) and `RequestDailyLoginRewards`.

use std::cell::Cell;

use mlua::{Lua, Table};
use openstar_wire::{AnyMessage, DailyLoginRewardState};

use crate::unit::{units, Units};

/// `FUN_140006890`'s rearm: one day.
const DAY_MS: u32 = 86_400_000;

/// One `DailyLoginReward.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DailyLoginRewardRow {
    /// `loginDay` (`+0x04`).
    pub login_day: u32,
    /// `dailyLoginRewardTypeEnum` (`+0x08`).
    pub reward_type: u32,
    /// `rewardObjectValue` (`+0x0c`): an `AccountItem.tbl` row for type 0.
    pub reward_object: u32,
    /// `dailyLoginRewardTierEnum` (`+0x10`).
    pub tier: u32,
}

/// The manager's counters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DailyLoginState {
    /// `+0x180`.
    pub login_day: u32,
    /// `+0x188`.
    pub claimed_day: u32,
    /// The client clock (ms) of the next rollover; `None` before 0x096E.
    pub next_rollover: Option<u32>,
}

impl Units {
    /// The `DailyLoginReward.tbl` rows, in table order.
    pub fn with_daily_login_rewards(mut self, rows: Vec<DailyLoginRewardRow>) -> Units {
        self.daily_login_rewards = rows;
        self
    }

    /// 0x096E (`FUN_140005540`).
    fn daily_login_state(&self, m: &DailyLoginRewardState) {
        self.daily_login.set(DailyLoginState {
            login_day: m.login_days,
            claimed_day: m.claimed_days,
            next_rollover: Some(self.clock().wrapping_add(m.rollover_ms)),
        });
    }

    /// The login day (`+0x180`) with the rollovers since 0x096E counted.
    pub fn daily_login_day(&self) -> u32 {
        let s = self.daily_login.get();
        let Some(next) = s.next_rollover else { return s.login_day };
        let since = self.clock().wrapping_sub(next) as i32;
        if since < 0 {
            s.login_day
        } else {
            s.login_day + 1 + since as u32 / DAY_MS
        }
    }

    /// `FUN_1403e0840(from, to)`: the type-0 rows naming an account item whose `loginDay` is in `from..=to`, in
    /// table order, stopping at the first row past `to`.
    pub fn daily_login_rewards_between(&self, from: u32, to: u32) -> Vec<DailyLoginRewardRow> {
        if to < from {
            return Vec::new();
        }
        let mut out = Vec::new();
        for row in &self.daily_login_rewards {
            if row.login_day < from {
                continue;
            }
            if row.login_day > to {
                break;
            }
            if row.reward_type == 0 && self.account_item_tables.items.contains_key(&row.reward_object) {
                out.push(*row);
            }
        }
        out
    }

    /// `FUN_1404e65a0`: the rows from the day after the claimed one up to the login day.
    pub fn daily_login_rewards_available(&self) -> Vec<DailyLoginRewardRow> {
        self.daily_login_rewards_between(self.daily_login.get().claimed_day + 1, self.daily_login_day())
    }

    /// Applies `msg` if it is 0x096E; returns whether it was.
    pub(crate) fn apply_daily_login(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::DailyLoginRewardState(m) => self.daily_login_state(m),
            _ => return false,
        }
        true
    }
}

/// The manager's counters, kept in [`Units`].
pub type DailyLoginCell = Cell<DailyLoginState>;

/// `FUN_1404e62f0`'s rows for `rows`.
fn reward_rows(lua: &Lua, u: &Units, rows: Vec<DailyLoginRewardRow>) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let claimed = u.daily_login.get().claimed_day;
    for row in rows {
        let r = lua.create_table()?;
        r.set("nLoginDay", row.login_day)?;
        r.set("eDailyLoginRewardType", row.reward_type)?;
        r.set("eDailyLoginRewardTier", row.tier)?;
        r.set("bRewarded", row.login_day <= claimed)?;
        let reward = lua.create_table()?;
        if let Some(item) = u.account_item_tables.items.get(&row.reward_object) {
            crate::account_inventory::account_item_fields(lua, u, &reward, item)?;
        }
        r.set("tReward", reward)?;
        out.push(r)?;
    }
    Ok(out)
}

/// Adds `GetDailyLoginRewardsAvailable` and `GetDailyLoginRewards` to `AccountItemLib`.
pub(crate) fn add_daily_login_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "GetDailyLoginRewardsAvailable",
        lua.create_function(|lua, ()| match units(lua) {
            Some(u) => reward_rows(lua, &u, u.daily_login_rewards_available()),
            None => lua.create_table(),
        })?,
    )?;
    // FUN_1404e67e0: `(nFrom = 1, nTo = -1)`, the rows of those days whether claimed or not. Both are read as
    // ints (`FUN_1400f26a0`, defaults 1 and -1 at 0x1404e683d / 0x1404e6851) and passed on unsigned, so the
    // default `nTo` takes every row.
    t.set(
        "GetDailyLoginRewards",
        lua.create_function(|lua, (from, to): (Option<f64>, Option<f64>)| match units(lua) {
            Some(u) => {
                let arg = |v: Option<f64>, default: i32| v.map_or(default, |v| v.floor() as i64 as i32) as u32;
                reward_rows(lua, &u, u.daily_login_rewards_between(arg(from, 1), arg(to, -1)))
            }
            None => lua.create_table(),
        })?,
    )?;
    Ok(())
}
