//! The WildStar UI window system: a retained tree of windows built from the
//! client's form XML, laid out by anchors, drawn from sprite sheets and
//! TrueType fonts, and driven by mouse/keyboard input.
//!
//! This is the engine behind `Apollo.LoadForm`, `XmlDoc` and the `Window`
//! methods (see `docs/LUA_API.md`). Like `protocol` and `vfs` it has no GPU,
//! networking or Lua dependency: the script host (`openstar-lua`) calls into
//! the tree and dispatches its [`UiEvent`]s, and the client renders the
//! [`DrawList`] it produces.
//!
//! - [`form`]: `<Forms>` documents.
//! - [`sprite`], [`color`], [`font`], [`template`]: the shared UI data,
//!   bundled in [`UiResources`].
//! - [`tree`]: windows, strata, layout; [`slider`]: the SliderBar class; [`spinner`]: the Spinner;
//!   [`grid`]: the Grid class; [`scroll`]: scroll bars; [`bag`]: the BagWindow class;
//!   [`item_slot`]: the ItemSlotWindow class; [`progress`]: the ProgressBar class;
//!   [`buff`]: a BuffContainerWindow's icons;
//!   [`zone_map`]: the ZoneMapWindow class; [`matrix`]: the MatrixWindow class;
//!   [`costume`]: the CostumeWindow class; [`movie`]: the Movie class;
//!   [`input`]: events; [`drag`]: drag and drop;
//!   [`step`]: a controller's D-pad going from control to control;
//!   [`tooltip`]: tooltips; [`render`]: drawing.

pub mod alpha;
pub mod aml;
pub mod bag;
pub mod buff;
mod builtin_colors;
pub mod cash_input;
pub mod color;
pub mod color_picker;
pub mod costume;
pub mod cursor;
pub mod draw;
pub mod drag;
pub mod edit_links;
pub mod fade;
pub mod font;
pub mod form;
pub mod geom;
pub mod glyph;
pub mod grid;
pub mod icon_button;
pub mod input;
pub mod item_slot;
pub mod matrix;
pub mod mini_map;
pub mod movie;
pub mod progress;
pub mod render;
pub mod resources;
pub mod scale;
pub mod scroll;
pub mod slider;
pub mod spinner;
pub mod sprite;
pub mod step;
pub mod tab;
pub mod template;
pub mod tooltip;
pub mod tree;
pub mod window_move;
pub mod zone_map;

pub use bag::{BagAction, BagCell, BagData, BagItem};
pub use color::{Color, ColorTable};
pub use costume::{CostumeData, CostumeFace, CostumeItem, CostumeLook, CostumeSource, PreviewDraw, PreviewId, Spin};
pub use drag::{AbilityAction, DragAction, DragDrop, DragResult};
pub use draw::{DrawList, PreviewMask, Quad, TexRef};
pub use form::{FormDoc, FormNode};
pub use geom::Rect;
pub use input::{Key, MouseButton, ShortcutSignal};
pub use item_slot::ItemSlotData;
pub use matrix::{MatrixData, MatrixEvent, MatrixLink, MatrixNode, MatrixSector};
pub use buff::BuffIcon;
pub use progress::ProgressData;
pub use movie::{MovieData, MovieId, MoviePicture, MovieStart, MovieState};
pub use resources::{UiFiles, UiResources};
pub use scale::DisplaySize;
pub use tooltip::{NavAnchor, TooltipDoc, TooltipType};
pub use tree::{EventArg, Parent, Transition, UiEvent, Window, WindowId, WindowTree};
