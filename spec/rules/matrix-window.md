---
title: The Matrix Window (the Primal Matrix's hex graph)
status: derived
date: 2026-12-22
client_functions:
  - FUN_1406e3490
---

# The matrix window

`Apollo.MatrixWindow` (vtable `0x140b720d0`, method table `0x140c5e970`, constructor `FUN_1406dfad0`) shows the player's
Primal Matrix as a graph of hexes. This is what its paint, `FUN_1406e3490`, does in build 16042. Only the paint is
read: what fills the fields it reads is marked where it is known from the tables or the real client's window instead.
Openstar: `crates/ui/src/matrix.rs` (layout, drawing) and `crates/lua/src/primal_matrix.rs` (contents, natives).

`DAT_140c65680` is the renderer, as in [`window-drawing.md`](window-drawing.md); "raise" is its depth step.

## 1. The object `[code]`

| Offset | Content |
|---|---|
| `+0x1c` bit 3 | the window is enabled |
| `+0x2cc..+0x2d8` | the client rect |
| `+0x410` | the matrix from graph space to the screen: zoom and pan |
| `+0x470` | the zoom |
| `+0x478` / `+0x4a8` / `+0x4d8` | a sector's picture: locked, unlocked, completed |
| `+0x538` / `+0x568` | a link's picture: not lit, lit |
| `+0x598 + side * 0x30` | a sector path's picture, by side (§5) |
| `+0x778` / `+0x7a8` | the rank's backing and its font |
| `+0x850 + visual * 0x30` | the picture over a node whose rank is not saved, by visual type |
| `+0x998` / `+0x9a0` | the nodes and their count |
| `+0x9f8` / `+0xa00` | the sectors and their count |
| `+0xa08` / `+0xa10` | the links and their count |
| `+0xa20` | the picture of a highlighted node |
| `+0xa50`, `+0xa58` / `+0xa60` | whether a path is shown, its nodes and their count |
| `+0xa68` / `+0xa70` | the nodes `HighlightRewardNodes` marks and their count |
| `+0xa90..+0xa9c` | the pending costs: red, blue, green, purple |
| `+0xee8` | a texture behind the graph |

A node:

| Offset | Content |
|---|---|
| `+0x10` / `+0x14` | its centre |
| `+0x20` / `+0x24` / `+0x30` / `+0x34` | its box: left, top, right, bottom |
| `+0x40` / `+0x44` | its state (`CodeEnumPrimalMatrixNodeState`) and its rank in the window |
| `+0x48 + cell * 0x30` | its button's cells (§6) |
| `+0x1e4` | flags: 0x10 enabled, 0x40 pressed, 0x80 under the mouse |
| `+0x1e6` bit 0 | focused |
| `+0x1e8` | its visual type (`CodeEnumPrimalMatrixNodeVisualType`) |
| `+0x1f0` | its reward's icon |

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
`[table]`: each sector's six neighbours are nodes of type 0, and the purple nodes are the ones of type 2.

## 3. Order of the paint `[code]`

1. The texture at `+0xee8`, once loaded, over the client rect, white.
2. Raise; the transform at `+0x410` is applied to all that follows.
3. The links (§4).
4. Raise; the sectors, each with its paths one higher (§5).
5. Raise; the highlighted nodes' picture over each one's box: those at `+0xa68` when there are any, else, with
   `+0xa50` set, those of the path at `+0xa58`.
6. Raise; the nodes (§6).

## 4. Links `[code]`

A link is drawn turned by its angle about its first node's centre, from there to the second one's, a tunable high
(`DAT_140c53cb0`) and centred on the line. A lit one takes the picture at `+0x568`, another the one at `+0x538`. One that
is being lit draws the unlit picture and, a raise above, the lit one clipped to the share of the time gone by
(`(duration - (end - now)) / duration`, `DAT_140c53d10`), from its first node (direction 0) or its second (1).

## 5. Sectors `[code]`

A sector's picture covers 192 to each side of its centre and 166.27686 above and below (three hexes each way), by its
state: 0 locked, 1 unlocked, 2 completed. Unless it is completed its paths follow, a raise higher. For the path from
node `A` to node `B`:

| Side | From, to | left, top, right, bottom |
|---:|---|---|
| 0 | top, upper right | `A.x`, `A.top`, `B.right`, `B.y` |
| 1 | upper right, lower right | `A.x`, `A.y`, `B.right`, `B.y` |
| 2 | bottom, lower right | `A.x`, `B.y`, `B.right`, `A.bottom` |
| 3 | lower left, bottom | `A.left`, `A.y`, `B.x`, `B.bottom` |
| 4 | upper left, lower left | `A.left`, `A.y`, `B.x`, `B.y` |
| 5 | upper left, top | `A.left`, `B.top`, `B.x`, `A.y` |

A lit path is drawn whole, one being lit through a growing triangle mask (renderer `+0x78`), any other not at all.

## 6. Nodes `[code]`

In order, for each node:

1. its reward's icon, if it has one, 20 to each side of its centre, then a raise;
2. its button over its box. The cell is Disabled (4) when the window or the node is disabled; else PressedFlyby (3),
   Flyby (2) or Pressed (1) by the flags; else Focused (5) or Normal (0);
3. when its rank is not the saved one, a raise and the pending picture of its visual type over the box;
4. when the zoom is at least a tunable (`DAT_140c53c50`) and the node is not locked, a raise and the rank's backing from
   (`x - 10`, `bottom - 25.5`) to (`x + 10`, `bottom - 2.5`), then a raise and the rank as `%d`, centred both ways. Its colour
   is `DAT_140c53ff0` at the row's `maxAllocations`; `DAT_140c53f30` when a cost of the row plus the window's pending cost
   is more than the player holds of that essence (`world + 0x1648` red, `+0x1650` blue, `+0x1658` green, `+0x1660`
   purple); else `DAT_140c53e70`.

The stock addon gives each visual type and state its button with `SetNodeButtonTemplate`.

**PROVISIONAL**, until the functions that fill the window are read:

- The pictures are the ones the `PrimalMatrix` sheet names for these parts: `Sector_Base_*`, `Connector_Bridge_*`,
  `Connector_Sector*_Active`, `Node_Pathfinding`, `Node_*_Pending` (`Prismatic` for the Mixed type), `NodeRank_Base`.
- A node's box is 62 to each side of its centre and 53.69 above and below: on the real client the nodes are 0.97 of a
  full hex, within 0.01 `[capture]`.
- Links join a type 2 node to each of its neighbours `[table]` `[capture]`. Links and paths are taken as lit between two
  nodes with a rank.
- A sector is taken as completed when all six nodes are, and as locked while all are.
- The icon is the unlocked ability's for an AbilityUnlock reward, `PrimalMatrix_AP` and `PrimalMatrix_AMP` for ability and
  AMP points and none for the others `[capture]`.
- The link's height, the zoom that shows ranks, their font and their colours are Openstar's own.
- What `+0xee8` holds is not known. The real client shows drifting particles and a net of lit triangles there
  `[capture]`, which is none of the sheet's `Background_1` to `Background_3`. Openstar draws nothing.

## 7. Not read

The input handlers (`FUN_1406e6b70`, `FUN_1406e73e0`): zooming with the wheel, panning by dragging and allocating by
clicking. Openstar does none of them. It takes the form's `IgnoreMouse` as not keeping the mouse from the window, since
the paint has a cell for the node under the mouse and the stock addon fills its tooltip from the window's `MouseMove`.
