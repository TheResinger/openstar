---
title: UI Controls (which button is checked)
status: partial
date: 2026-12-22
client_functions:
  - FUN_140131880
  - FUN_140131e90
---

# UI Controls (which button is checked)

What the forms' attributes mean where the client combines them. `[code]` is read from the client function named,
`[lua]` from the stock addons and forms, `[capture]` seen on screenshots of the unmodified client.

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
