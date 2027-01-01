# World loading: how the server tells the client what to load

What the client is told after 0x07DD CharacterSelect, how it turns that into
files to load, and what Openstar makes of them: terrain, props, buildings,
the other units, the player's animation and collision.

The messages have the spec's names here, as in the code.

## The short answer

The server sends only a **world id** and a **spawn position**
(0x00AD WorldEntryPrepare). Everything else (map folder, loading screen, tiles,
water settings, splines) the client derives from its own data, mainly
`DB\World.tbl`. The server never names a file.

## Wire: what arrives after 0x07DD CharacterSelect

[`spec/protocol/_WORLD-ENTRY.md`](../spec/protocol/_WORLD-ENTRY.md) has the
client's load state machine (`FUN_1403e8000`) and is the authority on the order; this is a summary.
All are wrapped in 0x03DC with the session cipher. What the client needs, in order:

| Packet | What it carries |
|---|---|
| [0x00AD WorldEntryPrepare](../spec/protocol/0x00AD-WorldEntryPrepare.md) | world id (15 bits), position x/y/z and two more f32s, which neither handler reads and Openstar takes for yaw and pitch (**PROVISIONAL**) |
| [0x0262 RegisterWorldUnit](../spec/protocol/0x0262-RegisterWorldUnit.md) | the player's own unit |
| [0x019B AssignLocalPlayer](../spec/protocol/0x019B-AssignLocalPlayer.md) | "this unit is you" |
| [0x025E CharacterInitialize](../spec/protocol/0x025E-CharacterInitialize.md) | inventory, money, xp, reputations; first entry only. Fires the Lua `CharacterCreated` event (`0x1403b5f80`) |
| [0x00F1 WorldSettings](../spec/protocol/0x00F1-WorldSettings.md) | difficulty / prime level / flags / movement send interval. **The loading screen waits for this**: its handler `FUN_1403b67e0` sets world+0x6420 |
| [0x0636 SetControlledUnit](../spec/protocol/0x0636-SetControlledUnit.md) | movement control |

Other messages a server sends around these (character flags, time of day,
path, housing, titles, abilities, quests, reward properties, tradeskills,
residence) are not among the load flags the client waits on.

The client loads, then sends 0x00F2 WorldLoaded with the zone the player is in. The server
then joins the player to the zone, sends nearby entities, and finally
0x0061 WorldEntered dismisses the loading screen.

[0x083C WorldSessionResetTrigger](../spec/protocol/0x083C-WorldSessionResetTrigger.md) (empty) shows the loading
screen for the current world without the teardown of 0x00AD (same-world teleports): handler `FUN_14043e580`.
**PROVISIONAL**: the same-world-teleport use is not confirmed.

In Openstar the generated codec decodes 0x00AD, `net` turns it into `protocol::ChangeWorld` and
`NetEvent::ChangeWorld`, and answers with 0x00F2 at once (`ARCHITECTURE.md`, "Protocol and login").

## Client: the 0x00AD handler, `FUN_1403b6de0`

From `WildStar64.exe`; [`0x00AD`](../spec/protocol/0x00AD-WorldEntryPrepare.md) has what it clears in full. The packet
struct is `{u32 world_id, f32 x, f32 y, f32 z, …}`.

1. Tears down world-bound state: fires Lua `PendingWorldRemovalCancel`, clears
   entity lists, many subsystem resets.
2. Logs the world id and position (`FUN_1401a3130(5, 2, …)`).
3. Sets `+0x6424 = 2`, the world's difficulty as none.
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
   `FUN_140353720`) and registers four callbacks on it: `FUN_14043e900` (a prop is bound to the unit that stands for it,
   `spec/rules/doors-and-barriers.md`), `FUN_14043e960` (a prop with an `ActivePropId` streams in,
   `spec/rules/phasing.md`), `FUN_1406134b0` and `FUN_14043ecb0` (**PROVISIONAL**: likely of the same kind).
7. Reads **GameFormula** rows 0x423 and 0x424 (1059 and 1060; built-in defaults if the rows are
   missing) into the world at +0x6ff0 and +0x7010: the boxes the player's mover is fitted in, on foot and on a
   hoverboard, and on any other vehicle (`spec/rules/vehicles.md` §2.6).
8. Stores the World.tbl row (+0x7258) and the spawn position (+0x7260), the first point tiles are streamed around
   ("Tile streaming" below).
9. `FUN_1403e5c80` loads the selection-ring models (`UI\Interface\Selection.m3`
   and three `Art\FX\UI\Selection\…` models).

### Loading screen, `FUN_1400360f0`

Uses the World.tbl row: **`screenPath`** (+0x18) is the background texture and
**`screenModelPath`** (+0x20) the 3D model. The fallbacks are
`UI\Screens\UI_CRB_WorldID51_LoadScreen.tex` and
`Art\Prop\Character_Creation\Loading\PRP_Loading_Temp_000.m3`. It also loads
`UI\Textures\UI_CRB_LoadingProgress.tex`, `UI_CRB_LoadingTipBack.tex`,
`UI\Cursors\Hourglass.tex` and Trebuchet MS 10.

Openstar shows the `screenPath` picture with a progress bar of its own; the 3D model and the client's progress and tip
textures are not drawn (`WorldSession::loading_draw_list`).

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
  whether the max is inclusive is **PROVISIONAL**. Openstar logs the bounds and loads every tile in range.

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

`area::SeaSettings` reads the sea's (`spec/rules/water.md` §1.1).

## Data: terrain (`.area` `CHNK`)

Each tile is 16 × 16 cells of 32 units; a cell's heightmap is 17 × 17 vertices
2 units apart (plus a border copied from the neighbours), height
`raw / 8 − 2048`. The cell also names its four `WorldLayer.tbl` texture layers
and its `WorldSky.tbl` skies. Layout and evidence: `crates/vfs/src/area.rs`
module docs. `vfs::area::terrain_height` samples it, and every tile of Eastern,
Western, NewCentral and Arcterra (about 2 900) parses.

**Spawn check** (`openstar --dump-spawn`), at the start locations the test
server gives new characters (**PROVISIONAL**: not yet matched to a client
table):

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

## Data: curtains (`.area` `CURT`)

A tile may also hold curtains: lines of points in world space along cliff tops, ridges and town walls, each stretch
of which the client takes for a wall from the line down when it works out what the land hides. `vfs::area` reads
them into `Area::curtains`; the layout is in its module docs, and what they are for in
`spec/rules/horizon-occlusion.md`. All 1 606 of Eastern, Western and NewCentral read as that layout says.

## Headless client: world entry and movement, verified

`openstar --headless` (`crates/client/src/headless.rs`) logs in, selects a
character, enters the world, loads the in-game addons into a Lua state (no
window) and takes movement commands from stdin, `--cmd "a; b"` or
`--script <file>`. `help` lists them; `docs/agents/debugging.md` has the options.

```sh
OPENSTAR_EMAIL=... OPENSTAR_PASSWORD=... \
  openstar --headless --host 127.0.0.1 --verify 5   # exit code 1 if a check fails
```

Verified against the test server (on localhost, 2026-12-13 and 2026-12-14):

- 0x00AD decodes (world 990 at the character list's position), then
  0x019B names our unit and 0x0636 gives it to us.
  The net thread acks every 0x0636 with 0x0635 and its token, as the
  client does (`0x14057a630`; `_WORLD-ENTRY.md` steps 8-9).
- 0x0637 ClientUnitCommands (time u32, count u32, then 5-bit command ids and
  their models) with `SetPosition` and `SetRotation` moves the player: the
  server's `!where` chat command, answered on the System channel,
  returns exactly the position we walked to, and the next login
  starts there (the position is saved).
- Facing: `yaw = atan2(-dx, -dz)` (`FUN_1401b3170`,
  [`0x00DE-Dash.md`](../spec/protocol/0x00DE-Dash.md)), sent as
  `SetRotation (yaw, pitch, roll)`. Yaw 0 faces −z.
- We send at 0x00F1's `movement_send_interval_ms` (125 ms; the client clamps it to 25..1000 ms,
  [`0x0070`](../spec/protocol/0x0070-MovementSendIntervalUpdate.md)) and walk at
  7 m/s, which the test server accepts.
- Casting: `cast <index>` sends 0x009A CastAbilitySlot, `press <index>` 0x04DB AbilityButton down and up, and the server
  answers both with 0x07FD / 0x07FF. The abilities are the location-4 records of 0x025E with the tiers of 0x01A0, and the
  `Spell4` id a cast binds to is the one `Spell4.tbl` gives (`spell4BaseIdBaseSpell` + `tierIndex`). Damage (0x0937), a
  refusal (0x07FC reason 158), a stopped cast (reason 257), a stun that interrupts the target's cast (0x087F state 0,
  reason 34), Vulnerability with its timer (state 9), a cooldown (0x0804) and the target tagged by us (0x093E) came
  through as `CombatEvent`s. Faction-219 creatures took no damage and a faction-218 one (Creature2 52367) did, as
  `Faction2Relationship.tbl` has it (`spec/rules/creature-presentation.md` §3.4).

Covered by unit tests only: a server's movement correction (an 0x0638 for our unit with `SetPosition` between two
0x0636s; the test server accepts even a 60 m/s walk), and targets and the threat list (it sent no 0x0908 / 0x0909 for
the creature).

The headless player is a point: it does not collide or fall. `goto`, `approach` and the walk to a unit follow a way over a
walkable grid baked of what the window client collides with (`nav_worker.rs`), at the height of its floors, and go
straight when there is none; `move` and `forward` are always straight. The `time` field is ms since
world entry (**PROVISIONAL**: the real client's time base is not traced).

## Windowed client in the world

On 0x00AD the windowed client (`play.rs`) reads the World.tbl row (`world::WorldDef`) and streams the map's tiles
around the player on background threads (`world::Streamer`: the `.area` file, its terrain mesh, then each new prop model
with its textures decoded). The loading screen stays until the tiles around the spawn, their props and clutter and the
first sky are up and 0x0061 has arrived (it gives up on the props after 90 s). Then the world is drawn
(`scene/world_view.rs`) with the player's character in it. Input goes to the in-game UI first and the world gets what no
window took, as the game's input actions (`spec/rules/key-bindings.md`), with the client's camera
(`spec/rules/camera.md`); position and facing go to the server as the headless client sends them.

```sh
# No server: enter a world at a position (Everstar Grove start) and capture it.
OPENSTAR_WORLD="990 -771.823 -904.2852 -2269.56 2.0" OPENSTAR_WORLD_CAMERA="30 0.5" \
OPENSTAR_CAPTURE=world.ppm openstar
```

`openstar --dump-spawn <world> <x> <y> <z>` reports a position's tile, terrain height and `chunkBounds`;
`--dump-change-world` prints the same for the server's spawn.

- **Tiles.** Whole tiles are loaded by `lod.viewDistance` (640 by default, see "Tile streaming"), where the client goes by
  cells, and of the props and buildings they place those that a cell within that distance names (`near.rs`;
  `spec/rules/textures.md` §7). Past it the `_Low` tiles give the shape of the land (`spec/rules/fog.md` §5).
- **Skies.** Those at the player's position, by their weights in the cell (`world_sky.rs`, `spec/rules/weather.md` §4 and
  §6), at the time of 0x0845, or 06:00 before it is known.
- **The in-game addons** start once 0x0061 has come
  (offline: with the world) and draw over the world once the loading screen
  goes (`lua_host.rs`, `ingame_ui.rs`). **PROVISIONAL**: one `DefaultStratum`
  stratum, and the UI stays loaded across world changes.

### Buildings

The `.i3` and `.dgn` placements are the buildings, few among the records but the largest things in a town
(`Art\Structure\...`, e.g. Illium's Protostar Housing Extravaganza and its Government building). `structure.rs` reads one
on the loading threads as the models it is made of: each sector of the structure in the look the record names, the
structure's own props, and those of the one dressing shown (`spec/rules/structure-i3.md`, `structure-dgn.md`). A sector
becomes a model, its ranges the submeshes, and goes through the props' path (`LayeredMaterials::Structure`); it is culled
by its bounds, back faces too. A building is read once for all placements that show the same, a sector once for each look.

- Checked offline (2026-12-24): the Housing Extravaganza (world 22) and
  `STR_Building_SanctuaryCommonB_Construction_000.i3` (world 51, 4084.6, -1056.3, -4025.6) stand on the shadows the map
  has baked for them, and a walk into the Housing Extravaganza's wall stops at it.
- The player collides with a structure's triangles that have bit `0x02` (`spec/rules/structure-i3.md` §3.2), the
  walls that are never drawn among them, and with a building's props as with a map's; a prop or building whose
  placement has flag `0x40` is passed through (`FUN_140379200`).
- The camera is kept out of other triangles than a mover (`spec/rules/camera.md` §7): the drawn ones of the props'
  submeshes marked for it and a structure's with bit `0x04` (`collision::ViewTriangles`), of props without flag
  `0x20`. **PROVISIONAL**: a model's are skinned as its sequence starts, not as it plays, and units are not taken.
- The rooms are lit by their own skies and lights (`spec/rules/structure-i3.md` §4 and §6).
- Not done: portals (every sector and prop in view is drawn), the details that colour a structure's
  materials (kinds 3 and 4), and material flag 0x1. **PROVISIONAL**: blend 7 is drawn as blend 2, and the depth bias
  of -8 on what lies on another surface is in our depth format's units.

### Props

- A prop record's `+0x04` names the group it belongs to, a record of type 4 with no model, and such a member's
  scale, rotation and position are in the group's frame (about a tenth of `Map\Western`'s props). `openstar-vfs`
  puts them into the world's as it reads a tile (`area::place_members`), up the whole chain where a group is in a
  group, as the client walks it (`FUN_1402e3710`). **PROVISIONAL**: the order of scale and rotation, as every group
  seen has scale 1.
- A prop's own colour (`+0x50` of a map's record) is drawn, with its groups' or its building's, and its model with its
  render states, at the time of the sequence it plays: the tutorial's force field
  (`PRP_Door_Generic_Forcefield_000.m3`) hides most of itself by them and is a solid white wall without.
- The records of `.m3` props have details as well, which are not read: in the tutorial's map
  1,201 colour a material (kind 3, plants for the most part), 1 adds a colour (4) and 31 name a sequence (5). Nor is the
  opacity of a prop's record taken for its model, only for its lights.

### Memory

- Tiles and placements are freed as they go out of range. What they and the units
  show (models with the textures they share, humanoids' figures, held items, spell
  effect models, ground layers, the textures of water, clutter and particles, cloud
  models) stays for a while after the last use, 60 s down to
  none by how full the device is, and is read again when it is next wanted
  (`scene/evict.rs`, `gpu_memory.rs`). The client takes nine tenths of
  the budget the OS gives it (`VK_EXT_memory_budget`), which other programs lower.
  When an allocation fails or is past that, all that is not
  in use goes and what failed is made once more; the log says so once a kind and
  minute, and neither the world nor the UI ends for it.
- A streamed model, a tile's terrain with the ground layers it is drawn with, a figure and a creature's held items
  are made into meshes on a thread of their own (`scene/builder.rs`): the buffers and images are created and filled there, into a batch of uploads of its own,
  and the main thread takes the mesh with that batch, submits it before the next frame and draws from then on.
  **PROVISIONAL**: ours; how the client spreads this over threads is not read.
- The models' textures are uploaded once each and shared (`TextureCache` in
  `scene.rs`), with their stored mips and in DXT blocks as the client has them
  (`spec/rules/textures.md`). A copy per model does not fit a 12 GiB card: in world 22 at (−3189, −913, −704) that is
  4741 uploads for 1532 textures, 11.1 GiB against 4.2 as RGBA8 with one level. By the files' sizes
  (`openstar --texture-memory`) the textures of all models the tiles place in world 51 come to
  5,198 MiB as RGBA8 at the lake (4160, -640) and 1,730 in blocks with their mips, and
  to 6,486 and 2,193 in Thayd (3984, -2300); those of the props that are near, which alone are read, to 1,325 and 1,885.
- A texture of 1 MiB and more has an allocation of its own, given back with it, and
  the rest shares blocks of 64 MiB (`gpu_memory.rs`).

### Other units

`entities.rs` keeps the units the server registers (0x0262 RegisterWorldUnit,
moved and turned by 0x0638 UnitCommands, redisplayed by 0x0905
UnitModelUpdate, removed by 0x0355 UnitDestroy) and the world view draws each
with its creature model (`spec/rules/creature-presentation.md` §2): the
`Creature2DisplayInfo` row the server sent (`display_info_id`, packet
`+0x118`), its `assetPath` with the submeshes its `modelMeshId00..15` switch
on (the costume's geoset gating), at `Creature2.modelScale *
on (the costume's geoset gating), at `Creature2.modelScale *
Creature2DisplayInfo.scale`, facing `SetRotation`'s yaw. Each display's model
streams in once, on the world's loader threads, under the key
`display:<id>`. `HiddenSpell`, `Trigger` and `Camera` units are not drawn. Checked live on world 990 (2026-12-16): the
birds, the small critters and the Thrasher Ferns of the Scientist mission stand where the server puts them.

Humanoid units are drawn as costumed figures:

- **Which units.** A unit is humanoid when its display row has no `assetPath`
  (dressed NPCs: the row's `raceId` and `sex` pick the `Race.tbl` rig), or when
  it has no display and a race of its own (players: race and sex from 0x0262's
  player body, or from 0x0905).
- **Dressing.** The unit is dressed in `FUN_1404674c0`'s order, each step
  overriding the same item slot:
  1. the display row's `itemDisplayId00..19`;
  2. the `Creature2OutfitInfo` row (packet `+0x11c`) with its colour sets;
  3. the wire visuals: 0x0262 `entries_b8`, 0x0905 `visuals`, and 0x0933
     slot by slot, where display 0 empties the slot.

  A display's slot is its `ItemDisplay.item2TypeId`'s `Item2Type.itemSlotId`.
- **Assembly.** `costume::assemble_appearance` builds the figure on a worker
  thread, once per distinct appearance, under the key `costume:<hash>`. Every unit with that appearance is drawn with
  it, in a pose of its own.
- **Gear.** Armour pieces are the displays' `skinnedModel`, named per wearer
  (`AMR_X_Chest.M3` → `AMR_X_Chest_Mordesh_M.m3`). They are textured from an
  armour atlas composited like the skin one, from the `armorColorMap` region
  crops (`Armor_*` regions, component map 1) with the three-channel armour
  dyes (see CHARACTERS.md). **PROVISIONAL**: the component layout, the only one that holds those regions (10).
- **Creature models** hold their items' object models, the outfits' weapons
  (`spec/rules/creature-presentation.md` §2.2).

**PROVISIONAL**, not done:

- **Displays.** Skin FX, and the skin and skinned items of a creature display that names a race.
- **Items.** `Creature2.itemIdDisplayItemRight` and the items' attached models (`attachedModel`).
- **Movement.** Units move between commands, along `SetPositionPath` paths and along the
  `Spline2` paths of `SetPositionSpline` (`unit_track.rs`, `spec/rules/locomotion.md` §1.1); curved and looping
  `SetPositionPath`s are walked as straight one-shot ones, and velocities are not played.
- **Hovering and flying.** Their ground offsets and sequences.
- **Culling and fade.** Back faces of creature models are drawn, a figure's culling
  sphere is a fixed one, and the AOI fade is missing.

### Player animation

M3 `sequence_id` is the `ModelSequence.tbl` ID: every playable body (all
races, both sexes; `costume::tests::body_sequences`, ignored, needs game data)
carries 150 `Default_Stand`, 152 `Default_Run`, 153 `Default_Walk` and 154
`Default_WalkBackwards` as loops, 0.67–1.27 s long. Which one the legs play, standing, moving, in combat and in stealth,
is in `spec/rules/locomotion.md` §5 and `spec/rules/spell-animation.md` §4.1 (`play.rs`, `openstar_rules::locomotion`). A
model lacking a sequence follows the row's `FallBackID` chain (153 → 152).

Standing, the body stays where it was while the facing turns, the chest following by the poses 2 and 3
(`scene/poses.rs`), until `Default_ShuffleLeft` / `Right` steps it round (`spec/rules/locomotion.md` §5.2).
`OPENSTAR_WORLD_HOLD` and `OPENSTAR_WORLD_TURN` show both offline.

Blending (`scene.rs`, `Animator`):

- Each change of sequence starts a new layer that fades in over the ones
  before it. Its weight rises linearly from 0 to 1 over its blend time
  (`FUN_1402f1780`). Layers stack newest over oldest (`FUN_1402f1f50`), so
  a layer's share is its weight times what the newer layers leave. The
  layers under one that is fully in are dropped. Past four layers, the one
  with the least share goes (`FUN_1402f80c0`). Bones are blended in local
  space before the hierarchy (rotations slerped, `FUN_140307280` /
  `FUN_1401b1ee0`; scales and translations lerped, **PROVISIONAL**).
- The blend time is the sequence's own: the `u16` at offset 0x0A of its
  112-byte M3 animation record (`Animation::blend_ms`), unless the caller
  gives one. Every playable race's 150, 152, 154 and 7544 carry 150 ms. Back
  to 150 `Default_Stand` the client passes `GameFormula.tbl` row 270
  `dataint0` (250 ms) when the figure comes to a stop, and so do we. The client also shortens a blend by
  playback speed (× min(1, 1/|speed|)), and plays a moving loop at the unit's speed over the sequence's own
  (`spec/rules/locomotion.md` §5.3). Neither is done: the legs' sequences play at speed 1 here.
- Starting to run from standing plays 1589 `Default_Run_Start` once
  (movement state 0x25, `FUN_14046cdc0` / `FUN_14046ecc0`); walk and
  sprint have 7851 / 5614. No playable race's body carries any of them, or
  556 `Default_Stand_Stop` (checked on Aurin_F, Chua_M, Draken_F, Granok_M,
  Human_F/M, Mechari_M, Mordesh_M). The player therefore goes straight into
  the run, as the client's fallback does. The run start is wired in for
  models that have it. The stop is not, because its condition (+0x1300) is
  not traced.
- `ModelSequenceTransition.tbl` (25 rows: `modelSequenceIdFrom`,
  `modelSequenceIdTo`, `modelSequenceIdTransition`) names a sequence played
  once between two others, e.g. 150 → 625 via 626 and 1467 → 150 via 1468.
  When a move has a row and the model carries the transition, it plays once
  (blended in with its own time), then fades into the target. A from of 0
  (row 24, any → 1213 via 165) is read as "from any sequence"
  (**PROVISIONAL**). The client looks the table up only for stand states
  (`FUN_14046e720`), and no row covers the movement sequences.

### Spell animations

A spell plays its sequences on its caster and targets (`spec/rules/spell-animation.md`):
`cast_anim.rs` turns the spell messages into plays, fitted to each unit's weapon,
and `scene/actions.rs` plays them over the legs' sequences, bone by bone. Every
unit, creature or humanoid, has its own pose. The spell's effect models and their
particles (`spell_fx.rs`, `particles.rs`), its missiles, beams and revolvers (`spell_missile.rs`,
`spec/rules/spell-visuals-and-beams.md` §6) and its sounds (`unit_sound.rs`) play too.

`OPENSTAR_WORLD_CAST=<Spell4 id>` casts a spell on the player over and over in an
offline world (39116, Healing Torrent, has a cast loop and a release), and the log
targets `openstar::cast_anim` and `openstar::scene::actions` at `debug` show each
cast and what it plays. `cargo run -p openstar-vfs --example m3_anim -- <Patch dir>
<model> [<sequence id>...]` lists a model's sequences with their regions and events.

### Telegraphs

A spell's telegraphs are drawn on the terrain and props, under the units
(`spec/rules/telegraphs.md` §6): `telegraph.rs` follows the casts and says which telegraphs
there are this frame, and `scene/telegraphs.rs` draws them in two GPU passes, a mask rebuilt
from the ground's depth and its colours. With any to draw, the scene is drawn in two parts,
the ground before them and the rest after. The Options screen's telegraph settings apply at
once.

`OPENSTAR_WORLD_CAST` shows a spell's telegraphs offline, as the player's own: 38455 (circle),
49813 (ring), 60893 (box), 57585 (cross), 46344 (cone), 51325 (inverse cone), 47284 (forward
rectangle). The log target `openstar::telegraph` at `debug` shows each one that appears.

### Deaths

A unit the server marks dead (0x0937 with `dead_at_zero`, 0x088C) plays its death and
lies in the last frame until it is revived or removed; one registered with no health, or
with `Creature2.uiFlags` 0x100, lies there from the start
(`spec/rules/creature-presentation.md` §5.1). `Units::death_pose` picks the sequence,
`entities.rs` keeps it per unit and `Animator::die` plays it over everything else. Its
casts end. The player's figure does the same, and does not move while dead
(**PROVISIONAL**: the client gives control to a ghost). Not done: the gibs of a critical
kill, and the death's skin effects and speech bubble. What the unit drops leaves it at its death's
event 0x5b (`loot.rs`; `spec/rules/creature-presentation.md` §5.3).

## Tile streaming (traced)

From `WildStar64.exe` (Ghidra):

- Each frame `FUN_1403e85d0` hands the land renderer (`world+0x7248`, ctor
  `FUN_140351a20`) its settings (slot 0x50) and a focus point `world+0x7260`
  (slot 0x38, `FUN_140367c70`). `FUN_140641520` overwrites that point with
  the camera's `+0x40` each frame, the point it looks at
  (`spec/rules/camera.md`), so the spawn is only the first focus.
- Detail cells (`FUN_140354f90` → `FUN_140355440`): focus cell
  `p/32 + 1024`, radius `r = ceil(viewDistance / 32)`, window `c−r−1..c+r+1`
  plus one cell of hysteresis toward the motion. A cell counts as loaded when
  the XZ distance from the focus to its bounds is ≤ viewDistance
  (`FUN_140368740`).
- Low cells (`FUN_140355150` → `FUN_140355800`): 256-unit cells from the
  `_Low` map, radius `ceil(farFogDistance / 256)`. A `_Low` tile covers
  8 × 8 normal tiles and is named by tile / 8, z first (`Eastern_Low.0607`).
  They are drawn past `lod.viewDistance` only, in the fog's colour (`spec/rules/fog.md` §5).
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
| 13 | 4624 | DXT5 68 × 68 (65 used) | colour map, slot 5: RGB tint, ~0x80 neutral; alpha = the shadow baked into the ground |
| 16 | 4096 | 64 × 64 u8 | zone map, one byte per half unit: `(b >> 3) & 3` picks one of bit 28's ids (also slot 10 with flag 0x8000); bit 0x01 is a road, on which a player out of combat goes faster (`spec/rules/key-bindings.md` §6.7), 0x02 and 0x04 lighten gravity there; bit 0x20 keeps the clutter off |
| 17 | 2312 | DXT1 68 × 68 | blend map of layers 0–3, slot 3 (`FUN_14037eab0`) |
| 18 | 2312 | DXT1 68 × 68 | slot 4, what the blend map's compression lost: × (31/15, 63/31, 31/15) − 1 is added to it (`FUN_1402da040`, `spec/rules/clutter.md` §3, `spec/rules/terrain.md` §4) |
| 19, 20, 31 | 2312 | DXT1 | the sea's: its layers' weights, finer steps of those, its colour (`spec/rules/water.md` §1.1) |
| 21 | 1 | u8 | bit 0: the cell has sea, at height −1000. Only ever stored as 0: a cell without the field has sea, and so has one that is left out of its tile (`area::sea`) |
| 22 | 16 | 4 u32 | the sea's `WorldWaterLayer` ids |
| 26 | 21316 | 69 × 69 × 4 | slot 9 when flags2 & 1 |
| 27 | 4096 | 64 × 64 u8 | which of its four clutters each layer grows, two bits a layer (`spec/rules/clutter.md` §3) |
| 28 | 16 | 4 u32 | `WorldZone` ids; with no zone map, the first is the whole cell's |

A field that is not there has a default (`FUN_1402e5c40`), made of one element a field by the table of pointers at `0x140c38660`
(`FUN_1402db200`): 1 for field 21, sea; raw 8191 (−1024.125) for the heightmaps, which their borders hold beside a cell without
one; no layers and a see-through blend map for the land; 80, 0, 0, 0 for field 22. The table's last two numbers of an entry name the fields it is made from
in the client: 2 of 17 and 18, 3 of 13, 15 of 14, 29 of 19 and 20, 30 of 31 (38 is none).

After the fields come tagged chunks (`[tag u32][size u32][data]`): `PROP` (the ids of the placements that stand in the
cell), `curD`, `wbsP` and `WAtG`, the lakes, rivers and falls over the cell, as triangle meshes with their own layers
(`FUN_1402e5720`, `area::water`; layout in `spec/rules/water.md` §1). `vfs_ls <Patch> water:Map/Eastern` lists a map's, and `sea:Map/Eastern` its sea by tile.

Other sizes, bits 8–31: 4225, 2178, 4, 578, 1, 4624, 2312, 8450, 4096, 2312
(×5), 1, 16, 16900, 8, 8450, 21316, 4096, 16, 8450, 8450, 2312.
WorldLayer rows give `colorMapPath` (+0x28) and `normalMapPath` (+0x30); what the shader takes from a row is in
`spec/rules/terrain.md` §2.

### The zone under the player

The client reads the player's zone from the cell under the unit
(`area::Area::zone_at`, `openstar_lua::zone`):

- The unit's terrain query (`FUN_14036d040` → `FUN_140388a30`, flag 0x2000)
  asks the tile (vtable `+0xc0`, flag 0x80) and stores the zone at unit
  `+0x17e8`. **PROVISIONAL**: that the out buffer is unit `+0x1740` is
  inferred from the offsets. The room of a building that contains the point goes before the terrain
  (`FUN_1402d1210`, `spec/rules/structure-i3.md` §4; `WorldSession::player_zone`).
- The sample is the 32-unit cell's 64 × 64 zone map at `floor(local * 2)`,
  clamped to 63, the indexing `FUN_140387910` uses for water.
- `FUN_14053a990` (world frame update) compares that zone with world
  `+0x74ec` every frame and raises `SubZoneChanged(id, name)` 500 ms after
  the name changes (at once with an empty name when the name stays the same).
  The name walks `WorldZone.parentZoneId` to the first non-empty
  `localizedTextIdName` (`FUN_14053b190`).
- Checked on the live server: the terrain zone at the spawn matched the zone
  the server reported for two characters (worlds 990 and 1387), and walking
  in headless mode raised `SubZoneChanged` for each zone crossed.

## Ground textures

How the client's ground is drawn (`world.rs`, `scene/world_view.rs`,
`scene.wgsl` `land`). What the shader does with these maps is in `spec/rules/terrain.md`:

- Each cell's four `WorldLayer` ids (bit 1) name colour and normal maps, tiled every
  `MetersPerTextureTile` units of world X/Z, or of X or Z and the height by the row's `Projection`.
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
- The colour map tints the blend by 2 × RGB, 0x80 neutral, and its alpha is the
  sunlight the baked shadows leave: `LandPS` scales the sample by cb0[4] =
  (2, 1, 0, 0) (`FUN_1403613f0`; `spec/rules/sun-shadows.md` §5).
- **The land's light.** `LandPS` writes the G-buffer, so the land is lit as a model is (`ARCHITECTURE.md`, "Deferred
  sun-and-sky light") and by the models' lights. Its two lighting ids are cb0[2].xy, the map's (`FUN_1403613f0`): those of
  `<TerrainPresetId ID0= ID1=>` in the `.map` file (`0x1402dbf30`), else 2 and 3 (`0x140af0748`). Arcterra's and the Hall
  of the Hundred's have it, 62 and 63, which we do not read. The layers' normal maps' blue mixes the two (o1.z), and
  the colour maps' alpha is the gloss, or what glows.

## Collision (traced)

From `WildStar64.exe` (Ghidra) and the shipped models.

### The data: an M3 collision mesh

Every `.m3` carries collision geometry in header slot **0x490** (`u64` count,
`i64` offset, like the other slots; `vfs::m3::CollisionMesh`). The
client's M3 loader `FUN_14030cac0` fixes it up in `FUN_14030f5b0` (0x40-byte
records) and `FUN_14030aab0` (each record's four arrays). A record:

| Offset | Array | Element |
|---|---|---|
| 0x00 | trees | 16 B: `u32` first node, `u32` first index, `u32` index count, `u16` geoset id (0xFFFF = always), `u16` the material it is of, an index into the model's: a ray that hits it reports that one's first layer's surface (`0x1402fee80`); 0–4 in the shipped models |
| 0x10 | vertices | 12 B: `f32` x, y, z in model space |
| 0x20 | indices | `u32`, three per triangle |
| 0x30 | nodes | 20 B: `f32` split, `u32` first index, `u32` index count, `u32` left, `u32` right |

Offsets are from the end of the record array (record + 0x40 × count).
Header **0x4B0 / 0x4C0** hold the collision mesh's bounds (min, max); all zero when there is no mesh.

Header slot **0x4A0** lists the sequences that have a record of their own
(`u16` id, `u16` record; `0x140300d1c`): a gate's mesh is another when it
stands open. The instance's `model + 0x138` is the one in use.

The nodes form a kd-tree per tree entry: the split axis cycles x, y, z with
depth, a node keeps the triangles that straddle its plane, a child index of 0
means none, and the left child is always the next node. The walk
(`FUN_1401d7e20`) visits the left side when the query box's min is below the
split and the right side when its max is above it; each node's triangles are
moved to world space by the instance matrix, box-tested and collected
(`FUN_1401d8af0`).

Checked on real files: the vertices span exactly the model's bounds, every
index is in range, the node ranges add up to the index count, and the
recovered axes cycle with depth. The meshes are much simpler than the
render geometry (a 15 m rock: 321 vertices, 638 triangles). Of 60 random
`Art/Prop` and `Art/Structure` models, 49 have a mesh; grass, bones and
effects have an empty record.

A tree is skipped when its geoset is hidden (`FUN_1402fd530` looks the id up
in the geoset table at header 0x200), so a building's collision follows the
parts shown.

### The query: triangles in a box

The land renderer (vtable `0x140b65830`) gathers world triangles in an AABB
through slot 0x1A0, `FUN_14036b8d0(box, flags, out, exclude)`:

| Flag bits | Source |
|---|---|
| 0x1, 0x2 | terrain (`FUN_140388e70`); 0x2 also takes quads flagged as holes |
| 0x4 | a third per-area object list (`FUN_140389a30`, not traced) |
| 0x7F8 | placed props (`FUN_140378ff0` → model slot 0x528 = `FUN_1402fd530`) |
| 0xF800 | dynamic objects (units) with a model |

A prop gives its collision mesh (model flag 4) when the query has a bit of
0x7C0 set and the prop answers yes at vtable +0x120 (**PROVISIONAL**: `0x14037a1c0`, whether its flag 0x40 is clear,
`spec/rules/doors-and-barriers.md` §2); 0x80–0x600 also compare per-prop flags (+0x168). Model
flags 1 and 2 select the render submeshes instead.

Terrain collision triangles are built per 2-unit quad as **four** triangles
fanned around a centre vertex (rows of 17 corner heights then 16 centre
heights, stride 33). The centre height is a blend of the two diagonals'
mean heights, each weighted by how flat it is (`FUN_14037d790`):
`wA = 1/((h00−h11)²+1)`, `wB = 1/((h10−h01)²+1)`,
`centre = (wA·(h00+h11) + wB·(h10+h01)) / (2·(wA+wB))`. Bit 15 of a raw
height (0x8000) marks a hole: the height is `(raw & 0x7FFF)·0.125 − 2048`, and
collision skips the quad. Of Eastern's cells, 410 have hole bits set.
The bit is that of the quad's first corner, its lowest x and z: so
`FUN_14037e410` fills a cell's index buffer, twelve indices for each quad whose
corner has not the bit (`0x14037e820`), and a cell without any takes one buffer
they all share (3072 indices). So the ground is not drawn there either. The
maps cut it where the mouth of a cave, a mine or a tunnel goes through it: a
structure (`spec/rules/structure-i3.md`) stands in the hole, and the land runs
on above its rooms. The holes under Thayd's Traverse Tunnels (world 51, 3983,
−2279) are as wide as the portal in them. The `_Low` cells of Eastern and
Western (6 112) have no hole bits.
The terrain we draw uses the same four-triangle fan and leaves out the same quads.

### The mover: a swept ellipsoid

One mover per world: the world loader `FUN_1403e70d0` builds it
(`FUN_1407b6140`, vtable `0x140b795f0`, 0x4D0 bytes) on top of the land
renderer. Movement queries use flags **0x4041**: terrain, props' collision
meshes and units that collide.

- Shape (`FUN_1407b6330`): an upright ellipsoid fitted in the unit's box
  (+0x20 min, +0x30 max): vertical radius = half the box height, both
  horizontal radii = the mean of the X and Z half-widths, centred at the
  box's mid-height. The box of the unit the player moves is `GameFormula` 1059 on foot and on a hoverboard, 1.6 m wide
  and 2.6 high, and 1060 on any other vehicle (`FUN_1403a25c0`'s start; `spec/rules/vehicles.md` §2.6).
- Move (slot +0x28, `FUN_1407ba850(dt)`): up to 64 collide-and-slide
  iterations over the step. The triangles around the path are cached
  (`FUN_1407b64c0`), turned into contact planes in the ellipsoid's unit
  space (`FUN_1407b74e0`), those alone whose front faces the shape's centre
  (`FUN_1407b6f20`); a move into a contact plane is refused
  (`FUN_1407b80b0`), otherwise the fraction of the move before the first
  hit is found (`FUN_1407b93e0`, +0x480) and the rest slides.
- A triangle counts only from the side it faces: while the shape's centre is
  behind its plane, `FUN_1407b6f20` leaves it out of the contacts and of the
  sweep (`0x1407b7053` to `0x1407b70c0`: `(centre - a) . ((b - a) x (c - a)) < 0`), and the sweep also skips one
  the move goes along or away from. The maps rely on it: the invisible
  `Collision_Plane` props are walls one way only. The one across the tutorial's
  finish line lets the real client's hoverboard through at x 46.6, where it
  reaches from 43.9 on (recorded 2026-12-24): the player gets down into the pit
  and not back up. The headless walker's grid (`openstar-nav`) has such walls
  too: where nothing but the backs of standing triangles (within 15° of upright)
  is across a walker's body, the cells they lie in are passed by the steps that
  go the way the wall faces and by no others, and which part of the grid is
  reached from which is kept with its direction. Any other back is still solid
  there (**PROVISIONAL**): that of a face that leans more, and of a floor or a
  ceiling.
- Steps (`FUN_1407ba0d0`): rise by **⅔ of the vertical radius** (a third of
  the height), move across, drop back down, and keep it if the progress
  ratio passes a caller's threshold.
- `FUN_1407bc630` reports the shape wedged (two or more contacts);
  `FUN_1407bc770` is a debug draw of contacts and cached triangles.

The step's threshold is the share of the wanted move that plain sliding got
(`FUN_1407ba940` passes |slid| / |wanted| from `FUN_1407b8e80`), so a step is
taken only when it gains at least as much as sliding would. Each step phase
is a straight move to the first hit, not a slide.

What fills the mover each frame (`FUN_1403a25c0`), its gravity (32), falling, grip and the slopes it holds on (+0x110 and
+0x114, the tangents of 50° and 45°) are in `spec/rules/key-bindings.md` §6.7. A step is
dropped where the shape would slide by the same frictions, with 45° only for one that slides already
(`0x1407ba3b9..0x1407ba456`).

### What we build (`crates/client/src/collision.rs`)

- `m3::CollisionMesh` reads slot 0x490 (all records). The kd-tree walk
  visits the sides of each split that the query box reaches. A model collides by its
  first record, with every tree enabled: geoset visibility is not tracked.
- A prop whose details name a sequence (kind 5,
  `spec/rules/structure-dgn.md` §4.2) stands in it, with the mesh that goes with it by slot 0x4A0
  (`world::prop_key`); the tutorial's docking bay has its gate open that way.
  This goes for the props of the `.area` files as for those of a building's dressing (`world::placed_key`): 14,932 of
  their records name a sequence, 9,360 of them 1120. A state of one frame counts too, as the open airlocks have.
  A prop that is a door to a unit collides while it is shut, with the mesh of its shut state, and not while it is open
  (`CollisionWorld::set_bound`, `spec/rules/doors-and-barriers.md` §6).
- `CollisionWorld` holds the props of the loaded tiles, and the sectors and props of the buildings they place,
  bucketed on a 32-unit grid once their model has arrived. Terrain triangles come from the
  loaded cells' quad fans, with holes skipped. Of the units, those of the kinds `Platform` and
  `SimpleCollidable` collide, where they are in the frame (`set_units`), and a `Platform` carries who stands on it
  (`spec/rules/locomotion.md` §1.2).
- `Mover` follows the traced shape, the 64-slide limit, the step height, the step's threshold, gravity and the slopes
  that hold. Nothing sticks a unit to the ground: it flies off what falls away faster than it would fall. The following
  are ours (**PROVISIONAL**):
  - a face steeper than 75° stops a walk as a wall; one between that and what holds is run up as a slide;
  - an edge holds the shape as the face behind it does, not as steep as the round shape touches it, on the ground and
    where a step lands. Which of the two the client's contact planes give (`FUN_1407b74e0`) was not read. A step's
    threshold is at least 0.2 for that, or a run would climb ledges of 1.6 m. So the player steps up 0.9 m at a run from any side, 1 m head on; by
    the other reading it would be 0.25 m always, 0.5 m now and then (60 frames a second) and no more;
  - what counts as touching the ground: within 0.015;
  - it rests when it is wedged between steep faces;
  - a 0.005 skin distance, and a push out of triangles it starts inside.
- **How high it stands.** On a slope of angle `t` the lowest point of the shape, which is the unit's place, lies
  `sqrt(b² + a² tan² t) - b` over the ground under its middle (`a` 0.8, `b` 1.3): 1 cm at 12°, 3 at 19°. The real client's
  player stands some 5 cm higher than that `[measured]`, at three places of world 22 where ours stands about 1 cm higher
  (2026-12-27): y -728.410 for our -728.450 at (-2633.07, -4108.93) on 12°, -728.322 for -728.357 at (-2624.96, -4111.94)
  on 19°, -733.291 for -733.326 at (-2626.00, -4091.59) on 14°. The rest is the same on every slope, so it is not the
  shape's; where it comes from is not known (**PROVISIONAL**: none is added).
- `play.rs` holds the player still while the tile under it has not loaded,
  and resets the body when the server moves it.
- Checked offline at Everstar Grove (`OPENSTAR_WORLD="990 -771.823
  -904.2852 -2269.56 2.0" OPENSTAR_WORLD_HOLD=w`): the figure walks up the
  slope and stops at the foot of the cliff, grounded.
