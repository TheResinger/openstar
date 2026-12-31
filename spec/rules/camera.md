---
title: The Player's Camera in the World
status: derived
date: 2026-12-27
client_functions:
  - FUN_14036d040
  - FUN_140386280
  - FUN_14039eff0
  - FUN_1403a25c0
  - FUN_14045e9e0
  - FUN_1404d7830
  - FUN_1404da040
  - FUN_1404da150
  - FUN_1404daac0
  - FUN_1404dac20
  - FUN_1402f02e0
  - FUN_1402f80c0
  - FUN_1402fc550
  - FUN_1402fc8c0
  - FUN_1402fc900
  - FUN_1402fc940
  - FUN_1402fc980
  - FUN_14055a260
  - FUN_14055a370
  - FUN_14055a3f0
  - FUN_1405767d0
  - FUN_1405787d0
  - FUN_1405b5070
  - FUN_1405cfcb0
  - FUN_1405cfed0
  - FUN_1405cffa0
  - FUN_1405d0300
  - FUN_14062b8a0
  - FUN_14062b9f0
  - FUN_14062bf20
  - FUN_14062c2d0
  - FUN_140640ee0
  - FUN_140641350
  - FUN_14071b590
  - FUN_14071b970
tables:
  - VisualEffect.tbl
  - ModelSequence.tbl
  - GameFormula.tbl
related_opcodes: []
---

# The player's camera in the world

Read from the binary's decompilation, tagged `[code]`, and from its data, `[data]`. Section 5's focus and eye and
section 4's zoom steps have been compared with the running client, `[measured]`; the rest has not.
The world holds the camera at `world + 0x71a0`; offsets below are the camera's unless they name the world. "Half-life
`h`" means a gap keeps `2^(-dt / h)` of itself over a frame of `dt` seconds.

## 1. State

| Field | Meaning |
|---|---|
| `+0x10` / `+0x14` | Vertical field of view, wanted (`camera.fovY`) and shown |
| `+0x30` | Smoothing half-life, 0.1 s |
| `+0x34` / `+0x38` | Base yaw and pitch (up positive) |
| `+0x220` / `+0x224` | Look offset wanted: pitch, yaw |
| `+0x230` / `+0x234` | Look offset shown |
| `+0x210` / `+0x214` | Turning speed of the base from keys: pitch, yaw |
| `+0x240` / `+0x244` | The same for the offset |
| `+0x294` / `+0x298` | Focus height when the model gives none: wanted, shown |
| `+0x29c` | Distance asked for |
| `+0x2a0` | Distance shown |
| `+0x2f0` | Distance obstacles left |

- The view looks along base + offset, the pitch clamped to ±90° and the yaw wrapped. The base yaw is the figure's
  facing, so the offset is what free look adds. `[code]`
- **At the start** (`FUN_1405cfcb0`, `FUN_1405cfed0`): pitch −30°, all three distances 10 m, focus height 2.1 m, near
  plane 0.1 m. `[code]`

## 2. Turning (`FUN_140641350`, `FUN_14062c2d0`, `FUN_1405cffa0`)

- **Mouse.** A pixel turns `player.turningSpeedMouse / 256` radians of yaw and half of that of pitch. Up looks up,
  unless `camera.invertMouse`. `[code]`
- **MouseTurn** (action 32, mode `world + 0x7230` = 2). Every frame it is down, the offset shown is added to the base
  and cleared ("folded"), and the mouse turns the base: the figure turns with the view. It wins over MouseLook. `[code]`
- **MouseLook** (action 47, mode `world + 0x7234` = 1). The mouse turns the offset, wanted and shown at once: the
  figure stays as it is. `[code]`
- **Turn keys** (28, 29). `player.turningSpeedKeyboard * π / 2.2` rad/s, eased in and out with a half-life of
  0.05 s. The offset is folded first. Under MouseLook the base turns and the offset turns back as much, so the view
  stays. `[code]`
- **While MouseTurn is down** the turn keys strafe (`FUN_1404dac20`). `[code]`
- **MouseTurn and MouseLook together** move forward (`FUN_1404daac0`). `[code]`
- **Look keys.** CameraUp, CameraDown, CameraLeft and CameraRight (41 to 44) turn the offset, wanted and shown, at the
  turn keys' speed and with their ease, the pitch as fast as the yaw. `camera.invertMouse` swaps up and down. Nothing is
  folded for them, and the figure stays as it is. `[code]` `InputMap_Base.xml` binds no key to them. `[data]`
- The input manager captures the mouse while either is down (`FUN_1404d7830`). `[code]`

### 2.1 Automatic mouse mode (`world + 0x7330`, `FUN_14055a3f0`, `FUN_14055a260`)

With one of the `player.mouseLookWhile*` console variables on (all off by default; four of them are the mouse look
boxes of the Options screen) the mouse turns the figure with no button held.

- **What asks for it** (`+4`, worked out each frame by `FUN_14055a3f0`): `mouseLookWhileMoving` with the player's
  state 0x2, or that of what they ride; `mouseLookWhileIdle` without it; `mouseLookWhileCombat` with the player in
  combat (`unit + 0x2ac`). `[code]`
- **What holds it off** (`FUN_14055a260`), each by itself: the game's window not having the focus; a cinematic or
  another state over the world's (`world + 0x28` of 4); a pending placement of kind 4, 7 or 8 (`FUN_1403a1600`)
  without `mouseLookWhilePositionalAOESpell`; and without `mouseLookWhileUI`, a window that wants the mouse or
  `*0x140c659f0` set, which was not followed. `[code]`
- **A window wants the mouse** (`ui + 0xd00`, a set of windows) once `Invoke` opens one whose form has
  `InterruptControl` (`+0x290` bit 34; `FUN_1400ca060`) or a script calls `SetInterrupt` on it, until it closes, ends
  or `ClearInterrupt` is called. `Show` does neither. `[code]` 67 stock forms have the attribute: the bag, the vendor,
  the dialog and the like. `[data]`
- **ExplicitMouseLook** (118, Ctrl and the key left of 1) turns it off when it is on, and lets it be again on the next
  press (`+8` 2). **ExplicitMouseLookHold** (205, that key alone) holds it off while down (`+0xc` 2), until the focus
  goes or a window that wanted the mouse is gone. Neither turns it on. `[code][data]`
- **While it is on** the mouse is captured and turns the base as MouseTurn does, whatever button is down
  (`FUN_1404d7830`, `FUN_140641350`); both buttons do not run forward (`FUN_1404daac0`); the turn keys strafe, but for
  `mouseLookWhileIdle` without `mouseLookWhileMoving`, and without `mouseLookWhileCombat` in combat, where they turn
  (`FUN_1404dac20`, `FUN_14055a370`). The bindings are looked up with context bit 0x1000, a click on a unit targets
  it, and Interact prefers the target to what is near ([key-bindings.md](key-bindings.md) §6.10,
  [interaction.md](interaction.md) §2). `[code]`
- The bars' buttons show the keys of the mode while it is on ([action-bar-button.md](action-bar-button.md) §3.2).
- `player.mouseLookCrosshair` (on by default) is read by nothing in the binary but the console. `[code]`

## 3. The figure's facing (`FUN_1403a25c0`, `FUN_14062b9f0`)

- Moving or turning sets the figure's facing to the base yaw. When something else turned the figure, the difference
  goes to the offset, so the view does not jump. `[code]`
- **Setting off** (moving now, not last frame: `world + 0x7220`) without free look folds the offset, so the figure
  turns to where the camera looks. `[code]`
- **`camera.reorient`** (on by default, with `world + 0x722c`, 1 at the start): while moving or turning, and not in
  free look, the offset wanted fades by `2^(-6 dt)`, bringing the camera back behind the figure. `[code]`

## 4. Zoom (`FUN_1404da040`, `FUN_1404da150`)

- CameraIn (45) multiplies the distance asked for by 0.85; below 1 m it becomes 0, first person. CameraOut (46)
  multiplies it by 1.2, to at least 1 m and at most `camera.distanceMax`. `+0x2f0` moves by the same amount. `[code]`

## 5. Focus and eye (`FUN_14062b9f0`, `FUN_14062bf20`, `FUN_1405d0300`)

- **Focus.** Two points above the unit's position, near and far. A model gives their heights, times the unit's scale
  (`unit + 0x12c4`): `f32` tracks on the sequences' timeline in the `.m3` file's header, the near one's descriptor at
  `0x370` (the model's vtable `+0x440` asks whether it has one, `+0x448` reads it: `FUN_1402fc940`, `FUN_1402fc980`) and
  the far one's at `0x350` (`+0x430`, `+0x438`: `FUN_1402fc8c0`, `FUN_1402fc900`). The words before them (`0x368`,
  `0x348`) are the bones they were made from. A console variable each (`DAT_140c4e7e0`, `DAT_140c4e7a0`) lets them be
  read. Without the near track the near point is at `+0x298`; without the far one it is the near point. `[code]`
- Every player body has both tracks. At a stand: Granok male 2.733 m near and 2.245 m far, Human male 1.811 and 1.984,
  Aurin female 1.329 and 1.512; other sequences have other heights (a Granok's go up to 5.67 m and down to 0.03 m).
  `[data]` An earlier reading took the descriptors to be at `0x170` and `0x150` of the file, where there is nothing,
  and the player's focus to be 2.1 m.
- **Measured** (2026-12-27, a Granok male at a stand, size 1, field of view 120°, pitch −25°): the camera's near point
  (`+0x40`, and `+0x2c0`) is 2.7325 m and its far point (`+0x260`, `+0x2b0`) 2.2449 m above the feet at every distance.
  The point the eye is measured from (`+0x270`) is the near one at 6.14 m, 2.692 m up at 10 m, 2.556 m at 16.70 m and
  the far one at 32 m: the line below. The eye (`+0x20`) is `distance * 50 / 120` from it, to the millimetre. The
  wheel took the distance from 10 m to 6.1413 m in three steps, to 32 m, and from there to 16.7042 m in four and
  10.2585 m in seven (§4). `[measured]`
- The focus goes from the near point to the far one as the distance goes from 8 m to `camera.distanceMax`. `[code]`
- Both points are swept up from the middle of the model's bounds and stop at what is overhead. `[code]`
- **Eye.** `focus − look direction * distance shown * (50° / field of view shown)`. A wider view comes nearer. `[code]`

## 6. The distance shown (`FUN_1405d0300`)

With `D` asked for, `d` shown and `c` what obstacles left, each frame:

- `out = 1 − 2^(-dt / (D * 1.5 / 32))` and `zoom = 1 − 2^(-dt / (D * 0.1 / 32))`. `[code]`
- When `d` lies between `c` and `D`, either way round: `d += (D − d) * out`, then `c = d`. This is the slow way back
  after an obstacle. `[code]`
- Otherwise: `d += (c − d) * zoom + (D − c) * out`, at least 0.001 of it toward `c`. This is the quick zoom. `[code]`

## 7. Keeping out of the world (`FUN_1405d0300`)

- The camera is a sphere: its radius `r` is the distance to the near plane's corners. It is swept by physics
  controllers of the mover's kind (`world + 0x6fc8..0x6fd8`, made by `FUN_1407b6140`, swept by `FUN_1407bc6b0`), whose
  shape is given as a box, here `−r` to `r` each way, and is the ellipsoid in it (`FUN_1407b6330`). `[code]`
- As for the mover, a triangle whose back faces the sphere's centre is not met (`FUN_1407b6f20`), and a sweep that
  sets off into something it touches goes nowhere (`FUN_1407b80b0`), which brings the camera to its focus. `[code]`
- **What it is kept out of.** Its sweeps query the world with flags `0x4011`: the terrain, units, and the props'
  *drawn* triangles, not what a mover collides with (`0x4041`). A placed prop answers with 2 unless its placement has
  flag `0x20` (`FUN_140379200`, vtable `+0x110`): small plants have it and do not stop the camera. A model then gives
  the drawn triangles of its submeshes whose byte `+0x39` has bit 2 (`FUN_1402fd330`), and a structure those of its
  triangles with bit `0x04` (`FUN_1402d4550`). So a prop with no collision mesh still stops the camera. `[code]`
  `[data]` Illium's large layout models mark for it a hull of their own that is never drawn and is smaller than their
  walls (`PRP_Illium_Layout_CombatandHonor_002.m3`: 3,064 of 61,947 triangles), so the camera gets behind the walls,
  whose back faces are not drawn.
- **Normally** it is swept from last frame's eye to the new one. With nothing in the way the distance is left alone,
  so the camera may pass behind a tree. `[code]`
- **Measured.** When that sweep hits, it is swept from the focus out to `camera.distanceMax` instead. A hit nearer
  than `d` sets `d` and `c` to it. The same is done `[code]`
  - on the first frame, and the frame after a measured hit;
  - when the eye jumped by more than `√2 * camera.distanceMax`;
  - for 1 s after a measuring began;
  - when three rays from the last eye to the unit's feet, middle and top have all been blocked for 0.25 s.
- **Ground.** The eye is lifted to 0.8 m above the ground under it, as far as a sweep upward allows. The ground is what the
  scene finds straight below the eye (`CScene` vtable `+0x1b8`, `FUN_14036d040`, over `FUN_140386280`; flags `0x400000c1`):
  the terrain when the eye is not below it (`0x1403866ca`) and the quad is no hole, or a prop or structure that collides with a
  mover (`0x4041`), whichever is nearest. Terrain above the eye does not count, so in a room under the land the eye stays
  behind the figure; under a hill it is the sweeps that stop it. Closer than 4 m the
  clearance eases down, to `r` within 1 m: `r + (0.8 − r) / 2 * (sin(x) + 1)`, where
  `x` is `(d − 2) * π/4` from 2 m on and `(d − 1) * π/2 − π/2` below. `[code]`
- **Water** (`0x1405d1df0` on). Where the surface under or over the eye is above the ground there, the eye is kept `normal.y × r`
  off it, on the side it is on; with something in the way (flags `0x4011`) it goes to the other side. `[code]`
- The lift does not turn the view: the look direction stays that of the angles. `[code]`

## 8. Lean and shake

**The lean.** With `camera.lean` (on by default) the camera goes to the inside of a turn made at a run:

- **The unit's value** (`unit + 0x1328`, the end of `FUN_1405b5070`) is `clamp(−turn / 2π × m_z / run, −1, 1)`: `turn`
  how fast its facing turned since its last update (rad/s, left positive, so a turn to the left makes it negative; 0
  while `+0xf24` is set, which was not followed), `m_z` its move (`+0x1130`) ahead, `run` its land speed of gear 4
  (`FUN_1405b4780`, without what speeds or slows it). It goes there by `2^(−4 dt)`. Without a move (its square at most
  1e-10) it goes to 0 by `2^(−32 dt)`, in the water by `2^(−8 dt)`. A rider's is its vehicle's. `[code]`
- **The camera's** (`+0x2a4`) eases to that of the unit it is behind with §1's half-life, and is taken from the view
  matrix's x twice over (`0x1405d23e2`): the eye moves along the view's own right by twice the value, in metres, and
  the view does not turn or roll. `[code]`
- The turn keys at their usual speed and an unhurried run come to 0.23, so 0.45 m to the side.

**The camera's own model.** The world's camera holds two copies of `Art\Camera\Camera_Shake.m3` in a scene of their
own (`world + 0x71b0`; the models at `+0x71b8` and `+0x71c0`, `FUN_14062b8a0`), both standing (sequence 150) on
channel 0. Only the first is looked through by this camera and a cinematic's. `[code]` The model has one camera, id 2,
on a bone that its sequences move, with a field of view that some of them change; at rest the bone is at the origin
and the field of view is 50°. `[data]`

- **Each frame** with `camera.shake` (on by default, `0x1405d0ece`): `FUN_1402fc550` gives that camera's view matrix
  and its field of view. The field of view wanted (`+0x10`) is its times `camera.fovY / 50`, 0 to 180°, and eases like
  any (§5), so a wider one also brings the eye nearer. At the end the view is multiplied by the matrix: the eye moves
  by the bone's place in the view's own axes (x right, y up, z back), and the view turns with it. What the lean and
  this add to the eye is swept from where it was before and stops at a hit (flags `0x4011`, `0x1405d2790`). `[code]`
- **A cinematic's camera** has its eye moved the same way, and neither its direction nor its field of view changed
  (`0x1405d598b` to `0x1405d5eba`). `[code]`
- **Playing** is as on any model (`FUN_1402f80c0`, [spell-animation.md](spell-animation.md) §4). A sequence already
  playing on its channel is left alone; one that is over begins again. An ended one stays at its last key, and still
  counts. All have priority 0, so they share the bone and the field of view equally, the stand on channel 0 with them:
  one alone gives half of what its keys say, two a third each. `[code]`

What plays on it:

- **A hit on the player** (`FUN_14045e9e0`, [unit-highlight.md](unit-highlight.md) §4), whoever deals it, each time
  damage reaches them: `Cam_Shake_Wound` (7717), or `Cam_Shake_Wound_Intense` (7718) for one of full strength (6% of
  the maximum health), on channel 5 of the first model. There is no other test and no wait between two. `[code]` 7717
  throws the camera up to (0.03, 0.08, −0.08) m within 34 ms, to −0.06 m at 67 and is over at 200 ms of its 334; 7718
  is the same, 1.44 times as far. Both leave the direction and the field of view alone. `[data]`
- **A `VisualEffect` of `visualType` 2** (`FUN_1405787d0`, case 2, and `FUN_140578460` for a cast's →
  `FUN_1405767d0`), on both models. It is for the player's own unit and what that rides; with `data04` it is for a
  player from `data03` to `data04` metres away instead. It plays `modelSequenceIdTarget00` if the model has it (1244,
  `Cam_Shake_H`, it has not) on the first free channel of 1, 2, 3 and 6 to 9 (`FUN_14071b590`), and at its end, which
  its cast or its `duration` brings, the channel clears over 150 ms (`FUN_14071b970`). A duration of 0 is over on the
  next frame, so the sequence shows only as it fades. `[code]` 344 rows are of this type, and 4,836 spells have one.
  `[data]`
- With `data00` to `data02` the row changes the half-life of §1's `+0x30` while it lasts, on channel 4, where the one
  with the highest `modelSequencePriority` plays; so does one that finds no channel free. `[code]` No row has them.
  `[data]`
- **An evade dash** starts every `VisualEffect` of the group in `GameFormula` 508 (`FUN_14039eff0`): row 6306,
  `Cam_Dash_FWD` (5437), with no duration. `[code][data]` The sequence widens the view to 55° in 100 ms and back in
  600, and moves nothing; with the stand's share and the fade it comes to 1.6° at most, and eased to 0.7°. The roll
  out of a knockdown has no such effect.

## 9. What Openstar does (`crates/client/src/world_camera.rs`)

Sections 2 to 8 are built (the camera's own model in `camera_shake.rs`). The near and far heights are read for the
player's own figure, at the time of the sequence it plays; with them the eye is where the client's is at 10 m and at
32 m, but for where the figure stands (2026-12-27). **PROVISIONAL**:

- which of several blended sequences the client reads the heights at, and how it reads between two keys; a vehicle's
  or a creature's heights are not used (the player's own figure alone is followed);

- in automatic mouse mode no window hears the mouse's presses and wheel; a passenger does not move;
- an effect of type 2 on the vehicle the player rides does not play, nor one that finds its seven channels taken;
- the camera of a passenger does not lean with the vehicle;
- the sphere is sized for our near plane (0.25 m, the client's is 0.1) in a 16:9 window. So it can touch the wall a
  figure stands by, where the client's does not, and a thin sweep finds that wall instead of the rule for what it
  touches;
- it meets triangles from behind too, which the client's does not;
- the figure is hidden while the distance shown is below 1 m: how the client hides it in first person is not traced;
- the dead only look around;
- the cursor is hidden while either mouse action is down, and put back where it was as it strays.
