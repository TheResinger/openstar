# Crates in detail

What each crate holds, module by module. `AGENTS.md` has the one-line summary and the dependency rules.
Update the crate's section here when a module is added or its role changes.

## `openstar-protocol` (`crates/protocol`)

The client's view of the protocol over `openstar-wire` (re-exported as `wire`): pre-game types built from wire messages (`pregame`: `CharacterSummary`, `ChangeWorld`, `decode_character_list`), movement and chat command helpers (`commands`), GUID helpers (`guid`), SRP6 (`srp6`) and RC4 (`rc4`) for STS. No I/O.

## `openstar-net` (`crates/net`)

TCP connections: STS auth (`sts`, port 6600), and the realm (23115) and world connections (`conn`: frames opened and sealed with `openstar-wire` per connection state, ping/pong, rekey). Emits `NetEvent`s to the client, with every message it does not handle itself as `NetEvent::Message(AnyMessage)`.

## `openstar-vfs` (`crates/vfs`)

Game data: KCAP `.index`/`.archive` mounting, `.tex` (raw + DCT codec), `.m3` models (geometry, skinning, bones, animation, collision, and the particle effects: emitter blocks, their tracks, life curves and spawn shapes, in `m3/particle.rs`), `.sky`, `.tbl` tables, `.area` map tiles (placed props, terrain heights and layers).

## `openstar-ui` (`crates/ui`)

Retained window tree for the game's UI: form XML (`form`, `template`), anchors and layout (named anchors: a form edge's `*EdgeControlsAnchor` that siblings' `*AnchorPoint` follow), sprites (`sprite`), colours, fonts, text layout and glyph atlas (`font`), the glyphs as GDI makes them (`glyph`, over skrifa), AML markup (`aml`), input and window events (`input`), the SliderBar's value, parts and dragging (`slider`), scroll bars: their strip of the client rect, range, parts and mouse (`scroll`), the Grid's columns, rows, selection and focus (`grid`), the drag in progress and what the mouse does to it (`drag`), the BagWindow's layout, mouse and drawing (`bag`), the CostumeWindow's state, spin and mouse (`costume`; its model is drawn as a `TexRef::Preview` the client renders), the MatrixWindow's hex graph, its zoom, pan, clicks and ranks (`matrix`), the zone map's picture, objects, points of interest and player arrow (`zone_map`), and a `DrawList` of textured quads, which can be scaled, moved and turned (`render`, `draw`). No GPU or I/O: files come through `UiFiles`.

## `openstar-lua` (`crates/lua`)

UI addon scripting host. Its modules are listed one per line in [`lua-modules.md`](lua-modules.md).

## `openstar-wire` (`crates/wire`)

The full wire codec generated from `spec/protocol`: LSB-first bitstream (`bits`), outer/inner framing and envelopes (`frame`, `envelope`), the startup and session `FrameCipher` (`cipher`), connection-state routing (`route`, `ConnState`), and a typed struct for every specified message (`generated`). `std` only, edition 2024. Imported from a clean-room client SDK; MIT, see `crates/wire/LICENSE`.

## `openstar-tables` (`crates/tables`)

Self-describing `.tbl` reader and byte-exact writer, character creation/appearance helpers, and a `build.rs` that generates typed readers from the tables' own headers when `WS_TBL_DIR` points at extracted `.tbl` files (a synthetic fixture otherwise). `std` only. MIT, see `crates/tables/LICENSE`.

## `openstar-nav` (`crates/nav`)

World geometry parsers (`.area` terrain, props, water, zones; `.m3` geometry; `.i3`/`.dgn`) and a layered walkable navigation grid with A* (`bake`, `grid`, `path`, `clear`). `std` only. MIT, see `crates/nav/LICENSE`.

## `openstar-rules` (`crates/rules`)

The client's game rules from `spec/rules`, one module per spec, each function citing the client function it mirrors. So far `combat-formulas.md`: `GameFormula.tbl` rows (`formula`), unit properties (`unit`, `CombatUnit`), rating curves, secondary stats, mitigation, Assault/Support Power, power softcap and PvP multipliers (`combat`), a `Spell4Effects` row's tooltip magnitude (`spell`), and a cast's duration and cast bar from `Spell4` / `Spell4Base`, and an ability's `Spell4` row at a tier (`cast`); `spell-effects.md` §4: which targets of a cast get a buff, how long it lasts and which buff bar lists it (`buff`); `creature-presentation.md` §3.4: the `Faction2` chains and `Faction2Relationship` levels a disposition comes from (`faction`); `creature-stats.md`: a creature's base properties from `CreatureLevel` and its archetype, difficulty and tier (`creature`), which `openstar-lua` gives each creature it registers; `item-data.md` §6: an item's stats from its stat and budget rows and its slot (`item`). Only what the client computes; outcomes the server decides arrive resolved. No I/O.

## `openstar-audio` (`crates/audio`)

The client's audio, as `spec/rules/audio.md` describes it. `files` finds banks and media in the archives by ID. `wem`, `adpcm`, `vorbis`, `codebooks` and `decoder` turn one media file into samples; Vorbis packets are rebuilt as standard ones for `lewton`, with the codebooks read at run time from the user's `WildStar64.exe` (without it only ADPCM plays). `bank` and `hirc` read a bank's chunks and objects. `engine` posts events and mixes what they start, with `place` (the listener, attenuation, panning and the low-pass filter), `voice` (one playing file: resampling, loops, gain, panning, filter) and `music` (segments, playlists; the engine's `Follow` changes over between them as states change); it does no I/O and asks for its media, so the tests and the `render_event` example run it offline. `system` runs it: a loader thread reads banks and media, the audio thread mixes 60 ms ahead into a ring that the device (`output`, cpal) empties, opens the device again when it is lost, and plays on unheard without one.

## `openstar-client` (`crates/client`)

Binary `openstar`: winit + Vulkan 1.3 (ash, dynamic rendering) + egui. `renderer.rs` (Vulkan context), `backdrop.rs` (the PreGame scenes as the scripts build them: map props, skies, actor rigs, cameras), `scene.rs` + `scene.wgsl` (draws them), `env_map.rs` (the sky environment cube the lighting reflects), `post.rs` + `post.wgsl` (the client's bloom and colour grade between the scene and the UI), `costume.rs` (character assembly: skin and armour atlases, gear), `dye.rs`, `sound.rs` (what is played: the music and ambience of the PreGame screens and the zones, the addons' `Sound.Play`, the units' sounds from where they are, and the volume settings), `unit_sound.rs` (the units' sounds: their spells' effects (their missiles' come from `spell_missile.rs`), the steps their models' events ask for on the ground under them, their cries, and their switches and health), `zone_sound.rs` (the zones' sound kits and when their music and ambience start, stop and start over), `loader.rs` (background asset loading), `world.rs` (World.tbl row, terrain meshes, tile and model streaming around the player), `world_camera.rs` (the camera behind the player: turning, zoom, collision), `play.rs` (the world session: loading screen, walking, movement to the server), `particles.rs` (the CPU particle emitter of model effects: spawning and moving their particles, their variations and baked life curves) and `scene/particle_pass.rs` + `particle.wgsl` (draws them after the scene: camera-facing, flat or upright quads, texture sheets, the four blend modes, soft particles), `outline.rs` (which unit's models are outlined, and the colour `Selection.m3` gives by disposition; `spec/rules/unit-highlight.md`) and `scene/outline.rs` + `outline.wgsl` (draws that: the marked models into a mask, then the mask's edge over the scene), `preview.rs` (the models the UI's costume windows show, assembled on a worker thread) and `scene/preview.rs` (renders each into a texture through the model's own camera, for the UI to draw; `spec/rules/costume-window.md`), `entities.rs` (the other units the server registers, the creature models they are drawn with and the humanoids' appearances, assembled on a worker thread), `collision.rs` (terrain and prop collision triangles, the swept-ellipsoid mover), `scene/world_view.rs` (draws the streamed world), `config.rs`, `units.rs` (the unit store from `GameFormula.tbl` / `UnitProperty2.tbl`), `user_data.rs` (the user folder: user addons, `Addons.xml`, the addons' saved data and the console variables' settings files), `options_ui.rs` (the Options screen's environment, built once per run, opened by `InvokeOptionsScreen` and drawn over the game), `store_ui.rs` (the in-game store's environment, built with the in-game UI and drawn over the game while it is open), `video.rs` (the Video page's settings applied: window mode, windowed size and position, vertical sync, frame cap and the display-mode list), `graphics.rs` (its graphics quality settings: view distance, gamma, texture filter and render scale), `lua_host.rs` (runs the PreGame addons per screen and the in-game addons once in the world, routes input), `world_input.rs` + `scancode.rs` (the window's keys and buttons as the input manager's scan codes, through the bindings to the input actions the world and the addons get), `ingame_ui.rs` (the in-game addon folders and libraries, shared with headless, and the window client's game state: units, `GameInfo`, the zone under the player), `charscreen.rs` (stand-in `CharacterScreenLib` etc.), `ui_render.rs` + `ui.wgsl` (draws the UI draw list; textures decode on a background thread), `ui_zone_map.rs` + `ui_zone_map.wgsl` (the zone map's picture in it: the client's `ZoneMapPS`, the art under the hexes). egui is only used for the F8 log and F9 profiler overlays, and for a temporary server panel on the login screen (`server_picker.rs`: host and ports for the next login, optionally saved to `config/client.toml`).

## Generated wire messages

New message codecs belong in
`openstar-wire` (generated from `spec/protocol`), not as hand-written bodies in
`openstar-protocol`. The imported codec's generator is not in this repository;
messages specced since then (S2C ones with an in-world handler, the account, unlock and store ones the session handles in every state, C2S ones whose spec names their `0x038C` selector) are generated by `python tools/gen_wire.py`
(`generated/ext_*.rs`, and the message lists `any.rs` / `router.rs`; `--check`
verifies, `--list-skipped` names the specs whose layout it cannot express yet).
After adding or changing a spec, rerun it.
