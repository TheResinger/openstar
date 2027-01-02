//! The `MatrixWindow`: the Primal Matrix's hex graph, its view and the ranks the player gives nodes in it (vtable
//! `0x140b720d0`, constructor `FUN_1406dfad0`; `spec/rules/matrix-window.md`).
//!
//! `openstar-lua` (`primal_matrix.rs`) gives a window its nodes and sectors once ([`MatrixData::set_nodes`]). From then
//! on the ranks and what follows from them are the window's own: its clicks change them and [`MatrixData::revert`] takes
//! the saved ones back. Everything is placed in graph space, hex (0, 0) at the origin, and drawn through the window's
//! zoom and pan.
//!
//! **PROVISIONAL**: the values and rules the functions read so far do not settle are marked where they are used. Not
//! drawn: the scene behind the graph (window `+0xed8`).

use std::collections::HashMap;

use crate::color::Color;
use crate::draw::{DrawList, Transform};
use crate::font::TextStyle;
use crate::geom::Rect;
use crate::input::MouseButton;
use crate::render::{draw_sprite, draw_text};
use crate::resources::UiResources;
use crate::sprite::ButtonState;
use crate::tree::{EventArg, TextFlags, Window, WindowId, WindowTree};

/// A hex's half width, `DAT_140c4b068`: its side.
const SIDE: f32 = 64.0;
/// A hex's half height, `SIDE * sqrt(3) / 2`.
const HALF_HEIGHT: f32 = 55.425_62;
/// How much smaller than its node's box a button is on each side.
const BUTTON_INSET: f32 = 2.0;
/// Half the width and height of a sector's picture, three hexes each way.
const SECTOR: (f32, f32) = (3.0 * SIDE, 166.276_86);
/// Half the side of a node's reward icon.
const ICON: f32 = 20.0;
/// Half a link's thickness: `DAT_140c53cb0` is 23.
const LINK: f32 = 11.5;
/// The zoom from which the ranks are written, `DAT_140c53c50`.
const RANK_ZOOM: f32 = 1.0;
/// How long a link takes to light up in seconds, `DAT_140c53d10`: 200 ms.
const GROW: f64 = 0.2;
/// The zoom a window opens with and `ResetZoom` goes back to (`DAT_140c53ad0`), the step of a wheel notch
/// (`DAT_140c53b30`) and the limits (`DAT_140c53b90`, `DAT_140c53bf0`).
const ZOOM: f32 = 1.0;
const ZOOM_STEP: f32 = 0.2;
const ZOOM_MIN: f32 = 0.6;
const ZOOM_MAX: f32 = 1.0;
/// The rank's font (window `+0x7a8`).
const RANK_FONT: &str = "CRB_Header9";
/// The rank's colours: at the maximum rank (`DAT_140c53ff0`, a copy of `DAT_140c777f0`), when the next rank costs too much
/// (`DAT_140c53f30`, of `DAT_140c77810`) and otherwise (`DAT_140c53e70`, of `DAT_140c77820`).
const RANK_FULL: Color = Color::rgba(0.5, 0.5, 0.5, 1.0);
const RANK_TOO_DEAR: Color = Color::rgba(1.0, 0.0, 0.0, 1.0);
const RANK: Color = Color::rgba(0.0, 1.0, 0.0, 1.0);

const SECTOR_SPRITES: [&str; 3] =
    ["PrimalMatrix:Sector_Base_Locked", "PrimalMatrix:Sector_Base_Unlocked", "PrimalMatrix:Sector_Base_Completed"];
/// By `CodeEnumPrimalMatrixNodeVisualType` (window `+0x850`); a Mixed node takes the green one.
const PENDING_SPRITES: [&str; 5] = [
    "PrimalMatrix:Node_Red_Pending",
    "PrimalMatrix:Node_Green_Pending",
    "PrimalMatrix:Node_Blue_Pending",
    "PrimalMatrix:Node_Purple_Pending",
    "PrimalMatrix:Node_Green_Pending",
];
/// By a path's side.
const PATH_SPRITES: [&str; 6] = [
    "PrimalMatrix:Connector_SectorTopRight_Active",
    "PrimalMatrix:Connector_SectorWideRight_Active",
    "PrimalMatrix:Connector_SectorBottomRight_Active",
    "PrimalMatrix:Connector_SectorBottomLeft_Active",
    "PrimalMatrix:Connector_SectorWideLeft_Active",
    "PrimalMatrix:Connector_SectorTopLeft_Active",
];

/// `DAT_140c49e40`: the six neighbouring hexes' offsets, clockwise from the one above.
pub const NEIGHBOURS: [(i32, i32); 6] = [(0, -1), (1, -1), (1, 0), (0, 1), (-1, 1), (-1, 0)];
/// Each side's path round a sector, from and to which neighbour of it: from the one further left, or further up, as every
/// link goes (`FUN_1406df7e0`).
const PATH_ENDS: [(usize, usize); 6] = [(0, 1), (1, 2), (3, 2), (4, 3), (5, 4), (5, 0)];

/// A node (window `+0x998`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatrixNode {
    /// Its `PrimalMatrixNode.tbl` id.
    pub id: u32,
    /// Its hex column and row.
    pub hex: (i32, i32),
    /// `CodeEnumPrimalMatrixNodeVisualType` (`+0x1e8`).
    pub visual: u32,
    /// It is a starter node, which is never locked.
    pub starter: bool,
    /// The highest rank.
    pub max: u32,
    /// What a rank costs in red, blue, green and purple essence.
    pub costs: [u32; 4],
    /// The reward's icon (`+0x1f0`), empty for none.
    pub icon: String,
    /// The rank the server has.
    pub saved: u32,
    /// The rank in the window (`+0x44`).
    pub rank: u32,
    /// `CodeEnumPrimalMatrixNodeState` (`+0x40`): 0 locked, 1 unlocked, 2 started, 3 completed.
    pub state: u32,
}

/// What two neighbouring nodes, by their index, are joined by: a line of its own (window `+0xa08`), or a stretch of
/// the ring round the sector both are on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MatrixLink {
    pub from: usize,
    pub to: usize,
    /// The sector, by its index, and which of the six paths round it (`+0x14`): 0 from the top node to the upper right
    /// one, on clockwise.
    pub path: Option<(usize, usize)>,
    pub lit: bool,
    /// It is being lit: from `from` (else from `to`) until this time (`+0x1c`, `+0x24`).
    pub grow: Option<(bool, f64)>,
}

/// A sector (window `+0x9f8`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatrixSector {
    pub hex: (i32, i32),
    /// 0 locked, 1 unlocked, 2 completed (`+0x40`).
    pub state: u32,
}

/// What a click on a node came to, with the node's id: the window events of the same names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixEvent {
    CantAffordNodeAllocation(u32),
    /// With the old and the new rank.
    NodeAllocationChanged(u32, u32, u32),
    NodeDeallocationPrevented(u32),
}

/// A `MatrixWindow`'s graph and view.
#[derive(Debug, Clone, PartialEq)]
pub struct MatrixData {
    /// `+0x470`.
    pub zoom: f32,
    /// The zoom it moves towards (`+0x474`).
    zoom_to: f32,
    /// Where the graph's origin is in the client area (`+0x450`), its middle until something moves it.
    pan: Option<(f32, f32)>,
    /// `SetNodeButtonTemplate`'s button for each visual type and state.
    pub buttons: [[String; 4]; 5],
    pub nodes: Vec<MatrixNode>,
    pub links: Vec<MatrixLink>,
    pub sectors: Vec<MatrixSector>,
    by_hex: HashMap<(i32, i32), usize>,
    /// The sector each node is on the ring of.
    on_sector: Vec<Option<usize>>,
    /// The essence the player holds, as [`MatrixNode::costs`] has it.
    pub held: [u64; 4],
    /// What the ranks not saved cost (`+0xa90..+0xa9c`).
    pub pending_costs: [u32; 4],
    /// When the links being lit are done (`+0xa8c`). No click counts until then.
    growing: Option<f64>,
    /// A click has completed a sector, for the host to take and play its sound (`+0xac8`).
    pub sector_completed: bool,
    /// Where the mouse last dragged the view, `None` with no button down (`+0x460`, `+0x468`).
    drag: Option<(f32, f32)>,
    /// The nodes under the mouse and held down, by index.
    hovered: Option<usize>,
    pressed: Option<usize>,
    /// The pictures of a link that is not lit (`+0x538`, `SetNodeConnectorSprite`) and of a highlighted node or one on the
    /// way to a locked one (`+0xa20`, `SetNodePathSprite`).
    pub connector_sprite: String,
    pub path_sprite: String,
    /// The nodes `HighlightRewardNodes` marks (`+0xa68`), by index.
    pub highlighted: Vec<usize>,
    /// The locked node a right click asked the way to (`+0xa50`), and the nodes on it from the first without a rank
    /// (`+0xa58`), by index.
    path_to: Option<usize>,
    pub path: Vec<usize>,
    /// The windows `AttachWindowToNode` keeps at a node, by its id, one a node (`+0x250`).
    pub attached: Vec<(u32, WindowId)>,
}

impl Default for MatrixData {
    fn default() -> Self {
        MatrixData {
            zoom: ZOOM,
            zoom_to: ZOOM,
            pan: None,
            buttons: Default::default(),
            nodes: Vec::new(),
            links: Vec::new(),
            sectors: Vec::new(),
            by_hex: HashMap::new(),
            on_sector: Vec::new(),
            held: [0; 4],
            pending_costs: [0; 4],
            growing: None,
            sector_completed: false,
            drag: None,
            hovered: None,
            pressed: None,
            connector_sprite: "PrimalMatrix:Connector_Bridge_Inactive".into(),
            path_sprite: "PrimalMatrix:Node_Pathfinding".into(),
            highlighted: Vec::new(),
            path_to: None,
            path: Vec::new(),
            attached: Vec::new(),
        }
    }
}

/// The centre of hex (`x`, `y`) in graph space: flat-topped hexes, the columns 96 apart and each half a hex lower.
pub fn hex_centre((x, y): (i32, i32)) -> (f32, f32) {
    (1.5 * SIDE * x as f32, 2.0 * HALF_HEIGHT * (y as f32 + x as f32 / 2.0))
}

/// The hex a point of graph space is in (`FUN_1406df8a0`).
pub fn hex_at((px, py): (f32, f32)) -> (i32, i32) {
    let x = px / (1.5 * SIDE);
    let y = py / (2.0 * HALF_HEIGHT) - x / 2.0;
    // The three hex axes add up to 0: round each, then work the one furthest off out from the other two.
    let z = -x - y;
    // The client rounds the point's opposite, a half up.
    let round = |v: f32| -(0.5 - v).floor();
    let (rx, ry, rz) = (round(x), round(y), round(z));
    let (dx, dy, dz) = ((rx - x).abs(), (ry - y).abs(), (rz - z).abs());
    if dx > dy && dx > dz {
        ((-ry - rz) as i32, ry as i32)
    } else if dy >= dz {
        (rx as i32, (-rx - rz) as i32)
    } else {
        (rx as i32, ry as i32)
    }
}

/// `half` to each side of `(x, y)`.
fn around((x, y): (f32, f32), half: (f32, f32)) -> Rect {
    Rect::new(x - half.0, y - half.1, x + half.0, y + half.1)
}

/// The box of the node at `hex` in graph space, the whole hex (node `+0x20..+0x34`).
pub fn node_rect(hex: (i32, i32)) -> Rect {
    around(hex_centre(hex), (SIDE, HALF_HEIGHT))
}

/// Its button's: smaller, and cut to whole numbers.
fn button_rect(hex: (i32, i32)) -> Rect {
    let r = node_rect(hex);
    let i = BUTTON_INSET;
    Rect::new((r.left + i).trunc(), (r.top + i).trunc(), (r.right - i).trunc(), (r.bottom - i).trunc())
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

/// The triangle a path in `r` shows through while it is being lit, with `f` of the time gone by.
fn path_mask(side: usize, r: Rect, from_first: bool, f: f32) -> [(f32, f32); 3] {
    let mix = |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
    let (l, t, right, b, middle) = (r.left, r.top, r.right, r.bottom, (r.top + r.bottom) / 2.0);
    // The corner that stays, then the ones the light goes from and to.
    let (still, first, second) = match side {
        0 => ((l, b), (l, t), (right, b)),
        1 => ((l, middle), (right, t - HALF_HEIGHT), (right, b + HALF_HEIGHT)),
        2 => ((l, t), (l, b), (right, t)),
        3 => ((right, t), (l, t), (right, b)),
        4 => ((right, middle), (l, t - HALF_HEIGHT), (l, b + HALF_HEIGHT)),
        _ => ((right, b), (l, b), (right, t)),
    };
    let (start, end) = if from_first { (first, second) } else { (second, first) };
    [still, start, mix(start, end)]
}

impl MatrixData {
    /// Fill the window (the constructor's node and sector loops): neighbouring nodes on one sector's ring are joined by
    /// its path between them, other neighbours by a link.
    pub fn set_nodes(&mut self, nodes: Vec<MatrixNode>, sectors: Vec<(i32, i32)>) {
        self.by_hex = nodes.iter().enumerate().map(|(i, n)| (n.hex, i)).collect();
        self.nodes = nodes;
        self.links.clear();
        self.path_to = None;
        // Each node's sector and its place round it.
        let mut on: Vec<Option<(usize, usize)>> = vec![None; self.nodes.len()];
        for (s, &hex) in sectors.iter().enumerate() {
            let ring: Vec<_> = self.neighbours(hex).collect();
            for (place, node) in ring {
                on[node] = Some((s, place));
            }
        }
        for a in 0..self.nodes.len() {
            let near: Vec<usize> = self.neighbours(self.nodes[a].hex).map(|(_, b)| b).filter(|b| *b > a).collect();
            for b in near {
                // `FUN_1406df7e0`: from the lower column, or the lower row in one column.
                let (from, to) = if self.nodes[b].hex < self.nodes[a].hex { (b, a) } else { (a, b) };
                let path = match (on[from], on[to]) {
                    (Some((s, i)), Some((t, j))) if s == t => {
                        PATH_ENDS.iter().position(|&e| e == (i, j)).map(|side| (s, side))
                    }
                    _ => None,
                };
                self.links.push(MatrixLink { from, to, path, lit: false, grow: None });
            }
        }
        self.on_sector = on.into_iter().map(|o| o.map(|(s, _)| s)).collect();
        self.sectors = sectors.into_iter().map(|hex| MatrixSector { hex, state: 0 }).collect();
        self.revert();
    }

    /// The nodes round a hex, each with its place in [`NEIGHBOURS`].
    fn neighbours(&self, (x, y): (i32, i32)) -> impl Iterator<Item = (usize, usize)> + '_ {
        let at = move |(i, &(dx, dy)): (usize, &(i32, i32))| Some((i, *self.by_hex.get(&(x + dx, y + dy))?));
        NEIGHBOURS.iter().enumerate().filter_map(at)
    }

    /// Whether a node has a rank that is not saved, or one costs something (`FUN_1406eb570`).
    pub fn has_pending_changes(&self) -> bool {
        self.pending_costs != [0; 4] || self.nodes.iter().any(|n| n.rank > n.saved)
    }

    /// `FUN_1406e6910`: the nodes with ranks that are not saved, by id, and how many each, in the nodes' order.
    pub fn changes(&self) -> Vec<(u32, u8)> {
        self.nodes.iter().filter(|n| n.rank > n.saved).map(|n| (n.id, (n.rank - n.saved) as u8)).collect()
    }

    /// The node at a hex, by index.
    pub fn node_at(&self, hex: (i32, i32)) -> Option<usize> {
        self.by_hex.get(&hex).copied()
    }

    /// `MatrixWindow:Revert` (`FUN_1406e6b70`): every node back to its saved rank.
    pub fn revert(&mut self) {
        for n in &mut self.nodes {
            n.rank = n.saved;
        }
        self.pending_costs = [0; 4];
        self.growing = None;
        self.settle();
        for l in &mut self.links {
            (l.lit, l.grow) = (self.nodes[l.from].state >= 2 && self.nodes[l.to].state >= 2, None);
        }
        for s in 0..self.sectors.len() {
            self.settle_sector(s);
        }
        self.sector_completed = false;
        self.find_path();
    }

    /// The nodes' states from their ranks (`FUN_1406e4fc0`).
    fn settle(&mut self) {
        let state = |n: &MatrixNode| match n.rank {
            0 => u32::from(n.starter || self.neighbours(n.hex).any(|(_, i)| self.nodes[i].rank != 0)),
            r if r < n.max => 2,
            _ => 3,
        };
        let states: Vec<u32> = self.nodes.iter().map(state).collect();
        for (n, state) in self.nodes.iter_mut().zip(states) {
            n.state = state;
        }
    }

    /// `FUN_1406e51a0`: sector `s` is locked (0) while all its nodes are, completed (2) when they all are.
    fn settle_sector(&mut self, s: usize) {
        let ring: Vec<u32> = self.neighbours(self.sectors[s].hex).map(|(_, i)| self.nodes[i].state).collect();
        self.sectors[s].state = match () {
            _ if ring.iter().all(|&s| s == 0) => 0,
            _ if ring.iter().all(|&s| s == 3) => 2,
            _ => 1,
        };
    }

    /// Node `i` was given a rank: its own sector's state, and the sound to play if that is completed. The sectors of the
    /// neighbours it unlocks keep theirs until `Revert` or a rank of their own, as the client's do.
    fn ranked(&mut self, i: usize) {
        if let Some(s) = self.on_sector[i] {
            self.settle_sector(s);
            self.sector_completed |= self.sectors[s].state == 2;
        }
    }

    /// `FUN_1406e66a0`: the way to [`path_to`](Self::path_to) from the nodes with a rank, which it does not hold. The
    /// client's search (`FUN_1406e5500`) goes on from the node nearest to the goal, whatever the way there, so it is not
    /// always the shortest. With no way there is nothing to show. **PROVISIONAL**: of nodes as near, the one found first
    /// goes first; the client's heap (`FUN_14030a510`, `FUN_14030a5f0`) is not read.
    fn find_path(&mut self) {
        self.path.clear();
        let Some(goal) = self.path_to else { return };
        let to = self.nodes[goal].hex;
        let distance = |i: usize| {
            let (dx, dy) = (self.nodes[i].hex.0 - to.0, self.nodes[i].hex.1 - to.1);
            dx.abs().max(dy.abs()).max((dx + dy).abs())
        };
        let mut open: Vec<usize> = (0..self.nodes.len()).filter(|&i| self.nodes[i].state >= 2).collect();
        let mut came_from: Vec<Option<usize>> = vec![None; self.nodes.len()];
        open.iter().for_each(|&i| came_from[i] = Some(i));
        let mut path = Vec::new();
        while let Some(next) = (0..open.len()).min_by_key(|&at| distance(open[at])) {
            let mut at = open.remove(next);
            if at == goal {
                while let Some(before) = came_from[at].filter(|&b| b != at) {
                    path.push(at);
                    at = before;
                }
                path.reverse();
                break;
            }
            for (_, n) in self.neighbours(self.nodes[at].hex) {
                if came_from[n].is_none() {
                    came_from[n] = Some(at);
                    open.push(n);
                }
            }
        }
        self.path = path;
        if self.path.is_empty() {
            self.path_to = None;
        }
    }

    /// `FUN_1406e4e00`: whether the player holds what another rank of node `i` costs besides the ranks not saved.
    fn affordable(&self, i: usize) -> bool {
        let costs = self.nodes[i].costs.iter().zip(self.pending_costs).zip(self.held);
        costs.into_iter().all(|((&cost, pending), held)| cost == 0 || u64::from(pending) + u64::from(cost) <= held)
    }

    /// `FUN_1406e4e90`: node `i`'s rank up or down, between the saved one and the highest, and the costs with it.
    fn add_rank(&mut self, i: usize, by: i32) {
        let n = &mut self.nodes[i];
        let old = n.rank;
        n.rank = old.saturating_add_signed(by).min(n.max).max(n.saved);
        for (pending, cost) in self.pending_costs.iter_mut().zip(n.costs) {
            *pending = pending.wrapping_add(cost.wrapping_mul(n.rank.wrapping_sub(old)));
        }
    }

    /// Whether every node with a rank is still joined to a starter node through nodes with one. The client asks it of
    /// the neighbours of a node left without a rank (`FUN_1406e6800`), which comes to the same: `FUN_1406e6720`
    /// searches a way from the neighbour to the starter through nodes with a rank (`spec/rules/matrix-window.md`).
    fn holds_together(&self) -> bool {
        let ranked = |&i: &usize| self.nodes[i].rank != 0;
        let mut open: Vec<usize> = (0..self.nodes.len()).filter(|&i| self.nodes[i].starter).filter(ranked).collect();
        let mut seen = vec![false; self.nodes.len()];
        while let Some(i) = open.pop() {
            if !std::mem::replace(&mut seen[i], true) {
                open.extend(self.neighbours(self.nodes[i].hex).map(|(_, n)| n).filter(ranked));
            }
        }
        (0..self.nodes.len()).filter(ranked).all(|i| seen[i])
    }

    /// A click on node `i` (`FUN_1406e73e0`): the left button gives it a rank, the others take one that is not saved.
    pub fn click(&mut self, i: usize, button: MouseButton, now: f64) -> Option<MatrixEvent> {
        let MatrixNode { id, rank: old, state, .. } = *self.nodes.get(i)?;
        if self.growing.is_some() {
            return None;
        }
        match (state, button) {
            (1 | 2, MouseButton::Left) if !self.affordable(i) => return Some(MatrixEvent::CantAffordNodeAllocation(id)),
            (1, MouseButton::Left) => {
                self.add_rank(i, 1);
                // The links from the ranked nodes to it light up first; it opens its neighbours when they are lit.
                for l in self.links.iter_mut().filter(|l| l.from == i || l.to == i) {
                    let from_first = l.to == i;
                    if self.nodes[if from_first { l.from } else { l.to }].state >= 2 {
                        l.grow = Some((from_first, now + GROW));
                        self.growing = Some(now + GROW);
                    }
                }
                if self.growing.is_none() {
                    self.settle();
                }
            }
            (2, MouseButton::Left) => {
                self.add_rank(i, 1);
                self.settle();
                if self.nodes[i].state == 3 {
                    self.ranked(i);
                }
            }
            (2 | 3, b) if b != MouseButton::Left => {
                self.add_rank(i, -1);
                if !self.holds_together() {
                    self.add_rank(i, 1);
                    return Some(MatrixEvent::NodeDeallocationPrevented(id));
                }
                self.settle();
                if let Some(s) = self.on_sector[i].filter(|_| state == 3 && self.nodes[i].state != 3) {
                    self.settle_sector(s);
                }
                if self.nodes[i].rank == 0 {
                    self.links.iter_mut().filter(|l| l.from == i || l.to == i).for_each(|l| l.lit = false);
                }
            }
            _ => return None,
        }
        if self.growing.is_none() {
            self.find_path();
        }
        Some(MatrixEvent::NodeAllocationChanged(id, old, self.nodes[i].rank))
    }

    /// `FUN_1406e2510`: the zoom on its way, and the links whose time is up.
    pub(crate) fn advance(&mut self, now: f64, dt: f64) {
        let by = 4.0 * ZOOM_STEP * dt as f32;
        self.zoom = if self.zoom <= self.zoom_to {
            (self.zoom + by).min(self.zoom_to)
        } else {
            (self.zoom - by).max(self.zoom_to)
        };
        if self.growing.is_some_and(|end| end <= now) {
            self.growing = None;
            let mut new = Vec::new();
            for l in self.links.iter_mut().filter(|l| l.grow.is_some()) {
                (l.lit, l.grow) = (true, None);
                new.extend([l.from, l.to].into_iter().filter(|&i| self.nodes[i].state == 1));
            }
            self.settle();
            new.into_iter().for_each(|i| self.ranked(i));
            self.find_path();
        }
    }

    /// `SetZoom` and `ResetZoom` (`FUN_1406e47a0`): at once, between the limits.
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        self.zoom_to = self.zoom;
    }

    pub fn reset_zoom(&mut self) {
        self.set_zoom(ZOOM);
    }

    /// `SetPan` and a drag (`FUN_1406e4880`): the graph's origin in the client area `client`, in whole numbers and
    /// within [`Self::pan_limits`] (the switch `DAT_140c53e30` being on).
    pub fn set_pan(&mut self, client: Rect, to: (f32, f32)) {
        let mut to = (to.0.trunc(), to.1.trunc());
        if let Some(limits) = self.pan_limits(client) {
            to = (to.0.clamp(limits.left, limits.right), to.1.clamp(limits.top, limits.bottom));
        }
        self.pan = Some(to);
    }

    /// The least and most the origin may be: the graph's bounds (`+0x400`, every node's and sector's box, about the
    /// middle of the window), each way by half their size at the zoom, and the far side one less. `None` without a
    /// graph. **PROVISIONAL**: a sector's box is taken as its hex, and the middle as the window's now, not as it was
    /// made.
    fn pan_limits(&self, client: Rect) -> Option<Rect> {
        let boxes = self.nodes.iter().map(|n| n.hex).chain(self.sectors.iter().map(|s| s.hex)).map(node_rect);
        let graph = boxes.reduce(|a, b| {
            Rect::new(a.left.min(b.left), a.top.min(b.top), a.right.max(b.right), a.bottom.max(b.bottom))
        })?;
        let (x, y) = self.middle(client);
        let (w, h) = (graph.width() / 2.0 * self.zoom, graph.height() / 2.0 * self.zoom);
        Some(Rect::new(
            (x + graph.left - w).trunc(),
            (y + graph.top - h).trunc(),
            (x + graph.right + w - 1.0).trunc(),
            (y + graph.bottom + h - 1.0).trunc(),
        ))
    }

    /// The middle of the client area, from its top left.
    fn middle(&self, client: Rect) -> (f32, f32) {
        ((client.width() / 2.0).floor(), (client.height() / 2.0).floor())
    }

    /// The graph's origin in the client area (`+0x450`, `GetPan`).
    pub fn pan(&self, client: Rect) -> (f32, f32) {
        self.pan.unwrap_or_else(|| self.middle(client))
    }

    /// From graph space to the screen, for a window whose client area is `client` (window `+0x410`).
    fn transform(&self, client: Rect) -> Transform {
        let (x, y) = self.pan(client);
        Transform::new(self.zoom, 0.0, (client.left + x, client.top + y))
    }

    /// The hex at a point given from the client area's top left.
    pub fn hex_at_point(&self, client: Rect, (x, y): (f32, f32)) -> (i32, i32) {
        let origin = self.pan(client);
        hex_at(((x - origin.0) / self.zoom, (y - origin.1) / self.zoom))
    }

    /// The middle of `hex`, from the client area's top left.
    pub fn point_of(&self, client: Rect, hex: (i32, i32)) -> (f32, f32) {
        let (x, y) = self.transform(client).apply(hex_centre(hex));
        (x - client.left, y - client.top)
    }

    /// The nodes' boxes on the screen.
    pub(crate) fn node_boxes(&self, client: Rect) -> impl Iterator<Item = Rect> + '_ {
        let transform = self.transform(client);
        self.nodes.iter().map(move |n| around(transform.apply(hex_centre(n.hex)), (SIDE * self.zoom, HALF_HEIGHT * self.zoom)))
    }

    /// The node whose button the mouse is on at a point of the client area (`FUN_1400c3f20`): in the button's box, on a
    /// part of its picture with more than a quarter of the alpha. We take the hex for the picture.
    fn button_at(&self, client: Rect, at: (f32, f32)) -> Option<usize> {
        let i = self.node_at(self.hex_at_point(client, at))?;
        let origin = self.pan(client);
        let (x, y) = (((at.0 - origin.0) / self.zoom).trunc(), ((at.1 - origin.1) / self.zoom).trunc());
        let r = button_rect(self.nodes[i].hex);
        (r.left <= x && x < r.right && r.top <= y && y < r.bottom).then_some(i)
    }

    /// The state node `i`'s button is drawn in (`FUN_1406e3490`, node flags `+0x1e4`). The one the way is shown to stays
    /// down.
    fn button_state(&self, i: usize, enabled: bool, mouse_in: bool) -> ButtonState {
        match (mouse_in && self.hovered == Some(i), self.pressed == Some(i) || self.path_to == Some(i)) {
            _ if !enabled => ButtonState::Disabled,
            (true, true) => ButtonState::PressedFlyby,
            (true, false) => ButtonState::Flyby,
            (false, true) => ButtonState::Pressed,
            (false, false) => ButtonState::Normal,
        }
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

    /// A window's matrix, whose changes no layout follows.
    pub fn matrix_mut(&mut self, id: WindowId) -> Option<&mut MatrixData> {
        self.get_mut_unlaid(id)?.matrix.as_deref_mut()
    }

    /// Move the windows attached to matrix window `id`'s nodes to them.
    pub fn place_matrix_windows(&mut self, id: WindowId) {
        let Some((client, m)) = self.get(id).and_then(|w| Some((w.client, w.matrix.as_ref()?))) else { return };
        // `FUN_1406e52a0` and `FUN_1406e4880` leave the zoom out.
        let (x, y) = m.pan(client);
        let middle = |n: &MatrixNode| hex_centre(n.hex);
        let at = |id: u32| {
            let n = m.nodes.iter().find(|n| n.id == id).map(middle)?;
            Some(((n.0 + x).trunc(), (n.1 + y).trunc()))
        };
        let places: Vec<_> = m.attached.iter().filter_map(|&(node, window)| Some((window, at(node)?))).collect();
        for (window, (x, y)) in places {
            let Some(w) = self.get(window) else { continue };
            // Centred on the point, at its own size. The client makes the point the window's own anchor
            // (`FUN_1400cc900`), from which a form with `SELF` anchor points counts its offsets.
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

    /// Matrix window `id`'s graph and client area, with the mouse in it.
    fn matrix_at_mouse(&mut self, id: WindowId) -> Option<(&mut MatrixData, Rect, (f32, f32))> {
        let mouse = self.mouse();
        let w = self.get_mut_unlaid(id)?;
        let client = w.client;
        Some((w.matrix.as_mut()?, client, (mouse.0 - client.left, mouse.1 - client.top)))
    }

    /// The mouse moved over matrix window `id` or dragged it (`FUN_1406e4c60`). Returns whether it is dragged: the
    /// window then gets no `MouseMove`, and the nodes' buttons do not see the mouse.
    pub(crate) fn matrix_move(&mut self, id: WindowId) -> bool {
        let Some((m, client, at)) = self.matrix_at_mouse(id) else { return false };
        if let Some(last) = m.drag {
            let (x, y) = m.pan(client);
            m.set_pan(client, (x + at.0 - last.0, y + at.1 - last.1));
            m.drag = Some(at);
            return true;
        }
        m.hovered = m.button_at(client, at);
        false
    }

    /// A press in matrix window `id` (`FUN_1406e70a0`): any button takes hold of the view and presses the node under
    /// it, the left one not a locked node. The others on a locked node show the way to it.
    pub(crate) fn matrix_press(&mut self, id: WindowId, button: MouseButton) {
        let Some((m, client, at)) = self.matrix_at_mouse(id) else { return };
        m.drag = Some(at);
        m.hovered = m.button_at(client, at);
        m.pressed = m.hovered.filter(|&i| m.nodes[i].state != 0 || button != MouseButton::Left);
        if let Some(i) = m.pressed.filter(|&i| m.nodes[i].state == 0 && m.path_to != Some(i)) {
            m.path_to = Some(i);
            m.find_path();
            // Its button is a new one, which is not pressed: letting go does not take the way back.
            if m.path_to.is_some() {
                m.pressed = None;
            }
        }
    }

    /// The button is let go (`FUN_1406e73e0`). The node still under the mouse is the pressed one: the view moved with
    /// the mouse.
    pub(crate) fn matrix_release(&mut self, id: WindowId, button: MouseButton) {
        let now = self.time;
        let Some((m, ..)) = self.matrix_at_mouse(id) else { return };
        m.drag = None;
        // The node the way is shown to: no longer, and then the click as any other.
        if m.pressed.is_some() && m.pressed == m.path_to && m.growing.is_none() {
            m.path_to = None;
            m.path.clear();
        }
        let Some(event) = m.pressed.take().and_then(|i| m.click(i, button, now)) else { return };
        let int = |v: u32| EventArg::Int(v.into());
        let (name, args) = match event {
            MatrixEvent::CantAffordNodeAllocation(id) => ("CantAffordNodeAllocation", vec![int(id)]),
            MatrixEvent::NodeAllocationChanged(id, old, new) => ("NodeAllocationChanged", vec![int(id), int(old), int(new)]),
            MatrixEvent::NodeDeallocationPrevented(id) => ("NodeDeallocationPrevented", vec![int(id)]),
        };
        self.push_event(name, id, args);
    }

    /// The wheel over matrix window `id` (`FUN_1406e7ec0`): a step closer or further off, about the graph's origin.
    /// Returns whether it is one; it then gets no `MouseWheel`.
    pub(crate) fn matrix_wheel(&mut self, id: WindowId, notches: f32) -> bool {
        let Some((m, ..)) = self.matrix_at_mouse(id) else { return false };
        // A sideways wheel has no vertical distance.
        if notches != 0.0 {
            m.zoom_to = (m.zoom_to + ZOOM_STEP.copysign(notches)).clamp(ZOOM_MIN, ZOOM_MAX);
        }
        true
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
        let hex = |i: usize| m.nodes[i].hex;
        let sprite = |res: &UiResources, name: &str, r: Rect, state, out: &mut DrawList| {
            draw_sprite(res, name, r, white, opacity, t, state, clip, out)
        };
        // How far a link being lit is.
        let done = |end: f64| (1.0 - (end - self.time) / GROW).clamp(0.0, 1.0) as f32;
        out.raise(1);
        let outer = out.push_transform(m.transform(w.client));
        for l in m.links.iter().filter(|l| l.path.is_none()) {
            let (a, b) = (hex_centre(hex(l.from)), hex_centre(hex(l.to)));
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let graph = out.push_transform(Transform::new(1.0, dy.atan2(dx), a));
            let r = Rect::new(0.0, -LINK, dx.hypot(dy), LINK);
            let name = if l.lit { "PrimalMatrix:Connector_Bridge_Active" } else { m.connector_sprite.as_str() };
            sprite(res, name, r, None, out);
            if let Some((from_first, end)) = l.grow {
                let part = r.right * done(end);
                let (x0, x1) = if from_first { (0.0, part) } else { (r.right - part, r.right) };
                out.raise(1);
                out.set_mask(Some(&[(x0, r.top), (x1, r.top), (x1, r.bottom), (x0, r.bottom)]));
                sprite(res, "PrimalMatrix:Connector_Bridge_Active", r, None, out);
                out.set_mask(None);
                out.raise(-1);
            }
            out.set_transform(graph);
        }
        out.raise(2);
        for s in &m.sectors {
            sprite(res, SECTOR_SPRITES[s.state.min(2) as usize], around(hex_centre(s.hex), SECTOR), None, out);
        }
        out.raise(1);
        for l in &m.links {
            let Some((_, side)) = l.path.filter(|p| m.sectors[p.0].state != 2) else { continue };
            let r = path_rect(side, hex(l.from), hex(l.to));
            if let Some((from_first, end)) = l.grow {
                out.set_mask(Some(&path_mask(side, r, from_first, done(end))));
            } else if !l.lit {
                continue;
            }
            sprite(res, PATH_SPRITES[side], r, None, out);
            out.set_mask(None);
        }
        out.raise(1);
        for &i in if m.highlighted.is_empty() { &m.path } else { &m.highlighted } {
            sprite(res, &m.path_sprite, node_rect(hex(i)), None, out);
        }
        out.raise(1);
        let mouse_in = self.hover() == Some(id);
        let font = res.fonts.table.resolve(RANK_FONT);
        // The nodes do not overlap, so the layers of all of them go together.
        for n in &m.nodes {
            sprite(res, &n.icon, around(hex_centre(n.hex), (ICON, ICON)), None, out);
        }
        out.raise(1);
        for (i, n) in m.nodes.iter().enumerate() {
            let button = m.buttons.get(n.visual as usize).and_then(|b| b.get(n.state as usize));
            let state = m.button_state(i, w.enabled, mouse_in);
            sprite(res, button.map_or("", |b| b), button_rect(n.hex), Some(state), out);
        }
        out.raise(1);
        for n in m.nodes.iter().filter(|n| n.rank != n.saved) {
            sprite(res, PENDING_SPRITES[n.visual.min(4) as usize], node_rect(n.hex), None, out);
        }
        out.raise(1);
        if m.zoom >= RANK_ZOOM {
            for (i, n) in m.nodes.iter().enumerate().filter(|(_, n)| n.state != 0) {
                let button = button_rect(n.hex);
                let (x, bottom) = ((button.left + button.right) / 2.0, button.bottom);
                let r = Rect::new(x - 10.0, bottom - 25.5, x + 10.0, bottom - 2.5);
                sprite(res, "PrimalMatrix:NodeRank_Base", r, None, out);
                let color = match n {
                    n if n.rank == n.max => RANK_FULL,
                    _ if !m.affordable(i) => RANK_TOO_DEAR,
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
    use crate::tree::Parent;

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
    fn the_view_zooms_about_the_origin_which_starts_in_the_middle() {
        let client = Rect::new(100.0, 50.0, 500.0, 350.0);
        let mut m = MatrixData::default();
        assert_eq!(m.point_of(client, (0, 0)), (200.0, 150.0));
        assert_eq!(m.hex_at_point(client, (200.0, 150.0)), (0, 0));
        m.set_zoom(0.3);
        assert_eq!(m.zoom, ZOOM_MIN);
        m.set_pan(client, (210.0, 130.0));
        let (x, y) = m.point_of(client, (0, 1));
        assert!((x - 210.0).abs() < 0.01 && (y - 196.51).abs() < 0.01, "{x} {y}");
        assert_eq!(m.hex_at_point(client, (x, y)), (0, 1));
        // `ResetZoom` leaves the pan.
        m.reset_zoom();
        assert_eq!((m.zoom, m.pan(client)), (1.0, (210.0, 130.0)));
    }

    #[test]
    fn a_button_is_two_smaller_than_the_hex_in_whole_numbers() {
        assert_eq!(button_rect((0, 0)), Rect::new(-62.0, -53.0, 62.0, 53.0));
        assert_eq!(button_rect((1, 0)), Rect::new(34.0, 2.0, 158.0, 108.0));
    }

    /// The starter in the middle of a line of three, all of two ranks at 10 red essence each.
    fn line() -> MatrixData {
        let node = |id: u32, x: i32| MatrixNode {
            id,
            hex: (x, 0),
            starter: x == 0,
            max: 2,
            costs: [10, 0, 0, 0],
            ..MatrixNode::default()
        };
        let mut m = MatrixData { held: [35, 0, 0, 0], ..MatrixData::default() };
        m.set_nodes(vec![node(1, -1), node(2, 0), node(3, 1)], Vec::new());
        m
    }

    fn states(m: &MatrixData) -> Vec<u32> {
        m.nodes.iter().map(|n| n.state).collect()
    }

    #[test]
    fn clicks_give_and_take_ranks_and_light_the_links() {
        use MatrixEvent::*;
        use MouseButton::{Left, Right};
        let mut m = line();
        assert_eq!(states(&m), [0, 1, 0]);
        assert_eq!(m.click(0, Left, 0.0), None, "locked");
        // The starter has no ranked neighbour, so it counts at once.
        assert_eq!(m.click(1, Left, 0.0), Some(NodeAllocationChanged(2, 0, 1)));
        assert_eq!((states(&m), m.pending_costs), (vec![1, 2, 1], [10, 0, 0, 0]));
        // The next one waits for its link, from the starter, and no click counts until then.
        assert_eq!(m.click(2, Left, 1.0), Some(NodeAllocationChanged(3, 0, 1)));
        assert_eq!((m.links[1].grow, m.links[1].lit), (Some((true, 1.0 + GROW)), false));
        assert_eq!((states(&m)[2], m.click(1, Left, 1.1)), (1, None));
        m.advance(1.3, 0.2);
        assert_eq!((states(&m)[2], m.links[1].lit, m.links[1].grow), (2, true, None));
        assert_eq!(m.click(1, Right, 2.0), Some(NodeDeallocationPrevented(2)), "the other hangs on it");
        assert_eq!(m.click(1, Left, 2.0), Some(NodeAllocationChanged(2, 1, 2)));
        assert_eq!(states(&m), [1, 3, 2]);
        assert_eq!(m.click(2, Left, 2.0), Some(CantAffordNodeAllocation(3)), "40 of 35");
        assert_eq!(m.click(1, Right, 2.0), Some(NodeAllocationChanged(2, 2, 1)));
        assert_eq!(m.click(2, Right, 2.0), Some(NodeAllocationChanged(3, 1, 0)));
        assert_eq!((states(&m), m.links[1].lit, m.pending_costs[0]), (vec![1, 2, 1], false, 10));
        m.revert();
        assert_eq!((states(&m), m.pending_costs[0]), (vec![0, 1, 0], 0));
    }

    #[test]
    fn saved_ranks_stay() {
        let mut m = line();
        m.nodes[1].saved = 1;
        m.revert();
        m.click(1, MouseButton::Right, 0.0);
        assert_eq!((m.nodes[1].rank, m.pending_costs[0]), (1, 0));
        // What is to be saved is what comes on top of them.
        assert_eq!(m.changes(), []);
        m.click(1, MouseButton::Left, 0.0);
        assert_eq!(m.changes(), [(2, 1)]);
    }

    #[test]
    fn a_sector_is_completed_by_its_own_nodes_only() {
        // The starter below the sector, on its ring, and a second sector behind a bridge above the ring.
        let node = |id: u32, hex| MatrixNode { id, hex, starter: id == 1, max: 1, ..MatrixNode::default() };
        let mut nodes: Vec<_> = [(0, 1), (1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, -2), (0, -3)]
            .into_iter()
            .zip(1..)
            .map(|(hex, id)| node(id, hex))
            .collect();
        nodes[0].saved = 1;
        let mut m = MatrixData::default();
        m.set_nodes(nodes, vec![(0, 0), (0, -4)]);
        let sectors = |m: &MatrixData| m.sectors.iter().map(|s| s.state).collect::<Vec<_>>();
        assert_eq!(sectors(&m), [1, 0]);
        let mut now = 0.0;
        for i in 1..7 {
            assert_eq!(std::mem::take(&mut m.sector_completed), i == 6, "after node {i}");
            m.click(i, MouseButton::Left, now);
            now += 1.0;
            m.advance(now, 1.0);
        }
        // The bridge has opened the second sector's node; the sector stays as it was until that has a rank.
        assert_eq!((m.nodes[7].state, sectors(&m)), (1, vec![2, 0]));
        m.click(6, MouseButton::Right, now);
        assert_eq!(sectors(&m), [2, 0]);
        m.revert();
        assert_eq!(sectors(&m), [1, 0]);
    }

    #[test]
    fn the_way_to_a_locked_node_starts_after_the_ranked_ones() {
        let mut m = MatrixData::default();
        // A line of four from the starter, with a dead end beside its first node.
        let hexes = [(0, 0), (1, 0), (2, 0), (3, 0), (0, 1)];
        let nodes = hexes.into_iter().zip(1..).map(|(hex, id)| MatrixNode {
            id,
            hex,
            starter: id == 1,
            max: 1,
            ..MatrixNode::default()
        });
        m.set_nodes(nodes.collect(), Vec::new());
        m.path_to = Some(3);
        m.find_path();
        assert_eq!((m.path_to, m.path.len()), (None, 0), "no node has a rank");
        m.click(0, MouseButton::Left, 0.0);
        m.path_to = Some(3);
        m.find_path();
        assert_eq!(m.path, [1, 2, 3]);
        assert_eq!(m.button_state(3, true, false), ButtonState::Pressed);
        // It gets shorter with the ranks and is gone with the last.
        m.click(1, MouseButton::Left, 1.0);
        m.advance(2.0, 1.0);
        assert_eq!(m.path, [2, 3]);
        m.click(1, MouseButton::Right, 3.0);
        assert_eq!(m.path, [1, 2, 3]);
        m.click(0, MouseButton::Right, 4.0);
        assert_eq!((m.path_to, m.path.len()), (None, 0));
    }

    #[test]
    fn a_path_shows_through_a_triangle_that_grows_from_the_lit_end() {
        let r = Rect::new(0.0, 0.0, 10.0, 20.0);
        assert_eq!(path_mask(0, r, true, 0.5), [(0.0, 20.0), (0.0, 0.0), (5.0, 10.0)]);
        assert_eq!(path_mask(0, r, false, 0.5), [(0.0, 20.0), (10.0, 20.0), (5.0, 10.0)]);
        assert_eq!(path_mask(3, r, true, 1.0), [(10.0, 0.0), (0.0, 0.0), (10.0, 20.0)]);
    }

    #[test]
    fn the_pan_is_kept_to_the_graph() {
        let client = Rect::new(100.0, 50.0, 500.0, 350.0);
        let mut m = MatrixData::default();
        let mut node = line().nodes[0].clone();
        node.hex = (0, 0);
        m.set_nodes(vec![node], Vec::new());
        // One hex, 128 by 110.85 about the middle (200, 150).
        m.set_pan(client, (1000.0, -1000.0));
        assert_eq!(m.pan(client), (327.0, 39.0));
        m.set_pan(client, (-1000.0, 1000.0));
        assert_eq!(m.pan(client), (72.0, 259.0));
        m.set_pan(client, (210.6, 130.2));
        assert_eq!(m.pan(client), (210.0, 130.0));
    }

    #[test]
    fn the_mouse_drags_zooms_and_clicks_the_window() {
        let mut tree = WindowTree::new(&["Default"]);
        tree.set_screen_size(400.0, 300.0);
        let id = tree.insert(Window::new("MatrixWindow", "Matrix"), Parent::Default);
        let w = tree.get_mut(id).unwrap();
        (w.shown, w.anchor_points, w.anchor_offsets) = (true, [0.0; 4], [0.0, 0.0, 400.0, 300.0]);
        w.matrix = Some(Box::new(line()));
        tree.layout(&UiResources::empty());
        let m = |tree: &WindowTree| tree.get(id).unwrap().matrix.clone().unwrap();
        let client = tree.get(id).unwrap().client;
        // Pressed on the starter and dragged: the view follows, and it is still a click.
        tree.mouse_move(200.0, 150.0);
        tree.mouse_button(MouseButton::Left, true);
        tree.mouse_move(230.0, 140.0);
        assert_eq!(m(&tree).pan(client), (230.0, 140.0));
        tree.mouse_button(MouseButton::Left, false);
        assert_eq!(m(&tree).nodes[1].rank, 1);
        tree.mouse_move(10.0, 10.0);
        assert_eq!(m(&tree).pan(client), (230.0, 140.0));
        // A right click on a locked node, two off, shows the way to it, and another one takes it back.
        let mut far = line();
        far.nodes[2].hex = (2, 0);
        let row: Vec<_> = far.nodes.iter().cloned().chain([MatrixNode { id: 4, hex: (1, 0), ..far.nodes[0].clone() }]).collect();
        let mut far = MatrixData { held: far.held, ..MatrixData::default() };
        far.set_nodes(row, Vec::new());
        far.click(1, MouseButton::Left, 0.0);
        tree.get_mut(id).unwrap().matrix = Some(Box::new(far));
        tree.layout(&UiResources::empty());
        let (x, y) = m(&tree).point_of(client, (2, 0));
        tree.mouse_move(client.left + x, client.top + y);
        for way in [vec![3, 2], vec![]] {
            tree.mouse_button(MouseButton::Right, true);
            tree.mouse_button(MouseButton::Right, false);
            assert_eq!(m(&tree).path, way);
        }
        tree.mouse_wheel(-1.0, 0);
        assert_eq!(m(&tree).zoom, 1.0, "it moves there in the next frames");
        tree.advance(1.0);
        assert!((m(&tree).zoom - (1.0 - ZOOM_STEP)).abs() < 1e-6);
    }

    #[test]
    fn a_sector_s_paths_go_round_its_ring() {
        // The nodes round (0, 0), clockwise from the top.
        let ring = [(0, -1), (1, -1), (1, 0), (0, 1), (-1, 1), (-1, 0)];
        let (h, right, top) = (HALF_HEIGHT, 96.0 + SIDE, 3.0 * HALF_HEIGHT);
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
