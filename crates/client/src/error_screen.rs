//! The client's error screen (`FUN_1400481b0`, its vtable at `0x140b55540`): a text over the screen that failed, until a
//! key is pressed. It has a window manager of its own and lies over the other screen, which goes on below it in grey
//! (`spec/rules/login-and-realm-select.md` §3).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use openstar_lua::openstar_ui::{DisplaySize, DrawList, UiFiles, UiResources, WindowTree};
use openstar_lua::{mlua, ConsoleVariables, LuaRuntime};

/// `FUN_140033780`.
const STRATA: &[&str] = &["ErrorScreen", "DefaultStratum"];
const FORM: &str = "UI/PreGame/ErrorScreen/ErrorScreen.xml";
/// How much of the way in it comes in a second (`DAT_140c3adb8`, `FUN_140014070`).
const FADE_IN: f32 = 4.0;

pub(crate) struct ErrorScreen {
    /// The form's.
    _runtime: Option<LuaRuntime>,
    tree: Rc<RefCell<WindowTree>>,
    since: Instant,
}

impl ErrorScreen {
    /// Without game data, or if the form does not load, it has no text and still waits for its key.
    pub fn new(files: Option<Rc<dyn UiFiles>>, res: &Rc<RefCell<UiResources>>, cvars: &ConsoleVariables, text: &str) -> Self {
        let tree = Rc::new(RefCell::new(WindowTree::new(STRATA)));
        let runtime = files.and_then(|files| {
            load(files, res, cvars, &tree, text).map_err(|e| log::warn!(target: "ui", "{FORM}: {e}")).ok()
        });
        ErrorScreen { _runtime: runtime, tree, since: Instant::now() }
    }

    /// Draw it over `list`, whose quads so far are of the screens below, laid out for `display`.
    pub fn draw(&self, list: &mut DrawList, display: DisplaySize, res: &mut UiResources) {
        draw_over(&mut self.tree.borrow_mut(), list, display, res, fade(self.since.elapsed().as_secs_f32()));
    }
}

fn load(
    files: Rc<dyn UiFiles>, res: &Rc<RefCell<UiResources>>, cvars: &ConsoleVariables, tree: &Rc<RefCell<WindowTree>>,
    text: &str,
) -> mlua::Result<LuaRuntime> {
    let mut rt = LuaRuntime::with_console_variables(Rc::clone(cvars)).map_err(mlua::Error::external)?;
    rt.attach_ui(Rc::clone(tree), Rc::clone(res), files);
    let root = rt.load_form(FORM, "ErrorMessage", Some("ErrorScreen"), rt.lua().create_table()?);
    let root = root.map_err(mlua::Error::external)?.ok_or_else(|| mlua::Error::runtime("no ErrorMessage form"))?;
    let mut windows = tree.borrow_mut();
    let label = windows.find_child(root, "ErrorMessageText");
    if let Some(w) = label.and_then(|id| windows.get_mut(id)) {
        w.text = text.to_owned();
    }
    drop(windows);
    Ok(rt)
}

/// How far in the screen is, 0 to 1, `seconds` after it opened.
fn fade(seconds: f32) -> f32 {
    (seconds * FADE_IN).clamp(0.0, 1.0)
}

fn draw_over(tree: &mut WindowTree, list: &mut DrawList, display: DisplaySize, res: &mut UiResources, fade: f32) {
    list.sort();
    list.grey_so_far(fade);
    let below = list.quads.len();
    tree.set_display(display);
    tree.layout(res);
    tree.draw(res, list);
    // **PROVISIONAL**: the client fades the screen as a whole, so mid-fade its text shows a little less of what is
    // behind it than ours.
    for quad in &mut list.quads[below..] {
        quad.color[3] *= fade;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_lua::openstar_ui::Rect;

    #[test]
    fn it_is_in_after_a_quarter_of_a_second() {
        assert_eq!([0.0, 0.125, 0.25, 9.0].map(fade), [0.0, 0.5, 1.0, 1.0]);
    }

    struct Form;
    impl UiFiles for Form {
        fn read(&self, path: &str) -> Option<Vec<u8>> {
            (path == FORM).then(|| {
                br#"<Forms><Form Class="Window" Name="ErrorMessage" LAnchorPoint="0" TAnchorPoint="0" RAnchorPoint="1"
                    BAnchorPoint="1" Picture="1" BGColor="7f000000" Sprite="WhiteFill" Visible="1">
                    <Control Class="Window" Name="ErrorMessageText"/></Form></Forms>"#
                    .to_vec()
            })
        }
        fn list(&self, _: &str) -> Vec<String> {
            Vec::new()
        }
    }

    #[test]
    fn it_lies_over_the_screen_below_and_takes_its_text() {
        let res = Rc::new(RefCell::new(UiResources::empty()));
        let screen = ErrorScreen::new(Some(Rc::new(Form)), &res, &openstar_lua::new_console_variables(), "Lost");
        let text = {
            let tree = screen.tree.borrow();
            tree.all_windows().into_iter().filter_map(|id| tree.get(id).map(|w| w.text.clone())).collect::<String>()
        };
        assert_eq!(text, "Lost");
        let mut list = DrawList::default();
        let all = Rect::new(0.0, 0.0, 1280.0, 720.0);
        list.fill(all, [1.0; 4], &all);
        let display = DisplaySize::unscaled(1280.0, 720.0);
        draw_over(&mut screen.tree.borrow_mut(), &mut list, display, &mut res.borrow_mut(), 0.5);
        assert_eq!(list.greyed_so_far(), Some((1, 0.5)));
        // What is below keeps its own alpha.
        assert_eq!(list.quads[0].color, [1.0; 4]);
    }

    /// Needs game data: `OPENSTAR_DATA_PATH=<Patch> cargo test -p openstar-client -- --ignored stock_error_form`.
    #[test]
    #[ignore]
    fn stock_error_form_is_half_black_over_the_screen() {
        let path = std::env::var("OPENSTAR_DATA_PATH").expect("OPENSTAR_DATA_PATH");
        let fs = std::sync::Arc::new(openstar_vfs::FileSystem::mount(path).unwrap());
        let res = Rc::new(RefCell::new(crate::lua_host::load_ui_resources(&fs, &mut |l| println!("{l}"))));
        let files = Rc::new(crate::lua_host::VfsFiles(fs));
        let screen = ErrorScreen::new(Some(files), &res, &openstar_lua::new_console_variables(), "Lost");
        let mut list = DrawList::default();
        let display = DisplaySize::unscaled(1280.0, 720.0);
        draw_over(&mut screen.tree.borrow_mut(), &mut list, display, &mut res.borrow_mut(), 1.0);
        let back = &list.quads[0];
        assert_eq!((back.dst.width(), back.dst.height()), (1280.0, 720.0));
        assert_eq!(back.color[..3], [0.0; 3]);
        assert!((back.color[3] - 127.0 / 255.0).abs() < 1e-3, "{:?}", back.color);
        assert!(list.quads.len() > 1, "no text");
    }
}
