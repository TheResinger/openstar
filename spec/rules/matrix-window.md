---
title: The Matrix Window (the Primal Matrix's hex graph)
status: derived
date: 2026-12-22
client_functions:
  - FUN_1406dfad0
  - FUN_1406df690
  - FUN_1406df7e0
  - FUN_1406df8a0
  - FUN_1406e3490
  - FUN_1406e2510
  - FUN_1406e4720
  - FUN_1406e47a0
  - FUN_1406e4880
  - FUN_1406e4a80
  - FUN_1406e4c60
  - FUN_1406e4e00
  - FUN_1406e4e90
  - FUN_1406e4fc0
  - FUN_1406e51a0
  - FUN_1406e52a0
  - FUN_1406e5380
  - FUN_1406e5500
  - FUN_1406e66a0
  - FUN_1406e6800
  - FUN_1406e6b70
  - FUN_1406e6ed0
  - FUN_1406e70a0
  - FUN_1406e73e0
  - FUN_1406e7ec0
---

# The matrix window

`Apollo.MatrixWindow` (vtable `0x140b720d0`, method table `0x140c5e970`, constructor `FUN_1406dfad0`) shows the player's
Primal Matrix as a graph of hexes, which the player zooms, drags and gives ranks to. Build 16042.
Openstar: `crates/ui/src/matrix.rs` (layout, drawing, input) and `crates/lua/src/primal_matrix.rs` (contents, natives).

`DAT_140c65680` is the renderer, as in [`window-drawing.md`](window-drawing.md); "raise" is its depth step.

## 1. The object `[code]`

| Offset | Content |
|---|---|
| `+0x1c` bit 3 | the window is enabled |
| `+0x2cc..+0x2d8` | the client rect |
| `+0x400..+0x40c` | the graph's bounds, from every node's and sector's box |
| `+0x410` | the matrix from graph space to the screen: zoom and pan |
| `+0x450` / `+0x454` | where graph space's origin is: at first the middle of the client rect, `(left + right) >> 1` |
| `+0x460`, `+0x468` | where the mouse last was in a drag, and whether there is one |
| `+0x470` / `+0x474` | the zoom, and the one it moves towards; both start as 1 (`DAT_140c53ad0`) |
| `+0x478` / `+0x4a8` / `+0x4d8` | a sector's picture: locked, unlocked, completed |
| `+0x538` / `+0x568` | a link's picture: not lit, lit |
| `+0x598 + side * 0x30` | a sector path's picture, by side (§5) |
| `+0x778` / `+0x7a8` | the rank's backing and its font |
| `+0x850 + visual * 0x30` | the picture over a node whose rank is not saved, by visual type |
| `+0x940` | the starter node: the last one whose row has `flags` bit 0 |
| `+0x998` / `+0x9a0` | the nodes and their count |
| `+0x9f8` / `+0xa00` | the sectors and their count |
| `+0xa08` / `+0xa10` | the links and their count |
| `+0xa18` | the node under the mouse |
| `+0xa20` | the picture of a highlighted node |
| `+0xa50`, `+0xa58` / `+0xa60` | the node a path is shown to, the path's nodes and their count (§8) |
| `+0xa68` / `+0xa70` | the nodes `HighlightRewardNodes` marks and their count |
| `+0xa90..+0xa9c` | the pending costs: red, green, blue, purple |
| `+0xa8c` | when the links being lit are done |
| `+0xac8` | the sound of a sector completed, `PlayUIPrimalMatrixSFXVectorComplete` |
| `+0xed0` / `+0xed8` / `+0xee8` | the scene behind the graph, its model and the texture it is drawn into (§9) |

A node:

| Offset | Content |
|---|---|
| `+0x10` / `+0x14` | its centre |
| `+0x20` / `+0x24` / `+0x30` / `+0x34` | its box: left, top, right, bottom; the whole hex, 64 and 55.42562 to each side |
| `+0x40` / `+0x44` | its state (`CodeEnumPrimalMatrixNodeState`) and its rank in the window |
| `+0x48 + cell * 0x30` | its button's cells (§6) |
| `+0x1e4` | flags: 0x10 enabled, 0x40 pressed, 0x80 under the mouse |
| `+0x1e6` bit 0 | focused |
| `+0x1e8` | its visual type (`CodeEnumPrimalMatrixNodeVisualType`) |
| `+0x1f0` | its reward's icon (§6) |
| `+0x250` | the window attached to it |

Its button lies in its box less 2 on each side, cut to whole numbers.

A link and a sector's path are alike: the two nodes (`+0x00`, `+0x08`), whether it is lit (`+0x18`), the end it grows from
(`+0x1c`) and when that ends (`+0x24`); a link has its angle at `+0x10`, a path its side at `+0x14`. A sector has its centre
at `+0x10` / `+0x14`, its state at `+0x40` and its paths at `+0x48`, counted at `+0x50`.

## 2. Hex layout

The hexes are flat-topped with a side of 64 (`DAT_140c4b068`) `[code]`. With `positionX` and `positionY` of
`PrimalMatrixNode.tbl` as column and row, a hex's centre in graph space is

```
x = 96 * column
y = 64 * sqrt(3) * (row + column / 2)      (110.85125 per row)
```

`[table]` `[capture]`: every node, link and sector of the real client's window (1758 x 971) is where this puts it, with
hex (0, 0) in the middle of the window at the zoom it opens with, 1. The neighbours of a hex, clockwise from the one
above, are at (0, -1), (1, -1), (1, 0), (0, 1), (-1, 1), (-1, 0), the order of `DAT_140c49e40`.

`primalMatrixNodeTypeEnum` is 0 for a node on a sector's ring, 1 for a sector and 2 for a bridge between sectors
`[table]`.

Two neighbouring nodes on the same sector's ring are joined by that sector's path between them, any other two
neighbours by a link `[code]` (`FUN_1406dfad0`). Both go from the node in the lower column, or the lower row of one column,
to the other (`FUN_1406df7e0`). In the stock table that is 96 paths, six round each of 16 sectors, and
48 links, all of them at a type 2 node `[table]`.

## 3. Order of the paint `[code]`

1. The texture at `+0xee8`, once loaded, over the client rect, white.
2. Raise; the transform at `+0x410` is applied to all that follows.
3. The links (§4).
4. Raise; the sectors, each with its paths one higher (§5).
5. Raise; the highlighted nodes' picture over each one's box: those at `+0xa68` when there are any, else, with
   `+0xa50` set, those of the path at `+0xa58`.
6. Raise; the nodes (§6).

## 4. Links `[code]`

A link is drawn turned by its angle about its first node's centre, from there to the second one's, 23 high (`DAT_140c53cb0`)
and centred on the line. A lit one takes `Connector_Bridge_Active`, another `Connector_Bridge_Inactive`. One that
is being lit draws the unlit picture and, a raise above, the lit one clipped to the share of the time gone by
(`(duration - (end - now)) / duration`, the duration `DAT_140c53d10` being 200 ms), from its first node (direction 0) or its second (1).

## 5. Sectors `[code]`

A sector's picture covers 192 to each side of its centre and 166.27686 above and below (three hexes each way), by its
state: `Sector_Base_Locked` (0), `_Unlocked` (1) or `_Completed` (2). Unless it is completed its paths follow, a raise higher. For the path from
node `A` to node `B`:

| Side | From, to | left, top, right, bottom | `Connector_Sector..._Active` |
|---:|---|---|---|
| 0 | top, upper right | `A.x`, `A.top`, `B.right`, `B.y` | `TopRight` |
| 1 | upper right, lower right | `A.x`, `A.y`, `B.right`, `B.y` | `WideRight` |
| 2 | bottom, lower right | `A.x`, `B.y`, `B.right`, `A.bottom` | `BottomRight` |
| 3 | lower left, bottom | `A.left`, `A.y`, `B.x`, `B.bottom` | `BottomLeft` |
| 4 | upper left, lower left | `A.left`, `A.y`, `B.x`, `B.y` | `WideLeft` |
| 5 | upper left, top | `A.left`, `B.top`, `B.x`, `A.y` | `TopLeft` |

A lit path is drawn whole, one being lit through a growing triangle mask (renderer `+0x78`), any other not at all.

## 6. Nodes `[code]`

In order, for each node:

1. its reward's icon, if it has one, 20 to each side of its centre, then a raise. Of the four slots of the class's
   `PrimalMatrixReward` row the icon is the unlocked ability's (type 4, the last slot winning) when the Ability Book has
   it, else `IconSprites:Icon_ItemMisc_PrimalMatrix_AP` with an ability point (2), else `..._AMP` with an AMP point (3),
   else none;
2. its button. The cell is Disabled (4) when the window or the node is disabled; else PressedFlyby (3),
   Flyby (2) or Pressed (1) by the flags; else Focused (5) or Normal (0);
3. when its rank is not the saved one, a raise and `Node_Red_Pending`, `Node_Green_Pending`, `Node_Blue_Pending` or
   `Node_Purple_Pending` over the box, by its visual type; a Mixed node takes the green one;
4. when the zoom is at least 1 (`DAT_140c53c50`) and the node is not locked, a raise and `NodeRank_Base` from
   (`x - 10`, `bottom - 25.5`) to (`x + 10`, `bottom - 2.5`) of the button's rect, then a raise and the rank as `%d` in
   `CRB_Header9`, centred both ways. Its colour
   is `DAT_140c53ff0` at the row's `maxAllocations`; `DAT_140c53f30` when a cost of the row plus the window's pending cost
   is more than the player holds of that essence (`world + 0x1648` red, `+0x1650` blue, `+0x1658` green, `+0x1660`
   purple); else `DAT_140c53e70`.

The buttons start as `PrimalMatrix:Node_Blue_Button`; `SetNodeButtonTemplate` gives each visual type and state its own.
All picture names in §4 to §6 are the `PrimalMatrix` sheet's.

The rank colours are filled in when the client starts, from three of a row of plain colours: `DAT_140c53e70` from
`DAT_140c77820` = (0, 1, 0, 1) and `DAT_140c53f30` from `DAT_140c77810` = (1, 0, 0, 1). The fourth number is the alpha: the
window outline of `FUN_1400cf460` halves it in the same colours `[code]`. So the rank is green, and one that costs too much
is red. **PROVISIONAL**: that the first number is red, which only tells the second colour from blue; and `DAT_140c53ff0`,
from `DAT_140c777f0`, whose value is not read. Openstar takes the grey (0.5, 0.5, 0.5, 1), since it stands between
(0.25, 0.25, 0.25, 1) at `DAT_140c777e0` and (0.75, 0.75, 0.75, 1) at `DAT_140c77800`.

## 7. Ranks and states `[code]`

The ranks are the window's own. `Revert` (`FUN_1406e6b70`), which the stock addon calls on `PrimalMatrixUpdated`, takes the
saved ones back, sets the pending costs to 0 and works every state out again:

- a node with a rank is started (2) below its `maxAllocations` and completed (3) at it; one without is unlocked (1) when it
  is the starter or a neighbour has a rank, else locked (0);
- a link or path is lit when both its nodes are in state 2 or 3.

A click, the release of a button over the node it went down on (`FUN_1406e73e0`), does nothing while links are being lit.
Otherwise:

| State | Button | Effect |
|---|---|---|
| 1, 2 | left | `CantAffordNodeAllocation(id)` when the next rank costs too much, else one rank more |
| 2, 3 | others | one rank less, not below the saved one; if the tree would break the rank stays, with `NodeDeallocationPrevented(id)` |

A changed rank adds to or takes from the pending costs (`FUN_1406e4e90`) and fires
`NodeAllocationChanged(id, old, new)` at once. The first rank of a node lights the links and paths from its neighbours in
state 2 or 3 for 200 ms, growing towards it, and only then changes the states round it (`FUN_1406e2510`); without such a
neighbour they change at once. A node back at rank 0 puts its links out.

A sector is locked while all its nodes are, completed when they all are, else unlocked (`FUN_1406e51a0`). `Revert` works all
of them out; besides that a sector's state only follows a node on its own ring that gets its first rank through a link,
gets completed, or loses a rank when it was completed. So a sector whose first node a bridge unlocks looks locked until
that node has a rank. A sector completed by a rank plays the sound at `+0xac8`.

The next rank costs too much when, for an essence the row asks for, the pending cost plus the row's is more than the player
holds, the test of the rank's colour (`FUN_1406e4e00`). The tree breaks when a node left without a rank has a neighbour,
other than the starter, with a rank and for which `FUN_1406e6720` fails (`FUN_1406e6800`). **PROVISIONAL**: that is not
read, and is taken to ask whether the neighbour is still joined to the starter through nodes with a rank.

## 8. View and input `[code]`

- **Drag** (`FUN_1406e70a0`, `FUN_1406e4c60`): any button takes hold of the graph wherever it goes down, and the pan follows
  the mouse. The window gets no `MouseMove` meanwhile and its buttons do not see the mouse. The press also presses the
  node under it, but not the left button a locked one.
- **Node under the mouse** (`FUN_1400c3f20`): the one in whose button's rect the mouse is, on a part of the picture with an
  alpha above 0.25. Openstar takes the hex for the picture.
- **Wheel** (`FUN_1406e7ec0`): the zoom to move towards goes a step of 0.2 (`DAT_140c53b30`) up or down, between 0.6
  (`DAT_140c53b90`) and 1 (`DAT_140c53bf0`), whatever the wheel's distance. There is no `MouseWheel` event.
  `FUN_1406e2510` moves the zoom four steps a second. The window opens as close as it goes, the only zoom that shows ranks.
- **Keys** (`FUN_1406e4a80`): Home puts the origin back in the middle, the arrows move it by 10, End is only swallowed.
  Openstar does not have these.
- **Path to a locked node** (`FUN_1406e66a0`): a press of any button but the left on a locked node shows the way to it, the
  stock tooltip's "Right-click to map shortest path", with the picture of the highlighted nodes (§3). The node's button
  stays down, and the next click on it takes the way back before it counts as a click. The way is worked out again when
  ranks change, and is gone when there is none. It is the nodes after the last one in state 2 or 3, the locked one
  included. The search (`FUN_1406e5500`) starts from all nodes in state 2 or 3 and always goes on from the found node
  with the fewest hexes to the goal, not counting the way there: it is not always the shortest. With no rank in the
  matrix there is no way.

The natives:

| Native | Effect |
|---|---|
| `GetZoom` (`FUN_1406ea5f0`) | the zoom at `+0x470` |
| `SetZoom(zoom)` (`FUN_1406ea630`), `ResetZoom()` (`FUN_1406ea6f0`) | the zoom at once, within the limits (`FUN_1406e47a0`), or 1; the pan stays |
| `GetPan` (`FUN_1406ea730`), `SetPan(x, y)` (`FUN_1406ea9b0`) | `{ nX, nY }`, `+0x450` and `+0x454`; `FUN_1406e4880` with the two |
| `GetMousePointToHexCoord(x, y)` (`FUN_1406ea2b0`) | `{ nX, nY }`, the three hex axes rounded and the one furthest off worked out from the others (`FUN_1406df8a0`) |
| `GetNodeAtHexCoord(x, y)` (`FUN_1406e99b0`) | the node's table with the window's own rank, or nil |
| `SetNodeButtonTemplate(type, state, sprite)` (`FUN_1406eaad0`) | an error "Invalid node type" above 5 or "Invalid node state" above 3; one left out counts as 6 or 4 |
| `HighlightRewardNodes(type, id)` / `UnhighlightRewardNodes()` (`FUN_1406ed970` / `FUN_1406eda20`) | the nodes with that reward for the player's class (`FUN_1406e6ed0`): any for AbilityPoint (2) and AMPPoint (3), the one with that object for 1, 4 and 5, none for other types; none at all |
| `AttachWindowToNode(id, window)` / `DetachWindowFromNode(id)` (`FUN_1406ed830` / `FUN_1406ed8e0`) | the node's window, one each, moved with `FUN_1400cc900` to the node's centre plus the pan, cut to whole numbers and without the zoom, now and whenever the pan changes (`FUN_1406e52a0`, `FUN_1406e4880`); no window (`FUN_1406e5380`) |

`FUN_1406e4880` keeps the pan in whole numbers between `left - w` and `right + w`, and the same for the height, when the
switch at `DAT_140c53e30` is on: `left` and `right` are the bounds at `+0x400`, set for the middle of the window as it was
made, and `w` is half their distance times the zoom.

**PROVISIONAL**

- The value of `DAT_140c53e30` is not read; Openstar does not limit the pan.
- An attached window is centred on its point (`FUN_1400cc900` is not read).
- Of found nodes as near to the goal, the path's search takes the one found first (the heap's `FUN_14030a510` and
  `FUN_14030a5f0` are not read).
- The form's `IgnoreMouse` does not keep the mouse from the window: the paint has a cell for the node under it and the
  stock addon fills its tooltip from the window's `MouseMove`.

## 9. Behind the graph `[code]`

The texture at `+0xee8` is a 3D scene of the client's own, the window's size, not a sprite: the model
`Art\Prop\BackgroundUI\Parallax\PRP_Parallax_UI_Fractal_000.m3` playing sequence 150, seen with a field of view of 24.75
degrees from a camera set by `DAT_140c54170`, `DAT_140c54230` and `DAT_140c540b0`, lit by `DAT_140c542f0`,
`DAT_140c543b0` and `DAT_140c54470`. A click on a node and `Revert` play one of four further animations (`DAT_140b3fc00`,
by the node's id & 3). It is the drifting particles and the net of triangles of the real client's window `[capture]`. The
sheet's `Background_1` to `Background_3` are loaded too, but the paint does not draw them. Openstar draws nothing there.

Its camera moves with the pan and the zoom (`FUN_1406e2eb0`).

## 10. Not built

Saving the ranks: the stock addon gives an `ActionConfirmButton` the type `SavePrimalMatrix` (41). What it sends has no spec
yet. Openstar does not have the action and sends nothing, so ranks given in the window are lost with it.
