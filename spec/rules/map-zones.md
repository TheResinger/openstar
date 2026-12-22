---
title: Map Zones, GetCurrentZoneMap, GetZoneMap, Exploration and IsInLocation
status: derived
date: 2026-12-14
client_functions:
  - FUN_1406fb130
  - FUN_140448be0
  - FUN_140448420
  - FUN_140449680
  - FUN_1403c9450
  - FUN_140445ee0
  - FUN_140446360
  - FUN_140448970
  - FUN_140448760
  - FUN_140448850
  - FUN_140449570
  - FUN_14052ed60
  - FUN_14044a2d0
  - FUN_14044a3b0
  - FUN_140703ce0
  - FUN_1406fb2e0
  - FUN_1407055f0
  - FUN_140712ef0
  - FUN_1407130c0
  - FUN_1407131b0
  - FUN_140713400
  - FUN_1406faec0
  - FUN_1403c93a0
tables:
  - MapZone.tbl
  - MapContinent.tbl
  - MapZoneHex.tbl
  - MapZoneWorldJoin.tbl
  - World.tbl
  - WorldZone.tbl
  - WorldLocation2.tbl
---

# Map Zones and GetCurrentZoneMap

`GameLib.GetCurrentZoneMap([idHint])` (`0x1406fb130`) tells the zone map, minimap, quest tracker, taxi map,
welcome window, zone completion and level-up addons which map zone the player is in. Openstar implements it in
`crates/lua/src/map_zone.rs`.

## 1. The map-zone manager

`FUN_1404497b0` creates the manager at `DAT_140c658f8` (0x78 bytes, `FUN_140445c80`) and loads it with
`FUN_140445ee0` `[code]`:

- `FUN_140446360` maps a shared index named `ZoneMapClient_16042` (mutex `...Mutex`, section
  `....ZoneToIndices`), with these parts `[code]`:
  - `+0x40`: one 0x30-byte record per map zone;
  - `+0x48`: per zone, `+0x10..+0x14` a range of `MapZoneHex.tbl` ids sorted by `pos1`, then `pos0`
    (`FUN_140448970` binary-searches it), and `+0x18..+0x1c` a range of `MapZoneWorldJoin.tbl` ids;
  - `+0x60`: 12-byte `(worldId, first, end)` ranges into `+0x70`, a list of zone indices per world;
  - `+0x68`: the continents.
- Continents (`+0x10`, 0x18 bytes, vtable `0x140b73a90`) hold a `MapContinent.tbl` row at `+0x10`. Slot `0x30`
  (`0x140712ee0`) is the row's `flags` (`+0x38`) `[code]`.
- Map zones (`+0x08`, 0x50 bytes, vtable `0x140b739d0`, in `ID` order) hold the `MapZone.tbl` row at `+0x10`
  and the continent whose `ID` is the row's `mapContinentId` at `+0x18`. The bounds at `+0x20..+0x2c` are
  `hexMinX`, `hexMinY`, `hexLimX + 1`, `hexLimY + 1`, so the limits are inclusive `[code]`.
- Zones with a `mapZoneIdParent` go into a map keyed by the parent (`+0x18`). Each key holds a set ordered by
  record address, which is record order `[code]`.

The zone vtable `[code]`:

| Slot | Function | Value |
|------|----------|-------|
| 0x00 | `0x140712e30` | `ID` |
| 0x08 | `0x140712e40` | `localizedTextIdName` as text (`FUN_14034bdd0`) |
| 0x10 | `0x140712e60` | `folder` |
| 0x18 | `0x1401c5650` | the continent |
| 0x20 | `0x140712e90` | `mapZoneIdParent` (row `+0x2c`) |
| 0x28 | `0x140712ea0` | `worldZoneId` (row `+0x30`) |
| 0x30 | `0x140712eb0` | the displayed world (`FUN_140448850`, §4) |
| 0x38 | `0x140712ec0` | joined to a world (`FUN_140448760`: a `MapZoneWorldJoin` row with that `worldId`) |
| 0x40 | `0x140712ed0` | `flags` (row `+0x34`) |
| 0x50 | `0x140712d80` | `rewardTrackId` (row `+0x3c`) |
| 0x58 | `0x1402e0810` | the bounds (`+0x20`) |
| 0x68 | `0x140712f50` | `MapZoneHex` `flags` at a hex (`+0x10` of the row whose `pos0`, `pos1` match), 0 for none |
| 0x70 | `0x140712f80` | joined to the world and the hex inside the bounds |

`MapZone.tbl` columns (from its header): `ID`, `localizedTextIdName`, `mapContinentId`, `folder`, `hexMinX`,
`hexMinY`, `hexLimX`, `hexLimY`, `version`, `mapZoneIdParent`, `worldZoneId`, `flags`,
`prerequisiteIdVisibility`, `rewardTrackId` `[data]`.

## 2. The hex under a position

The grid constants `[code]`:

- `C = 32768.0` (`DAT_140c3b738`);
- `W = 32.0` (`DAT_140c66f1c`, set from `DAT_140c3bdcc` by the initializer at `0x140937e80`);
- `H = W * 0.8660254` (`DAT_140c66f48`, set at `0x140937ea0` with `DAT_140b79ea8`).

`FUN_140448be0` computes the hex from the position `(x, y, z)` with float floors `[code]`:

```
rz  = (C + z) / H + 1          rx = (C + x) / W + 0.5
row = floor(rz)
a   = floor(rx + rz * 0.5) - row * 2
b   = floor(a * 0.33333334 + 1e-5)
c   = floor(rx - rz * 0.5)
d   = floor(((c - row) - b * 3 + 1 + (a - b * 3)) * 0.33333334 + 1e-5)
hex = (b * 2 + row + d, floor((row - d) * 0.5))
```

It skips this when its last argument differs from the zero hex at `DAT_140c77760`. The native passes that
static, so the hex is always computed `[code]`.

The reverse, a hex's north-west corner (`FUN_14044a2d0`), uses the cell size `(64, 55.425625)` (`DAT_140c7ce00`,
from `0x140b7a580` at `0x140940bf0`) and the world minimum `-32768` (`DAT_140c7ce20` / `ce28`, the negated
`DAT_140c45098`, set at `0x140941060`) `[code]`:

```
x = (-32768 - 64 / 2) + 64 * 3/4 * hexX
z = (-32768 - 55.425625 / 2) + 55.425625 * hexY  (+ 55.425625 / 2 for an odd hexX)
```

### 2.1 The hexes within a radius (`FUN_140449b10`)

`FUN_140449b10(pos, radius, set)` fills a set of hexes ordered by `(hexY, hexX)` (`FUN_14044a5f0` compares
`+0x24` first, then `+0x20`) `[code]`:

1. The scan runs over columns `[hex(x - r, z - r).x - 1, hex(x + r, z + r).x + 2)` and rows
   `[hex(x - r, z - r).y - 1, hex(x + r, z + r).y + 2)`, each with the hex of §2, clamped to the world's own
   range `DAT_140c7ce10..1c`, which `FUN_140940c00` computes the same way (`- 1`, `+ 2`) from the world's
   corners `DAT_140c7ce20` / `ce28` and `ce30` / `ce38`. **PROVISIONAL:** the far corner is taken as `+32768`.
2. Rows outer, columns inner, a hex is added when its centre is strictly within `radius` of `pos` on x/z:
   `cx = 1.5 * w * hexX - 32768`, `cz = h * (hexX % 2 + 2 * hexY) - 32768`, with `w = DAT_140c7ac4c = 32` and
   `h = DAT_140c7cdf8 = w * 0.8660254` (set at `0x1409410c0`), `32768 = DAT_140c45098`.
3. If the scan range was not empty, the hex under `pos` is added too.

`PathMission:GetMapRegions` (`FUN_14067cfd0`) calls it with a `WorldLocation2.tbl` row's position (`+0xc`) and
`radius` (`+0x4`) and returns each non-empty set as `tHexes` (`Vector2(hexX, hexY)` in set order) with the
position as `tIndicator`. `Quest:GetMapRegions` (`FUN_140669350`) does the same with the set as `tRegions`, adding the
row's `worldZoneId` and `worldId` ([quests.md](quests.md) §4.3).

## 3. The search (`FUN_140448be0`)

The inputs are the world id (`world + 0x48` vtable `+0x08`), the player's `WorldZone` (`unit + 0x17e8`), the
hex, an optional hint zone and `param_6 = 1` (keep a best guess). "`a` within `b`" is `FUN_1403c9450`: true when
`a == b`, or when `b` is an `ID` on `a`'s `WorldZone.tbl` `parentZoneId` chain. An unknown row ends the walk
with false `[code]`.

A child of zone `Z` *takes* the hex when its `mapZoneIdParent` is `Z.ID`, the player's zone is within the
child's `worldZoneId`, the hex is inside its bounds, and bit 0 of its `MapZoneHex` flags at the hex is clear.
A hex with no row counts as clear `[code]`.

1. **Hint.** The native looks the hint id up with `FUN_140448420` (a binary search). The hint is used when slot
   `0x70` holds and, if the player has a zone, the player's zone is within the hint's. A hint with a parent is
   returned as it is. One without a parent returns its first child that takes the hex, else itself. A hint that
   fails these checks falls through to the full search `[code]`.
2. **Every zone of the world**, in the index's order:
   - If the hex is inside the bounds, a zone without a parent is replaced by its first child that takes the hex.
     The zone becomes the best at distance 0 unless the best is already at distance 0. It joins the candidate
     list if it is not on it already.
   - Then, for a zone with a parent: if the player's zone is within its `worldZoneId`, it becomes the best at
     distance 0. Otherwise, while the best distance is not 0, it becomes the best if its distance is smaller.
     The distance is the smallest squared hex distance (unsigned) from the hex to a corner of its bounds.
3. The first candidate where the player's zone is within its `worldZoneId`, or its `worldZoneId` is within
   the player's zone, is returned. Otherwise the best is returned (`param_6` set) `[code]`.

## 4. The result (`FUN_14052ed60`)

There are no results when no zone is found, or when the zone has no continent, or when its continent's `flags`
has bit 0 set. Otherwise the native returns a table `[code]`:

| Key | Value |
|-----|-------|
| `strFolder` | `folder` |
| `strName` | `localizedTextIdName` as text |
| `id` | `ID` (the key is the string at `DAT_140b132c4`, `"id"`) |
| `nWorldId` | the first joined world whose `World.tbl` `type` (`int[5]`) is 0, else 0 (`FUN_140448850`) |
| `fNorth`, `fSouth`, `fEast`, `fWest` | from `FUN_14044a3b0`: `fWest`, `fNorth` at the minimum hex's corner, `fEast` / `fSouth` at the last hex's (`hexLim`) corner plus one cell (64, 55.425625) |
| `continentId` | the continent's `ID` |
| `parentZoneId` | `mapZoneIdParent` |
| `rtZoneRewardTrack` | when `FUN_140449570` gives a reward track: the zone's `rewardTrackId`, or the first non-zero one up its `mapZoneIdParent` chain, pushed as a `RewardTrack` object by `FUN_1406b9790` |

`FUN_14044a3b0` subtracts `DAT_140c77768` / `DAT_140c7776c` from the limit hex of the bounds, `hexLim + 1`. Both are 1:
their only stores are at `0x1401a351e` and `0x1401a355b` `[code]`. A screenshot of the client's zone map over Northern
Wilds, which fits these edges to its window ([zone-map-window.md](zone-map-window.md) §2), agrees to the pixel
`[capture]`.

## 5. IsTutorialZone

`GameLib.IsTutorialZone(idZone)` (`FUN_140703ce0`) reads its argument with `FUN_140056d60`, which errors on
anything other than a number or a numeric string. It finds the zone with `FUN_140448420` and returns whether bit
2 (`0x4`) of slot `0x40` (`flags`) is set. An unknown id gives false `[code]`. In build 16042 the zones with the
bit are the Arkship and new-player tutorial zones: `ExileArkShipTutorial` (31), `DominionArkShipTutorial` (39),
their sub-zones, `PreTutorialExile` / `PreTutorialDominion` (480, 481) and `NPEUMain` (542) and its sub-zones
`[data]`.

## 6. GetZoneMap

`GameLib.GetZoneMap(idWorld, idWorldZone, tPosition)` (`0x1406fb2e0`) reads its first two arguments as numbers or
numeric strings (anything else is 0) and indexes the third for `x`, `y` and `z` (`0x1409f82cc`, `0x1409f8264`,
`0x1409f81f4`), each a number or numeric string or else 0; a third argument that is not a table is a Lua error
from the index. It runs the search of section 3 (`FUN_140448be0(world, zone, position, hint 0, 1)`) and returns
the table of section 4, or nothing. It does not read the player `[code]`.

## 7. Exploration

The map zone record (vtable `0x140b739d0`) keeps an explored-hex bitmap (`+0x48`), the explored count (`+0x30`) and
the counted hexes (`+0x34`) `[code]`:

- The bit of a hex (slot `0x60`, `FUN_140712ef0`) is `(y - y0) * (x1 - x0) + (x - x0)` over the bounds of slot
  `0x58` (`[x0, y0, x1, y1)`, the limits exclusive).
- A hex is explored (slot `0x88`, `FUN_1407130c0`) when the zone has a parent (`mapZoneIdParent`, slot `0x20`);
  otherwise not when it is outside the bounds; else when its `MapZoneHex` flags (slot `0x68`) have bit 1; else
  when its bit is set.
- 0x01B4 MapZoneExploreBitmap (slot `0x90`, `FUN_1407131b0`) checks that the bitmap is `ceil(w * h / 8)` bytes
  (else it logs and keeps the old one), copies it, bumps a version (`+0x38`) and recounts (`FUN_140713400`, called
  only from there): both counts are cleared, then every hex of the bounds whose flags lack bit 0 adds 1 to `+0x34`,
  and 1 to `+0x30` when explored.
- `GameLib.GetZoneExplorationPercent(idZone)` (`0x1407055f0`) checks a number argument, finds the zone and reads the
  two counts `(a, b)` (slot `0xa8`): 0 when either is 0, 100 when they are equal, else `a / b * 100` truncated and
  clamped to 1..99.

The zone completion window's explored fraction (`spec/rules/lore.md` §3.3) reads the same counts.

## 8. IsInLocation

`GameLib.IsInLocation(idLocation)` (`0x1406faec0`) reads a number or numeric string (else 0), truncates it and
calls `FUN_1403c93a0`: the `WorldLocation2` row (`radius` `+0x04`, `position0..2` `+0x0c..+0x14`, `worldId`
`+0x28`) must exist and be in the current world; then it returns whether the squared 3D distance from the player
(world `+0x78`, position `+0x11e0`) is below `radius^2`. The player is read without a null check `[code]`.

## 9. Openstar

- The client loads the tables in `crates/client/src/units.rs` (`map_zone_tables`). The headless host passes
  the player's position each frame (`Units::set_player_position`).
- `GetZoneMap`, `GetZoneExplorationPercent` and `IsInLocation` are in the same module; 0x01B4 is applied by
  `Units::apply_zone_exploration`. **PROVISIONAL:** `IsInLocation` answers false without a player, where the
  client would read through a null player.
- **PROVISIONAL:** the order of a world's zones in the shared index is taken as `ID` order. `rtZoneRewardTrack`
  is not set, because there is no `RewardTrackLib` yet. The native returns nothing without a player unit.
- Checked against the live server (2026-12-14): world 1387 at `(-3573, -985, -6072)` gives map zone 22 "Levian
  Bay" (`LevianBay`, continent 8, `nWorldId` 1387), whose edges (then with 0 for the two statics of §4) `fWest -4384`,
  `fNorth -7299.9`, `fEast -1728`, `fSouth -4694.9` contain the position.
