---
title: Character Customization (looks, face sliders, slider codes)
status: derived
date: 2026-12-24
client_functions:
  - FUN_14001d450
  - FUN_140023e90
  - FUN_140027380
  - FUN_14002d9d0
  - FUN_14002daf0
  - FUN_14002dcf0
  - FUN_14002e180
  - FUN_14002e510
  - FUN_14002e8d0
  - FUN_14002eaf0
  - FUN_14002ec40
  - FUN_14002ed40
  - FUN_14002f2a0
  - FUN_14002f5d0
  - FUN_14002fa90
  - FUN_14002fbe0
  - FUN_14002fe90
  - FUN_140030080
  - FUN_1400300f0
  - FUN_140030420
  - FUN_1400307c0
  - FUN_140030950
  - FUN_140030e30
  - FUN_1400310b0
  - FUN_140031c90
  - FUN_1400321c0
  - FUN_1400322e0
  - FUN_1400323e0
  - FUN_1400493b0
  - FUN_14004a960
  - FUN_14004aa60
  - FUN_14004aad0
  - FUN_14004ac30
  - FUN_14004aca0
  - FUN_14004b1d0
  - FUN_14004b360
  - FUN_14004b450
  - FUN_14004bb50
  - FUN_1401e2b30
  - FUN_1401e2ee0
  - FUN_1401e3130
  - FUN_1401e3580
  - FUN_1401e4220
  - FUN_1402f73f0
  - FUN_1402f7a70
  - FUN_1402f7ad0
  - FUN_1402f7b20
  - FUN_1402f7c80
  - FUN_1402f7e20
  - FUN_140300fd0
  - FUN_14043f790
  - FUN_14043f8c0
client_tables:
  - CharacterCreation.tbl
  - CharacterCreationPreset.tbl
  - CharacterCustomization.tbl
  - CharacterCustomizationLabel.tbl
  - CharacterCustomizationSelection.tbl
  - CustomizationParameter.tbl
  - CustomizationParameterMap.tbl
  - ItemDisplay.tbl
  - ModelPose.tbl
---

# Character Customization

What the create screen's actors can change of a figure, how that is kept, saved as a code and sent, and what it does to
the figure drawn. Evidence: `[code]` the functions named, `[table]` the tables of build 16042, `[script]`
`UI/PreGame/Character/Character.lua`.

Each `Client.ScreenModelActor` holds one customization object at actor `+0x20` (the costume window has its own of the same
kind, `FUN_1404f4bc0`): race `+0x12f4`, sex `+0x12f8`, `Faction2` id `+0x12fc`, class `+0x1300` (0x17 for none), the
looks at `+0x1258` and the sliders at `+0x12b0`. In Openstar it is `openstar_rules::customization::Figure`, and the tables
are `Customizations`. `[code]`

## 1. Looks

### 1.1 The tables `[code: FUN_14001d450]`

A `CharacterCustomization.tbl` row says: for `raceId` and `gender`, `itemSlotId` shows `itemDisplayId` when its conditions
hold. The conditions are the pairs `characterCustomizationLabelId00` / `value00` and `…01` / `value01` with neither 0:
none, one or two.

- `flags`: a row with bit 0, or without bit 1, is left out. One with bit 2 (8 rows, labels 26 and 27, both "Race") only
  makes its label a **race slider** and shows nothing.
- A row's faction is the `faction2Id` of the first of its labels with one (`CharacterCustomizationLabel.tbl`; 0: none).
  The index is by faction, then by race and sex: a row without a faction is in every faction's, another in its own only.
  A figure whose faction has no index of its own, or whose race and sex have no row, has **no looks** (`FUN_1400321c0`).
- There is no other race's or sex's row a figure falls back on.

The labels of a figure are those that its rows' conditions name, and the values of a label are those they name with it.
The Exiles are faction 167 and the Dominion 166. Some labels are double, one per faction: the humans' face style 22 / 21
and hair style 24 / 23, the human men's facial hair 20 / 19, and jewelry 16 / 15. `[table]`

| Label | Text | Label | Text |
|---|---|---|---|
| 1, 21, 22 | Face Style | 10, 9 | Ear Style, Ear Color |
| 2 | Skin Color | 12, 11 | Horn Style, Horn Color |
| 3, 23, 24 | Hair Style | 13, 14 | Leaf Color, Crystal Color |
| 4 | Hair Color | 15, 16 | Jewelry |
| 5, 19, 20 | Facial Hair Style | 17 | Facial Accessories |
| 6 | Facial Hair Color | 18 | Fur Color |
| 7, 8 | Eye Color, Eye Style | 25 | Body Type |

### 1.2 The chosen values

- **At first** (`FUN_140030e30`) every label has its smallest value. An actor is made with faction 0 (`FUN_14002e3f0`);
  `SetFaction` (`FUN_14004b1d0`) sets it and starts the looks over, the sliders staying. The script calls it right after
  it makes an actor.
- **`SetLook(sliderId, value)`** (`FUN_14002ec40`, `FUN_1400310b0`): nothing, and false, unless the label has no faction or
  the figure's and offers the value. Else the value is chosen and the rows that show are found anew. It returns whether
  those changed: false too for the value already chosen. When it returns true the displays and the bones are given to the
  costume again.
- **No look excludes another.** What depends on two labels is a row with two conditions, which shows when both hold; every
  other label keeps its value. A pair with no row leaves its slot empty.
- With a race slider (`FUN_14002eaf0`) the value is a race the figure turns into, with that race's first looks and
  sliders, if the object's class can be of it (§3.3). Between `0x140020000` and `0x140050000`, where the actors' code is,
  only the constructor (`FUN_14002e3f0`) and the reset (`0x14002ea60`) write the class, and both write 0x17: an actor's
  `SetLook` with a race slider returns false. So does Openstar's. What a costume window does was not read.

### 1.3 What shows `[code: FUN_140031c90, FUN_14002f5d0]`

For each slot any of the figure's rows is for: the display of the row with the most conditions of those that hold, the
first in the table of several, or 0 (the slot is emptied). It is put in the costume with no dye of its own (`+0x50`).
The slots are 24 to 28, 39 and 70 (`ItemSlot.tbl`); `docs/CHARACTERS.md` says how a display becomes models and textures.

**Slot 70, the body type** (`FUN_1401e4220`, costume `+0x160`, every frame for actors, units and costume windows): its
displays have no model, but `modelPoseId` and `modelPoseBlend`. When the blend is not 0 the body holds that
`ModelPose.tbl` pose at that weight on its pose channel 0, at once (flags 0x11, speed 1), over whatever it plays
(`spell-animation.md` §4.3). Value 1 is pose 1 `Default`, which the human man's body does not
have (the others were not looked at); 10 to 100 are poses 260 to 265 at 0.5 or 1.

## 2. What the natives give the script

`GetLooks()` (`FUN_14002ed40`): nothing for a figure without looks, else an array, by label id ascending, of the labels
that have **more than one value** and whose faction is none or the figure's:

| Field | |
|---|---|
| `sliderId` | the label id |
| `name` | the text of `localizedTextId` |
| `nDisplayIndex` | `displayIndex`; the script sorts by it |
| `count` | how many values |
| `values` | the values from 1, ascending |
| `valueIdx` | which one is chosen, from 1; 0 for none |

`GetLookIndexes()` (`FUN_14002f2a0`): one table of `[sliderId] = valueIdx` for the labels with more than one value.

`GetBones()` (`FUN_14002fbe0`): an array, never nothing, of the sliders by `CustomizationParameter.tbl` id ascending:

| Field | |
|---|---|
| `sliderId` | its place **from 0**, which `SetBone` takes; not the table id |
| `name` | the text of `localizedTextId` |
| `value` | -1 to 1, 0 for the model's own |

No range is given: the form's slider bar has -1 to 1. `SetBone(sliderId, value)` (`FUN_14002fa90`) keeps the value as it is,
not clamped, and moves the bones (§4); it does nothing for another number and returns nothing in any case. A missing
argument is slider -1 and value 0.

**Random** (`Character:OnRandomizeCharacterLook`, no native): `math.random(1, option.count)` for every option of one
`GetLooks`, each set in turn. The sliders stay. Choosing a face (label 1 only, not 21 or 22) puts them all to 0
(`OnCustomizeOption`). `[script]`

## 3. Slider codes

### 3.1 The string `[code: FUN_1400300f0, FUN_140030420]`

Base64 (the usual alphabet, `=` padding, `FUN_14002dcf0`) of a zlib stream (1.2.8, level 9, `FUN_14002d9d0`) of, all little
endian:

| Offset | Type | |
|---|---|---|
| 0x00 | u32 | 0xf00d |
| 0x04 | u32 | version, 2 |
| 0x08 | u32 | race |
| 0x0c | u32 | sex |
| 0x10 | u32 | `Faction2` id |
| 0x14 | u32 | number of looks, `n` |
| 0x18 | u32 | number of sliders, `m` |
| 0x1c | n × (u32, u32) | label and value, by label id |
| | m × (u32, i16) | `CustomizationParameter.tbl` id, and the value × 32767 cut to a whole number, at least -32767 |

The looks are the chosen values of **all** labels, also those with one value. The sliders are those not at 0. Another
compressor makes another text of the same bytes, which the client reads as well.

### 3.2 `GetSliderCodes()`, `GetPresetSliderCodes()`

`GetSliderCodes()` (`FUN_14004b360`) returns the string. `GetPresetSliderCodes()` (`FUN_1400307c0`) returns an array of the
`stringPreset` of the `CharacterCreationPreset.tbl` rows of the figure's race, faction and sex, in table order: two each.
`[table]` All 30 read as §3.1 says. Two move sliders.

### 3.3 `SetBySliderCodes(strCode, eClass)` `[code: FUN_14004b450, FUN_140030420]`

1. It returns **nothing** (the script shows "invalid code") for a text whose length is no multiple of 4 or with a
   character that is not base64 (`FUN_14002e180`; nothing is skipped, spaces neither), a stream that does not inflate or
   inflates past 0x100000 bytes, fewer than 0x1c bytes, another first word, or a size other than `0x1c + 8n + 6m`.
2. Another version: a table with `bUnsupportedVersion = true` alone.
3. Else a table of whom the code is for and what does not fit:

| Field | |
|---|---|
| `nRace`, `nGender`, `nFaction` | always |
| `bRaceUnavailable` | true when the race cannot be of `eClass`; else absent |
| `bRaceDoesntMatch`, `bGenderDoesntMatch`, `bFactionDoesntMatch` | true when it is not the figure's; else absent |
| `nRequiredEntitlementId` | with `bRaceUnavailable`, the entitlement that would make it available, if one does |

4. With any of the four flags the figure **stays as it is**. Without, the looks of the code are set in its order with
   `SetLook`'s rules, so that a label or value the figure does not have is passed over and a label the code does not have
   keeps its value; then all sliders go to 0 and those of the code to `clamp(i16 / 32767, -1, 1)`, unknown ids passed over.

`eClass` past 0x17 is 0x17; that, or none, stands for the actor's own class, which it does not have: `bRaceUnavailable`.

**Availability** (`FUN_14002e8d0`, when the actor is made): by race and class, over the `CharacterCreation.tbl` rows with
`enabled` whose race a race slider can pick (`FUN_1400322e0`: a `CharacterCustomizationSelection.tbl` row with a race label
and the race as value). A row without `entitlementIdRequired` makes the pair available. One with notes the entitlement
and makes the pair available if the account has any of it.

## 4. The face's bones

### 4.1 The tables `[code: FUN_14043f8c0]`

A `CustomizationParameter.tbl` row is a slider: the parts of a bone it moves are its columns `sclX` … `posZ` that are not
0. `CustomizationParameterMap.tbl` says for a race and sex (`genderEnum`) which bone (`modelBoneId`, the key bone id of the
face's skeleton, 79 to 89) which slider moves. Every row gives one entry per part, of the kind the column holds, or of kind
2 when the row's `flags` have bit 0. **Only kind 1 does anything.** The entries of kind 2 are the "Eye Squint" of the
Human, Granok and Mechari men, and the five nose sliders of the Mechari men: those sliders are listed, kept and coded, and
change nothing. A figure has 18 to 24 sliders.

The entries are kept twice: by slider, and all in one list by `dataOrder`, the table's order among equals. That list is
the order of the values on the wire.

### 4.2 The limits `[code: FUN_1402f7ad0] [data]`

They are in the model of the face, `.m3` header slot `0x598`: 0x4c-byte records of `u32` bone index, then the lower and
upper position, the lower and upper rotation (radians) and the lower and upper scale, three floats each (`+0x04`, `+0x10`,
`+0x1c`, `+0x28`, `+0x34`, `+0x40`). Slot `0x5a8` is the `u16` lookup from bone index to record, 0xffff for none. All 122
player faces have eleven, for key bone ids 79 to 89. The chin (80) of the human man's face 1 is
turned about x by 15° at -1 and by -30° at 1, and scaled by 0.6 to 1.4, 0.8 to 1.25 and 0.75 to 1.375.

### 4.3 What a slider does `[code: FUN_1401e3130]`

On the model in slot 25 (`BodyFace`) alone, for a bone it has with limits, the change of a part at slider value `v`:

- scale: `(max - 1) v` for `v >= 0`, `(min - 1) |v|` below, added to 1;
- rotation and position: `max v`, or `min |v|`.

So 0 is the model as it is and each end is the limit, straight between. While the model is not loaded nothing is done;
when it is, the actor sets all again (`FUN_1400493b0`).

The three angles make one quaternion (`FUN_1401e2ee0`), `qy · qx · qz`: about z, then x, then y.

**On the bone** (`FUN_140300fd0`, `0x1403026f9..0x140302888`), after the sequence, the poses and the parent, in this order:
the position is moved by the change through the bone's whole matrix (so in its own, scaled frame), the turn is
`bone · change`, the scale is multiplied. The bones under it take all of it on.

### 4.4 On the wire

`CreateCharacter` (`FUN_140023e90`, [0x025B](../protocol/0x025B-CharacterCreate.md)) sends the chosen values of all labels
as `custom_labels` / `custom_values`, by label id, and as `bones` the **changes**, not the slider values: one `f32` for every
entry of §4.1's one list, 0 for the kind 2 ones and for all when the face is not loaded (`FUN_1401e3580`). It also writes the
slider code to a file `CreationCodes\<name> <date and time>.txt` in the user's folder.

A character's `bones` in [0x0117](../protocol/0x0117-CharacterList.md), a player's in
[0x0262](../protocol/0x0262-RegisterWorldUnit.md) (`words_68`, copied to unit `+0xd28` at `0x140456eeb`) and
[0x0931](../protocol/0x0931-UnitIdListUpdate.md) are the same list, put on the bones as they are (`FUN_1401e2b30`). With
another number of values than the race and sex has, nothing is done.

## 5. Verified

- The labels of §1 against a creation captured from the unmodified client (an Exile human woman, 2026-11-16): the same
  seven in the same order, every value one the figure has (`crates/rules/tests/customization.rs`).
- The 30 presets of the data: each reads, is taken whole by its own figure and comes back the same.
- 14 characters of the test server: for the 7 whose stored values are all of their race and faction, the figure made from
  the values is the one made from the server's displays, texture for texture and vertex for vertex. The others were made
  by a script with values their race does not have.

Not compared with the unmodified client: the shape of a face with moved sliders, and a body type. Openstar's own
captures of every race and sex with all sliders at -1 and at 1, and of a human man's body types, were looked at: the faces
change as the sliders are called and evenly on both sides. None of the 14 characters has a moved bone.

## 6. In Openstar

`openstar_rules::customization` has all of §1 to §4 but the race sliders' effect. `client/src/costume/customized.rs` turns a
`Figure` into what a costume is assembled from (`appearance`) and the `bones` a creation sends (`creation_bones`). The change
of the bones is made once to the vertices of the face, whose own bones are not animated here. The body type's pose is
`Costume::body_pose`, held by the figure's animator. The prices of the in-game barber (`GetTotalCustomizationCost` and
its kin), `GetAppearanceValues`, `GetBonesInfo` and the way a costume window finds the values of a figure it is given
(`FUN_1400314d0`, `FUN_1401e3710`) are not built.
