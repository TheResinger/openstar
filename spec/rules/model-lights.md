---
title: The Lights That Models Carry (point, cone and beam lights of the .m3)
status: partial
date: 2026-12-24
client_functions:
  - FUN_14025d7f0
  - FUN_14025f0c0
  - FUN_14025f120
  - FUN_14025f560
  - FUN_14025f6f0
  - FUN_1402605a0
  - FUN_1402f2170
  - FUN_1402f39e0
  - FUN_1402fc240
  - FUN_140300fd0
  - FUN_140306cb0
  - FUN_1403068b0
  - FUN_14030cac0
  - FUN_140310f70
client_tables: []
---

# The lights that models carry

A model can hold lights on its bones. The `CC_LIT_*` rigs of character select and creation are nothing else
(`screen-model-stage.md` §6), as are the `LIT_*` props of the maps (`Art\Light`); a lamp has one beside its mesh. Read
from the pseudocode and disassembly of build 16042 (`[code]`), the shader `LightPS.ps_4_0.sho` (`[shader]`) and the
models (`[data]`).

Implemented in `crates/vfs/src/m3.rs` (`Light`), `crates/client/src/lights.rs` (a light at a moment) and
`scene.wgsl` (`model_lights`). Only the PreGame stage's actors light anything (`scene/stage.rs`).

## 1. The record

Header slot `0x318` (count) / `0x320` (offset): 0x190 bytes each (`FUN_14030cac0`). A track is count, key times, values,
as a bone's; its values are half floats, but the two colours, which are packed `u32`s (bytes B, G, R, A).

| Offset | | Without keys |
|---|---|---|
| `+0x00` | u16, the kind: 0 point, 1 round cone, 2 cone with an angle along x and one along y, 3 round beam, 4 rectangular beam. The table at `0x140b60438` turns it into the renderer's type and is the identity over 0 to 4 | |
| `+0x02` | u16, the bone | |
| `+0x04` | u16, 0 to 2 `[data]`. **Not read** by anything traced | |
| `+0x06`, `+0x08` | u16, the near and the far mask, textures of the model; 0xFFFF for none | |
| `+0x0A` | 0 or 1 `[data]`. **Not read** either | |
| `+0x10` | tip: how far up the bone's z a cone's tip is, m (kinds 1, 2) | 0 |
| `+0x28`, `+0x40` | slant of a beam towards the bone's x and y, radians (kinds 3, 4) | 0 |
| `+0x58` | ambient colour | black |
| `+0x70` | colour, of the diffuse and the specular light | white |
| `+0x88` | intensity | 1 |
| `+0xA0`, `+0xB8` | edge: where it begins to fall and where it has gone; along x for kinds 2 and 4 | 0 |
| `+0xD0`, `+0xE8` | the same along y (kinds 2, 4) | 0 |
| `+0x100`, `+0x118` | near: where it begins and where it is whole, m | 0 |
| `+0x130`, `+0x148` | far: where it begins to fall and where it has gone, m | 0 |
| `+0x160`, `+0x178` | evaluated, and handed to nobody; no light seen has them | |

An edge is a half angle in radians for a cone and a half width in m for a beam. The defaults are the state's
(`FUN_1402f2170`).

## 2. Each frame

`FUN_140300fd0` evaluates the tracks on the bone's time into the instance's state (0x1B0 bytes a light at `+0x5B8`),
when the render state of the light's bone is visible. Playing sequences are blended as they are for the bones
(`FUN_140306cb0`, `FUN_1403068b0`). `FUN_140310f70` lists the visible lights for the frame.

`FUN_1402fc240` makes the renderer's 0xB0-byte light of it:

| Offset | |
|---|---|
| `+0x00` | the bone's **skinning matrix** (the instance's palette `+0x338`) in the world, as for an attachment point: a bone with no tracks stands at its inverse bind |
| `+0x40`, `+0x44` | the tip (kinds 1, 2); the slants (3, 4) |
| `+0x48` | the kind |
| `+0x4C` | intensity × the render state's opacity |
| `+0x50` | ambient × the render state's colour |
| `+0x60`, `+0x70` | colour × the render state's colour, twice: the diffuse and the specular |
| `+0x80` .. `+0x8C` | the edge |
| `+0x90`, `+0x94`, `+0x98`, `+0x9C` | near begin, near whole, far begin, far end |
| `+0xA0`, `+0xA8` | the masks |

## 3. How it is drawn

`FUN_1402605a0` draws one light, after the pass of the sun and the sky; one of an intensity under 1e-5 is left out.

- **Volume** (`FUN_14025f120`): a box of 36 indices and 8 corners (`FUN_14025f0c0`). Around a point it is the cube of the
  far end (`FUN_14025f560`). For the others it is a frustum from the near begin to the far end down the bone's −z,
  as wide at both ends as the outer edge is there (`FUN_14025f6f0`). It holds everything the light can reach, so
  it has no part in how the light looks.
- **Twice**: first into the stencil alone (`FillPS`, renderer `+0x850`), inside an occlusion query (`+0x830`) that then
  predicates the second draw, which shades with `LightPS`. What the stencil and depth states (4 and 7 of the device's
  tables) hold was not read, nor the stencil bits the caller passes, which could keep a light off some of what is
  drawn. Between the two, a list of portals is drawn with `PortalPS` (`+0x8A8`).
- **Blending**: ONE / ONE into the lit target; the alpha it writes is 0. Fog and what is composited come after.
- **Shadows**: none. The shader reads no shadow map.
- It reads the G-buffer, so it lights what is deferred and nothing of the forward pass: the room of the PreGame stage,
  whose materials have flag 0x2, stays as it is.

The variant is `((kind + 5 · [the projection is orthographic]) · 3 + mask) · 2 + [the renderer's state is 17]`, with mask 0 none, 1
a cube, 2 a flat texture. A light has masks only with both textures, of the same type.

## 4. The shader

`FUN_14025d7f0` fills cb0; `[shader]` has the use. M is the light's matrix in view space, X, Y, Z its axes and `s = 1 / |Z|`.

| cb0 | |
|---|---|
| 0 to 2 | screen to view |
| 3 to 6 | the lighting tables' addressing, as the sun's pass has it (`ARCHITECTURE.md`, "Deferred sun-and-sky light") |
| 7 | where it shines from: M's origin, moved by Z · tip for kinds 1 and 2; w the intensity |
| 8 | the way it shines: −Z s, and for a beam `tan(slant y) · Y + tan(slant x) · X − Z`, normalised; w = −1 / (that · Z s), or 1 |
| 9, 10, 11 | X s, Y s, Z s |
| 12, 13, 14 | ambient, diffuse, specular colour |
| 15 | the edge's two ramps |
| 16 | the near ramp (xy) and the far one (zw) |
| 17 | the ramp from the near mask to the far one, near begin to far end (xy); (1, 0) |
| 18 to 20 | world to mask |
| 21 | renderer `+0x984`, the row lighting mode 1 reads |

A ramp is `sat(v · scale + bias)`, over v in the light's own measure: the distances are multiplied by `s`.

- An edge of angles: `scale = 1 / max(cos(inner) − cos(outer), 0.001)`, `bias = −cos(outer) · scale`.
- An edge of widths, and the far ramp: `scale = s / min(begin − end, −0.001)`, `bias = −end / min(..)`; 0 and 0, no
  light at all, when both are 0.
- The near ramp: `scale = s / max(whole − begin, 0.001)`, `bias = −begin / max(..)`; 0 and 1 when both are 0.

With d the pixel as seen from cb0[7], what reaches it:

| Kind | |
|---|---|
| 0 | near(\|d\|) · far(\|d\|) |
| 1 | the same · edge(d/\|d\| · cb0[8]) |
| 2 | the same · edge.xy of the cosine with d's Y taken off · edge.zw of that with its X taken off |
| 3 | depth = −d · Z s, 0 behind; off = d − cb0[8] · depth · cb0[8].w; near(depth) · far(depth) · edge(\|off\|) |
| 4 | the same with edge.xy(\|off · X\|) · edge.zw(\|off · Y\|) |

And the light, with L the way it goes there (d/|d|, or cb0[8] for a beam), V from the eye to the pixel, and the ramps
and constants of the pixel's two lighting ids mixed as the sun's pass mixes them:

    albedo · (ambient · const0.rgb + ramp0(0.5 − 0.5 · N·L).rgb · diffuse)
      + ramp1(sat(−N·H)⁴).rgb · specular · lerp(1, albedo, ramp1.w) · gloss · ramp0.w        H = normalize(V + L)

times the reach and the intensity. There is no rim and no environment. Lighting mode 1 (ids 61, 64, 65, 67, none of
them a figure's) has a case of its own.

**Masks.** Their colour multiplies the whole. A cube is looked up by the way to the pixel turned into the light's
space (by cb0[8] for a beam), a flat one where the pixel is projected across the outer edge, both at mip 0.

## 5. Glass

The Mordesh's glass is blend 7, which has a `ModelPS` of its own in the translucent G-buffer (key 0x7990, shader 7969,
against 0x6790 for blend 2) `[shader]`: with c the colour, g the glow and o the opacity channel,

    diffuse = c (1 − g) o          emissive = c g · glow colour + scene behind · c (1 − g) (1 − o)

at an opacity of 1 (the vertex alpha's). It is not alpha-blended by its texture.

## 6. What the rigs do `[data]`

| | |
|---|---|
| `CC_LIT_CharacterSolo` (select, class, path, customize) | four beams on moving bones: a warm key (255, 213, 132) × 1.33 with a dark blue ambient, a warm ambient, a cyan one from behind (57, 204, 255) × 1.2, a cool ambient. 1118, 1120 and 1122 place them for small, middling and tall races |
| `CC_LIT_CharacterSelected` (the race chosen in the line-up) | two narrow beams at the head, warm from above and blue from below, both with a grey ambient; 1118 on, 1120 off |
| `CC_LIT_FactionSelect_*` (each half of the line-up) | 1120 on: a warm beam (63, 43, 29), a point light, and a cyan cone (7, 170, 255) × 2 from behind; 1118 off but for a faint blue point. The Exiles' has a blue ambient that is always on |
| `PRP_AlarmLight_RMC_Red_000` (the deletion) | a masked point light, red while 1071 plays |

None of the `CC_LIT_*` lights has a mask.

## 7. Not read, and not built

- Masks: a masked light shines here as if it had none. **PROVISIONAL**
- The blend from one sequence into the next: a rig goes over at once here. **PROVISIONAL**
- Blend 7 is drawn as in §5 for the PreGame figures alone, and takes the scene behind by its colour's luminance, not
  channel by channel. **PROVISIONAL**
- The lights of what the world places, and of its units. They need the same evaluation for each placed model near
  the camera, and a choice of which lights reach which draw: a zone has far more than the 32 the shader goes through.
- A structure's own lights (`structure-i3.md` §2.5), whose records are of another form.
- The figures of the world and of the costume windows keep the stand-in light: they are drawn without their materials'
  layers (`scene.rs` `LayeredMaterials::None`).
