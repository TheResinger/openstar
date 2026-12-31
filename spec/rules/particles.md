---
title: M3 Particle Emitters and Ribbons
status: partial
date: 2026-12-22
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
  - FUN_14031d0c0
  - FUN_14031d490
  - FUN_14031ec20
  - FUN_14031e520
  - FUN_14031e170
  - FUN_14031e5e0
  - FUN_14031e6b0
  - FUN_14031ea00
  - FUN_14031def0
  - FUN_14031dea0
  - FUN_14031e150
  - FUN_14031ee60
  - FUN_140323d50
  - FUN_140321360
  - FUN_1403220c0
  - FUN_140322ce0
  - FUN_140323590
  - FUN_140325530
  - FUN_14032f450
  - FUN_14032f8b0
  - FUN_14032fe20
  - FUN_140262750
  - FUN_140262900
  - FUN_1401c3280
---

# M3 Particle Emitters and Ribbons

Spell, impact and missile effects (`Art\FX\Model\...\*.m3`, the models `VisualEffect.modelAssetPath` and
`Spell4ClientMissile` name, see [spell-visuals-and-beams.md](spell-visuals-and-beams.md)) carry their particles inside
the `.m3`. This spec covers where they are in the file, how their fields are laid out, and how the client's CPU emitter
spawns, moves and draws its particles, and (§11) how the ribbons beside them are built and drawn.

## 1. Shaders

`FUN_1402eb270` (the M3 renderer's set-up) loads, next to `ModelVS` / `ModelPS`:

- `Shaders\ParticleGPUVS.sho` (vertex) and `shaders\ParticlePS.sho` (pixel): particles (§9). Each `.sho` names the
  per-profile archives (`ParticleGPUVS.vs_4_0.sho`, 608 variants behind 2700 keys; `ParticlePS.ps_4_0.sho`, 2640
  variants behind 5760 keys). They are STGT v3 archives like `ModelPS` (`ARCHITECTURE.md`): a `u64` variant count at
  `+0x08`, the key count at `+0x18` and the `u32` key → variant map at `+0x20` (`+0x50`), and `(u64 size, u64 offset)`
  per variant from `+0x50`, relative to the first `DXBC`.
- `shaders\RibbonVS.sho` / `shaders\RibbonPS.sho`: ribbons (trails and beams, §11.7, §11.8). The same archives:
  6 variants behind 12 keys, 1320 behind 5760.

## 2. Where they are in the file

`FUN_14030cac0` validates an M3 and turns every header slot's offset into a pointer. Each slot is a `u32` count at the
slot and an `i64` offset at `slot + 8`, measured from the end of the `0x630`-byte header (as for every other slot). A
record table's nested data is measured from the end of the table, rounded up to 16 bytes.

| Header slot | Record size | Per-record fix-up | Contents |
|---|---|---|---|
| `0x2F8` | `0xA0` (160) | `FUN_14030c6a0` | **effects**: one per emitter or ribbon (§3) |
| `0x308` | `0x50` (80) | `FUN_14030f4e0` | **force fields** the particles feel (§7.2) |
| `0x318` | `0x190` (400) | `FUN_14030c7d0` | the model's **lights** ([model-lights.md](model-lights.md) §1) |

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
| `+0x18` | `u16` | **lighting**: 0 = unlit; 1 = lit by the scene's SH ambient and sun, per vertex (§9.2) or by a normal map (§9.3); 2 = the same with a specular |
| `+0x1C` | `u32` | **blend mode** (§9.3): 0 = alpha blend, depth-sorted each frame (object `+0x430 = (rec+0x1C == 0)`); 1 = multiply; 2 = additive; 3 = 2× multiply |
| `+0x20` | `u32` | depth state: non-zero passes 1, zero 7 to the device (`[unproven]` meaning) |
| `+0x24` | `u32` | passed to the device (vtable `+0x198`), `[unproven]` |
| `+0x28` | `u32` | with `+0x08 == 2`: the emitter's origin is moved to the ground height under it (the world's height query, `FUN_140314d80`). **PROVISIONAL** |
| `+0x2C` | `u32` | the **random seed** of the emitter or ribbon; 0 takes one from the performance counter (`FUN_14032f6f0`) `[code]` |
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
| `+0x01` | `u8` | **quad orientation** (§9.2): 0 = facing the camera; 1 = flat in the world's horizontal plane; 2 = upright, turning about the vertical; 3 = in the XY plane of the world's axes; 4 = in the XY plane of the bone's |
| `+0x08` | `u16` | **spawn shape** (§6) |
| `+0x0A` | `u16` | flags: 1 = spread a burst evenly over the shape (lines and discs) instead of at random; 2 = mesh spawning tests a bounding box; 4 = mesh spawning is limited to the geosets in `+0x0C..+0x18` |
| `+0x0C..+0x18` | 4 × `u32` | geoset keys for flag 4 |
| `+0x20..+0x67` | `i64` × 9 | the shape's parameter sub-blocks (`FUN_14030ba20`, below); each shape reads its own (§6) |
| `+0x290`, `+0x7E0`, `+0x7F0..+0x7F8`, `+0x800` | `f32` | the light of a normal-mapped emitter (§9.3): the turn to the spherical normal, the specular power, its colour, the unlit share |
| `+0x804` | `u16` | **rotation**: 0 = spin about the view axis only; 1, 2 = rotate about all three axes, in one of two orders (§9.2) |
| `+0x808..+0x84C` | 9 × (`f32` min, `f32` max) | **rotation ranges** (§9.1): angle, speed, acceleration for the Z axis (`+0x808`, `+0x810`, `+0x818`), X (`+0x820`, `+0x828`, `+0x830`) and Y (`+0x838`, `+0x840`, `+0x848`). Samples: angle `0..2π`, speed `±0.87` rad/s |
| `+0x850` | `u32` | **kill axes**: bits 1, 2, 4 = X, Y, Z (§7.3) |
| `+0x854` | `f32` | the kill axes' tolerance |
| `+0x858` | `u8` | **pulse**: 1 = the size, 2 = the opacity follows a triangle wave between `+0x864` and `+0x868` (`f32`), period `randi(+0x85C, +0x860)` ms per particle |
| `+0x978` | `u16` | **texture** (t0): index into the model's textures (instance `+0x420`, `0x18` each; header `+0x1C0` the count); out of range = none |
| `+0x97C` | `f32` | the texture's **rotation** about its centre, radians (sample `π/2`), after the flips of `+0x980` / `+0x982` (`FUN_14032f8b0`, §11.7) |
| `+0x980`, `+0x982` | `u16` | **flip U / V**: 1 = at random per particle; another non-zero value = always (pixel constant `−1`) |
| `+0x984` | `u16` | **texture blend** (§9.3): 0 = none; 1 = blend from t0 to t1 over life through a dissolve map (t2); 2 = dissolve the alpha by t2; 3 and 4 = the same two with no map |
| `+0x988` / `+0x98C` | `f32` | the blend's life range (age `0..1`) |
| `+0x990` | `f32` | the blend's sharpness |
| `+0x994`, `+0x996`, `+0x99A` | `u16` | textures t1, t2 and t4 (`0xFFFF` = none) |
| `+0x998` | `u16` | 1 = t4 is a normal map (§9.3); 2 = the curve groups from `+0x99C` and `+0xD78` are read (§5.2); also part of both shader keys |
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
kinds (`FUN_140315e40`, §9.2 step 3); `0x100` makes such a quad's length follow the speed; `0x800` the **texture sheet animates**; `0x1000` it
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
| `+0x140` | 3×`f16` | `+0x290` | **extra velocity**, added in the particles' space (§7.0) after the bone's rotation |
| `+0x158` / `+0x170` | `f16` | `+0x2B0` / `+0x2C0` | **speed scale**, min / max: the whole spawn velocity is multiplied by one draw |
| `+0x188` | 3×`f16` | `+0x2D0` | **acceleration** (gravity), along the world's axes; brought into the particles' space each frame (object `+0x3B0`, §7.0) |
| `+0x1A0` / `+0x1B8` | `f16` | `+0x2F0` / `+0x300` | **cone angle**, radians, min / max, around the emit direction (and the extra velocity) |
| `+0x1D0` | `f16` | `+0x310` | **speed** along the emit direction (or toward the target point) |
| `+0x1E8` / `+0x200` | `f16` | `+0x320` / `+0x330` | cone angle, min / max, around the outward (radial) direction |
| `+0x218` | `f16` | `+0x340` | **radial speed**, outward from the shape's centre |
| `+0x230` / `+0x248` | `f16` | `+0x350` / `+0x360` | **size**, min / max (one draw per particle) |
| `+0x260` | `u32` | `+0x260` | **maximum live particles** (capped at 1024) |
| `+0x278` | 3×`f32` | `+0x370` | target point, in the emitter's frame (flag `+0xEC8 & 2`) |
| `+0x960` | `f16` | `+0x488` | the **length** of a velocity-aligned quad, as a multiple of its size (§9.2; `FUN_140317ec0` at `0x1403140ec`) |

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
| `+0x86C` | `+0x870`, `f16` | `+0x8E8` | the **stretch** of velocity-aligned quads (`+0xEC8 & 0x80`): multiplies their length |
| `+0xD78` | `+0xD80`, `f16` | `+0xDF8` | sent to the vertex shader (`.w` beside the pivot), which the variants of `+0x998 == 0` do not read; read with `+0x998 == 2` |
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

### 7.0 The bone's matrix and the space the particles live in `[code]`

"The bone's matrix" is everywhere the bone's **skinning matrix** in the scene, instance `+0x338[bone]` = inverse bind ×
pose × instance (`FUN_140300fd0`; `spell-animation.md`, "Where a model sits at its point"), not its pose alone. The
inverse bind so gives an effect a size, a turn and a place its tracks do not have: a scale track without keys is 1, and
the size a bone was made with stands only in its inverse bind. `Energy_CosmicAnomaly_Buff_GRN.m3` has quads of 25 to
40 on a bone without tracks whose inverse bind is 0.1035: 2.6 to 4 before the size curve, not 25 to 40.

`rec+0x08` picks the space. The update (`0x14030521a..0x1403053d2`, slot 6) and the draw (`0x14032c7d2..0x14032c9ac`,
slot 7) get:

| Mode | The particles live in | Update: the bone, world → space | Draw |
|---|---|---|---|
| 0 | the bone's space, and go with it | identity, the inverse of the bone's matrix | through the bone's matrix |
| 1 | the model's space, and go with it | bone × the instance's inverse (`+0x530`), that inverse | through the instance's (`+0x50`) |
| 2 | the world | bone, identity | as they are |

The update's fourth argument turns the acceleration (`+0x3B0`): it is world → space, so the acceleration is along the
world's axes in every mode, whatever the bone's turn and size. The force fields and the ribbons' chain bones go by the
skinning matrices too (`0x140315186`, `0x14031f380`).

The draw's second argument is the bone's matrix in **all** modes (`rbp` at `0x14032c7df`), and the length of its first
row (`0x140316240`; `FUN_140323d50` alike) is the `scale` of §9.2 and §11.6.

A bone the host holds in place (instance vtable `+0x1e8`, a beam's ends) has its skinning matrix itself written
(`0x140301cd7`, `0x140301d47`), so its inverse bind does not count.

`[data]` Of the 20099 effects of the 4305 models under `Art/FX`: 4985 of mode 0, 766 of mode 1, 14348 of mode 2; 8091
are on a bone whose inverse bind has a size (in 1326 models), 5076 on one it moves, and 5059 on one it only turns. No
effect's bone lacks an inverse bind.

**PROVISIONAL**: an environment emitter (kind 2) of mode 2 (one file) is taken as mode 0; its box is put back by the
emitter's motion brought into the bone's axes, where the client takes off the instance's `+0xB0` as it is.

### 7.1 Spawning (`FUN_140314d80`, the object's update, vtable slot 6)

`dt` is the frame time in ms, clamped to 100.

First the live particles are stepped (§7.3), from the last; one whose life is then below 1 is replaced by the last.
Then, when the `+0x50` switch is on:

1. If it was off last frame, the accumulator (object `+0x420`) is raised to at least 1, so a switch turning on spawns
   at once. A switch with one key is set when the object is made and never counts as turning on.
2. The interval is drawn, `randi(interval)`; when that is below 1 it is 1, otherwise the client draws it again. The
   accumulator gains `dt / interval`, scaled by the LOD and the particle quality setting (tables at
   `DAT_140c42510..DAT_140c42610`, `[unproven]` values). The table at `DAT_140c42610` is the console variable
   `particle.envParticleScale` (1.0 by default), applied when the object's byte `+0x426` is 0. The scale is on the
   accumulator's gain, so a burst keeps its `randi(burst)` and the live particles their most; bursts only come further
   apart. The sky files' snow is thinned by it (`[capture]`, `weather.md` §7). What the byte `+0x426` is and who sets
   it is `[unproven]`, and with it which other emitters the scale thins (a spell's, a placed prop's). The Options
   screen calls it "Particle Scale" and says it "Sets the amount of particles to show on campfires and such" (texts
   630661 and 632506, `[data]`), and offers 1, 0.5, 0.25 and 0.1 (`Options.lua`, `OnParticleScaleRadio`).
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
| `+0x08`, `+0x20`, `+0x38` | track, `f16` | strength, inner radius, outer radius `[data]` |

Their animated parameters live on the instance (`+0x588`, `0x48` bytes each): `+0x08` strength, `+0x1C` inner and
`+0x30` outer radius. The falloff `f` is 1 inside the inner radius, 0 past the outer, linear between (a step at the
inner radius when the two are equal).

- **Point**: the bone's position. Distance `d` from the particle; the push is toward the point, `(p − x) / d`. A
  negative strength repels.
- **Plane**: the bone's own Y = 0 (the second row of its inverse matrix), `d = |n·x + w|`; the push is toward the plane (`−n` on its front, `n` behind).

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
kill axes on. The follow term's emitter motion is the object's `+0x120`, the bone's motion this frame; with mode 2 the
object's `+0xC0`, the model's (instance `+0xB0`, turned into the particles' space), is taken off it (`FUN_14032fe20`)
`[code]`. Openstar's ribbons do so, its emitters do not yet.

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
2. **Rotation**: `angle = angle0 + speed × t + ½ × acceleration × t²` (Z only, or all three axes with `+0x804`: about Z, then X, then Y with 1; about Z, then Y, then X with 2; keys 1510 and
   1520 `[code]`).
3. **Quad**: the particle's position goes to view space. The corner is offset by
   `(pivot − corner UV) × scale × size × size curve` along the rotated axes. `scale` is the length of the
   first row of the bone's matrix (§7.0). The axes depend on the orientation (`+0x01`), below. With velocity alignment (`+0xEC8 & 0x80`) neither the orientation nor the rotation counts: keys
   `60` to `89` share two variants. The quad lies along the velocity `v` as it runs in view space, depth and all:
   - along: `v̂`, for a corner V above the pivot, `size × size curve × stretch curve × +0x960` long in full, and with
     `0x100` × `speed curve × |v|` as well (constant `[42].x`; without it the speed does not count);
   - across: `normalize(v.y, −v.x, 0)`, or the screen's X where `v̂.z > 0.99`, **half** of `size × size curve` wide.

   `FUN_140315e40` gives the kind that goes in the key: 0 without `0x80`, 4 with `0x600`, 2 with `0x400`, 3 with
   `0x200`, else 1. Kind 2 caps the length at the way come, `|v × speed curve × t + ½ × acceleration × t²|`; kind 3 at the
   distance to the target point; kind 4 at both. `[code]` The compiled variants 60, 64, 68 and 72 (keys 60, 120, 180 and
   240), with the constants `0x1403166d8` to `0x1403167a7` write.

   **The orientation's axes** `[code]`, the variants of keys 0, 2, 4, 6 and 8 (twice the orientation; 10 more with
   rotation 1, 20 more with 2). With `U` and `V` the turned quad's first two columns (step 2, all three rotations), the
   corner is at `P + (corner.u − pivot.u) × size × U' + (pivot.v − corner.v) × size × V'`:

   | Orientation | `U'`, `V'` in view space | Constants |
   |---|---|---|
   | 0, facing the camera | `U`, `V` themselves | |
   | 1, flat | the turned quad laid down (its up toward −Z) through the matrix that also takes the particle's place to the view, each made unit | `cb0[7..9]` |
   | 2, upright | across from the camera's direction, up the vertical | `cb0[13..15]`, then `cb0[4..6]` |
   | 3 | `U`, `V` through a matrix taken as a pure turn (not made unit again) | `cb0[4..6]` |
   | 4 | `U`, `V` through a matrix with a size, each made unit | `cb0[16..18]` |

   So neither 3 nor 4 faces the camera: the quad lies in the XY plane of a frame that stays put when the camera turns.
   Which frame follows from the other variants. `cb0[13..15]` takes the particles' space to the world, as key 4 goes
   through it and then `cb0[4..6]` to the view: `[4..6]` is the view's turn, so 3 lies by the **world's** axes. `[7..9]` is the
   particles' space to the view. What is left for `[16..18]` is the other matrix the draw is given (§7.0), the
   **bone's**, taken to the view. **PROVISIONAL**: the write of `[16..18]` in `FUN_140315e90` was not read; the data agrees.

   `[data]` Of the 18530 emitters under `Art\FX`, 33 have orientation 3 and 267 have 4, 19 of them velocity-aligned, which makes the
   orientation not count. `RingUp_Revolver_noLensflare_GRN.m3` and `RingFlat_Revolver_noLensflare_GRN.m3`, the same ring standing
   and lying, differ in 4 and 1. The green field of the Medic's Annihilation (`Spell4` 41624,
   `Field_GridFlashingSquares_14ml_6mw_GRN.m3`) is squares of orientation 4, rotation 1 and a fixed X angle of π/2: they lie on
   the ground in rows along the way the caster faced.
4. **Colour**: `lerp(colour A(a), colour B(a), colour mix)`; **alpha**: `opacity(a) × the effect's opacity`
   (object `+0x418`, `+0x20`).
5. **Pulse** (`+0x858`): `p = 1 − |2 × frac(age ms / period) − 1|`, `lerp(+0x864, +0x868, p)` multiplies the size (1) or
   the alpha (2).
6. **UV**: the corner UV goes through the emitter's UV transform (object `+0x440` / `+0x450`). It is flipped about 0.5
   by the variation's signs and multiplied by the frame size (`+0xE7C`, `+0xE80`). With an animated sheet (`0x800`),
   `frame = floor(age ms / +0xE78) + first frame`. That frame wraps by the frame count (with `0x1000`) or holds at the
   last. Its column is `frame mod 2^+0xE84` and its row `floor(frame / 2^+0xE84)`, added before the frame-size scale.
   A cell past the texture's edge is taken to come round again, as with a repeating sampler (**PROVISIONAL**: the
   client goes by the texture's own address flags, `spell-animation.md` §5.1, which Openstar's particles do not read).
   `Art\FX\Model\OT\Stun\Stun_15.m3` needs it: its three emitters have no `0x800`, a `1 × 1` frame, one frame and a
   first frame of 1.
7. **Lighting** (`rec+0x18` 1 or 2, `+0x998` other than 1; keys 300, 310, 360 and 600): colour × (SH ambient (9
   coefficients) + sun × `saturate(n · sun direction)`). The normal is the unit vector from the target point to the vertex
   with `+0xEC8 & 4`, otherwise the quad's own, below. With `+0x998 = 1` the vertex colour stays unlit and the pixel
   shader lights it (§9.3).
8. **The quad's frame**, in view space, for the light: a normal and a tangent. `[code]`
   - facing the camera: with the turn `M` of step 2 (columns: where U, up and the view axis go), the tangent is `M`'s
     **first row** and the normal its **last row**, not its columns. With `+0x804 = 0` that is `(cos, −sin, 0)` and the view
     axis (keys 1501, 1510, 1520);
   - velocity-aligned: the tangent is the across axis, the normal `across × v̂`, on the camera's side (key 1581);
   - flat (orientation 1): rows again, the first and second of the view's turn × the quad's (key 1502);
   - upright (2): the quad's true normal, and `cos × across − sin × up` (key 1504);
   - in a plane (3 and 4): `M`'s first and last rows through the orientation's matrix, not made unit (keys 1506, 1508, 1516
     and 1518). Two emitters of 4 are lit, none of 3 `[data]`.

### 9.3 Pixel shader (`ParticlePS`, base variants)

`c = t0(uv) × vertex colour`. The draw (`FUN_140315e90`) sets constant `cb0[20]` to the instance's tint (instance
`+0x100..0x10C`) when its `w` (`+0x10C`) is not 0, else to (1, 1, 1, 0), times the effect's intensity (object `+0x60`, the
record's `+0x38` track, §3; all four parts, so a 0 draws black and an additive effect not at all).
With `cb0[20].w ≠ 0`, `c.rgb` becomes the luminance `0.21 R + 0.72 G + 0.07 B` × `cb0[20].rgb`; else `c.rgb` is
multiplied by `cb0[20].rgb`. Alpha is not tinted. A spell's effect model takes its tint from
`VisualEffect.particleDiffuseColor` (`spec/rules/spell-animation.md` §5).

- **Normal-mapped light** (`rec+0x18` 1 or 2 with `+0x998 = 1`; keys 1124 and 1284, constants `0x140316e53` to
  `0x1403170c1`) `[code]`. It comes before the tint. With `T` and `N` the quad's tangent and normal and `B = N × T`:
  1. `m = normalize(t4.(a, g, b) × 2 − 1)`; `n = m.x × T × s.x + m.y × B × s.y + m.z × N`, not made unit again. `s` is −1
     where the texture is flipped (`+0x980`, `+0x982`), else 1. With `+0xEC8 & 4` (key 1764) `n` goes through the frame a
     second time: `n.x × T + n.y × B × s.y + n.z × lerp(N, the unit vector from the target point, +0x290)`.
  2. `lit = c × (SH(n) + sun × saturate(n · l) × shadow)`, then `lerp(lit, c, +0x800)`: `+0x800` is the share of the colour
     the light leaves alone. `shadow` is the draw's `+0x2C`.
  3. Lighting 2 only: `k = saturate(n · h)^(+0x7E0) × min(16 × saturate(n · l), 1) × shadow`, `h` halfway between the sun and the
     eye. It adds `t4.r × (+0x7F0..+0x7F8) × the sun's specular colour × k`, and the alpha is at least
     `t4.r × the vertex's alpha × k`, past the near and soft fades below.
- **Near fade**: `alpha ×= saturate(−z × k0 + k1)`, `(k0, k1) = (1, 0)` for normal emitters (gone within 1 unit of
  the camera) and `(−1/3, 10/3)` for kind 2 (environment particles fade out from 7 to 10 units away).
- **Soft particles**: `alpha ×= saturate((scene depth − particle depth) / rec+0x88)`.
- **Fog** (with `F`): the distance and height fog factor `f` takes the colour toward what the blend mode leaves
  unchanged, so fogged particles vanish:

| `rec+0x1C` | Output `rgb` | Blend (from the math; the ribbons' setup passes the same factors, §11.9) |
|---|---|---|
| 0 | `lerp(c, fog colour (t5), f)`, alpha out | alpha blend, sorted |
| 1 | `1 + a × (lerp(c, 1, f) − 1)` | multiply |
| 2 | `c × (1 − f)`, alpha out | additive (`src × alpha + dst`) |
| 3 | `0.5 + a × (lerp(c, 0.5, f) − 0.5)` | 2× multiply |

- **Texture blend** (`+0x984`, keys 34, 66, 98 and 130 unlit and additive; first of all, before the vertex colour): with `a`
  the age and `x = (a − +0x988) / (+0x98C − +0x988)`,

  | Mode | `k` | Result |
  |---:|---|---|
  | 1 | `saturate(x / t2.r)` | `lerp(t0, t1, k')`, all four parts |
  | 2 | `saturate(x / t2.a)` | `t0` with its alpha × `(1 − k')` |
  | 3 | `saturate(x)` | as 1 |
  | 4 | `saturate(x)` | as 2 |

  and `k' = saturate((k − 0.5) × +0x990 + 0.5)`. The maps are read at the particle's own UV. Modes 3 and 4 are sharpened too,
  unlike a ribbon's (§11.8). `[data]` 1,811 emitters under `Art\FX` have one: 17 have mode 1, 409 mode 2, 1,378 mode 3
  and 7 mode 4; none has an empty range, and none of mode 1 is lit. The splash of the Medic's Fissure
  (`PBAE_SquatCube_*_V2_GRN.m3`) is mode 2: 50 quads that grow to some 28 m, eaten away by `Water_Splash_01.tex`.

### 9.4 Checked against the client

`[capture]` In the unmodified client (build 16042, in the world, casting), at `FUN_140315e90`'s entry the object's `+0x60`
read 1.0 in most draws, else 2.0, 0.75, 1.2, 1.25, 1.75, 0.6, and values moving between 2.0 and 3.5; hardware write
watchpoints on `+0x60` of new objects (after `FUN_14032f450`) caught `FUN_140317ec0` writing the constants and
`FUN_140318b80` / `FUN_1403091c0` the moving ones, bound from `FUN_140313c20`. The models' `+0x38` tracks hold the same
values (a sample of 152 spell effects: 140 constants, the rest a 2.0 → 3.5 or 1.0 → 2.0 pulse; none without keys).

`[data]` 6569 of the 18530 emitters of the models under `Art\FX` are velocity-aligned: 6551 of kind 1 and 18 of kind 2.
282 of them take the length from the speed. `+0x960` is 1 on a quarter of
them, and from 0.25 to 7.5 on most others.

Telekinetic Strike's swords (`Spell4` 32893, `noBirthMSL_CastTime_6Swords_BLU.m3`) against screenshots of the client on
the same map at the same hour: each sword's glow is such a quad, 1 m across and 2 to 5 m along the blade, 12 % opaque.
Drawn so, their brightness matches; as a 2 m disc they washed the swords out.

`[data]` 5,722 emitters of the shipped models are lit, 4,027 with lighting 1 and 1,695 with 2; all but 268 have the normal
map (`+0x998 = 1`).

The snow of the Landing Site (`Snow_HeavyDirectional_WTE.m3`, world 426 at 4126.6, −721.5, −5408.0) against 18 screenshots of the
client with the same field of view (`camera.fovY` 120) at the same place: the flakes (lighting 2, normal map
`Normal\Snow_Clump_01.tex`, unlit share 0.5) are grey-blue and shaded there. The brightest pixel of the spots larger than 60 pixels, dots
included, is (117, 137, 203) in the median; Openstar's was (167, 179, 237) with unlit flakes and is (128, 160, 232) with
the light above. Count and size agree (`weather.md` §7; the client's particle scale was not written down for that
comparison).

## 10. Not yet traced

- The device's depth and other states behind `rec+0x20` and `rec+0x24` (vtable `+0x190`, `+0x198`; §11.9 has the
  likely reading).
- The vertex constants' matrices by name (view, projection; those of the orientations are inferred, §9.2 step 3), the SH
  block (`FUN_140262d50`; the fog's is in `fog.md` §3), the target point the velocity kinds 3 and 4 measure to (constant
  `[21]`; no model under `Art\FX` has them, Openstar draws them as 1 and 2), the `+0x998` curves, `+0xD78`, the
  water-depth variant.
- What sets the draw's `+0x2C`, the shadow on lit particles (Openstar takes it as 1). **PROVISIONAL**
- The flat quads (orientation 1): key 1502 lays the corner's up toward −Z `[code]`; Openstar lays it toward +Z,
  which mirrors them. The −Z is that of the particles' space (`cb0[7..9]`, §9.2 step 3), not the world's, where Openstar takes
  the world's: the 381 emitters of modes 0 and 1 `[data]` go with their bone's or model's turn in the client.
- The base acceleration (object `+0x70`) and the inherit-motion inputs.
- In the vertex shader: which way the corner UV's V runs on the screen (taken as down).
- Emitter kind 1 (`FUN_140319e40`).
- Ribbons: what §11.10 and §11.11 list.
- `VisualEffect.particle*` columns but the tint (§9.3).

## 11. Ribbons

A ribbon is a strip of cross-sections (**sections**). In mode 0 a moving point leaves them behind, and they age and
die: a trail. In mode 1 a fixed number of them spans two bones: a beam. The object keeps the sections in a ring; each
frame the update ages, moves and adds sections, and the draw turns them into triangles on the CPU. `[code]` unless
marked. "block" is the file block of §11.1, "rec" the effect record (§3), "object" the `0x6B0`-byte object (§11.2).
What Openstar builds of it is in §11.11.

### 11.1 The ribbon block (`0x4B0` bytes, `FUN_14030c3d0`)

The effect record's `+0x98` points at it; its tracks and point list are measured from the block's end. The tracks are
bound by `FUN_14031ec20`; "object" is where. Every ribbon of the shipped models resolves with this layout, and the
bytes the table leaves out are zero in all of them, `+0x3F8` apart. `[data]`

| Offset | Type | Object | Field |
|-------:|------|-------:|-------|
| `+0x00` | `u8` | | **mode**: 0 = sections are born over time, 1 = a chain of `+0x02` sections between two bones |
| `+0x02` | `u16` | | mode 0: ms between births; mode 1: the section count (setup adds 1 to an even one) |
| `+0x04` | `u8` | | **cross-section** (§11.6): 0 = one point, a strip turned to the camera; 1 = the point list; 2 = the point list as two separate strips, its first and second half; 3 = a spline through the point list; 4 = the parent model's attachment points 27..30 |
| `+0x08`, `+0x10` | `u32`, offset | | the **point list**, 3 × `f32` each, in the bone's frame |
| `+0x18` | 3 × `f32` | | the section's **centre**, in the bone's frame; the width scales the points about it |
| `+0x24` | `u16` | | cross-section 3: how many points the spline is sampled at |
| `+0x26` | `u16` | | a section's **life**, ms |
| `+0x28` | `u32` | | **flags**, below |
| `+0x30` | track, 3 × `f16` | `+0x1A0` | the sections' **acceleration** (turned by the update's fourth argument into object `+0x610`) |
| `+0x48` | `u16` | | how many of the five **colour** points are used |
| `+0x50`, five | track, 4 bytes | `+0x1C0` | colour set A (`0x00RRGGBB`; the reader forces alpha to 1, `FUN_140318300`) |
| `+0xC8`, five | track, 4 bytes | `+0x260` | colour set B, used with flag `0x20` |
| `+0x140`, five | track, `u8` / 255 | `+0x300` | the colour points' positions in the life, for both sets |
| `+0x1B8`, `+0x1C0`, `+0x238` | count, five tracks `u8` / 255, five `u8` / 255 | `+0x350`, `+0x3A0` | **opacity**: count, values, positions |
| `+0x2B0`, `+0x2B8`, `+0x330` | count, five tracks `f16`, five `u8` / 255 | `+0x3F0`, `+0x440` | **width**: count, values, positions. Metres in cross-section 0, otherwise a scale about the centre |
| `+0x3A8` | `f32` | | flag `0x40`: the reference speed, m/s |
| `+0x3AC`, `+0x3B0` | `f32` | | flag `0x40`: the extra ageing at that speed, at birth and at death |
| `+0x3B4` | `f32` | | texture U per metre along the ribbon |
| `+0x3B8` | `f32` | | texture repeats across the ribbon (not in cross-section 0) |
| `+0x3BC`, `+0x3C0` | `f32` | `+0x574`, `+0x578` | texture scroll, U and V per second |
| `+0x3C4` | `u16` | | texture t0, an index into the model's textures (out of range = none, for each of the four) |
| `+0x3C8` | `f32` | `+0x4F0`, `+0x500` | the texture's rotation, radians (§11.7) |
| `+0x3CC` | `u16` | | texture blend 0..4 (§11.8) |
| `+0x3D0`, `+0x3D4` | `f32` | | the blend's range, over the **remaining** life (1 = new, 0 = dead) |
| `+0x3D8` | `f32` | | the blend's sharpness |
| `+0x3DC`, `+0x3DE` | `u16` | | textures t1 and t2 (`0xFFFF` = none) |
| `+0x3E0`, `+0x3E4` | `u32` | `+0x57C` | the texture sheet's first frame, min / max, drawn once at setup |
| `+0x3E8` | `u32` | | ms per frame |
| `+0x3EC`, `+0x3F0` | `f32` | | a frame's size in UV |
| `+0x3F4` | `u32` | | log2 of the sheet's columns |
| `+0x3F8` | `u32` | | not read; log2 of the rows by its values `[data]` |
| `+0x3FC` | `u32` | | the sheet's frame count |
| `+0x400` | `f32` | | specular power (surface 1 with lighting 2) |
| `+0x404` | `u16` | | **surface**, what the map t4 does: 0 nothing, 1 a normal map, 2 distorts the texture |
| `+0x406` | `u16` | | texture t4 |
| `+0x408`, `+0x40C`, `+0x410` | `f32` | `+0x5C0`, `+0x5C4`, `+0x5C8` | the distortion map's scroll U, V per second and its turn, radians per second |
| `+0x418` | track, `f16` | `+0x490` | the distortion's strength |
| `+0x430` | `u8` | | **wave** (§11.6): 0 none, 1 moves the texture across, 2 moves the ribbon sideways. The four tracks below are bound when it is set |
| `+0x438` | track, `f16` | `+0x4C0` | the wave's amplitude |
| `+0x450` | track, `f16` | `+0x4B0` | the wave's phase along the ribbon, radians |
| `+0x468` | track, `f16` | `+0x4D0` | the wave's phase per ms |
| `+0x480` | track, `f16` | `+0x4A0` | the distance from an end within which the wave fades, m |
| `+0x498` | `f32` | | mode 1: how strongly the chain bends, × the distance between its bones |
| `+0x49C`, `+0x49E` | `u16` | | mode 1: bones A (the newest end) and B (the oldest end) |
| `+0x4A0`, `+0x4A2` | `u16` | | mode 1: the tangent at A and at B: 1 = along the bone's Z axis, otherwise along the line between the bones |

**Flags** (`+0x28`):

| Bit | Meaning |
|----:|---------|
| `0x1` | the texture is stretched once over the ribbon's length (vertex shader key) |
| `0x2` | the strip narrows where it is seen end on (cross-section 0) |
| `0x4` | the distortion map is stretched over the ribbon's length |
| `0x8` | extra sections round a turn off (mode 0, §11.4) |
| `0x10` | the frame's time is clamped to 100 ms |
| `0x20` | colour set B is used: the colour goes from A at the first point to B at the last, across the ribbon |
| `0x40` | sections age faster with the model's speed (§11.5) |
| `0x80`, `0x100` | flip the texture's U, V |
| `0x200` | the texture sheet animates |
| `0x400` | the sheet loops; without it, it holds the last frame |
| `0x800` | the wave is a random mix of three sines, not one sine |
| `0x1000` | the wave's phase runs over the ribbon once, whatever its length; without it, the phase is per metre |
| `0x2000`, `0x4000` | the wave fades out toward the newest, the oldest end |
| `0x8000` | mode 1, cross-section 0: both ends have no direction, so the strip closes to a point there; without it, the oldest section takes its neighbour's direction. No effect in mode 0 |

**The curves** have the emitter's form (§5.2). `FUN_140318930` samples the colours and `FUN_140318840` the scalars at
the section's age (0 = birth, 1 = death): the points are tracks on the effect's timeline, evaluated first. Between two
points the value is linear in the position; past the last point the last segment is extrapolated; two points at the
same position give the later one's value; one point is a constant; with no points the section's value is left as it
was. The age is `1 − remaining / life` (`0x14031f4a6`).

**The data.** `[data]` All 34,712 `.m3` files; 606 models hold the 2,571 ribbons.

| | |
|---|---|
| Mode and cross-section | mode 0: 1,244 of kind 0, 86 of kind 1, 11 of kind 4; mode 1: 1,194 of kind 0, 20 of kind 1, 16 of kind 2. **No kind 3** |
| Points | 2 in every list but kind 2's, which has 4. Kinds 0 and 4 carry an unused list |
| Life (mode 0) | 33 to 5000 ms, median 333, middle half 200..533 |
| Birth interval (mode 0) | 3 to 66 ms; 33 (708 of 1,341), 16, 20, 8. Life ÷ interval: median 13, at most 444 |
| Sections (mode 1) | 33 (563), 50 (226), 10, 20, 8, 16, 5; up to 166, before the client's rounding to odd |
| Width (largest point) | kind 0: 0.25 to 100 m, median 1.25; the others 1 to 15 |
| Blend (`rec+0x1C`) | 2 additive 1,920; 0 alpha 590; 3 2× multiply 61; no 1 |
| Lighting (`rec+0x18`) | 0: 2,552; 1: 16; 2: 3 |
| Fog, depth, `rec+0x08` | fogged 2,541; `rec+0x20` = 1 in 2,560; `rec+0x24` = 1 in 6; mode 2 in 2,519; wind 0 in all |
| Follow and inherit | inherit 166, 18 of them also follow |
| Surface | 0: 2,355; 2 (distortion): 186; 1 (normal map): 30, of which 10 are lit and so use it |
| Texture blend | 0: 2,562; 3: 5; 1: 4 |
| Wave | 2 (sideways): 1,113, of them 926 in mode 1; no 1. Amplitude median 0.175, phase 10, 0.01 per ms |
| Sheet | 937 animate: 4 × 4 frames (839, 832 with all 16), 2 × 4 (77), 8 × 8 (20), 1 × 4 (1) |
| Flags | `0x1` 1,071; `0x2` 673; `0x4` 102 (51 with surface 2); `0x8` 670; `0x10` 2,553; `0x20` 1,892; `0x40` 132; `0x80` 394; `0x100` 409; `0x200` 937; `0x400` 1,869; `0x800` 1,525; `0x1000` 2,367; `0x2000` 1,353; `0x4000` 850; `0x8000` 1,262 (1,189 in mode 0, where it does nothing) |
| Chain tangents (A, B) | (0, 0) 804, (1, 0) 225, (1, 1) 189, (0, 1) 12; `+0x498` median 1.5 |

A field that its flag or mode leaves unused still holds the tool's default (`+0x3A8` = 30, `+0x3AC` = 9, `+0x3B0` = 7,
`+0x400` = 40, a wave's tracks), so test the flag and not the value.

**An example.** `Art\FX\Model\Missiles\Esper_Swords_1o5S_BLU\Esper_Sword_1o5_01_BLU.m3` (the other five swords are the
same) has three ribbons, effects 0, 2 and 3 on bones 1, 2 and 3. All are mode 0, cross-section 0, 33 ms, life 533 ms,
alpha blend, unlit, fogged, 1 U per metre, no wave, soft distance 1, on from 2000 to 2867 ms of the model's timeline.
Colour A goes from `#40C6FF` to `#005B96` and B from `#3C8FFF` to `#002990`. The width goes 1.5 → 0.5 m by half the
life and stays. `[data]`

| Effect | Flags | Texture | Opacity at (age) | Sheet |
|---|---|---|---|---|
| 0 | `0x9C31` | `Light_01_WTE.tex`, turned 3π/2 | 0.30 (0), 0.40 (0.5), 0.20 (1) | none |
| 2 | `0x9E31` | `Shadow_TrailWisp_01_BnW.tex` | 0.60 (0), 0.75 (0.4), 0.30 (1) | 4 × 4, 66 ms, first frame 0..15 |
| 3 | `0x9F31` | the same, V flipped | the same | 4 × 4, 33 ms, first frame 0..15 |

### 11.2 The object (`0x6B0` bytes, vtable `0x140b643c0`)

Constructor `FUN_14031ce90`, destructor `FUN_14031d0c0`, on the emitter's base (`FUN_14032f450`). Slot 3 is the setup
(`FUN_14031d490`), slot 6 the update (`FUN_14031ee60`), slot 7 the draw (`FUN_140323d50`), slot 10 "has something to
draw" (`FUN_14031dea0`: mode 0 a section, mode 1 the on switch and slot 9), slot 16 the sheet's frame count
(`FUN_140325530`). Its random numbers (`+0x38`) are seeded from `rec+0x2C` (§3).

| Object | Meaning |
|-------:|---------|
| `+0x10`, `+0x20` | cross-section 4: the parent last seen, and the points taken from it |
| `+0x28`, `+0x4E8` | the model instance; the block |
| `+0x50`, `+0x60` | the on switch (`rec+0x50`) and the intensity (`rec+0x38`) this frame |
| `+0xD0`, `+0xE0` | the bounding box this frame |
| `+0x4F0`, `+0x500` | the texture matrix's two rows (§11.7) |
| `+0x510`, `+0x514` | the oldest end's U, and 1 / (newest U − oldest U), 0 for a ribbon without length |
| `+0x518`, `+0x520`, `+0x524` | the ring: buffer, capacity, a section's size (`(points + 7) × 16` bytes) |
| `+0x528`, `+0x52C`, `+0x530` | the oldest section, the next free one, the count |
| `+0x538`, `+0x53C` | the scene's clock now and last frame, ms |
| `+0x540`, `+0x544` | the last birth's time; whether it was emitting last frame |
| `+0x54C`, `+0x550`, `+0x554`, `+0x558` | sort by depth; the blend's arguments (§11.9) |
| `+0x55C`, `+0x600` | the points in a section, and 1 / (points − 1) (`1e6` for one point) |
| `+0x560` | each point's share of the way across, 0..1 |
| `+0x570` | the length laid so far, m |
| `+0x580` | when the sheet's frame last changed |
| `+0x588`, `+0x590` | two more sections, the **head** (at the emitter) and the **tail** (the last one that died) |
| `+0x598` | the vertex stride: `0x18`, or `0x24` when `+0x404` ≠ 0 |
| `+0x5A0..+0x5B8` | the distortion map's 2 × 3 matrix (§11.7) |
| `+0x5CC` | the model's speed ÷ `+0x3A8` |
| `+0x630` | this frame's points |
| `+0x640..+0x690`, `+0x6A0`, `+0x6A4` | the last three births' points and centres, the newest's index, and the births since the switch went on (up to 3) |

A **section** (`FUN_14031e520` takes the next slot of the ring, `FUN_14031e170` fills it):

| Offset | Type | Field |
|-------:|------|-------|
| `+0x00` | `f32` | depth, for the sort |
| `+0x04`, `+0x08` | `f32` | opacity, width |
| `+0x0C` | `f32` | U along the ribbon |
| `+0x10` | `f32` | the distance from the section before it |
| `+0x14` | `u32` | when it was born |
| `+0x18` | `i32` | remaining life, ms |
| `+0x20`, `+0x30` | 4 × `f32` | colours A and B |
| `+0x40` | 4 × `f32` | velocity |
| `+0x50` | 4 × `f32` | centre |
| `+0x60` | 4 × `f32` | direction: this centre − the older section's |
| `+0x70` | 4 × `f32` each | the points |

A filled section's U is the section before it plus the step's length × `+0x3B4`, so U grows toward the head.

**Setup** (`FUN_14031d490`).

- Points: 1 for cross-section 0, the list's count for 1 and 2, `+0x24` for 3, 4 for 4.
- Capacity: `((+0x02 + 999) / +0x02 × life) / 1000 × 2 + 0x20` (integer divisions) in mode 0, `max(2, count + 1)` in
  mode 1.
- The share across is the running length along the point list ÷ its whole length. In cross-section 2 only the steps
  inside a pair count, not the gap between pairs.
- The head takes the curves' first values and the full life; the tail the fifth values and no life.
- Mode 1 makes all its sections here: section *i* (0 = the oldest) has `life × (i + 1) / count` left, and keeps it.
- Cross-section 4 takes its points from the parent model (instance `+0x4C0`) with `FUN_14031def0`, again whenever the
  parent changes: attachments 27, 28, 29, 30 (`WEAPONTRAIL_1..4`) up to the first missing one.

### 11.3 The update, in order (`FUN_14031ee60`)

The arguments are the bone's matrix, the matrix from the model to the sections' space, and the matrix that turns the
acceleration (the emitter's own, §7.1).

1. With `rec+0x08 == 2` and `rec+0x28`, the origin is moved to the ground height (as §7.1). The tracks are evaluated,
   the clock is read, and `dt` is the time since the last frame, with flag `0x10` at most 100 ms.
2. The scrolls advance: U by `+0x3BC × dt` and V by `+0x3C0 × dt`, V kept within ±1, U within ±1 or, with flag `0x1`,
   within ± the ribbon's length in U. With flag `0x200` the sheet's frame advances every `+0x3E8` ms, back to 0 after
   the last with flag `0x400` and otherwise held. The distortion map's scroll and angle advance.
3. The force fields the record selects (§7.2) are brought into the sections' space.
4. The head and the tail are evaluated and moved as sections (§11.5).
5. Mode 0: every section ages and moves, the oldest first (§11.5). Mode 1: the chain is laid anew (§11.4).
6. This frame's points and centre are the point list and `+0x18` through the bone's matrix. For cross-section 4 they
   are the parent's attachment points, the centre being attachment 31, or the first point without it.
7. Mode 0: new sections (§11.4).

### 11.4 Where sections come from

**Mode 0.** The ribbon emits while vtable slot 9 says the effect is active, the on switch (`rec+0x50`) is not 0 and,
for cross-section 4, the render state of the effect's bone (bone `+0x06` → instance `+0x1F0`) has more than 0.5 at
`+0x30`.

- **The head** is filled again each frame at this frame's points: it is the ribbon's live end, joined to the emitter
  between births. Its U is the last section's plus the step. That step, as every one that U grows by in mode 0, runs
  between the sections' first points of the point list through the bone, not their centres, in cross-section 0 too.
  With fewer than two sections it takes neither U nor a direction. The laid length (`+0x570`) grows at every fill, so
  also with the head's each frame; in mode 1 it is |A − B|.
- **When the switch goes on**, the tail is put there too, with the full life left, the birth history is cleared, and the last birth is set one
  interval back, so a section is born at once.
- **A birth** comes when `now − last ≥ (interval + 1) / 2`: at the frame nearest to its time. There is at most one a
  frame, and `last` becomes `now − min(interval / 2, (now − interval) − last)`, which keeps the average rate. So at 60
  frames a second an interval of 8 ms gives one section a frame. In a full ring the oldest section is first copied to
  the tail and dropped.
- **A new section** has this frame's points and centre, the full life, the curves' values at age 0 and no velocity.

**Rounding turns off** (flag `0x8`), from the fourth birth after the switch goes on, when three are in the history. The
bend is the sum of two angles between steps of the second point's path (index 1) through the last births and the
current place: one between `newest − older` and `now − older`, the other between `older − newest` and `oldest − newest`
(`0x140320919..0x140320b4a`); a step without length gives 0. In cross-section 0 a birth
writes only the history's index 0, though the history is sized by the point list, so index 1 keeps what its allocator
(`FUN_1402626b0`, not read) left there: if that is 0 there is no bend, and the flag does nothing for the 379 trails of
that kind that have it `[unproven]`. Then `n = ceil(bend × k)`, with `k` = 11.459156 (one
section per 5°) for cross-section 4 and `DAT_140c79de4` for the rest: 3.8197186, one section per 15° (set at
startup at `0x14093bda0` as `1 / (π × (1/180) × 15)`). `n` is at most 10, and at most `capacity − ceil(oldest's remaining / interval) − count − 16`. With
`n > 1` the last section born is taken back and `n` are laid from the one before it up to where the one taken back was,
on a Catmull-Rom spline (`FUN_1401adf30`) at `t = j / n` whose control points are the last three births and the current
place, so it runs between the second and the third; then the birth is laid at the current place as always. Of the two outer control points
the farther one is pulled in, so that both outer chords are equally long. A sample is skipped when it is within
`sqrt(0.001)` m of the last. The new sections' remaining lives step evenly from the previous section's up to the full
life.

**Mode 1.** A and B are the origins of bones `+0x49C` and `+0x49E`; the block's centre (`+0x18`) moves only the points
of cross-sections 1 to 3, below. The centres lie on a Hermite
curve, from `s = 1` for the oldest (at B) to `s = 0` for the newest (at A), in equal steps of `1 / (count − 1)`:

`centre(s) = h00(s) A + h01(s) B + h10(s) T_A + h11(s) T_B`, `T = −direction × +0x498 × |A − B|`

with `h00 = 2s³ − 3s² + 1`, `h01 = 3s² − 2s³`, `h10 = s³ − 2s² + s`, `h11 = s³ − s²`. The direction is the bone's Z
axis (its matrix's third row) with the tangent kind 1, else that of A − B. The points of cross-sections 1 to 3 are the
point list through both bones, blended by `s` and moved so that their centre is `centre(s)`:
`centre(s) − lerp(c_A, c_B, s) + lerp(p_A, p_B, s)`, `c` being `+0x18` and `p` the point through each bone. U starts at the oldest
section's U less its distance from B × `+0x3B4`, through `fmod` by 1 (`FUN_1408fde98` at `0x1403202a4`, §7.4), which
leaves the texture where it was, and grows with the length. Colour, opacity and width come from the
curves at the fixed age of §11.2, so the chain does not fade over time; only the tracks and the on switch change it.
The head is at A and the tail at B.

### 11.5 Ageing and motion (mode 0)

For each section, the oldest first, with `age = (life − remaining) / life`:

1. It inherits the model's motion and follows the emitter by the record's shares (`FUN_14031ea00`, `rec+0x6C..+0x84`,
   the rules of §7.3) with its age. The offset goes to the centre and every point.
   Before that its U goes back by 1, if the oldest's has left ±1 (below).
2. If `age ≥ 1` it dies: it is copied whole to the tail and leaves the ring. The rest is for the living.
3. **Move** (`FUN_14031e5e0`): centre and points += velocity × `dt`; U −= the length of that move × `+0x3B4`; then
   velocity += acceleration × `dt`.
4. In cross-section 0 the direction is taken again from the older neighbour; the oldest takes the second's.
5. **Force fields** (`FUN_14031e6b0`) act on the velocity by the rules of §7.2, and with `rec+0x08 == 2` so does the
   wind × `rec+0x30` (0 in every shipped ribbon).
6. The curves give the colours, opacity and width at `age`; the box grows by the section.
7. `remaining −= dt`. With flag `0x40` it is `dt × (1 + lerp(+0x3AC, +0x3B0, age) × ratio)`, `ratio` being the model's
   speed this frame ÷ `+0x3A8`. With the common values a model at 30 m/s ages its new sections 10 times faster.

The head and tail get the same steps with their own remaining lives (the head's ageing uses `+0x3AC`, the tail's
`+0x3B0`), the curves first and the motion shares last. They age only in mode 0 and while there are sections; a head
that is not emitting stays where it was and ages out. A section's velocity starts at 0, so without acceleration, fields or motion shares a trail stays where it
was laid. When the oldest U leaves ±1, 1 is taken from (added to) every U, which keeps the half floats of §11.6
precise and the texture where it was.

### 11.6 The vertices (`FUN_140323d50` and its builders)

Nothing is drawn with fewer than 2 sections, when the draw's `+0x34` is 0, or when its `+0x20` and `+0x24` (the
instance's opacities) are both 0; mode 1 also needs the on switch and slot 9. The opacity is only tested: no
multiplication of the ribbon's alpha by it was found `[unproven]`.

**Cross-sections drawn**: the tail end, every section, then the head: `count + 2` of them, so `count + 1` segments.
The tail end is `lerp(oldest living, tail, t)`, `t = saturate((1 − age of the oldest) / (age of the tail − age of the
oldest))` (1 when both have the same life left): the trail's end shrinks smoothly toward the last dead section rather
than losing one a frame. `FUN_140321360` and `FUN_140322ce0` build it, `FUN_1403220c0` and `FUN_140323590` the rest.

`scale` is the length of the first row of the bone's matrix (§7.0), and `eye` the camera.

**Cross-section 0**: three vertices each. `side = normalize(normalize(centre − eye) × direction)`, 0 if either
vector is 0 or they are parallel; `half = width × 0.5 × scale × f`; `o` = the wave (kind 2):

| Vertex | Position | V |
|---:|---|---:|
| 0 | `centre − side × (half + o)` | 0 |
| 1 | `centre − side × o` | 0.5 |
| 2 | `centre + side × (half − o)` | 1 |

`f` is 1, or with flag `0x2` the sine of the angle between the view and the direction. In mode 0 that is smoothed
toward the neighbour's by a weight that halves with the time between them: `exp(−ln 2 × 50 × Δ)`, `Δ` the seconds between
their remaining lives (`0x140324585..0x1403245cc`). The 50 comes from a table (`DAT_140c42250`, its first five entries all 50.0
`[data]`) that a setting (`*DAT_140c63750`, at most `DAT_140c42240`, 1) indexes.

**Cross-sections 1 to 4**: one vertex per point `p`: `centre + (p − w − centre) × width × scale`, with
`w = (last point − first point) × wave` for wave kind 2, else 0. `V = share × +0x3B8`. Cross-section 3's points are
Catmull-Rom samples of the point list, `(list − 3) / (points − 1)` apart in its parameter.

**Both**: U = the section's U + the scroll `+0x574`; V has the scroll `+0x578` and wave kind 1 added. With flag
`0x20` the colour is `lerp(A, B, i / (points − 1))` (0, 0.5, 1 in cross-section 0), otherwise A.

**The wave**: `sin(now ms × +0x468 + φ × +0x450) × +0x438`, with `φ` the section's remaining life ÷ life, × the length
`+0x570` without flag `0x1000`. With flag `0x800` it is a weighted mean of three sines × `+0x438`: of 2, 1.5 and 0.9 times
that argument, each with a turn of its own added. The three weights, `rand(0, 1)`, and then the three turns, `rand(0, π)`, come
from a generator seeded with the section's birth time, so a section keeps its own through its life; weights that add up to
0 give no wave (`0x14032230e..0x1403224af`).
Flags `0x2000` and `0x4000` multiply it by `saturate(distance / +0x480)`, the distance in metres from the head and
from the tail (|ΔU| ÷ `+0x3B4`); with both, the smaller wave is kept.

**Lighting.** With `rec+0x18 ≠ 0` and a surface other than 1, one colour for the whole ribbon multiplies the vertex
colours (`FUN_140262900`): the SH ambient (9 coefficients) plus the sun × `saturate(n · sun)`, for a normal facing the
camera.

**The vertex**: `0x18` bytes, or `0x24` with a surface (`+0x404` ≠ 0), whose last 8 bytes are neither written nor
read:

| Offset | Type | Contents |
|-------:|------|----------|
| `+0x00` | 3 × `f32` | position |
| `+0x0C` | `u32` `0xAARRGGBB` | colour, alpha = opacity |
| `+0x10` | 2 × `f16` | U, V |
| `+0x14` | `f16` | remaining life ÷ life (1 new, 0 dead) |
| `+0x16` | `f16` | the distortion's strength (`+0x418`) |
| `+0x18` | 2 × `f16` | the distortion map's UV: the matrix `+0x5A0` × (U, across), U stretched over the ribbon with flag `0x4`, across = `i / (points − 1)` |

**Indices**: a `u16` triangle list, two triangles per quad, `count + 1` segments of `points − 1` quads (`points − 2`
in cross-section 2, which leaves the gap between its two strips open and would draw nothing with 2 points). The
quads' diagonal alternates like a chessboard with (segment + column + index of the oldest section), so it stays put as
sections die. With the alpha blend the segments are sorted by the depth of their centres along the view, the larger
key first (`FUN_1401c3280` with the comparison `0x14031ce60`, which reads the keys from `DAT_140c79df8` and puts
the greater one first), so far to near. In the multi-point path the
head's depth is written to the first entry, not its own, by what looks like a slip in the client.

### 11.7 The vertex shader (`RibbonVS`)

Read from the shipped `RibbonVS.vs_4_0.sho`: 12 keys, 6 variants. Key = `(flags & 1) + 2 × ([rec+0x18 == 2] + 2 ×
+0x404)`.

The positions are already placed: it multiplies them by view × projection (`c0..c3`) and passes the view position on
(for the fog), the colour and the remaining life. The texture coordinate:

1. Flag `0x1`: `U = (U − c8.x) × c8.y`, `c8` = (`+0x510`, `+0x514`): 0 at the tail, 1 at the head.
2. The texture matrix (`c9`, `c10`), made at setup by `FUN_14032f8b0` (the emitter's too, §5 `+0x97C..+0x982`): about
   the centre (0.5, 0.5), flip U (flag `0x80`) and V (`0x100`), then turn: `U' = U cos − V sin`, `V' = U sin + V cos`.
3. The sheet (`c11`): `UV × frame size + (column, row) × frame size`, `column = frame mod 2^+0x3F4`,
   `row = frame >> +0x3F4`. Only with flag `0x200` **and** flag `0x1` or `0x4`; otherwise the whole texture. So 147 of
   the 937 ribbons with `0x200` show the whole sheet. `[code][data]`

The surface variants also pass the distortion UV and strength (surface 2), or a tangent frame in view space for the
normal map (surface 1; with lighting 2 also the half vector's inputs).

**The distortion matrix** (step 2 of §11.3), with θ the turn and `m` the U midway along the ribbon:
`(cos θ, sin θ, m − (m cos θ + 0.5 sin θ) + scroll U)` and `(−sin θ, cos θ, m sin θ − 0.5 cos θ + 0.5 + scroll V)`.

### 11.8 The pixel shader (`RibbonPS`)

Read from `RibbonPS.ps_4_0.sho`: 5,760 keys, 1,320 variants. Key = `rec+0x1C + 4 × (F + 2 × (P + 2 × (W + 2 × (S + 2 ×
(+0x3CC + 5 × (rec+0x18 + 3 × (+0x404 + 3 × D)))))))`: `F` = fogged (`rec+0x14` and the scene's fog is on), `P` a pass
bit, `W` = the camera is under water (scene `+0x2F4` > 0, which also picks the fog's other range), `S` = soft
(`rec+0x20` ≠ 0), `D` = pass flags & `0x224`.

In order, with `L` the remaining life (1 new, 0 dead):

1. **Distortion** (surface 2): `uv += (t4(uv2).rg − 0.5) × 2 × strength`.
2. **Texture blend** (`+0x3CC`), `from` and `to` = `+0x3D0`, `+0x3D4` (0 for `1 / (to − from)` when equal) and `sharp`
   = `+0x3D8`:

| Mode | `k` | Result |
|---:|---|---|
| 0 | | `t0` |
| 1 | `saturate((L − from) / t2.r)`: this mode does not divide by the range | `lerp(t0, t1, k')` |
| 2 | `saturate((L − from) / (to − from) / t2.r)` | `t0 × (1 − k')`, all four parts |
| 3 | `saturate((L − from) / (to − from))` | `lerp(t0, t1, k)` |
| 4 | as 3 | `t0 × (1 − k)`, all four parts |

   with `k' = saturate((k − 0.5) × sharp + 0.5)`.
3. × the vertex colour.
4. **Tint** `c18` = the instance's tint × the intensity (object `+0x60`), exactly as §9.3: with `c18.w ≠ 0` the
   luminance × `c18.rgb`, otherwise `× c18.rgb`; alpha is left alone.
5. **Normal map** (surface 1, lit): `n = t4.rgb × 2 − 1`, Y negated, through the tangent frame. Lighting 1: `rgb ×=
   SH(n) + sun × saturate(n · sun) × shadow`, `shadow` = the draw's `+0x2C`. Lighting 2 adds `t4.a × specular colour ×
   saturate(n · half)^+0x400 × min(16 × (n · sun), 1) × shadow`. An unlit ribbon ignores the map.
6. **Soft** (`S`): `alpha ×= saturate((scene depth − depth) / rec+0x88)`, the scene's depth from t11.
7. **Water**: when exactly one of `P` and `W` is set, a pixel nearer than the water's depth (t6) is dropped.
8. **Fog** (`F`) and the output: §9.3's table, row for row. The factor (`FUN_140262750`'s constants `c13..c15`) is
   `f = f1 + f2 (1 − f1)`, `f1 = saturate(exp2(|view position|² × c13.x) × c13.y − c13.y)`,
   `f2 = saturate(distance from the vertical axis through c14.xyz × c14.w + c15.w)`.

There is no near fade, unlike particles.

### 11.9 The draw's states

Setup turns `rec+0x1C` into the arguments of the device's blend call (vtable `+0x1D0`). They are the `D3DBLEND` values
less one, and each pair is what §9.3's output for that mode needs, which confirms its blend column (the match is by
value, `[inferred]`):

| `rec+0x1C` | Arguments | Source, destination | Sorted |
|---:|---|---|---|
| 0 | 4, 5, 0 | `SRCALPHA`, `INVSRCALPHA` | yes |
| 1 | 8, 0, 0 | `DESTCOLOR`, `ZERO` | no |
| 2 | 4, 1, 0 | `SRCALPHA`, `ONE` | no |
| 3 | 8, 2, 0 | `DESTCOLOR`, `SRCCOLOR` | no |

The others are vtable `+0x198` (`rec+0x24`), `+0x190` (7 when `rec+0x20` is 0, else 1) and `+0x150` (0). Counted the
same way 7 is `ALWAYS` and 1 `LESS`, so `rec+0x20` would turn the depth test on `[unproven]`; `+0x198` may be the
depth write and `+0x150` the culling (none) `[unproven]`. Textures: t0 `+0x3C4`, t1 `+0x3DC`, t2 `+0x3DE`, t4
`+0x406`, t5 the fog colour, t6 the water depth, t11 the scene depth.

### 11.10 Not settled

- Which setting `*DAT_140c63750` is (§11.6).
- `0x14031e150` is slot 8 (`+0x40`): it sets `+0x178` to its argument and `+0x540` to the clock (`+0x538`) less the
  interval (`+0x02`). Who calls it, and so when a ribbon is switched, is not read.
- The device calls behind vtable `+0x150`, `+0x190` and `+0x198`.

What the text above uses: `0x1408fccb0` is `acos` (π/2 for a tiny argument), `0x1401adf30` the Catmull-Rom spline (weights
`−t³/2 + t² − t/2`, `3t³/2 − 5t²/2 + 1`, `−3t³/2 + 2t² + t/2`, `t³/2 − t²/2`), and slot 9 (`0x14032f870`) is active when the
instance's `+0x5a0` and `+0x5a4` and the object's `+0x178` are all not 0. The ground probe's offset, `DAT_140c77870`, is
(0, 1, 0, 0) (`0x1401a369f`).

Each texture has its own sampler, by its record's flags (`spell-animation.md` §5.1). `[data]` The first texture of 839
ribbons that are not stretched wraps along U with a border along V, that of 110 wraps both ways, and that of 4 wraps
along V alone. The 902 stretched ones have a border both ways.

### 11.11 In Openstar

`crates/client/src/ribbons.rs` moves the ribbons and lays their vertices, `scene/ribbon_pass.rs` with `ribbon.wgsl`
draws them, among the particles and in the effects' order. The effect models of spells, their missiles, the weather,
the marks over units (`unit_marks.rs`), the PreGame stage (`stage.rs`) and `OPENSTAR_WORLD_FX` play them. Map props, mounts and gear do not play their effects at all, particles included.

**Built**: both modes; cross-sections 0, 1, 2 and 4; the curves; U, the scrolls, the stretch, the flips, the turn and
the sheet; the wave; acceleration, inherit, follow, the force fields and flag `0x40`; the extra sections round a turn;
the narrowing end; the texture blends; the tint and intensity; the soft edge; the four blend modes and the sort.

**Checked** against captures of the client: the swords of Telekinetic Strike (`Spell4` 32893) without a target. The
streaks' colour, length and the way they narrow and fade behind the swords agree by eye; the two were not taken at the
same moment, so nothing finer is measured. No capture of the client shows a beam or a weapon trail.

**PROVISIONAL**, where this spec is `[unproven]` or silent:

- No rounding in cross-section 0 (§11.4).
- The model's motion and its speed for flag `0x40` are its place's change over the frame; the client reads the
  instance's `+0xB0` and its vtable `+0x58`.
- Sections are kept in the world for every `rec+0x08`. 41 ribbons have mode 1 and 7 mode 0 `[data]`, whose sections'
  space may be another.
- Stopping the effect ends the births, as if slot 9 said it is not active.
- Cross-section 4: past the first attachment point the parent lacks, its last one stands in.
- The texture sampler repeats, where the client goes by the texture's flags (above), and the depth is always tested
  and never written, whatever `rec+0x20` and `rec+0x24`.

**Not built**: cross-section 3 (no model has it); lighting, the normal and the distortion map (surfaces 1 and 2);
water; the wind; the snap to the ground; cross-section 4's test of the bone's render state (§11.4). Openstar's
particles have the light and the normal map, but lack the others they share.

The chains of a unit-to-unit beam model (`Art\FX\Model\Channels\...`, bones 1 and 3 of 4) have both bones in one place
until the missile that owns the model puts its ends on the two units, which it does by the bones' ids, 60 and 61
([spell-visuals-and-beams.md](spell-visuals-and-beams.md) §6.4.2; `spell_missile.rs`).
