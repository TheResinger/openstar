//! `ApolloColor` (base environment; library @0x140c57770: `new`, `is`,
//! `SetColor`; methods @0x140c577b0: `IsSameColorAs`, `ToTable`, `IsLinked`,
//! `GetColorString`, `__eq`).
//!
//! `new` takes, as used across the shipped UI:
//! - a colour name from the client's colour table (`"ItemQuality_Good"`):
//!   a *linked* colour;
//! - an `AARRGGBB` hex string (`"00000000"`, `string.format('%02XFF0000', a)`);
//! - numbers `r, g, b[, a]` in 0..1;
//! - a table `{ r, g, b, a }` (what `ToTable` returns).
//!
//! Named colours resolve through [`Host::colors`](crate::host), then the
//! attached window system's colour table (`ApolloColors.xml` plus the
//! client's built-in names). **PROVISIONAL**: an unknown name is opaque white. `GetColorString` returns the name for a
//! linked colour and `AARRGGBB` otherwise.

use mlua::{AnyUserData, Lua, MetaMethod, Table, UserData, UserDataMethods, Value, Variadic};

use crate::host::host;
use crate::ApiModule;

#[derive(Debug, Clone, PartialEq)]
pub struct ApolloColor {
    pub name: Option<String>,
    pub rgba: [f32; 4],
}

impl ApolloColor {
    fn hex(&self) -> String {
        let [r, g, b, a] = self.rgba.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
        format!("{a:02X}{r:02X}{g:02X}{b:02X}")
    }
}

/// Parse `AARRGGBB` (8 hex digits).
fn parse_argb(s: &str) -> Option<[f32; 4]> {
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    let c = |shift: u32| ((v >> shift) & 0xff) as f32 / 255.0;
    Some([c(16), c(8), c(0), c(24)])
}

fn from_args(lua: &Lua, args: Variadic<Value>) -> mlua::Result<ApolloColor> {
    let num = |v: Option<&Value>| match v {
        Some(Value::Integer(i)) => Some(*i as f32),
        Some(Value::Number(n)) => Some(*n as f32),
        _ => None,
    };
    match args.first() {
        Some(Value::String(s)) => {
            let s = s.to_str()?.to_owned();
            if let Some(rgba) = parse_argb(&s) {
                return Ok(ApolloColor { name: None, rgba });
            }
            let named = host(lua).colors.borrow().get(&s).copied();
            // Then the window system's colour table (ApolloColors.xml and the
            // client's built-in names), when one is attached.
            let rgba = named
                .or_else(|| {
                    let ui = crate::window::ui(lua).ok()?;
                    let c = ui.res.borrow().colors.resolve(&s)?;
                    Some(c.to_array())
                })
                .unwrap_or([1.0; 4]);
            Ok(ApolloColor {
                name: Some(s),
                rgba,
            })
        }
        Some(Value::Table(t)) => {
            let f = |k: &str, d: f32| t.get::<Option<f32>>(k).map(|v| v.unwrap_or(d));
            Ok(ApolloColor {
                name: None,
                rgba: [f("r", 0.0)?, f("g", 0.0)?, f("b", 0.0)?, f("a", 1.0)?],
            })
        }
        Some(Value::UserData(ud)) => Ok(ud.borrow::<ApolloColor>()?.clone()),
        first => {
            let (Some(r), Some(g), Some(b)) = (num(first), num(args.get(1)), num(args.get(2)))
            else {
                // `0x140143670`: nil, or anything else that is no colour, is the palette's first one without an error:
                // black (`0x140c777d0`). The stock Challenges window asks for one past the gold tier's.
                return Ok(ApolloColor { name: None, rgba: [0.0, 0.0, 0.0, 1.0] });
            };
            Ok(ApolloColor {
                name: None,
                rgba: [r, g, b, num(args.get(3)).unwrap_or(1.0)],
            })
        }
    }
}

impl UserData for ApolloColor {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("ToTable", |lua, this, ()| {
            let t = lua.create_table()?;
            for (k, v) in ["r", "g", "b", "a"].iter().zip(this.rgba) {
                t.set(*k, v)?;
            }
            Ok(t)
        });
        methods.add_method("IsLinked", |_, this, ()| Ok(this.name.is_some()));
        methods.add_method("GetColorString", |_, this, ()| {
            Ok(this.name.clone().unwrap_or_else(|| this.hex()))
        });
        methods.add_method("IsSameColorAs", |_, this, other: AnyUserData| {
            Ok(other
                .borrow::<ApolloColor>()
                .is_ok_and(|o| o.rgba == this.rgba))
        });
        methods.add_meta_method(MetaMethod::Eq, |_, this, other: AnyUserData| {
            Ok(other.borrow::<ApolloColor>().is_ok_and(|o| *o == *this))
        });
        methods.add_meta_method(MetaMethod::ToString, |_, this, ()| {
            Ok(format!(
                "ApolloColor({})",
                this.name.clone().unwrap_or_else(|| this.hex())
            ))
        });
    }
}

/// `ApolloColor` (eager; added by the UI manager constructor).
pub struct ApolloColorLib;

impl ApiModule for ApolloColorLib {
    fn name(&self) -> &'static str {
        "ApolloColor"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        t.set(
            "new",
            lua.create_function(|lua, args: Variadic<Value>| from_args(lua, args))?,
        )?;
        t.set(
            "is",
            lua.create_function(|_, v: Value| {
                Ok(matches!(v, Value::UserData(ud) if ud.is::<ApolloColor>()))
            })?,
        )?;
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_argb_hex() {
        assert_eq!(parse_argb("FF000000"), Some([0.0, 0.0, 0.0, 1.0]));
        assert_eq!(parse_argb("80FF0000").map(|c| c[0]), Some(1.0));
        assert_eq!(parse_argb("ItemQuality_Good"), None);
        assert_eq!(parse_argb("12345"), None);
    }

    #[test]
    fn hex_round_trips() {
        let c = ApolloColor {
            name: None,
            rgba: parse_argb("7F102030").unwrap(),
        };
        assert_eq!(c.hex(), "7F102030");
    }
}
