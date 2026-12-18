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
  built by the game's own PreGame Lua addons.

**Character select**
- The roster from the server, shown on the 3D stage.
- Characters assembled from their real appearance data: body and costume
  models, the composited skin atlas, dyes, and an idle animation.
- The UI is the game's own `Character` and `CharacterSelection` addons.

**In the world**
- Entering the world from character select (0x00AD WorldEntryPrepare).
- The world's loading screen, while the map's terrain tiles and props stream
  in around the player on background threads.
- Textured terrain, placed props and the cell's sky, with the client's
  lighting, bloom and colour grade.
- The player's own character, walking with W/A/S/D:
  - it runs, walks backwards and strafes;
  - its animations blend the way the client blends them;
  - it collides with the terrain and the props' collision meshes, steps up
    low ledges and stops at walls and cliffs.
- Position and facing are sent to the server; the test server accepts them
  and saves them.
- The other players and creatures the server registers, drawn with their
  creature models; NPCs and players in their gear.
- The in-game addons run and draw, with keys and buttons going through the
  game's own key bindings. They use the same user folder as the real client
  (`%APPDATA%\NCSOFT\WildStar`, `~/.local/share/Wildstar` on Linux): the
  downloaded addons in `Addons`, `Addons.xml`, and the addons' saved data in
  `AddonSaveData`, so settings carry over between the two clients.

**Without a window**
- `openstar --headless` logs in, enters the world, loads the in-game addons
  and walks on command, then checks with the server's `!where` command that
  the server followed.
- It tracks the units the server registers around the player (vitals,
  stats, faction, position) and their combat: cast bars, damage and heals,
  interrupts, crowd control, tagging, threat and cooldowns.
- It casts: it lists the character's abilities, picks and approaches a
  target and sends the cast (`abilities`, `target`, `approach`, `cast`,
  `press`, `units near`, `combat`). Against the test server, casts on a
  hostile creature hit it, stun it and start their cooldowns.

**Game rules**
- The client's combat formulas from [`spec/rules`](spec/rules): unit
  properties, rating curves, secondary stats, mitigation, Assault/Support
  Power, cast times and the cast bar, and a spell effect's tooltip value
  (`openstar-rules`). Outcomes the server decides arrive resolved and are
  shown as sent.

**Game data and scripting**
- Readers for the game's file formats:
  - the `.index`/`.archive` packs;
  - `.tex` textures (both codecs);
  - `.m3` models: geometry, skinning, animation, materials, cameras,
    collision;
  - `.tbl` tables, `.area` map tiles, `.sky` files and the string tables.
- A Lua 5.1 host matching the client's sandbox. It has the addon lifecycle,
  events, timers and a profiler. It also has the window system that the
  game's form XML and addon Lua drive, and the `Unit` class (vitals, stats,
  cast bar, tagging, crowd control, targets) kept in step with the server.
- 672 of the client's 1006 Lua library natives, including 569 of the 730 the
  stock addons call ([`docs/LUA_NATIVES_TODO.md`](docs/LUA_NATIVES_TODO.md)): among
  them abilities and AMPs, groups and matchmaking, chat, friends, mail,
  guilds, housing, crafting, costumes, challenges, achievements, paths, quests
  and the communicator, NPC dialog and player-to-player trading.
- A codec for every specified message: 662 from the imported wire crate and
  276 more generated from newer specs by `tools/gen_wire.py`.

## Not done yet

- **In-game UI.** The in-game addons load and draw, but about a third of the
  library natives are missing, and some built ones are partial
  ([`docs/LUA_NATIVES_TODO.md`](docs/LUA_NATIVES_TODO.md)), and much of the state behind
  the built ones only fills in as the server sends it. Drag and drop, the
  tradeskill achievements and several crafting and housing natives are among
  the gaps. The windowed client has no targeting or casting yet.
- **Character create, delete and rename**, and realm selection.
- **Gameplay** beyond casting: items, chat, quests, paths, housing and so on.
  46 of the 386 client→server messages are implemented, and 3 in part
  ([`docs/SERVER_OPCODES_TODO.md`](docs/SERVER_OPCODES_TODO.md)). Some server messages
  the client handles are not decoded yet (`gen_wire.py --list-skipped`).
- **World detail:**
  - water;
  - terrain normal maps;
  - low-detail distant terrain;
  - the time of day from the server;
  - jumping;
  - camera collision;
  - the client's own camera and controls (ours are stand-ins).
- **Login extras:** two-step verification. Character rendering also has open
  issues per race ([`docs/CHARACTERS.md`](docs/CHARACTERS.md#render-issues)).
- The windowed in-world client has been tested offline and against a local
  test server, but not against the LAN test server yet.

## Build and run

You need stable Rust and a Vulkan 1.3 driver. No Vulkan SDK or shader
compiler is needed: shaders are compiled from WGSL at startup. Windows is
the main target. It also builds and runs on Linux.

```sh
cargo build --workspace
cargo test  --workspace

cargo run -p openstar-client          # the client; reads config/client.toml
```

### Configuration

`config/client.toml`:

```toml
host = "127.0.0.1"   # the server
port = 23115         # realm server
sts_port = 6600      # STS (login) server
connect_timeout_ms = 5000

# The WildStar "Patch" folder. When unset, the client mounts a "Patch"
# folder next to its executable. OPENSTAR_DATA_PATH overrides it.
data_path = "C:/Games/WildStar/Patch"
```

The client needs the game data: if it can't mount any archives from that
folder, it exits with an error that names the folder it looked in. Write
Windows paths with forward slashes or in single quotes (`'D:\WildStar\Patch'`).
In double quotes, TOML reads a backslash as the start of an escape sequence.

### Trying it without a server

```sh
# Character select with a sample roster
OPENSTAR_FAKE_CHARACTERS=1 cargo run -p openstar-client

# Walk around Everstar Grove offline: world id, x y z, facing
OPENSTAR_WORLD="990 -771.823 -904.2852 -2269.56 2.0" OPENSTAR_FAKE_CHARACTERS=1 \
  cargo run -p openstar-client
```

In the world: W/A/S/D walk relative to the camera, a mouse drag turns it,
and the wheel zooms. F8 opens the dev log and F9 opens the Lua profiler.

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
| `openstar-nav` | World geometry parsers and a walkable navigation grid with A*. |
| `openstar-rules` | The client's game rules from `spec/rules`: combat formulas, stats, casts. |
| `openstar-ui` | The game's window system: form XML, layout, sprites, fonts and text markup, as a list of quads to draw. |
| `openstar-lua` | The addon scripting host and the Lua API it exposes, including the `Unit` class and the unit, spell and combat state behind it. |
| `openstar-client` | The `openstar` program: window, Vulkan renderer, scenes, world streaming, collision, and the headless client. |

## Documentation

| File | Covers |
|---|---|
| [`spec/`](spec/README.md) | The protocol (one file per message) and the client's game rules: the source of truth. |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | The binary's subsystems, where the protocol lives in the code, and the renderer's materials and lighting. |
| [`docs/WORLD_LOADING.md`](docs/WORLD_LOADING.md) | Entering a world: World.tbl, map tiles, terrain, streaming, player animation, collision. |
| [`docs/LUA_API.md`](docs/LUA_API.md) | The client's Lua sandbox, addon lifecycle, events and the window bindings. |
| [`docs/ARCHIVE_FORMAT.md`](docs/ARCHIVE_FORMAT.md) | The `.index`/`.archive` format. |
| [`docs/CHARACTERS.md`](docs/CHARACTERS.md) | How appearance data becomes models and textures, and the open character rendering issues. |
| [`docs/SERVER_OPCODES_TODO.md`](docs/SERVER_OPCODES_TODO.md) | Client→server messages, as a roadmap (generated). |
| [`docs/LUA_NATIVES_TODO.md`](docs/LUA_NATIVES_TODO.md) | The Lua library natives, as a roadmap with how often the stock addons call each (generated). |
| [`AGENTS.md`](AGENTS.md) | Conventions and build commands for contributors, with an index of the details in `docs/agents/`. |

## License and credits

Openstar is released under the [MIT License](LICENSE).

It builds on `wildstar-rs-client-sdk` by the Nexus Ascension Contributors,
also MIT licensed: the client spec in `spec/` and the `openstar-wire`,
`openstar-tables` and `openstar-nav` crates come from it, and
`openstar-rules` is written from its rules spec. [`NOTICE.md`](NOTICE.md)
lists what was imported and how it has changed; the imported crates keep
their own `LICENSE` files.

## Legal

WildStar and its data belong to their owners. This repository contains no
game binaries or assets. Never commit the client binaries (`Client64/`), or
any extracted data, captures or dumps.
