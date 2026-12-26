---
title: The Player's Camera in the World
status: derived
date: 2026-12-21
client_functions:
  - FUN_14036d040
  - FUN_140386280
  - FUN_1403a25c0
  - FUN_1404d7830
  - FUN_1404da040
  - FUN_1404da150
  - FUN_1404daac0
  - FUN_1404dac20
  - FUN_1405cfcb0
  - FUN_1405cfed0
  - FUN_1405cffa0
  - FUN_1405d0300
  - FUN_14062b9f0
  - FUN_14062bf20
  - FUN_14062c2d0
  - FUN_140641350
tables: []
related_opcodes: []
---

# The player's camera in the world

Read from the binary's decompilation, tagged `[code]`. Nothing here has been compared with the running client yet.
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
- Actions 41 to 44 turn the offset by keys, at the turn keys' speed: 41 and 42 the pitch, 43 and 44 the yaw. `[code]`
- The input manager captures the mouse while either is down (`FUN_1404d7830`). `[code]`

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
  (`unit + 0x12c4`), with the animated tracks at its header's `0x170` (near) and `0x150` (far). Without the near track
  the near point is at `+0x298`; without the far one it is the near point. `[code]` Every player body's tracks are
  empty, so a player's focus is 2.1 m above the feet. `[data]`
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

- The camera is a box as large as the distance to the near plane's corners. `[code]`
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
  clearance eases down, to the box's size within 1 m: with `r` that size, `r + (0.8 − r) / 2 * (sin(x) + 1)`, where
  `x` is `(d − 2) * π/4` from 2 m on and `(d − 1) * π/2 − π/2` below. `[code]`
- **Water** (`0x1405d1df0` on). Where the surface under or over the eye is above the ground there, the eye is kept `normal.y × r`
  off it, `r` the box's size, on the side it is on; with something in the way (flags `0x4011`) it goes to the other side. `[code]`
- The lift does not turn the view: the look direction stays that of the angles. `[code]`

## 8. Lean and shake

- `camera.lean` (on by default) eases `unit + 0x1328` into `+0x2a4` and moves the view sideways by twice that. The unit's value
  is written at the end of `FUN_1405b5070`: `clamp(−turn / 2π × m_z / run, −1, 1)`, eased by `exp(−4 ln2 dt)`, with `turn` how fast its
  facing turns (rad/s), `m_z` its move ahead and `run` its land speed of gear 4; without a move it goes to 0 at the body's
  rate. A rider's is its vehicle's. `[code]`
- `camera.shake` plays `Art\Camera\Camera_Shake.m3`. **PROVISIONAL**: when it does is not traced.

## 9. What Openstar does (`crates/client/src/world_camera.rs`)

Sections 2 to 7 are built, except the look keys (41 to 44) and the near and far heights of a model (players have none). **PROVISIONAL**:

- a sphere is swept instead of the box, sized for our near plane (0.25 m) in a 16:9 window;
- the figure is hidden while the distance shown is below 1 m: how the client hides it in first person is not traced;
- the dead only look around;
- the cursor is hidden while either mouse action is down, and put back where it was as it strays.
