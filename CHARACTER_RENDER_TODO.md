# Character render TODO (character-select stage)

Known rendering issues on the character-select 3D stage, from comparing the live
render against the real-client reference shots (saved in Claude memory under
`reference-characters/<race>_<sex>.png`). Grouped by character; `[ ]` open, `[x]` done.

Captures were taken offline via `OPENSTAR_FAKE_CHARACTERS=<race>:<sex>` (one combo
selected on the stage). Inspect the composited skin atlas with
`--dump-atlas <race> <sex> <out_dir>`.

## Recently fixed

- [x] **Black body across all females + both Mordesh.** Overlay skin maps ship
  opaque-black `Skin_Body`/`Skin_Arm` splits that were being composited over the
  torso; BodySkin color maps with alpha-0 were being skipped. Fixed in
  `costume::build_skin_atlas` (region-flag gate + body/arm exclusive to BodySkin +
  opaque BodySkin). See `CHARACTER_CUSTOMIZATION.md`.

## General

- [ ] No undergarments rendering (reference shows default briefs; we render nude).

## Aurin — Female

- [ ] Face is white (head skin not tinted to match body).
- [ ] Jewelry is textured wrong.
- [ ] Ears clip the bottom half of the texture, leaving a black section of the ear.

## Aurin — Male

- [ ] Face is grey (head skin not tinted / wrong map).

## Mordesh — Female

- [ ] Blue sections on the shoulders/hips should be slightly transparent.
- [ ] Face gear is a singular (flat) color.
- [ ] Eyes are the wrong color.

## Mordesh — Male

- [ ] Blue sections on the shoulders/hips should be slightly transparent.
- [ ] Shoulders cull wrong when rotating (back-face / winding issue).
- [ ] Face gear is a singular (flat) color.
- [ ] Eyes not rendering.
- [ ] Face untextured, with sections of black.

## Granok — Female

- [ ] Mouth section of the face is UV-mapped wrong.
- [ ] Hair not textured properly.

## Granok — Male

- [ ] Facial hair untextured.
- [ ] Facial jewelry untextured.

## Human — Female

- [ ] Face is completely black.

## Human — Male

- [ ] Face is the wrong color.
- [ ] Facial hair is a singular-color texture.
- [ ] Facial hair renders the full model when the reference only has sections of it.
