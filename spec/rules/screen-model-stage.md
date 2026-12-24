---
title: The Screen-Model Stage (the PreGame screens' 3D scene and its actors)
status: partial
date: 2026-12-24
client_functions:
  - FUN_140001070
  - FUN_1400012e0
  - FUN_1400013d0
  - FUN_140001420
  - FUN_140001470
  - FUN_140001580
  - FUN_140001660
  - FUN_140027380
  - FUN_140048490
  - FUN_1400485e0
  - FUN_140048710
  - FUN_140048880
  - FUN_1400488d0
  - FUN_140048ce0
  - FUN_1400490b0
  - FUN_1400491b0
  - FUN_1400493b0
  - FUN_140049770
  - FUN_140049900
  - FUN_140049a80
  - FUN_140049cd0
  - FUN_140049d20
  - FUN_14004a040
  - FUN_14004a520
  - FUN_14004a620
  - FUN_14004a720
  - FUN_14004ad10
  - FUN_14004adb0
  - FUN_14004aed0
  - FUN_14004b040
  - FUN_14004b0a0
  - FUN_14004b1d0
  - FUN_14004b2b0
  - FUN_14004bc80
  - FUN_14004bd20
  - FUN_14004bdc0
  - FUN_14004c020
  - FUN_14004c0b0
  - FUN_14004c470
  - FUN_14004c4f0
  - FUN_14004c8c0
  - FUN_14004ce60
  - FUN_14004cf30
  - FUN_14004d2b0
  - FUN_14004d360
  - FUN_14004d900
  - FUN_14004dc10
  - FUN_14004dcf0
  - FUN_14004dfc0
  - FUN_14004e250
  - FUN_14004e540
  - FUN_14004e640
  - FUN_14004eb60
  - FUN_14004ec40
  - FUN_14004ece0
  - FUN_14004ed30
  - FUN_140300fd0
  - FUN_1402f80c0
  - FUN_1402fb310
  - FUN_1402fb410
  - FUN_1402fb4e0
client_tables:
  - CharacterCreation.tbl
  - CharacterCreationArmorSet.tbl
  - Item2.tbl
  - Item2Type.tbl
  - ItemDisplay.tbl
  - ModelAttachment.tbl
  - ModelCamera.tbl
  - ModelSequence.tbl
  - World.tbl
---

# The screen-model stage

The login, realm-select, character-select and character-create screens have a 3D scene behind their windows. A
`Client.ScreenModelManager` (0x1d0 bytes, `FUN_14004d210`, `FUN_14004c8c0`), made with the PreGame UI (`0x14003dd2b`),
holds a map, a camera and *actors*, each a `Client.ScreenModelActor` (0x1450 bytes, `FUN_140048490`). The stock scripts
reach it as `PreGameLib.uScene` and build everything that is seen (§6). Read from the pseudocode and disassembly of
build 16042 (`[code]`), the models and tables (`[data]`) and the stock addons (`[lua]`).

Implemented in `crates/lua/src/stage.rs` (what the scripts ask for, the natives, the events),
`crates/client/src/stage.rs` (the data they name) and `crates/client/src/scene/stage.rs` (models, poses, drawing).

## 1. The manager

| Offset | |
|---|---|
| `+0x18`, `+0x20` | the actor whose model carries the camera, and the camera's `ModelCamera` id |
| `+0x24`, `+0x28`, `+0x2c` | field of view (radians), near and far plane; 65 degrees, 0.1 and 300 at first |
| `+0x30` | the view matrix; its inverse at `+0x70`, the projection at `+0xb0`, view × projection at `+0x130` |
| `+0x170`, `+0x188` | the `World.tbl` id and its scene |
| `+0x198` | the actors, a tree by the script's number |
| `+0x1b8` | `CharacterCreationArmorSet.tbl`'s rows, sorted by gear set and class |
| `+0x1c8`, `+0x1cc` | the number of the actor under the mouse, this frame and last |

| Native | |
|---|---|
| `SetMap(idWorld)` (`FUN_14004ec40` → `FUN_14004cf30`) | removes every actor, lets the last map go and loads this one |
| `SetMapTimeOfDay(nSeconds)` (`FUN_14004ed30`) | the map scene's vtable `+0x70`; nothing without a map |
| `SetCameraFoVNearFar(fDegrees, fNear, fFar)` (`FUN_14004eb60`) | |
| `SetCameraPosition(vecEye, vecAt, vecUp)` (`FUN_14004e640`) | the view matrix; lets an attached camera go. Defaults (0, 0, 3), the origin and (0, 1, 0) |
| `AddActorByFile(nNumber, strPath)` (`FUN_14004dfc0`) | an actor of a model file, `nil` when it does not open |
| `AddActorByRaceGenderClass(nNumber, idRace, idGender, idClass)` (`FUN_14004e250`) | an actor of a dressed body, a costume object as a unit's (`FUN_1401df340`); `nil` without one for the race. Of the class only whether it is 1, 10, 11 or 12 is kept (the display description's `+0x14`): **what that does was not read** |
| `GetActor(nNumber)` (`FUN_14004e540`) | |
| `RemoveAllActors()` (`FUN_14004ece0`) | and lets the camera go |

Both `Add` calls need a map and a number other than 0. An actor added under a number that is taken replaces the one
there, which is destroyed.

**The frame** (`FUN_14004d360`, before the windows' own, `0x14003e0e4`): the camera's actor is updated, then every actor
in the order of their numbers (§2); the camera is taken from the attached model (§3); then the mouse events (§5).

## 2. An actor

A Lua handle is a counted reference to a small object (`+0x08`) that points back at the actor, and is emptied as the
actor goes. Every method on an emptied handle does nothing and returns nothing; `__eq` (`FUN_140049fb0`) compares what
the handles point at.

A new actor stands at the origin and plays its default sequence, in a loop (`FUN_1400488d0`, `FUN_140048ce0`).

### 2.1 Place

| Native | |
|---|---|
| `SetPosition(fScale, vecPosition, vecRotation)` (`FUN_14004a040`) | lets its leader go. Scaled, turned about x, then y, then z by degrees, then moved. Without a position nothing happens |
| `FollowActor(actor, nPoint)` (`FUN_14004a520`) | `FUN_140049900` with its last argument 1 |
| `AttachToActor(actor, nPoint)` (`FUN_14004a620`) | the same with 0 |

`FUN_140049900` lets the old leader go and sets the actor's own transform (`+0x1350`) to the identity: with no actor
given it therefore stands at the origin.

- A **follower** (`+0x13d8`) takes the leader's attachment point as its transform every frame (`FUN_1400491b0`, the
  model instance's vtable `+0x378`), or the identity when the leader's model has no such point. While the leader has no
  model yet it stays where it is.
- One that is **attached** is hung on the leader's model instance once both are loaded (vtable `+0x380`,
  `FUN_1402fb4e0`), as an item is on a unit, and so also takes its render states and outline. Point 0 attaches nothing.

The actors are updated by number, so a follower is a frame behind a leader with a higher number (the selected
character, number 1, is behind the turntable, 10001, which is behind the pedestal, 10002).

**An attachment point is its bone's skinning matrix** (`FUN_1402fb310`: the instance's palette `+0x338`, which
`FUN_140300fd0` fills with pose × inverse bind and from which it goes back to the pose through the bone's bind,
`+0xd0`). A point's bone often has an identity bind, and then this is its pose; a body's weapon points do not all
([spell-animation.md](spell-animation.md) §4.2). One with no tracks has the identity as
its pose, and sits at its **inverse** bind `[data]`: the fifteen places of the creation's line-up on
`CharacterCreation_MainScene.m3`, and `Camera_RealmSelect_000.m3`'s point 78, whose inverse bind also scales the ship by
0.03.

`Remove()` (`FUN_14004b040`) and everything else that destroys an actor (`FUN_1400485e0`) has the actors that hang from
it let go first (`FUN_140049770`): each keeps its own transform multiplied by the point's. For one that was attached
that is where it was; a follower's own is already the point's, so it ends up at the point's applied twice. The camera is
let go if it was on this actor, and keeps the last view.

### 2.2 Sequences

`Animate(nSlot, idSequence, nClass, bLoop, bTellEnd, fSpeed, fStart)` (`FUN_14004a720` → `FUN_140049a80`), with 1, 150,
1, false, false, 1 and 0 for what is not given. An actor has four slots (0x18 bytes each from `+0x13f0`); a slot other
than 0 takes only a sequence the model has.

It plays through the model instance's play (vtable `+0x248`, `FUN_1402f80c0`, `spell-animation.md` §5), whose eight
parameters are:

| | |
|---|---|
| `[0]` | the sequence |
| `[1]` | the seed that picks its variant (the clock's fraction of a second; a random one when it is played again) |
| `[2]` | the speed. Below 0 it runs backwards, and from the end when it is to start at 0; within ±1e-5 it never ends |
| `[3]` | where it starts, ms: `floor((length − 1) × fStart)` for a positive `fStart` |
| `[4]` | `nClass`, the bone priority class |
| `[5]` | flags: 2, play it again though it is the one on top; at speed 0 also 1, no blend. (8 with 4: from a random place; 0x10: never ends; 0x20: from the seed's place in it; 0x80: plays itself again) |
| `[6]`, `[7]` | 0; the blend time, 0 for the sequence's own, shortened by the speed past 1 |

At its end (`FUN_140048710`, reason 0; never at speed 0):

- with `bLoop` it is played again from its start (its end, backwards), whatever the model's own loop flag;
- without, slot 0 goes to the actor's **default sequence** in a loop, and another slot is empty;
- with `bTellEnd` the sequence is noted (`+0x1404`), and the actor's next update fires
  **`AnimationFinished(actor, nSlot, idSequence)`**. By then the default sequence has begun.

`SetDefaultSequence(idSequence)` (`FUN_14004bc80`, 150 for 0) shows only once something gives way to it. For a figure it
is the one its weapon has for it (`FUN_140048880` → `FUN_1401db470`); a sequence a script names is played as it is.

A model that comes up after `Animate` begins the sequences then, from their start (`FUN_1400493b0`).

`IsDrawable()` (`FUN_14004b0a0`): the model, and for a figure its costume, is loaded.

### 2.3 What a figure wears

| Native | |
|---|---|
| `SetItemsByCreationId(id)` (`FUN_14004adb0`) | empties the item slots 1 to 20 (`FUN_140049cd0`), then puts on the up to 16 items of the `CharacterCreation.tbl` row: those with kind flag 0x400 and an equipped slot (`item-data.md`, `+0x154`, `+0x180`), each in its slot (`+0x17c`) with its display (`+0x184`) and no colours. A row that is not there changes nothing |
| `SetItemsByCreationGearSet(eGearSet, idClass)` (`FUN_14004aed0`) | the same with the 12 `ItemDisplay` ids of the `CharacterCreationArmorSet.tbl` row, each in the slot of its `item2TypeId` |
| `SetWeaponSheath(b)` (`FUN_14004b2b0`) | **true puts the weapon in the hand**: the costume's sheathed bits (vtable `+0xa8`, `+0xc44`) are cleared, and set for false |
| `IsWeaponEquipped()` (`FUN_14004bd20`) | whether slot 20 holds an item |
| `SetFaction(id)` (`FUN_14004b1d0`), `GetFaction`, `GetRace`, `GetGender` | `+0x131c`, `+0x1314`, `+0x1318`; the faction picks among the race's customization choices again |
| `CharacterScreenLib.ApplyCharacterToActor(nIndex, actor)` (`FUN_140027380`) | the roster character's visual and colours in each of the 72 slots, the costume it wears (the record's `+0x2cc` mask, items `+0x2d0`, dyes `+0x2ec`) over slots 1 to 6 and 20, and its bone values (`+0x308`, kept at the actor's `+0x1328`) |

All do nothing for an actor of a file. `SetBone`, `SetLook`, their getters and the slider codes are the customization's
and are not covered here.

## 3. The camera

`actor:AttachCamera(idCamera)` (`FUN_14004ad10`) looks through that camera of the actor's model from then on. Each frame
the model instance gives the view, the field of view and the clip planes (vtable `+0x428`, `FUN_1402fc550`,
ARCHITECTURE.md, "How the client places a model camera"), and in a viewport narrower than 16:9 the field of view is widened to keep the width.
Without an attached camera, or while its model loads, the view is the last one set and the field of view the script's,
not widened (`0x14004d63d`).

## 4. Points on the screen

`actor:GetAttachPointOnScreen(nPoint)` (`FUN_14004bdc0`) is a `Vector3` of pixels and depth, of the origin when the
model lacks the point. The clip coordinates are divided by |w|.

`Apollo.ActorFixedWindow` (`FUN_1400016d0`) hangs a window from an actor: `SetUnit(actor, nPoint)` (`FUN_140001470`,
point 1 when it names none), `GetUnit`, `SetNowhere` and `SetWorldLocation`. Each frame (`FUN_1400012e0` →
`FUN_140001070`) its anchor is the point on the screen, or the actor's own place when its model lacks the point or is
not drawn. With no actor, or one that is gone, it stays where it is. `IsOnScreen` (`FUN_1400013d0`) reads `+0x42d`,
which nothing read here sets.

## 5. The mouse

- As the scene is drawn (`FUN_14004d900`) a ray is cast from the mouse (`FUN_14004c4f0`, the map scene's `+0x1a8`); what
  it hits is the actor under the mouse if `SetMouseInteraction(true)` (`FUN_14004c020`, `+0x13d0`) was called on it.
  Windows over it do not matter to this.
- When that changes, the one left has its outline switched off and **`ActorMouseExit(actor)`** fires, then the new one
  has it switched on and **`ActorMouseEnter(actor)`** fires. The outline is that of `unit-highlight.md` §3, in the colour of
  `SetHighlightColor(color)` (`FUN_14004c0b0`).
- The left button's release, and its press as a double click, fire **`ActorClicked(actor, bDoubleClick)`**
  (`FUN_14004d2b0`: messages 0x202 and 0x203), unless a window took the message.

## 6. What the stock scripts build `[lua]`

All use map 1559 with a 50° camera from 0.1 to 512.

**Login.lua**, at 06:00: `Camera_Login.m3` (1) at the planet, with camera 6 and sequence 150 in a loop.

**RealmSelect.lua**, at a random time: `Camera_RealmSelect_000.m3` (1) at (−4133, 1899, −505) with camera 6, and one of the
two arkships (2) attached to its point 78. Choosing a realm plays 1109 on the ship once with its end told, and 1120 after it.

**Character.lua** (create and select), at 06:00:

| Number | Actor | |
|---|---|---|
| 10000 | `CharacterCreation_MainScene.m3` | at the origin; camera 7, and every place below is a point of it |
| 10002 | the pedestal | follows point 17 (select, customize, finalize), 69 (class, path) or 70 (experience, race) |
| 10001 | `..._CharacterRotation.m3` | the turntable: follows the pedestal's 17; sequence 1120 at speed 0, `fStart` the turn |
| 1 | the character | follows the turntable's 17 |
| 25 | its shadow | at (0, 50, 0), dressed alike, for the customization's portraits |
| 33 | `Rowsdower.m3` | on the turntable when the roster is empty |
| 10013, 10014 | the alarm lights | attached to 76 and 77; 1122 off, 1071 while deleting |
| 10015 to 10018 | the `CC_LIT_*` lights | models of lights alone; 1118, 1120 and 1122 are their states |
| 20001 to 20025 | the line-up, one of each race and sex | follow points 20 to 24, 68 and 129 to 137, or 70 when they are not shown |
| 20000 | `CharacterDelete_RED.m3` | attached to the character; its 150 played once, with its end told, ends a deletion |

Point 70, 321 m off, is where the scripts put what is not to be seen.

The camera's sequence is 150, or one per race and sex (and for humans faction, 7725 to 7739), at speed 0 with `fStart`
the slider from the body (0) to the face (1). The customization page runs it at speed 6 and −6 with its end told, and at the
end holds it at 1 or 0 again.

The line-up plays 7724 (Exile) or 7723 (Dominion), the shown character that too, 5612 on the customization page, and on
the class page the ready stance of its class with the weapon drawn.

## 7. Not read, and not built

- What the class passed to `AddActorByRaceGenderClass` changes. It is not the figure's class: that stays 0x17, none
  (character-customization.md, §1.2 and §3.3), and the scripts give `SetBySliderCodes` the class themselves.
- How closely the mouse's ray fits a model. Ours meets the triangles drawn of the figure, but for its weapon.
  **PROVISIONAL**
- Whether a model's effects that name geosets play when none of those is shown (`Rowsdower.m3`'s six name 61, which none
  of its submeshes has). Ours do not. **PROVISIONAL**
- The models' own lights (`CC_LIT_*`), which light nothing here: the figures keep the renderer's stand-in light.
- Ours places followers in the order they hang, without the client's frame of delay, and keeps the scripts' clip planes
  with an attached camera.
- Sequences in slots 1 to 3 end and are told, but are not shown. No stock script plays one.
- How bright the strobe of the login's second planet peaks beside the client's: its material states are drawn, the two were
  not compared. **PROVISIONAL**
- Maps other than 1559.
