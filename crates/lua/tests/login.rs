//! The login form's native handlers over a stand-in `LoginWindow` with the names the client looks up
//! (`spec/rules/login-and-realm-select.md`), the license window and the credits.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowId, WindowTree};
use openstar_lua::{CVar, LoginForm, LoginRequest, LoginState, LuaRuntime, PreGameLib};

struct Files(HashMap<&'static str, &'static [u8]>);

impl UiFiles for Files {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.0.get(path).map(|b| b.to_vec())
    }

    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }
}

fn login_xml() -> &'static [u8] {
    let keys: String = ('A'..='J')
        .map(|c| {
            format!(
                "<Control Class=\"Button\" ButtonType=\"PushButton\" Name=\"AuthButton{c}\">\
                 <Event Name=\"ButtonSignal\" Function=\"OnOtpAuthInput{c}\"/></Control>"
            )
        })
        .collect();
    let xml = format!(
        r#"<Forms><Form Class="Window" Name="LoginWindow">
          <Control Class="Window" Name="LoginForm">
            <Control Class="EditBox" Name="Account"/><Control Class="EditBox" Name="Password" Password="1"/>
            <Control Class="Button" ButtonType="Check" Name="Save"/></Control>
          <Control Class="Window" Name="AuthForm" Visible="0">{keys}
            <Control Class="Window" Name="AuthOutputText" Text="* * *"/>
            <Control Class="Button" ButtonType="PushButton" Name="AuthOutputBackspace" Visible="0"/>
            <Control Class="Button" ButtonType="Check" Name="RememberIPAddress"/></Control>
          <Control Class="Window" Name="IpVerifyForm" Visible="0"><Control Class="EditBox" Name="VerificationCode"/>
            <Control Class="Button" ButtonType="Check" Name="SaveIP"/></Control>
          <Control Class="Window" Name="AuthString"/></Form></Forms>"#
    );
    Box::leak(xml.into_boxed_str()).as_bytes()
}

const EULA: &str = r#"<Forms><Form Class="Window" Name="EULAFrame"><Control Class="MLWindow" Name="EULAText"/>
  <Control Class="Button" Name="AcceptBtn"><Event Name="ButtonSignal" Function="OnEULAClose"/></Control></Form></Forms>"#;
/// `UI/eula.xml` has its registered sign as one byte.
const EULA_TEXT: &[u8] = b"<Eula>\n<P>WILDSTAR\xae</P><P>Updated</P></Eula>";
const CREDITS: &str = r#"<?xml version="1.0" ?><Credits><Group Name="Art"><Credit Person="Ana" Title="" Title2="Lead" Title4="x"/>
  <Credit Image="CarbineLogo"/></Group><Group Name="Empty"/></Credits>"#;

struct Screen {
    rt: LuaRuntime,
    tree: Rc<RefCell<WindowTree>>,
    form: Rc<LoginForm>,
}

impl Screen {
    fn new(cvars: &[(&str, CVar)], account: Option<&str>) -> Screen {
        let mut rt = LuaRuntime::new().unwrap();
        let tree = Rc::new(RefCell::new(WindowTree::new(&["Top", "Login"])));
        let files = Files(HashMap::from([
            ("UI/ClientLoginForms.xml", login_xml()),
            ("UI/PreGame/EULA/EULA.xml", EULA.as_bytes()),
            ("UI/EULA.xml", EULA_TEXT),
            ("UI/credits.xml", CREDITS.as_bytes()),
        ]));
        rt.attach_ui(Rc::clone(&tree), Rc::new(RefCell::new(UiResources::empty())), Rc::new(files));
        rt.register(PreGameLib::default()).unwrap();
        for (name, value) in cvars {
            rt.set_console_variable(name, value.clone());
        }
        rt.eval(
            "t",
            "Log = {} Obj = {} function Obj:Ev(...) Log[#Log + 1] = select('#', ...) .. tostring((...)) end \
             for _, e in ipairs({'NetworkStatus', 'LoginError', 'HideCredits', 'ShowCredits'}) do \
               Obj[e] = function(self, a) Log[#Log + 1] = e .. '(' .. tostring(a) .. ')' end \
               Apollo.RegisterEventHandler(e, e, Obj) end",
        )
        .unwrap();
        let form = LoginForm::new();
        assert!(form.load(&rt, account, "sts -- auth").unwrap());
        Screen { rt, tree, form }
    }

    fn id(&self, name: &str) -> WindowId {
        let tree = self.tree.borrow();
        tree.all_windows().into_iter().find(|id| tree.get(*id).unwrap().name == name).unwrap_or_else(|| panic!("{name}"))
    }

    fn text(&self, name: &str) -> String {
        self.tree.borrow().get(self.id(name)).unwrap().text.clone()
    }

    fn set_text(&self, name: &str, text: &str) {
        let id = self.id(name);
        self.tree.borrow_mut().get_mut(id).unwrap().text = text.into();
    }

    fn shown(&self, name: &str) -> bool {
        self.tree.borrow().get(self.id(name)).unwrap().shown
    }

    fn check(&self, name: &str, on: bool) {
        let id = self.id(name);
        self.tree.borrow_mut().set_checked(id, on);
    }

    /// Call a handler by the global the client registers it as.
    fn call(&self, handler: &str) -> Vec<LoginRequest> {
        self.rt.eval("t", &format!("{handler}()")).unwrap();
        self.form.take_requests()
    }

    fn focused(&self) -> String {
        let tree = self.tree.borrow();
        tree.focus().map(|id| tree.get(id).unwrap().name.clone()).unwrap_or_default()
    }

    fn log(&self) -> String {
        let out = self.rt.eval("t", "local s = table.concat(Log, ' ') Log = {} return s").unwrap();
        out.front().unwrap().to_string().unwrap()
    }
}

fn string(s: &str) -> CVar {
    CVar::String(s.into())
}

#[test]
fn signing_in_and_the_remembered_name() {
    let s = Screen::new(&[], None);
    assert_eq!((s.focused(), s.text("AuthString")), ("Account".into(), "sts -- auth".into()));
    assert!(s.call("OnLoginReturn").is_empty());
    s.set_text("Account", "Ana@x.com");
    assert!(s.call("OnLoginReturn").is_empty(), "no password");
    s.call("OnLoginTab");
    assert_eq!(s.focused(), "Password");
    s.call("OnLoginTab");
    assert_eq!(s.focused(), "Account");
    s.set_text("Password", "p");
    s.check("Save", true);
    let sign_in = LoginRequest::SignIn { account: "Ana@x.com".into(), password: "p".into() };
    assert_eq!(s.call("OnLoginReturn"), [sign_in]);
    assert_eq!(s.form.state(), LoginState::Busy);
    // Nothing more until it is answered.
    assert!(s.call("OnLoginReturn").is_empty() && s.call("OnLoginOptions").is_empty());
    assert_eq!(s.rt.console_variable("login.account"), Some(string("Ana@x.com")));

    // The next login screen has the name, and the box to go on from.
    let saved = [("login.saveAccount", CVar::Bool(true)), ("login.account", string("Ana@x.com"))];
    let s = Screen::new(&saved, None);
    assert_eq!((s.text("Account"), s.focused()), ("Ana@x.com".into(), "Password".into()));
    // Back from the error screen it is the one typed.
    let back = Screen::new(&[], Some("Bob"));
    assert_eq!((back.text("Account"), back.focused()), ("Bob".into(), "Password".into()));
    s.check("Save", false);
    s.call("OnLoginSaveCheck");
    assert_eq!(s.rt.console_variable("login.account"), Some(string("")));
}

#[test]
fn a_failure_gives_the_form_back() {
    let s = Screen::new(&[], None);
    s.form.sign_in("Ana".into(), "p".into());
    s.set_text("Password", "p");
    // Nobody takes the error: the error screen shows it.
    assert!(!s.form.failed(s.rt.lua(), "Nope").unwrap());
    assert_eq!(s.log(), "NetworkStatus(nil) LoginError(Nope)");
    assert_eq!((s.form.state(), s.text("Password"), s.focused()), (LoginState::Idle, String::new(), "Password".into()));
    s.rt.eval("t", "function Obj:LoginError() return true end").unwrap();
    assert!(s.form.failed(s.rt.lua(), "Nope").unwrap());
}

#[test]
fn escape_closes_the_game_or_stops_the_login() {
    let s = Screen::new(&[], None);
    s.form.escape(s.rt.lua()).unwrap();
    assert_eq!(s.form.take_requests(), [LoginRequest::Quit]);
    s.form.sign_in("Ana".into(), "p".into());
    s.form.take_requests();
    s.form.escape(s.rt.lua()).unwrap();
    assert_eq!(s.form.take_requests(), [LoginRequest::Cancel]);
    assert_eq!((s.form.state(), s.log()), (LoginState::Idle, String::new()));
}

#[test]
fn the_keypad() {
    let s = Screen::new(&[], None);
    s.form.sign_in("Ana".into(), "p".into());
    s.form.take_requests();
    s.form.one_time_password(s.rt.lua()).unwrap();
    assert!(s.shown("AuthForm") && !s.shown("LoginForm") && !s.shown("AuthOutputBackspace"));
    let digits: Vec<String> = ('A'..='J').map(|c| s.text(&format!("AuthButton{c}"))).collect();
    let mut sorted = digits.clone();
    sorted.sort();
    assert_eq!(sorted.concat(), "0123456789");
    for key in ["A", "C", "C", "J"] {
        s.call(&format!("OnOtpAuthInput{key}"));
    }
    assert_eq!((s.text("AuthOutputText"), s.shown("AuthOutputBackspace")), ("****".into(), true));
    s.call("OnOtpAuthBackspace");
    assert_eq!(s.text("AuthOutputText"), "***");
    s.check("RememberIPAddress", true);
    let code = [&digits[0], &digits[2], &digits[2]].map(String::as_str).concat();
    assert_eq!(s.call("OnOtpAuthSubmit"), [LoginRequest::Code { code, remember: true }]);
    assert_eq!(s.form.state(), LoginState::Busy);

    s.form.one_time_password(s.rt.lua()).unwrap();
    s.set_text("Account", "Ana");
    s.call("OnOtpAuthInputB");
    s.call("OnOtpAuthBackspace");
    assert!(!s.shown("AuthOutputBackspace"));
    assert_eq!(s.call("OnOtpAuthCancel"), [LoginRequest::Cancel]);
    assert!(s.shown("LoginForm") && !s.shown("AuthForm"));
    // The name goes too, as it is not remembered.
    assert_eq!((s.text("Account"), s.form.state()), (String::new(), LoginState::Idle));
}

#[test]
fn the_mailed_code() {
    let s = Screen::new(&[], None);
    s.form.sign_in("Ana".into(), "p".into());
    s.form.take_requests();
    s.form.ip_verification(s.rt.lua()).unwrap();
    assert!(s.shown("IpVerifyForm") && !s.shown("LoginForm"));
    s.set_text("VerificationCode", "abc");
    // `login.saveIp` is on by default.
    assert_eq!(s.call("OnIpVerifyOkay"), [LoginRequest::Code { code: "abc".into(), remember: true }]);
}

#[test]
fn the_license_and_the_credits() {
    let s = Screen::new(&[], None);
    s.call("OnEULA");
    assert!(s.shown("EULAFrame"));
    assert_eq!(s.text("EULAText"), "WILDSTAR\u{ae}\nUpdated");
    assert_eq!(s.log(), "HideCredits(nil)");
    s.rt.eval("t", "PreGameLib.OnEULAClose()").unwrap();
    assert!(!s.shown("EULAFrame"));
    s.call("OnEULA");
    let frames = s.tree.borrow().roots().len();
    assert_eq!((frames, s.shown("EULAFrame")), (2, true));
    s.log();
    s.call("OnCredits");
    assert_eq!(s.log(), "ShowCredits(nil)");
    s.rt.eval(
        "t",
        "local c = PreGameLib.GetCredits() assert(#c == 2 and c[1].strGroupName == 'Art' and #c[2].arCredits == 0) \
         local a = c[1].arCredits assert(a[1].strPersonName == 'Ana' and a[1].strImage == '' and #a[1].arTitles == 2) \
         assert(a[1].arTitles[2] == 'Lead' and a[2].strImage == 'CarbineLogo' and a[2].strPersonName == '')",
    )
    .unwrap();
}
