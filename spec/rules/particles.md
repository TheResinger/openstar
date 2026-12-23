---
title: M3 Particle Emitters and Ribbons (file layout)
status: partial
date: 2026-12-21
client_functions:
  - FUN_1402eb270
  - FUN_14030cac0
  - FUN_14030c6a0
  - FUN_14030bcc0
  - FUN_14030ba20
  - FUN_14030c3d0
  - FUN_14030c7d0
  - FUN_14030eb90
  - FUN_14030ed20
  - FUN_1402ca3c0
  - FUN_14030ebf0
  - FUN_14030eb00
  - FUN_1402f39e0
  - FUN_140312ff0
  - FUN_1403133c0
  - FUN_1403146b0
  - FUN_140313c20
  - FUN_140314d80
  - FUN_14032da00
  - FUN_14032f130
  - FUN_14032f6f0
  - FUN_1402fb4e0
  - FUN_1402fb7e0
  - FUN_1402fbb00
  - FUN_14032ca60
  - FUN_1403174a0
  - FUN_140318840
  - FUN_140318300
  - FUN_140318540
  - FUN_1401c9800
  - FUN_140315e90
  - FUN_1403135b0
  - FUN_140313a00
  - FUN_140315e40
  - FUN_140318930
  - FUN_140318a40
  - FUN_14030ef10
  - FUN_14030b3e0
  - FUN_14030b4a0
  - FUN_14030b5c0
  - FUN_14030b740
  - FUN_14030b7c0
  - FUN_140318430
  - FUN_1401b2ce0
  - FUN_140318b80
  - FUN_140318f60
  - FUN_140319530
  - FUN_1403180d0
  - FUN_1403181e0
  - FUN_140319150
  - FUN_140307830
  - FUN_1403091c0
  - FUN_140317ec0
  - FUN_1401c9770
  - FUN_140319720
  - FUN_14030a400
  - FUN_140319a60
  - FUN_140319d10
  - FUN_14031ce90
  - FUN_14031d490
  - FUN_14031ec20
  - FUN_14031e520
  - FUN_14031e170
  - FUN_14031e5e0
  - FUN_14031ee60
  - FUN_140323d50
---

# M3 Particle Emitters and Ribbons

Spell, impact and missile effects (`Art\FX\Model\...\*.m3`, the models `VisualEffect.modelAssetPath` and
`Spell4ClientMissile` name, see [spell-visuals-and-beams.md](spell-visuals-and-beams.md)) carry their particles inside
the `.m3`. This spec covers where they are in the file, how their fields are laid out, and how the client's CPU emitter
spawns, moves and draws its particles.

## 1. Shaders

`FUN_1402eb270` (the M3 renderer's set-up) loads, next to `ModelVS` / `ModelPS`:

- `Shaders\ParticleGPUVS.sho` (vertex) and `shaders\ParticlePS.sho` (pixel): particles (§9). Each `.sho` names the
  per-profile archives (`ParticleGPUVS.vs_4_0.sho`, 608 variants behind 2700 keys; `ParticlePS.ps_4_0.sho`, 2640
  variants behind 5760 keys). They are STGT v3 archives like `ModelPS` (`ARCHITECTURE.md`): a `u64` variant count at
  `+0x08`, the key count at `+0x18` and the `u32` key → variant map at `+0x20` (`+0x50`), and `(u64 size, u64 offset)`
  per variant from `+0x50`, relative to the first `DXBC`.
- `shaders\RibbonVS.sho` / `shaders\RibbonPS.sho`: ribbons (trails).

## 2. Where they are in the file

`FUN_14030cac0` validates an M3 and turns every header slot's offset into a pointer. Each slot is a `u32` count at the
slot and an `i64` offset at `slot + 8`, measured from the end of the `0x630`-byte header (as for every other slot). A
record table's nested data is measured from the end of the table, rounded up to 16 bytes.

| Header slot | Record size | Per-record fix-up | Contents |
|---|---|---|---|
| `0x2F8` | `0xA0` (160) | `FUN_14030c6a0` | **effects**: one per emitter or ribbon (§3) |
| `0x308` | `0x50` (80) | `FUN_14030f4e0` | **force fields** the particles feel (§7.2) |
| `0x318` | `0x190` (400) | `FUN_14030c7d0` | 400-byte records of animated tracks (`+0x10..+0x178`); `[unproven]` meaning, possibly lights |

Verified against `Shock_Ball_BLE.m3` (missile and impact) and `Shock_BallBurst_BLU.m3`: 4, 8 and 4 effects; every
track pointer resolves inside the file `[data]`.

## 3. Effect record (`0x2F8`, 160 bytes)

The model instance (`FUN_1402f39e0`) builds one object per effect record, kept in an array at instance `+0x590`.

| Offset | Type | Meaning |
|---|---|---|
| `+0x00` | `u16` | the **bone** the effect follows (index into header slot `0x180`, `0x160`-byte bone records). The particles spawn in that bone's frame |
| `+0x02` | `u16` | `[unproven]`; `0xFFFF` in the samples (the renderer's default record sets it too) |
| `+0x04` | `u32` | **type**: 0 = particle emitter (§4), 1 = ribbon (a `0x6B0`-byte object, constructor `FUN_14031ce90`) |
| `+0x08` | `u32` | `[unproven]` mode; 2 turns on the wind (`+0x30`) and the ground snap (`+0x28`), and makes the follow term (`+0x7C`) relative (§7.3) |
| `+0x14` | `u32` | non-zero: the particles are **fogged** (pixel shader key, §9.3) |
| `+0x18` | `u16` | **lighting**: 0 = unlit; 1 = lit per vertex by the scene's SH ambient and sun (§9.2); 2 `[unproven]` |
| `+0x1C` | `u32` | **blend mode** (§9.3): 0 = alpha blend, depth-sorted each frame (object `+0x430 = (rec+0x1C == 0)`); 1 = multiply; 2 = additive; 3 = 2× multiply |
| `+0x20` | `u32` | depth state: non-zero passes 1, zero 7 to the device (`[unproven]` meaning) |
| `+0x24` | `u32` | passed to the device (vtable `+0x198`), `[unproven]` |
| `+0x28` | `u32` | with `+0x08 == 2`: the emitter's origin is moved to the ground height under it (the world's height query, `FUN_140314d80`). **PROVISIONAL** |
| `+0x30` | `f32` | **wind** influence: with `+0x08 == 2` (or emitter kind 2), the world's wind at the particle × this × dt is added to its velocity |
| `+0x38` | track, `f16` values | the effect's **intensity**: the update binds it to the emitter object's `+0x60` (`FUN_140313c20` → `FUN_140317ec0`), which multiplies the tint at the draw (§9.3). Without keys it is 0 |
| `+0x50` | track, `u8` values | the emitter's **on** switch: spawning runs while it is non-zero (`FUN_140318540`) |
| `+0x68` | `u16` | **force mask**: bit *i* makes the particles feel force field *i* of slot `0x308` (§7.2) |
| `+0x6C` | `u32` | non-zero: the particles **inherit the model's motion** (§7.3), with `+0x70` (`f32`, rate) and `+0x74` / `+0x78` (`f32`, the share kept at birth and at death) |
| `+0x7C` | `u32` | non-zero: the particles **follow the emitter**, by a share from `+0x80` (birth) to `+0x84` (death), clamped at 0 |
| `+0x88` | `f32` | **soft-particle distance**: a pixel fades out over this depth in front of the scene behind it (samples 0.1..1) |
| `+0x90` | `i64` | offset of the **particle emitter** block (`0xED0` bytes, §5), or `-1` for none |
| `+0x98` | `i64` | offset of the **ribbon** block (`0x4B0` bytes, `FUN_14030c3d0`), or `-1` for none |

The blocks' offsets are measured from the end of the effect table. Each block's own tracks are measured from the block's
end (`block + 0xED0`, `block + 0x4B0`).

## 4. Tracks

A track is `0x18` bytes: `u32` key count, 4 bytes padding, `i64` offset of the key times (`u32` each, milliseconds on
the model's animation timeline, as for bones), `i64` offset of the values. The fix-up function gives the value size;
the code that reads it gives the type:

| Fix-up | Value | Read as |
|---|---|---|
| `FUN_14030eb90` | 1 byte | `u8`, used as `byte / 255` (`FUN_140317fc0`) |
| `FUN_14030ed20` | 2 bytes | `f16` (half float, `FUN_1401c9770`) or `u16` (§5.1 says which) |
| `FUN_1402ca3c0` | 4 bytes | `f32`, `u32`, or a packed colour (§5.2) |
| `FUN_14030ebf0` | 6 bytes | 3 × `f16` |
| `FUN_14030eb00` | 12 bytes | 3 × `f32` |

A track is bound to its slot in the emitter object by `FUN_140317ec0` (for `f16` values): no keys writes 0, one key
writes that constant, and more keys make an animator object (vtable `0x140b64230`) that the instance evaluates each frame
(`FUN_14032fe20`) at the model's animation time, writing the value into the emitter object; the emitter reads the
current values (`FUN_1403146b0`) before it spawns.

The animators sample a track at the times of the instance's playing sequences (up to four, the instance's animation
state `+0x08`, `+0x20`, `+0x38`, `+0x50`, the main one last):

- **Half-float tracks** (`FUN_140318b80`, sampler `FUN_1403091c0`): linear between the two keys around the time; the
  first key's value before the first key, the last key's after the last; 0 without keys. Each further sequence's sample
  is mixed in by that sequence's weight (`+0x0C`, `+0x24`, `+0x3C`): `v = s + (v − s) × (1 − w)`. Their animators, one
  per binder, with the evaluator in the first of two vtable slots: one `f16` (`FUN_140317ec0`, vtable `0x140b64230` →
  `FUN_140318b80`): the intensity (§3), the scalar tracks of §5.1, the spawn shapes' parameters (§6) and the curves'
  `f16` point values (§5.2); three (`FUN_1403180d0`, `0x140b64220` → `FUN_140318f60`): the emit direction, extra
  velocity and acceleration; two (`FUN_140318430`, `0x140b64248` → `FUN_140319530`): the pivot curve's points. The
  three- and two-part ones mix each part the same way. The target point (`+0x278`, three `f32`, `FUN_1403181e0`,
  `0x140b64218` → `FUN_140319150`, sampler `FUN_140307830`: linear, the end keys held) blends the same way.
- **Integer tracks** (`u8`: `FUN_140319720` / `FUN_14030a400`; `u32`: `FUN_140319a60` / `FUN_140319d10`): **stepped**,
  the value of the last key at or before the time (the first key's before it), and only the main sequence's sample is
  kept: the burst, interval, lifetime and maximum (§5.1), the on switch (§3 `+0x50`), and the curves' `u8` positions,
  opacity values and packed colours. The `u16` tracks' sampler is not traced `[unproven]`.

The tracks of a model's effects are keyed on its sequences' windows of the animation timeline: the samples' switches
are keyed from 10,000 ms, where their model's first sequence starts `[data]`.

## 5. Particle emitter block (`0xED0` bytes, `FUN_14030bcc0`)

| Offset | Type | Meaning |
|---|---|---|
| `+0x00` | `u8` | **kind**: 0 = CPU emitter (`0x590`-byte object, constructor `FUN_140312ff0`); 1 = a second implementation (`0x5A0` bytes, `FUN_140319e40`), probably the GPU one `[unproven]`; 2 = CPU emitter of **environment particles** (§7.4) |
| `+0x01` | `u8` | **quad orientation** (§9.2): 0 = facing the camera; 1 = flat in the world's horizontal plane; 2 = upright, turning about the vertical; 3 and 4 = in the emitter's plane `[unproven]` exact frames |
| `+0x08` | `u16` | **spawn shape** (§6) |
| `+0x0A` | `u16` | flags: 1 = spread a burst evenly over the shape (lines and discs) instead of at random; 2 = mesh spawning tests a bounding box; 4 = mesh spawning is limited to the geosets in `+0x0C..+0x18` |
| `+0x0C..+0x18` | 4 × `u32` | geoset keys for flag 4 |
| `+0x20..+0x67` | `i64` × 9 | the shape's parameter sub-blocks (`FUN_14030ba20`, below); each shape reads its own (§6) |
| `+0x290`, `+0x7E0`, `+0x7F0..+0x7F8`, `+0x800` | `f32` | pixel shader constants (§9.3) used by variants not traced |
| `+0x804` | `u16` | **rotation**: 0 = spin about the view axis only; 1, 2 = rotate about all three axes (§9.2) |
| `+0x808..+0x84C` | 9 × (`f32` min, `f32` max) | **rotation ranges** (§9.1): angle, speed, acceleration for the Z axis (`+0x808`, `+0x810`, `+0x818`), X (`+0x820`, `+0x828`, `+0x830`) and Y (`+0x838`, `+0x840`, `+0x848`). Samples: angle `0..2π`, speed `±0.87` rad/s |
| `+0x850` | `u32` | **kill axes**: bits 1, 2, 4 = X, Y, Z (§7.3) |
| `+0x854` | `f32` | the kill axes' tolerance |
| `+0x858` | `u8` | **pulse**: 1 = the size, 2 = the opacity follows a triangle wave between `+0x864` and `+0x868` (`f32`), period `randi(+0x85C, +0x860)` ms per particle |
| `+0x978` | `u16` | **texture** (t0): index into the model's textures (instance `+0x420`, `0x18` each; header `+0x1C0` the count); out of range = none |
| `+0x97C` | `f32` | `[unproven]` (sample `π/2`); read with `+0x980` / `+0x982` by `FUN_14032f8b0` |
| `+0x980`, `+0x982` | `u16` | **flip U / V**: 1 = at random per particle; another non-zero value = always (pixel constant `−1`) |
| `+0x984` | `u16` | **texture blend** (§9.3): 0 = none; 1 = blend from t0 to t1 over life through a dissolve map (t2); 2 = dissolve the alpha by t2 |
| `+0x988` / `+0x98C` | `f32` | the blend's life range (age `0..1`) |
| `+0x990` | `f32` | the blend's sharpness |
| `+0x994`, `+0x996`, `+0x99A` | `u16` | textures t1, t2 and t4 (`0xFFFF` = none) |
| `+0x998` | `u16` | 2 = the curve groups from `+0x99C` and `+0xD78` are read (§5.2); also part of both shader keys |
| `+0xE70` / `+0xE74` | `u32` | **texture sheet**: first frame, `randi` per particle |
| `+0xE78` | `u32` | ms per frame (at least 1) |
| `+0xE7C` / `+0xE80` | `f32` | a frame's size in UV (samples `0.25 × 0.25`; `1 × 1` = no sheet) |
| `+0xE84` | `u32` | log2 of the sheet's columns |
| `+0xE8C` | `u32` | frame count |
| `+0xEA4` / `+0xEA8`, `+0xEAC` / `+0xEB0` | `u32` | kind 2's drift: how long it holds and how long it turns, ms ranges (§7.4) |
| `+0xEB8` | `u32` count, `+0xEC0` `i64` offset of that many `u16` | `[unproven]` |
| `+0xEC8` | `u32` | flags, below |

The shape's sub-blocks are optional offsets (`-1` = none), measured like the block's tracks from `block + 0xED0`.
Each sub-block's own tracks are measured from its end, rounded up to 16 bytes. Every track in them has 2-byte values,
read as `f16`.

| Offset | Size | Contents | Read by |
|---|---|---|---|
| `+0x20` | 1 | one byte, `[unproven]` | |
| `+0x28` | `0x18` | one track (`FUN_14030ef10`) | shape 1 |
| `+0x30` | `0x10` | `u32` count, `i64` offset of that many 12-byte elements `[unproven]` | none in the data |
| `+0x38` | `0x30` | 2 tracks (`FUN_14030b3e0`) | shape 3 |
| `+0x40` | `0x48` | 3 tracks (`FUN_14030b4a0`) | shape 4 |
| `+0x48` | `0x60` | 4 tracks (`FUN_14030b5c0`) | shape 5 |
| `+0x50` | `0x30` | 2 tracks (`FUN_14030b3e0`) | shape 6 |
| `+0x58` | `0x40` | `u32` count and `i64` offset of 12-byte elements, then 2 tracks (`FUN_14030b740`) `[unproven]` | none in the data |
| `+0x60` | `0x90` | 6 tracks (`FUN_14030b7c0`) | shapes 8..11 |

The "read by" column is from the data `[data]`: across the 40,945 effects in the 5,004 shipped models that have any,
each emitter fills only its shape's sub-block (shape 0 and 12 none). Shapes 0, 1, 3, 4, 5, 6, 8, 9, 10, 11 and 12 occur;
2 and 7 do not. 2,571 effects are ribbons (record type 1, a ribbon block and no emitter); of the emitters, 37,379 are
kind 0, 881 kind 1 and 114 kind 2.

`+0xEC8` flags: `0x1` particles fly at the **target point**; `0x2` the target point is the track `+0x278` (otherwise the
emitter's origin); `0x4` lit particles take a spherical normal from the target point (otherwise one facing the
camera), and a pixel shader key; `0x8` the pivot curve `+0x6E8` is used; `0x10` / `0x20` / `0x40` give the Z / X / Y
rotation a random sign per particle; `0x80` **velocity-aligned** quads, with `0x200` and `0x400` choosing among four
kinds (`FUN_140315e40`); `0x100` `[unproven]` (velocity variants); `0x800` the **texture sheet animates**; `0x1000` it
loops (otherwise it holds the last frame); `0x2000..0x10000` random bits copied to the particle variations
(`FUN_1403135b0`), `[unproven]` use.

### 5.1 Scalar tracks

Read by `FUN_1403146b0` into the emitter object. A *min / max* pair is drawn from at random (uniform) for each spawn or
particle.

| Offset | Value | Object | Meaning |
|---|---|---|---|
| `+0x68` / `+0x80` | `u16` | `+0x1E0` / `+0x1F0` | **burst**: particles per spawn, min / max (integer) |
| `+0x98` / `+0xB0` | `u32` | `+0x200` / `+0x210` | **spawn interval**, ms, min / max |
| `+0xC8` / `+0xE0` | `u16` | | not read by the CPU emitter |
| `+0xF8` / `+0x110` | `u32` | `+0x240` / `+0x250` | **lifetime**, ms, min / max (capped at `0x7FFF`) |
| `+0x128` | 3×`f16` | `+0x270` | **emit direction** (sample `(0, 1, 0)`), in the bone's frame |
| `+0x140` | 3×`f16` | `+0x290` | **extra velocity**, added in world space after the bone's rotation |
| `+0x158` / `+0x170` | `f16` | `+0x2B0` / `+0x2C0` | **speed scale**, min / max: the whole spawn velocity is multiplied by one draw |
| `+0x188` | 3×`f16` | `+0x2D0` | **acceleration** (gravity), in the bone's frame; rotated to world each frame (object `+0x3B0`) |
| `+0x1A0` / `+0x1B8` | `f16` | `+0x2F0` / `+0x300` | **cone angle**, radians, min / max, around the emit direction (and the extra velocity) |
| `+0x1D0` | `f16` | `+0x310` | **speed** along the emit direction (or toward the target point) |
| `+0x1E8` / `+0x200` | `f16` | `+0x320` / `+0x330` | cone angle, min / max, around the outward (radial) direction |
| `+0x218` | `f16` | `+0x340` | **radial speed**, outward from the shape's centre |
| `+0x230` / `+0x248` | `f16` | `+0x350` / `+0x360` | **size**, min / max (one draw per particle) |
| `+0x260` | `u32` | `+0x260` | **maximum live particles** (capped at 1024) |
| `+0x278` | 3×`f32` | `+0x370` | target point, in the emitter's frame (flag `+0xEC8 & 2`) |
| `+0x960` | 2 bytes | `+0x488` | `[unproven]` |

### 5.2 Curves over a particle's life

The rest of the block is curves of up to **five points**. Each starts with a `u16` point count (padded to 8), then five
value tracks, then five `u8` position tracks (`0` = birth, `255` = death; samples `0, 128, 255, …`). Each point's value
and position is itself a track, so a curve can change over the emitter's timeline. `FUN_140313c20` reads them each
frame. A curve is evaluated piecewise linearly over the points it has (`FUN_140318840`), at the particle's age
`(total life − remaining) / total life`. Before the second point it follows the first segment and from the last point on
the last segment, extended (not held); a segment whose two positions are equal gives its later point's value at the
end and its earlier one elsewhere. One point is a constant.

| Count | Values | Positions | Meaning |
|---|---|---|---|
| `+0x294` | `+0x298`, 2 × 5 × `u32` (stride `0x78`) | `+0x388` | **colour**: packed `0x00RRGGBB` (red in the third byte: the blue samples' colours read `0x62D8F7`, `0x69BDFF` `[data]`), each byte `/ 255`, alpha forced to `0xFF` (`FUN_140318300`). Two curves: each particle draws a random mix between them (§9.2) |
| `+0x400` | `+0x408`, `u8` | `+0x480` | **opacity** |
| `+0x4F8` | `+0x500`, `f16` | `+0x578` | **size** multiplier (the bounds use max(this) × max size) |
| `+0x5F0` | `+0x5F8`, `f16` | `+0x670` | **speed** multiplier (§7.3) |
| `+0x6E8` | `+0x6F0`, 2 × `f16` (`FUN_140318430` widens them with `FUN_1401b2ce0`) | `+0x768` | the quad's **pivot** in UV (`FUN_140318a40`); `(0.5, 0.5)`, the centre, without `+0xEC8 & 8` |
| `+0x86C` | `+0x870`, `f16` | `+0x8E8` | the **stretch** of velocity-aligned quads (`+0xEC8 & 0x80`) |
| `+0xD78` | `+0xD80`, `f16` | `+0xDF8` | sent to the vertex shader (`.w` beside the pivot), `[unproven]` use; read with `+0x998 == 2` |
| `+0x99C`, `+0xA90`, `+0xB88`, `+0xC80` | `+0x9A0`, `+0xA98`, `+0xB90`, `+0xC88`, `f16` | `+0xA18`, `+0xB10`, `+0xC08`, `+0xD00` | `[unproven]`; read with `+0x998 == 2` |

The emitter's bounding radius is `max(size curve) × max size` (`+0x248`).

## 6. Spawn shapes (`+0x08`)

`FUN_14032da00` places a new particle. `rand(a, b)` is uniform. The shape's position is in the bone's frame; the bone's
matrix then takes it to world space.

| Shape | Parameters | Position |
|---|---|---|
| 0 | | the origin |
| 1 | `+0x28`: length `p0` | on the X axis, `rand(−p0/2, p0/2)`; stepped (flag 1), particle *i* of *n* at `j − p0/2 + i·p0/n` |
| 3 | `+0x38`: `p0`, `p1` | in the XZ rectangle `p0 × p1` centred on the origin |
| 4 | `+0x40`: `p0`, `p1`, `p2` | in the box `p0 × p1 × p2` centred on the origin |
| 5 | `+0x48`: `r0`, `r1`, `a0`, `a1` | on the XZ disc: radius `rand(r0, r1)`, angle `rand(a0, a1)`, `(cos a · r, 0, sin a · r)`; stepped, one radius for the burst and angle `a0 + j + (a1 − a0)·i/n` |
| 6 | `+0x50` | in a sphere: a random direction (each component `rand(−1, 1)`, drawn again until non-zero, normalised) × `rand(p0, p1)` |
| 8, 10 | `+0x60`: the box `p0..p5` (flag 2) | on the surface of the own (8) or parent (10) model's mesh, triangles weighted by area (§6.1) |
| 9, 11 | `+0x60`: the box `p0..p5` (flag 2) | at the own (9) or parent (11) model's vertices (§6.1) |
| 12 | | along the path through the parent's attachment points (the list at `DAT_140af1508`, §6.2) |
| 2, 7, other | | nothing spawns |

A stepped burst (flag 1) draws its jitter `j` once for the burst (object `+0x3D4` / `+0x3D8`, `FUN_140314d80`): shape 1
`j = rand(0, p0/n)`; shape 5 the radius `rand(r0, r1)` and `j = rand(0, (a1 − a0)/n)`. Kind 2 then replaces the
position with three draws of `rand(−10, 10)` (`0x14032de23`), one per axis; the shape gives only the direction of birth.

### 6.1 The mesh shapes (8..11)

The model is the emitter's own instance (object `+0x28`) for 8 and 9, and the instance it is attached to (own
`+0x4C0`) for 10 and 11, the own one when there is none. They read the model's geometry record (runtime model
`+0x38`, its `+0x40` the record as loaded):

| Record | Type | Contents |
|---|---|---|
| `+0x80` / `+0x88` | count, offset | the submeshes (`0x70` bytes: `+0x00` first index, `+0x04` first vertex, `+0x10` the bone map's offset for the submesh, `[data]` `+0x12` how many entries it has there and `+0x14` the most bones a vertex uses) |
| `+0x90` | `u32` | the vertices the tables count (the last of `+0x98`) |
| `+0x98` / `+0xA0` | count, offset | `u32` per submesh, the counted vertices before it, then their total (`submeshes + 1`) |
| `+0xA8` / `+0xB0` | count, offset | `f16`, the triangles' running area from 0 to 1 over the counted triangles (`triangles + 1`) |
| `+0xB8` / `+0xC0` | count, offset | `u32` per submesh, the counted triangles before it, then their total (`submeshes + 1`): where its running areas start |

`[data]` A submesh can be left out of the counts: in `SnareField_TriWall_PNK.m3` the two group-0 submeshes and the
last add nothing, so `+0x90` is 200 of its 804 vertices. Of the 4192 effect models the VisualEffect table names that
parse, 2274 have a mesh with the tables, 1849 no mesh, and 69 a mesh with no tables (every count 0, `+0x90` too); in
the 2274 `+0x90` equals the last of `+0x98`, and `+0xA8` holds one more than the last of `+0xB8`, ending at 1.

`rand()` below is the emitter's `rand(0, 1)` (its random source, vtable `+0x38`), `randi` its integer one (`+0x40`).

- **Surface (8, 10).** With no running areas, nothing spawns. `r = rand()`. The submesh is the last whose first running
  area `area[first[k]]` is at most `r` (a binary search over `k` in `1..submeshes`, the submesh `k − 1`); its
  triangle is the first whose running area passes `r` (a binary search over `first[k − 1] + 1 .. first[k]`, the last
  when none does). Its three indices (relative to the submesh's first vertex) give three vertices, each skinned
  (below), the normal normalised after skinning. Then `a = rand()`, `b = rand()` and the point and normal are the
  corners weighed `(a, b, 1 − a − b)`, **not** folded back into the triangle, so a point can fall outside it.
- **Vertices (9, 11).** With no counted vertices, nothing spawns. `v = randi(0, +0x90 − 1)`; the submesh is found by
  the same search over `+0x98`, and the vertex is the submesh's first vertex `− +0x98[k − 1] + v`, skinned.
- **Skinning.** A vertex whose bone index and weight bytes are all 0 is not skinned (the vertex shape tests it; the
  surface shape keeps the last corner's matrix while the bytes repeat, starting from the same unskinned one).
  Otherwise its matrix is the sum of its bones' skinning matrices (instance
  `+0x338`, through the submesh's bone map) by their weights `/ 255`, stopping at the first zero weight; it moves the
  position and turns the normal.
- **Flag 4** limits the draws to the submeshes of the geosets at `+0x0C..+0x18`, from the emitter's own tables (below).
  The surface draw is `r = rand(0, c[n])` (the table's total, not 1) and picks the submesh in `c` (object `+0x400`) by
  the same search, nothing spawning when its share `c[k] − c[k − 1]` is below `1e-5`; it then moves `r` into the
  submesh's running areas from its second triangle's, `area[first + 1] + (area[end] − area[first + 1]) × (r − c[k −
  1]) / (c[k] − c[k − 1])`, rounding the product and then the sum to `f16`, and searches `first + 1 .. end`. The vertex
  draw is `randi(0, total − 1)` over the kept vertices (object `+0x3EC`), placed by their running counts (`+0x3F0`).
  With a total of 0 nothing spawns.
- **The limited tables** (`FUN_14032f130`, the emitter's vtable slot 15, `+0x78`, of the CPU emitter's vtable at
  `0x140B64260`): the shape's model is found as above, and for each submesh, in order, the table takes the running
  total so far, then adds the submesh's area share `area[first[i + 1]] − area[first[i]]` (8, 10; into `+0x400`) or its
  vertex count (submesh `+0x0C`; 9, 11; into `+0x3F0`, the total at `+0x3EC`) when all hold:
  - its geoset (submesh `+0x1E`) is in the header's geoset table (slot `0x200`) and that entry's key (its low `u16`)
    is not 0;
  - its submesh `+0x18` indexes a record of header slot `0x0F0` (`0xB8` bytes, the render states of
    [spell-animation.md](spell-animation.md) §5.1) whose first byte does not have bit 4;
  - the key is one of the emitter's four keys (a key of 0 in the list matches nothing, as no kept key is 0).

  The table ends with the total; a total of 0 clears the end pointer (`+0x408` / `+0x3F8`) so that nothing spawns.
  The emitter's set-up (`FUN_14032f6f0`) builds them with argument 0, for every mesh shape. Attaching the model to a
  parent (`FUN_1402fb4e0` at an attachment point, `FUN_1402fb7e0` without one) and detaching it (`FUN_1402fbb00`)
  rebuild them with argument 1, which only shapes 10 and 11 act on. Which geosets are shown does not enter into it.
  `[data]` Of the 370 emitters with flag 4, 263 find submeshes with their key on their own model; 10 of shape 8 or 9
  find none, nor do 97 of shape 10 or 11 (their parent's mesh decides). No submesh with a matching key in the scanned
  models is removed by the `0x0F0` bit.
- The point is in the model's space. The update's third argument (the `r8` of the emitter's slot 6 call in
  `FUN_140300fd0`, the inverse of the effect bone's matrix there) takes it to the emitter's frame, the space the
  particles live in. **PROVISIONAL**: a parent's mesh goes through the same matrix, so the attached model's space
  is taken as the parent's: Openstar poses the parent's mesh with its own skin and world matrix. Openstar keeps the
  particles in world space, so it takes the own mesh through the effect model's world matrix.
- **Flag 2**: the point, brought into the bone's frame (the inverse of the update's bone matrix), must lie in
  `[p0, p1) × [p2, p3) × [p4, p5)` (the six `+0x60` tracks, `[data]` e.g. `(−100, 100)` pairs); otherwise nothing
  spawns.
- The birth velocity's radial direction is the normal, turned into the bone's frame (§7.1 step 4). The mesh shapes'
  spawns are not spread along the emitter's path (§7.1 step 4 of the spawn).

`[data]` Of the emitters in those models, shape 10 is the most used (969), then 8 (402), 11 (331), 9 (152) and 12
(23); 370 have flag 4.

### 6.2 The attachment path (12)

The path runs through the `ModelAttachment` points `DAT_140af1508` = `[27, 28, 29, 30]` (`WEAPONTRAIL_1..4`) of the
parent, the model the effect is attached to (instance `+0x4C0`); 31 (`WEAPONTRAIL_CENTER`) is its centre.

**The path** (`FUN_140314d80`, built when the shape is 12 and the parent differs from the one cached at object
`+0x10`): for each id in order, stop at the first the parent lacks (vtable `+0x350`); store its position (vtable
`+0x358`, fourth argument 0) in the array at object `+0x20` (`0x40` bytes, four `vec4`s), and the running length
`L += |pᵢ − pᵢ₋₁|` at `+0x3DC + 4i` (0 for the first). The count goes to `+0x18`. With none, it returns without caching
the parent; otherwise every length is divided by the total (a total of 0 makes them NaN) and the parent is cached.

**A spawn** (`FUN_14032da00`) needs object `+0x18 ≥ 2` and a parent:

1. `r = rand()` (generator vtable `+0x38`).
2. The segment `i` is the first in `0..count−2` whose end reaches `r` (`r ≤ L[i+1]`), else `count − 2`; with NaN
   lengths the first.
3. With `L[i+1] − L[i] = 0` the point is the stored `+0x20[i]` (0 without the array); otherwise the parent's points
   `ids[i]` and `ids[i+1]` as they are now (vtable `+0x358`) mixed by `(r − L[i]) / (L[i+1] − L[i])`.
4. The radial direction is the point less the parent's point 31 (vtable `+0x350` / `+0x358`), or less the stored
   `+0x20[0]` when the parent lacks it.

The position then goes through the frame argument as the mesh shapes' does, the direction is the radial one of §7.1,
and the frame's spawns are not spread along the bone's path.

**Data.** 23 emitters in 7 models use the shape: `Sword_Charge_01/02/03_ORA.m3` (4 each), `GroundStab_CastAction02` and
`OGE_31.m3` (3), and three test models. Their `VisualEffect` rows name `modelItemSlot` 20 with point 31 (or 27), so the
parent is the weapon (`FUN_14071ccd0`, `spell-animation.md` §5): the weapon models carry the points (`WPN_Sword2H_Osun_000.m3` has 27,
28, 29 and 31, no 30, so its path has three points, tip, edge and guard), the bodies none.

**In Openstar** (`crates/client/src/particles.rs`, `TrailPath`). The host passes the parent's points in the world each
frame (`Trail`). **PROVISIONAL**: the points are taken as world positions, as the parent mesh is; with no model
identity to compare, the path is rebuilt when the number of points the parent carries changes; a point whose NaN the
client would pass on spawns nothing.

## 7. Simulation (the CPU emitter)

### 7.1 Spawning (`FUN_140314d80`, the object's update, vtable slot 6)

`dt` is the frame time in ms, clamped to 100.

First the live particles are stepped (§7.3), from the last; one whose life is then below 1 is replaced by the last.
Then, when the `+0x50` switch is on:

1. If it was off last frame, the accumulator (object `+0x420`) is raised to at least 1, so a switch turning on spawns
   at once. A switch with one key is set when the object is made and never counts as turning on.
2. The interval is drawn, `randi(interval)`; when that is below 1 it is 1, otherwise the client draws it again. The
   accumulator gains `dt / interval`, scaled by the LOD and the particle quality setting (tables at
   `DAT_140c42510..DAT_140c42610`, `[unproven]` values). The table at `DAT_140c42610` is the console variable
   `particle.envParticleScale` (1.0 by default), applied when the object's byte `+0x426` is 0; that this byte tells the
   environment particles apart is `[unproven]`.
3. Its whole part `w` is taken off, and `randi(burst) × w` particles spawn, cut so that live particles stay at most
   `min(max particles, 1024)`. A spawn budget at object `+0x178` (`-1` = none) stops the burst when it runs out
   `[unproven]` source.
4. The spawns are spread along the path the bone moved since the last frame: particle *i* of *n* is placed
   `(previous origin − origin) / n × (n − i − 1)` back from where the shape puts it (`FUN_14032da00`'s last argument;
   the mesh shapes do not use it).
3. A particle (`0x1C` bytes, the object's array at `+0x460`):

| Offset | Type | Contents |
|---|---|---|
| `+0x00` | 3 × `f32` | position (world) |
| `+0x0C` | 3 × `f16` | velocity (`FUN_1401c9800` packs it at birth and again every step, so it keeps only half precision) |
| `+0x12` | `f16` | padding of the velocity's fourth half (the vertex stream reads `+0x0C` as four halves) |
| `+0x14` | `i16` | remaining life, ms |
| `+0x16` | `i16` | total life, ms (`randi(lifetime)`) |
| `+0x18` | `i16` | size × 255 (`min(rand(size min, size max), 127)`) |
| `+0x1A` | `u16` | spawn counter (the emitter's running count); `counter mod 32` picks the particle's **variation** (§9.1) |

4. **Velocity at birth** (`FUN_14032da00`). `cone(v, a, b)` (`FUN_14032ca60`) tilts `v` by a random angle `rand(a, b)`
   and turns it by a random angle around `v` (`rand(0, 2π)`), keeping its length.
   - With `+0xEC8 & 1`: `v = speed × normalise(target − position)`.
   - Otherwise, in the bone's frame:
     `v = radial speed × cone(normalise(local position), radial cone) + speed × cone(emit direction, cone)`,
     rotated to world, then `+ cone(extra velocity, cone)`. The mesh shapes use the mesh's normal in the bone's frame
     for the local position's direction.
   - Either way, `v ×= rand(speed scale min, max)`.

With the depth sort on (`+0x1C == 0`), the particles are sorted back to front after the update. The emitter's box is
the particles' positions grown by the bounding radius.

### 7.2 Force fields (header slot `0x308`, 80 bytes)

| Offset | Type | Meaning |
|---|---|---|
| `+0x00` | `u16` | bone the field follows |
| `+0x02` | `u16` | type: 0 = point, 1 = plane |

Their animated parameters live on the instance (`+0x588`, `0x48` bytes each): `+0x08` strength, `+0x1C` inner and
`+0x30` outer radius. The falloff `f` is 1 inside the inner radius, 0 past the outer, linear between (a step at the
inner radius when the two are equal).

- **Point**: the bone's position. Distance `d` from the particle; the push is toward the point, `(p − x) / d`. A
  negative strength repels.
- **Plane**: through the bone, `d = |n·x + w|`; the push is toward the plane (`−n` on its front, `n` behind).

Each frame `v += strength × direction × f × dt` (seconds), for every field in the effect's force mask.

### 7.3 Per particle, each frame (`FUN_1403174a0`)

With `t = dt / 1000` and `age` as in §5.2:

1. `v += (acceleration + base acceleration) × t`. The base acceleration is the object's `+0x70` (vtable slot 13,
   `[unproven]` source).
2. The force fields (§7.2), then the wind (`rec+0x30`).
3. `x += v × speed curve(age) × t`. Kind 2: `x += (v × speed curve(age) + drift) × t` (`0x1403179b5`, §7.4).
4. **Inherit motion** (`rec+0x6C`): if the model moved this frame, `x += model motion × k`, with
   `k = max(0, 1 − (t × rec+0x70 / frame motion) × (1 − lerp(rec+0x74, rec+0x78, age)))` `[unproven]` exact meaning
   of the instance values (`+0xB0` vector and vtable slot 11 scalar).
5. **Follow the emitter** (`rec+0x7C`): `x += emitter motion × max(0, lerp(rec+0x80, rec+0x84, age))`.
6. **Kill axes** (`+0x850`): for each axis on, the particle has arrived if that coordinate changed sign this step
   (`old × new ≤ 0`, as the code reads; `[unproven]` why against 0 rather than the target) or is within `+0x854` of the
   target point's; when it has arrived on every axis on, its life is set to 0.
7. `remaining life −= dt`. A particle at 0 or below is removed (the last particle takes its slot).

The arrived-axis count of step 6 is compared with the emitter's vtable `+0x80` `[unproven]`, presumably the number of
kill axes on. The follow term's emitter motion is the object's `+0x120`; with mode 2 the object's `+0xC0` is taken off
it `[unproven]` both.

### 7.4 Environment particles (kind 2)

Particles that fill the box of ±10 units around the emitter; the weather (`spec/rules/weather.md`) is made of them.
Their positions are kept relative to the emitter. Each update (`FUN_140314d80`):

1. The emitter's own motion since the last frame is taken off every position, so the particles stay where they were in
   the world.
2. While there are particles, the **drift** advances: a velocity every particle shares (object `+0x550`), going from
   `+0x560` to `+0x570` between the times `+0x580` and `+0x584`. It holds for `randi(+0xEA4, +0xEA8)` ms, then turns for
   `randi(+0xEAC, +0xEB0)` ms into another velocity, drawn as a particle's at birth (§7.1 step 4, the speed scale
   included).
3. The particles step (§7.3).
4. Each axis wraps: `x ≥ 0`: `fmod(x + 10, 20) − 10`, else `fmod(x − 10, 20) + 10`. One left behind comes in at the far
   side.

A particle is born anywhere in the box (§6). The wind (`rec+0x30`) is read at the particle's place in the world, its
position plus the instance's `+0x80`.

## 8. Instance hooks

The CPU emitter's vtable (`0x140b64260`): slot 3 `FUN_1403133c0` sizes the particle array
(`min(max particles, mean lifetime × mean burst / mean interval × 1.05, 1024)`); slot 6 the update (§7.1); slot 7
the draw `FUN_140315e90` (§9).

## 9. Drawing (`FUN_140315e90`)

The CPU only moves the particles; the vertex shader builds each quad and evaluates the life curves. Nothing is drawn
when there are no particles or the instance's opacity (`+0x20` / `+0x24` of the draw's parameters) is 0.

- **Vertex streams.** Stream 0 is the particle array itself, one instance each (`0x1C` bytes, in depth order when
  sorted): `POSITION` = the 3 × `f32` position, `NORMAL` = the 4 × `f16` at `+0x0C` (the velocity), `TEXCOORD0` =
  4 × `i16` at `+0x14` (remaining life, total life, size × 255, spawn counter). Stream 1 is a shared buffer of 12-byte
  vertices (renderer `+0x8B8`), `TEXCOORD1` = the quad corner's UV. One instanced draw: 4 vertices × particle count.
- **Vertex shader key**: `((((A × 5 + V) × 2 + [+0x858 ≠ 0]) × 3 + +0x804) × 5 + +0x01) × 2 + [+0xEC8 & 0x800]`, with
  `A = +0x998 × 3 + rec+0x18` and `V` the velocity kind (`FUN_140315e40`: 0 without `0x80`, else 1..4).
- **Pixel shader key**: `rec+0x1C + 4 × (F + 2 × (P + 2 × (W + 2 × K)))`, with `F` = fog (`rec+0x14` and the scene
  allows it), `P` a pass bit, `W` the water-depth bit, and
  `K = 5 × (3 × ([+0xEC8 & 4] + 2 × (3 × [pass flags & 0x224] + +0x998)) + rec+0x18) + +0x984`.
- **Textures**: t0 `+0x978`, t1 `+0x994`, t2 `+0x996`, t4 `+0x99A`; t11 the scene depth, t5 the fog colour (blend
  mode 0), t6 the water depth.

### 9.1 Per-particle variations

The emitter keeps 32 random **variations** (`FUN_1403135b0`, built once; `FUN_140313a00` packs each into 4 vec4 of
the vertex constants at `+0x2B0`). A particle uses variation `counter mod 32`.

| Row | x | y | z | w |
|---|---|---|---|---|
| 0 | X angle `rand(+0x820, +0x824)` | Y angle `rand(+0x838, +0x83C)` | Z angle `rand(+0x808, +0x80C)` | colour mix `rand(0, 1)` |
| 1 | X speed `rand(+0x828, +0x82C)` | Y speed `rand(+0x840, +0x844)` | Z speed `rand(+0x810, +0x814)` | first sheet frame `randi(+0xE70, +0xE74)` |
| 2 | X acceleration `rand(+0x830, +0x834)` | Y acceleration `rand(+0x848, +0x84C)` | Z acceleration `rand(+0x818, +0x81C)` | pulse period `randi(+0x85C, +0x860)` ms |
| 3 | U flip sign | V flip sign | `[unproven]` | `[unproven]` |

The signs of the three axes' sets are flipped at random with `+0xEC8 & 0x10` (Z), `0x20` (X) and `0x40` (Y).

### 9.2 Vertex shader (`ParticleGPUVS`, base variant)

With `t` = the age in seconds and `a = (total − remaining) / total`:

1. **Curves**: `a` (clamped to `0.999`) indexes the 10 samples the CPU baked at ages `0, 1/9, …, 1`
   (`DAT_140af1490`), linearly between neighbours. They are opacity and size (from `+0x400`, `+0x4F8`), the speed
   curve (`+0x5F0`, the CPU's), stretch (`+0x86C`), pivot (`+0x6E8`), the `+0xD78` value, the four `+0x998` curves,
   and the two colour curves (vertex constants `+0xAB0` onward, 16 bytes a sample).
2. **Rotation**: `angle = angle0 + speed × t + ½ × acceleration × t²` (Z only, or all three axes with `+0x804`).
3. **Quad**: the particle's position goes to view space. The corner is offset by
   `(pivot − corner UV) × scale × size × size curve` along the rotated axes. `scale` is the length of the
   model matrix's first row. The axes depend on the orientation (`+0x01`): the view plane, the world's XZ plane, or
   the emitter's frame. With velocity alignment the quad lies along the particle's velocity, stretched by the stretch
   curve × speed.
4. **Colour**: `lerp(colour A(a), colour B(a), colour mix)`; **alpha**: `opacity(a) × the effect's opacity`
   (object `+0x418`, `+0x20`).
5. **Pulse** (`+0x858`): `p = 1 − |2 × frac(age ms / period) − 1|`, `lerp(+0x864, +0x868, p)` multiplies the size (1) or
   the alpha (2).
6. **UV**: the corner UV goes through the emitter's UV transform (object `+0x440` / `+0x450`). It is flipped about 0.5
   by the variation's signs and multiplied by the frame size (`+0xE7C`, `+0xE80`). With an animated sheet (`0x800`),
   `frame = floor(age ms / +0xE78) + first frame`. That frame wraps by the frame count (with `0x1000`) or holds at the
   last. Its column is `frame mod 2^+0xE84` and its row `floor(frame / 2^+0xE84)`, added before the frame-size scale.
   A cell past the texture's edge is taken to come round again, as with a repeating sampler (**PROVISIONAL**: the
   sampler's state is not traced). `Art\FX\Model\OT\Stun\Stun_15.m3` needs it: its three emitters have no `0x800`, a
   `1 × 1` frame, one frame and a first frame of 1.
7. **Lighting** (`rec+0x18 = 1`): colour × (SH ambient (9 coefficients) + sun × `saturate(n · sun direction)`). The
   normal is the unit vector from the target point to the vertex with `+0xEC8 & 4`, otherwise the view axis.

### 9.3 Pixel shader (`ParticlePS`, base variants)

`c = t0(uv) × vertex colour`. The draw (`FUN_140315e90`) sets constant `cb0[20]` to the instance's tint (instance
`+0x100..0x10C`) when its `w` (`+0x10C`) is not 0, else to (1, 1, 1, 0), times the effect's intensity (object `+0x60`, the
record's `+0x38` track, §3; all four parts, so a 0 draws black and an additive effect not at all).
With `cb0[20].w ≠ 0`, `c.rgb` becomes the luminance `0.21 R + 0.72 G + 0.07 B` × `cb0[20].rgb`; else `c.rgb` is
multiplied by `cb0[20].rgb`. Alpha is not tinted. A spell's effect model takes its tint from
`VisualEffect.particleDiffuseColor` (`spec/rules/spell-animation.md` §5).

- **Near fade**: `alpha ×= saturate(−z × k0 + k1)`, `(k0, k1) = (1, 0)` for normal emitters (gone within 1 unit of
  the camera) and `(−1/3, 10/3)` for kind 2 (environment particles fade out from 7 to 10 units away).
- **Soft particles**: `alpha ×= saturate((scene depth − particle depth) / rec+0x88)`.
- **Fog** (with `F`): the distance and height fog factor `f` takes the colour toward what the blend mode leaves
  unchanged, so fogged particles vanish:

| `rec+0x1C` | Output `rgb` | Blend (read from the math, **PROVISIONAL**) |
|---|---|---|
| 0 | `lerp(c, fog colour (t5), f)`, alpha out | alpha blend, sorted |
| 1 | `1 + a × (lerp(c, 1, f) − 1)` | multiply |
| 2 | `c × (1 − f)`, alpha out | additive (`src × alpha + dst`) |
| 3 | `0.5 + a × (lerp(c, 0.5, f) − 0.5)` | 2× multiply |

- **Texture blend** (`+0x984`): `k = saturate((a − +0x988) / (+0x98C − +0x988) / t2)`, sharpened as
  `saturate((k − 0.5) × +0x990 + 0.5)`. Mode 1 takes `lerp(t0, t1, k)` (dissolve map `t2.r`); mode 2 takes
  `alpha × (1 − k)` (map `t2.a`).

### 9.4 Checked against the client

Frida on the unmodified client (build 16042, in the world, casting): at `FUN_140315e90`'s entry the object's `+0x60`
read 1.0 in most draws, else 2.0, 0.75, 1.2, 1.25, 1.75, 0.6, and values moving between 2.0 and 3.5; hardware write
watchpoints on `+0x60` of new objects (after `FUN_14032f450`) caught `FUN_140317ec0` writing the constants and
`FUN_140318b80` / `FUN_1403091c0` the moving ones, bound from `FUN_140313c20`. The models' `+0x38` tracks hold the same
values (a sample of 152 spell effects: 140 constants, the rest a 2.0 → 3.5 or 1.0 → 2.0 pulse; none without keys).

## 10. Not yet traced

- The device's blend, depth and other state values behind `rec+0x1C`, `rec+0x20`, `rec+0x24` (vtable `+0x1D0`,
  `+0x190`, `+0x198`).
- The vertex constants' matrices by name (view, projection, the emitter's frames for orientations 2..4), the fog and
  SH blocks (`FUN_140262d50`, `FUN_140262750`), the `0x100` flag and velocity kinds 2..4, lighting mode 2, the
  `+0x998` curves, `+0xD78`, `+0x97C`, `+0x290`, `+0x7E0..+0x800`, the water-depth variant.
- The base acceleration (object `+0x70`) and the inherit-motion inputs.
- In the vertex shader: which way the corner UV's V runs on the screen (taken as down), the order of the X and Y
  rotations with `+0x804 ≠ 0`, and velocity kind 1's frame and stretch (taken as the quad's V axis along the
  velocity on the screen, lengthened by `max(1, stretch × speed)`).
- Emitter kind 1 (`FUN_140319e40`).
- Ribbons beyond §11: their update, draw and shaders.
- The `0x318` records.
- `VisualEffect.particle*` columns, and the wind.

## 11. Ribbons (partly read)

A ribbon is a trail of cross-sections left behind a moving point. `[code]` unless marked. Only the file block and
the object's skeleton are written here; the per-frame build is listed under "Not read" below.

### 11.1 The ribbon block (`0x4B0` bytes, `FUN_14030c3d0`)

The effect record's `+0x98` points at it. The tracks are bound by `FUN_14031ec20`; "bound to" is the object's
offset.

| Offset | Type | Bound to | Field |
|-------:|------|---------:|-------|
| `+0x00` | `u8` | | mode: 0 sections are born over time, 1 a fixed chain of `+0x02` sections made at setup |
| `+0x02` | `u16` | | mode 0: milliseconds between sections; mode 1: the section count (made odd) |
| `+0x04` | `u8` | | cross-section: 0 one point; 1 and 2 the point list (at least 2 points; 2 takes them as separate pairs); 4 four points; any other the point list through `+0x24` points |
| `+0x08`, `+0x10` | `u32`, offset | | the point list, 3 x `f32` each |
| `+0x24` | `u16` | | points in a section for the "any other" cross-section |
| `+0x26` | `u16` | | a section's life, milliseconds |
| `+0x30` | track, 3 x `f16` | `+0x1a0` | a vector, taken as the sections' acceleration (object `+0x610`) `[unproven]` |
| `+0x50 + 0x18 n`, n 0..9 | track, 4 bytes | `+0x1c0 + 0x20 n` | two sets of five colours over a section's life: n 0 and 5 seed a new section's `+0x20` and `+0x30`, n 4 and 9 the oldest's |
| `+0x140`, five | track, `u8` | `+0x300` | a five-point curve over a section's life |
| `+0x1c0`, five | track, `u8` | `+0x350` | a five-point curve; its first value seeds a section's `+0x04` |
| `+0x238`, five | track, `u8` | `+0x3a0` | a five-point curve |
| `+0x2b8`, five | count, times `u32`, values `u16` | `+0x3f0` | a five-point `f16` curve; its first value seeds a section's `+0x08`, taken as the width `[unproven]` |
| `+0x330`, five | count, times `u32`, values `u8` | `+0x440` | a five-point curve |
| `+0x3b4` | `f32` | | how far the texture travels per metre a section moves |
| `+0x418` | track, `f16` | `+0x490` | |
| `+0x430` | `u8` | | when set, the four tracks below are bound |
| `+0x438`, `+0x450`, `+0x468`, `+0x480` | track, `f16` | `+0x4c0`, `+0x4b0`, `+0x4d0`, `+0x4a0` | |

`+0x28`, `+0x3b8`, `+0x3c8` and `+0x404` are read by the setup and the vertex builders and not named yet. The effect
record's own `+0x38` track binds to the object's `+0x60` as for an emitter.

### 11.2 The object (`0x6B0` bytes, vtable `0x140b643c0`)

Constructor `FUN_14031ce90`, on the emitter's base (`FUN_14032f450`). Slot 3 is the setup (`FUN_14031d490`), slot 6
the update (`FUN_14031ee60`), slot 7 the draw (`FUN_140323d50`).

- **The sections** live in a ring: the buffer at `+0x518`, its capacity at `+0x520`, a section's size at `+0x524`
  (`(points + 7) * 16` bytes), the oldest at `+0x528`, the next at `+0x52c`, the count at `+0x530`. `+0x55c` is the
  points in a section and `+0x600` is `1 / (points - 1)`. The capacity is
  `((+0x02 + 999) / +0x02 * life) / 1000 * 2 + 0x20` in mode 0 and `max(2, count + 1)` in mode 1.
- **A section**: `+0x04` and `+0x08` the seeded curve values, `+0x0c` the texture coordinate along the ribbon,
  `+0x14` a birth stamp, `+0x18` its life in milliseconds, `+0x20` and `+0x30` two colours, `+0x40` its velocity,
  `+0x50` its centre, and from `+0x70` its points (4 x `f32` each). `FUN_14031e520` takes the next slot of the ring
  and `FUN_14031e170` fills it.
- **Two templates**, at `+0x588` (the newest section) and `+0x590` (the oldest), are filled at setup from the first
  and the fifth value of the tracks above.
- **Moving a section** (`FUN_14031e5e0(object, section, dt)`): its points and centre move by `velocity * dt`, its
  texture coordinate drops by that step's length times the block's `+0x3b4`, and its velocity gains
  `dt * object + 0x610`.
- **Cross-sections 1 and 2** precompute, at `+0x560`, each point's share of the cross-section's length, the
  coordinate across the ribbon.
- **Setup** also sets the draw states at `+0x54c`, `+0x550` and `+0x554` from the material's blend mode (`+0x1c`:
  0, 1, 2 or 3).

### 11.3 Not read

The update (`FUN_14031ee60`: when a section is born, how the newest follows its bone, how the curves are applied by
age), the draw (`FUN_140323d50`) and its four vertex builders (`FUN_140321360`, `FUN_1403220c0`, `FUN_140322ce0`,
`FUN_140323590`), `FUN_14031e6b0`, `FUN_14031ea00`, `FUN_14031def0`, and the `RibbonVS` / `RibbonPS` shaders.
Openstar draws no ribbon (#419).
