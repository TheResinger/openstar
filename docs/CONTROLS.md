# Controls: from the game's key bindings to what the player does

This document covers how a key or mouse button reaches the game in Openstar, and what the real client does with it that
we do not yet. The client's rules are in `spec/rules/key-bindings.md`; section numbers below refer to it.

## What works

The chain from a physical key to an input action follows the client and uses the game's own bindings:

1. **Scan codes.** [scancode.rs](../crates/client/src/scancode.rs) turns winit's physical keys into the scan codes
   the client's input manager binds (§6.1): `(lParam >> 16) & 0x1ff` of `WM_KEYDOWN`.
2. **Bindings.** [keybinding.rs](../crates/lua/src/keybinding.rs) loads `UI\InputMap_Base.xml`. Each `<Input>`
   names an `InputAction.tbl` action, and its `<Key>` entries are the action's binding slots.
3. **Lookup.** [input_dispatch.rs](../crates/lua/src/input_dispatch.rs) follows the client's press and release
   lookup (§6.3–6.5, and §6.9 for the mouse buttons) to decide which actions go down and up. It keeps each action's
   down flag for code that polls it. Each lookup is given the world's context bits (§6.2, §6.10.2).
4. **Routing.** [world_input.rs](../crates/client/src/world_input.rs) feeds it:
   - the keyboard, with auto-repeat dropped;
   - the mouse buttons, and the mouse's movement while a button holds the camera (for a click's release, §6.9.3);
   - the wheel, as buttons 5 and 6, which cannot be held.

   A press an in-game window used goes no further. A release always does, so whatever went down comes up.
   With no window focused, the character Enter or the main keyboard's `/` types goes to a shown edit box with
   `DefaultTarget` (the chat's input): it takes the focus, and the `/` is typed into it
   (`WindowTree::default_target_key`, from the edit box's handler at `0x140112f98`). Typing in it then keeps the
   keys from the bindings. Escape leaves it (below), and Enter or `/` comes back to it.
   A left press on a `Moveable` window drags it, and one on a `Sizable` window's corner or edge handle sizes it.
   A window with `RequireMetaKeyToMove`, like the chat, moves only while Ctrl is held: Ctrl is the window manager's
   move key (`0x1400e2fde`). The window module is [window_move.rs](../crates/ui/src/window_move.rs).
5. **Actions with an effect:**
   - The action bar keys 49–96 press the slot's shortcut in the current action set
     ([action_bar.rs](../crates/lua/src/action_bar.rs)). It sends 0x04DB AbilityButton on the press and the release,
     or 0x009A CastAbilitySlot for tagged spells, through the client's per-ability debounce. A ground spell's first
     press shows its circle under the mouse; a second press or a click casts there (0x009B), and Escape, or letting go of a
     key held longer than 200 ms, gives it up ([ground_reticle.rs](../crates/lua/src/ground_reticle.rs),
     `spec/rules/ground-reticle.md`). The headless
     `bar <slot>` command takes the same path. A click on an ActionBarButton activates its shortcut too
     (`spec/rules/action-bar-button.md` §5); of the built-in shortcuts those of `Units::activate_builtin` are built.
   - CastInnateAbility (123) does the same for the class innate's ability (`Units::innate_key`, the headless
     `innate` command).
   - Mount (197) calls the mount or gets off it, and Dismount (37) gets off what the player rides (`Units::mount_key`,
     `Units::dismount_key`, `spec/rules/vehicles.md`). ToggleWeapons (119) draws or sheathes the weapon (0x0177).
   - The 33 window toggles fire their Apollo events (`input_dispatch::apollo_event`), so the addons open their
     windows. Examples are `ToggleInventory`, `InvokeOptionsDialog` and `ToggleZoneMap`.
   - Communicator (6) takes the last communicator call, or hands in the first quest that can be by communicator, on
     each dispatch (`FUN_1404d7a10`, `0x1404d7b2a` -> `FUN_14043c700`; `Units::call_contact`).
   - Movement (actions 24–29), mouse turn (32), mouse look (47), the look keys (41–44) and camera zoom (45, 46) are
     handled in [play.rs](../crates/client/src/play.rs). The movement follows the client's update (`FUN_1403a25c0`, §6.7):
     - the player walks at 3 m/s and runs at 8 m/s, or 4 m/s backwards;
     - ToggleAutoRun (40) runs forward until MoveForward or MoveBackward goes down;
     - ToggleWalk (39) steps `player.moveSpeed` from run to walk to sprint, as game command 6 does (sprinting is the
       server's spell, below). The value is reported to the server (0x063B) after each 0x00F1 and when
       it changes. The out-of-combat sprint hangs on that report: told the default 2, the test server
       casts a spell on the player that raises the Move Speed Multiplier to 1.5, so a run is
       12 m/s, as it is for a real client's character. SprintModifier (33) held while moving in combat, or with `player.moveSpeed` 1 out of it, tells the server the
       sprint started and, let go, that it stopped ([0x017E](../spec/protocol/0x017E-Sprint.md)); the client's
       own check and local start of the sprint spell are not built, and what the test server does with it in
       combat was not seen;
     - Jump (36) launches at the speed that peaks at the JumpHeight property (2.5 m) under the controller's gravity
       of 32 m/s², and waits half an air time from the last jump. The figure plays the jump start, loop and land.
     - A second Jump within 1.35 air times of the first jumps again, once: a quarter of the speed still rising plus
       the launch, or the launch alone when falling. The figure plays `Default_DoubleJump_Start` (5472).
     - Moving, the figure faces the camera's direction, on the ground and in the air, as the client's unit does.
     - On the ground the move follows the client's controller (`FUN_1407ba940`): the friction limits how fast the
       speed changes, so a 12 m/s run takes about a third of a second to reach or lose. Ground steeper than 50° slides,
       and a run carries up a short bank. In the air the figure keeps its
       velocity: the move steers it and ramps it up, and a light drag (0.25 /s) slows it.
   - Dashes (162–165, DirectionalDash 189, and a move or strafe key tapped twice within 250 ms with
     `player.doubleTapToDash` on) follow `FUN_14039eff0` ([dash.rs](../crates/client/src/play/dash.rs),
     `spec/rules/forced-movement.md` §3.4). None of the five actions has a key in the base map. On the ground and with
     100 dash energy the figure dashes for half a second from 18 m/s (0x00DE), the Directional Dash along the keys held.
     Knocked down, once the wait of 0.9 s or more is over, the same keys break out (0x015C): the figure rolls, and moves
     as soon as the server ends the knockdown. Jump and Interact are not heard meanwhile.
   - Escape (7) follows `FUN_1404d8a90` ([escape.rs](../crates/lua/src/escape.rs), spec §6.8). A focused edit box
     takes the press and loses the focus, so the next keys are the game's (`WindowTree::key_down`): with
     `ClearOnEscape`, as the chat's input has, it is emptied, and it raises `EditBoxEscape` and `WindowKeyEscape`.
     The stock chat addon handles neither, so letting go is the control's. **PROVISIONAL**: the client's edit box was
     not read for what it does with the key itself.
     With no edit box focused, an armed ground reticle goes and that is all. Failing that, every shown escapable window closes, cancelling an open trade. Failing that, the
     player's cast is cancelled (0x0801 with reason 6), else the target is cleared (0x0185), else the housing decor
     being edited is given up, else the press opens the Options screen. The modal state and the `world + 0x6648` step are
     not modelled.
   - Targeting (10, 11, 13–23, 176, 177) follows the listener (§6.10.4, [targeting.rs](../crates/lua/src/targeting.rs)).
     The window client picks the unit under the cursor each frame, which `GameLib.GetMouseOverUnit` returns and
     `MouseOverUnitChanged` reports, and sets the context bits from it, the target and the player's motion. A left
     click targets the unit under the cursor, or clears the target on nothing (unless `player.stickyTargeting`); a
     right click on a hostile or neutral unit targets it. Tab and Ctrl+Tab pick the next enemy and friend in the
     client's order (depth bands, then left to right), and F1–F5 the player and the party. The previous-target,
     nearest-target and Assist actions work too but have no key in the base map. Every change goes through the client's `SetTarget`: 0x0185 to the server and
     `TargetUnitChanged` to the addons.
   - CastObjectiveAbility (48) casts, as the key comes up, what the quests, objectives, public event objectives and
     challenges offer (`Units::objective_key`, `FUN_14039b930(world, 0x1e)`): a spell with a target first, and one of a
     quest that is not tracked last. No ground reticle is armed for one: a spell for the ground is cast where the player stands.
   - The Stun Breakout keys (200–203) break out of a stun when tapped as the prompt asks
     ([stun_breakout.rs](../crates/lua/src/stun_breakout.rs), `spec/rules/stun-breakout.md`).
   - VacuumLoot (34) asks for the loot around the player (0x01AD) while there is some to vacuum
     ([loot.rs](../crates/lua/src/loot.rs)).
   - ToggleInterface (109) and `GameLib.ShowUI` hide the in-game UI's draw
     ([interface.rs](../crates/lua/src/interface.rs)). The scene is still drawn.
6. **The Keybinding addon** can read the bindings (`GameLib.GetKeyBindings`) and check keys (`IsKeyBindable`). It
   can also switch keysets (`SetCurrInputKeySet`, which sends 0x0571).

## What is missing

### 1. Actions that arrive but do nothing

These actions reach the client's listener (`FUN_1404d7a10`, §6.6; ours is `world_action` in `main.rs`), but nothing
acts on them here:

| Actions | What the client does | What it needs |
|---|---|---|
| 57 gadget, 103–105 stances | casts the gadget (`FUN_1404da3e0`), switches stance | the gadget shortcut, stances |
| 38 ToggleSit | sit (`FUN_1404db6d0`) | the request to the server, and sitting in `play.rs` |
| 9 Control | flips `world + 0x70a8` on the release | what that state is |
| 154–161 target marks | marks the target (`FUN_1406020b0`, 0x0432) | the key's call of `target_marker` |
| 35 PathAction | the path ability | the key's call of `Units::path_action`, which `PlayerPathLib.PathAction` already makes for all four paths |
| 198 UsePotion, 134–139 and 218, and 190 on | the potion shortcut, the floating and the pet bar's slots (`action_bar.rs` `button_action`) | activating those shortcuts |

The client also drops every action but Escape while `FUN_1405ccde0(world + 0x7198)` reports a modal state. We do
not model that state yet.

### 2. Saving rebinds

This is built. The Keybinding addon saves through a protected confirm button. It calls
`SetActionData(GameLib.CodeEnumConfirmButtonType.SaveKeyBinding, arKeyBindings)` on its Save buttons
(`openstar-lua`'s `confirm`, `spec/rules/key-bindings.md` §5). A click applies the records to the active bindings,
unbinds keys `IsKeyBindable` refuses, and fires `KeyBindingKeyChanged` for each action that changed. For the account
or character keyset it then sends 0x056F with every binding that differs from the base map, and fires
`KeyBindingSaved` on the button. The client writes no keyset file here.

The addon picks up the new key through the focused bind button: the button it puts in input mode takes the focus
(`SetFocus`), and a key pressed then is the window event `WindowKeyDown(strKeyName, nCode, eModifier)` on it (the
client's window event 10), with the input manager's scan code, so it never reaches the game's bindings. Mouse
buttons (4 and 5 included) come as the window's `MouseButtonUp`, and the wheel as `MouseWheel`, which carries
`eModifier`. **PROVISIONAL**: the client's routing of a key to the focused window was not traced; it follows from the
addon (`openstar-ui`'s `WindowTree::window_key_down`).

### 3. The player's own bindings

Every keyset starts from `InputMap_Base.xml`. 0x056F's `KeyBindingEntry` records are laid over it for the current
keyset's owner, and kept per owner for `GetInputKeySet` and the next save. What is left:

- **The user's copy.** A copy of the input map under the user's `NCSOFT\WildStar` folder takes the place of the
  archive's in the client. We don't read it.
- **The other keyset files.** `InputMap_Default1..3.xml`, `InputMap_Acc_%s.xml` and `InputMap_Char_%s.xml` are not
  loaded (table at `0x140b0a648`). §5 and the open questions in the spec cover which keyset is current when.
- **Key names.** Keys the client names through `GetKeyNameTextW` follow the player's keyboard layout. We give the
  US layout's names (**PROVISIONAL**).

### 4. Mouse context and targeting

The context bits, the mouse's press, release and lookup, the unit under the cursor, the targeting actions (spec §6.9,
§6.10) and interacting with units (`openstar-lua`'s `activation`, `interaction` and `auto_walk`,
`spec/rules/interaction.md`) are built. What is left:

- **The unit under the cursor** is found against each drawn unit's model triangles (a box a metre wide and two
  high for a figure), as placed but not posed. The client casts into its physics world against the units'
  collision shapes (**PROVISIONAL**). Its filter (`FUN_1403a2290`, spec §6.10.3) is built, except that stealth is not tested. A click
  on nothing tells the addons of the ground or the sky it met (`GameClickWorld`, `GameClickSky`); one on a prop does not
  fire `GameClickProp`, as props are not picked.
- **Interacting.** The activation rows nothing decides yet (listed in `activation.rs`), the arrow Interact shows for a
  challenge (a quest's and the nav point's are drawn), and the class's basic attack spell, its range and the walk to it:
  DefaultAttack sends 0x00E3 as is.
- **Tests left out.** The harvest-node test `FUN_140466b90` (`spec/rules/ability-queue.md`), a few unit flags and the actor test of the tab target
  are skipped, as is the mount redirect of `SetTarget`.
- **The drop range.** With `player.stickyTargeting` off the client drops a target past GameFormula 1009's range.
- **Motion bits.** Sitting and lying down are not set.

### 5. How movement and the camera feel

- The client's movement handlers only time the held flags (§6.6); its movement update (§6.7) turns them into a
  move. `play.rs` follows its directions, speeds, autorun, walk, jump and double jump, but reads the down flags directly: the
  GameFormula 493 timers and flying are not modelled.
- In deep water the figure swims (`spec/rules/swimming.md`): the move goes along the camera's pitch as MouseTurn or the walk
  sets it, Jump held rises, a jump near the surface leaps out, and MoveDown (150) dives. No input map binds MoveDown; the
  Keybind window can.
- The camera follows `spec/rules/camera.md` (`world_camera.rs`): MouseTurn turns the figure, MouseLook looks around
  it, both together run forward, and the turn keys strafe while MouseTurn is down. Hits, dashes and spells shake it
  (`camera_shake.rs`), and it leans into a turn at a run.
- The look keys, CameraUp to CameraRight (41 to 44), turn the view about the figure as MouseLook does, at the turn keys'
  speed. The base map gives them no key; the Keybind window can.
- With the Options screen's mouse look boxes (`player.mouseLookWhileIdle`, `...Moving` and `...Combat`) the mouse turns
  the figure with no button held (automatic mouse mode, `spec/rules/camera.md` §2.1), except while a window that wants
  the mouse is open. ExplicitMouseLook (118) and ExplicitMouseLookHold (205) turn it off. The box for positional spells
  does nothing, as no spell waits here for its place to be picked. Meanwhile the base map has the left and right mouse
  buttons press the first two abilities, and their buttons on the bar show that (`spec/rules/action-bar-button.md` §3.2).
- Turning speed, inverted mouse and the field of view come from their console variables (`play.rs`'s
  `PlaySettings`, docs/OPTIONS_SETTINGS.md). `input.cascadeModifiers`, `input.doubleClickTime` and
  `input.clickTime` are not read: the dispatch keeps their defaults.
- The cursor is hidden and held in place during mouse look.

Ground with low gravity is not applied yet ([#672](https://github.com/TheResinger/openstar/issues/672)).
