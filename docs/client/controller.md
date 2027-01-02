# Playing with a controller

The original client has no controller support: this is Openstar's own. Connect a controller and use it. With none connected,
nothing changes for keyboard and mouse. Both stay live, and whichever you used last decides whether the screen shows keys
or buttons.

An Xbox, a PlayStation or a Steam Deck controller shows its own buttons. Through Steam Input the game sees an Xbox controller
whatever is connected; set `glyphs` in the settings if the wrong buttons are shown.

## The buttons

```{include} ../CONTROLLER.md
:start-after: "## Default layout"
:end-before: "Each entry is an existing"
```

## Fighting

- **Targets** are picked in a cone in front of the camera. R3 takes the best enemy in it, and the D-pad goes to the next one on
  either side. An attack pressed with no target takes the best enemy by itself; `auto_target` turns that off.
- **Abilities placed on the ground:** the first press shows the circle and the right stick moves it. The same button, or A,
  casts there. B gives it up.

## Windows

**View** turns cursor mode on and off. It also comes on by itself when a window that wants the mouse opens, such as the bags, a
vendor or the map, and it is always on in the login, character and Options screens. In it:

| | |
|---|---|
| Left stick | Moves the cursor; slower over anything to click |
| A | Left mouse button; hold it to drag |
| X | Right mouse button |
| Right stick | Scrolls |
| B | Escape |

Text still needs a keyboard, or the system's on-screen one.

## Settings and bindings

They are in `Openstar.Controller.toml` in [your user folder](configuration.md#where-your-settings-are). The client writes the
file the first time you use a controller, and reads it again within a second of a change, so you can tune it while you play.
The stock Options and Keybind windows do not show these settings. An addon can, through
[`OpenstarControllerLib`](../CONTROLLER_ADDON.md).

This is the file as it is first written:

```{literalinclude} ../../crates/client/src/controller.toml
:language: toml
```

To start afresh, delete it. If a change makes the file invalid, the settings stay as they were and the log has a warning.

How it is designed, and what is planned, is in [](../CONTROLLER.md).
