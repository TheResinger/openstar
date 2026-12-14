//! The client's [`WallClock`] for `GameLib.GetLocalTime` / `GetServerTime` (`openstar_lua::wall_clock`).
//!
//! On Windows it calls the same Win32 functions the client does: `GetLocalTime`, `GetSystemTimeAsFileTime` and
//! `GetTimeFormatW` with flags 0 and no format. The client's locale is `DAT_140c7aac0 + 0xc`; **PROVISIONAL**: where
//! that LCID comes from is not traced, so this uses `LOCALE_USER_DEFAULT`.
//!
//! Elsewhere the local time is UTC and there is no formatted time (**PROVISIONAL**, no time zone source in `std`).

#[cfg(not(windows))]
use openstar_lua::wall_clock::civil_from_filetime;
use openstar_lua::wall_clock::{CivilTime, WallClock};

/// 100 ns ticks between 1601-01-01 and 1970-01-01.
#[cfg(not(windows))]
const UNIX_EPOCH_FILETIME: u64 = 116_444_736_000_000_000;

#[derive(Debug, Default)]
pub struct SystemClock;

#[cfg(windows)]
mod win {
    use super::CivilTime;
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};

    pub fn to_civil(t: &SYSTEMTIME) -> CivilTime {
        CivilTime {
            year: t.wYear,
            month: t.wMonth,
            day_of_week: t.wDayOfWeek,
            day: t.wDay,
            hour: t.wHour,
            minute: t.wMinute,
            second: t.wSecond,
            millis: t.wMilliseconds,
        }
    }

    pub fn local_now() -> CivilTime {
        let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
        // SAFETY: `t` is a valid SYSTEMTIME to write.
        unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
        to_civil(&t)
    }

    pub fn utc_now() -> u64 {
        let mut ft = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        // SAFETY: `ft` is a valid FILETIME to write.
        unsafe { windows_sys::Win32::System::SystemInformation::GetSystemTimeAsFileTime(&mut ft) };
        (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime)
    }

    pub fn format_time(c: &CivilTime) -> Option<String> {
        use windows_sys::Win32::Globalization::{GetTimeFormatW, LOCALE_USER_DEFAULT};
        let t = SYSTEMTIME {
            wYear: c.year,
            wMonth: c.month,
            wDayOfWeek: c.day_of_week,
            wDay: c.day,
            wHour: c.hour,
            wMinute: c.minute,
            wSecond: c.second,
            wMilliseconds: c.millis,
        };
        let mut buf = [0u16; 128];
        // SAFETY: `t` and `buf` outlive the call; the length passed is the buffer's.
        let n = unsafe {
            GetTimeFormatW(LOCALE_USER_DEFAULT, 0, &t, std::ptr::null(), buf.as_mut_ptr(), buf.len() as i32)
        };
        // The count includes the terminating NUL.
        (n > 0).then(|| String::from_utf16_lossy(&buf[..n as usize - 1]))
    }
}

impl WallClock for SystemClock {
    fn local_now(&self) -> CivilTime {
        #[cfg(windows)]
        {
            win::local_now()
        }
        #[cfg(not(windows))]
        {
            civil_from_filetime(self.utc_now()).unwrap_or_default()
        }
    }

    fn utc_now(&self) -> u64 {
        #[cfg(windows)]
        {
            win::utc_now()
        }
        #[cfg(not(windows))]
        {
            let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
            UNIX_EPOCH_FILETIME + (since.as_nanos() / 100) as u64
        }
    }

    fn format_time(&self, time: &CivilTime) -> Option<String> {
        #[cfg(windows)]
        {
            win::format_time(time)
        }
        #[cfg(not(windows))]
        {
            let _ = time;
            None
        }
    }
}

/// The server's `FILETIME` against this clock now, as `FUN_140021540` takes it when 0x0117 arrives.
pub fn server_time_sample(server: u64) -> (u64, u64) {
    (server, SystemClock.utc_now())
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_lua::wall_clock::civil_from_filetime;

    #[test]
    fn utc_now_is_after_2020() {
        let now = civil_from_filetime(SystemClock.utc_now()).unwrap();
        assert!(now.year >= 2020);
    }
}
