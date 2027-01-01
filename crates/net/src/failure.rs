//! Why a sign-in or a connection ended, in the client's own words: a `LocalizedText` id and what fills it in.
//!
//! The client shows each of these on its error screen (`FUN_1400481b0`), the login screen's after a `LoginError` event
//! (`FUN_1400384b0`). See `spec/rules/login-and-realm-select.md` for the whole table.

use std::fmt;

/// What fills in a [`Failure`]'s text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FailureArg {
    None,
    /// `$1n` / `$1c`.
    First(String),
    /// `$c(name)`.
    Named(&'static str, String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// `LocalizedText.tbl` id.
    pub text_id: u32,
    pub arg: FailureArg,
    /// What happened, for the log.
    pub detail: String,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.detail)
    }
}

impl std::error::Error for Failure {}

/// The transactions of the STS sign-in whose errors the client tells apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// `LoginStart` and its `KeyData` (`FUN_1400b2f20`).
    Start,
    /// `LoginFinish` (`FUN_1400b3070`).
    Finish,
    /// `VerifySecondaryAuth` (`FUN_1400b3570`).
    Verify,
    /// `RequestGameToken`. **PROVISIONAL**: the client only logs its error (`FUN_1400b3a50`) and waits on; here it is
    /// an unhandled platform error.
    Token,
}

/// The error code of a transaction that got no reply in time.
pub(crate) const TIMED_OUT: u32 = 42;

/// The NC platform events the login screen names (`FUN_140037220`).
mod event {
    /// The STS connection could not be made (`FUN_1400b15b0`).
    pub const UNREACHABLE: u32 = 0x02;
    /// The STS connection was lost (`FUN_1400b1730`).
    pub const LOST: u32 = 0x03;
    pub const ERROR: u32 = 0x0f;
    pub const BAD_LOGIN: u32 = 0x10;
    pub const SUSPENDED: u32 = 0x12;
    pub const ALREADY_PLAYING: u32 = 0x13;
    pub const START_TIMEOUT: u32 = 0x14;
    pub const FINISH_TIMEOUT: u32 = 0x15;
    pub const BAD_AUTH_TYPE: u32 = 0x16;
    pub const EMAIL_NOT_VERIFIED: u32 = 0x22;
}

/// The text of a platform event (the jump table at `0x14003747c`; the ones through `FUN_1400a78b0` resolved).
fn event_text(event: u32) -> u32 {
    match event {
        event::UNREACHABLE => 0x60ffc,
        event::BAD_LOGIN => 0xd7,
        event::SUSPENDED => 0x8fa6b,
        event::ALREADY_PLAYING => 0x63dac,
        event::START_TIMEOUT => 0x680ff,
        event::FINISH_TIMEOUT => 0x68102,
        event::BAD_AUTH_TYPE => 0x626cb,
        event::EMAIL_NOT_VERIFIED => 0xb9355,
        _ => 0x79128,
    }
}

/// The event an STS error code raises in a transaction.
fn sts_event(phase: Phase, code: u32) -> u32 {
    match (phase, code) {
        (Phase::Start | Phase::Finish | Phase::Verify, 10 | 11 | 3002) => event::BAD_LOGIN,
        (Phase::Finish, 3010 | 3310) | (Phase::Verify, 3310 | 7406 | 7407) => event::BAD_LOGIN,
        (Phase::Start, TIMED_OUT) => event::START_TIMEOUT,
        (Phase::Finish, TIMED_OUT) => event::FINISH_TIMEOUT,
        (Phase::Finish, 3023 | 3746) => event::SUSPENDED,
        (Phase::Start | Phase::Finish, 3716) => event::ALREADY_PLAYING,
        (Phase::Start, 3320) => event::EMAIL_NOT_VERIFIED,
        _ => event::ERROR,
    }
}

/// The text of 0x063D's `code` other than 0x15 (`FUN_1400a7750`).
fn login_failure_text(code: u32) -> u32 {
    const TEXTS: [u32; 28] = [
        0x5e52a, 0x5e5a0, 0x5e5a5, 0x5e5a7, 0x5e5b1, 0x5e5b2, 0x5e5b3, 0x5e5b7, 0x5e5b8, 0x5e5bb, 0x626bd, 0x680ff,
        0x68102, 0x73d22, UNKNOWN_ERROR, UNKNOWN_ERROR, 0x799b1, 0x7a35f, 0x7bec6, 0x30536, 0x8fa6b, UNKNOWN_ERROR,
        0x96ae1, 0x97c10, 0x9955b, 0x9ad51, 0x9b177, 0xa5fb6,
    ];
    TEXTS.get(code as usize).copied().unwrap_or(UNKNOWN_ERROR)
}

/// "An unknown error was encountered."
const UNKNOWN_ERROR: u32 = 0x2ff05;

impl Failure {
    fn new(text_id: u32, detail: impl Into<String>) -> Failure {
        Failure { text_id, arg: FailureArg::None, detail: detail.into() }
    }

    fn event(event: u32, detail: String) -> Failure {
        let text_id = event_text(event);
        // The unhandled ones name the event, not the error behind it: `r8` still holds it at `0x140037464`.
        let arg = if text_id == 0x79128 { FailureArg::First(event.to_string()) } else { FailureArg::None };
        Failure { text_id, arg, detail }
    }

    /// The STS server refused a transaction with this error code.
    pub(crate) fn sts(phase: Phase, code: u32) -> Failure {
        Failure::event(sts_event(phase, code), format!("STS {phase:?} refused: error {code}"))
    }

    /// A reply the sign-in cannot go on from.
    pub(crate) fn sts_reply(detail: String) -> Failure {
        Failure::event(event::ERROR, detail)
    }

    pub(crate) fn sts_unreachable(detail: String) -> Failure {
        Failure::event(event::UNREACHABLE, detail)
    }

    pub(crate) fn sts_lost(detail: String) -> Failure {
        Failure::event(event::LOST, detail)
    }

    /// Platform event 0x18: the STS server ended the account's session (`FUN_1400b3bb0`). Every screen shows these
    /// (`FUN_140037220`, `FUN_140021380`, in the world `FUN_1403ec5a0`).
    pub(crate) fn kicked(reason: u32) -> Failure {
        let text_id = match reason {
            0 => 0x62f72,
            1 => 0x62f73,
            // "Another client has tried to log in with this account".
            2 => 0x62f75,
            3 => 0x62f76,
            _ => UNKNOWN_ERROR,
        };
        Failure::new(text_id, format!("logged out by the STS server (reason {reason})"))
    }

    /// `LoginFinish` asked for an authentication the client has no form for.
    pub(crate) fn auth_type(auth_type: u32) -> Failure {
        Failure::event(event::BAD_AUTH_TYPE, format!("STS asks for authentication type {auth_type}"))
    }

    /// "Network Error: Unable to Connect", a game connection that was never made (`FUN_140014d30`).
    pub(crate) fn unable_to_connect(detail: String) -> Failure {
        Failure::new(0x23086, detail)
    }

    /// "Network Error: Connection Closed", a game connection that ended (`FUN_140014d30`).
    pub(crate) fn closed(detail: String) -> Failure {
        Failure::new(0x23084, detail)
    }

    /// The login server's hello is of another build, or of another set of messages (`FUN_140037b70`).
    pub(crate) fn wrong_build(detail: String) -> Failure {
        Failure::new(0x41ccc, detail)
    }

    pub(crate) fn wrong_messages(detail: String) -> Failure {
        Failure::new(0x41ccd, detail)
    }

    /// A message the login screen does not know (`FUN_1400370d0`).
    pub(crate) fn unhandled_message(opcode: u16) -> Failure {
        Failure {
            text_id: 0x801b2,
            arg: FailureArg::First(opcode.to_string()),
            detail: format!("message 0x{opcode:04X} on the login connection"),
        }
    }

    /// 0x063D LoginFailure (`FUN_140037db0`). For code 0x15, too many attempts, the wait goes in as hours, from days.
    pub(crate) fn login_refused(code: u32, detail: u32, wait: f32) -> Failure {
        let (text_id, arg) = match code {
            0x15 => (0x95d19, format!("{:.1}", wait * 24.0)),
            _ => (login_failure_text(code), detail.to_string()),
        };
        Failure {
            text_id,
            arg: FailureArg::First(arg),
            detail: format!("login refused (0x063D code {code:#x} detail {detail} wait {wait})"),
        }
    }

    /// 0x036A: the server ended the session, for this reason (`FUN_1400168a0`).
    pub(crate) fn logged_out(reason: u32) -> Failure {
        let text_id = match reason {
            6 => 0x8e9e8,
            7 => 0xa638e,
            8 => 0x8e9e5,
            12 => 0x8e9e7,
            15 => 0x8e9e6,
            16 => 0x96ae5,
            19 => 0xb268e,
            20 => 0xb3600,
            _ => 0x99e58,
        };
        Failure {
            text_id,
            arg: FailureArg::Named("logoutReason", reason.to_string()),
            detail: format!("logged out by the server (0x036A reason {reason})"),
        }
    }

    /// 0x0594 out of the world to the error screen: `None` where it goes to the character screen
    /// (`FUN_1403b6a80`).
    pub fn left_world(to_character_select: bool, reason: u32) -> Option<Failure> {
        let known = Failure::logged_out(reason);
        let fatal = known.text_id != 0x99e58;
        if to_character_select && !fatal {
            return None;
        }
        let detail = format!("taken out of the world (0x0594 reason {reason})");
        Some(Failure::new(if fatal { known.text_id } else { 0x23073 }, detail))
    }

    /// The failure an I/O thread's error stands for: itself, or a connection that broke.
    pub(crate) fn of(error: anyhow::Error) -> Failure {
        match error.downcast::<Failure>() {
            Ok(f) => f,
            Err(e) if e.is::<std::io::Error>() => Failure::closed(e.to_string()),
            // "Unknown Network Error".
            Err(e) => Failure::new(0x23087, e.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(f: Failure) -> u32 {
        f.text_id
    }

    #[test]
    fn sts_errors_have_the_clients_texts() {
        for phase in [Phase::Start, Phase::Finish, Phase::Verify] {
            assert_eq!(text(Failure::sts(phase, 3002)), 0xd7, "{phase:?}");
        }
        assert_eq!(text(Failure::sts(Phase::Finish, 3023)), 0x8fa6b);
        assert_eq!(text(Failure::sts(Phase::Start, 3320)), 0xb9355);
        assert_eq!(text(Failure::sts(Phase::Start, TIMED_OUT)), 0x680ff);
        assert_eq!(text(Failure::sts(Phase::Finish, TIMED_OUT)), 0x68102);
        assert_eq!(text(Failure::sts(Phase::Verify, 7406)), 0xd7);
        // The unknown ones name the event, whatever the code was.
        let f = Failure::sts(Phase::Start, 9999);
        assert_eq!((f.text_id, f.arg), (0x79128, FailureArg::First("15".into())));
    }

    #[test]
    fn a_refused_login() {
        let f = Failure::login_refused(0x15, 0, 0.125);
        assert_eq!((f.text_id, f.arg), (0x95d19, FailureArg::First("3.0".into())));
        assert_eq!(text(Failure::login_refused(18, 0, 0.0)), 0x7bec6);
        assert_eq!(text(Failure::login_refused(14, 0, 0.0)), UNKNOWN_ERROR);
        assert_eq!(text(Failure::login_refused(28, 0, 0.0)), UNKNOWN_ERROR);
    }

    #[test]
    fn leaving_the_world() {
        assert_eq!(Failure::left_world(true, 0), None);
        assert_eq!(Failure::left_world(false, 0).map(text), Some(0x23073));
        // These end the session whatever the message asks for.
        assert_eq!(Failure::left_world(true, 7).map(text), Some(0xa638e));
        assert_eq!(text(Failure::logged_out(3)), 0x99e58);
    }

    #[test]
    fn being_kicked() {
        let texts = [0, 1, 2, 3, 4].map(|reason| text(Failure::kicked(reason)));
        assert_eq!(texts, [0x62f72, 0x62f73, 0x62f75, 0x62f76, UNKNOWN_ERROR]);
    }

    #[test]
    fn errors_of_the_thread() {
        let own = Failure::of(anyhow::Error::new(Failure::wrong_build("x".into())));
        assert_eq!(own.text_id, 0x41ccc);
        let io = Failure::of(std::io::Error::from(std::io::ErrorKind::ConnectionReset).into());
        assert_eq!(io.text_id, 0x23084);
        assert_eq!(Failure::of(anyhow::anyhow!("what")).text_id, 0x23087);
    }
}
