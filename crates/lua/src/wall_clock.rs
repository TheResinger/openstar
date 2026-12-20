//! `GameLib.GetLocalTime` and `GameLib.GetServerTime`: the wall clock as a date table.
//!
//! Both build their table with `FUN_1406f7570` from a Win32 `SYSTEMTIME`: `nYear`, `nMonth`, `nDay`, `nDayOfWeek`
//! (`wDayOfWeek + 1`, so Sunday is 1), `nHour`, `nMinute`, `nSecond`, and `strFormattedTime`, the time as
//! `GetTimeFormatW` gives it for the client's locale (`FUN_14034c150`, LCID `DAT_140c7aac0 + 0xc`, default format),
//! left out when formatting fails.
//!
//! - `GetLocalTime` (`FUN_1406f7920`): Win32 `GetLocalTime`.
//! - `GetServerTime` (`FUN_1406f78b0`): `GetSystemTimeAsFileTime` plus the server offset `DAT_140c658b8`, through
//!   `FileTimeToSystemTime`. The offset is set from 0x0117 CharacterList's first field, the server's `FILETIME`,
//!   less the client's (`FUN_140021540`); it is 0 before any list, so the time is UTC.
//!
//! The library reads no clock itself: the host attaches a [`WallClock`] to the [`GameInfo`](crate::GameInfo). Without
//! one, both natives raise.
//!
//! **PROVISIONAL**: if `FileTimeToSystemTime` fails (a time past the year 30827) the client builds its table from an
//! uninitialised `SYSTEMTIME`; here every field is 0.

use mlua::{Lua, Table};

/// A Win32 `SYSTEMTIME`'s fields.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CivilTime {
    pub year: u16,
    pub month: u16,
    /// 0 Sunday .. 6 Saturday.
    pub day_of_week: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub millis: u16,
}

/// The host's wall clock.
pub trait WallClock: std::fmt::Debug {
    /// Win32 `GetLocalTime`.
    fn local_now(&self) -> CivilTime;
    /// Win32 `GetSystemTimeAsFileTime`: 100 ns ticks since 1601-01-01 UTC.
    fn utc_now(&self) -> u64;
    /// `GetTimeFormatW(locale, 0, time, NULL, ...)`, `None` when it fails.
    fn format_time(&self, time: &CivilTime) -> Option<String>;
}

/// `FileTimeToSystemTime`: `None` for a time with the top bit set, which it refuses.
pub fn civil_from_filetime(ft: u64) -> Option<CivilTime> {
    if ft >> 63 != 0 {
        return None;
    }
    let ms_total = ft / 10_000;
    let millis = (ms_total % 1000) as u16;
    let secs = ms_total / 1000;
    let days = secs / 86_400;
    let rem = secs % 86_400;
    // 1601-01-01 was a Monday.
    let day_of_week = ((days + 1) % 7) as u16;
    // Days since 0000-03-01 in the proleptic Gregorian calendar: 1601-01-01 is day 584_694.
    let z = days as i64 + 584_694;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u16;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u16;
    let year = (yoe + era * 400 + i64::from(month <= 2)) as u16;
    Some(CivilTime {
        year,
        month,
        day_of_week,
        day,
        hour: (rem / 3600) as u16,
        minute: (rem % 3600 / 60) as u16,
        second: (rem % 60) as u16,
        millis,
    })
}

/// A `Time` (`FUN_140184510`): a `FILETIME`. `__eq` / `__lt` (`FUN_140184850` / `FUN_1401848d0`) compare it as an
/// unsigned number; `__tostring` (`FUN_1401846b0`) is the local date and time in the user's locale
/// (`FileTimeToLocalFileTime`, `GetDateFormatW` + " " + `GetTimeFormatW`).
/// **PROVISIONAL:** the string is the UTC time, the date as `M/D/YYYY` (the en-US short date) and the time through
/// the host's [`WallClock::format_time`] (`H:MM:SS` without a clock); the host's time zone is not applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaTime(pub u64);

impl mlua::UserData for LuaTime {
    fn add_methods<M: mlua::UserDataMethods<Self>>(m: &mut M) {
        fn time_of(v: &mlua::Value) -> Option<u64> {
            match v {
                mlua::Value::UserData(ud) => ud.borrow::<LuaTime>().ok().map(|t| t.0),
                _ => None,
            }
        }
        m.add_meta_function(mlua::MetaMethod::Eq, |_, (a, b): (mlua::Value, mlua::Value)| {
            Ok(matches!((time_of(&a), time_of(&b)), (Some(a), Some(b)) if a == b))
        });
        m.add_meta_function(mlua::MetaMethod::Lt, |_, (a, b): (mlua::Value, mlua::Value)| {
            Ok(matches!((time_of(&a), time_of(&b)), (Some(a), Some(b)) if a < b))
        });
        m.add_meta_method(mlua::MetaMethod::ToString, |lua, this, ()| {
            let Some(t) = civil_from_filetime(this.0) else {
                return Err(mlua::Error::runtime("Could not convert time to a SDateTime"));
            };
            let clock = crate::unit::units(lua).and_then(|u| u.wall_clock.borrow().clone());
            let time = clock.and_then(|c| c.format_time(&t)).unwrap_or_else(|| {
                format!("{}:{:02}:{:02}", t.hour, t.minute, t.second)
            });
            Ok(format!("{}/{}/{} {time}", t.month, t.day, t.year))
        });
    }
}

impl crate::unit::Units {
    /// Gives the store the host's wall clock, which the path manager's last change (0x06BC, `mgr + 0x30`) is
    /// timed by. Shared across threads, as the store is built on a loading thread.
    pub fn set_wall_clock(&self, clock: std::sync::Arc<dyn WallClock + Send + Sync>) {
        *self.wall_clock.borrow_mut() = Some(clock);
    }

    /// `GetSystemTimeAsFileTime` from the store's wall clock, `None` without one.
    pub(crate) fn utc_now(&self) -> Option<u64> {
        self.wall_clock.borrow().as_ref().map(|c| c.utc_now())
    }
}

/// `FUN_1406f7570`.
fn time_table(lua: &Lua, clock: &dyn WallClock, t: &CivilTime) -> mlua::Result<Table> {
    let table = lua.create_table()?;
    table.set("nYear", t.year)?;
    table.set("nMonth", t.month)?;
    table.set("nDay", t.day)?;
    table.set("nDayOfWeek", t.day_of_week + 1)?;
    table.set("nHour", t.hour)?;
    table.set("nMinute", t.minute)?;
    table.set("nSecond", t.second)?;
    if let Some(s) = clock.format_time(t) {
        table.set("strFormattedTime", s)?;
    }
    Ok(table)
}

fn clock_of(info: &crate::GameInfo) -> mlua::Result<std::rc::Rc<dyn WallClock>> {
    info.wall_clock
        .borrow()
        .clone()
        .ok_or_else(|| mlua::Error::runtime("GameLib time natives need a wall clock (GameInfo::wall_clock)"))
}

/// Adds `GetLocalTime` and `GetServerTime` to `GameLib`.
pub(crate) fn add_time_natives(lua: &Lua, t: &Table, info: std::rc::Rc<crate::GameInfo>) -> mlua::Result<()> {
    let i = std::rc::Rc::clone(&info);
    // FUN_1406f7920.
    t.set(
        "GetLocalTime",
        lua.create_function(move |lua, ()| {
            let clock = clock_of(&i)?;
            time_table(lua, &*clock, &clock.local_now())
        })?,
    )?;
    // FUN_1406f78b0.
    t.set(
        "GetServerTime",
        lua.create_function(move |lua, ()| {
            let clock = clock_of(&info)?;
            let ft = clock.utc_now().wrapping_add(info.server_time_offset.get() as u64);
            time_table(lua, &*clock, &civil_from_filetime(ft).unwrap_or_default())
        })?,
    )?;
    Ok(())
}
