# Options screen settings: from console variables to the game

This document covers how the Options screen's settings could start changing what the game does. It describes what
exists today, what is missing and the recommended order to build it in.

## Where things stand

The Options addon (`ProtectedAddons/Options`) keeps its settings in about 200 console variables. It reads and writes
them through `Apollo.GetConsoleVariable` / `SetConsoleVariable` / `ResetConsoleVariable`, about 190 calls in total.
Examples are `sound.volumeMaster`, `video.verticalSync`, `camera.fovY` and `spell.enemyTelegraphDisplay`.

In Openstar those calls read and write one shared `ConsoleVariables` store (`crates/lua/src/cvars.rs`). Its defaults
are generated from the client by `tools/gen_cvar_defaults.py`. The pre-game screens, the in-game addons and the
Options screen all share this one store. The store keeps the client's settings layers and reads and writes the
real client's settings files (section 1, done). The window and display, field of view and turning, most graphics
quality, telegraph and sound settings act on the game (section 2). The rest are stored and saved but nothing acts on
them yet: changes are recorded and logged (target `cvars`) for the systems still to be wired in.

## What is needed

### 1. Shared plumbing (done)

Everything else depends on this layer. What the binary showed, and where it is built:

- **Layers.** The client keeps five settings layers: 0 Machine, 1 User, 2 Account, 3 Realm and 4 Character. Each
  variable has a home layer and a value per layer, and reads and writes go to `min(home, current layer)`. For
  example, `camera.fovY` lives on User and `hud.xpBarDisplay` on Character. Setting a value at a layer fills that
  layer and the ones above it. Dropping to a lower layer forgets what the higher ones set. `tools/gen_cvar_defaults.py`
  now emits each variable's home layer and its don't-save flag. `cvars.rs` cites the functions.
- **Files.** The user folder (`%APPDATA%\NCSOFT\WildStar`) holds one file per layer: `User.ini`,
  `Account.<account>.ini`, `Realm.<account>.<realm>.ini` and `Character.<account>.<realm>.<name>.<id>.ini`. Each line
  is `name=value`, with CRLF line endings. A layer's file gets only the variables set at that layer. Lines naming
  variables Openstar does not keep (`login.account`, `video.fullscreen`, ...) are carried over as they are.
  `user_data.rs`'s `SettingsFiles` reads `User.ini` at startup. It opens and closes the other files as the session's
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
- **Still open.** Which variables have change callbacks, and so apply at once, is to be read per
  variable as each system is wired in. `Machine.ini` lives under another base folder in the client, and here it
  sits next to `User.ini`.

### 2. Settings that can work once the plumbing exists

**Window and display (done, `crates/client/src/video.rs`).**
- **Window mode.** `video.fullscreen` and `video.exclusive` pick windowed, borderless full screen or exclusive full
  screen at `video.exclusiveDisplayMode`. The window is made in that mode and switches whenever a variable changes.
  The Options addon's 15-second confirm reverts the change through the same variables.
- **Window size and position.** `video.windowSize` and `video.windowPos` (type 7, two ints, now kept) restore the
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

**Camera and turning (done in part, `crates/client/src/play.rs`'s `PlaySettings`).**
- **Field of view.** `camera.fovY` is the world camera's vertical field of view in degrees. The client's camera turns
  it into radians as it is made (`0x1405cfcb0`: `fovY * pi / 180`). The default is 50°, where the camera before used
  a guessed 60°.
- **Zoom.** `camera.distanceMax` is the farthest the camera zooms out.
- **Mouse.** `camera.invertMouse` inverts the mouse look's vertical direction.
- **Turning.** `player.turningSpeedKeyboard` and `player.turningSpeedMouse` scale the turn keys and the mouse look.
- **Reorient.** `camera.reorient` brings the camera back behind the figure while it moves.
- **Updates.** They are read as the world starts and again whenever one changes.
- **The camera.** They act on the client's camera as `spec/rules/camera.md` has it (`world_camera.rs`), read from the
  binary and not yet compared with the running client.
- **Not built.** `camera.shake`, `camera.lean` and the `player.mouseLook*` modes.

**Graphics quality (done in part, `crates/client/src/graphics.rs`).**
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
  (`spec/rules/textures.md` §4). The client picks it by the machine when it first starts, which is not ported
  (`lod.defaults` below): while nobody has set it, it counts as 0 and not as its default 1. A change holds for textures
  read after it, where the client reads its textures again.
- **Render scale.** `lod.renderTargetScale` (the Render Scale list: 1, 0.75, 0.5) sizes the scene target, its depth
  buffer and the post chain against the window. A last copy stretches the graded and smoothed frame over the window, and
  the UI stays at full size.
- **Shadows.** `draw.shadows` turns the sun's shadow map on, and `lod.shadowMapSize` is its side in texels. The texels
  keep their size in the world, so the size decides how far from the camera shadows are drawn (22.6 units for 1024, 32
  for 2048, 45 for 4096; `spec/rules/sun-shadows.md`). The shadows baked into the map show either way.
- **Clutter.** `lod.clutterDistance` is how far the grass and stones on the ground are drawn, in metres, and
  `lod.clutterDensity` whether a quarter, half or all of them stand (`clutter.rs`, `spec/rules/clutter.md` §7).
- **Updates.** All are read at startup and whenever one changes. Checked with offline world captures at each value
  and with a change made at runtime.
- **PROVISIONAL.**
  - Where the renderer turns the filter into sampler states is not traced. Anisotropic uses the device's largest
    anisotropy, at most 16.
  - Where the render scale is applied is not traced.
- **Nothing to drive.**
  - `lod.fogMapSize` is the side, 32 to 128 texels, of the picture of the fog's colours the client draws each frame
    (`spec/rules/fog.md` §2). We work the colour out at each pixel instead, which no eye tells apart (§7 there has the
    measured differences), so the option has no visible effect.
  - `lod.defaults`, the quality preset, is chosen by `FUN_140017250` from the machine's cores, memory and GPU, which
    then sets the LOD variables. It is not ported.

- **Telegraphs.** `spell.*TelegraphDisplay`, `spell.telegraphColorSet`, the fill and outline opacities of each set
  and the player's own two sets of colours (`crates/client/src/telegraph.rs`, `TelegraphSettings`;
  `spec/rules/telegraphs.md` §6.4 and §6.5). They are read again whenever one changes, so
  `RefreshCustomTelegraphColors` has nothing left to do.

- **Sound.** The master, music, effects, UI, voice and ambient volumes, `sound.mute` and `sound.playInBackground`
  (`crates/client/src/sound.rs`; `spec/rules/audio.md` §7.1). Music, ambience, the UI's sounds, the units' sounds
  and the lines of dialogs and calls play.

- **Dashes.** `player.doubleTapToDash` and `player.directionalDashBackward` (`crates/client/src/play/dash.rs`;
  `docs/CONTROLS.md`).

The rest of the table is still to do:


| Area | Variables | What they would drive |
|---|---|---|
| Camera | `camera.shake`, `camera.lean` | the world camera (`world_camera.rs`) |
| Movement and mouse look | `player.mouseLookWhile*`, `player.clickToMove` | movement and input in `play.rs` and `world_input.rs`, following `spec/rules` |

Before wiring up each variable, confirm from the binary what its values mean: units, enum values, ranges. Mark
anything not confirmed **PROVISIONAL**, as elsewhere.

### 3. Settings with no system to drive yet

These settings can be stored and saved, but they do nothing until the feature behind them is built.

- **Sound.** The `sound.*` variables but the volumes, `sound.mute` and `sound.playInBackground` (`sound.lowQuality` and
  the like) are not read. `sound.volumeMovie` is the full-screen movies' volume and `draw.subtitles` their subtitles
  (`spec/rules/movies.md`).
- **Combat.** `spell.useButtonDownForAbilities` and `spell.disableAutoTargeting` need casting and targeting input to
  match them. `player.abilityQueueMax` and `spell.holdToContinueCasting` are read (`action_bar.rs`): the first is how
  long before a cast or a cooldown ends a press is sent instead of refused (`spec/rules/ability-queue.md`).
- **Graphics features.** `particle.envParticleScale` is not read: the weather's particles (`weather.rs`), which it
  scales, always spawn at its default of 1.
- **Other.** `alienwarefx.enable` has no AlienFX runtime, and `AlienFxLib` is a stand-in.

Key bindings are separate. The in-game Keybind addon handles them, not the Options addon. `crates/lua/src/keybinding.rs`
already keeps the bindings and their 0x0570 / 0x0571 requests. Check in a live session that a rebind reaches
`world_input.rs`.

## Recommended order

1. **Plumbing and saving/loading** (section 1). Done: the Options screen's settings survive a restart and are shared
   with the real client.
2. **Window and display.** Done (section 2).
3. **Camera, movement and mouse look.** Field of view, zoom, mouse inversion and turning speeds are done (section 2).
   So is reorient. Shake, lean, the mouse-look modes and the movement options wait on tracing the client's camera and
   mover.
4. **Graphics quality settings** that map to features already built. View distance, far fog distance, shadows, gamma,
   texture filtering, render scale, FXAA and colour correction are done (section 2). The texture resolution waits on its
   feature.
5. **Sound.** The engine and its volumes are done (section 2). Combat
   telegraphs and their settings are done too.
