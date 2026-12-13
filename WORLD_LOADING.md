# World loading: how the server tells the client what to load

What the client is told after `ClientCharacterSelect`, and how it turns that
into files to load. Status: **first world rendering**. `ServerChangeWorld` is
decoded (`protocol::ServerChangeWorld`), reaches the client as
`NetEvent::ChangeWorld`, and `net` acks it with `ClientEnteredWorld`. The
windowed client then loads and draws the world (below, "Windowed client in the
world"); the headless client (`openstar --headless`) enters the world and moves
the player, verified against the emulator.

## The short answer

The server sends only a **world id** and a **spawn position**
(`ServerChangeWorld`). Everything else (map folder, loading screen, tiles,
water settings, splines) the client derives from its own data, mainly
`DB\World.tbl`. The server never names a file.

## Wire: what arrives after ClientCharacterSelect

Source: bezgelor `apps/bezgelor_protocol/lib/bezgelor_protocol/map_entry.ex`
(`MapEntry.add_to_map`, which mirrors NexusForever `Player.OnAddToMap`), and
`handler/character_select_handler.ex`. All are wrapped in `ServerRealmEncrypted`
with the session key. In order:

| Packet | What it carries |
|---|---|
| `ServerChangeWorld` (0x00AD) | world id (15 bits), position x/y/z, yaw, pitch (5 × f32, continuing the bit stream) |
| `ServerCharacterFlagsUpdated` | character flags |
| `ServerEntityCreate` | the player's own entity |
| `ServerSetUnitPathType`, `ServerPlayerChanged` | path, "this unit is you" |
| `ServerTimeOfDay`, `ServerPathInitialise` | |
| housing basics | |
| `ServerInstanceSettings` | difficulty / prime level / flags. **The loading screen waits for this** (bezgelor note: the handler at `0x1403b67e0` sets `+0x6420`) |
| `ServerMovementControl` | |
| account packets, `ServerPlayerCreate` | inventory, money, xp, reputations. Fires the Lua `CharacterCreated` event (`0x1403b5f80`) |
| titles, abilities, quests, reward properties, tradeskills, residence | |

The client loads, then sends `ClientEnteredWorld` (0x00F2, empty). The server
then joins the player to the zone, sends nearby entities, and finally
`ServerPlayerEnteredWorld` (0x0061) dismisses the loading screen.

`ServerLoadingScreen` (0x083C, empty) shows the loading screen for the current
world without the ChangeWorld teardown (same-world teleports). From bezgelor's
notes on the client handler `0x14043e580`.

## Client: ServerChangeWorld handler, `FUN_1403b6de0`

Confirmed by decompiling `WildStar64.exe`. The packet struct is
`{u32 world_id, f32 x, f32 y, f32 z, …}`.

1. Tears down world-bound state: fires Lua `PendingWorldRemovalCancel`, clears
   entity lists, many subsystem resets (`FUN_1403b7f50` clears the Ability items,
   per bezgelor).
2. Logs the world id and position (`FUN_1401a3130(5, 2, …)`).
3. Sets `+0x6424 = 2` (loading state, **PROVISIONAL**).
4. **`FUN_1403e70d0(this, world_id, &pos)`** loads the world (below).
5. If the client is not already on the Game screen (`this+0x28 != 4`), it builds
   a 0x500-byte loading-screen object for the world id (`FUN_1400360f0`) and
   pushes it.
6. Fires Lua `P2PCancelTrade` and **`ChangeWorld`**.

### World load, `FUN_1403e70d0`

1. `FUN_14024acc0(world_id)` → the **World.tbl row**. It fails with
   `0x80004005` if the id is unknown.
2. `assetPath` (row +0x08, e.g. `Map\Eastern`); the map name is the part after
   the last `\` (`Eastern`).
3. `FUN_140633380` loads the world's **Spline2** rows (Spline2.tbl
   `worldId == world_id`, or any spline whose world has `type == 4`) and their
   Spline2Node points.
4. `FUN_1402d9ab0(assetPath, name)` opens the map: `FUN_1402db830` formats
   **`<assetPath>\<name>.map`** and records whether the file exists (+0x628), so
   the file is optional.
5. Unless World.tbl `flags & 1`, it also opens `<name>_Low` (the low-detail
   tiles: `<stem>_Low.<zz><xx>.area`).
6. Creates the 0x1860-byte world/terrain object (`FUN_140351a20`,
   `FUN_140353720`) and registers four callbacks on it (`FUN_14043e900`,
   `FUN_14043e960`, `FUN_1406134b0`, `FUN_14043ecb0`, **PROVISIONAL**: likely tile
   loaded/unloaded notifications).
7. Reads **GameFormula** rows 0x423 and 0x424 (built-in defaults if the rows are
   missing) into world constants at +0x7000 and +0x7020. Their meaning is unknown.
8. Stores the World.tbl row (+0x7258) and the spawn position (+0x7260). This is
   where tile streaming starts from (**PROVISIONAL**: the streaming loop is not
   traced yet).
9. `FUN_1403e5c80` loads the selection-ring models (`UI\Interface\Selection.m3`
   and three `Art\FX\UI\Selection\…` models).

### Loading screen, `FUN_1400360f0`

Uses the World.tbl row: **`screenPath`** (+0x18) is the background texture and
**`screenModelPath`** (+0x20) the 3D model. The fallbacks are
`UI\Screens\UI_CRB_WorldID51_LoadScreen.tex` and
`Art\Prop\Character_Creation\Loading\PRP_Loading_Temp_000.m3`. It also loads
`UI\Textures\UI_CRB_LoadingProgress.tex`, `UI_CRB_LoadingTipBack.tex`,
`UI\Cursors\Hourglass.tex` and Trebuchet MS 10.

## Data: World.tbl

Verified against the real `DB\World.tbl` (non-zero fields shown):

```
ID=51   assetPath=Map\Eastern     screenPath=UI\Screens\UI_CRB_WorldID51_LoadScreen.tex
        screenModelPath=Art\Prop\Character_Creation\Loading\PRP_Loading_Alizar_000.m3
        chunkBounds=986,800,1260,1236
ID=22   assetPath=Map\Western     … PRP_Loading_Olyssia_000.m3  chunkBounds=736,794,1200,1200
ID=1061 assetPath=Map\NewCentral  … PRP_Loading_Isigrol_000.m3  chunkBounds=944,700,1262,1214
ID=2988 assetPath=Map\NewCentral  type=10  chunkBounds=1120,910,1145,945
ID=261  assetPath=Map\Eastern51Plugs type=4 plugAverageHeight=8191
ID=1559 assetPath=Map\CharacterSelectionLighting chunkBounds=880,920,905,1010
```

- Several ids share one `assetPath` with different `chunkBounds` (2988 is a
  small region of NewCentral). The id selects the folder *and* a region.
- `type=4` rows are "plug" maps, pieces stamped into another world.
- **`chunkBounds` is (minX, minZ, maxX, maxZ) in 32-unit chunks** counted from
  the grid corner: chunk = `floor(coord / 32) + 1024`, so tile = chunk / 16.
  Worlds with no bounds give `0,0,2048,2048`, the whole 128 × 128-tile grid.
  Verified against the data: each world's bounds fall inside its map's tiles
  (Eastern tiles x 57–81, z 45–78 vs bounds /16 = x 61.6–78.8, z 50–77.3), and
  NewCentral rules out the swapped order (its bounds' first pair /16 is
  59–78.9, outside its z tiles 42–76). All six start spawns below also fall
  inside their world's bounds. The reading code in the client is not traced, so
  whether the max is inclusive is **PROVISIONAL**.

## Data: `<name>.map`

Only 13 maps have one (Eastern, Western, NewCentral, Arcterra, the Adventure
maps, …), about 260 bytes each. It is plain XML with ocean and shore-wave
settings:

```xml
<Map>
    <OceanWaterTypeId>1</OceanWaterTypeId>
    <ShoreWaveLayerId ID0="0" ID1="0" ID2="0" ID3="0"/>
    <ShoreAngleScale>0.49</ShoreAngleScale>
    <MaxShoreWaveDepth>2.00</MaxShoreWaveDepth>
    <OceanShoreWaveLayer>110</OceanShoreWaveLayer>
</Map>
```

## Data: terrain (`.area` `CHNK`)

Each tile is 16 × 16 cells of 32 units; a cell's heightmap is 17 × 17 vertices
2 units apart (plus a border copied from the neighbours), height
`raw / 8 − 2048`. The cell also names its four `WorldLayer.tbl` texture layers
and its `WorldSky.tbl` skies. Layout and evidence: `crates/vfs/src/area.rs`
module docs. `vfs::area::terrain_height` samples it, and every tile of Eastern,
Western, NewCentral and Arcterra (about 2 900) parses.

**Spawn check** (`openstar --dump-spawn`), the start locations from bezgelor
`bezgelor_core/zone.ex` (NexusForever `character_create`):

| Start | World | Tile | Terrain | Spawn y − terrain |
|---|---|---|---|---|
| Northern Wilds | 426 | `3548` | −660.23 | +1.60 |
| Everstar Grove | 990 | `3b3e` | −904.33 | +0.05 |
| Levian Bay | 1387 | `3438` | −980.25 | +0.03 |
| Crimson Isle | 870 | `3f2f` | −995.51 | +0.04 |
| Thayd (level 50) | 51 | `3b47` | −797.88 | +0.04 |
| Illium (level 50) | 22 | `3e39` | −887.50 | +0.04 |

The heights, the tile naming and the world coordinates line up. Northern Wilds
probably stands on a structure.

## What Openstar already has

- `backdrop.rs` resolves World.tbl `assetPath` for the PreGame world (1559) and
  `vfs::area` reads its `.area` tiles' props and terrain cells. The same path
  serves any world id (`area::load_tile`, `area::terrain_height`).
- `openstar --dump-spawn <world> <x> <y> <z>` reports a position's tile, terrain
  height and `chunkBounds`; `--dump-change-world` prints the same for the
  server's spawn.
- `protocol::ServerChangeWorld` decodes the packet (unit-tested against the
  emulator's bit layout, **not yet checked against a live capture**); `net`
  emits `NetEvent::ChangeWorld` and acks with `ClientEnteredWorld`; the client
  keeps the last one in `LoginState::world`.

## Headless client: world entry and movement, verified

`openstar --headless` (`crates/client/src/headless.rs`) logs in, selects a
character, enters the world, loads the in-game addons into a Lua state (no
window) and takes movement commands from stdin, `--cmd "a; b"` or
`--script <file>`. `help` lists them.

```sh
OPENSTAR_EMAIL=... OPENSTAR_PASSWORD=... \
  openstar --headless --host 127.0.0.1 --verify 5   # exit code 1 if a check fails
```

Verified against the emulator (bezgelor on localhost, 2026-12-13):

- `ServerChangeWorld` decodes (world 990 at the character list's position), then
  `ServerPlayerChanged` names our unit and `ServerMovementControl` gives it to us.
  The net thread acks every `ServerMovementControl` with 0x0635 + ticket, as the
  client does (bezgelor `movement_control_ack_handler.ex`, `0x14057a630`).
- `ClientEntityCommand` (0x0637: time u32, count u32, then 5-bit command ids and
  their models) with `SetPosition` and `SetRotation` moves the player: the
  emulator's `!where` chat command (a `ClientChat` line, answered by a System
  `ServerChat`) returns exactly the position we walked to, and the next login
  starts there (the position is saved).
- Facing: `yaw = atan2(-dx, -dz)` (NexusForever `Spline.GetRotation`, bezgelor
  `creature_movement.ex`), sent as `SetRotation (yaw, pitch, roll)`. Yaw 0 faces −z.
- We send at `ServerInstanceSettings.client_entity_send_update_interval` (125 ms)
  and walk at 7 m/s, under the emulator's speed check (10 m/s × 1.5).
- Not exercised live: the emulator's movement-check correction. It is in `:log`
  mode locally, so a 60 m/s walk was accepted. The client handles the
  correction (a `ServerEntityCommand` for our unit with `SetPosition` between two
  `ServerMovementControl`s), which is covered by unit tests only.

Not done: the player is a point with no physics. It keeps the height the server
gave it, with no terrain following or collision. The `time` field is ms since
world entry (**PROVISIONAL**: the real client's time base is not traced).

## Windowed client in the world

On `ChangeWorld` the windowed client (`play.rs`) reads the World.tbl row
(`world::WorldDef`), streams the map's tiles around the player on background
threads (`world::Streamer`: the `.area` file, its terrain mesh, then each new
prop model with its textures decoded), shows the world's `screenPath` picture
with a progress bar until the tiles around the spawn and their props are
uploaded and `ServerPlayerEnteredWorld` has arrived, then draws the world
(`scene/world_view.rs`) instead of the PreGame scenes, with the player's
character (the costume character select showed, from the same background
loader, `App::sync_world_character`) standing at the player's position. W/S/A/D walk relative to
the camera, a mouse drag turns it, the wheel zooms; position and facing go to
the server as the headless client sends them.

```sh
# No server: enter a world at a position (Everstar Grove start) and capture it.
OPENSTAR_WORLD="990 -771.823 -904.2852 -2269.56 2.0" OPENSTAR_WORLD_CAMERA="40 0.5" \
OPENSTAR_CAPTURE=world.ppm openstar
```

Checked offline on world 990 (2026-12-13): 11 tiles, 4 230 props, 355 models;
the props stand on the terrain. Not yet run against the live server.

What is ours, not the client's (**PROVISIONAL**):

- Whole tiles are loaded by the client's default view distance (640, see
  "Tile streaming"), not cell by cell; the far plane is the same distance, and
  no `_Low` terrain is drawn past it. The 60° FOV, the orbit camera and the
  controls are ours.
- The sky: the cell's `WorldSky` id with the largest weight, at 06:00 (the
  server's `ServerTimeOfDay` is not read).
- Terrain shading: the four layer colour maps blended and tinted as below
  ("Ground textures"), lit by the sky's SH and sun only (no normal maps,
  parallax or the client's land shader, which is stripped).
- The player's figure turns by yaw + π (the model faces +z; checked on
  screen) and follows the terrain with no collision, so on a structure it
  walks on the ground below it. Other players and creatures
  (`ServerEntityCreate`) are not drawn.
- Movement sequences (below) crossfade over 200 ms with no start/stop
  sequences, play at their authored speed whatever the walking speed, and the
  controls that pick them are ours.
- `chunkBounds` are logged, not applied: every tile in range is loaded.
- Only `.m3` props are drawn (`.i3` and `.dgn`, under 1 %, are not read).
- No in-game UI in the window (the headless client runs the addons).
- Prop models stay uploaded for the world's life (tiles and placements are
  freed as they go out of range). Loading is slow (about a minute on a slow
  laptop), mostly texture decoding, repeated for textures several models share.

### Player animation

M3 `sequence_id` is the `ModelSequence.tbl` ID: every playable body (all
races, both sexes; `costume::tests::body_sequences`, ignored, needs game data)
carries 150 `Default_Stand`, 152 `Default_Run`, 153 `Default_Walk` and 154
`Default_WalkBackwards` as loops, 0.67–1.27 s long. `play.rs` plays 150
standing, 152 moving forward, 154 moving backward (facing away from the
camera) and 7544/7545 `Default_StrafeLeft`/`Right` moving sideways (the Aurin
female body has them; a body without them turns and runs). A model lacking a
sequence follows the row's `FallBackID` chain (153 → 152). Checked offline
with `OPENSTAR_WORLD_HOLD` and the scene's debug log (150 → 152 holding W,
150 → 154 holding S+D, 150 → 7545 holding D).

Blending (`scene.rs`, `Animator`):

- A change of sequence crossfades: the old sequence keeps playing while its
  weight falls linearly to 0 over `CROSSFADE_MS`. Bones are blended in local
  space (rotations slerped, scales and translations lerped) before the
  hierarchy is composed. A change during a fade drops the older fade.
  **PROVISIONAL**: the 200 ms length and the linear curve are not in the
  sequence tables; they are ours until the client's blend is traced.
- `ModelSequenceTransition.tbl` (25 rows: `modelSequenceIdFrom`,
  `modelSequenceIdTo`, `modelSequenceIdTransition`) names a sequence played
  once between two others, e.g. 150 → 625 via 626 and 1467 → 150 via 1468.
  When a move has a row and the model carries the transition, it plays once
  (crossfaded in), then fades into the target. A from of 0 (row 24, any →
  1213 via 165) is read as "from any sequence" (**PROVISIONAL**). No row
  covers the movement sequences, so walking only ever crossfades.

## Tile streaming (traced)

From `WildStar64.exe` (Ghidra):

- Each frame `FUN_1403e85d0` hands the land renderer (`world+0x7248`, ctor
  `FUN_140351a20`) its settings (slot 0x50) and a focus point `world+0x7260`
  (slot 0x38, `FUN_140367c70`). `FUN_140641520` overwrites that point with
  the camera object's `+0x40` each frame, so the spawn is only the first
  focus (**PROVISIONAL** that `+0x40` is the eye).
- Detail cells (`FUN_140354f90` → `FUN_140355440`): focus cell
  `p/32 + 1024`, radius `r = ceil(viewDistance / 32)`, window `c−r−1..c+r+1`
  plus one cell of hysteresis toward the motion. A cell counts as loaded when
  the XZ distance from the focus to its bounds is ≤ viewDistance
  (`FUN_140368740`).
- Low cells (`FUN_140355150` → `FUN_140355800`): 256-unit cells from the
  `_Low` map, radius `ceil(farFogDistance / 256)`. A `_Low` tile covers
  8 × 8 normal tiles and is named by tile / 8, z first (`Eastern_Low.0607`).
  How the two layers meet is not traced.
- Settings (renderer `+0x80`, filled by `FUN_14043ddb0`, defaults at
  `0x140c42a08`): `lod.viewDistance` 640 (at least 256; lowered when virtual
  memory runs low), `lod.farFogDistance` 1536, `lod.landLod` 1, clutter
  distance 64, shadow map 2048. The lod values come per quality level.
- `FUN_1403e8000` decides the load is done (renderer slots 0x98, 0xa0, and a
  raycast for the spawn's height, slot 0x1a8).

## Terrain cell fields (traced)

`FUN_1402e4ec0` parses a cell from a 56-byte-per-bit table at
`DAT_140c4134c`; the land renderer uploads fields as textures with
`FUN_140350a20` (format 0xd DXT1, 0xe DXT5). Sizes and the ones used:

| Bit | Size | Layout | Use |
|---|---|---|---|
| 9 | 2178 | 33 × 33 u16 | `_Low` heightmap, 8-unit spacing, same encoding as bit 0 |
| 10 | 4 | 2 u16 | `_Low`: min and max raw height |
| 13 | 4624 | DXT5 68 × 68 (65 used) | colour map, slot 5: RGB tint, ~0x80 neutral |
| 16 | 4096 | 64 × 64 u8 | zone bounds (slot 10 with flag 0x8000) |
| 17 | 2312 | DXT1 68 × 68 | blend map of layers 0–3, slot 3 (`FUN_14037eab0`) |
| 18 | 2312 | DXT1 68 × 68 | slot 4, near-constant grey; meaning unknown |
| 19, 20, 31 | 2312 | DXT1 | the water layers' maps (slots 3, 4, 7) |
| 22 | 16 | 4 u32 | `WorldWaterLayer` ids |
| 26 | 21316 | 69 × 69 × 4 | slot 9 when flags2 & 1 |
| 28 | 16 | 4 u32 | zone ids |

Other sizes, bits 8–31: 4225, 2178, 4, 578, 1, 4624, 2312, 8450, 4096, 2312
(×5), 1, 16, 16900, 8, 8450, 21316, 4096, 16, 8450, 8450, 2312.
WorldLayer rows give `colorMapPath` (+0x28) and `normalMapPath` (+0x30);
how `metersPerTextureTile` reaches the shader is not traced.

## Ground textures

How the client's ground is drawn (`world.rs`, `scene/world_view.rs`,
`scene.wgsl` terrain path):

- Each cell's four `WorldLayer` ids (bit 1) name colour maps, tiled every
  `MetersPerTextureTile` units of world X/Z (**PROVISIONAL**: tiling by world
  position, not traced).
- The blend map (bit 17) and colour map (bit 13) are 68 × 68 with 65 texels
  used, one every half unit: vertex `v` of the cell sits on texel `4·v`. Rows
  run along Z, columns along X. **Verified** on Eastern (`cell_map_seams`,
  an ignored test needing game data): neighbouring cells' shared edge texels
  of the colour map match exactly as stored (mean mismatch 0.00, 57–86
  transposed).
- **Blend: R, G, B weigh layers 0, 1, 2 and layer 3 takes 1 − R − G − B.**
  Verified by the per-layer weight agreeing across cell edges whatever order
  the neighbours list their layers in (`blend_channel_mapping`): mean
  mismatch 0.0007–0.0017 on three Eastern tiles, against 0.08–0.54 for
  "layer 0 takes the rest" and 0.14–0.75 for ARGB.
- The colour map tints the blend by 2 × RGB, 0x80 neutral
  (**PROVISIONAL**; its alpha is unused).
- Layer colour maps get a CPU box-filtered mip chain (the `.tex` mips are not
  read).

## Next steps

1. Confirm the decode on the live server: the logged world id should be a
   World.tbl row and the position should match the character list's.
   `--dump-change-world` now also prints the terrain under the spawn, which
   should be within a unit or two of its y.
2. Trace tile streaming: who reads +0x7260 (the spawn position) and which tiles
   it requests around it (the 0x1860 world object, `FUN_140353720`, and the four
   callbacks). That gives the load radius and the `_Low` tile switch.
3. The loading screen's 3D model (`screenModelPath`) and the client's progress
   and tip textures.
4. Terrain detail: the layers' normal maps (and `HeightScale`/`Parallax*`),
   bit 18's map, the water layers (bits 19, 20, 22, 31) and the `_Low` tiles
   past the view distance.
5. Draw the other entities the server creates; blend between the player's
   sequences (`ModelSequenceTransition.tbl`) and trace the client's movement
   controls and speeds.
