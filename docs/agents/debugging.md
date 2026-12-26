# Headless verification and debug switches

Environment variables and command-line modes for checking the client without anyone looking at the screen.
Document any `OPENSTAR_*` variable you add for others to use here.

The renderer can be checked without anyone looking at the screen:

- `OPENSTAR_CAPTURE=<file.ppm>` (+ `OPENSTAR_CAPTURE_FRAME=<n>`) renders that
  frame to a PPM and exits. Frames are counted only while nothing holds the
  capture (the character, UI textures or the world still loading), so `<n>`
  is that many frames after the wait. `OPENSTAR_CAPTURE_COUNT=<n>` captures that many frames in a row from there, as
  `<file>-000.ppm` and on; the log has the time of each. `OPENSTAR_SCENE_ONLY=1` hides the UI. `OPENSTAR_NO_POST=1` skips the bloom and colour
  grade (`post.rs`), to compare the scene as drawn.
- `OPENSTAR_FAKE_CHARACTERS=1` seeds a sample roster without a server;
  `OPENSTAR_FAKE_CHARACTERS=<race>:<sex>` seeds one character.
  `OPENSTAR_FAKE_GEAR=<slot>:<ItemDisplay id>,...` dresses the fake characters (`20:8133`: a two-handed sword, to
  capture the effects held on a weapon; `20:1352` a Psyblade, `20:1057` pistols, `20:1063` claws, `20:2192` resonators,
  `20:21` a rifle, `20:1946` a heavy gun).
  `OPENSTAR_FAKE_LOOK=<look>` customizes them as the create screen would, and gives them what the server would send for it:
  a slider code, `preset:<n>` (1 or 2), `random:<seed>`, or `<label>=<value>,...,bone<sliderId>=<-1..1>,...` with the ids
  `--dump-customization` lists (`OPENSTAR_FAKE_CHARACTERS=1:0 OPENSTAR_FAKE_LOOK=21=3,25=50,bone23=1 OPENSTAR_CHAR_ZOOM=1`).
  `OPENSTAR_CHAR_ZOOM=<0..1>` sets the char-select camera slider (1 = the
  client's face close-up). `OPENSTAR_HIDE_PROPS=<substr>,...` drops map props
  by path and `OPENSTAR_HIDE_SKY=<substr>,...` drops sky models;
  `OPENSTAR_SHOW_ALL_PROPS=1` also draws the ones held back until their
  materials can be shaded (`backdrop::is_unshaded_prop`).
- `OPENSTAR_FAKE_REALMS=1` starts on the realm-select screen with a made-up list. `OPENSTAR_FAKE_LOGIN=<state>` puts the
  login screen in a state a server brings about: `otp` (the one-time password's keypad), `ip` (the mailed code) or
  `error:<LocalizedText id>` (the error screen with that text). The license and the credits come up from an
  `OPENSTAR_LUA_SCRIPT` that calls `OnEULA()` or `OnCredits()` in a timer of 2 s or so.
- `OPENSTAR_WINDOW_SIZE=<w>x<h>` sets the window size in physical pixels (to
  match a reference screenshot's aspect); `OPENSTAR_SCENE_TIME=<seconds>`
  starts the scene clock (animated props) and the stage's looping sequences (the login's camera) that far in, so
  captures are reproducible.
- `OPENSTAR_MOVIE=<BinkMovie.tbl id or path>` plays that movie on the whole screen over whatever the other switches start (4 and
  5 are the story intros, 3 the trailer), and `OPENSTAR_MOVIE_TIME=<seconds>` has every movie, a window's too, go to that
  time and stay there without sound. Captures wait for it: `OPENSTAR_MOVIE=5 OPENSTAR_MOVIE_TIME=10 OPENSTAR_CAPTURE=...`. A
  window's movie shows once a script has opened its page (`OPENSTAR_LUA_SCRIPT`, `OnClassBtnCheck` or `OnPathBtnCheck` of the
  addon `Character`).
  `RUST_LOG=info,movies=debug` logs each second how far the picture and the sound of a movie are, and at its end how many
  pictures were shown and left out, how much sound the mixer took and missed, and how far the two were apart at most.
  `OPENSTAR_START_MOVIES=0` leaves out the logos and the trailer of a first start (`app.introVideoPlayedStory` not set in the user
  folder's `Machine.ini`), and `1` plays them again. Starts that a switch drives or takes somewhere have none anyway.
- `RUST_LOG=info,cinematics=debug` prints every message of a scripted cinematic (0x0210 to 0x0232) decoded as it arrives, and
  what is told to the server; `trace` adds where the camera and the actors are each frame. The test server sends a cinematic
  on a character's first entry only, so each run needs a new one (`--roster`, `create ... expert <name>` for a Veteran); the
  headless client answers the server as the window does.
- `openstar --texture-memory <world id> <x> <z> [<distance>]` says what the textures of the models a map places about a point
  take on the GPU, from the files alone: as RGBA8, as the client has them, of the near props, and by the mip each would be had
  at (`texture_report.rs`).
- `openstar --dump-movie [<BinkMovie.tbl id or path>]` prints what a movie's header says: size, frames, rate and audio tracks.
  Without one it lists `BinkMovie.tbl`.
- `openstar --dump-customization [<race> <sex> [<faction>] [<look>]]` prints what the create screen offers a race and sex:
  the looks and their values, the face's sliders, the presets, and for `<look>` (as in `OPENSTAR_FAKE_LOOK`) the displays, the
  slider code and the values a creation sends. Without a race it lists them.
- `openstar --dump-backdrop` prints the skies and the map props of the PreGame map's two places. The stage itself is
  the scripts': `RUST_LOG=info,openstar=debug` logs its models as they come up, and an `OPENSTAR_LUA_SCRIPT` can drive
  the addons (`Apollo.GetAddon("CharacterSelection"):HelperCreateCharacter()` opens the creation) and read
  `g_arActors`. Captures wait for every actor's model; a script's timers do not.
- `openstar --dump-costume <race> <sex>` prints an assembled costume;
  `--dump-atlas <race> <sex> <out_dir>` writes the composited skin atlas;
  `--dump-account <email> <password>` logs in to the live server and dumps
  each character's real costume, and whether its customization values give the same one. `OPENSTAR_ATLAS_SKIP=<slot>,...` drops atlas layers.
  `--dump-change-world <email> <password> [<index>]` enters the world with
  that character and prints the decoded `ServerChangeWorld`, its World.tbl row
  and the terrain under the spawn. `--dump-spawn <world> <x> <y> <z>` prints
  that spawn report offline for any position.
  `--dump-particles <m3 path> [<seconds>]` runs a model's particle emitters and ribbons at
  the origin through its first sequence and prints the live counts and boxes, and the ribbons' two ends.
- `openstar --gen-natives-todo <out.md>` regenerates `docs/LUA_NATIVES_TODO.md` (the libraries' natives, the in-game
  globals and the object classes' methods); it needs the game data.
- Frame profiling (`crates/client/src/frame_profile.rs`, log target `perf`):
  `OPENSTAR_FRAME_PROFILE=<frames>` logs the fps and each frame phase's
  average and worst time (world tick, Lua, egui, and the renderer's fence
  wait, scene update, recording, submit) every N frames.
  `OPENSTAR_FRAME_SLOW_MS=<ms>` with it also logs each frame longer than that, with the phases that took 1 ms or
  more of it (`slow frame <n>: ...`), to see what a hitch was made of.
  `OPENSTAR_POSE_THREADS=<n>` poses the units in view and the props' models on that many threads (1 for none); by
  itself the scene uses up to six (`workers.rs`). The profile logs how many units it posed, and on how many threads,
  and what the scene drew: its items, draws and triangles.
- Lights: `RUST_LOG=info,lights=debug` tells every five seconds what lights reach the point the camera looks at in the world,
  each with its kind (`spec/rules/model-lights.md` §1), its place and how much of it arrives, and the building's room that
  point and the camera are in. The frame profile logs how many lights are in view and how full the lists of the view's cells are.
- GPU memory: once a world has loaded, the log has a `gpu memory` line (in use, reserved, blocks, the device's
  heap and allocation limit; `GfxContext::log_memory`). `OPENSTAR_GPU_MEMORY=<seconds>` logs it that often, with the bytes
  and the number of allocations of each kind (buffers by name, textures by the first two folders of their path) and what the
  scene holds of tiles, models, figures and so on, to see what grows.
  `OPENSTAR_GPU_MEMORY_LIMIT=<MiB>` has allocations fail past nine tenths of that, to see the client do without. `OPENSTAR_GPU_MEMORY_STOP_MIB=<MiB>`
  ends the client when it has more: set it on any run meant to fill the memory, and run one client at a time, as a card
  that several fill takes Windows down with it (2026-12-26). `RUST_LOG=info,openstar::scene=debug` also logs every
  model texture uploaded, with its size. `OPENSTAR_TEXTURE_BLOCKS=0` uploads RGBA8 where blocks would do, to compare pictures.
- Lua profiling (`crates/lua/src/profiler.rs`, log target `lua::perf`):
  `OPENSTAR_LUA_PROFILE=<frames>` logs a per-addon report every N frames;
  `OPENSTAR_LUA_FRAME_BUDGET_MS` / `OPENSTAR_LUA_SLOW_CALL_MS` set the warning
  thresholds; `OPENSTAR_LUA_WATCHDOG_ABORT_MS` aborts runaway calls.
  In the client, F9 toggles the profiler overlay (`OPENSTAR_LUA_OVERLAY=1`
  opens it at startup) and `OPENSTAR_LUA_SCRIPT=<file.lua>` runs a Lua file at
  startup (`crates/client/src/lua_host.rs`); `OPENSTAR_OPTIONS_SCRIPT=<file.lua>`
  runs one in the Options screen's environment each time it opens, e.g. to pick
  a page for a capture (`crates/client/src/options_ui.rs`). F8 toggles the dev log
  (`OPENSTAR_LOG_OVERLAY=1` opens it at startup).
- `openstar --nav-walk <world id> <x> <y> <z> [to <x> <y> <z>]... [random <pairs> <radius>] [look <x> <y> <z>]...
  [save <file.nav>]` tries the headless client's walkable grid offline (`crates/client/src/nav_walk.rs`): it plans the ways
  asked for, or ways between random floors round the place, walks them with the client's mover as the window client moves the
  figure, and the straight lines too, and tells where the mover gets stuck and what it stands on there. `look` draws the
  grid round a place and lists the triangles the mover meets. `save` writes the grid for the examples of `crates/nav`
  (`navstats`, `navbench`).
- `openstar --headless [<email> <password>] [--host <h>] [--roster "a; b"] [--char <i|name>]
  [--cmd "a; b"] [--script <file>] [--verify [<m>]] [--no-ui] [--interactive]`
  enters the world with no window, loads the in-game addons and takes movement
  commands (`help`); `--verify` walks and checks the server followed via the
  server's `!where` command (exit code 1 on failure). Credentials can come from
  `OPENSTAR_EMAIL` / `OPENSTAR_PASSWORD`. See `docs/WORLD_LOADING.md`. `interact`, `vendor` and `loot` list and use
  the units nearby, the open vendor's stock and the drops the server told of.
  `goto`, `approach` and the walk before an `interact` follow a way over a walkable grid of what the mover collides with
  (`path off`: straight). The grid is made on a thread of its own as the player moves (1 to 4 s in a debug build), a walk
  asked for before it is there waits for it, and with no way the walk is straight and says so. The walker is a point set on the
  grid's floors: it is not stopped by anything, and does not jump. `move` and `forward` are always straight.
  `bar <slot>` presses and releases an action bar slot's key, `innate` the class innate's.
  `--roster` runs character list commands before the world (`crates/client/src/roster.rs`): `list`, `create <race>
  <class> <male|female> <exile|dominion> <path> [novice|expert|50] <First Last>` with default looks, `rename <First Last>
  = <First Last>` and `delete <First Last>` (at once, without asking). Each prints the server's answer and the list;
  alone they end the run, with `--char` or `--cmd` it goes on into the world.
  `csi [start|yes|no|down|up|pick <n>|cancel]` shows or plays the client-side interaction a cast opened (a terminal's confirmation).
  `dash [forward|back|left|right]` dashes, or breaks a knockdown, and waits for its end.
  `click <x> <y> [<x2> <y2>]` presses and releases the left mouse button on the in-game UI (laid out at 1920x1080
  only for this command), through the same window tree as the window client; `click` alone lists the ActionBarButtons
  showing, where each is and whether the mouse reaches it. `click bag <slot>` right-clicks an inventory slot, with the
  Inventory window open.
- `OPENSTAR_WORLD=<world> <x> <y> <z> [<yaw>]` enters that world with no
  server (loading screen, then the world); `OPENSTAR_WORLD_CAMERA=<distance>
  <pitch> [<yaw>]` sets its starting camera orbit (radians; the yaw turns it
  from behind the player). Captures wait for the loading screen
  and the player's figure; with `OPENSTAR_FAKE_CHARACTERS` the selected fake
  character is the player. `OPENSTAR_WORLD_CAST=<Spell4 id> [miss] [at] [hold]`
  casts that spell on the player over and over, 6 s apart (its animations, effect models, missiles and telegraphs only); with
  `miss` it hits nobody, as a cast with no target does, with `at` it is cast at `OPENSTAR_WORLD_CREATURE`'s creature, and
  with `hold` it stays open until the next one, as a channel does (a beam that is bound to its cast shows only then). Its
  type-0 missiles, which a server times, fly at the spell's `missileSpeed`. `OPENSTAR_WORLD_HOLD=<keys>` (some of `wasdqef`, space and
  `1`..`8`) presses those keys through the bindings once the world is in, to capture the figure moving or, with the
  digits, casting from the action bar (with a server). `OPENSTAR_WORLD_HOLD=<keys>@<ms>` presses them that long after
  `OPENSTAR_WORLD_CAST`'s first cast, and captured frames count from that cast: `w@60` runs while the weapon is drawn,
  `w@2200` with it in the hand after the cast. `@0` holds no key.
  `OPENSTAR_WORLD_DASH=<forward|back|left|right> [roll]` dashes that way every 3 s in an offline world, or rolls as out of
  a knockdown, to capture it.
  `OPENSTAR_WORLD_TIME=<seconds>` shows the world's sky and light at that time of day (seconds from midnight) whatever
  the server's clock says; without it and without a clock (offline) the world is lit at 06:00.
  `OPENSTAR_WORLD_EYE="<x> <y> <z> <x> <y> <z>"` keeps the camera at the first place, looking along the second, wherever the
  player goes, to take the same picture as another one whose camera is known.
  `OPENSTAR_WORLD_TURN=<degrees>` turns the player's facing that far (positive to the left) once its figure stands, the
  camera staying, to capture the turn a standing body holds (up to 90) and the feet shuffling round (past it).
  `OPENSTAR_WORLD_FX=<m3 path> [<height>]` plays that model's particle effects, ribbons and mesh at the player over and over
  (`height` metres above its feet, 1.5 by default), to capture them.
  `OPENSTAR_WORLD_CREATURE=<Creature2 id> [<distance>]` stands that creature that many metres (6 by default) before
  the player, facing it, registered by the message a server would send, so it takes a unit's whole path (display, mesh
  keys, textures, stand) and the addons know it too (nameplate, minimap marker; with `OPENSTAR_WORLD_UNIT=1` it has a
  disposition). Captures wait for its model. Turn the camera a little (`OPENSTAR_WORLD_CAMERA="8 0.2 0.5"`) so
  that the player does not hide it, and pick a level spot: `OPENSTAR_WORLD="426 4126 -721 -5408 4.71"` with
  `OPENSTAR_HIDE_WEATHER=1`.
  `OPENSTAR_WORLD_EFFECT=<VisualEffect id>` starts that visual effect on it as 0x0263 does, for good (with
  `OPENSTAR_WORLD_UNIT=1`; 25831 is the red of the Mystwings, creature 27876).
  `OPENSTAR_WORLD_LOOT=<type>:<id>[:<count>],...` has that creature, or without one the player (with
  `OPENSTAR_WORLD_UNIT=1`), drop that loot once the world is in, by the message a server would send: `0:<Item2 id>` an
  item, `2:1:<copper>` money (`Item.CodeEnumLootItemType`). Captures do not wait for the drops' models: give
  `OPENSTAR_CAPTURE_FRAME` 300 or so.
  `OPENSTAR_WORLD_HEALTH=<percent>` leaves the player of `OPENSTAR_WORLD_UNIT=1` that much of their health once the world is
  in, 0 being dead, to capture the low health effects (from 40 down) and the dead world. It takes 2 s and 1.7 more to
  turn: give `OPENSTAR_CAPTURE_FRAME` 600 or so. The figure does not fall.
  `OPENSTAR_WORLD_SCREEN=<FullScreenEffect id>` starts that full screen effect (2 a blinded player's, 3 to 5 a snare's, a
  root's and a hold's; `crates/client/src/screen_fx.rs`).
  `OPENSTAR_WORLD_FLASH=<strength> [other]` holds a hit flash of that strength (0 to 1) on the player, in the
  player's own colour or, with `other`, the other units' (`crates/client/src/highlight.rs`).
  `OPENSTAR_WORLD_STEALTH=1` holds the player in stealth, see-through (`crates/client/src/stealth.rs`).
  `OPENSTAR_WORLD_CC=<CCStates id> [<Spell4Effects id>]` holds that crowd-control state's visual effects on the player (0
  stun, 1 sleep, 8 knockdown), or those that spell effect shows instead (`crates/client/src/cast_anim.rs`).
  `OPENSTAR_WORLD_COMBAT=1` has the offline player and `OPENSTAR_WORLD_CREATURE`'s creature fight: their weapons are drawn
  (but a Psyblade) and they stand ready. Without it they stand sheathed and `OPENSTAR_WORLD_CAST` draws the weapon for
  the cast and 2 s after it (`crates/client/src/scene/sheath.rs`).
  An offline world also runs the in-game addons, with no player unit. `OPENSTAR_WORLD_UNIT=1` gives it one (an
  Exile of level 1 with no class, stats or experience), so that an `OPENSTAR_LUA_SCRIPT` can use `GameLib.GetPlayerUnit()`, e.g. to show a combat
  floater on it.
  `OPENSTAR_WORLD_OUTLINE=<hostile|neutral|friendly>` outlines the player's own figure as the marked unit of that
  disposition (`outline.rs`), whatever is under the mouse, to capture the outline without other units.
  `OPENSTAR_HIDE_UNITS=1` leaves the other units (`entities.rs`) out of the
  world, to compare captures, `OPENSTAR_HIDE_WEATHER=1` the weather (`weather.rs`) and `OPENSTAR_HIDE_CLOUDS=1` the
  drifting clouds and their shadows (`clouds.rs`), which take some 3 s to come in (`OPENSTAR_CAPTURE_FRAME` 500 or so). The weather takes some seconds
  to fill: give `OPENSTAR_CAPTURE_FRAME` 300 or so, e.g. `OPENSTAR_WORLD="426 4118 -660 -5157"` for snow and
  `"22 -3536 -762 -3600"` for rain. `OPENSTAR_NO_FOG=1` leaves out the fog and the land past the view distance.
  `OPENSTAR_NO_CLUTTER=1` leaves out the grass and stones on the ground (`clutter.rs`), and the profile counts what is drawn of them.
  `OPENSTAR_NO_WATER=1` leaves out the water. Find some with
  `vfs_ls <Patch dir> water:Map/Eastern`, which lists every sheet of a map with its box: a stream (`OPENSTAR_WORLD="51 2400 -920 -2800"`), or
  the shore of a deep lake to swim in, east of `OPENSTAR_WORLD="51 4160 -948 -640 -1.57"`. The log target `openstar::weather` at debug names the models that play.
- `RUST_LOG=info,openstar::scene=debug,openstar::world=debug` also names each building a tile places, with where it stands,
  and how many parts it was read as (`structure.rs`).
- `OPENSTAR_AUTO_LOGIN=<character index or name>` logs the window client in
  with `OPENSTAR_EMAIL` / `OPENSTAR_PASSWORD` and enters the world with that
  character, to capture the live in-game UI (`OPENSTAR_CAPTURE`). A name no character has (`-`) stops at character select.
- `OPENSTAR_MOUSE=<x>,<y>` holds the UI's mouse there (physical pixels), whatever the real one does, to
  capture a tooltip, a hovered window or an actor of the PreGame stage under the mouse.
- `OPENSTAR_DRIVEN=1` is for a script that drives the window by messages it posts to it (`WM_MOUSEMOVE`, `WM_LBUTTONDOWN`,
  `WM_KEYDOWN`; `PrintWindow` with flag 3 takes the picture): the posted mouse stays on the PreGame stage although the real
  one is elsewhere.
- `OPENSTAR_DRIVE=<file>` runs the lines another program appends to that file in the window client once a world is in
  (`drive.rs`), and logs what they give to the target `drive`: `lua <code>` (`lua return ...` prints), `pos` (with the state, mode and
  velocity the server is told), `near [<n>]` (the units
  nearby with their names and places), `walk <x> <z> [<within m>]` (runs there as autorun does, with collision; it says when it is there or
  stuck), `way <within m> <x> <z> <x> <z> ...` (the same from corner to corner without a stop, as for a ride), `face <x> <z> [<pitch>]`, `hold <InputAction id>` and `release <InputAction id>`
  (as if the action's key were down, for the figure's move: 24 forward, 36 jump, 150 down in the water), `put <x> <y> <z>` (there at once, in an offline world), `stop`, `activate <unit id>` (0x0097, whether or not the unit offers it here) and
  `csi <casting id> <Spell4Base id>` (0x0805: a client-side interaction that went well). With `OPENSTAR_DRIVEN=1` for the keys and clicks a
  script can play a session through.
- `RUST_LOG=info,messages=trace` prints every world message whole, both ways.
- `OPENSTAR_DATA_PATH=<Patch dir>` overrides `data_path` (e.g. on a Linux box
  next to the Windows config).
- `OPENSTAR_NO_SOUND=1` starts the client without sound, as `OPENSTAR_CAPTURE` does. `OPENSTAR_CLIENT_EXE=<file>` is the
  `WildStar64.exe` music is decoded with, if not `Client64/` next to the `Patch` folder or in the working directory.
  `OPENSTAR_SOUND_FILE=<file.wav>` writes the mix there, by the clock, and leaves the device alone: to measure what plays.
  `RUST_LOG=info,openstar_audio=debug,sound=debug` shows the zones' kits as they change, the events
  posted for them, the fight's combat and difficulty states, the UI sounds asked for and what the engine could not do. `OPENSTAR_WORLD` plays its zone's sound too.
- `RUST_LOG=info,move=debug` logs the player's slides on steep ground (where each starts and ends, the face's
  normal and the speed); `move=trace` also logs the walk's position, velocity and ground normal every frame.
- `cargo run --release -p openstar-audio --example render_event -- <Patch dir> <event name or hash> [<seconds>] [<out.wav>] [<second>:<state event> ...]`
  plays an event of `SoundEvent.tbl`, or writes it to a WAV file (outside the repository) and prints its loudness.
  State events (`4:Set_State_Zone_Mood_02`) are posted on the way, to hear music change over, and states set by number
  (`4:1227356799=2472882549`, what a full-screen movie sets).
- `cargo run --release -p openstar-audio --example dump_event -- <Patch dir> <event name, hash or object id>... [states:<group>]`
  prints what an event does: its actions, the tree each plays with its volumes, and what states change on it. `states:<group>`
  lists all that a state group changes.
- `cargo run --release -p openstar-audio --example check_music -- <Patch dir> <seconds> [dominion] <event name>...` mixes
  events in the states of a player out of combat, and tells where each is silent for more than 5 s or ends.
- `cargo run --release -p openstar-vfs --example m3_sounds -- <Patch dir> <model|all>` prints the sounds a model's sequences
  play (`SoundEvent.tbl` ids), or counts the models that have some.
- `cargo run --release -p openstar-audio --example check_media -- <Patch dir> [<n>]` reads every bank to its last object
  and decodes every media file, or one in `n` (about 80 s for all of them on 8 threads).
- `OPENSTAR_USER_DIR=<dir>` overrides the user folder the in-game addons'
  `Addons`, `Addons.xml` and `AddonSaveData` come from (the real client's
  `%APPDATA%\NCSOFT\WildStar`, `~/.local/share/Wildstar` on Linux); point it at
  a copy to test without touching the real client's settings.
  `OPENSTAR_NO_ADDON_SAVE=1` restores addon data and reads the settings `.ini` files but never writes them, nor `Addons.xml`.
- Other `OPENSTAR_*` variables in `crates/client/src` are ad-hoc debug switches;
  grep for them before adding a new one, and document any you add for others to use.

Live-server testing needs the test server on the LAN (`192.168.1.11` by default);
the user provides test credentials. Don't hard-code credentials in source or tests.
