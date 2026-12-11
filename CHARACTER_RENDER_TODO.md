# Character render TODO (character-select stage)

Known rendering issues on the character-select 3D stage, from comparing the live
render against the real-client reference shots (saved in Claude memory under
`reference-characters/<race>_<sex>.png`). Grouped by character; `[ ]` open, `[x]` done.

Captures were taken offline via `OPENSTAR_FAKE_CHARACTERS=<race>:<sex>` (one combo
selected on the stage), with `OPENSTAR_CHAR_ZOOM=1` for the client's own face
close-up (the char-select camera slider, 0..1). Inspect the
composited skin atlas with `--dump-atlas <race> <sex> <out_dir>`; drop atlas layers
with `OPENSTAR_ATLAS_SKIP=<slot>,<slot>` to isolate one. `vfs_ls` has
`grep:<substr>` (find paths) and `tblgrep:<table>|<substr>` (find table rows).

The fake roster uses the `CharacterCustomization` defaults, so hair/skin/eye colours
legitimately differ from the reference shots. Only compare structure and texturing.

## Recently fixed

- [x] **Black body across all females + both Mordesh.** Overlay skin maps ship
  opaque-black `Skin_Body`/`Skin_Arm` splits that were being composited over the
  torso; BodySkin color maps with alpha-0 were being skipped. Fixed in
  `costume::build_skin_atlas` (region-flag gate + body/arm exclusive to BodySkin +
  opaque BodySkin). See `CHARACTER_CUSTOMIZATION.md`.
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

## General

- [x] Undergarments. Per-race `Race.tbl` `itemDisplayIdUnderwear{LegsMale,
  LegsFemale,ChestFemale}`, composited as masked Skin_Body layers
  (`costume::underwear_visuals`). Mordesh M and Draken M have none in the table
  (Mordesh M's shorts are part of its base skin).
- [ ] Underwear should hide when legs/chest gear is equipped (gear not layered yet).
- [x] Dyes (`skinDyeMap` + `itemColorSetId` / server `dye_data`). Reverse-engineered
  from the client's atlas compositor + `Shaders/ComponentPS`; implemented in
  `crates/client/src/dye.rs` (write-up in `CHARACTER_CUSTOMIZATION.md`, "Dyes").
  Verified against the references: Mordesh F with `OPENSTAR_DYE_SET=28:40`
  (Hair_Purple) matches the purple-haired reference; every Aurin F hair colour
  (Gold/Blue/White/Orange/Green…) now renders its named colour, where before all
  of them showed the shared purple colour map; Mordesh F `Eye_Orange_01` gives
  orange irises and glow tanks. The fake roster's Mordesh M hair (2602) has no
  colour set at all, so it is legitimately undyed grey; a real character's
  colour arrives via the server `dye_data`. Live check (`--dump-account`): the real
  Mordesh Woman's hair is display 5996 `Hair_Purple_07` → ramp row 28, the same
  purple that matches her reference shot.

## Aurin — Female

- [x] Face is white (head skin not tinted to match body).
- [x] Jewelry is textured wrong (single flat colour). The jewelry layer
  (`CHR_Jewelry_Exile_NN`, slot 39) only ships a masked `Skin_Body` split; the
  Body/Arm guard blocked it. The guard now only stops *unmasked* overlays. Each
  jewelry variant gates its own ear geoset (keys 22..30/111/112), so the rings in
  the reference are a different jewelry choice than the fake roster's default.
- [x] Ears clip the bottom half of the texture, leaving a black section of the ear.
  (User-confirmed fixed in-app, 2026-12-11.)

## Aurin — Male

- [x] Face is grey (head skin not tinted / wrong map).

## Mordesh — Female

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

## Mordesh — Male

- [x] Blue sections on the shoulders/hips should be slightly transparent. Same fix
  as the female: male glass has a constant glow of 0.5, so the tanks read bright
  over the body behind them.
- [ ] Shoulders cull wrong when rotating (back-face / winding issue). Per-material
  two-sided culling is in; needs an in-app rotation check.
- [x] Face gear is a singular (flat) color.
- [x] Eyes not rendering.
- [x] Face untextured, with sections of black.

## Granok — Female

- [x] Mouth section of the face is UV-mapped wrong.
- [x] Hair not textured properly.

## Granok — Male

- [x] Facial hair untextured.
- [x] Facial jewelry untextured.

## Human — Female

- [x] Face is completely black.

## Human — Male

- [x] Face is the wrong color.
- [x] Facial hair is a singular-color texture.
- [x] Facial hair renders the full model when the reference only has sections of it.
