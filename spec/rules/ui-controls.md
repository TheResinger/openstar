---
title: UI Controls (which button is checked, and the colours of labels, prompts, rows and markup)
status: partial
date: 2026-12-22
client_functions:
  - FUN_140131880
  - FUN_140131e90
  - FUN_14013f0d0
  - FUN_140160a20
  - FUN_1401610d0
---

# UI Controls (which button is checked, and the colours of labels, prompts, rows and markup)

What the forms' attributes mean where the client combines them. `[code]` is read from the client function named,
`[lua]` from the stock addons and forms, `[capture]` measured on screenshots of the unmodified client, whose UI is
drawn unscaled, so a glyph's solid pixels have the exact text colour.

## 1. A button and its attached window

- `Button:AttachWindow(wnd)` (`FUN_140131e90`) records the window on the button (`+0x618`) `[code]`.
- Every write of the check state (`SetCheck`, `FUN_140131880`, and a click) shows the attached window when checked and
  hides it when not, even when the state does not change `[code]`.
- The other way round, a check button with an attached window is **checked while that window is shown**, whoever
  showed it `[lua][capture]`:
  - The Abilities window attaches `AbilityBuilderMain` to `AbilityBuilderTabBtn` and `AMPBuilderMain` to `AMPTabBtn`,
    and the Social window its four frames to the `Splash*Btn` tabs. No script checks a tab when the window opens. The
    form leaves one page of each visible, and the client lights that page's tab.
  - The Social window changes page with `Show` on the frames alone (`ToggleGuild`), and the client then lights the
    Guild tab.
  - `GuildRoster.lua:696`, `CirclesMain.lua:608` and `CommunitiesMain.lua:602` uncheck by hand the buttons whose
    windows they hid, with the comment "Since we aren't using AttachWindow".
- It is the window's own shown flag that counts, not whether its ancestors are shown.

**PROVISIONAL:** when the client copies the state (in `Show`, each frame, or as it draws), that no `ButtonCheck` /
`ButtonUncheck` event comes of it, and that `IsChecked` reads the same state. The reader of `+0x618` has not been found.

## 2. Button labels

- A button's label has the colour of its state: `NormalTextColor`, `PressedTextColor`, `FlybyTextColor`,
  `PressedFlybyTextColor`, `DisabledTextColor` `[lua][capture]`.
- With `DrawAsCheckbox` the label has the window's `TextColor` instead, checked or not `[capture]`:

  | Window | Button | `TextColor` | Measured |
  |--------|--------|-------------|----------|
  | Quest Log | FINISHED | `d3b285` | `d3b285` |
  | Achievements | PLAYER (checked), GUILD (unchecked) | `d3b285` | `d3b285` both |
  | Challenges | SHOW ALL (checked), COOLDOWN (unchecked) | `31fcf6` | `31fcf6` both |
  | Tradeskills | SHOW LOCKED | `d3b285` | `d3b285` |

  **PROVISIONAL:** the same colour under the mouse and disabled, which no screenshot shows.
- The label is inset by `ButtonTextXMargin` and `ButtonTextYMargin`. With `DrawAsCheckbox` the X margin counts from the
  box's edge, with no other gap `[capture]`: 0 in Tradeskills, 2 in the Quest Log and Challenges.
- A button with no `ButtonTextXMargin` has **5** `[capture]`: the Achievements and supply satchel check boxes, and the
  Character window's `AttributeExpanderBtn`, which is not a check box. **PROVISIONAL:** no `ButtonTextYMargin` is 0.

## 3. Edit box prompts

An EditBox's prompt has its `PromptColor`. Without one it is opaque `ff808080`, whatever the box's `TextColor`
`[capture]`: Challenges, Tradeskills, the supply satchel and the support ticket, over different backgrounds.

## 4. Grid rows

- A cell in the Normal state has its own colour (`cell + 0xa0`, `FUN_1401610d0`), in the other states the grid's
  `Text<State>Color` `[code]`. A cell's own colour starts as the grid's `TextNormalColor` `[capture]`: the support
  ticket's rows are `31fcf6`, its `TextNormalColor`, with columns whose `TextColor` is `2f94ac`.
- A column's `TextColor` (`+0x4c`) is its header's (`FUN_140160a20`) `[code]`.

## 5. MLWindow text

- Plain text from `SetText` has the window's `TextColor` `[capture]`: the Quest Log's `EpisodeSummaryTitle`
  (`UI_TextHoloBodyCyan`, `418c80`).
- Markup from `SetAML` has the colour its elements name, and **white** where none does, not the window's `TextColor`
  `[capture]`: the Quest Log's `EpisodeSummaryProgText`, "(0/2)", is `ffffff` in a window whose `TextColor` is
  `31fcf6`. `FUN_14013f0d0` starts each element's style from the document's `[code]`.

**PROVISIONAL:** only that one window shows it; `SetDoc` is taken to be the same. Markup passed to `SetText` or written
in the form is not measured, and keeps the window's `TextColor` in Openstar.
