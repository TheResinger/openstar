//! `RealmSelectScreenLib` (`FUN_140046750`, table `0x140c57930`): the realm-select screen's library over the realms and
//! messages of 0x0761 RealmList. The rules are in `spec/rules/login-and-realm-select.md`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use mlua::{Lua, MultiValue, Table, Value};
use openstar_wire::{RealmList, RealmMessageGroup};

use crate::ApiModule;

/// A realm of the list, as `GetRealmList` shows it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmRow {
    pub id: u32,
    pub name: String,
    /// `strNote`.
    pub note: String,
    /// `+0x14`; bit 4 is `bFactionRestricted`.
    pub flags: u32,
    /// `PreGameLib.CodeEnumRealmPVPType`.
    pub pvp_type: u8,
    /// `PreGameLib.CodeEnumRealmStatus`.
    pub status: u8,
    /// `PreGameLib.CodeEnumRealmPopulation`.
    pub population: u8,
    /// The account's characters there.
    pub characters: u32,
    /// The one last played.
    pub last_played: String,
}

/// What the screen asks of the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RealmSelectRequest {
    /// `SelectRealm`: join this realm (`FUN_140045b70`).
    Select { id: u32, name: String },
    ExitToLogin,
    ExitToCharacter,
}

/// The realm-select screen's state (its object, `DAT_140c66e40`).
#[derive(Default)]
pub struct RealmSelect {
    /// `+0xc8`.
    realms: RefCell<Vec<RealmRow>>,
    /// `+0xd8`, in the client's language.
    messages: RefCell<Vec<String>>,
    /// `+0xc0`: the picked realm's place in the list, the first until one is.
    current: Cell<usize>,
    /// `+0xa8` is not 0: the screen is being left or joins a realm.
    busy: Cell<bool>,
    requests: RefCell<Vec<RealmSelectRequest>>,
}

/// Each group's message in the client's language, its first where that is empty (`FUN_140047480`, `FUN_140041290`).
/// English is the client's first language.
pub fn messages_text(groups: &[RealmMessageGroup]) -> Vec<String> {
    groups.iter().filter_map(|g| g.messages.first()).map(|m| m.to_string_lossy()).collect()
}

impl RealmSelect {
    /// 0x0761 (`FUN_140045e30`). `text` finds a `LocalizedText.tbl` row. The caller fires `RealmListChanged` and clears
    /// the network status after it.
    pub fn set_list(&self, m: &RealmList, text: impl Fn(u32) -> String) {
        let row = |r: &openstar_wire::RealmEntry| RealmRow {
            id: r.realm_id,
            name: r.name.to_string_lossy(),
            note: text(r.unknown_10),
            flags: r.unknown_14,
            pvp_type: r.unknown_18,
            status: r.unknown_1c,
            population: r.unknown_20,
            characters: r.note.unknown_4,
            last_played: r.note.text.to_string_lossy(),
        };
        self.realms.replace(m.realms.iter().map(row).collect());
        self.messages.replace(messages_text(&m.messages));
    }

    pub fn take_requests(&self) -> Vec<RealmSelectRequest> {
        self.requests.take()
    }

    fn request(&self, r: RealmSelectRequest) {
        self.busy.set(true);
        self.requests.borrow_mut().push(r);
    }

    /// `SetCurrentRealm(nRealmId)` (`FUN_140047600`). An id the list does not have changes nothing.
    fn set_current(&self, id: u32) {
        if let Some(i) = self.realms.borrow().iter().rposition(|r| r.id == id) {
            self.current.set(i);
        }
    }

    /// `SelectRealm()` (`FUN_140047680`).
    fn select(&self) {
        let picked = self.realms.borrow().get(self.current.get()).map(|r| (r.id, r.name.clone()));
        if let (false, Some((id, name))) = (self.busy.get(), picked) {
            self.request(RealmSelectRequest::Select { id, name });
        }
    }

    fn list(&self, lua: &Lua) -> mlua::Result<Table> {
        let out = lua.create_table()?;
        for r in &*self.realms.borrow() {
            let t = lua.create_table()?;
            t.set("nRealmId", r.id as i32)?;
            t.set("nPopulation", r.population)?;
            t.set("strName", r.name.as_str())?;
            t.set("strNote", r.note.as_str())?;
            t.set("nRealmStatus", r.status)?;
            t.set("nCount", r.characters as i32)?;
            t.set("nRealmPVPType", r.pvp_type)?;
            t.set("bFactionRestricted", r.flags & 0x10 != 0)?;
            t.set("strLastPlayed", r.last_played.as_str())?;
            out.push(t)?;
        }
        Ok(out)
    }
}

/// `RealmSelectScreenLib` over the screen's state.
pub struct RealmSelectScreenLib(pub Rc<RealmSelect>);

impl ApiModule for RealmSelectScreenLib {
    fn name(&self) -> &'static str {
        "RealmSelectScreenLib"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        let screen = || Rc::clone(&self.0);
        // `FUN_140046790`.
        let s = screen();
        t.set("GetRealmList", lua.create_function(move |lua, ()| s.list(lua))?)?;
        // `FUN_140047480`: nothing while there are none.
        let s = screen();
        t.set(
            "GetRealmMessages",
            lua.create_function(move |lua, ()| {
                let messages = s.messages.borrow();
                if messages.is_empty() {
                    return Ok(MultiValue::new());
                }
                Ok(MultiValue::from_vec(vec![Value::Table(lua.create_sequence_from(messages.iter().cloned())?)]))
            })?,
        )?;
        let s = screen();
        t.set(
            "SetCurrentRealm",
            lua.create_function(move |_, id: Option<f64>| {
                s.set_current(id.map_or(u32::MAX, |id| id as i64 as u32));
                Ok(())
            })?,
        )?;
        let s = screen();
        t.set(
            "SelectRealm",
            lua.create_function(move |_, ()| {
                s.select();
                Ok(())
            })?,
        )?;
        for (name, request) in [
            // `FUN_1400476a0`, `FUN_140047730`: these do not look at the screen's state.
            ("ExitToLogin", RealmSelectRequest::ExitToLogin),
            ("ExitToCharacter", RealmSelectRequest::ExitToCharacter),
        ] {
            let s = screen();
            let f = lua.create_function(move |_, ()| {
                s.request(request.clone());
                Ok(())
            })?;
            t.set(name, f)?;
        }
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LuaRuntime, PreGameLib};
    use openstar_wire::{RealmEntry, RealmNote};

    fn screen() -> (Rc<RealmSelect>, LuaRuntime) {
        let entry = |realm_id, name: &str, count| RealmEntry {
            realm_id,
            name: name.into(),
            unknown_10: 7,
            unknown_14: 0x10,
            unknown_18: 1,
            unknown_1c: 4,
            unknown_20: 2,
            note: RealmNote { unknown_4: count, text: "Ana".into(), ..Default::default() },
            ..Default::default()
        };
        let list = RealmList {
            realms: vec![entry(3, "Nexus", 0), entry(5, "Entity", 2)],
            messages: vec![RealmMessageGroup { unknown_0: 0, messages: vec!["Up".into(), "Auf".into()] }],
            ..Default::default()
        };
        let s = Rc::new(RealmSelect::default());
        s.set_list(&list, |id| format!("text {id}"));
        let mut rt = LuaRuntime::new().unwrap();
        rt.register(PreGameLib::default()).unwrap();
        rt.register(RealmSelectScreenLib(Rc::clone(&s))).unwrap();
        (s, rt)
    }

    #[test]
    fn the_list_as_the_addon_reads_it() {
        let (_, rt) = screen();
        rt.eval(
            "t",
            "local l = RealmSelectScreenLib.GetRealmList() assert(#l == 2) local r = l[2] \
             assert(r.nRealmId == 5 and r.strName == 'Entity' and r.strNote == 'text 7' and r.nCount == 2) \
             assert(r.nRealmPVPType == PreGameLib.CodeEnumRealmPVPType.PVP and r.bFactionRestricted == true) \
             assert(r.nRealmStatus == PreGameLib.CodeEnumRealmStatus.Up and r.nPopulation == 2) \
             assert(r.strLastPlayed == 'Ana') \
             assert(table.concat(RealmSelectScreenLib.GetRealmMessages(), '|') == 'Up') \
             assert(PreGameLib.GetLastRealmMessages() == nil)",
        )
        .unwrap();
    }

    #[test]
    fn joining_a_realm_once() {
        let (s, rt) = screen();
        let run = |code: &str| {
            rt.eval("t", code).unwrap();
            s.take_requests()
        };
        let select = "RealmSelectScreenLib.SelectRealm()";
        assert_eq!(
            run("RealmSelectScreenLib.SetCurrentRealm(5) RealmSelectScreenLib.SetCurrentRealm(99) RealmSelectScreenLib.SelectRealm()"),
            [RealmSelectRequest::Select { id: 5, name: "Entity".into() }]
        );
        assert!(run(select).is_empty());
        assert_eq!(run("RealmSelectScreenLib.ExitToCharacter()"), [RealmSelectRequest::ExitToCharacter]);
        // With none picked, the first.
        let (s, rt) = screen();
        rt.eval("t", select).unwrap();
        assert_eq!(s.take_requests(), [RealmSelectRequest::Select { id: 3, name: "Nexus".into() }]);
    }
}
