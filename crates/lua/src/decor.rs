//! `Game.Decor`, a housing decor item as the decorate window holds it, and `HousingLib.PreviewVendorDecor` /
//! `PreviewCrateDecor`, which place a preview of one.
//!
//! The object (`FUN_1406ae160`) holds a 32-bit handle at `+0x08` and a 64-bit decor id at `+0x10`, the id of the
//! decor the handle finds when the object is made (its `+0x58`), else 0. Every method finds the decor again: by
//! the handle when the id is 0 (`FUN_1404c9b90`: the plot `handle >> 24` in the housing state's plot list
//! `DAT_140c659f8 + 0x70`, then the decor in it), else by the id (`FUN_1404b6e50`).
//!
//! `PreviewVendorDecor(idDecorInfo)` (`FUN_140731eb0` -> `FUN_1404b7d40`) and `PreviewCrateDecor(idLow, idHi)`
//! (`FUN_140732d70` -> `FUN_1404b7ec0`) read their arguments as integers (`FUN_1400f26a0`: 0 when absent or not a
//! number) and ask the current plot (`FUN_1405b1510(&DAT_140c7dfb0)`) to place a preview, by the decor info's hook
//! type (0xc, 0x16, 0x35 or 0x36). They always return a `Game.Decor`, never nil: with no plot the handle is 0. Openstar
//! has no plot (see `housing`), so the preview is a decor that no method finds.
//!
//! What the class's methods (table `0x140c5dc40`) give for a decor they do not find, which is all of them here:
//! `GetName` (`FUN_1406ae240`) `""` (the empty wide string at `DAT_1409f6904`); `GetId` (`FUN_1406ae360`) `0, 0`;
//! `GetHandle` (`FUN_1406ae430`) the handle; `GetDecorInfoId` / `GetDecorType` / `GetHookType` (`FUN_1406ae4a0` /
//! `FUN_1406ae530` / `FUN_1406ae5d0`) 0; `GetBuffSpell`, `GetDecorIconInfo`, `GetAttachedUnit`, `GetDecorColor`,
//! `GetSavedDecorColor`, `GetChildren` and `GetParent` nil; `IsPreview` (`FUN_1406af840`) true; `IsChair`,
//! `IsUsable`, `ValidatePlacement`, `IsParent` and `IsChild` false; and `Select`, `Deselect`, `Crate`,
//! `DestroyDecor`, `Place`, `CancelTransform`, `RevertDecorColor`, `SetPosition`, `SetRotation`, `SetScale`,
//! `SetColor`, `Translate`, `Rotate`, `ResetOrientation`, `Link`, `Unlink` and `UnlinkAllChildren` nothing. `__eq`
//! (`FUN_1406addf0`): two decors are equal when their handles or their ids are. `Decor.is` tells one apart.
//!
//! Not built: `PreviewVendorDecorAtLocation` / `PreviewCrateDecorAtLocation` (`FUN_140731f40` / `FUN_140732e20`),
//! which hand the missing plot to `FUN_1405b0600`, and the decor a plot holds.

use mlua::{Lua, MetaMethod, MultiValue, UserData, UserDataMethods, Value};

/// A `Game.Decor`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LuaDecor {
    /// `+0x08`.
    pub handle: u32,
    /// `+0x10`.
    pub decor_id: u64,
}

fn decor_of(v: &Value) -> Option<LuaDecor> {
    match v {
        Value::UserData(ud) => ud.borrow::<LuaDecor>().ok().map(|d| *d),
        _ => None,
    }
}

impl UserData for LuaDecor {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| {
            Ok(matches!((decor_of(&a), decor_of(&b)),
                (Some(a), Some(b)) if a.handle == b.handle || a.decor_id == b.decor_id))
        });
        m.add_method("GetName", |_, _, _: MultiValue| Ok(""));
        m.add_method("GetId", |_, _, _: MultiValue| Ok((0i32, 0i32)));
        m.add_method("GetHandle", |_, this, _: MultiValue| Ok(this.handle as i32));
        for name in ["GetDecorInfoId", "GetDecorType", "GetHookType"] {
            m.add_method(name, |_, _, _: MultiValue| Ok(0i32));
        }
        for name in [
            "GetBuffSpell",
            "GetDecorIconInfo",
            "GetAttachedUnit",
            "GetDecorColor",
            "GetSavedDecorColor",
            "GetChildren",
            "GetParent",
        ] {
            m.add_method(name, |_, _, _: MultiValue| Ok(Value::Nil));
        }
        m.add_method("IsPreview", |_, _, _: MultiValue| Ok(true));
        for name in ["IsChair", "IsUsable", "ValidatePlacement", "IsParent", "IsChild"] {
            m.add_method(name, |_, _, _: MultiValue| Ok(false));
        }
        for name in [
            "Select",
            "Deselect",
            "Crate",
            "DestroyDecor",
            "Place",
            "CancelTransform",
            "RevertDecorColor",
            "SetPosition",
            "SetRotation",
            "SetScale",
            "SetColor",
            "Translate",
            "Rotate",
            "ResetOrientation",
            "Link",
            "Unlink",
            "UnlinkAllChildren",
        ] {
            m.add_method(name, |_, _, _: MultiValue| Ok(()));
        }
    }
}

/// `PreviewVendorDecor` / `PreviewCrateDecor` with no plot: a decor with handle 0 (`FUN_1406ae160`).
pub(crate) fn preview(lua: &Lua) -> mlua::Result<Value> {
    Ok(Value::UserData(lua.create_userdata(LuaDecor::default())?))
}
