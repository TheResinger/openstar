---
title: The Costume Window (3D models inside windows)
status: partial
date: 2026-12-22
client_functions:
  - FUN_1400c9c30
  - FUN_1401e6820
  - FUN_1404670b0
  - FUN_1404846c0
  - FUN_1404f54f0
  - FUN_1404f5840
  - FUN_1404f5960
  - FUN_1404f59a0
  - FUN_1404f6060
  - FUN_1404f6590
  - FUN_1404f6670
  - FUN_1404f6750
  - FUN_1404f6810
  - FUN_1404f68d0
  - FUN_1404f83d0
  - FUN_1404f8870
  - FUN_1404f8a40
  - FUN_1404f8b00
  - FUN_1404f8bb0
  - FUN_1404f8d00
  - FUN_1404f8d90
  - FUN_1404f8ea0
  - FUN_1404f9000
  - FUN_1404f90c0
  - FUN_1404f9190
  - FUN_1404f9260
  - FUN_1404f92a0
  - FUN_1404f9360
  - FUN_1404f9390
  - FUN_1404fa0b0
  - FUN_1404fa200
  - FUN_1404fa280
  - FUN_1404fa760
  - FUN_1404ff5b0
client_tables:
  - Creature2.tbl
  - Creature2DisplayGroupEntry.tbl
  - Creature2DisplayInfo.tbl
  - Creature2OutfitGroupEntry.tbl
  - DyeColorRamp.tbl
  - Item2Type.tbl
  - ItemColorSet.tbl
  - ItemDisplay.tbl
  - ItemSlot.tbl
  - ModelAttachment.tbl
  - ModelCamera.tbl
  - ModelSequence.tbl
---

# The costume window

`Apollo.CostumeWindow` (vtable `0x140b69f70`, Lua method table `0x140c59430`, 55 methods) shows a 3D model in a
window: the Character window's paper doll, the Holo-Wardrobe, the Collectibles' mounts and pets, the quest contacts and
the unit frames' portraits. Read from the decompilation of build 16042 (`[code]`), the tables and models (`[table]`),
the stock addons (`[lua]`, `[xml]`) and captures of the real client (`[capture]`). The constructor, the form attribute
reader and the functions the natives hand their work to (§7) are **not read yet**; what follows from how the addons
call them says so.

Implemented in `crates/ui/src/costume.rs` (state, mouse), `crates/lua/src/costume_window.rs` (natives),
`crates/client/src/preview.rs` (which model) and `crates/client/src/scene/preview.rs` (rendering).

The class's own vtable slots `[code]`:

| Slot | Function | |
|---|---|---|
| `+0x10` | `FUN_1404f54f0` | deleting destructor (the destructor is `FUN_1404f5530`) |
| `+0xd0` / `+0xd8` | `FUN_1404f5840` / `FUN_1404f5960` | by what they do the graphics device's loss and return: the textures blanked and marked to be made again, the picture marked to be drawn again (`+0x410`) |
| `+0xe0` | `FUN_1404f6060` | per frame, with the seconds passed |
| `+0xe8` | `FUN_1404f6590` | paint |
| `+0x138` / `+0x140` / `+0x148` | `FUN_1404f6750` / `FUN_1404f6810` / `FUN_1404f68d0` | mouse moved, button down, button up |
| `+0x150` | `FUN_1404f6670` | mouse wheel |
| `+0x180` | `FUN_1404f59a0` | laid out: the client rect's size to `+0x428` / `+0x42c`, their ratio to `+0x430`, new targets (`FUN_1404ffa00`) |
| `+0x230` | `FUN_1404f83d0` | the Lua metatable `Apollo.CostumeWindow` |

## 1. Drawing `[code]`

The window's paint `FUN_1404f6590` draws only a texture, `window + 0x860`, `+0x428` x `+0x42c` pixels large, over the
window (renderer `+0xf0`). While `+0x410` is set it first calls `FUN_1404ff5b0`, which renders it:

1. The model goes into the texture behind `+0x850`, through the preview scene `+0x870`: its camera is set from the
   matrices `+0x440`, `+0x480` and `+0x4c0`, and it is drawn with `+0x4d0`, `+0x4c0` and `+0x510`. Bit 2 of the
   class flags `+0x298` passes the texture `+0x868` too: the window's own sprite (`+0x318`) at the window's size.
   That is `DrawClientSprite` (**PROVISIONAL**, by the name), set on the four windows with a backdrop `[xml]`.
2. `+0x860` is cleared to (0, 0, 0, 0), and one quad is drawn into it with the textures `+0x848`, `+0x850` (the model)
   and `+0x858`, its alpha the window's opacity (`FUN_1400c9c30`).

So a window shows what is behind it around the model, and the model is cut out by a mask. The forms name a sprite
(`BasicSprites:WhiteCircle`) or a texture file for `Mask`, and leave `Overlay` empty wherever it is set `[xml]`.
Per frame `FUN_1404f6060` draws the sprite `+0x828` into the texture `+0x848` and the sprite `+0x830` into `+0x858`,
each at the window's size, once it is loaded. Without a sprite `+0x848` is one texel of 0 and `+0x858` one of
0xff000000: what is left out must change nothing, so `+0x848` is the overlay and `+0x858` the mask, which cuts by its
alpha. **Openstar** cuts out by a mask that is a sprite; a texture file as mask cuts nothing (the ones the forms name
are plain white fills but one), and the overlay is not drawn.

The model is drawn again (`FUN_1404fe4a0`, then `+0x410` set) every frame while the window is `Animated` (`+0x414`),
and otherwise only after something sets `+0x410`: `SetCamera`, `SetZoom`, `ResetZoom`, `ResetSpin` and the wheel do, a
drag and a spin do not. No stock window that is not animated takes the mouse, so Openstar draws all of them every frame.

## 2. Which model

| Native | Model |
|---|---|
| `SetCostume(unit [, sheathed])` `0x1404f8a40` | the unit's, in what it wears; nil for none. True if it took |
| `SetCostumeToCreatureId(id)` `0x1404f8b00` | the `Creature2` row's (`FUN_1404f7960`) |
| `SetCostumeToRaceGender(race, sex)` `0x1404f9390` | a race's body with no items or customization (`FUN_1404f7040`) |
| `SetCostumeFromCostumeWindow(wnd)` `0x1404f9970` | the other window's |

- A unit whose `Creature2.creature2DisplayInfoIdPortraitOverride` is not 0 is shown by that display
  (`FUN_1404670b0`, [nameplate-placement.md](nameplate-placement.md) §5.2) `[code]`.
- A creature's display and outfit come from its `creature2DisplayGroupId` and `creature2OutfitGroupId`: the client
  draws one of the group's entries by weight: a random number from 1 to the sum of the weights, and the first entry
  whose running sum reaches it (`FUN_1404846c0`) `[code]`. **PROVISIONAL**: each `SetCostumeToCreatureId` draws anew.
- The display's `assetTexture00..05` go into the model's texture slots `modelTextureId00..05`. The Arctic Shredder
  (creature 73309, display 38270) is the plain skiff model with a texture in slot 1; without it the model shows its
  own miner's paint `[table][capture]`.

What the model wears in this window only `[code]`. All of it goes to the window's costume (`+0x878`): its `+0x50`
takes a slot, an `ItemDisplay` and a dye word, its `+0x58` empties a slot.

- `SetItem(item)` (`FUN_1404fa0b0`): the item's slot (record `+0x17c`) and display (`+0x184`), in the colours of its
  `ItemColorSet` (`+0x188`) and its instance's dyes (`+0x88`), which `FUN_140445140` puts together.
- `SetItemDye(item, id1, id2, id3)` (`FUN_1404fa280`): the same for an item or a table of up to six, dyed with three
  `DyeColorRamp` rows' `rampIndex`. A channel whose id has no row takes the one of the item's `ItemColorSet`.
- `RemoveItem(slot)` (`FUN_1404fa200`).
- `SetAttachment(slot, itemDisplay)` (`FUN_1404fa760`): the display undyed; nothing if either is left out or negative.

The addons call these again after each `SetCostume`, so a new model starts without them (**PROVISIONAL**).

Where an item's model hangs is `FUN_1401e6820`'s, by its `ItemSlot` and the display's `item2TypeId` `[code][table]`:

| `ItemSlot` | `Item2Type` | `ModelAttachment` |
|---|---|---|
| 3 `ArmorHead` | any | 15 `HEAD` (no such display has an object model) |
| 7 `WeaponTool` | any | 3 `HAND_RT`, if the tool is equipped (costume `+0xc48`) and the weapon not sheathed |
| 65 `Mount` | 367 | 89 `BOARD` |
| 66 `MountFront` | 368 / 372 / 376 | 89 `BOARD` / 188 `MOUNT_FRONT` / 21 `FX_MISC01` |
| 67 `MountBack` | 369 / 373 | 89 `BOARD` / 189 `MOUNT_BACK` |
| 68 `MountLeft` | 370 / 374 | 89 `BOARD` / 190 `MOUNT_LF` |
| 69 `MountRight` | 371 / 375 | 89 `BOARD` / 191 `MOUNT_RT` |
| 20 `WeaponPrimary` | any | the costume's drawn points, `+0xc58` right and `+0xc5c` left, or its sheathed ones, `+0xc50` and `+0xc54` |

Types 367 to 371 are a hoverboard's parts, 372 to 375 a mount's and 376 a scanbot's. `HoverboardAttachmentPoint` is
slot 65 and `GetPreviewAttachSlot` gives 66 to 69 `[lua]`. A hoverboard is shown on an invisible creature (62426,
`Invisible_Character_Ground.m3`: bones and cameras, no vertices).

The weapon takes the sheathed points while its side's bit is set in the costume's `+0xc44` (2 right, 1 left) or a tool
is equipped, and none if `+0xc4c` is set too. `SetSheathed(b)` (`FUN_1404f8ea0`) sets or clears both bits, through the
costume's `+0xa8`; it sets them whatever `b` is when `FUN_1404fffb0` gives 0x2e. That function is not read (0x2e is
the `Item2Type` of a Psyblade, but may be something else here), and Openstar has no such exception. The four
points are the weapon's `Item2Type`'s ([spell-animation.md](spell-animation.md) §4.2). The Holo-Wardrobe shows a weapon by itself on an invisible creature of its type (72588 to
72593, `PRP_Store_WeaponCameraAttachments_000_*.m3`) without sheathing it, and these models have a camera and only the
points it can hang from: `CLAW_RT` 204 and `CLAW_LF` 203 for claws, `HAND_RT` 3 and `HAND_LF` 2 for pistols and shock
paddles, and 3 for a sword, a Psyblade and a heavy gun `[table][lua]`.

`ModelLoaded` fires on the window once its model is there: MountCustomization shows its loading symbol until then
`[lua]`. None of the functions read here raises it.

## 3. The camera

`Camera` (attribute) and `SetCamera(name)` name a `ModelCamera.tbl` row by `EnumName`. `SetCamera` (`FUN_1404f8870`)
keeps the row's id at `+0x820`, and changes nothing for a name no row has `[code]`. TargetFrame also gives a
`FallbackCamera` `[xml]`. The models carry these cameras themselves, under the row's id, each on a bone of its own
`[table]`. **PROVISIONAL**: a model without the camera is seen through the fallback, then through `Portrait`; where the
client looks for them is not read (not in `FUN_140620de0`, which moves a missile's models with its unit). The windows
use:

| Id | Name | Used by |
|---|---|---|
| 1 | `Portrait` | the fallback |
| 2 | `Target` | the unit frames |
| 4 | `Datachron` | the quest contacts |
| 5 | `Paperdoll` | Character, Holo-Wardrobe, mounts |
| 48 | `HoverboardTarget` | hoverboards |
| 49..54 | `Armor_Head` .. `Armor_Pants` | the Holo-Wardrobe's items |

The camera stands at its bone's skinning matrix applied to the origin and looks down its −Z, +Y up, as the PreGame
rigs' cameras do. `Human_M.m3`'s `Paperdoll` is at (0, 1.196, 7.30) with a field of view of 0.349 rad (20°). That is
the window's **vertical** field of view whatever its shape: the figure in the Character window (tall), the mount in
Collectibles and Commander Durek's portrait (square) then come out the size and in the place the real client shows
them `[capture]`.

**PROVISIONAL**: at a model with none of these cameras Openstar looks from the front, at 20°, with its bounding sphere
just in the window. (`FUN_1401dfee0` is no camera: it gives the costume the size of a pixel at the model's distance.)

The zoom `+0x900` goes from 0 to 1 `[code]`: `SetZoom(z)` (`FUN_1404f92a0`) sets it, `ResetZoom()` (`FUN_1404f9360`)
clears it, and the wheel (`FUN_1404f6670`) moves it by 0.1 a message, up for a positive one, unless `DisableZoom` (class
flags bit 1). **PROVISIONAL**: it brings the camera nearer along its view, that much of the way to the model's centre,
up to 0.9.

## 4. Playing and turning

- The model plays the `ModelSequence` at `+0x418`: `SetModelSequence(id)`'s (`FUN_1404f8d00`), or 278 `Default_Talk`
  for `PlayTalkSequence()` (`FUN_1404f8d90`) `[code][table]`. **PROVISIONAL**: 150, the stand, to begin with, for a new
  model and after `StopTalkSequence()`.
- It holds still unless `Animated` / `SetAnimated` (`+0x414`, `FUN_1404f8bb0`) (**PROVISIONAL**: at the sequence's
  first frame).
- How far it is turned is one angle in radians, `+0x8f0` `[code]`. **PROVISIONAL**: a larger one turns its front to the
  viewer's right, as a drag to the right should.
- `SetSpin(n)` (`FUN_1404f9000`) sets the angle to `n` whole degrees. It does not go on turning: the store's figures
  stand at 30 degrees `[code][lua]`. `ResetSpin()` (`FUN_1404f9260`) sets it to 0 and stops the toggled spins.
- `ToggleLeftSpin(b)` (`FUN_1404f90c0`) and `ToggleRightSpin(b)` (`FUN_1404f9190`) stop their spin (`+0x8e4`, `+0x8e8`)
  if it runs and else start it in place of the other, for 99 s if `b` is `true` and for 0.3 s otherwise (`+0x8ec`)
  `[code]`. So a button that calls it with `true` when pressed and `false` when let go turns the model while it is
  held. The left spin adds 1.6 radians a second and the right one takes them off, while the window is shown and has a
  model (`FUN_1404f6060`); the frame the time runs out in turns by the time past the end instead of the time left. The
  Character window's *rotate right* button toggles the left spin and the other way round `[lua]`.
- Any mouse button takes hold of the model (`+0x8fc`, `FUN_1404f6810`) unless `DisableRotate` (class flags bit 0), and
  the mouse then adds a radian for each quarter of the window's width it moves (`FUN_1404f6750`), counted from
  `+0x8f4`, which only the left button's press sets `[code]`.

## 5. The light

The preview scene (`+0x870`) has its own light, whose set-up is not read: none of the functions above builds it.
**PROVISIONAL**: Openstar lights creatures with a white light from the front, its strength set so that the Arctic
Shredder comes out as bright as in the real Collectibles window, and figures with the same fixed light as elsewhere.

## 6. Not built

The paint of most hoverboards: their displays name region crops (`skinColorMap`, `skinNormalMap`, `skinDyeMap` with
`Hoverboard_*` regions) for the model's texture slots 11 and 12, which Openstar does not put together, so such a board is
white `[table]`.

`SetOverlay`, `SetToolEquipped`, `SetVisualFromItem`, `SetCostumeToGuildStandard` and `SetGuildStandardPart`, `SetQuality`, `SetFrame`, `SetSpeed`, and
the bones, looks, slider codes, races and prices of the character customisation (what the first three do is in
[character-customization.md](character-customization.md)). Calling one logs once and does
nothing. Particle effects of the models are not drawn either.

`SetCostumeToActor` (`0x1404f9500`) and `SetItemsByCreationId` (`0x1404f9ee0`) are built: the second adds the row's items
without taking off what is worn, unlike the actor's (`FUN_14004adb0`) `[code]`.

## 7. Not read

What the functions above call, by what is still open:

- The constructor and the form attribute reader: none of the class's own slots. `FUN_1404f5530`, the destructor, stores
  the vtable too.
- `FUN_1404f69b0` (`SetCostume`), `FUN_1404f7960` (`SetCostumeToCreatureId`), `FUN_1404f7040` (`SetCostumeToRaceGender`):
  whether a new model keeps the items put on, its angle and its sequence, and which entry of a group is drawn when.
- `FUN_1404fe4a0`, called each frame the picture is made again: by its place the camera, the angle and the zoom.
- `FUN_1404fe990`, called each frame while `+0x8b0` is 0 and there is a model (`+0x888`): by its place what waits for
  the model, so `ModelLoaded`.
- `FUN_1404ffdd0`, after the angle, sequence, `SetAnimated` and `SetSheathed`; `FUN_1404fffb0`; `FUN_1404ffa00`.
- `FUN_1404f7e80` (`SetMask`) and `FUN_1404f68e0` (`SetOverlay`): how a name becomes a sprite.
- `FUN_1401e6bf0` with what fills the costume's `+0xc50` to `+0xc5c`.
