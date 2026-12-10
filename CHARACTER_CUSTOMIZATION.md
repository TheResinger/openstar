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
  ItemVisual drive these).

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
- **Texture stem expansion.** `skinColorMap` is a stem: the real files split per
  region as `{base}.{Region}.tex` (head = `Skin_Head`; body = Arm/Body/Eye/Head),
  and the stem may also omit the `_{race}_{sex}` token. We index all character
  `.tex` files once and match by directory + name substring, excluding
  normal/mask/dye maps, preferring the region that fits the slot (`TexIndex`).
- **Model path token** (`Face_01.M3` → `Face_01_Human_M.m3`) handled by
  `rewrite_skinned_path` (reads race/sex from the path's own folders).
- **Default appearance.** When the summary's `appearance` list is empty (offline
  dev roster), defaults come from the first `CharacterCustomization` row per
  (race, gender, body slot) — so the fake roster shows a face/ears/hair too.
- Dev tool: `openstar-client --dump-costume <race> <sex>` prints the assembled
  costume (body + pieces + textures) with no window.

## Still open / deferred

- **Submesh gating (`modelMeshId00..03`).** We draw ALL base-body submeshes (36
  for Human M); the variant groups overlap but read acceptably. `vfs::m3` does not
  yet expose a per-submesh mesh-group id — parse it to gate properly.
- **Body skin override** (BodySkin display) is NOT applied — the body keeps its
  own working texture. Applying the customization skin needs the multi-region
  split mapped per body submesh.
- Pieces whose `skinColorMap` is empty (e.g. some Chua hair) render untextured
  (invisible, since their in-file texture is the skipped placeholder).
- Facial animation: facial bones are static (neutral); only the shared neck/head
  bones follow the body idle. Dyes/tints (colour14/dye32) not applied.
