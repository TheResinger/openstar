//! The mail system (`world + 0x6bc8`, `spec/protocol/_MAIL.md`): the inbox and `MailSystemLib` (preloaded,
//! `FUN_1406b5f60`) with the `Game.MailSystem` message objects.
//!
//! The inbox (`+0x20`, count `+0x28`) is kept in descending mail id order (`FUN_140629a50`, searched by
//! `FUN_140629af0`). 0x05A3 MailList (`FUN_14062a340` → `FUN_140629c20`) inserts each mail whose id is not there yet
//! and ignores the rest; 0x05A7 MailRemoved takes one out.
//!
//! - `GetInbox` (`FUN_1406b45e0`): the inbox in that order, as message objects (`FUN_1406b5ed0`), which hold the
//!   mail id and look the mail up again on each call.
//! - `IsThereUnreadMail` (`FUN_1406b4c70`): whether any mail lacks flag 0x02.
//! - `is` (`FUN_1406b5d90`): whether a value is a message object.
//! - `Game.MailSystem:GetIdStr` (`FUN_1406b4420`): the held id as `%I64u`, whether or not the mail is still there.
//!
//! Not yet: `GetMessageInfo` (`FUN_1406b43c0` → `FUN_1406b33f0`) and the other message methods, the `AvailableMail`
//! / `UnavailableMail` events, 0x05A2 / 0x05A8, the mailbox range and the requests.

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{AnyMessage, MailEntry};

use crate::module::ApiModule;
use crate::unit::{units, Units};

/// Mail flag 0x02: read.
const READ: u32 = 0x02;

/// The inbox, in descending mail id order.
#[derive(Debug, Default)]
pub struct Inbox {
    mails: Vec<MailEntry>,
}

impl Inbox {
    /// The mails, newest id first.
    pub fn mails(&self) -> &[MailEntry] {
        &self.mails
    }

    fn position(&self, id: u64) -> Result<usize, usize> {
        self.mails.binary_search_by(|m| id.cmp(&m.mail_id))
    }
}

impl Units {
    /// The inbox.
    pub fn inbox(&self) -> std::cell::Ref<'_, Inbox> {
        self.mail.borrow()
    }

    /// 0x05A3 / 0x05A7; returns whether `msg` was one of them.
    pub(crate) fn apply_mail(&self, msg: &AnyMessage) -> bool {
        let mut inbox = self.mail.borrow_mut();
        match msg {
            AnyMessage::MailList(m) => {
                for mail in &m.mails {
                    if let Err(at) = inbox.position(mail.mail_id) {
                        inbox.mails.insert(at, mail.clone());
                    }
                }
            }
            AnyMessage::MailRemoved(m) => {
                if let Ok(at) = inbox.position(m.mail_id) {
                    inbox.mails.remove(at);
                }
            }
            _ => return false,
        }
        true
    }
}

/// A `Game.MailSystem` object: a mail id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaMail(pub u64);

fn mail_of(v: &Value) -> Option<LuaMail> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaMail>().ok().map(|m| *m)
}

impl UserData for LuaMail {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_function("GetIdStr", |_, this: Value| Ok(mail_of(&this).filter(|m| m.0 != 0).map(|m| m.0.to_string())));
        for &(name, addr) in MAIL_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!("MailSystem:{name} is not implemented (client FUN_{addr:x})")))
            });
        }
    }
}

/// The `Game.MailSystem` methods (`0x140b700b0`) not built here.
const MAIL_NOT_BUILT: &[(&str, u64)] = &[
    ("GetMessageInfo", 0x1406b43c0),
    ("GetExpirationTime", 0x1406b44c0),
    ("GetSenderType", 0x1406b4550),
    ("TakeAllAttachments", 0x1406b4770),
    ("TakeAttachment", 0x1406b4ad0),
    ("MarkAsRead", 0x1406b4be0),
    ("DeleteMessage", 0x1406b4de0),
    ("ReturnToSender", 0x1406b4810),
    ("TakeMoney", 0x1406b4b60),
    ("PayCoD", 0x1406b4ba0),
    ("PrepareInfractionReport", 0x1406b4850),
];

fn inbox(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    if let Some(u) = units(lua) {
        for mail in u.inbox().mails() {
            out.push(LuaMail(mail.mail_id))?;
        }
    }
    Ok(out)
}

/// `MailSystemLib`. Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct MailSystemLib;

impl ApiModule for MailSystemLib {
    fn name(&self) -> &'static str {
        "MailSystemLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "MailSystemLib")?;
        t.set("is", lua.create_function(|_, v: Value| Ok(mail_of(&v).is_some()))?)?;
        t.set("GetInbox", lua.create_function(|lua, ()| inbox(lua))?)?;
        t.set(
            "IsThereUnreadMail",
            lua.create_function(|lua, ()| {
                Ok(units(lua).is_some_and(|u| u.inbox().mails().iter().any(|m| m.flags & READ == 0)))
            })?,
        )?;
        Ok(t)
    }
}
