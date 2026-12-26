//! The client's own console variables, with the defaults their static initializers set.
//!
//! Each console variable is a static object (vtable, name, a slot per settings layer at `+0x20`) that a dynamic
//! initializer registers under its name (`FUN_14019d520(DAT_140c63750 + 8, ..)`) and fills. The vtable's second
//! entry gives its type: 0 bool (`PTR_FUN_140b55238`), 1 int (`PTR_FUN_140b55dd8`), 3 uint (`PTR_FUN_140b55200`),
//! 5 float (`PTR_FUN_140b55190`), 7 (`video.windowPos` / `windowSize`), 8, 9 vector (`PTR_FUN_140b550a0`, built by
//! `FUN_140019cb0`), 0xc colour (`ui.zoneMap.POIDotColor`). The table of the bool, int, uint and float ones is
//! generated from their initializers ([`crate::generated::cvar_defaults`], `tools/gen_cvar_defaults.py`); the vector
//! `video.exclusiveDisplayMode` and the strings (type 8, `PTR_FUN_140b55270`, built by `FUN_1400198c0`) of the login
//! ([`LOGIN_ACCOUNT`] and its neighbours) are added here.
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
//! Settings layers (`DAT_140c63750`: the current layer at `+0`, the registry at `+8`): 0 Machine, 1 User,
//! 2 Account, 3 Realm, 4 Character ([`Layer`]). Each variable has a home layer (`+0x10`), flags (`+0x14`), a mask of
//! the layers it was set at (`+0x18`) and a value slot per layer (`+0x20`):
//! - Reads and writes go to layer `min(home, current)` (`FUN_14011eb60`, `FUN_14011e290`).
//! - Setting at layer `L` (`FUN_14001a820` float, `FUN_14001a6c0` bool, `FUN_14002c690` int, `FUN_14001a770` uint)
//!   fills the slots `L..=4`, keeps the mask's bits below `L` and sets bit `L`; when the value seen changed, it
//!   writes the bound native field and calls the change callback (`+0x50` for a float), which is where a setting
//!   takes effect ([`ConsoleVars::take_changed`]).
//! - Changing the current layer (`FUN_14019c520`) calls each variable's vtable `+0x28` (`FUN_14001b800` for a
//!   float): going down to layer `n` copies slot `n` over the slots above it and keeps the mask's bits `0..=n`, so
//!   what the higher layers set is forgotten, and the change callback runs when the value moved.
//! - The settings files ([`ConsoleVars::load_ini`], [`ConsoleVars::save_ini`], [`settings_file_name`]) hold one
//!   layer each.
//!
//! A number with a range keeps to it whenever it is set (the clamp flag at `+0x48`, the range at `+0x34` / `+0x38`).
//!
//! **PROVISIONAL**: the colour and the other strings (the chat tabs') are not kept, so they read as unknown and their lines in
//! the settings files are kept as they are. A value `SetConsoleVariable` would parse from its string form (nil, a
//! non-numeric string for a number, a number for a vector) leaves the variable as it is: the per-type parsers
//! (vtable `+0x18`) are not traced beyond the float's (`FUN_14019b590`), and a settings file's bool is read as
//! `true` / `false` or a number.

use std::collections::{HashMap, HashSet};

use crate::generated::cvar_defaults::CVAR_DEFAULTS;
use crate::host::CVar;

/// A settings layer (`DAT_140c63750`'s current layer, a variable's slots).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Layer {
    /// 0: `Machine.ini`.
    Machine = 0,
    /// 1: `User.ini`.
    User = 1,
    /// 2: `Account.<account>.ini`.
    Account = 2,
    /// 3: `Realm.<account>.<realm>.ini`.
    Realm = 3,
    /// 4: `Character.<account>.<realm>.<name>.<id>.ini`.
    Character = 4,
}

impl Layer {
    pub const ALL: [Layer; 5] = [Layer::Machine, Layer::User, Layer::Account, Layer::Realm, Layer::Character];

    fn from_index(i: usize) -> Layer {
        Layer::ALL[i.min(4)]
    }
}

const LAYERS: usize = 5;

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
    /// 7: a pair of ints per layer (8 bytes a slot from `+0x20`), `video.windowPos` and `video.windowSize`, kept as
    /// a vector with `z` 0. Lua does not see them ([`ConsoleVars::get`]): the type's getter is not traced.
    Int2,
    /// 8: a wide string.
    Text,
}

#[derive(Debug, Clone)]
struct Entry {
    /// The name as the client registers it, for the settings files.
    name: &'static str,
    kind: Kind,
    /// `+0x10`.
    home: usize,
    /// `+0x14`: bit 0 keeps the variable out of the settings files.
    flags: u32,
    /// `+0x18`: the layers the variable was set at.
    mask: u8,
    /// `+0x20`: one value per layer.
    slots: [CVar; LAYERS],
    default: CVar,
    /// `(+0x34, +0x38)` when the clamp flag `+0x48` is set: a number keeps to it.
    range: Option<(f64, f64)>,
}

/// The session's console variables, by name with case folded, and the current settings layer.
#[derive(Debug, Clone)]
pub struct ConsoleVars {
    vars: HashMap<String, Entry>,
    /// `*DAT_140c63750`.
    layer: usize,
    /// The variables whose value changed since [`take_changed`](Self::take_changed), in order.
    changed: Vec<String>,
}

/// `video.exclusiveDisplayMode` (`FUN_140937050`: `FUN_140019cb0` with a zero vector), the full-screen mode the
/// Options screen picks, `(width, height, refresh)`; all zero means none set. Its static data gives home layer 1
/// (User) and flags 0.
pub const EXCLUSIVE_DISPLAY_MODE: &str = "video.exclusiveDisplayMode";

/// `chat.filter` (`FUN_14093fcb0`, `DAT_140c45f50`): the profanity filter over every received line (default on).
/// ChatLog's option sets it and each channel's own flag together.
pub const CHAT_FILTER: &str = "chat.filter";

/// `login.account` (`FUN_140936aa0`, `DAT_140c667c0`): the account name the login screen starts with, kept while
/// `login.saveAccount` is on.
pub const LOGIN_ACCOUNT: &str = "login.account";

/// `login.realm` (`FUN_140936c50`, `DAT_140c66900`): the realm last joined (`FUN_140011800`).
pub const LOGIN_REALM: &str = "login.realm";

/// `login.character` (`FUN_140936d10`): the character last selected on the realm.
pub const LOGIN_CHARACTER: &str = "login.character";

/// `video.windowPos`: the window's position, `(x, y)`.
pub const WINDOW_POS: &str = "video.windowPos";

/// `video.windowSize`: the window's size, `(width, height)`.
pub const WINDOW_SIZE: &str = "video.windowSize";

/// `player.moveSpeed`.
pub(crate) const PLAYER_MOVE_SPEED: &str = "player.moveSpeed";

/// `spell.disableAutoTargeting` (`DAT_140c45ed0`): the hits of a fight give no target.
pub(crate) const DISABLE_AUTO_TARGETING: &str = "spell.disableAutoTargeting";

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
        (Kind::Int2, CVar::Vector([x, y, _])) => Some(CVar::Vector([f64::from(*x as i32), f64::from(*y as i32), 0.0])),
        (Kind::Int2, _) => None,
        (Kind::Text, CVar::String(s)) => Some(CVar::String(s.clone())),
        (Kind::Text, CVar::Number(n)) => Some(CVar::String(format_g(*n))),
        (Kind::Text, _) => None,
        (Kind::Bool, CVar::Bool(b)) => Some(CVar::Bool(*b)),
        (Kind::Bool, _) => number.map(|n| CVar::Bool(n as f32 != 0.0)),
        (Kind::Int, _) => number.map(|n| CVar::Number(f64::from(n as i32))),
        (Kind::UInt, _) => number.map(|n| CVar::Number(f64::from(n as i32 as u32))),
        (Kind::Float, _) => number.map(|n| CVar::Number(f64::from(n as f32))),
    }
}

impl ConsoleVars {
    /// The client's built-in variables at their defaults, on the User layer: the client loads `Machine.ini` and
    /// `User.ini` (`FUN_140017000`) without changing layer, and logging in to an account goes from layer 1 to 2
    /// (`FUN_1400114e0`). **PROVISIONAL**: the starting value of `*DAT_140c63750` is not traced.
    pub fn builtin() -> ConsoleVars {
        let mut vars = HashMap::new();
        for &(name, kind, value, home, flags, range, _) in CVAR_DEFAULTS {
            let value = if kind == Kind::Bool { CVar::Bool(value != 0.0) } else { CVar::Number(value) };
            let mut e = Entry::new(name, kind, usize::from(home), flags, value);
            e.range = range;
            vars.insert(key(name), e);
        }
        let zero = CVar::Vector([0.0; 3]);
        vars.insert(key(EXCLUSIVE_DISPLAY_MODE), Entry::new(EXCLUSIVE_DISPLAY_MODE, Kind::Vector, 1, 0, zero.clone()));
        // FUN_1409371a0 / FUN_140937230: type 7 (vtable 0x140b551c8), home layer 1, flags 2, zero.
        for name in [WINDOW_POS, WINDOW_SIZE] {
            vars.insert(key(name), Entry::new(name, Kind::Int2, 1, 2, zero.clone()));
        }
        for (name, home) in [(LOGIN_ACCOUNT, 1), (LOGIN_REALM, 2), (LOGIN_CHARACTER, 3)] {
            vars.insert(key(name), Entry::new(name, Kind::Text, home, 2, CVar::String(String::new())));
        }
        ConsoleVars { vars, layer: Layer::User as usize, changed: Vec::new() }
    }

    /// The variable's value as `Apollo.GetConsoleVariable` sees it, or `None` for a name the client does not have
    /// (or a [`Kind::Int2`], whose getter is not traced).
    pub fn get(&self, name: &str) -> Option<&CVar> {
        self.vars.get(&key(name)).filter(|e| e.kind != Kind::Int2).map(|e| e.value(self.layer))
    }

    /// The variable's value for the host, every type included.
    pub fn value(&self, name: &str) -> Option<&CVar> {
        self.vars.get(&key(name)).map(|e| e.value(self.layer))
    }

    /// Whether a settings file or anything since has set the variable.
    pub fn is_set(&self, name: &str) -> bool {
        self.vars.get(&key(name)).is_some_and(|e| e.mask != 0)
    }

    pub fn kind(&self, name: &str) -> Option<Kind> {
        self.vars.get(&key(name)).map(|e| e.kind)
    }

    /// Set the variable from `value`, converted to its type ([`coerce`]), at layer `min(home, current)`. Returns
    /// whether it changed anything: false for an unknown name or a value that is not converted.
    pub fn set(&mut self, name: &str, value: CVar) -> bool {
        let Some(e) = self.vars.get_mut(&key(name)) else { return false };
        let Some(v) = coerce(e.kind, &value) else { return false };
        let at = e.home.min(self.layer);
        if e.set_at(at, v, self.layer) {
            note(&mut self.changed, e.name);
        }
        true
    }

    /// `ResetConsoleVariable`: back to the default, set as [`set`](Self::set) does.
    pub fn reset(&mut self, name: &str) {
        if let Some(e) = self.vars.get(&key(name)) {
            let default = e.default.clone();
            self.set(name, default);
        }
    }

    /// Every variable and its value, names in lower case, sorted.
    pub fn values(&self) -> Vec<(String, CVar)> {
        let mut out: Vec<_> = self.vars.iter().map(|(k, e)| (k.clone(), e.value(self.layer).clone())).collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// The current settings layer.
    pub fn layer(&self) -> Layer {
        Layer::from_index(self.layer)
    }

    /// Change the current layer (`FUN_14019c520`). Going down forgets what the layers above `layer` set (each
    /// variable's vtable `+0x28`, `FUN_14001b800`); going up changes no slot.
    pub fn set_layer(&mut self, layer: Layer) {
        let new = layer as usize;
        if new == self.layer {
            return;
        }
        let old = self.layer;
        for e in self.vars.values_mut() {
            let before = e.value(old).clone();
            if new < old {
                let keep = e.slots[new].clone();
                for slot in &mut e.slots[new + 1..] {
                    *slot = keep.clone();
                }
                e.mask &= ((2u16 << new) - 1) as u8;
            }
            if *e.value(new) != before {
                note(&mut self.changed, e.name);
            }
        }
        self.layer = new;
    }

    /// The names of the variables whose value changed since the last call, as the client registers them, in the
    /// order they first changed: where the client calls a variable's change callback.
    pub fn take_changed(&mut self) -> Vec<String> {
        std::mem::take(&mut self.changed)
    }

    /// Read a settings file's text into `layer` (`FUN_14019c8d0`). Nothing is read for a layer above the current
    /// one. Each line is `name=value`, spaces allowed before the `=`; the value runs to the end of the line less its
    /// trailing spaces and tabs. An unknown name, a line without `=` or a value the type does not read is skipped.
    /// Returns how many variables were set.
    pub fn load_ini(&mut self, layer: Layer, text: &str) -> usize {
        let at = layer as usize;
        if at > self.layer {
            return 0;
        }
        let mut count = 0;
        for line in text.lines() {
            let Some((name, value)) = split_line(line) else { continue };
            let Some(e) = self.vars.get_mut(&key(name)) else { continue };
            let Some(v) = parse_value(e.kind, value) else { continue };
            if e.set_at(at, v, self.layer) {
                note(&mut self.changed, e.name);
            }
            count += 1;
        }
        count
    }

    /// The text of `layer`'s settings file (`FUN_14019cc10`), from the file's current text if there is one: its
    /// lines that do not name a known variable are kept as they are, a known variable's line becomes `name=value`
    /// (its first, later ones dropped) if the variable is saved at this layer and is dropped otherwise, and the
    /// other variables saved at this layer follow. A variable is saved at a layer it was set at (its mask) unless
    /// its flags' bit 0 is set. Lines end in CRLF.
    pub fn save_ini(&self, layer: Layer, existing: Option<&str>) -> String {
        let at = layer as usize;
        let saved = |e: &Entry| e.flags & 1 == 0 && e.mask & (1 << at) != 0;
        let mut out = String::new();
        let mut done = HashSet::new();
        for line in existing.unwrap_or("").lines() {
            let known = split_line(line).and_then(|(name, _)| self.vars.get_key_value(&key(name)));
            match known {
                None => {
                    out.push_str(line.trim_end_matches('\r'));
                    out.push_str("\r\n");
                }
                Some((k, e)) => {
                    if done.insert(k.clone()) && saved(e) {
                        out.push_str(&format!("{}={}\r\n", e.name, format_value(e.kind, &e.slots[at])));
                    }
                }
            }
        }
        // The rest in the registry's order (FUN_14019cc10 walks its map, which compares names case-folded).
        let mut rest: Vec<_> = self.vars.iter().filter(|(k, e)| !done.contains(*k) && saved(e)).collect();
        rest.sort_by(|a, b| a.0.cmp(b.0));
        for (_, e) in rest {
            out.push_str(&format!("{}={}\r\n", e.name, format_value(e.kind, &e.slots[at])));
        }
        out
    }
}

impl Entry {
    fn new(name: &'static str, kind: Kind, home: usize, flags: u32, value: CVar) -> Entry {
        let slots = std::array::from_fn(|_| value.clone());
        Entry { name, kind, home: home.min(LAYERS - 1), flags, mask: 0, slots, default: value, range: None }
    }

    /// The value seen while `layer` is current.
    fn value(&self, layer: usize) -> &CVar {
        &self.slots[self.home.min(layer)]
    }

    /// Set the value at layer `at` (`FUN_14001a820` and its kin); whether the value seen at `current` changed.
    fn set_at(&mut self, at: usize, value: CVar, current: usize) -> bool {
        // The clamp (vtable +0x30; FUN_14019c150 for a float: the max first, then the min).
        let value = match (value, self.range) {
            (CVar::Number(n), Some((lo, hi))) => CVar::Number(n.min(hi).max(lo)),
            (v, _) => v,
        };
        let before = self.value(current).clone();
        for slot in &mut self.slots[at..] {
            *slot = value.clone();
        }
        self.mask = (self.mask & ((1u8 << at) - 1)) | (1 << at);
        *self.value(current) != before
    }
}

fn note(changed: &mut Vec<String>, name: &str) {
    if !changed.iter().any(|n| n == name) {
        changed.push(name.to_owned());
    }
}

/// A settings line's name and value (`FUN_14019c8d0`): the name, spaces, `=`, then the value less its trailing
/// spaces and tabs.
fn split_line(line: &str) -> Option<(&str, &str)> {
    let line = line.trim_end_matches(['\r', '\n']);
    let (name, value) = line.split_once('=')?;
    let name = name.trim_end_matches(' ');
    if name.is_empty() || name.contains(char::is_whitespace) {
        return None;
    }
    Some((name, value.trim_end_matches([' ', '\t'])))
}

/// A settings file's value as the variable's type reads it (vtable `+0x18`; the float's is `FUN_14019b590`).
fn parse_value(kind: Kind, value: &str) -> Option<CVar> {
    let v = value.trim();
    match kind {
        Kind::Bool => match v.to_ascii_lowercase().as_str() {
            "true" => Some(CVar::Bool(true)),
            "false" => Some(CVar::Bool(false)),
            _ => coerce(kind, &CVar::String(v.to_owned())),
        },
        Kind::Text => Some(CVar::String(unquote(v))),
        Kind::Int2 => {
            let parts: Vec<f64> = v.split(',').map(|p| p.trim().parse().ok()).collect::<Option<_>>()?;
            let [x, y]: [f64; 2] = parts.try_into().ok()?;
            coerce(kind, &CVar::Vector([x, y, 0.0]))
        }
        Kind::Vector => {
            let parts: Vec<f64> = v.split(',').map(|p| p.trim().parse().ok()).collect::<Option<_>>()?;
            let xyz: [f64; 3] = parts.try_into().ok()?;
            coerce(kind, &CVar::Vector(xyz))
        }
        // An integer in the file keeps its full range (a uint's 2684354554), which Lua's `(int)` conversion would
        // not.
        Kind::UInt => match v.parse::<i64>() {
            Ok(n) => Some(CVar::Number(f64::from(n as u32))),
            Err(_) => coerce(kind, &CVar::String(v.to_owned())),
        },
        _ => coerce(kind, &CVar::String(v.to_owned())),
    }
}

/// A settings file's string: in quotes with `\` escapes, or bare (`FUN_14019bb20`, taken to undo [`quote`]).
fn unquote(v: &str) -> String {
    let Some(inner) = v.strip_prefix('"') else { return v.to_owned() };
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => break,
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => {}
            },
            c => out.push(c),
        }
    }
    out
}

/// A string as the settings files write it (`FUN_14019afe0`): bare, or in quotes when it has a blank or a quote.
fn quote(s: &str) -> String {
    if !s.contains(['\t', '\n', '\r', ' ', '"']) {
        return s.to_owned();
    }
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A value as the settings files write it (vtable `+0x10`): a bool as `true` / `false`, a float with `%g`
/// (`FUN_14019ae10`), an integer in decimal, a vector's components joined by commas.
fn format_value(kind: Kind, value: &CVar) -> String {
    match value {
        CVar::Bool(b) => b.to_string(),
        CVar::Number(n) if kind == Kind::Float => format_g(*n),
        CVar::Number(n) => format!("{}", *n as i64),
        CVar::String(s) => quote(s),
        CVar::Vector([x, y, _]) if kind == Kind::Int2 => format!("{},{}", *x as i64, *y as i64),
        CVar::Vector(v) => v.iter().map(|c| format_g(*c)).collect::<Vec<_>>().join(","),
    }
}

/// C's `%g`: six significant digits, trailing zeros dropped, an exponent below 1e-4 or from 1e6.
pub fn format_g(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if !v.is_finite() {
        return v.to_string();
    }
    let sci = format!("{v:.5e}");
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let trim = |s: &str| -> String {
        if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s.to_owned() }
    };
    if !(-4..6).contains(&exp) {
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{}e{sign}{:02}", trim(mantissa), exp.abs())
    } else {
        trim(&format!("{v:.*}", (5 - exp) as usize))
    }
}

/// The name of `layer`'s settings file for the session `id` names (`FUN_140017000`, `FUN_1400114e0`,
/// `FUN_140011800`, `FUN_140016e90`): `Machine.ini`, `User.ini`, `Account.<account>.ini`,
/// `Realm.<account>.<realm>.ini` and `Character.<account>.<realm>.<name>.<id>.ini`, the id scrambled as the addon
/// save folders' (`FUN_140011c10` is [`crate::saved_data::encode_id`] over `%016llx`). `None` while a name it
/// needs is missing. The client finds `Machine.ini` under a different base folder (`DAT_140c63788 + 0xc84`) from
/// the rest (`+ 0xa7c`), both followed by `NCSOFT\<product>`.
pub fn settings_file_name(layer: Layer, id: &crate::SaveIdentity) -> Option<String> {
    let account = || id.account.as_ref().map(|(a, _)| a.as_str()).filter(|a| !a.is_empty());
    let realm = || id.realm.as_deref().filter(|r| !r.is_empty());
    Some(match layer {
        Layer::Machine => "Machine.ini".to_owned(),
        Layer::User => "User.ini".to_owned(),
        Layer::Account => format!("Account.{}.ini", account()?),
        Layer::Realm => format!("Realm.{}.{}.ini", account()?, realm()?),
        Layer::Character => {
            let (name, cid) = id.character.as_ref().filter(|(n, c)| !n.is_empty() && *c != 0)?;
            let code = crate::saved_data::encode_id(&format!("{cid:016x}"));
            format!("Character.{}.{}.{name}.{code}.ini", account()?, realm()?)
        }
    })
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

    #[test]
    fn layers_keep_apart_and_dropping_forgets() {
        let mut v = ConsoleVars::builtin();
        v.take_changed();
        // hud.xpBarDisplay's home is the Character layer; on the User layer it reads and writes slot 1.
        assert!(v.set("hud.xpBarDisplay", CVar::Number(2.0)));
        v.set_layer(Layer::Account);
        v.set_layer(Layer::Realm);
        v.set_layer(Layer::Character);
        assert_eq!(v.get("hud.xpBarDisplay"), Some(&CVar::Number(2.0)));
        assert!(v.set("hud.xpBarDisplay", CVar::Number(3.0)));
        // camera.fovY's home is User: set in the world it still lands on layer 1.
        assert!(v.set("camera.fovY", CVar::Number(90.0)));
        assert_eq!(v.take_changed(), ["hud.xpBarDisplay", "camera.fovY"]);
        v.set_layer(Layer::Realm);
        assert_eq!(v.get("hud.xpBarDisplay"), Some(&CVar::Number(2.0)));
        assert_eq!(v.get("camera.fovY"), Some(&CVar::Number(90.0)));
        assert_eq!(v.take_changed(), ["hud.xpBarDisplay"]);
        // Only what was set at a layer is saved there.
        assert_eq!(v.save_ini(Layer::User, None), "camera.fovY=90\r\nhud.xpBarDisplay=2\r\n");
        assert_eq!(v.save_ini(Layer::Character, None), "");
    }

    #[test]
    fn settings_files_load_and_save_as_the_client_writes_them() {
        let mut v = ConsoleVars::builtin();
        let text = "lod.defaults=2\r\nplayer.doubleTapToDash=true\r\nui.zoneMap.ghostedIconsAlpha=0.7\r\n\
                    video.exclusiveDisplayMode=3440,1440,144\r\ncamera.fovY  =99 \t\r\nnot a line\r\n\
                    tutorial.visibilityFlags=2684354554\r\ncamera.shake=maybe\r\n";
        assert_eq!(v.load_ini(Layer::User, text), 6);
        assert_eq!(v.get("camera.fovY"), Some(&CVar::Number(99.0)));
        assert_eq!(v.get("player.doubleTapToDash"), Some(&CVar::Bool(true)));
        assert_eq!(v.get("tutorial.visibilityFlags"), Some(&CVar::Number(2684354554.0)));
        assert_eq!(v.get(EXCLUSIVE_DISPLAY_MODE), Some(&CVar::Vector([3440.0, 1440.0, 144.0])));
        assert_eq!(v.get("camera.shake"), Some(&CVar::Bool(true)));
        assert!(v.set("camera.dialogDolly", CVar::Number(7.5)));
        let out = v.save_ini(Layer::User, Some(text));
        assert_eq!(
            out,
            "lod.defaults=2\r\nplayer.doubleTapToDash=true\r\nui.zoneMap.ghostedIconsAlpha=0.7\r\n\
             video.exclusiveDisplayMode=3440,1440,144\r\ncamera.fovY=99\r\nnot a line\r\n\
             tutorial.visibilityFlags=2684354554\r\ncamera.dialogDolly=7.5\r\n"
        );
        // A layer above the current one is not read.
        assert_eq!(v.load_ini(Layer::Character, "hud.xpBarDisplay=1"), 0);
    }

    #[test]
    fn the_logins_strings_as_the_client_writes_them() {
        let mut v = ConsoleVars::builtin();
        // Lines of a real client's `User.ini`, `Account.<account>.ini` and `Realm.<account>.<realm>.ini`.
        v.load_ini(Layer::User, "login.account=1@test.com\r\nlogin.saveAccount=true\r\n");
        assert_eq!(v.get("login.account"), Some(&CVar::String("1@test.com".into())));
        v.set_layer(Layer::Account);
        let line = "login.realm=\"Halon Ring (Sandbox - US East)\"\r\n";
        v.load_ini(Layer::Account, line);
        assert_eq!(v.get("Login.Realm"), Some(&CVar::String("Halon Ring (Sandbox - US East)".into())));
        assert_eq!(v.save_ini(Layer::Account, None), line);
        let odd = "a \"b\"\\c";
        assert_eq!(unquote(&quote(odd)), odd);
        // Going back to the login screen forgets the account's.
        v.set_layer(Layer::User);
        assert_eq!(v.get("login.realm"), Some(&CVar::String(String::new())));
    }

    #[test]
    fn unsaved_flag_keeps_a_variable_out() {
        let mut v = ConsoleVars::builtin();
        // demotime.remaining has flags 3 (FUN_140937450).
        assert!(v.set("demotime.remaining", CVar::Number(5.0)));
        assert_eq!(v.save_ini(Layer::User, Some("demotime.remaining=1\r\n")), "");
    }

    #[test]
    fn percent_g() {
        assert_eq!(format_g(f64::from(0.7f32)), "0.7");
        assert_eq!(format_g(f64::from(0.9f32)), "0.9");
        assert_eq!(format_g(50.0), "50");
        assert_eq!(format_g(123456.0), "123456");
        assert_eq!(format_g(1234567.0), "1.23457e+06");
        assert_eq!(format_g(0.0001), "0.0001");
        assert_eq!(format_g(0.00001), "1e-05");
        assert_eq!(format_g(-2.5), "-2.5");
    }

    #[test]
    fn file_names() {
        let mut id = crate::SaveIdentity::default();
        assert_eq!(settings_file_name(Layer::User, &id).as_deref(), Some("User.ini"));
        assert_eq!(settings_file_name(Layer::Account, &id), None);
        id.account = Some(("1@test.com".into(), 1));
        id.realm = Some("OpenStar".into());
        id.character = Some(("Aurin Female".into(), 5));
        assert_eq!(settings_file_name(Layer::Account, &id).as_deref(), Some("Account.1@test.com.ini"));
        assert_eq!(settings_file_name(Layer::Realm, &id).as_deref(), Some("Realm.1@test.com.OpenStar.ini"));
        // Id 5 is `bbbbbbbbbbbbabbb`, as the real client's file for that character is named.
        assert_eq!(
            settings_file_name(Layer::Character, &id).as_deref(),
            Some("Character.1@test.com.OpenStar.Aurin Female.bbbbbbbbbbbbabbb.ini")
        );
    }

    #[test]
    fn numbers_keep_to_their_range_and_window_pairs_round_trip() {
        let mut v = ConsoleVars::builtin();
        assert!(v.set("camera.fovY", CVar::Number(500.0)));
        assert_eq!(v.get("camera.fovY"), Some(&CVar::Number(120.0)));
        let ini = "video.framerateMax=5\r\nvideo.windowSize=2272,1447\r\nvideo.windowPos=-7,0\r\n";
        assert_eq!(v.load_ini(Layer::User, ini), 3);
        assert_eq!(v.get("video.framerateMax"), Some(&CVar::Number(15.0)));
        // Lua does not see the pairs; the host does.
        assert_eq!(v.get(WINDOW_SIZE), None);
        assert_eq!(v.value(WINDOW_SIZE), Some(&CVar::Vector([2272.0, 1447.0, 0.0])));
        assert_eq!(v.value(WINDOW_POS), Some(&CVar::Vector([-7.0, 0.0, 0.0])));
        assert_eq!(
            v.save_ini(Layer::User, None),
            "camera.fovY=120\r\nvideo.framerateMax=15\r\nvideo.windowPos=-7,0\r\nvideo.windowSize=2272,1447\r\n"
        );
    }
}
