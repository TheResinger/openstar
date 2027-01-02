# Controller support

**Status: playing, cone targeting, ground circles, the cursor for windows, the buttons on screen and the window for the
settings are built (steps 1 to 5 below). All but that window were tried on a Steam Deck in Gaming Mode. The cross bar and what follows
it are design.** The code is `crates/client/src/controller.rs`, `play/pad.rs` and `pad_action` in `main.rs`.

The real client has no controller support. `WildStar64.exe` names no XInput or DirectInput, its input manager knows
two devices, keyboard (1) and mouse (2) (`spec/rules/key-bindings.md` §1), and its only "Gamepad" is an AlienFX light
type. The archives have no file named for a gamepad, Xbox or joypad either. So everything below is a **deliberate
deviation**, designed by us, and none of it belongs in `spec/`.

## Goals

- Play the open world, quests, dungeons and vendors from a controller, without reaching for the mouse in combat.
- Aim telegraphs while casting: the right thumb stays on the stick, so abilities sit on triggers and bumpers.
- Change nothing for keyboard and mouse. With no controller connected, the client behaves as it does today.
- Send the server nothing a keyboard player could not.

Not in the first version: rumble, typing (the keyboard
or the system's on-screen one), gyro, and more than one controller.

## Default layout

Xbox names; on a PlayStation pad the same positions. LB is a layer: held, it changes what the other buttons do. That
leaves both triggers for abilities.

| Button | Alone | With LB |
|---|---|---|
| Left stick | Move | Move |
| Right stick | Turn and look | Turn and look |
| LT | Ability 1 | Ability 5 |
| RT | Ability 2 | Ability 6 |
| RB | Ability 3 | Ability 7 |
| Y | Ability 4 | Ability 8 |
| X | Interact | Innate ability |
| A | Jump | Gadget |
| B | Dash (DirectionalDash) | Potion |
| D-pad right / left | Enemy to the right / left | Objective ability / path ability |
| D-pad up | Next friend | Mount |
| D-pad down | Vacuum loot | Call communicator |
| L3 | Sprint (stays on until the stick is let go) | Zoom in |
| R3 | Best enemy in the cone | Zoom out |
| Menu | Cancel, or the main menu | Inventory |
| View | Cursor mode on / off | World map |

Each entry is an existing `InputAction.tbl` action, except the layer, the sprint latch and cursor mode. Stun Breakout
(200–203) is heard from the D-pad and from flicks of the left stick while its prompt is up.

Keyboard and mouse stay live. Whichever was used last is the **active device**, which decides the key names shown and
whether the cursor is.

## Behaviour

### Moving

- The left stick moves the figure in any direction, relative to the camera. The legs use the nearest of the eight
  directions the sequences have.
- Past the dead zone, less than half tilt walks and more runs. The walk is local: `player.moveSpeed` is left alone,
  because its 0x063B report is what the out-of-combat sprint hangs on. **To check:** that the server accepts a
  walking pace while it has the sprint spell on the player.
- The stick does not press MoveForward and the like through the bindings. Those are bound `Raw`, which reports double
  taps, so a flick of the stick would dash (`player.doubleTapToDash`).
- Pushing the stick stops autorun and the walk to a unit, as the move keys do.

### Turning and the camera

- Moving or in combat, the right stick turns the figure with the camera, as MouseTurn does. Standing out of combat it
  only looks around, as MouseLook does.
- The turn is a speed (degrees a second) scaled by frame time, with a response curve, and separate
  sensitivities for the two axes.
- `camera.invertMouse` is not used; the controller has its own setting.

### Targeting

Targets are picked in a **cone** that runs from the player the way the camera looks: 70° across and 40 m far by default. The
client's tab order (`spec/rules/key-bindings.md` §6.10.5) stays the keyboard's. What may be a target is the client's rule
(`Units::tab_candidate`), and the player must see it, by the sight test ground spells use.

- **Best:** the nearest, with a unit at the cone's edge counting as three times as far off as one in the middle. Within 5 m
  the cone opens to a right angle on each side, as what stands beside the player is hard to face.
- **D-pad right and left** go to the next unit that way on the ground, and wrap round at the cone's sides. With no target in
  the cone they take the best one.
- **R3** takes the best one. With nothing in the cone it takes the nearest enemy in range, also behind the player.
- **An attack pressed with no target** takes the best hostile unit in the cone first, within the ability's own range. Neutral
  ones are left out, so that a press does not start a fight with them. Abilities that help, and ground abilities, take none.
  `auto_target` or the game's `spell.disableAutoTargeting` turns it off.
- **The crosshair**, which the addon in the program shows, picks a unit too: the one it covers, or is within 2° of, that the
  player sees within `target_range`. It has the outline a unit under the mouse has. `crosshair_target` says what it is for.
  `button`, the default: R3 takes it, friend or enemy, before the cone, and so does an attack with no target if it is hostile.
  `auto`: it is also the target by itself once the crosshair rests on it for 0.15 s, once each time, so that cancelling it
  holds; in combat only enemies. `off`: nothing. With no crosshair shown there is none of this.
- Interact already picks the unit by where the player stands, not by the cursor.
- While the controller is active and cursor mode is off, no unit counts as under the mouse.
- Nothing bends the facing toward a target.

### Ground-targeted abilities

The first press arms the reticle, as now. Then:

1. The circle starts at the target if there is one in range, else a fixed distance ahead of the player.
2. The right stick moves the circle over the ground, and the camera holds still.
3. The same button, or A, casts there. B gives it up. A and B do this whatever they are bound to.

The circle is kept within the ability's range, which the client does not do with the mouse
(`spec/rules/ground-reticle.md`). Holding the button past 200 ms cancels a keyboard cast on release; from a controller
it must not.

### Windows: cursor mode

- The left stick moves the cursor, A is the left button, X the right one, the right stick is the wheel, and B is Escape.
  Holding A drags. The other buttons, and everything with LB held, do what they do outside the mode, and the D-pad still
  answers a Stun Breakout prompt.
- The D-pad jumps the cursor to the next control that way: buttons, text boxes, sliders, the rows of a list, the items in a bag,
  gear slots, tabs and the Primal Matrix's nodes. Held, it goes on after 0.35 s. A then clicks and X right-clicks what it is on,
  and its tooltip shows, as with the mouse, so every window and addon works without knowing of it (`openstar_ui::step`).
  - Left and right on a slider or a number box change its value; up and down leave it.
  - A list is scrolled along, to its end, before the step goes on to what is below it.
  - While a window is up the D-pad stays within the windows and leaves the HUD to the stick. It goes from one window to the
    next where the first one ends. After a window opens the first press goes to it, unless the stick was used since.
  - With A held it carries an item, also to the empty places of the bag, which it else passes over.
  - Zone map and minimap are the stick's, as are links in a text.
- View (`CursorMode` in the settings) turns it on and off. It also comes on when a window that wants the mouse opens, and
  goes with the last one (`WindowTree::interrupts`). Those are the forms with `InterruptControl`, such as the bags, the
  vendor, a dialog and the map. The client-side interactions worked with Interact (hold, tap, precision) are not among
  them, so X stays Interact there.
- The Options screen, the store, the error screen and the PreGame screens are always in cursor mode. Text boxes
  still need a keyboard.
- The cursor slows over anything to click or type in (`cursor_slow`), so small buttons can be hit.
- In cursor mode a unit under the cursor counts as under the mouse, and a ground circle follows the cursor.
- On the login screen B does not close the game, which Escape does there with nothing to cancel. A or B leaves the error
  screen, and B or Menu skips a movie that Escape would.
- On Linux the controller's cursor is one of our own, drawn into the frame, and the system's is hidden and left where it is
  (`DRAWS_CURSOR`): a Wayland window may not move it, and Gaming Mode on the Steam Deck does not show one that was moved.
- In the Steam Deck's Gaming Mode the window is always as large as the screen, whatever the Video settings say
  (`video::in_gamescope`): of a larger one the mouse only reached the part that is the screen's size.
- A finger on a touch screen is the cursor and the left button (`touch_as_mouse`), for the Steam Deck's. Only the first
  finger counts.
- Movement of the mouse does not take over within half a second of the controller's use. A click or a key does at once.

### The buttons on screen

- While the controller is the active device, the action bar shows pictures of its buttons in place of the keys, LB and the
  button side by side for an ability of its layer. They are red when the key would be. An action no button has keeps its key.
- A prompt that names a key shows the button as well: `GameLib.GetKeyBinding`, `GetKeyBindingByEnum` and the
  `$(keybinding=)` token give a private character (from U+F500) for each button, which the fonts draw as its picture
  (`Fonts::set_symbol`). `GetKeyBindings`, which the Keybind window reads, still gives the keys.
- Where a window shows nothing but such a character, as the loot, call and interact prompts do, it is drawn as the picture
  instead, 36 pixels wide and over the edges of its box: those boxes are 19 by 18 pixels, for one letter. Two are 32 wide
  each, LB above the other button.
- A change of the active device fires `KeyBindingKeyChanged` for each action it concerns, so the addons ask again. Most
  prompts do not, so a window that `SetText` gave an action's key follows the device by itself (`KeyBindings::key_text_of`),
  in both directions. A key inside a longer text stays as it was.
- The buttons are an Xbox, a PlayStation or a Steam Deck controller's (`pad_glyphs.rs`). `glyphs` in the settings picks one;
  `auto` goes by the device's USB ids, and by Steam's `SteamDeck=1` on a Deck. **PROVISIONAL**: the ids were not tried
  with the devices. Steam Input shows the game an Xbox controller whatever is connected.
- The pictures and fonts are Kenney's "Input Prompts" 1.5 (CC0, `crates/client/assets/controller`).

## Settings and bindings

One file in the user folder, `Openstar.Controller.toml`, holds both. The first use of a controller writes it with the defaults,
which are in `crates/client/src/controller.toml` with a line on each. It is read again within a second of a change.
What the file leaves out keeps its default, and one that does not parse leaves the settings as they were, with a warning in
the log. A file from when LT was the layer is rewritten once, with LT and LB changing places, and with
today's buttons for the eight abilities if it had the default ones.

Controller bindings are never put into a keyset or sent in 0x056F. That set is shared with the real client, whose
loader files each slot into per-key lists for the keyboard and mouse only; what it does with a third device was not
read. The stock Keybind and Options windows therefore do not show them.

The numbers above are starting points, to be tuned by hand.

### The window for them

`/controller`, or Controller in the interface menu, opens a window in the style of the Keybind window that shows and changes all
of it, from the controller or the mouse. It is an addon, `ControllerConfig`, whose files are in `crates/client/addons` and built
into the program (`builtin_addon.rs`). To the game it is one of the player's own addons: it can be turned off in the addon list,
and a `ControllerConfig` in the player's `Addons` folder is used in its place.

### The main menu

The same addon has the main menu: tabs across the top of the screen with the game's windows, worked with the D-pad. The Menu
button is on the input action `Options` (2), which the game fires as `InvokeOptionsDialog` and nothing stock answers. From a
controller it takes Escape's steps first, one a press: the ground circle, open windows, the cast, the target. Only with nothing
to cancel does the menu open (`LuaHost::main_menu`); the system menu, with the options and logging out, is under its System tab.
If the main menu does not come up, as with the addon turned off or failing, the button opens the system menu itself. `Escape` has no button by default and can be given one. A
settings file from before this, with `Escape` on Menu, is rewritten once.

### The library behind it

`OpenstarControllerLib` is there for any addon, in the world. The original client has none, so an addon that is to load there
as well gets it with `pcall(require, "OpenstarControllerLib")`.

| Function | Gives |
|---|---|
| `GetSettings()` | Every setting by its name: `{ enabled = true, trigger_point = 0.35, ... }` |
| `GetSettingInfo()` | A list, in the order to show them: `strName`, `strType` (`"boolean"`, `"number"`, `"choice"`), `default`, for a number `nMin` and `nMax`, for a choice `arChoices` |
| `SetSetting(strName, value)` | Whether it was taken. A number outside its bounds is brought within them; an unknown name or a value of another type is refused |
| `GetBindings()` | A list: `strAction`, `strButtons` (`"RT"`, `"LB+Up"`), `arSprites` (a picture for each button). An action without buttons is not in it |
| `GetActions()` | What can be bound: `strAction`, `strActionLocalized` (the name to show), `idCategory` (of `GameLib.GetInputActionCategories()`; 0 for cursor mode), `nDisplayIndex` |
| `SetBinding(strAction, strButtons)` | Whether it was taken, and the action that had these buttons and is now without, or nil. `""` leaves the action without buttons |
| `ResetToDefaults()` | Everything as it was at first, the bindings too. The player's comments in the file go with it, so ask first |
| `StartCapture()`, `StopCapture()` | The next button pressed, alone or with LB held, comes as `OpenstarControllerCaptured`: `strButtons`, or nil after 10 seconds without one. The game hears nothing of the controller meanwhile. `StopCapture` ends it with no event |
| `GetSprites(strButtons[, strFamily])` | The pictures of `"A"` or `"LB+Up"`, or of `"LB"` alone; for the controller in use, or for `"xbox"`, `"playstation"` or `"steamdeck"`. nil for buttons there are none of |
| `SetCrosshair(fX, fY)` | Nothing. Tells the client where the addon shows a crosshair, as shares of the screen's width and height, or with no arguments that it shows none |
| `GetFamily()` | Whose buttons are shown: one of those three |
| `IsActive()` | Whether the controller was used last, not the keyboard or mouse |
| `IsConnected()` | Whether there is a controller |

The buttons go by the Xbox names for every controller. The pictures are sprites of 32 by 32 pixels in the client.

A change is in effect and in the player's file the next frame, and then `OpenstarControllerChanged` comes; until then the `Get`
functions give what was. It comes as well when the file is edited, when a controller is plugged in or pulled out, and when the
player goes from the controller to the mouse or back.

## How it is built

- **Reading the device:** `gilrs` 0.11 in `openstar-client`. It covers Windows and Linux and has hotplugging and, for
  later, rumble. On Windows it uses Windows.Gaming.Input, which needs our window to have the focus. The alternative,
  XInput, sees only Xbox-compatible pads.
- **New module `crates/client/src/controller.rs`:** polled once a frame, before `WorldSession::tick`. It turns device
  state into button edges and two shaped sticks. That part takes plain values, so it is tested without a device.
- **Bindings:** a button names an input action. `KeyBindings::press_action` and `release_action` give the same
  `ActionEvent`s as a key and set the same down flags, without a keyset having a part in it.
- **Movement and camera:** `WorldSession` gets a controller state each frame. `walk` and `dash_action` use its
  stick as well as the keys, and `Steer` gets a stick rate.
- **Cursor mode:** moves the system's cursor and hands the same move, the clicks and the wheel to `App::input_event` as window
  events, where the system's go too, so that windows, the world and the overlays take them alike. winit key events
  cannot be made by hand, so Escape has a path of its own (`LuaHost::pad_escape`, `Cinematic::escape`).
- **Losing the focus or the device** lets go of everything held, as `release_all` does, and stops the sticks.
- **Being there:** using the controller counts for the PreGame screens' keep-alive (`input_at`).
- **Testing:** `OPENSTAR_PAD=<script>` plays timed buttons and sticks in place of a device (`docs/agents/debugging.md`).

## Order of work

1. **Play** (built): device, bindings, moving, turning, abilities, cone targeting, interact, the settings file, `OPENSTAR_PAD`.
2. **Ground circle** from the stick (built).
3. **Windows** (built): cursor mode with the stick and the D-pad, and Escape on the PreGame screens and movies.
4. **Buttons on screen** (built): on the action bar and in the prompts.
5. **The settings in a window** (built): `OpenstarControllerLib`, and the addon `ControllerConfig` in the program.
6. **Cross bar:** a second layout to switch to, where either trigger is held and a face button or the D-pad picks the
   ability, with more slots and the thumb off the aim.
7. **Later, each on its own:** rumble.

## Open questions

- The numbers in the settings file are first guesses, to be tuned by hand with a pad.
- Whether the server accepts a walking pace while its out-of-combat sprint is on the player.
- While a Stun Breakout prompt is up the D-pad still changes the target as well.
