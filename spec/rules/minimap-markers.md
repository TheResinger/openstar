---
title: The Minimap Markers (which names a unit has on the maps)
status: partial
date: 2026-12-22
client_functions:
  - FUN_1406586f0
  - FUN_14047a890
  - FUN_140217440
  - FUN_140479560
  - FUN_14045b800
  - FUN_14045b830
  - FUN_14079ee60
  - FUN_14045a950
  - FUN_140483d20
  - FUN_140661590
  - FUN_14043edc0
  - FUN_1405a92c0
  - FUN_1405fc800
  - FUN_1405fc900
  - FUN_1405f5860
  - FUN_140722930
  - FUN_1403d3950
  - FUN_14047a060
tables:
  - MiniMapMarker
  - TradeskillHarvestingInfo
  - TradeskillTier
  - InstancePortal
  - Creature2
  - Creature2Affiliation
---

# The Minimap Markers

`Unit:GetMiniMapMarkers()` names what a unit is to the player. The stock MiniMap and ZoneMap addons look each name up in
a table of icons of their own, sort what they find by its order and add one object per icon `[lua]`; a name they do not
know shows nothing. How the window draws the objects is in [minimap-window.md](minimap-window.md).

## 1. The list (`FUN_1406586f0`)

A unit that is gone raises the argument error "invalid unit" (`FUN_140056570`) `[code]`. Any other gives an array, which
may be empty. The names come in this order `[code]`:

1. **Its own marker** (§2). If there is one and `MiniMapMarker.tbl` (`FUN_140217440`) has its row with a `luaName`, that
   name is the whole list.
2. **Its activation rows**: the name of every row of [interaction.md](interaction.md) §1 that is on (`unit + 0x1910`,
   0x48 bytes each: `+4` on, `+0x38` name), in the order of their ids, with three changes:
   - row 4 `BindPoint` gets `Current` behind it when the creature's `bindPointId` is the player's own
     (`FUN_14045b800`, `world + 0x1694`). The row is off at that very bind point (`FUN_14045b830`), so
     `BindPointCurrent` is not expected to occur;
   - row 36 `InstancePortal` adds no name here (item 3 does);
   - a row whose flag `+0x0c` is set, other than row 26 `Collect`, gets the player's path behind it: `Soldier` (0),
     `Settler` (1), `Scientist` (2) or `Explorer` (3), from `DAT_140c65970 + 8`. The flag is read from the unit's copy of
     the row, and `FUN_140479560` also sets it there for a Scientist's row 38 `Datacube` when the datacube's type is 0.
3. **`InstancePortal`**, for a unit of kind 14 (`unit + 0x80`) with row 36 on, or whose creature's `instancePortalId`
   (`def + 0x14c`) has `instancePortalTypeEnum` 0 or 2. Row 36 is on for the types 1 and 3 (`FUN_140479560`).
4. **`GroupMember`**, when the unit's group (`unit + 0x18a0`) is the player's primary group (`world + 0x6c50`, its id
   at `+0x48`) and the member of the unit's identity (`unit + 0x1a0`, `FUN_14079ee60`) has flag 0x8, disconnected,
   clear.
5. **`Friend`**, when the friendship entry of that identity (`world + 0x68e0`) has type 0 or 4 (`+0xd0`).
6. **`Rival`**, when it has type 3 or 4.
7. **`Neutral`** or **`Hostile`**, when there is a local player (`world + 0x78`), the unit's kind is 0 or 13, and it has no
   creature row or one without `uiFlags` 0x20 (`unit + 0x28`): by the player's disposition to it (`FUN_14045a950`), 1
   and 0. A friendly unit gets neither.
8. **Its affiliation's marker**: the `luaName` of `Creature2Affiliation.miniMapMarkerId` of the creature's
   `creature2AffiliationId` (`def + 0x108`, filled in by `FUN_140483d20`), if not 0. This is where the vendors' names
   come from: 1,240 creatures have one, 542 of them `VendorGeneral` and 300 `VendorTradeskill` `[table]`.

The pseudocode loses the arguments that append `InstancePortal`, `GroupMember` and `Friend`; the binary's string pool
lists `Neutral`, `Hostile`, `Friend`, `Rival`, `InstancePortal`, `GroupMember` together, which leaves one name for each of
the three `[data]`.

## 2. A marker of its own (`FUN_14047a890`)

- `unit + 0x360c` if not 0: 0x0262 RegisterWorldUnit sets it (`field_114`) and
  [0x088A](../protocol/0x088A-UnitMiniMapMarkerChanged.md) changes it `[code]`.
- Else, for a harvest node (`Creature2.tradeskillHarvestingInfoId`, `def + 0xa8`) that is not forced invisible
  (`unit + 0x214`, [0x08AC](../protocol/0x08AC-UnitVisibility.md)): `TradeskillHarvestingInfo.miniMapMarkerId`, when the
  player has the tradeskill of its tier (`TradeskillTier.tradeSkillId`) and it is active (`world + 0x1698`, the entry's
  `+0xc`). The tier itself is not compared `[code]`. That the tier is the info's `tradeSkillTierId` is from the columns:
  the argument is lost in the pseudocode.

A node whose tradeskill the player lacks falls back to the list of §1, where it is a `TradeskillNode` (row 83).

## 3. Whether the maps show the unit at all (`FUN_140661590`)

`Unit:IsVisibleOnCurrentZoneMinimap()` is false for a unit that is gone, else whether `FUN_14043edc0`
([minimap-window.md](minimap-window.md) §7) passes for the player's zone (`world + 0x7150`) and the unit's (`unit + 0x17e8`) `[code]`. What fills the unit's zone was not read
`[unproven]`.

## 4. What makes the addon ask again

The stock MiniMap keeps the units it was told of and asks for their markers from a timer of one second `[lua]`:

| Event | Asks again for | Fired |
|-------|----------------|-------|
| `UnitCreated` | the unit | [ui-events.md](ui-events.md) §1 |
| `UnitMiniMapMarkerChanged` | the unit | 0x088A always (`0x1403ede16`); 0x08AC when the creature is a harvest node (`0x1403edece`) `[code]` |
| `UnitActivationTypeChanged` | the unit | when its primary row changes ([interaction.md](interaction.md) §1) |
| `ReputationChanged`, `FriendshipAdd`, `FriendshipRemove`, `FriendshipAccountFriendsRecieved`, `FriendshipAccountFriendRemoved` | every unit | by their messages |
| `SubZoneChanged`, `VarChange_ZoneName` | every unit | on a new zone |
| `Group_Join`, `Group_Add`, `Group_Remove`, `Group_Left` | the members | [groups](../protocol/_GROUPS.md) |
| `Group_UpdatePosition` | nobody: it places the members who have no unit here | [0x0469](../protocol/0x0469-GroupMemberPositions.md) |

Nothing was found that tells it of a disposition changed by aggro, or of a row that turns on or off beneath the primary
one: the icon stays until the unit is asked for again for another reason.

## 5. Openstar

Built in `crates/lua/src/minimap_markers.rs`: §1, §2 and the event of both messages. Of the events of §4,
`VarChange_ZoneName` and `Group_UpdatePosition` are not fired: `SubZoneChanged` does the first one's work, and without the
second a member out of range is not on the map.

**PROVISIONAL**:

- `IsVisibleOnCurrentZoneMinimap` is true for every known unit: the units' zones are not kept.
- A creature whose `instancePortalId` has no row gives no `InstancePortal`; the client reads the row without a check.
- The names follow the activation rows Openstar turns on (`activation.rs`), which differ from `FUN_140479560` where it
  was not known when they were built:
  - rows 25, 37, 97 and 98 by a public event do not know the objectives of the types 7, 26, 27, 28 and 30
    ([public-events.md](public-events.md) §5.1);
  - row 94 `SoldierKill`, row 30 `SettlerImprovement` and row 100 `InstanceLockbox` are not on. Row 30 needs a Settler and the
    improvement group of the unit's creature (`FUN_1403d3950`: the map at `+0x90` of the settler manager's object 0,
    `DAT_140c65960 + 0x10`), which with `+0x24` bit 0 clear must have an improvement the player can build
    (`FUN_1403d6310`); with the bit the row's path flag is cleared. Row 100 is on with `uiFlags & 0x300000`;
  - row 36 is on for any portal, which makes no difference to the list.

## Not read

`FUN_1403d6400` (an improvement group with bit 0); what writes `unit + 0x17e8`.

`FUN_140722930` is not about quests: it gives row 3 `Door` to a creature whose `CreationTypeEnum` is 4, or by the entry its
creature has in the map at `DAT_140c65978 + 0x70`, and 101 otherwise. Openstar does not turn row 3 on.
