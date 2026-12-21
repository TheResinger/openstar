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
  - FUN_14032ca60
  - FUN_1403174a0
  - FUN_140318840
  - FUN_140318300
  - FUN_140318540
  - FUN_1401c9800
---

# M3 Particle Emitters and Ribbons

Spell, impact and missile effects (`Art\FX\Model\...\*.m3`, the models `VisualEffect.modelAssetPath` and
`Spell4ClientMissile` name, see [spell-visuals-and-beams.md](spell-visuals-and-beams.md)) carry their particles inside
the `.m3`. This spec covers where they are in the file, how their fields are laid out, and how the client's CPU emitter
spawns and moves its particles. How it draws them is still to be traced (§9).

## 1. Shaders

`FUN_1402eb270` (the M3 renderer's set-up) loads, next to `ModelVS` / `ModelPS`:

- `Shaders\ParticleGPUVS.sho` (vertex) and `shaders\ParticlePS.sho` (pixel): particles. The name says the vertex
  shader places the particles on the GPU (expanding each into a quad). **PROVISIONAL**: not yet disassembled.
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
| `+0x1C` | `u32` | 0 = depth-sort the particles each frame (object `+0x430 = (rec+0x1C == 0)`) |
| `+0x28` | `u32` | with `+0x08 == 2`: the emitter's origin is moved to the ground height under it (the world's height query, `FUN_140314d80`). **PROVISIONAL** |
| `+0x30` | `f32` | **wind** influence: with `+0x08 == 2` (or emitter kind 2), the world's wind at the particle × this × dt is added to its velocity |
| `+0x38` | track, `u16` values | `[unproven]` |
| `+0x50` | track, `u8` values | the emitter's **on** switch: spawning runs while it is non-zero (`FUN_140318540`) |
| `+0x68` | `u16` | **force mask**: bit *i* makes the particles feel force field *i* of slot `0x308` (§7.2) |
| `+0x6C` | `u32` | non-zero: the particles **inherit the model's motion** (§7.3), with `+0x70` (`f32`, rate) and `+0x74` / `+0x78` (`f32`, the share kept at birth and at death) |
| `+0x7C` | `u32` | non-zero: the particles **follow the emitter**, by a share from `+0x80` (birth) to `+0x84` (death), clamped at 0 |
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

A track with one key is a constant. One with more keys gets an animator object that the instance evaluates each frame
(`FUN_14032fe20`) at the model's animation time, writing the value into the emitter object; the emitter reads the
current values (`FUN_1403146b0`) before it spawns.

## 5. Particle emitter block (`0xED0` bytes, `FUN_14030bcc0`)

| Offset | Type | Meaning |
|---|---|---|
| `+0x00` | `u8` | **kind**: 0 = CPU emitter (`0x590`-byte object, constructor `FUN_140312ff0`); 1 = a second implementation (`0x5A0` bytes, `FUN_140319e40`), probably the GPU one `[unproven]`; 2 = CPU emitter of **environment particles** (§7.4) |
| `+0x08` | `u16` | **spawn shape** (§6) |
| `+0x0A` | `u16` | flags: 1 = spread a burst evenly over the shape (lines and discs) instead of at random; 2 = mesh spawning tests a bounding box; 4 = mesh spawning is limited to the geosets in `+0x0C..+0x18` |
| `+0x0C..+0x18` | 4 × `u32` | geoset keys for flag 4 |
| `+0x08..+0x5F` | | the shape's parameter sub-block (`FUN_14030ba20`), optional offsets (`-1` = none) at `+0x28`, `+0x30`, `+0x38`, `+0x40`, `+0x48`, `+0x50`, `+0x58`; each shape reads its own (§6) |
| `+0x850` | `u32` | **kill axes**: bits 1, 2, 4 = X, Y, Z (§7.3) |
| `+0x854` | `f32` | the kill axes' tolerance |
| `+0x97C`, `+0x980`, `+0x982` | | read by `FUN_14032f8b0`, probably the texture sheet's frames `[unproven]` |
| `+0x998` | `u32` | 2 = the five curve groups from `+0x99C` are used (§5.2) |
| `+0xEA4` / `+0xEA8`, `+0xEAC` / `+0xEB0` | `u32` | kind 2's re-spawn interval ranges (§7.4) |
| `+0xEB8` | `u32` count, `+0xEC0` `i64` offset of that many `u16` | `[unproven]` |
| `+0xEC8` | `u32` | flags: 1 = particles fly at the **target point**; 2 = the target point is the track `+0x278` (otherwise the emitter's origin); 8 and `0x80` turn on the curve groups at `+0x6E8` and `+0x86C` |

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
| `+0x960` | | `+0x488` | `[unproven]` |

### 5.2 Curves over a particle's life

The rest of the block is curves of up to **five points**. Each starts with a `u16` point count (padded to 8), then five
value tracks, then five `u8` position tracks (`0` = birth, `255` = death; samples `0, 128, 255, …`). Each point's value
and position is itself a track, so a curve can change over the emitter's timeline. `FUN_140313c20` reads them each
frame. A curve is evaluated piecewise linearly over the points it has (`FUN_140318840`), at the particle's age
`(total life − remaining) / total life`; past the last point it holds the last value.

| Count | Values | Positions | Meaning |
|---|---|---|---|
| `+0x294` | `+0x298`, 2 × 5 × `u32` (stride `0x78`) | `+0x388` | **colour**: packed `0xAARRGGBB`-style, each byte `/ 255`, alpha forced to `0xFF` (`FUN_140318300`). Two sets, `[unproven]` why (two colours to pick between?) |
| `+0x400` | `+0x408`, `u8` | `+0x480` | probably **opacity** `[unproven]` |
| `+0x4F8` | `+0x500`, `f16` | `+0x578` | **size** multiplier (the bounds use max(this) × max size) |
| `+0x5F0` | `+0x5F8`, `f16` | `+0x670` | **speed** multiplier (§7.3) |
| `+0x6E8` | `+0x6F0`, `f32` | `+0x768` | `[unproven]`; only with `+0xEC8 & 8` |
| `+0x86C` | `+0x870`, `f16` | `+0x8E8` | `[unproven]`; only with `+0xEC8 & 0x80` |
| `+0x99C`, `+0xA90`, `+0xB88`, `+0xC80`, `+0xD78` | `+0x9A0`, `+0xA98`, `+0xB90`, `+0xC88`, `+0xD80`, `f16` | `+0xA18`, `+0xB10`, `+0xC08`, `+0xD00`, `+0xDF8` | `[unproven]`; only with `+0x998 == 2` |

The emitter's bounding radius is `max(size curve) × max size` (`+0x248`).

## 6. Spawn shapes (`+0x08`)

`FUN_14032da00` places a new particle. `rand(a, b)` is uniform. The shape's position is in the bone's frame; the bone's
matrix then takes it to world space.

| Shape | Parameters | Position |
|---|---|---|
| 0 | | the origin |
| 1 | `+0x28`: length `p0` | on the X axis, `rand(0, p0)` (or stepped evenly, flag 1) |
| 3 | `+0x38`: `p0`, `p1` | in the XZ rectangle `p0 × p1` |
| 4 | `+0x40`: `p0`, `p1`, `p2` | in the box `p0 × p1 × p2` |
| 5 | `+0x48`: 4 tracks | on the XZ disc: radius `rand(r0, r1)`, angle `rand(a0, a1)`, `(cos a · r, 0, sin a · r)` (stepped evenly with flag 1) |
| 6 | `+0x50` | in a sphere: a random direction (each component `rand(−1, 1)`, drawn again until non-zero, normalised) × `rand(p0, p1)` |
| 8, 10 | `+0x60` | on the surface of the own (8) or parent (10) model's mesh, triangles weighted by area |
| 9, 11 | `+0x60` | at the own (9) or parent (11) model's vertices |
| 12 | | along the path through the parent's attachment points (the list at `DAT_140af1508`) |
| 2, 7, other | | nothing spawns |

## 7. Simulation (the CPU emitter)

### 7.1 Spawning (`FUN_140314d80`, the object's update, vtable slot 6)

`dt` is the frame time in ms, clamped to 100.

1. While the `+0x50` switch is on, an accumulator gains `dt / randi(interval)`, scaled by the LOD and the particle
   quality setting (tables at `DAT_140c42510..DAT_140c42610`, `[unproven]` values).
2. Each whole unit spawns `randi(burst)` particles, so that live particles stay at most `min(max particles, 1024)`.
3. A particle (`0x1C` bytes, the object's array at `+0x460`):

| Offset | Type | Contents |
|---|---|---|
| `+0x00` | 3 × `f32` | position (world) |
| `+0x0C` | 3 × `f16` | velocity (`FUN_1401c9800` packs it) |
| `+0x12` | | `[unproven]` |
| `+0x14` | `i16` | remaining life, ms |
| `+0x16` | `i16` | total life, ms (`randi(lifetime)`) |
| `+0x18` | `i16` | size × 255 (`min(rand(size min, size max), 127)`) |
| `+0x1A` | `u16` | spawn counter (the emitter's running count) |

4. **Velocity at birth** (`FUN_14032da00`). `cone(v, a, b)` (`FUN_14032ca60`) tilts `v` by a random angle `rand(a, b)`
   and turns it by a random angle around `v` (`rand(0, 2π)`), keeping its length.
   - With `+0xEC8 & 1`: `v = speed × normalise(target − position)`.
   - Otherwise, in the bone's frame:
     `v = radial speed × cone(normalise(local position), radial cone) + speed × cone(emit direction, cone)`,
     rotated to world, then `+ cone(extra velocity, cone)`.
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
3. `x += v × speed curve(age) × t`. (Kind 2 adds its drift, §7.4.)
4. **Inherit motion** (`rec+0x6C`): if the model moved this frame, `x += model motion × k`, with
   `k = max(0, 1 − (t × rec+0x70 / frame motion) × (1 − lerp(rec+0x74, rec+0x78, age)))` `[unproven]` exact meaning
   of the instance values (`+0xB0` vector and vtable slot 11 scalar).
5. **Follow the emitter** (`rec+0x7C`): `x += emitter motion × max(0, lerp(rec+0x80, rec+0x84, age))`.
6. **Kill axes** (`+0x850`): for each axis on, the particle has arrived if that coordinate changed sign this step
   (`old × new ≤ 0`, as the code reads; `[unproven]` why against 0 rather than the target) or is within `+0x854` of the
   target point's; when it has arrived on every axis on, its life is set to 0.
7. `remaining life −= dt`. A particle at 0 or below is removed (the last particle takes its slot).

### 7.4 Environment particles (kind 2)

Positions wrap into ±10 units of the emitter (`fmod` of 20, `FUN_140314d80`), so the particles fill the space around
the camera. The emitter re-spawns its position at random on an interval (`randi(+0xEAC, +0xEB0)`, then
`randi(+0xEA4, +0xEA8)` in turn), moving smoothly between them (object `+0x550`, added to every particle's step).

## 8. Instance hooks

The CPU emitter's vtable (`0x140b64260`): slot 3 `FUN_1403133c0` sizes the particle array
(`min(max particles, mean lifetime × mean burst / mean interval × 1.05, 1024)`); slot 6 the update (§7.1); slot 7
`FUN_140315e90`, probably the draw (§9).

## 9. Not yet traced

- The draw: `FUN_140315e90`, `ParticleGPUVS` / `ParticlePS` (per-vertex format, billboarding, texture sheet from
  `FUN_14032f8b0`, blending, how the colour, opacity and size curves are applied).
- The base acceleration (object `+0x70`) and the inherit-motion inputs.
- Emitter kind 1 (`FUN_140319e40`).
- The ribbon block (`0x4B0`) and `RibbonVS` / `RibbonPS`.
- The `0x318` records.
- `particle.envParticleScale` (console variable) and `VisualEffect.particle*` columns.
