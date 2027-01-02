# AGENTS.md

Guidance for AI coding agents working in this repository.

## What this is

Openstar is a from-scratch reimplementation of the **WildStar** game client in
**Rust** with a **Vulkan** renderer. The design is reconstructed from the shipped
binary (`Client64/WildStar64.exe`), its game data and its own UI scripts. The
client's protocol and game rules are written up in `spec/` (see "Provenance"
below), which is the source of truth for anything the binary decides.

Current scope: the full login (STS/SRP6, realm handshake, world connection), the login, realm-select and
character-select screens, and the world. Both PreGame screens and the in-game UI are the game's own Lua addons
and form XML, run by `openstar-lua` and drawn through `openstar-ui` and our Vulkan renderer. In the world the
client streams and draws terrain, props and sky; moves the player with the client's controls, camera, ground
movement, swimming and collision; draws the other units with their gear and animations; and shows spells (animations,
effect models, particles, missiles, telegraphs), nameplates and combat floaters, the outline of the unit under the mouse, the flash of a unit that is hit and the
skies' weather, with sound. It targets units, interacts with them (NPC windows, vendors, loot requests) and
casts from the action bar. A headless mode enters the world without a window: it walks, tracks
the units and their combat, and casts. Every library native the stock addons
call is built, some in part (`docs/LUA_NATIVES_TODO.md`).

Not built yet: the minimap inside buildings, reverb, and most other gameplay requests (`docs/SERVER_OPCODES_TODO.md`).
`README.md` has the user-facing summary, and the GitHub issues track the open work.

## Where to read more

This file holds what every task needs. The details live in the files below: read one when your task touches its
area, not up front, and search the long ones instead of reading them whole.

| File | Read it when |
|------|--------------|
| `docs/agents/crates.md` | working inside a crate: its modules and files, and how wire messages are generated |
| `docs/agents/lua-modules.md` | working on `openstar-lua`: one line per module with its natives and opcodes (long: search it) |
| `docs/agents/debugging.md` | checking a change headless, taking captures, profiling, or adding an `OPENSTAR_*` switch |
| `docs/agents/provenance.md` | reversing something, writing or editing a spec, or importing code |
| `docs/internals/documentation.md` | adding, moving or renaming a document: `docs/` is also built as a site, where a dead link fails the build |

Keep this file short: it is loaded into every session. Put new detail in the file that covers it, link files by
path, and do not `@`-import them here, which would load them every time. When a merge conflicts here, keep the short
crate table and move the other side's detail to `docs/agents/`.

## Workspace layout

| Crate | Path | Role |
|-------|------|------|
| `openstar-wire` | `crates/wire` | The full wire codec generated from `spec/protocol`: framing, cipher, routing, a struct per message. `std` only. |
| `openstar-protocol` | `crates/protocol` | The client's view of the protocol over `openstar-wire`: pre-game types, movement and chat commands, GUIDs, SRP6, RC4. No I/O. |
| `openstar-net` | `crates/net` | The STS, realm and world TCP connections; emits `NetEvent`s. |
| `openstar-vfs` | `crates/vfs` | Game data: archives, `.tex`, `.m3`, `.sky`, `.tbl`, `.area`. |
| `openstar-tables` | `crates/tables` | `.tbl` reader and byte-exact writer, generated typed readers. `std` only. |
| `openstar-nav` | `crates/nav` | A walkable navigation grid with A*, baked from geometry handed in. Reads no files. `std` only. |
| `openstar-rules` | `crates/rules` | The client's game rules from `spec/rules`, one module per spec. No I/O. |
| `openstar-ui` | `crates/ui` | The game's window system: form XML, layout, sprites, fonts, input, as a `DrawList`. No GPU or I/O. |
| `openstar-lua` | `crates/lua` | The addon scripting host, the native Lua libraries and the game state behind them. No I/O. |
| `openstar-audio` | `crates/audio` | The sound engine: Wwise banks and media, events, mixing, positioned sound, the device. |
| `openstar-plugin-api` | `crates/plugin-api` | The C interface between the client and its native plugins. `std` only. |
| `openstar-plugins` | `crates/plugins` | Finds and loads the native plugins the player has enabled. |
| `openstar-client` | `crates/client` | The `openstar` binary: winit + Vulkan (ash), scenes, world streaming, units and spells, UI drawing, sound, the headless mode. |

Dependency direction: `client → net → protocol`, `client → vfs`, `client → audio → vfs`,
`client → lua → ui`, `client → nav`, `client → plugins → plugin-api`; `wire`, `tables` and `nav` depend on nothing (std only)
and may be used by any crate; `rules` depends only on `tables`. Keep `protocol`, `wire`, `tables`, `nav` and
`vfs` free of networking/GPU dependencies. New message codecs belong in
`openstar-wire` (generated from `spec/protocol`), not as hand-written bodies in
`openstar-protocol`. After adding or changing a spec, rerun
`python tools/gen_wire.py` (see `docs/agents/crates.md`). Shared dependency versions live in
the root `Cargo.toml` `[workspace.dependencies]`; crates use `dep.workspace = true`.

## Reference docs (read before changing the related area)

- `ARCHITECTURE.md`: RE findings and how they map to the code (transport,
  framing, crypto, STS, world connection, renderer).
- `docs/ARCHIVE_FORMAT.md`: `.index`/`.archive` format.
- `docs/WORLD_LOADING.md`: what 0x00AD WorldEntryPrepare carries and how the client turns
  a world id into files (World.tbl, `.map`, `.area` tiles, loading screen).
- `docs/CHARACTERS.md`: how appearance data resolves to models and textures, then
  the open character rendering issues, plus debugging tips.
- `spec/`: the client's protocol and game rules, reverse-engineered from the
  binary. `spec/protocol/<opcode>-<Name>.md` has one spec per message,
  `spec/rules/*.md` the client-side game rules (combat formulas, spell effects,
  telegraphs, threat, locomotion, death, quests, ...), and `spec/INDEX.md`,
  `spec/INDEX-opcodes.tsv` / `.json` index every opcode. Read the matching
  spec before implementing a message or a rule.
- `docs/SERVER_OPCODES_TODO.md`: the client→server opcodes as a roadmap. It is
  **generated** from `spec/INDEX-opcodes.tsv`: regenerate with
  `python tools/gen_server_opcodes.py docs/SERVER_OPCODES_TODO.md` instead of
  hand-editing the table, and tick boxes when you implement an opcode.
- `docs/LUA_API.md`: the client's embedded Lua (5.1.4 + sandbox), how natives are
  registered, addon lifecycle, event dispatch, and what each native we built does and leaves out. The
  full generated catalogue is `docs/lua_api_catalogue.md`; regenerate it with
  the scripts in `tools/lua_api/` (commands in `docs/LUA_API.md`).
- `docs/LUA_NATIVES_TODO.md`: the library natives, in-game globals, object and window methods as a roadmap, each ticked when built, with how often the stock
  addons call it. It is **generated**: regenerate with
  `cargo run -p openstar-client -- --gen-natives-todo docs/LUA_NATIVES_TODO.md` (needs the game data) instead of
  hand-editing it, after building natives. The headless `unbuilt` command lists the same natives in a live session.
- `docs/LUA_EVENTS_TODO.md`: the events the stock addons wait for and whether Openstar fires them. **Generated**:
  `cargo run -p openstar-client -- --gen-events-todo docs/LUA_EVENTS_TODO.md`; headless `unfired` lists them live.
- `docs/CONTROLS.md`: how a key reaches the game through the client's bindings, the input actions we do not act on
  yet, and saving rebinds.
- `docs/CONTROLLER.md`: playing with a controller, which the real client cannot: the design and what is built.
- `docs/internals/plugins.md`: native plugins: how they are loaded, the C interface, writing one.
- `docs/OPTIONS_SETTINGS.md`: how the Options screen's console variables reach the game: the shared plumbing,
  saving and loading, what each setting drives, and which nothing acts on yet.
- `tools/frida/`: Frida scripts for capturing the real client's traffic.

Update these docs when your change confirms, corrects or extends what they say.
Mark guesses as **PROVISIONAL** and confirmed facts with their source (decompiled
address, `spec/` file, or verified against real data).

## Provenance (clean room)

Everything in this repository is derived only from the client binary (`WildStar64.exe`, build 16042), the client's
data files, its stock Lua addons and form XML, and captures or screenshots of an unmodified client. Public combat
logs of the retail servers and the players' guides and addons for the live game may stand for what the retail game
did (`[retail-log]`, `[retail-addon]`), not for how the client works.

Do not read, port or cite third-party server emulators, asset viewers or other
reimplementations, and do not describe what "a server" or "another project"
does as evidence. The test server on the LAN is a black box to talk to, not a source.

The spec in `spec/` is the source of truth. When code and spec disagree, find out which is wrong from the binary
or data, fix it, and update the spec. When you reverse something new, write it into `spec/` in the same format.
Generated code (`crates/wire/src/generated`, `crates/lua/src/generated`, `docs/lua_api_catalogue.md`) is
regenerated, never hand-edited. The spec format, the status levels, how to cite each source and the rules for
imported crates are in `docs/agents/provenance.md`.

## Build, test, run

Windows, stable Rust, a Vulkan runtime (`vulkan-1.dll`). No Vulkan SDK or shader
toolchain is needed: WGSL shaders are compiled to SPIR-V at startup with `naga`.

```sh
cargo build --workspace
cargo test  --workspace
cargo clippy --workspace

cargo run -p openstar-client                                  # GUI client (reads config/client.toml)
cargo run -p openstar-net  --example handshake [-- host port] # headless handshake probe
cargo run -p openstar-vfs  --example vfs_ls -- <Patch dir> [path|grep:<s>|tblgrep:<table>|text:<id>,...|props:<map>|terrain:<map>[@x,z]|water:<map>|ground:<map>|<s>] [out]
cargo run -p openstar-vfs  --example m3_lut -- <Patch dir> <vfs path>
```

Dependencies and `openstar-vfs` are built at `opt-level = 3` even in dev builds
(LZMA + DCT decoding is ~10x slower otherwise), and our own crates at `opt-level = 1` (an unoptimised client
runs at about half the frame rate). Don't remove those profile overrides.

### Configuration and game data

- `config/client.toml`: server `host`, `port` (realm), `sts_port`, and
  `data_path` (the WildStar `Patch` folder). If `data_path` is unset, the client
  mounts `Patch` next to the exe. The GUI client exits with an error naming
  the folder (and whether it came from the env var, the config or the default)
  if no archives mount there, and on a config file that does not parse.
- `Client64/` holds the original proprietary client binaries. It is git-ignored
  and **must never be committed**. The same applies to any extracted game assets,
  captures, or dumps: write those outside the repo or to a git-ignored location.

### Headless verification

The renderer and the world can be checked without anyone looking at the screen: `OPENSTAR_CAPTURE=<file.ppm>`
renders a frame and exits, `openstar --headless` enters the world with no window, and `OPENSTAR_WORLD` enters one
with no server. Every switch, dump mode and profiler is in `docs/agents/debugging.md`.

Live-server testing needs the test server (the address in `config/client.toml`);
the user provides test credentials. Don't hard-code credentials in source or tests.

## Conventions

- **Fidelity first.** The goal is to match the real client. Base behaviour on
  evidence (decompilation, `spec/`, the real data files), not on
  guesses that happen to look right. When you can't confirm something, say so in a
  comment and in the relevant doc.
- **One implementation per thing.** Before writing a parser or codec, check
  whether `openstar-wire`, `openstar-tables` or `openstar-nav` already has it,
  and build on or replace the older one rather than keeping two.
- Cite the source in comments where it helps: e.g. the decompiled function
  (`FUN_14033bb50`), the table/field name verbatim from `.tbl`, the `spec/` file.
- Errors: `thiserror` in library crates, `anyhow` in the client binary. Use
  `log` macros, not `println!`, outside examples and dev dump tools.
- Unit-test format parsers and crypto with known vectors or real-data round trips
  (see existing tests in `protocol` and `vfs`). Tests must not need game data or
  a network unless they are clearly gated.
- Keep heavy asset decoding off the render thread (`loader.rs`).
- Shaders live in `crates/client/src/scene.wgsl` and `ui.wgsl`; vertex layouts
  in `scene.rs` / `ui_render.rs` must stay in sync with the WGSL inputs. WGSL
  clip space is y-up: naga's SPIR-V writer flips y for Vulkan.

## Git

- Work on a feature branch; `main` is the integration branch.
- Run `cargo test --workspace` and make sure the workspace builds before committing.

## Commits, issues and documents

* Write commit messages in the repository's style: a short imperative-ish summary line (`git log --oneline` shows
  it), then a body that says why when the change is not obvious.
* **No attribution of how the work was produced.** Do not add co-author trailers naming a tool, "made by"
  footers or similar lines to commits, pull requests, issues, comments, code, documents, changelogs or
  release notes. The person who submits a change takes responsibility for it. Language models as a subject of the
  software (an LLM gateway, a model name in a config example) are fine; talk about how a change was made is not.
* Do not push, force-push, rewrite published history or change remotes unless the person you work for asks you to.
* Keep changes focused. Do not reformat files you did not otherwise touch, and do not delete tests to make a
  suite pass.
* If something looks wrong in the data or the protocol, report it with its evidence (a file and line, a packet
  dump, a recording) rather than silently changing it.