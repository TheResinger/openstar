//! The client's two wide-string encodings, held as raw UTF-16 units so that any wire value (unpaired surrogates
//! included) decodes and re-encodes unchanged.

use core::fmt;

/// Length-prefixed wide string (`FUN_140336040` / `FUN_140336a40`): no terminator on the wire.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct WString(pub Vec<u16>);

impl WString {
    pub fn units(&self) -> &[u16] {
        &self.0
    }

    pub fn to_string_lossy(&self) -> String {
        String::from_utf16_lossy(&self.0)
    }
}

impl From<&str> for WString {
    fn from(s: &str) -> Self {
        Self(s.encode_utf16().collect())
    }
}

impl fmt::Debug for WString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.to_string_lossy())
    }
}

/// Fixed-capacity wide string (`FUN_1400c2f70`, the login request's account): a 16-bit unit count that includes the
/// terminator, then the units. `units` holds every unit on the wire, terminator included, so a non-canonical value
/// still round-trips; build canonical values with [`FixedWString::from_str_terminated`].
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct FixedWString {
    pub units: Vec<u16>,
}

impl FixedWString {
    /// `s` plus the NUL terminator the client counts.
    pub fn from_str_terminated(s: &str) -> Self {
        let mut units: Vec<u16> = s.encode_utf16().collect();
        units.push(0);
        Self { units }
    }

    /// The text before the first NUL.
    pub fn text(&self) -> String {
        let end = self.units.iter().position(|&u| u == 0).unwrap_or(self.units.len());
        String::from_utf16_lossy(&self.units[..end])
    }
}

impl fmt::Debug for FixedWString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FixedWString({:?}, {} units)", self.text(), self.units.len())
    }
}
