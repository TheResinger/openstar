# Options screen settings: from console variables to the game

This document covers how the Options screen's settings reach the game: the shared plumbing, what each setting drives,
and the settings nothing acts on yet.

## Overview

The Options addon (`ProtectedAddons/Options`) keeps its settings in about 200 console variables. It reads and writes
them through `Apollo.GetConsoleVariable` / `SetConsoleVariable` / `ResetConsoleVariable`, about 190 calls in total.
Examples are `sound.volumeMaster`, `video.verticalSync`, `camera.fovY` and `spell.enemyTelegraphDisplay`.

In Openstar those calls read and write one shared `ConsoleVariables` store (`crates/lua/src/cvars.rs`). Its defaults
are generated from the client by `tools/gen_cvar_defaults.py`. The pre-game screens, the in-game addons and the
Options screen all share this one store. The store keeps the client's settings layers and reads and writes the
real client's settings files (section 1). The settings of section 2 act on the game. The rest are stored and saved but
nothing acts on them yet (section 3); every change is logged (target `cvars`).

## Settings and systems

### 1. Shared plumbing

What the binary showed, and where it is built:

- **Layers.** The client keeps five settings layers: 0 Machine, 1 User, 2 Account, 3 Realm and 4 Character. Each
  variable has a home layer and a value per layer, and reads and writes go to `min(home, current layer)`. For
  example, `camera.fovY` lives on User and `hud.xpBarDisplay` on Character. Setting a value at a layer fills that
  layer and the ones above it. Dropping to a lower layer forgets what the higher ones set. `tools/gen_cvar_defaults.py`
  emits each variable's home layer and its don't-save flag. `cvars.rs` cites the functions.
- **Files.** The user folder (`%APPDATA%\NCSOFT\WildStar`) holds one file per layer: `User.ini`,
  `Account.<account>.ini`, `Realm.<account>.<realm>.ini` and `Character.<account>.<realm>.<name>.<id>.ini`. Each line
  is `name=value`, with CRLF line endings. A layer's file gets only the variables set at that layer. Lines naming
  variables Openstar does not keep (the colour ones and most strings) are carried over as they are.
  A layer with nothing set leaves an empty file, as in the client (`FUN_14019cc10`).
  `user_data.rs`'s `SettingsFiles` reads `User.ini` at startup, and makes the folder, `User.ini` and `Machine.ini` when
  they are missing (the client makes them as it exits). It opens and closes the other files as the session's
  account, realm and character change, the way the client's own switches do, and saves the rest on exit.
  `OPENSTAR_NO_ADDON_SAVE=1` reads them but never writes. A login with the real client's files leaves them
  byte-identical.
- **When the Character file is read.** On the 0x00AD that enters the world, before the world and its UI are made
  (`FUN_140034330`), here in `LuaHost::enter_world`. Read later, the addons start on the defaults and what they set lands in
  the Realm file, for every character of the account.
- **Change notification.** `ConsoleVars::take_changed` lists the variables whose value moved: set from Lua, read
  from a file or dropped with a layer. This is where the client calls a variable's change callback.
  `LuaHost::follow_settings` drains the list every frame, and the settings of section 2 are applied from there.
- **Ranges.** A number with its clamp flag set keeps to its range whenever it is set or loaded (`camera.fovY` 30–120,
  `video.framerateMax` 15–180). The generator emits the ranges too.
- **Still open.** Which variables have change callbacks in the client, and so apply at once, is known only for those
  read. `Machine.ini` lives under another base folder in the client, and here it
  sits next to `User.ini`.

### 2. Settings that act on the game

**Window and display (`crates/client/src/video.rs`).**
- **Window mode.** `video.fullscreen` and `video.exclusive` pick windowed, borderless full screen or exclusive full
  screen at `video.exclusiveDisplayMode`. The window is made in that mode and switches whenever a variable changes.
  The Options addon's 15-second confirm reverts the change through the same variables.
- **Window size and position.** `video.windowSize` and `video.windowPos` (type 7, two ints) restore the
  windowed size and position. They are written back as the window moves or is resized, and so is
  `video.windowMaximized`.
- **Vertical sync.** `video.verticalSync` rebuilds the swapchain with FIFO; with it off, mailbox, or immediate where
  mailbox is missing.
- **Frame cap.** `video.framerateMax` caps the frame rate. The loop sleeps until 1.5 ms before a frame is due and
  spins the rest, since a sleep alone wakes late and leaves the frame times uneven.
- **Mode list.** `EnumerateDisplayModes` lists the window's monitor's modes, with the current one marked.
- **Dev switches.** `OPENSTAR_WINDOW_SIZE` and `OPENSTAR_CAPTURE` keep a plain window whatever the window mode
  variables say; the frame cap and vertical sync still follow theirs.
- **PROVISIONAL.** The windowed rectangle is taken as the outer one, and the time the client writes it is not
  traced. The renderer's own mode enumeration and its order are not traced either.

**Camera and turning (`crates/client/src/play.rs`'s `PlaySettings`).**
- **Field of view.** `camera.fovY` is the world camera's vertical field of view in degrees. The client's camera turns
  it into radians as it is made (`0x1405cfcb0`: `fovY * pi / 180`). The default is 50°.
- **Zoom.** `camera.distanceMax` is the farthest the camera zooms out.
- **Mouse.** `camera.invertMouse` inverts the mouse look's vertical direction.
- **Turning.** `player.turningSpeedKeyboard` and `player.turningSpeedMouse` scale the turn keys and the mouse look.
- **Reorient.** `camera.reorient` brings the camera back behind the figure while it moves.
- **Updates.** They are read as the world starts and again whenever one changes.
- **The camera.** They act on the client's camera as `spec/rules/camera.md` has it (`world_camera.rs`), read from the
  binary and not yet compared with the running client.
- **Shake.** `camera.shake` has hits, dashes and spells move the camera (`camera_shake.rs`, `spec/rules/camera.md` §8).
- **Lean.** `camera.lean` moves the camera to the inside of a turn made at a run.
- **Mouse look by itself.** `player.mouseLookWhileIdle`, `...Moving`, `...Combat` and `...UI` have the mouse turn the
  figure with no button held (`spec/rules/camera.md` §2.1). It stops while a
  ground spell waits for its place, unless `player.mouseLookWhilePositionalAOESpell` is on.

**Movement and targeting.**
- `player.doubleTapToDash` and `player.directionalDashBackward` (`crates/client/src/play/dash.rs`; `docs/CONTROLS.md`).
- `player.moveSpeed`, which ToggleWalk steps and the server is told of.
- `player.moveToActivate` and `player.moveToTargetOnSelfAOE`: the walk to a unit out of reach, of an interaction
  (the first), and of a spell or a harmful item round its caster (the second)
  (`crates/lua/src/auto_walk.rs`).
- `player.stickyTargeting`, `player.clickToMove` for which mouse button turns the camera (`targeting.rs`), and
  `spell.disableAutoTargeting`: the hits of a fight give no target.
- `spell.holdToContinueCasting` and `player.abilityQueueMax` (`action_bar.rs`): the second is how long before a cast or a
  cooldown ends a press is sent instead of refused (`spec/rules/ability-queue.md`).

**Graphics quality (`crates/client/src/graphics.rs`).**
- **View distance.** `lod.viewDistance` is how far the world's tiles are streamed and the distance the fog closes. The
  client packs the value into its LOD settings (`FUN_14043ddb0`, renderer `+0x72f0`), lowering it only while
  virtual memory runs short, which we do not.
- **Far fog distance.** `lod.farFogDistance` is how far the shape of the land is drawn past the view distance, in the
  fog's colour alone, from the map's `_Low` tiles. It changes no fog: that has its range from the sky, and closes the
  world off between three quarters of the view distance and all of it (`spec/rules/fog.md`).
- **Gamma.** `ppp.gamma` is the exponent of the final grade (`x^gamma`). `FUN_140258cc0` writes the value
  (`DAT_140c40120`) into the grade's first constant, so a higher value darkens the frame, as in the client.
- **Colour correction.** `ppp.cc` looks the graded frame up in the cube of colours the sky names, if it names one
  (`spec/rules/post-process.md` §4): Northern Wilds, Crimson Isle, Levian Bay and Arcterra among others. It changes
  nothing elsewhere.
- **Edge smoothing.** `fxaa.enable` runs the client's FXAA over the graded frame, under the full screen effects and the UI, and
  `fxaa.preset` (0 to 5, default 3) says how far it searches along an edge and what contrast it starts at (§5 there).
- **Texture filtering.** `lod.textureFilter` is 0 bilinear, 1 trilinear, 2 anisotropic (the Options addon's
  `OnTextureFilteringRadio` and its `CRB_Bilinear` / `CRB_Trilinear` / `CRB_Anisotropic` labels). `lod.texLodBias`
  is taken as the mip bias. Every scene texture reads through one of four samplers in set 3 (from binding 4), by
  how the texture is read outside 0..1 (`spec/rules/spell-animation.md` §5.1). A change
  rewrites those bindings once the frames in flight finish.
- **Largest texture mip.** `lod.textureLodMin` is how many of the largest mips the world's textures are made without
  (`spec/rules/textures.md` §4). The first start picks it by the machine (the quality preset below). A change holds
  for textures read after it, where the client reads its textures again.
- **Render scale.** `lod.renderTargetScale` (the Render Scale list: 1, 0.75, 0.5) sizes the scene target, its depth
  buffer and the post chain against the window. A last copy stretches the graded and smoothed frame over the window, and
  the UI stays at full size.
- **Shadows.** `draw.shadows` turns the sun's shadow map on, and `lod.shadowMapSize` is its side in texels. The texels
  keep their size in the world, so the size decides how far from the camera shadows are drawn (22.6 units for 1024, 32
  for 2048, 45 for 4096; `spec/rules/sun-shadows.md`). The shadows baked into the map show either way.
- **Clutter.** `lod.clutterDistance` is how far the grass and stones on the ground are drawn, in metres, and
  `lod.clutterDensity` whether a quarter, half or all of them stand (`clutter.rs`, `spec/rules/clutter.md` §7).
- **Ground detail.** `lod.landLod` 0 mixes the ground's layers by their weights alone; from 1 the higher layer covers the
  others and the normal maps of the ground and its clutter are drawn (`spec/rules/terrain.md` §4). 2 is drawn as 1: the
  parallax it adds is not built.
- **Particle scale.** `particle.envParticleScale` (the Particle Scale list: 1, 0.5, 0.25, 0.1) is how much of their
  particles the weather's emitters spawn (`weather.rs`): it multiplies the spawn accumulator's gain, and neither a
  burst's size nor the most particles (`spec/rules/particles.md` §7.1). Spell effects spawn as at 1, since which other
  emitters the client thins is not known.
- **Updates.** All are read at startup and whenever one changes.
- **PROVISIONAL.**
  - Where the renderer turns the filter into sampler states is not traced. Anisotropic uses the device's largest
    anisotropy, at most 16.
  - Where the render scale is applied is not traced.
- **Small props.** `world.propScreenHeightPercentMin` (0 to 100, default 4, 5 in every preset): a placed prop whose
  bounding sphere shows under three quarters of that share of the screen's height (in clip space, where the screen is
  2) is not drawn (`graphics::prop_opacity`, `spec/rules/prop-culling.md`). The client fades those up to the full
  share in; here they are whole. Units and effect models are not tested.
- **Nothing to drive.**
  - `lod.fogMapSize` is the side, 32 to 128 texels, of the picture of the fog's colours the client draws each frame
    (`spec/rules/fog.md` §2). We work the colour out at each pixel instead, which no eye tells apart (§7 there has the
    measured differences), so the option has no visible effect.

**The quality preset (`crates/client/src/graphics_preset.rs`).** As the window opens, `lod.defaults` and the variables
of its preset are set where nobody has set them, so a settings file's values stand and the next save writes the rest to
`User.ini`. The level, 0 to 2, comes from the Windows version, the processors, the memory, the address space and the
card's memory (`spec/rules/textures.md` §4):

| Variable | 0 | 1 | 2 |
|----------|---|---|---|
| `lod.viewDistance` | 256 | 640 | 1024 |
| `lod.farFogDistance` | 1024 | 1536 | 2048 |
| `lod.clutterDistance` | 32 | 64 | 64 |
| `lod.textureLodMin` | 2 | 1 | 0 |
| `lod.shadowMapSize` | 1024 | 2048 | 4096 |

A run that compares pictures or times should set these in its settings folder, or it gets the machine's. The headless
mode has no graphics card to ask and picks none.

- **PROVISIONAL.** Setting each unset variable is our reading of "first start": what the client takes for one is not
  read. The card's memory is the Vulkan device's largest device-local heap. The Windows assessment is not asked for,
  and the variables the client sets beyond these are not read.

**Others.**
- **UI scale.** `ui.scale` (0.75 to 1.5, default 1) is the window's pixels to a unit of the UI, as far as the UI's least
  size allows (`openstar_ui::scale`, `spec/rules/ui-scale.md`): at 1920 x 1080 the UI is 2560 x 1440 at 0.75, and at 1.5 it
  stops at 1366 x 768, a scale of 1.406. A window smaller than 1366 x 768 shrinks the UI at any setting. It is read each
  frame, so a change shows at once. **PROVISIONAL**: the client also multiplies it by a table value for the performance
  setting, taken as 1, and has a branch with margins (`ui + 0xb09`), left out.
- **Telegraphs.** `spell.*TelegraphDisplay`, `spell.telegraphColorSet`, the fill and outline opacities of each set
  and the player's own two sets of colours (`crates/client/src/telegraph.rs`, `TelegraphSettings`;
  `spec/rules/telegraphs.md` §6.4 and §6.5). They are read again whenever one changes, so
  `RefreshCustomTelegraphColors` has nothing left to do.
- **Sound.** The master, music, effects, UI, voice and ambient volumes, `sound.mute` and `sound.playInBackground`
  (`crates/client/src/sound.rs`; `spec/rules/audio.md` §7.1). Music, ambience, the UI's sounds, the units' sounds
  and the lines of dialogs and calls play. `sound.volumeMovie` is the full-screen movies' volume and `draw.subtitles`
  their subtitles (`spec/rules/movies.md`).

### 3. Settings nothing acts on yet

These settings are stored and saved, but the feature behind them is not built:

- **Movement.** The walk to a clicked place of `player.clickToMove`
  ([#372](https://github.com/TheResinger/openstar/issues/372)).
- **Sound.** The other `sound.*` variables (`sound.lowQuality` and the like) are not read.
- **Casting.** `spell.useButtonDownForAbilities` is only told to the server: the press-hold path it picks is not built
  (`action_bar.rs`).
- **Combat log.** The `cmbtlog.disable<kind>` bits are copied into our own filter (`Units::sync_console_variables`)
  and told to the server after each 0x00F1 (0x00D5, `crates/client/src/server_reports.rs`). Not done: the live
  change's 0x0249, and `cmbtlog.disableOtherPlayers` in the filter.
- **Other.** `alienwarefx.enable` has no AlienFX runtime, and `AlienFxLib` is a stand-in.

Before wiring up a variable, confirm from the binary what its values mean: units, enum values, ranges. Mark
anything not confirmed **PROVISIONAL**, as elsewhere.

Key bindings are separate. The in-game Keybind addon handles them, not the Options addon (`docs/CONTROLS.md`).
