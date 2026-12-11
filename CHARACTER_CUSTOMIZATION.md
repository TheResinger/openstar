# Character customization / appearance assembly

How WildStar turns a character's stored appearance into the models and textures
that make up the visible figure (face, eyes, ears, hair, tail, skin). This is the
"costume" system. Written from an RE spike against the live `D:/WildStar/Patch`
data (Human Male as the worked example); all table/field names are verbatim from
the `.tbl` files.

## The short version

A character is **not** one mesh. It is a **base body M3** plus a set of
**per-slot pieces**, each piece chosen by an `itemDisplayId` and resolved through
`ItemDisplay.tbl` into model(s) + texture(s). The base body we already load
(`Race.tbl` → `Human_M.M3`) is only the torso/limbs + a bald head shell; the
face, eyes, ears, hair and tail are separate pieces we do **not** load yet. That
is why the head currently renders as a blank skin-coloured shape.

## Where the per-slot choices come from

Two sources, used at different times:

1. **At character select / in-world (what we need now):** the server character
   summary's **`appearance` ItemVisual list** already carries the resolved choice
   per slot: `slot` (7b) + `display`=`itemDisplayId` (15b) + colour (14b) +
   dye (32b). So runtime assembly is just: for each appearance ItemVisual →
   `ItemSlot` tells you the body slot, `ItemDisplay[display]` tells you the
   geometry + textures. **No table lookup chain needed at runtime** beyond
   `ItemDisplay`. (NB the `OPENSTAR_FAKE_CHARACTERS` roster has an EMPTY
   appearance list, so this can only be exercised against the real server.)

2. **At the creation screen (later, slice 2):** `CharacterCustomization.tbl`
   maps `(raceId, gender, itemSlotId, labelId00/01, value00/01)` →
   `itemDisplayId`. i.e. it turns the slider/選択 choices (label = "Face",
   value = 3, …) into the `itemDisplayId` that then feeds source #1. Supporting
   tables: `CharacterCustomizationLabel` (27 labels, localizedTextId),
   `CharacterCustomizationSelection` (label → allowed value + unlock cost),
   `CustomizationParameter`(+`Map`) (bone-slider parameters: scl/rot/pos per
   `body` bone). Not needed to just DISPLAY an existing character.

## The body slots (`ItemSlot.tbl`, EnumName)

Customization-relevant slots (the `Body*` block):

| id | EnumName  | piece                                   |
|----|-----------|-----------------------------------------|
| 24 | BodySkin  | skin colour/normal maps for the body    |
| 25 | BodyFace  | the head model (eyes/brows/mouth geo)   |
| 26 | BodyEye   | eyes                                    |
| 27 | BodyEar   | ears                                    |
| 28 | BodyHair  | hair                                    |
| 29 | BodyTatoo | tattoo/warpaint overlay                 |
| 30 | BodyTail  | tail (tailed races)                     |
| 31 | BodyHand  | hands                                   |

(1–23 are armor/weapon/held slots; gear uses the same `ItemDisplay` resolution.)

## `ItemDisplay.tbl` (8737 records, 44 fields) — the resolver

The fields that matter for body pieces:

- `description` — human label, e.g. `CHR_Human_M_Skin_01`, `CHR_Human_M_Face_01`.
- `skinnedModel` / `skinnedModelL` — an M3 **skinned to the body skeleton** (the
  face/eye/hair/tail geometry). `L` = a lower-detail variant.
- `skinnedTexture0/1`, `modelTextureIdSkinned00/01` — textures for that model
  (often empty; the real texture is the skin*Map below).
- `objectModel` / `attachedModel` (+ `modelAttachmentIdAttached`) — a rigid model
  attached at a bone (used by some pieces / gear), vs the skinned path.
- `skinColorMap`, `skinNormalMap`, `skinMaskMap`, `skinDyeMap` — the **actual
  textures** to bind, e.g. `CHR_Human_M_Face_01_Color.tex`. For BodySkin (id 24
  display) these REPLACE the body's skin texture; for BodyFace they texture the
  head model.
- `armorColorMap` / `armorNormalMap` / `armorMaskMap` / `armorDyeMap` — same, for
  gear.
- `modelMeshId00..03` — **body submesh gating**: which geometry group(s) of the
  BASE body to show for this piece (e.g. Face_01 → `modelMeshId00 = 12`). The
  body M3's 36 submeshes are variant groups; a display row selects which show.
- `componentRegionFlags` — which body regions this piece occupies (so overlapped
  body parts can be hidden under armor). Bitmask.
- `dyeChannelFlags`, `itemColorSetId` — dye/tint channels (colour14/dye32 from the
  ItemVisual drive these). See "Dyes" below.

### Worked example (Human Male)

- `ItemDisplay[5]` = `CHR_Human_M_Skin_01` (a **BodySkin**): no model; just
  `skinColorMap = ...\CHR_Human_M_Skin_01_Color.tex` + `skinNormalMap`. Replaces
  the body's skin texture.
- `ItemDisplay[135]` = `CHR_Human_M_Face_01` (a **BodyFace**):
  - `skinnedModel = Art\Character\Human\Male\Heads\Face_01.M3`
  - `skinColorMap = ...\CHR_Human_M_Face_01_Color.tex`
  - `modelMeshId00 = 12`

## Two gotchas the spike caught (would have broken a blind implementation)

1. **Path token rewrite.** `skinnedModel` is stored as `...\Heads\Face_01.M3`,
   but the file on disk is **`Face_01_Human_M.m3`** — the stem gets a
   `_{Race}_{SexLetter}` token inserted before the extension (Race = the race
   folder name, e.g. `Human`; SexLetter = `M`/`F`). The literal `Face_01.M3`
   does not exist. Resolution rule to implement:
   `strip ".M3"` → append `_{Race}_{M|F}.m3`, then `ClientData://` + `\`→`/`.

2. **Separate skeleton + different scale.** `Face_01_Human_M.m3` is 3641 verts,
   14 submeshes, **its own 38-bone skeleton** (NOT the body's 177), 8 anims, and
   is authored at a **different scale** (head AABB ≈ 0.24 units wide / y 1.84–2.08)
   than the body (AABB ≈ 17 wide / y up to 8.64). So the head is NOT placed by raw
   vertex positions — it attaches via a bone/attachment transform that reconciles
   the two spaces. The head model's embedded material texture is a dev placeholder
   (`Art\Dev\BLANK_Grey.tex`); the real texture is `ItemDisplay.skinColorMap`.
   HOW the head skeleton attaches to the body (which body bone, what transform)
   is the main open question for the implementation — likely the head's root bone
   maps to a named body head/neck bone, or there's an attachment-point table.

## Implementation plan (display-only, slice 1d)

1. `vfs::tbl` readers for `ItemDisplay` + `ItemSlot` (both parse already via the
   generic `Tbl`; add typed accessors / a small `ItemDisplay` struct).
2. A `CostumePiece` resolver: `itemDisplayId` → { optional skinnedModel path
   (token-rewritten), skinColor/normal map paths, modelMeshId gating list }.
3. In `main.rs` character load: from the summary's `appearance` list, resolve each
   `Body*` slot. Load the base body (BodySkin texture override) + each piece's
   skinnedModel.
4. Renderer: draw the base body + each piece model. Resolve the head-attachment
   transform (open question above) so the head sits/scales/animates correctly.
   Gate base-body submeshes by `modelMeshId` (needs the body submesh group id —
   check whether `vfs::m3` already exposes a per-submesh mesh/geometry id; add if
   not).
5. Dyes/tints (colour14/dye32) and `CharacterCustomization` creation-screen
   lookup come later.

## Resolved + implemented (slice 1d, display-only — `crates/client/src/costume.rs`)

- **Head→body attachment = shared bone id.** Every M3 bone has a `KeyBoneId` at
  record offset `0x00` (mostly `0xFFFF`; small ids on key bones) — now parsed as
  `Bone.id`. A head and its body share ids **62 (neck) and 73 (head)** at IDENTICAL
  bind positions, so the two skeletons are in the SAME space. We drive each piece
  bone that shares an id with the body from the body's animated world transform,
  and accumulate piece-only bones (facial) down the piece hierarchy from there;
  skin matrix = `world · piece.inverse_bind`, as normal. No special scale fix-up
  needed — the matching bind space absorbs it. (`attachment_skin` in scene.rs.)
- **Skin is a composited atlas, not per-submesh textures (the component system).**
  This replaced an earlier approach that guessed a region per submesh from material
  "region" bytes (actually specular fields) and bound per-region split files with
  name/size heuristics. How it really works, confirmed against the data:
  - `ComponentRegion.tbl` names each region (`Skin_Head`, `Skin_Eye`, `Skin_Body`,
    …) and its `componentMap` (0 = skin, 1 = armor, 2 = guild, 3 = hoverboard).
  - `ComponentRegionRect.tbl` gives, per `(componentLayoutId, regionId)`, the pixel
    rectangle that region occupies in a 1024² skin atlas. The race's
    `componentLayoutId` comes from `Race.tbl` (`componentLayoutId{Male,Female}`;
    Human = 2).
  - Each source skin map ships **pre-cropped to exactly that rectangle** as a
    `<stem>.<RegionEnumName>.tex` sibling — verified: `Skin_Head` = 704×384 = the
    `(320,640)-(1024,1024)` rect of layout 2, `Skin_Eye` = 192×128, `Skin_Body`
    = 320×1024, all exact.
  - A single model's UVs address the **whole atlas** (a head model's submeshes
    sample the eye-rect, head-rect, body-rect, … — so you cannot bind a per-region
    crop per submesh). `costume::build_skin_atlas` composites: it seeds colour +
    normal from the body model's embedded (full-atlas) skin maps, then alpha-overs
    each body visual's region crops into their rects, in a fixed slot order (skin
    first, then face/eye/ear, hair/tail last). The finished atlas is bound to the
    body **and every piece**, colour → substitution slot 1, normal → slot 2.
  - **Each visual only paints the regions it owns — this is essential, not an
    optimisation.** A skin colour map ships a `.<Region>.tex` split for EVERY region
    (a hair map carries an opaque-black `Skin_Body`/`Skin_Arm` split; an eye map a
    black `Skin_Arm`; …). Blitting every split that happens to exist on disk makes a
    hair piece paint the whole torso black — which is exactly what broke every female
    and Mordesh body (males happened to ship no black body split, so they looked OK).
    Two gates fix it:
    1. **`componentRegionFlags` gate.** Each `ItemDisplay` row carries a bitmask over
       `ComponentRegion` ids: region `r` is owned iff bit `r` is set (verified: eye
       `256`=bit 8=`Skin_Eye`; Human hair `30`=bits 1,2,3,4=`FacialHair/Hair/EarHorn/Head`,
       *not* Body/Arm). A visual composites a region only when its bit is set.
    2. **Body/arm are BodySkin-exclusive.** The flag gate alone is not enough: some
       races' overlay flags *do* claim the body (Aurin hair `54` sets bit 5 =`Skin_Body`,
       and its hair map's `Skin_Body` split is opaque black). Overlays are separate
       meshes textured from their own regions and never repaint the torso, so
       `Skin_Body`/`Skin_Arm` are only ever written by `BodySkin` (slot 24).
  - **BodySkin composites opaquely.** Some races author the base skin colour map with
    a **zero alpha channel** (alpha is unused for the bottom layer — e.g. Human F,
    `CHR_Human_F_Skin_01_Color` is fully transparent). Alpha-over would skip it and
    leave only the seed, so `BodySkin` crops are forced opaque; overlays keep alpha
    blending so the hairline/face/eye detail layers over the skin.
  - This also dissolved the old eye problem: the eyeball submesh's native UVs
    already point at the atlas eye-rect once the atlas is bound (no UV reprojection
    hack), and `BodyEye` (slot 26, model-less) simply contributes the iris crop to
    the `Skin_Eye` rect like any other visual.
- **Stem → crop resolution** is exact (`resolve_region_split`): `<stem>.<Region>.tex`
  via the case-insensitive VFS, with a `_{Race}_{Sex}` token inserted before the
  `_Color`/`_Normal` suffix for the races that store a token-less stem. No fuzzy
  name/size matching.
- **Model path token** (`Face_01.M3` → `Face_01_Human_M.m3`) handled by
  `rewrite_skinned_path` (reads race/sex from the path's own folders).
- **Default appearance.** When the summary's `appearance` list is empty (offline
  dev roster), defaults come from the first `CharacterCustomization` row per
  (race, gender, body slot) — so the fake roster shows a face/ears/hair too.
- Dev tools (no window): `--dump-costume <race> <sex>` prints the assembled costume
  (body, skin-atlas size, pieces) from `CharacterCustomization` defaults;
  `--dump-atlas <race> <sex> <out_dir>` writes the composited colour + normal atlas
  as raw RGBA8 (`<w>x<h>.rgba`) for off-line inspection; `--dump-account <email>
  <password>` logs in against the live server and dumps each real character's costume
  (the real `appearance` path, which the offline roster can't exercise).
  `OPENSTAR_FAKE_CHARACTERS=<race>:<sex>` seeds a single selected character of that
  race/sex on the stage (for capturing one combo without driving the UI).

## Still open / deferred

- **Normal atlas is built but not sampled.** `SkinAtlas.normal` (slot 2) is
  composited, but the scene shader is a single-texture Lambert lit from vertex
  normals; wire a second binding when it gains normal mapping.
- **Submesh gating (`modelMeshId00..03` / `anatomy_id`).** We draw ALL base-body
  submeshes (36 for Human M); the variant groups overlap but read acceptably.
  `m3::Submesh::anatomy_id` is the `ModelMesh` id to gate on — not yet applied.
- Facial animation: facial bones are static (neutral); only the shared neck/head
  bones follow the body idle.
- **Armour dyes.** Only the skin path (component map 0, single ramp) is
  implemented; armour's three-channel packing (below) waits on gear layering.

## Dyes (implemented — `crates/client/src/dye.rs`)

Reverse-engineered from `WildStar64.exe` (component compositor around
`0x1401e5bc0`, layer loader `0x1401e4b60`, colour-set packer `0x1401dc0d0`) and
the disassembled `Shaders/ComponentPS.ps_4_0.sho` (12 permutations, D3DCompiler).

**Data chain.** A dyeable display has a `skinDyeMap` (split per region like the
other maps, `<stem>_Dye.<Region>.tex`) and an `itemColorSetId`. `ItemColorSet`
gives three `DyeColorRamp` ids (one per dye channel); `DyeColorRamp.rampIndex` is
a row of `Art/Dev/DyeColor_Skin_Ramp.tex` (256×300 BGRA strip, rows 1..108 used;
`componentMapEnum` 0 = skin ramps, ids 161..343; the armour ramps live in
`DyeColor_Armor_Ramp.tex`). Hair colour choices in `CharacterCustomization` are
just different display rows that share textures and differ only by colour set
(e.g. Mordesh F `Hair_Black_06` = set 44, `Hair_Purple_06` = set 40).

**Packed dye.** The client packs the three rampIndex values as
`0x80000000 | r2<<20 | r1<<10 | r0` (10 bits each). The server
`ItemVisual.dye_data` uses the same layout and wins when its high bit is set;
otherwise the display's colour set is packed. The dye map is only loaded when
the layer has a packed dye.

**Shader.** Per texel with dye value `d` (red channel) > 0:
`rgb = lerp(rgb, ramp(u = d − 0.5/255, row = r0), weight)`; normals pass through;
the result is then masked like any layer. The cbuffer is
`cb0 = (u scale, u offset)`, `cb1 = (v0, v1−v0, v2−v1, rowScale)` with
`vN = rN·rowScale + rowOffset`; the `cb1.w < v` test means *rampIndex ≥ 1*
(row 0 = undyed). Permutation index = `(dyeMap not L8) + 2·(skin ? 1 : 2) + 6·hasMask`:
- **Skin** uses only ramp 0 over the full `d` range.
- **Armour** (map ≠ 0) packs three channels into thirds of `d`:
  `s = 3d − 1.5/255`, channel = ⌊s⌋ selects r0/r1/r2, `u = frac(s)`.
- **Weight**: dye maps stored as **L8** (format 6, which is every character dye
  map; the client uploads them as `R8_UNORM`, so green reads 0) use the dyed fraction
  of the 3×3 neighbourhood (1 inside, an anti-aliased edge); other formats use
  the dye map's green channel.

A dyed layer with no colour map (Chua hair, Mordesh F `Hair_06_XXXX`) dyes the
client's default 1×1 colour texture, opaque black. Dev probe:
`OPENSTAR_DYE_SET=<slot>:<colourSetId>,…` re-dyes a slot with another colour set
(e.g. `28:40` = purple hair) for comparing against reference shots.
