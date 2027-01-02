# Your first addon

This addon shows whether a controller is in use and the picture of the button that jumps. `/padstatus` shows and hides it. It
also loads in the original client, where it says that there is no controller support.

Make a folder `PadStatus` in the `Addons` folder of [your user folder](../client/configuration.md#where-your-settings-are), with
the three files below.

## `toc.xml`: what the addon is

```{literalinclude} ../examples/PadStatus/toc.xml
:language: xml
```

`APIVersion` must be `16`, or the client skips the addon as out of date. Scripts run in the order they are listed. Forms are
not listed: the script loads them.

## `PadStatus.xml`: its window

```{literalinclude} ../examples/PadStatus/PadStatus.xml
:language: xml
```

An edge is the parent's edge, plus the anchor point (0 to 1) of the parent's size, plus the offset in pixels. So this form is
260 by 60 pixels, centred near the top of the screen.

## `PadStatus.lua`: what it does

```{literalinclude} ../examples/PadStatus/PadStatus.lua
:language: lua
```

- `Apollo.RegisterAddon` hands the addon to the client, which calls `OnLoad` once every script has run.
- The XML loads in the background, and `OnDocLoaded` is called when it is there. Load forms from then on.
- `Apollo.RegisterEventHandler` calls a method of the addon each time the event comes ([](events.md)).
- `pcall(require, ...)` is how to ask for a library that may be missing.

## Try it

Enter the world, or type `/reloadui` if you are in it, then `/padstatus`. An error in an addon raises the game's error window
with a stack trace, and F9 shows how long each addon takes.

To keep your own settings out of it while you work, start the client with `OPENSTAR_USER_DIR` set to an empty folder.
