//! `GameLib.GetLocalTime` / `GetServerTime` over a fake wall clock, and `FileTimeToSystemTime`'s calendar.

use std::rc::Rc;

use openstar_lua::wall_clock::{civil_from_filetime, CivilTime, WallClock};
use openstar_lua::{GameInfo, GameLib, LuaRuntime};

/// 2024-02-29 13:05:09.250 UTC, a Thursday.
const LEAP_DAY: u64 = 133_536_855_092_500_000;

#[derive(Debug)]
struct FakeClock {
    local: CivilTime,
    utc: u64,
    format: bool,
}

impl WallClock for FakeClock {
    fn local_now(&self) -> CivilTime {
        self.local
    }
    fn utc_now(&self) -> u64 {
        self.utc
    }
    fn format_time(&self, t: &CivilTime) -> Option<String> {
        self.format.then(|| format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second))
    }
}

fn runtime(clock: Option<FakeClock>) -> (LuaRuntime, Rc<GameInfo>) {
    let info = Rc::new(GameInfo::default());
    if let Some(c) = clock {
        *info.wall_clock.borrow_mut() = Some(Rc::new(c));
    }
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(GameLib::new(Rc::clone(&info))).unwrap();
    rt.eval("t", "GameLib = require 'GameLib'").unwrap();
    (rt, info)
}

fn fields(rt: &LuaRuntime, call: &str) -> String {
    let v = rt.eval(
        "t",
        &format!(
            "local t = {call} return string.format('%d-%d-%d dow%d %d:%d:%d %s', t.nYear, t.nMonth, t.nDay, \
             t.nDayOfWeek, t.nHour, t.nMinute, t.nSecond, tostring(t.strFormattedTime))"
        ),
    )
    .unwrap();
    v.into_iter().next().and_then(|v| v.as_string().map(|s| s.to_string_lossy())).unwrap()
}

#[test]
fn filetime_calendar() {
    assert_eq!(
        civil_from_filetime(0),
        Some(CivilTime { year: 1601, month: 1, day_of_week: 1, day: 1, ..CivilTime::default() })
    );
    // 1970-01-01 00:00:00, a Thursday.
    assert_eq!(
        civil_from_filetime(116_444_736_000_000_000),
        Some(CivilTime { year: 1970, month: 1, day_of_week: 4, day: 1, ..CivilTime::default() })
    );
    assert_eq!(
        civil_from_filetime(LEAP_DAY),
        Some(CivilTime { year: 2024, month: 2, day_of_week: 4, day: 29, hour: 13, minute: 5, second: 9, millis: 250 })
    );
    assert_eq!(civil_from_filetime(1 << 63), None);
}

#[test]
fn local_time_table() {
    let local = CivilTime { year: 2026, month: 12, day_of_week: 0, day: 13, hour: 9, minute: 7, second: 3, millis: 0 };
    let (rt, _) = runtime(Some(FakeClock { local, utc: LEAP_DAY, format: true }));
    // nDayOfWeek is wDayOfWeek + 1: Sunday is 1.
    assert_eq!(fields(&rt, "GameLib.GetLocalTime()"), "2026-12-13 dow1 9:7:3 09:07:03");
}

#[test]
fn server_time_is_utc_plus_the_offset() {
    let (rt, info) = runtime(Some(FakeClock { local: CivilTime::default(), utc: LEAP_DAY, format: false }));
    // No offset yet: UTC; no formatted time when formatting fails.
    assert_eq!(fields(&rt, "GameLib.GetServerTime()"), "2024-2-29 dow5 13:5:9 nil");
    // The server an hour behind the client.
    info.set_server_filetime(LEAP_DAY - 36_000_000_000, LEAP_DAY);
    assert_eq!(fields(&rt, "GameLib.GetServerTime()"), "2024-2-29 dow5 12:5:9 nil");
}

#[test]
fn natives_raise_without_a_clock() {
    let (rt, _) = runtime(None);
    assert!(rt.eval("t", "GameLib.GetLocalTime()").is_err());
}
