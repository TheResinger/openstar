//! The `MatrixWindow`'s hex graph: the Primal Matrix's nodes, the links between them and the sectors they ring, laid
//! out and drawn as the class's paint `FUN_1406e3490` does (vtable `0x140b720d0`; `spec/rules/matrix-window.md`).
//!
//! What the graph holds comes from `openstar-lua` (`primal_matrix.rs`) each frame. Everything is placed in graph space,
//! hex (0, 0) at the origin, and drawn through the window's zoom and pan.
//!
//! **PROVISIONAL** (the constructor `FUN_1406dfad0` and the input handlers are not read):
//! - The sprites are the ones the stock `PrimalMatrix` sheet names for each part.
//! - At zoom 1 and no pan the origin is the middle of the window, where the real client shows it.
//! - The picture behind the graph (window `+0xee8`) is not drawn, nor the growing of a link or path that has just
//!   been lit: they show lit at once.
//! - The node under the mouse is drawn in its flyby state; no node is pressed or focused.

use crate::color::Color;
use crate::draw::{DrawList, Transform};
use crate::font::TextStyle;
use crate::geom::Rect;
use crate::render::{draw_sprite, draw_text};
use crate::resources::UiResources;
use crate::sprite::ButtonState;
use crate::tree::{TextFlags, Window, WindowId, WindowTree};

/// A hex's half width, `DAT_140c4b068`: its side.
const SIDE: f32 = 64.0;
/// A hex's half height, `SIDE * sqrt(3) / 2`.
const HALF_HEIGHT: f32 = 55.425_62;
/// Half the width and height of a node's box, a hex of side 62. **PROVISIONAL**: measured on the real client (its nodes
/// are 0.97 of a full hex, within 0.01); the box is set in the node record's constructor (`FUN_1406df690`), not read.
const NODE: (f32, f32) = (62.0, 53.693_57);
/// Half the width and height of a sector's picture, three hexes each way.
const SECTOR: (f32, f32) = (3.0 * SIDE, 166.276_86);
/// Half the side of a node's reward icon.
const ICON: f32 = 20.0;
/// Half a link's thickness. **PROVISIONAL**: the height of the link sprites; the client's is a tunable
/// (`DAT_140c53cb0`).
const LINK: f32 = 9.0;
/// The zoom from which the ranks are written. **PROVISIONAL**: a tunable (`DAT_140c53c50`), not read.
const RANK_ZOOM: f32 = 0.5;
/// The rank's font (window `+0x7a8`) and its colours: at the maximum rank (`DAT_140c53ff0`), when the next rank costs
/// too much (`DAT_140c53f30`) and otherwise (`DAT_140c53e70`). **PROVISIONAL**, none of them read.
const RANK_FONT: &str = "CRB_Interface9_O";
const RANK_FULL: Color = Color::rgba(0.4, 1.0, 0.4, 1.0);
const RANK_TOO_DEAR: Color = Color::rgba(1.0, 0.3, 0.3, 1.0);
const RANK: Color = Color::WHITE;

const SECTOR_SPRITES: [&str; 3] =
    ["PrimalMatrix:Sector_Base_Locked", "PrimalMatrix:Sector_Base_Unlocked", "PrimalMatrix:Sector_Base_Completed"];
const PENDING_SPRITES: [&str; 5] = [
    "PrimalMatrix:Node_Red_Pending",
    "PrimalMatrix:Node_Green_Pending",
    "PrimalMatrix:Node_Blue_Pending",
    "PrimalMatrix:Node_Purple_Pending",
    "PrimalMatrix:Node_Prismatic_Pending",
];
/// By [`MatrixPath::side`].
const PATH_SPRITES: [&str; 6] = [
    "PrimalMatrix:Connector_SectorTopRight_Active",
    "PrimalMatrix:Connector_SectorWideRight_Active",
    "PrimalMatrix:Connector_SectorBottomRight_Active",
    "PrimalMatrix:Connector_SectorBottomLeft_Active",
    "PrimalMatrix:Connector_SectorWideLeft_Active",
    "PrimalMatrix:Connector_SectorTopLeft_Active",
];

/// A node (window `+0x998`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatrixNode {
    /// Its `PrimalMatrixNode.tbl` id.
    pub id: u32,
    /// Its hex column and row.
    pub hex: (i32, i32),
    /// `CodeEnumPrimalMatrixNodeVisualType` (`+0x1e8`).
    pub visual: u32,
    /// `CodeEnumPrimalMatrixNodeState` (`+0x40`).
    pub state: u32,
    /// The rank in the window (`+0x44`), the saved one and the highest.
    pub rank: u32,
    pub saved: u32,
    pub max: u32,
    /// Its next rank costs more than the player holds.
    pub too_dear: bool,
    /// The reward's icon (`+0x1f0`), empty for none.
    pub icon: String,
}

/// A line between two nodes (window `+0xa08`), by their index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatrixLink {
    pub from: usize,
    pub to: usize,
    pub lit: bool,
}

/// A stretch of a sector's ring between two of its nodes, by their index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatrixPath {
    pub from: usize,
    pub to: usize,
    /// Which of the six (`+0x14`): 0 from the top node to the upper right one, on clockwise.
    pub side: usize,
    pub lit: bool,
}

/// A sector (window `+0x9f8`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatrixSector {
    pub hex: (i32, i32),
    /// 0 locked, 1 unlocked, 2 completed (`+0x40`).
    pub state: u32,
    pub paths: Vec<MatrixPath>,
}

/// A `MatrixWindow`'s graph and view.
#[derive(Debug, Clone, PartialEq)]
pub struct MatrixData {
    /// `+0x470`.
    pub zoom: f32,
    /// The view's shift in pixels.
    pub pan: (f32, f32),
    /// `SetNodeButtonTemplate`'s button for each visual type and state.
    pub buttons: [[String; 4]; 5],
    pub nodes: Vec<MatrixNode>,
    pub links: Vec<MatrixLink>,
    pub sectors: Vec<MatrixSector>,
    /// The nodes `HighlightRewardNodes` marks (`+0xa68`), by index.
    pub highlighted: Vec<usize>,
    /// The windows `AttachWindowToNode` keeps at a node, by its id.
    pub attached: Vec<(u32, WindowId)>,
}

impl Default for MatrixData {
    fn default() -> Self {
        MatrixData {
            zoom: 1.0,
            pan: (0.0, 0.0),
            buttons: Default::default(),
            nodes: Vec::new(),
            links: Vec::new(),
            sectors: Vec::new(),
            highlighted: Vec::new(),
            attached: Vec::new(),
        }
    }
}

/// The centre of hex (`x`, `y`) in graph space: flat-topped hexes, the columns 96 apart and each half a hex lower.
pub fn hex_centre((x, y): (i32, i32)) -> (f32, f32) {
    (1.5 * SIDE * x as f32, 2.0 * HALF_HEIGHT * (y as f32 + x as f32 / 2.0))
}

/// The hex a point of graph space is in.
pub fn hex_at((px, py): (f32, f32)) -> (i32, i32) {
    let x = px / (1.5 * SIDE);
    let y = py / (2.0 * HALF_HEIGHT) - x / 2.0;
    // The three hex axes add up to 0: round each, then work the one furthest off out from the other two.
    let z = -x - y;
    let (rx, ry, rz) = (x.round(), y.round(), z.round());
    let (dx, dy, dz) = ((rx - x).abs(), (ry - y).abs(), (rz - z).abs());
    if dx > dy && dx > dz {
        ((-ry - rz) as i32, ry as i32)
    } else if dy > dz {
        (rx as i32, (-rx - rz) as i32)
    } else {
        (rx as i32, ry as i32)
    }
}

/// `half` to each side of `(x, y)`.
fn around((x, y): (f32, f32), half: (f32, f32)) -> Rect {
    Rect::new(x - half.0, y - half.1, x + half.0, y + half.1)
}

/// The box of the node at `hex` in graph space (node `+0x20..+0x34`).
pub fn node_rect(hex: (i32, i32)) -> Rect {
    around(hex_centre(hex), NODE)
}

/// Where a sector's path between the nodes at `a` and `b` is drawn, by its side.
pub fn path_rect(side: usize, a: (i32, i32), b: (i32, i32)) -> Rect {
    let ((ax, ay), (bx, by)) = (hex_centre(a), hex_centre(b));
    let (a, b) = (node_rect(a), node_rect(b));
    match side {
        0 => Rect::new(ax, a.top, b.right, by),
        1 => Rect::new(ax, ay, b.right, by),
        2 => Rect::new(ax, by, b.right, a.bottom),
        3 => Rect::new(a.left, ay, bx, b.bottom),
        4 => Rect::new(a.left, ay, bx, by),
        _ => Rect::new(a.left, b.top, bx, ay),
    }
}

impl MatrixData {
    /// From graph space to the screen, for a window whose client area is `client` (window `+0x410`).
    fn transform(&self, client: Rect) -> Transform {
        let x = (client.left + client.right) / 2.0 + self.pan.0;
        let y = (client.top + client.bottom) / 2.0 + self.pan.1;
        Transform::new(self.zoom, 0.0, (x, y))
    }

    /// The hex at a point given from the client area's top left.
    pub fn hex_at_point(&self, client: Rect, (x, y): (f32, f32)) -> (i32, i32) {
        let origin = (client.width() / 2.0 + self.pan.0, client.height() / 2.0 + self.pan.1);
        hex_at(((x - origin.0) / self.zoom, (y - origin.1) / self.zoom))
    }

    /// The middle of `hex`, from the client area's top left.
    pub fn point_of(&self, client: Rect, hex: (i32, i32)) -> (f32, f32) {
        let (x, y) = self.transform(client).apply(hex_centre(hex));
        (x - client.left, y - client.top)
    }
}

/// The state a node's button is drawn in (`FUN_1406e3490`, node flags `+0x1e4`).
fn node_state(enabled: bool, hovered: bool) -> ButtonState {
    match (enabled, hovered) {
        (false, _) => ButtonState::Disabled,
        (true, true) => ButtonState::Flyby,
        (true, false) => ButtonState::Normal,
    }
}

impl WindowTree {
    /// The matrix windows on the screen.
    pub fn shown_matrices(&self) -> Vec<WindowId> {
        let mut out = Vec::new();
        let mut open = self.roots();
        while let Some(id) = open.pop() {
            let Some(w) = self.get(id).filter(|w| w.shown) else { continue };
            if w.matrix.is_some() {
                out.push(id);
            }
            open.extend(w.children());
        }
        out
    }

    /// Give matrix window `id` its graph, and move the windows attached to its nodes to them.
    pub fn set_matrix_graph(
        &mut self,
        id: WindowId,
        nodes: Vec<MatrixNode>,
        links: Vec<MatrixLink>,
        sectors: Vec<MatrixSector>,
    ) {
        let Some(w) = self.get_mut_unlaid(id) else { return };
        let client = w.client;
        let Some(m) = w.matrix.as_mut() else { return };
        (m.nodes, m.links, m.sectors) = (nodes, links, sectors);
        let at = |id: u32| m.nodes.iter().find(|n| n.id == id).map(|n| m.point_of(client, n.hex));
        let places: Vec<_> = m.attached.iter().filter_map(|&(node, window)| Some((window, at(node)?))).collect();
        for (window, (x, y)) in places {
            let Some(w) = self.get(window) else { continue };
            // PROVISIONAL (0x1406ed830 is not read): centred on the node, at its own size.
            let half = (w.rect.width() / 2.0, w.rect.height() / 2.0);
            let place = ([0.0; 4], [x - half.0, y - half.1, x + half.0, y + half.1]);
            if (w.anchor_points, w.anchor_offsets) == place {
                continue;
            }
            if let Some(w) = self.get_mut(window) {
                (w.anchor_points, w.anchor_offsets) = place;
            }
        }
    }

    /// `FUN_1406e3490`: the graph over the client area.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_matrix(
        &self,
        id: WindowId,
        w: &Window,
        m: &MatrixData,
        res: &mut UiResources,
        opacity: f32,
        t: f32,
        clip: &Rect,
        out: &mut DrawList,
    ) {
        let white = Color::WHITE;
        let hex = |i: usize| m.nodes.get(i).map(|n| n.hex);
        let sprite = |res: &UiResources, name: &str, r: Rect, state, out: &mut DrawList| {
            draw_sprite(res, name, r, white, opacity, t, state, clip, out)
        };
        out.raise(1);
        let outer = out.push_transform(m.transform(w.client));
        for l in &m.links {
            let (Some(a), Some(b)) = (hex(l.from), hex(l.to)) else { continue };
            let (a, b) = (hex_centre(a), hex_centre(b));
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let graph = out.push_transform(Transform::new(1.0, dy.atan2(dx), a));
            let name = if l.lit { "PrimalMatrix:Connector_Bridge_Active" } else { "PrimalMatrix:Connector_Bridge_Inactive" };
            sprite(res, name, Rect::new(0.0, -LINK, dx.hypot(dy), LINK), None, out);
            out.set_transform(graph);
        }
        out.raise(1);
        for s in &m.sectors {
            sprite(res, SECTOR_SPRITES[s.state.min(2) as usize], around(hex_centre(s.hex), SECTOR), None, out);
        }
        out.raise(1);
        for p in m.sectors.iter().filter(|s| s.state != 2).flat_map(|s| &s.paths).filter(|p| p.lit) {
            let (Some(a), Some(b)) = (hex(p.from), hex(p.to)) else { continue };
            sprite(res, PATH_SPRITES[p.side.min(5)], path_rect(p.side, a, b), None, out);
        }
        out.raise(1);
        for h in m.highlighted.iter().filter_map(|&i| hex(i)) {
            sprite(res, "PrimalMatrix:Node_Pathfinding", node_rect(h), None, out);
        }
        out.raise(1);
        let mouse = self.mouse();
        let hovered = (self.hover() == Some(id))
            .then(|| m.hex_at_point(w.client, (mouse.0 - w.client.left, mouse.1 - w.client.top)));
        let font = res.fonts.table.resolve(RANK_FONT);
        // The nodes do not overlap, so the layers of all of them go together.
        for n in &m.nodes {
            sprite(res, &n.icon, around(hex_centre(n.hex), (ICON, ICON)), None, out);
        }
        out.raise(1);
        for n in &m.nodes {
            let button = m.buttons.get(n.visual as usize).and_then(|b| b.get(n.state as usize));
            let state = node_state(w.enabled, hovered == Some(n.hex));
            sprite(res, button.map_or("", |b| b), node_rect(n.hex), Some(state), out);
        }
        out.raise(1);
        for n in m.nodes.iter().filter(|n| n.rank != n.saved) {
            sprite(res, PENDING_SPRITES[n.visual.min(4) as usize], node_rect(n.hex), None, out);
        }
        out.raise(1);
        if m.zoom >= RANK_ZOOM {
            for n in m.nodes.iter().filter(|n| n.state != 0) {
                let (x, bottom) = (hex_centre(n.hex).0, node_rect(n.hex).bottom);
                let r = Rect::new(x - 10.0, bottom - 25.5, x + 10.0, bottom - 2.5);
                sprite(res, "PrimalMatrix:NodeRank_Base", r, None, out);
                let color = match n {
                    n if n.rank >= n.max => RANK_FULL,
                    n if n.too_dear => RANK_TOO_DEAR,
                    _ => RANK,
                };
                let flags = TextFlags { center: true, vcenter: true, ..TextFlags::default() };
                let style = TextStyle { font: font.clone(), color };
                out.raise(1);
                draw_text(res, &[(&n.rank.to_string(), &style)], r, flags, opacity, clip, out);
                out.raise(-1);
            }
        }
        out.set_transform(outer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hexes_are_flat_topped_and_each_column_half_a_hex_lower() {
        assert_eq!(hex_centre((0, 0)), (0.0, 0.0));
        let near = |hex, (x, y): (f32, f32)| {
            let c = hex_centre(hex);
            assert!((c.0 - x).abs() < 0.01 && (c.1 - y).abs() < 0.01, "{hex:?}: {c:?}");
        };
        near((0, 1), (0.0, 110.85));
        near((1, 0), (96.0, 55.43));
        near((-1, 0), (-96.0, -55.43));
        // Nodes of the real client's window, from its middle: the bridge left of the starter's sector and a sector.
        near((-6, 1), (-576.0, -221.7));
        near((-4, 1), (-384.0, -110.85));
    }

    #[test]
    fn a_point_is_in_the_hex_whose_middle_is_nearest() {
        for x in -9..=9 {
            for y in -9..=9 {
                let (cx, cy) = hex_centre((x, y));
                for (dx, dy) in [(0.0, 0.0), (0.0, 54.0), (0.0, -54.0), (46.0, 27.0), (-46.0, 27.0), (62.0, 0.0)] {
                    assert_eq!(hex_at((cx + dx, cy + dy)), (x, y), "{dx} {dy}");
                }
            }
        }
        // Past a slanted edge, still inside the box.
        assert_eq!(hex_at((60.0, 50.0)), (1, 0));
    }

    #[test]
    fn the_view_zooms_and_pans_about_the_middle() {
        let client = Rect::new(100.0, 50.0, 500.0, 350.0);
        let mut m = MatrixData::default();
        assert_eq!(m.point_of(client, (0, 0)), (200.0, 150.0));
        assert_eq!(m.hex_at_point(client, (200.0, 150.0)), (0, 0));
        (m.zoom, m.pan) = (0.5, (10.0, -20.0));
        let (x, y) = m.point_of(client, (0, 1));
        assert!((x - 210.0).abs() < 0.01 && (y - 185.43).abs() < 0.01, "{x} {y}");
        assert_eq!(m.hex_at_point(client, (x, y)), (0, 1));
    }

    #[test]
    fn a_sector_s_paths_go_round_its_ring() {
        // The nodes round (0, 0), clockwise from the top.
        let ring = [(0, -1), (1, -1), (1, 0), (0, 1), (-1, 1), (-1, 0)];
        let (h, right, top) = (HALF_HEIGHT, 96.0 + NODE.0, 2.0 * HALF_HEIGHT + NODE.1);
        let near = |a: Rect, b: Rect| {
            let d = [a.left - b.left, a.top - b.top, a.right - b.right, a.bottom - b.bottom];
            assert!(d.iter().all(|d| d.abs() < 0.01), "{a:?} {b:?}");
        };
        // As the paint has them: the first node is the top one, the two right ones and the bottom one, then the lower
        // left one, the upper left one twice.
        near(path_rect(0, ring[0], ring[1]), Rect::new(0.0, -top, right, -h));
        near(path_rect(1, ring[1], ring[2]), Rect::new(96.0, -h, right, h));
        near(path_rect(2, ring[3], ring[2]), Rect::new(0.0, h, right, top));
        near(path_rect(3, ring[4], ring[3]), Rect::new(-right, h, 0.0, top));
        near(path_rect(4, ring[5], ring[4]), Rect::new(-right, -h, -96.0, h));
        near(path_rect(5, ring[5], ring[0]), Rect::new(-right, -top, 0.0, -h));
    }
}
