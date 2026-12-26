---
title: The Lights That Models Carry (point, cone and beam lights of the .m3)
status: partial
date: 2026-12-26
client_functions:
  - FUN_14025d7f0
  - FUN_14025f0c0
  - FUN_14025f120
  - FUN_14025f560
  - FUN_14025f6f0
  - FUN_1402605a0
  - FUN_1402f2170
  - FUN_1402f39e0
  - FUN_1402f66f0
  - FUN_1402f6c40
  - FUN_1402fc240
  - FUN_140300fd0
  - FUN_140306cb0
  - FUN_1403068b0
  - FUN_14030cac0
  - FUN_140310f70
  - FUN_14032c4d0
  - FUN_140366730
  - FUN_140379330
client_tables: []
---

# The lights that models carry

A model can hold lights on its bones. The `CC_LIT_*` rigs of character select and creation are little else
(`screen-model-stage.md` §6), as are the `LIT_*` props of the maps (`Art\Light`); a lamp has one beside its mesh. Read
from the pseudocode and disassembly of build 16042 (`[code]`), the shader `LightPS.ps_4_0.sho` (`[shader]`) and the
models (`[data]`).

Implemented in `crates/vfs/src/m3.rs` (`Light`), `crates/client/src/lights.rs` (a light at a moment),
`light_grid.rs` (which reach which part of the picture), `rooms.rs` (which rooms of a building) and
`scene.wgsl` (`model_lights`). The PreGame stage's actors light it (`scene/stage.rs`); in the world the placed props, the
buildings and what furnishes them, the units and the spell effects do (`scene/world_view.rs` `gather_lights`).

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
(`FUN_140306cb0`, `FUN_1403068b0`).

**Which are listed.** `FUN_140310f70` goes through the models in view and adds each light whose bone's render state is
visible to the frame's fourth queue (`+0x18`, counted at `+0x58`), if the model's own switches are on: `+0x5a0` and `+0x5a4`, both
1 from the constructor (`0x1402f268f`), and `+0x144` (`FUN_1402f66f0`). It does not matter what the model is: a map's prop, a
building's, a unit and a spell effect's all come through here. There is no limit to the number, no order of
importance and no distance of the lights' own `[code]`. A model is in view by its bounds, and those of a model that is
nothing but a light hold all the light reaches: `LIT_Boss_NPE_Combat.m3`, a beam of 90 m, has −90 to 90 `[data]`.
`FUN_14032c4d0` then takes them off the queue and draws each (§3) with no portals, no stencil bits and no predicate.

A model whose scene has rooms registers its lights with that scene instead (`+0x1E8`, vtable `+0xE8`), which draws them room by
room with the portals they come through (`FUN_140366730`, `FUN_140390390`; `structure-i3.md` §4).

`FUN_1402fc240` makes the renderer's 0xB0-byte light of it. **The instance's colour and opacity are in it**: the render states
build on them, so a white light in a prop that the map colours shines in that colour, and nearly all the maps' `LIT_*` props are
coloured, most of them far under 1 `[data]`. A map's prop has them from its record, `+0x50`: `FUN_1402e3a90` the colour (each byte × 2 / 255) and
`FUN_1402e3ae0` the opacity (its top byte / 255), multiplied by those of its groups or its building all the way up
(`FUN_140378cc0`, `FUN_140378b40`).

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

### 2.1 By day and by night

A placed prop plays sequence 1118 (its `+0x16c`), or what the model's lookup table falls back on, 150 for nearly all (`FUN_140379330`).
**A model can have several records of one id, each for its own hours.** The record (header slot `0x10`, 0x70 bytes) has at
`+0x18` the second of the day it is for from and at `+0x1C` the one it is for until. `FUN_1402f6c40` `[code]`:

1. It goes through the records that follow one another with the id, 32 at most, and keeps those that are for the scene's time
   of day (the model manager's `+0x1f0`, set by `0x140310710`): all day when the two are equal, `from <= t < until` when the first is less, else over
   midnight, `t < until` or `t >= from`.
2. When none is, it keeps them all.
3. Of more than one, `sum of the weights (+0x08) * seed >> 16` picks; with weights of 0 each is as likely.

`FUN_1402f6eb0` (vtable `+0x1a0`) tells whether the next record has the same id. A prop with a single record loops by itself (flag 0x10); one with
several plays the record once (flags 0x40), and at its end the callback `0x140379300` has `FUN_140379330` pick again with a new random seed. So
**a lamp comes on or goes out at the first end of its loop after its hour**, over the new record's own blend time (`+0x0A`). A record of a
single frame lasts as long as its blend time (`FUN_1402f80c0`).

63 of the 34,712 models have such hours `[data]`. The maps' night lights are `Art\Light\N_LIT_*.m3`: two stands of 3.3 s, the
intensity 0 in the one for 9000 to 77400 (02:30 to 21:30) and 1 in the one for 77400 to 9000, blending in 1 s. The western
continent alone places 2,254 of them. The `Mask_LIT_*` are the same with 81000; lamp posts and lanterns change at 64800 and 28800 (18:00 and 08:00) or 21600.

`[measured]` Real-client capture of 2026-12-26: the light at (-2631.6, -718.5, -4101.3) of world 22, an `N_LIT_Point_Med.m3`, is drawn with an
intensity of 1 at 504 s and at 2683 s of the day, and not at 32578 s.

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
space (by cb0[8] for a beam), with z turned round. A flat one is looked up at `(x, −y) · 0.5 + 0.5`, x and y being where the
pixel is across the light over the outer edge there: the half width of a beam, or `tan(edge) · depth` of a cone. Both
at mip 0. `sat(distance · cb0[17].x + cb0[17].y)` goes over from the near mask into the far one.

`[data]` 57 textures are named as masks, up to 1024 texels a side; 21 are cubes and two were not shipped. Nearly every
light with masks has the same one twice. A cube's `.tex` keeps its six faces together level by level, the smallest level first.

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
| `CC_LIT_FactionSelect_*` (each half of the line-up) | 1120 on: a warm beam (63, 43, 29), a point light, and a cyan cone (7, 170, 255) × 2 from behind; 1118 off but for a faint blue point. The Exiles' has a blue ambient that is always on. Each has a **mesh** too, two planes that add a round gradient (`Grad_Center_02_BnW`), one large behind the figures and one small before them, whose glow, (0, 0.165, 0.384) for the Exiles and (0.439, 0.055, 0) for the Dominion, has the lights' track: 0 in 1118 and 1 in 1120. They are the blue and the red behind the line-up |
| `PRP_AlarmLight_RMC_Red_000` (the deletion) | a masked point light, red while 1071 plays |

None of the `CC_LIT_*` lights has a mask.

## 7. Not read, and not built

- Masks are kept at 256 texels a side at most, and a cone's tip is left out of where a flat one lies. **PROVISIONAL**
- We draw no G-buffer: the scene is shaded as it is drawn, each pixel with the lights of its cell of the view (16 × 9 tiles by 24
  slices of depth), 512 in a frame and 255 in a cell at most, the nearest first. The sum is the client's, whose
  target keeps no more than 1 of it (`light_target`).
- An effect's lights shine without masks, and what a figure or a creature holds in its hand has none. **PROVISIONAL**
- A unit that is nothing but lights plays its stand whatever its state. **PROVISIONAL**
- The blend from one sequence into the next: a rig of the PreGame stage goes over at once here. **PROVISIONAL**
- The placements of a prop's model all play the same record from the same moment, as they share its pose; the client draws for each
  (`crates/client/src/scene/prop_play.rs`). **PROVISIONAL**
- A unit's model, and the PreGame stage's props, do not go by the hours. **PROVISIONAL**
- Blend 7 is drawn as in §5 for the PreGame figures alone, and takes the scene behind by its colour's luminance, not
  channel by channel. **PROVISIONAL**
- The figures of the costume windows keep the stand-in light: they are drawn without their materials' layers (`scene.rs`
  `LayeredMaterials::None`).

## 8. Compared with the client

The tutorial (world 3460), whose skies have no sun, by eye against pictures of a session with the client, taken from other
places and angles. Rider's Reef has the client's dusk: a purple sky, a dim warm light on the sand and the rocks, a dark platform at the
Hoverboard Projector. The Warfare Woods, lit by the maps' `LIT_*` props and by the server's units "Combat Lighting"
(`Creature2` 74949 to 74951, `LIT_Boss_NPE_Combat.m3`, scaled by `modelScale`), the ice cave and the docking bay are alike in light
and colour too. The reef takes the props' colours (§2): the three beams over the platform are of (0.58, 0.36, 0.26), (0.70, 0.40, 0.29)
and (0.34, 0.25, 0.16), and in white they turn its dusk into day.

**Open.** Two glows differ, for a reason not found; neither prop's record has details. The lamps of the reef's dome pillars are
red in the client's picture and cyan in ours, and the floor round the ice cave's Cryo Projector glows green all over in ours, where the
client's is dark with thin lines.

Outside Riverstone Caverns by night (world 22 at (-2633, -728.4, -4109), 5172 s of the day; real-client capture of 2026-12-26), Openstar with the
same eye, mean colours of the same parts of the picture `[measured]`:

| Part | Client | Without the night light | With it |
|---|---|---|---|
| Grass right of the path | 33, 68, 54 | 7, 21, 32 | 30, 63, 51 |
| The path | 48, 48, 39 | 12, 17, 24 | 47, 49, 39 |
| Rock on the right | 28, 36, 38 | 6, 10, 20 | 28, 35, 38 |
| Rock on the left | 21, 27, 32 | 7, 11, 21 | 22, 27, 32 |

The grass is about 7% darker than the client's; why was not looked into.
