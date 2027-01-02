# The controller's settings, for an addon

`OpenstarControllerLib` lets an addon show and change what `Openstar.Controller.toml` holds: the settings and the buttons'
bindings (`docs/CONTROLLER.md`). It is Openstar's own. The original client has no such library, so an addon that is to load
there as well asks first:

```lua
local bHas, Lib = pcall(require, "OpenstarControllerLib")
```

It is there in the world, not on the login and character screens. As with any addon, `toc.xml` needs
`APIVersion="16"`, or the client skips it as out of date.

## How a change goes

`SetSetting`, `SetBinding` and `ResetToDefaults` ask for a change. It is in effect and in the player's file the next frame, and
then the event `OpenstarControllerChanged` comes. Until then the `Get` functions give what was. So do not read back after a
change: draw the window again on the event. It comes as well when the player edits the file, when a controller is plugged in
or pulled out, and when the player goes from the controller to the mouse or back.

The addon `ControllerConfig`, in `crates/client/addons/ControllerConfig` and built into the client, uses all of the library.

## Functions

| Function | Gives |
|---|---|
| `GetSettings()` | Every setting by its name: `{ enabled = true, trigger_point = 0.35, ... }` |
| `GetSettingInfo()` | A list, in the order to show them: `strName`, `strType` (`"boolean"`, `"number"`, `"choice"`), `default`, for a number `nMin` and `nMax`, for a choice `arChoices` |
| `SetSetting(strName, value)` | Whether it was taken. A number outside its bounds is brought within them; an unknown name or a value of another type is refused |
| `GetBindings()` | A list: `strAction`, `strButtons` (`"RT"`, `"LB+Up"`), `arSprites` (a picture for each button). An action without buttons is not in it |
| `GetActions()` | What can be bound: `strAction`, `strActionLocalized` (the name to show), `idCategory` (of `GameLib.GetInputActionCategories()`; 0 for cursor mode), `nDisplayIndex` |
| `SetBinding(strAction, strButtons)` | Whether it was taken, and the action that had these buttons and is now without, or nil. `""` leaves the action without buttons |
| `ResetToDefaults()` | Everything as it was at first, the bindings too. The player's comments in the file go with it, so ask first |
| `StartCapture()`, `StopCapture()` | See below |
| `GetSprites(strButtons[, strFamily])` | The pictures of `"A"` or `"LB+Up"`, or of `"LB"` alone; for the controller in use, or for `"xbox"`, `"playstation"` or `"steamdeck"`. nil for buttons there are none of |
| `SetCrosshair(fX, fY)` | Nothing. Tells the client where the addon shows a crosshair; see below |
| `GetFamily()` | Whose buttons are shown: one of those three |
| `IsActive()` | Whether the controller was used last, not the keyboard or mouse |
| `IsConnected()` | Whether there is a controller |

The buttons are `A B X Y RB LT RT L3 R3 View Menu Up Down Left Right`, each also with `LB+` before it. They go by the Xbox names
for every controller, so PlayStation's Cross is `A`. LB by itself cannot be bound.

## Pictures

The pictures are in the client, so the addon brings none. Their names are `OpenstarPad:<family>_<button>`, 32 by 32 pixels, and they
go where any sprite does: `Sprite="OpenstarPad:xbox_A"` in a form, `wnd:SetSprite(...)` in Lua. Take the names from `arSprites` or
`GetSprites` rather than making them, so they follow the controller in use. Two buttons are two pictures, side by side.

## Press a button to bind it

```lua
function Addon:OnRebindClicked(wndHandler)
	self.strBinding = wndHandler:GetData()          -- the action's name
	Lib.StartCapture()
end

function Addon:OnCaptured(strButtons)               -- OpenstarControllerCaptured
	if strButtons and self.strBinding then
		local bTaken, strWas = Lib.SetBinding(self.strBinding, strButtons)
		-- strWas lost its buttons to this one: tell the player
	end
	self.strBinding = nil
end
```

`StartCapture` waits for the button that clicked to be let go, then for the next one, alone or with LB held. While it waits the
game hears nothing of the controller, so B can be bound and does not close the window. It gives up after 10 seconds, and then
`strButtons` is nil. `StopCapture` ends it without an event: call it when the window closes or the player cancels with the mouse.

## A crosshair

The client draws no crosshair, but it can target the unit under one that an addon draws. `SetCrosshair(0.5, 0.45)` says where it
is, as shares of the screen's width and height. Call it again when it moves, and with no arguments when it is hidden. What the
client does with it is the player's setting `crosshair_target`. There is one crosshair: the last call counts.

## Events

```lua
Apollo.RegisterEventHandler("OpenstarControllerChanged", "OnControllerChanged", self)
Apollo.RegisterEventHandler("OpenstarControllerCaptured", "OnCaptured", self)   -- strButtons or nil
```

## What the settings do

| Name | |
|---|---|
| `enabled` | Whether controllers are used at all |
| `glyphs` | Whose buttons are shown; `auto` goes by the controller |
| `dead_zone_left`, `dead_zone_right` | How far a stick tilts before it counts, 0 to 1 |
| `trigger_point` | How far a trigger is pulled before it counts |
| `walk_below` | The left stick walks up to here, and runs beyond |
| `turn_speed_x`, `turn_speed_y` | Degrees a second at full tilt, sideways and up and down |
| `turn_curve` | 1 is even; higher is finer near the middle |
| `invert_y` | The right stick's up and down the other way round |
| `aim_speed` | How fast the right stick moves a ground circle, metres a second |
| `cursor_speed` | How fast the left stick moves the cursor, heights of the window a second |
| `cursor_slow` | How much of that is left over a button, 1 for all |
| `scroll_speed` | Notches of the wheel a second |
| `target_cone` | The cone targets are picked in, degrees across |
| `target_range` | How far it reaches, metres |
| `auto_target` | An attack with no target takes the enemy in the cone |
| `crosshair_target` | The unit under the crosshair: `off`, `button` (the best-enemy button and attacks take it) or `auto` (it is targeted once the crosshair rests on it) |
