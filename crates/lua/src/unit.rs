//! The `Unit` class: what addons see of a unit in the world (`Unit` methods table `0x140c5a770`).
//!
//! A Lua `Unit` is a handle on a unit id. The client resolves the handle on every call (`FUN_1406499e0`) and a
//! method on a unit that no longer exists returns nil; [`LuaUnit`] does the same against the [`Units`] the client
//! attaches with [`LuaRuntime::attach_units`](crate::LuaRuntime::attach_units).
//!
//! The stat methods compute with the client's combat formulas (`openstar-rules`, `spec/rules/combat-formulas.md`);
//! each cites its Lua binding.

use std::cell::{Ref, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use mlua::{Lua, MetaMethod, UserData, UserDataMethods, Value};
use openstar_rules::{CombatUnit, Formulas, UnitProperties};

/// What the client knows about one unit: its properties as the server sent them, level, kind and vitals.
#[derive(Debug, Clone, Default)]
pub struct UnitState {
    pub props: UnitProperties,
    pub level: u32,
    pub scaled_level: u32,
    /// `unit_kind` (`openstar_rules::unit::kind`).
    pub kind: u32,
    pub health: u32,
    pub max_health: u32,
    pub shield: u32,
    pub max_shield: u32,
}

impl CombatUnit for UnitState {
    fn prop(&self, id: u32) -> f32 {
        self.props.get(id)
    }
    fn level(&self) -> u32 {
        self.level
    }
    fn scaled_level(&self) -> u32 {
        self.scaled_level
    }
    fn unit_kind(&self) -> u32 {
        self.kind
    }
    fn health(&self) -> u32 {
        self.health
    }
    fn max_health(&self) -> u32 {
        self.max_health
    }
    fn shield(&self) -> u32 {
        self.shield
    }
    fn max_shield(&self) -> u32 {
        self.max_shield
    }
}

/// The units addons can reach, by id, and the `GameFormula.tbl` rows the stat methods read.
pub struct Units {
    formulas: Formulas,
    units: RefCell<HashMap<u32, UnitState>>,
}

impl Units {
    pub fn new(formulas: Formulas) -> Units {
        Units { formulas, units: RefCell::new(HashMap::new()) }
    }

    pub fn formulas(&self) -> &Formulas {
        &self.formulas
    }

    /// Adds or replaces unit `id`.
    pub fn insert(&self, id: u32, state: UnitState) {
        self.units.borrow_mut().insert(id, state);
    }

    /// Changes unit `id` in place; false if there is no such unit.
    pub fn update(&self, id: u32, f: impl FnOnce(&mut UnitState)) -> bool {
        match self.units.borrow_mut().get_mut(&id) {
            Some(u) => {
                f(u);
                true
            }
            None => false,
        }
    }

    /// Removes unit `id`; Lua handles on it then return nil.
    pub fn remove(&self, id: u32) {
        self.units.borrow_mut().remove(&id);
    }

    pub fn get(&self, id: u32) -> Option<Ref<'_, UnitState>> {
        Ref::filter_map(self.units.borrow(), |m| m.get(&id)).ok()
    }
}

/// The attached units, if any.
pub(crate) fn units(lua: &Lua) -> Option<Rc<Units>> {
    lua.app_data_ref::<Rc<Units>>().map(|u| Rc::clone(&u))
}

/// A Lua `Unit`: a handle on unit `id`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaUnit(pub u32);

/// Runs `f` on the unit a handle names, or returns nil when it is gone (`FUN_1406499e0` returning null).
fn with_unit<R: mlua::IntoLua>(
    lua: &Lua,
    id: u32,
    f: impl FnOnce(&Lua, &Formulas, &UnitState) -> mlua::Result<R>,
) -> mlua::Result<Value> {
    let Some(units) = units(lua) else { return Ok(Value::Nil) };
    let Some(unit) = units.get(id) else { return Ok(Value::Nil) };
    mlua::IntoLua::into_lua(f(lua, units.formulas(), &unit)?, lua)
}

use crate::unit_stats::{AmountFn, BoolFn, NumberFn};

fn add_number<M: UserDataMethods<LuaUnit>>(m: &mut M, name: &'static str, f: NumberFn) {
    m.add_method(name, move |lua, this, ()| with_unit(lua, this.0, |_, fs, u| Ok(f(fs, u))));
}

fn add_bool<M: UserDataMethods<LuaUnit>>(m: &mut M, name: &'static str, f: BoolFn) {
    m.add_method(name, move |lua, this, ()| with_unit(lua, this.0, |_, fs, u| Ok(f(fs, u))));
}

fn add_amount<M: UserDataMethods<LuaUnit>>(m: &mut M, name: &'static str, f: AmountFn) {
    m.add_method(name, move |lua, this, ()| {
        with_unit(lua, this.0, |lua, fs, u| {
            let (amount, dr) = f(fs, u);
            let t = lua.create_table_with_capacity(0, 2)?;
            t.set("nAmount", amount)?;
            t.set("eDRState", dr)?;
            Ok(t)
        })
    });
}

impl UserData for LuaUnit {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // `__eq` (0x140662550): the same unit.
        m.add_meta_method(MetaMethod::Eq, |_, this, other: mlua::AnyUserData| {
            Ok(other.borrow::<LuaUnit>().map(|o| *o == *this).unwrap_or(false))
        });
        m.add_method("IsValid", |lua, this, ()| Ok(units(lua).is_some_and(|u| u.get(this.0).is_some())));
        for &(name, f) in crate::unit_stats::NUMBERS {
            add_number(m, name, f);
        }
        for &(name, f) in crate::unit_stats::AMOUNTS {
            add_amount(m, name, f);
        }
        for &(name, f) in crate::unit_stats::BOOLS {
            add_bool(m, name, f);
        }
    }
}
