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
- Entering the world from character select (`ServerChangeWorld`).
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

**Without a window**
- `openstar --headless` logs in, enters the world, loads the in-game addons
  and walks on command, then checks with the server's `!where` command that
  the server followed.

**Game data and scripting**
- Readers for the game's file formats:
  - the `.index`/`.archive` packs;
  - `.tex` textures (both codecs);
  - `.m3` models: geometry, skinning, animation, materials, cameras,
    collision;
  - `.tbl` tables, `.area` map tiles, `.sky` files and the string tables.
- A Lua 5.1 host matching the client's sandbox. It has the addon lifecycle,
  events, timers and a profiler. It also has the window system that the
  game's form XML and addon Lua drive.

## Not done yet

- **Other players and creatures.** The server's entity packets are not
  decoded or drawn, so the world is empty apart from you.
- **In-game UI.** The in-game addons load in the headless client, but most
  of the native libraries they need (`GameLib`, `Unit`, chat, ...) are
  missing. The windowed client shows no UI in the world.
- **Character create, delete and rename**, and realm selection.
- **Gameplay:** combat, abilities, items, chat, quests and so on. Only 8 of
  the 278 client→server messages are implemented, and 2 in part
  ([`SERVER_OPCODES_TODO.md`](SERVER_OPCODES_TODO.md)).
- **World detail:**
  - water;
  - terrain normal maps;
  - low-detail distant terrain;
  - the time of day from the server;
  - jumping;
  - camera collision;
  - the client's own camera and controls (ours are stand-ins).
- **Login extras:** two-step verification. Character rendering also has open
  issues per race ([`CHARACTER_RENDER_TODO.md`](CHARACTER_RENDER_TODO.md)).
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

[`AGENTS.md`](AGENTS.md) lists every developer switch:
- headless screenshots (`OPENSTAR_CAPTURE`);
- the `--dump-*` tools;
- the headless client's options;
- the `vfs_ls` data browser.

## Workspace

| Crate | What it does |
|---|---|
| `openstar-protocol` | The wire format, with no I/O: framing, opcodes, bit-packed messages, SRP6, RC4 and packet encryption. |
| `openstar-net` | Connections to the STS, realm and world servers. |
| `openstar-vfs` | Game data: archives, textures, models, tables and map tiles. |
| `openstar-ui` | The game's window system: form XML, layout, sprites, fonts and text markup, as a list of quads to draw. |
| `openstar-lua` | The addon scripting host and the Lua API it exposes. |
| `openstar-client` | The `openstar` program: window, Vulkan renderer, scenes, world streaming, collision, and the headless client. |

## Documentation

| File | Covers |
|---|---|
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | Reverse-engineering notes: transport, crypto, login, and the renderer's materials and lighting. |
| [`WORLD_LOADING.md`](WORLD_LOADING.md) | Entering a world: World.tbl, map tiles, terrain, streaming, player animation, collision. |
| [`LUA_API.md`](LUA_API.md) | The client's Lua sandbox, addon lifecycle, events and the window bindings. |
| [`ARCHIVE_FORMAT.md`](ARCHIVE_FORMAT.md) | The `.index`/`.archive` format. |
| [`CHARACTER_CUSTOMIZATION.md`](CHARACTER_CUSTOMIZATION.md) | How appearance data becomes models and textures. |
| [`CHARACTER_RENDER_TODO.md`](CHARACTER_RENDER_TODO.md) | Open character rendering issues. |
| [`SERVER_OPCODES_TODO.md`](SERVER_OPCODES_TODO.md) | Client→server messages, as a roadmap (generated). |
| [`AGENTS.md`](AGENTS.md) | Conventions, build commands and debug switches for contributors. |

## Legal

WildStar and its data belong to their owners. This repository contains no
game binaries or assets. Never commit the client binaries (`Client64/`), or
any extracted data, captures or dumps.
