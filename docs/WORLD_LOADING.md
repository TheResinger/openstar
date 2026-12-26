# World loading: how the server tells the client what to load

What the client is told after 0x07DD CharacterSelect, and how it turns that
into files to load. Status: **walkable world**. 0x00AD WorldEntryPrepare is
decoded by `openstar-wire`, turned into `protocol::ChangeWorld` and reaches the
client as `NetEvent::ChangeWorld`; `net` answers with 0x00F2 WorldLoaded. The
windowed client then streams and draws the world, and the player's
character walks in it with animation and collision (below, "Windowed client
in the world"). The headless client (`openstar --headless`) enters the world,
moves the player, tracks the units around it and casts; that was verified
against the test server. The windowed client does not draw other entities
yet.

Older notes call the messages by the client's internal names
(`ServerChangeWorld` = 0x00AD, `ServerEntityCreate` = 0x0262,
`ClientEnteredWorld` = 0x00F2, ...); the code uses the spec's names, given
next to them in the table below.

## The short answer

The server sends only a **world id** and a **spawn position**
(`ServerChangeWorld`). Everything else (map folder, loading screen, tiles,
water settings, splines) the client derives from its own data, mainly
`DB\World.tbl`. The server never names a file.

## Wire: what arrives after ClientCharacterSelect

Source: [`spec/protocol/_WORLD-ENTRY.md`](../spec/protocol/_WORLD-ENTRY.md) (the
client's load state machine `FUN_1403e8000`, the world dispatcher and the
world send helper), which is the authority on the order; this is a summary.
All are wrapped in 0x03DC with the session cipher. What the client needs, in
order (the client's names, then the spec's, which the code uses):

| Packet | What it carries |
|---|---|
| `ServerChangeWorld` (0x00AD, [WorldEntryPrepare](../spec/protocol/0x00AD-WorldEntryPrepare.md)) | world id (15 bits), position x/y/z, yaw, pitch (5 × f32, continuing the bit stream) |
| `ServerEntityCreate` (0x0262, [RegisterWorldUnit](../spec/protocol/0x0262-RegisterWorldUnit.md)) | the player's own unit |
| `ServerPlayerChanged` (0x019B, [AssignLocalPlayer](../spec/protocol/0x019B-AssignLocalPlayer.md)) | "this unit is you" |
| `ServerPlayerCreate` (0x025E, [CharacterInitialize](../spec/protocol/0x025E-CharacterInitialize.md)) | inventory, money, xp, reputations; first entry only. Fires the Lua `CharacterCreated` event (`0x1403b5f80`) |
| `ServerInstanceSettings` (0x00F1, [WorldSettings](../spec/protocol/0x00F1-WorldSettings.md)) | difficulty / prime level / flags / movement send interval. **The loading screen waits for this**: its handler `FUN_1403b67e0` sets world+0x6420 |
| `ServerMovementControl` (0x0636, [SetControlledUnit](../spec/protocol/0x0636-SetControlledUnit.md)) | movement control |

Other messages a server sends around these (character flags, time of day,
path, housing, titles, abilities, quests, reward properties, tradeskills,
residence) are not among the load flags the client waits on.

The client loads, then sends `ClientEnteredWorld` (0x00F2, empty). The server
then joins the player to the zone, sends nearby entities, and finally
`ServerPlayerEnteredWorld` (0x0061) dismisses the loading screen.

`ServerLoadingScreen` (0x083C, empty) shows the loading screen for the current
world without the ChangeWorld teardown (same-world teleports): handler
`FUN_14043e580` ([`0x083C`](../spec/protocol/0x083C-WorldSessionResetTrigger.md)).
**PROVISIONAL**: the same-world-teleport use is not confirmed.

## Client: ServerChangeWorld handler, `FUN_1403b6de0`

Confirmed by decompiling `WildStar64.exe`. The packet struct is
`{u32 world_id, f32 x, f32 y, f32 z, …}`.

1. Tears down world-bound state: fires Lua `PendingWorldRemovalCancel`, clears
   entity lists, many subsystem resets (`FUN_1403b7f50` clears the Ability items,
   **PROVISIONAL**).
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

## What Openstar has

- `world.rs` resolves the World.tbl row (`world::WorldDef`) for any world id,
  and `vfs::area` reads its `.area` tiles' props and terrain cells
  (`area::load_tile`, `area::terrain_height`); `backdrop.rs` uses the same path
  for the PreGame world (1559).
- `openstar --dump-spawn <world> <x> <y> <z>` reports a position's tile, terrain
  height and `chunkBounds`; `--dump-change-world` prints the same for the
  server's spawn.
- 0x00AD is decoded by the generated codec (layout in
  [`0x00AD-WorldEntryPrepare.md`](../spec/protocol/0x00AD-WorldEntryPrepare.md),
  decoded from the test server on the wire, see "Headless client"; not checked
  against a capture of the original servers); `net` emits
  `NetEvent::ChangeWorld` and answers with 0x00F2; the client keeps the last
  one in `LoginState::world`.
- Units: 0x0262 RegisterWorldUnit and the unit, spell and ability messages
  after it feed the `Units` store in `openstar-lua` (`unit_sync`, `cast`,
  `ability`, `combat_state`), which the Lua `Unit` class reads. The headless
  client lists them (`units near`, `combat`).

## Headless client: world entry and movement, verified

`openstar --headless` (`crates/client/src/headless.rs`) logs in, selects a
character, enters the world, loads the in-game addons into a Lua state (no
window) and takes movement commands from stdin, `--cmd "a; b"` or
`--script <file>`. `help` lists them.

```sh
OPENSTAR_EMAIL=... OPENSTAR_PASSWORD=... \
  openstar --headless --host 127.0.0.1 --verify 5   # exit code 1 if a check fails
```

Verified against the test server (on localhost, 2026-12-13):

- `ServerChangeWorld` decodes (world 990 at the character list's position), then
  `ServerPlayerChanged` names our unit and `ServerMovementControl` gives it to us.
  The net thread acks every `ServerMovementControl` with 0x0635 + ticket, as the
  client does (`0x14057a630`; `_WORLD-ENTRY.md` steps 8-9).
- `ClientEntityCommand` (0x0637: time u32, count u32, then 5-bit command ids and
  their models) with `SetPosition` and `SetRotation` moves the player: the
  server's `!where` chat command (a `ClientChat` line, answered by a System
  `ServerChat`) returns exactly the position we walked to, and the next login
  starts there (the position is saved).
- Facing: `yaw = atan2(-dx, -dz)` (`FUN_1401b3170`,
  [`0x00DE-Dash.md`](../spec/protocol/0x00DE-Dash.md)), sent as
  `SetRotation (yaw, pitch, roll)`. Yaw 0 faces −z.
- We send at `ServerInstanceSettings.client_entity_send_update_interval` (125 ms; the client clamps it to 25..1000 ms,
  [`0x0070`](../spec/protocol/0x0070-MovementSendIntervalUpdate.md)) and walk at
  7 m/s, which the test server accepts.
- Not exercised live: a server's movement correction (the local test server
  accepted a 60 m/s walk). The client handles the
  correction (a `ServerEntityCommand` for our unit with `SetPosition` between two
  `ServerMovementControl`s), which is covered by unit tests only.

Casting (on the test server, 2026-12-14): `abilities` lists the ability list
the server gave (the location-4 records of 0x025E, tiers from 0x01A0),
`target nearest` / `approach` pick and walk up to a unit, and `cast <index>`
sends 0x009A CastAbilitySlot (`press <index>`: 0x04DB AbilityButton down and
up). The server answers both with 0x07FD / 0x07FF, and the `Spell4` id the
cast binds to matches the one resolved from `Spell4.tbl` (`spell4BaseIdBaseSpell`
+ `tierIndex`). Hostility follows `Faction2Relationship.tbl` (the unit's
faction from 0x0262 `+0xd4` against the players' parent faction 165, level 0 =
hostile, 10 = friendly; **PROVISIONAL**, read from this result rather than the
binary): the faction-219 creatures near the spawn are friendly
and took no damage, while a faction-218 creature (Creature2 52367) did.
Against it, ability 23148's chained spell 38767 hit six times for 11 and
0x0937 took its health from 452 to 386; its own spell 54518 showed a cast bar
and hit us through our shield, and a refusal (0x07FC reason 158) and a stopped
cast (reason 257) came through as `CombatEvent`s. With the 0x093E codec
(`tools/gen_wire.py`) the creature reads as tagged by us; ability 23173 stunned
it (0x087F state 0 with its effect, interrupting its cast with reason 34) and
applied Vulnerability (state 9) with its timer, and its 24 s cooldown arrived as
0x0804. The test server sent no 0x0908 / 0x0909 for the creature, so targets
and the threat list are covered by unit tests only.

Not done in the headless client: the player is a point with no physics. It
keeps the height the server gave it, with no terrain following or collision.
The windowed client collides (`crates/client/src/collision.rs`, "Collision"
below). The `time` field is ms since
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
the camera, a mouse drag turns it, the wheel zooms (`spec/rules/camera.md`); position and facing go to
the server as the headless client sends them.

```sh
# No server: enter a world at a position (Everstar Grove start) and capture it.
OPENSTAR_WORLD="990 -771.823 -904.2852 -2269.56 2.0" OPENSTAR_WORLD_CAMERA="30 0.5" \
OPENSTAR_CAPTURE=world.ppm openstar
```

Checked offline on world 990 (2026-12-13): 11 tiles, 4 230 props, 355 models;
the props stand on the terrain. Since run against the test server ("Other units" below).

What is ours, not the client's (**PROVISIONAL**):

- Whole tiles are loaded by the client's default view distance (640, see
  "Tile streaming"), not cell by cell; the far plane is the same distance, and
  no `_Low` terrain is drawn past it.
- The skies: those at the player's position, by their weights in the cell (`world_sky.rs`, `spec/rules/weather.md` §4 and
  §6), at the time of 0x0845, or 06:00 before it is known.
- Terrain shading: the four layer colour maps blended and tinted as below
  ("Ground textures"), lit by the sky's SH and sun only (no normal maps,
  parallax or the client's land shader, which is stripped).
- The player's figure turns by yaw + π (the model faces +z; checked on
  screen) and collides with the terrain and the props' collision meshes
  (below, "What we build"). Other units are drawn as "Other units" below
  says.
- Movement sequences (below) blend as the client's do, but play at their
  authored speed whatever the walking speed, and the controls that pick
  them are ours.
- `chunkBounds` are logged, not applied: every tile in range is loaded.
- The `.i3` and `.dgn` placements are the buildings, few among the records but the largest things in a town (`Art\Structure\...`, e.g. Illium's
  Protostar Housing Extravaganza and its Government building). `structure.rs` reads one on the loading threads as the
  models it is made of: each sector of the structure in the look the record names, the structure's own props, and
  those of the one dressing shown (`spec/rules/structure-i3.md`, `structure-dgn.md`). A sector becomes a model, its
  ranges the submeshes, and goes through the props' path (`LayeredMaterials::Structure`); it is culled by its bounds,
  back faces too. A building is read once for all placements that show the same, a sector once for each look.
  Checked offline (2026-12-24): the Housing Extravaganza (world 22) and
  `STR_Building_SanctuaryCommonB_Construction_000.i3` (world 51, 4084.6, -1056.3, -4025.6) stand on the shadows the map
  has baked for them.
  The player collides with a structure's triangles that have bit `0x02` (`spec/rules/structure-i3.md` §3.2), the
  walls that are never drawn among them, and with a building's props as with a map's; a prop or building whose
  placement has flag `0x40` is passed through (`FUN_140379200`). Checked offline (2026-12-24): a walk into the Housing
  Extravaganza's wall stops at it. A prop's collision trees are all taken, whichever keyed parts it shows.
  The camera is kept out of other triangles than a mover (`spec/rules/camera.md` §7): the drawn ones of the props'
  submeshes marked for it and a structure's with bit `0x04` (`collision::ViewTriangles`), of props without flag
  `0x20`. **PROVISIONAL**: a model's are skinned as its sequence starts, not as it plays, and units are not taken.
  The rooms are lit by their own skies and lights (`spec/rules/structure-i3.md` §4 and §6).
  Not done: portals (every sector and prop in view is drawn), the details that colour a structure's
  materials (kinds 3 and 4), and material flag 0x1. A prop's own colour (`+0x50` of a map's record) is drawn,
  with its groups' or its building's. A prop's model is drawn with its render states too, at the time
  of the sequence it loops: the tutorial's force field (`PRP_Door_Generic_Forcefield_000.m3`) hides most of itself by them and
  is a solid white wall without. The records of `.m3` props have details as well, which are not read: in the tutorial's map
  1,201 colour a material (kind 3, plants for the most part), 1 adds a colour (4) and 31 name a sequence (5). Nor is the opacity
  of a prop's record taken for its model, only for its lights. **PROVISIONAL**: blend 7 is drawn as blend 2, and the depth bias
  of -8 on what lies on another surface is in our depth format's units.
- A prop record's `+0x04` names the group it belongs to, a record of type 4 with no model, and such a member's
  scale, rotation and position are in the group's frame (about a tenth of `Map\Western`'s props). `openstar-vfs`
  puts them into the world's as it reads a tile (`area::place_members`), up the whole chain where a group is in a
  group, as the client walks it (`FUN_1402e3710`). **PROVISIONAL**: the order of scale and rotation, as every group
  seen has scale 1.
- The in-game addons start once the server says `ServerPlayerEnteredWorld`
  (offline: with the world) and draw over the world once the loading screen
  goes (`lua_host.rs`, `ingame_ui.rs`). Input goes to the UI first; the
  world gets what no window took. **PROVISIONAL**: one `DefaultStratum`
  stratum, and the UI stays loaded across world changes.
- Tiles and placements are freed as they go out of range. What they and the units
  show (models with the textures they share, humanoids' figures, held items, spell
  effect models, ground layers, the textures of water, clutter and particles, cloud
  models) stays for a while after the last use, 60 s down to
  none by how full the device is, and is read again when it is next wanted
  (`scene/evict.rs`, `gpu_memory.rs`). Kept for the world's life, two places of
  world 51 filled a 12 GiB card (2026-12-26). The client takes nine tenths of
  the budget the OS gives it (`VK_EXT_memory_budget`), which other programs lower.
  When an allocation fails or is past that, all that is not
  in use goes and what failed is made once more; the log says so once a kind and
  minute, and neither the world nor the UI ends for it. Each texture is decoded once while it stays, on up
  to 8 threads; world 990 loads offline in about 4.5 s (2026-12-20).
- The models' textures are uploaded once each and shared (`TextureCache` in
  `scene.rs`), with their stored mips and in DXT blocks as the client has them
  (`spec/rules/textures.md`). A copy per model ran out of device
  memory in world 22 (at −3189, −913, −704; 2026-12-20, 12 GiB card):
  4741 uploads of 11.1 GiB for 1532 textures of 4.2 GiB. Shared, that spot
  loads with 5.2 GiB in use. That was with RGBA8 and one level. By the files' sizes
  (`openstar --texture-memory`) the placed models' textures of world 51 come to
  5,198 MiB so at the lake (4160, -640) and 1,730 in blocks with their mips, and
  to 6,486 and 2,193 in Thayd (3984, -2300).
- Of what the tiles place, the models are read of the props that are near: a cell
  of 32 m that names them is within `lod.viewDistance` (`near.rs`;
  `spec/rules/textures.md` §7). At the lake that leaves 1,325 MiB of textures, in
  Thayd 1,885.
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
Creature2DisplayInfo.scale`, facing `SetRotation`'s yaw. Each display's model
streams in once, on the world's loader threads, under the key
`display:<id>`. `HiddenSpell`, `Trigger` and `Camera` units are not drawn.

Checked live on world 990 (2026-12-16, `OPENSTAR_AUTO_LOGIN`): 145 units
registered at the Everstar Grove start; the birds, the small critters and the
Thrasher Ferns of the Scientist mission stand where the server puts them
(compared against a capture with `OPENSTAR_HIDE_UNITS=1`).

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
  thread, once per distinct appearance, under the key `costume:<hash>`. The
  world view poses it with the 150 `Default_Stand` loop and draws it at every
  unit with that appearance.
- **Gear.** Armour pieces are the displays' `skinnedModel`, named per wearer
  (`AMR_X_Chest.M3` → `AMR_X_Chest_Mordesh_M.m3`). They are textured from an
  armour atlas composited like the skin one, from the `armorColorMap` region
  crops (`Armor_*` regions, component map 1) with the three-channel armour
  dyes (see CHARACTERS.md).

Checked live on world 990 (2026-12-16): 17 distinct humanoid appearances
(Mordesh and Aurin NPCs) assembled and drawn in their outfits; one stands
inside a Thrasher Fern.

**PROVISIONAL**, not done yet:

- **Displays.** Skin FX.
- **Creature item visuals.** Creature displays hold their items' object models;
  the skin and skinned items of a creature display that names a race are left out.
- **Weapons and held items.** `Creature2.itemIdDisplayItemRight` and the items'
  attached models (`attachedModel`).
- **Bodies.** The player bone sliders.
- **Movement.** Pitch and roll. Units move between commands and along
  `SetPositionPath` paths (`unit_track.rs`); curved and looping paths are walked
  as straight one-shot ones, and splines and velocities are not played.
- **Offsets.** The hover and fly offsets.
- **Animation.** The hover and fly sequences.
- **Culling and fade.** Back-face culling of creature models, a fixed culling
  sphere for figures, and the AOI fade.
- **Underwear.** The rule that drops the underwear under chest and legs gear.
- **Armour layout.** Which component layout the armour regions use (the only
  one that holds them, layout 10, is taken).

### Player animation

M3 `sequence_id` is the `ModelSequence.tbl` ID: every playable body (all
races, both sexes; `costume::tests::body_sequences`, ignored, needs game data)
carries 150 `Default_Stand`, 152 `Default_Run`, 153 `Default_Walk` and 154
`Default_WalkBackwards` as loops, 0.67–1.27 s long. `play.rs` plays 150
standing, 152 moving forward, 154 moving backward (facing away from the
camera) and 7544/7545 `Default_StrafeLeft`/`Right` moving sideways (the Aurin
female body has them; a body without them turns and runs). A model lacking a
sequence follows the row's `FallBackID` chain (153 → 152). In combat, and for
2 s after a cast, it plays the combat ones instead: 151 `Default_Ready`
standing, 7669..7673 moving and landing, each through
`ModelSequenceByWeapon.tbl` (`spec/rules/spell-animation.md` §4.1). Checked offline
with `OPENSTAR_WORLD_HOLD` and the scene's debug log (150 → 152 holding W,
150 → 154 holding S+D, 150 → 7545 holding D).

Standing, the body stays where it was while the facing turns, the chest following by the poses 2 and 3
(`scene/poses.rs`), until `Default_ShuffleLeft` / `Right` steps it round (`spec/rules/locomotion.md` §5.2). Checked
offline with `OPENSTAR_WORLD_TURN`.

Blending (`scene.rs`, `Animator`):

- Each change of sequence starts a new layer that fades in over the ones
  before it. Its weight rises linearly from 0 to 1 over its blend time
  (`FUN_1402f1780`). Layers stack newest over oldest (`FUN_1402f1f50`), so
  a layer's share is its weight times what the newer layers leave. The
  layers under one that is fully in are dropped. Past four layers, the one
  with the least share goes (`FUN_1402f80c0`). Bones are blended in local
  space before the hierarchy (rotations slerped, `FUN_140307280` /
  `FUN_1401b1ee0`; scales and translations lerped, **PROVISIONAL**: those
  two bodies were not read).
- The blend time is the sequence's own: the `u16` at offset 0x0A of its
  112-byte M3 animation record (`Animation::blend_ms`), unless the caller
  gives one. Every playable race's 150, 152, 154 and 7544 carry 150 ms. Back
  to 150 `Default_Stand` the client passes `GameFormula.tbl` row 270
  `dataint0` (250 ms) when the figure comes to a stop, and so do we. The client also shortens a blend by
  playback speed (× min(1, 1/|speed|)); ours always play at speed 1.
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
particles (`spell_fx.rs`, `particles.rs`), its missiles (`spell_missile.rs`) and its
sounds (`unit_sound.rs`) play too. Beams and revolvers are not drawn.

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
| 16 | 4096 | 64 × 64 u8 | zone map, one byte per half unit: `(b >> 3) & 3` picks one of bit 28's ids (also slot 10 with flag 0x8000); bit 0x20 keeps the clutter off |
| 17 | 2312 | DXT1 68 × 68 | blend map of layers 0–3, slot 3 (`FUN_14037eab0`) |
| 18 | 2312 | DXT1 68 × 68 | slot 4, what the blend map's compression lost: × (31/15, 63/31, 31/15) − 1 is added to it (`FUN_1402da040`, `spec/rules/clutter.md` §3). The terrain we draw leaves it out |
| 19, 20, 31 | 2312 | DXT1 | the sea's: its layers' weights, finer steps of those, its colour (`spec/rules/water.md` §1) |
| 21 | 1 | u8 | bit 0: the cell has sea, at height −1000. No shipped cell does |
| 22 | 16 | 4 u32 | the sea's `WorldWaterLayer` ids |
| 26 | 21316 | 69 × 69 × 4 | slot 9 when flags2 & 1 |
| 27 | 4096 | 64 × 64 u8 | which of its four clutters each layer grows, two bits a layer (`spec/rules/clutter.md` §3) |
| 28 | 16 | 4 u32 | `WorldZone` ids; with no zone map, the first is the whole cell's |

After the fields come tagged chunks (`[tag u32][size u32][data]`): `PROP`, `curD`, `wbsP` and `WAtG`, the lakes, rivers and
falls over the cell, as triangle meshes with their own layers (`FUN_1402e5720`, `area::water`; layout in
`spec/rules/water.md` §1). `vfs_ls <Patch> water:Map/Eastern` lists a map's.

### The zone under the player

The client reads the player's zone from the cell under the unit
(`area::Area::zone_at`, `openstar_lua::zone`):

- The unit's terrain query (`FUN_14036d040` → `FUN_140388a30`, flag 0x2000)
  asks the tile (vtable `+0xc0`, flag 0x80) and stores the zone at unit
  `+0x17e8`. **PROVISIONAL**: that the out buffer is unit `+0x1740` is
  inferred from the offsets. An interior structure that contains the point
  overrides the terrain (not built).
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
- The colour map tints the blend by 2 × RGB, 0x80 neutral, and its alpha is the
  sunlight the baked shadows leave: `LandPS` scales the sample by cb0[4] =
  (2, 1, 0, 0) (`FUN_1403613f0`; `spec/rules/sun-shadows.md` §5).
- **The land's light.** `LandPS` writes the G-buffer, so the land is lit as a model is (`ARCHITECTURE.md`, "Deferred
  sun-and-sky light") and by the models' lights. Its two lighting ids are cb0[2].xy, the map's (`FUN_1403613f0`): those of
  `<TerrainPresetId ID0= ID1=>` in the `.map` file (`0x1402dbf30`), else 2 and 3 (`0x140af0748`). Of the files looked at only
  `HalloftheHundred.map` has it, 62 and 63, which we do not read. The layers' normal maps' blue mixes the two (o1.z); it is the same all over
  a map, 1 in most, so one number is kept for each layer. **PROVISIONAL**: no normal maps otherwise, and no gloss
  (the colour maps' alpha times a factor of the layer's).
- Layer colour maps get a CPU box-filtered mip chain (the `.tex` mips are not
  read).

## Collision (traced)

From `WildStar64.exe` (Ghidra) and the shipped models. Not implemented yet.

### The data: an M3 collision mesh

Every `.m3` carries collision geometry in header slot **0x490** (`u64` count,
`i64` offset, like the other slots), which `m3.rs` does not read yet. The
client's M3 loader `FUN_14030cac0` fixes it up in `FUN_14030f5b0` (0x40-byte
records) and `FUN_14030aab0` (each record's four arrays). A record:

| Offset | Array | Element |
|---|---|---|
| 0x00 | trees | 16 B: `u32` first node, `u32` first index, `u32` index count, `u16` geoset id (0xFFFF = always), `u16` kind 0–4 (meaning unknown) |
| 0x10 | vertices | 12 B: `f32` x, y, z in model space |
| 0x20 | indices | `u32`, three per triangle |
| 0x30 | nodes | 20 B: `f32` split, `u32` first index, `u32` index count, `u32` left, `u32` right |

Offsets are from the end of the record array (record + 0x40 × count; checked
on single-record files). Header **0x4B0 / 0x4C0** hold the collision mesh's
bounds (min, max); all zero when there is no mesh.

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
effects have an empty record. A few models have two records with the same
counts; which one is used comes from a per-instance index (`model + 0x138`;
**PROVISIONAL**: a state or LOD).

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
0x7C0 set and the prop answers yes at vtable +0x120 (not traced: probably
"has collision"); 0x80–0x600 also compare per-prop flags (+0x168). Model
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
  box's mid-height. Which box the units pass in is not traced.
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
  finish line let the real client's hoverboard through at x 46.6, where it
  reaches from 43.9 on (recorded 2026-12-24): the player gets down into the pit
  and not back up. The headless walker's grid has no such walls: it takes them
  as solid from both sides (**PROVISIONAL**), so it goes round them.
- Steps (`FUN_1407ba0d0`): rise by **⅔ of the vertical radius** (a third of
  the height), move across, drop back down, and keep it if the progress
  ratio passes a caller's threshold; +0x110 / +0x114 bound the result
  (**PROVISIONAL**: slope limits).
- `FUN_1407bc630` reports the shape wedged (two or more contacts);
  `FUN_1407bc770` is a debug draw of contacts and cached triangles.

The step's threshold is the share of the wanted move that plain sliding got
(`FUN_1407ba940` passes |slid| / |wanted| from `FUN_1407b8e80`), so a step is
taken only when it gains at least as much as sliding would. Each step phase
is a straight move to the first hit, not a slide.

Not traced yet: the unit code that fills the mover's box and position and
calls it each frame, gravity and falling, the slope limit values, and the
props' "has collision" answer.

### What we build (`crates/client/src/collision.rs`)

- `m3::CollisionMesh` reads slot 0x490 (all records). The kd-tree walk
  visits the sides of each split that the query box reaches. Props use their
  first record, with every tree enabled. Geoset visibility is not
  tracked yet.
- Header slot 0x4A0 lists the sequences that have a record of their own
  (`u16` id, `u16` record; `0x140300d1c`): a gate's mesh is another when it
  stands open. A prop of a `.dgn` whose details name a sequence (kind 5,
  `spec/rules/structure-dgn.md` §4.2) stands in it, mesh and all
  (`world::prop_key`); the tutorial's docking bay has its gate open that way.
  A map prop's own details are not read yet, and a unit bound to a prop
  (`spec/rules/doors-and-barriers.md`) does not move it.
- `CollisionWorld` holds the drawn props of the loaded tiles, and the sectors and props of the buildings they
  place, bucketed on a
  32-unit grid once their model has arrived. Terrain triangles come from the
  loaded cells' quad fans, with holes skipped. Units are not collided with.
- `Mover` follows the traced shape, the 64-slide limit, the step height and
  the step's threshold. The following are ours (**PROVISIONAL**):
  - the player's box (0.8 wide, 1.8 high);
  - gravity (20 u/s², at most 60 u/s);
  - a 50° walkable slope. Steeper faces slide as if they were upright during
    the walk, so walking into a cliff does not climb it;
  - a step must land on a walkable face, judged by the face's slope and not
    the rounded edge contact. Its threshold is at least 0.2;
  - what counts as touching the ground: within 0.015. The rest of the hold is the client's: nothing sticks a unit to the
    ground, it flies off what falls away faster than it would fall (`spec/rules/key-bindings.md` §6.7);
  - it rests when it is wedged between steep faces;
  - a 0.005 skin distance, and a push out of triangles it starts inside.
- `play.rs` holds the player still while the tile under it has not loaded,
  and resets the body when the server moves it.
- Checked offline at Everstar Grove (`OPENSTAR_WORLD="990 -771.823
  -904.2852 -2269.56 2.0" OPENSTAR_WORLD_HOLD=w`): the figure walks up the
  slope and stops at the foot of the cliff, grounded. Before the slope
  handling, it stepped up the cliff face.

## Next steps

1. Interact with units: the activation table, the Interact key and what each
   activation sends (`spec/rules/interaction.md`).
2. Finish the other units ("Other units"): texture overrides, attached models,
   and the hover and fly sequences.
3. Streaming detail: load cell by cell as the client does, rather than whole
   tiles ("Tile streaming").
4. Terrain detail: the layers' normal maps (and `HeightScale`/`Parallax*`),
   and bit 18's map. Also the time of
   day from 0x0845 (`Units::time_of_day`), and the sky files'
   weather (`spec/rules/weather.md`).
5. The loading screen's 3D model (`screenModelPath`) and the client's
   progress and tip textures.
6. Collision: the parts of the ground controller not read yet (the step-up's
   refusal of ground that slides, the vector at `+0x80`, the factors on the
   friction), hide
   collision trees with their geosets, and collide with other units.
   The figure keeps its run sequence while
   held against a wall.
