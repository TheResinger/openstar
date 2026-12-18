# Controls: from the game's key bindings to what the player does

This document covers how a key or mouse button reaches the game in Openstar today, what the real client does with
it that we do not yet, and the recommended order to close the gaps. The client's rules are in
`spec/rules/key-bindings.md`; section numbers below refer to it.

## What works today

The chain from a physical key to an input action follows the client and uses the game's own bindings:

1. **Scan codes.** [scancode.rs](../crates/client/src/scancode.rs) turns winit's physical keys into the scan codes
   the client's input manager binds (§6.1): `(lParam >> 16) & 0x1ff` of `WM_KEYDOWN`.
2. **Bindings.** [keybinding.rs](../crates/lua/src/keybinding.rs) loads `UI\InputMap_Base.xml`. Each `<Input>`
   names an `InputAction.tbl` action, and its `<Key>` entries are the action's binding slots.
3. **Lookup.** [input_dispatch.rs](../crates/lua/src/input_dispatch.rs) follows the client's press and release
   lookup (§6.3–6.5) to decide which actions go down and up. It keeps each action's down flag for code that polls
   it.
4. **Routing.** [world_input.rs](../crates/client/src/world_input.rs) feeds it:
   - the keyboard, with auto-repeat dropped;
   - the mouse buttons;
   - the wheel, as buttons 5 and 6.

   A press an in-game window used goes no further. A release always does, so whatever went down comes up.
5. **Actions with an effect:**
   - The action bar keys 49–96 press the slot's shortcut in the current action set
     ([action_bar.rs](../crates/lua/src/action_bar.rs)). It sends 0x04DB AbilityButton on the press and the release,
     or 0x009A CastAbilitySlot for reticle and tagged spells, through the client's per-ability debounce. The headless
     `bar <slot>` command takes the same path. A live check showed the server casting the slot's spell.
   - The 33 window toggles fire their Apollo events (`input_dispatch::apollo_event`), so the addons open their
     windows. Examples are `ToggleInventory`, `InvokeOptionsDialog` and `ToggleZoneMap`.
   - Movement (actions 24–29), mouse turn (32), mouse look (47) and camera zoom (45, 46) are handled in
     [play.rs](../crates/client/src/play.rs). The movement follows the client's update (`FUN_1403a25c0`, §6.7):
     - the player walks at 3 m/s and runs at 8 m/s, or 4 m/s backwards;
     - ToggleAutoRun (40) runs forward until MoveForward or MoveBackward goes down;
     - ToggleWalk (39) steps `player.moveSpeed` from run to walk to sprint, as game command 6 does (sprint runs, as
       the sprint spell is not cast yet);
     - Jump (36) launches at the speed that peaks at the JumpHeight property (2.5 m) under the controller's gravity
       of 32 m/s², and waits half an air time from the last jump. The figure plays the jump start, loop and land.
     - A second Jump within 1.35 air times of the first jumps again, once: a quarter of the speed still rising plus
       the launch, or the launch alone when falling. The figure plays `Default_DoubleJump_Start` (5472).
     - Moving, the figure faces the camera's direction, on the ground and in the air, as the client's unit does.
     - On the ground the speed reaches the move within about a tenth of a second. In the air the figure keeps its
       velocity: the move steers it and ramps it up, and a light drag (0.25 /s) slows it.
   - Escape (7) follows `FUN_1404d8a90` ([escape.rs](../crates/lua/src/escape.rs), spec §6.8). A focused edit box
     keeps the key. Otherwise every shown escapable window closes, cancelling an open trade. Failing that, the
     player's cast is cancelled (0x0801 with reason 6), else the target is cleared (0x0185), else the press opens
     the Options screen. The modal state, the pending state at `world + 0x6ce8` and two other steps are not
     modelled.
   - ToggleInterface (109) and `GameLib.ShowUI` hide the in-game UI's draw
     ([interface.rs](../crates/lua/src/interface.rs)). The scene is still drawn.
6. **The Keybinding addon** can read the bindings (`GameLib.GetKeyBindings`) and check keys (`IsKeyBindable`). It
   can also switch keysets (`SetCurrInputKeySet`, which sends 0x0571).

## What is missing

### 1. Actions that arrive but do nothing

The world's action listener (`FUN_1404d7a10`, §6.6) handles far more than we do. These actions are dispatched
today, but nothing acts on them:

| Actions | What the client does | What it needs |
|---|---|---|
| 57 gadget, 103–105 stances | casts the gadget (`FUN_1404da3e0`), switches stance | the gadget shortcut, stances |
| 38 ToggleSit, 37 Dismount | sit (`FUN_1404db6d0`), dismount | the requests to the server, and sitting and mounts in `play.rs` |
| 9–23 targeting | select, interact, target self or party, tab-targeting (`FUN_1404d9fd0`), assist | a client-side targeting system |
| double-tapped movement, 154–165 dashes | dodge (`FUN_14039eff0`), after GameFormula 493's `dataint0` (250 ms) hold timer | dodge and dash, following the locomotion spec |
| 34 VacuumLoot, 35 PathAction, 48 CastObjectiveAbility | loot, the path ability, the objective ability | the matching requests |
| 168 ChatReply, 169 ChatReWhisper (on release) | reply and re-whisper in chat | the chat input |

The client also drops every action but Escape while `FUN_1405ccde0(world + 0x7198)` reports a modal state. We do
not model that state yet.

### 2. Saving rebinds (done)

The Keybinding addon saves through a protected confirm button. It calls
`SetActionData(GameLib.CodeEnumConfirmButtonType.SaveKeyBinding, arKeyBindings)` on its Save buttons
(`openstar-lua`'s `confirm`, `spec/rules/key-bindings.md` §5). A click applies the records to the active bindings,
unbinds keys `IsKeyBindable` refuses, and fires `KeyBindingKeyChanged` for each action that changed. For the account
or character keyset it then sends 0x056F with every binding that differs from the base map, and fires
`KeyBindingSaved` on the button. The client writes no keyset file here. The other confirm-button types are stored
and logged, not built.

The addon picks up the new key through the focused bind button: the button it puts in input mode takes the focus
(`SetFocus`), and a key pressed then is the window event `WindowKeyDown(strKeyName, nCode, eModifier)` on it (the
client's window event 10), with the input manager's scan code, so it never reaches the game's bindings. Mouse
buttons (4 and 5 included) come as the window's `MouseButtonUp`, and the wheel as `MouseWheel`, which carries
`eModifier`. **PROVISIONAL**: the client's routing of a key to the focused window was not traced; it follows from the
addon (`openstar-ui`'s `WindowTree::window_key_down`).

### 3. The player's own bindings

Today everyone gets the defaults from `InputMap_Base.xml`.

- **The server's keysets** (done). 0x056F's `KeyBindingEntry` records are laid over the base map for the current
  keyset's owner, and kept per owner for `GetInputKeySet` and the next save.
- **The user's copy.** A copy of the input map under the user's `NCSOFT\WildStar` folder takes the place of the
  archive's in the client. We don't read it.
- **The other keyset files.** `InputMap_Default1..3.xml`, `InputMap_Acc_%s.xml` and `InputMap_Char_%s.xml` are not
  loaded (table at `0x140b0a648`). §5 and the open questions in the spec cover which keyset is current when.
- **Key names.** Keys the client names through `GetKeyNameTextW` follow the player's keyboard layout. We give the
  US layout's names (**PROVISIONAL**).

### 4. Mouse context

Every lookup passes context 0. The client sets context bits such as `MouseOverInteractive`, `MouseOverHostile` and
`AutomaticMouseMode`, and bindings that depend on them let a click on a unit target it or interact with it. This
needs:

- the client's mouse press and release functions read (`FUN_1407aaf60`, `FUN_1407ab3a0`; an open question in the
  spec). Today they are taken to work like the keyboard's (**PROVISIONAL**);
- the `EventType` / context parser of the input map loader;
- a test of what is under the cursor in the world, to set the bits.

### 5. How movement and the camera feel

- The client's movement handlers only time the held flags (§6.6); its movement update (§6.7) turns them into a
  move. `play.rs` follows its directions, speeds, autorun, walk, jump and double jump, but reads the down flags directly: the
  GameFormula 493 timers, both mouse buttons moving forward, swimming, flying and dashes are not modelled.
- Turning speed, inverted mouse and the field of view now come from their console variables (`play.rs`'s
  `PlaySettings`, docs/OPTIONS_SETTINGS.md). `input.cascadeModifiers` and `input.doubleClickTime` still keep their
  defaults in the dispatch.
- The cursor should be hidden and held in place during mouse look.

## Recommended order

1. **Actions whose systems already exist.** Action-bar casting, ToggleInterface, autorun, walk, jump and Escape are
   done.
2. **Saving rebinds** (done). The `SaveKeyBinding` confirm button, and 0x056F's entries both ways.
3. **Targeting and mouse context.** This needs a client-side targeting system. Tab-targeting and click-to-target
   come with it.
4. **Dodge and dash**, once movement follows the locomotion spec.
