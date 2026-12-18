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
real client's settings files (section 1, done). Two things are missing:

- **Nothing acts on a change.** Changes are recorded and logged (target `cvars`), but the client never reads the
  variables back. The only exception is the addon API-version variable (`ingame_ui.rs`).
- **The resolution list is a placeholder.** `display_modes()` in `crates/client/src/lua_host.rs` returns a single
  1920×1080 entry.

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
- **Change notification.** `ConsoleVars::take_changed` lists the variables whose value moved: set from Lua, read
  from a file or dropped with a layer. This is where the client calls a variable's change callback.
  `LuaHost::follow_settings` drains the list every frame and only logs it for now. Steps 2–5 hang their handlers
  there.
- **Still open.** Float variables carry a range (`camera.fovY` is 30–120) that the client clamps to, and the
  generator does not read it yet. Which variables have change callbacks, and so apply at once, is to be read per
  variable as each system is wired in. `Machine.ini` lives under another base folder in the client, and here it
  sits next to `User.ini`.

### 2. Settings that can work once the plumbing exists

| Area | Variables | What they would drive |
|---|---|---|
| Window and display | `video.fullscreen`, `video.exclusive`, `video.exclusiveDisplayMode`, `video.verticalSync`, `video.framerateMax` | winit's window or fullscreen mode; the swapchain's present mode in `renderer.rs`; a frame limiter; a real resolution list from the monitor's video modes, replacing `display_modes()` |
| Graphics quality | `lod.viewDistance`, `lod.farFogDistance`, `lod.renderTargetScale`, `lod.textureFilter`, `lod.textureLodBias`, `fxaa.enable`, `fxaa.preset`, `ppp.gamma` | the world streaming radius (`world.rs`); fog; render scale; sampler filtering; the post pass (`post.rs`) |
| Camera | `camera.fovY`, `camera.distanceMax`, `camera.invertMouse`, `camera.shake`, `camera.reorient` | the world camera in `play.rs`, where the field of view is a constant today |
| Movement and mouse look | `player.mouseLookWhile*`, `player.turningSpeedKeyboard`, `player.turningSpeedMouse`, `player.doubleTapToDash`, `player.directionalDashBackward`, `player.clickToMove`, `player.moveToActivate` | movement and input in `play.rs` and `world_input.rs`, following `spec/rules` |

Before wiring up each variable, confirm from the binary what its values mean: units, enum values, ranges. Mark
anything not confirmed **PROVISIONAL**, as elsewhere.

### 3. Settings with no system to drive yet

These settings can be stored and saved, but they do nothing until the feature behind them is built.

- **Sound.** All of `sound.*`: the master, music, effects, UI, voice and ambient volumes, `sound.mute` and
  `sound.playInBackground`. The client has no audio engine. The `Sound` library queues play requests (`sound.rs`),
  but nothing plays them. This is the largest separate project.
- **Combat.** `spell.*TelegraphDisplay`, the telegraph colour sets and their fill and outline opacities need
  telegraph drawing, which is not built. `player.abilityQueueMax`, `spell.useButtonDownForAbilities`,
  `spell.holdToContinueCasting` and `spell.disableAutoTargeting` need casting and targeting input to match them.
- **Graphics features.** `draw.shadows`, `lod.shadowMapSize`, `lod.clutterDensity`, `lod.clutterDistance` and
  `particle.envParticleScale` have no shadows, ground clutter or particles to control yet.
- **Other.** `alienwarefx.enable` has no AlienFX runtime, and `AlienFxLib` is a stand-in.

Key bindings are separate. The in-game Keybind addon handles them, not the Options addon. `crates/lua/src/keybinding.rs`
already keeps the bindings and their 0x0570 / 0x0571 requests. Check in a live session that a rebind reaches
`world_input.rs`.

## Recommended order

1. **Plumbing and saving/loading** (section 1). Done: the Options screen's settings survive a restart and are shared
   with the real client.
2. **Window and display.** These are self-contained, easy to check by eye and capture, and replace the placeholder
   resolution list.
3. **Camera, movement and mouse look.** These are visible at once in the world, and the code they drive already
   exists.
4. **Graphics quality settings** that map to features already built: view distance, fog, render scale, filtering
   and the post pass.
5. **Sound and combat telegraphs**, as projects of their own. Wire their settings in as each system lands.
