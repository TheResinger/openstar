# Openstar

A from-scratch reimplementation of the **WildStar** game client in **Rust**
with a **Vulkan** renderer. The design is reconstructed only from the shipped
client (`WildStar64.exe`), its data files and UI, and captures of the real
client; the protocol and game rules are written up in [`spec/`](spec/README.md).
The aim is to behave like the real client. Where something is a best guess rather than confirmed,
the code and docs mark it **PROVISIONAL**.

Openstar ships no game data. It reads the `Patch` folder of an existing
WildStar install, and it needs a WildStar-compatible server to log in to.

## What works today

**Logging in**
- The full login path. STS sign-in (SRP6) gets a game token, then the realm
  handshake (RC4 packet encryption) and the world server connection run.
- The login screen: the game's own 3D planet and skybox, and the login form,
  built by the game's own PreGame Lua addons, with its options, license and
  credits, the remembered account name, the entry of a one-time password or a
  mailed code, and the client's own error screen.
- The realm list, and joining another realm from it.

**Character select**
- The roster from the server, shown on the 3D stage, and creating, renaming and
  deleting characters.
- Characters assembled from their real appearance data: body and costume
  models, the composited skin atlas, dyes, and an idle animation.
- The UI is the game's own `Character` and `CharacterSelection` addons. The
  world's escape menu leads back here (Switch Character) or out of the game.

**In the world**
- Entering the world from character select (0x00AD WorldEntryPrepare).
- The world's loading screen, while the map's terrain tiles and props stream
  in around the player on background threads.
- Textured terrain, placed props, buildings with their rooms, caves, water, ground clutter,
  the skies, their drifting clouds and weather, with the client's lighting, sun shadows, fog,
  bloom and colour grade.
- The player's own character, moving as the client's does:
  - it runs, sprints, walks, backpedals, strafes, autoruns, jumps, double jumps and dashes,
    and moves faster on roads;
  - it rides mounts and vehicles;
  - it wades and swims, dives where the camera looks, floats up and leaps out of the water;
  - it has the client's grip on the ground: it slides down steep slopes and runs up short banks;
  - its animations blend the way the client blends them;
  - it collides with the terrain and the props' collision meshes, steps up
    low ledges and stops at walls and cliffs.
- The client's camera: looking around the figure, turning it, zooming to first person, and staying clear of walls
  and the ground. Hits, dashes and spells shake it, and it leans into turns.
- Movement is sent to the server in the client's own command batches; the
  test server accepts it and saves the position.
- The other players and creatures the server registers, drawn with their
  creature models; NPCs and players in their gear. They follow the
  server's movement commands and paths, turn to the unit they fight, and walk, run and jump.
- Targeting with the mouse, Tab and the function keys, and casting from the
  action bar with keys or mouse.
- Playing with a controller, which the original client cannot, also on a Steam Deck
  ([`docs/CONTROLLER.md`](docs/CONTROLLER.md)).
- Interacting: a click or the Interact key walks to an NPC or object and uses it. It opens
  dialogs, takes and hands in quests, buys, sells and repairs at vendors, uses the bank and the taxis,
  and loots. It also crafts, and sends an emote, which the figure plays.
- Spells animate their caster and targets, play their effect models and
  particles, launch their missiles and beams and draw their telegraphs on the ground.
  Units play their death and stay down, and one in stealth is see-through.
- Music, zone ambience, the UI's sounds and the units' spells, steps and
  battle cries.
- The in-game addons run and draw, with keys and buttons going through the
  game's own key bindings. Rebinds made in the Keybind window are saved to
  the server. Among what they show:
  - action bar icons and key labels, and item, unit and skill tooltips;
  - nameplates, combat floaters, and the resurrect dialog on death;
  - the inventory, the quest log and tracker, the zone map and the Primal Matrix;
  - 3D previews in the Character, Holo-Wardrobe and Collectibles windows;
  - chat, with the server's messages, channels, item links, movable windows and tabs, the
    profanity filter and the client's own slash commands. `/c` and `/cc` send server console commands;
  - mail, guilds, the group finder, the marketplace, housing and the store. Most of these were checked by tests
    and headless sessions, not yet side by side with the real client.
- The Options screen. Its window, display, camera, graphics quality, sound,
  telegraph and most targeting settings take effect; the others are saved but do nothing yet
  ([`docs/OPTIONS_SETTINGS.md`](docs/OPTIONS_SETTINGS.md)).
- The game's movies: the logos and the trailer of a first start, the story intro
  of a new character and the previews of the character creation. Escape or the
  space bar skips one.
- The cinematics that play in the world, as a new character's landing: the
  camera, the actors, effects, sound and subtitles. Escape skips one.
- The same user folder as the real client (`%APPDATA%\NCSOFT\WildStar`,
  `~/.local/share/WildStar` on Linux), made on the first run: the downloaded addons in `Addons`,
  `Addons.xml`, the addons' saved data in `AddonSaveData` and the settings
  `.ini` files, so settings carry over between the two clients.

**Without a window**
- `openstar --headless` logs in, enters the world, loads the in-game addons
  and walks on command, round what is in the way. It can check with the server's `!where` command that
  the server followed.
- It tracks the units the server registers around the player (vitals,
  stats, faction, position) and their combat: cast bars, damage and heals,
  interrupts, crowd control, tagging, threat and cooldowns.
- It casts: it lists the character's abilities, picks and approaches a
  target and sends the cast (`abilities`, `target`, `approach`, `cast`,
  `press`, `bar`, `units near`, `combat`).

**Game rules**
- The client's combat formulas from [`spec/rules`](spec/rules): unit
  properties, rating curves, secondary stats, mitigation, Assault/Support
  Power, cast times and the cast bar, and a spell effect's tooltip value.
- Its rules for item and creature stats, buffs, faction dispositions, deaths,
  spell animations, telegraphs and how units walk and run.
- All of these are in `openstar-rules`. Outcomes the server decides arrive
  resolved and are shown as sent.

**Game data and scripting**
- Readers for the game's file formats:
  - the `.index`/`.archive` packs;
  - `.tex` textures (both codecs);
  - `.m3` models: geometry, skinning, animation, materials, cameras,
    collision;
  - `.tbl` tables, `.area` map tiles, `.sky` files and the string tables.
- Bink 2 movies (`.bk2`), with the [`bink2`](https://github.com/codingkoala/bink2-decoder)
  crate.
- An audio engine for the game's sound banks: events, random, sequence, switch
  and blend containers, interactive music, buses and volume settings, and
  sounds heard from where they are, with distance attenuation and panning. Music
  needs the codebooks in your own `WildStar64.exe`, found in `Client64` next to
  the `Patch` folder.
- A Lua 5.1 host matching the client's sandbox. It has the addon lifecycle,
  events, timers and a profiler. It also has the window system that the
  game's form XML and addon Lua drive, and the `Unit` class (vitals, stats,
  cast bar, tagging, crowd control, targets) kept in step with the server.
- 929 of the client's 1006 Lua library natives, including all 730 the stock
  addons call ([`docs/LUA_NATIVES_TODO.md`](docs/LUA_NATIVES_TODO.md)): among
  them abilities and AMPs, groups and matchmaking, chat, friends, mail,
  guilds, housing, crafting, costumes, challenges, achievements, paths, quests
  and the communicator, NPC dialog and player-to-player trading. Some are
  partial: they may still fail in states that are not modelled yet.
- Codecs for some 1000 messages, 337 of them generated from newer specs than the
  imported wire crate's by `tools/gen_wire.py`.

## Not done yet

- **Interacting with the world**, in part. Housing decor cannot be placed with the mouse, and some keys, such as
  sitting down and the path ability, do nothing yet ([`docs/CONTROLS.md`](docs/CONTROLS.md)).
- **In-game UI.** Some natives are partial. The minimap shows no interiors, speech bubbles are not drawn, and
  92 of the 1061 events the addons wait for are never fired
  ([`docs/LUA_EVENTS_TODO.md`](docs/LUA_EVENTS_TODO.md)).
- **Some gameplay requests.** 314 of the 386 client→server messages are
  implemented, and 5 in part. About half of the rest are not specified yet
  ([`docs/SERVER_OPCODES_TODO.md`](docs/SERVER_OPCODES_TODO.md)).
- **Sound.** What units shout and mutter of their own accord, and reverb.
- **World detail:**
  - wind on the weather's particles;
  - the wakes and ripples of what moves through water.
- **Characters.** Realm transfer, and a few open rendering issues
  ([`docs/CHARACTERS.md`](docs/CHARACTERS.md#render-issues)).

## Build and run

You need stable Rust and a Vulkan 1.3 driver. No Vulkan SDK or shader
compiler is needed: shaders are compiled from WGSL at startup. Windows is
the main target. It also builds and runs on Linux, where building needs the ALSA and udev
headers (`libasound2-dev` and `libudev-dev` on Debian and Ubuntu).
On a Mac with Apple silicon it builds and runs too, but is not finished: it needs MoltenVK
(`brew install vulkan-loader molten-vk`), and there is no release package.

```sh
cargo build --workspace
cargo test  --workspace

cargo run -p openstar-client          # the client; reads config/client.toml
```

### Configuration

`config/client.toml`:

```toml
host = "localhost"   # the server
port = 23115         # realm server
sts_port = 6600      # STS (login) server
connect_timeout_ms = 5000

# The WildStar "Patch" folder. When unset, the client mounts a "Patch"
# folder next to its executable. OPENSTAR_DATA_PATH overrides it.
data_path = "C:/Games/WildStar/Patch"
```

A launcher can choose a server for one run of the windowed client.

```sh
openstar --host game.example --port 23115 --sts-port 6600
```

Omitted fields keep their configured values. An option the client does
not know stops it with an error.
Use a hostname or bare IP address and ports from 1 to 65535. Sign in on
the usual login screen. The settings stay in memory unless you click
**Save** in the Server panel. To keep automatic sign-in tied to its
configured server, these options cannot be combined with
`OPENSTAR_AUTO_LOGIN`. Headless mode keeps its own options.

The client needs the game data: if it can't mount any archives from that
folder, it exits with an error that names the folder it looked in. Write
Windows paths with forward slashes or in single quotes (`'D:\WildStar\Patch'`).
In double quotes, TOML reads a backslash as the start of an escape sequence.

### Logs and crashes

Each run writes a log file, and a crash adds a `.crash.txt` file beside it. They are in
`%LOCALAPPDATA%\Openstar\logs` on Windows and `~/.local/state/openstar/logs` on
Linux, and the 10 newest of each are kept. Please attach both to a bug report,
after a look through them: they can hold folder names and character names.

### Trying it without a server

```sh
# Character select with a sample roster
OPENSTAR_FAKE_CHARACTERS=1 cargo run -p openstar-client

# Walk around Everstar Grove offline: world id, x y z, facing
OPENSTAR_WORLD="990 -771.823 -904.2852 -2269.56 2.0" OPENSTAR_FAKE_CHARACTERS=1 \
  cargo run -p openstar-client
```

In the world, the game's default key bindings apply: W/A/S/D move, Space
jumps, dragging with the right mouse button turns the character, dragging with the
left looks around it, and the wheel zooms. F8 opens the dev log and F9 opens the
Lua profiler.

[`docs/agents/debugging.md`](docs/agents/debugging.md) lists every developer switch:
- headless screenshots (`OPENSTAR_CAPTURE`);
- the `--dump-*` tools;
- the headless client's options;
- the `vfs_ls` data browser (in [`AGENTS.md`](AGENTS.md)).

## Workspace

| Crate | What it does |
|---|---|
| `openstar-wire` | The wire codec, generated from `spec/protocol`: bit stream, frames, envelopes, the frame cipher, routing by connection state and a typed struct for every message. |
| `openstar-protocol` | The client's view of the protocol, with no I/O: pre-game types, movement and chat commands, GUIDs, SRP6 and RC4. |
| `openstar-net` | Connections to the STS, realm and world servers. |
| `openstar-vfs` | Game data: archives, textures, models, tables and map tiles. |
| `openstar-tables` | A self-describing `.tbl` reader and writer, with typed readers generated from the tables' headers. |
| `openstar-nav` | A walkable navigation grid with A*, which the headless client finds its way with. |
| `openstar-rules` | The client's game rules from `spec/rules`: combat formulas, stats, casts, telegraphs, spell animations, missiles and locomotion. |
| `openstar-ui` | The game's window system: form XML, layout, sprites, fonts and text markup, as a list of quads to draw. |
| `openstar-lua` | The addon scripting host and the Lua API it exposes, including the `Unit` class and the unit, spell and combat state behind it. |
| `openstar-audio` | The sound engine: sound banks, media decoding, event playback and mixing, and the sound device. |
| `openstar-client` | The `openstar` program: window, Vulkan renderer, scenes, world streaming, collision, and the headless client. |
| `openstar-plugin-api` | The C interface between the client and its native plugins. |
| `openstar-plugins` | Finds and loads the plugins the player has enabled ([how to install one](docs/client/plugins.md)). |

## Documentation

The guides for players and addon authors start at [`docs/index.md`](docs/index.md), and are built into a site
with the Lua reference ([`docs/internals/documentation.md`](docs/internals/documentation.md)).

| File | Covers |
|---|---|
| [`spec/`](spec/README.md) | The protocol (one file per message) and the client's game rules: the source of truth. |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | The binary's subsystems, where the protocol lives in the code, and the renderer's materials and lighting. |
| [`docs/WORLD_LOADING.md`](docs/WORLD_LOADING.md) | Entering a world: World.tbl, map tiles, terrain, streaming, player animation, collision. |
| [`docs/LUA_API.md`](docs/LUA_API.md) | The client's Lua sandbox, addon lifecycle, events and the window bindings. |
| [`docs/CONTROLLER.md`](docs/CONTROLLER.md) | Playing with a controller: the design and what is built. |
| [`docs/CONTROLLER_ADDON.md`](docs/CONTROLLER_ADDON.md) | `OpenstarControllerLib`, the controller's settings for an addon. |
| [`docs/CONTROLS.md`](docs/CONTROLS.md) | How a key reaches the game through the client's bindings, and the actions still to build. |
| [`docs/OPTIONS_SETTINGS.md`](docs/OPTIONS_SETTINGS.md) | What each Options screen setting drives, and which do nothing yet. |
| [`docs/ARCHIVE_FORMAT.md`](docs/ARCHIVE_FORMAT.md) | The `.index`/`.archive` format. |
| [`docs/CHARACTERS.md`](docs/CHARACTERS.md) | How appearance data becomes models and textures, and the open character rendering issues. |
| [`docs/SERVER_OPCODES_TODO.md`](docs/SERVER_OPCODES_TODO.md) | Client→server messages, as a roadmap (generated). |
| [`docs/LUA_NATIVES_TODO.md`](docs/LUA_NATIVES_TODO.md) | The Lua library natives, as a roadmap with how often the stock addons call each (generated). |
| [`docs/LUA_EVENTS_TODO.md`](docs/LUA_EVENTS_TODO.md) | The events the stock addons wait for, and which Openstar never fires (generated). |
| [`AGENTS.md`](AGENTS.md) | Conventions and build commands for contributors, with an index of the details in `docs/agents/`. |

## License and credits

Openstar is released under the [MIT License](LICENSE).

It builds on `wildstar-rs-client-sdk` by the Nexus Ascension Contributors,
also MIT licensed: the client spec in `spec/` and the `openstar-wire`,
`openstar-tables` and `openstar-nav` crates come from it, and
`openstar-rules` is written from its rules spec. [`NOTICE.md`](NOTICE.md)
lists what was imported and how it has changed; the imported crates keep
their own `LICENSE` files.

Release packages include the licences of the third-party crates and the Rust
standard library in the binary. `python tools/gen_third_party_licenses.py
<target triple> <out dir>` collects them, and fails if a crate has none.

## Legal

WildStar and its data belong to their owners. This repository contains no
game binaries or assets. Never commit the client binaries (`Client64/`), or
any extracted data, captures or dumps.
