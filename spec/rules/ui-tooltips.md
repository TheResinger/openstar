---
title: UI Tooltips (which window's shows, when, where and how it is drawn)
status: derived
date: 2026-12-18
client_functions:
  - FUN_1400c3420
  - FUN_1400c7780
  - FUN_1400c84b0
  - FUN_1400cb3d0
  - FUN_1400cb690
  - FUN_1400ccb50
  - FUN_1400cccc0
  - FUN_1400cce60
  - FUN_1400ccfc0
  - FUN_1400cd180
  - FUN_1400cd300
  - FUN_1400cde40
  - FUN_1400d0f30
  - FUN_1400d23b0
  - FUN_1400d80e0
  - FUN_1400dd490
  - FUN_1400dd550
  - FUN_1400dd5e0
  - FUN_1400e13c0
  - FUN_1400e6730
  - FUN_1400e67a0
  - FUN_1400e6d10
  - FUN_1400e7c40
  - FUN_1400e7df0
  - FUN_1400e8390
  - FUN_140116830
  - FUN_14012ab80
  - FUN_14012ac90
  - FUN_14012b670
  - FUN_140141910
  - FUN_1401625a0
  - FUN_140425570
  - FUN_140505e40
  - FUN_1405b31f0
  - FUN_1405b9fa0
  - FUN_1405c8bb0
  - FUN_1406c8860
  - FUN_1406cde90
  - FUN_1406d31c0
  - FUN_1406da6a0
---

# UI tooltips

Read from the decompilation of build 16042. Implemented in `crates/ui/src/tooltip.rs` (state, placement, drawing) and
`crates/lua/src/window.rs` (events, window methods, documents).

## 1. A window's tooltip (`wnd + 0x2a8`)

| Offset | Content | Set by |
|---|---|---|
| `+0x00` | raw text | a form's `Tooltip` / `TooltipId` without `TooltipFont` or `TooltipColor` (`FUN_1400ccd40`) |
| `+0x08` | document | `SetTooltip`, `SetTooltipDoc` (vtable `+0x1e8`, `FUN_1400cce60`), or the form's text with a font or colour (`FUN_1400ccb50`) |
| `+0x18` | form | `SetTooltipForm`, `LoadTooltipForm` (vtable `+0x208`, `FUN_1400ccfc0`) |
| second document and form | beside the first | the `Secondary` methods (vtable `+0x1f0`, `+0x210`) |

- Setting a document clears the text and **destroys** the form; setting a form clears the text and the document and
  destroys the form it replaces. nil clears. The secondary pair does the same to itself. Destroying a window destroys
  its tooltip forms.
- `SetTooltipForm` returns false and does nothing for a form that has a parent, else true. It sets the form's flag
  `0x10`: such a top-level window is left out of the normal drawing and of hit testing. The `TooltipForm="1"`
  attribute alone does not.
- `LoadTooltipForm(file|xml, strForm, tHandler)` (`FUN_1400d80e0`) loads the form with no parent, sets it and returns
  it.
- `SetTooltip(str)` (`FUN_1400dd490`): "" clears; a leading `<` is markup; anything else is one paragraph in the
  window's `TooltipFont` and `TooltipColor`.
- `SetTooltipToWindow(wnd)` (`FUN_1400dd550`) copies the other window's document, and its second one if it has one.
- `SetTooltipType(n)` (`FUN_1400dd5e0`) writes `wnd + 0x2a4`: 0 `OnCursor` (also without the attribute), 1 `NavText`,
  2 `UserDraw`, 3 `DynamicFloater` (names at `0x140a33380`).

## 2. Which window's shows

The window system keeps the tooltip window (`+0xb60`), the seconds since the mouse moved (`+0xb58`) and whether a
tooltip was drawn last frame (`+0xb5c`).

1. Each mouse move (`FUN_1400e67a0`, message 0x200) sets the seconds to 0 and the tooltip window to none.
2. The move goes to the strata topmost first, their roots topmost first, skipping tooltip forms and transparent roots
   (`FUN_1400e6d10`); within a window to the children topmost first, then the window (`FUN_1400c84b0`). A hidden
   window gets nothing. A disabled one gets it only with `ShowDisabledTooltips`, and its children do not.
3. A window with the hover bit (`FUN_1400d0f30`: the mouse in its rect, and in its parent unless `NoClip`;
   `IgnoreMouse` does not matter) generates its tooltip (vtable `+0x80`, section 3), then is offered
   (`FUN_1400e6730`, from `FUN_1400d23b0`). The move goes on to the windows beneath.
4. An offered window becomes the tooltip window if there is none yet and it has a primary tooltip
   (`FUN_1400c3420`), or it is `Overlapped` without `DoNotBlockTooltip`. The latter stops the windows beneath even with
   no tooltip of its own.

## 3. `GenerateTooltip(eToolTipType, ...)`

Window event 0x38, sent through vtable `+0x78` (`FUN_1400cde00`).

| Window | Type | Arguments | Sent |
|---|---|---|---|
| any (`FUN_1400cde40`) | 0 Default | `x, y` in the window | while it has no tooltip |
| Grid (`FUN_1401625a0`, from its mouse move `FUN_140163280`) | 1 Grid | `row, column`, both from 0 | when the mouse enters another cell |
| ActionBarButton (`FUN_1406c8860`), an ability or other spell shortcut (`FUN_1405c8bb0`) | 4 Spell | the spell | while it has no tooltip |
| the same, an item shortcut | 2 ItemData / 3 ItemInstance | the item, then 1 / its count | |
| the same, a macro shortcut | 8 Macro | its name | |
| the same, a pet command | 13 PetCommand | id, text | |
| the same, a built-in shortcut with no spell (`FUN_1405b31f0`) | 5 GameCommand | id, name (`FUN_1405b2fe0`) | |
| CashWindow (`FUN_140505e40`) | 10 Money | both amounts | once, until flag `+0x434` is cleared |
| BagWindow (`FUN_1406d31c0`, `bag-window.md`) | 3 ItemInstance | the item | when the mouse enters a cell with another item |
| ItemSlotWindow (`FUN_1406d9120`, `item-slot-window.md`) | 3 ItemInstance | the item or nil, then 0 | at every move in its client rect, then type 0 while it has no tooltip |
| BuffWindow, an icon of a BuffContainerWindow (`FUN_1405b9fa0`, `buff-windows.md`) | 4 Spell | the buff's spell | also with a tooltip; nothing without a buff |
| vtable `0x140b70e40` (`FUN_1406cde90`) | 2, 10, 4, 12 Xp, 11 TradeSkill, 9 Reputation | by what it shows | at most once a second |
| AbilityItemWindow (vtable `0x140b717b0`, `FUN_1406da6a0`) | 4 Spell | its ability's `Spell4` at the current tier (`FUN_1403bad30`), tier 1 when not in the action set | also with a tooltip; nothing without an ability |
| the world tooltip container (`FUN_140425570`) | 7 UnitOrProp | the unit under the mouse, the prop's name or "" | each frame, below |

An ActionBarButton without a shortcut clears its tooltip. A grid clears its own over the header; a cell with a document
of its own, or with text that did not fit, shows that instead of sending the event.

**The world tooltip.** Each frame the in-game UI (`FUN_140425570`), unless the tooltip window has a tooltip or lacks
`DoNotBlockTooltip`, sends type 7 to the window `GameLib.SetWorldTooltipContainer` gave it and offers it.

## 4. When (`FUN_1400e7c40`, after the normal windows)

- The tooltip window is released if it or an ancestor is hidden, or its opacity is 0.
- Its tooltip is drawn if a tooltip was drawn last frame, or it has `IgnoreTooltipDelay`, or the mouse has rested
  longer than `ui.TooltipDelay` (0.2 s; 0 to 20).

## 5. Where (`FUN_1400e7df0`)

**Sizes** (`FUN_1400cd300`, `FUN_1400cd440`): a form's rect; a document's extent, from its leftmost block to its
rightmost and down to its lowest (`FUN_140141910`), laid out in 320 or `StartTooltip`'s width; the text laid out in 320,
plus 1 each way. Text and documents add the margins of the `CRB_TooltipBasic` template (its border's size when it has no `UseMargins`; `FUN_1400e13c0`). `total` is the first width,
plus the second and 2 between them; `tall` the larger height.

| Type | x | y |
|---|---|---|
| `OnCursor` | mouse + 32; past the right edge, mouse − total | mouse; past the bottom, screen − tall |
| `DynamicFloater` | the right edge of the window's top-level window; past the screen, its left edge − total; at least 0 | mouse − tall / 2; past the bottom, screen − tall; at least 0 |
| `NavText` | the nav text anchor's left edge growing right (flag 0x100), else its right edge growing left | its top edge growing down (flag 0x200), else its bottom edge growing up |

The second tooltip goes 2 to the right of the first, tops level. If the first's left edge is left of the mouse the two
change places, so that the first stays next to the mouse.

## 6. Drawing (`FUN_1400e8390`)

A form is moved to its rect (points 0) and drawn like any window. A document or text is drawn inside the
margins of the `CRB_TooltipBasic` template; raw text in the font `CRB_InterfaceSmall` and the colour `TooltipText`, wrapped.

## 7. Documents (`XmlDoc`)

- `StartTooltip(nWidth)` (`FUN_14012ab80`): in an empty document, a root element `Tooltip` with that `Width`.
- `AddLine(strText, crColor, strFont, strAlign)` (`FUN_14012ac90`): a `<P>` with `TextColor` (`FFFFFFFF`), `Font`
  (`Default`) and `Align` (`Left`); the text is markup. A nil text adds nothing.
- `AppendText(strText, crColor, strFont, tAttributes, strElement)` (`FUN_14012b670`): a `<T>` onto the last line; the
  text is plain.
- `AppendImage(strImage, nWidth, nHeight)` (`FUN_14012bbd0`) and `AppendDoc(doc)` (`FUN_14012bf70`) append to the last
  line too.

## 8. Sizing a form to its text

`ToolTips.lua` sizes a form by adding up its parts, and its sums depend on two things about layout:

- `MLWindow:SetHeightToContentHeight(nExtra)` (`FUN_140116830`) sets the bottom offset to the top offset plus the
  content's height plus `nExtra` (0 when left out), whatever the edges are anchored to. It returns the content's width
  and that height.
- A window's rect is kept until it is invalidated (`FUN_1400cb3d0`, bit 0x80 of `wnd + 0x1d`). Changing a window's
  anchors invalidates it and the windows in it (`FUN_1400cb690` over the list at `+0x230`, which `FUN_1400c7780` fills
  with the children), not its siblings. A sibling whose named edge follows it keeps its old rect until their parent
  changes. The spell tooltip subtracts the height its hidden `BottomDataBlock` had before the description was sized.

## Open

- `[unproven]` What places a following window again on screen when only its controller moved (the objective tracker's
  buttons below its list). Openstar does it when it draws the next frame.
- Openstar places a following window again when anything of its own changes, also its text or visibility; the client
  only when its anchors do.

- `[unproven]` When the client drops an ActionBarButton's tooltip after its shortcut changes. Openstar drops it when the
  button's icon changes.
- `[unproven]` What clears the CashWindow's flag; taken to be a change of its amounts.
- `[unproven]` `AppendText`'s default colour (`DAT_140c777d0`).
- Not built: images and tables in documents, the grid cells' own documents and cut-off text, the macro, pet command and
  item shortcut types, the bag, buff and `0x140b70e40` windows, the name of the prop under the mouse.
