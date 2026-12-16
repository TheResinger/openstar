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
//! 0x096E's f32 is the days until the next premium lockbox key: `FUN_1401e82f0` stores the system FILETIME plus that
//! many days (whole days times 864 000 000 000, the fraction times 8.64e11 as a float) at `+0x1d8`; its 3-bit field
//! is the key status (`+0x1e0`). `AccountItemLib.GetPremiumLockboxKeyInfo` (`FUN_1404e7d00` -> `FUN_140003d80`)
//! gives `{ itemKey, ePremiumKeyStatus, fSecondsUntilNextKey }`: the `Item2` row of the `AccountItem.tbl` row that
//! `GameFormula.tbl` row 0x932's `dataint0` names (its `+0x08`), the status, and `(key - now) / 10 000 000` taken
//! unsigned and rounded to a float. 0x096E then fires `DailyLoginUpdate` (`FUN_140006fc0`) with
//! `{ nLoginDaysTotal, nRewardsAvailable, ...those key fields }` (`FUN_140003c90`).
//!
//! **PROVISIONAL:** the key's time is measured on the client clock from 0x096E's arrival, not the system clock;
//! before any 0x096E the key time is 0, so the seconds come from the host's wall clock when it has one (else 0).
//! The event's `itemKey` is set when the AccountItem names an item, without checking `Item2.tbl`. The rollover
//! timer's own `DailyLoginUpdate` is not fired (the rollovers are counted when read).
//!
//! `AccountItemLib.RequestDailyLoginRewards()` (`FUN_1404e6a80` -> `FUN_1400070f0`) sends 0x078F
//! ClaimDailyLoginRewards (empty, selector 11) unless no reward is available (`FUN_1403e0840` from the day after
//! the claimed one to the login day) and the key status is not 4; `RequestPremiumLockboxKey()` (`FUN_1404e6aa0`)
//! always sends 0x079E ClaimPremiumLockboxKey (empty, selector 11). Neither returns a value.

use std::cell::Cell;

use mlua::{Lua, Table};
use openstar_wire::{AnyMessage, DailyLoginRewardState};

use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// `GameFormula.tbl` row whose `dataint0` is the premium lockbox key's `AccountItem.tbl` row (`0x140003db8`).
const LOCKBOX_KEY_FORMULA: u32 = 0x932;
/// FILETIME ticks (100 ns) per day and per millisecond.
const TICKS_PER_DAY: i128 = 864_000_000_000;
const TICKS_PER_MS: i128 = 10_000;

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
    /// The client clock (ms) 0x096E arrived at, and its key time in FILETIME ticks from then (`+0x1d8`).
    pub key_from: u32,
    pub key_ticks: i64,
    /// `+0x1e0`.
    pub key_status: u8,
}

/// `FUN_1401e82f0`'s offset for `days`: whole days in ticks, plus the fraction's ticks computed as a float.
fn key_ticks(days: f32) -> i64 {
    let whole = days as i32;
    let frac = ((days - whole as f32) * 8.64e11_f32) as i64;
    (whole as i64).wrapping_mul(TICKS_PER_DAY as i64).wrapping_add(frac)
}

/// `0x140003e91..0x140003f59`: `(key - now)` ticks as unsigned, over 10 000 000, as a float.
fn seconds_until(ticks: i128) -> f64 {
    ((ticks as i64 as u64) / 10_000_000) as f32 as f64
}

impl Units {
    /// The `DailyLoginReward.tbl` rows, in table order.
    pub fn with_daily_login_rewards(mut self, rows: Vec<DailyLoginRewardRow>) -> Units {
        self.daily_login_rewards = rows;
        self
    }

    /// 0x096E (`FUN_140005540`).
    fn daily_login_state(&self, m: &DailyLoginRewardState) {
        let now = self.clock();
        self.daily_login.set(DailyLoginState {
            login_day: m.login_days,
            claimed_day: m.claimed_days,
            next_rollover: Some(now.wrapping_add(m.rollover_ms)),
            key_from: now,
            key_ticks: key_ticks(m.days_until_key),
            key_status: m.premium_key_status,
        });
        // FUN_140006fc0 -> FUN_140003c90.
        let mut fields = vec![
            ("nLoginDaysTotal", EventArg::Int(self.daily_login_day().into())),
            ("nRewardsAvailable", EventArg::Int(self.daily_login_rewards_available().len() as i64)),
        ];
        let key_item = self.lockbox_key_item();
        fields.push(("itemKey", if key_item != 0 { EventArg::Item(key_item) } else { EventArg::Nil }));
        fields.push(("ePremiumKeyStatus", EventArg::Int(m.premium_key_status.into())));
        fields.push(("fSecondsUntilNextKey", EventArg::Float(self.seconds_until_next_key(None))));
        self.fire("DailyLoginUpdate", vec![EventArg::Table(fields)]);
    }

    /// The `Item2` id of the premium lockbox key (`FUN_140003d80`), 0 with none.
    pub fn lockbox_key_item(&self) -> u32 {
        let row = self.formulas().int(LOCKBOX_KEY_FORMULA, 0, 0);
        self.account_item_tables.items.get(&row).map_or(0, |r| r.item_id)
    }

    /// `fSecondsUntilNextKey`. Before 0x096E the key time is 0, measured against `wall_now` (FILETIME) if given.
    pub fn seconds_until_next_key(&self, wall_now: Option<u64>) -> f64 {
        let s = self.daily_login.get();
        if s.next_rollover.is_none() {
            return wall_now.map_or(0.0, |now| seconds_until(-(now as i128)));
        }
        let elapsed = i128::from(self.clock().wrapping_sub(s.key_from));
        seconds_until(i128::from(s.key_ticks) - elapsed * TICKS_PER_MS)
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
            other => return self.apply_customer_survey(other),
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

/// Adds `GetDailyLoginRewardsAvailable`, `GetDailyLoginRewards`, `GetLoginDays` and `GetPremiumLockboxKeyInfo` to
/// `AccountItemLib`;
/// `wall_now` gives the host's FILETIME, if it has a clock.
pub(crate) fn add_daily_login_natives(
    lua: &Lua,
    t: &Table,
    wall_now: impl Fn() -> Option<u64> + 'static,
) -> mlua::Result<()> {
    // 0x1404e62b0: the login day (`+0x180`).
    t.set("GetLoginDays", lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.daily_login_day())))?)?;
    // FUN_1404e7d00 -> FUN_140003d80.
    t.set(
        "GetPremiumLockboxKeyInfo",
        lua.create_function(move |lua, ()| {
            let out = lua.create_table()?;
            let Some(u) = units(lua) else { return Ok(out) };
            let item = u.lockbox_key_item();
            if item != 0 && crate::item::data(lua).items.contains_key(&item) {
                out.set("itemKey", crate::item::LuaItem::Data(item))?;
            }
            out.set("ePremiumKeyStatus", u.daily_login.get().key_status)?;
            out.set("fSecondsUntilNextKey", u.seconds_until_next_key(wall_now()))?;
            Ok(out)
        })?,
    )?;
    t.set(
        "RequestDailyLoginRewards",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                if !u.daily_login_rewards_available().is_empty() || u.daily_login.get().key_status == 4 {
                    u.push_request(ClientRequest::ClaimDailyLoginRewards(openstar_wire::ClaimDailyLoginRewards {}));
                }
            }
            Ok(())
        })?,
    )?;
    t.set(
        "RequestPremiumLockboxKey",
        lua.create_function(|lua, ()| {
            if let Some(u) = units(lua) {
                u.push_request(ClientRequest::ClaimPremiumLockboxKey(openstar_wire::ClaimPremiumLockboxKey {}));
            }
            Ok(())
        })?,
    )?;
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
