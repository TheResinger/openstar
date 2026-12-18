# Options screen settings: from console variables to the game

This document covers how the Options screen's settings could start changing what the game does. It describes what
exists today, what is missing and the recommended order to build it in.

## Where things stand

The Options addon (`ProtectedAddons/Options`) keeps its settings in about 200 console variables. It reads and writes
them through `Apollo.GetConsoleVariable` / `SetConsoleVariable` / `ResetConsoleVariable`, about 190 calls in total.
Examples are `sound.volumeMaster`, `video.verticalSync`, `camera.fovY` and `spell.enemyTelegraphDisplay`.

In Openstar those calls read and write one shared `ConsoleVariables` store (`crates/lua/src/cvars.rs`). Its defaults
are generated from the client by `tools/gen_cvar_defaults.py`. The pre-game screens, the in-game addons and the
Options screen all share this one store. Three things are missing:

- **Nothing acts on a change.** The client never reads the variables back. The only exception is the addon
  API-version variable (`ingame_ui.rs`).
- **Nothing is saved.** Every run starts from the defaults, as noted in `cvars.rs`. The values the player saved in
  the real client's settings files are not loaded either.
- **The resolution list is a placeholder.** `display_modes()` in `crates/client/src/lua_host.rs` returns a single
  1920×1080 entry.

## What is needed

### 1. Shared plumbing

Everything else depends on this layer.

- **Change notification.** The store should record which variables changed. The client would collect them once a
  frame and pass each one to the part of the game that owns it, such as the renderer, the camera or the audio.
- **Saving and loading.** This needs reverse engineering of the client: which file in the user folder it writes
  (`%APPDATA%\NCSOFT\WildStar`), the format, and which variables are saved. The last is probably a flag in the
  variable table the defaults are generated from. Saved values should load at startup, before any addon runs, and be
  written when they change or on exit. `OPENSTAR_NO_ADDON_SAVE` should cover these writes too, so tests never touch
  the real client's settings.
- **When a change applies.** Some settings take effect at once, such as volume. Others wait for Apply or a restart,
  such as resolution and window mode. The binary's variable registration should show which ones have change
  handlers. Take this from the binary, not from guesses.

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

1. **Plumbing and saving/loading** (section 1). Every later step needs it, and it gives the Options screen settings
   that survive a restart.
2. **Window and display.** These are self-contained, easy to check by eye and capture, and replace the placeholder
   resolution list.
3. **Camera, movement and mouse look.** These are visible at once in the world, and the code they drive already
   exists.
4. **Graphics quality settings** that map to features already built: view distance, fog, render scale, filtering
   and the post pass.
5. **Sound and combat telegraphs**, as projects of their own. Wire their settings in as each system lands.
