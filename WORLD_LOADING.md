# World loading: how the server tells the client what to load

What the client is told after `ClientCharacterSelect`, and how it turns that
into files to load. Status: **research**. Implemented so far: `ServerChangeWorld` is decoded
(`protocol::ServerChangeWorld`) and reaches the client as
`NetEvent::ChangeWorld`, and `net` acks it with `ClientEnteredWorld`. Nothing is
loaded from it yet.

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
- **Open:** the units of `chunkBounds`. Worlds with no bounds give `0,0,2048,2048`
  (128 tiles × 16 chunks), so the units look like 32-unit chunks. But
  CharacterSelectionLighting's tiles are z=0x32, x=0x31–0x36, and its bounds
  880–1010 do not map onto that range by /16. The order (x/z, min/max) or the
  tile-name byte order needs checking against the code that reads them.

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

## What Openstar already has

- `backdrop.rs` resolves World.tbl `assetPath` for the PreGame world (1559) and
  `vfs::area` reads its `.area` tiles' props. The same path serves any world id.
- `protocol::ServerChangeWorld` decodes the packet (unit-tested against the
  emulator's bit layout, **not yet checked against a live capture**); `net`
  emits `NetEvent::ChangeWorld` and acks with `ClientEnteredWorld`; the client
  keeps the last one in `LoginState::world`.

## Next steps

1. Confirm the decode on the live server: the logged world id should be a
   World.tbl row and the position should match the character list's.
2. Trace tile streaming: who reads +0x7260 (the spawn position) and which tiles
   it requests around it (the 0x1860 world object, `FUN_140353720`, and the four
   callbacks). This also settles `chunkBounds`.
3. Show the World.tbl loading screen (`screenPath` / `screenModelPath`) until
   `ServerPlayerEnteredWorld`.
4. Load the world's tiles around the spawn position with the existing `.area`
   loader; terrain (`CHNK`) is still unparsed.
