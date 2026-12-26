---
title: "Swimming: the player's controller in the water, how a swimmer's body lies, wading, and what is heard"
status: derived
date: 2026-12-26
client_functions:
  - FUN_1403a25c0
  - FUN_1407ba940
  - FUN_1407bb5f0
  - FUN_1407bb9c0
  - FUN_1405b5070
  - FUN_1405b82a0
  - FUN_1405b8bd0
  - FUN_14046cdc0
  - FUN_140468dfe
  - FUN_1401db470
  - FUN_1404d9f20
  - FUN_14039eff0
  - FUN_14039a040
  - FUN_140387910
  - FUN_140375590
  - FUN_140472700
  - FUN_140466490
  - FUN_1403da0b0
tables:
  - Creature2DisplayInfo.tbl
  - GameFormula.tbl
  - InputAction.tbl
  - ModelEventVisualJoin.tbl
  - ModelSequence.tbl
  - ModelSequenceByMode.tbl
  - Race.tbl
  - SoundContext.tbl
  - WaterSurfaceEffect.tbl
  - WorldWaterLayer.tbl
related_opcodes:
  - 0x0637
  - 0x0638
  - 0x092F
  - 0x0935
---

# Swimming

A unit swims while its movement mode (unit `+0x1088`, `SetMode`) is 1. The client decides that for the unit the player
moves, every frame, and tells the server; for any other unit it is told. The water itself, and how it is asked for, is
in [water.md](water.md) §7. `g` is the unit's gravity, 32 m/s² without properties
([key-bindings.md](key-bindings.md) §6.7). Of this only the look of a unit that floats without moving and
the breath bar beside it have been compared with the running client (a screenshot of 2026-12-23).

## 1. A unit's two heights

At a model's set-up (`0x140468fa0` to `0x14046904b`) a unit takes two heights from it, used at the unit's size
(`+0x12c4`): `[code]`

- the **middle**, `+0x570`: the model's vtable `+0x4D0`, the `.m3` header's float at `0x388`, at least 0.5 m;
- the **draught**, `+0x574`: vtable `+0x4D8`, the float at `0x38C`; for a race at most `Race.swimWaterDepth × 1.8`.

`[data]` No player body reaches its race's limit, so the model's number is what counts:

| Body | Middle, draught | Body | Middle, draught |
|---|---|---|---|
| Human M, F | 1.243, 1.526 / 1.254, 1.365 | Mechari M, F | 1.844, 2.374 / 1.712, 2.126 |
| Granok M, F | 1.621, 2.091 / 1.612, 1.612 | Mordesh M, F | 1.565, 1.565 / 1.688, 1.946 |
| Aurin M, F | 0.897, 1.149 / 1.015, 1.177 | Chua | 0.819, 0.819 |
| Draken M, F | 1.444, 1.563 / 1.398, 1.398 | | |

## 2. In and out (`0x1403a5930` to `0x1403a5a43`)

After the frame's step the controller asks the scene, from the unit's middle, for the ground and the water's surface
(mask `0xA0041`), and picks the mode: `[code]`

    3 (fly)   driving a vehicle of the flying kinds (FUN_14039e130)
    0         on one that rides over water (FUN_14047bf60)
    0         jumping, still rising, and less than half a jump's air time since the jump
    1 (swim)  surface > feet  and  surface − ground > draught
    1         a move is held  and  surface > feet + middle
    0         otherwise

"A move is held" is the frame's own move, not whether it swam before (`r12d`, stored to `world + 0x7220`). So a standing unit
wades until the water is over its draught, and one that walks starts to swim when it is in to its middle and stands
again when it stops there. A mount that does not ride over water swims like its rider would. Out of mode 1 a jump asked for is
dropped (`world + 0x75d8`).

**State bits** ([locomotion.md](locomotion.md) §3.1): `0x80` in modes 1 and 3, which leaves out `0x100`, `0x4`, `0x8`, `0x10` and
`0x20`; `0x200` in any mode while the feet are under the surface; `0x1` and `0x2` as on land. `[code]`

## 3. The move

- **Direction.** The keys' move is turned by the camera's base yaw, and, in state `0x80`, by its base **pitch** (`camera + 0x38`;
  the pitch the walk to a unit asks for, `world + 0x70e4`, if there is one). Free look is an offset on the base, so it does
  not steer ([camera.md](camera.md) §1). `[code]`
- **Up and down.** In modes 1 and 3 the jump key (`DAT_140c89a90`, set and cleared by action 36's handler `FUN_1404d9f20`) adds 1
  to the move's height, and action 150 (`MoveDown`, polled) takes 1 off. `[code]` No shipped input map binds `MoveDown`
  `[data]`, so a player dives by looking down.
- The move is cut to a length of 1 and given the gear's speed for mode 1 ([locomotion.md](locomotion.md) §4.1): a player's 6 m/s,
  2.25 walking, 3 backwards, times `prop[100]`. The sprint's own factor (`GameFormula` 1072) is left out, and an evade dash does
  not start (`FUN_14039eff0` wants mode 0 and state `0x100`). `[code]`

Then the water has its say, with `top = feet + draught` (`0x1403a4c97` to `0x1403a500b`): `[code]`

1. **Skimming.** A move down, with the surface less than three middles over the feet, that is no steeper than 45°, becomes one
   along the surface: 0.995 of its speed across and 0.1 up.
2. **The surface.** With no jump asked for, a move up that would bring `top` over the surface climbs `surface − top` (at least
   0) and has the rest of its speed across.
3. **A fall.** With `fall` from §4, the climb is at most `g / (10 × fall)`.
4. A climb of less than 0.25 m/s either way is none.

**Leaping out** (`0x1403a4e7e` to `0x1403a4f68`): with a jump asked for, the surface less than two middles over the feet and a
vertical speed not below 0, the unit gets the jump's launch speed on top of its own, and is in the air: mode 0, state `0x40`. The
flag stays set while the key is held, so holding it from the deep rises, and leaps once near the surface. It is refused, as on land,
for half an air time after the last jump. `[code]`

## 4. What bears it up (`0x1403a4f7c` to `0x1403a5116`)

`fall` is how much of a waterfall the sheet is: 0 where `1 − normal.y < 0.1` or the current is under 1 m/s, else
`min(1, 2 (1 − normal.y))`. The controller is given an acceleration and a control value `c`: `[code]`

    c = 3                                                                 (console variable 0x140c448d0)
    surface − 1 < top < surface:  deep = surface − top:  up  g × 0.5 × deep × (1 − fall),   c += 7 × deep
    top > surface:                down g × min(1, (top − surface) / draught) × (1 − fall)
    always:                       down g × fall

So a body floats with the surface at its draught, is drawn there from up to a metre below, and stays where it is deeper down.
`[code]`

**The step** (`FUN_1407ba940` with `+0xa0` set, `FUN_1407bb5f0`): `a = (move + current − v) × min(c, 10) + the above`. The controller's
push along the pull (1.33 times the speed across) counts here too for the first half second that nothing it touches is in its
way. The step moves by `v + 0.05 a` and slides along what it meets, without steps up. It clears "jumping" and "double jumped".
`[code]`

**The current** is 0.75 (console variable `0x140c44ca0`) of the water's own ([water.md](water.md) §7).

## 5. Wading (`0x1403a51fa` to `0x1403a526f`)

A unit in mode 0 whose feet are under water, on foot or in the air, but not on what rides over it nor in the frame it jumps, has
with `share = clamp((surface − feet) / draught, 0, 1)`: gravity × `(1 − share)`, the drag from 0.25 to 3 by `share`, and the current
× `share` as the speed the drag draws to. Less weight is less grip ([key-bindings.md](key-bindings.md) §6.7): deep in, a
runner is slowed. `[code]`

## 6. The body (`FUN_1405b5070`)

- **Along the move.** In state `0x80` the body is turned onto the move itself, yaw and pitch, instead of the strafes of land. Backing
  (more than 120° from the facing) it keeps its head ahead, yaw plus π and the pitch negated. A move straight up or down pitches it
  ±90°. Slower than the walk's speed (at least 1 m/s) it pitches in proportion. Standing it is level, and the yaw held as on land
  ([locomotion.md](locomotion.md) §5.2) but turned back without a shuffle. `[code]`
- **Laid down.** While it moves ahead in mode 1 or 3 on a sequence whose M3 flags have `0x10` (`+0x1384`), the whole figure is
  also turned a quarter down on its front (`+0x130c`). `[code]` `[data]` The players' `Default_Swim_Run` (161) and its like are made
  upright and have it; 162 and 163 have not.
- Yaw, pitch and this ease by `exp(−8 ln2 dt)`, a quarter of land's rate, and turn round the **middle**. `[code]`
- **Off the bottom.** A swimmer is shown at least 1 m above the ground (`+0x1324`): up at once, down eased at the same rate. This is the
  `+1.0 m` of [locomotion.md](locomotion.md) §3.2: a least height, not an offset. `[code]`
- **Sequences.** `ModelSequenceByMode.modelSequenceIdSwim` first, then the seat's and the weapon's (`FUN_1401db470`): stand
  150 → 163, run 152 → 161, walk 153 → 1143, back 154 → 162, ready 151 → 1141, combat runs → 7701. `[table]` There are neither
  starts and stops nor landings (state `0x80`). `[code]`

## 7. What is told and what the server says

0x0637's batch is the one of land with the state and `SetMode` 1; the move and the velocity have their height, while the rotation
has the yaw alone (`0x1403a61e8`). Other clients work the body's pitch out of the move. `[code]`

**Breath** is the server's: stat 19 of 0x0935 is stored at unit `+0x44` and fires `BreathChanged(breath, 100)` for the
player (`FUN_140466490`); 0x092F with flag `0x200` fires `Breath_FlashEvent(health / most)`. The client measures none itself. `[code]`

**Mounting** in water: with state `0x200`, on foot, and the surface more than `GameFormula` 1173 (1 m) over the feet,
`FUN_14039a040` refuses a spell with an effect of type 36 as `Spell4CastResult` 0x117. `[code]`
The client sends no 0x01AF for a mount that swims: what makes it send one at the end of `FUN_1403a25c0` (`0x1403a6360`, controller
`+0xd4`) is a mount wedged between what it touches, not the water. `[code]`

## 8. What is heard and seen (`FUN_1405b82a0`)

A unit is **in** the water with state `0x200` and the surface over its feet by more than half its middle (`+0x57c`). As that
changes `SoundContext` 0xa2 (`Play_UnitEnterWater`) or 0xa3 (`Play_UnitExitWater`) is posted on it, with parameter 0xa4 or 0xa5
at `clamp((|v.y| − 1) / 14, 0, 1)`. `[code]` `[data]` The first is a switch that follows its parameter (`Init.bnk`'s `STMG`): a small,
a middling (from 0.27) and a big splash (from 0.81). Steps by depth are in [audio.md](audio.md) §8.5.

**Wakes** (`FUN_1405b8bd0`): each unit makes at most one `WaterSurfaceEffect` per `emissionDelay` ms (`+0x578`), and only where
`feet + 2 middles + 0.5 > surface`. Which: `[code]`

| Row | When |
|---|---|
| 1 | in the water, slower than 1 m/s |
| 6 | swimming |
| 3, 5 | walking, running, the water deeper than half its middle |
| 2, 4 | at a step of its sequence over ground under water, running 4 |
| 7, 8 | going in, coming out, with the strength above |

A row names two `WorldWaterWake`s: pictures of normals laid on the surface, growing and fading, turned to the way the unit goes.
What rides over water has its own four rows (`UnitVehicle`, `FUN_14047d3d0` and on).

## 9. In Openstar

`openstar_rules::swim` has §2 to §6 and the depths of steps, `client/src/play/swim.rs` the player, `entities.rs` the others,
`water.rs` the current. Built: §1 to §8 but for the wakes and the refused mount. What differs:

- The step is cut into pieces of at most 1/60 s. The client takes one a frame.
- Other units pitch in mode 1 alone, not whenever state `0x80` says so: what flies stays level. **PROVISIONAL**
- A slide down steep ground does not know that it is under water. **PROVISIONAL**
- The ground is looked for down to 200 m, and water over more is deep. The client gives the step up where it finds none.
