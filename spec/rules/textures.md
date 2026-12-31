---
title: Textures: what a .tex becomes on the GPU, its blocks and mips, and which of them are had at a distance
status: derived
date: 2026-12-26
client_functions:
  - FUN_1402af030
  - FUN_1402affc0
  - FUN_1402bdeb0
  - FUN_1402bec70
  - FUN_1402bfa80
  - FUN_1402bd690
  - FUN_1402c7250
  - FUN_1402c77d0
  - FUN_1402c74e0
  - FUN_140288840
  - FUN_140288980
  - FUN_1402887a0
  - FUN_140289190
  - FUN_1402f6200
  - FUN_14036dc40
  - FUN_14036e3a0
  - FUN_1403788a0
  - FUN_14037d540
  - FUN_140017250
  - FUN_1401e1a80
  - FUN_1401e1880
  - FUN_1401e5bc0
  - FUN_1401e65c0
  - FUN_14037f4a0
  - FUN_140368740
  - FUN_1400fe2e0
  - FUN_1400fe590
  - FUN_140108f00
  - FUN_1402aebb0
  - FUN_1402b0970
  - FUN_1402b5280
  - FUN_1402b45a0
  - FUN_1402b4d10
  - FUN_1402b47a0
  - FUN_1402b56e0
  - FUN_1402b5780
  - FUN_1402b6d30
  - FUN_1402b7240
  - FUN_1402b7ca0
  - FUN_14011c970
  - FUN_140109290
  - FUN_140108e80
  - FUN_1400fddf0
  - FUN_1401048d0
  - FUN_1401045a0
  - FUN_1401070b0
  - FUN_1401073a0
  - FUN_1401074d0
  - FUN_1400f52e0
  - FUN_1400f5890
  - FUN_14010dd80
  - FUN_140135ad0
  - FUN_14013cc70
---

# Textures

The client gives the GPU a `.tex` with the mips it is stored with, in DXT blocks: those of the file, or DXT5 it encodes on the
CPU from a picture of the DCT codec. It has each texture only from the mip on that its nearest user is seen at.

Read in the machine code of the DirectX 11 device; the DirectX 9 one was not read. "Texture formats" are the client's own
numbers, the header's too, whose DXGI formats are in the table at `0x140ae8120`: 0 is `B8G8R8A8_UNORM`, 6 `R8_UNORM`,
13, 14 and 15 `BC1`, `BC2` and `BC3_UNORM`. Bytes and block sizes are in the table at `0x140ae5200`, 0x2C a format.

## 1. The header's fields used here

`ARCHITECTURE.md` ("Client data & textures") has the file's layout.

| Offset | What |
|---|---|
| `+0x18` | how many mips, stored smallest first |
| `+0x1C` | the format of raw storage; 0 with the DCT codec |
| `+0x20` | storage: 0 raw, 1 the DCT codec. Others are refused |
| `+0x24` | the codec's pixel mode |
| `+0x38` | the codec's sizes, a `u32` a mip, 12 at most |
| `+0x68` | the format a picture of the codec is to become (§3) |

`[data]` Of the archives' 43,445 textures in the codec all have their full chain of mips and sides that are multiples of 4;
196 have 1 at `+0x68`, skies and store cards for the most part, and none has 2.

## 2. Reading one (`FUN_1402af030`)

A texture is asked for by path, with the number of largest mips to leave out and flags (device vtable `+0x50`). Bit `0x100`
of the flags is one level alone: the UI's textures and the dyes' ramps have it. The texture is then made without the
others.

- The mips left out are at most as many as keep the first one a whole number of blocks, where the file is stored in blocks.
- Raw storage goes up as it is stored, in the format the device has for it (its vtable `+0x2D8`).
- The DCT codec goes to a job of its own (`FUN_1402affc0`).

## 3. A picture of the DCT codec (`FUN_1402affc0`)

It becomes, in this order:

1. what the caller asks for, if anything (texture `+0x5C`; every call read passes 0);
2. what `+0x68` of the file asks for, 1 format 0 and 2 format 15 (the table at `0x140ae6390`);
3. by the console variable `gfx.jpgdstfmt`: DXT5 at 0, its default, and BGRA8888 at anything else.

If that is a DXT format and the first mip taken has a side that is not a multiple of 4, it is BGRA8888 after all.

Each mip is decoded by itself. The inverse DCT works in 16-bit integers (`FUN_1402bd690`); chroma is kept to -256..255. In
the colour modes, with `>>` arithmetic:

    t = Y - (Cg >> 1)      G = clamp(t + Cg)      B = clamp(t - (Co >> 1))      R = clamp(B + Co)

so that the red is got from the blue as it was clamped.

**The blocks.** Each 4 x 4 of the decoded texels becomes one DXT5 block. A small mip takes what the codec's own block has past
the picture's edge.

- **Ends** (`FUN_1402c7250`): the least and the greatest of each channel, each drawn in by `(max - min) >> 4`. Red changes
  ends where the sum over the texels of its distance from the middle times the green's is negative, and blue likewise.
  The first colour and the first alpha are the greater ends.
- **Alpha** (`FUN_1402c77d0`): the nearest of the eight steps, by the limits half a step above each: `half = (max - min) x 4682
  >> 16`, and `((i x max + (7 - i) x min) x 9363 >> 16) + half` for `i` 1 to 6, `min + half` for 0.
- **Colour** (`FUN_1402c74e0`): of the four colours the one whose channels differ least in sum. The ends are taken as they come
  out of the block, but with 6 bits of blue and 5 of green, the reverse of what the block has. So a texel between two
  colours can get the next to its nearest.

`verified`: our decoder and encoder make the same bytes, as RGBA8 and as blocks, as the client's functions called on the same
36 files, 12 of each pixel mode, at every mip (2026-12-26).

## 4. The largest mip (`lod.textureLodMin`)

`lod.textureLodMin` (0 to 10, 1 by default; land renderer settings `+0x20`, scene `+0xA0`) is the first mip any texture of the
world is had from. The scene hands it on with `lod.texLodBias` (`+0xA4`) as the first two of three numbers, the third being how
many metres a pixel covers (§5): to models, to the land's layers (`FUN_14037d540`) and to figures (§6).

When it first starts the client picks it with other `lod` variables by the machine (`FUN_140017250`), by a level of 0
(lowest) to 2 that indexes three presets (`0x140c3b108`, `0x140c3b078`, `0x140c3af68`):

| Level | `lod.viewDistance` | `lod.farFogDistance` | `lod.clutterDistance` | `lod.textureLodMin` | `lod.shadowMapSize` |
|-------|--------------------|----------------------|-----------------------|---------------------|---------------------|
| 0 | 256 | 1024 | 32 | 2 | 1024 |
| 1 | 640 | 1536 | 64 | 1 | 2048 |
| 2 | 1024 | 2048 | 64 | 0 | 4096 |

The level starts from the Windows version, and each later test can only lower it (`0x140017285`..`0x1400174ab`). The
comparisons are unsigned.

1. **Windows version** (`FUN_140193b70`, `VerifyVersionInfoW` on major, minor and service pack, `>=`;
   `0x140017285`..`0x1400172ff`): below 6.0 is 0, 6.0 below 6.1 is 1, from 6.1 on 2.
2. **Processors** (`GetSystemInfo`, `dwNumberOfProcessors`; `0x14001730c`..`0x140017323`): 2 or fewer caps it at 0, 4 or
   fewer at 1.
3. **Memory** (`GlobalMemoryStatusEx`; `0x140017340`..`0x140017388`): `ullTotalPhys <= 4 GiB` or
   `ullTotalVirtual <= 2 GiB` caps it at 0. Else it is capped at 1 unless `ullTotalPhys > 8 GiB` and
   `ullTotalVirtual > 4 GiB`. The second value is the address space (the struct's `+0x28`), not the free memory.
4. **Video memory** (the renderer at `0x140c65670`, vtable `+0x2c8`, the returned struct's 64 bits at `+0x48`;
   `0x14001738b`..`0x1400173c4`): 512 MiB or less caps it at 0, 1 GiB or less at 1. That this is the card's dedicated
   memory is a reading.
5. **The system assessment**, only while the level is above 0 (`0x1400173c8`..`0x140017482`): through COM
   (`CoCreateInstance`, then vtable `+0x40`, `+0x40`, `+0x50` on what each returns; by the WinSAT interfaces' layout
   `get_Info`, `get_AssessmentState` and `get_SystemRating`, names read from those offsets). If every call succeeds and
   the state is 1 or 2, a rating below 4.0 (`0x140b79fe8`) caps it at 0 and below 7.0 (`0x140b7a01c`) at 1. It is the
   overall system rating, not a graphics score. A failed call or another state changes nothing.

The level is also written to a console variable, `lod.defaults` (from `0x1400174ab`). The function sets further variables
there, which were not read.

## 5. The mip had at a distance

Everything that wants a texture of the world says at which mip (`FUN_140288840`), and says so again as that changes
(`FUN_140289190`). The texture counts the users of each. It is made again from the file with a larger mip as soon as one wants
it (`FUN_140288840`), and with a smaller one once none wants the larger (`FUN_140288980`). The old one is used until the new
one is there.

The mip (`FUN_1402887a0`):

    mip = trunc(max(lod.textureLodMin, log2(side x density x metres) + lod.texLodBias))     0 to the last

- `side` is the longer side of the texture's largest mip in texels.
- `density` is how often the texture repeats over a metre of the model: `+0x08` of the model's texture record
  (`.m3` slot `0x1C0`, 0x20 bytes each), an `f32`.
- `metres` is how much of the model a pixel covers (`FUN_14036dc40`): `max(d, near) / scale x 2 / (height x m11)`. `d` is
  the distance to the near side of the model's sphere, its lower 20 bits cleared so that it goes in steps of an eighth. `height`
  is the picture's in pixels and `m11` the projection's (`FUN_14036e3a0`): `2 / (height x m11)` is `2 tan(fov / 2) / height`.

`d` is from the camera. For a prop, with `lod.textureLodMin` 0 and the camera less than 16 m from the point it looks at, it is
from that point less those metres (`FUN_1403788a0`): zooming out does not change it.

A prop is looked at again after `7.8 ms` for each metre, 0.25 s at least and 8 s at most (`FUN_1403788a0`).

## 6. A figure's atlases (`FUN_1401e1a80`)

A figure's skin, armour and two more atlases are composed on the GPU as BGRA8888, `1024 >> n` texels a side with `7 - n` mips
(`FUN_1401e65c0`), each mip from the pieces' own of its size (`FUN_1401e5bc0`). Figures of one look share them; the atlas has
the largest `n` any of them wants:

    n = trunc(max(lod.textureLodMin, log2(1024 x density x metres) + lod.texLodBias))       0 to 6

`density` is the least of the body's and the pieces' textures in substitution slot 1, 5, 9 or 11, for the four atlases
(`FUN_1401e1880`, `FUN_1401e7fb0`); infinite where none has the slot, which makes that atlas 16 texels a side. For 5 s after `n` last changed, a wish less than two steps up leaves it as it is. Going down composes the atlas anew;
going up copies the mips there are.

## 7. Which props are there (`FUN_14037f4a0`)

The map's cells of 32 m are loaded within `lod.viewDistance` of the point looked at, on the ground (`FUN_140368740`). A cell's
`PROP` chunk, after its fields, is the ids of the placements in the tile's `PROp` block that stand in it. Each is made, and its
model read, with the first cell that names it, and goes with the last; groups (type 4) are passed over. `[data]` In 12 tiles of
`Eastern` and `Western` every one of 7,657 placements is named by a cell.

## 8. Openstar

`openstar-vfs` `tex::levels` does §2 and §3 (`bc3.rs`, `tex_dct.rs`), `tex::level_of` §5's formula; `textures.rs` has the settings
and the metres a pixel covers, `near.rs` §7.

- A texture has all its mips from `lod.textureLodMin` on, whatever its distance: §5 is not done. `openstar --texture-memory`
  says what it would save.
- A change of `lod.textureLodMin` holds for textures read after it.
- `graphics_preset.rs` ports the choice of §4. It sets each of the variables nobody has set; **PROVISIONAL**, as what the
  client takes for a first start was not read. **PROVISIONAL**: the card's memory is the Vulkan device's largest
  device-local heap. **PROVISIONAL**: the system assessment is not asked for (deprecated, and absent on current Windows,
  where the client's call would fail and change nothing). The Windows version is taken as 10, which Rust needs.
- `lod.texLodBias` is the samplers' bias, not the loader's.
- **PROVISIONAL**: 16-bit and L8 textures go up as RGBA8; an L8 one is grey, where the client's reads `(l, 0, 0, 1)`.
- **PROVISIONAL**: the skies' models follow `lod.textureLodMin` too. Whether the client's do was not read.
- A figure's atlases are made by §6 only while half of the memory the client may have is taken, and for half the distance;
  else they are at their largest. Their mips are halvings of the composed picture, not composed of the pieces' mips.
- §9 and §10 are `resources.rs` and `sprite.rs` of `openstar-ui`, `LoadSprites` and `LoadForm` in `window.rs` of
  `openstar-lua`, and `tga`, `dds` and `picture` of `openstar-vfs`. Not yet: web addresses, and the `.dds` files §9 names. A
  name outside `UI\` and `Map\` that is in neither addon folder is still looked for in the archives. **PROVISIONAL**: a grey
  picture is grey, where the client's has one channel.
- A deliberate deviation: the `.bmp` and `.tga` files of a `<Folder>` count for any `Path` under the user's `Addons`, not only
  for one that spells the folder out (§10).

## 9. A sprite's texture, and the pictures of user addons

A sheet's `Texture` is a path of the archives where it starts with `UI\`, `ui\` or `Map\`, and is taken as it stands with a `:` in
it. Any other is under the user's `Addons` folder (`FUN_1400fe2e0`), so `TwinkiePlates\Textures.tga` names its addon's folder.

Whether there is such a texture (`FUN_1400fe590`): the file as named is looked for first, then the one of that name with the
extension `.tex`. When there is neither, both are looked for again in the folder of the addon being run
(`FUN_140108f00`; the folder is `+0x310` of `DAT_140c63650`).

The extension tells how the file is read (`FUN_1402aebb0`): `.tex`, `.tga`, `.dds`, `.png`, `.bmp`, `.jpg` or `.jpeg`, any other being
refused. A path that starts with `http` is fetched. As the UI's textures have flag `0x100` (§2), the picture gets no mips and
keeps its size (`FUN_1402b0970`).

**A `.tga`** (`FUN_1402b5280`):

- Refused by its header (`FUN_1402b45a0`): a colour map, interleaving (`0xC0` of the descriptor at `+0x11`), a side of 0, types
  other than 2 and 3 and their run-length encoded 10 and 11.
- Types 2 and 10 have 16 (`B5G5R5A1`), 24 or 32 bits a texel, types 3 and 11 have 8 (`R8_UNORM`).
- The first row is the lowest unless the descriptor has `0x20`, the first texel of a row the left one unless it has `0x10`.
- A packet that goes on past its row is an error (`FUN_1402b47a0`), and so is a file that ends early.
- If no texel of a 16 or 32-bit picture has any alpha, all of it is opaque (`FUN_1402b4720`).

**A `.dds`** (`FUN_1402b6d30`, its header `FUN_1402b5780`): the magic, a header of `0x7C` bytes and a pixel format of `0x20`, else it is
refused. With the fourCC `DX10` the `DXGI_FORMAT` is at `+0x80` and the texels at `+0x94`. Otherwise the format is the first row that
fits of the 44 at `0x140c40860` (`FUN_1402b56e0`: 0x28 bytes, the `DXGI_FORMAT`, what to convert, and the pixel format): `DXT1` to `DXT5`,
`BC4` and `BC5`, two packed ones, plain texels of 8 to 32 bits by their masks, grey and alpha ones, floating point ones and
palettes. The 16-bit ones become RGBA8. Openstar reads `DXT1` to `DXT5` and the plain, grey and alpha texels of up to 8 bits a
channel, and refuses the rest, which no picture of the UI needs.

**A `.png`, `.bmp` or `.jpg`** (`FUN_1402b7ca0`): Windows' imaging component reads the first frame, by what is in the file, so the
extension need not be the right one of the three. `FUN_1402b7240` picks the format of the texture.

## 10. The sprite sheets of user addons

**`Apollo.LoadSprites(file or XmlDoc, strSheet)`** (`FUN_14011c970`) returns nothing. The file is found as a texture is (§9,
`FUN_1401048d0`). Without a name the sprites go into the library's first sheet, not into one named after the file
(`FUN_140109290`: an empty name is the first sheet, a null one the file's name without folder and extension).

After a file is read, every sprite of its sheet goes into the library's map again, by its full and by its bare name, and takes
the place of one that has the name (`FUN_1400fddf0`). A look-up takes the full name, then the part behind the `:`
(`FUN_140108e80`). So a bare name is the sprite of the sheet that was read into last, and `File:Name` finds a sprite that was
loaded without a sheet's name.

**A form file's own** (`FUN_1400f5890`): the `<SpriteFile Name>` and `<TemplateFile Name>` children of `<Forms>` are files in the form
file's folder, read as sheets named after the file and as window templates (`FUN_14010dd80`). That is only for
`LoadForm` with a file's name, and only where that file is in the user's `Addons` folder (`FUN_1400f52e0`). `LoadForm` with an
`XmlDoc` (`FUN_14011cf30`) and the windows' own form loader (`FUN_1400d80e0`) pass 0 and read neither.

**`<SpriteXMLFile>` in the `toc.xml`** loads nothing: `FUN_140135ad0` keeps the names, and `FUN_14013cc70` only takes the files' times
for the addon's newest one. No caller of `FUN_140109290` has them.

**`<Folder Name Path>`** (`FUN_1401070b0`, `FUN_1401073a0`, `FUN_1401074d0`): the sheet's folders are read before its other elements
(`FUN_1401045a0`), so a sprite the sheet names itself wins. `Path` is resolved as a texture's (`FUN_1400fe2e0`), without a second
look in the addon's own folder. `*.tex` files are listed, and `*.bmp` and then `*.tga` ones only if `Path` as written holds the full
path of the user's `Addons` folder.
