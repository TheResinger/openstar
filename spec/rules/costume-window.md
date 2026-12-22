---
title: The Costume Window (3D models inside windows)
status: partial
date: 2026-12-22
client_functions:
  - FUN_1400c9c30
  - FUN_1401dfee0
  - FUN_1404670b0
  - FUN_1404846c0
  - FUN_1404f6590
  - FUN_1404ff5b0
  - FUN_140620de0
client_tables:
  - Creature2.tbl
  - Creature2DisplayGroupEntry.tbl
  - Creature2DisplayInfo.tbl
  - Creature2OutfitGroupEntry.tbl
  - ItemSlot.tbl
  - ModelAttachment.tbl
  - ModelCamera.tbl
  - ModelSequence.tbl
---

# The costume window

`Apollo.CostumeWindow` (vtable `0x140b69f70`, Lua method table `0x140c59430`, 55 methods) shows a 3D model in a
window: the Character window's paper doll, the Holo-Wardrobe, the Collectibles' mounts and pets, the quest contacts and
the unit frames' portraits. Read from the decompilation of build 16042 (`[code]`), the tables and models (`[table]`),
the stock addons (`[lua]`, `[xml]`) and captures of the real client (`[capture]`). The bodies of the natives, the
per-frame update and the mouse function are **not read yet**; what follows from how the addons call them says so.

Implemented in `crates/ui/src/costume.rs` (state, mouse), `crates/lua/src/costume_window.rs` (natives),
`crates/client/src/preview.rs` (which model) and `crates/client/src/scene/preview.rs` (rendering).

## 1. Drawing `[code]`

The window's paint `FUN_1404f6590` draws only a texture, `window + 0x860`, `+0x428` x `+0x42c` pixels large, over the
window (renderer `+0xf0`). While `+0x410` is set it first calls `FUN_1404ff5b0`, which renders it:

1. The model goes into the texture behind `+0x850`, through the preview scene `+0x870`: its camera is set from the
   matrices `+0x440`, `+0x480` and `+0x4c0`, and it is drawn with `+0x4d0`, `+0x4c0` and `+0x510`. Bit 2 of the
   window's flags `+0x298` passes the texture `+0x868` too.
2. `+0x860` is cleared to (0, 0, 0, 0), and one quad is drawn into it with the textures `+0x848`, `+0x850` (the model)
   and `+0x858`, its alpha the window's opacity (`FUN_1400c9c30`).

So a window shows what is behind it around the model, and the model is cut out by a mask. The forms name a sprite
(`BasicSprites:WhiteCircle`) or a texture file for `Mask`, and leave `Overlay` empty wherever it is set `[xml]`.
Which of `+0x848` and `+0x858` is the mask is not settled. **Openstar** cuts out by a mask that is a sprite, by its
alpha; a texture file as mask cuts nothing (the ones the forms name are plain white fills but one), and the overlay is
not drawn.

## 2. Which model

| Native | Model |
|---|---|
| `SetCostume(unit [, sheathed])` `0x1404f8a40` | the unit's, in what it wears; nil for none |
| `SetCostumeToCreatureId(id)` `0x1404f8b00` | the `Creature2` row's |
| `SetCostumeToRaceGender(race, sex)` `0x1404f9390` | a race's bare body |
| `SetCostumeFromCostumeWindow(wnd)` `0x1404f9970` | the other window's |

- A unit whose `Creature2.creature2DisplayInfoIdPortraitOverride` is not 0 is shown by that display
  (`FUN_1404670b0`, [nameplate-placement.md](nameplate-placement.md) §5.2) `[code]`.
- A creature's display and outfit come from its `creature2DisplayGroupId` and `creature2OutfitGroupId`: the client
  draws one of the group's entries by weight (`FUN_1404846c0`) `[code]`. **PROVISIONAL**: Openstar takes the first.
- The display's `assetTexture00..05` go into the model's texture slots `modelTextureId00..05`. The Arctic Shredder
  (creature 73309, display 38270) is the plain skiff model with a texture in slot 1; without it the model shows its
  own miner's paint `[table][capture]`.

`SetItem(item)`, `SetItemDye(item, id1, id2, id3)` (`DyeColorRamp` ids) and `RemoveItem(slot)` change what the model wears in this
window only. The addons call them again after each `SetCostume`, so a new model starts without them (**PROVISIONAL**).

`SetAttachment(slot, itemDisplay)` hangs an item's model on it. `slot` is an `ItemSlot`: `HoverboardAttachmentPoint`
is 65 (`Mount`), and `GetPreviewAttachSlot` gives 66 to 69 (front, back, left, right) `[table][lua]`. A hoverboard is
shown on an invisible creature (62426, `Invisible_Character_Ground.m3`: bones and cameras, no vertices). The points
they hang from are matched by name (**PROVISIONAL**):

| `ItemSlot` | 65 | 66 | 67 | 68 | 69 |
|---|---|---|---|---|---|
| `ModelAttachment` | 89 `BOARD` | 188 `MOUNT_FRONT` | 189 `MOUNT_BACK` | 190 `MOUNT_LF` | 191 `MOUNT_RT` |

`SetSheathed(b)` puts the weapon where a sheathed one hangs; otherwise it is in the hands (`HAND_RT` 3, `HAND_LF` 2:
**PROVISIONAL**, the points for a drawn weapon are not read).

`ModelLoaded` fires on the window once its model is there: MountCustomization shows its loading symbol until then
`[lua]`.

## 3. The camera

`Camera` (attribute) and `SetCamera(name)` name a `ModelCamera.tbl` row by `EnumName`; `FUN_140620de0` looks for it on
the model and falls back to `Portrait` (row 1) `[code]`. TargetFrame also gives a `FallbackCamera` `[xml]`. The models
carry these cameras themselves, under the row's id, each on a bone of its own `[table]`. The windows use:

| Id | Name | Used by |
|---|---|---|
| 1 | `Portrait` | the fallback |
| 2 | `Target` | the unit frames |
| 4 | `Datachron` | the quest contacts |
| 5 | `Paperdoll` | Character, Holo-Wardrobe, mounts |
| 48 | `HoverboardTarget` | hoverboards |

The camera stands at its bone's skinning matrix applied to the origin and looks down its −Z, +Y up, as the PreGame
rigs' cameras do. `Human_M.m3`'s `Paperdoll` is at (0, 1.196, 7.30) with a field of view of 0.349 rad (20°). That is
the window's **vertical** field of view whatever its shape: the figure in the Character window (tall), the mount in
Collectibles and Commander Durek's portrait (square) then come out the size and in the place the real client shows
them `[capture]`.

A model with none of the named cameras and no `Portrait` is framed by its bounding sphere (`FUN_1401dfee0`
`[code]`). **PROVISIONAL**: Openstar looks at it from the front, at 20°, with the sphere just in the window.

**PROVISIONAL**: `SetZoom(z)` and the wheel bring the camera nearer along its view, `z` of the way to the model's
centre, up to 0.9.

## 4. Playing and turning

- The model plays `ModelSequence` 150 (the stand) or `SetModelSequence(id)`'s, and holds still unless `Animated` /
  `SetAnimated` (**PROVISIONAL**: held at the sequence's first frame).
- `SetSpin(v)` turns it all the time and `ResetSpin()` faces it to the camera again; Storefront uses 30. Read as
  degrees a second (**PROVISIONAL**).
- `ToggleLeftSpin(b)` and `ToggleRightSpin(b)` turn it while a button is held: the Character window's *rotate right*
  button toggles the left spin and the other way round `[lua]`. **PROVISIONAL**: 120 degrees a second, and which way
  is left.
- **PROVISIONAL**: a left drag turns it, half a degree a pixel, and the wheel zooms, unless `DisableRotate` /
  `DisableZoom`.

## 5. The light

The preview scene has its own light, whose set-up is not read. **PROVISIONAL**: Openstar lights creatures with a white
light from the front, its strength set so that the Arctic Shredder comes out as bright as in the real Collectibles
window, and figures with the same fixed light as elsewhere.

## 6. Not built

`SetOverlay`, `PlayTalkSequence` / `StopTalkSequence`, `SetToolEquipped`, `SetVisualFromItem`, `SetItemsByCreationId`,
`SetCostumeToActor`, `SetCostumeToGuildStandard` and `SetGuildStandardPart`, `SetQuality`, `SetFrame`, `SetSpeed`, and
the bones, looks, slider codes, races and prices of the character customisation. Calling one logs once and does
nothing. Particle effects of the models are not drawn either.
