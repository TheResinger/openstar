//! The client's own console variables, with the defaults their static initializers set.
//!
//! Each console variable is a static object (vtable, name, a slot per settings layer at `+0x20`) that a dynamic
//! initializer registers under its name (`FUN_14019d520(DAT_140c63750 + 8, ..)`) and fills. The vtable's second
//! entry gives its type: 0 bool (`PTR_FUN_140b55238`), 1 int (`PTR_FUN_140b55dd8`), 3 uint (`PTR_FUN_140b55200`),
//! 5 float (`PTR_FUN_140b55190`), 7 (`video.windowPos` / `windowSize`), 8, 9 vector (`PTR_FUN_140b550a0`, built by
//! `FUN_140019cb0`), 0xc colour (`ui.zoneMap.POIDotColor`). The table of the bool, int, uint and float ones is
//! generated from their initializers ([`crate::generated::cvar_defaults`], `tools/gen_cvar_defaults.py`); the vector
//! `video.exclusiveDisplayMode` is added here.
//!
//! The natives over them:
//! - Names are looked up in the registry map (`FUN_14019d200`), whose compare (`FUN_14018e2c0`) folds case, so
//!   `Player.disableFacingLock` is `player.disableFacingLock`. An unknown name: `GetConsoleVariable` returns
//!   nothing, `SetConsoleVariable` and `ResetConsoleVariable` do nothing.
//! - `Apollo.GetConsoleVariable` (`FUN_14011eb60`) reads slot `min(layer, *DAT_140c63750)`: a boolean, a number (an
//!   int, uint or float widened), a `Vector3` for a vector.
//! - `Apollo.SetConsoleVariable` (`FUN_14011e290`) converts the value to the variable's type ([`ConsoleVars::set`]).
//! - `Apollo.ResetConsoleVariable` (`FUN_14011ee70`) restores the default kept at `+0x27` (bool), `+0x3c` (number)
//!   or `+0x74` (vector).
//!
//! **PROVISIONAL**: values the player saved in the client's settings files are not loaded, and every variable has
//! one value (the client's layers are not kept apart). The colour and types 7 and 8 are not kept, so they read as
//! unknown. A value `SetConsoleVariable` would parse from its string form (nil, a non-numeric string for a number,
//! a number for a vector) leaves the variable as it is: the per-type parsers (vtable `+0x18`) are not traced.

use std::collections::HashMap;

use crate::generated::cvar_defaults::CVAR_DEFAULTS;
use crate::host::CVar;

/// A console variable's type (the vtable's second entry).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// 0.
    Bool,
    /// 1.
    Int,
    /// 3.
    UInt,
    /// 5.
    Float,
    /// 9.
    Vector,
}

#[derive(Debug, Clone)]
struct Entry {
    kind: Kind,
    value: CVar,
    default: CVar,
}

/// The session's console variables, by name with case folded.
#[derive(Debug, Clone)]
pub struct ConsoleVars {
    vars: HashMap<String, Entry>,
}

/// `video.exclusiveDisplayMode` (`FUN_140937050`: `FUN_140019cb0` with a zero vector), the full-screen mode the
/// Options screen picks, `(width, height, refresh)`; all zero means none set.
pub const EXCLUSIVE_DISPLAY_MODE: &str = "video.exclusiveDisplayMode";

/// `player.moveSpeed`.
pub(crate) const PLAYER_MOVE_SPEED: &str = "player.moveSpeed";

/// `path.scientistScanbotProfile`.
pub(crate) const SCANBOT_PROFILE: &str = "path.scientistScanbotProfile";

fn key(name: &str) -> String {
    name.to_lowercase()
}

/// `value` converted to `kind` as `SetConsoleVariable` (`FUN_14011e290`) does: a number (or a string Lua reads as
/// one) to a bool by `(float)n != 0`, to an int or uint truncated (`(int)n`, a uint keeping its bits), to a float
/// rounded to `f32`; a boolean to 0/1 (1.0f for a float); a vector's components truncated to integers. `None` for a
/// value that would go through the type's string parser (see the module notes).
fn coerce(kind: Kind, value: &CVar) -> Option<CVar> {
    let number = match value {
        CVar::Number(n) => Some(*n),
        CVar::Bool(b) => Some(f64::from(u8::from(*b))),
        CVar::String(s) => s.trim().parse::<f64>().ok(),
        CVar::Vector(_) => None,
    };
    match (kind, value) {
        (Kind::Vector, CVar::Vector(v)) => Some(CVar::Vector(v.map(|c| f64::from(c as i32)))),
        (Kind::Vector, _) => None,
        (Kind::Bool, CVar::Bool(b)) => Some(CVar::Bool(*b)),
        (Kind::Bool, _) => number.map(|n| CVar::Bool(n as f32 != 0.0)),
        (Kind::Int, _) => number.map(|n| CVar::Number(f64::from(n as i32))),
        (Kind::UInt, _) => number.map(|n| CVar::Number(f64::from(n as i32 as u32))),
        (Kind::Float, _) => number.map(|n| CVar::Number(f64::from(n as f32))),
    }
}

impl ConsoleVars {
    /// The client's built-in variables at their defaults.
    pub fn builtin() -> ConsoleVars {
        let mut vars = HashMap::new();
        for &(name, kind, value, _) in CVAR_DEFAULTS {
            let value = if kind == Kind::Bool { CVar::Bool(value != 0.0) } else { CVar::Number(value) };
            vars.insert(key(name), Entry { kind, value: value.clone(), default: value });
        }
        let zero = CVar::Vector([0.0; 3]);
        vars.insert(key(EXCLUSIVE_DISPLAY_MODE), Entry { kind: Kind::Vector, value: zero.clone(), default: zero });
        ConsoleVars { vars }
    }

    /// The variable's value, or `None` for a name the client does not have.
    pub fn get(&self, name: &str) -> Option<&CVar> {
        self.vars.get(&key(name)).map(|e| &e.value)
    }

    pub fn kind(&self, name: &str) -> Option<Kind> {
        self.vars.get(&key(name)).map(|e| e.kind)
    }

    /// Set the variable from `value`, converted to its type ([`coerce`]). Returns whether it changed anything: false
    /// for an unknown name or a value that is not converted.
    pub fn set(&mut self, name: &str, value: CVar) -> bool {
        let Some(e) = self.vars.get_mut(&key(name)) else { return false };
        match coerce(e.kind, &value) {
            Some(v) => {
                e.value = v;
                true
            }
            None => false,
        }
    }

    /// `ResetConsoleVariable`: back to the default.
    pub fn reset(&mut self, name: &str) {
        if let Some(e) = self.vars.get_mut(&key(name)) {
            e.value = e.default.clone();
        }
    }

    /// Every variable and its value, names in lower case, sorted.
    pub fn values(&self) -> Vec<(String, CVar)> {
        let mut out: Vec<_> = self.vars.iter().map(|(k, e)| (k.clone(), e.value.clone())).collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_defaults_and_case_folding() {
        let v = ConsoleVars::builtin();
        // FUN_140942280 / FUN_14093ddc0 / FUN_1409388c0, traced by hand before the table was generated.
        assert_eq!(v.get("hud.myUnitFrameDisplay"), Some(&CVar::Number(1.0)));
        assert_eq!(v.get(PLAYER_MOVE_SPEED), Some(&CVar::Number(2.0)));
        assert_eq!(v.get("tutorial.visibilityFlags"), Some(&CVar::Number(f64::from(u32::MAX))));
        assert_eq!(v.get(crate::addon::IGNORE_API_VERSION_CVAR), Some(&CVar::Number(0.0)));
        assert_eq!(v.get("Player.DisableFacingLock"), Some(&CVar::Bool(false)));
        assert_eq!(v.get("sound.volumeMaster"), Some(&CVar::Number(f64::from(0.9f32))));
        assert_eq!(v.get(EXCLUSIVE_DISPLAY_MODE), Some(&CVar::Vector([0.0; 3])));
        assert_eq!(v.get("no.such.variable"), None);
    }

    #[test]
    fn set_converts_to_the_type_and_reset_restores() {
        let mut v = ConsoleVars::builtin();
        assert!(v.set("player.doubleTapToDash", CVar::Number(0.0)));
        assert_eq!(v.get("player.doubleTapToDash"), Some(&CVar::Bool(false)));
        assert!(v.set("hud.myUnitFrameDisplay", CVar::Number(2.7)));
        assert_eq!(v.get("hud.myUnitFrameDisplay"), Some(&CVar::Number(2.0)));
        assert!(v.set("tutorial.visibilityFlags", CVar::Number(-2.0)));
        assert_eq!(v.get("tutorial.visibilityFlags"), Some(&CVar::Number(f64::from(u32::MAX - 1))));
        assert!(v.set("sound.volumeMaster", CVar::Bool(true)));
        assert_eq!(v.get("sound.volumeMaster"), Some(&CVar::Number(1.0)));
        assert!(v.set("sound.volumeMaster", CVar::String("0.5".into())));
        assert_eq!(v.get("sound.volumeMaster"), Some(&CVar::Number(0.5)));
        assert!(v.set(EXCLUSIVE_DISPLAY_MODE, CVar::Vector([1920.5, 1080.0, 60.0])));
        assert_eq!(v.get(EXCLUSIVE_DISPLAY_MODE), Some(&CVar::Vector([1920.0, 1080.0, 60.0])));
        assert!(!v.set("sound.volumeMaster", CVar::String("loud".into())));
        assert!(!v.set("no.such.variable", CVar::Bool(true)));
        v.reset("sound.volumeMaster");
        assert_eq!(v.get("sound.volumeMaster"), Some(&CVar::Number(f64::from(0.9f32))));
    }
}
