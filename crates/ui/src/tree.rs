//! The retained window tree: every window an environment's addons (and the
//! client itself) have created, their layout, state and stacking order.
//!
//! Windows live in strata (named layers the screen sets up, e.g. the Login
//! screen's `Top` and `Login`, FUN_140036bf0); each stratum holds top-level
//! windows, each window its children. Layout follows the forms' anchors: each
//! edge is `parent edge position + point × parent size + offset`, e.g.
//! `left = parent.left + LAnchorPoint × parent.width + LAnchorOffset`.
//!
//! Behaviour not confirmed in the client is marked **PROVISIONAL**.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::aml::Paragraph;
use crate::color::Color;
use crate::form::FormNode;
use crate::geom::Rect;
use crate::resources::UiResources;
use crate::scale::DisplaySize;
use crate::sprite::ButtonState;

/// A handle to a window. Stale handles (destroyed windows) resolve to `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowId {
    index: u32,
    generation: u32,
}

impl WindowId {
    pub fn to_bits(self) -> u64 {
        ((self.generation as u64) << 32) | self.index as u64
    }

    pub fn from_bits(bits: u64) -> Self {
        Self {
            index: bits as u32,
            generation: (bits >> 32) as u32,
        }
    }
}

/// Where a new window goes.
#[derive(Debug, Clone, Copy)]
pub enum Parent<'a> {
    Window(WindowId),
    /// A stratum by name (`Apollo.LoadForm(doc, "Form", "Navigation", self)`).
    Stratum(&'a str),
    /// The screen's default stratum.
    Default,
}

/// Win32-style text flags (`DT_CENTER="1"` ... in the forms).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TextFlags {
    pub center: bool,
    pub vcenter: bool,
    pub right: bool,
    pub bottom: bool,
    pub wordbreak: bool,
    pub singleline: bool,
}

impl TextFlags {
    pub fn from_attrs(a: &dyn Fn(&str) -> bool) -> Self {
        Self {
            center: a("DT_CENTER"),
            vcenter: a("DT_VCENTER"),
            right: a("DT_RIGHT"),
            bottom: a("DT_BOTTOM"),
            wordbreak: a("DT_WORDBREAK"),
            singleline: a("DT_SINGLELINE"),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ButtonData {
    /// The AutoButton skin (`Base="BK3:btnHolo_Blue_Med"`).
    pub base: String,
    /// `ButtonType="Check"`.
    pub check: bool,
    /// The state last set. Read it with [`WindowTree::is_checked`].
    pub checked: bool,
    pub radio_group: String,
    pub global_radio_group: String,
    pub radio_disallow_none: bool,
    pub draw_as_checkbox: bool,
    pub checkbox_right: bool,
    /// Normal, Pressed, Flyby, PressedFlyby, Disabled.
    pub text_colors: [Option<Color>; 5],
    /// `ButtonTextXMargin` (5 when absent) and `ButtonTextYMargin`: the label's inset on each side.
    pub text_margin: (f32, f32),
    pub process_right_click: bool,
    /// `AttachWindow`'s window (button + 0x618, FUN_140131e90), shown and
    /// hidden with the check state by [`WindowTree::set_checked`], and read
    /// back as the check state by [`WindowTree::is_checked`].
    pub attached: Option<WindowId>,
}

/// An edit box's prompt with no `PromptColor`.
const PROMPT_COLOR: Color = Color::rgba(128.0 / 255.0, 128.0 / 255.0, 128.0 / 255.0, 1.0);

#[derive(Debug, Clone, Default)]
pub struct EditData {
    /// Caret position in chars.
    pub cursor: usize,
    /// An edit moved the caret: scroll to it when the text is next measured ([`crate::scroll`]).
    pub(crate) reveal_caret: bool,
    /// Selection anchor (chars); equal to `cursor` when nothing is selected.
    pub anchor: usize,
    pub password: bool,
    pub max_len: Option<usize>,
    pub prompt: String,
    /// `PromptColor`, `ff808080` when absent (`spec/rules/ui-controls.md` §3).
    pub prompt_color: Color,
    pub prompt_font: String,
    pub read_only: bool,
    pub multi_line: bool,
    /// `DefaultTarget`: Enter or `/` with no window focused focuses this box ([`WindowTree::default_target_key`]).
    pub default_target: bool,
    /// `ClearOnEscape`: Escape empties the box as it leaves it. **PROVISIONAL**: a form without it keeps its text.
    pub clear_on_escape: bool,
    /// `KeepStringList`: Enter adds the line to the box's string list, which Up and Down recall.
    pub keep_history: bool,
    /// The string list, oldest first (`AddHistoryString`, `GetHistoryStrings`).
    pub history: Vec<String>,
    /// The line of `history` Up and Down have brought up, and what the box held before the first of them.
    pub(crate) recalled: Option<(usize, String)>,
    /// The links in the text, in the order they were put in ([`crate::edit_links`]).
    pub links: Vec<crate::edit_links::EditLink>,
    /// The `CashInput` whose count the box holds ([`crate::cash_input`]).
    pub(crate) cash_owner: Option<WindowId>,
}

/// An MLWindow writing its text out (`FUN_140116940`): from `start`, on the tree's clock, `rate` pixels a second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Doogie {
    pub start: f64,
    pub rate: f32,
}

#[derive(Debug, Clone)]
pub struct Pixie {
    pub id: u32,
    pub points: [f32; 4],
    pub offsets: [f32; 4],
    pub sprite: String,
    pub bg_color: Color,
    /// How far the sprite is turned about the rect's centre, clockwise, in radians (pixie `+0x90`): the form's `Rotation`
    /// is in degrees (`0x1400f837c`), Lua's `fRotation` in radians.
    pub rotation: f32,
    /// Lua's `bLine` and `fWidth` (pixie `+0x01`, `+0x94`): a line of that width from the rect's left top to its right
    /// bottom in place of a sprite, `None` for none.
    pub line: Option<f32>,
    pub text: String,
    pub font: String,
    pub text_color: Color,
    pub flags: TextFlags,
}

/// One of a `CashWindow`'s two amounts (`wnd + 0x438 + i * 0xe8`, `FUN_1405071c0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CashSlot {
    /// `+0x00`: the amount it counts up to.
    pub amount: u64,
    /// `+0x08`: the most it shows; `SetAmountLimit(nil)` makes it `u64::MAX`.
    pub limit: u64,
    /// The currency (`+0x20`, set by `FUN_140505bb0`): the `Game.Money` type, alt type, exchange item and
    /// account currency.
    pub money_type: i32,
    pub alt_type: i32,
    pub exchange_item: u32,
    pub account_currency: i32,
}

impl Default for CashSlot {
    /// **PROVISIONAL**: credits with no limit; the window's constructor is not read.
    fn default() -> Self {
        CashSlot { amount: 0, limit: u64::MAX, money_type: 1, alt_type: 0, exchange_item: 0, account_currency: 0 }
    }
}

/// One denomination a `CashWindow` shows: its count and the coin's sprite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashCoin {
    pub count: u64,
    pub sprite: String,
}

/// A `CashWindow`'s or `CashInput`'s amounts and display flags.
#[derive(Debug, Clone, Default)]
pub struct CashData {
    pub slots: [CashSlot; 2],
    /// `wnd + 0x298` bit 1: denominations with none are left out. **PROVISIONAL**: taken from the form's
    /// `SkipZeroes` (or `SkipZeros`) attribute.
    pub skip_zeroes: bool,
    /// Each amount's coins as they are drawn, left to right (largest first), filled by the host that knows the
    /// currencies (`openstar-lua`). Empty until the amount or its currency is set, and so is what is drawn.
    pub coins: [Vec<CashCoin>; 2],
    /// The denominations a `CashInput`'s first amount is typed in, largest first ([`crate::cash_input`]).
    pub parts: Vec<crate::cash_input::CashPart>,
}

pub use crate::grid::{GridCell, GridColumn, GridData, GridRow};
pub use crate::scroll::ScrollBar;
pub use crate::slider::SliderData;

/// What an ActionBarButton shows of its shortcut's cooldown (`FUN_1406c5a40`; `spec/rules/action-bar-button.md` §4a).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShortcutCooldown {
    /// The part of it that is gone (display `+0x84`). It is drawn only between 0 and 1.
    pub gone: f32,
    /// It is the global cooldown (display `+0x80`), drawn without a time.
    pub global: bool,
    /// The time left (display `+0x88`), as it is written over the icon.
    pub text: String,
}

/// What an ActionBarButton shows of its shortcut's state (`FUN_1406c7e60`, `FUN_1406c7400`;
/// `spec/rules/action-bar-button.md` §6 to §8).
#[derive(Debug, Clone, PartialEq)]
pub struct ShortcutState {
    /// It cannot be used now: its key is written in red.
    pub refused: bool,
    /// The icon and what lies over it are multiplied by 0.4 (display `+0xd0` with its switch `+0xf4`).
    pub darkened: bool,
    /// How much of their colour they keep (display `+0xe0`).
    pub saturation: f32,
    /// Its spell is being cast (display `+0x90`, `+0x94`).
    pub casting: bool,
    /// Its key is held down.
    pub pressed: bool,
    /// The prompt over the icon (display `+0xe8`): a sprite, its tint and its speed.
    pub prompt: Option<(String, Color, f32)>,
    /// The charges left, as they are written (display `+0x60`); empty for a shortcut without any.
    pub count: String,
    /// The part of the next charge's recharge that is left (display `+0x8c`).
    pub recharge: f32,
    /// When the global cooldown was over, on the tree's clock (`+0x7d0`).
    pub ready_at: Option<f64>,
    /// When the spell's own cooldowns were (`+0x860`).
    pub off_cooldown_at: Option<f64>,
    /// When a cast of it was cut short (`+0x800`).
    pub interrupted_at: Option<f64>,
    /// When using it was refused, for which it shakes (`+0xa4`).
    pub refused_at: Option<f64>,
}

impl Default for ShortcutState {
    fn default() -> ShortcutState {
        ShortcutState {
            refused: false,
            darkened: false,
            saturation: 1.0,
            casting: false,
            pressed: false,
            prompt: None,
            count: String::new(),
            recharge: 0.0,
            ready_at: None,
            off_cooldown_at: None,
            interrupted_at: None,
            refused_at: None,
        }
    }
}

/// A window's text that is the key of an action.
///
/// **DELIBERATE DEVIATION**: for going from a controller to the keyboard and back, which the client does not know.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyText {
    pub action: String,
    /// What follows the key.
    pub after: &'static str,
    /// The whole text. A window with another one has been given that since.
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Window {
    /// Lua class (`Window`, `Button`, `EditBox`, `MLWindow`, `GridWindow`, ...).
    pub class: String,
    pub name: String,
    pub(crate) parent: Option<WindowId>,
    pub(crate) children: Vec<WindowId>,
    pub(crate) stratum: usize,

    /// Left, top, right, bottom.
    pub anchor_points: [f32; 4],
    pub anchor_offsets: [f32; 4],
    /// The named anchor each edge follows instead of its point (a form's
    /// `TAnchorPoint="OptionsListBtm"`, [`parse_anchor_point`]), looked up in
    /// the parent's [`Self::anchor_registry`].
    pub anchor_names: [Option<String>; 4],
    /// The named anchors this window's children define: name to the child
    /// and edge (0 left .. 3 bottom) that controls it (the window's
    /// `+0x1e8` registry, filled by `*EdgeControlsAnchor`, FUN_1400f6b10).
    pub anchor_registry: HashMap<String, (WindowId, usize)>,
    pub original_points: [f32; 4],
    pub original_offsets: [f32; 4],
    pub relative_to_client: bool,
    /// Where a window that follows a place in the world hangs on the screen, and how deep that place is: (x, y, depth)
    /// (`window + 0x40`..`+0x48`, `FUN_1400cc680`; [`WindowTree::set_world_anchor`]). Its edges start from this
    /// point instead of its parent's corner.
    pub world_anchor: Option<[f32; 3]>,

    /// Screen rect, computed by [`WindowTree::layout`].
    pub rect: Rect,
    /// Screen client rect (inside template margins).
    pub client: Rect,

    pub shown: bool,
    pub enabled: bool,
    pub text: String,
    pub font: String,
    pub text_color: Color,
    /// `WindowTextXMargin` and `WindowTextYMargin`: a plain window's text's inset on each side.
    pub text_margin: (f32, f32),
    pub bg_color: Color,
    pub sprite: String,
    pub draw_sprite: bool,
    /// When the sprite was set (seconds of tree time), for animation.
    pub sprite_start: f64,
    pub template: String,
    pub border: bool,
    /// `UseTemplateBG` (flag bit 23): the template fills the window, not only its border.
    pub template_bg: bool,
    pub flags: TextFlags,
    pub ignore_mouse: bool,
    /// The form loader turns `IgnoreMouse` on by itself for a plain window that does not say it takes the clicks
    /// ([`passes_mouse`]).
    pub passes_mouse: bool,
    /// `TestAlpha` ([`crate::alpha`]).
    pub test_alpha: bool,
    /// `Moveable`, `Sizable` and `RequireMetaKeyToMove` ([`crate::window_move`]).
    pub moveable: bool,
    pub sizable: bool,
    pub require_meta_key_to_move: bool,
    /// The sizing handles that are on, one bit each (`+0x1f`, [`crate::window_move`]).
    pub sizing_handles: u8,
    /// The template's own rects for some sizing handles, as anchor points and offsets in the window (`+0x138`).
    pub sizing_rects: [Option<([f32; 4], [f32; 4])>; 8],
    pub no_clip: bool,
    /// `NewWindowDepth` (flag bit 27): drawn over everything drawn before, and over its later siblings.
    pub new_window_depth: bool,
    /// `NewControlDepth` (`+0x2a0`): how much it and its later siblings are raised over the ones before
    /// ([`crate::render`]).
    pub control_depth: i32,
    pub escapable: bool,
    /// `InterruptControl` (`+0x290` bit 34): invoked, it has the mouse for itself ([`WindowTree::interrupts`]).
    pub interrupt_control: bool,
    /// The sounds it makes (`+0x168`).
    pub sounds: Option<std::sync::Arc<crate::template::SoundTemplate>>,
    pub opacity: f32,
    pub bg_opacity: f32,
    pub nc_opacity: f32,
    /// The animated opacities behind the three above, once one has been set or faded ([`crate::fade`]); the
    /// fields above are their values at the tree's time.
    pub fade: Option<Box<crate::fade::WindowFade>>,
    /// `AutoFade`, `AutoFadeNC`, `AutoFadeBG` and `UseParentOpacity` ([`crate::fade`]'s bits), kept in step with
    /// the window's flags by [`Window::refresh_auto_fade`].
    pub auto_fade: u8,
    pub rotation: f32,
    pub scale: f32,
    /// The window's tooltip ([`crate::tooltip`]).
    pub tooltip: crate::tooltip::Tooltip,
    pub tooltip_type: crate::tooltip::TooltipType,
    /// This is a window's tooltip form (flag 0x10): drawn only as the tooltip, and it takes no mouse.
    pub tooltip_form: bool,

    pub button: Option<ButtonData>,
    /// A `ColorPicker`'s state ([`crate::color_picker`]).
    pub color_picker: Option<Box<crate::color_picker::ColorPickerData>>,
    /// An `IconButton`'s icon and counts ([`crate::icon_button`]).
    pub icon_button: Option<crate::icon_button::IconButtonData>,
    /// A button's `ContentType` (`+0x5b8`) and `ContentId` (`+0x5d8`): from its form, `SetContentType` and
    /// `SetContentId`. An ActionBarButton finds its shortcut from them ([`crate::render`]).
    pub content_type: String,
    pub content_id: i32,
    /// An ActionBarButton's shortcut icon (`+0x708`): the sprite its update (`FUN_1406c7e60`) loads each frame from
    /// its shortcut's icon name, which its paint (`FUN_1406c7400`) draws. Empty without a shortcut. An
    /// AbilityItemWindow's ability icon (`+0x410`) is kept here too.
    pub shortcut_icon: String,
    /// The key an ActionBarButton's shortcut is bound to, as its paint writes it under the icon (`+0x5e8`,
    /// `FUN_1406c5f80`). Empty without a shortcut or an input action.
    pub shortcut_hotkey: String,
    /// The sprites of the mouse button that is its key, as it is and red, drawn after the text, which is then the key's
    /// modifiers (`+0x9a8` to `+0xb58`).
    pub shortcut_mouse_key: Option<[&'static str; 2]>,
    /// The sprites of a controller's buttons for it, while one is the active device (`docs/CONTROLLER.md`).
    pub shortcut_pad: Option<std::sync::Arc<[String]>>,
    /// The action whose key the window's text is, as `SetText` was given it (`docs/CONTROLLER.md`).
    pub key_text: Option<KeyText>,
    /// The state of an ActionBarButton's shortcut.
    pub shortcut_state: ShortcutState,
    /// The cooldown of an ActionBarButton's shortcut, drawn over its icon (`FUN_1406c5a40`).
    pub shortcut_cooldown: ShortcutCooldown,
    /// An AbilityItemWindow's ability (`+0x40c`), by base spell id; 0 for none. Its icon is `shortcut_icon`.
    pub ability_id: u32,
    pub edit: Option<EditData>,
    /// A `TabWindow`'s tab group and tab text margins ([`crate::tab`]).
    pub tabs: Option<crate::tab::TabData>,
    /// MLWindow content.
    pub ml: Option<Vec<Paragraph>>,
    /// The content is a document from `SetAML` or `SetDoc`: what names no colour is white, not `TextColor`
    /// (`spec/rules/ui-controls.md` §5).
    pub ml_document: bool,
    pub ml_source: String,
    /// `BeginDoogie`: the text is written out along its lines ([`Doogie`]).
    pub doogie: Option<Doogie>,
    /// A `ProgressBar`'s state ([`crate::progress`]).
    pub progress: Option<Box<crate::progress::ProgressData>>,
    /// The buff an icon of a `BuffContainerWindow` shows ([`crate::buff`]).
    pub buff: Option<Box<crate::buff::BuffIcon>>,
    /// CashWindow and CashInput state.
    pub cash: Option<CashData>,
    pub grid: Option<GridData>,
    pub slider: Option<SliderData>,
    pub spinner: Option<crate::spinner::SpinnerData>,
    /// A `BagWindow`'s cells ([`crate::bag`]).
    pub bag: Option<crate::bag::BagData>,
    /// An `ItemSlotWindow`'s equipped slot ([`crate::item_slot`]).
    pub item_slot: Option<crate::item_slot::ItemSlotData>,
    /// What a `ZoneMapWindow` shows ([`crate::zone_map`]).
    pub zone_map: Option<crate::zone_map::ZoneMapData>,
    /// What a `MiniMapWindow` shows ([`crate::mini_map`]).
    pub mini_map: Option<Box<crate::mini_map::MiniMapData>>,
    /// A `MatrixWindow`'s graph ([`crate::matrix`]).
    pub matrix: Option<Box<crate::matrix::MatrixData>>,
    /// A `CostumeWindow`'s model ([`crate::costume`]).
    pub costume: Option<crate::costume::CostumeData>,
    /// What a `Movie` window (`Apollo.BinkWindow`) plays ([`crate::movie`]).
    pub movie: Option<crate::movie::MovieData>,
    pub pixies: Vec<Pixie>,
    pub(crate) next_pixie: u32,

    /// Window events mapped to handler functions (`<Event>` and
    /// `AddEventHandler`).
    pub events: Vec<(String, String)>,
    /// The `LoadForm` handler table this window reports to (an opaque key the
    /// script host maps to its table).
    pub handler: Option<u32>,

    pub vscroll_enabled: bool,
    pub hscroll_enabled: bool,
    /// The scroll positions, whole pixels ([`WindowTree::scroll_to`]).
    pub vscroll: f32,
    pub hscroll: f32,
    /// The scroll bars and their ranges, from the last layout ([`crate::scroll`]).
    pub vbar: ScrollBar,
    pub hbar: ScrollBar,
    /// A scrolled text's size and line height ([`WindowTree::measure_scrolled_text`]).
    pub(crate) text_size: (f32, f32),
    pub(crate) text_line: f32,

    pub sizing_min: (f32, f32),
    pub sizing_max: (f32, f32),
    pub styles: HashSet<String>,
    /// The styles a script turned off, which the form's own attribute no longer turns on ([`Window::set_style`]).
    pub styles_off: HashSet<String>,
    /// Every attribute of the form node it came from.
    pub attrs: Arc<crate::form::Attrs>,
    /// A running `TransitionMove`.
    pub transition: Option<Transition>,
}

/// An anchor animation started by `Window:TransitionMove`: the anchors move
/// from one location to another over `duration` seconds of tree time.
/// **PROVISIONAL**: linear interpolation of points and offsets (the
/// `Window.MoveMethod` easing curves are not applied yet).
#[derive(Debug, Clone, PartialEq)]
pub struct Transition {
    pub from: ([f32; 4], [f32; 4]),
    pub to: ([f32; 4], [f32; 4]),
    pub start: f64,
    pub duration: f64,
}

impl Window {
    /// A window with default state (what an empty `<Form/>` gives).
    pub fn new(class: &str, name: &str) -> Self {
        Self {
            class: class.to_owned(),
            name: name.to_owned(),
            parent: None,
            children: Vec::new(),
            stratum: 0,
            anchor_points: [0.0; 4],
            anchor_offsets: [0.0; 4],
            anchor_names: [None, None, None, None],
            anchor_registry: HashMap::new(),
            original_points: [0.0; 4],
            original_offsets: [0.0; 4],
            relative_to_client: true,
            world_anchor: None,
            rect: Rect::default(),
            client: Rect::default(),
            shown: true,
            enabled: true,
            text: String::new(),
            font: "Default".into(),
            text_color: Color::WHITE,
            text_margin: (0.0, 0.0),
            bg_color: Color::WHITE,
            sprite: String::new(),
            draw_sprite: false,
            sprite_start: 0.0,
            template: String::new(),
            border: false,
            template_bg: false,
            flags: TextFlags::default(),
            ignore_mouse: false,
            passes_mouse: false,
            test_alpha: false,
            moveable: false,
            sizable: false,
            require_meta_key_to_move: false,
            sizing_handles: 0xff,
            sizing_rects: [None; 8],
            no_clip: false,
            new_window_depth: false,
            control_depth: 0,
            escapable: false,
            interrupt_control: false,
            opacity: 1.0,
            bg_opacity: 1.0,
            nc_opacity: 1.0,
            fade: None,
            auto_fade: 0,
            rotation: 0.0,
            scale: 1.0,
            tooltip: Default::default(),
            tooltip_type: Default::default(),
            tooltip_form: false,
            button: None,
            color_picker: None,
            icon_button: None,
            content_type: String::new(),
            content_id: 0,
            shortcut_icon: String::new(),
            shortcut_hotkey: String::new(),
            shortcut_mouse_key: None,
            shortcut_pad: None,
            key_text: None,
            shortcut_state: ShortcutState::default(),
            shortcut_cooldown: ShortcutCooldown::default(),
            ability_id: 0,
            edit: None,
            tabs: None,
            ml: None,
            ml_document: false,
            ml_source: String::new(),
            doogie: None,
            progress: None,
            buff: None,
            cash: None,
            grid: None,
            bag: None,
            item_slot: None,
            zone_map: None,
            mini_map: None,
            matrix: None,
            costume: None,
            movie: None,
            slider: None,
            spinner: None,
            sounds: None,
            pixies: Vec::new(),
            next_pixie: 1,
            events: Vec::new(),
            handler: None,
            vscroll_enabled: false,
            hscroll_enabled: false,
            vscroll: 0.0,
            hscroll: 0.0,
            vbar: ScrollBar::default(),
            hbar: ScrollBar::default(),
            text_size: (0.0, 0.0),
            text_line: 0.0,
            sizing_min: (0.0, 0.0),
            sizing_max: (crate::window_move::SIZING_MAX, crate::window_move::SIZING_MAX),
            styles: HashSet::new(),
            styles_off: HashSet::new(),
            attrs: Arc::default(),
            transition: None,
        }
    }

    /// Whether the mouse goes to what is under the window (flag bit 14).
    ///
    /// **PROVISIONAL**: the client hands a press to such a window too and goes on to what is under it unless a handler
    /// took it (`FUN_1400d2120`); here a [`Window::passes_mouse`] one with handlers has the mouse for itself, until its
    /// `MouseButtonDown` was not taken ([`WindowTree::press_through`]), but for those of [`crate::input::HOVER_EVENTS`], which it gets without.
    pub fn lets_mouse_through(&self) -> bool {
        let only_hover = || self.events.iter().all(|(e, _)| crate::input::HOVER_EVENTS.contains(&e.as_str()));
        self.ignore_mouse || self.passes_mouse && only_hover()
    }

    /// Whether the window has the flag `name` (one of [`crate::template::WINDOW_FLAGS`]).
    pub fn has_flag(&self, name: &str) -> bool {
        match name {
            "IgnoreMouse" => self.ignore_mouse || self.passes_mouse,
            "Moveable" => self.moveable,
            "Sizable" => self.sizable,
            "RequireMetaKeyToMove" => self.require_meta_key_to_move,
            "Escapable" => self.escapable,
            "InterruptControl" => self.interrupt_control,
            "NoClip" => self.no_clip,
            "NewWindowDepth" => self.new_window_depth,
            "Picture" => self.draw_sprite,
            "Border" => self.border,
            "UseTemplateBG" => self.template_bg,
            "VScroll" => self.vscroll_enabled,
            "HScroll" => self.hscroll_enabled,
            _ => {
                self.styles.contains(name)
                    || !self.styles_off.contains(name) && self.attrs.get(name).is_some_and(|v| v.trim() == "1")
            }
        }
    }

    /// Keeps a style a script set (`SetStyle`), on or off, over what the form said: a style the form has on is off
    /// once a script turns it off (the stock ChatLog takes `AutoFadeBG` and `AutoFadeNC` off its windows so).
    pub fn set_style(&mut self, name: &str, on: bool) {
        if on {
            self.styles.insert(name.to_owned());
            self.styles_off.remove(name);
        } else {
            self.styles.remove(name);
            self.styles_off.insert(name.to_owned());
            self.end_auto_fade(name);
        }
    }

    /// An auto-fade style taken off leaves its channel shown in full.
    ///
    /// **PROVISIONAL**: the client's `SetStyle` (`FUN_1400da570`) only clears the bit, and its update
    /// (`FUN_1400c88f0`) then leaves the channel where it was. What shows it again was not read. The stock ChatLog
    /// sets the opacities to 1 only as it turns the fade on, and with it off its windows are plain to see in the client,
    /// so a window that had faded out when the style went is not left invisible here.
    fn end_auto_fade(&mut self, name: &str) {
        use crate::fade::FadeChannel;
        let Some(f) = self.fade.as_deref_mut() else { return };
        match name {
            "AutoFade" => (f.window, self.opacity) = (FadeChannel::new(1.0), 1.0),
            "AutoFadeNC" => (f.frame, self.nc_opacity) = (FadeChannel::new(1.0), 1.0),
            "AutoFadeBG" => (f.background, self.bg_opacity) = (FadeChannel::new(1.0), 1.0),
            _ => {}
        }
    }

    pub fn parent(&self) -> Option<WindowId> {
        self.parent
    }

    /// Read the auto-fade flags again after a style change ([`crate::fade`]).
    pub fn refresh_auto_fade(&mut self) {
        use crate::fade::*;
        let mut bits = 0;
        for (name, bit) in [
            ("AutoFade", AUTO_FADE),
            ("AutoFadeNC", AUTO_FADE_NC),
            ("AutoFadeBG", AUTO_FADE_BG),
            ("UseParentOpacity", USE_PARENT_OPACITY),
        ] {
            if self.has_flag(name) {
                bits |= bit;
            }
        }
        self.auto_fade = bits;
    }

    /// The fade object, built from the current values the first time (`FUN_1400c5690`).
    fn fade_mut(&mut self) -> &mut crate::fade::WindowFade {
        use crate::fade::{FadeChannel, WindowFade};
        let (o, bg, nc) = (self.opacity, self.bg_opacity, self.nc_opacity);
        self.fade.get_or_insert_with(|| {
            Box::new(WindowFade {
                background: FadeChannel::new(bg),
                frame: FadeChannel::new(nc),
                window: FadeChannel::new(o),
            })
        })
    }

    /// Bring the three opacity fields to the fade object's values at `now`.
    fn sync_fade(&mut self, now: f64) {
        if let Some(f) = &self.fade {
            self.opacity = f.window.value(now);
            self.bg_opacity = f.background.value(now);
            self.nc_opacity = f.frame.value(now);
        }
    }

    pub fn children(&self) -> &[WindowId] {
        &self.children
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name).map(String::as_str)
    }

    /// The handler function bound to `event`, if any.
    pub fn event_function(&self, event: &str) -> Option<&str> {
        self.events
            .iter()
            .rev()
            .find(|(e, _)| e == event)
            .map(|(_, f)| f.as_str())
    }

    /// Add a pixie; returns its id (`Window:AddPixie`).
    pub fn add_pixie(&mut self, mut p: Pixie) -> u32 {
        p.id = self.next_pixie;
        self.next_pixie += 1;
        let id = p.id;
        self.pixies.push(p);
        id
    }

    /// Width and height from the anchors when both edges share a point.
    pub fn anchored_size(&self) -> (f32, f32) {
        (
            self.anchor_offsets[2] - self.anchor_offsets[0],
            self.anchor_offsets[3] - self.anchor_offsets[1],
        )
    }
}

#[derive(Debug, Clone)]
pub struct Stratum {
    pub name: String,
    pub(crate) roots: Vec<WindowId>,
}

/// A window event for the script host to dispatch: the event bubbles from
/// `target` to the first ancestor (or itself) with a handler for it.
#[derive(Debug, Clone, PartialEq)]
pub struct UiEvent {
    pub name: String,
    pub target: WindowId,
    pub args: Vec<EventArg>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EventArg {
    Int(i64),
    Num(f64),
    Bool(bool),
    Str(String),
    Color(Color),
}

struct Slot {
    generation: u32,
    /// Apart, so that the slots do not move the windows about as they grow.
    window: Option<Box<Window>>,
    /// Queued in [`WindowTree::dirty`] for the next layout.
    layout_dirty: bool,
    /// The layout pass that last placed this window (see [`WindowTree::layout`]).
    layout_pass: u32,
}

pub struct WindowTree {
    pub(crate) alpha_test: Option<crate::alpha::AlphaTest>,
    /// Tells this tree's costume windows from the other trees' ([`crate::costume::PreviewId`]).
    id: u32,
    slots: Vec<Slot>,
    free: Vec<u32>,
    /// Topmost first.
    strata: Vec<Stratum>,
    default_stratum: usize,
    pub(crate) screen: Rect,
    /// What `screen` is of the picture ([`set_display`](Self::set_display)).
    display: DisplaySize,
    pub(crate) events: Vec<UiEvent>,
    /// The sounds the windows made since the host last asked, by their names in the `Sound` library.
    sounds: Vec<String>,
    /// The windows that want the mouse (`mgr + 0xd00`).
    interrupting: std::collections::HashSet<WindowId>,
    /// What the D-pad knows of the windows that are up ([`crate::step`]).
    pub(crate) panes: crate::step::Panes,
    pub(crate) hover: Option<WindowId>,
    /// The windows the mouse is inside of that let it through and were told so ([`WindowTree::update_hover`]).
    pub(crate) hover_through: Vec<WindowId>,
    pub(crate) pressed: Option<(WindowId, u8)>,
    pub(crate) focus: Option<WindowId>,
    pub(crate) mouse: (f32, f32),
    pub(crate) last_click: Option<(WindowId, f64)>,
    pub(crate) time: f64,
    /// The drag in progress (`mgr + 0xd28`, [`crate::drag`]).
    pub(crate) drag: Option<crate::drag::DragDrop>,
    /// What the mouse did to the drag, for the script host ([`crate::drag::DragAction`]).
    pub(crate) drag_actions: Vec<crate::drag::DragAction>,
    /// `QueryBeginDragDrop` was queued for the current left press.
    pub(crate) drag_query_sent: bool,
    /// The button held on a bag's cell or an item slot, and what the mouse did to their items ([`crate::bag`]).
    pub(crate) bag_pressed: Option<crate::bag::BagPress>,
    pub(crate) bag_actions: Vec<crate::bag::BagAction>,
    /// The AbilityItemWindow the left button is held on, and what the mouse did to such windows (`crate::drag`).
    pub(crate) ability_pressed: Option<crate::drag::AbilityPress>,
    pub(crate) ability_actions: Vec<crate::drag::AbilityAction>,
    /// The press in progress: the windows it went through ([`WindowTree::press_through`]), its button, and whether it was a
    /// double click.
    pub(crate) press_passed: (Vec<WindowId>, u8, bool),
    /// The ActionBarButtons held down, each with its mouse button, and what the mouse did to them since the script
    /// host last asked ([`crate::input::ShortcutSignal`]).
    pub(crate) shortcut_pressed: Vec<crate::input::ShortcutPress>,
    pub(crate) shortcut_signals: Vec<(WindowId, crate::input::ShortcutSignal)>,
    /// The wheel's turns over zone maps since the host last asked: the window, the notches and the mouse in the
    /// window ([`WindowTree::take_zone_map_wheels`]).
    pub(crate) zone_map_wheels: Vec<(WindowId, f32, (i32, i32))>,
    /// The left button going down on zone maps, the same way ([`WindowTree::take_zone_map_presses`]).
    pub(crate) zone_map_presses: Vec<(WindowId, (i32, i32))>,
    /// Clicks on grids' headers: the column, which the host sorts by ([`WindowTree::take_grid_sorts`]).
    pub(crate) grid_sorts: Vec<(WindowId, usize)>,
    /// The right button going down on minimaps, the same way ([`WindowTree::take_mini_map_presses`]).
    pub(crate) mini_map_presses: Vec<(WindowId, (i32, i32))>,
    /// The tooltip showing ([`crate::tooltip`]).
    pub(crate) tip: crate::tooltip::TooltipState,
    /// The tab window whose tab the left button holds (its `+0x47c`, [`crate::tab`]).
    pub(crate) tab_held: Option<WindowId>,
    /// The window the mouse is moving (the manager's capture `+0xb48`, [`crate::window_move`]).
    pub(crate) moving: Option<crate::window_move::WindowMove>,
    /// The scroll bar the left button holds, and the one under the mouse (its window, and whether it is the vertical
    /// one; [`crate::scroll`]).
    pub(crate) scroll_hold: Option<crate::scroll::ScrollHold>,
    pub(crate) scroll_hover: Option<(WindowId, bool)>,
    /// The modifier keys held (`mgr+0xb3c`): Shift 1, Ctrl 2, Alt 4.
    pub(crate) meta_keys: u32,
    /// Lay every window out on the next layout (screen size, explicit marks).
    dirty_all: bool,
    /// Windows changed since the last layout: each one's subtree is laid out
    /// again, and its ancestors' content extents updated.
    dirty: Vec<WindowId>,
    /// Windows placed on their own since [`Self::layout_followers`].
    moved: Vec<WindowId>,
    layout_pass: u32,
    /// The named anchors top-level windows define (the system's `+0xa58`
    /// registry): name to the window and edge that controls it.
    root_anchors: HashMap<String, (WindowId, usize)>,
}

impl Default for WindowTree {
    fn default() -> Self {
        Self::new(&["DefaultStratum"])
    }
}

impl WindowTree {
    /// A tree with the given strata, topmost first (the order the client's
    /// screen setup adds them, e.g. `["Top", "Login"]`). **PROVISIONAL**: the
    /// first stratum added is taken to be the top one; windows loaded with no
    /// parent go to `DefaultStratum` if present, else the last stratum.
    pub fn new(strata: &[&str]) -> Self {
        let mut strata: Vec<Stratum> = strata
            .iter()
            .map(|n| Stratum {
                name: (*n).to_owned(),
                roots: Vec::new(),
            })
            .collect();
        if strata.is_empty() {
            strata.push(Stratum {
                name: "DefaultStratum".into(),
                roots: Vec::new(),
            });
        }
        let default_stratum = strata
            .iter()
            .position(|s| s.name.eq_ignore_ascii_case("DefaultStratum"))
            .unwrap_or(strata.len() - 1);
        static TREES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        Self {
            alpha_test: None,
            id: TREES.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            slots: Vec::new(),
            free: Vec::new(),
            strata,
            default_stratum,
            screen: Rect::new(0.0, 0.0, 1280.0, 720.0),
            display: DisplaySize::unscaled(1280.0, 720.0),
            events: Vec::new(),
            sounds: Vec::new(),
            interrupting: Default::default(),
            panes: Default::default(),
            hover: None,
            hover_through: Vec::new(),
            pressed: None,
            focus: None,
            mouse: (0.0, 0.0),
            last_click: None,
            time: 0.0,
            drag: None,
            drag_actions: Vec::new(),
            drag_query_sent: false,
            bag_pressed: None,
            bag_actions: Vec::new(),
            ability_pressed: None,
            ability_actions: Vec::new(),
            press_passed: (Vec::new(), 0, false),
            shortcut_pressed: Vec::new(),
            shortcut_signals: Vec::new(),
            zone_map_wheels: Vec::new(),
            zone_map_presses: Vec::new(),
            grid_sorts: Vec::new(),
            mini_map_presses: Vec::new(),
            tip: Default::default(),
            tab_held: None,
            moving: None,
            scroll_hold: None,
            scroll_hover: None,
            meta_keys: 0,
            dirty_all: true,
            moved: Vec::new(),
            dirty: Vec::new(),
            layout_pass: 0,
            root_anchors: HashMap::new(),
        }
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub(crate) fn strata_slice(&self) -> &[Stratum] {
        &self.strata
    }

    pub fn strata(&self) -> impl Iterator<Item = &str> {
        self.strata.iter().map(|s| s.name.as_str())
    }

    /// Lay the UI out in the picture's own pixels, `width` by `height` of them.
    pub fn set_screen_size(&mut self, width: f32, height: f32) {
        self.set_display(DisplaySize::unscaled(width, height));
    }

    /// Lay the UI out at `display`'s size.
    pub fn set_display(&mut self, display: DisplaySize) {
        self.display = display;
        let r = Rect::new(0.0, 0.0, display.width, display.height);
        if r != self.screen {
            self.screen = r;
            self.dirty_all = true;
        }
    }

    /// The whole UI, in its own units.
    pub fn screen(&self) -> Rect {
        self.screen
    }

    /// The UI's size, the picture's and the scale between them.
    pub fn display(&self) -> DisplaySize {
        self.display
    }

    /// Advance the tree clock (sprite animation, caret blink, double clicks).
    pub fn advance(&mut self, dt: f64) {
        self.time += dt;
        self.tip.advance(dt);
        self.shortcut_holds();
        let now = self.time;
        let mut moved = Vec::new();
        // The windows with an auto-fade style, and those with opacities that may be on their way.
        let (mut auto, mut fading) = (Vec::new(), Vec::new());
        for (index, slot) in self.slots.iter_mut().enumerate() {
            let Some(w) = slot.window.as_deref_mut() else { continue };
            let id = WindowId { index: index as u32, generation: slot.generation };
            if w.auto_fade != 0 {
                auto.push(id);
            } else if w.fade.is_some() {
                fading.push(id);
            }
            if let Some(m) = w.matrix.as_mut() {
                m.advance(now, dt);
            }
            if let Some(c) = w.costume.as_mut().filter(|_| w.shown) {
                c.advance(dt);
            }
            if let Some(p) = w.progress.as_mut() {
                p.advance(dt as f32);
            }
            let Some(t) = &w.transition else { continue };
            let f = if t.duration <= 0.0 {
                1.0
            } else {
                ((now - t.start) / t.duration).clamp(0.0, 1.0) as f32
            };
            let lerp = |a: [f32; 4], b: [f32; 4]| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * f);
            w.anchor_points = lerp(t.from.0, t.to.0);
            w.anchor_offsets = lerp(t.from.1, t.to.1);
            if f >= 1.0 {
                w.transition = None;
            }
            moved.push(id);
        }
        for id in moved {
            self.mark(id);
        }
        self.update_fades(auto, &fading);
        self.scroll_repeat(dt);
    }

    /// Move one of `id`'s opacities toward `target` at `|rate|` per second, or jump for 0 (`FUN_1400ca960`,
    /// `FUN_1400caa30`, `FUN_1400cab00`; [`crate::fade`]). The fade object is built only for a target other than 1
    /// or a moving rate.
    pub fn set_opacity(&mut self, id: WindowId, which: crate::fade::Opacity, target: f32, rate: f32) {
        let now = self.time;
        let Some(w) = self.get_mut_unlaid(id) else { return };
        if w.fade.is_none() && target == 1.0 && rate == 0.0 {
            return;
        }
        w.fade_mut().channel_mut(which).set(now, target, rate);
        w.sync_fade(now);
    }

    /// The auto-fade styles and `UseParentOpacity`, then every fade's values at the tree's time (`FUN_1400c88f0`;
    /// [`crate::fade`]).
    fn update_fades(&mut self, mut auto: Vec<WindowId>, fading: &[WindowId]) {
        use crate::fade::*;
        let now = self.time;
        let (mx, my) = self.mouse;
        // Parents before children, so a `UseParentOpacity` child copies its parent's value of this frame.
        auto.sort_by_key(|id| self.depth(*id));
        for &id in &auto {
            if !self.is_visible(id) {
                continue;
            }
            let inside = self.mouse_inside(id, mx, my);
            let parent = self.get(id).and_then(|w| w.parent).and_then(|p| self.get(p)).and_then(|p| p.fade.as_deref().copied());
            let Some(w) = self.get_mut_unlaid(id) else { continue };
            let bits = w.auto_fade;
            let (target, bg_target, rate) =
                if inside { (1.0, 1.0, FADE_IN_RATE) } else { (0.0, 0.0, FADE_OUT_RATE) };
            if bits & AUTO_FADE != 0 {
                w.fade_mut().window.set(now, target, rate);
            }
            if bits & AUTO_FADE_NC != 0 {
                w.fade_mut().frame.set(now, target, rate);
            }
            if bits & AUTO_FADE_BG != 0 {
                w.fade_mut().background.set(now, bg_target, rate);
            }
            if let Some(p) = parent.filter(|_| bits & USE_PARENT_OPACITY != 0) {
                let f = w.fade_mut();
                f.background.hold(now, p.background.value(now));
                f.frame.hold(now, p.frame.value(now));
            }
        }
        for &id in auto.iter().chain(fading) {
            if let Some(w) = self.get_mut_unlaid(id) {
                w.sync_fade(now);
            }
        }
    }

    /// Whether the mouse is inside `id` (`FUN_1400d0f30`'s `+0x1c` bit 0x80): in its rect, and unless it is `NoClip` where
    /// its parent lets it have the mouse ([`WindowTree::child_reached`]).
    pub(crate) fn mouse_inside(&self, mut id: WindowId, x: f32, y: f32) -> bool {
        loop {
            let Some(w) = self.get(id) else { return false };
            if !w.rect.contains(x, y) {
                return false;
            }
            match w.parent {
                Some(p) if !w.no_clip => {
                    let relative = w.relative_to_client;
                    if relative && !self.get(p).is_some_and(|w| w.client.contains(x, y)) {
                        return false;
                    }
                    id = p;
                }
                _ => return true,
            }
        }
    }

    /// Start moving `id`'s anchors to `to` over `duration` seconds.
    pub fn transition_move(&mut self, id: WindowId, to: ([f32; 4], [f32; 4]), duration: f64) {
        let now = self.time;
        if let Some(w) = self.get_mut(id) {
            w.transition = Some(Transition {
                from: (w.anchor_points, w.anchor_offsets),
                to,
                start: now,
                duration,
            });
        }
    }

    /// Put `id`'s children in the given order (ids not among its children
    /// are ignored; children missing from `order` keep their relative order
    /// after the listed ones).
    pub fn reorder_children(&mut self, id: WindowId, order: &[WindowId]) {
        let Some(w) = self.get_mut(id) else { return };
        let mut rest: Vec<WindowId> = w.children.clone();
        let mut out: Vec<WindowId> = Vec::with_capacity(rest.len());
        for o in order {
            if let Some(i) = rest.iter().position(|c| c == o) {
                out.push(rest.remove(i));
            }
        }
        out.extend(rest);
        w.children = out;
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    pub fn get(&self, id: WindowId) -> Option<&Window> {
        let s = self.slots.get(id.index as usize)?;
        (s.generation == id.generation).then_some(s.window.as_deref()).flatten()
    }

    /// Mutable access for what layout does not read (opacity).
    pub(crate) fn get_mut_unlaid(&mut self, id: WindowId) -> Option<&mut Window> {
        let s = self.slots.get_mut(id.index as usize)?;
        (s.generation == id.generation).then_some(s.window.as_deref_mut()).flatten()
    }

    /// Mutable access; queues the window for the next layout.
    pub fn get_mut(&mut self, id: WindowId) -> Option<&mut Window> {
        let s = self.slots.get_mut(id.index as usize)?;
        if s.generation != id.generation || s.window.is_none() {
            return None;
        }
        if !s.layout_dirty {
            s.layout_dirty = true;
            self.dirty.push(id);
        }
        s.window.as_deref_mut()
    }

    /// Hang a window from a place of the world: (x, y, depth) on the screen. A shown window whose point moved is
    /// placed again by the next layout; a hidden one when it is shown.
    pub fn set_world_anchor(&mut self, id: WindowId, at: [f32; 3]) {
        let Some(w) = self.get_mut_unlaid(id) else { return };
        let old = w.world_anchor.replace(at);
        if w.shown && old.is_none_or(|o| o[..2] != at[..2]) {
            self.mark(id);
        }
    }

    /// Order the windows of the stratum `name` back to front by the depth of the places they hang from, so the
    /// nearer unit's nameplate covers the farther one's (`FUN_1401572b0` -> `FUN_140158750`, by `window + 0x48`). A
    /// window that hangs from no place counts as depth 0, in front.
    pub fn sort_by_depth(&mut self, name: &str) {
        let Some(at) = self.strata.iter().position(|s| s.name == name) else { return };
        let mut roots = std::mem::take(&mut self.strata[at].roots);
        let depth = |id: &WindowId| self.get(*id).and_then(|w| w.world_anchor).map_or(0.0, |a| a[2]);
        roots.sort_by(|a, b| depth(b).total_cmp(&depth(a)));
        self.strata[at].roots = roots;
    }

    /// Queue `id` for the next layout.
    fn mark(&mut self, id: WindowId) {
        let _ = self.get_mut(id);
    }

    /// Set a button's check state, and show or hide its attached window to
    /// match. The client does both wherever it writes the state (SetCheck
    /// FUN_140131880, the ButtonCheck / ButtonUncheck toggle, radio groups),
    /// even when the state does not change.
    pub fn set_checked(&mut self, id: WindowId, on: bool) {
        let Some(b) = self.get_mut(id).and_then(|w| w.button.as_mut()) else { return };
        b.checked = on;
        if let Some(a) = b.attached {
            if let Some(aw) = self.get_mut(a) {
                aw.shown = on;
            }
        }
    }

    /// Whether a button is checked. A check button with an attached window is checked while that window is shown,
    /// whoever showed it (`spec/rules/ui-controls.md` §1).
    pub fn is_checked(&self, id: WindowId) -> bool {
        let Some(b) = self.get(id).and_then(|w| w.button.as_ref()) else { return false };
        match b.attached.filter(|_| b.check).and_then(|a| self.get(a)) {
            Some(attached) => attached.shown,
            None => b.checked,
        }
    }

    pub fn contains(&self, id: WindowId) -> bool {
        self.get(id).is_some()
    }

    pub fn len(&self) -> usize {
        self.slots.iter().filter(|s| s.window.is_some()).count()
    }

    /// Every live window.
    pub(crate) fn windows(&self) -> impl Iterator<Item = (WindowId, &Window)> {
        self.slots.iter().enumerate().filter_map(|(index, slot)| {
            Some((WindowId { index: index as u32, generation: slot.generation }, slot.window.as_deref()?))
        })
    }

    /// Runs `f` on every live window without queueing it for layout, for state that does not move a window (an
    /// ActionBarButton's shortcut icon).
    pub fn for_each_window_mut(&mut self, mut f: impl FnMut(WindowId, &mut Window)) {
        for (index, slot) in self.slots.iter_mut().enumerate() {
            if let Some(w) = slot.window.as_deref_mut() {
                f(WindowId { index: index as u32, generation: slot.generation }, w);
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn focus(&self) -> Option<WindowId> {
        self.focus
    }

    pub fn hover(&self) -> Option<WindowId> {
        self.hover
    }

    pub fn mouse(&self) -> (f32, f32) {
        self.mouse
    }

    pub fn set_focus(&mut self, id: Option<WindowId>) {
        let id = id.map(|id| self.cash_focus(id));
        let old = self.focus;
        if old == id {
            return;
        }
        self.focus = id;
        if let Some(o) = old.filter(|o| self.contains(*o)) {
            self.cash_left(o);
            self.push_event("WindowLostFocus", o, vec![]);
        }
        if let Some(n) = id {
            self.push_event("WindowGainedFocus", n, vec![]);
        }
    }

    pub fn take_events(&mut self) -> Vec<UiEvent> {
        std::mem::take(&mut self.events)
    }

    /// Window `id` makes one of the sounds of its template ([`crate::template::SoundTemplate`]).
    pub fn sound(&mut self, id: WindowId, which: impl FnOnce(&crate::template::SoundTemplate) -> &String) {
        let name = self.get(id).and_then(|w| w.sounds.as_deref()).map(which).filter(|n| !n.is_empty()).cloned();
        self.sounds.extend(name);
    }

    /// The sounds the windows made since the last call, by their names in the `Sound` library, in order.
    pub fn take_sounds(&mut self) -> Vec<String> {
        std::mem::take(&mut self.sounds)
    }

    pub fn push_event(&mut self, name: &str, target: WindowId, args: Vec<EventArg>) {
        self.events.push(UiEvent {
            name: name.to_owned(),
            target,
            args,
        });
    }

    fn alloc(&mut self, w: Window) -> WindowId {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            slot.window = Some(Box::new(w));
            slot.layout_dirty = false;
            WindowId {
                index,
                generation: slot.generation,
            }
        } else {
            self.slots.push(Slot {
                generation: 1,
                window: Some(Box::new(w)),
                layout_dirty: false,
                layout_pass: 0,
            });
            WindowId {
                index: self.slots.len() as u32 - 1,
                generation: 1,
            }
        }
    }

    /// Insert a window under `parent`. Returns its id.
    pub fn insert(&mut self, w: Window, parent: Parent) -> WindowId {
        let id = self.insert_window(w, parent);
        self.mark(id);
        id
    }

    fn insert_window(&mut self, mut w: Window, parent: Parent) -> WindowId {
        match parent {
            Parent::Window(p) if self.contains(p) => {
                w.parent = Some(p);
                w.stratum = self.get(p).map_or(0, |pw| pw.stratum);
                let id = self.alloc(w);
                self.get_mut(p).unwrap().children.push(id);
                id
            }
            other => {
                let stratum = match other {
                    Parent::Stratum(name) => self.stratum_index(name),
                    _ => self.default_stratum,
                };
                w.parent = None;
                w.stratum = stratum;
                let id = self.alloc(w);
                self.strata[stratum].roots.push(id);
                id
            }
        }
    }

    /// The stratum named `name`, created at the bottom if unknown.
    fn stratum_index(&mut self, name: &str) -> usize {
        if let Some(i) = self.strata.iter().position(|s| s.name.eq_ignore_ascii_case(name)) {
            return i;
        }
        self.strata.push(Stratum {
            name: name.to_owned(),
            roots: Vec::new(),
        });
        self.strata.len() - 1
    }

    /// Build windows from a form node (recursively). `handler` is the
    /// `LoadForm` handler key every created window reports events to.
    pub fn create_form(
        &mut self,
        node: &FormNode,
        parent: Parent,
        handler: Option<u32>,
        res: &UiResources,
    ) -> WindowId {
        // FUN_1400f6b10: a window whose `Template` is absent or unknown has its parent's, a top-level one "Default".
        let own = node.attr("Template").filter(|t| res.templates.get(t).is_some());
        let template = match (own, parent) {
            (Some(t), _) => t.to_owned(),
            (None, Parent::Window(p)) => self.get(p).map(|p| p.template.clone()).unwrap_or_default(),
            (None, _) => String::new(),
        };
        let template = if template.is_empty() { DEFAULT_TEMPLATE.to_owned() } else { template };
        let mut w = window_from_node(node, handler, template, res, self.time);
        w.passes_mouse = passes_mouse(node, matches!(parent, Parent::Window(_)));
        let id = self.insert(w, parent);
        for child in &node.children {
            self.create_form(child, Parent::Window(id), handler, res);
        }
        // After its children, as FUN_1400f6b10 does: each
        // `*EdgeControlsAnchor` makes this edge the controller of the named
        // anchor in the parent's registry (the last one set wins).
        for (edge, key) in EDGE_CONTROLS_ANCHOR.iter().enumerate() {
            if let Some(name) = node.attr(key).filter(|n| !n.is_empty()) {
                self.set_anchor_controller(id, name, edge);
            }
        }
        id
    }

    /// Make `edge` (0 left .. 3 bottom) of `id` the controller of the named
    /// anchor `name` in its parent's registry (`FUN_14014e670` finds or
    /// creates it, `FUN_14014e190` sets the controller).
    pub fn set_anchor_controller(&mut self, id: WindowId, name: &str, edge: usize) {
        let Some(w) = self.get(id) else { return };
        let registry = match w.parent {
            Some(p) => &mut self.slot_mut(p).anchor_registry,
            None => &mut self.root_anchors,
        };
        registry.insert(name.to_owned(), (id, edge));
        self.mark(id);
    }

    /// The live window and edge controlling the anchor `name` that a child
    /// of `parent` (a top-level window when `None`) follows.
    fn anchor_controller(&self, parent: Option<WindowId>, name: &str) -> Option<(WindowId, usize)> {
        let registry = match parent {
            Some(p) => &self.get(p)?.anchor_registry,
            None => &self.root_anchors,
        };
        registry.get(name).copied().filter(|(c, _)| self.contains(*c))
    }

    /// `siblings` in layout order: each window after the windows controlling
    /// the named anchors it follows. The client computes a named edge from
    /// its controller's rect on demand (`FUN_14014e200`); placing the
    /// controllers first gives the same rects.
    fn layout_order(&self, parent: Option<WindowId>, siblings: &[WindowId]) -> Vec<WindowId> {
        if siblings.iter().all(|c| self.get(*c).is_none_or(|w| w.anchor_names.iter().all(Option::is_none))) {
            return siblings.to_vec();
        }
        let mut out = Vec::with_capacity(siblings.len());
        let mut state: HashMap<WindowId, bool> = HashMap::new();
        for &c in siblings {
            self.order_visit(parent, c, siblings, &mut state, &mut out);
        }
        out
    }

    fn order_visit(
        &self,
        parent: Option<WindowId>,
        id: WindowId,
        siblings: &[WindowId],
        state: &mut HashMap<WindowId, bool>,
        out: &mut Vec<WindowId>,
    ) {
        // false: in progress (a cycle is placed in sibling order), true: placed.
        if state.contains_key(&id) {
            return;
        }
        state.insert(id, false);
        if let Some(w) = self.get(id) {
            for name in w.anchor_names.iter().flatten() {
                if let Some((c, _)) = self.anchor_controller(parent, name).filter(|(c, _)| *c != id && siblings.contains(c)) {
                    self.order_visit(parent, c, siblings, state, out);
                }
            }
        }
        state.insert(id, true);
        out.push(id);
    }

    /// The siblings whose named edges follow an anchor `id` controls, and
    /// theirs in turn: they move when `id` does.
    fn anchor_dependents(&self, id: WindowId) -> Vec<WindowId> {
        let mut out = Vec::new();
        let mut queue = vec![id];
        while let Some(c) = queue.pop() {
            let Some(w) = self.get(c) else { continue };
            let parent = w.parent;
            let registry = match parent {
                Some(p) => match self.get(p) {
                    Some(pw) => &pw.anchor_registry,
                    None => continue,
                },
                None => &self.root_anchors,
            };
            let names: Vec<&String> = registry.iter().filter(|(_, (ctl, _))| *ctl == c).map(|(n, _)| n).collect();
            if names.is_empty() {
                continue;
            }
            let siblings = match parent {
                Some(p) => self.get(p).map(|pw| pw.children.clone()).unwrap_or_default(),
                None => self.roots(),
            };
            for s in siblings {
                if s == id || out.contains(&s) {
                    continue;
                }
                if self.get(s).is_some_and(|sw| sw.anchor_names.iter().flatten().any(|n| names.contains(&n))) {
                    out.push(s);
                    queue.push(s);
                }
            }
        }
        out
    }

    /// Window `id` wants the mouse, or wants it no longer (`Window:SetInterrupt`, `ClearInterrupt`; `FUN_1400e9410`,
    /// `FUN_1400e9490`). `Invoke` has a window with `InterruptControl` want it, `Close` and its end no more.
    pub fn interrupt(&mut self, id: WindowId, on: bool) {
        if !on {
            self.interrupting.remove(&id);
        } else if self.get(id).is_some() {
            self.interrupting.insert(id);
        }
    }

    /// Whether a window wants the mouse, which automatic mouse mode leaves it (`FUN_14055a3f0`).
    pub fn interrupts(&self) -> bool {
        !self.interrupting.is_empty()
    }

    /// Whether window `id` is one of them.
    pub(crate) fn wants_mouse(&self, id: WindowId) -> bool {
        self.interrupting.contains(&id)
    }

    /// Destroy a window, its descendants and their tooltip forms. Returns every destroyed id
    /// (deepest first) so the script host can drop their Lua state.
    pub fn destroy(&mut self, id: WindowId) -> Vec<WindowId> {
        let Some(w) = self.get(id) else {
            return Vec::new();
        };
        let (parent, stratum) = (w.parent, w.stratum);
        match parent {
            Some(p) => {
                if let Some(pw) = self.get_mut(p) {
                    pw.children.retain(|c| *c != id);
                }
            }
            None => self.strata[stratum].roots.retain(|r| *r != id),
        }
        let mut out = Vec::new();
        self.collect_destroy(id, &mut out);
        for s in &mut self.strata {
            s.roots.retain(|r| !out.contains(r));
        }
        self.tip.forget(&out);
        self.interrupting.retain(|w| !out.contains(w));
        for d in &out {
            let slot = &mut self.slots[d.index as usize];
            slot.window = None;
            slot.generation = slot.generation.wrapping_add(1).max(1);
            self.free.push(d.index);
        }
        let gone = |x: &Option<WindowId>| x.is_some_and(|x| out.contains(&x));
        if gone(&self.hover) {
            self.hover = None;
        }
        if gone(&self.focus) {
            self.focus = None;
        }
        if self.pressed.is_some_and(|(p, _)| out.contains(&p)) {
            self.pressed = None;
        }
        out
    }

    fn collect_destroy(&self, id: WindowId, out: &mut Vec<WindowId>) {
        if let Some(w) = self.get(id).filter(|_| !out.contains(&id)) {
            for &c in &w.children {
                self.collect_destroy(c, out);
            }
            for f in [w.tooltip.form, w.tooltip.form2].into_iter().flatten() {
                self.collect_destroy(f, out);
            }
            out.push(id);
        }
    }

    /// Destroy everything (screen change).
    pub fn clear(&mut self) -> Vec<WindowId> {
        let roots: Vec<WindowId> = self.strata.iter().flat_map(|s| s.roots.clone()).collect();
        roots.into_iter().flat_map(|r| self.destroy(r)).collect()
    }

    /// Top-level windows, topmost stratum first, each stratum back to front.
    pub fn roots(&self) -> Vec<WindowId> {
        self.strata.iter().flat_map(|s| s.roots.iter().copied()).collect()
    }

    pub fn stratum_of(&self, id: WindowId) -> Option<&str> {
        self.get(id).map(|w| self.strata[w.stratum].name.as_str())
    }

    /// Depth-first search of the descendants (not `id` itself) for `name`,
    /// like `Window:FindChild` (Login.lua finds a grandchild with it).
    pub fn find_child(&self, id: WindowId, name: &str) -> Option<WindowId> {
        let w = self.get(id).filter(|w| !w.is_cash_input())?;
        for &c in &w.children {
            if self.get(c).is_some_and(|cw| cw.name == name) {
                return Some(c);
            }
        }
        w.children.iter().find_map(|&c| self.find_child(c, name))
    }

    /// `Window:FindChild(name)` without a `:` (`FUN_1400d3940`): `id` itself when its name matches, else each child in
    /// order searched the same way (pre-order, depth first).
    pub fn find_window(&self, id: WindowId, name: &str) -> Option<WindowId> {
        let w = self.get(id)?;
        if w.name == name {
            return Some(id);
        }
        if w.is_cash_input() {
            return None;
        }
        w.children.iter().find_map(|&c| self.find_window(c, name))
    }

    /// `Window:FindChild(path)` with a `:` (`FUN_1400d3830`): each segment names a direct child of the window
    /// reached so far; a segment no child has is skipped, staying at the same window. The window the last segment
    /// names, or `None` when no child has that name.
    pub fn find_path(&self, id: WindowId, path: &str) -> Option<WindowId> {
        let mut cur = id;
        let mut segments = path.split(':').peekable();
        while let Some(seg) = segments.next() {
            let last = segments.peek().is_none();
            let found = self.get(cur)?.children.iter().copied().find(|&c| self.get(c).is_some_and(|w| w.name == seg));
            match found {
                Some(c) if last => return Some(c),
                Some(c) => cur = c,
                None if last => return None,
                None => {}
            }
        }
        None
    }

    /// Shown, and every ancestor shown.
    pub fn is_visible(&self, id: WindowId) -> bool {
        let mut cur = Some(id);
        while let Some(c) = cur {
            match self.get(c) {
                Some(w) if w.shown => cur = w.parent,
                _ => return false,
            }
        }
        true
    }

    pub fn is_ancestor(&self, ancestor: WindowId, mut id: WindowId) -> bool {
        while let Some(p) = self.get(id).and_then(|w| w.parent) {
            if p == ancestor {
                return true;
            }
            id = p;
        }
        false
    }

    /// The top-level window `id` belongs to.
    pub fn root_of(&self, mut id: WindowId) -> WindowId {
        while let Some(p) = self.get(id).and_then(|w| w.parent) {
            id = p;
        }
        id
    }

    /// Move `id` to the end of its sibling list (drawn last, on top).
    pub fn bring_to_top(&mut self, id: WindowId) {
        let Some(w) = self.get(id) else { return };
        let (parent, stratum) = (w.parent, w.stratum);
        let list = match parent {
            Some(p) => match self.get_mut(p) {
                Some(pw) => &mut pw.children,
                None => return,
            },
            None => &mut self.strata[stratum].roots,
        };
        list.retain(|c| *c != id);
        list.push(id);
    }

    /// `Window:SendChildToBottom(child)`: a child of `parent` moves to the end of its children, so an
    /// `ArrangeChildrenVert` from the top puts it at the bottom (the chat log adds each line so). `FUN_1400c7e00`
    /// relinks it at the tail of the parent's child list (`+0x230`) and, when the call's second argument is true, of
    /// a second list (`+0x240`). **PROVISIONAL**: which of the two orders drawing and which arranging is not traced;
    /// this tree keeps one order for both.
    pub fn send_child_to_bottom(&mut self, parent: WindowId, child: WindowId) {
        if self.get(child).is_some_and(|w| w.parent == Some(parent)) {
            self.bring_to_top(child);
        }
    }

    // --- layout ---

    /// Recompute the rects of the windows that changed since the last
    /// layout: each changed window's subtree is placed again from its
    /// parent's rect (a window's rect depends only on its parent's), then
    /// each ancestor's content extent is recomputed from its children, and an
    /// ancestor whose scroll position had to be clamped is placed again with
    /// its subtree. Everything is placed after a screen resize or
    /// [`Self::mark_dirty`].
    pub fn layout(&mut self, res: &UiResources) {
        self.layout_pass = self.layout_pass.wrapping_add(1);
        let dirty = std::mem::take(&mut self.dirty);
        for id in &dirty {
            if let Some(s) = self.slots.get_mut(id.index as usize) {
                s.layout_dirty = false;
            }
        }
        if self.dirty_all {
            self.dirty_all = false;
            self.moved.clear();
            let screen = self.screen;
            let roots = self.roots();
            for r in self.layout_order(None, &roots) {
                self.layout_window(r, screen, screen, (0.0, 0.0), res);
            }
            return;
        }
        // Shallowest first, so a changed window inside a changed subtree is
        // placed once, by its ancestor's pass.
        let mut ids: Vec<(usize, WindowId)> =
            dirty.into_iter().filter(|id| self.contains(*id)).map(|id| (self.depth(id), id)).collect();
        ids.sort_by_key(|(d, _)| *d);
        for (_, id) in ids {
            if self.placed_this_pass(id) {
                continue;
            }
            // Only the window and what is in it: siblings whose named edges follow it keep their
            // rects until their parent is placed again (`FUN_1400cb690` invalidates the children
            // list alone). `ToolTips.lua` relies on it: it reads a follower's height from before.
            self.layout_subtree(id, res);
            self.moved.push(id);
            let mut child = id;
            while let Some(p) = self.get(child).and_then(|w| w.parent) {
                if self.update_extent(p) {
                    self.layout_subtree(p, res);
                }
                child = p;
            }
        }
    }

    /// Lay out, and place the siblings whose named edges follow a window placed since the last
    /// call. PROVISIONAL: the stock UI needs them to catch up on screen (the objective tracker's
    /// buttons follow its list), but what makes the client place them again is not found.
    pub fn layout_followers(&mut self, res: &UiResources) {
        self.layout(res);
        for id in std::mem::take(&mut self.moved) {
            for d in self.anchor_dependents(id) {
                self.layout_subtree(d, res);
                if let Some(p) = self.get(d).and_then(|w| w.parent) {
                    if self.update_extent(p) {
                        self.layout_subtree(p, res);
                    }
                }
            }
        }
    }

    pub fn mark_dirty(&mut self) {
        self.dirty_all = true;
    }

    fn depth(&self, mut id: WindowId) -> usize {
        let mut d = 0;
        while let Some(p) = self.get(id).and_then(|w| w.parent) {
            id = p;
            d += 1;
        }
        d
    }

    /// Whether `id` or an ancestor was placed in the current layout pass.
    fn placed_this_pass(&self, mut id: WindowId) -> bool {
        loop {
            if self.slots[id.index as usize].layout_pass == self.layout_pass {
                return true;
            }
            match self.get(id).and_then(|w| w.parent) {
                Some(p) => id = p,
                None => return false,
            }
        }
    }

    /// Place `id` and its subtree from its parent's rect (the screen for a root).
    fn layout_subtree(&mut self, id: WindowId, res: &UiResources) {
        let parent = self.get(id).and_then(|w| w.parent).and_then(|p| self.get(p));
        let (rect, client, scroll) = match parent {
            Some(p) => (p.rect, p.client, p.scroll_offset()),
            None => (self.screen, self.screen, (0.0, 0.0)),
        };
        self.layout_window(id, rect, client, scroll, res);
    }

    /// Work out `id`'s scroll ranges from its shown children (`FUN_1400c7600`,
    /// [`crate::scroll`]) and clamp its scroll positions. Returns whether one
    /// moved (its children must be placed again).
    fn update_extent(&mut self, id: WindowId) -> bool {
        let Some(w) = self.get(id) else { return false };
        if !(w.vscroll_enabled || w.hscroll_enabled) {
            return false;
        }
        let (rect, scroll) = (w.rect, w.scroll_offset());
        let mut extent = Rect::default();
        for c in &w.children {
            if let Some(cw) = self.get(*c).filter(|cw| cw.shown && cw.opacity > 0.0) {
                let r = cw.rect.translate(scroll.0 - rect.left, scroll.1 - rect.top);
                extent.left = extent.left.min(r.left);
                extent.top = extent.top.min(r.top);
                extent.right = extent.right.max(r.right);
                extent.bottom = extent.bottom.max(r.bottom);
            }
        }
        self.slot_mut(id).set_scroll_extent(extent)
    }

    fn layout_window(
        &mut self,
        id: WindowId,
        parent_rect: Rect,
        parent_client: Rect,
        scroll: (f32, f32),
        res: &UiResources,
    ) {
        let Some(w) = self.get(id) else { return };
        let base = match w.world_anchor {
            Some([x, y, _]) => Rect::new(x, y, x, y),
            None if w.relative_to_client => parent_client,
            None => parent_rect,
        };
        let whole = w.world_anchor.is_none();
        let mut rect = anchor_rect(base, w.anchor_points, w.anchor_offsets).translate(-scroll.0, -scroll.1);
        // A named edge starts from its controller's edge, in the parent's
        // coordinates (`FUN_14014e200`), instead of `point × size`; with no
        // live controller the anchor's own position is 0, as `anchor_rect`
        // gives for the point 0 a named edge has.
        if w.anchor_names.iter().any(Option::is_some) {
            let names = w.anchor_names.clone();
            let offsets = w.anchor_offsets;
            let parent = w.parent;
            for (edge, name) in names.iter().enumerate() {
                let Some((ctl, ctl_edge)) = name.as_deref().and_then(|n| self.anchor_controller(parent, n)) else {
                    continue;
                };
                let Some(cr) = self.get(ctl).map(|c| c.rect) else { continue };
                let local = match ctl_edge {
                    0 => cr.left - parent_rect.left,
                    1 => cr.top - parent_rect.top,
                    2 => cr.right - parent_rect.left,
                    _ => cr.bottom - parent_rect.top,
                };
                match edge {
                    0 => rect.left = base.left + local + offsets[0] - scroll.0,
                    1 => rect.top = base.top + local + offsets[1] - scroll.1,
                    2 => rect.right = base.left + local + offsets[2] - scroll.0,
                    _ => rect.bottom = base.top + local + offsets[3] - scroll.1,
                }
            }
        }
        // Each edge is a whole pixel of the parent, cut towards its left top corner (`FUN_14014e8d0`).
        if whole {
            let cut = |edge: f32, from: f32, scroll: f32| {
                let at = edge + scroll - from;
                let whole = at.round();
                from + if (at - whole).abs() < CUT_SLACK { whole } else { at.trunc() } - scroll
            };
            rect.left = cut(rect.left, parent_rect.left, scroll.0);
            rect.top = cut(rect.top, parent_rect.top, scroll.1);
            rect.right = cut(rect.right, parent_rect.left, scroll.0);
            rect.bottom = cut(rect.bottom, parent_rect.top, scroll.1);
        }
        let margins = if w.border { res.template_margins(&w.template) } else { [0.0; 4] };
        let client = rect.inset(margins[0], margins[1], margins[2], margins[3]);
        let tab_frame = w.tabs.as_ref().map(|_| crate::tab::tab_frame(w, res));
        let children = w.children.clone();
        let child_scroll = w.scroll_offset();
        self.slots[id.index as usize].layout_pass = self.layout_pass;
        let w = self.slot_mut(id);
        w.rect = rect;
        let client = w.reserve_scroll_bars(res, client);
        w.client = client;
        if let (Some(t), Some(f)) = (w.tabs.as_mut(), tab_frame) {
            t.frame = f;
        }

        for c in self.layout_order(Some(id), &children) {
            self.layout_window(c, rect, client, child_scroll, res);
        }
        // Keep the scroll positions in range, and place the children again
        // at the clamped ones (the extent does not depend on them).
        if self.update_extent(id) {
            let w = self.slot_mut(id);
            let (children, child_scroll) = (w.children.clone(), w.scroll_offset());
            for c in self.layout_order(Some(id), &children) {
                self.layout_window(c, rect, client, child_scroll, res);
            }
        }
    }

    fn slot_mut(&mut self, id: WindowId) -> &mut Window {
        self.slots[id.index as usize].window.as_deref_mut().unwrap()
    }

    /// The rect `id` would have, for queries between layouts.
    pub fn rect(&mut self, id: WindowId, res: &UiResources) -> Rect {
        self.layout(res);
        self.get(id).map(|w| w.rect).unwrap_or_default()
    }

    /// The parent's rect (or the screen), whose left top corner a window's own rect counts from (`FUN_1400cb3d0`).
    pub fn parent_rect(&self, id: WindowId) -> Rect {
        match self.get(id).and_then(|w| w.parent).and_then(|p| self.get(p)) {
            Some(p) => p.rect,
            None => self.screen,
        }
    }

    /// Stack the shown children top to bottom (`ArrangeChildrenVert`).
    /// `origin`: 0 = top, 1 = middle, 2 = bottom (`Window.CodeEnumArrangeOrigin`).
    /// Children keep their heights; anchors become top-relative. Returns the
    /// total height. **PROVISIONAL**: spacing and the exact anchor rewrite.
    pub fn arrange_vert(&mut self, id: WindowId, origin: u8, res: &UiResources) -> f32 {
        self.arrange(id, origin, true, res)
    }

    pub fn arrange_horz(&mut self, id: WindowId, origin: u8, res: &UiResources) -> f32 {
        self.arrange(id, origin, false, res)
    }

    fn arrange(&mut self, id: WindowId, origin: u8, vertical: bool, res: &UiResources) -> f32 {
        self.layout(res);
        let Some(w) = self.get(id) else { return 0.0 };
        let client = w.client;
        let kids: Vec<WindowId> = w
            .children
            .iter()
            .copied()
            .filter(|c| self.get(*c).is_some_and(|cw| cw.shown))
            .collect();
        let sizes: Vec<f32> = kids
            .iter()
            .map(|c| {
                let r = self.get(*c).unwrap().rect;
                if vertical {
                    r.height()
                } else {
                    r.width()
                }
            })
            .collect();
        let total: f32 = sizes.iter().sum();
        let span = if vertical { client.height() } else { client.width() };
        let mut pos = match origin {
            1 => ((span - total) / 2.0).max(0.0),
            2 => (span - total).max(0.0),
            _ => 0.0,
        };
        for (c, size) in kids.into_iter().zip(sizes) {
            let cw = self.get_mut(c).unwrap();
            if vertical {
                cw.anchor_points[1] = 0.0;
                cw.anchor_points[3] = 0.0;
                cw.anchor_offsets[1] = pos;
                cw.anchor_offsets[3] = pos + size;
            } else {
                cw.anchor_points[0] = 0.0;
                cw.anchor_points[2] = 0.0;
                cw.anchor_offsets[0] = pos;
                cw.anchor_offsets[2] = pos + size;
            }
            pos += size;
        }
        self.layout(res);
        total
    }

    /// Flow the shown children left to right, wrapping rows
    /// (`ArrangeChildrenTiles`), scrolled to the top (`FUN_1400cda50`).
    /// Returns the total height.
    pub fn arrange_tiles(&mut self, id: WindowId, res: &UiResources) -> f32 {
        self.layout(res);
        let Some(w) = self.get(id) else { return 0.0 };
        let width = w.client.width();
        let kids: Vec<(WindowId, f32, f32)> = w
            .children
            .iter()
            .filter_map(|c| {
                let cw = self.get(*c).filter(|cw| cw.shown)?;
                Some((*c, cw.rect.width(), cw.rect.height()))
            })
            .collect();
        let (mut x, mut y, mut row_h) = (0.0f32, 0.0f32, 0.0f32);
        for (c, cw, ch) in kids {
            if x > 0.0 && x + cw > width {
                x = 0.0;
                y += row_h;
                row_h = 0.0;
            }
            let w = self.get_mut(c).unwrap();
            w.anchor_points = [0.0; 4];
            w.anchor_offsets = [x, y, x + cw, y + ch];
            x += cw;
            row_h = row_h.max(ch);
        }
        self.scroll_to(id, true, 0);
        self.layout(res);
        y + row_h
    }

    /// `EnsureChildVisible` (`FUN_1400dea00`): a child wholly below what shows
    /// is brought in at the bottom, one wholly above it at the top; one that
    /// shows in part stays. A child's place is its place in the window, so with
    /// a border its offset counts too.
    pub fn ensure_child_visible(&mut self, id: WindowId, child: WindowId, res: &UiResources) {
        self.layout(res);
        let (Some(w), Some(c)) = (self.get(id), self.get(child)) else {
            return;
        };
        let v = w.scroll_offset().1;
        let view = if c.relative_to_client { w.client } else { w.rect }.height();
        let r = c.rect.translate(0.0, v - w.rect.top);
        let to = if r.top > view + v {
            r.bottom - view
        } else if r.bottom < v {
            r.top.max(0.0)
        } else {
            return;
        };
        self.scroll_to(id, true, to as i32);
        self.layout(res);
    }
}

/// The attributes naming the anchor each edge controls (left, top, right,
/// bottom), read by FUN_1400f6b10.
const EDGE_CONTROLS_ANCHOR: [&str; 4] =
    ["LeftEdgeControlsAnchor", "TopEdgeControlsAnchor", "RightEdgeControlsAnchor", "BottomEdgeControlsAnchor"];

/// An `*AnchorPoint` attribute as the form loader reads it (FUN_1400d45e0):
/// a value starting with a digit, `+`, `-` or `.` (or an empty one) is the
/// point, `%f` (0 if it does not parse); `SELF` (world-fixed windows) is
/// point 0; anything else names an anchor in the parent's registry and the
/// point is 0.
pub fn parse_anchor_point(v: &str) -> (f32, Option<String>) {
    match v.chars().next() {
        None => (0.0, None),
        Some(c) if c.is_ascii_digit() || matches!(c, '+' | '-' | '.') => (v.trim().parse().unwrap_or(0.0), None),
        Some(_) if v == "SELF" => (0.0, None),
        Some(_) => (0.0, Some(v.to_owned())),
    }
}

/// The attributes of the four edges' anchor points.
const ANCHOR_POINTS: [&str; 4] = ["LAnchorPoint", "TAnchorPoint", "RAnchorPoint", "BAnchorPoint"];

/// Where a window anchored to a point of its own (`SELF`) hangs until it is placed (the end of FUN_1400d45e0).
const SELF_ANCHOR: [f32; 3] = [700.0, 350.0, 0.0];

/// Keeps an edge that is whole but for the rounding of what was added up to it from losing a pixel to the cut.
const CUT_SLACK: f32 = 1.0 / 512.0;

/// `edge = base edge + point × base size + offset` for each edge.
pub fn anchor_rect(base: Rect, points: [f32; 4], offsets: [f32; 4]) -> Rect {
    let (w, h) = (base.width(), base.height());
    Rect::new(
        base.left + points[0] * w + offsets[0],
        base.top + points[1] * h + offsets[1],
        base.left + points[2] * w + offsets[2],
        base.top + points[3] * h + offsets[3],
    )
}

/// The Lua class for a form `Class` (`Grid` is `Apollo.GridWindow`, ...).
pub fn lua_class(xml_class: &str) -> &str {
    match xml_class {
        "Grid" => "GridWindow",
        "Movie" => "BinkWindow",
        "" => "Window",
        other => other,
    }
}

/// A button's skin (the XML load around 0x14012fb70): its `Base`, or with
/// none and a template, the template's BlankButton; a `Check` button drawn as
/// a checkbox takes the RadioButton when it has a `RadioGroup`, else the
/// CheckButton (`DrawAsCheckbox` is the button class's flag bit 0).
/// The template of a top-level window that names none (UI manager `+0xb70`, set at 0x1400e57cb).
const DEFAULT_TEMPLATE: &str = "Default";

fn button_base(node: &FormNode, template: &str, res: &UiResources) -> String {
    let a = |k: &str| node.attr(k);
    let base = a("Base").unwrap_or("");
    let Some(t) = res.templates.get(template).filter(|_| base.is_empty()) else { return base.to_owned() };
    let checkbox = a("ButtonType") == Some("Check") && a("DrawAsCheckbox").is_some_and(|v| v.trim() == "1");
    let skin = match (checkbox, a("RadioGroup").is_some_and(|g| !g.is_empty())) {
        (true, true) => &t.radio_button,
        (true, false) => &t.check_button,
        (false, _) => &t.blank_button,
    };
    skin.clone().unwrap_or_default()
}

/// Whether the form loader gives a window `IgnoreMouse` (bit 14) without the attribute (`0x1400f6dae`..`0x1400f6f0b` of
/// `FUN_1400f6b10`): one of class `Window` with `SwallowMouseClicks="0"`, or a `nested` one with neither attribute.
/// The text over the "Create a New Character" button is one.
fn passes_mouse(node: &FormNode, nested: bool) -> bool {
    let swallows = node.attr("SwallowMouseClicks").and_then(|v| v.trim().parse::<i32>().ok());
    node.class == "Window" && swallows.map_or(nested && node.attr("IgnoreMouse").is_none(), |v| v == 0)
}

fn window_from_node(node: &FormNode, handler: Option<u32>, template: String, res: &UiResources, time: f64) -> Window {
    let a = |k: &str| node.attr(k);
    let flag = |k: &str| a(k).is_some_and(|v| v.trim() == "1");
    let num = |k: &str| a(k).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(0.0);
    let color = |k: &str| a(k).and_then(|v| res.colors.resolve(v));

    let class = lua_class(&node.class);
    let mut w = Window::new(class, &node.name);
    for (i, key) in ANCHOR_POINTS.iter().enumerate() {
        let (point, name) = parse_anchor_point(a(key).unwrap_or(""));
        w.anchor_points[i] = point;
        w.anchor_names[i] = name;
    }
    // One edge that says `SELF` makes the whole anchor a point (FUN_1400d45e0 sets bit 0 of the anchor's `+0x50`): every
    // edge starts from it and the points and names of the others count for nothing (FUN_14014e9c0). So such a window has
    // its own size before it is placed. **PROVISIONAL**: for the classes that are placed alone; `SELF` on another class's
    // form stays point 0 of its parent.
    let own = |key: &&str| a(key) == Some("SELF");
    if matches!(class, "WorldFixedWindow" | "ActorFixedWindow") && ANCHOR_POINTS.iter().any(own) {
        w.anchor_points = [0.0; 4];
        w.anchor_names = [None, None, None, None];
        w.world_anchor = Some(SELF_ANCHOR);
    }
    w.anchor_offsets = [
        num("LAnchorOffset"),
        num("TAnchorOffset"),
        num("RAnchorOffset"),
        num("BAnchorOffset"),
    ];
    w.original_points = w.anchor_points;
    w.original_offsets = w.anchor_offsets;
    // Absent means the parent's whole window rect (flag bit 8 unset, FUN_1400cb890).
    w.relative_to_client = flag("RelativeToClient");
    w.shown = a("Visible").is_none_or(|v| v.trim() != "0");
    w.enabled = a("Enabled").is_none_or(|v| v.trim() != "0");
    let text_id = a("TextId").unwrap_or("");
    w.text = match res.string(text_id) {
        Some(s) if !text_id.is_empty() => s.to_owned(),
        _ => a("Text").unwrap_or("").to_owned(),
    };
    w.font = a("Font").filter(|f| !f.is_empty()).unwrap_or("Default").to_owned();
    w.text_color = color("TextColor").unwrap_or(Color::WHITE);
    w.text_margin = (num("WindowTextXMargin"), num("WindowTextYMargin"));
    w.bg_color = color("BGColor").unwrap_or(Color::WHITE);
    w.sprite = a("Sprite").unwrap_or("").to_owned();
    // FUN_1400f6b10 sets a flag only from an attribute that is there, so a window without `Picture` draws no sprite.
    w.draw_sprite = flag("Picture");
    w.sprite_start = time;
    // The template's adornments with a `ResizeHandle` stand for those handles, the last one winning (0x1400c7323).
    if let Some(t) = res.templates.get(&template) {
        for ad in &t.adornments {
            if let Some(i) = ad.resize_handle {
                w.sizing_rects[i] = Some((ad.points, ad.offsets));
            }
        }
    }
    w.sounds = res.templates.sounds(a("WindowSoundTemplate"), &template);
    w.template = template;
    w.border = flag("Border");
    w.template_bg = flag("UseTemplateBG");
    w.flags = TextFlags::from_attrs(&flag);
    w.ignore_mouse = flag("IgnoreMouse");
    w.test_alpha = flag("TestAlpha");
    w.moveable = flag("Moveable");
    w.sizable = flag("Sizable");
    w.require_meta_key_to_move = flag("RequireMetaKeyToMove");
    w.no_clip = flag("NoClip");
    let int = |k: &str| a(k).and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(0);
    // PROVISIONAL: some forms give the flag a number above 1, taken as on.
    w.new_window_depth = int("NewWindowDepth") != 0;
    w.control_depth = int("NewControlDepth");
    w.escapable = flag("Escapable");
    w.interrupt_control = flag("InterruptControl");
    w.vscroll_enabled = flag("VScroll");
    w.hscroll_enabled = flag("HScroll");
    let tooltip = a("TooltipId").and_then(|id| res.string(id)).or(a("Tooltip")).unwrap_or("");
    let (tip_font, tip_color) = (a("TooltipFont").unwrap_or(""), a("TooltipColor").unwrap_or(""));
    w.tooltip = crate::tooltip::Tooltip::from_attrs(tooltip, tip_font, tip_color);
    w.tooltip_type = crate::tooltip::TooltipType::from_attr(a("TooltipType").unwrap_or(""));
    if let Some(o) = a("BGOpacity").and_then(|v| v.trim().parse().ok()) {
        w.bg_opacity = o;
    }
    // PROVISIONAL: read for every class; only buttons expose them (`Button:GetContentType`, FUN_1401316d0). A
    // `ContentId` that is not a number reads as 0.
    w.content_type = a("ContentType").unwrap_or("").to_owned();
    w.content_id = a("ContentId").and_then(|v| v.trim().parse().ok()).unwrap_or(0);
    w.events = node.events.clone();
    w.handler = handler;
    w.attrs = Arc::clone(&node.attrs);

    match class {
        // PROVISIONAL: the `ActionConfirmButton` is taken as a push button (its forms give it `Base` and
        // `ButtonType` like one); its click runs its action (`openstar-lua`'s `confirm`).
        // The ActionBarButton's class is the Button's subclass (its vtable `0x140b70780` starts with the Button's).
        "Button" | "ActionConfirmButton" | "ActionBarButton" | crate::icon_button::CLASS => {
            if class == crate::icon_button::CLASS {
                w.icon_button = Some(crate::icon_button::IconButtonData::from_form(node));
            }
            let tc = |k: &str| color(k);
            w.button = Some(ButtonData {
                base: button_base(node, &w.template, res),
                check: a("ButtonType") == Some("Check"),
                checked: false,
                radio_group: a("RadioGroup").unwrap_or("").to_owned(),
                global_radio_group: a("GlobalRadioGroup").unwrap_or("").to_owned(),
                radio_disallow_none: flag("RadioDisallowNonSelection"),
                draw_as_checkbox: flag("DrawAsCheckbox"),
                checkbox_right: flag("CheckboxRight"),
                text_colors: [
                    tc("NormalTextColor"),
                    tc("PressedTextColor"),
                    tc("FlybyTextColor"),
                    tc("PressedFlybyTextColor"),
                    tc("DisabledTextColor"),
                ],
                text_margin: (
                    a("ButtonTextXMargin").and_then(|v| v.trim().parse().ok()).unwrap_or(5.0),
                    num("ButtonTextYMargin"),
                ),
                process_right_click: flag("ProcessRightClick"),
                attached: None,
            });
        }
        crate::color_picker::CLASS => {
            w.color_picker = Some(Box::new(crate::color_picker::ColorPickerData::from_form(node)));
        }
        "EditBox" => {
            let prompt_id = a("PromptTextId").unwrap_or("");
            w.edit = Some(EditData {
                password: flag("Password"),
                max_len: a("MaxTextLength")
                    .and_then(|v| v.trim().parse().ok())
                    .filter(|&n: &usize| n > 0),
                prompt: res
                    .string(prompt_id)
                    .map(str::to_owned)
                    .or_else(|| a("Prompt").map(str::to_owned))
                    .unwrap_or_default(),
                prompt_color: color("PromptColor").unwrap_or(PROMPT_COLOR),
                prompt_font: a("PromptFont").unwrap_or("").to_owned(),
                read_only: flag("ReadOnly"),
                multi_line: flag("MultiLine"),
                default_target: flag("DefaultTarget"),
                clear_on_escape: flag("ClearOnEscape"),
                keep_history: flag("KeepStringList"),
                history: Vec::new(),
                recalled: None,
                links: Vec::new(),
                cash_owner: None,
                cursor: w.text.chars().count(),
                reveal_caret: false,
                anchor: w.text.chars().count(),
            });
        }
        "BagWindow" => w.bag = Some(crate::bag::BagData::from_node(node, |v| res.colors.resolve(v))),
        "ItemSlotWindow" => w.item_slot = Some(crate::item_slot::ItemSlotData::from_node(node)),
        "ZoneMapWindow" => w.zone_map = Some(crate::zone_map::ZoneMapData::new()),
        "MiniMapWindow" => w.mini_map = Some(Box::new(crate::mini_map::MiniMapData::from_attrs(|k| a(k)))),
        "MatrixWindow" => w.matrix = Some(Box::default()),
        "BinkWindow" => w.movie = Some(crate::movie::MovieData::from_attrs(|k| a(k))),
        "CostumeWindow" => w.costume = Some(crate::costume::CostumeData::from_attrs(|k| a(k))),
        "TabWindow" => w.tabs = Some(crate::tab::TabData::from_attrs(|k| a(k))),
        "MLWindow" => {
            w.ml_source = w.text.clone();
            w.ml = Some(crate::aml::parse(&w.text));
        }
        "ProgressBar" => {
            w.progress = Some(Box::new(crate::progress::ProgressData::from_attrs(|k| a(k), color("BarColor"))));
        }
        "CashWindow" | "CashInput" => {
            w.cash = Some(CashData {
                slots: Default::default(),
                skip_zeroes: flag("SkipZeroes") || flag("SkipZeros"),
                coins: Default::default(),
                parts: Vec::new(),
            });
        }
        "GridWindow" => {
            // FUN_140163d90.
            let cell_bg = a("CellBGBase").filter(|b| !b.is_empty());
            // With a CellBGBase every colour starts white (0x140b7b6f0); without, the skin is WhiteFill on
            // black (0x140b7b610) and the selection blue (0x140b7b6c0, **PROVISIONAL**: read as RGBA bytes).
            let (mut bg, mut text) = ([Color::WHITE; 5], [Color::WHITE; 5]);
            if cell_bg.is_none() {
                bg = [Color::BLACK; 5];
                bg[ButtonState::Pressed as usize] = Color::rgba(0.0, 0.0, 1.0, 1.0);
                bg[ButtonState::PressedFlyby as usize] = Color::rgba(0.0, 0.0, 1.0, 1.0);
            }
            for (i, state) in ["Normal", "Selected", "NormalFocus", "SelectedFocus", "Disabled"].iter().enumerate() {
                if let Some(c) = color(&format!("CellBG{state}Color")) {
                    bg[i] = c;
                }
                if let Some(c) = color(&format!("Text{state}Color")) {
                    text[i] = c;
                }
            }
            let int = |k: &str, d: f32| a(k).and_then(|v| v.trim().parse::<i32>().ok()).map_or(d, |v| v as f32);
            let defaults = GridData::default();
            w.grid = Some(GridData {
                columns: node
                    .columns
                    .iter()
                    .map(|c| {
                        let ca = |k: &str| c.get(k).map(String::as_str);
                        let text_id = ca("TextId").unwrap_or("");
                        let title = res
                            .string(text_id)
                            .map(str::to_owned)
                            .or_else(|| c.get("Name").cloned())
                            .unwrap_or_default();
                        let n = |k: &str, d: f32| ca(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d);
                        let cflag = |k: &str| ca(k).is_some_and(|v| v.trim() == "1");
                        GridColumn {
                            width: n("Width", 100.0),
                            min_width: n("MinWidth", 0.0),
                            max_width: n("MaxWidth", f32::MAX),
                            merge_left: cflag("MergeLeft"),
                            text_color: ca("TextColor").and_then(|v| res.colors.resolve(v)),
                            image: ca("Image").unwrap_or("").to_owned(),
                            flags: TextFlags::from_attrs(&cflag),
                            ..GridColumn::new(title, 0.0)
                        }
                    })
                    .collect(),
                row_height: int("RowHeight", defaults.row_height),
                header_height: int("HeaderHeight", defaults.header_height),
                multi_column: flag("MultiColumn"),
                header_row: flag("HeaderRow"),
                variable_height: flag("VariableHeight"),
                select_whole_row: flag("SelectWholeRow"),
                multi_select: flag("MultiSelect"),
                focus_on_mouse_over: flag("FocusOnMouseOver"),
                header_font: a("HeaderFont").filter(|f| !f.is_empty()).unwrap_or(&w.font).to_owned(),
                header_bg: a("HeaderBG").unwrap_or("").to_owned(),
                cell_bg: cell_bg.unwrap_or("WhiteFill").to_owned(),
                cell_bg_colors: bg,
                text_colors: text,
                horz_row_margin: int("HorzRowMargin", 0.0),
                horz_cell_margin: int("HorzCellMargin", 0.0),
                vert_row_margin: int("VertRowMargin", 0.0),
                image_text_spacing: int("ImageTextSpacing", defaults.image_text_spacing),
                ..defaults
            });
        }
        "SliderBar" => {
            // FUN_140175fc0: the skins start from the template's HScroll
            // buttons (FUN_140174660), and an attribute, even an empty one,
            // replaces them.
            let tpl = res.templates.get(a("Template").unwrap_or(""));
            let skin = |k: &str, from: Option<&String>| {
                a(k).map(str::to_owned).or(from.cloned()).unwrap_or_default()
            };
            let mut s = SliderData {
                min: a("Min").and_then(|v| v.trim().parse().ok()).unwrap_or(0.0),
                max: a("Max").and_then(|v| v.trim().parse().ok()).unwrap_or(100.0),
                discrete_ticks: flag("DiscreteTicks"),
                draw_ticks: flag("DrawTicks"),
                instant_mouse_react: flag("InstantMouseReact"),
                use_buttons: flag("UseButtons"),
                left_cap: skin("LeftCap", None),
                right_cap: skin("RightCap", None),
                middle: skin("Middle", None),
                thumb: skin("Thumb", tpl.and_then(|t| t.hscroll.thumb.as_ref())),
                dec_button: skin("DecButton", tpl.and_then(|t| t.hscroll.dec.as_ref())),
                inc_button: skin("IncButton", tpl.and_then(|t| t.hscroll.inc.as_ref())),
                ..SliderData::default()
            };
            if let Some(t) = a("Tick") {
                s.tick_sprite = t.to_owned();
            }
            if let Some(t) = a("TickAmount").and_then(|v| v.trim().parse::<f64>().ok()) {
                // A TickAmount of 0 or less warns and becomes 1.
                s.tick = if t > 0.0 { t } else { 1.0 };
            }
            s.set_value(a("InitialValue").and_then(|v| v.trim().parse().ok()).unwrap_or(0.0));
            w.slider = Some(s);
        }
        "Spinner" => {
            let skin = res.templates.get(a("Template").unwrap_or("")).map(|t| &t.vscroll);
            let sprite = |s: Option<&String>| s.cloned().unwrap_or_default();
            let limit = |k: &str, default| a(k).and_then(|v| v.trim().parse().ok()).unwrap_or(default);
            let mut s = crate::spinner::SpinnerData {
                up: sprite(skin.and_then(|s| s.dec.as_ref())),
                down: sprite(skin.and_then(|s| s.inc.as_ref())),
                ..Default::default()
            };
            s.set_min_max(limit("Min", 0.0), limit("Max", 100.0));
            w.spinner = Some(s);
        }
        _ => {}
    }

    for p in &node.pixies {
        let pa = |k: &str| p.get(k).map(String::as_str);
        let pn = |k: &str| pa(k).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(0.0);
        // A pixie with a `ResizeHandle` stands for that sizing handle, as a template's adornment does: an entry of
        // the window's handles (`+0x138`) is an adornment or, without one, a second object (`FUN_1400df5a0`), which
        // the stock MiniMap form shows to be a pixie (its `ResizeHandle="7"` pixie lies under its resize art).
        // **PROVISIONAL**: where the form's pixies fill it is not read.
        if let Some(i) = pa("ResizeHandle").and_then(|v| v.trim().parse::<usize>().ok()).filter(|&i| i <= 7) {
            let edge = |e: &str, k: &str| pn(&format!("{e}Anchor{k}"));
            w.sizing_rects[i] =
                Some((["L", "T", "R", "B"].map(|e| edge(e, "Point")), ["L", "T", "R", "B"].map(|e| edge(e, "Offset"))));
        }
        let text_id = pa("TextId").unwrap_or("");
        let pixie = Pixie {
            id: 0,
            points: [
                pn("LAnchorPoint"),
                pn("TAnchorPoint"),
                pn("RAnchorPoint"),
                pn("BAnchorPoint"),
            ],
            offsets: [
                pn("LAnchorOffset"),
                pn("TAnchorOffset"),
                pn("RAnchorOffset"),
                pn("BAnchorOffset"),
            ],
            sprite: pa("Sprite").unwrap_or("").to_owned(),
            bg_color: pa("BGColor")
                .and_then(|v| res.colors.resolve(v))
                .unwrap_or(Color::WHITE),
            rotation: pn("Rotation").to_radians(),
            line: None,
            text: res
                .string(text_id)
                .filter(|_| !text_id.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| pa("Text").unwrap_or("").to_owned()),
            font: pa("Font").unwrap_or("Default").to_owned(),
            text_color: pa("TextColor")
                .and_then(|v| res.colors.resolve(v))
                .unwrap_or(Color::WHITE),
            flags: TextFlags::from_attrs(&|k| pa(k).is_some_and(|v| v.trim() == "1")),
        };
        w.add_pixie(pixie);
    }
    w.refresh_auto_fade();
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormDoc;

    const LOGIN: &str = r#"<Forms>
    <Form Class="Window" Name="VersionString" LAnchorPoint="0" LAnchorOffset="0" TAnchorPoint="0" TAnchorOffset="22" RAnchorPoint="1" RAnchorOffset="-10" BAnchorPoint="0" BAnchorOffset="45" Text="v1" DT_RIGHT="1" IgnoreMouse="1"/>
    <Form Class="Window" Name="Container" LAnchorPoint="0" LAnchorOffset="10" TAnchorPoint="0" TAnchorOffset="10" RAnchorPoint="0" RAnchorOffset="410" BAnchorPoint="0" BAnchorOffset="87" Visible="1">
        <Control Class="Window" Name="Frame" LAnchorPoint="0" LAnchorOffset="2" TAnchorPoint="0" TAnchorOffset="2" RAnchorPoint="1" RAnchorOffset="-2" BAnchorPoint="1" BAnchorOffset="-2">
            <Control Class="MLWindow" Name="RealmMessage" LAnchorPoint="0" LAnchorOffset="5" RAnchorPoint="1" RAnchorOffset="-5"/>
        </Control>
    </Form>
</Forms>"#;

    #[test]
    fn anchors_resolve_against_parent() {
        let res = UiResources::empty();
        let doc = FormDoc::parse(LOGIN).unwrap();
        let mut tree = WindowTree::new(&["Top", "Login"]);
        tree.set_screen_size(1000.0, 800.0);
        let v = tree.create_form(&doc.form("VersionString").unwrap(), Parent::Default, None, &res);
        let c = tree.create_form(&doc.form("Container").unwrap(), Parent::Default, Some(7), &res);
        tree.layout(&res);
        assert_eq!(tree.get(v).unwrap().rect, Rect::new(0.0, 22.0, 990.0, 45.0));
        assert_eq!(tree.stratum_of(v), Some("Login"));
        let m = tree.find_child(c, "RealmMessage").unwrap();
        assert_eq!(tree.get(m).unwrap().class, "MLWindow");
        assert_eq!(tree.get(m).unwrap().handler, Some(7));
        let frame = tree.find_child(c, "Frame").unwrap();
        assert_eq!(tree.get(frame).unwrap().rect, Rect::new(12.0, 12.0, 408.0, 85.0));
        assert_eq!(tree.get(m).unwrap().rect, Rect::new(17.0, 12.0, 403.0, 12.0));
        assert!(tree.find_child(c, "Container").is_none());
    }

    #[test]
    fn a_world_anchor_carries_the_window_and_orders_its_stratum() {
        let res = UiResources::empty();
        let doc = FormDoc::parse(LOGIN).unwrap();
        let mut tree = WindowTree::new(&["Hud"]);
        tree.set_screen_size(1000.0, 800.0);
        let ids: Vec<WindowId> = (0..3)
            .map(|_| tree.create_form(&doc.form("Container").unwrap(), Parent::Default, None, &res))
            .collect();
        tree.layout(&res);
        tree.set_world_anchor(ids[0], [300.0, 200.0, 0.2]);
        tree.set_world_anchor(ids[1], [500.0, 100.0, 0.9]);
        // The edges are the offsets from the point, and the children go along.
        assert_eq!(tree.rect(ids[0], &res), Rect::new(310.0, 210.0, 710.0, 287.0));
        let frame = tree.find_child(ids[0], "Frame").unwrap();
        assert_eq!(tree.rect(frame, &res), Rect::new(312.0, 212.0, 708.0, 285.0));
        // Hidden, it is placed when it is shown.
        tree.get_mut(ids[0]).unwrap().shown = false;
        tree.set_world_anchor(ids[0], [0.0, 0.0, 0.2]);
        tree.get_mut(ids[0]).unwrap().shown = true;
        assert_eq!(tree.rect(ids[0], &res), Rect::new(10.0, 10.0, 410.0, 87.0));
        // Farthest first; the one that hangs from nothing is in front.
        tree.sort_by_depth("Hud");
        assert_eq!(tree.roots(), [ids[1], ids[0], ids[2]]);
    }

    /// The Options screen's left column (OptionsForms.xml): `ConfigureList`
    /// starts at the bottom edge of `OptionsList`, which publishes it as the
    /// anchor `OptionsListBtm`. The dependent comes first in the form.
    const NAMED_ANCHORS: &str = r#"<Forms>
    <Form Class="Window" Name="Dialog" LAnchorPoint="0" LAnchorOffset="100" TAnchorPoint="0" TAnchorOffset="50" RAnchorPoint="0" RAnchorOffset="600" BAnchorPoint="0" BAnchorOffset="550">
        <Control Class="Window" Name="ConfigureList" LAnchorPoint="0" LAnchorOffset="3" TAnchorPoint="OptionsListBtm" TAnchorOffset="4" RAnchorPoint="0" RAnchorOffset="227" BAnchorPoint="1" BAnchorOffset="-160"/>
        <Control Class="Window" Name="OptionsList" LAnchorPoint="0" LAnchorOffset="-2" TAnchorPoint="0" TAnchorOffset="69" RAnchorPoint="0" RAnchorOffset="228" BAnchorPoint="0" BAnchorOffset="326" BottomEdgeControlsAnchor="OptionsListBtm"/>
    </Form>
</Forms>"#;

    #[test]
    fn anchor_points_parse_numbers_and_names() {
        assert_eq!(parse_anchor_point("0.5"), (0.5, None));
        assert_eq!(parse_anchor_point("-1"), (-1.0, None));
        assert_eq!(parse_anchor_point(".25"), (0.25, None));
        assert_eq!(parse_anchor_point(""), (0.0, None));
        assert_eq!(parse_anchor_point("SELF"), (0.0, None));
        assert_eq!(parse_anchor_point("OptionsListBtm"), (0.0, Some("OptionsListBtm".to_owned())));
    }

    #[test]
    fn named_anchors_follow_their_controlling_edge() {
        let res = UiResources::empty();
        let doc = FormDoc::parse(NAMED_ANCHORS).unwrap();
        let mut tree = WindowTree::default();
        tree.set_screen_size(1000.0, 800.0);
        let d = tree.create_form(&doc.form("Dialog").unwrap(), Parent::Default, None, &res);
        let list = tree.find_child(d, "OptionsList").unwrap();
        let conf = tree.find_child(d, "ConfigureList").unwrap();
        tree.layout(&res);
        assert_eq!(tree.get(list).unwrap().rect, Rect::new(98.0, 119.0, 328.0, 376.0));
        // The top is OptionsList's bottom (326 in the dialog) plus its own offset.
        assert_eq!(tree.get(conf).unwrap().rect, Rect::new(103.0, 380.0, 327.0, 390.0));
        assert_eq!(tree.get(conf).unwrap().anchor_points[1], 0.0);

        // Moving the controller leaves the follower's rect until the next frame, or their parent is placed again.
        tree.get_mut(list).unwrap().anchor_offsets[3] = 200.0;
        tree.layout(&res);
        assert_eq!(tree.get(conf).unwrap().rect.top, 380.0);
        tree.layout_followers(&res);
        assert_eq!(tree.get(conf).unwrap().rect.top, 50.0 + 200.0 + 4.0);
        tree.get_mut(list).unwrap().anchor_offsets[3] = 210.0;
        tree.layout(&res);
        tree.get_mut(d).unwrap(); // queues the dialog
        tree.layout(&res);
        assert_eq!(tree.get(conf).unwrap().rect.top, 50.0 + 210.0 + 4.0);

        // With the controller gone the anchor sits at 0 in the dialog.
        tree.destroy(list);
        tree.mark_dirty();
        tree.layout(&res);
        assert_eq!(tree.get(conf).unwrap().rect.top, 54.0);
    }

    #[test]
    fn find_child_names_and_paths() {
        let res = UiResources::empty();
        let doc = FormDoc::parse(LOGIN).unwrap();
        let mut tree = WindowTree::new(&["Top", "Login"]);
        let c = tree.create_form(&doc.form("Container").unwrap(), Parent::Default, None, &res);
        let frame = tree.find_child(c, "Frame").unwrap();
        let m = tree.find_child(c, "RealmMessage").unwrap();
        // A name: the window itself first, then its descendants.
        assert_eq!(tree.find_window(c, "Container"), Some(c));
        assert_eq!(tree.find_window(c, "RealmMessage"), Some(m));
        assert_eq!(tree.find_window(c, "Nope"), None);
        // A path: direct children only, a missing segment skipped, the last one required.
        assert_eq!(tree.find_path(c, "Frame:RealmMessage"), Some(m));
        assert_eq!(tree.find_path(c, "Frame:Gone:Missing:RealmMessage"), Some(m));
        assert_eq!(tree.find_path(c, "Gone:Frame"), Some(frame));
        assert_eq!(tree.find_path(c, "Frame:Missing"), None);
        assert_eq!(tree.find_path(c, "RealmMessage:"), None);
        assert_eq!(tree.find_path(c, ":RealmMessage"), None);
    }

    #[test]
    fn destroy_invalidates_ids_and_reuses_slots() {
        let res = UiResources::empty();
        let doc = FormDoc::parse(LOGIN).unwrap();
        let mut tree = WindowTree::default();
        let c = tree.create_form(&doc.form("Container").unwrap(), Parent::Default, None, &res);
        let m = tree.find_child(c, "RealmMessage").unwrap();
        let gone = tree.destroy(c);
        assert_eq!(gone.len(), 3);
        assert_eq!(*gone.last().unwrap(), c);
        assert!(!tree.contains(m) && !tree.contains(c));
        let again = tree.create_form(&doc.form("VersionString").unwrap(), Parent::Default, None, &res);
        assert_ne!(again, c, "a reused slot gets a new generation");
        assert!(tree.get(c).is_none());
        assert_eq!(tree.len(), 1);
    }

    #[test]
    fn visibility_follows_ancestors() {
        let res = UiResources::empty();
        let doc = FormDoc::parse(LOGIN).unwrap();
        let mut tree = WindowTree::default();
        let c = tree.create_form(&doc.form("Container").unwrap(), Parent::Default, None, &res);
        let m = tree.find_child(c, "RealmMessage").unwrap();
        assert!(tree.is_visible(m));
        tree.get_mut(c).unwrap().shown = false;
        assert!(!tree.is_visible(m));
        assert!(tree.is_ancestor(c, m));
        assert_eq!(tree.root_of(m), c);
    }

    #[test]
    fn send_child_to_bottom_moves_it_last() {
        let mut tree = WindowTree::default();
        let list = tree.insert(Window::new("Window", "List"), Parent::Default);
        let kids: Vec<_> = (0..3).map(|_| tree.insert(Window::new("Window", "Item"), Parent::Window(list))).collect();
        let other = tree.insert(Window::new("Window", "Other"), Parent::Default);
        tree.send_child_to_bottom(list, kids[0]);
        assert_eq!(tree.get(list).unwrap().children, [kids[1], kids[2], kids[0]]);
        // Not its child: nothing moves.
        tree.send_child_to_bottom(other, kids[1]);
        assert_eq!(tree.get(list).unwrap().children, [kids[1], kids[2], kids[0]]);
    }

    #[test]
    fn arrange_vert_stacks_children() {
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.set_screen_size(100.0, 100.0);
        let mut list = Window::new("Window", "List");
        list.anchor_points = [0.0, 0.0, 1.0, 1.0];
        let list = tree.insert(list, Parent::Default);
        for h in [10.0, 20.0, 30.0] {
            let mut item = Window::new("Window", "Item");
            item.anchor_points = [0.0, 0.0, 1.0, 0.0];
            item.anchor_offsets = [0.0, 0.0, 0.0, h];
            tree.insert(item, Parent::Window(list));
        }
        assert_eq!(tree.arrange_vert(list, 0, &res), 60.0);
        let tops: Vec<f32> = tree.get(list).unwrap().children.iter().map(|c| tree.get(*c).unwrap().rect.top).collect();
        assert_eq!(tops, [0.0, 10.0, 30.0]);
        tree.arrange_vert(list, 2, &res);
        let first = tree.get(list).unwrap().children[0];
        assert_eq!(tree.get(first).unwrap().rect.top, 40.0);
    }

    #[test]
    fn incremental_layout_matches_a_full_one() {
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.set_screen_size(200.0, 100.0);
        let mut list = Window::new("Window", "List");
        list.anchor_points = [0.0, 0.0, 0.5, 1.0];
        list.vscroll_enabled = true;
        let list = tree.insert(list, Parent::Default);
        let mut other = Window::new("Window", "Other");
        other.anchor_points = [0.5, 0.0, 1.0, 1.0];
        let other = tree.insert(other, Parent::Default);
        let mut items = Vec::new();
        for _ in 0..4 {
            let mut item = Window::new("Window", "Item");
            item.anchor_points = [0.0, 0.0, 1.0, 0.0];
            item.anchor_offsets = [0.0, 0.0, 0.0, 40.0];
            let item = tree.insert(item, Parent::Window(list));
            let mut leaf = Window::new("Window", "Leaf");
            leaf.anchor_points = [0.0, 0.0, 1.0, 1.0];
            leaf.anchor_offsets = [2.0, 2.0, -2.0, -2.0];
            tree.insert(leaf, Parent::Window(item));
            items.push(item);
        }
        tree.arrange_vert(list, 0, &res);
        tree.get_mut(list).unwrap().vscroll = 60.0;
        tree.layout(&res);
        let snapshot = |tree: &WindowTree| -> Vec<(Rect, Rect, ScrollBar, f32)> {
            tree.slots
                .iter()
                .filter_map(|s| s.window.as_deref())
                .map(|w| (w.rect, w.client, w.vbar, w.vscroll))
                .collect()
        };
        // Grow an item, hide another, move a leaf, destroy one: the list's
        // extent shrinks and its scroll position is clamped.
        tree.get_mut(items[0]).unwrap().anchor_offsets[3] = 10.0;
        tree.get_mut(items[3]).unwrap().shown = false;
        let leaf = tree.get(items[1]).unwrap().children[0];
        tree.get_mut(leaf).unwrap().anchor_offsets = [5.0, 5.0, -5.0, -5.0];
        tree.destroy(items[2]);
        tree.get_mut(other).unwrap().anchor_offsets[1] = 7.0;
        tree.layout(&res);
        let incremental = snapshot(&tree);
        tree.mark_dirty();
        tree.layout(&res);
        assert_eq!(incremental, snapshot(&tree));
        // 160 pixels of items, 80 of them left in a list 100 high.
        assert_eq!((tree.get(list).unwrap().vbar.range, tree.get(list).unwrap().vscroll), (0, 0.0));
    }

    /// FUN_1400cb890: the parent's client rect with `RelativeToClient`, else its whole rect. A window without a
    /// `Template` has its parent's, a top-level one `Default`.
    #[test]
    fn edges_are_cut_to_whole_pixels_of_the_parent() {
        let doc = crate::form::FormDoc::parse(
            r#"<Forms><Form Name="F" LAnchorOffset="10" RAnchorOffset="858" BAnchorOffset="50">
                <Control Name="Tab" LAnchorPoint="0.33" RAnchorPoint="0.66" BAnchorPoint="1"/>
            </Form></Forms>"#,
        )
        .unwrap();
        let res = UiResources::empty();
        let mut tree = WindowTree::default();
        tree.set_screen_size(1920.0, 1080.0);
        let form = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        tree.layout(&res);
        let tab = tree.find_child(form, "Tab").unwrap();
        // 279.84 and 559.68 of 848.
        let r = tree.get(tab).unwrap().rect;
        assert_eq!([r.left, r.right, r.width()], [289.0, 569.0, 280.0]);
    }

    #[test]
    fn client_relative_anchors_and_inherited_templates() {
        let mut res = UiResources::empty();
        let margins = r#"UseMargins="1" LeftMargin="10" TopMargin="20" RightMargin="30" BottomMargin="40""#;
        res.templates.load_xml(&format!(r#"<WindowTemplates><WindowTemplate Name="M" {margins}/></WindowTemplates>"#)).unwrap();
        let doc = FormDoc::parse(
            r#"<Forms><Form Name="P" Template="M" Border="1" RAnchorOffset="200" BAnchorOffset="200">
                <Control Name="Inside" RelativeToClient="1" RAnchorPoint="1" BAnchorPoint="1"/>
                <Control Name="Whole" RAnchorPoint="1" BAnchorPoint="1"/>
            </Form><Form Name="Bare"/></Forms>"#,
        )
        .unwrap();
        let mut tree = WindowTree::default();
        let p = tree.create_form(&doc.forms[0], Parent::Default, None, &res);
        let bare = tree.create_form(&doc.forms[1], Parent::Default, None, &res);
        tree.layout(&res);
        let child = |name: &str| tree.get(tree.find_child(p, name).unwrap()).unwrap();
        assert_eq!(child("Inside").rect, Rect::new(10.0, 20.0, 170.0, 160.0));
        assert_eq!(child("Whole").rect, Rect::new(0.0, 0.0, 200.0, 200.0));
        assert_eq!(child("Whole").template, "M");
        assert_eq!(tree.get(bare).unwrap().template, "Default");
    }
}
