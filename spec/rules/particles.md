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
---

# M3 Particle Emitters and Ribbons

Spell, impact and missile effects (`Art\FX\Model\...\*.m3`, the models `VisualEffect.modelAssetPath` and
`Spell4ClientMissile` name, see [spell-visuals-and-beams.md](spell-visuals-and-beams.md)) carry their particles inside
the `.m3`. This spec covers where they are in the file and how their fields are laid out. What each field does when the
client simulates and draws them is still to be traced (§5).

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
| `0x318` | `0x190` (400) | `FUN_14030c7d0` | 400-byte records of animated tracks (`+0x10..+0x178`); `[unproven]` meaning, possibly lights |

Verified against `Shock_Ball_BLE.m3` (missile and impact) and `Shock_BallBurst_BLU.m3`: 4, 8 and 4 effects; every
track pointer resolves inside the file `[data]`.

## 3. Effect record (`0x2F8`, 160 bytes)

| Offset | Type | Meaning |
|---|---|---|
| `+0x00` | `u16` | `[unproven]` (0 in the samples) |
| `+0x02` | `u16` | `[unproven]`; `0xFFFF` in the samples (the renderer's default record sets it too). Possibly a bone index, `-1` = none |
| `+0x04..+0x37` | | `[unproven]` scalars (samples: `+0x10 = 3`, `+0x14 = 1`, `+0x1C = 2`, `+0x20 = 1`) |
| `+0x38` | track, `u16` values | `[unproven]` |
| `+0x50` | track, `u8` values | `[unproven]` |
| `+0x90` | `i64` | offset of the **particle emitter** block (`0xED0` bytes, §4), or `-1` for none |
| `+0x98` | `i64` | offset of the **ribbon** block (`0x4B0` bytes, `FUN_14030c3d0`), or `-1` for none |

The blocks' offsets are measured from the end of the effect table. Each block's own tracks are measured from the block's
end (`block + 0xED0`, `block + 0x4B0`).

## 4. Tracks

A track is `0x18` bytes: `u32` key count, 4 bytes padding, `i64` offset of the key times (`u32` each, milliseconds on
the model's animation timeline, as for bones), `i64` offset of the values. The fix-up function gives the value type:

| Fix-up | Value | Read as |
|---|---|---|
| `FUN_14030eb90` | 1 byte | `u8` |
| `FUN_14030ed20` | 2 bytes | `f16` (half float; the sample values 0.1, 0.2, 0.7, 0.9, 2, 4 read naturally) |
| `FUN_1402ca3c0` | 4 bytes | `f32` |
| `FUN_14030ebf0` | 6 bytes | 3 × `f16` |
| `FUN_14030eb00` | 12 bytes | 3 × `f32` |

### 4.1 Particle emitter block (`0xED0` bytes, `FUN_14030bcc0`)

| Offset | Contents |
|---|---|
| `+0x00` | `[unproven]` |
| `+0x08..+0x5F` | sub-block (`FUN_14030ba20`): optional offsets (`-1` = none) at `+0x18` (1 byte), `+0x28` (`0x10` header + 12-byte elements), `+0x30` (`0x30`), `+0x38` (`0x48`), `+0x40` (`0x60`), `+0x48` (`0x30`), `+0x50` (`0x40`), `+0x58` (`0x90`), and a track-like field at `+0x20` (`FUN_14030ef10`). Probably the emitter's spawn shape and forces `[unproven]` |
| `+0x68`, `+0x80` | `f16` tracks |
| `+0x98`, `+0xB0` | `f32` tracks |
| `+0xC8`, `+0xE0` | `f16` tracks |
| `+0xF8`, `+0x110` | `f32` tracks |
| `+0x128`, `+0x140` | `3×f16` tracks (sample: `(0, 1, 0)` and `(0, 0, 0)`; a direction and an offset?) |
| `+0x158`, `+0x170` | `f16` tracks |
| `+0x188` | `3×f16` track |
| `+0x1A0..+0x248` | 8 `f16` tracks |
| `+0x260` | `f32` track |
| `+0x278` | `3×f32` track |
| `+0x298..+0x370` | 10 `f32` tracks (2 × 5) |
| then groups of 5 | see below |
| `+0xEB8` | `u32` count, `+0xEC0` `i64` offset of that many `u16` |

The rest of the block is in **groups of five tracks**, a value group followed by a `u8` group:

| Values | `u8` group |
|---|---|
| (`+0x298..+0x370`, 10 `f32`) | `+0x388` |
| | `+0x408`, `+0x480` |
| `+0x500` (`f16`) | `+0x578` |
| `+0x5F8` (`f16`) | `+0x670` |
| `+0x6F0` (`f32`) | `+0x768` |
| `+0x870` (`f16`) | `+0x8E8` |
| `+0x960` (one `f16` track) | |
| `+0x9A0` (`f16`) | `+0xA18` |
| `+0xA98` (`f16`) | `+0xB10` |
| `+0xB90` (`f16`) | `+0xC08` |
| `+0xC88` (`f16`) | `+0xD00` |
| `+0xD80` (`f16`) | `+0xDF8` |

**PROVISIONAL reading:** each pair is a curve over a particle's life with five control points. The `u8` group holds the
points' positions (0 = birth, 255 = death; samples `0, 128, 255, 255, 255`) and the value group their values. Every
point is itself a track, so the curve can change over the emitter's timeline. To confirm in the simulation code (§5).

## 5. Not yet traced

- The per-frame emitter update (spawn rate, lifetime, velocity, forces) and the names of the fields above.
- How a particle's curves are evaluated (the reading in §4.1).
- `ParticleGPUVS` / `ParticlePS`: the per-particle vertex format, billboarding, texture-sheet frames, blending.
- The ribbon block (`0x4B0`) and `RibbonVS` / `RibbonPS`.
- The `0x318` records.
- `particle.envParticleScale` (console variable) and `VisualEffect.particle*` columns.
