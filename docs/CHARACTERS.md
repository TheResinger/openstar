# Characters: appearance assembly and render issues

How a character's stored appearance becomes the figure on screen, and the
rendering issues still open on the character-select stage.

- [Appearance assembly](#appearance-assembly): the costume system, from the
  server's appearance list to models, the skin atlas and dyes.
- [Render issues](#render-issues): per-race differences from the real client,
  with the tools for chasing them.

# Appearance assembly

How WildStar turns a character's stored appearance into the models and textures
that make up the visible figure (face, eyes, ears, hair, tail, skin). This is the
"costume" system. Written from an RE spike against the live `D:/WildStar/Patch`
data (Human Male as the worked example); all table/field names are verbatim from
the `.tbl` files.

## The short version

A character is **not** one mesh. It is a **base body M3** plus a set of
**per-slot pieces**, each piece chosen by an `itemDisplayId` and resolved through
`ItemDisplay.tbl` into model(s) + texture(s). The base body (`Race.tbl` →
`Human_M.M3`) is only the torso/limbs + a bald head shell; the face, eyes, ears,
hair and tail are separate pieces, and the skin of all of them is one composited
atlas. Openstar builds all of it (below, "How Openstar assembles it").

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

2. **At the creation screen:** `CharacterCustomization.tbl` turns the chosen
   `(label, value)` pairs into the display of each slot, which then feeds the
   same assembly. `openstar_rules::customization` has these rules, the face's
   bone sliders and the slider codes (`spec/rules/character-customization.md`);
   `costume::customized::appearance` makes of such a figure what
   `costume::assemble_appearance` builds. Not needed to just DISPLAY an existing
   character.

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
| 39 | BodyFacialHair | facial hair, jewelry               |
| 70 | BodyType  | no piece: a pose the body holds (below) |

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

## How Openstar assembles it (`crates/client/src/costume.rs`)

- **Head→body attachment = shared bone id.** Every M3 bone has a `KeyBoneId` at
  record offset `0x00` (mostly `0xFFFF`; small ids on key bones) — now parsed as
  `Bone.id`. A head and its body share ids **62 (neck) and 73 (head)** at IDENTICAL
  bind positions, so the two skeletons are in the SAME space. We drive each piece
  bone that shares an id with the body from the body's animated world transform,
  and accumulate piece-only bones (facial) down the piece hierarchy from there;
  skin matrix = `world · piece.inverse_bind`, as normal. No special scale fix-up
  needed — the matching bind space absorbs it. (`attachment_skin` in scene.rs.)
- **Pieces match body bones by name hash, not KeyBoneId.** The u32 at bone
  record `0x08` is a per-bone name hash (`0` on unnamed helpers), identical in a
  body and its pieces (Aurin F thigh `0xA6CE75CE` in the body and in
  `AMR_Medium_Medium_002_Pants_Aurin_F`). `FUN_140300fd0` reads it and
  binary-searches the parent model's bones for it through the hash-sorted
  lookup at header slot `0x1A0`, then copies that bone's pose. Armour's thighs,
  shins and arm chains have KeyBoneId `0xFFFF`, so matching by id left them
  rigid on the pelvis or shoulder at bind pose (legs not following, arms held
  out). `piece_drivers` now matches by `Bone::name_hash`.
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
  dev roster), the character looks as a new one of its race, sex and faction does
  before anything is chosen (the smallest value of every label).
- **The face's bones.** A character's `bones` (and the sliders of one being made)
  move eleven bones of the BodyFace model, within the limits that model carries.
  `customized::FaceBones::shape` moves the face's vertices once, when the costume
  is assembled (`spec/rules/character-customization.md` §4). No other piece moves.
- **The body type.** The display in slot 70 names a `ModelPose.tbl` pose and its
  weight (`modelPoseId`, `modelPoseBlend`), which the body holds over all its
  animations (`Costume::body_pose`, `scene/poses.rs`).
- Dev tools (no window): `--dump-costume <race> <sex>` prints the assembled costume
  (body, skin-atlas size, pieces) from `CharacterCustomization` defaults;
  `--dump-customization <race> <sex>` lists what can be chosen, and
  `OPENSTAR_FAKE_LOOK` dresses the fake characters in a look (`docs/agents/debugging.md`);
  `--dump-atlas <race> <sex> <out_dir>` writes the composited colour + normal atlas
  as raw RGBA8 (`<w>x<h>.rgba`) for off-line inspection; `--dump-account <email>
  <password>` logs in against the live server and dumps each real character's costume
  (the real `appearance` path, which the offline roster can't exercise).
  `OPENSTAR_FAKE_CHARACTERS=<race>:<sex>` seeds a single selected character of that
  race/sex on the stage (for capturing one combo without driving the UI).

## Weapons (`ItemSlot` 20 `WeaponPrimary`)

Most weapons are not skinned pieces but rigid **object models** the costume
holds at body attachment points (`ModelAttachment.tbl`):

- `FUN_1401e6bf0` loads `ItemDisplay.objectModel` into the right-hand
  instance and, when `objectModelL` is set, the same `objectModel` path again
  into the left one. `objectTexture0/1` go into the model's texture
  substitution slots named by `modelTextureIdObject00/01` (3 and 4 on the
  generic claws and resonators, whose embedded textures are the defaults).
  It switches on geoset key `0x3d` and `modelMeshId00..03` (those below
  `0xca`), then plays sequence 150. The `skinnedModel` / `skinnedModelL`
  and `attachedModel` (at `modelAttachmentIdAttached`) of the same row load
  beside them.
- `FUN_1401e6820` picks the attachment ids for slot 20: right is costume
  `+0xc58` when the weapon is drawn (`(+0xc44 & 2) == 0`) and `+0xc48`
  is clear, else `+0xc50` unless `+0xc4c` is set; left the same with
  `+0xc5c` / `+0xc54` and bit 0. `FUN_1401e09e0` sets the `+0xc44` bits,
  `FUN_1401e0a70` `+0xc48` and `FUN_1401e0ad0` `+0xc4c`. The same choice
  recurs in `FUN_1401e7a30` / `FUN_1401e7c40`, and `FUN_1401e7940`
  attaches the instances through the body's vtable `+0x380`.
- `FUN_1401e0b40` maps the display's `item2TypeId` to a weapon class, the
  column of `ModelSequenceByWeapon.tbl` (`FUN_1401db470` remaps animation
  sequences by it): 1 one-handed, 2 Greatsword, 3 two-handed L, 4 Plasma
  Rifle, 5 Pistols, 6 Claws, 7 Resonators, 9 Psyblade, 10 Heavy Gun.

`FUN_1401e23c0` fills `+0xc50..+0xc5c` by the weapon's `Item2Type`
(`costume::weapon_points`): swords sheathe at `BACK_SWORD`, staffs at
`BACK_STAFF`, rifles and heavy guns at `BACK_RIFLE`, pistols at
`SHEATH_PISTOL_*`, resonators at `SHEATH_SHOCKPADDLE_*`, a Psyblade at `BACK`,
and claws nowhere (point 0, taken as not shown: **PROVISIONAL**). Drawn, they
are in the hands, claws at `CLAW_RT/LF` (204/203). When a weapon is drawn,
the hands' poses and the sequences that draw and sheathe it are
`scene/sheath.rs`'s: `spec/rules/spell-animation.md` §4.2. The character
select stage always shows it sheathed. Weapons stay at their
bind pose (sequence 150 is not played).

**A point is its bone's skinning matrix**, `world · inverse_bind`
(`scene::attachment_anchor`; `FUN_140305b60`, `FUN_140300fd0`), not the bone's
pose. Both models of a paired weapon are the same and nothing mirrors the left
one: what puts each the right way round and at the right size is in the body's
data. The Human male's right-hand points (3 and 204) have inverse bind −I, which
turns their mirrored bones back; the other races' weapon points scale what they
hold (Chua 1.25, Draken 0.925, Mordesh and Mechari 0.85, Granok 0.825, and
some of the back points of the female Human and Aurin). Ignoring it drew the
Human male's right claw, sword and gun back to front.

**A hoverboard is the rider's**, not the mount's: the mount the player steers is an invisible model
(`Invisible_Board`), and the server puts the board's `ItemDisplay` in slots 65 to 69 of the rider's visuals (0x0905).
`FUN_1401e6820` hangs it on the rider's attachment 89 (`BOARD`), and the rider stands on the mount's 66
(`MOUNT_PLAYER`). Its textures are region pieces of their own atlas (`costume::build_board_atlas`). So the player's
figure is rebuilt whenever its visuals change (`sync_world_character`).

## Still open / deferred

- **The normal atlases are read on the PreGame stage only.** Its figures are drawn through their materials' layers
  (`scene.rs` `CharacterAtlas`), with their normal maps, gloss, glow and lighting ids, and lit by the light rigs
  (`spec/rules/model-lights.md`). The world's figures and the costume windows' still take the legacy path: the colour
  atlas alone, lit from vertex normals by a stand-in light.
- Facial animation: facial bones are static (neutral); only the shared neck/head
  bones follow the body idle.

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
- **Armour** (map ≠ 0; `SkinDyes::apply_armor`, sampling
  `Art/Dev/DyeColor_Armor_Ramp.tex`) packs three channels into thirds of `d`:
  `s = 3d − 1.5/255`, channel = ⌊s⌋ selects r0/r1/r2, `u = frac(s)`.
- **Weight**: dye maps stored as **L8** (format 6, which is every character dye
  map; the client uploads them as `R8_UNORM`, so green reads 0) use the dyed fraction
  of the 3×3 neighbourhood (1 inside, an anti-aliased edge); other formats use
  the dye map's green channel.

A dyed layer with no colour map (Chua hair, Mordesh F `Hair_06_XXXX`) dyes the
client's default 1×1 colour texture, opaque black. Dev probe:
`OPENSTAR_DYE_SET=<slot>:<colourSetId>,…` re-dyes a slot with another colour set
(e.g. `28:40` = purple hair) for comparing against reference shots.

# Render issues

On the character-select 3D stage.

Known rendering issues on the character-select 3D stage, from comparing the live
render against the real-client reference shots (kept outside the repo as
`reference-characters/<race>_<sex>.png`). Grouped by character; `[ ]` open, `[x]` done.

Captures were taken offline via `OPENSTAR_FAKE_CHARACTERS=<race>:<sex>` (one combo
selected on the stage), with `OPENSTAR_CHAR_ZOOM=1` for the client's own face
close-up (the char-select camera slider, 0..1). Inspect the
composited skin atlas with `--dump-atlas <race> <sex> <out_dir>`; drop atlas layers
with `OPENSTAR_ATLAS_SKIP=<slot>,<slot>` to isolate one. `vfs_ls` has
`grep:<substr>` (find paths) and `tblgrep:<table>|<substr>` (find table rows).

The fake roster uses the `CharacterCustomization` defaults, so hair/skin/eye colours
legitimately differ from the reference shots. Only compare structure and texturing.

### Recently fixed

- [x] **Creatures drawn as a tangle of spikes and loose limbs** (the Rootbrute Grimspore, Creature2 13549; also
  spiders, pell, falkrin and 28 more creature models, whole or in part). Their bone map holds more than one palette and
  each submesh counts from its own (submesh `+0x10`); every vertex was counted from the first. Fixed in
  `vfs::m3`; the format is in `ARCHITECTURE.md`, "Bone palettes". The geoset gating and the textures were right.
  To look at any creature offline, use `OPENSTAR_WORLD_CREATURE` (`docs/agents/debugging.md`).
- [x] **Black body across all females + both Mordesh.** Overlay skin maps ship
  opaque-black `Skin_Body`/`Skin_Arm` splits that were being composited over the
  torso; BodySkin color maps with alpha-0 were being skipped. Fixed in
  `costume::build_skin_atlas` (region-flag gate + body/arm exclusive to BodySkin +
  opaque BodySkin). See "Appearance assembly" above.
- [x] **Faces white/grey/black, facial hair showing every variant.** Fixed by
  mask-driven atlas coverage (`skinMaskMap`) + `componentPriority` ordering + geoset
  gating (`modelMeshId` keys against the M3 geoset LUT).
- [x] **Masked layers missing on races whose stems omit the race token** (Mordesh
  eyes/hairline). `resolve_region_split` only inserted `_{Race}_{M|F}` before
  `_Color`/`_Normal`; `CHR_Eyes_Mask.tex` → `CHR_Eyes_Mordesh_M_Mask.*` never
  resolved, so the whole layer was skipped. Now also `_Mask`/`_Dye`.
- [x] **Mordesh/Mechari face covered by a tinted shell.** Their body M3 carries a
  bald stand-in head (submesh 0, anatomy 15, `BLANK_Grey`, every UV = 0,0). A
  bilinear repeat-wrapped sample at (0,0) averages the atlas's 4 corner texels (one
  in the eye rect), so it washed the face in the eye colour. Submeshes with
  degenerate UVs are now dropped (`costume::drop_placeholder_submeshes`).

### General

- [x] Undergarments. Per-race `Race.tbl` `itemDisplayIdUnderwear{LegsMale,
  LegsFemale,ChestFemale}`, composited as masked Skin_Body layers
  (`costume::underwear_visuals`). Mordesh M and Draken M have none in the table
  (Mordesh M's shorts are part of its base skin).
- [x] Underwear hides when legs/chest gear is equipped (world units; **PROVISIONAL** rule).
- [x] Dyes (`skinDyeMap` + `itemColorSetId` / server `dye_data`). Reverse-engineered
  from the client's atlas compositor + `Shaders/ComponentPS`; implemented in
  `crates/client/src/dye.rs` (write-up in `CHARACTERS.md`, "Dyes").
  Verified against the references: Mordesh F with `OPENSTAR_DYE_SET=28:40`
  (Hair_Purple) matches the purple-haired reference; every Aurin F hair colour
  (Gold/Blue/White/Orange/Green…) now renders its named colour, where before all
  of them showed the shared purple colour map; Mordesh F `Eye_Orange_01` gives
  orange irises and glow tanks. The fake roster's Mordesh M hair (2602) has no
  colour set at all, so it is legitimately undyed grey; a real character's
  colour arrives via the server `dye_data`. Live check (`--dump-account`): the real
  Mordesh Woman's hair is display 5996 `Hair_Purple_07` → ramp row 28, the same
  purple that matches her reference shot.

### Draken — Male

- [ ] Horns 5 (`CHR_Draken_M_Horns_05`, display 1777) are black over their lower half. Seen with
  `OPENSTAR_FAKE_CHARACTERS=5:0 OPENSTAR_FAKE_LOOK=preset:1`; not looked into.

### Aurin — Female

- [x] Face is white (head skin not tinted to match body).
- [x] Jewelry is textured wrong (single flat colour). The jewelry layer
  (`CHR_Jewelry_Exile_NN`, slot 39) only ships a masked `Skin_Body` split; the
  Body/Arm guard blocked it. The guard now only stops *unmasked* overlays. Each
  jewelry variant gates its own ear geoset (keys 22..30/111/112), so the rings in
  the reference are a different jewelry choice than the fake roster's default.
- [x] Ears clip the bottom half of the texture, leaving a black section of the ear.
  (User-confirmed fixed in-app, 2026-12-11.)

### Aurin — Male

- [x] Face is grey (head skin not tinted / wrong map).

### Mordesh — Female

- [x] Blue sections on the shoulders/hips should be slightly transparent. These
  are the blend-7 ("decal") glass submeshes; they were already alpha-blended, but
  their look comes from **glow**, which we didn't implement. Material layers now
  parse their gates + channel tracks (`MaterialLayer::glow`), and character draws
  emit `colour × glow × 1.2` on top of the premultiplied alpha blend (unattenuated
  by opacity). Female glass glows from its alpha (≈0.16, dim and glossy as in the
  reference); the body glows where alpha is inverted (eyes, gems, tubes). Colour
  follows the eye layer's masked Skin_Body/Arm splits (green eyes → green tanks).
- [x] Face gear is a singular (flat) color.
- [x] Eyes are the wrong color.

### Mordesh — Male

- [x] Blue sections on the shoulders/hips should be slightly transparent. Same fix
  as the female: male glass has a constant glow of 0.5, so the tanks read bright
  over the body behind them.
- [ ] Shoulders cull wrong when rotating (back-face / winding issue). Per-material
  two-sided culling is in; needs an in-app rotation check.
- [x] Face gear is a singular (flat) color.
- [x] Eyes not rendering.
- [x] Face untextured, with sections of black.

### Granok — Female

- [x] Mouth section of the face is UV-mapped wrong.
- [x] Hair not textured properly.

### Granok — Male

- [x] Facial hair untextured.
- [x] Facial jewelry untextured.

### Human — Female

- [x] Face is completely black.

### Human — Male

- [x] Face is the wrong color.
- [x] Facial hair is a singular-color texture.
- [x] Facial hair renders the full model when the reference only has sections of it.
