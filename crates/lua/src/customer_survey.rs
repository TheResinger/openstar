//! The customer survey manager (`DAT_140c659e0`), `CustomerSurveyLib` (preloaded, `FUN_14073d980`) and
//! `CustomerSurveyTypeLib` (preloaded, `FUN_14073c7d0`), the `Game.CustomerSurvey` object the `CustomerSurvey`
//! addon reads (`spec/protocol/0x033E-CustomerSurveyRequest.md`).
//!
//! The manager keeps a vector (`+0x08..+0x10`) of 8-byte entries `{ +0x00 survey id, +0x04 object id }`. 0x033E
//! (`FUN_1404b40b0`) appends its entry unless an equal one is queued, first erasing the oldest when 50 are, and then
//! fires `NewCustomerSurveyRequest(count)` whether or not it appended.
//!
//! `GetPendingCount` (`FUN_14073dc80`) is the count. `GetPending(n)` (`FUN_14073db00`) is the `n`th entry (1-based)
//! as a `Game.CustomerSurvey`, nothing when `n` is past the end, and a table of all of them when `n` is absent or
//! not positive. Each object (`FUN_14073c950`) is a copy of the entry followed by 0x410 zeroed bytes, the answers
//! `SetResults` / `SetComment` fill, so it outlives the entry.
//!
//! `CustomerSurveyTypeLib` returns the `Game.CustomerSurvey` metatable, whose `__index` is itself (13 functions at
//! `0x140c5f030`). Built here: `isCustomerSurvey` (`FUN_14073c9f0`), `GetSurveyId` (`FUN_14073d150`, `+0x00`),
//! `GetObjectId` (`FUN_14073d0e0`, `+0x04`), `GetSurveyType` (`FUN_14073d1c0`, the survey's `CustomerSurvey.tbl`
//! `customerSurveyTypeEnum`) and `__eq` (`FUN_14073d890`). Each getter returns nothing when its argument is not a
//! survey, and `GetSurveyType` nothing for an id with no row. The others, which read the questions' texts and send
//! or cancel the answers, raise errors naming their natives.

use std::cell::RefCell;
use std::collections::HashMap;

use mlua::{Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::AnyMessage;

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

/// The most entries the manager keeps (`FUN_1404b40b0`).
pub const MAX_PENDING: usize = 50;

/// A pending survey: the manager's entry, and the object `GetPending` copies it into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustomerSurvey {
    /// `+0x00`: the `CustomerSurvey.tbl` `ID`.
    pub survey_id: u32,
    /// `+0x04`: the surveyed object's id.
    pub object_id: u32,
}

/// The survey manager's state.
#[derive(Debug, Clone, Default)]
pub struct SurveyState {
    /// `CustomerSurvey.tbl`: `customerSurveyTypeEnum` by `ID`.
    pub types: HashMap<u32, u32>,
    /// `+0x08`: the pending surveys, oldest first.
    pub pending: Vec<CustomerSurvey>,
}

/// The survey manager, kept in [`Units`].
pub type SurveyCell = RefCell<SurveyState>;

impl Units {
    /// `CustomerSurvey.tbl`'s `customerSurveyTypeEnum` by `ID`.
    pub fn with_customer_survey_types(self, types: HashMap<u32, u32>) -> Units {
        self.surveys.borrow_mut().types = types;
        self
    }

    /// Applies `msg` if it is 0x033E; returns whether it was.
    pub(crate) fn apply_customer_survey(&self, msg: &AnyMessage) -> bool {
        let AnyMessage::CustomerSurveyRequest(m) = msg else { return self.apply_achievement(msg) };
        let entry = CustomerSurvey { survey_id: u32::from(m.survey_id), object_id: m.object_id };
        let count = {
            let mut s = self.surveys.borrow_mut();
            if !s.pending.contains(&entry) {
                if s.pending.len() >= MAX_PENDING {
                    s.pending.remove(0);
                }
                s.pending.push(entry);
            }
            s.pending.len()
        };
        self.fire("NewCustomerSurveyRequest", vec![EventArg::Int(count as i64)]);
        true
    }
}

impl UserData for CustomerSurvey {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        for &(name, f) in METHODS {
            m.add_function(name, move |lua, args: MultiValue| f(lua, args));
        }
        for &(name, addr) in NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> { Err(not_built(name, addr)) });
        }
        m.add_meta_function(MetaMethod::Eq, |_, (a, b): (Value, Value)| Ok(equal(&a, &b)));
    }
}

fn survey_of(v: &Value) -> Option<CustomerSurvey> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<CustomerSurvey>().ok().map(|s| *s)
}

fn first(args: &MultiValue) -> Option<CustomerSurvey> {
    args.iter().next().and_then(survey_of)
}

/// `FUN_14073d890`: two nils are equal, a nil and a survey are not, two surveys are when both ids match.
fn equal(a: &Value, b: &Value) -> bool {
    match (survey_of(a), survey_of(b)) {
        (Some(a), Some(b)) => a == b,
        (None, None) => a.is_nil() && b.is_nil(),
        _ => false,
    }
}

type Method = fn(&Lua, MultiValue) -> mlua::Result<MultiValue>;

fn one(lua: &Lua, v: Option<impl mlua::IntoLua>) -> mlua::Result<MultiValue> {
    match v {
        Some(v) => Ok(MultiValue::from_iter([v.into_lua(lua)?])),
        None => Ok(MultiValue::new()),
    }
}

/// The `Game.CustomerSurvey` functions built here.
const METHODS: &[(&str, Method)] = &[
    ("isCustomerSurvey", |lua, args| one(lua, Some(first(&args).is_some()))),
    ("GetSurveyId", |lua, args| one(lua, first(&args).map(|s| s.survey_id))),
    ("GetObjectId", |lua, args| one(lua, first(&args).map(|s| s.object_id))),
    ("GetSurveyType", |lua, args| {
        let ty = first(&args).and_then(|s| units(lua)?.surveys.borrow().types.get(&s.survey_id).copied());
        one(lua, ty)
    }),
];

/// The `Game.CustomerSurvey` functions not built here.
const NOT_BUILT: &[(&str, u64)] = &[
    ("GetTitle", 0x14073cb30),
    ("GetQuestions", 0x14073cee0),
    ("GetResults", 0x14073d240),
    ("GetComment", 0x14073d3c0),
    ("SetResults", 0x14073d480),
    ("SetComment", 0x14073d640),
    ("SendResult", 0x14073d730),
    ("Cancel", 0x14073d7a0),
];

fn not_built(name: &str, addr: u64) -> mlua::Error {
    mlua::Error::runtime(format!("CustomerSurvey:{name} is not implemented (client FUN_{addr:x})"))
}

fn pending(lua: &Lua) -> Vec<CustomerSurvey> {
    units(lua).map(|u| u.surveys.borrow().pending.clone()).unwrap_or_default()
}

/// `CustomerSurveyLib.GetPending` (`FUN_14073db00`).
fn get_pending(lua: &Lua, n: Option<i64>) -> mlua::Result<MultiValue> {
    let list = pending(lua);
    match n.filter(|&n| n > 0) {
        None => one(lua, Some(lua.create_sequence_from(list)?)),
        Some(n) => one(lua, usize::try_from(n - 1).ok().and_then(|i| list.get(i).copied())),
    }
}

/// `CustomerSurveyLib`. Its constants come from the catalogue.
#[derive(Default)]
pub struct CustomerSurveyLib;

impl ApiModule for CustomerSurveyLib {
    fn name(&self) -> &'static str {
        "CustomerSurveyLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "CustomerSurveyLib")?;
        t.set("GetPending", lua.create_function(|lua, n: Option<i64>| get_pending(lua, n))?)?;
        t.set("GetPendingCount", lua.create_function(|lua, ()| Ok(pending(lua).len()))?)?;
        Ok(t)
    }
}

/// `CustomerSurveyTypeLib`: the `Game.CustomerSurvey` functions as a table.
#[derive(Default)]
pub struct CustomerSurveyTypeLib;

impl ApiModule for CustomerSurveyTypeLib {
    fn name(&self) -> &'static str {
        "CustomerSurveyTypeLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        for &(name, f) in METHODS {
            t.set(name, lua.create_function(move |lua, args: MultiValue| f(lua, args))?)?;
        }
        for &(name, addr) in NOT_BUILT {
            t.set(name, lua.create_function(move |_, _: MultiValue| -> mlua::Result<()> { Err(not_built(name, addr)) })?)?;
        }
        t.set("__eq", lua.create_function(|_, (a, b): (Value, Value)| Ok(equal(&a, &b)))?)?;
        t.set("__index", t.clone())?;
        Ok(t)
    }
}
