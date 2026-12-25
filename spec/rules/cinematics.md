---
title: Scripted Cinematics (the scenes the server lays out and the client plays in the world)
status: partial
date: 2026-12-25
client_functions:
  - FUN_1400c3230
  - FUN_1400f9c30
  - FUN_1401b1ee0
  - FUN_1403e9aa0
  - FUN_1403ea100
  - FUN_1403ebfa0
  - FUN_140459330
  - FUN_140466ec0
  - FUN_140467990
  - FUN_140476a20
  - FUN_140477460
  - FUN_1404d7a10
  - FUN_1404d8a90
  - FUN_14049c7b0
  - FUN_14050a350
  - FUN_14050bd70
  - FUN_14053b5c0
  - FUN_14053b6f0
  - FUN_14053b770
  - FUN_14053b920
  - FUN_14053b9c0
  - FUN_1405cae70
  - FUN_1405caf20
  - FUN_1405cb6b0
  - FUN_1405cc090
  - FUN_1405cc9a0
  - FUN_1405cca00
  - FUN_1405ccb20
  - FUN_1405ccde0
  - FUN_1405ccee0
  - FUN_1405ccf20
  - FUN_1405cd070
  - FUN_1405cd160
  - FUN_1405cd200
  - FUN_1405cd990
  - FUN_1405cdaf0
  - FUN_1405ce1b0
  - FUN_1405ce360
  - FUN_1405ce500
  - FUN_1405ce730
  - FUN_1405cecb0
  - FUN_1405cf290
  - FUN_1405cf640
  - FUN_1405d2cc0
  - FUN_1405d31f0
  - FUN_1405d3270
  - FUN_1405d3310
  - FUN_1405d3380
  - FUN_1405d3700
  - FUN_1405d3870
  - FUN_1405d49d0
  - FUN_1405d5190
  - FUN_140613a00
  - FUN_14062ba63
  - FUN_14062cc70
  - FUN_14062cd90
  - FUN_14062cf20
  - FUN_14062d0f0
  - FUN_140633380
  - FUN_1407a2ed0
  - FUN_1407a2f70
  - FUN_1407a3400
  - FUN_1407a37c0
  - FUN_1407a4700
  - FUN_1407a4ce0
  - FUN_1407a5460
client_tables:
  - Cinematic.tbl
  - CinematicRace.tbl
  - Creature2.tbl
  - GameFormula.tbl
  - LocalizedText.tbl
  - Prerequisite.tbl
  - SoundContext.tbl
  - SoundZoneKit.tbl
  - Spline2.tbl
  - Spline2Node.tbl
  - VisualEffect.tbl
  - WorldSky.tbl
---

# Scripted Cinematics

A cinematic is not a movie ([movies.md](movies.md)) but a list of commands with times that the server sends and the
client carries out in the world: units made for it, the camera, effects, texts, sound and fades. The landing a new
Veteran sees on first entering Nexus is one. Read from the disassembly of build 16042 (`[code]`) and its tables
(`[table]`), and from what the test server sends (`[live]`, 2026-12-25). Openstar: `openstar_rules::cinematic` (the
director), `openstar_rules::spline`, `crates/client/src/play/cutscene.rs`, `openstar_lua::cinematic`.

Only the Novice opening was compared with the running client (its pictures of 2026-12-24).

The messages' layouts are in `spec/protocol/0x0210-*.md` to `0x0232-*.md`. Two objects hold a cinematic: the **director**
`D` (`world + 0x7198`) and, while there is one, the **scripted camera** `C` (`world + 0x71a8`; the game's own is
`world + 0x71a0`).

## 1. The director `[code]`

| offset | what |
|---|---|
| `D + 0x0c` | the skip mode (§3) |
| `D + 0x10` | its length, ms; 0 lasts until it is ended |
| `D + 0x14` | its `Cinematic.tbl` id, used only for `CinematicRace.tbl` (§4) |
| `D + 0x18` | when it started, 0 while it has not |
| `D + 0x1c`, `+0x20` | a hold before the start (0x0222) runs; it waits for the world |
| `D + 0x24`, `+0x28` | 0x0210 has come and something is waited for |
| `D + 0x2c`, `+0x30` | the units, and the players, are hidden |
| `D + 0x34` | the units' models are quiet |
| `D + 0x50` | the player keeps their keys (0x0219) |
| `D + 0x54` | what is added to the times that arrive (0x0226) |
| `D + 0x78` | 0 from the acceptance to the end, else 1 |
| `D + 0x88` | the commands, by time and then as they came |

1. **Begin**, 0x0232 with flag 1 (`FUN_1405cd990`): what the last one left is cleared, a camera still there let go. With
   flag 4 the client accepts at once: 0x0720 `{0, 0}`. Without it the event `CinematicsNotify` asks the player (§8).
2. **Commands** arrive with times counted from the start (`FUN_1405ccf20`). Once it has started, what is due runs at once.
3. **Hold**, 0x0222 (`FUN_1405cdaf0`): the commands of time 0 that are there are put aside, the picture fades to black
   (2) or white (3), and after the fade and the hold they run under the cover. While the world loads, the cover is there at
   once instead, and the loading screen goes (`world + 0x7b48 |= 0x40`, `0x1405cc6eb`).
4. **Ready**, 0x0210: it starts as soon as no hold runs, no actor waits for its model and no sound is loading; else each
   tick asks again (`0x1405cc7ca..0x1405cc87b`), then also for each actor's `vtable + 0x168`. The loading screen stays
   while it waits (`0x1405cc773..0x1405cc7c3`).
5. **Start** (`FUN_1405cca00`): the cover goes over the hold's third time, the clock runs, the length is timed.
6. **End** (`FUN_1405ce500`): at the time 0x0232 without flag 1 gave, when the length is over, or by Escape. The commands
   left are dropped. If no camera was made yet but one was to come, the server is told of it all the same: 0x0720
   `{2, f}`, `{4, f}` if it was to wait, `{3, f}`. A camera that is there goes its way out (§5). Then the stage is cleared
   (`FUN_1405ccb20`: the actors, effects, missiles, full screen effects, the voice and the text), at once, or, by Escape,
   once the camera is through its fade. Last 0x0720 `{1, 0}`.

Openstar starts it only when the world around has loaded, as the real client's 0x00F2 goes out then and ours at once, and
waits up to 15 s for the actors' models. It takes up a hold under the loading screen, too.

## 2. The commands `[code]`

`FUN_1405cd200` runs them by kind:

| kind | message | what |
|---:|---|---|
| 0 | 0x0232 | the end |
| 1 | 0x022E | the bars (§7) |
| 2 | 0x0229 | the event `StoryPanelDialog_Hide` |
| 3, 4 | 0x0218 | make the camera, let it go (§5) |
| 5, 6, 7, 0xc | 0x0214, 0x0217, 0x0215, 0x0213 | where the camera will be |
| 8, 9, 0xa | 0x0214, 0x0217, 0x0215 | what it will look at |
| 0xb | 0x0216 | go over to those |
| 0xd, 0xe | 0x021A, 0x0223 | a full screen effect and its end |
| 0xf, 0x11 | 0x021C, 0x0225 | a visual effect and its end (§6) |
| 0x10, 0x1d | 0x021B, 0x0224 | a missile and its end |
| 0x12, 0x13 | 0x0228, 0x021D | an actor and its removal (§4) |
| 0x14, 0x15, 0x16 | 0x0230, 0x022F, 0x0231 | turn a unit, send it along a path, its mode |
| 0x17 | 0x0221 | the game camera's yaw and pitch |
| 0x18 | 0x0220 | hide and show units (§4) |
| 0x19 | 0x0212 | the place the world is kept loaded around |
| 0x1a, 0x1b | 0x0211, 0x021E | hang an actor on a unit, let it go |
| 0x1c | 0x022B | the units' models are quiet |
| 0x1e | 0x022A | a text and its voice (§7) |
| 0x1f | 0x0219 | the player keeps their keys |
| 0x20 | 0x0226 | the times to come count from now |
| 0x21 | 0x0227 | the render passes that are on |
| 0x22 | - | load a sound, a second before its command |

### 2.1 The render passes `[code]`

0x0227's bits each stand for a bit of the scene's settings (`FUN_1405cee40`; `scene + 0x80`), which the scene's drawing
(`0x14035fff4` to `0x140360e60`) goes by. Those found:

| wire bit | scene bit | what |
|---:|---|---|
| 0 | 0x4 | the land (`FUN_1403613f0`, `FUN_140361a10`) |
| 1 | 0x8 | the land past the view distance (`FUN_140362750`) |
| 2 | 0x10 | the water (`FUN_1403638c0`) |
| 3 | 0x20 | the placed props (`0x1403645de`) |
| 6 | 0x100 | the telegraphs (`FUN_140366270`) |
| 9 | 0x1000 | the structures (`FUN_1402c89c0`) |
| 11 | 0x4000 | the clutter (`FUN_1403621e0`), which needs the land's, too |
| 13 | 0x10000 | the fog by distance ([fog.md](fog.md) §1) |

The Novice opening turns off 0, 1, 2, 3, 6, 9 and 11 until 32.5 s: its stage stands in the middle of the island. Units are drawn
all the same, and so is the sky with the fog over it, which hides all of `WorldSky` 1025's planets and belts but its colour.

## 3. The player meanwhile `[code]`

- **Keys** (`FUN_1405ccde0`, asked by `FUN_1404d7a10`): with a scripted camera, or while a black or white cover before the
  start is there, every action but Escape (7) does nothing, unless `D + 0x50` is set. The figure does not move
  (`FUN_1403a25c0`).
- **Escape** (`FUN_1404d8a90`) is the cinematic's while one runs: with skip mode 1 it lets the camera go, if there is one,
  with 2 it ends the whole, with 0 nothing.
- **The mouse** is over no unit while the bars are on (`0x1403e9e80`), and the cursor does not show (`FUN_1403ebfa0`).

## 4. Actors `[code]`

An actor (`FUN_1405caf20`) is an ordinary unit that only this client has. Its id has the top bits `01`
(`id & 0xc0000000 == 0x40000000`), and that is all the client tells an actor by: what 0x0220, 0x0211 and the model's
opacity do goes by the bits, whoever made the unit.

- Without flag 1 it is a creature, its display and outfit drawn from the `Creature2` row's groups. With it, it looks like
  the player: race, sex, class, gear, colours and face.
- `CinematicRace.tbl` names a model by cinematic, race and sex for an actor without a creature's model
  (`FUN_140466ec0`), such as the figures waking up on the arkship.
- **Mode** 3 leaves it where it is put; 0 to 2 stand it on the ground or the water (`FUN_1405cb6b0`).
- It is turned by 0x0230. The great ones are whole scenes: a model made around one origin whose sequence moves it through
  the world, put at that origin and turned by π, which leaves the model as it was made. Culling it by the box of its rest
  pose would lose it.
- **Hung on a unit** (0x0211, `FUN_140459330`) its model takes the place and the turn of the `ModelAttachment`, with none
  of its own. Another point of the same unit is passed over.
- **Hidden** (`0x140459ad6..0x140459b69`): an actor by its own flag. Any other unit only while the scripted camera is the
  one seen through (`C + 0x2b8`): when its kind is hidden (the players' flag for kind 0x14) and it is not among those kept
  (`D + 0xa0`), or when it was hidden by itself under this camera. 0x0220 for unit 0 sets the players' flag whatever
  `players_only` says, and without that the others' as well. The player's own unit is also hidden unless
  `world + 0x674c & world + 0x6750` is not 0, which is not followed here.
- Flags 2 and 4: it does not fade in, and does not fade out (`GameFormula` 485); 8: its weapon is drawn.

## 5. The camera `[code]`

`FUN_14062cd90` makes it with the game camera's view, keeps how it will go (`C + 0x2ac`, `+0x2d4..0x2e0`: the
message that ends it says nothing) and tells the server 0x0720 `{2, flags & 8}`.

**Tracks.** The eye and what it looks at each have one (`FUN_1405d49d0`). They are set for later and taken up together by
0x0216:

| track | eye | subject |
|---|---|---|
| 0 | a point moving by so much a second | the same |
| 1 | a unit: its model's camera height above its place, or its middle (`unit + 0x1230`) | the unit's middle |
| 2 | along a `Spline2` (below), with its field of view; with the flag, looking where the path says: along −z of its quaternion, +y up | its place |
| 3 | a camera inside a unit's model with its field of view (`attach_mode` 0; placed by its bone's skinning matrix, as `FUN_1402fc550` does), or one of its attachment points at 50°; with the flag it looks as that does | - |

Otherwise it looks from the eye to the subject with the world's up. Tracks 0 and 1, and a field of view of 0, take the
game's (`camera.fovY`). A unit or path that is not there leaves the view as it was.

**Going over** (`FUN_1405d3870`), by `transition_type`: 0 at once; 1 from the view as it is now to the tracks as they
move, over `duration`, by `0.5 - 0.5 cos(π t)`, the turn on the shortest way; 2 and 3 through black and white: out, held,
and at the darkest the tracks change and the cover goes (`FUN_1405d3380`).

Before it goes over, unless a place is pinned (0x0212), it tells the server what it will look at (`FUN_1405d3700`): the
eye's path if that says where to look, else the subject: a point 0x071D, a unit 0x071F, a path 0x071E.

**The way out** (`FUN_14062cf20`): with kind 0 it is gone at once, the bars slide away and any cover goes over 500 ms. With
1 it moves back to the game's camera, the bars going at once. With 2 and 3 it fades; with flag 4 it waits at the darkest,
telling 0x0720 `{4, 0}`, for 0x021F; then the game's camera is seen and bars and cover go together. Gone, it tells
0x0720 `{3, 0}`. As it stops being seen through, the effects marked for it end (`FUN_1405cc9a0`).

**Being moved elsewhere** (0x022D, 0x022C): the client covers the picture, or uses the camera's own cover if it waits
there, tells 0x0721 once it is covered, and uncovers it when the server says the player is there. `GameFormula` 561's
`dataint0` (1000 ms) times both.

**Paths** (`Spline2.tbl`, `Spline2Node.tbl`; `FUN_140633380`, `FUN_1407a4700`, `FUN_1407a4ce0`, `FUN_1407a37c0`):

- The nodes go by `ordinal`. The first and the last only shape the ends; a path needs four.
- `frameTime` is when a node is reached, seconds from the start; `delay` is added to all after it. The camera's speed
  scale multiplies the clock.
- `splineType` 0 goes straight. Any other is a cubic Hermite curve: with the sides `a` before and `b` after a node, the
  tangent's direction is `a |b|² + b |a|²`, as long as `a` coming in and as `b` going out (`b` and `a` themselves where one
  is shorter than 1 cm).
- Between two nodes it goes evenly along the curve's length, whatever the curve's parameter does.
- The quaternion is the two nodes' slerp; `fovy` (radians) a Catmull-Rom curve through the nodes', straight for type 0.
- The mode says how it repeats (table in [0x0215](../protocol/0x0215-CinematicCameraSpline.md)). Turned round, a
  quaternion `(x, y, z, w)` becomes `(-z, w, x, -y)`.

## 6. Effects `[code]` `[table]`

0x021C starts a `VisualEffect` row by itself, on a unit or at a place, until 0x0225, its own end, or the cinematic's. The
types the captured cinematics use:

| `visualType` | what | example |
|---:|---|---|
| 0 | the unit plays `modelSequenceIdTarget00..02` | 11096: 5645 `Cinematic_Misc_01`, the whole of the Aurins' ship's flight |
| 3 | the sky `data00` (a `f32` holding a `WorldSky` id) over the world's | 30667: 538 |
| 5 | a model at an attachment point | 24490, a hologram's light |
| 7 | only sounds | 24612 |
| 8 | the music and ambience of `soundZoneKitId` over the zone's | 24610: 563 |

`data01` of type 3 is 0 or 500, read here as its fade and not used (**PROVISIONAL**). A row's `prerequisiteId` is asked
of its unit: 3977, on most of the sounds, is type 63, that the unit is the local player (`FUN_14049c7b0`).

## 7. Over the picture `[code]`

`FUN_1403e9aa0` draws the interface with the opacity `1 - s`, `s` being how far the bars are in (`0x1403e9fe1`), then
`FUN_1403ea100` in this order:

1. **The cover** (`world + 0x7400`: 1 coming, 2 there, 3 going; colour `+0x7460`, alpha `+0x7408`), over the whole
   picture. Its alpha goes evenly.
2. **The bars**, black: wider than 16:9 at the sides, `(w - 16/9 h) / 2` each, else at the top and the bottom,
   `(h - 9/16 w) / 2`. The wider kind is at least 5 % of the width, or 8 % of the height: at 16:9 there are bars of 8 %.
   They are `s` as wide while they slide, over 500 ms (`world + 0x747c`), but whole under a cover, and not drawn while a
   cover comes or goes over bars that are not all in.
3. **The text** (`world + 0x7488`) at the bottom, in the middle, 10 pixels up, in the font `Subtitle`, while the bars are on
   and `draw.subtitles` is, or the message forces it.
4. **"Press ESC to Skip"** (`LocalizedText` 0xb807c) at the top right, 10 pixels in, in the same font, while the bars are on,
   the cinematic has started and Escape would do something. A console variable (`0x140c45d90`, not named here) can hide it.

With bars at the top and the bottom the field of view widens to make up for them (`FUN_1405d2cc0`): the tangent of its half
is multiplied by `h / (h - 2 bar)`.

A text (`FUN_1405cecb0`) is a `LocalizedText` with the player as its argument. Its `soundEventId` is its voice
(`soundEventIdFemale` in the languages that have one, for a client set so), which the next one replaces and an empty text
leaves.

**Sound** (`FUN_1406139c0`): unless the player keeps their keys, the events of `SoundContext` 0x85 and 0x86
(`Play_Cinematic_Started`, `_Stopped`) are posted as a cinematic is accepted and over, and 0x87 and 0x88
(`Play_CinematicCamera_Started`, `_Stopped`) as the scripted camera comes and goes. Under one, everything is heard from it
(`0x140613b13`).

## 8. The addons `[lua]` `[code]`

Of the stock addons only `Cinematics` has to do with them. It hears `CinematicsNotify(strMessage, nParam)`, raised with
"There is a cinematic view beginning." and 0, and shows a window with Play and Cancel, which call the globals
`Cinematics_Play` (accepts: 0x0720 `{0, 0}`) and `Cinematics_Cancel` (tells the server nothing). It also hears
`CinematicsCancel`, which the client raises nowhere. No stock addon draws the bars or the texts.
`GameLib.UIStartCinematics`, `UIExitCinematics`, `WhiteOutFadeIn` and `WhiteOutFadeOut` bring and take the bars and a
white cover; no stock addon calls them.

## 9. What the test server sends `[live]`

As a new character first enters the world. All begin with flags 7 and skip mode 2.

| start | world | id | length | scene |
|---|---:|---:|---:|---|
| Veteran, Aurin | 990 | 35 | 15.3 s | the ship (creature 48242) seen from above, paths 10822 and 10823, then landing; a Raptaruk (35851); the player's double hangs in the ship (point 23) |
| Veteran, Human, Granok | 426 | 35 | 11 s | a drop pod (13562) falls and opens; path 3997 |
| Veteran, Cassian, Mechari | 1387 | 28 | 34 s | two ships fly in (50441, 50442), filmed by cameras 7 to 9 of a model that is nothing else (50444); the player's double stands in the hold |
| Veteran, Draken, Chua | 870 | 35 | 18.5 s | only texts, a sound and the path 72364, which `Spline2.tbl` does not have |
| Novice, Human | 3460 | 0 | 50 s | Dorian Walker's introduction (73425 to 73446), two cameras and a white fade, skies and render passes changed |

The Aurins' zone also has an ordinary unit of creature 48242 where the ship lands. This server numbers its units
`0x4000....`, so the client takes them for actors and 0x0220 does not hide them: two ships are seen until the one that
flies has come down into the other.

## 10. Not known

- The render passes of 0x0227 not named in §2.1.
- What the sphere of 0x0228's `height_offset` is for, and the prop its last two fields name.
- `world + 0x674c` and `+0x6750` (§4).
- How a sky of an effect comes in and goes, and the layer of its music among the others.
