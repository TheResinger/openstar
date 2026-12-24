//! The client's own login form, `LoginWindow` of `UI/ClientLoginForms.xml`, and its 23 native handlers (the globals
//! table at `0x140c56540`, registered by `0x1400395c0`): the account name and password, the one-time password's keypad,
//! the code for an address the account was not used from before, and the buttons beside them. The rules are in
//! `spec/rules/login-and-realm-select.md`; the names in brackets are the functions they come from.
//!
//! What the form asks of the session goes out as [`LoginRequest`]s, and the host tells it how the sign-in goes on:
//! [`LoginForm::one_time_password`], [`LoginForm::ip_verification`], [`LoginForm::failed`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use mlua::{Lua, Table, Value, Variadic};
use openstar_ui::WindowId;

use crate::cvars::LOGIN_ACCOUNT;
use crate::host::{host, CVar};
use crate::runtime::LuaRuntime;
use crate::window::{load_form, ui};

const FORMS: &str = "UI/ClientLoginForms.xml";
/// "Remember email address": the check box `Save`.
pub const SAVE_ACCOUNT: &str = "login.saveAccount";
/// "Remember this address": the check box `SaveIP`.
pub const SAVE_IP: &str = "login.saveIp";

/// The keypad's buttons (`0x140b55720`), `AuthButtonA` to `AuthButtonJ`.
const KEYS: std::ops::RangeInclusive<char> = 'A'..='J';

/// What the login form asks of the session.
#[derive(Clone, PartialEq, Eq)]
pub enum LoginRequest {
    /// `FUN_140038570`.
    SignIn { account: String, password: String },
    /// The one-time password (`FUN_140038a90`) or the mailed code (`OnIpVerifyOkay`). `remember`: trust this address.
    Code { code: String, remember: bool },
    /// The one-time password was given up (`OnOtpAuthCancel`), or Escape pressed while the session was connecting.
    Cancel,
    /// Close the game.
    Quit,
    InvokeOptions,
    /// `OnIpVerifyWebsite`: open the platform's page.
    OpenWebsite,
}

// By hand, so that no password or code reaches a log.
impl std::fmt::Debug for LoginRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoginRequest::SignIn { account, .. } => write!(f, "SignIn({account})"),
            LoginRequest::Code { remember, .. } => write!(f, "Code(remember: {remember})"),
            LoginRequest::Cancel => f.write_str("Cancel"),
            LoginRequest::Quit => f.write_str("Quit"),
            LoginRequest::InvokeOptions => f.write_str("InvokeOptions"),
            LoginRequest::OpenWebsite => f.write_str("OpenWebsite"),
        }
    }
}

/// The login screen's state (`login + 0xa8`), as far as the form tells its values apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoginState {
    /// 0: the form can be used.
    #[default]
    Idle,
    /// 1: the keypad is up.
    OneTimePassword,
    /// 3 to 10: signing in, then connecting.
    Busy,
}

/// The form's state and its requests.
#[derive(Default)]
pub struct LoginForm {
    state: Cell<LoginState>,
    /// The account last signed in with (`+0xb0`).
    account: RefCell<String>,
    /// The digits entered on the keypad (`+0xc0`).
    code: RefCell<String>,
    /// The digit on each key (`+0xd0`), shuffled each time the keypad comes up.
    digits: RefCell<Vec<u8>>,
    random: Cell<u32>,
    requests: RefCell<Vec<LoginRequest>>,
}

fn window(lua: &Lua, name: &str) -> mlua::Result<Option<WindowId>> {
    let ui = ui(lua)?;
    let tree = ui.tree.borrow();
    Ok(tree.all_windows().into_iter().find(|id| tree.get(*id).is_some_and(|w| w.name == name)))
}

/// `FUN_1400d42f0`.
fn show(lua: &Lua, name: &str, shown: bool) -> mlua::Result<()> {
    if let Some(id) = window(lua, name)? {
        crate::window::write(lua, id, |w| w.shown = shown)?;
    }
    Ok(())
}

fn text(lua: &Lua, name: &str) -> mlua::Result<String> {
    let Some(id) = window(lua, name)? else { return Ok(String::new()) };
    Ok(crate::window::read(lua, id, |w| w.text.clone())?.unwrap_or_default())
}

fn set_text(lua: &Lua, name: &str, text: &str) -> mlua::Result<()> {
    if let Some(id) = window(lua, name)? {
        crate::window::write(lua, id, |w| crate::window::set_text(w, text.to_owned()))?;
    }
    Ok(())
}

fn focus(lua: &Lua, name: &str) -> mlua::Result<()> {
    if let Some(id) = window(lua, name)? {
        ui(lua)?.tree.borrow_mut().set_focus(Some(id));
    }
    Ok(())
}

fn checked(lua: &Lua, name: &str) -> mlua::Result<bool> {
    let Some(id) = window(lua, name)? else { return Ok(false) };
    let ui = ui(lua)?;
    let on = ui.tree.borrow().is_checked(id);
    Ok(on)
}

fn cvar_on(lua: &Lua, name: &str) -> bool {
    matches!(host(lua).cvars.borrow().value(name), Some(CVar::Bool(true)))
}

fn set_cvar(lua: &Lua, name: &str, value: CVar) {
    host(lua).cvars.borrow_mut().set(name, value);
}

/// Fire an event of no arguments to the screen's addons.
pub(crate) fn fire(lua: &Lua, event: &str) {
    host(lua).fire(lua, event, &mlua::MultiValue::new());
}

type Handler = fn(&LoginForm, &Lua) -> mlua::Result<()>;

/// The handlers without the keypad's keys, `OnEULA` (`FUN_140041e90`, `PreGameLib`'s) and `OnCredits`.
const HANDLERS: &[(&str, Handler)] = &[
    ("OnLoginReturn", LoginForm::on_return),
    ("OnLoginTab", LoginForm::on_tab),
    // `FUN_140039d90`: the exit button closes the window, whatever the session does.
    ("OnLoginEscape", |f, _| {
        f.request(LoginRequest::Quit);
        Ok(())
    }),
    ("OnLoginOptions", LoginForm::on_options),
    ("OnLoginSaveCheck", LoginForm::on_save_check),
    ("OnSaveIpCheck", LoginForm::on_save_ip_check),
    ("OnOtpAuthSubmit", LoginForm::on_code_submit),
    ("OnOtpAuthCancel", LoginForm::on_code_cancel),
    ("OnOtpAuthBackspace", LoginForm::on_code_backspace),
    ("OnIpVerifyOkay", LoginForm::on_ip_code),
    ("OnIpVerifyWebsite", |f, _| {
        f.request(LoginRequest::OpenWebsite);
        Ok(())
    }),
];

impl LoginForm {
    pub fn new() -> Rc<LoginForm> {
        let form = LoginForm::default();
        form.digits.replace((0..10).collect());
        let seed = std::time::UNIX_EPOCH.elapsed().map_or(1, |t| t.subsec_nanos());
        form.random.set(seed | 1);
        Rc::new(form)
    }

    pub fn state(&self) -> LoginState {
        self.state.get()
    }

    pub fn take_requests(&self) -> Vec<LoginRequest> {
        self.requests.take()
    }

    fn request(&self, r: LoginRequest) {
        self.requests.borrow_mut().push(r);
    }

    /// Register the handlers and load the form into the stratum `Login` (`0x1400395c0`, `FUN_1400395e0`).
    /// `account`, coming back from an error: the account last signed in with. `servers`: the `AuthString` line.
    pub fn load(self: &Rc<Self>, rt: &LuaRuntime, account: Option<&str>, servers: &str) -> mlua::Result<bool> {
        let lua = rt.lua();
        let handlers = self.handlers(lua)?;
        for pair in handlers.pairs::<Value, Value>() {
            let (name, f) = pair?;
            lua.globals().set(name, f)?;
        }
        let source = Value::String(lua.create_string(FORMS)?);
        let parent = Value::String(lua.create_string("Login")?);
        if load_form(lua, source, "LoginWindow", parent, Some(handlers))?.is_none() {
            return Ok(false);
        }
        set_text(lua, "AuthString", servers)?;
        for (check, cvar) in [("Save", SAVE_ACCOUNT), ("SaveIP", SAVE_IP)] {
            if let Some(id) = window(lua, check)? {
                ui(lua)?.tree.borrow_mut().set_checked(id, cvar_on(lua, cvar));
            }
        }
        let saved = match host(lua).cvars.borrow().value(LOGIN_ACCOUNT) {
            Some(CVar::String(s)) if cvar_on(lua, SAVE_ACCOUNT) => s.clone(),
            _ => String::new(),
        };
        let name = account.map_or(saved, str::to_owned);
        set_text(lua, "Account", &name)?;
        self.account.replace(account.unwrap_or_default().to_owned());
        focus(lua, if name.is_empty() { "Account" } else { "Password" })?;
        Ok(true)
    }

    fn handlers(self: &Rc<Self>, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        for &(name, f) in HANDLERS {
            let form = Rc::clone(self);
            t.set(name, lua.create_function(move |lua, _: Variadic<Value>| f(&form, lua))?)?;
        }
        for (key, letter) in KEYS.enumerate() {
            let form = Rc::clone(self);
            let f = lua.create_function(move |lua, _: Variadic<Value>| form.on_key(lua, key))?;
            t.set(format!("OnOtpAuthInput{letter}"), f)?;
        }
        t.set("OnEULA", lua.create_function(|lua, _: Variadic<Value>| crate::pregame::open_eula(lua))?)?;
        t.set(
            "OnCredits",
            lua.create_function(|lua, _: Variadic<Value>| {
                fire(lua, "ShowCredits");
                Ok(())
            })?,
        )?;
        Ok(t)
    }

    /// `FUN_140039aa0`: Enter, or the Login button. Keeps the "remember" setting and the name with it, then signs in
    /// if both boxes have something.
    fn on_return(&self, lua: &Lua) -> mlua::Result<()> {
        if self.state() != LoginState::Idle {
            return Ok(());
        }
        let (account, password) = (text(lua, "Account")?, text(lua, "Password")?);
        let save = checked(lua, "Save")?;
        set_cvar(lua, SAVE_ACCOUNT, CVar::Bool(save));
        set_cvar(lua, LOGIN_ACCOUNT, CVar::String(if save { account.clone() } else { String::new() }));
        if account.is_empty() || password.is_empty() {
            return Ok(());
        }
        self.sign_in(account, password);
        Ok(())
    }

    /// `FUN_140038570`.
    pub fn sign_in(&self, account: String, password: String) {
        self.account.replace(account.clone());
        self.state.set(LoginState::Busy);
        self.request(LoginRequest::SignIn { account, password });
    }

    /// `FUN_140039cb0`.
    fn on_tab(&self, lua: &Lua) -> mlua::Result<()> {
        if self.state() != LoginState::Idle {
            return Ok(());
        }
        let focused = ui(lua)?.tree.borrow().focus();
        let on_account = focused.is_some() && focused == window(lua, "Account")?;
        focus(lua, if on_account { "Password" } else { "Account" })
    }

    /// `FUN_140039dd0`.
    fn on_options(&self, lua: &Lua) -> mlua::Result<()> {
        if self.state() == LoginState::Idle {
            self.request(LoginRequest::InvokeOptions);
            fire(lua, "HideCredits");
        }
        Ok(())
    }

    /// `FUN_140039e20`: turning it off forgets the name at once.
    fn on_save_check(&self, lua: &Lua) -> mlua::Result<()> {
        if self.state() != LoginState::Idle {
            return Ok(());
        }
        let save = checked(lua, "Save")?;
        set_cvar(lua, SAVE_ACCOUNT, CVar::Bool(save));
        if !save {
            set_cvar(lua, LOGIN_ACCOUNT, CVar::String(String::new()));
        }
        Ok(())
    }

    /// `FUN_140039f70`.
    fn on_save_ip_check(&self, lua: &Lua) -> mlua::Result<()> {
        if self.state() == LoginState::Idle {
            set_cvar(lua, SAVE_IP, CVar::Bool(checked(lua, "SaveIP")?));
        }
        Ok(())
    }

    /// The account wants its one-time password (`FUN_140038870`): the keypad takes the form's place, its digits
    /// shuffled.
    pub fn one_time_password(&self, lua: &Lua) -> mlua::Result<()> {
        show(lua, "LoginWindow", true)?;
        show(lua, "LoginForm", false)?;
        show(lua, "AuthForm", true)?;
        show(lua, "IpVerifyForm", false)?;
        set_text(lua, "AuthOutputText", "")?;
        self.shuffle();
        let digits = self.digits.borrow().clone();
        for (digit, letter) in digits.iter().zip(KEYS) {
            set_text(lua, &format!("AuthButton{letter}"), &digit.to_string())?;
        }
        show(lua, "AuthOutputBackspace", false)?;
        self.state.set(LoginState::OneTimePassword);
        Ok(())
    }

    /// Each digit from the second changes places with one up to itself (`0x140038987`). **PROVISIONAL**: the client
    /// draws from its C library's `rand`.
    fn shuffle(&self) {
        let mut digits = self.digits.borrow_mut();
        for i in 1..digits.len() {
            // xorshift32
            let mut x = self.random.get();
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            self.random.set(x);
            digits.swap(i, x as usize % (i + 1));
        }
    }

    /// `FUN_140038c80`: a key of the keypad.
    fn on_key(&self, lua: &Lua, key: usize) -> mlua::Result<()> {
        if self.state() != LoginState::OneTimePassword {
            return Ok(());
        }
        let Some(digit) = self.digits.borrow().get(key).copied() else { return Ok(()) };
        self.code.borrow_mut().push(char::from(b'0' + digit));
        let shown = text(lua, "AuthOutputText")? + "*";
        set_text(lua, "AuthOutputText", &shown)?;
        show(lua, "AuthOutputBackspace", true)
    }

    /// `FUN_140038e90`.
    fn on_code_backspace(&self, lua: &Lua) -> mlua::Result<()> {
        if self.state() != LoginState::OneTimePassword {
            return Ok(());
        }
        let left = {
            let mut code = self.code.borrow_mut();
            code.pop();
            code.len()
        };
        let mut shown = text(lua, "AuthOutputText")?;
        shown.pop();
        set_text(lua, "AuthOutputText", &shown)?;
        show(lua, "AuthOutputBackspace", left > 0)
    }

    /// `FUN_140039fe0`.
    fn on_code_submit(&self, lua: &Lua) -> mlua::Result<()> {
        if self.state() != LoginState::OneTimePassword {
            return Ok(());
        }
        let remember = checked(lua, "RememberIPAddress")?;
        self.state.set(LoginState::Busy);
        self.request(LoginRequest::Code { code: self.code.take(), remember });
        Ok(())
    }

    /// `FUN_14003a030`: back to the name and password.
    fn on_code_cancel(&self, lua: &Lua) -> mlua::Result<()> {
        if self.state() != LoginState::OneTimePassword {
            return Ok(());
        }
        if !cvar_on(lua, SAVE_ACCOUNT) {
            set_text(lua, "Account", "")?;
        }
        set_text(lua, "Password", "")?;
        show(lua, "LoginForm", true)?;
        show(lua, "AuthForm", false)?;
        show(lua, "IpVerifyForm", false)?;
        self.code.take();
        self.state.set(LoginState::Idle);
        self.request(LoginRequest::Cancel);
        Ok(())
    }

    /// The account was not used from this address before (`FUN_140039220`): the form for the code that was mailed.
    pub fn ip_verification(&self, lua: &Lua) -> mlua::Result<()> {
        set_text(lua, "VerificationCode", "")?;
        show(lua, "LoginWindow", true)?;
        show(lua, "IpVerifyForm", true)?;
        show(lua, "AuthForm", false)?;
        show(lua, "LoginForm", false)?;
        self.state.set(LoginState::Idle);
        Ok(())
    }

    /// `FUN_14003a380`.
    fn on_ip_code(&self, lua: &Lua) -> mlua::Result<()> {
        let (code, remember) = (text(lua, "VerificationCode")?, checked(lua, "SaveIP")?);
        self.state.set(LoginState::Busy);
        self.request(LoginRequest::Code { code, remember });
        Ok(())
    }

    /// The form as it is after a failure or Escape (`FUN_140039060`): empty of the password, on the box to go on from.
    fn reset(&self, lua: &Lua) -> mlua::Result<()> {
        self.state.set(LoginState::Idle);
        set_text(lua, "Password", "")?;
        focus(lua, if self.account.borrow().is_empty() { "Account" } else { "Password" })?;
        for (name, shown) in
            [("LoginWindow", true), ("LoginForm", true), ("Account", true), ("AuthForm", false), ("IpVerifyForm", false)]
        {
            show(lua, name, shown)?;
        }
        Ok(())
    }

    /// The sign-in or a connection failed (`FUN_1400384b0`): `NetworkStatus()`, then `LoginError(strError)`. Returns
    /// whether a handler took the error (`"S>b"`); the stock addon's does not, and the error screen shows it.
    pub fn failed(&self, lua: &Lua, error: &str) -> mlua::Result<bool> {
        let h = host(lua);
        h.fire(lua, "NetworkStatus", &mlua::MultiValue::new());
        let args = mlua::MultiValue::from_vec(vec![Value::String(lua.create_string(error)?)]);
        let taken = h.fire(lua, "LoginError", &args).iter().any(|out| matches!(out.front(), Some(Value::Boolean(true))));
        self.reset(lua)?;
        Ok(taken)
    }

    /// The account last signed in with.
    pub fn account(&self) -> String {
        self.account.borrow().clone()
    }

    /// Escape, which the screen takes before its windows (`FUN_140037000`): with nothing going on it closes the game,
    /// else it drops the connections and gives the form back. The status line stays as it is: the client fires no
    /// `NetworkStatus` here.
    pub fn escape(&self, lua: &Lua) -> mlua::Result<()> {
        if self.state() == LoginState::Idle {
            self.request(LoginRequest::Quit);
            return Ok(());
        }
        self.request(LoginRequest::Cancel);
        self.reset(lua)
    }
}
